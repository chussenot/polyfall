# Splash

Before the title screen the game plays the Bash Games logo, the studio's mark: an animated logo
on black, with its sting. It lasts 4.5 seconds. Any key or a mouse click skips it, and that
press does nothing else: it is not also the key that starts a game.

## What is played

`assets/splash/bash-games-logo.svg` is the logo as its owner supplied it, kept unmodified. A
native game cannot run its CSS animation, so a browser exported its frames, and they are packed
in `assets/splash/bash-games-logo.frames` (the same file Arkanoid ships, 6.1 MB): 1280 by 720,
one frame every 25.4 ms, each frame stored as the PNG of its difference from the one before, and
the last frame whole. Decoding them in order rebuilds every frame exactly. The PNGs are read with
macroquad's own decoder, so the splash adds no crate.

| Piece | Where | What it does |
| --- | --- | --- |
| `Pack`, `Player` | `src/splash.rs` | Reads the pack's index and rebuilds the frames, forward from the one shown before. |
| `Timeline`, `Splash` | `src/splash.rs` | The clock: which frame shows at a moment, when it is over, and a picture handed over only when it changes. |
| `Show` | `src/splash.rs` | The texture and the drawing: the picture whole and centered, the bars black. |
| `Screen::Splash` | `src/main.rs` | The first screen. `main` starts the sting on the first frame, skips on a key or a click, then goes to the title. |

The window is narrower than 16:9, so the 16:9 logo is 560 by 315 with bars above and below.

## The sting

`Cue::Logo` is the sting, written in `audio/sfx.py` like the other effects (`logo()`) and
rendered to `assets/sfx/logo.wav`. It is timed to the picture: the six stamps fall at 1.05 s and
every 0.3556 s after, and on the sixth the name is drawn and the open stack is held. Only D, E
and A are used, like every tuned note here. A skipped splash cuts it (`sound::cut_logo`). The
splash has no `Desk`: it asks the speakers directly (`sound::logo`). The title theme is asked
for when the game opens but only heard when the title screen first runs, after the splash.

## Less motion and turning it off

With less motion (F, kept between runs) the finished logo shows still for 1.5 seconds. With
`POLYFALL_SPLASH=off` (or `0`) the game starts at the title screen, for scripts that drive it from
the first frame. A staged build (`cargo run --features stage`) skips the splash and the title, as
the sound bench needs. A pack that cannot be read, or a frame that cannot be decoded, ends the
splash with a note on standard error: nothing here may stop the game from starting.

## Making the frames again

The frames come from the logo's SVG with a headless Chromium that seeks each animation to every
frame's instant, and are packed by Arkanoid's `scripts/splash-frames.js` and `pack_splash` tool
(see its `assets/splash/README.md`). A change to the animation's timing is also a change to
`logo()` in `audio/sfx.py`.
