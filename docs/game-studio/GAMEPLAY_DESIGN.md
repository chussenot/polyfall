---
title: Gameplay design
description: Measurements of Polyfall's piece generator, rotation, scoring and fall speed, taken from simulations of the code as it stands, with the gameplay changes they support, a prioritised backlog and a list of what must not change.
source:
  - random_piece
  - Game::rotate
  - Game::sidestep
  - Game::descend
  - Game::gravity
  - Game::lock
  - Game::level
  - Game::repeats
  - Game::tick_idle
  - LOCK_DELAY
  - LOCK_RESETS
  - tools/studio/polysim.py
  - tools/studio/shapes.py
  - tools/studio/rotation.py
  - tools/studio/bot.py
  - tools/studio/difficulty.py
---

# Gameplay design

Stage A: investigation and design. No game code was changed. Every number
below comes from a script in `tools/studio/` that re-implements the code named
beside it; every script is seeded and prints the tables shown here.

| Script | Reproduces | Run time |
| --- | --- | --- |
| `python3 tools/studio/shapes.py` | Sections 1 and 2: shapes, generators | 2 min |
| `python3 tools/studio/rotation.py` | Section 3 | 1 min |
| `python3 tools/studio/bot.py all` | Sections 2, 4 and 5: the auto-player | 4 min on 4 cores |
| `python3 tools/studio/difficulty.py` | Section 5: speed table | 1 s |

The rules are stated on [Game rules](../reference/game-rules.md) and
[Rotation and kicks](../reference/rotation-and-kicks.md). They were checked
against `src/main.rs` again for this page; line numbers refer to that file.

## Findings in short

1. **Rotation is the weak point, not the generator.** A piece resting on a flat floor refuses 30.7% of turns, because no kick moves a piece up (`:178`). The pivot is the first cell generated (`:74`), which is a most central cell for only 49.5% of pieces; a turn moves the shape's bounding box by 1.03 cells on average and by up to 2.83.
2. **The generator makes 19 shapes with very unequal shares, and that is healthy.** The small corner is 22.2% of pieces, the straight five 0.56% (ratio 40). Making the 19 shapes equally likely cuts the bot's game from 93 lines to 28. The bias toward compact shapes is what keeps random pieces playable.
3. **Repeats are the one visible flaw of the generator.** 11.0% of pieces repeat the previous shape, and in 29.8% of moments two of the three pieces on screen are the same shape. One redraw on a recent repeat brings these to 2.5% and 7.2% for 2% fewer bot lines.
4. **The score rule already rewards planning.** A bot that holds out for two rows clears 18% fewer lines and scores 19% more. A streak bonus, a level multiplier and drop points each shrink or reverse that. Keep `rows² × 100`.
5. **The speed curve is flat, then a wall, then flat for ever.** Each of the first six levels is 9% to 17% faster than the one before; shown levels 10 to 12 are 44%, 29% and 40% faster at 60 Hz. From 110 lines nothing changes.

## 1. Shape generation

`random_piece` (`:72-89`): `n` uniform in 3..5; start with `(0, 0)`; choose a
cell of the piece and one of four directions, add the neighbour if new; repeat
until `n` cells. `polysim.grow` is the same algorithm. Shares are also computed
exactly: an empty neighbour cell is added with probability proportional to the
number of piece cells it touches. Names are the usual polyomino letters with
the cell count; V3 is the three-cell corner.

1,000,000 pieces, seed 20261130. "Always overhangs" means that in every turn
state the shape leaves an empty cell under itself on a flat floor.

