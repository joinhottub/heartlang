// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

//! Turns a drawing into pixels.
//!
//! Each pixel gets exactly as much of a shape as the shape covers of it. There is nothing here but adding, multiplying and
//! square roots, which every processor does alike, so the same drawing gives the same bytes everywhere.

use hottub_image_core::RgbaImage;

use crate::svg::{Colour, Drawing, Paint, Point, Shape};

/// How much of each pixel a closed outline covers.
///
/// Every edge notes, in the row it crosses, how much of the height lies to its right; the sum from the left is then the part
/// of each pixel that lies inside.
struct Cover {
    side: usize,
    notes: Vec<f64>,
}

impl Cover {
    fn new(side: usize) -> Cover {
        Cover { side, notes: vec![0.0; (side + 2) * side] }
    }

    fn edge(&mut self, a: Point, b: Point) {
        let (way, top, end) = if a.1 <= b.1 { (1.0, a, b) } else { (-1.0, b, a) };
        let side = self.side as f64;
        let at = |y: f64| if end.1 > top.1 { top.0 + (end.0 - top.0) * ((y - top.1) / (end.1 - top.1)) } else { top.0 };
        let mut y = top.1.max(0.0);
        while y < end.1.min(side) {
            let row = y as usize;
            let next = end.1.min((row + 1) as f64);
            // What sticks out on the left still counts for the whole row, and what sticks out on the right for none of it.
            self.note(row, at(y).clamp(0.0, side), at(next).clamp(0.0, side), way * (next - y));
            y = next;
        }
    }

    fn note(&mut self, row: usize, from: f64, to: f64, height: f64) {
        let row = &mut self.notes[row * (self.side + 2)..][..self.side + 2];
        let (left, right) = (from.min(to), from.max(to));
        let mut x = left;
        loop {
            let cell = x as usize;
            let next = right.min((cell + 1) as f64);
            let part = if right > left { height * (next - x) / (right - left) } else { height };
            let middle = (x + next) / 2.0 - cell as f64;
            row[cell] += part * (1.0 - middle);
            row[cell + 1] += part * middle;
            if next >= right {
                return;
            }
            x = next;
        }
    }

    fn of(rings: &[Vec<Point>], side: usize) -> Vec<f64> {
        let mut cover = Cover::new(side);
        for ring in rings {
            for (n, from) in ring.iter().enumerate() {
                cover.edge(*from, ring[(n + 1) % ring.len()]);
            }
        }
        let mut out = Vec::with_capacity(side * side);
        for row in cover.notes.chunks_exact(side + 2) {
            let mut sum = 0.0;
            out.extend(row[..side].iter().map(|note| {
                sum += note;
                sum.abs().min(1.0)
            }));
        }
        out
    }
}

/// How far a place is from a straight piece, squared.
fn off(here: Point, from: Point, to: Point) -> f64 {
    let way = (to.0 - from.0, to.1 - from.1);
    let long = way.0 * way.0 + way.1 * way.1;
    let t = if long > 0.0 { (((here.0 - from.0) * way.0 + (here.1 - from.1) * way.1) / long).clamp(0.0, 1.0) } else { 0.0 };
    let off = (here.0 - from.0 - t * way.0, here.1 - from.1 - t * way.1);
    off.0 * off.0 + off.1 * off.1
}

/// How much of a pixel a line with round ends and corners covers, by how far the pixel is from it.
fn along(rings: &[Vec<Point>], width: f64, here: Point) -> f64 {
    let pieces = || rings.iter().flat_map(|ring| ring.windows(2));
    let (mut nearest, mut next) = (f64::INFINITY, f64::INFINITY);
    for two in pieces() {
        let far = off(here, two[0], two[1]);
        (nearest, next) = if far < nearest { (far, nearest) } else { (nearest, next.min(far)) };
    }
    let cover = |far: f64| (width / 2.0 + 0.5 - far.sqrt()).clamp(0.0, 1.0);
    if [0.0, 1.0].contains(&cover(nearest)) || cover(next) == 0.0 {
        return cover(nearest);
    }
    // In a corner both pieces cover a part, and neither knows of the other. There the pixel is looked at in 256 places.
    let places = (0..256).filter(|n| {
        let place = (here.0 - 0.5 + (f64::from(n % 16) + 0.5) / 16.0, here.1 - 0.5 + (f64::from(n / 16) + 0.5) / 16.0);
        pieces().any(|two| off(place, two[0], two[1]) <= width * width / 4.0)
    });
    places.count() as f64 / 256.0
}

