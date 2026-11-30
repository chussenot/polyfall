---
title: Visual and UX validation
description: Phase 2, Stage C. The visual identity under ten board conditions, late-game readability, display scaling, and the accessibility findings, with what was seen and what is still unverified.
source:
  - src/main.rs
  - src/tile.rs
  - src/ui.rs
  - src/title.rs
  - src/fx.rs
---

# Visual and UX validation

Direction kept: **geometric precision, tactile materials, kinetic energy.**
Nothing below replaces it.

All captures: Xvfb, Linux, scale 1, 560 × 660. The staging build was used to
set scenes up; it draws exactly what the shipped build draws.

## The ten conditions

![Space-start, empty, early, medium, dense](assets/conditions-1.png)

*Left to right: the first frame after Space on the title (shipped build), an
empty well, early game, a medium stack, a dense well.*

![Dense in greyscale, medium in greyscale, outline over the stack, clear, pause](assets/conditions-2.png)

*Dense and medium wells in greyscale, the outline in a deep gap, a three-row
clear at 0.12 s, the pause card.*

| # | Condition | Seen | Verdict |
| --- | --- | --- | --- |
| 1 | Empty board | Well, stripes, edge, piece, outline | Clear |
| 2 | Early game | Outline stands out on the empty well | Clear |
| 3 | Medium stack | Gaps read as dark cells; outline readable | Clear |
| 4 | **Dense late-game stack** | Busy but ordered; every hole visible as a dark square | **Readable; one weakness**, below |
| 5 | Active five-cell piece | Frame mark visible at 30 units | Clear |
| 6 | Outline in a deep gap | Cobalt outline on the dark well, contrast 3.1 | Adequate; the weakest of the three colours |
| 7 | Multi-row clear | Rows whiten together, then break up; the next piece is already live | Clear; see motion below |
| 8 | Pause | Card over the middle of the well, well dimmed 72% | Clear; hides rows 8 to 14 by design |
| 9 | Game over | Score at 52, NEW BEST in mint | Clear |
| 10 | Title | One-colour name, three-tile mark, legend | Clear |

## The one readability weakness: falling and locked tiles look alike

![The falling piece (left) and locked tiles of the same colour (right), at 4x](assets/zoom.png)

The falling piece is told from the stack by three things: it moves, it has a
landing outline, and it is 10% brighter (`SETTLED 0.10`). Measured contrast
between a falling and a locked tile of the same colour:

| `SETTLED` | Cobalt falling / locked | Ember | Bone | Cobalt locked / well |
| --- | --- | --- | --- | --- |
| **0.10 (now)** | **1.14** | **1.18** | **1.22** | 3.35 |
| 0.18 | 1.28 | 1.36 | 1.44 | 3.00 |
| 0.25 | 1.41 | 1.55 | 1.69 | 2.72 |

At 1.14 the difference is close to invisible when the piece rests against
same-coloured tiles, which happens most in a dense well, where it matters
most. The stack cannot simply be darkened further: past 0.18 the cobalt stack
falls under 3:1 against the well. **0.18 is the most that keeps the floor**,
and doubles the separation.

- Art Director: wants 0.18 now.
- Game Feel: the piece is almost always moving or outlined; the risk is only
  while it rests during the lock delay, when it also warms.
- QA: no person has reported confusing them. The author did not.
- **Studio Director's call:** a playtest observation decides (O-5). The change
  is one constant if needed (roadmap R-6).

## Colour-independent identification

![Dense well in colour and in greyscale](assets/dense-pair.png)

In greyscale, bone stands apart; cobalt and ember become similar greys
(contrast between them 1.71) and are told apart by the mark: plain for 3
cells, dot for 4, frame for 5. At 30 units the marks are readable. In the
`THEN` preview (15 units) there is no mark by design (V4), so a colour-blind
player relies on the shape there. **Adequate.** Not tested with people who are
colour-blind.

## Typography and contrast

| Text | Contrast on the background | Size |
| --- | --- | --- |
| Numbers, key names (`TEXT`) | 16.1 | 13 to 52 |
| Labels, actions (`DIM`) | 8.0 | 13 to 15 |
| BEST, THEN (`FAINT`) | 4.9 | 13 |