| shape | cells | simulated | exact | exact within its size | frequency | box | fill | fixed forms | always overhangs |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| V3 | 3 | 22.225% | 22.222% | 2/3 | 1 in 4 | 2x2 | 0.75 | 4 |  |
| P5 | 5 | 13.283% | 13.333% | 2/5 | 1 in 8 | 2x3 | 0.83 | 8 |  |
| I3 | 3 | 11.149% | 11.111% | 1/3 | 1 in 9 | 1x3 | 1.00 | 2 |  |
| L4 | 4 | 11.110% | 11.111% | 1/3 | 1 in 9 | 2x3 | 0.67 | 8 |  |
| T4 | 4 | 8.345% | 8.333% | 1/4 | 1 in 12 | 2x3 | 0.67 | 4 |  |
| S4 | 4 | 5.568% | 5.556% | 1/6 | 1 in 18 | 2x3 | 0.67 | 4 | yes |
| O4 | 4 | 5.562% | 5.556% | 1/6 | 1 in 18 | 2x2 | 1.00 | 1 |  |
| Y5 | 5 | 3.896% | 3.889% | 7/60 | 1 in 26 | 2x4 | 0.62 | 8 |  |
| F5 | 5 | 3.860% | 3.889% | 7/60 | 1 in 26 | 3x3 | 0.56 | 8 | yes |
| I4 | 4 | 2.793% | 2.778% | 1/12 | 1 in 36 | 1x4 | 1.00 | 2 |  |
| N5 | 5 | 2.222% | 2.222% | 1/15 | 1 in 45 | 2x4 | 0.62 | 8 | yes |
| L5 | 5 | 2.202% | 2.222% | 1/15 | 1 in 45 | 2x4 | 0.62 | 8 |  |
| T5 | 5 | 1.945% | 1.944% | 7/120 | 1 in 51 | 3x3 | 0.56 | 4 |  |
| Z5 | 5 | 1.123% | 1.111% | 1/30 | 1 in 89 | 3x3 | 0.56 | 4 | yes |
| W5 | 5 | 1.119% | 1.111% | 1/30 | 1 in 89 | 3x3 | 0.56 | 4 | yes |
| U5 | 5 | 1.112% | 1.111% | 1/30 | 1 in 90 | 2x3 | 0.83 | 4 |  |
| V5 | 5 | 1.100% | 1.111% | 1/30 | 1 in 91 | 3x3 | 0.56 | 4 |  |
| X5 | 5 | 0.835% | 0.833% | 1/40 | 1 in 120 | 3x3 | 0.56 | 1 | yes |
| I5 | 5 | 0.551% | 0.556% | 1/60 | 1 in 182 | 1x5 | 1.00 | 2 |  |

Shapes seen: 19 free (turns and mirror images counted as one), 27 one-sided
(turns only), 88 fixed (as drawn). The largest gap between simulated and exact
share is 0.050 percentage points.

Ratio most/least within a size: 2.0 for 3 cells (V3, I3), 4.0 for 4 cells (L4,
I4), 24.1 for 5 cells (P5, I5); 40.4 over all. Each size is a third of the
pieces (33.37%, 33.38%, 33.25%).

The entropy of the shape is 3.59 bits: as much variety as 12.0 equally likely
shapes. Four shapes (V3, P5, I3, L4) are 57.8% of all pieces.

| measure | value |
| --- | --- |
| mean bounding-box area (cells) | 5.51 |
| mean fill (cells / box area) | 0.761 |
| mean longest side | 2.84 |
| straight shapes I3+I4+I5 | 14.49% |
| straight of 4 or 5 cells | 3.34% |
| shapes that overhang in every turn (S4 F5 N5 W5 X5 Z5) | 14.73% |
| same free shape as the previous piece | 11.02% |
| same as either of the last 2 | 20.42% |
| same as any of the last 3 | 28.39% |
| two of the three pieces on screen alike (piece, next, after) | 29.8% |
| all three alike | 1.69% |

Pieces between two appearances (a drought):

| kind | mean | median | 90% | 99% | longest in 1,000,000 |
| --- | --- | --- | --- | --- | --- |
| one size (3, 4 or 5 cells) | 2.0 | 1 | 5 | 11 | 36 |
| any straight | 5.9 | 4 | 14 | 29 | 78 |
| straight of 4 or 5 | 28.9 | 20 | 67 | 134 | 297 |
| I4 | 34.8 | 24 | 80 | 161 | 388 |
| I5 | 180.5 | 123 | 411 | 870 | 1748 |

**Orientation at spawn.** The growth rule has no preferred direction, so every
turn and mirror image of a shape is equally likely. Measured: each fixed form
is within 0.9 percentage points of its uniform share for every shape (the
script prints the 19 rows and a chi-square for each; none is unusual). 31.1% of
pieces appear wider than tall, 31.1% taller than wide, 37.8% in a square box.
Height on appearing: 1 row 7.3%, 2 rows 51.6%, 3 rows 35.3%, 4 rows 5.6%,
5 rows 0.3%.

**The pivot.** The piece turns around `(0, 0)`, the first cell (`:65`, `:74`),
and appears with that cell in column 6 (`:85`).

| pivot | mean distance to box centre (cells) | mean distance to centroid | pivot is a most central cell | box centre appears in columns | within half a column of column 6 | farthest cell from pivot |
| --- | --- | --- | --- | --- | --- | --- |
| first cell (today) | 0.730 | 0.660 | 49.5% | 4.0 to 8.0 | 82.9% | 1: 59%, 2: 39%, 3: 3%, 4: under 0.5% |
| cell nearest the centroid | 0.477 | 0.373 | 100% | 5.0 to 7.0 | 99.5% | 1: 87%, 2: 13% |

