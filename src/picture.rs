//! `elements --png`: the table as a picture, for a web page or a card.
//! The terminal shows the table as coloured letters; a file has no
//! terminal, so the tiles, their symbols and a card in the gap over the
//! transition metals are painted here, with a small pixel font.

use crate::data::Element;
use crate::{cat_rgb, shade, wrap_words, Part};

/// Pixels in one character cell, as earth and universe draw theirs:
/// 160 × 45 cells make a 1600 × 900 picture, 16:9.
const CELL: (u16, u16) = (10, 20);
/// Letters on a lit tile.
const INK: (u8, u8, u8) = (16, 16, 20);
const PALE: (u8, u8, u8) = (235, 235, 240);
const GREY: (u8, u8, u8) = (150, 150, 160);

/// "160x45" as columns and rows; earth's 120x50 when it is not given.
pub fn cells(s: Option<&str>) -> (u16, u16) {
    s.and_then(|s| {
        let (a, b) = s.split_once('x')?;
        Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
    })
    .filter(|&(c, r): &(u16, u16)| c > 0 && r > 0)
    .unwrap_or((120, 50))
}

/// The table with `sel` lit, or every element of `lit`, as a PNG of
/// `cols` × `rows` cells.
pub fn png(els: &[Element], sel: usize, lit: Option<Part>, cols: u16, rows: u16) -> Vec<u8> {
    let mut cv = glow::Canvas::with_cell(cols, rows, CELL);
    let (w, h) = (cv.w as f64, cv.h as f64);
    let m = (w.min(h) / 40.0).round();
    // 18 groups across; 8 periods, a small gap, then the rows below.
    let (px, py) = ((w - 2.0 * m) / 18.0, (h - 2.0 * m) / 11.4);
    let gap = (px.min(py) / 16.0).round().max(1.0);
    let (tw, th) = (px - gap, py - gap);
    // One size for every symbol, the three-letter ones included.
    let k = ((th * 0.5 / 7.0).min(tw * 0.85 / 17.0) as usize).max(1);
    for (i, e) in els.iter().enumerate() {
        let on = lit.map_or(i == sel, |p| p.holds(e));
        let rgb = cat_rgb(&e.category);
        let row = (e.ypos.max(1) - 1) as f64 + if e.ypos > 8 { 0.4 } else { 0.0 };
        let (x, y) = (m + (e.xpos.max(1) - 1) as f64 * px, m + row * py);
        rect(&mut cv, x, y, tw, th, if on { rgb } else { shade(rgb, 0.22) });
        let ink = if on { INK } else { shade(rgb, 0.8) };
        let sx = x + (tw - width(&e.symbol, k)) / 2.0;
        text(&mut cv, sx, y + (th - 7.0 * k as f64) / 2.0, &e.symbol, k, ink);
    }
    // The card, in the gap over groups 3 to 12 in periods 1 to 3.
    let (x0, y0, cw, ch) = (m + 2.0 * px + gap, m, 10.0 * px - 3.0 * gap, 3.0 * py - gap);
    match lit {
        Some(p) => {
            let n = els.iter().filter(|e| p.holds(e)).count();
            let rgb = match p {
                Part::Cat(_) => els.iter().find(|e| p.holds(e)).map_or(PALE, |e| cat_rgb(&e.category)),
                _ => PALE,
            };
            let name = capital(&p.name());
            let k1 = fit(&name, cw, ch * 0.3 / 7.0);
            let y = y0 + ch * 0.12;
            text(&mut cv, x0, y, &name, k1, rgb);
            let sub = format!("{n} elements");
            text(&mut cv, x0, y + 11.0 * k1 as f64, &sub, fit(&sub, cw, k1 as f64 * 0.55), GREY);
        }
        None => {
            let e = &els[sel];
            let rgb = cat_rgb(&e.category);
            // The symbol takes up to half the card; the words get the rest.
            let big = fit(&e.symbol, cw * 0.5, ch * 0.8 / 7.0);
            let y = y0 + (ch - 7.0 * big as f64) / 2.0;
            text(&mut cv, x0, y, &e.symbol, big, rgb);
            let x1 = x0 + width(&e.symbol, big) + 2.0 * big as f64;
            let aw = x0 + cw - x1;
            let k1 = fit(&e.name, aw, ch * 0.2 / 7.0);
            text(&mut cv, x1, y, &e.number.to_string(), k1, GREY);
            text(&mut cv, x1, y + 11.0 * k1 as f64, &e.name, k1, PALE);
            // A long category takes two lines before it gets smaller.
            let lines = |k: usize| wrap_words(&e.category, ((aw / k as f64 + 1.0) / 6.0) as usize);
            let k2 = (1..=((k1 as f64 * 0.6) as usize).max(1)).rev().find(|&k| lines(k).len() <= 2).unwrap_or(1);
            for (j, line) in lines(k2).iter().take(2).enumerate() {
                text(&mut cv, x1, y + 22.0 * k1 as f64 + (j * 10 * k2) as f64, line, k2, rgb);
            }
        }
    }
    cv.png()
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// The largest scale up to `want` at which `s` fits in `room` pixels.
fn fit(s: &str, room: f64, want: f64) -> usize {
    let per = width(s, 1).max(1.0);
    (want.min(room / per) as usize).max(1)
}

fn rect(cv: &mut glow::Canvas, x: f64, y: f64, w: f64, h: f64, rgb: (u8, u8, u8)) {
    for py in y.round() as usize..(y + h).round() as usize {
        for px in x.round() as usize..(x + w).round() as usize {
            cv.put(px, py, rgb);
        }
    }
}

/// Width in pixels of `s` at scale `k`: five dots and a space a letter.
fn width(s: &str, k: usize) -> f64 {
    ((s.chars().count() * 6).saturating_sub(1) * k) as f64
}

/// `s` with its top left at (`x`, `y`), each dot `k` pixels square.
fn text(cv: &mut glow::Canvas, x: f64, y: f64, s: &str, k: usize, rgb: (u8, u8, u8)) {
    let (mut x, y) = (x.round().max(0.0) as usize, y.round().max(0.0) as usize);
    for c in s.chars() {
        for (r, bits) in glyph(c).iter().enumerate() {
            for col in 0..5 {
                if bits & (0x10 >> col) != 0 {
                    for dy in 0..k {
                        for dx in 0..k {
                            cv.put(x + col * k + dx, y + r * k + dy, rgb);
                        }
                    }
                }
            }
        }
        x += 6 * k;
    }
}

/// A 5 × 7 letter, five bits a row with the high bit at the left, and
/// two rows below the line for the tails of g, j, p, q and y.
fn glyph(c: char) -> [u8; 9] {
    match c {
        'A' => [0x0E, 0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0, 0],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E, 0, 0],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E, 0, 0],
        'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C, 0, 0],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F, 0, 0],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10, 0, 0],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F, 0, 0],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11, 0, 0],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E, 0, 0],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C, 0, 0],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11, 0, 0],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F, 0, 0],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11, 0, 0],
        'N' => [0x11, 0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0, 0],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E, 0, 0],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10, 0, 0],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D, 0, 0],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11, 0, 0],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E, 0, 0],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0, 0],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E, 0, 0],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04, 0, 0],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0A, 0, 0],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11, 0, 0],
        'Y' => [0x11, 0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0, 0],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F, 0, 0],
        'a' => [0, 0, 0x0E, 0x01, 0x0F, 0x11, 0x0F, 0, 0],
        'b' => [0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x1E, 0, 0],
        'c' => [0, 0, 0x0E, 0x10, 0x10, 0x11, 0x0E, 0, 0],
        'd' => [0x01, 0x01, 0x0D, 0x13, 0x11, 0x11, 0x0F, 0, 0],
        'e' => [0, 0, 0x0E, 0x11, 0x1F, 0x10, 0x0E, 0, 0],
        'f' => [0x06, 0x09, 0x08, 0x1C, 0x08, 0x08, 0x08, 0, 0],
        'g' => [0, 0, 0x0F, 0x11, 0x11, 0x11, 0x0F, 0x01, 0x0E],
        'h' => [0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x11, 0, 0],
        'i' => [0x04, 0, 0x0C, 0x04, 0x04, 0x04, 0x0E, 0, 0],
        'j' => [0x02, 0, 0x06, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
        'k' => [0x10, 0x10, 0x12, 0x14, 0x18, 0x14, 0x12, 0, 0],
        'l' => [0x0C, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E, 0, 0],
        'm' => [0, 0, 0x1A, 0x15, 0x15, 0x11, 0x11, 0, 0],
        'n' => [0, 0, 0x16, 0x19, 0x11, 0x11, 0x11, 0, 0],
        'o' => [0, 0, 0x0E, 0x11, 0x11, 0x11, 0x0E, 0, 0],
        'p' => [0, 0, 0x1E, 0x11, 0x11, 0x11, 0x1E, 0x10, 0x10],
        'q' => [0, 0, 0x0F, 0x11, 0x11, 0x11, 0x0F, 0x01, 0x01],
        'r' => [0, 0, 0x16, 0x19, 0x10, 0x10, 0x10, 0, 0],
        's' => [0, 0, 0x0F, 0x10, 0x0E, 0x01, 0x1E, 0, 0],
        't' => [0x08, 0x08, 0x1C, 0x08, 0x08, 0x09, 0x06, 0, 0],
        'u' => [0, 0, 0x11, 0x11, 0x11, 0x13, 0x0D, 0, 0],
        'v' => [0, 0, 0x11, 0x11, 0x11, 0x0A, 0x04, 0, 0],
        'w' => [0, 0, 0x11, 0x11, 0x15, 0x15, 0x0A, 0, 0],
        'x' => [0, 0, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0, 0],
        'y' => [0, 0, 0x11, 0x11, 0x11, 0x11, 0x0F, 0x01, 0x0E],
        'z' => [0, 0, 0x1F, 0x02, 0x04, 0x08, 0x1F, 0, 0],
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E, 0, 0],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E, 0, 0],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F, 0, 0],
        '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E, 0, 0],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02, 0, 0],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E, 0, 0],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E, 0, 0],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08, 0, 0],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E, 0, 0],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C, 0, 0],
        '-' => [0, 0, 0, 0, 0x0E, 0, 0, 0, 0],
        '.' => [0, 0, 0, 0, 0, 0x0C, 0x0C, 0, 0],
        ',' => [0, 0, 0, 0, 0, 0x0C, 0x0C, 0x04, 0x08],
        '<' => [0, 0, 0x02, 0x04, 0x08, 0x04, 0x02, 0, 0],
        'γ' => [0, 0, 0x11, 0x11, 0x0A, 0x0A, 0x04, 0x0A, 0x04],
        'μ' => [0, 0, 0x11, 0x11, 0x11, 0x13, 0x1D, 0x10, 0x10],
        'ν' => [0, 0, 0x11, 0x11, 0x11, 0x0A, 0x04, 0, 0],
        'τ' => [0, 0, 0x1F, 0x04, 0x04, 0x05, 0x02, 0, 0],
        _ => [0; 9],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_and_digit_has_a_glyph() {
        for c in ('A'..='Z').chain('a'..='z').chain('0'..='9').chain("-.,".chars()) {
            assert_ne!(glyph(c), [0; 9], "no glyph for {c}");
        }
    }

    #[test]
    fn sizes_read_and_fall_back() {
        assert_eq!(cells(Some("160x45")), (160, 45));
        assert_eq!(cells(Some("0x45")), (120, 50));
        assert_eq!(cells(Some("wide")), (120, 50));
        assert_eq!(cells(None), (120, 50));
    }

    #[test]
    fn a_word_fits_its_room() {
        assert_eq!(fit("Fe", 1000.0, 8.0), 8);
        assert!(width("Rutherfordium", fit("Rutherfordium", 300.0, 8.0)) <= 300.0);
    }
}
