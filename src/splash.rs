//! The Bash Games splash: the studio's animated logo, played once before the title screen.
//!
//! The logo is an SVG animation (`assets/splash/bash-games-logo.svg`, unmodified). A native
//! game cannot run its CSS, so a browser exported its frames and they were packed into
//! `assets/splash/bash-games-logo.frames`: one frame every [`Pack::period`] (the running cat's
//! own pose period, so every pose shows once), each stored as the PNG of its difference from
//! the frame before, and the last frame whole. Decoding in order rebuilds every frame exactly;
//! consecutive frames differ little, so the pack is a fraction of the frames' own size. The
//! pack is the file Arkanoid ships (`assets/splash/README.md` says how it is made).
//!
//! The PNGs are read with macroquad's own decoder: the pack needs no crate the game does not
//! already have.
//!
//! The first half of this module is pure (the pack, the frame player and the clock) and is
//! tested without a window. [`Show`] is the other half: it keeps the texture and draws. It
//! touches no game: `main` decides when the splash starts and when it is over.

use macroquad::prelude::*;

/// The pack's first bytes, and its version.
const MAGIC: &[u8; 8] = b"BRYXSPL1";

/// The logo's frames, compiled into the binary once.
static PACK: &[u8] = include_bytes!("../assets/splash/bash-games-logo.frames");

/// How long the splash shows: the logo's four seconds, then its finished picture held a moment.
pub const DURATION: f32 = 4.5;

/// With less motion, only the finished picture shows, this long.
pub const STILL_DURATION: f32 = 1.5;

/// A pack: the frames' size and rate, each frame's encoded difference from the one before (the
/// first's from black), and the last frame whole.
pub struct Pack<'a> {
    pub width: u32,
    pub height: u32,
    /// Seconds between frames.
    pub period: f32,
    frames: Vec<&'a [u8]>,
    last: &'a [u8],
}

impl<'a> Pack<'a> {
    /// Reads a pack's index; the frames stay encoded in `bytes`.
    pub fn parse(bytes: &'a [u8]) -> Result<Self, String> {
        let mut reader = Reader { bytes, at: 0 };
        if reader.take(MAGIC.len())? != MAGIC {
            return Err("not a splash pack (bad magic)".into());
        }
        let (width, height, period_us, count) = (
            reader.word()?,
            reader.word()?,
            reader.word()?,
            reader.word()?,
        );
        if width == 0 || height == 0 || period_us == 0 || count == 0 {
            return Err("an empty splash pack".into());
        }
        // a frame needs 3 bytes a pixel, and a texture side is a u16
        if width > u32::from(u16::MAX) || height > u32::from(u16::MAX) {
            return Err("a splash pack too large for a texture".into());
        }
        let mut frames = Vec::new();
        for _ in 0..=count {
            let len = reader.word()? as usize;
            frames.push(reader.take(len)?);
        }
        let last = frames.pop().expect("count + 1 records");
        Ok(Self {
            width,
            height,
            period: period_us as f32 / 1e6,
            frames,
            last,
        })
    }

    /// Frames in the pack.
    pub fn len(&self) -> usize {
        self.frames.len()
    }
}

/// A cursor over a pack's bytes, failing on a pack cut short.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self
            .at
            .checked_add(n)
            .filter(|&end| end <= self.bytes.len())
            .ok_or("the splash pack is truncated")?;
        let out = &self.bytes[self.at..end];
        self.at = end;
        Ok(out)
    }

    fn word(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(
            self.take(4)?.try_into().expect("4 bytes"),
        ))
    }
}

/// One encoded frame, as RGBA of the pack's size.
fn decode_png(bytes: &[u8], pack: &Pack<'_>) -> Result<Vec<u8>, String> {
    let image = Image::from_file_with_format(bytes, None).map_err(|e| format!("{e:?}"))?;
    if (u32::from(image.width), u32::from(image.height)) != (pack.width, pack.height) {
        return Err("a splash frame has the wrong size".into());
    }
    Ok(image.bytes)
}

/// Rebuilds a pack's frames in order, into an RGBA picture a texture takes.
pub struct Player<'a> {
    pack: Pack<'a>,
    /// The picture as of `decoded` frames applied, opaque RGBA.
    rgba: Vec<u8>,
    /// How many frames `rgba` has applied; 0 is black.
    decoded: usize,
}

impl<'a> Player<'a> {
    pub fn new(pack: Pack<'a>) -> Self {
        let mut rgba = vec![0; (pack.width * pack.height * 4) as usize];
        rgba.as_chunks_mut::<4>()
            .0
            .iter_mut()
            .for_each(|p| p[3] = 255);
        Self {
            pack,
            rgba,
            decoded: 0,
        }
    }