What this means for play:

- The game is not "no fixed set": it is 19 shapes, 88 as drawn. The surprise
  comes from the unequal shares, the random turn and the hidden pivot.
- The bias is toward compact shapes that lie flat. Only 14.7% of pieces
  overhang in every turn. This is the reason random pieces are survivable.
- A straight piece of 4 or 5 is rare (1 in 30) and its droughts are long (99th
  percentile 134 pieces). A player cannot plan a deep well around one. That is
  a property of the game, not a defect: it rewards keeping the stack flat.

## 2. Candidate generators

| | Generator | Rule |
| --- | --- | --- |
| a | current | `random_piece` as it is |
| b | size bag | cell counts drawn from a shuffled `[3,3,4,4,5,5]`; growth unchanged |
| c | reject 2 | current, drawn again until the shape differs from both of the last two |
| d | uniform | each of the 19 free shapes equally likely; random turn, mirror and pivot |
| e | hybrid | current; if the shape equals either of the last two, draw **once** more and keep the result |

1,000,000 pieces each:

| generator | most likely | least likely | ratio | straight | always overhang | fill | repeat of last 1 | of last 2 | of last 3 | longest size drought | straight drought median / 99% / longest | I4-or-I5 drought median / 99% / longest |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| a current | 22.2% V3 | 0.55% I5 | 40.4 | 14.5% | 14.7% | 0.761 | 11.0% | 20.4% | 28.4% | 36 | 4 / 29 / 78 | 20 / 134 / 297 |
| b size-bag | 22.2% V3 | 0.56% I5 | 39.4 | 14.4% | 14.7% | 0.761 | 7.4% | 15.2% | 23.0% | 8 | 4 / 27 / 91 | 20 / 135 / 313 |
| c reject-2 | 17.2% V3 | 0.69% I5 | 24.9 | 15.0% | 17.2% | 0.757 | 0.0% | 0.0% | 12.5% | 27 | 4 / 23 / 62 | 17 / 106 / 274 |
| d uniform | 5.3% W5 | 5.23% Z5 | 1.0 | 15.7% | 31.5% | 0.717 | 5.3% | 10.3% | 15.0% | 103 | 4 / 26 / 70 | 6 / 41 / 101 |
| e hybrid | 18.7% V3 | 0.66% I5 | 28.4 | 14.8% | 16.5% | 0.758 | 2.5% | 4.8% | 16.2% | 30 | 4 / 25 / 62 | 18 / 112 / 285 |

Two of three on screen alike: a 29.8%, e 7.2%, c 0%.

### The bot

`bot.py` plays the rules of `src/main.rs`: the well, whole-row clears, the
spawn position, game over when the new piece does not fit (`:266`), the level
and the fall interval. For each piece it tries every turn state in every
column, drops it straight down, and keeps the placement that scores best on
summed column heights, rows cleared, holes and bumpiness (the widely published
weights -0.51, 0.76, -0.36, -0.18; not tuned for this game).

**The bot is a proxy, not a human.** It ignores kicks, slides under overhangs
and the two previews, never tires and never mis-keys. Left unlimited it plays
for thousands of lines, so the main comparison uses a time-limited version: it
can weigh 8 placements per second during the fall onto the highest column plus
the lock delay, picks the best of a random sample of that size, and its keys
must fit in that time. The value 8 is an assumption; section 5 varies it.
Read the columns as "harder or easier under the same player", nothing more.

Time-limited bot, 400 games per generator, same seeds, current rules:

| generator | mean lines | 95% interval of the mean | st. dev. | st. dev. / mean | 10% | median | 90% | min | max | mean pieces |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| a current | 93 | 91 to 94 | 16 | 0.17 | 71 | 97 | 107 | 18 | 119 | 324 |
| b size-bag | 95 | 93 to 96 | 12 | 0.13 | 80 | 97 | 107 | 33 | 119 | 330 |
| c reject-2 | 89 | 88 to 91 | 16 | 0.18 | 70 | 93 | 105 | 9 | 120 | 307 |
| d uniform | 28 | 27 to 30 | 13 | 0.46 | 14 | 25 | 47 | 2 | 71 | 117 |
| e hybrid | 91 | 90 to 92 | 15 | 0.17 | 72 | 94 | 107 | 24 | 116 | 314 |

Unlimited bot, 40 games each, stopped at 30,000 pieces (10 to 17 of the 40
games of a, b, c and e reach that stop, so their means are cut short): mean
lines a 5989, b 6938, c 5713, e 5841, with intervals of about ±1100 that all
overlap; d 50 (43 to 57), no game stopped.

