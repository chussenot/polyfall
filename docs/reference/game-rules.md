---
title: Game rules
description: How a piece is made, falls and locks, how full rows are cleared and scored, how the level sets the fall speed, and when the game ends.
source:
  - W
  - H
  - Grid
  - Piece
  - random_piece
  - Game::new
  - Game::fits
  - Game::shift
  - Game::lock
  - Game::level
  - Game::update
---

# Game rules

This page states the rules the code applies, with exact values. Read it to
learn how the game behaves, or to check a number before you change it. Keys are
on [Controls and timing](controls-and-timing.md); rotation has
[its own page](rotation-and-kicks.md).

## The rules in short

A piece appears at the top of the well and falls one row at a time. When it
cannot move down, it locks: its cells become part of the stack. Every row that
is then full is removed, and the rows above move down. Removing rows scores
points and, every 10 rows, raises the level. A higher level means a shorter
time between two downward steps. The game is over when the next piece does not
fit where it appears.

## The well

| Constant | Value | Meaning |
| --- | --- | --- |
| `W` | `12` | Columns, numbered 0 to 11 from the left. |
| `H` | `22` | Rows, numbered 0 to 21 from the top. |

The well is stored as `type Grid = [[u8; W as usize]; H as usize]` and indexed
`grid[row][column]`. The value `0` is an empty cell. Any other value is a locked
cell: 1, 2 or 3, the colour number of the piece it came from.

All 22 rows are visible. Nothing exists above row 0: `Game::fits` rejects a cell
whose row is outside `0..H` or whose column is outside `0..W`.

## How a piece is made

`random_piece()` makes every piece. A piece is a list of cells, each stored as
an offset `(column, row)` from the position `(x, y)` of the piece.

1. Choose the cell count `n` with `rand::gen_range(3, 6)`: 3, 4 or 5.
2. Start with the single cell `(0, 0)`.
3. Until the piece has `n` cells: choose one of its cells at random, choose one
   of the four directions at random, and add the neighbour in that direction
   unless the piece already contains it.
4. Place the piece at `x = W / 2`, which is column 6, and at the `y` that puts
   its topmost cell on row 0.
5. Set `color` to `n - 2`: 1 for three cells, 2 for four, 3 for five.

What follows:

- Every piece is connected edge to edge, because each new cell touches an
  existing one.
- Every piece contains the cell `(0, 0)`. It is the cell the piece turns
  around.
- A new piece covers columns 2 to 10 at most, so it always fits in an empty
  well.
- The colour depends only on the cell count, never on the shape.
- The code does not make shapes equally likely: the corner of three cells is
  about 30 times as common as the bar of five. That uneven mix is the
  difficulty of the game and is kept on purpose.
- `deal` hands a game its pieces. A piece with the shape of either of the last
  two, turned or mirrored, is drawn again, once. A repeat of the piece before
  falls from 11% to 2.5%, and two alike among the three pieces on screen from
  30% to 7%. It is one redraw only, so any shape can still follow any other.

Every `Game` owns its generator, `Rng`. `Game::new` seeds it from the program's
generator, which `main` seeds once from the clock in microseconds, so two games
started one after the other get different pieces. `Game::seeded(seed)` deals
the same pieces every time: tests use it, and a game can be replayed from its
seed.

## Life of a piece

A piece is created two locks before the player controls it. The diagram shows
the three places a piece passes through; `after`, `next` and `piece` are fields
of `Game`.

```mermaid
stateDiagram-v2
    direction LR
    [*] --> after: random_piece
    after --> next: a piece locks
    next --> piece: a piece locks
    piece --> stack: this piece locks
    stack --> [*]
```

`Game::new` calls `random_piece()` three times to fill `piece`, `next` and
`after`. From then on, each lock moves `next` into `piece` and `after` into
`next`, and puts a new piece in `after`. `next` and `after` are the two upcoming
pieces shown in the side panel.

## Falling

`Game::update` adds the frame time to the field `fall`. When `fall` reaches the
fall interval, `fall` returns to `0.0` and `Game::descend` moves the piece down
one row. If it cannot move down, it locks.

