use anyhow::{Context, Result, bail, ensure};
use schemars::JsonSchema;
use serde::Deserialize;
#[cfg(not(target_arch = "wasm32"))]
use std::fs;
use std::path::Path;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Deck {
    #[serde(default, rename = "$schema")]
    pub _schema: Option<String>,
    pub title: String,
    #[serde(default)]
    pub theme: Theme,
    pub slides: Vec<Slide>,
}
#[derive(Deserialize, Default, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Marine,
    Cobalt,
    Plum,
}
#[derive(Deserialize, JsonSchema)]
pub struct Slide {
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub notes: String,
    #[serde(flatten)]
    pub content: Content,
}

#[derive(Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Content {
    Cover {
        image: Option<String>,
        alt: Option<String>,
    },
    Flow {
        stages: Vec<Vec<Item>>,
        #[serde(default)]
        takeaway: String,
    },
    List {
        items: Vec<Item>,
    },
    Bars {
        rows: Vec<Bar>,
        unit: String,
    },
    Timeline {
        ticks: Vec<String>,
        rows: Vec<Span>,
    },
    Statement {
        value: String,
        detail: String,
    },
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub label: String,
    #[serde(default)]
    pub detail: String,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Bar {
    pub label: String,
    pub value: f64,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Span {
    pub label: String,
    pub start: usize,
    pub end: usize,
    #[serde(default)]
    pub highlight: bool,
}

#[cfg(not(target_arch = "wasm32"))]
pub fn read(source: &Path) -> Result<Deck> {
    let raw =
        fs::read_to_string(source).with_context(|| format!("cannot read {}", source.display()))?;
    parse(source, &raw)
}

pub fn parse(source: &Path, raw: &str) -> Result<Deck> {
    ensure!(raw.len() <= 4_000_000, "source exceeds 4 MB");
    let input = raw.trim_start_matches('\u{feff}');
    match source.extension().and_then(|s| s.to_str()) {
        Some("md") => markdown(input),
        Some("json") => Ok(serde_json::from_str(input).context("invalid deck JSON")?),
        _ => bail!("expected a .json or .md source"),
    }
}

// Markdown is a small independent authoring surface for simple talks.
// Only headings, captions, lists, sequential flows and quoted speaker notes.
fn markdown(input: &str) -> Result<Deck> {
    let mut slides: Vec<Slide> = Vec::new();
    let mut title = String::new();
    for (i, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let n = i + 1;
        if let Some(t) = line.strip_prefix("# ") {
            ensure!(slides.is_empty(), "line {n}: only one # cover is allowed");
            title = t.into();
            slides.push(Slide {
                title: t.into(),
                subtitle: String::new(),
                notes: String::new(),
                content: Content::Cover {
                    image: None,
                    alt: None,
                },
            });
            continue;
        }
        let slide = slides
            .last_mut()
            .with_context(|| format!("line {n}: start with # Title"))?;
        if let Some(t) = line.strip_prefix("## ") {
            slides.push(Slide {
                title: t.into(),
                subtitle: String::new(),
                notes: String::new(),
                content: Content::List { items: vec![] },
            });
        } else if let Some(t) = line.strip_prefix("> ") {
            if !slide.notes.is_empty() {
                slide.notes.push('\n')
            }
            slide.notes.push_str(t)
        } else if let Some(t) = line.strip_prefix("- ").or_else(|| line.strip_prefix("+ ")) {
            let (label, detail) = t.split_once(" | ").unwrap_or((t, ""));
            let item = Item {
                label: label.into(),
                detail: detail.into(),
            };
            if line.starts_with("+ ")
                && matches!(&slide.content,Content::List{items} if items.is_empty())
            {
                slide.content = Content::Flow {
                    stages: vec![],
                    takeaway: String::new(),
                };
            }
            match &mut slide.content {
                Content::List { items } if line.starts_with("- ") => items.push(item),
                Content::Flow { stages, .. } if line.starts_with("+ ") => stages.push(vec![item]),
                _ => bail!("line {n}: use a ## slide and one list marker per slide"),
            }
        } else {
            ensure!(
                !line.starts_with('#') && !line.starts_with('`'),
                "line {n}: unsupported Markdown construct"
            );
            if !slide.subtitle.is_empty() {
                slide.subtitle.push(' ')
            }
            slide.subtitle.push_str(line);
        }
    }
    Ok(Deck {
        title,
        slides,
        theme: Theme::Marine,
        _schema: None,
    })
}
