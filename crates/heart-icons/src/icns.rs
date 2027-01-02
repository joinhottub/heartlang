// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

//! Apple's file of icons: one picture after another, each with four letters that say which it is.
//!
//! It is what Apple's own `iconutil` writes. Here it needs no Mac.

use hottub_image_core::{RgbaImage, encode_png_rgba};

/// The pictures, by Apple's letters, and how many pixels each is wide. Where a Mac with a sharp screen shows 16 points it
/// takes `ic11`, which has 32 pixels. There is one more size, 512 points, as heavy as all of these together: Finder shows a
/// text that large as its first lines and not as an icon.
pub const KINDS: [(&[u8; 4], u32); 8] =
    [(b"ic04", 16), (b"ic11", 32), (b"ic05", 32), (b"ic12", 64), (b"ic07", 128), (b"ic13", 256), (b"ic08", 256), (b"ic14", 512)];

/// The same byte again and again as its number and the byte, and what differs as it is.
fn packed(bytes: &[u8]) -> Vec<u8> {
    let run = |from: usize| bytes[from..].iter().take(130).take_while(|b| **b == bytes[from]).count();
    let (mut out, mut at) = (Vec::new(), 0);
    while at < bytes.len() {
        let same = run(at);
        if same >= 3 {
            out.extend([(same + 125) as u8, bytes[at]]);
            at += same;
            continue;
        }
        let start = at;
        while at < bytes.len() && at - start < 128 && run(at) < 3 {
            at += 1;
        }
        out.push((at - start - 1) as u8);
        out.extend_from_slice(&bytes[start..at]);
    }
    out
}

/// The two smallest are not PNG: first how solid every pixel is, then all the red, the green and the blue, each multiplied by
/// how solid it is.
fn argb(image: &RgbaImage) -> Vec<u8> {
    let plane = |n: usize| {
        let part = |p: &[u8; 4]| if n == 3 { p[3] } else { ((u32::from(p[n]) * u32::from(p[3]) + 127) / 255) as u8 };
        packed(&image.data.as_chunks().0.iter().map(part).collect::<Vec<_>>())
    };
    [b"ARGB".to_vec(), plane(3), plane(0), plane(1), plane(2)].concat()
}

/// The file, from a picture for every number of pixels.
pub fn file(picture: impl Fn(u32) -> Result<RgbaImage, String>) -> Result<Vec<u8>, String> {
    let mut body = Vec::new();
    for (letters, pixels) in KINDS {
        let image = picture(pixels)?;
        let bytes = if [b"ic04", b"ic05"].contains(&letters) { argb(&image) } else { encode_png_rgba(&image).map_err(|e| format!("{e:?}"))? };
        body.extend_from_slice(letters);
        body.extend_from_slice(&(bytes.len() as u32 + 8).to_be_bytes());
        body.extend(bytes);
    }
    Ok([b"icns".as_slice(), &(body.len() as u32 + 8).to_be_bytes(), &body].concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unpacked(mut from: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        while let [n, rest @ ..] = from {
            let n = usize::from(*n);
            from = if n < 128 {
                out.extend_from_slice(&rest[..=n]);
                &rest[n + 1..]
            } else {
                out.extend(std::iter::repeat_n(rest[0], n - 125));
                &rest[1..]
            };
        }
        out
    }

    #[test]
    fn what_is_packed_comes_out_again() {
        let mixed: Vec<u8> = (0..700u32).map(|n| if n % 200 < 150 { 7 } else { (n * 37 % 251) as u8 }).collect();
        for bytes in [vec![], vec![1], vec![1, 1], vec![1, 1, 1], vec![1, 2, 2, 2, 3], vec![9; 131], vec![9; 1000], (0..=255).collect(), mixed] {
            assert_eq!(unpacked(&packed(&bytes)), bytes);
        }
        assert_eq!(packed(&[5; 256]), [255, 5, 251, 5]);
    }

    /// `iconutil` takes a colour that is not multiplied for a brighter one, and edges get a white rim.
    #[test]
    fn colours_are_multiplied_by_how_solid_they_are() {
        let image = RgbaImage { width: 2, height: 1, data: vec![200, 100, 50, 51, 226, 70, 43, 255] };
        assert_eq!(argb(&image), [b"ARGB".as_slice(), &[1, 51, 255], &[1, 40, 226], &[1, 20, 70], &[1, 10, 43]].concat());
    }

    #[test]
    fn every_picture_says_how_long_it_is() {
        let file = file(|pixels| Ok(RgbaImage { width: pixels, height: pixels, data: vec![255; (pixels * pixels * 4) as usize] })).unwrap();
        let long = |at: usize| u32::from_be_bytes(file[at..at + 4].try_into().unwrap()) as usize;
        assert_eq!((&file[..4], long(4)), (b"icns".as_slice(), file.len()));
        let (mut at, mut found) = (8, Vec::new());
        while at < file.len() {
            found.push(file[at..at + 4].to_vec());
            at += long(at + 4);
        }
        assert_eq!((at, found), (file.len(), KINDS.map(|(letters, _)| letters.to_vec()).to_vec()));
    }
}