Reading:

- **d uniform** is rejected on evidence: 3.3 times fewer lines with the clock,
  about 100 times fewer without. Equal shares mean 63% five-cell pieces and
  31.5% pieces that always overhang.
- **b size bag** is the gentlest (longest size drought 8, least variance) but
  it makes the next colour countable: after two pieces of one size, that size
  is ruled out until the bag ends. That is predictability, and it does nothing
  for shape repeats (15.2% in the last two). Rejected.
- **c reject 2** removes repeats completely, which is a guarantee a player can
  learn ("never the same as the two before"). It costs 4% of the lines.
- **e hybrid** removes four repeats in five and guarantees nothing. Cost: 2%
  fewer lines, at the edge of the noise (intervals 90 to 92 against 91 to 94).
  V3 falls from 22.2% to 18.7%; every other share moves by under 1 point.

## 3. Rotation

`Game::rotate` (`:163-192`): every cell `(x, y)` becomes `(-y, x)`, a quarter
turn clockwise around cell `(0, 0)`. One direction, key Up (`:317`). The turned
piece is tried at `(0,0)`, `(-1,0)`, `(1,0)`, `(-2,0)`, `(2,0)`, `(0,1)` in that
order (`:178`); the two-column kicks only when the side wall alone stopped the
one-column kick (`wall_only`, `:167-175`, `:180`). No kick moves up. A refused
turn pushes `Event::Blocked` (`:191`).

100,000 pieces, seed 20261130, empty well. The stack is not modelled.

| pivot | mean shift of box centre per turn (cells) | largest shift | mean columns swept over a full turn |
| --- | --- | --- | --- |
| first cell (today) | 1.03 | 2.83 | 3.89 |
| cell nearest the centroid | 0.68 | 1.41 | 3.25 |
| box-centre pivot (reference, best possible on the grid) | 0.30 | 0.71 | - |

First turn on the row the piece appears on: today 69.4% turn in place, 24.4%
need kick `(0, 1)` and 6.2% are refused (5.74% must fall one row first, 0.44%
two, 0.01% three; at level 0 a row is 0.6 s). With the pivot nearest the
centroid: 72.1%, 25.9%, 2.0% refused. Adding a kick `(0, 2)` to that: none
refused.

Turns in mid-well, every turn state in every column the piece fits in: today
6.9% need a sideways kick and 0.09% are refused (0.49% of those touching a
wall); 1.95% of pieces have at least one refused position (I4 0.70%, L5 0.41%,
I5 0.38%, Y5 0.33% of all pieces). With the pivot nearest the centroid: 5.6%
need a kick and none is refused.

Turns while the piece rests on an empty floor, mid-well. This is the position
the lock delay exists for:

| pivot | kicks | refused, piece as it appeared | refused, over all four turn states | turn lifts the piece |
| --- | --- | --- | --- | --- |
| first cell (today) | current | 30.6% | 30.7% | 0.0% |
| first cell (today) | plus (0, -1) | 6.2% | 6.2% | 24.5% |
| nearest centroid | current | 27.6% | 27.7% | 0.0% |
| nearest centroid | plus (0, -1) | 2.1% | 2.0% | 25.7% |
| nearest centroid | plus (0, -1) and (0, -2) | 0.0% | 0.0% | 27.7% |

The 2% left with one row of lift are states of I4, I5, L5, N5 and Y5 that need
two rows.

Presses to reach a wanted turn state: 72.7% of pieces have 4 distinct states,
21.1% have 2, 6.2% have 1. Mean presses 1.20 with one direction (today), 0.83
with two; 18.2% of (piece, wanted state) pairs need 3 presses today.

The options are weighed in R1, R2 and R6.

## 4. Scoring

Today (`:242`): a lock that removes `n` rows adds `n * n * 100`. Nothing else
scores: not the level, not a drop (`hard_drop`, `:213-218`, adds nothing).
The incentive is to remove rows together: two at once are worth four singles.

Models compared on the same recorded games:

| Model | Definition |
| --- | --- |
| current | `n * n * 100` |
| streak bonus | `n * n * 100`, times 1.5, 2, 2.5, 3 for the 2nd, 3rd, 4th, 5th and later lock in a row that removes rows; any lock that removes none ends the streak |
| level multiplier | `n * n * 100 * (level() + 1)`, the level number shown in the panel |
| drop points | current, plus 2 per row of a hard drop |

Two styles of the time-limited bot (8 placements/s), 400 games each, generator
a. The **clearer** is the bot of section 2. The **builder** refuses a single
row while the stack is under 10 rows high, to wait for two or more.

