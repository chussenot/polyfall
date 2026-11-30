---
title: Executive summary, Phase 2
description: Where Polyfall stands after Stage B, what improved, what remains, the release recommendation and the five actions that matter most.
source:
  - docs/game-studio/phase-2/IMPLEMENTATION_AUDIT.md
  - docs/game-studio/phase-2/NEXT_ITERATION_ROADMAP.md
---

# Executive summary, Phase 2

**Recommendation: ready after a small refinement.** The game itself is in
good shape. What stands between it and a release is one accessibility
feature, two small reliability fixes, a release pipeline, and the first
evidence from people other than the author.

## Current state

All ten Stage B work packages are on master (PRs #9 to #20). Every gate
passes: formatting, clippy, 85 tests, the documentation build, the sound
bench. The author has played it on a laptop and found sound, frame rate and
display good.

## What has improved, and is now good

- **Rotation is predictable.** Centred pivot and kicks: a human-paced
  simulated player had 0.07% of its turns refused. On 28 November, 31% of
  pieces resting on an empty floor could not turn.
- **The generator is fair and varied.** 19 shapes; a careful player survived
  every one of 100 seeded games to the cap; repeats of the previous shape
  2.5%.
- **The board reads.** Visible outline, palette that survives colour-blind
  simulation, size marks that work in greyscale, a well with an edge.
- **Feedback is complete.** Touchdown, lock delay, refusal, multi-row clears
  all seen and heard, and effects never touch the rules.
- **One identity.** Type, panel, title, tiles and three songs share one
  language.
- **Every gameplay defect found on 28 November is fixed**, including Space
  dropping the first piece and a best lost on closing the window (both
  verified by running).

## What remains

| | Item | Priority |
| --- | --- | --- |
| Evidence | No person except the author has played this version | P0 |
| Release | No CI, no tag, no binaries; Windows and macOS type-check but have never run | P0 |
| Accessibility | No reduced-motion mode; mute state invisible in a game | P1 |
| Reliability | Best-score write not atomic; two instances overwrite each other | P1 |
| Display | Small on 4K Linux; text possibly soft on Retina (unverified) | P1, author's call |
| Open questions for the playtest | Falling vs locked contrast (1.14), counter-rotation, objective not stated, flat difficulty after level 16 | Decide on evidence |

## Top five actions

1. **Run the five-person playtest** with the [protocol](GAMEPLAY_VALIDATION.md#human-playtest-protocol-stage-f).
2. **Add the reduced-motion key** (R-2).
3. **Add CI and pin the toolchain** (R-11).
4. **Make the best score safe and the mute state visible** (R-4, R-3).
5. **Build, smoke-test and tag 0.1.0** on the platforms the author chooses
   (R-12), with the window scaling (R-5) if approved.

## What not to do

No new mechanics, modes, menus, tutorial, piece types, scoring changes,
music, telemetry or refactors. The game does not need to be bigger.

## Documents

[Implementation audit](IMPLEMENTATION_AUDIT.md) ·
[Gameplay validation](GAMEPLAY_VALIDATION.md) ·
[Visual and UX validation](VISUAL_UX_VALIDATION.md) ·
[Audio validation](AUDIO_VALIDATION.md) ·
[QA and release readiness](QA_RELEASE_READINESS.md) ·
[Next iteration roadmap](NEXT_ITERATION_ROADMAP.md) ·
[Studio decisions](STUDIO_DECISIONS.md)
