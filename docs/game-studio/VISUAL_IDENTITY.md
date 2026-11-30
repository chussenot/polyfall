---
title: Visual identity and UI/UX
description: Stage A audit of how Polyfall looks today, with screenshots and measured contrast, and a proposed visual identity (colour tokens, typeface, cell and component rules, mock-ups) that macroquad's immediate-mode 2D can draw.
source:
  - COLORS
  - BG
  - WELL
  - TEXT
  - DIM
  - GUIDE
  - LANDING_ALPHA
  - CELL
  - PANEL
  - conf
  - Game::draw_well
  - Game::draw_panel
  - Game::draw_overlay
  - draw_piece
  - Title::draw
  - Fx::block
---

# Visual identity and UI/UX

Stage A: investigation and design. Nothing in `src/` was changed. Every number
below was measured on screenshots of the built game (Xvfb, 560 by 660, scale 1)
or computed from the constants in `src/main.rs`. The mock-ups are pictures drawn
with a script, not the game.

Direction given: geometric precision, tactile materials, kinetic energy.

## 1. Audit of the current look

![Title, fresh game, mid-game, paused](assets/current-sheet-states.png)

Title, fresh game, mid-game with landing outline, paused. Single frames:
[title](assets/current-title.png), [fresh](assets/current-fresh.png),
[mid-game](assets/current-midgame.png), [paused](assets/current-paused.png).

![4-row clear at 0.1 s and 0.3 s, level-up, game over](assets/current-sheet-events.png)

Four-row clear about [0.1 s](assets/current-clear4-100ms.png) and
[0.3 s](assets/current-clear4-300ms.png) after Space,
[level-up](assets/current-levelup.png), [game over](assets/current-gameover.png).

### Measured

Contrast is the WCAG 2.x ratio. "Needed" is 4.5 for text, 3.0 for a graphic the
player must see (WCAG 1.4.11).

| Pair | Ratio | Needed | Verdict |
| --- | --- | --- | --- |
| `TEXT` #E6E8F0 on `BG` #12141C | 14.98 | 4.5 | Pass |
| `DIM` #80879E on `BG` (labels, actions, `BEST`) | 5.13 | 4.5 | Pass, small margin at 14 px |
| `DIM` on `WELL` #1F212E (tagline on the title) | 4.47 | 4.5 | Fails by a hair |
| `WELL` against `BG` (edge of the well) | 1.15 | none | The well has no visible edge |
| Column tint against `WELL` | 1.07 | none | Visible, quiet. Good |
| 3-cell blue #5C85D9 on `WELL` | 4.40 | 3.0 | Pass |
| 4-cell orange #E0945C on `WELL` | 6.51 | 3.0 | Pass |
| 5-cell sand #EBE0B2 on `WELL` | 12.06 | 3.0 | Pass |
| Landing outline, blue at 50 % | 2.10 | 3.0 | **Fail** |
| Landing outline, orange at 50 % | 2.64 | 3.0 | **Fail** |
| Landing outline, sand at 50 % | 4.07 | 3.0 | Pass |

Colour-vision simulation of the three piece colours (Machado et al. 2009,
severity 1.0, linear RGB; distance is CIEDE2000, where under about 10 is hard
to tell apart at a glance and over 20 is comfortable):

| Vision | 3 vs 4 | 4 vs 5 | 3 vs 5 | Luminance ratio 3:4, 4:5 |
| --- | --- | --- | --- | --- |
| Normal | 45.4 | 24.4 | 50.1 | 1.48, 1.85 |
| Deuteranopia | 53.2 | **15.5** | 50.9 | 1.69, 1.74 |
| Protanopia | 48.3 | **18.4** | 47.7 | **1.20**, 2.06 |
| Tritanopia | 61.7 | 22.6 | 40.8 | 1.42, 1.86 |

No pair collapses. The weak pair is orange against sand for red-green
deficiency: orange turns olive (#BCAC5C) and sits close to sand. The claim in
the code that the colours "also read without hue" holds for 4 against 5, less
for 3 against 4 (1.20 for protanopia).

Font: macroquad's built-in `ProggyClean.ttf` (41 KB, a pixel font designed for
one size), drawn at nine sizes from 14 to 64. All of its digits have the same
width, so the score does not jitter.

### Strengths to keep

- Dark, calm field. The pieces are the only saturated things on screen.
- Colour by cell count, with rising lightness. It is the identity of the game.
- Alternating column tint instead of a grid: columns can be followed down
  without lines crossing the stack.
- The panel never shakes and is never dimmed; effects use no colour of their own.
- One screen before play, one key. Key list always visible.
- Tabular score, counted up; `+gain` right aligned.