| style | mean lines | median | locks that clear | 1 row | 2 rows | 3 rows | 4 rows | 5 rows | points per line today | clearing runs of 2+ locks | longest run |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| clearer | 93 | 97 | 26.8% | 93.8% | 5.7% | 0.5% | 0.0% | 0.0% | 114 | 26.3% | 7 |
| builder | 76 | 79 | 19.4% | 61.2% | 35.2% | 3.4% | 0.2% | 0.0% | 165 | 15.5% | 6 |

| model | clearer, mean score | builder, mean score | builder / clearer | points per line, clearer | points per line, builder | st. dev. / mean, clearer |
| --- | --- | --- | --- | --- | --- | --- |
| current | 10,538 | 12,570 | 1.19 | 114 | 165 | 0.19 |
| streak bonus | 12,093 | 13,468 | 1.11 | 130 | 177 | 0.19 |
| level multiplier | 56,162 | 54,256 | 0.97 | 605 | 713 | 0.29 |
| drop points | 21,268 | 20,553 | 0.97 | 229 | 270 | 0.18 |

Share of the clearer's score earned on shown levels 1-3 / 4-6 / 7-11: current
32% / 31% / 37%; streak 32% / 32% / 36%; level multiplier 12% / 29% / 58%; drop
points 32% / 30% / 37%. Levels 1 to 3 hold 30% of its locks.

How each model moves the incentives:

- **Current.** Planning for two rows costs 18% of the lines and pays 19% more
  score. The risk is real and it is rewarded. One rule, no state.
- **Streak bonus.** Pays for clearing on consecutive locks, which the clearer
  does more often (26.3% of its runs against 15.5%). The builder's edge drops
  from 19% to 11%. It rewards tempo, not reading the well, and needs a streak
  counter on screen to be understood.
- **Level multiplier.** Survival outweighs everything: the builder's edge is
  gone (0.97), 58% of the score comes from the last levels, and the spread
  between games grows from 0.19 to 0.29. The first three levels count for 12%.
  For a game played "a few minutes" that devalues most of a session.
- **Drop points.** 50.5% of the score would come from dropping. The score
  becomes a count of pieces. Rejected outright.

## 5. Difficulty

`level() = lines / 10` (`:272-274`). Fall interval `(0.6 - 0.05 * level).max(0.08)`
seconds, `0.04` with Down held (`:347-351`). `fall` returns to `0.0` at each
step (`:353`), so at 60 Hz the real interval is a whole number of frames; the
table repeats that arithmetic in 32-bit floats.

| level() | shown | lines | current interval (s) | frames at 60 Hz | rows/s | step up | s to floor (20 rows) | proposed interval (s) | frames | rows/s | step up | s to floor |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 1 | 0 | 0.600 | 36 | 1.67 |  | 12.0 | 0.600 | 36 | 1.67 |  | 12.0 |
| 1 | 2 | 10 | 0.550 | 33 | 1.82 | +9% | 11.0 | 0.528 | 32 | 1.88 | +12% | 10.7 |
| 2 | 3 | 20 | 0.500 | 30 | 2.00 | +10% | 10.0 | 0.465 | 28 | 2.14 | +14% | 9.3 |
| 3 | 4 | 30 | 0.450 | 27 | 2.22 | +11% | 9.0 | 0.409 | 25 | 2.40 | +12% | 8.3 |
| 4 | 5 | 40 | 0.400 | 24 | 2.50 | +12% | 8.0 | 0.360 | 22 | 2.73 | +14% | 7.3 |
| 5 | 6 | 50 | 0.350 | 21 | 2.86 | +14% | 7.0 | 0.317 | 19 | 3.16 | +16% | 6.3 |
| 6 | 7 | 60 | 0.300 | 18 | 3.33 | +17% | 6.0 | 0.279 | 17 | 3.53 | +12% | 5.7 |
| 7 | 8 | 70 | 0.250 | 16 | 3.75 | +12% | 5.3 | 0.245 | 15 | 4.00 | +13% | 5.0 |
| 8 | 9 | 80 | 0.200 | 13 | 4.62 | +23% | 4.3 | 0.216 | 13 | 4.62 | +15% | 4.3 |
| 9 | 10 | 90 | 0.150 | 9 | 6.67 | +44% | 3.0 | 0.190 | 12 | 5.00 | +8% | 4.0 |
| 10 | 11 | 100 | 0.100 | 7 | 8.57 | +29% | 2.3 | 0.167 | 11 | 5.45 | +9% | 3.7 |
| 11 | 12 | 110 | 0.080 | 5 | 12.00 | +40% | 1.7 | 0.147 | 9 | 6.67 | +22% | 3.0 |
| 12 | 13 | 120 | 0.080 | 5 | 12.00 | +0% | 1.7 | 0.129 | 8 | 7.50 | +12% | 2.7 |
| 13 | 14 | 130 | 0.080 | 5 | 12.00 | +0% | 1.7 | 0.114 | 7 | 8.57 | +14% | 2.3 |
| 14 | 15 | 140 | 0.080 | 5 | 12.00 | +0% | 1.7 | 0.100 | 7 | 8.57 | +0% | 2.3 |
| 15 | 16 | 150 | 0.080 | 5 | 12.00 | +0% | 1.7 | 0.088 | 6 | 10.00 | +17% | 2.0 |
| 16 | 17 | 160 | 0.080 | 5 | 12.00 | +0% | 1.7 | 0.080 | 5 | 12.00 | +20% | 1.7 |