fn between(stops: &[(f64, Colour)], t: f64) -> Colour {
    let after = stops.iter().position(|(at, _)| *at > t).unwrap_or(stops.len());
    match (after.checked_sub(1).and_then(|n| stops.get(n)), stops.get(after)) {
        (Some((a, from)), Some((b, to))) => std::array::from_fn(|n| from[n] + (to[n] - from[n]) * ((t - a) / (b - a))),
        (Some((_, one)), None) | (None, Some((_, one))) => *one,
        (None, None) => [0.0; 4],
    }
}

/// The colour at a place, given in parts of the shape's box.
fn colour(paint: &Paint, at: Point) -> Colour {
    match paint {
        Paint::Flat(colour) => *colour,
        Paint::Line(from, to, stops) => {
            let way = (to.0 - from.0, to.1 - from.1);
            between(stops, ((at.0 - from.0) * way.0 + (at.1 - from.1) * way.1) / (way.0 * way.0 + way.1 * way.1))
        }
        Paint::Ring(middle, radius, stops) => {
            let off = (at.0 - middle.0, at.1 - middle.1);
            between(stops, (off.0 * off.0 + off.1 * off.1).sqrt() / radius)
        }
    }
}

/// Lays a colour over what is there. Colours here are multiplied by how solid they are.
fn lay(on: &mut Colour, colour: Colour, cover: f64) {
    let solid = colour[3] * cover;
    for (n, part) in on.iter_mut().enumerate() {
        *part = if n == 3 { solid } else { colour[n] * solid } + *part * (1.0 - solid);
    }
}

fn paint(shape: &Shape, side: usize, onto: &mut [Colour]) {
    if let Some(fill) = &shape.fill {
        let all = || shape.rings.iter().flatten();
        let low = all().fold((f64::INFINITY, f64::INFINITY), |low, p| (low.0.min(p.0), low.1.min(p.1)));
        let high = all().fold((f64::NEG_INFINITY, f64::NEG_INFINITY), |high, p| (high.0.max(p.0), high.1.max(p.1)));
        for (n, cover) in Cover::of(&shape.rings, side).into_iter().enumerate().filter(|(_, cover)| *cover > 0.0) {
            let here = ((n % side) as f64 + 0.5, (n / side) as f64 + 0.5);
            lay(&mut onto[n], colour(fill, ((here.0 - low.0) / (high.0 - low.0), (here.1 - low.1) / (high.1 - low.1))), cover);
        }
    }
    if let Some((line, width)) = shape.line {
        for (n, pixel) in onto.iter_mut().enumerate() {
            let cover = along(&shape.rings, width, ((n % side) as f64 + 0.5, (n / side) as f64 + 0.5));
            if cover > 0.0 {
                lay(pixel, line, cover);
            }
        }
    }
}

