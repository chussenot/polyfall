//! The title screen: the name, the best score and the keys, over random pieces drifting down
//! the well. One key from here to play.
//!
//! It only draws. `main` reads the keys and owns the music; nothing here touches a game.

use crate::fx::{alpha, ease_out};
use crate::tile::Tile;
use crate::ui::{self, Key, Type};
use crate::{
    random_piece, Piece, Rng, BG, CELL, DIM, GUIDE, LINE, PANEL, RAIL, RAIL_W, TEXT, VIEW_H, W,
    WELL,
};
use macroquad::prelude::*;

const SPAWN: f32 = 0.9; // seconds between two drifting pieces
const DRIFT: (f32, f32) = (45.0, 80.0); // their speed, view units per second
const BAND_Y: f32 = 184.0; // the band that holds the name: its top, and its height
const BAND_H: f32 = 134.0;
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
    /// With less motion (`still`) the pieces stand where they are and no new one comes in.
    pub fn tick(&mut self, dt: f32, still: bool) {
        if self.t == 0.0 {
            // the screen opens with the well already in motion, not empty
            for _ in 0..6 {
                self.spawn(rand::gen_range(-4.0 * CELL, VIEW_H - 4.0 * CELL));
            }
        }
        self.t += dt;
        if still {
            return;
        }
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

    pub fn draw(&self, best: u32, muted: bool, still: bool, ty: &Type) {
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

        // a band across the well holds the name, so no drifting piece is read through it
        let shown = ease_out((self.t / FADE_IN).min(1.0));
        let rise = if still { 0.0 } else { 12.0 };
        let (top, cx) = (BAND_Y + rise * (1.0 - shown), well_w / 2.0);
        draw_rectangle(0.0, top, well_w, BAND_H, alpha(BG, 0.86 * shown));
        draw_rectangle(0.0, top, well_w, 1.0, alpha(LINE, shown));
        draw_rectangle(0.0, top + BAND_H - 1.0, well_w, 1.0, alpha(LINE, shown));
        // the mark: one tile of each size, which is the whole game in three squares
        for (i, color) in (1..=3u8).enumerate() {
            let look = Tile {
                alpha: shown,
                ..Tile::falling(color)
            };
            look.draw(Rect::new(
                cx - 34.0 + i as f32 * 24.0,
                top + 16.0,
                20.0,
                20.0,
            ));
        }
        // the name, in one colour: the colours belong to the pieces
        let name = "POLYFALL";
        let width = ty.number_width(name, 56);
        ty.number(name, cx - width / 2.0, top + 92.0, 56, alpha(TEXT, shown));
        let tag = "RANDOM SHAPES, ONE WELL";
        let tw = ty.caps_width(tag, ui::LABEL, ui::TRACK);
        ty.caps(
            tag,
            cx - tw / 2.0,
            top + 116.0,
            ui::LABEL,
            alpha(DIM, shown),
            ui::TRACK,
        );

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
        draw_rectangle(px, 108.0, 160.0, 1.0, LINE);
        // what the three colours mean, before the first piece falls
        ty.caps("PIECES", px, 126.0, ui::LABEL, DIM, ui::TRACK);
        for (i, color) in (1..=3u8).enumerate() {
            let y = 138.0 + i as f32 * 36.0;
            Tile::falling(color).draw(Rect::new(px, y, CELL - 2.0, CELL - 2.0));
            ty.number(&(color + 2).to_string(), px + 42.0, y + 21.0, 20, TEXT);
            ty.text("cells", px + 60.0, y + 20.0, ui::BODY, DIM);
        }
        let keys = [
            (Key::Name("Enter"), "play"),
            (Key::Name("M"), if muted { "sound on" } else { "mute" }),
            (
                Key::Name("F"),
                if still { "full motion" } else { "less motion" },
            ),
            (Key::Name("Esc"), "quit"),
        ];
        for (i, &(key, action)) in keys.iter().enumerate() {
            ty.key_row(&[key], action, px, 556.0 + i as f32 * 25.0, 1.0);
        }
    }
}