The proposed curve is `(0.6 * 0.88^level).max(0.08)`: every level is 13.6%
faster than the one before, until the same cap.

| timing | value |
| --- | --- |
| soft drop | 0.04 s = 3 frames = 20 rows/s; 1.0 s to the floor |
| lock delay | 0.5 s (`:112`); Down does not shorten it; Space locks at once |
| longest a piece can rest | just under 8 s: 15 restarts (`:113`) of 0.5 s, then the last 0.5 s |
| shortest life of a piece at the cap, empty well | 2.2 s if no key is pressed |
| same, stack 12 rows high | 1.2 s |

The lock delay is a floor under the difficulty. At the cap a piece still gives
0.5 s on the ground and up to 15 restarts, whatever the fall speed. A bot that
weighs every placement and only has to fit its keys into that time does not
die from speed at all (section 2, unlimited). Speed hurts by cutting the time
to read the shape, which is the game's subject.

Time-limited bot, 400 games each, generator a. `rate` is the number of
placements weighed per second. Minutes assume at most 2 s of thought per piece
and then a hard drop; they are a rough guide to session length, not a
measurement of people.

| rate | curve | mean lines | st. dev. | 10% | median lines | 90% | median level shown at death | mean minutes | 10% | median minutes | 90% |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 4 /s | current | 48 | 15 | 27 | 49 | 67 | 5 | 7.4 | 4.9 | 7.6 | 9.7 |
| 4 /s | 0.88^level | 42 | 14 | 25 | 41 | 60 | 5 | 6.7 | 4.5 | 6.7 | 8.9 |
| 6 /s | current | 76 | 16 | 53 | 79 | 93 | 8 | 10.6 | 8.0 | 11.0 | 12.6 |
| 6 /s | 0.88^level | 74 | 19 | 48 | 76 | 98 | 8 | 10.5 | 7.4 | 10.7 | 13.3 |
| 8 /s | current | 93 | 16 | 71 | 97 | 107 | 10 | 12.3 | 9.8 | 12.8 | 13.8 |
| 8 /s | 0.88^level | 97 | 21 | 69 | 100 | 121 | 11 | 12.9 | 9.8 | 13.3 | 15.7 |
| 12 /s | current | 114 | 17 | 100 | 116 | 131 | 12 | 13.9 | 12.6 | 14.1 | 15.3 |
| 12 /s | 0.88^level | 137 | 27 | 106 | 140 | 164 | 15 | 16.7 | 13.5 | 17.3 | 19.6 |
| 16 /s | current | 144 | 36 | 112 | 139 | 186 | 14 | 15.8 | 13.0 | 15.3 | 19.4 |
| 16 /s | 0.88^level | 173 | 39 | 131 | 172 | 219 | 18 | 19.1 | 15.2 | 19.1 | 23.2 |

Under the current curve a player twice as fast (8 to 16 /s) gets 1.5 times the
lines (93 to 144), and players of 8 and 12 /s end about 20 lines from each
other: the wall at 90 to 110 lines collects them. (`bot.py` also prints
`0.86^level`; it is summed up in R5.) Under `0.88^level` the same
doubling gives 1.8 times (97 to 173). The price is paid by the slowest player:
42 lines against 48, about 40 seconds less.

## Recommendations

### R1. Turn around the most central cell (P1, S)