### Inconsistencies seen

| # | Seen in | Finding |
| --- | --- | --- |
| A1 | mid-game | The landing outline of a blue or orange piece nearly vanishes (2.10, 2.64). In the mid-game shot it is the faintest thing in the well, yet it answers the main question of play. |
| A2 | mid-game | The falling piece and the stack are drawn the same way. An orange piece next to orange stack is told apart only by position. |
| A3 | all | Cells are flat squares with 2 px gaps: precise, but no material. Nothing says "tactile". |
| A4 | all | The pixel font is the one retro element. At 14 px (`BEST 0`) and in the slashed zero it is hard to read; at 64 px the wordmark is stair-stepped. |
| A5 | title | The wordmark cycles the three piece colours per letter. That reads as arcade decoration and breaks "colour means size". Blue letters measure 4.4 on the band. |
| A6 | level-up | The level highlight is `COLORS[1]`, the 4-cell orange. One colour has two meanings. `+gain` also takes a piece colour. |
| A7 | panel | The preview slots have a 2 px `DIM` outline at 5.13, louder than any label. `NEXT` and `THEN` slots outrank the score. |
| A8 | panel | `BEST` is 14 px, `THEN` 14 px, other labels 16 px: three label sizes without a reason. Vertical gaps are 20, 18, 28, 42, 40. |
| A9 | overlays | Three text sizes (40, 24, 20) in a 150 px box; key and action are told apart only by a double space. |
| A10 | all | The well has no edge or floor: 1.15 against the panel. The stack sits on the window border. |

## 2. Visual identity

**Cut tiles on a dark bench.** Every cell is a small matte tile with clipped
corners, lit from above, resting in a well that has an edge. Motion stays where
it is today, in the effects; the resting picture is quiet, exact and legible.

"Tactile" in flat drawing means four things, all rectangles and triangles, no
gradients and no gloss. Values at `CELL` = 30:

| Property | Value | Drawn as |
| --- | --- | --- |
| Tile | 28 by 28, inset 1 (as today) | Unchanged footprint; `Fx::block` still gives the rectangle |
| Corner | 2 px chamfer | Face of 28 by 24, two strips of 24 by 2, four triangles |
| Light edge | 2 px strip at the top | Face colour mixed 38 % to white (falling), 20 % (locked) |
| Shade edge | 3 px strip at the bottom | Face colour mixed 30 % to black |
| Locked face | Piece colour mixed 10 % to `well` | Settled tiles are a touch duller than the one in the hand |
| Contact shadow | 3 px, black at 27 %, inset 4 px each side | Only under a locked tile with an empty cell below |
| Size mark | See section 3 | One or two rectangles |

About 11 primitives per cell, 264 cells at most: under 3 000 untextured shapes
per frame in one batch.

![Before and after, 4x](assets/proposal-cell-closeup.png)

Current and proposed cells at four times size: falling piece, landing outline,
locked cells of 3 and 5.

## 3. Colour system

| Token | Hex | r, g, b (0 to 1) | Use | Contrast on `bg` / `well` |
| --- | --- | --- | --- | --- |
| `bg` | #101219 | 0.063, 0.071, 0.098 | Window, panel, overlay card | |
| `well` | #191B24 | 0.098, 0.106, 0.141 | Well, preview slots, key caps | 1.09 |
| `band` | #1E202A | 0.118, 0.125, 0.165 | Every second column | 1.15 / 1.06 |
| `line` | #2C2F3D | 0.173, 0.184, 0.239 | Hairlines, slot outline, empty level pips | 1.41 / 1.29 |
| `rail` | #434759 | 0.263, 0.278, 0.349 | Well edge, card and key-cap outline | 2.03 / 1.87 |
| `text.hi` | #ECEEF4 | 0.925, 0.933, 0.957 | Numbers, key names, wordmark | 16.13 / 14.79 |
| `text.mid` | #A3A9BC | 0.639, 0.663, 0.737 | Labels, actions | 7.98 / 7.32 |
| `text.low` | #7C8298 | 0.486, 0.510, 0.596 | `BEST` and `THEN` labels only | 4.90 / 4.50 |
| `piece.3` cobalt | #4670E4 | 0.275, 0.439, 0.894 | 3 cells | 4.19 / 3.84 |
| `piece.4` ember | #EE8440 | 0.933, 0.518, 0.251 | 4 cells | 7.14 / 6.55 |
| `piece.5` bone | #F6F0DC | 0.965, 0.941, 0.863 | 5 cells | 16.40 / 15.05 |
| `accent` mint | #6FD6B4 | 0.435, 0.839, 0.706 | Events only: level, gain, new best | 10.65 / 9.77 |

