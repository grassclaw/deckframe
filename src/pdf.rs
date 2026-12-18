//! Small, self-contained PDF writer for Deckframe's display list.
//! Glyph IDs address embedded TrueType faces. ToUnicode preserves selection.
use crate::scene::{FACES, FONTS, PHOTO, Shape, Show};
use anyhow::Result;
use flate2::{Compression, write::ZlibEncoder};
use std::{collections::BTreeMap, fmt::Write as _, io::Write as _};

#[derive(Default)]
struct Pdf(Vec<Vec<u8>>);
impl Pdf {
    fn push(&mut self, data: impl Into<Vec<u8>>) -> usize {
        self.0.push(data.into());
        self.0.len()
    }
    fn stream(&mut self, meta: &str, bytes: &[u8], jpeg: bool) -> Result<usize> {
        let encoded = if jpeg {
            bytes.to_vec()
        } else {
            let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
            encoder.write_all(bytes)?;
            encoder.finish()?
        };
        let filter = if jpeg { "DCTDecode" } else { "FlateDecode" };
        let mut obj = format!(
            "<< {meta} /Filter /{filter} /Length {} >>\nstream\n",
            encoded.len()
        )
        .into_bytes();
        obj.extend(encoded);
        obj.extend_from_slice(b"\nendstream");
        Ok(self.push(obj))
    }
    fn finish(self) -> Result<Vec<u8>> {
        let mut out = b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n".to_vec();
        let mut offsets = vec![];
        for (i, obj) in self.0.iter().enumerate() {
            offsets.push(out.len());
            writeln!(out, "{} 0 obj", i + 1)?;
            out.extend(obj);
            out.extend_from_slice(b"\nendobj\n")
        }
        let xref = out.len();
        let size = offsets.len() + 1;
        writeln!(out, "xref\n0 {size}\n0000000000 65535 f ")?;
        for off in offsets {
            writeln!(out, "{off:010} 00000 n ")?
        }
        writeln!(
            out,
            "trailer\n<< /Root 1 0 R /Size {size} >>\nstartxref\n{xref}\n%%EOF"
        )?;
        Ok(out)
    }
    fn font(&mut self, show: &Show, i: usize) -> Result<usize> {
        let face = &FACES[i];
        let scale = 1000. / face.units_per_em() as f32;
        let name = if i == 0 {
            "LiberationSans"
        } else {
            "LiberationSans-Bold"
        };
        let mut used = BTreeMap::new();
        for m in show.slides.iter().flat_map(|s| &s.marks) {
            if let Shape::Text { bold, text, .. } = &m.shape
                && *bold as usize == i
            {
                for c in text.chars() {
                    let id = face.glyph_index(c).unwrap();
                    used.insert(
                        id.0,
                        (c, face.glyph_hor_advance(id).unwrap() as f32 * scale),
                    );
                }
            }
        }
        let mut widths = String::new();
        let mut cmap = String::from(
            "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n/CMapName /Deck-UCS def\n/CMapType 2 def\n1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n",
        );
        for chunk in used.into_iter().collect::<Vec<_>>().chunks(90) {
            writeln!(cmap, "{} beginbfchar", chunk.len())?;
            for (gid, (c, w)) in chunk {
                write!(widths, "{gid} [{w:.2}] ")?;
                write!(cmap, "<{gid:04X}> <")?;
                for unit in c.encode_utf16(&mut [0u16; 2]) {
                    write!(cmap, "{unit:04X}")?
                }
                writeln!(cmap, ">")?;
            }
            cmap.push_str("endbfchar\n");
        }
        cmap.push_str("endcmap\nCMapName currentdict /CMap defineresource pop\nend end");
        let unicode = self.stream("", cmap.as_bytes(), false)?;
        let font = self.stream(&format!("/Length1 {}", FONTS[i].len()), FONTS[i], false)?;
        let b = face.global_bounding_box();
        let [l, d, r, t] =
            [b.x_min, b.y_min, b.x_max, b.y_max].map(|v| (v as f32 * scale).round() as i32);
        let desc=self.push(format!("<< /Type /FontDescriptor /FontName /{name} /Flags 32 /FontBBox [{l} {d} {r} {t}] /Ascent 905 /Descent -212 /CapHeight 688 /ItalicAngle 0 /StemV 90 /FontFile2 {font} 0 R >>"));
        let cid=self.push(format!("<< /Type /Font /Subtype /CIDFontType2 /BaseFont /{name} /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /CIDToGIDMap /Identity /FontDescriptor {desc} 0 R /W [{widths}] >>"));
        Ok(self.push(format!("<< /Type /Font /Subtype /Type0 /BaseFont /{name} /Encoding /Identity-H /DescendantFonts [{cid} 0 R] /ToUnicode {unicode} 0 R >>")))
    }
}
fn rgb(s: &str) -> String {
    let [r, g, b] = [0, 2, 4].map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap() as f32 / 255.);
    format!("{r:.4} {g:.4} {b:.4}")
}
pub fn render(show: &Show, all: bool) -> Result<Vec<u8>> {
    let mut doc = Pdf::default();
    doc.push("<< /Type /Catalog /Pages 2 0 R >>");
    doc.push("");
    let regular = doc.font(show, 0)?;
    let bold = doc.font(show, 1)?;
    let mut media = String::new();
    for (i, jpg) in show.media.iter().enumerate() {
        let id=doc.stream("/Type /XObject /Subtype /Image /Width 1296 /Height 1440 /ColorSpace /DeviceRGB /BitsPerComponent 8",jpg,true)?;
        write!(media, "/I{i} {id} 0 R ")?;
    }
    let mut pages = String::new();
    let frames = show.frames(all);
    for (slide, step) in &frames {
        let mut stream = format!(
            "q 0.75 0 0 -0.75 0 540 cm\n{} rg 0 0 1280 720 re f\n",
            rgb(slide.bg)
        );
        for m in slide.marks.iter().filter(|m| m.step <= *step) {
            let color = rgb(m.color);
            writeln!(stream, "{color} rg")?;
            match &m.shape {
                Shape::Text {
                    x,
                    y,
                    size,
                    bold,
                    text,
                    ..
                } => {
                    let font = *bold as usize;
                    write!(stream, "BT /F{font} {size} Tf 1 0 0 -1 {x} {y} Tm <")?;
                    for c in text.chars() {
                        write!(stream, "{:04X}", FACES[font].glyph_index(c).unwrap().0)?
                    }
                    stream.push_str("> Tj ET\n")
                }
                Shape::Rect(x, y, w, h) => writeln!(stream, "{x} {y} {w} {h} re f")?,
                Shape::Line(x, y, xx, yy, w) => {
                    writeln!(stream, "{color} RG {w} w 1 J {x} {y} m {xx} {yy} l S")?
                }
                Shape::Dot(x, y, r) => writeln!(
                    stream,
                    "q {r} 0 0 {r} {x} {y} cm 1 0 m 1 .552 .552 1 0 1 c -.552 1 -1 .552 -1 0 c -1 -.552 -.552 -1 0 -1 c .552 -1 1 -.552 1 0 c f Q"
                )?,
                Shape::Image { index, .. } => {
                    let [x, y, w, h] = PHOTO;
                    writeln!(stream, "q {w} 0 0 -{h} {x} {} cm /I{index} Do Q", y + h)?
                }
            }
        }
        stream.push_str("Q\n");
        let body = doc.stream("", stream.as_bytes(), false)?;
        let page = doc.push(format!(
            "<< /Type /Page /Parent 2 0 R /Contents {body} 0 R >>"
        ));
        write!(pages, "{page} 0 R ")?;
    }
    doc.0[1]=format!("<< /Type /Pages /Count {} /Kids [{pages}] /MediaBox [0 0 960 540] /Resources << /Font << /F0 {regular} 0 R /F1 {bold} 0 R >> /XObject << {media} >> >> >>",frames.len()).into_bytes();
    doc.finish()
}
