---
title: Next iteration roadmap
description: Phase 2, the proposed refinement programme. The smallest set of changes that would let the studio recommend a release, in order, with owners, dependencies, acceptance criteria and explicit non-goals. Nothing here starts before the author approves it.
source:
  - docs/game-studio/phase-2/STUDIO_DECISIONS.md
  - docs/game-studio/phase-2/QA_RELEASE_READINESS.md
---

# Next iteration roadmap

**Status: approved by the author on 30 November 2026, with the default answer
to every decision in [Studio decisions](STUDIO_DECISIONS.md#decisions-requiring-the-author):
the first release is for Linux only.** One item is one pull
request. Every rules change gets a regression test; every visual change gets
before and after captures; every PR passes `mise run check` and updates the
pages it makes stale.

## Prioritised table

| Priority | # | Recommendation | Role | Player impact | Complexity | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| P0 | R-1 | Run the human playtest (5 people) | QA, Game Designer | Decides R-6, R-9, R-10 and the release | Author's time, no code | No one but the author has played this version |
| P0 | R-11 | CI on every pull request; pin the toolchain | QA, Gameplay Engineer | None directly; stops regressions shipping | S | No `.github/`; `rust = "latest"` |
| P0 | R-12 | Release: build and run on each declared platform, CHANGELOG, tag, binaries | Producer, QA | Others can play it | M | Windows and macOS never linked or run |
| P1 | R-2 | Reduced-motion key, kept between runs | Game Feel, UX | Players sensitive to motion can play | M | F4 left open; [table](VISUAL_UX_VALIDATION.md#reduced-motion-the-smallest-coherent-version) |
| P1 | R-3 | Show the mute state in a game | UX, Audio | No "is it broken?" moment | XS | D7, source |
| P1 | R-4 | Best score: atomic write, keep the larger of file and memory; test the title-to-play transition | Gameplay Engineer, QA | A best is never lost | S | D11, source; main loop untested |
| P1 | R-5 | Resizable, letterboxed window; text rasterised at real pixel size | Art, UX, Engineer | Readable on 4K Linux, sharp text on Retina, fits 720p | M | miniquad source; Xvfb with `Xft.dpi` 192 |
| P2 | R-7 | Real-rules measurement harness in the repository | Game Designer, QA | None directly; guards the balance | S | [Harness](GAMEPLAY_VALIDATION.md#measurement-framework-stage-g) |
| P2 | R-13 | Stripes on the same column; BEST follows the shown score | Art | Polish | XS | D8, D9 |
| P2 | R-8 | Relabel or retire `tools/studio/*.py` | Game Designer | None | XS | They model the rules of 28 November |
| P2 | R-14 | Document the no-sound-device output and the 3-cell share | QA | None | XS | D13; sim |
| If playtest shows it | R-6 | `SETTLED` 0.10 → 0.18 | Art | Falling piece stands out from the stack | XS | Contrast 1.14 → 1.28 |
| If playtest shows it | R-9 | Objective in the title's tagline | UX | Faster first comprehension | XS | Not stated anywhere |
| If playtest shows it | R-10 | Counter-clockwise turn key | Game Designer | One press instead of three on 15% of pieces | S | sim: 14.8% need three turns |

## Order and dependencies

```mermaid
flowchart LR
    R11["R-11 CI"] --> R2["R-2 Reduced motion"]
    R11 --> R3["R-3 Mute state"]
    R11 --> R4["R-4 Best score"]
    R2 --> R5["R-5 Window scaling"]
    R1["R-1 Playtest"] --> C["R-6 / R-9 / R-10, only if shown"]
    R3 --> R12["R-12 Release"]
    R4 --> R12
    R5 --> R12
    C --> R12
```

R-1 runs in parallel with everything: it needs a build, not the changes.
Running it on the build after R-2 to R-5 is better if the timing allows,
because the playtest should see what will ship.

## Items

### R-11 · CI and a pinned toolchain

- `rust-toolchain.toml` with the version the project builds with today
  (1.97.0), and `mise.toml` pointing at it.
- `.github/workflows/check.yml`: on pull requests and pushes to master, on
  Ubuntu: install ALSA headers, `cargo fmt --check`, clippy with and without
  features, `cargo test --all-features`, `mkdocs build --strict`. Build (not
  run) on Windows and macOS.
- **Done when** a pull request shows the check, and a deliberate clippy
  failure on a branch turns it red.

### R-2 · Reduced motion

- One key (proposed **F**) toggles it at any time, like M. The title and the
  pause card show its state. Kept in the data directory beside the best
  score, in its own small file.
- `Fx` takes a `motion: bool`; each effect in the
  [table](VISUAL_UX_VALIDATION.md#reduced-motion-the-smallest-coherent-version)
  checks it. Rules and timing untouched: `Game` never sees it.
- **Done when** unit tests show, with reduced motion: no knock, no slide or
  spin offset, no fragments, the stack drawn true on the frame after a clear,
  and the clear flash capped; the choice survives a restart; frame captures
  of a move, a turn, a hard drop and a four-row clear in both modes.

### R-3 · Mute state

- The in-game key row reads "sound on" while muted, matching the title.
- **Done when** screenshots muted and unmuted; no rules or sound change.

### R-4 · Best score robustness

- `best::save` writes a temporary file in the same directory and renames it.
  Before writing, it re-reads the file and writes the larger value, and the
  game shows that value.
- The title-to-play transition becomes a function of `Input`, so a test can
  prove the starting key does not reach the first piece.
- **Done when** tests: a save over a larger value on disk keeps the larger;
  an interrupted write leaves the old file; the start key is not a drop.

### R-5 · Window scaling (if the author approves it)

- `window_resizable: true`. Each frame, the 560 × 660 view is fitted into the
  window with bars on two sides, never stretched.
- `Type` draws glyphs at `size × pixels per unit` with a matching
  `font_scale`, so text is sharp at any scale.
- **Done when** captures at 560 × 660, 1120 × 1320 and a wide window; text
  is sharp at 2x; a 720p screen shows the whole game.

### R-12 · Release

- `.github/workflows/release.yml` on a `v*` tag: build release binaries for
  the declared platforms and attach them.
- `CHANGELOG.md` for 0.1.0, written from the merged PRs.
- The smoke test in [QA](QA_RELEASE_READINESS.md#smoke-test-per-platform-before-tagging)
  run by a person on each declared platform.
- **Done when** a tag produces downloadable binaries that pass the smoke
  test on every platform the README claims.

### R-7 · Measurement harness

- `#[derive(Clone)]` on `Game`, `Piece`, `Rng`; the greedy player from
  [`assets/measure.rs`](assets/measure.rs) as an ignored test module.
- One fast assertion in the normal suite (10 seeded games, 500 pieces, all
  survive; shape mix within bounds).
- **Done when** `cargo test --release -- --ignored balance` reproduces the
  tables in [Gameplay validation](GAMEPLAY_VALIDATION.md).

### R-6, R-9, R-10 · Conditional

Each is built only if the playtest shows the problem in two people or more
(see [what the results decide](GAMEPLAY_VALIDATION.md#what-the-results-decide)).
R-10 adds one key (Z, with Up staying clockwise), a key-list row and the
rotation tests mirrored.

## Explicit non-goals

- New mechanics: hold, combos, streaks, power-ups, modes, garbage rows.
- A settings screen or menu. Reduced motion and mute are single keys.
- A tutorial or onboarding flow.
- New piece types, a uniform generator, a bag of sizes.
- Scoring changes.
- New music or sound effects.
- Telemetry, analytics, online scores.
- Splitting `main.rs` (bead `pf-zj8`): no player benefit before release.
- Installers, code signing, auto-update.
- Renaming effect durations (F5): no player benefit.
