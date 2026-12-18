use crate::model::{Content, Deck, Theme};
use anyhow::{Context, Result, ensure};
use image::ImageEncoder;
#[cfg(not(target_arch = "wasm32"))]
use std::fs;
use std::{path::Path, sync::LazyLock};
use ttf_parser::Face;

pub const FONTS: [&[u8]; 2] = [
    include_bytes!("../fonts/LiberationSans-Regular.ttf"),
    include_bytes!("../fonts/LiberationSans-Bold.ttf"),
];
pub static FACES: LazyLock<[Face<'static>; 2]> =
    LazyLock::new(|| FONTS.map(|bytes| Face::parse(bytes, 0).expect("bundled font")));
pub type Color = &'static str;
pub struct Show {
    pub title: String,
    pub slides: Vec<Scene>,
    pub media: Vec<Vec<u8>>,
}
pub struct Scene {
    pub name: String,
    pub notes: String,
    pub marks: Vec<Mark>,
    pub bg: Color,
    pub last: usize,
}
pub struct Mark {
    pub step: usize,
    pub color: Color,
    pub shape: Shape,
}
pub enum Shape {
    Text {
        x: f32,
        y: f32,
        size: f32,
        bold: bool,
        text: String,
        width: f32,
    },
    Rect(f32, f32, f32, f32),
    Dot(f32, f32, f32),
    Line(f32, f32, f32, f32, f32),
    Image {
        index: usize,
        alt: String,
    },
}
pub const PHOTO: [f32; 4] = [632., 0., 648., 720.];
const WHITE: &str = "FFFFFF";
struct Palette {
    ink: Color,
    accent: Color,
    tint: Color,
    light: Color,
    warm: Color,
}
impl Theme {
    fn palette(self) -> Palette {
        let (ink, accent, tint, light, warm) = match self {
            Theme::Marine => ("092F3C", "00796E", "DDF1EC", "A1E6D4", "C55217"),
            Theme::Cobalt => ("112B5D", "2254C4", "E7EFFF", "A5D7FE", "AC4816"),
            Theme::Plum => ("351E3F", "8C3565", "F7E7F0", "F4BDD4", "AC4E13"),
        };
        Palette {
            ink,
            accent,
            tint,
            light,
            warm,
        }
    }
}
const MUTE: &str = "48606E";
const RULE: &str = "D3DFE3";
impl Show {
    pub fn frames(&self, all: bool) -> Vec<(&Scene, usize)> {
        self.slides
            .iter()
            .flat_map(|s| ((if all { 0 } else { s.last })..=s.last).map(move |step| (s, step)))
            .collect()
    }
}
pub fn xml(t: &str) -> String {
    t.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
fn valid(t: &str) -> Result<()> {
    ensure!(
        t.chars()
            .all(|c| c == '\n' || (!c.is_control() && c != '\u{fffe}' && c != '\u{ffff}')),
        "invalid control character"
    );
    Ok(())
}
fn measure(t: &str, size: f32, bold: bool) -> Result<f32> {
    let f = &FACES[bold as usize];
    let mut width = 0.;
    for c in t.chars() {
        let glyph = f
            .glyph_index(c)
            .with_context(|| format!("unsupported character {c:?} (U+{:04X})", c as u32))?;
        width += f.glyph_hor_advance(glyph).unwrap_or_default() as f32;
    }
    Ok(width * size / f.units_per_em() as f32)
}
fn wrap(text: &str, max: f32, size: f32, bold: bool) -> Result<Vec<String>> {
    let mut lines = vec![];
    for part in text.lines() {
        let mut line = String::new();
        for word in part.split_whitespace() {
            let next = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if !line.is_empty() && measure(&next, size, bold)? > max {
                lines.push(line);
                line = word.to_string()
            } else {
                line = next
            }
        }
        lines.push(line)
    }
    Ok(lines)
}

struct Canvas {
    scene: Scene,
    step: usize,
}
impl Canvas {
    fn mark(&mut self, color: Color, shape: Shape) {
        self.scene.last = self.scene.last.max(self.step);
        self.scene.marks.push(Mark {
            step: self.step,
            color,
            shape,
        })
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        self.mark(c, Shape::Rect(x, y, w, h))
    }
    fn line(&mut self, a: [f32; 2], b: [f32; 2], width: f32, color: Color) {
        self.mark(color, Shape::Line(a[0], a[1], b[0], b[1], width))
    }
    fn dot(&mut self, x: f32, y: f32, r: f32, c: Color) {
        self.mark(c, Shape::Dot(x, y, r))
    }
    fn text(
        &mut self,
        t: &str,
        at: [f32; 2],
        size: f32,
        bold: bool,
        c: Color,
        max: f32,
    ) -> Result<()> {
        valid(t)?;
        ensure!(
            !t.trim().is_empty() && !t.contains('\n'),
            "expected a nonempty single line near {t:?}"
        );
        let [x, y] = at;
        let width = measure(t, size, bold)?;
        ensure!(
            width <= max + 0.05 && x >= 0. && x + width < 1281. && y <= 710. && y >= size * 0.7,
            "text does not fit ({width:.0} px in {max:.0} px), shorten {t:?}"
        );
        self.mark(
            c,
            Shape::Text {
                x,
                y,
                size,
                bold,
                text: t.to_string(),
                width,
            },
        );
        Ok(())
    }
    fn centered(
        &mut self,
        t: &str,
        center: [f32; 2],
        size: f32,
        bold: bool,
        c: Color,
        max: f32,
    ) -> Result<()> {
        self.text(
            t,
            [center[0] - measure(t, size, bold)? / 2., center[1]],
            size,
            bold,
            c,
            max,
        )
    }
    fn lines(
        &mut self,
        t: &str,
        at: [f32; 2],
        size: f32,
        bold: bool,
        c: Color,
        budget: (f32, usize),
    ) -> Result<f32> {
        valid(t)?;
        ensure!(!t.trim().is_empty(), "missing text");
        let lines = wrap(t, budget.0, size, bold)?;
        ensure!(
            lines.len() <= budget.1,
            "text exceeds {} lines, shorten {t:?}",
            budget.1
        );
        let mut y = at[1];
        for line in lines {
            self.text(&line, [at[0], y], size, bold, c, budget.0)?;
            y += size * 1.17
        }
        Ok(y)
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn image_bytes(base: &Path, name: &str) -> Result<Vec<u8>> {
    let root = base.canonicalize()?;
    ensure!(
        Path::new(name).is_relative(),
        "image must be a relative path"
    );
    let file = root
        .join(name)
        .canonicalize()
        .with_context(|| format!("missing image {name}"))?;
    ensure!(
        file.starts_with(&root) && file.is_file() && file.metadata()?.len() <= 16_000_000,
        "image must be inside the source directory and at most 16 MB"
    );
    Ok(fs::read(file)?)
}
fn load_image(base: &Path, name: &str) -> Result<Vec<u8>> {
    #[cfg(not(target_arch = "wasm32"))]
    let data = image_bytes(base, name)?;
    #[cfg(target_arch = "wasm32")]
    let data = crate::image_bytes(base, name)?;
    let format = image::guess_format(&data)?;
    let (w, h) =
        image::ImageReader::with_format(std::io::Cursor::new(&data), format).into_dimensions()?;
    ensure!(
        w as u64 * h as u64 <= 32_000_000 && w > 0 && h > 0,
        "image too large or empty"
    );
    let rgb = image::load_from_memory_with_format(&data, format)?
        .resize_to_fill(1296, 1440, image::imageops::FilterType::Lanczos3)
        .to_rgb8();
    let mut bytes = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 89).write_image(
        &rgb,
        1296,
        1440,
        image::ExtendedColorType::Rgb8,
    )?;
    Ok(bytes)
}
pub fn layout(deck: Deck, base: &Path) -> Result<Show> {
    ensure!(
        (1..=160).contains(&deck.slides.len()),
        "supply 1 to 160 slides"
    );
    valid(&deck.title)?;
    ensure!(!deck.title.trim().is_empty(), "missing deck title");
    let p = deck.theme.palette();
    let mut show = Show {
        title: deck.title,
        slides: vec![],
        media: vec![],
    };
    for (i, slide) in deck.slides.into_iter().enumerate() {
        let num = i + 1;
        let scene = layout_slide(&mut show, base, &p, slide, num)
            .with_context(|| format!("slide {num}"))?;
        show.slides.push(scene);
    }
    Ok(show)
}
fn layout_slide(
    show: &mut Show,
    base: &Path,
    p: &Palette,
    s: crate::model::Slide,
    num: usize,
) -> Result<Scene> {
    valid(&s.notes)?;
    let dark = matches!(s.content, Content::Cover { .. } | Content::Statement { .. });
    let bg = if dark { p.ink } else { WHITE };
    let mut g = Canvas {
        step: 0,
        scene: Scene {
            name: s.title.clone(),
            notes: s.notes,
            marks: vec![],
            bg,
            last: 0,
        },
    };
    if !matches!(s.content, Content::Cover { .. }) {
        let fg = if dark { p.light } else { MUTE };
        g.text(&show.title, [72., 681.], 17., true, fg, 950.)?;
        g.text(&format!("{num:02}"), [1176., 681.], 17., true, fg, 50.)?;
    }
    if !dark {
        g.text(&s.title, [72., 98.], 48., true, p.ink, 1136.)?;
        if !s.subtitle.is_empty() {
            g.lines(&s.subtitle, [73., 149.], 25., false, MUTE, (1128., 2))?;
        }
    }
    match s.content {
        Content::Cover { image, alt } => {
            let with_image = image.is_some();
            if let Some(path) = image {
                let a = alt
                    .filter(|a| !a.trim().is_empty())
                    .context("image needs alt text")?;
                valid(&a)?;
                let index = show.media.len();
                ensure!(index < 32, "use at most 32 images per deck");
                show.media.push(load_image(base, &path)?);
                g.mark(WHITE, Shape::Image { index, alt: a });
            } else {
                ensure!(alt.is_none(), "alt text needs an image")
            }
            let w = if with_image { 500. } else { 1110. };
            let size = if with_image { 82. } else { 96. };
            let n = wrap(&s.title, w, size, true)?.len();
            let first = if n == 1 {
                326.
            } else if n == 2 {
                274.
            } else {
                207.
            };
            let end = g.lines(&s.title, [70., first], size, true, WHITE, (w, 3))?;
            if !s.subtitle.trim().is_empty() {
                g.lines(&s.subtitle, [73., end + 12.], 30., false, p.light, (w, 3))?;
            }
        }
        Content::Statement { value, detail } => {
            ensure!(
                s.subtitle.is_empty(),
                "use detail instead of subtitle for a statement"
            );
            g.text(&s.title, [70., 116.], 40., true, WHITE, 1135.)?;
            g.text(&value, [62., 359.], 164., true, p.light, 1148.)?;
            g.lines(&detail, [74., 477.], 39., false, WHITE, (1060., 3))?;
        }
        Content::Flow { stages, takeaway } => {
            let n = stages.len();
            ensure!((2..=4).contains(&n), "use 2 to 4 flow stages");
            let gap = if n == 2 { 156. } else { 76. };
            let w = (1136. - gap * (n - 1) as f32) / n as f32;
            let centers = |count: usize| match count {
                1 => vec![368.],
                2 => vec![283., 453.],
                _ => vec![239., 368., 497.],
            };
            let mut prev = Vec::new();
            for (i, items) in stages.iter().enumerate() {
                ensure!(
                    (1..=3).contains(&items.len()),
                    "stage {} needs 1 to 3 items",
                    i + 1
                );
                let x = 72. + i as f32 * (w + gap);
                let ys = centers(items.len());
                g.step = i;
                if i > 0 {
                    ensure!(
                        prev.len() == 1 || ys.len() == 1 || prev.len() == ys.len(),
                        "stage {} requires a single junction or matching branch count",
                        i + 1
                    );
                    for j in 0..ys.len().max(prev.len()) {
                        let y = ys[j % ys.len()];
                        let old = prev[j % prev.len()];
                        let mid = x - gap / 2.;
                        if y == old {
                            g.line([x - gap, y], [x - 6., y], 3., p.accent)
                        } else {
                            g.line([x - gap, old], [mid, old], 3., p.accent);
                            g.line([mid, old], [mid, y], 3., p.accent);
                            g.line([mid, y], [x - 6., y], 3., p.accent);
                        }
                        g.dot(x - 6., y, 5., p.accent);
                    }
                }
                for (item, y) in items.iter().zip(ys.iter().copied()) {
                    let last = i + 1 == n;
                    let color = if last { WHITE } else { p.ink };
                    g.rect(x, y - 54., w, 108., if last { p.ink } else { p.tint });
                    let label_size = if n == 4 { 23. } else { 27. };
                    let top = if item.detail.is_empty() {
                        y + 8.
                    } else {
                        y - 6.
                    };
                    g.centered(
                        &item.label,
                        [x + w / 2., top],
                        label_size,
                        true,
                        color,
                        w - 18.,
                    )?;
                    if !item.detail.is_empty() {
                        g.centered(
                            &item.detail,
                            [x + w / 2., y + 24.],
                            if n == 4 { 18. } else { 20. },
                            false,
                            if last { p.light } else { MUTE },
                            w - 14.,
                        )?;
                    }
                }
                prev = ys;
            }
            if !takeaway.is_empty() {
                g.step = n;
                g.text(&takeaway, [73., 607.], 27., true, p.accent, 1130.)?
            }
        }
        Content::List { items } => {
            ensure!((1..=5).contains(&items.len()), "use 1 to 5 list items");
            let h = (405. / items.len() as f32).min(132.);
            let top = 405. - h * items.len() as f32 / 2.;
            for (i, item) in items.iter().enumerate() {
                g.step = i;
                let y = top + i as f32 * h;
                g.line([72., y], [1208., y], 1.5, RULE);
                let single = item.detail.is_empty();
                let baseline = y + h / 2. + 10.;
                g.text(
                    &item.label,
                    [74., baseline],
                    30.,
                    true,
                    p.accent,
                    if single { 1120. } else { 320. },
                )?;
                if !single {
                    let count = wrap(&item.detail, 772., 26., false)?.len();
                    g.lines(
                        &item.detail,
                        [424., baseline - if count > 1 { 16. } else { 0. }],
                        26.,
                        false,
                        p.ink,
                        (772., 2),
                    )?;
                }
            }
        }
        Content::Timeline { ticks, rows } => {
            ensure!(
                (2..=12).contains(&ticks.len()) && (1..=6).contains(&rows.len()),
                "timeline needs 2 to 12 ticks and 1 to 6 rows"
            );
            let dx = 836. / ticks.len() as f32;
            let dy = (359. / rows.len() as f32).min(96.);
            for (i, t) in ticks.iter().enumerate() {
                let x = 370. + dx * i as f32;
                g.centered(t, [x + dx / 2., 231.], 19., true, MUTE, dx - 5.)?;
                g.line([x, 252.], [x, 252. + rows.len() as f32 * dy], 1.5, RULE)
            }
            g.line(
                [1206., 252.],
                [1206., 252. + rows.len() as f32 * dy],
                1.5,
                RULE,
            );
            for (i, r) in rows.iter().enumerate() {
                ensure!(
                    r.start >= 1 && r.start <= r.end && r.end <= ticks.len(),
                    "row {} needs 1 <= start <= end <= tick count",
                    i + 1
                );
                let y = 252. + (i as f32 + 0.5) * dy;
                g.step = i;
                g.text(&r.label, [72., y + 8.], 24., true, p.ink, 285.)?;
                g.rect(
                    375. + dx * (r.start - 1) as f32,
                    y - 15.,
                    dx * (r.end - r.start + 1) as f32 - 10.,
                    30.,
                    if r.highlight { p.warm } else { p.accent },
                );
            }
        }
        Content::Bars { unit, rows } => {
            ensure!(
                (1..=6).contains(&rows.len()) && !unit.trim().is_empty(),
                "supply a unit and 1 to 6 bar values"
            );
            let max = rows.iter().map(|r| r.value.abs()).fold(0.0, f64::max);
            ensure!(max <= 1e9, "value exceeds one billion");
            let dy = (390. / rows.len() as f32).min(108.);
            let top = 403. - dy * rows.len() as f32 / 2.;
            let axis = 752.;
            g.line([axis, top], [axis, top + dy * rows.len() as f32], 2., RULE);
            for (i, r) in rows.iter().enumerate() {
                g.step = i;
                let y = top + (i as f32 + 0.5) * dy;
                let w = if max > 0. {
                    (r.value / max) as f32 * 254.
                } else {
                    0.
                };
                let c = if w < 0. {
                    p.accent
                } else if w > 0. {
                    p.warm
                } else {
                    MUTE
                };
                g.text(&r.label, [72., y + 8.], 24., true, p.ink, 310.)?;
                if w == 0. {
                    g.dot(axis, y, 6., c)
                } else {
                    g.rect(axis + w.min(0.), y - 16., w.abs(), 32., c)
                }
                let label = if r.value > 0. {
                    format!("+{}", r.value)
                } else {
                    format!("{}", r.value)
                };
                let x = axis
                    + w
                    + if w < 0. {
                        -16. - measure(&label, 24., true)?
                    } else {
                        16.
                    };
                g.text(&label, [x, y + 8.], 24., true, c, 90.)?;
            }
            g.step = 0;
            g.centered(&unit, [axis, 630.], 18., false, MUTE, 450.)?;
        }
    }
    Ok(g.scene)
}
