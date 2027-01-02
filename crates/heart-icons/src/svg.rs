// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

//! Reads a drawing: the small part of SVG that Heart's own drawings are made of.
//!
//! Paths, rectangles, flat colours and gradients in parts of a shape's own box. Anything else is refused by name, and never
//! left out in silence: what this tool can't draw, some desktop can't either.

use std::collections::BTreeMap;

pub type Point = (f64, f64);
/// Red, green, blue and how solid it is, each from 0 to 1.
pub type Colour = [f64; 4];

#[derive(Clone, Debug, PartialEq)]
pub enum Paint {
    Flat(Colour),
    /// From one point to another, in parts of the shape's box.
    Line(Point, Point, Vec<(f64, Colour)>),
    /// From a point outward as far as the radius, in parts of the shape's box.
    Ring(Point, f64, Vec<(f64, Colour)>),
}

/// A shape: its outline, what it is filled with, and the line along it with its width.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub rings: Vec<Vec<Point>>,
    pub fill: Option<Paint>,
    pub line: Option<(Colour, f64)>,
}

/// A drawing on a square, and where that square begins and how wide it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    pub corner: Point,
    pub side: f64,
    pub shapes: Vec<Shape>,
}

type Words<'a> = BTreeMap<&'a str, &'a str>;

/// So many straight pieces make a curve. At 1024 pixels that is right to a tenth of a pixel.
const PIECES: u32 = 64;

/// `name="value"` after `name="value"`.
fn words(mut text: &str) -> Result<Words<'_>, String> {
    let mut found = Words::new();
    loop {
        text = text.trim_start();
        if text.is_empty() {
            return Ok(found);
        }
        let (name, rest) = text.split_once("=\"").ok_or_else(|| format!("`{text}` is no name with a value"))?;
        let (value, rest) = rest.split_once('"').ok_or_else(|| format!("{name} has no end"))?;
        found.insert(name.trim(), value);
        text = rest;
    }
}

/// Only these may be said about a thing.
fn only(what: &str, said: &Words<'_>, known: &[&str]) -> Result<(), String> {
    match said.keys().find(|name| !known.contains(name)) {
        Some(name) => Err(format!("<{what}> says {name}, and this tool can't draw that")),
        None => Ok(()),
    }
}

/// A number, or so many percent.
fn number(text: &str) -> Result<f64, String> {
    let (text, whole) = text.trim().strip_suffix('%').map_or((text.trim(), 1.0), |t| (t, 100.0));
    text.parse::<f64>().ok().filter(|n| n.is_finite()).map(|n| n / whole).ok_or_else(|| format!("`{text}` is no number"))
}

fn said(words: &Words<'_>, name: &str, or: f64) -> Result<f64, String> {
    words.get(name).map_or(Ok(or), |text| number(text))
}

/// `#rrggbb`, and how solid it is.
fn colour(text: &str, solid: f64) -> Result<Colour, String> {
    let part = |at: usize| text.strip_prefix('#').filter(|t| t.len() == 6 && t.is_ascii()).and_then(|t| u8::from_str_radix(&t[at..at + 2], 16).ok());
    match (part(0), part(2), part(4)) {
        (Some(r), Some(g), Some(b)) => Ok([f64::from(r) / 255.0, f64::from(g) / 255.0, f64::from(b) / 255.0, solid]),
        _ => Err(format!("`{text}` is no colour like #rrggbb")),
    }
}

/// `translate(x y) scale(n)`, as a factor and a way to go.
fn moved(text: &str) -> Result<(f64, Point), String> {
    let (mut by, mut to) = (1.0, (0.0, 0.0));
    for part in text.split(')').map(str::trim).filter(|p| !p.is_empty()) {
        let (what, numbers) = part.split_once('(').ok_or_else(|| format!("transform `{part}`"))?;
        let n = numbers.split([' ', ',']).filter(|n| !n.is_empty()).map(number).collect::<Result<Vec<_>, _>>()?;
        match (what.trim(), n.as_slice()) {
            ("translate", [x, y]) => to = (to.0 + by * x, to.1 + by * y),
            ("scale", [n]) => by *= n,
            _ => return Err(format!("transform `{part}`: this tool knows translate(x y) and scale(n)")),
        }
    }
    Ok((by, to))
}

