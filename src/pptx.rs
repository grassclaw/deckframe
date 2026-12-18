//! PresentationML emitter. One stable slide per build keeps stepping reversible.
//! All coordinates come from the layout pass, including line breaks.
use crate::scene::{PHOTO, Shape, Show, xml};
use anyhow::Result;
use std::io::{Cursor, Write};
use zip::{ZipWriter, write::SimpleFileOptions};

const NS: &str = include_str!("ooxml/namespaces.inc");
const GROUP: &str = include_str!("ooxml/group.xml");
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
type Package = ZipWriter<Cursor<Vec<u8>>>;
fn part(z: &mut Package, path: &str, data: impl AsRef<[u8]>) -> Result<()> {
    z.start_file(path, SimpleFileOptions::default())?;
    z.write_all(data.as_ref())?;
    Ok(())
}
fn relationship(id: usize, kind: &str, path: &str) -> String {
    format!(r#"<Relationship Id="rId{id}" Type="{REL}/{kind}" Target="{path}"/>"#)
}
fn rels(z: &mut Package, file: &str, edges: &str) -> Result<()> {
    part(
        z,
        file,
        format!(
            r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{edges}</Relationships>"#
        ),
    )
}
fn mime(path: &str, kind: &str) -> String {
    let family = if kind == "theme" {
        "officedocument.theme".to_string()
    } else {
        format!("officedocument.presentationml.{kind}")
    };
    format!(
        r#"<Override PartName="/ppt/{path}.xml" ContentType="application/vnd.openxmlformats-{family}+xml"/>"#
    )
}
fn emu(v: f32) -> i32 {
    (v * 9525.).round() as i32
}
fn pos(x: f32, y: f32, w: f32, h: f32) -> String {
    format!(
        r#"<a:xfrm><a:off x="{}" y="{}"/><a:ext cx="{}" cy="{}"/></a:xfrm>"#,
        emu(x),
        emu(y),
        emu(w),
        emu(h)
    )
}
fn solid(c: &str) -> String {
    format!(r#"<a:solidFill><a:srgbClr val="{c}"/></a:solidFill>"#)
}
fn geometry(id: usize, kind: &str, p: String, c: &str) -> String {
    let fill = solid(c);
    format!(
        r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="{kind} {id}"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr>{p}<a:prstGeom prst="{kind}"><a:avLst/></a:prstGeom>{fill}<a:ln><a:noFill/></a:ln></p:spPr></p:sp>"#
    )
}
fn drawing(id: usize, shape: &Shape, color: &str) -> String {
    let fill = solid(color);
    match shape {
        Shape::Text {
            x,
            y,
            size,
            bold,
            text,
            width,
        } => {
            let sz = (size * 75.).round() as u32;
            let weight = usize::from(*bold);
            let content = xml(text);
            let p = pos(
                *x,
                y - size * 0.915,
                (width + size * 0.32).min(1280. - x),
                size * 1.22,
            );
            format!(
                r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="Text {id}"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr>{p}<a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/><a:ln><a:noFill/></a:ln></p:spPr>
<p:txBody><a:bodyPr wrap="none" lIns="0" tIns="0" rIns="0" bIns="0" anchor="t"><a:noAutofit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l"><a:spcBef><a:spcPts val="0"/></a:spcBef><a:spcAft><a:spcPts val="0"/></a:spcAft><a:buNone/></a:pPr><a:r><a:rPr lang="en-US" sz="{sz}" b="{weight}" kern="400000">{fill}<a:latin typeface="Arial"/></a:rPr><a:t>{content}</a:t></a:r></a:p></p:txBody></p:sp>"#
            )
        }
        Shape::Rect(x, y, w, h) => geometry(id, "rect", pos(*x, *y, *w, *h), color),
        Shape::Dot(x, y, r) => geometry(id, "ellipse", pos(x - r, y - r, r * 2., r * 2.), color),
        Shape::Line(x, y, xx, yy, w) => {
            let p = pos(x.min(*xx), y.min(*yy), (xx - x).abs(), (yy - y).abs());
            let weight = emu(*w);
            format!(
                r#"<p:cxnSp><p:nvCxnSpPr><p:cNvPr id="{id}" name="Line {id}"/><p:cNvCxnSpPr/><p:nvPr/></p:nvCxnSpPr><p:spPr>{p}<a:prstGeom prst="line"><a:avLst/></a:prstGeom><a:ln w="{weight}" cap="rnd">{fill}<a:prstDash val="solid"/></a:ln></p:spPr></p:cxnSp>"#
            )
        }
        Shape::Image { alt, .. } => {
            let [x, y, w, h] = PHOTO;
            let p = pos(x, y, w, h);
            let desc = xml(alt);
            format!(
                r#"<p:pic><p:nvPicPr><p:cNvPr id="{id}" name="Cover" descr="{desc}"/><p:cNvPicPr/><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="rId3"/><a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr>{p}<a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr></p:pic>"#
            )
        }
    }
}
fn notes(z: &mut Package, n: usize, text: &str) -> Result<()> {
    let lines = text
        .lines()
        .map(|line| format!("<a:p><a:r><a:t>{}</a:t></a:r></a:p>", xml(line)))
        .collect::<String>();
    let notes = format!(
        r#"<p:notes {NS}><p:cSld><p:spTree>{GROUP}
<p:sp><p:nvSpPr><p:cNvPr id="2" name="Speaker notes"/><p:cNvSpPr/><p:nvPr><p:ph type="body" idx="1"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:lstStyle/>{lines}</p:txBody></p:sp>
</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:notes>"#
    );
    part(z, &format!("ppt/notesSlides/notesSlide{n}.xml"), notes)?;
    let edges = relationship(1, "notesMaster", "../notesMasters/notesMaster1.xml")
        + &relationship(2, "slide", &format!("../slides/slide{n}.xml"));
    rels(
        z,
        &format!("ppt/notesSlides/_rels/notesSlide{n}.xml.rels"),
        &edges,
    )
}

pub fn render(show: &Show, all: bool) -> Result<Vec<u8>> {
    let mut z = ZipWriter::new(Cursor::new(Vec::new()));
    let mut types = String::from(
        r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="jpg" ContentType="image/jpeg"/>"#,
    );
    rels(
        &mut z,
        "_rels/.rels",
        &relationship(1, "officeDocument", "ppt/presentation.xml"),
    )?;
    for (path, kind, body) in [
        ("theme/theme1", "theme", include_str!("ooxml/theme.xml")),
        // PowerPoint for Mac repairs files when the notes and slide masters
        // share a theme part, even when OpenXmlValidator accepts the package.
        ("theme/theme2", "theme", include_str!("ooxml/theme.xml")),
        (
            "slideMasters/slideMaster1",
            "slideMaster",
            include_str!("ooxml/master.xml"),
        ),
        (
            "slideLayouts/slideLayout1",
            "slideLayout",
            include_str!("ooxml/layout.xml"),
        ),
        (
            "notesMasters/notesMaster1",
            "notesMaster",
            include_str!("ooxml/notes-master.xml"),
        ),
    ] {
        part(&mut z, &format!("ppt/{path}.xml"), body)?;
        types += &mime(path, kind);
    }
    rels(
        &mut z,
        "ppt/slideMasters/_rels/slideMaster1.xml.rels",
        &(relationship(1, "slideLayout", "../slideLayouts/slideLayout1.xml")
            + &relationship(2, "theme", "../theme/theme1.xml")),
    )?;
    rels(
        &mut z,
        "ppt/slideLayouts/_rels/slideLayout1.xml.rels",
        &relationship(1, "slideMaster", "../slideMasters/slideMaster1.xml"),
    )?;
    rels(
        &mut z,
        "ppt/notesMasters/_rels/notesMaster1.xml.rels",
        &relationship(1, "theme", "../theme/theme2.xml"),
    )?;
    for (i, data) in show.media.iter().enumerate() {
        part(&mut z, &format!("ppt/media/asset{i}.jpg"), data)?
    }
    let mut edges = relationship(1, "slideMaster", "slideMasters/slideMaster1.xml")
        + &relationship(2, "notesMaster", "notesMasters/notesMaster1.xml");
    let mut ids = String::new();
    for (i, (s, step)) in show.frames(all).into_iter().enumerate() {
        let n = i + 1;
        let mut links = relationship(1, "slideLayout", "../slideLayouts/slideLayout1.xml");
        let mut shapes = String::new();
        for (id, m) in s.marks.iter().enumerate().filter(|(_, m)| m.step <= step) {
            if let Shape::Image { index, .. } = m.shape {
                links += &relationship(3, "image", &format!("../media/asset{index}.jpg"))
            }
            shapes += &drawing(id + 2, &m.shape, m.color)
        }
        if !s.notes.trim().is_empty() {
            notes(&mut z, n, &s.notes)?;
            types += &mime(&format!("notesSlides/notesSlide{n}"), "notesSlide");
            links += &relationship(
                2,
                "notesSlide",
                &format!("../notesSlides/notesSlide{n}.xml"),
            )
        }
        let name = xml(&s.name);
        let bg = solid(s.bg);
        let transition = if all && step > 0 {
            r#"<p:transition spd="fast" advClick="1"><p:fade/></p:transition>"#
        } else {
            ""
        };
        let slide = format!(
            r#"<p:sld {NS}><p:cSld name="{name}"><p:bg><p:bgPr>{bg}<a:effectLst/></p:bgPr></p:bg><p:spTree>{GROUP}{shapes}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>{transition}</p:sld>"#
        );
        part(&mut z, &format!("ppt/slides/slide{n}.xml"), slide)?;
        rels(
            &mut z,
            &format!("ppt/slides/_rels/slide{n}.xml.rels"),
            &links,
        )?;
        edges += &relationship(n + 2, "slide", &format!("slides/slide{n}.xml"));
        ids += &format!(r#"<p:sldId id="{}" r:id="rId{}"/>"#, 256 + i, n + 2);
        types += &mime(&format!("slides/slide{n}"), "slide")
    }
    let pres = format!(
        r#"<p:presentation {NS}><p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst>
<p:notesMasterIdLst><p:notesMasterId r:id="rId2"/></p:notesMasterIdLst><p:sldIdLst>{ids}</p:sldIdLst>
<p:sldSz cx="12192000" cy="6858000" type="screen16x9"/><p:notesSz cx="6858000" cy="9144000"/></p:presentation>"#
    );
    part(&mut z, "ppt/presentation.xml", pres)?;
    rels(&mut z, "ppt/_rels/presentation.xml.rels", &edges)?;
    types += &mime("presentation", "presentation.main");
    part(&mut z, "[Content_Types].xml", types + "</Types>")?;
    Ok(z.finish()?.into_inner())
}