| Point | Detail |
| --- | --- |
| Problem | The pivot is the first generated cell (`:74`), a most central cell for 49.5% of pieces. A turn moves the box centre 1.03 cells on average, up to 2.83. Two pieces that look the same turn differently. |
| Why it matters | Reading an unfamiliar shape is the game. Where it will be after a turn should follow from what is seen, not from a hidden cell. |
| Solution | At the end of `random_piece`, choose as pivot the cell nearest the centroid; ties go to the cell nearer the box centre, then to the earlier cell. Subtract it from every cell. In integers: smallest squared distance from `n * cell` to the sum of the cells, then from `2 * cell` to `min + max` of the box, then lowest index. `polysim.recentre` is the reference. |
| Impact | Mean shift 1.03 to 0.68, largest 2.83 to 1.41. Wall refusals 1.95% of pieces to none. First-row refusals 6.2% to 2.0%. Spawn box centre in columns 5 to 7, not 4 to 8. Shape shares unchanged. |
| Cost | S. `src/main.rs` (`random_piece`, about 10 lines, one test); `docs/reference/game-rules.md`, `rotation-and-kicks.md`. |
| Downside | Pieces appear up to one column from where they do now. Shapes with an even side still shift by 0.7 to 1.4 cells; a true centre pivot would need half-cell positions, which is not worth it. |
| Validate | Test: for 10,000 pieces, `(0, 0)` is in the piece, no cell is nearer the centroid, and no cell is more than 2 away. `rotation.py` gives the expected figures. `four_turns_restore_the_piece` must still pass. |

### R2. Let a turn lift the piece one row, and clear the ceiling (P1, M)

| Point | Detail |
| --- | --- |
| Problem | On a flat floor 30.7% of turns are refused (27.6% after R1): the kick list has no upward entry. On the first row 2.0% are still refused after R1; the code names this shortcut itself (`:177`). |
| Why it matters | The 0.5 s lock delay exists so that a landed piece can be adjusted. Nearly one turn in three fails exactly there, with no visible cause. |
| Solution | Append two kicks after `(0, 1)`. `(0, 2)`: only if at `(0, 1)` the turned piece is stopped by the top of the well alone (a cell above row 0, no cell on a locked block), the mirror of `wall_only`. `(0, -1)`: only while `resets < LOCK_RESETS`, and it adds 1 to `resets`. |
| Impact | Floor refusals 27.6% to 2.1%; first-row refusals 2.0% to 0. |
| Cost | M. `src/main.rs` (`Game::rotate`, about 12 lines, 3 tests); `docs/reference/rotation-and-kicks.md`, `limits.md`, `tests.md`. |
| Downside | A piece can step up one row, so it can climb a one-row ledge. Without the `resets` rule it could be kept alive for ever: lift, turn back in the air, which zeroes `ground` (`:345`) and uses no restart (`:334-338` count only on the ground), fall, repeat. With it, at most 15 lifts per piece. `(0, -2)` is left out: it could pass through a one-row ledge, and it serves 2% of states. |
| Validate | Tests: a flat piece on the floor turns upright; a piece turned on every frame at level 0 locks within 20 s; neither new kick crosses a locked cell. Extend `rotation_kicks_off_walls_but_not_over_the_stack`. |

### R3. One redraw when a shape has just been seen (P2, S)

| Point | Detail |
| --- | --- |
| Problem | 11.0% of pieces repeat the previous shape; two of the three pieces on screen are alike 29.8% of the time. |
| Why it matters | The promise is an unfamiliar shape each time. A third of the time the panel shows a pair. |
| Solution | Generator e: grow a piece; if its free shape equals either of the two generated before it, grow one more and keep that one whatever it is. In `lock` the two before the new `after` are the new `piece` and `next`, so no field is added. Needs a canonical form: the smallest of the 8 turned and mirrored cell lists, each moved to the origin and sorted (`polysim.free`). |
| Impact | Repeat of the previous shape 11.0% to 2.5%; pair on screen 29.8% to 7.2%. V3 22.2% to 18.7%. Ratio most/least 40 to 28. No guarantee is created: a repeat stays possible, so nothing can be counted on. |
| Cost | S. `src/main.rs` (about 25 lines, 2 tests); `docs/reference/game-rules.md`. |
| Downside | Slightly harder: 2% fewer bot lines, because the small corner is the shape redrawn most. Whether players notice fewer repeats is not measured. |
| Validate | Seeded test: over 100,000 pieces the repeat rate is under 4% and every one of the 19 shapes appears. `shapes.py` gives the target shares. Playtest: ask whether pieces "feel varied", before and after, blind. |

### R4. Keep the score rule (P2, no work)

