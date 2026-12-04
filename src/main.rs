use macroquad::prelude::*;

mod best;
mod fx;
mod sound;
mod splash;
#[cfg(feature = "stage")]
mod stage;
mod tile;
mod title;
mod ui;
use fx::{alpha, ease_out, Fx};
use sound::{Cue, Desk, Speakers};
use splash::Show;
use tile::Tile;
use title::Title;
use ui::{Key, Type};

const W: i32 = 12;
const H: i32 = 22;
const CELL: f32 = 30.0;
const PANEL: f32 = 200.0;
const VIEW_W: f32 = W as f32 * CELL + PANEL;
const VIEW_H: f32 = H as f32 * CELL;
// The colours of docs/game-studio/VISUAL_IDENTITY.md. Each has one job.
const TEXT: Color = Color::new(0.925, 0.933, 0.957, 1.0); // numbers, key names
const DIM: Color = Color::new(0.639, 0.663, 0.737, 1.0); // labels, actions
const GLOW: f32 = 1.3; // seconds the level number stays highlighted
const GLOW_FADE: f32 = 0.7; // the last part of GLOW, spent fading; before that the highlight is at full strength
const BG: Color = Color::new(0.063, 0.071, 0.098, 1.0);
const WELL: Color = Color::new(0.098, 0.106, 0.141, 1.0);
// One colour per cell count (3, 4, 5): cobalt, ember, bone. They rise in lightness, so they
// also read without hue, and stay apart for eyes that confuse red and green.
const COLORS: [Color; 3] = [
    Color::new(0.275, 0.439, 0.894, 1.0),
    Color::new(0.933, 0.518, 0.251, 1.0),
    Color::new(0.965, 0.941, 0.863, 1.0),
];
/// For events only: the level rising, points gained. Never the colour of a piece, so a
/// colour on screen means one thing.
const ACCENT: Color = Color::new(0.435, 0.839, 0.706, 1.0);
const GUIDE: Color = Color::new(1.0, 1.0, 1.0, 0.025); // tint on every other column
/// The edge of the well. Without it an empty last column reads as part of the side panel, and
/// a row that lacks only that column looks full.
const RAIL: Color = Color::new(0.263, 0.278, 0.349, 1.0);
const RAIL_W: f32 = 2.0;
const LINE: Color = Color::new(0.173, 0.184, 0.239, 1.0); // hairlines, slot outlines, empty pips
const FAINT: Color = Color::new(0.486, 0.510, 0.596, 1.0); // the quietest labels: BEST, THEN
                                                           // The landing outline is the main aid in a game of shapes not seen before: nearly the full
                                                           // colour of the piece, with a faint fill, so it is read at a glance and never taken for a piece.
const LANDING_LINE: f32 = 0.85;
const LANDING_FILL: f32 = 0.10;
const WARM_LINE: f32 = 0.9; // and the brightness, then, of the line under its resting cells
const TURNING: f32 = 0.02; // radians: past this the falling piece is drawn flat
const WARM: f32 = 0.30; // the most white a resting piece takes on, just before it locks
type Grid = [[u8; W as usize]; H as usize];

/// Something that happened in the game, for the effects in `fx` and the sound in `sound` to
/// react to. Events only describe; no game rule reads them.
#[derive(Debug, Clone, PartialEq)]
enum Event {
    /// The falling piece moved by this many cells: a key, a repeat, or one row of falling.
    Moved { dx: i32, dy: i32 },
    /// The falling piece made a quarter turn, and was kicked by this many cells to fit.
    Rotated { dx: i32, dy: i32 },
    /// A key press asked for a sideways move (`dx` is -1 or 1) or a turn (`dx` is 0) that had
    /// no room. Nothing moved.
    Blocked { dx: i32 },
    /// The falling piece came to rest on the floor or the stack, by itself or under a soft
    /// drop, and is not locked yet. `cells` are those of its cells that rest on something, as
    /// (column, row) in the well. Once per touchdown: a move that restarts the lock delay does
    /// not report it again. A hard drop reports `HardDropped` instead.
    Landed { cells: Vec<(i32, i32)> },
    /// The row the piece has just fallen (reported by `Moved`) was the player's doing: Down is held.
    SoftDropped,
    /// The falling piece was dropped this many rows at once. `Locked` always follows.
    HardDropped { rows: i32 },
    /// The falling piece became part of the stack.
    Locked {
        cells: Vec<(i32, i32)>, // its cells, as (column, row) in the well
        color: u8,
        cleared: Vec<usize>, // the full rows this removed, ascending, as numbered before they went
        before: Box<Grid>,   // the well with the piece in it and those rows still there
        points: u32,
    },
    /// The level rose to `level`, counted from 0 like `Game::level`.
    LevelUp { level: u32 },
    /// The next piece had no room.
    GameOver,
}

struct Piece {
    cells: Vec<(i32, i32)>, // offsets from (x, y); always contains (0, 0), the rotation pivot
    x: i32,
    y: i32,
    color: u8, // 1-based index into COLORS; 0 means empty in the grid
}

/// The source of every random choice a game makes. Each game owns one, so a game started from
/// a known seed deals a known sequence of pieces: that is what lets a rule be tested and a
/// game be replayed. (SplitMix64: small, fast, and good enough to pick shapes with.)
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number from 0 to `n - 1`, each as likely as the next.
    fn below(&mut self, n: usize) -> usize {
        (((self.next() >> 32) * n as u64) >> 32) as usize
    }
}

/// Moves the cells so that `(0, 0)`, the cell a piece turns about, is its most central one:
/// the cell nearest the centre of mass, then nearest the middle of the bounding box, then the
/// earliest. A turn then moves the piece as little as a turn about a cell can, and two pieces
/// that look alike turn alike. All in whole numbers, so nothing depends on rounding.
fn recentre(cells: &mut [(i32, i32)]) {
    let n = cells.len() as i32;
    let sum = cells.iter().fold((0, 0), |s, c| (s.0 + c.0, s.1 + c.1));
    let span = |f: fn(&(i32, i32)) -> i32| {
        cells.iter().map(f).min().unwrap() + cells.iter().map(f).max().unwrap()
    };
    let mid = (span(|c| c.0), span(|c| c.1));
    let off_centre = |c: &(i32, i32)| {
        let mass = (n * c.0 - sum.0).pow(2) + (n * c.1 - sum.1).pow(2);
        let middle = (2 * c.0 - mid.0).pow(2) + (2 * c.1 - mid.1).pow(2);
        (mass, middle)
    };
    let pivot = *cells.iter().min_by_key(|c| off_centre(c)).unwrap();
    for c in cells.iter_mut() {
        *c = (c.0 - pivot.0, c.1 - pivot.1);
    }
}

/// Grows a random connected shape of 3 to 5 cells.
fn random_piece(rng: &mut Rng) -> Piece {
    let n = 3 + rng.below(3);
    let mut cells = vec![(0, 0)];
    while cells.len() < n {
        let (x, y) = cells[rng.below(cells.len())];
        let (dx, dy) = [(1, 0), (-1, 0), (0, 1), (0, -1)][rng.below(4)];
        if !cells.contains(&(x + dx, y + dy)) {
            cells.push((x + dx, y + dy));
        }
    }
    recentre(&mut cells);
    let top = cells.iter().map(|c| c.1).min().unwrap();
    Piece {
        cells,
        x: W / 2,
        y: -top,
        color: n as u8 - 2,
    }
}

/// What the player asks of the falling piece in one frame. `main` reads it from the keyboard;
/// a test writes it by hand.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Input {
    pressed: i32, // Left or Right went down this frame: -1, 0 or 1
    held: i32,    // Left or Right is down: -1, 0 or 1
    rotate: bool, // Up went down this frame
    drop: bool,   // Space went down this frame
    soft: bool,   // Down is held
}

impl Input {
    fn read() -> Self {
        Input {
            pressed: is_key_pressed(KeyCode::Right) as i32 - is_key_pressed(KeyCode::Left) as i32,
            held: is_key_down(KeyCode::Right) as i32 - is_key_down(KeyCode::Left) as i32,
            rotate: is_key_pressed(KeyCode::Up),
            drop: is_key_pressed(KeyCode::Space),
            soft: is_key_down(KeyCode::Down),
        }
    }
}

/// A shape as the eye knows it: the same whichever way up it is and whichever way it faces.
/// Of the eight ways to turn and mirror the cells, each moved against the corner, the first
/// in order.
type Shape = Vec<(i32, i32)>;

fn shape_of(cells: &[(i32, i32)]) -> Shape {
    let mut best: Option<Shape> = None;
    let mut turned: Shape = cells.to_vec();
    for way in 0..8 {
        turned = turned.iter().map(|&(x, y)| (-y, x)).collect();
        if way == 4 {
            turned = turned.iter().map(|&(x, y)| (-x, y)).collect();
        }
        let (x0, y0) = (
            turned.iter().map(|c| c.0).min().unwrap(),
            turned.iter().map(|c| c.1).min().unwrap(),
        );
        let mut placed: Shape = turned.iter().map(|c| (c.0 - x0, c.1 - y0)).collect();
        placed.sort_unstable();
        if best.as_ref().is_none_or(|b| placed < *b) {
            best = Some(placed);
        }
    }
    best.unwrap()
}