    pub fn pack(&self) -> &Pack<'a> {
        &self.pack
    }

    /// Frame `index` (clamped to the last). Decodes forward from the frame shown before; going
    /// back starts again from the first.
    pub fn seek(&mut self, index: usize) -> Result<&[u8], String> {
        let index = index.min(self.pack.len() - 1);
        if index < self.decoded.saturating_sub(1) {
            self.reset();
        }
        while self.decoded <= index {
            let delta = decode_png(self.pack.frames[self.decoded], &self.pack)?;
            for (pixel, delta) in self.rgba.iter_mut().zip(&delta) {
                *pixel = pixel.wrapping_add(*delta);
            }
            // the alpha is not a difference: every picture is opaque
            self.rgba
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .for_each(|p| p[3] = 255);
            self.decoded += 1;
        }
        Ok(&self.rgba)
    }

    /// The finished picture, without decoding the frames before it.
    pub fn last(&mut self) -> Result<&[u8], String> {
        self.rgba = decode_png(self.pack.last, &self.pack)?;
        self.decoded = self.pack.len();
        Ok(&self.rgba)
    }

    fn reset(&mut self) {
        self.rgba.fill(0);
        self.rgba
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .for_each(|p| p[3] = 255);
        self.decoded = 0;
    }
}

/// What the splash shows at a moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Picture {
    /// A frame of the animation.
    Frame(usize),
    /// The finished picture (less motion).
    Last,
}

/// The splash's clock: which picture shows `elapsed` seconds in, and when it is over.
#[derive(Debug, Clone, Copy)]
pub struct Timeline {
    pub frames: usize,
    pub period: f32,
    pub still: bool,
}

impl Timeline {
    pub fn picture(&self, elapsed: f32) -> Picture {
        if self.still {
            return Picture::Last;
        }
        let index = (elapsed.max(0.0) / self.period) as usize;
        Picture::Frame(index.min(self.frames - 1))
    }

    pub fn over(&self, elapsed: f32) -> bool {
        elapsed >= if self.still { STILL_DURATION } else { DURATION }
    }
}

/// A splash under way: the player, its clock, and what is on screen.
pub struct Splash<'a> {
    player: Player<'a>,
    pub timeline: Timeline,
    shown: Option<Picture>,
}

impl<'a> Splash<'a> {
    pub fn new(pack: Pack<'a>, still: bool) -> Self {
        let timeline = Timeline {
            frames: pack.len(),
            period: pack.period,
            still,
        };
        Self {
            player: Player::new(pack),
            timeline,
            shown: None,
        }
    }

    /// The frames' size, for the texture they are drawn from.
    pub fn size(&self) -> (u32, u32) {
        (self.player.pack().width, self.player.pack().height)
    }

    /// The picture for `elapsed` seconds in, as RGBA, when it differs from the one returned
    /// last; `None` while that one still holds.
    pub fn frame(&mut self, elapsed: f32) -> Result<Option<&[u8]>, String> {
        let picture = self.timeline.picture(elapsed);
        if self.shown == Some(picture) {
            return Ok(None);
        }
        self.shown = Some(picture);
        match picture {
            Picture::Frame(index) => self.player.seek(index).map(Some),
            Picture::Last => self.player.last().map(Some),
        }
    }
}

/// Where a `frame` sized picture lies, whole and centered, on a `target` sized screen: the
/// picture keeps its shape, and the bars around it are black.
pub fn letterbox(frame: (u32, u32), target: (f32, f32)) -> Rect {
    let (fw, fh) = (frame.0.max(1) as f32, frame.1.max(1) as f32);
    let scale = (target.0 / fw).min(target.1 / fh);
    let (w, h) = (fw * scale, fh * scale);
    Rect::new((target.0 - w) / 2.0, (target.1 - h) / 2.0, w, h)
}

/// Whether the splash plays: `POLYFALL_SPLASH=off` (or `0`) skips it, for scripts that drive
/// the game from its first frame.
fn enabled() -> bool {
    !std::env::var("POLYFALL_SPLASH").is_ok_and(|v| v == "off" || v == "0")
}

/// What one frame of the splash did.
pub struct Step {
    /// This was the splash's first frame: its sting starts now.
    pub first: bool,
    /// The splash is over, played through or broken: on to the title.
    pub done: bool,
}

/// The splash on screen: the frames' texture, rewritten when the picture changes, and the clock.
pub struct Show {
    splash: Splash<'static>,
    image: Image,
    texture: Texture2D,
    started: Option<f64>,
}

impl Show {
    /// The splash to start with, or `None` when it is turned off or its pack cannot be read:
    /// the game goes straight to the title, since nothing here may stop it from starting.
    pub fn start(still: bool) -> Option<Self> {
        if !enabled() {
            return None;
        }
        let pack = match Pack::parse(PACK) {
            Ok(pack) => pack,
            Err(err) => {
                eprintln!("polyfall: splash: {err}; starting at the title");
                return None;
            }
        };
        let splash = Splash::new(pack, still);
        let (w, h) = splash.size();
        let image = Image::gen_image_color(w as u16, h as u16, BLACK);
        let texture = Texture2D::from_image(&image);
        texture.set_filter(FilterMode::Linear);
        Some(Self {
            splash,
            image,
            texture,
            started: None,
        })
    }

