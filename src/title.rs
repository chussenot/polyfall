//! The title screen: the name, the best score and the keys, over random pieces drifting down
//! the well. One key from here to play.
//!
//! It only draws. `main` reads the keys and owns the music; nothing here touches a game.

use crate::fx::{alpha, ease_out};
use crate::tile::Tile;
use crate::ui::{self, Key, Type};
use crate::{
    random_piece, Piece, Rng, BG, CELL, COLORS, DIM, GUIDE, PANEL, RAIL, RAIL_W, TEXT, VIEW_H, W,
    WELL,
};
use macroquad::prelude::*;

const SPAWN: f32 = 0.9; // seconds between two drifting pieces
const DRIFT: (f32, f32) = (45.0, 80.0); // their speed, view units per second
const FADE_IN: f32 = 0.8; // seconds the name takes to appear

/// A piece drifting down behind the name, `y` view units from the top.
struct Drift {
    piece: Piece,
    y: f32,
    speed: f32,
}

#[derive(Default)]
pub struct Title {
    t: f32,
    since_spawn: f32,
    drifts: Vec<Drift>,
}

impl Title {
    pub fn tick(&mut self, dt: f32) {
        if self.t == 0.0 {
            // the screen opens with the well already in motion, not empty
            for _ in 0..6 {
                self.spawn(rand::gen_range(-4.0 * CELL, VIEW_H - 4.0 * CELL));
            }
        }
        self.t += dt;
        self.since_spawn += dt;
        if self.since_spawn >= SPAWN || self.drifts.is_empty() {
            self.since_spawn = 0.0;
            self.spawn(-5.0 * CELL);
        }
        for d in &mut self.drifts {
            d.y += d.speed * dt;
        }
        self.drifts.retain(|d| d.y < VIEW_H + CELL);
    }

    /// A new random piece in a random column, its top `y` view units down.
    fn spawn(&mut self, y: f32) {
        // decoration, not a game: any shape will do, from the program's own generator
        let mut piece = random_piece(&mut Rng(u64::from(rand::rand())));
        let left = piece.cells.iter().map(|c| c.0).min().unwrap();
        let right = piece.cells.iter().map(|c| c.0).max().unwrap();
        piece.x = rand::gen_range(-left, W - right);
        self.drifts.push(Drift {
            piece,
            y,
            speed: rand::gen_range(DRIFT.0, DRIFT.1),
        });
    }

    pub fn draw(&self, best: u32, muted: bool, ty: &Type) {
        set_camera(&Camera2D::from_display_rect(Rect::new(
            0.0,
            VIEW_H,
            W as f32 * CELL + PANEL,
            -VIEW_H,
        )));
        clear_background(BG);
        let well_w = W as f32 * CELL;
        draw_rectangle(0.0, 0.0, well_w, VIEW_H, WELL);
        draw_rectangle(well_w, 0.0, RAIL_W, VIEW_H, RAIL);
        for x in (0..W).step_by(2) {
            draw_rectangle(x as f32 * CELL, 0.0, CELL, VIEW_H, GUIDE);
        }
        for d in &self.drifts {
            let look = Tile {
                alpha: 0.35,
                ..Tile::falling(d.piece.color)
            };
            for &(cx, cy) in &d.piece.cells {
                let (x, y) = ((d.piece.x + cx) as f32 * CELL, d.y + cy as f32 * CELL);
                look.draw(Rect::new(x + 1.0, y + 1.0, CELL - 2.0, CELL - 2.0));
            }
        }

        // the name, one colour per letter, cycling through the three piece colours
        let shown = ease_out((self.t / FADE_IN).min(1.0));
        let name = "POLYFALL";
        let size = 60u16;
        let width = ty.number_width(name, size);
        let (mut x, y) = ((well_w - width) / 2.0, VIEW_H * 0.38 + 12.0 * (1.0 - shown));
        draw_rectangle(0.0, y - 70.0, well_w, 100.0, alpha(BG, 0.75 * shown));
        let mut one = [0u8; 4];
        for (i, letter) in name.chars().enumerate() {
            let s: &str = letter.encode_utf8(&mut one);
            ty.number(s, x, y, size, alpha(COLORS[i % 3], shown));
            x += ty.number_width(s, size);
        }
        let tag = "random shapes, one well";
        let tw = ty.width(tag, 17);
        ty.text(tag, (well_w - tw) / 2.0, y + 24.0, 17, alpha(DIM, shown));

        // the call to play pulses gently, so the eye finds it
        let pulse = 0.65 + 0.35 * (self.t * 2.4).sin().abs();
        let (cy, a) = (VIEW_H * 0.62, pulse * shown);
        let word = ty.width("play", 22);
        let left = (well_w - (46.0 + 8.0 + word)) / 2.0;
        draw_rectangle(0.0, cy - 26.0, well_w, 40.0, alpha(BG, 0.75 * shown));
        let cap = ty.key(Key::Name("Enter"), left, cy - 16.0, a);
        ty.text("play", left + cap + 8.0, cy, 22, alpha(TEXT, a));

        // the panel: the best score and the keys
        let px = well_w + 20.0;
        ty.caps("BEST", px, 30.0, ui::LABEL, DIM, ui::TRACK);
        ty.number(&best.to_string(), px, 74.0, 46, TEXT);
        let keys = [
            (Key::Name("Enter"), "play"),
            (Key::Name("M"), if muted { "sound on" } else { "mute" }),
            (Key::Name("Esc"), "quit"),
        ];
        for (i, &(key, action)) in keys.iter().enumerate() {
            ty.key_row(&[key], action, px, 581.0 + i as f32 * 25.0, 1.0);
        }
    }
}
