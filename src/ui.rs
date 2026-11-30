//! Type and the small parts of the interface built from it: tracked capitals for labels,
//! numbers whose digits do not jump as they change, and key caps.
//!
//! One typeface, Barlow, in two weights, compiled into the binary (`assets/fonts`, SIL Open
//! Font Licence). It only draws: nothing here knows about the game.

use crate::{DIM, RAIL, TEXT, WELL};
use macroquad::prelude::*;

pub const LABEL: u16 = 13; // capitals: SCORE, NEXT, a heading
pub const BODY: u16 = 15; // what a key does
pub const TRACK: f32 = 1.5; // view units between the capitals of a label

/// What a key cap shows: its name, or an arrow drawn as a triangle.
#[derive(Clone, Copy)]
pub enum Key {
    Name(&'static str),
    Left,
    Right,
    Up,
    Down,
}

pub struct Type {
    medium: Font,
    bold: Font,
}

impl Type {
    pub fn load() -> Self {
        let font = |bytes: &[u8]| {
            load_ttf_font_from_bytes(bytes)
                .expect("the font compiled into the binary is a valid TTF")
        };
        Type {
            medium: font(include_bytes!("../assets/fonts/Barlow-Medium.ttf")),
            bold: font(include_bytes!("../assets/fonts/Barlow-SemiBold.ttf")),
        }
    }

    fn draw(&self, font: &Font, s: &str, x: f32, y: f32, size: u16, color: Color) {
        let params = TextParams {
            font: Some(font),
            font_size: size,
            color,
            ..Default::default()
        };
        draw_text_ex(s, x, y, params);
    }

    /// Plain text; `y` is the baseline.
    pub fn text(&self, s: &str, x: f32, y: f32, size: u16, color: Color) {
        self.draw(&self.medium, s, x, y, size, color);
    }

    pub fn width(&self, s: &str, size: u16) -> f32 {
        measure_text(s, Some(&self.medium), size, 1.0).width
    }

    /// Capitals set apart by `track` units, drawn letter by letter. Returns the width.
    pub fn caps(&self, s: &str, x: f32, y: f32, size: u16, color: Color, track: f32) -> f32 {
        let mut at = x;
        let mut letter = [0u8; 4];
        for c in s.chars() {
            let c: &str = c.encode_utf8(&mut letter);
            self.draw(&self.medium, c, at, y, size, color);
            at += measure_text(c, Some(&self.medium), size, 1.0).width + track;
        }
        at - track - x
    }

    pub fn caps_width(&self, s: &str, size: u16, track: f32) -> f32 {
        let mut letter = [0u8; 4];
        let letters: f32 = s
            .chars()
            .map(|c| measure_text(c.encode_utf8(&mut letter), Some(&self.medium), size, 1.0).width)
            .sum();
        letters + track * s.chars().count().saturating_sub(1) as f32
    }

    /// A number in the heavier weight, each digit centred in a slot as wide as a zero, so a
    /// score that counts up does not shiver. Other characters take their own width.
    pub fn number(&self, s: &str, x: f32, y: f32, size: u16, color: Color) {
        let slot = measure_text("0", Some(&self.bold), size, 1.0).width;
        let mut at = x;
        let mut one = [0u8; 4];
        for c in s.chars() {
            let digit = c.is_ascii_digit();
            let c: &str = c.encode_utf8(&mut one);
            let w = measure_text(c, Some(&self.bold), size, 1.0).width;
            let step = if digit { slot } else { w };
            self.draw(&self.bold, c, at + (step - w) / 2.0, y, size, color);
            at += step;
        }
    }

    pub fn number_width(&self, s: &str, size: u16) -> f32 {
        let slot = measure_text("0", Some(&self.bold), size, 1.0).width;
        let mut one = [0u8; 4];
        s.chars()
            .map(|c| {
                if c.is_ascii_digit() {
                    slot
                } else {
                    measure_text(c.encode_utf8(&mut one), Some(&self.bold), size, 1.0).width
                }
            })
            .sum()
    }

    fn key_width(&self, key: Key) -> f32 {
        match key {
            Key::Name(name) => (self.width(name, LABEL) + 12.0).max(20.0),
            _ => 20.0,
        }
    }

    /// Keys and what they do, side by side on one line centred on `cx`: the foot of a card.
    pub fn key_line(&self, items: &[(Key, &str)], cx: f32, y: f32, a: f32) {
        const GAP: f32 = 6.0; // a cap to its action
        const APART: f32 = 18.0; // one pair to the next
        let total: f32 = items
            .iter()
            .map(|&(key, action)| self.key_width(key) + GAP + self.width(action, BODY))
            .sum::<f32>()
            + APART * items.len().saturating_sub(1) as f32;
        let mut at = cx - total / 2.0;
        let ink = Color::new(DIM.r, DIM.g, DIM.b, a);
        for &(key, action) in items {
            at += self.key(key, at, y, a) + GAP;
            self.text(action, at, y + 15.0, BODY, ink);
            at += self.width(action, BODY) + APART;
        }
    }

    /// A key cap, 20 units high, its top-left corner at `(x, y)`, at opacity `a`. Returns its
    /// width.
    pub fn key(&self, key: Key, x: f32, y: f32, a: f32) -> f32 {
        let w = self.key_width(key);
        let fade = |c: Color| Color::new(c.r, c.g, c.b, c.a * a);
        draw_rectangle(x, y, w, 20.0, fade(WELL));
        draw_rectangle_lines(x, y, w, 20.0, 2.0, fade(RAIL));
        let (cx, cy) = (x + w / 2.0, y + 10.0);
        let ink = fade(TEXT);
        match key {
            Key::Name(name) => self.text(
                name,
                x + (w - self.width(name, LABEL)) / 2.0,
                y + 14.5,
                LABEL,
                ink,
            ),
            Key::Left => draw_triangle(
                vec2(cx - 4.0, cy),
                vec2(cx + 3.0, cy - 4.5),
                vec2(cx + 3.0, cy + 4.5),
                ink,
            ),
            Key::Right => draw_triangle(
                vec2(cx + 4.0, cy),
                vec2(cx - 3.0, cy - 4.5),
                vec2(cx - 3.0, cy + 4.5),
                ink,
            ),
            Key::Up => draw_triangle(
                vec2(cx, cy - 4.0),
                vec2(cx - 4.5, cy + 3.0),
                vec2(cx + 4.5, cy + 3.0),
                ink,
            ),
            Key::Down => draw_triangle(
                vec2(cx, cy + 4.0),
                vec2(cx - 4.5, cy - 3.0),
                vec2(cx + 4.5, cy - 3.0),
                ink,
            ),
        }
        w
    }

    /// A row of the key list: its caps from `x`, and what they do at `x + 76`. `y` is the top.
    pub fn key_row(&self, keys: &[Key], action: &str, x: f32, y: f32, a: f32) {
        let mut at = x;
        for &key in keys {
            at += self.key(key, at, y, a) + 4.0;
        }
        let ink = Color::new(DIM.r, DIM.g, DIM.b, a);
        self.text(action, (x + 76.0).max(at + 4.0), y + 15.0, BODY, ink);
    }
}