/// The drawing, so many pixels wide. On a `ground` nothing of it can be seen through.
pub fn draw(drawing: &Drawing, pixels: u32, ground: Option<[u8; 3]>) -> RgbaImage {
    let side = pixels as usize;
    let by = f64::from(pixels) / drawing.side;
    let under = ground.map_or([0.0; 4], |[r, g, b]| [f64::from(r) / 255.0, f64::from(g) / 255.0, f64::from(b) / 255.0, 1.0]);
    let mut canvas = vec![under; side * side];
    for shape in &drawing.shapes {
        let place = |p: &Point| ((p.0 - drawing.corner.0) * by, (p.1 - drawing.corner.1) * by);
        let rings = shape.rings.iter().map(|ring| ring.iter().map(place).collect()).collect();
        paint(&Shape { rings, fill: shape.fill.clone(), line: shape.line.map(|(c, width)| (c, width * by)) }, side, &mut canvas);
    }
    let byte = |part: f64| (part.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    let data = canvas.iter().flat_map(|&[r, g, b, solid]| {
        let clear = byte(solid) == 0;
        let own = |part: f64| if clear { 0 } else { byte(part / solid) };
        [own(r), own(g), own(b), byte(solid)]
    });
    RgbaImage { width: pixels, height: pixels, data: data.collect() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::svg::read;

    fn drawn(inside: &str, pixels: u32) -> RgbaImage {
        draw(&read(&format!(r#"<svg viewBox="0 0 8 8">{inside}</svg>"#)).unwrap(), pixels, None)
    }

    fn at(image: &RgbaImage, x: u32, y: u32) -> [u8; 4] {
        image.get_pixel(x, y).map(|p| [p.r, p.g, p.b, p.a]).unwrap()
    }

    #[test]
    fn a_pixel_gets_as_much_as_is_covered() {
        // Whole pixels are whole, half a pixel is half, and a slope through the middle leaves half on either side.
        let i = drawn(r##"<path fill="#ff0000" d="M1 1H4.5V4H1Z"/>"##, 8);
        assert_eq!([at(&i, 0, 1), at(&i, 1, 1), at(&i, 3, 3), at(&i, 4, 2), at(&i, 5, 2), at(&i, 1, 4)].map(|p| p[3]), [0, 255, 255, 128, 0, 0]);
        let i = drawn(r##"<path fill="#0000ff" d="M0 0L8 8H0Z"/>"##, 8);
        assert_eq!([at(&i, 3, 3), at(&i, 2, 5), at(&i, 5, 2)].map(|p| p[3]), [128, 255, 0]);
        // Whichever way round it was drawn.
        assert_eq!(i, drawn(r##"<path fill="#0000ff" d="M0 0V8H8Z"/>"##, 8));
        // A hole is a ring drawn the other way.
        let i = drawn(r##"<path fill="#00ff00" d="M0 0H8V8H0ZM2 2V6H6V2Z"/>"##, 8);
        assert_eq!([at(&i, 1, 1), at(&i, 4, 4)].map(|p| p[3]), [255, 0]);
    }

    #[test]
    fn a_line_has_its_width_and_round_ends() {
        let i = drawn(r##"<path fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" d="M2 4H6"/>"##, 16);
        assert_eq!([at(&i, 8, 5), at(&i, 8, 6), at(&i, 8, 9), at(&i, 8, 10)].map(|p| p[3]), [0, 255, 255, 0]);
        assert!(at(&i, 2, 7)[3] > 200 && at(&i, 2, 6)[3] < at(&i, 2, 7)[3] && at(&i, 1, 7)[3] == 0);
        // In the corner of an L lies a quarter of a pixel that only both pieces together fill to three.
        let i = drawn(r##"<path fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" d="M2 1V6.5H7"/>"##, 8);
        assert_eq!([at(&i, 2, 4), at(&i, 3, 4), at(&i, 5, 5), at(&i, 2, 5)].map(|p| p[3]), [255, 0, 128, 255]);
        let i = drawn(r##"<path fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" d="M2.5 1V6.5H7"/>"##, 8);
        assert_eq!([at(&i, 3, 3), at(&i, 5, 5), at(&i, 3, 5)].map(|p| p[3]), [128, 128, 191]);
    }

    #[test]
    fn a_gradient_runs_through_the_shape_and_keeps_its_ends() {
        let stops = r##"<stop offset="0%" stop-color="#000000"/><stop offset="100%" stop-color="#ffffff"/>"##;
        let i = drawn(&format!(r##"<linearGradient id="a" x1="0" y1="0" x2="1" y2="0">{stops}</linearGradient><path fill="url(#a)" d="M0 0H8V8H0Z"/>"##), 8);
        assert_eq!([0, 3, 4, 7].map(|x| at(&i, x, 5)[0]), [16, 112, 143, 239]);
        let i = drawn(&format!(r##"<radialGradient id="a" cx="50%" cy="50%" r="25%">{stops}</radialGradient><path fill="url(#a)" d="M0 0H8V8H0Z"/>"##), 8);
        assert!(at(&i, 4, 4)[0] < 100 && at(&i, 0, 0)[0] == 255);
    }

    #[test]
    fn nothing_shows_through_on_a_ground() {
        let d = read(r##"<svg viewBox="0 0 8 8"><path fill="#ffffff" fill-opacity="0.5" d="M0 0H4V8H0Z"/></svg>"##).unwrap();
        let i = draw(&d, 8, Some([0, 0, 100]));
        assert_eq!((at(&i, 1, 1), at(&i, 6, 6)), ([128, 128, 178, 255], [0, 0, 100, 255]));
    }
}