The three pieces keep their hue families and their order of lightness, so the
game still looks like itself. Each step was pushed apart:

| Vision | 3 vs 4 | 4 vs 5 | 3 vs 5 | Luminance ratio 3:4, 4:5 |
| --- | --- | --- | --- | --- |
| Normal | 51.0 | 31.5 | 51.2 | 1.70, 2.30 |
| Deuteranopia | 62.4 | 25.2 (was 15.5) | 52.1 | 2.01, 2.09 |
| Protanopia | 56.0 | 29.3 (was 18.4) | 47.8 | 1.26 (was 1.20), 2.73 |
| Tritanopia | 63.2 | 30.8 | 46.2 | 1.48, 2.37 |

The worst pair rises from 15.5 to 25.2. The 3:4 luminance step for protanopia
stays low (1.26); hue carries that pair (56.0), and the size mark covers it.

**Size mark, the cue that is not colour.** Engraved in the face, in the face
colour mixed 26 % to black (15 % once locked, so the stack stays calm):

| Size | Mark at 30 | At 15 (`THEN`) |
| --- | --- | --- |
| 3 | None: plain face | None |
| 4 | Centred square, 6 by 6 | 3 by 3 |
| 5 | Centred frame, 12 by 12, stroke 2 | 6 by 6, stroke 1 |

Plain, dot, frame: more ink means more cells. It is readable in greyscale.

`accent` is never drawn inside the well's stack and never on a tile, so it
cannot be taken for a size. Against bone it is close for protanopia (8.5); they
never meet as a pair that must be told apart.

![Tokens and piece colours under simulation](assets/proposal-palette.png)

## 4. Typography

**Recommendation: Barlow** (Jeremy Tribby, SIL Open Font Licence 1.1). Its
rounded-rectangle letterforms echo the tile, it is narrow enough for a 160 px
panel, and it ships as static TTF files, which matters: fontdue, which macroquad
uses, draws only the default instance of a variable font.

| | Barlow | Alternative: Red Hat Mono |
| --- | --- | --- |
| Licence | OFL 1.1 | OFL 1.1 |
| Files | `Barlow-Medium.ttf` 103 536 B, `Barlow-SemiBold.ttf` 108 348 B | One variable file, 68 356 B, default instance Regular only |
| Digits | Proportional (0 = 568, 1 = 353 units) | Tabular (all 600) |
| Embedding | 212 KB by `include_bytes!`, 2.3 % on a 9.3 MB binary | 68 KB, one weight |
| Character | Engineered, warm | Technical, closer to today's look |

Measured: none of the eight OFL sans faces tried (Barlow, Space Grotesk, Sora,
Outfit, Manrope, Rubik, Lexend, Inter) has tabular digits by default, and
macroquad cannot switch on the `tnum` feature. So numerals are laid out in
code: each digit centred in a slot as wide as `0`. The mock-ups do this.
The OFL text must ship beside the font file.

| Role | Weight | Size | Colour | Tracking |
| --- | --- | --- | --- | --- |
| Score; title best; game-over score | SemiBold | 46; 46; 52 | `text.hi` | Tabular slots |
| Lines, level | SemiBold | 28 | `text.hi` | Tabular slots |
| Best beside the score | Medium | 16 | `text.mid` | Tabular slots |
| Labels (`SCORE`, `NEXT`), caps | Medium | 13 | `text.mid`, or `text.low` | +1.5 px |
| Key name in a cap | Medium | 13 | `text.hi` | 0 |
| Action (`move`, `new game`) | Medium | 15 | `text.mid` | 0 |
| Wordmark, caps | SemiBold | 54 | `text.hi` | +7 px |
| Tagline, overlay heading, caps | Medium | 13 to 14 | `text.mid` | +2.5 to 3 px |

Four sizes of text and three of numerals, down from nine. `draw_text_ex` has no
letter spacing: tracked text is drawn letter by letter, as `Title::draw`
already does for the wordmark.

## 5. Component rules

Spacing scale, in view units: **4, 8, 12, 20, 32**. Panel content keeps its
column: x from 380 to 540.