| Point | Detail |
| --- | --- |
| Problem | None found. The question was whether another model serves the game better. |
| Why it matters | The score is the only long-term goal, and one best score is saved (`src/best.rs`). |
| Solution | Keep `rows² × 100`. It fits in one line of the key panel if it ever needs saying, and the "+points" label already shows the amounts. |
| Impact | The builder's 19% edge is the largest of the four models. Saved best scores stay comparable. |
| Cost | None. |
| Downside | Score follows lines closely for a player who never builds (114 points per line), and fast late play earns no more than slow early play. |
| Validate | `bot.py scoring` after any change to pieces or speed: the builder / clearer ratio should stay above 1.1. |

### R5. A steady speed curve (P3, S)

| Point | Detail |
| --- | --- |
| Problem | Speed rises 9% to 17% a level for 60 lines, then 44%, 29% and 40% (shown levels 10 to 12), then never again. `fall = 0.0` (`:353`) drops the frame remainder, which makes the steps uneven. |
| Why it matters | The game is decided at one place, 90 to 110 lines, for players of different skill, and has nothing left to say after it. |
| Solution | `(0.6 * 0.88f32.powi(level)).max(0.08)`, and `fall -= interval` in place of `fall = 0.0` at a step (still `0.0` at a lock, `:259`). |
| Impact | Same start, same cap, reached at 160 lines, not 110. Bot: lines spread 1.8 times across a doubling of skill, against 1.5 times. |
| Cost | S. `src/main.rs` (2 lines); `docs/reference/game-rules.md` (table), `limits.md` (the frame-rate entry). |
| Downside | Shown levels 2 to 8 are up to 11% faster, so the weakest bot loses 12% of its lines. Strong players play about 3 minutes longer, against "a few minutes". `0.86^level` was tried: it costs the weakest 17% and gains the strongest 6%. The `rate` model is an assumption; this needs people. |
| Validate | `difficulty.py` for the table. Playtest: lines at death for five players, five games each, both curves; look for the cluster at 90 to 110. |

### R6. No second turn direction for now (P3, decision)

It saves 0.37 presses a piece and costs a key, a panel row, a cue and a second
set of kick cases. Decide again after R1 and R2 have been played: both change
how often a turn is wanted twice.

## Backlog

| Priority | Item | Size | Files | Depends on |
| --- | --- | --- | --- | --- |
| P1 | R1 pivot at the most central cell | S | `src/main.rs`, 2 reference pages | - |
| P1 | R2 kick up one row within the restart limit; ceiling kick `(0, 2)` | M | `src/main.rs`, 3 reference pages | R1 (the figures assume it) |
| P2 | R3 one redraw on a recent shape | S | `src/main.rs`, 1 reference page | R1 (same function) |
| P2 | R4 keep `rows² × 100` | - | - | - |
| P3 | R5 `0.88^level` curve and carried frame remainder | S | `src/main.rs`, 2 reference pages | playtest |
| P3 | R6 second turn direction: decide after R1 and R2 | - | - | R1, R2 |
| P3 | Correct [Rotation and kicks](../reference/rotation-and-kicks.md): "No feedback … records nothing" contradicts `Event::Blocked` at `:191` | S | that page | - |

## Do not change

- **The growth rule and its unequal shares.** Uniform shapes cut the bot's game by 3.3 times. The compact bias is what makes random pieces fair.
- **Sizes 3 to 5, one in three each.** Size droughts are short (99%: 11 pieces). A size bag makes colours countable.
- **No bag, no guarantee, no drought relief.** A straight piece is rare by design; the game rewards a flat stack, not a well kept open for one shape.
- **Random turn and mirror on appearing.** It is exactly uniform and costs the player one read per piece, which is the point.
- **`rows² × 100`, no level multiplier, no drop points, no streaks.**
- **`LOCK_DELAY` 0.5 s and `LOCK_RESETS` 15.** They are what keeps the cap playable; R2 relies on the limit.
- **The cap of 0.08 s and the soft drop of 0.04 s.** Soft drop stays faster than gravity at every level.
- **Ten rows a level, two previews, the 12 by 22 well.** All figures here assume them.
- **The kick order and the `wall_only` rule.** No kick may cross a locked cell.
- **No hold, no modes, no power-ups, no settings.**

## Not verified

- No human played for this page. Every playability figure is the bot's, and the time-limited bot rests on two assumptions: placements weighed per second, and 2 s of thought per piece for the minutes.
- The bot does not use kicks, slides or the previews, so it says nothing about R1 and R2. Their figures are for an empty well; the stack is not modelled.
- Frame counts assume an exact 60 Hz. The game was not run and timed.
- The Rust code was read, not executed: `quad-rand` 0.2.3 `gen_range` was checked to be uniform and to exclude the upper bound, but the Python generator is a different random source with the same distribution.
- That fewer repeats (R3) feel better is a hypothesis.