/// The next piece of a game. A piece with the shape of either of the last two is drawn again,
/// once: three alike in a row on screen read as a stuck generator, in a game about shapes
/// not seen before. One redraw only, so any shape can still follow any other and the mix of
/// shapes stays what `random_piece` makes it.
fn deal(rng: &mut Rng, recent: &mut [Shape; 2]) -> Piece {
    let mut piece = random_piece(rng);
    if recent.contains(&shape_of(&piece.cells)) {
        piece = random_piece(rng);
    }
    recent.rotate_left(1);
    recent[1] = shape_of(&piece.cells);
    piece
}

struct Game {
    rng: Rng,
    recent: [Shape; 2], // the shapes of the last two pieces dealt
    grid: Grid,
    piece: Piece,
    next: Piece,
    after: Piece, // the piece that follows `next`
    score: u32,
    lines: u32,
    fall: f32,
    held: f32,    // seconds Left/Right has been held, for key repeat
    ground: f32,  // seconds the falling piece has rested on the stack or the floor
    resets: u32,  // times a move or turn on the ground has restarted `ground` for this piece
    landed: bool, // the piece's touchdown has been reported, and it has not left the ground since
    idle: f32,    // seconds of active play with no key pressed or held
    best: u32,    // the best score before this game, from `best`; shown, never changed by play
    over: bool,
    paused: bool,
    events: Vec<Event>, // what happened since `main` last took them; write-only for game logic
}

const REPEAT_DELAY: f32 = 0.17;
const REPEAT_RATE: f32 = 0.05;
const MAX_DT: f32 = 0.1; // the longest frame the game believes: a stalled window must not play 5 s at once
const IDLE_PAUSE: f32 = 8.0; // seconds without a key before the game pauses itself
const SOFT_INTERVAL: f32 = 0.04; // seconds a row with Down held
const LOCK_DELAY: f32 = 0.5; // seconds a piece rests on something before it locks
const LOCK_RESETS: u32 = 15; // moves or turns on the ground that restart LOCK_DELAY, per piece

impl Game {
    /// A game with pieces nobody can predict: seeded from the program's own generator, which
    /// `main` seeds from the clock.
    fn new() -> Self {
        Game::seeded(((rand::rand() as u64) << 32) | rand::rand() as u64)
    }

    /// A game that deals the same pieces every time it is started from the same seed.
    fn seeded(seed: u64) -> Self {
        let mut rng = Rng(seed);
        let mut recent = [Shape::new(), Shape::new()];
        let (piece, next, after) = (
            deal(&mut rng, &mut recent),
            deal(&mut rng, &mut recent),
            deal(&mut rng, &mut recent),
        );
        Game {
            rng,
            recent,
            grid: [[0; W as usize]; H as usize],
            piece,
            next,
            after,
            score: 0,
            lines: 0,
            fall: 0.0,
            held: 0.0,
            ground: 0.0,
            resets: 0,
            landed: false,
            idle: 0.0,
            best: 0,
            over: false,
            paused: false,
            events: Vec::new(),
        }
    }

    fn fits(&self, cells: &[(i32, i32)], x: i32, y: i32) -> bool {
        cells.iter().all(|&(cx, cy)| {
            let (gx, gy) = (x + cx, y + cy);
            (0..W).contains(&gx) && (0..H).contains(&gy) && self.grid[gy as usize][gx as usize] == 0
        })
    }

    fn shift(&mut self, dx: i32, dy: i32) -> bool {
        let ok = self.fits(&self.piece.cells, self.piece.x + dx, self.piece.y + dy);
        if ok {
            self.piece.x += dx;
            self.piece.y += dy;
            self.events.push(Event::Moved { dx, dy });
        }
        ok
    }

    /// Row the falling piece would rest on if hard-dropped.
    fn landing_y(&self) -> i32 {
        let p = &self.piece;
        let mut y = p.y;
        while self.fits(&p.cells, p.x, y + 1) {
            y += 1;
        }
        y
    }

    fn rotate(&mut self) {
        let turned: Vec<_> = self.piece.cells.iter().map(|&(x, y)| (-y, x)).collect();
        let (px, py) = (self.piece.x, self.piece.y);
        // a kick was stopped by the side wall alone: some cell left 0..W and no cell hit a locked block
        let wall_only = |k: i32| {
            let cells = || turned.iter().map(|&(cx, cy)| (px + cx + k, py + cy));
            cells().any(|(gx, _)| !(0..W).contains(&gx))
                && cells().all(|(gx, gy)| {
                    !(0..W).contains(&gx)
                        || !(0..H).contains(&gy)
                        || self.grid[gy as usize][gx as usize] == 0
                })
        };
        // one row down was stopped by the top of the well alone: some cell is above row 0 and
        // every other cell is on an empty one
        let top_only = || {
            let cells = || turned.iter().map(|&(cx, cy)| (px + cx, py + cy + 1));
            cells().any(|(_, gy)| gy < 0)
                && cells().all(|(gx, gy)| {
                    gy < 0
                        || ((0..W).contains(&gx)
                            && (0..H).contains(&gy)
                            && self.grid[gy as usize][gx as usize] == 0)
                })
        };
        // In order: where it is; a nudge sideways off a wall or the stack; down, off the top of
        // the well; and last, up one row, off whatever it rests on.
        for (dx, dy) in [
            (0i32, 0),
            (-1, 0),
            (1, 0),
            (-2, 0),
            (2, 0),
            (0, 1),
            (0, 2),
            (0, -1),
        ] {
            // two cells only to clear a wall or the top, never to hop over stack blocks
            if (dx.abs() == 2 && !wall_only(dx / 2)) || (dy == 2 && !top_only()) {
                continue;
            }
            // A step up could keep a piece alive for ever: up, turn back, fall, again. So it
            // is paid for with one of the piece's lock resets, and stops when they are spent.
            if dy == -1 && self.resets >= LOCK_RESETS {
                continue;
            }
            if self.fits(&turned, px + dx, py + dy) {
                self.piece.x += dx;
                self.piece.y += dy;
                self.piece.cells = turned;
                self.resets += (dy == -1) as u32;
                self.events.push(Event::Rotated { dx, dy });
                return;
            }
        }
        self.events.push(Event::Blocked { dx: 0 });
    }

    /// One column sideways, asked for by a key press. A press that cannot move is reported, so
    /// the key is answered either way; a held key that keeps pushing at a wall is not.
    fn sidestep(&mut self, dx: i32) {
        if !self.shift(dx, 0) {
            self.events.push(Event::Blocked { dx });
        }
    }

    /// One row down, or the lock if the piece rests on something. `soft` says the player is
    /// holding Down, which makes the row theirs and not gravity's.
    fn descend(&mut self, soft: bool) {
        if !self.shift(0, 1) {
            self.lock();
        } else if soft {
            self.events.push(Event::SoftDropped);
        }
    }

    /// Drops the piece straight to its landing row and locks it there.
    fn hard_drop(&mut self) {
        let rows = self.landing_y() - self.piece.y;
        self.piece.y += rows;
        self.events.push(Event::HardDropped { rows });
        self.lock();
    }

    fn lock(&mut self) {
        let cells: Vec<_> = self
            .piece
            .cells
            .iter()
            .map(|&(cx, cy)| (self.piece.x + cx, self.piece.y + cy))
            .collect();
        for &(x, y) in &cells {
            self.grid[y as usize][x as usize] = self.piece.color;
        }
        let before = Box::new(self.grid);
        let kept: Vec<_> = self
            .grid
            .iter()
            .copied()
            .filter(|row| row.contains(&0))
            .collect();
        let rows: Vec<usize> = (0..H as usize)
            .filter(|&y| !self.grid[y].contains(&0))
            .collect();
        let cleared = rows.len();
        let level = self.level();
        let points = (cleared * cleared) as u32 * 100;
        self.grid = [[0; W as usize]; H as usize];
        self.grid[cleared..].copy_from_slice(&kept);
        self.lines += cleared as u32;
        self.score += points;
        self.events.push(Event::Locked {
            cells,
            color: self.piece.color,
            cleared: rows,
            before,
            points,
        });
        if self.level() > level {
            self.events.push(Event::LevelUp {
                level: self.level(),
            });
        }
        self.fall = 0.0;
        self.ground = 0.0;
        self.resets = 0;
        self.landed = false;
        self.piece = std::mem::replace(
            &mut self.next,
            std::mem::replace(&mut self.after, deal(&mut self.rng, &mut self.recent)),
        );
        self.over = !self.fits(&self.piece.cells, self.piece.x, self.piece.y);
        if self.over {
            self.events.push(Event::GameOver);
        }
    }

    fn level(&self) -> u32 {
        self.lines / 10
    }

    /// R must not wipe a game in progress.
    fn can_restart(&self) -> bool {
        self.over || self.paused
    }

    /// Repeat moves owed when a key's held time grows from `before` to `after`.
    fn repeats(before: f32, after: f32) -> i32 {
        let due = |t: f32| {
            if t < REPEAT_DELAY {
                0
            } else {
                1 + ((t - REPEAT_DELAY) / REPEAT_RATE) as i32
            }
        };
        due(after) - due(before)
    }