All above 4.5:1. The smallest text is 13 view units of capitals. At scale 1
on a 1080p laptop that is legible; on a 4K Linux screen it is not (see
below).

## Display scaling

Established by reading miniquad 0.4.11, not on hardware:

| Platform | What happens on a high-density display | Risk |
| --- | --- | --- |
| Linux (X11, XWayland) | The window is created at 560 × 660 **pixels**, whatever the display's scale. Confirmed under Xvfb with `Xft.dpi` set to 192: the window stayed 560 × 660. On a 4K screen that is a small window, with no way to enlarge it (`window_resizable: false`). | Text and tiles too small to read comfortably |
| macOS (Retina), Windows (scaling) | The window is scaled by the system; `high_dpi: true` gives a framebuffer twice as large. Text is drawn by `draw_text_ex` at its view size and stretched by the camera, so glyphs are likely rasterised at half resolution and look soft. Tiles are geometry and stay sharp. | Soft text |

The author reports the display looks good on their laptop; which platform and
scale that was is not recorded. **Neither risk has been seen on hardware.**

One change addresses both (roadmap R-5): let the window be resized, keep the
560 × 660 view letterboxed in it, and rasterise text at the real number of
pixels per view unit. It also serves small screens: a 1280 × 720 display
with a taskbar cannot show a 660-pixel window plus its title bar today.

## Accessibility

| Topic | Finding | Evidence | Priority |
| --- | --- | --- | --- |
| **Reduced motion** | Not built (F4 of Stage A was left open). The game moves the well (knock up to 8 units), slides and spins pieces, throws fragments, collapses rows over 0.4 s, slides the level number, raises the gain label, drifts pieces on the title and drops the first piece in. | source | **P1** |
| Mute state | In a game nothing shows that sound is off: the key list always says "mute" (D7). The title does say "sound on". | source | P1 |
| Colour independence | Marks on every tile at full size | ran | Good enough |
| Contrast | All text at 4.9:1 or more; outline 3.1:1 at worst | computed | Good enough |
| Photosensitivity | A five-row clear whitens a quarter of the well once. One flash an event, far under three a second. Not measured against a guideline. | ran | Covered by reduced motion |
| Keyboard | Keyboard only; every action has one key; no focus states to manage | source | Good enough |
| Focus loss | A key held while the window loses focus might stop the automatic pause (R8) | not verified | P2, verify |
| HiDPI and small windows | See above | source, Xvfb | P1 (with author decision) |

### Reduced motion: the smallest coherent version

One key toggles it, the same way M toggles sound, and the choice is kept
between runs beside the best score. No settings screen.

| Effect | Full | Reduced |
| --- | --- | --- |
| Well knock (hard drop, settle) | up to 8 units | none |
| Piece slide and spin after a move or turn | 50 ms catch-up | snaps |
| Refused-move lean | 0.1 cell | none (the sound remains) |
| Fragments, trail, shock ring | yes | none |
| Rows coming down after a clear | over about 0.4 s | at once: the stack is true when the next piece is live |
| Clear flash | 90% white | 40% white, no sweep fronts |
| Level number slide, gain label rise | slides | cross-fades in place |
| First piece drop-in, title drift | yes | none; title pieces stand still |
| Touchdown line, warming, lock flash | yes | kept: they are light, not motion, and carry information |

Effects never change rules or timing; with reduced motion they still do not.
The key and its label are the author's decision (STUDIO_DECISIONS D3). The
studio's suggestion: **F**, listed on the title and in the pause card as
"motion: full / less", not in the in-game list, which stays at six rows.

## Already good enough

The tile language, the palette, the outline, the panel's order, the type, the
card for pause and end, the title. Late-game density is busy, but holes and
edges stay legible in colour and in greyscale. No new decoration is needed.

## Small inconsistencies

- D8: the column stripes start on column 0 on the title and column 1 in the
  game, so they jump by a column when a game starts. Trivial.
- D9: during the 0.45 s count-up after a clear, BEST shows the new score
  while SCORE still counts. Trivial.
