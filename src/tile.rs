//! A cell, drawn as a cut tile: clipped corners, a light edge on top, a shade edge below, and
//! a mark that tells the size of its piece without colour.
//!
//! Rectangles and triangles only, none overlapping but the mark, so a tile can be drawn at any
//! opacity. Everything scales with the rectangle given, which is how a tile squashes when its
//! piece lands and how the small preview is drawn. It only draws: nothing here knows the game.

use crate::{COLORS, WELL};
use macroquad::prelude::*;

const SIDE: f32 = 28.0; // the side of a tile at rest, in view units: the measures below are for it
const CHAMFER: f32 = 2.0;
const LIGHT_EDGE: f32 = 2.0;
const SHADE_EDGE: f32 = 3.0;
const LIGHT: (f32, f32) = (0.38, 0.20); // how far the top edge goes to white: in the hand, locked
const SHADE: f32 = 0.30; // how far the bottom edge goes to black
const MARK: (f32, f32) = (0.26, 0.15); // how far the mark goes to black: in the hand, locked
pub const SETTLED: f32 = 0.10; // how far a locked tile's colours go to the well
const MIN_MARK: f32 = 20.0; // below this side a mark is noise, and is left out
const SHADOW: f32 = 0.27;

#[derive(Clone, Copy)]
pub struct Tile {
    /// 1, 2 or 3: a piece of 3, 4 or 5 cells, as stored in the grid.
    pub color: u8,
    /// Part of the stack: a little duller, so the piece in the hand is the brightest thing.
    pub locked: bool,
    /// 0..1, how far every part is lit toward white: a flash, or the heat of a resting piece.
    pub glow: f32,
    pub alpha: f32,
}

impl Tile {
    pub fn falling(color: u8) -> Self {
        Tile {
            color,
            locked: false,
            glow: 0.0,
            alpha: 1.0,
        }
    }

    pub fn locked(color: u8) -> Self {
        Tile {
            locked: true,
            ..Tile::falling(color)
        }
    }

    /// The colour of the face: what a flat drawing of this tile uses.
    pub fn face(&self) -> Color {
        let base = COLORS[self.color as usize - 1];
        let face = if self.locked {
            mix(base, WELL, SETTLED)
        } else {
            base
        };
        Color {
            a: self.alpha,
            ..mix(face, WHITE, self.glow)
        }
    }

    pub fn draw(&self, r: Rect) {
        let face = self.face();
        let part = |to: Color, t: f32| mix(face, to, t);
        let (light, mark) = if self.locked {
            (LIGHT.1, MARK.1)
        } else {
            (LIGHT.0, MARK.0)
        };
        let (light, shade, mark) = (part(WHITE, light), part(BLACK, SHADE), part(BLACK, mark));

        // whole units, so that no edge falls between two pixels
        let (kx, ky) = (r.w / SIDE, r.h / SIDE);
        let c = (CHAMFER * kx.min(ky)).round().max(1.0);
        let top = (LIGHT_EDGE * ky).round().max(1.0);
        let bottom = (SHADE_EDGE * ky).ceil().max(top);
        let (x0, x1, y0, y1) = (r.x, r.x + r.w, r.y, r.y + r.h);

        // the light edge, with the two top corners cut
        draw_rectangle(x0 + c, y0, r.w - 2.0 * c, top, light);
        draw_triangle(
            vec2(x0, y0 + top),
            vec2(x0 + c, y0),
            vec2(x0 + c, y0 + top),
            light,
        );
        draw_triangle(
            vec2(x1, y0 + top),
            vec2(x1 - c, y0),
            vec2(x1 - c, y0 + top),
            light,
        );
        // the face
        draw_rectangle(x0, y0 + top, r.w, r.h - top - bottom, face);
        // the shade edge, with the two bottom corners cut
        let cut = top.min(bottom);
        draw_rectangle(x0, y1 - bottom, r.w, bottom - cut, shade);
        draw_rectangle(x0 + c, y1 - cut, r.w - 2.0 * c, cut, shade);
        draw_triangle(
            vec2(x0, y1 - cut),
            vec2(x0 + c, y1),
            vec2(x0 + c, y1 - cut),
            shade,
        );
        draw_triangle(
            vec2(x1, y1 - cut),
            vec2(x1 - c, y1),
            vec2(x1 - c, y1 - cut),
            shade,
        );

        // the size mark, engraved in the face: none, a dot, a frame. More ink, more cells.
        if r.w.min(r.h) < MIN_MARK {
            return;
        }
        let (cx, cy) = (r.x + r.w / 2.0, y0 + top + (r.h - top - bottom) / 2.0);
        match self.color {
            2 => draw_rectangle(cx - 3.0 * kx, cy - 3.0 * ky, 6.0 * kx, 6.0 * ky, mark),
            3 => {
                let (w, h, s) = (12.0 * kx, 12.0 * ky, 2.0);
                draw_rectangle(cx - w / 2.0, cy - h / 2.0, w, s, mark);
                draw_rectangle(cx - w / 2.0, cy + h / 2.0 - s, w, s, mark);
                draw_rectangle(cx - w / 2.0, cy - h / 2.0 + s, s, h - 2.0 * s, mark);
                draw_rectangle(cx + w / 2.0 - s, cy - h / 2.0 + s, s, h - 2.0 * s, mark);
            }
            _ => {}
        }
    }
}

/// The shadow a locked tile at `r` casts into an empty cell below it.
pub fn shadow(r: Rect) {
    draw_rectangle(
        r.x + 4.0,
        r.y + r.h + 1.0,
        r.w - 8.0,
        3.0,
        Color::new(0.0, 0.0, 0.0, SHADOW),
    );
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a,
    )
}
