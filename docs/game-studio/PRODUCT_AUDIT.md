---
title: Product audit
description: The Studio Director's assessment of Polyfall at the start of the game-studio programme, consolidating five specialist investigations, with what is strong, what is weak and what each claim rests on.
source:
  - src/main.rs
  - src/fx.rs
  - src/title.rs
  - src/sound.rs
  - src/best.rs
  - tools/studio/shapes.py
  - tools/sound/bench.py
---

# Product audit

Stage A of the game-studio programme. Five specialists investigated the
repository at `d98f628` and each wrote one document. This page consolidates
them. Nothing in the game was changed.

| Discipline | Document | Method |
| --- | --- | --- |
| Game design, gameplay engineering | [Gameplay design](GAMEPLAY_DESIGN.md) | Source reading; exact enumeration and a 1,000,000-piece simulation of the generator; an auto-player over five generators, four scoring models and two speed curves (`tools/studio/`) |
| Art direction, UI and UX | [Visual identity](VISUAL_IDENTITY.md) | Screenshots of the running game; contrast and colour-blindness measurements; five mock-ups |
| Game feel | [Game feel](GAME_FEEL.md) | `src/fx.rs` read in full; frame captures of every event |
| Audio | [Audio direction](AUDIO_DIRECTION.md) | Source reading; the sound bench over all four pieces of music |
| QA | [QA findings](QA_FINDINGS.md) | All gates run; code review; run-time probes on a virtual display |

## What the product is

A falling-block game of 3,690 lines of Rust in six files, on macroquad 0.4,
with one direct dependency. Pieces are random connected shapes of 3 to 5 cells
in a well of 12 by 22. It opens on a title screen, one key from play. It has
59 unit tests, a documentation site, and a sound bench that records the running
game. It has no CI, no tagged release and no binary to download.

## Strengths to preserve

| Strength | Evidence |
| --- | --- |
| The generator's unequal distribution is the game. 19 free shapes, from a corner of 3 cells (22.2%) to a bar of 5 (0.56%). An auto-player clears 93 lines with it and 28 with a uniform one. | [Gameplay design](GAMEPLAY_DESIGN.md), `tools/studio/shapes.py`, `bot.py` |
| Scoring is one rule, `rows² × 100`, and already rewards planning: an auto-player that builds for big clears takes 18% fewer lines and 19% more points. | [Gameplay design](GAMEPLAY_DESIGN.md) |
| Rules, effects and sound are separate by construction. `Game` pushes events; `Fx` and `Desk` only listen. | `src/main.rs`, `src/fx.rs`, `src/sound.rs` |
| The effects already carry weight where it matters: move and turn catch-up, the hard-drop impact, the one-row clear, the level-up and the end of a game. | [Game feel](GAME_FEEL.md) |
| The sound is restrained and measured. Two materials, three tuned notes, 2.1 dB of headroom in the worst case, four pieces of music at the same loudness. | [Audio direction](AUDIO_DIRECTION.md) |
| Text contrast is high: 14.98 for text, 5.13 for labels. | [Visual identity](VISUAL_IDENTITY.md) |
| One key from launch to play. | `src/title.rs` |

## Weaknesses, ranked

| # | Weakness | Evidence | Discipline |
| --- | --- | --- | --- |
| 1 | Rotation is unpredictable. The pivot is the first cell grown, the most central cell of the piece for only 49.5% of pieces; a turn shifts the piece 1.03 cells on average. On a flat floor 30.7% of turns are refused, because no kick goes up. | `Game::rotate`, `random_piece`; `tools/studio/rotation.py` | Gameplay, QA |
| 2 | The landing outline, the most important aid in a game of unfamiliar shapes, is the faintest thing in the well: contrast 2.10 for blue and 2.64 for orange, under the 3:1 a graphic needs. | [Visual identity](VISUAL_IDENTITY.md) | Art |
| 3 | The lock delay of 0.5 s is invisible and silent. Nothing shows that a piece has touched down, how long is left or how many resets remain. | [Game feel](GAME_FEEL.md), [Audio direction](AUDIO_DIRECTION.md) | Feel, Audio |
| 4 | A multi-row clear is a one-row clear with more of everything. It has no structure of its own and ends on nothing. | [Game feel](GAME_FEEL.md) | Feel |
| 5 | Repeats. 11.0% of pieces repeat the one before; two of the three pieces on screen are alike 29.8% of the time. In a game about unfamiliar shapes this reads as a fault. | `tools/studio/shapes.py` | Gameplay |
| 6 | The speed curve is flat, then a wall, then flat: steps of 9 to 17% per level, then 44, 29 and 40% at levels 10 to 12, then nothing after 110 rows. | `Game::gravity`; `tools/studio/difficulty.py` | Gameplay |
| 7 | The typeface is macroquad's built-in pixel font at nine sizes: the one retro element in a game that is otherwise not retro. The falling piece and the stack are drawn alike. Size is told by colour alone. | [Visual identity](VISUAL_IDENTITY.md) | Art |
| 8 | A refused move or turn draws nothing. | `Fx::on`, `Event::Blocked` | Feel |
| 9 | Three songs in three styles, picked at random, are not one musical identity. | [Audio direction](AUDIO_DIRECTION.md) | Audio |
| 10 | The game loop cannot be tested: `Game::update` reads the keyboard and the clock, the random generator is global, `dt` is unclamped. Rotation has four test cases. | [QA findings](QA_FINDINGS.md) | QA |

## Defects

Found by QA, none high. The first two were introduced this week.

| Id | Severity | Defect |
| --- | --- | --- |
| D1 | Medium | Space on the title screen starts a game and hard-drops its first piece in the same frame. |
| D2 | Medium | Closing the window during a game loses a new best score. |
| D3 | Medium | Refused turns on the floor and on the spawn row (weakness 1). |
| D5 | Low | Soft drop is 15 rows a second at 30 frames a second and 24 at 144. |
| D6 | Low | A stalled frame locks a resting piece at once. |

The rest, D4 and D7 to D13, are in [QA findings](QA_FINDINGS.md).

## Underused features

- The staging keys and the sound bench can drive any scene. They make a visual
  regression check cheap; none exists.
- `Event` carries enough for effects and sound to answer more than they do:
  `Blocked` has no visual, `Moved` knows its direction.
- The level has ten rows of progress the panel never shows.

## Limits of this audit

- Nobody listened. Every audio judgement is a measurement or a reading of a
  score.
- Nobody played for long. Gameplay figures come from an auto-player, which is a
  proxy: it ignores kicks, slides and previews.
- Everything was observed on a virtual display at scale 1, on Linux.
- The mock-ups are pictures of a resting state. The proposed tiles have not
  been drawn by the game, squashed, spun or broken up.
