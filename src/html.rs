use crate::scene::{FONTS, PHOTO, Shape, Show, xml};
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use std::fmt::Write;

pub fn render(show: &Show, all: bool) -> String {
    let title = xml(&show.title);
    let mut s = format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:; font-src data:; style-src 'unsafe-inline'; script-src 'unsafe-inline'; base-uri 'none'"><title>{title}</title><style>"#
    );
    for (i, bytes) in FONTS.iter().enumerate() {
        write!(
            s,
            "@font-face{{font-family:Deck; font-weight:{};src:url(data:font/ttf;base64,{})}}",
            if i == 0 { 400 } else { 700 },
            B64.encode(bytes)
        )
        .unwrap();
    }
    s.push_str(include_str!("player.css"));
    s.push_str("</style></head><body><main>");
    for (i, slide) in show.slides.iter().enumerate() {
        let name = xml(&slide.name);
        let last = if all { slide.last } else { 0 };
        write!(s,r##"<section data-max="{last}" aria-label="{name}" {}><svg viewBox="0 0 1280 720" role="img" xmlns="http://www.w3.org/2000/svg"><title>{name}</title><rect width="1280" height="720" fill="#{}"/>"##,if i==0{"class=active"}else{""},slide.bg).unwrap();
        for step in 0..=last {
            write!(s, r#"<g data-step="{step}">"#).unwrap();
            for m in slide.marks.iter().filter(|m| !all || m.step == step) {
                let c = m.color;
                match &m.shape{
     Shape::Text{x,y,size,bold,text,..}=>write!(s,r##"<text x="{x}" y="{y}" font-weight="{}" font-size="{size}" fill="#{c}">{}</text>"##,if *bold{700}else{400},xml(text)),
     Shape::Rect(x,y,w,h)=>write!(s,r##"<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="#{c}"/>"##),
     Shape::Dot(x,y,r)=>write!(s,r##"<circle cx="{x}" cy="{y}" r="{r}" fill="#{c}"/>"##),
     Shape::Line(x,y,xx,yy,w)=>write!(s,r##"<path d="M{x} {y} L{xx} {yy}" pathLength="1" stroke="#{c}" stroke-width="{w}" stroke-linecap="round"/>"##),
     Shape::Image{index,alt}=>{let [x,y,w,h]=PHOTO;write!(s,r#"<image x="{x}" y="{y}" width="{w}" height="{h}" aria-label="{}" href="data:image/jpeg;base64,{}"/>"#,xml(alt),B64.encode(&show.media[*index]))},
    }.unwrap();
            }
            s.push_str("</g>");
        }
        write!(
            s,
            "</svg><template>{}</template></section>",
            xml(&slide.notes)
        )
        .unwrap();
    }
    s.push_str(include_str!("player.html"));
    s
}
