---
title: QA and release readiness
description: Phase 2, Stage E. Current defects, what the tests actually cover, platform and performance evidence, and what a first release still needs.
source:
  - src/main.rs
  - src/best.rs
  - Cargo.toml
  - mise.toml
---

# QA and release readiness

Every row says how it is known. Labels as in the
[audit](IMPLEMENTATION_AUDIT.md#evidence-labels).

## Gates on master today

| Gate | Result | Evidence |
| --- | --- | --- |
| `cargo fmt --check` | Pass | ran |
| `cargo clippy --all-targets --all-features -D warnings` | Pass | ran |
| `cargo test --all-features` | 85 pass | ran |
| `cargo test` | 82 pass | ran |
| `mkdocs build --strict` | Pass | ran |
| `bench.py check` | All good | ran |
| `cargo check` for Windows (gnu) and macOS (x86_64, aarch64) | Pass | ran; **type-check only, never linked or run** |

## Defects open

| # | Defect | Player impact | Evidence | Fix | Priority |
| --- | --- | --- | --- | --- | --- |
| D7 | No mute indicator in a game | A player who pressed M by mistake thinks the game is silent | source | Key row says "sound on" while muted | P1 |
| D11 | Best score: write is not atomic; two instances overwrite each other | Rare: a crash during the write, or two windows open, can lose a best | source | Write a temporary file and rename it; re-read the file and keep the larger before writing | P1 |
| D10 | Unreadable best file reads as 0, then is overwritten | Very rare | test | Keep as is; covered by the D11 fix's re-read only if the file is valid | Accept |
| D8 | Stripes jump a column from title to game | Cosmetic | source | Same start column | P2 |
| D9 | BEST runs ahead of SCORE during the count-up | Cosmetic, 0.45 s | source | Use the shown score for BEST | P2 |
| D13 | No sound device: one stderr line per sound | Noise in a terminal; game runs | QA run, 28 November | Document | P2 |
| R8 | Focus lost with a key held may block the automatic pause | Unverified | source | Verify on a desktop | P2 |

No P0 defect was found. None of the open defects affects the rules.

## Previously reported, verified fixed

D1 (Space hard-drops the first piece), D2 (best lost on window close), D3 and
D4 (rotation), D5 (frame-rate-dependent gravity), D6 (a long frame locks the
piece), D12 (docs). Details and evidence in the
[audit](IMPLEMENTATION_AUDIT.md#previous-qa-findings-re-checked).

## What the tests cover

| Area | Tests | Covered | Not covered |
| --- | --- | --- | --- |
| Rules (`main.rs`) | 42 | Generator, seeding, gravity, frame-rate independence, key repeat, lock delay and resets, rotation and kicks, clears, scoring, level, game over, idle pause, restart rule, song choice | `main` itself: title to play, R, Esc, M, quit-and-save. These were checked by running, once. |
| Effects (`fx.rs`) | 21 | Timings, clear sequence, knock cap, arrival, hurry | Pixels |
| Sound (`sound.rs`) | 17 | Every event's cue, ducks, pause, ending fade, title fade | The mixer (covered by the bench) |
| Best score (`best.rs`) | 2 | Read, write, unreadable file | Atomicity, concurrent writers, per-OS paths |
| Staging (`stage.rs`) | 4 | Each stage | - |
| Drawing (`tile.rs`, `ui.rs`, `title.rs`) | 0 | - | Everything; checked by screenshots |

There is no coverage tool in the toolchain; the table is from reading the
tests. The gap that matters is the main loop. It is small and was verified by
running, but a regression there (the D1 kind) would not be caught. The
smallest guard is to move the title-to-play transition into a function that
takes an `Input` and test it (roadmap R-4, with the best-score fix).

## Performance

| Question | Answer | Evidence |
| --- | --- | --- |
| 60 fps with tiles on a full well | Yes on the author's laptop | author |
| Draw cost | About 11 shapes a tile, 264 tiles at most: under 3,000 untextured shapes, plus up to 320 fragments | source |
| Anywhere else | Unknown | none |

No optimisation is justified without a slow machine showing a problem.

## Build and release

| Item | State | Needed for a first release |
| --- | --- | --- |
| CI | **None** (no `.github/`) | Yes: `mise run check` on Linux for every pull request |
| Toolchain | `rust = "latest"` in `mise.toml`; built here with 1.97.0 | Pin a version (`rust-toolchain.toml`) so builds repeat |
| Dependencies | One: macroquad 0.4 (0.4.16 locked); `Cargo.lock` committed | Good |
| Linux | Built and run | Release binary |
| Windows, macOS | Type-check only | Build and **run once** each before claiming support; or release Linux only |
| Version | 0.1.0 in `Cargo.toml`; no tag | Tag |
| Release notes | None | A short CHANGELOG |
| Binaries | None published | A release workflow attaching binaries |
| Icon | Default | Optional (`pf-0gj.4`) |

Release engineering proportionate to the game: one workflow file for CI, one
for releases on a tag, a CHANGELOG, a smoke-test checklist. No installers,
no signing, no auto-update.

### Smoke test per platform (before tagging)

1. Launch from the downloaded binary. Title shows, theme plays.
2. Space starts; the first piece is at the top.
3. Move, turn, soft drop, hard drop; clear a row; score shows +100.
4. P pauses; M mutes and the panel shows it; P resumes.
5. Let a game end; the card shows the score; R restarts; Esc returns to the
   title.
6. Close the window mid-game with a new best; relaunch; BEST shows it.
7. Leave the keys for 8 s; the game pauses itself.

## Release readiness

| Area | Ready? |
| --- | --- |
| Rules and reliability | Yes, after the small best-score fix |
| Visuals | Yes on the author's laptop; HiDPI and small screens unverified |
| Accessibility | **No**: reduced motion missing, mute state invisible |
| Audio | Yes |
| Validation with people | **No**: no playtest yet |
| Build and distribution | **No**: no CI, no tag, no binaries, two of three platforms never run |
