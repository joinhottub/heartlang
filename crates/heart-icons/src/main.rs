// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

#![forbid(unsafe_code)]

//! Heart's icons, made from the drawings in `assets/`:
//!
//! ```text
//! heart-icons         writes the files again
//! heart-icons check   are the files made from the drawings that are here?
//! ```
//!
//! The drawings are `assets/brand/heart-mark.svg`, the heart that stands for Heart, `assets/brand/heart-favicon.svg` for a
//! browser's tab, and `assets/icon/heart-file*.svg`, a page with that heart on it for files that end in `.heart`. 32 and 16
//! pixels have drawings of their own: a large one made small is only a smear.
//!
//! It needs no Mac and no drawing program, and the same drawings always give the same bytes.

mod draw;
mod icns;
mod svg;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use hottub_image_core::{Rgba, RgbaImage, encode_ico, encode_png_rgb, encode_png_rgba};
use svg::Drawing;

/// What a browser's tab may ask for, on plain and on sharp screens; 22 and 44 are Harmonic's.
const TAB: [u32; 6] = [16, 22, 32, 44, 48, 64];
/// The sizes that a Linux desktop gets as pictures. All others it draws itself, from `heart-file.svg`.
const LINUX: [u32; 4] = [16, 32, 48, 128];
/// The colour behind the mark. Phones and networks cut the corners themselves, so there it goes to the edge.
const GROUND: [u8; 3] = [0x10, 0x11, 0x14];

type Made = (String, Vec<u8>);

fn drawing(root: &Path, name: &str) -> Result<Drawing, String> {
    let text = fs::read_to_string(root.join(name)).map_err(|e| format!("{name}: {e}"))?;
    svg::read(&text).map_err(|why| format!("{name}: {why}"))
}

fn png(image: &RgbaImage) -> Result<Vec<u8>, String> {
    encode_png_rgba(image).map_err(|e| format!("{e:?}"))
}

/// A picture that nothing shows through, and that says so.
fn solid(mark: &Drawing, pixels: u32) -> Result<Vec<u8>, String> {
    encode_png_rgb(pixels, pixels, &draw::draw(mark, pixels, Some(GROUND)).to_rgb_bytes(Rgba::BLACK)).map_err(|e| format!("{e:?}"))
}

/// Every file, by its name from the root of the repository.
fn made(root: &Path) -> Result<Vec<Made>, String> {
    let [large, middle, small] = ["", "-32", "-16"].map(|size| drawing(root, &format!("assets/icon/heart-file{size}.svg")));
    let (large, middle, small) = (large?, middle?, small?);
    let page = |pixels: u32| Ok(draw::draw(if pixels <= 16 { &small } else if pixels <= 32 { &middle } else { &large }, pixels, None));
    let (mark, tab) = (drawing(root, "assets/brand/heart-mark.svg")?, drawing(root, "assets/brand/heart-favicon.svg")?);

    let mut files = vec![("assets/icon/heart-file.icns".to_string(), icns::file(page)?)];
    for pixels in LINUX {
        files.push((format!("assets/icon/heart-file-{pixels}.png"), png(&page(pixels)?)?));
    }
    let tabs = TAB.map(|pixels| draw::draw(&tab, pixels, None));
    files.push(("assets/brand/favicon.ico".into(), encode_ico(&tabs).map_err(|e| format!("{e:?}"))?));
    files.push(("assets/brand/apple-touch-icon.png".into(), solid(&mark, 180)?));
    files.push(("assets/brand/heart-avatar.png".into(), solid(&mark, 1024)?));
    Ok(files)
}

/// The project is where you stand, if it is one: a tool built on another computer would look for it over there.
fn root() -> PathBuf {
    let built = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if Path::new("assets/icon/heart-file.svg").is_file() { ".".into() } else { built }
}

/// The files that are not what the drawings give.
fn others(root: &Path) -> Result<Vec<String>, String> {
    Ok(made(root)?.into_iter().filter(|(name, bytes)| fs::read(root.join(name)).ok().as_ref() != Some(bytes)).map(|(name, _)| name).collect())
}

fn work(args: &[String]) -> Result<(), String> {
    let root = root();
    match args {
        [] => {
            for (name, bytes) in made(&root)? {
                fs::write(root.join(&name), &bytes).map_err(|e| format!("{name}: {e}"))?;
                println!("{name}: {} bytes", bytes.len());
            }
            Ok(())
        }
        [what] if what == "check" => match others(&root)?.as_slice() {
            [] => {
                println!("the icons are made from the drawings that are here");
                Ok(())
            }
            others => Err(format!("not made from the drawings that are here: {}\n`cargo run -p heart-icons` makes them again", others.join(", "))),
        },
        _ => Err("usage: heart-icons [check]".into()),
    }
}

fn main() -> ExitCode {
    match work(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("heart-icons: {why}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn here() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// Whoever changes a drawing makes the files again, or this says so.
    #[test]
    fn the_files_are_made_from_the_drawings_that_are_here() {
        assert_eq!(others(&here()).unwrap(), Vec::<String>::new(), "`cargo run -p heart-icons` makes them again");
    }

    /// There is one heart. Where there is room for it, it is the very same one.
    #[test]
    fn every_large_drawing_has_the_heart_of_the_mark() {
        let text = |name: &str| fs::read_to_string(here().join(name)).unwrap();
        let mark = text("assets/brand/heart-mark.svg");
        let heart = mark.split("d=\"").find(|d| d.starts_with("M128 206")).and_then(|d| d.split('"').next()).expect("the heart of the mark");
        for name in ["assets/icon/heart-file.svg", "editors/textmate/icons/heart.svg"] {
            assert!(text(name).contains(heart), "{name}");
        }
    }

    /// At 16 pixels the notch is what makes it a heart.
    #[test]
    fn the_smallest_heart_still_has_its_notch() {
        let page = draw::draw(&drawing(&here(), "assets/icon/heart-file-16.svg").unwrap(), 16, None);
        let red = |x, y| page.get_pixel(x, y).is_some_and(|p| (p.r, p.g, p.b, p.a) == (0xe2, 0x46, 0x2b, 255));
        let rows: Vec<String> = (6..13).map(|y| (4..12).map(|x| if red(x, y) { '#' } else { '.' }).collect()).collect();
        assert_eq!(rows, [".##..##.", "########", "########", "########", ".######.", "..####..", "...##..."]);
    }
}