/// The outline that `d="…"` tells, in straight pieces.
pub fn outline(d: &str) -> Result<Vec<Vec<Point>>, String> {
    let mut rings: Vec<Vec<Point>> = Vec::new();
    let (mut at, mut start, mut what) = ((0.0, 0.0), (0.0, 0.0), ' ');
    let spaced: String = d.chars().flat_map(|c| if c.is_ascii_alphabetic() { [' ', c, ' '] } else { ['\0', if c == ',' { ' ' } else { c }, '\0'] }).filter(|c| *c != '\0').collect();
    let mut parts = spaced.split_whitespace().peekable();
    while let Some(part) = parts.peek() {
        if let Some(c) = part.chars().next().filter(char::is_ascii_alphabetic) {
            what = c;
            parts.next();
        } else if what == ' ' || what == 'Z' {
            return Err(format!("the path goes on with {part}, and nobody knows how"));
        }
        let mut take = || parts.next().ok_or_else(|| format!("the path ends within {what}")).and_then(number);
        let from = at;
        let mut pair = || Ok::<Point, String>((take()?, take()?));
        let (ends, curve): (Point, Option<[Point; 2]>) = match what {
            'M' => {
                start = pair()?;
                rings.push(vec![start]);
                (at, what) = (start, 'L');
                continue;
            }
            'Z' => {
                at = start;
                continue;
            }
            'L' => (pair()?, None),
            'H' => ((take()?, from.1), None),
            'V' => ((from.0, take()?), None),
            'C' => {
                let (one, two) = (pair()?, pair()?);
                (pair()?, Some([one, two]))
            }
            // A curve with one handle is a curve with two, each a third of the way from it.
            'Q' => {
                let (one, end) = (pair()?, pair()?);
                let near = |p: Point| (p.0 + (one.0 - p.0) * 2.0 / 3.0, p.1 + (one.1 - p.1) * 2.0 / 3.0);
                (end, Some([near(from), near(end)]))
            }
            other => return Err(format!("the path has {other} in it. This tool knows M L H V C Q Z, all in large letters")),
        };
        let ring = rings.last_mut().ok_or("the path doesn't say where it begins")?;
        if let Some([one, two]) = curve {
            for n in 1..PIECES {
                let t = f64::from(n) / f64::from(PIECES);
                let (u, w) = (1.0 - t, [(1.0 - t) * (1.0 - t) * (1.0 - t), 3.0 * (1.0 - t) * (1.0 - t) * t, 3.0 * (1.0 - t) * t * t, t * t * t]);
                debug_assert!(u > 0.0);
                ring.push((
                    w[0] * from.0 + w[1] * one.0 + w[2] * two.0 + w[3] * ends.0,
                    w[0] * from.1 + w[1] * one.1 + w[2] * two.1 + w[3] * ends.1,
                ));
            }
        }
        ring.push(ends);
        at = ends;
    }
    Ok(rings)
}

/// A rectangle with round corners is a path like any other. Four such curves make a circle, right to a part in 3000.
fn rectangle(said_: &Words<'_>) -> Result<Vec<Vec<Point>>, String> {
    let (x, y) = (said(said_, "x", 0.0)?, said(said_, "y", 0.0)?);
    let (w, h) = (said(said_, "width", 0.0)?, said(said_, "height", 0.0)?);
    let r = said(said_, "rx", 0.0)?.min(w / 2.0).min(h / 2.0);
    let k = r * (1.0 - 0.552_284_749_8);
    let (e, s) = (x + w, y + h);
    outline(&format!(
        "M{} {y} H{} C{} {y} {e} {} {e} {} V{} C{e} {} {} {s} {} {s} H{} C{} {s} {x} {} {x} {} V{} C{x} {} {} {y} {} {y} Z",
        x + r, e - r, e - k, y + k, y + r, s - r, s - k, e - k, e - r, x + r, x + k, s - k, s - r, y + r, y + k, x + k, x + r
    ))
}

