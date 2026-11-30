---
title: Rotation and kicks
description: How a piece turns, the six positions tried in order when the turned piece does not fit, and the cases in which a turn is refused.
source:
  - Game::rotate
  - Game::fits
  - Piece
---

# Rotation and kicks

This page explains what happens when the player presses Up. Read it when a
rotation surprises you, or before you change `Game::rotate`, which holds all of
this logic.

## The idea

A rotation has two parts. First the piece is turned a quarter turn. Then the
game looks for a place where the turned piece fits: its current position first,
then a few positions next to it. Such a shift is a kick. It lets a piece turn
when it touches a wall or the stack. If no position fits, the piece stays as it
was.

## The turn

Each cell offset `(x, y)` of the piece becomes `(-y, x)`:

```rust
let turned: Vec<_> = self.piece.cells.iter().map(|&(x, y)| (-y, x)).collect();
```

Rows are numbered downward, so the player sees a quarter turn clockwise: the
cell right of the centre, `(1, 0)`, goes below it, `(0, 1)`.

- The piece turns around its cell `(0, 0)`. `recentre` makes that the most
  central cell when the piece is made: the cell nearest the centre of mass,
  then nearest the middle of the bounding box. A turn then moves the piece by
  0.68 cells on average, where turning about the first cell grown moved it
  by 1.03, and two pieces that look alike turn alike.
- There is one direction of rotation. No key turns the other way.
- Four turns in open space bring the piece back to the same cells at the same
  position.

## The kicks

`rotate` tests the turned piece with `Game::fits` at the piece position plus
each offset below, in this order. It applies the first one that fits: the piece
moves by the offset and takes the turned cells.

| Order | Offset `(dx, dy)` | Meaning | Tried when |
| --- | --- | --- | --- |
| 1 | `(0, 0)` | In place | Always |
| 2 | `(-1, 0)` | One column left | Always |
| 3 | `(1, 0)` | One column right | Always |
| 4 | `(-2, 0)` | Two columns left | Only if `wall_only(-1)` is true |
| 5 | `(2, 0)` | Two columns right | Only if `wall_only(1)` is true |
| 6 | `(0, 1)` | One row down | Always |
| 7 | `(0, 2)` | Two rows down | Only if `top_only()` is true: kick 6 was stopped by the top of the well alone |
| 8 | `(0, -1)` | One row up | Only while the piece has lock resets left. It uses one. |

Kicks 6 and 7 exist for a piece at the top of the well: its turned shape may
reach one or two rows above row 0, and stepping down makes room. With them the
first turn of a new piece always works.

Kick 8 exists for a piece that rests on something: a bar lying on the floor
turns upright by stepping up one row. Without a price it would let a piece be
kept alive for ever: up, turn back, fall, again. So it adds one to `resets`,
the count of lock-delay restarts, and is not tried once that reaches
`LOCK_RESETS` (15). See [Game rules](game-rules.md). On an empty floor 2% of
turns are still refused, where 31% were before.

### When a two-column kick is allowed

A two-column kick may only move a piece away from a side wall. It must never
carry a piece over locked cells.

Before it tries kick 4 or 5, `rotate` calls the closure `wall_only` with the
direction of the kick: `-1` for left, `1` for right. `wall_only` looks at the
turned piece moved one column in that direction, which is the position kick 2
or kick 3 tried. It is true when both of these hold there:

- at least one cell is outside the columns `0..W`;
- no cell is on a locked cell.

In other words, the side wall alone stopped the one-column kick. Only then is
the two-column position tested, and it must still pass `fits`.

### Three examples

All three come from the tests. A position is written `(x, y)`.

| Start | Result | Why |
| --- | --- | --- |
| Cells `(0,0)`, `(0,1)` at `(5, 10)`, with locked cells in columns 4 and 6 on rows 9 to 12 | No rotation | Kicks 1 to 3 hit locked cells. Kicks 4 and 5 are not allowed, because no wall is involved. Kick 6 hits a locked cell. |
| Cells `(0,-1)`, `(0,0)`, `(0,1)`, `(0,2)` at `(0, 10)`, against the left wall | Cells `(1,0)`, `(0,0)`, `(-1,0)`, `(-2,0)` at `(2, 10)` | Kicks 1 to 4 leave a cell outside the left wall. Kick 5 is allowed, because only the wall stopped kick 3, and it fits. |
| Cells `(0,0)`, `(-1,0)`, `(1,0)` at `(5, 0)`, on the top row | Cells `(0,0)`, `(0,-1)`, `(0,1)` at `(5, 1)` | The turned piece reaches above row 0. Kick 6 fits. |

The tests are `rotation_kicks_off_walls_but_not_over_the_stack` (first two rows)
and `top_row_piece_can_still_turn`.

## When a turn is refused

- **One row up at most.** A turned piece that would go two rows below the
  floor or into the stack does not turn unless a sideways kick fits. Two rows
  up could carry a piece through a ledge one row thick.
- **No resets left.** Once a piece has used its 15 lock resets, the row up is
  no longer tried.
- **Kicks are not combined.** A row down or up is never tried together with a
  sideways kick.
- **A knock and a lean.** A refused turn pushes `Event::Blocked { dx: 0 }`: a knock is heard and the piece leans a few degrees into the turn and comes back. See [Effects](effects.md).
