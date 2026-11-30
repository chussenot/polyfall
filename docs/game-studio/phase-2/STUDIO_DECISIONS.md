---
title: Studio decisions, Phase 2
description: Each role's assessment, where the roles disagreed and how the Studio Director resolved it, the proposals rejected and why, and the decisions that belong to the author.
source:
  - docs/game-studio/phase-2/NEXT_ITERATION_ROADMAP.md
---

# Studio decisions, Phase 2

## Each role's assessment

| Role | Assessment | Wants |
| --- | --- | --- |
| **Game Designer** | The rules deliver the proposition: 19 shapes, no unfair sequence, refusals at 0.07%, an exact outline. Unknown: whether people enjoy reading new shapes or tire of it; whether they get the scoring incentive; how long real games last, since difficulty stops rising at level 16. | The playtest before any rules change. No new mechanics. Counter-rotation only on evidence. |
| **Gameplay Engineer** | Every gameplay defect from 28 November is fixed and tested. Open: the best-score write is not atomic and two instances can overwrite each other; the main loop has no test. | R-4. A pinned toolchain and CI before more changes. |
| **Art Director** | The identity holds in every condition captured, in colour and in greyscale. One weakness: falling and locked tiles differ by a contrast of 1.14 to 1.22. Text may be soft on Retina; the game is small on 4K Linux. | `SETTLED` to 0.18 now; R-5. |
| **UI / UX Designer** | First contact is fast: one key, every control listed. The objective is never stated. Mute is invisible in a game. No reduced motion. | R-2 and R-3 now; R-9 on evidence. |
| **Game Feel / Animation** | Input is answered in the same frame; effects never block a key. The motion budget is high for sensitive players: knock, fragments, 0.4 s collapse. | R-2, with light kept and motion removed. |
| **Audio Director** | No demonstrated problem; the author found it fine. Long sessions repeat a 90-second song about eight times. | Mute visible (R-3). Ask about repetition in the playtest. Nothing else. |
| **QA Engineer** | No P0 defect. The largest gaps are not code: no person but the author has played, no CI, two platforms never run. | R-1, R-11, R-12 before calling it released. |

## Disagreements and their resolution

| # | Disagreement | Positions | Studio Director's decision |
| --- | --- | --- | --- |
| X-1 | Make the stack duller now? | Art: yes, 0.18, the contrast is measurably weak. Game Feel and QA: no one has been confused; the piece moves and is outlined. | **Wait for the playtest (O-5).** One constant; it costs nothing to do later and the evidence is cheap to get. |
| X-2 | Counter-clockwise key? | Game Designer: 15% of placements need three presses; standard in the genre. UX: every key added is a row in the list and a thing to learn. | **Wait for the playtest (O-3, O-11).** Stage A's G3 stands until people show the need. |
| X-3 | Resizable window before release? | Art and UX: the game is unreadably small on a 4K Linux screen and text may be soft on Retina. Engineer: unverified on hardware; it is the largest code change proposed. | **Recommend it (P1), but it is the author's call (D4)**, because it changes what "the window" is. If the release is Linux on ordinary laptops only, it can wait. |
| X-4 | Speed ceiling at level 16 | Game Designer: a skilled player's game can last an hour at flat difficulty, against "a few minutes". Director: the evidence is a bot. | **No change.** Measure real game lengths first (O-6). |
| X-5 | Reduced motion: also remove flashes? | UX: flashes are the photosensitive risk. Game Feel: the touchdown line and warming carry information. | **Keep information-bearing light; cap the large clear flash at 40%**, no sweep fronts. |

## Rejected proposals

| Proposal | Why not |
| --- | --- |
| Hold piece, combos, streaks, power-ups | No evidence of a gameplay problem they would solve; each adds a rule to learn. |
| A settings screen for reduced motion and volume | A key does the job; a screen is a menu, against one key to play. |
| A tutorial | The controls are on screen. If the objective is missed, one line fixes it (R-9). |
| A uniform shape mix | Measured in Stage A to make the game far harder; nothing new argues for it. |
| Changing the score rule | G5 stands; the only open question is whether people notice it. |
| New music, a music variant now | No reported problem. Revisit only on playtest evidence. |
| Telemetry or analytics | Out of scope by the brief; the harness and the playtest answer the questions. |
| Splitting `main.rs` | No player benefit before release. |
| Performance work | No slow machine has shown a problem. |

## Decisions requiring the author

The author approved the roadmap on 30 November with the default of each
decision below: **Linux only** for 0.1.0, no counter-clockwise key until the
playtest shows the need, **F** for reduced motion, a resizable window before
release, the author runs the playtest before tagging, version 0.1.0, beads
kept local.

| # | Decision | Studio recommendation | Default if not answered |
| --- | --- | --- | --- |
| D1 | Which platforms does the first release claim? | Linux, Windows and macOS, each run once before tagging. If no Windows or Mac is available to run it, claim Linux only. | Linux only |
| D2 | Counter-clockwise key | Decide after the playtest | No key |
| D3 | Reduced-motion key and label | **F**, "motion: full / less", shown on the title and the pause card | F |
| D4 | Resizable, letterboxed window (R-5) | Yes, before release | Yes |
| D5 | Who runs the playtest, and when | The author, with five people, on the build after R-2 to R-5 | Author, before tagging |
| D6 | Version of the first release | 0.1.0 | 0.1.0 |
| D7 | Push the beads database to the remote | Only if others will track work in it | Leave local |