    /// Pauses after `IDLE_PAUSE` seconds of play without a key; the count restarts once paused or over.
    fn tick_idle(&mut self, dt: f32, key_active: bool) {
        self.idle = if key_active || self.over || self.paused {
            0.0
        } else {
            self.idle + dt
        };
        self.paused |= self.idle >= IDLE_PAUSE;
    }

    /// One frame of play: what the player asked for, then `dt` seconds of falling. It reads
    /// neither the keyboard nor the clock, so a test can drive it.
    fn update(&mut self, input: Input, dt: f32) {
        let before = (self.piece.x, self.piece.y, self.piece.cells.clone());
        if input.pressed != 0 {
            self.held = 0.0;
            self.sidestep(input.pressed);
        } else if input.held != 0 {
            let held = self.held + dt;
            for _ in 0..Self::repeats(self.held, held) {
                self.shift(input.held, 0);
            }
            self.held = held;
        }
        if input.rotate {
            self.rotate();
        }
        if input.drop {
            self.hard_drop();
            return;
        }
        let moved = before != (self.piece.x, self.piece.y, self.piece.cells.clone());
        self.gravity(dt, input.soft, moved);
    }

    /// Falling, and locking. A piece that rests on something locks after `LOCK_DELAY`, not
    /// at once: there is time to slide it or turn it into place. A move or a turn on the
    /// ground (`moved`) restarts that time, at most `LOCK_RESETS` times per piece, so a piece
    /// cannot be kept alive for ever. Holding Down does not shorten the delay; Space does.
    fn gravity(&mut self, dt: f32, soft: bool, moved: bool) {
        let p = &self.piece;
        if !self.fits(&p.cells, p.x, p.y + 1) {
            if !self.landed {
                self.landed = true;
                let resting = p
                    .cells
                    .iter()
                    .map(|&(cx, cy)| (p.x + cx, p.y + cy))
                    .filter(|&(x, y)| y + 1 >= H || self.grid[(y + 1) as usize][x as usize] != 0)
                    .collect();
                self.events.push(Event::Landed { cells: resting });
            }
            if moved && self.resets < LOCK_RESETS {
                self.ground = 0.0;
                self.resets += 1;
            }
            self.ground += dt;
            if self.ground >= LOCK_DELAY {
                self.lock();
            }
            return;
        }
        self.ground = 0.0;
        self.landed = false;
        self.fall += dt;
        let interval = if soft {
            SOFT_INTERVAL
        } else {
            fall_interval(self.level())
        };
        if self.fall >= interval {
            // The time left over is kept, so the pace is the same at any frame rate; but no
            // more than one step's worth, or a switch to a faster pace would pay out a burst.
            self.fall = (self.fall - interval).min(interval);
            self.descend(soft);
        }
    }

    fn draw(&self, fx: &Fx, ty: &Type) {
        // fixed logical view: miniquad shrinks the logical screen on scaled displays, which cropped the layout
        let view = |down: f32| {
            set_camera(&Camera2D::from_display_rect(Rect::new(
                0.0,
                VIEW_H - down,
                VIEW_W,
                -VIEW_H,
            )))
        };
        clear_background(BG);
        view(fx.kick_px()); // an impact knocks the well down a few units; the side panel stays put
        self.draw_well(fx);
        view(0.0);
        self.draw_panel(fx, ty);
        self.draw_overlay(fx, ty);
    }

    /// The well, the locked blocks and the falling piece, with their effects in between.
    fn draw_well(&self, fx: &Fx) {
        draw_rectangle(0.0, 0.0, W as f32 * CELL, H as f32 * CELL, WELL);
        for x in (1..W).step_by(2) {
            draw_rectangle(x as f32 * CELL, 0.0, CELL, H as f32 * CELL, GUIDE);
        }
        draw_rectangle(W as f32 * CELL, 0.0, RAIL_W, H as f32 * CELL, RAIL);
        // a new game's well comes up out of the background, under everything in it
        let dawn = fx.dawn();
        if dawn > 0.0 {
            draw_rectangle(0.0, 0.0, W as f32 * CELL, H as f32 * CELL, alpha(BG, dawn));
        }
        fx.draw_under();
        for (y, row) in self.grid.iter().enumerate() {
            for (x, &c) in row.iter().enumerate() {
                if c != 0 {
                    let (r, flash) = fx.block(x, y);
                    Tile {
                        glow: flash,
                        ..Tile::locked(c)
                    }
                    .draw(r);
                    // an overhang casts a little shadow into the gap under it
                    if y + 1 < H as usize && self.grid[y + 1][x] == 0 {
                        tile::shadow(r);
                    }
                }
            }
        }
        fx.draw_clear();
        let p = &self.piece;
        let color = COLORS[p.color as usize - 1];
        // the outline follows the real piece, not the drawn one: it answers a key in the same frame
        let land = self.landing_y();
        if land != p.y {
            let (line, fill) = (alpha(color, LANDING_LINE), alpha(color, LANDING_FILL));
            for &(cx, cy) in &p.cells {
                let (x, y) = ((p.x + cx) as f32 * CELL, (land + cy) as f32 * CELL);
                draw_rectangle(x + 2.0, y + 2.0, CELL - 4.0, CELL - 4.0, fill);
                draw_rectangle_lines(x + 2.0, y + 2.0, CELL - 4.0, CELL - 4.0, 2.0, line);
            }
        }
        // drawn after the outline, so the piece covers it where they overlap
        let (slide, spin, flash) = fx.piece_pose();
        // a faint copy further back along a sideways move or a turn: the moves the player makes.
        // Falling gets none: under a soft drop it would flicker above the piece on every row.
        let moving = (slide.x.abs() / CELL + spin.abs()).min(1.0);
        if moving > 0.02 {
            let behind = vec2(slide.x * 1.8, slide.y);
            draw_piece(p, behind, spin * 1.6, alpha(color, 0.2 * moving));
        }
        // A resting piece warms toward white as its lock delay runs out, slowly at first: the
        // last third of the delay is plainly hot. A move that restarts the delay cools it at
        // once; when the restarts are spent it no longer cools. State, not an effect.
        let heat = (self.ground / LOCK_DELAY).powi(2);
        let glow = flash + WARM * heat;
        if spin.abs() > TURNING {
            // while it turns, the flat face only: a tile's edges are lit from above, and would
            // turn with it
            draw_piece(p, slide, spin, color);
            if glow > 0.0 {
                draw_piece(p, slide, spin, alpha(WHITE, glow));
            }
        } else {
            let look = Tile {
                glow,
                ..Tile::falling(p.color)
            };
            for &(cx, cy) in &p.cells {
                let at = vec2((p.x + cx) as f32, (p.y + cy) as f32) * CELL + slide;
                look.draw(Rect::new(at.x + 1.0, at.y + 1.0, CELL - 2.0, CELL - 2.0));
            }
        }
        // The palest pieces have little white left to take on, so the same heat also shows
        // where no colour can hide it: a line under every cell that rests on something.
        if heat > 0.0 {
            for &(cx, cy) in &p.cells {
                let (x, y) = (p.x + cx, p.y + cy);
                if y + 1 >= H || (y >= -1 && self.grid[(y + 1) as usize][x as usize] != 0) {
                    let (left, floor) = (x as f32 * CELL, (y + 1) as f32 * CELL);
                    draw_rectangle(
                        left + 1.0,
                        floor - 2.0,
                        CELL - 2.0,
                        2.0,
                        alpha(WHITE, WARM_LINE * heat),
                    );
                }
            }
        }
        fx.draw_over();
    }