/// Reads a whole drawing.
pub fn read(text: &str) -> Result<Drawing, String> {
    let mut drawing = Drawing { corner: (0.0, 0.0), side: 0.0, shapes: Vec::new() };
    let mut paints: BTreeMap<&str, Paint> = BTreeMap::new();
    let (mut open, mut groups) = (None::<&str>, vec![(1.0, (0.0, 0.0))]);
    let mut rest = text;
    while let Some((_, after)) = rest.split_once('<') {
        if let Some(note) = after.strip_prefix("!--") {
            rest = note.split_once("-->").ok_or("a note has no end")?.1;
            continue;
        }
        let (tag, after) = after.split_once('>').ok_or("a tag has no end")?;
        rest = after;
        if let Some(name) = tag.strip_prefix('/') {
            match name {
                "linearGradient" | "radialGradient" => open = None,
                "g" => drop(groups.pop()),
                _ => {}
            }
            continue;
        }
        let alone = tag.ends_with('/');
        let tag = tag.trim_end_matches('/');
        let (what, about) = tag.split_once(char::is_whitespace).unwrap_or((tag, ""));
        let w = words(about)?;
        match what {
            "svg" => {
                only(what, &w, &["xmlns", "viewBox", "width", "height", "role", "aria-label"])?;
                let view = w.get("viewBox").ok_or("the drawing has no viewBox")?;
                let view = view.split_whitespace().map(number).collect::<Result<Vec<_>, _>>()?;
                let [x, y, side, tall] = view[..] else { return Err("a viewBox has four numbers".into()) };
                if side <= 0.0 || side != tall {
                    return Err("an icon is a square".into());
                }
                (drawing.corner, drawing.side) = ((x, y), side);
            }
            "defs" => only(what, &w, &[])?,
            "g" => {
                only(what, &w, &["transform"])?;
                let (by, to) = *groups.last().ok_or("a group too many was closed")?;
                let (more, way) = moved(w.get("transform").unwrap_or(&""))?;
                groups.push((by * more, (to.0 + by * way.0, to.1 + by * way.1)));
            }
            "linearGradient" | "radialGradient" => {
                let line = what.starts_with('l');
                only(what, &w, if line { &["id", "x1", "y1", "x2", "y2"] } else { &["id", "cx", "cy", "r"] })?;
                let id = *w.get("id").ok_or("a gradient has no name")?;
                let paint = if line {
                    Paint::Line((said(&w, "x1", 0.0)?, said(&w, "y1", 0.0)?), (said(&w, "x2", 1.0)?, said(&w, "y2", 0.0)?), Vec::new())
                } else {
                    Paint::Ring((said(&w, "cx", 0.5)?, said(&w, "cy", 0.5)?), said(&w, "r", 0.5)?, Vec::new())
                };
                paints.insert(id, paint);
                open = (!alone).then_some(id);
            }
            "stop" => {
                only(what, &w, &["offset", "stop-color", "stop-opacity"])?;
                let stop = (said(&w, "offset", 0.0)?, colour(w.get("stop-color").unwrap_or(&""), said(&w, "stop-opacity", 1.0)?)?);
                match open.and_then(|id| paints.get_mut(id)) {
                    Some(Paint::Line(_, _, stops) | Paint::Ring(_, _, stops)) => stops.push(stop),
                    _ => return Err("a stop stands outside of a gradient".into()),
                }
            }
            "path" | "rect" => {
                let known = ["d", "fill", "fill-opacity", "stroke", "stroke-width", "stroke-linecap", "stroke-linejoin"];
                only(what, &w, if what == "path" { &known } else { &["x", "y", "width", "height", "rx", "fill", "fill-opacity"] })?;
                let rings = if what == "path" { outline(w.get("d").ok_or("a path without a way")?)? } else { rectangle(&w)? };
                let fill = match *w.get("fill").unwrap_or(&"#000000") {
                    "none" => None,
                    text if let Some(id) = text.strip_prefix("url(#").and_then(|t| t.strip_suffix(')')) => {
                        only(what, &w, &["d", "x", "y", "width", "height", "rx", "fill"])?;
                        Some(paints.get(id).cloned().ok_or_else(|| format!("there is no gradient {id}"))?)
                    }
                    text => Some(Paint::Flat(colour(text, said(&w, "fill-opacity", 1.0)?)?)),
                };
                let (by, to) = *groups.last().ok_or("a group too many was closed")?;
                let line = match w.get("stroke") {
                    None => None,
                    Some(_) if w.get("stroke-linecap") != Some(&"round") || w.get("stroke-linejoin") != Some(&"round") => {
                        return Err("a line has round ends and round corners here".into());
                    }
                    Some(text) => Some((colour(text, 1.0)?, by * said(&w, "stroke-width", 1.0)?)),
                };
                let rings = rings.into_iter().map(|ring| ring.into_iter().map(|(x, y)| (to.0 + by * x, to.1 + by * y)).collect()).collect();
                drawing.shapes.push(Shape { rings, fill, line });
            }
            other => return Err(format!("there is a <{other}>, and this tool can't draw that")),
        }
    }
    if drawing.side == 0.0 || drawing.shapes.is_empty() {
        return Err("there is nothing to draw".into());
    }
    Ok(drawing)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(inside: &str) -> Result<Drawing, String> {
        read(&format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8">{inside}</svg>"#))
    }

    #[test]
    fn a_path_is_read_as_it_is_written() {
        assert_eq!(outline("M1 2H3V4L5,6Z").unwrap(), [[(1.0, 2.0), (3.0, 2.0), (3.0, 4.0), (5.0, 6.0)]]);
        // Two pairs after one letter, a minus that needs no space before it is not among what these drawings use.
        assert_eq!(outline("M0 0 L1 1 2 2").unwrap()[0].len(), 3);
        let curve = outline("M0 0C0 8 8 8 8 0").unwrap();
        assert_eq!((curve[0].len(), curve[0][32]), (65, (4.0, 6.0)));
        for wrong in ["M0", "L1 1", "M0 0 A1 1 0 0 0 2 2", "M0 0 l1 1", "M0 0 Z 3 3"] {
            assert!(outline(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_group_moves_and_scales_what_is_in_it() {
        let d = one(r##"<g transform="translate(2 1) scale(0.5)"><path fill="none" stroke="#ff0000" stroke-width="4" stroke-linecap="round" stroke-linejoin="round" d="M0 0L4 4"/></g>"##).unwrap();
        assert_eq!(d.shapes[0].rings, [[(2.0, 1.0), (4.0, 3.0)]]);
        assert_eq!(d.shapes[0].line, Some(([1.0, 0.0, 0.0, 1.0], 2.0)));
    }

    /// A part that is left out would be an icon that looks right here and wrong elsewhere.
    #[test]
    fn what_it_cannot_draw_it_refuses_by_name() {
        for (inside, name) in [
            ("<circle r=\"3\"/>", "circle"),
            ("<path d=\"M0 0H1\" filter=\"url(#s)\"/>", "filter"),
            ("<path d=\"M0 0H1\" style=\"fill:red\"/>", "style"),
            ("<path d=\"M0 0H1\" fill=\"red\"/>", "red"),
            ("<path d=\"M0 0H1\" fill=\"url(#nowhere)\"/>", "nowhere"),
            ("<g transform=\"rotate(3)\"></g>", "rotate"),
            ("<path d=\"M0 0H1\" stroke=\"#000000\"/>", "round"),
            ("", "nothing"),
        ] {
            let why = one(inside).unwrap_err();
            assert!(why.contains(name), "{inside}: {why}");
        }
    }
}
