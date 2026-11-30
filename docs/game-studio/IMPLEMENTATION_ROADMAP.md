---
title: Implementation roadmap
description: The work packages of Stage B in order, with what each changes, what it depends on, its risks and the test that says it is done. Stage B starts only when this proposal is approved.
source:
  - docs/game-studio/DECISIONS.md
  - docs/game-studio/QA_FINDINGS.md
  - src/main.rs
  - src/fx.rs
  - src/sound.rs
  - src/title.rs
---

# Implementation roadmap

> **Status, 30 November 2026.** Stage B is finished: packages 0 to 10 are merged (PRs #9 to #20), with one part open: the reduced-motion switch of package 6. The status of each package, checked against the code, is in the [Phase 2 implementation audit](phase-2/IMPLEMENTATION_AUDIT.md). The first table below numbers improvements by value, not by package. The next programme is the [Phase 2 roadmap](phase-2/NEXT_ITERATION_ROADMAP.md).

Stage B, as proposed before it started. Each package is one pull request, builds, passes
`mise run check`, and updates the reference pages it makes stale. Rules come
before looks. Decision numbers refer to [Decisions](DECISIONS.md).

## The ten improvements, by value

| # | Improvement | Gameplay | Visual | Cost |
| --- | --- | --- | --- | --- |
| 1 | Predictable rotation: centred pivot, upward kick (G1, G2) | High | - | M |
| 2 | A landing outline that can be seen (V2) | High | Medium | S |
| 3 | A visible, audible touchdown and lock delay (F1) | High | Medium | M |
| 4 | Multi-row clears with their own structure (F3) | Medium | High | M |
| 5 | Fewer repeated shapes (G4) | Medium | - | S |
| 6 | An even speed curve (G6) | Medium | - | S |
| 7 | Palette, duller stack, size marks (V3, V4, V5) | Medium | High | M |
| 8 | One real typeface and a panel hierarchy (V6, V7) | Low | High | M |
| 9 | Cut-tile cells (V1), behind a prototype (V8) | - | High | M |
| 10 | A testable game loop, and the two defects of this week fixed (G7, D1, D2) | Enables the rest | - | M |

## Work packages, in order

| WP | Content | Files | Depends on | Done when |
| --- | --- | --- | --- | --- |
| 0 | Foundations. A seedable generator per `Game`; `Game::update(input, dt)`; `dt` clamped to 0.1 s; D1 (Space on the title) and D2 (best score lost on close) fixed; the bench checks all three songs (A3); stale pages corrected. No rule changes. | `src/main.rs`, `tools/sound/bench.py`, docs | - | A fixed seed gives a fixed sequence of pieces in a test; `update` is driven by tests for gravity, key repeat and lock delay; a test for each defect. |
| 1 | Rotation: G1, then G2. | `src/main.rs`, `docs/reference/rotation-and-kicks.md` | 0 | `tools/studio/rotation.py` figures reproduced by unit tests over every shape: no refusal at a wall, 2.1% or less on a flat floor, an upward kick spends a reset. The preview does not move. |
| 2 | Generator: G4. | `src/main.rs` | 0 | A seeded test: over 100,000 pieces, repeats of either of the last two at 3% or less, and each shape's share within 1 point of today's. |
| 3 | Speed: G6. | `src/main.rs` | 0 | A table test of the interval per level; rows per second at 30, 60 and 144 frames a second within 5% of each other. |
| 4 | Outline, palette, duller stack: V2, V3, V5, V7. | `src/main.rs`, `src/title.rs` | - | Measured contrast of the outline 3:1 or more for all three colours; screenshots of the seven staged scenes reviewed side by side with today's. |
| 5 | Touchdown and refusal: F1, F2, with the sound for `Landed`. | `src/main.rs`, `src/fx.rs`, `src/sound.rs`, `audio/sfx.py` | 0, 1 | Unit tests in `fx` and `sound`; a bench session for the new cue; the lock delay is visible in a frame capture. |
| 6 | Multi-row clear and motion budget: F3, F4, F5. | `src/fx.rs` | 5 | The stack is drawn true within 444 ms for 2 to 5 rows, in a test; the existing hurry tests pass unchanged; no frame whitens more than the cleared rows. |
| 7 | Type and panel: V6, the panel hierarchy, level progress, overlays. | `src/main.rs`, `src/title.rs`, `assets/` | 4 | Screenshots; no text clipped at any score up to 9,999,999. |
| 8 | Tiles and size marks: V1, V4, after the prototype of V8. | `src/main.rs`, `src/fx.rs`, `src/title.rs` | 4, 6 | Frame captures of a move, a turn, a hard drop and a 4-row clear show no gap, overlap or flicker; 60 frames a second holds with a full well. |
| 9 | Title, arrival, end: the wordmark, the size legend, the first piece's arrival, the song's fade at the end (A2), the theme first (A1). | `src/title.rs`, `src/fx.rs`, `src/sound.rs`, `src/main.rs` | 7 | Unit tests on the desk; screenshots. |
| 10 | Presentation: README, screenshots, `PRODUCT.md`, the reference pages. | docs | all | `mkdocs build --strict`; every screenshot is of the shipped build. |

CI and a first tagged release are the existing beads `pf-5bz` and `pf-0gj`.
They are not part of this programme but WP 0 makes CI worth having: it should
land beside it.

## Risks

| Risk | Package | Mitigation |
| --- | --- | --- |
| The auto-player is not a person. G2, G4 and G6 may feel different from what the numbers say. | 1, 2, 3 | Each is one constant or one rule, behind tests, and can be reverted alone. The author plays each package before the next. |
| The upward kick lets a piece climb. | 1 | It spends a lock reset; a test stalls a piece and shows it locks. |
| Tiles break under squash, spin or break-up, or cost frames. | 8 | The prototype gate (V8). The rest of the identity does not depend on it. |
| A new typeface renders badly at small sizes or on a dense display. | 7 | Check at scale 1 and 2 before embedding; the pixel font remains the fallback. |
| The sound bench cannot take apart a recording that holds a new cue until the cue is added to it. | 5 | Add the cue to the bench in the same package. |
| Nobody can listen. | 5, 9 | Every audio change ships with a file for the author to hear. |
| Scope creep toward a settings screen. | all | [Decisions](DECISIONS.md), "Deliberately not changed". |

## Validation, for every package

1. `mise run check`, and `mise run sound-check` if sound changed.
2. The manual checklist in [QA findings](QA_FINDINGS.md).
3. Screenshots of the staged scenes, before and after, for any change that is
   seen.
4. Deviations from this proposal recorded in [Decisions](DECISIONS.md).