    /// Everything right of the well, in the order it matters: the score, the best, lines and
    /// level, the next piece, the one after, the keys.
    fn draw_panel(&self, fx: &Fx, ty: &Type) {
        let px = W as f32 * CELL + 20.0;
        let label = |s: &str, x: f32, y: f32, color: Color| {
            ty.caps(s, x, y, ui::LABEL, color, ui::TRACK);
        };
        label("SCORE", px, 30.0, DIM);
        if let Some((points, color, rise, size)) = fx.gain() {
            let gain = format!("+{points}");
            let w = ty.number_width(&gain, size);
            ty.number(&gain, px + 160.0 - w, 32.0 - rise, size, color);
        }
        let score = fx.score(self.score).to_string();
        // six digits fit the panel at full size; a longer score steps down rather than clip
        let size = [46, 40, 34]
            .into_iter()
            .find(|&size| ty.number_width(&score, size) <= 160.0)
            .unwrap_or(30);
        ty.number(&score, px, 74.0, size, TEXT);
        ty.number(&score, px, 74.0, size, fx.score_tint());
        let best = self.best.max(self.score).to_string();
        let w = ty.caps("BEST", px, 97.0, ui::LABEL, FAINT, ui::TRACK);
        ty.number(&best, px + w + 8.0, 97.0, 16, DIM);
        draw_rectangle(px, 108.0, 160.0, 1.0, LINE);

        label("LINES", px, 126.0, DIM);
        ty.number(&self.lines.to_string(), px, 154.0, 28, TEXT);
        label("LEVEL", px + 80.0, 126.0, DIM);
        // the old number leaves upward while the new one comes in from below, highlighted
        let level = (self.level() + 1).to_string();
        let since = fx.levelled();
        // with less motion the new number fades in where it stands instead of sliding up
        let arrived = ease_out(since / fx::LEVEL_SLIDE);
        let travel = if fx.still() { 0.0 } else { 12.0 };
        let (lx, ly) = (px + 80.0, 154.0 + travel * (1.0 - arrived));
        if arrived < 1.0 {
            let old = self.level().to_string();
            ty.number(
                &old,
                lx,
                154.0 - travel * arrived,
                28,
                alpha(TEXT, 1.0 - arrived),
            );
        }
        ty.number(&level, lx, ly, 28, alpha(TEXT, arrived));
        let glow = ((GLOW - since) / GLOW_FADE).clamp(0.0, 1.0);
        ty.number(&level, lx, ly, 28, alpha(ACCENT, glow * arrived));
        // ten pips under the level: the rows cleared toward the next one
        let done = (self.lines % 10) as usize;
        for pip in 0..10 {
            let color = if pip < done { ACCENT } else { LINE };
            draw_rectangle(lx + pip as f32 * 8.0, 162.0, 6.0, 3.0, color);
        }
        // one line over the pips, widening as it fades, when the level rises
        let pulse = since / 0.6;
        if pulse < 1.0 {
            let grow = if fx.still() {
                0.0
            } else {
                14.0 * ease_out(pulse)
            };
            let line = alpha(ACCENT, 0.8 * (1.0 - pulse).powi(2));
            draw_rectangle(lx - grow, 162.0, 78.0 + 2.0 * grow, 3.0, line);
        }

        // a fixed square slot per upcoming piece; the piece (at most 5 cells either way) is centred in it
        let preview = |p: &Piece, by: f32, side: f32, cell: f32| {
            draw_rectangle(px, by, side, side, WELL);
            draw_rectangle_lines(px, by, side, side, 2.0, LINE);
            let span = |f: fn(&(i32, i32)) -> i32| {
                let (lo, hi) = (
                    p.cells.iter().map(f).min().unwrap(),
                    p.cells.iter().map(f).max().unwrap(),
                );
                (side - (hi - lo + 1) as f32 * cell) / 2.0 - lo as f32 * cell
            };
            let (ox, oy) = (px + span(|c| c.0), by + span(|c| c.1));
            for &(cx, cy) in &p.cells {
                let (x, y) = (ox + cx as f32 * cell, oy + cy as f32 * cell);
                Tile::falling(p.color).draw(Rect::new(x + 1.0, y + 1.0, cell - 2.0, cell - 2.0));
            }
        };
        label("NEXT", px, 186.0, DIM);
        preview(&self.next, 194.0, 160.0, CELL);
        label("THEN", px, 384.0, FAINT);
        preview(&self.after, 392.0, 80.0, CELL / 2.0);

        let keys: [(&[Key], &str); 6] = [
            (&[Key::Left, Key::Right], "move"),
            (&[Key::Up], "rotate"),
            (&[Key::Down], "soft drop"),
            (&[Key::Name("Space")], "hard drop"),
            (&[Key::Name("P")], "pause"),
            (&[Key::Name("M")], "mute"),
        ];
        for (i, (caps, action)) in keys.iter().enumerate() {
            ty.key_row(caps, action, px, 506.0 + i as f32 * 25.0, 1.0);
        }
    }

    /// Drawn last, over the well: the card that names a pause or the end of a game.
    fn draw_overlay(&self, fx: &Fx, ty: &Type) {
        if !self.over && !self.paused {
            return;
        }
        let well_w = W as f32 * CELL;
        // a pause is instant; the end of a game is held, dimmed from the top down, then named
        let (dim, shown): (&dyn Fn(usize) -> f32, f32) = if self.over {
            (&|row| fx.over_dim(row), fx.over_box())
        } else {
            (&|_| 1.0, 1.0)
        };
        for row in 0..H as usize {
            let veil = alpha(BG, 0.72 * dim(row));
            draw_rectangle(0.0, row as f32 * CELL, well_w, CELL, veil);
        }
        if shown == 0.0 {
            return;
        }
        let (w, h) = (280.0, 190.0);
        let rise = if fx.still() { 0.0 } else { 10.0 };
        let (x, y) = ((well_w - w) / 2.0, 235.0 + rise * (1.0 - shown));
        let cx = well_w / 2.0;
        draw_rectangle(x, y, w, h, alpha(BG, shown));
        draw_rectangle_lines(x, y, w, h, 2.0, alpha(RAIL, shown));
        draw_rectangle(x, y, w, 3.0, alpha(ACCENT, shown));
        let centred = |s: &str, y: f32, color: Color| {
            let tw = ty.caps_width(s, 14, ui::TRACK);
            ty.caps(s, cx - tw / 2.0, y, 14, alpha(color, shown), ui::TRACK);
        };
        let foot = [(Key::Name("R"), "new game"), (Key::Name("Esc"), "title")];
        if self.over {
            centred("GAME OVER", y + 34.0, DIM);
            let score = self.score.to_string();
            let tw = ty.number_width(&score, 52);
            ty.number(&score, cx - tw / 2.0, y + 94.0, 52, alpha(TEXT, shown));
            // `best` is the best before this game, until the game is left
            if self.score > self.best {
                centred("NEW BEST", y + 122.0, ACCENT);
            } else if self.best > 0 {
                centred(&format!("BEST {}", self.best), y + 122.0, FAINT);
            }
        } else {
            centred("PAUSED", y + 34.0, DIM);
            ty.key_line(&[(Key::Name("P"), "resume")], cx, y + 78.0, shown);
            let motion = if fx.still() {
                "full motion"
            } else {
                "less motion"
            };
            ty.key_line(&[(Key::Name("F"), motion)], cx, y + 108.0, shown);
        }
        ty.key_line(&foot, cx, y + 150.0, shown);
    }
}

fn draw_piece(p: &Piece, slide: Vec2, spin: f32, color: Color) {
    let pivot = vec2(p.x as f32 + 0.5, p.y as f32 + 0.5) * CELL + slide;
    for &(cx, cy) in &p.cells {
        let at = pivot + Vec2::from_angle(spin).rotate(vec2(cx as f32, cy as f32) * CELL);
        draw_rectangle_ex(
            at.x,
            at.y,
            CELL - 2.0,
            CELL - 2.0,
            DrawRectangleParams {
                offset: vec2(0.5, 0.5),
                rotation: spin,
                color,
            },
        );
    }
}

fn conf() -> Conf {
    Conf {
        window_title: "Polyfall".into(),
        window_width: VIEW_W as i32,
        window_height: VIEW_H as i32,
        window_resizable: false,
        high_dpi: true,
        ..Default::default()
    }
}

/// The song for a new game: the theme for the first game since the game was opened, then any
/// of the three but the last one, at random. The staging build always plays the theme, which
/// is the song the sound bench takes recordings apart against.
fn next_song(last: &mut Cue) -> Cue {
    *last = if cfg!(feature = "stage") || !Cue::SONGS.contains(last) {
        Cue::Theme
    } else {
        let others: Vec<Cue> = Cue::SONGS.into_iter().filter(|s| s != last).collect();
        others[rand::gen_range(0, others.len())]
    };
    *last
}

/// Seconds a piece takes to fall one row at `level` (counted from 0): 0.6 s, then 12% less
/// with every level, so each level is as much faster than the last as the one before was.
/// It stops at 0.08 s, at level 16: below that a piece cannot be steered.
fn fall_interval(level: u32) -> f32 {
    (0.6 * 0.88f32.powi(level as i32)).max(0.08)
}

/// What the window shows: the studio's splash, the title screen, or a game.
#[derive(PartialEq)]
enum Screen {
    Splash,
    Title,
    Play,
}