| Component | Rule |
| --- | --- |
| Well | `well` fill, `band` on columns 1, 3, ... 11 (as today). A 1 px `rail` line at x = 360 gives it an edge. |
| Floor | The bottom of the window stays the floor; no extra line, so no row loses height. Tiles get their weight from the shade edge. |
| Grid | No lines. Bands only. |
| Locked cell | Tile as in section 2, locked face, mark at 15 %. Contact shadow below an overhang. |
| Falling piece | Same tile, full colour, light edge at 38 %, mark at 26 %. While it turns, draw the flat face only. |
| Landing outline | Tile outline, 2 px, piece colour at 85 % over what is behind; fill at 10 %. Measured 3.13 (cobalt), 5.07, 11.13 on `well`; 2.99 for cobalt on `band`. Still drawn under the piece, still on the real position. |
| `NEXT` | Slot 160 by 160, `well` fill, 1 px `line` outline. Tiles at 30. |
| `THEN` | Slot 80 by 80, same. Tiles at 15: chamfer 1, light 1, shade 2. Label in `text.low`. |
| Score block | Label baseline 30, number 74, `BEST` 97, hairline 108. |
| Lines, level | Labels 126, numbers 154. Under the level: ten pips of 6 by 3, 2 apart, `accent` for rows cleared in this level, `line` for the rest. |
| Keys | Rows at 522 + 24 n, as today. Key in a cap: 20 high, radius 3 (or a 2 px chamfer), `well` fill, `rail` outline. Arrows are triangles, not text. Action at x = 456. |
| Events | Level number, its underline and `+gain` use `accent`, not a piece colour. |
| Pause, game over | Veil `bg` at 72 % over the well only. Card 280 by 190 at (40, 235), `bg` fill, `rail` outline, 3 px `accent` strip on top. Heading in caps, 14. Game over shows the score at 52 and `NEW BEST` in `accent`, or `BEST n` in `text.mid`. One row of key caps. Timings unchanged. |
| Title | Drifting tiles at 30 % as today. Band 134 high at 86 %, hairline above and below. Wordmark in one colour, a three-tile mark above it (3, 4, 5), tagline in caps. `Enter` cap and `play`, pulsing as today. Panel: best, a legend of the three sizes, keys. Enter or Space still starts. |

## 6. Reference board

![Gameplay, title, game over](assets/proposal-sheet.png)

Single frames at 560 by 660: [gameplay](assets/proposal-gameplay.png),
[title](assets/proposal-title.png), [game over](assets/proposal-gameover.png).

These are mock-ups made with Python and PIL at scale 1, with square pixels for
shapes and anti-aliased text, as macroquad would give. Read against the brief:
the falling piece, outline, stack and next piece are the brightest things in
each frame, and nothing overlaps them.

## 7. UX findings

| Topic | Finding |
| --- | --- |
| Hierarchy | Today the eye goes to the `NEXT` slot outline first, then the score. It should go: well, next piece, score. Quiet slot outlines fix the order without moving anything. |
| Readability | Text passes contrast except the tagline (4.47). The real problem is the letterforms at 14 to 18 px, not the colour. |
| Lines to next level | The level rises every 10 rows, but the player must do the sum from `LINES`. Ten pips show it. |
| Onboarding | The key list works and stays. Nothing explains that colour means size, the one rule a stranger cannot guess. A three-row legend on the title panel says it without a sentence of instruction. |
| R and Esc | Shown only in overlays: correct, they do nothing during play. |
| Window | `window_resizable: false`, 560 by 660 logical. With a title bar it needs about 700 px of height: fine on 768 px screens. On a 4K screen at 100 % scale the window covers 31 % of the height and cannot be enlarged. |
| High DPI | `high_dpi: true` with a fixed camera: shapes stay sharp at any scale. From reading the code, text is rasterised at its logical size and then magnified, so at 200 % it would be soft; `camera_font_scale` exists in macroquad for this. Not verified: the test display was at scale 1. |
| Colour vision | See sections 1 and 3. Today size is told by colour only. |
| Flash | A 4-row clear whitens about 360 by 120 units once, briefly. One flash, not a series. An option to soften it is a design choice for later, not a defect. |
| Pause | The panel is not veiled, so the next two pieces stay readable in a pause. Whether that is wanted is a game-design question; this document does not change it. |

## 8. Recommendations

Cost: S under an hour, M half a day, L more than a day. Every change to a
constant or to `draw_*` also needs `docs/reference/rendering-and-layout.md`
updated.

