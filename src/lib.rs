//! WebAssembly host. The browser provides source bytes and explicitly selected files.
//! Buffers stay owned by Rust. The caller copies the response before the next request.
#![cfg(target_arch = "wasm32")]
mod html;
mod model;
mod pdf;
mod pptx;
mod scene;

use anyhow::{Context, Result, ensure};
use std::{cell::RefCell, collections::BTreeMap, path::Path};

#[derive(Default)]
struct Io {
    bytes: Vec<u8>,
    assets: BTreeMap<String, Vec<u8>>,
}
thread_local! {static IO:RefCell<Io> = RefCell::new(Io::default());}

#[unsafe(no_mangle)]
pub extern "C" fn reserve(n: usize) -> *mut u8 {
    if n > 16_000_000 {
        return std::ptr::null_mut();
    }
    IO.with_borrow_mut(|io| {
        io.bytes.resize(n, 0);
        io.bytes.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn attach(name_len: usize) -> bool {
    IO.with_borrow_mut(|io| {
        if name_len > io.bytes.len() || io.assets.len() >= 32 {
            return false;
        }
        let Ok(key) = String::from_utf8(io.bytes[..name_len].to_vec()) else {
            return false;
        };
        io.assets.insert(key, io.bytes.split_off(name_len));
        true
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn clear_assets() {
    IO.with_borrow_mut(|io| io.assets.clear())
}

fn image_bytes(_: &Path, name: &str) -> Result<Vec<u8>> {
    IO.with_borrow(|io| io.assets.get(name).cloned())
        .with_context(|| format!("add image {name} to preview this cover"))
}
fn compile(raw: &[u8], md: bool, target: u8, mode: u8, omit: bool) -> Result<Vec<u8>> {
    let path = if md { "deck.md" } else { "deck.json" };
    let deck = model::parse(Path::new(path), std::str::from_utf8(raw)?)?;
    ensure!(
        deck.brand.is_none(),
        "a brand file needs the command line, remove brand to preview"
    );
    let mut show = scene::layout(deck, Path::new("."), None)?;
    if omit {
        for slide in &mut show.slides {
            slide.notes.clear()
        }
    }
    ensure!(target < 3 && mode < 3, "invalid output option");
    match target {
        0 => Ok(html::render(&show, mode != 2).into_bytes()),
        1 => pptx::render(&show, mode != 2),
        _ => pdf::render(&show, mode == 1),
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn build(md: bool, target: u8, mode: u8, omit: bool) -> i32 {
    let input = IO.with_borrow_mut(|io| std::mem::take(&mut io.bytes));
    let (sign, output) = match compile(&input, md, target, mode, omit) {
        Ok(v) => (1, v),
        Err(e) => (-1, format!("{e:#}").into_bytes()),
    };
    let len = output.len() as i32;
    IO.with_borrow_mut(|io| io.bytes = output);
    len * sign
}
#[unsafe(no_mangle)]
pub extern "C" fn response() -> *const u8 {
    IO.with_borrow(|io| io.bytes.as_ptr())
}
