---
title: Implementation audit
description: Phase 2, Stage A. What the Stage B programme asked for, what the code does now, the evidence for each, and what is still open. Checked against master at 96ce1c8, not against the earlier reports.
source:
  - src/main.rs
  - src/fx.rs
  - src/tile.rs
  - src/title.rs
  - src/ui.rs
  - src/sound.rs
  - src/best.rs
  - docs/game-studio/DECISIONS.md
  - docs/game-studio/QA_FINDINGS.md
  - docs/game-studio/IMPLEMENTATION_ROADMAP.md
---

# Implementation audit

Checked on 30 November 2026 against `master` at `96ce1c8` (PR #20). Every
status below was re-established for this audit. A status taken only from an
earlier document is marked as such.

## Evidence labels

| Label | Meaning |
| --- | --- |
| **ran** | Seen in the running game: the shipped build, or the staging build where it draws the same thing. Under Xvfb, at scale 1, on Linux. |
| **test** | Covered by an automated test that passes today (85 with all features, 82 without). |
| **source** | Read in the source. Nothing was run. |
| **sim** | Measured with a simulated player. Not a person. |
| **author** | Reported by the author after playing on their own laptop (30 November). |
| **none** | Not verified. |

## The ten work packages

| WP | Asked for | Current implementation | Evidence | Status | Remaining |
| --- | --- | --- | --- | --- | --- |
| 0 | Seedable generator per `Game`, `Game::update(input, dt)`, `dt` clamped, D1 and D2 fixed, the bench checks all three songs | `Game::seeded`, `Game::update`, `MAX_DT = 0.1`; Space on the title starts a game without dropping its first piece; closing the window keeps a new best; `bench.py check` covers three songs | test; ran (first piece still at the top after Space; a score of 100 written to the best-score file after a window-close request, in a staging build with saving switched on); ran (`bench.py check`: all good) | Done | A `--seed` flag was never added (bead `pf-5bz.4`). Not needed for release. |
| 1 | Rotation: centred pivot (G1), upward kick paid with a lock reset (G2) | `recentre`, kick table `(0,0) (-1,0) (1,0) (-2,0) (2,0) (0,1) (0,2)* (0,-1)†` | test (5 rotation tests); sim (0.07% of turns refused by a human-paced player, see [Gameplay validation](GAMEPLAY_VALIDATION.md)) | Done | None. |
| 2 | Generator: one redraw on a recent shape (G4) | `deal` redraws once if the shape equals either of the last two | test; sim (same shape as the piece before: 2.5%) | Done, with a recorded deviation (shares moved more than 1 point) | None. |
| 3 | Speed: `0.6 × 0.88^level`, floor 0.08 s, remainder kept (G6) | `fall_interval`, `SOFT_INTERVAL` | test (frame-rate independence at 30/60/144) | Done | The ceiling is reached at level 16; see [Gameplay validation](GAMEPLAY_VALIDATION.md#difficulty-and-session-length). |
| 4 | Outline, palette, duller stack, accent (V2, V3, V5, V7), then the well edge | Outline 85%/10%, cobalt/ember/bone, `SETTLED 0.10`, mint `ACCENT`, `RAIL` | ran; contrast computed | Done | The stack is only 10% duller: falling and locked tiles differ by a contrast of 1.14 to 1.22 (see [Visual and UX](VISUAL_UX_VALIDATION.md)). |
| 5 | Touchdown, refusal, lock delay that shows (F1, F2) | `Landed`, `Blocked { dx }`, warming, heat line, touch cue | test; ran; author (audio) | Done, with deviations recorded | None. |
| 6 | Multi-row clear, knock cap, reduced motion, named durations (F3, F4, F5) | Count tint, row lag, later collapse, settle knock, `MAX_KICK 8` | test; ran | **Partly done** | **Reduced-motion switch not built (F4). Durations not renamed (F5).** |
| 7 | Typeface and panel (V6) | Barlow Medium/SemiBold via `src/ui.rs`, panel hierarchy, ten level pips, key caps, pause/end card | ran (scale 1); author (display) | Done | Text on a 2x display is not verified (see [Visual and UX](VISUAL_UX_VALIDATION.md#display-scaling)). |
| 8 | Cut tiles and size marks (V1, V4, V8) | `src/tile.rs`: chamfer, light edge, shade edge, marks none/dot/frame | ran (60 fps frame captures); author (frame rate) | Done | None. |
| 9 | Title, arrival, end (A1, A2) | One-colour wordmark with a three-tile mark, size legend, first piece drops 1.5 cells, well dawn 150 ms, song fade 150 ms, theme first | test; ran (bench sessions all good); author (audio) | Done | The fade is two mixer steps, not a ramp. |
| 10 | README, screenshots, `PRODUCT.md`, reference pages | Updated in PR #19 | `mkdocs build --strict` passes | Done | See [stale documents](#documents-now-outdated). |

\* only when the turned piece sticks out above row 0. † costs a lock reset.

## Decisions traced

| Decision | Requirement | Current implementation | Evidence | Status | Remaining action |
| --- | --- | --- | --- | --- | --- |
| G1 | Pivot nearest the centre | `recentre` at creation | test | Done | - |
| G2 | Upward kick costs a reset | `(0,-1)` in the kick table | test | Done | - |
| G3 | No counter-rotation for now; revisit after G1/G2 are played | One key, Up, clockwise | source; sim: 14.8% of chosen placements need three turns | Deferred by design | Decide after the playtest ([decision D2](STUDIO_DECISIONS.md#decisions-requiring-the-author)) |
| G4 | Redraw a recent shape once | `deal` | test; sim | Done | - |
| G5 | Scoring stays rows² × 100 | `Game::lock` | test | Kept | - |
| G6 | Geometric speed curve | `fall_interval` | test | Done | - |
| G7 | Testable loop, seedable RNG, `dt` clamp | `Game::update`, `Game::seeded`, `MAX_DT` | test | Done | - |
| V1 | Cut tiles | `Tile::draw` | ran; author | Done | - |
| V2 | Visible landing outline | `LANDING_LINE 0.85`, `LANDING_FILL 0.10` | ran; contrast 3.1 to 11.1 | Done | - |
| V3 | Palette | `COLORS` | source; contrast computed | Done | - |
| V4 | Size marks, not at half size | `Tile::draw`, `MIN_MARK 20` | ran (greyscale capture, see [Visual and UX](VISUAL_UX_VALIDATION.md)) | Done | - |
| V5 | Locked duller than falling | `SETTLED 0.10` | contrast computed | Done, weakly | Review after the playtest |
| V6 | Barlow, digits in fixed slots | `Type` | ran | Done | HiDPI text unverified |
| V7 | Mint for events only | `ACCENT` | ran | Done | - |
| V8 | Tile prototype gate | Passed, shipped | ran; author | Done | - |
| F1 | `Landed`, touchdown, warming | `Event::Landed` | test; ran | Done (no squash) | - |
| F2 | `Blocked { dx }` lean | `Event::Blocked` | test; ran | Done | - |
| F3 | Multi-row clear structure | `fx.rs` `Clear` | test; ran | Done | - |
| F4 | Reduced-motion switch; knock clamp | `MAX_KICK` only | source | **Partly done** | Build the switch (P1) |
| F5 | Named durations and easings | Not done | source | **Not done** | Leave: no player effect (Won't do now) |
| A1 | Random songs, theme first | `next_song` | test | Done | - |
| A2 | Song fade at the end | `OVER_FADE 0.15` | test; ran (bench); author | Done | - |
| A3 | Bench checks three songs | `bench.py check` | ran | Done | - |
| A4 | No per-song levels | `level()` | ran (bench) | Kept | - |

## Deliberately rejected, and still rejected

Hold piece, combos, streaks, power-ups, modes, a settings screen, online
scores, a uniform generator, a level multiplier or drop points in the score,
a new piece set. Nothing found in this audit argues for reopening any of them.

## Previous QA findings, re-checked

| # | Finding (QA, 28 November) | Now | Evidence |
| --- | --- | --- | --- |
| D1 | Space on the title hard-drops the first piece | **Fixed** | ran (`Input::default()` after the start; the piece is at the top 0.25 s after Space) |
| D2 | Closing the window loses a new best | **Fixed** | ran (scratch build: score 100, window-close request, file holds `100`); source (`prevent_quit`, `is_quit_requested`) |
| D3 | 31% of pieces refuse a turn on an empty floor | **Fixed** (G1, G2) | test; sim |
| D4 | Hidden pivot | **Fixed** (G1) | test |
| D5 | Fall speed depends on the frame rate | **Fixed** (G6) | test |
| D6 | A long frame locks a resting piece at once | **Fixed** (`MAX_DT`) | test |
| D7 | Nothing in a game shows that sound is muted | **Open** | source: the panel always reads "M mute" (`main.rs:753`); only the title says "sound on" |
| D8 | Column stripes move by one column between title and game | **Open** | source: title starts at column 0 (`title.rs:80`), game at 1 (`main.rs:574`) |
| D9 | During the count-up BEST shows the final score above SCORE | **Open** | source: `self.best.max(self.score)` against `fx.score(self.score)` (`main.rs:677`, `:685`) |
| D10 | An unreadable best-score file reads as 0 and is later overwritten | **Open** | test (`an_unreadable_file_counts_as_no_best`) confirms the behaviour |
| D11 | Two instances overwrite each other; the write is not atomic | **Open** | source: `best::save` is a plain `fs::write`; `keep` compares with the value read at launch |
| D12 | Limits page said no key quits | **Fixed** (docs) | source |
| D13 | No sound device: one "Audio thread died" line per sound | **Open**, upstream (`quad-snd`) and undocumented | QA run of 28 November; not re-run |
| R4 | The pause card hides rows 8 to 14; the paused well is readable for planning | **Accepted** | ran |
| R8 | Focus lost with a key held could stop the automatic pause | **Not verified** | needs a desktop window manager |
| R9 | A five-row clear whitens a quarter of the well | **Open**: one flash per clear, under the three-a-second guideline, never measured | ran (capture) |
| R10 | The stack is drawn above its true place for about 0.4 s after a clear | **Accepted** behaviour; reduced motion should remove it | test |
| R11 | No CI | **Open** | source: no `.github/` directory |

## Documents now outdated

| Document | What is stale | Action taken in this phase |
| --- | --- | --- |
| `docs/game-studio/IMPLEMENTATION_ROADMAP.md` | Opens with "Stage B, not started" | Status note added at the top, pointing here |
| `docs/game-studio/QA_FINDINGS.md` | Lists D1 to D6 as open | Status note added at the top, pointing to the table above |
| `tools/studio/*.py` | The Python models mirror the rules of 28 November: `bot.py` calls the old linear curve "current" and uses the first cell as pivot | Not changed. The real-rules harness in [Gameplay validation](GAMEPLAY_VALIDATION.md) replaces them as evidence. Roadmap item R-8 retires or relabels them. |
| Beads | `pf-5bz.3`, `pf-z62`, `pf-92h` described finished work as open | Closed with reasons; `pf-5bz.4` annotated |
| `docs/game-studio/IMPLEMENTATION_ROADMAP.md`, first table | Its "#" column numbers improvements by value, not by work package, so "10" means two different things on one page | Left as a record; the status note says so |

## What this audit could not establish

- Behaviour on Windows and macOS. The game **type-checks** for
  `x86_64-pc-windows-gnu`, `x86_64-apple-darwin` and `aarch64-apple-darwin`
  (`cargo check`). It has never been linked or run on either.
- Frame rate on hardware other than the author's laptop. The Xvfb captures run
  on a software renderer and say nothing about speed.
- Anything a new player does. No person other than the author has played this
  version.