| # | Problem | Why it matters | Solution | Impact | Cost, files | Downside | How to validate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R1 | Landing outline at 2.10 and 2.64 (A1) | It is the aiming aid; below 3.0 it fails WCAG 1.4.11 | Outline at 85 %, fill at 10 % | High | S, `main.rs` (`LANDING_ALPHA`, one fill) | Slightly more ink in the well | Recompute ratios; screenshot a cobalt outline on both column tones |
| R2 | Size told by colour only; 4 vs 5 at 15.5 | Size is the core read of the game | Palette of section 3 and size marks | High | S for colours, M for marks, `main.rs`, `title.rs` | Marks add detail to a full stack | Rerun the simulation; greyscale screenshot: can three sizes be named? |
| R3 | Falling piece and stack look the same (A2) | Slower read of where the piece is | Locked face 10 % duller, weaker light edge and mark | Medium | S, `main.rs` | Lock is now a small colour step; check it with the lock flash | Screenshot a piece beside same-colour stack |
| R4 | No material (A3) | The direction asks for it | Tile of section 2 behind one `draw_tile(rect, size, state)` | High | M, `main.rs`, `title.rs`; `fx.rs` if clear and fragment drawing should match | Squashed and turning tiles need care: fixed-px edges, flat face while turning | Stage keys F1 to F8, frame by frame; frame time with a full well |
| R5 | Pixel font (A4) | Retro look, weak small sizes | Barlow, two weights, digits in fixed slots | High | M, `main.rs`, `title.rs`, new `assets/fonts/`, licence file | +212 KB; text widths change, so every `measure_text` layout must be rechecked | Screenshot all states; score from 0 to 99 999 must not shift |
| R6 | Level and gain reuse a piece colour (A6) | One colour, two meanings | `accent` for events | Medium | S, `main.rs` (`fx.rs` if the level band is tinted) | A fourth hue on screen, briefly | F6 then a clear; check `accent` never touches the stack |
| R7 | Loud slots, uneven labels and gaps (A7, A8) | Wrong reading order | 1 px `line` slots, one label size, spacing scale | Medium | S, `main.rs` | None found | Squint test on a screenshot: well, next, score |
| R8 | Rows to next level not shown | Removes mental sum | Ten pips under the level | Medium | S, `main.rs` | One more element; must stay quiet | Clear rows with F1 to F5 and watch the count wrap at 10 |
| R9 | Colour-means-size is never explained | Only unguessable rule | Legend on the title panel | Medium | S, `title.rs` | Title panel less empty | Ask someone new what the colours mean after one look |
| R10 | Wordmark in cycling colours (A5) | Arcade cliche, mixed meaning | One-colour wordmark with a three-tile mark | Medium | S, `title.rs` | Less colourful first screen | Compare both at window-icon size |
| R11 | Overlay: three sizes, keys by double space (A9) | Slower to parse | Card of section 5 with key caps | Medium | M, `main.rs` | Card is 40 px taller; fade timing must be rechecked | F7 and a lock; pause; with and without a new best |
| R12 | Well has no edge (A10) | Stack floats on the window border | 1 px `rail` at x = 360 | Low | S, `main.rs` | The line must move with the well when an impact kicks it | Hard drop, frame by frame |
| R13 | Key list is plain text | Keys do not look like keys | Key caps, triangle arrows | Low | M, `main.rs`, `title.rs` | More shapes in the panel | Readability at scale 1 |
| R14 | Text likely soft at 200 % | Precision is the direction | Rasterise text at physical size (`camera_font_scale`) | Unknown | S to M, `main.rs`, `title.rs` | Unverified need | Run on a real scaled display first |

### Priority

1. R1: smallest change, fixes a measured failure.
2. R2, R3: palette, marks, locked face. The game's own idea, made robust.
3. R5: typeface. Largest change to the look for the player.
4. R4: tiles. The identity itself; after R2 so the mark is designed once.
5. R6, R7, R8: panel order, accent, level pips.
6. R9, R10, R11: title and overlays.
7. R12, R13, R14: polish, and one item to verify.

### Do not change

- Colour by cell count, three hues, rising lightness.
- The dark field, with pieces as the only saturated elements.
- Column bands instead of grid lines.
- The fixed 560 by 660 view, the well at 360, the panel at 200, slot sizes
  and positions, the key list always on screen.
- The falling piece, its outline, the stack and the next piece are never
  covered; overlays cover the well only when play has stopped.
- The outline follows the real position in the same frame as the key.
- Effects add no colour of their own (with `accent` as the single exception,
  outside the stack) and the panel never shakes.
- One key from the title to play. No menus, no options screen.
- No images, no shaders, no gradients, no glow.

### Limits of this study

- One display, scale 1, Xvfb software rendering. No high-DPI, no real monitor
  gamma, no second operating system.
- Colour-vision results are simulation, not tests with people. Anomalous
  trichromacy (the common, milder form) was not simulated; it lies between
  normal and the figures given.
- The mock-ups show the resting picture. How tiles look while squashing,
  turning, flashing and breaking up is untested.
- Barlow was measured and rendered with PIL (FreeType), not with fontdue.
- Originality was judged against the brief (no fixed piece set, no rainbow
  per shape, no pixel type, no neon), not by a search of existing games.
