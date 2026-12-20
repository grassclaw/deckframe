mod html;
mod model;
mod pdf;
mod pptx;
mod scene;

use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand, ValueEnum};
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

#[derive(Parser)]
#[command(
    version,
    about = "Compile presentations with progressive diagrams, locally."
)]
struct Args {
    #[arg(long, global = true, help = "Emit a machine-readable result")]
    json: bool,
    #[command(subcommand)]
    task: Task,
}

#[derive(Subcommand)]
enum Task {
    /// Create a starter .json or .md file without overwriting existing work.
    Init {
        #[arg(default_value = "deck.json")]
        source: PathBuf,
    },
    /// Emit the source JSON Schema.
    Schema,
    /// Parse, measure and check links without writing files.
    Check {
        source: PathBuf,
        /// A brand file. It wins over the one the source names.
        #[arg(long)]
        brand: Option<PathBuf>,
    },
    /// Compile a source file to one or all targets.
    Build {
        source: PathBuf,
        /// A brand file. It wins over the one the source names.
        #[arg(long)]
        brand: Option<PathBuf>,
        #[arg(long, short, default_value = "all")]
        format: Format,
        #[arg(long, short = 'o', default_value = "dist")]
        out_dir: PathBuf,
        /// Auto keeps all steps in HTML and PPTX and completed pages in PDF.
        #[arg(long, default_value = "auto")]
        steps: Steps,
        /// Omit speaker notes from HTML and PPTX. PDF always omits them.
        #[arg(long)]
        no_notes: bool,
    },
}
#[derive(ValueEnum, Clone, Copy)]
enum Format {
    Html,
    Pptx,
    Pdf,
    All,
}
#[derive(ValueEnum, Clone, Copy, PartialEq)]
enum Steps {
    Auto,
    All,
    Final,
}

fn run(task: Task) -> Result<Value> {
    let (source, brand, build) = match task {
        Task::Schema => return Ok(serde_json::to_value(schemars::schema_for!(model::Deck))?),
        Task::Init { source } => {
            let content = match source.extension().and_then(|e| e.to_str()) {
                Some("json") => include_str!("../examples/start.json"),
                Some("md") => include_str!("../examples/start.md"),
                _ => anyhow::bail!("choose a .json or .md source"),
            };
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&source)
                .with_context(|| format!("cannot create {}", source.display()))?
                .write_all(content.as_bytes())?;
            return Ok(json!({"created":source,"outputs":[source]}));
        }
        Task::Check { source, brand } => (source, brand, None),
        Task::Build {
            source,
            brand,
            format,
            out_dir,
            steps,
            no_notes,
        } => (source, brand, Some((format, out_dir, steps, no_notes))),
    };
    let deck = model::read(&source)?;
    let base = source
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    if let Some(named) = deck.brand.as_deref() {
        ensure!(!model::blank(named), "brand must be a path to a brand file");
        let named = Path::new(named);
        ensure!(
            named.is_relative() && !named.has_root(),
            "brand in a source is a path from the source's folder, not an absolute one"
        );
    }
    let brand = brand
        .or_else(|| deck.brand.as_ref().map(|path| base.join(path)))
        .map(|path| model::read_brand(&path))
        .transpose()?;
    let mut show = scene::layout(deck, base, brand.as_ref())?;
    let mut files = Vec::new();
    if let Some((format, dir, steps, strip)) = build {
        if strip {
            for s in &mut show.slides {
                s.notes.clear()
            }
        }
        let targets: &[&str] = match format {
            Format::Html => &["html"],
            Format::Pptx => &["pptx"],
            Format::Pdf => &["pdf"],
            Format::All => &["html", "pptx", "pdf"],
        };
        fs::create_dir_all(&dir)?;
        let mut pending = Vec::new();
        for ext in targets {
            let path = dir.join(source.file_name().unwrap()).with_extension(ext);
            ensure!(!path.is_dir(), "{} is a directory", path.display());
            let data = match *ext {
                "html" => html::render(&show, steps != Steps::Final).into_bytes(),
                "pptx" => pptx::render(&show, steps != Steps::Final)?,
                _ => pdf::render(&show, steps == Steps::All)?,
            };
            let mut tmp = NamedTempFile::new_in(&dir)?;
            tmp.write_all(&data)?;
            pending.push((tmp, path));
        }
        for (tmp, path) in pending {
            tmp.persist(&path)?;
            files.push(path)
        }
    }
    let mut result = json!({"title":show.title,"slides":show.slides.len(),"builds":show.frames(true).len(),"outputs":files,"warnings":show.warnings});
    if let Some(brand) = brand {
        result["brand"] = json!(brand.name)
    }
    Ok(result)
}
// The fields every command reports with --json, shared with the sibling tools.
fn envelope(mut result: Value, command: &str, errors: &[&str]) -> Value {
    result["tool"] = json!("deckframe");
    result["version"] = json!(env!("CARGO_PKG_VERSION"));
    result["command"] = json!(command);
    result["ok"] = json!(errors.is_empty());
    result["errors"] = json!(errors);
    for list in ["outputs", "warnings"] {
        if result.get(list).is_none() {
            result[list] = json!([])
        }
    }
    result
}
fn main() {
    let args = Args::parse();
    let schema = matches!(args.task, Task::Schema);
    let command = match args.task {
        Task::Init { .. } => "init",
        Task::Schema => "schema",
        Task::Check { .. } => "check",
        Task::Build { .. } => "build",
    };
    match run(args.task) {
        Ok(v) if schema => println!("{v:#}"),
        Ok(v) if args.json => println!("{:#}", envelope(v, command, &[])),
        Ok(v) if v.get("created").is_some() => {
            println!("Created {}", v["created"].as_str().unwrap())
        }
        Ok(v) => {
            println!(
                "{}   {} slides, {} builds",
                v["title"].as_str().unwrap(),
                v["slides"],
                v["builds"]
            );
            for f in v["outputs"].as_array().unwrap() {
                println!("  {}", f.as_str().unwrap())
            }
            for w in v["warnings"].as_array().unwrap() {
                eprintln!("deckframe: warning: {}", w.as_str().unwrap())
            }
        }
        Err(e) => {
            if args.json {
                let error = format!("{e:#}");
                println!("{}", envelope(json!({"error":error}), command, &[&error]))
            } else {
                eprintln!("deckframe: {e:#}")
            }
            std::process::exit(1)
        }
    }
}