| Situation | Fall interval |
| --- | --- |
| Down is held (soft drop) | `0.04` s, at every level |
| Otherwise | `fall_interval(level)`: `0.6 × 0.88^level` s, never under `0.08`. See [Level and speed](#level-and-speed). |

Three details:

- A piece that rests on the stack or the floor locks after `LOCK_DELAY`
  (`0.5` s), not at its next step. Until then it can still be moved and turned.
  A successful move or turn while it rests restarts the delay, at most
  `LOCK_RESETS` (15) times per piece, so a piece cannot be kept alive for ever.
  Holding Down does not shorten the delay. `Game::gravity` holds this rule.
- A hard drop (Space) moves the piece down until it stops and locks it in the
  same frame.
- A lock sets `fall` to `0.0`, so each new piece waits one full interval before
  its first step.

## Locking and clearing rows

`Game::lock` does all of this, in this order:

1. Writes `piece.color` into the well at each cell of the piece.
2. Notes the index of every row that has no empty cell.
3. Removes those rows. The rows above them move down by the same number of
   rows, and the same number of empty rows appear at the top.
4. Adds the number of removed rows to `lines`.
5. Adds the points to `score`. See [Scoring](#scoring).
6. Pushes the event `Locked`, and `LevelUp` if the level rose. Events are
   reports for the display; no rule reads them. See [Effects](effects.md).
7. Sets `fall` to `0.0`.
8. Moves `next` into `piece` and `after` into `next`, and puts a new
   `random_piece()` in `after`.
9. Sets `over` to true if the new `piece` does not fit at its position, and
   then pushes the event `GameOver`.

Rows move as whole rows. A locked cell never falls on its own into a gap below
it.

## Scoring

Only removing rows scores points. One lock that removes `n` rows adds
`n * n * 100` to `score`.

| Rows removed by one lock | Points |
| --- | --- |
| 0 | 0 |
| 1 | 100 |
| 2 | 400 |
| 3 | 900 |
| 4 | 1600 |
| 5 | 2500 |

Five is the most one lock can remove, because a piece has at most 5 cells. The
level does not multiply the points. A soft drop or a hard drop scores nothing.

## Level and speed

`Game::level()` returns `lines / 10`, rounded down. The side panel shows
`level() + 1`, so the player starts on level 1 while `level()` is 0.

| `level()` | Shown as | Rows removed so far | Fall interval (s) |
| --- | --- | --- | --- |
| 0 | 1 | 0 | 0.600 |
| 1 | 2 | 10 | 0.528 |
| 2 | 3 | 20 | 0.465 |
| 3 | 4 | 30 | 0.409 |
| 4 | 5 | 40 | 0.360 |
| 5 | 6 | 50 | 0.317 |
| 6 | 7 | 60 | 0.279 |
| 7 | 8 | 70 | 0.245 |
| 8 | 9 | 80 | 0.216 |
| 9 | 10 | 90 | 0.190 |
| 10 | 11 | 100 | 0.167 |
| 11 | 12 | 110 | 0.147 |
| 12 | 13 | 120 | 0.129 |
| 13 | 14 | 130 | 0.114 |
| 14 | 15 | 140 | 0.100 |
| 15 | 16 | 150 | 0.088 |
| 16 and above | 17 and above | 160 and above | 0.080 |

`fall_interval(level)` is `0.6 × 0.88^level`, never under `0.08` s: every level
is 12% faster than the one before, with no sudden step. The level has no upper
limit, but the fall interval stops at `0.08` s, at level 16. The
soft-drop interval, `0.04` s, is shorter than that, so holding Down speeds the
piece up at every level.

## End of the game

`lock` ends the game when the piece it has just taken from `next` does not fit
at its position. No other code sets `over` to true. The piece that did not fit
stays in `piece` and is still drawn, under the game-over overlay.

The finished game stays in memory until the player presses R, which replaces it
with `Game::new()`. See [Pause and restart](controls-and-timing.md#pause-and-restart).
