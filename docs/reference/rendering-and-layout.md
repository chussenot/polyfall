---
title: Rendering and layout
description: The fixed 560 by 660 view, the order in which a frame is drawn, and the position, size and colour of everything in the well, the side panel and the overlays.
source:
  - CELL
  - PANEL
  - VIEW_W
  - VIEW_H
  - TEXT
  - DIM
  - BG
  - WELL
  - COLORS
  - GUIDE
  - LANDING_LINE
  - LANDING_FILL
  - SETTLED
  - ACCENT
  - Tile
  - GLOW
  - GLOW_FADE
  - conf
  - Game::draw
  - Game::draw_well
  - Game::draw_panel
  - Game::draw_overlay
  - Game::landing_y
  - draw_piece
  - Type
---

# Rendering and layout

This page describes what is drawn, where and in what colour. Read it before you
move, resize or recolour anything on screen.

## The idea

The window is split in two: the well on the left, 360 units wide, and the side
panel on the right, 200 units wide. Each frame is drawn from nothing, back to
front: background, well, side panel, then overlays on top of the well.
Everything is a rectangle, a triangle or a line of text. There are no images.
The text is set in one typeface, Barlow, in two weights, compiled into the
binary; see [Type](#type).

This page gives the resting picture: what is on screen when nothing is moving.
[Effects](effects.md) describes what is added for a short time after an event.

## The fixed view

All positions on this page are in one coordinate system: 560 units wide and 660
high, with the origin at the top left and y growing downward.

| Constant | Definition | Value | Meaning |
| --- | --- | --- | --- |
| `CELL` | `30.0` | 30 | Side of one cell of the well. |
| `PANEL` | `200.0` | 200 | Width of the side panel. |
| `VIEW_W` | `W as f32 * CELL + PANEL` | 560 | Width of the view. |
| `VIEW_H` | `H as f32 * CELL` | 660 | Height of the view. |

`conf()` asks for a window of that size that cannot be resized. Every frame,
`Game::draw` also sets a camera that maps this 560 by 660 rectangle onto the
whole window:

```rust
set_camera(&Camera2D::from_display_rect(Rect::new(
    0.0, VIEW_H, VIEW_W, -VIEW_H,
)));
```

The comment in the code gives the reason: "fixed logical view: miniquad shrinks
the logical screen on scaled displays, which cropped the layout".

## Order of a frame

`Game::draw` runs once per frame, in every game state. It reads the `Game` and
the `Fx` values and changes neither.

1. Fill the window with `BG`.
2. Set the camera, moved down by `Fx::kick_px()`: an impact knocks the well a
   few units down. At rest this is `0`.
3. `draw_well`: the well, the stack and the falling piece.
4. Set the camera again, not moved. The side panel and the overlays never
   shake.
5. `draw_panel`: the side panel.
6. `draw_overlay`: the pause or game-over overlay.

## The well

`draw_well` covers x from 0 to 360 and the full height. It draws, in order:

1. A `WELL` rectangle over the whole well.
2. A `GUIDE` tint over every second column: columns 1, 3, 5, 7, 9 and 11.
3. `Fx::draw_under`: light on the floor of the well, under the blocks.
4. Every locked cell.
5. `Fx::draw_clear`: rows that were just removed, while they break up.
6. The landing outline.
7. The falling piece.
8. `Fx::draw_over`: contact lines, the hard-drop ring and fragments.

A cell is a tile of 28 units (`CELL - 2`), inset by 1 unit on each side. Two
neighbouring cells are therefore 2 units apart. See [Tiles](#tiles) for how
one is drawn.

`Fx::block(x, y)` returns the rectangle of each locked cell. At rest it is the
square above. For a short time after a lock it is compressed, and after a row
is removed it is higher than its real place.

`Fx::piece_pose()` gives the falling piece an offset and an angle, both zero
at rest, so that a move or a turn is seen as a short motion. The piece is
drawn as tiles. While its angle is past `TURNING` (`0.02` radians) it is drawn
flat by `draw_piece` instead: a tile's edges are lit from above and would turn
with it. The faint copy behind a moving piece is flat too.

### Tiles

`src/tile.rs` draws a cell as a cut tile: `Tile::draw(rect)`. It uses
rectangles and triangles only, about 11 a cell.

| Part | At 28 units | Colour |
| --- | --- | --- |
| Corners | Cut by 2 units | |
| Light edge | 2 units along the top | The face moved 38% to white; 20% once locked |
| Face | The rest | The piece's colour; moved `SETTLED` (10%) to `WELL` once locked |
| Shade edge | 3 units along the bottom | The face moved 30% to black |
| Size mark | Centred in the face | The face moved 26% to black; 15% once locked |

The size mark tells the size of a piece without colour: nothing for 3 cells, a
square of 6 units for 4, a frame of 12 units with a stroke of 2 for 5. It is
left out of a tile whose side is under 20 units, which is the `THEN` preview.

Every measure scales with the rectangle, in whole units. That is how a tile
squashes when its piece lands (`Fx::block`) and how the previews are drawn.
`Tile.glow` lights every part toward white: the flash of a lock or a turn, the
heat of a resting piece, the tell of a multi-row clear. `Tile.alpha` draws the
whole tile fainter, as on the title screen.

A locked tile with an empty cell below it casts a shadow into the gap
(`tile::shadow`): 3 units high, black at 27%, inset by 4 units on each side.

Removed rows stay tiles until the sweep reaches each cell, then light up and
shrink as flat squares.

### Landing outline

`Game::landing_y()` moves the falling piece straight down for as long as it
fits and returns the row it reaches. Each cell of the piece is outlined at that
position: a square of 26 units (`CELL - 4`), inset by 2, with a line 2 units
thick, in the colour of the piece at alpha `LANDING_LINE` (`0.85`), over a
fill at alpha `LANDING_FILL` (`0.10`). The outline is the main aid in a game of
unfamiliar shapes: its contrast against the well is 3.1 for the darkest
colour, where it was 2.1.

The falling piece is drawn after the outline and covers it where they overlap.
No outline is drawn when the piece is already on its landing row.

The outline always uses the real position of the piece, not the drawn one. It
moves in the same frame as the key.

## The side panel

`draw_panel` draws right of the well. Its content starts at x = 380
(`W as f32 * CELL + 20.0`). For text, y is the baseline.

| Element | x | y | Size | Colour |
| --- | --- | --- | --- | --- |
| Label `SCORE` | 380 | 30 | 13, capitals | `DIM` |
| Score, as given by `Fx::score` | 380 | 74 | 46; 40 or 34 when it would pass 160 units | `TEXT`, plus `Fx::score_tint` |
| Gain `+<points>`, for 1 s after scoring | right edge at 540 | 32, rising | `Fx::gain` | `ACCENT` |
| Label `BEST`, then the larger of the saved best and the score | 380 | 97 | 13, capitals; the number 16 | `FAINT`; the number `DIM` |
| Hairline | 380 | 108 | 160 by 1 | `LINE` |
| Label `LINES` | 380 | 126 | 13, capitals | `DIM` |
| Rows removed (`lines`) | 380 | 154 | 28 | `TEXT` |
| Label `LEVEL` | 460 | 126 | 13, capitals | `DIM` |
| Level (`level() + 1`) | 460 | 154 | 28 | `TEXT`, plus the [level highlight](#level-highlight) |
| Ten pips: the rows cleared toward the next level (`lines % 10`) | 460, then 8 more per pip | 162 | 6 by 3 each | `ACCENT` for rows cleared, `LINE` for the rest |
| Label `NEXT` | 380 | 186 | 13, capitals | `DIM` |
| Slot for `next` | 380 | 194 | 160 by 160 | See below |
| Label `THEN` | 380 | 384 | 13, capitals | `FAINT` |
| Slot for `after` | 380 | 392 | 80 by 80 | See below |
| Key list, 6 rows | caps from 380, action at 456 | tops at 506, then 25 more per row | caps 20 high, action 15 | See [Key caps](#key-caps) |

The score is the largest thing in the panel, the next piece the largest shape.
Seven digits fit: a score that would pass the panel's 160 units is drawn at 40,
then 34.

### Upcoming pieces

Each of the two upcoming pieces is drawn in a square slot: a `WELL` square with
a `LINE` outline. The piece is centred in its slot in both directions.

| Piece | Label | Slot side | Cell size |
| --- | --- | --- | --- |
| `next` | `NEXT` | 160 | 30 (`CELL`) |
| `after` | `THEN` | 80 | 15 (`CELL / 2.0`) |

A piece is at most 5 cells wide or high, which is 150 or 75 units, so it always
fits its slot.

### Key list

Six rows, in this order: left and right `move`, up `rotate`, down `soft drop`,
`Space` `hard drop`, `P` `pause`, `M` `mute` (`sound on` while sound is off: the
only sign of it in a game, as on the title screen). R, Esc and F are not in the list.
F, for less motion, is on the title screen and on the pause card.
They appear only in the overlays.

### Key caps

A key is drawn as a cap (`Type::key`): a `WELL` rectangle 20 units high with a
`RAIL` outline, as wide as its name plus 12 units and at least 20. The name is
in `TEXT` at size 13. The four arrow keys are triangles, not words, so the list
reads without knowing the name of a key. What the key does follows in `DIM` at
size 15.

## Type

`src/ui.rs` holds the type. `Type::load` reads two weights of Barlow from
`assets/fonts` at compile time (`include_bytes!`), so the game still ships as
one file.

| Function | Weight | Used for |
| --- | --- | --- |
| `Type::text` | Medium | Sentences, key names, what a key does. |
| `Type::caps` | Medium | Labels and headings in capitals, drawn letter by letter with `TRACK` (1.5 units) between them. |
| `Type::number` | SemiBold | Numbers and the name on the title screen. Each digit is centred in a slot as wide as a `0`, so a number that counts up keeps its width and does not shiver. |

`Type::width`, `caps_width` and `number_width` measure the same three, for
centring and right alignment. Nothing in `ui.rs` knows about the game.

## Colours

All colours are constants built with `Color::new(r, g, b, a)`.

| Constant | r, g, b, a | Used for |
| --- | --- | --- |
| `BG` | 0.063, 0.071, 0.098, 1.0 | Window background and overlays. |
| `WELL` | 0.098, 0.106, 0.141, 1.0 | Background of the well and of the slots. |
| `GUIDE` | 1.0, 1.0, 1.0, 0.025 | Tint on every second column. |
| `RAIL` | 0.263, 0.278, 0.349, 1.0 | The right edge of the well, `RAIL_W` (2 units) wide. Without it an empty last column reads as part of the side panel, and a row that lacks only that column looks full. |
| `TEXT` | 0.925, 0.933, 0.957, 1.0 | Numbers, key names, main overlay lines. |
| `DIM` | 0.639, 0.663, 0.737, 1.0 | Labels, action names. |
| `FAINT` | 0.486, 0.510, 0.596, 1.0 | The quietest labels: `BEST`, `THEN`. |
| `LINE` | 0.173, 0.184, 0.239, 1.0 | Hairlines, slot outlines, empty pips. |
| `COLORS[0]` | 0.275, 0.439, 0.894, 1.0 | Pieces of 3 cells (cobalt). |
| `COLORS[1]` | 0.933, 0.518, 0.251, 1.0 | Pieces of 4 cells (ember). |
| `COLORS[2]` | 0.965, 0.941, 0.863, 1.0 | Pieces of 5 cells (bone). |
| `ACCENT` | 0.435, 0.839, 0.706, 1.0 | Events only: the level rising, points gained. Never a piece. |

A locked cell is drawn in its colour moved `SETTLED` (10%) of the way to
`WELL` (`Tile::face`). The falling piece is then the brightest thing in the
well.

Effects add no colour of their own. They use the colour of the piece or cell
concerned, `ACCENT` for the level and the score, and white for light.

The colour of a piece tells its cell count, not its shape. The comment on
`COLORS` says the three colours rise in lightness "so they also read without
hue". `Piece.color` and the
values in the well are 1, 2 or 3; the colour drawn is `COLORS[value - 1]`. A
locked cell keeps the colour of its piece.

## Overlays

`draw_overlay` runs last and draws only over the well.

### Pause and game-over overlay

It is drawn when the game is over or paused: a veil over the well, then a card.

- `BG` at alpha `0.72` dims the well, drawn as one rectangle per row. The side
  panel is not dimmed.
- The card is 280 by 190 with its top left corner at (40, 235). It is filled
  with `BG` and outlined in `RAIL`, with a strip of `ACCENT` 3 units high along
  its top.
- Everything in it is centred on the middle of the well.
- A pause shows all of this at once. At the end of a game the final state is
  held, the rows dim from the top down and the card fades in. `Fx::over_dim`
  and `Fx::over_box` give the progress. See
  [Effects](effects.md#game-over).

| y below the top of the card | Over | Paused |
| --- | --- | --- |
| 34 (baseline) | `GAME OVER`, capitals 14, `DIM` | `PAUSED`, capitals 14, `DIM` |
| 78 (top of the caps) | | `P` `resume` |
| 108 (top of the caps) | | `F` `less motion`, or `full motion` when it is on |
| 94 (baseline) | The score, size 52, `TEXT` | |
| 122 (baseline) | `NEW BEST` in `ACCENT` when the score passes the saved best; else `BEST <n>` in `FAINT`; nothing when there is no best yet | |
| 150 (top of the caps) | `R` `new game`, `Esc` `title` | `R` `new game`, `Esc` `title` |

## Level highlight

The level number is drawn a second time, over the first, in `ACCENT`. Its
alpha is `((GLOW - t) / GLOW_FADE)` kept between 0 and 1, where `t` is
`Fx::levelled()`, the seconds since the level last rose. With `GLOW` = `1.3` s
and `GLOW_FADE` = `0.7` s, the number is fully in the accent for 0.6 s, then fades
back to `TEXT` over 0.7 s.

The rest of the level change, and every other effect, is on
[Effects](effects.md).