    /// Draws one frame. Its first starts the clock; past its length, or on a frame that cannot
    /// be decoded, the splash is done.
    pub fn frame(&mut self) -> Step {
        let now = get_time();
        let first = self.started.is_none();
        let elapsed = (now - *self.started.get_or_insert(now)) as f32;
        if self.splash.timeline.over(elapsed) {
            return Step { first, done: true };
        }
        match self.splash.frame(elapsed) {
            Ok(Some(rgba)) => {
                self.image.bytes.copy_from_slice(rgba);
                self.texture.update(&self.image);
            }
            Ok(None) => {}
            Err(err) => {
                eprintln!("polyfall: splash: {err}; on to the title");
                return Step { first, done: true };
            }
        }
        set_default_camera();
        clear_background(BLACK);
        let at = letterbox(self.splash.size(), (screen_width(), screen_height()));
        draw_texture_ex(
            &self.texture,
            at.x,
            at.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(at.w, at.h)),
                ..Default::default()
            },
        );
        Step { first, done: false }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shipped pack: the logo at 1280x720, every frame, and its differences arriving
    /// exactly at the finished picture stored whole.
    #[test]
    fn the_shipped_pack_rebuilds_the_finished_logo() {
        let pack = Pack::parse(PACK).unwrap();
        assert_eq!((pack.width, pack.height), (1280, 720));
        assert!((pack.period - 0.0254).abs() < 1e-6);
        let frames = pack.len();
        assert!(frames as f32 * pack.period <= DURATION);
        let mut player = Player::new(pack);
        // The screen is off at the start, then comes on.
        let black = |rgba: &[u8]| rgba.as_chunks::<4>().0.iter().all(|p| p[..3] == [0, 0, 0]);
        assert!(black(player.seek(0).unwrap()), "a black first frame");
        assert!(!black(player.seek(1).unwrap()), "then the screen");
        let rebuilt = player.seek(frames - 1).unwrap().to_vec();
        assert!(
            rebuilt.as_chunks::<4>().0.iter().all(|p| p[3] == 255),
            "opaque"
        );
        assert_eq!(
            rebuilt,
            player.last().unwrap(),
            "differences reach the last frame"
        );
        // Going back starts again from the first.
        assert!(black(player.seek(0).unwrap()));
    }

    #[test]
    fn a_damaged_pack_is_an_error_never_a_panic() {
        assert!(Pack::parse(b"not a pack").is_err());
        for cut in [4, 12, 30, PACK.len() - 1] {
            assert!(Pack::parse(&PACK[..cut]).is_err(), "cut at {cut}");
        }
        let mut wrong = PACK[..64].to_vec();
        wrong[..8].copy_from_slice(b"BRYXSPL9");
        assert!(Pack::parse(&wrong).is_err());
    }

    #[test]
    fn the_clock_plays_each_frame_then_holds_the_last() {
        let clock = Timeline {
            frames: 177,
            period: 0.0254,
            still: false,
        };
        assert_eq!(clock.picture(0.0), Picture::Frame(0));
        assert_eq!(clock.picture(0.0254 * 10.5), Picture::Frame(10));
        assert_eq!(clock.picture(4.49), Picture::Frame(176));
        assert!(!clock.over(4.49) && clock.over(DURATION));
        let still = Timeline {
            still: true,
            ..clock
        };
        assert_eq!(still.picture(0.0), Picture::Last);
        assert!(!still.over(1.4) && still.over(STILL_DURATION));
    }

    #[test]
    fn a_picture_is_handed_over_once() {
        let mut splash = Splash::new(Pack::parse(PACK).unwrap(), false);
        assert_eq!(splash.size(), (1280, 720));
        assert!(splash.frame(0.0).unwrap().is_some());
        assert!(splash.frame(0.01).unwrap().is_none(), "the same frame");
        assert!(splash.frame(0.03).unwrap().is_some(), "the next");
        let mut still = Splash::new(Pack::parse(PACK).unwrap(), true);
        assert!(still.frame(0.0).unwrap().is_some());
        assert!(
            still.frame(1.0).unwrap().is_none(),
            "the finished picture holds"
        );
    }

    #[test]
    fn the_logo_keeps_its_shape_centered_in_the_window() {
        // the window is narrower than 16:9: bars above and below
        let at = letterbox((1280, 720), (560.0, 660.0));
        assert_eq!((at.x, at.w), (0.0, 560.0));
        assert!((at.h - 315.0).abs() < 1e-3 && (at.y - 172.5).abs() < 1e-3);
        // a wider window: bars at the sides
        let at = letterbox((1280, 720), (1600.0, 720.0));
        assert_eq!((at.y, at.h), (0.0, 720.0));
        assert!((at.x - 160.0).abs() < 1e-3 && (at.w - 1280.0).abs() < 1e-3);
    }
}
