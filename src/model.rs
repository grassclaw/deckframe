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
    /// Relative path to a brand file, from the folder this source is in. Its colors replace the theme.
    #[serde(default, deserialize_with = "named")]
    #[schemars(with = "String")]
    pub brand: Option<String>,
    pub slides: Vec<Slide>,
}
// A key that is present holds text. Null is refused, as the sibling tools refuse it.
fn named<'de, D: serde::Deserializer<'de>>(source: D) -> Result<Option<String>, D::Error> {
    String::deserialize(source).map(Some)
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

// A brand file is shared with other tools. Deckframe draws its four colors and leaves the rest,
// and refuses whatever brand.schema.json refuses so that every tool accepts the same files.
pub struct Brand {
    #[cfg(not(target_arch = "wasm32"))]
    pub name: String,
    pub primary: String,
    pub secondary: Option<String>,
    pub ink: String,
    pub paper: String,
}
#[cfg(not(target_arch = "wasm32"))]
pub fn read_brand(path: &Path) -> Result<Brand> {
    use std::io::Read;
    const LIMIT: u64 = 1024 * 1024;
    let read = || -> Result<Brand> {
        let meta = fs::metadata(path).ok().filter(|m| m.is_file());
        let size = meta.context("is not a file")?.len();
        ensure!(size <= LIMIT, "is larger than 1 MB");
        let mut raw = String::new();
        fs::File::open(path)?
            .take(LIMIT + 1)
            .read_to_string(&mut raw)
            .context("is not JSON")?;
        ensure!(raw.len() as u64 <= LIMIT, "is larger than 1 MB");
        brand(&raw)
    };
    read().with_context(|| format!("brand file {}", path.display()))
}
#[cfg(not(target_arch = "wasm32"))]
type Object = serde_json::Map<String, serde_json::Value>;
// The object under key, or None when the key is absent. Any other value, or a key it does not
// know, is refused.
#[cfg(not(target_arch = "wasm32"))]
fn part<'a>(doc: &'a Object, path: &str, key: &str, known: &[&str]) -> Result<Option<&'a Object>> {
    let Some(value) = doc.get(key) else {
        return Ok(None);
    };
    let object = value
        .as_object()
        .with_context(|| format!("brand {path}{key} must be an object, got {value}"))?;
    if let Some(odd) = object.keys().find(|k| !known.contains(&k.as_str())) {
        ensure!(known.is_empty(), "unknown brand {path}{key} key {odd}")
    }
    Ok(Some(object))
}
// Blank as the schema's \S pattern means it: nothing but whitespace and the four separators
// U+001C to U+001F, which trim() alone would keep.
#[cfg(not(target_arch = "wasm32"))]
pub fn blank(text: &str) -> bool {
    text.chars()
        .all(|c| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c))
}
#[cfg(not(target_arch = "wasm32"))]
fn hex(value: &serde_json::Value) -> Option<String> {
    let digits = value.as_str()?.strip_prefix('#')?;
    (digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| digits.to_uppercase())
}
#[cfg(not(target_arch = "wasm32"))]
fn brand(raw: &str) -> Result<Brand> {
    let doc: serde_json::Value =
        serde_json::from_str(raw.strip_prefix('\u{feff}').unwrap_or(raw)).context("is not JSON")?;
    let top = doc.as_object().context("a brand file is a JSON object")?;
    let known = [
        "$schema", "brand", "name", "colors", "mark", "fonts", "voice",
    ];
    if let Some(key) = top.keys().find(|k| !known.contains(&k.as_str())) {
        bail!("unknown brand key {key}")
    }
    ensure!(
        top.get("brand").and_then(|v| v.as_f64()) == Some(1.),
        "brand must be 1, the version of the format"
    );
    let name = top.get("name").and_then(|v| v.as_str()).unwrap_or("");
    ensure!(!blank(name), "brand name is missing");
    ensure!(
        top.get("$schema").is_none_or(|v| v.is_string()),
        "brand $schema must be text"
    );
    let roles = ["primary", "ink", "paper", "secondary"];
    let colors = part(top, "", "colors", &roles)?.context("brand colors is missing")?;
    let mut found = roles.map(|_| None);
    for (slot, key) in found.iter_mut().zip(roles) {
        let Some(value) = colors.get(key) else {
            ensure!(key == "secondary", "brand colors.{key} is missing");
            continue;
        };
        *slot = hex(value);
        ensure!(
            slot.is_some(),
            "brand colors.{key} must be a color like #1a2b3c, got {value}"
        );
    }
    let [primary, ink, paper, secondary] = found;
    let (primary, ink, paper) = (primary.unwrap(), ink.unwrap(), paper.unwrap());
    ensure!(
        crate::scene::luminance(&ink) < crate::scene::luminance(&paper),
        "brand colors.ink must be darker than colors.paper"
    );
    // Deckframe does not draw the mark, the fonts or the voice. It still checks them.
    let mark = part(top, "", "mark", &["svg", "svg_light", "shapes"])?;
    for key in ["svg", "svg_light"] {
        if let Some(value) = mark.and_then(|m| m.get(key)) {
            ensure!(
                value.as_str().is_some_and(|v| !blank(v)),
                "brand mark.{key} must be a path, got {value}"
            );
        }
    }
    if let Some(shapes) = mark.and_then(|m| m.get("shapes")) {
        let list = shapes.as_array().filter(|list| !list.is_empty());
        for shape in list.context("brand mark.shapes is a list of shapes")? {
            let shape = shape
                .as_object()
                .with_context(|| format!("brand mark.shapes: a shape is an object, got {shape}"))?;
            if let Some(key) = shape
                .keys()
                .find(|k| !["points", "fill", "alpha"].contains(&k.as_str()))
            {
                bail!("unknown brand shape key {key}")
            }
            let points = shape.get("points").and_then(|p| p.as_array());
            let points = points.filter(|p| p.len() >= 3);
            for point in points.context("brand mark.shapes: a shape has at least three points")? {
                let pair = point.as_array().filter(|p| p.len() == 2);
                ensure!(
                    pair.is_some_and(|p| p.iter().all(|n| n.is_number())),
                    "brand mark.shapes: a point is two numbers, got {point}"
                );
            }
            if let Some(fill) = shape.get("fill") {
                let named = fill
                    .as_str()
                    .is_some_and(|f| ["accent", "light", "dark"].contains(&f));
                ensure!(
                    named || hex(fill).is_some(),
                    "a shape's fill is accent, light, dark or a color like #1a2b3c, got {fill}"
                );
            }
            if let Some(alpha) = shape.get("alpha") {
                ensure!(
                    alpha.as_f64().is_some_and(|a| (0. ..=1.).contains(&a)),
                    "a shape's alpha is a number from 0 to 1, got {alpha}"
                );
            }
        }
    }
    if let Some(fonts) = part(top, "", "fonts", &["display", "body", "mono"])? {
        for role in fonts.keys() {
            let font = part(fonts, "fonts.", role, &["family", "file"])?;
            if let Some((key, value)) = font.and_then(|f| f.iter().find(|(_, v)| !v.is_string())) {
                bail!("brand fonts.{role}.{key} must be text, got {value}")
            }
        }
    }
    let voice = part(top, "", "voice", &[])?;
    if let Some((key, value)) = voice.and_then(|v| v.iter().find(|(_, v)| !v.is_string())) {
        bail!("brand voice.{key} must be text, got {value}")
    }
    Ok(Brand {
        name: name.into(),
        primary,
        secondary,
        ink,
        paper,
    })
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
        brand: None,
        _schema: None,
    })
}