#[macroquad::main(conf)]
async fn main() {
    // microseconds: two games started within the same second must not get the same pieces
    rand::srand((macroquad::miniquad::date::now() * 1e6) as u64);
    prevent_quit(); // closing the window is asked for, so the best score can be kept first
                    // a staged game is not a real one: the sound bench must not leave a best score behind
    let best_file = if cfg!(feature = "stage") {
        None
    } else {
        best::file()
    };
    let mut best = best::load(best_file.as_deref());
    // less motion, chosen with F and kept like the best score (never by a staged build)
    let motion_file = best_file.as_ref().and(best::motion_file());
    let mut still = best::load_still(motion_file.as_deref());
    // a game left with a score above the best becomes the best
    let mut keep = |score: u32| {
        if score > best {
            best = score;
            best::save(best_file.as_deref(), best);
        }
        best
    };
    // the studio's logo comes first; the sound bench presses game keys from its first second,
    // so a staged build skips the splash and the title both
    let mut splash = if cfg!(feature = "stage") {
        None
    } else {
        Show::start(still)
    };
    let mut screen = if cfg!(feature = "stage") {
        Screen::Play
    } else if splash.is_some() {
        Screen::Splash
    } else {
        Screen::Title
    };
    let ty = Type::load();
    let mut title = Title::default();
    let mut game = Game::new();
    game.best = keep(0);
    let mut fx = Fx::start();
    let mut speakers = Speakers::load().await;
    let mut song = Cue::Title; // the song of the last game; none yet, so the first is the theme
                               // the title theme is asked for now but heard when the title screen first drains the desk,
                               // after the splash
    let mut desk = if screen != Screen::Play {
        Desk::title()
    } else {
        Desk::new()
    };
    loop {
        let dt = get_frame_time().min(MAX_DT);
        if is_quit_requested() {
            keep(game.score); // a game closed in mid-play still counts
            break;
        }
        if screen == Screen::Splash {
            // any key or click skips it, and that press does nothing else
            let skip =
                get_last_key_pressed().is_some() || is_mouse_button_pressed(MouseButton::Left);
            let step = splash
                .as_mut()
                .expect("the splash screen has its show")
                .frame();
            if step.first {
                speakers.obey(std::iter::once(sound::logo()));
            }
            if skip || step.done {
                if skip {
                    speakers.obey(std::iter::once(sound::cut_logo()));
                }
                screen = Screen::Title;
                splash = None;
                title = Title::default();
            }
            next_frame().await;
            continue;
        }
        if is_key_pressed(KeyCode::M) {
            speakers.toggle_mute();
        }
        if is_key_pressed(KeyCode::F) {
            still = !still;
            best::save_still(motion_file.as_deref(), still);
        }
        // the key that starts a game is not also that game's first move
        let mut input = Input::read();
        if screen == Screen::Title {
            if is_key_pressed(KeyCode::Escape) {
                break;
            }
            // one key from launch to play
            if [KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space]
                .into_iter()
                .any(is_key_pressed)
            {
                screen = Screen::Play;
                game = Game::new();
                game.best = keep(game.score);
                fx = Fx::start();
                desk.restart(next_song(&mut song));
                input = Input::default();
            } else {
                title.tick(dt, still);
                desk.frame(false, dt);
                speakers.obey(desk.orders());
                title.draw(game.best, speakers.muted(), still, &ty);
                next_frame().await;
                continue;
            }
        }
        if is_key_pressed(KeyCode::Escape) && game.can_restart() {
            game.best = keep(game.score);
            screen = Screen::Title;
            title = Title::default();
            desk.back_to_title();
            speakers.obey(desk.orders());
            next_frame().await;
            continue;
        }
        if is_key_pressed(KeyCode::R) && game.can_restart() {
            let best = keep(game.score);
            game = Game::new();
            game.best = best;
            fx = Fx::start();
            desk.restart(next_song(&mut song));
        }
        if is_key_pressed(KeyCode::P) && !game.over {
            game.paused = !game.paused;
        }
        game.tick_idle(dt, !get_keys_down().is_empty());
        if !game.over && !game.paused {
            #[cfg(feature = "stage")]
            stage::keys(&mut game);
            game.update(input, dt);
        }
        // effects and sound only listen: they take what happened and never hand anything back
        fx.set_still(still); // after any new game made a new `Fx` this frame
        let score = game.score;
        for event in game.events.drain(..) {
            if event == Event::GameOver {
                keep(score);
            }
            desk.on(&event);
            fx.on(event);
        }
        // sound runs through a pause, unlike effects: that is when the music fades out and back
        desk.frame(game.paused, dt);
        speakers.obey(desk.orders());
        if !game.paused {
            fx.tick(dt); // a pause freezes effects with the game; the end does not
        }
        game.draw(&fx, &ty);
        next_frame().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    #[test]
    #[cfg(not(feature = "stage"))]
    fn each_new_game_gets_a_different_song_and_all_three_come_round() {
        let mut song = Cue::Title;
        // the first game of a session is played to the theme, the game's own song
        assert_eq!(next_song(&mut song), Cue::Theme);
        let mut seen = std::collections::HashSet::new();
        for _ in 0..200 {
            let before = song;
            let next = next_song(&mut song);
            assert_ne!(next, before);
            assert!(Cue::SONGS.contains(&next));
            seen.insert(next as usize);
        }
        assert_eq!(seen.len(), 3);
    }

    /// The cells of a piece, moved so its lowest column and row are 0, in a fixed order.
    fn shape(p: &Piece) -> Vec<(i32, i32)> {
        let (x0, y0) = (
            p.cells.iter().map(|c| c.0).min().unwrap(),
            p.cells.iter().map(|c| c.1).min().unwrap(),
        );
        let mut cells: Vec<_> = p.cells.iter().map(|c| (c.0 - x0, c.1 - y0)).collect();
        cells.sort_unstable();
        cells
    }

    #[test]
    fn the_same_seed_deals_the_same_pieces_and_another_seed_does_not() {
        let deal = |seed| {
            let mut g = Game::seeded(seed);
            let mut dealt = vec![g.piece.cells.clone()];
            for _ in 0..40 {
                g.hard_drop();
                g.grid = [[0; W as usize]; H as usize]; // keep the well empty: only the deal matters
                g.over = false;
                dealt.push(g.piece.cells.clone());
            }
            dealt
        };
        assert_eq!(deal(7), deal(7));
        assert_ne!(deal(7), deal(8));
    }

    #[test]
    fn a_shape_is_the_same_turned_or_mirrored_and_differs_from_another() {
        let l = [(0, 0), (0, 1), (0, 2), (1, 2)];
        let l_turned = [(0, 0), (1, 0), (2, 0), (0, 1)];
        let l_mirrored = [(5, 5), (5, 6), (5, 7), (4, 7)];
        let t = [(0, 0), (1, 0), (2, 0), (1, 1)];
        assert_eq!(shape_of(&l), shape_of(&l_turned));
        assert_eq!(shape_of(&l), shape_of(&l_mirrored));
        assert_ne!(shape_of(&l), shape_of(&t));
    }

    #[test]
    fn dealt_pieces_seldom_repeat_a_recent_shape_and_keep_the_mix() {
        let tally = |dealt: bool| {
            let mut rng = Rng(20261130);
            let mut recent = [Shape::new(), Shape::new()];
            let mut last: Vec<Shape> = Vec::new();
            let (mut same_as_last, mut two_alike_on_screen, mut corner3, mut bar5, n) =
                (0, 0, 0, 0, 20_000);
            for _ in 0..n {
                let p = if dealt {
                    deal(&mut rng, &mut recent)
                } else {
                    random_piece(&mut rng)
                };
                let s = shape_of(&p.cells);
                same_as_last += (last.last() == Some(&s)) as u32;
                corner3 += (s == shape_of(&[(0, 0), (1, 0), (0, 1)])) as u32;
                bar5 += (s == shape_of(&[(0, 0), (1, 0), (2, 0), (3, 0), (4, 0)])) as u32;
                last.push(s);
                if last.len() > 3 {
                    last.remove(0);
                }
                // the falling piece and the two previews
                two_alike_on_screen += (last.len() == 3
                    && (last[0] == last[1] || last[1] == last[2] || last[0] == last[2]))
                    as u32;
            }
            let share = |count: u32| count as f32 / n as f32;
            (
                share(same_as_last),
                share(two_alike_on_screen),
                share(corner3),
                share(bar5),
            )
        };
        let (plain, dealt) = (tally(false), tally(true));
        // before: about one piece in nine repeats the last, and three in ten screens show two alike
        assert!(
            (plain.0 - 0.110).abs() < 0.01 && (plain.1 - 0.298).abs() < 0.015,
            "{plain:?}"
        );
        // after: a repeat is rare, and still possible
        assert!(dealt.0 > 0.0 && dealt.0 < 0.03, "{dealt:?}");
        assert!(dealt.1 < 0.09, "{dealt:?}");
        // The mix flattens a little, as it must: the commonest shape is the one most often
        // drawn again. It stays far the commonest, and the bar of five far the rarest.
        assert!(dealt.2 > 0.17 && dealt.2 < plain.2, "{dealt:?} {plain:?}");
        assert!(dealt.3 < 0.009 && dealt.2 / dealt.3 > 20.0, "{dealt:?}");
    }

    #[test]
    fn the_generator_keeps_its_uneven_mix_of_shapes() {
        // the shares the growth rule gives, worked out exactly in docs/game-studio/GAMEPLAY_DESIGN.md
        let mut rng = Rng(20261130);
        let (mut sizes, mut bar5, mut corner3, n) = ([0u32; 6], 0u32, 0u32, 200_000);
        for _ in 0..n {
            let p = random_piece(&mut rng);
            let s = shape(&p);
            sizes[s.len()] += 1;
            let (w, h) = (
                s.iter().map(|c| c.0).max().unwrap() + 1,
                s.iter().map(|c| c.1).max().unwrap() + 1,
            );
            bar5 += (s.len() == 5 && w.min(h) == 1) as u32;
            corner3 += (s.len() == 3 && w == 2 && h == 2) as u32;
        }
        let share = |count: u32| count as f32 / n as f32;
        for (size, &count) in sizes.iter().enumerate().skip(3) {
            assert!((share(count) - 1.0 / 3.0).abs() < 0.005, "{size} cells");
        }
        assert!((share(corner3) - 0.2222).abs() < 0.005); // the commonest shape
        assert!((share(bar5) - 0.00556).abs() < 0.001); // the rarest: 40 times rarer
    }

    /// A one-cell piece in an empty well, `rows` above the floor, at column 5.
    fn falling(rows: i32) -> Game {
        let mut g = Game::seeded(3);
        g.piece = Piece {
            cells: vec![(0, 0)],
            x: 5,
            y: H - 1 - rows,
            color: 1,
        };
        g
    }

    /// Runs `update` at 60 frames a second for `seconds`.
    fn play(g: &mut Game, input: Input, seconds: f32) {
        for _ in 0..(seconds / FRAME).round() as usize {
            g.update(input, FRAME);
        }
    }

    #[test]
    fn each_level_falls_twelve_percent_faster_until_the_pace_stops_at_level_16() {
        assert_eq!(fall_interval(0), 0.6);
        for level in 0..16 {
            let ratio = fall_interval(level + 1) / fall_interval(level);
            // the same step every time; the last one is cut short by the floor of 0.08 s
            assert!(ratio > 0.87 && ratio < 0.92, "level {level}: {ratio}");
        }
        assert!(fall_interval(15) > 0.08);
        for level in [16, 17, 30, 1000] {
            assert_eq!(fall_interval(level), 0.08);
        }
        const { assert!(SOFT_INTERVAL < 0.08) }; // holding Down speeds a piece up at every level
    }

    /// Seconds a one-cell piece takes to fall 20 rows, at `fps` frames a second.
    fn seconds_to_fall_20_rows(level: u32, soft: bool, fps: f32) -> f32 {
        let mut g = falling(20);
        g.lines = level * 10;
        let input = Input {
            soft,
            ..Input::default()
        };
        let mut frames = 0;
        while g.piece.y < H - 1 {
            g.update(input, 1.0 / fps);
            frames += 1;
        }
        frames as f32 / fps
    }

    #[test]
    fn update_lets_the_piece_fall_at_the_level_s_pace_and_faster_with_down_held() {
        for (level, soft) in [
            (0, false),
            (5, false),
            (12, false),
            (16, false),
            (0, true),
            (16, true),
        ] {
            let pace = if soft {
                SOFT_INTERVAL
            } else {
                fall_interval(level)
            };
            let took = seconds_to_fall_20_rows(level, soft, 60.0);
            assert!(
                (took / (20.0 * pace) - 1.0).abs() < 0.03,
                "level {level}, Down {soft}: {took} s"
            );
        }
    }

    #[test]
    fn the_pace_of_falling_does_not_depend_on_the_frame_rate() {
        for (level, soft) in [(0, false), (16, false), (0, true)] {
            let at_60 = seconds_to_fall_20_rows(level, soft, 60.0);
            for fps in [30.0, 144.0] {
                let took = seconds_to_fall_20_rows(level, soft, fps);
                assert!(
                    (took / at_60 - 1.0).abs() < 0.05,
                    "level {level}, Down {soft}, {fps} fps: {took} s against {at_60} s"
                );
            }
        }
    }

    #[test]
    fn update_moves_once_on_a_press_then_repeats_while_the_key_is_held() {
        let mut g = falling(15);
        let press = Input {
            pressed: -1,
            held: -1,
            ..Input::default()
        };
        let hold = Input {
            held: -1,
            ..Input::default()
        };
        g.update(press, FRAME);
        assert_eq!(g.piece.x, 4);
        play(&mut g, hold, 0.15); // not yet REPEAT_DELAY
        assert_eq!(g.piece.x, 4);
        play(&mut g, hold, 0.13); // 0.28 s held: repeats at 0.17, 0.22 and 0.27
        assert_eq!(g.piece.x, 1);
        play(&mut g, hold, 1.0); // and it stops at the wall
        assert_eq!(g.piece.x, 0);
        // both keys held cancel out
        let both = Input::default();
        play(&mut g, both, 0.5);
        assert_eq!(g.piece.x, 0);
    }

    #[test]
    fn a_piece_reaches_both_walls_and_a_row_clears_only_when_all_twelve_columns_are_filled() {
        let right = Input {
            pressed: 1,
            held: 1,
            ..Input::default()
        };
        let mut g = falling(15);
        for _ in 0..20 {
            g.update(right, 0.0);
        }
        assert_eq!(g.piece.x, W - 1); // the last column can be reached
                                      // eleven columns are not a row
        let mut g = falling(15);
        for x in 0..W as usize - 1 {
            g.grid[H as usize - 1][x] = 1;
        }
        g.piece.x = 3;
        g.hard_drop();
        assert_eq!(g.lines, 0);
        // the twelfth makes it one
        g.piece = Piece {
            cells: vec![(0, 0)],
            x: W - 1,
            y: 0,
            color: 1,
        };
        g.hard_drop();
        assert_eq!(g.lines, 1);
    }

    #[test]
    fn update_turns_drops_and_does_nothing_when_nothing_is_asked() {
        let mut g = falling(15);
        g.piece.cells = vec![(0, 0), (1, 0)];
        let (x, y) = (g.piece.x, g.piece.y);
        g.update(Input::default(), 0.0);
        assert_eq!((g.piece.x, g.piece.y), (x, y));
        assert!(g.events.is_empty());
        g.update(
            Input {
                rotate: true,
                ..Input::default()
            },
            0.0,
        );
        assert_eq!(g.piece.cells, vec![(0, 0), (0, 1)]);
        g.update(
            Input {
                drop: true,
                ..Input::default()
            },
            0.0,
        );
        assert!(locked(&g));
        assert_eq!(g.grid[H as usize - 1][5], 1);
    }

    #[test]
    fn update_holds_a_resting_piece_for_the_lock_delay_and_a_move_restarts_it() {
        let mut g = falling(0);
        play(&mut g, Input::default(), LOCK_DELAY - 0.1);
        assert!(!locked(&g));
        // a step sideways just before the lock buys the whole delay again
        g.update(
            Input {
                pressed: 1,
                held: 1,
                ..Input::default()
            },
            FRAME,
        );
        play(&mut g, Input::default(), LOCK_DELAY - 0.1);
        assert!(!locked(&g));
        play(&mut g, Input::default(), 0.2);
        assert!(locked(&g));
        assert_eq!(g.grid[H as usize - 1][6], 1);
    }

    #[test]
    fn a_stalled_frame_is_cut_short_so_a_resting_piece_does_not_lock_at_once() {
        // what `main` does with a frame of five seconds
        let mut g = falling(0);
        g.update(Input::default(), 5.0_f32.min(MAX_DT));
        assert!(!locked(&g));
        const { assert!(MAX_DT < LOCK_DELAY && MAX_DT < 0.6) };
    }

    #[test]
    fn random_pieces_spawn_inside_the_well() {
        let g = Game::new();
        let mut rng = Rng(1);
        for _ in 0..1000 {
            let p = random_piece(&mut rng);
            assert!((3..=5).contains(&p.cells.len()));
            assert!(g.fits(&p.cells, p.x, p.y));
        }
    }

    #[test]
    fn landing_row_stops_on_the_stack_or_the_floor() {
        let mut g = Game::new();
        g.grid[15][6] = 1;
        g.piece = Piece {
            cells: vec![(0, 0), (1, 0), (0, 1)],
            x: 5,
            y: 2,
            color: 1,
        };
        assert_eq!(g.landing_y(), 14); // the (1, 0) cell rests on the block at row 15
        g.piece.x = 2;
        assert_eq!(g.landing_y(), H - 2);
        g.piece.y = H - 2;
        assert_eq!(g.landing_y(), g.piece.y);
    }

    #[test]
    fn colour_follows_cell_count() {
        let mut rng = Rng(2);
        for _ in 0..1000 {
            let p = random_piece(&mut rng);
            assert_eq!(p.color as usize, p.cells.len() - 2);
        }
    }

    #[test]
    fn full_row_clears_and_stack_drops() {
        let mut g = Game::new();
        let bottom = H as usize - 1;
        g.grid[bottom] = [1; W as usize];
        g.grid[bottom][0] = 0;
        g.grid[bottom - 1][5] = 2;
        g.piece = Piece {
            cells: vec![(0, 0)],
            x: 0,
            y: H - 1,
            color: 3,
        };
        g.lock();
        assert_eq!((g.lines, g.score), (1, 100));
        assert_eq!(g.grid[bottom][5], 2);
        assert_eq!(g.grid[bottom].iter().filter(|&&c| c != 0).count(), 1);
        assert!(!g.over);
    }

    #[test]
    fn blocked_spawn_area_ends_the_game() {
        let mut g = Game::new();
        for row in &mut g.grid[..5] {
            *row = [1; W as usize];
            row[0] = 0; // gap so the row is not cleared; spawns never reach column 0
        }
        g.piece = Piece {
            cells: vec![(0, 0)],
            x: 0,
            y: H - 1,
            color: 3,
        };
        g.lock();
        assert_eq!(g.lines, 0);
        assert!(g.over);
    }

    #[test]
    fn lock_reports_cleared_rows_and_level_up() {
        let mut g = Game::new();
        let bottom = H as usize - 1;
        for row in &mut g.grid[bottom - 1..] {
            *row = [1; W as usize];
            row[0] = 0;
        }
        g.lines = 9;
        g.piece = Piece {
            cells: vec![(0, 0), (0, 1)],
            x: 0,
            y: H - 2,
            color: 3,
        };
        g.lock();
        assert_eq!((g.lines, g.score), (11, 400));
        let mut before = [[0; W as usize]; H as usize];
        before[bottom - 1] = [1; W as usize];
        before[bottom] = [1; W as usize];
        (before[bottom - 1][0], before[bottom][0]) = (3, 3);
        assert_eq!(
            g.events,
            vec![
                Event::Locked {
                    cells: vec![(0, H - 2), (0, H - 1)],
                    color: 3,
                    cleared: vec![bottom - 1, bottom],
                    before: Box::new(before),
                    points: 400,
                },
                Event::LevelUp { level: 1 },
            ]
        );

        g.events.clear();
        g.piece = Piece {
            cells: vec![(0, 0)],
            x: 0,
            y: H - 1,
            color: 3,
        };
        g.lock();
        assert!(matches!(
            &g.events[..],
            [Event::Locked { cleared, points: 0, .. }] if cleared.is_empty()
        ));
    }

    #[test]
    fn score_is_rows_squared_times_100() {
        for n in 1..=5usize {
            let mut g = Game::new();
            for row in &mut g.grid[H as usize - n..] {
                *row = [1; W as usize];
                row[0] = 0;
            }
            g.piece = Piece {
                cells: (0..n as i32).map(|i| (0, i)).collect(),
                x: 0,
                y: H - n as i32,
                color: 3,
            };
            g.lock();
            assert_eq!((g.lines, g.score), (n as u32, (n * n) as u32 * 100));
            assert_eq!(g.grid, [[0; W as usize]; H as usize]);
        }
    }

    #[test]
    fn moves_and_turns_are_reported_only_when_they_happen() {
        let mut g = Game::new();
        g.piece = Piece {
            cells: vec![(0, -1), (0, 0), (0, 1), (0, 2)],
            x: 0,
            y: 10,
            color: 1,
        };
        assert!(!g.shift(-1, 0)); // the wall
        assert!(g.events.is_empty());
        assert!(g.shift(1, 0));
        assert!(g.shift(0, 1));
        g.shift(-1, 0);
        g.rotate(); // kicked two cells off the wall
        assert_eq!(
            g.events,
            vec![
                Event::Moved { dx: 1, dy: 0 },
                Event::Moved { dx: 0, dy: 1 },
                Event::Moved { dx: -1, dy: 0 },
                Event::Rotated { dx: 2, dy: 0 },
            ]
        );
    }

    #[test]
    fn a_key_press_that_cannot_move_is_reported() {
        let mut g = Game::new();
        g.piece = Piece {
            cells: vec![(0, 0), (0, 1)],
            x: 0,
            y: 10,
            color: 1,
        };
        g.sidestep(-1); // the wall
        assert_eq!(g.events, vec![Event::Blocked { dx: -1 }]);
        g.events.clear();
        g.sidestep(1);
        assert_eq!(g.events, vec![Event::Moved { dx: 1, dy: 0 }]);

        // a turn with no room: in a one-cell shaft between two columns
        let mut g = Game::new();
        for row in &mut g.grid[9..=12] {
            row[4] = 1;
            row[6] = 1;
        }
        g.piece = Piece {
            cells: vec![(0, 0), (0, 1)],
            x: 5,
            y: 10,
            color: 1,
        };
        g.rotate();
        assert_eq!(g.events, vec![Event::Blocked { dx: 0 }]);
    }

    #[test]
    fn only_a_row_fallen_with_down_held_is_a_soft_drop() {
        let mut g = Game::new();
        g.piece = Piece {
            cells: vec![(0, 0)],
            x: 3,
            y: H - 3,
            color: 1,
        };
        g.descend(false); // gravity
        assert_eq!(g.events, vec![Event::Moved { dx: 0, dy: 1 }]);
        g.events.clear();
        g.descend(true);
        assert_eq!(
            g.events,
            vec![Event::Moved { dx: 0, dy: 1 }, Event::SoftDropped]
        );
        // on the floor now: the next step locks, and a lock is not a soft-drop row
        g.events.clear();
        g.descend(true);
        assert!(matches!(&g.events[..], [Event::Locked { .. }]));
        assert_eq!(g.grid[H as usize - 1][3], 1);
    }

    /// A one-cell piece resting on the floor at column 3.
    fn on_the_floor() -> Game {
        let mut g = Game::new();
        g.piece = Piece {
            cells: vec![(0, 0)],
            x: 3,
            y: H - 1,
            color: 1,
        };
        g
    }

    fn locked(g: &Game) -> bool {
        g.events.iter().any(|e| matches!(e, Event::Locked { .. }))
    }

    #[test]
    fn a_resting_piece_locks_after_the_lock_delay_and_not_before() {
        for soft in [false, true] {
            let mut g = on_the_floor();
            let mut t = 0.0;
            while t + FRAME < LOCK_DELAY - 0.01 {
                g.gravity(FRAME, soft, false);
                t += FRAME;
            }
            assert!(!locked(&g), "locked early, Down held: {soft}");
            g.gravity(0.02, soft, false);
            assert!(locked(&g), "Down held: {soft}");
            assert_eq!((g.ground, g.resets), (0.0, 0)); // the next piece starts fresh
        }
    }

    #[test]
    fn a_touchdown_is_reported_once_and_not_again_when_a_move_restarts_the_delay() {
        let mut g = falling(1);
        let landed = |g: &Game| {
            g.events
                .iter()
                .filter(|e| matches!(e, Event::Landed { .. }))
                .count()
        };
        play(&mut g, Input::default(), 0.5);
        assert_eq!(landed(&g), 0); // still in the air
        play(&mut g, Input::default(), 0.3);
        assert_eq!(
            g.events.last(),
            Some(&Event::Landed {
                cells: vec![(5, H - 1)]
            })
        );
        // sliding along the floor restarts the delay but is not a second touchdown
        g.update(
            Input {
                pressed: 1,
                held: 1,
                ..Input::default()
            },
            FRAME,
        );
        play(&mut g, Input::default(), 0.2);
        assert_eq!(landed(&g), 1);
        // a hard drop is its own event, never a touchdown
        let mut g = falling(5);
        g.update(
            Input {
                drop: true,
                ..Input::default()
            },
            FRAME,
        );
        assert_eq!(landed(&g), 0);
        // and the next piece, when it lands, reports its own
        let mut g = falling(0);
        play(&mut g, Input::default(), 0.1);
        assert_eq!(landed(&g), 1);
        g.piece.y -= 3; // lifted off: it will land again
        play(&mut g, Input::default(), 2.5);
        assert_eq!(landed(&g), 2);
    }

    #[test]
    fn a_refused_sideways_press_says_which_way_it_was_aimed() {
        let mut g = falling(5);
        g.piece.x = 0;
        g.sidestep(-1);
        g.piece.x = W - 1;
        g.sidestep(1);
        assert_eq!(
            g.events,
            vec![Event::Blocked { dx: -1 }, Event::Blocked { dx: 1 }]
        );
    }

    #[test]
    fn a_move_on_the_ground_restarts_the_delay_a_limited_number_of_times() {
        let mut g = on_the_floor();
        // keep moving just before it would lock: each move buys a whole delay again
        for _ in 0..LOCK_RESETS {
            g.gravity(LOCK_DELAY - 0.05, false, false);
            g.gravity(0.0, false, true);
            assert!(!locked(&g));
        }
        assert_eq!(g.resets, LOCK_RESETS);
        // the resets are spent: the next move does not help
        g.gravity(LOCK_DELAY - 0.05, false, false);
        g.gravity(0.06, false, true);
        assert!(locked(&g));
    }

    #[test]
    fn a_piece_in_the_air_falls_and_does_not_count_toward_the_lock() {
        let mut g = on_the_floor();
        g.piece.y = H - 3;
        g.gravity(0.4, false, false);
        assert_eq!(g.ground, 0.0);
        g.gravity(0.25, false, false); // one fall interval at level 0 is 0.6 s
        assert_eq!(g.piece.y, H - 2);
        assert!(!locked(&g));
    }

    #[test]
    fn hard_drop_lands_where_the_outline_was_and_reports_the_distance() {
        let mut g = Game::new();
        g.grid[15][6] = 1;
        g.piece = Piece {
            cells: vec![(0, 0), (1, 0), (0, 1)],
            x: 5,
            y: 2,
            color: 1,
        };
        let land = g.landing_y() as usize;
        g.hard_drop();
        assert_eq!(
            (g.grid[land][5], g.grid[land][6], g.grid[land + 1][5]),
            (1, 1, 1)
        );
        assert_eq!(
            g.events[0],
            Event::HardDropped {
                rows: land as i32 - 2
            }
        );
        assert!(
            matches!(&g.events[1], Event::Locked { cells, .. } if cells[0] == (5, land as i32))
        );
        assert_eq!((g.events.len(), g.fall), (2, 0.0));
    }

    #[test]
    fn the_end_of_the_game_is_reported_once_after_the_last_lock() {
        let mut g = Game::new();
        for row in &mut g.grid[..5] {
            *row = [1; W as usize];
            row[0] = 0;
        }
        g.piece = Piece {
            cells: vec![(0, 0)],
            x: 0,
            y: H - 1,
            color: 3,
        };
        g.lock();
        assert!(matches!(
            &g.events[..],
            [Event::Locked { .. }, Event::GameOver]
        ));
    }

    #[test]
    fn lock_shifts_the_two_upcoming_pieces() {
        let mut g = Game::new();
        let (next, after) = (g.next.cells.clone(), g.after.cells.clone());
        g.piece = Piece {
            cells: vec![(0, 0)],
            x: 0,
            y: H - 1,
            color: 3,
        };
        g.lock();
        assert_eq!((g.piece.cells.clone(), g.next.cells.clone()), (next, after));
    }

    #[test]
    fn a_piece_turns_about_its_most_central_cell() {
        let mut rng = Rng(11);
        for _ in 0..10_000 {
            let p = random_piece(&mut rng);
            assert!(p.cells.contains(&(0, 0)));
            // no cell is nearer the centre of mass than the pivot, and none is far from it
            let n = p.cells.len() as i32;
            let sum = p.cells.iter().fold((0, 0), |s, c| (s.0 + c.0, s.1 + c.1));
            let off = |c: &(i32, i32)| (n * c.0 - sum.0).pow(2) + (n * c.1 - sum.1).pow(2);
            assert!(
                p.cells.iter().all(|c| off(c) >= off(&(0, 0))),
                "{:?}",
                p.cells
            );
            assert!(p
                .cells
                .iter()
                .all(|c| c.0.abs() <= 2 && c.1.abs() <= 2 && c.0.abs() + c.1.abs() <= 3));
        }
        // a bar of three turns about its middle, whichever end it was grown from
        let mut bar = vec![(0, 0), (1, 0), (2, 0)];
        recentre(&mut bar);
        assert_eq!(bar, vec![(-1, 0), (0, 0), (1, 0)]);
    }

    /// A bar of three lying on the floor, in an otherwise empty well.
    fn bar_on_the_floor() -> Game {
        let mut g = Game::seeded(5);
        g.piece = Piece {
            cells: vec![(-1, 0), (0, 0), (1, 0)],
            x: 5,
            y: H - 1,
            color: 1,
        };
        g
    }

    #[test]
    fn a_piece_lying_on_the_floor_turns_by_stepping_up_and_pays_a_lock_reset() {
        let mut g = bar_on_the_floor();
        g.rotate();
        assert_eq!(g.events, vec![Event::Rotated { dx: 0, dy: -1 }]);
        assert_eq!((g.piece.x, g.piece.y, g.resets), (5, H - 2, 1));
        assert!(g.fits(&g.piece.cells, g.piece.x, g.piece.y));
        // with the resets spent, the same turn is refused
        let mut g = bar_on_the_floor();
        g.resets = LOCK_RESETS;
        g.rotate();
        assert_eq!(g.events, vec![Event::Blocked { dx: 0 }]);
        assert_eq!(g.piece.y, H - 1);
        // the step up never passes through a locked cell
        let mut g = bar_on_the_floor();
        g.grid[H as usize - 3][5] = 1; // right where the upright bar's top would go
        g.rotate();
        assert_eq!(g.events, vec![Event::Blocked { dx: 0 }]);
    }

    #[test]
    fn a_piece_turned_on_every_frame_still_locks() {
        let mut g = bar_on_the_floor();
        let turn = Input {
            rotate: true,
            ..Input::default()
        };
        let mut seconds = 0.0;
        while !locked(&g) && seconds < 20.0 {
            g.update(turn, FRAME);
            seconds += FRAME;
        }
        assert!(locked(&g), "still free after {seconds} s");
        assert!(g.grid[H as usize - 1].iter().any(|&c| c != 0));
    }

    #[test]
    fn a_turn_on_the_top_row_steps_down_two_rows_only_past_the_top_of_the_well() {
        // an upright bar of five would reach two rows above the well
        let lying = || Piece {
            cells: vec![(-2, 0), (-1, 0), (0, 0), (1, 0), (2, 0)],
            x: 5,
            y: 0,
            color: 3,
        };
        let mut g = Game::seeded(5);
        g.piece = lying();
        g.rotate();
        assert_eq!(g.events, vec![Event::Rotated { dx: 0, dy: 2 }]);
        // but not when a locked cell is what stops the single step down
        let mut g = Game::seeded(5);
        g.piece = lying();
        g.grid[3][5] = 1; // in the upright bar's way, one row down and two
        g.resets = LOCK_RESETS; // and no step up either
        g.rotate();
        assert_eq!(g.events, vec![Event::Blocked { dx: 0 }]);
    }

    #[test]
    fn turns_are_rarely_refused_at_the_top_never_at_a_wall_and_seldom_on_the_floor() {
        // the figures of tools/studio/rotation.py, measured on the game's own code
        let mut rng = Rng(20261130);
        let (mut floor, mut floor_refused) = (0u32, 0u32);
        for _ in 0..500 {
            let fresh = random_piece(&mut rng);
            // the first turn of a new piece always works
            let mut g = Game::seeded(1);
            g.piece = Piece {
                cells: fresh.cells.clone(),
                ..fresh
            };
            g.rotate();
            assert!(
                matches!(g.events[0], Event::Rotated { .. }),
                "{:?}",
                g.piece.cells
            );
            // every way up, every column
            let mut cells = fresh.cells.clone();
            for _ in 0..4 {
                cells = cells.iter().map(|&(x, y)| (-y, x)).collect();
                let low = cells.iter().map(|c| c.1).max().unwrap();
                for x in 0..W {
                    let mut g = Game::seeded(1);
                    if !g.fits(&cells, x, 10) {
                        continue;
                    }
                    // in mid-well, against a wall or not, a turn is never refused
                    g.piece = Piece {
                        cells: cells.clone(),
                        x,
                        y: 10,
                        color: 1,
                    };
                    g.rotate();
                    assert!(
                        matches!(g.events[0], Event::Rotated { .. }),
                        "{cells:?} at {x}"
                    );
                    // resting on the floor
                    let mut g = Game::seeded(1);
                    g.piece = Piece {
                        cells: cells.clone(),
                        x,
                        y: H - 1 - low,
                        color: 1,
                    };
                    g.rotate();
                    floor += 1;
                    floor_refused += (g.events[0] == Event::Blocked { dx: 0 }) as u32;
                }
            }
        }
        let share = floor_refused as f32 / floor as f32;
        assert!(
            share < 0.03,
            "{:.1}% of turns on the floor refused",
            share * 100.0
        );
    }

    #[test]
    fn four_turns_restore_the_piece() {
        let mut g = Game::new();
        let cells = vec![(0, 0), (1, 0), (0, 1), (0, 2)];
        g.piece = Piece {
            cells: cells.clone(),
            x: 5,
            y: 10,
            color: 1,
        };
        g.rotate();
        assert_ne!(g.piece.cells, cells);
        for _ in 0..3 {
            g.rotate();
        }
        assert_eq!((&g.piece.cells, g.piece.x, g.piece.y), (&cells, 5, 10));
    }

    #[test]
    fn rotation_kicks_off_walls_but_not_over_the_stack() {
        // in a one-cell shaft between two one-cell columns: turning would need a hop over a column
        let mut g = Game::new();
        for row in &mut g.grid[9..=12] {
            row[4] = 1;
            row[6] = 1;
        }
        let cells = vec![(0, 0), (0, 1)];
        g.piece = Piece {
            cells: cells.clone(),
            x: 5,
            y: 10,
            color: 1,
        };
        g.rotate();
        assert_eq!((&g.piece.cells, g.piece.x, g.piece.y), (&cells, 5, 10));

        // a long bar against the left wall still turns, two cells away from it
        let mut g = Game::new();
        g.piece = Piece {
            cells: vec![(0, -1), (0, 0), (0, 1), (0, 2)],
            x: 0,
            y: 10,
            color: 1,
        };
        g.rotate();
        assert_eq!(g.piece.cells, vec![(1, 0), (0, 0), (-1, 0), (-2, 0)]);
        assert_eq!((g.piece.x, g.piece.y), (2, 10));
    }

    #[test]
    fn top_row_piece_can_still_turn() {
        let mut g = Game::new();
        g.piece = Piece {
            cells: vec![(0, 0), (-1, 0), (1, 0)],
            x: 5,
            y: 0,
            color: 1,
        };
        g.rotate();
        assert_eq!(g.piece.cells, vec![(0, 0), (0, -1), (0, 1)]);
        assert_eq!((g.piece.x, g.piece.y), (5, 1));
    }

    #[test]
    fn restart_only_when_over_or_paused() {
        let mut g = Game::new();
        assert!(!g.can_restart());
        g.paused = true;
        assert!(g.can_restart());
        g.paused = false;
        g.over = true;
        assert!(g.can_restart());
    }

    #[test]
    fn held_key_repeats_after_a_delay() {
        assert_eq!(Game::repeats(0.0, 0.16), 0);
        assert_eq!(Game::repeats(0.16, 0.18), 1);
        assert_eq!(Game::repeats(0.18, 0.20), 0);
        assert_eq!(Game::repeats(0.0, 0.28), 3); // one long frame owes every step it skipped
    }

    #[test]
    fn idle_play_pauses_itself() {
        let mut g = Game::new();
        g.tick_idle(5.0, false);
        assert_eq!((g.idle, g.paused), (5.0, false));
        g.tick_idle(0.1, true); // a key restarts the count
        g.tick_idle(5.0, false);
        assert_eq!((g.idle, g.paused), (5.0, false));
        g.tick_idle(3.0, false);
        assert!(g.paused);
        g.tick_idle(0.1, false); // paused: the count restarts, so resuming gets a full 8 s
        g.paused = false;
        g.tick_idle(0.1, false);
        assert_eq!((g.idle, g.paused), (0.1, false));

        let mut g = Game::new();
        g.over = true;
        g.tick_idle(60.0, false);
        assert!(!g.paused);
    }
}
