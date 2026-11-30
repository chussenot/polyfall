---
title: Decisions
description: The decisions the Studio Director took at the end of Stage A, the alternatives considered, the reason for each, and what is deliberately left unchanged.
source:
  - docs/game-studio/GAMEPLAY_DESIGN.md
  - docs/game-studio/VISUAL_IDENTITY.md
  - docs/game-studio/GAME_FEEL.md
  - docs/game-studio/AUDIO_DIRECTION.md
  - docs/game-studio/QA_FINDINGS.md
---

# Decisions

Each decision names the specialists who disagreed, if any. "Open" means the
author of the game decides. The work packages are in the
[roadmap](IMPLEMENTATION_ROADMAP.md).

## Gameplay

| # | Decision | Alternatives | Why |
| --- | --- | --- | --- |
| G1 | The pivot becomes the cell nearest the centre of the piece, chosen when the piece is made. | Keep the first cell. Turn about the bounding box. | The average shift on a turn falls from 1.03 to 0.68 cells and refusals at the wall disappear, with no change to which shapes appear. A bounding-box pivot puts cells off the grid for boxes with an odd side. |
| G2 | A turn may kick one row up when the piece rests on something. It costs one of the 15 lock resets. | No upward kick. A free upward kick. | Refusals on a flat floor fall from 30.7% today to 27.6% with G1 and to 2.1% with this. A free kick would let a piece be stalled for ever; charging a reset closes that. |
| G3 | No second rotation key for now. | Add counter-rotation. | It saves 0.37 key presses a piece. That does not earn a key, a line in the key list and a doubling of the rotation tests. Revisit after G1 and G2 are played. |
| G4 | The generator keeps its distribution. One redraw if a new piece has the same shape as either of the last two. | Uniform shapes. A bag of sizes. Leave repeats. | Uniform shapes cut the auto-player from 93 lines to 28: the unequal mix is the difficulty and the identity. One redraw takes repeats from 11.0% to 2.5% and costs the auto-player 2%. The piece stays unpredictable. |
| G5 | Scoring stays `rows² × 100`. No streaks, no level multiplier, no drop points. | Each of the three. | It is one rule and it already pays for planning. A streak bonus halves that reward; a level multiplier and drop points reverse it, and drop points would be half the score and depend on the frame rate. |
| G6 | The fall interval becomes `0.6 × 0.88^level`, never under 0.08 s, and keeps the time left over at each step. | Keep the linear curve. | Each level is 14% faster than the last instead of 9 to 17% and then 44%. Keeping the remainder removes most of the dependence on frame rate. |
| G7 | Before any rule changes: a random generator per `Game` that can be seeded, `Game::update(input, dt)`, and `dt` clamped. | Change rules first. | QA's condition. Without them G1 to G6 cannot be tested and a replay cannot be reproduced. |

## Visual identity

| # | Decision | Alternatives | Why |
| --- | --- | --- | --- |
| V1 | The identity is "cut tiles on a dark bench": a 28-unit tile with a 2-unit chamfer, a light edge and a shade edge. | Flat squares. Rounded, glossy tiles. | It is the brief's "tactile" within rectangles and triangles, about 11 primitives a cell, no shader. |
| V2 | The landing outline goes to 85% of the piece colour with a 10% fill. First visual change to ship. | Leave it. | It is the weakest graphic in the well and the cheapest to fix. |
| V3 | Colour still means size. The palette becomes cobalt `#4670E4`, ember `#EE8440`, bone `#F6F0DC`. | New hues. Colour by shape. | The worst pair under colour-blind simulation goes from 15.5 to 25.2. Colour by size is the game's own idea and stays. |
| V4 | Size also gets a mark that is not colour: plain for 3 cells, a dot for 4, a frame for 5. Not drawn at the half-size preview. | Colour only. | Art and QA disagreed: Art wants the mark everywhere, QA says it is noise at 15 units. The mark is dropped where it cannot be read. |
| V5 | Locked cells are duller than the falling piece. | Same drawing. | The falling piece must be the brightest thing in the well. |
| V6 | One typeface, Barlow (OFL), in two weights, embedded: 212 KB. Digits in fixed slots. | Keep the pixel font. Red Hat Mono. | The pixel font is the one retro element. A monospace reads as a terminal. |
| V7 | An accent, mint `#6FD6B4`, for events only: level progress, a new best. | Reuse the 4-cell orange, as today. | Today the level highlight is the colour of a piece. |
| V8 | The tile drawing (V1) ships only after a prototype shows it survives the squash, the spin and the break-up. | Ship with the palette. | Feel and QA: the mock-ups are a resting state. If the prototype fails, V2 to V7 stand without it. |

## Game feel and audio

| # | Decision | Alternatives | Why |
| --- | --- | --- | --- |
| F1 | A new event, `Landed`, when a piece first rests. Effects answer with a small squash and a contact line; sound with a quiet touch. The piece then warms over the lock delay. | Effects infer it. Leave the delay invisible. | Feel and Audio found the same gap separately. One event serves both and keeps them from reading game state. |
| F2 | `Blocked` carries its direction. Effects answer with a 3-unit bump toward the obstacle. | No visual. | The key is answered in sound but not in sight. |
| F3 | A multi-row clear gets its own structure: the count shown at once, rows lagging 20 ms, a later collapse, a knock when the stack settles. The stack is true within 444 ms. | More fragments. | The brief's six beats, at a cost of 60 ms. The rule that hurries a clear when the next piece locks is unchanged. |
| F4 | A reduced-motion switch and a clamp of 8 units on any screen knock. No full-screen flash. | None. | QA: a 5-row clear already whitens a quarter of the well. |
| F5 | Four named durations and three easings replace ten literals. | Leave them. | Consistency, and one place to tune. |
| A1 | The three songs stay, picked at random, as asked for on 28 November. The first game of a session plays the theme. | Audio's proposal: the theme by default and a selector on the title screen. | A selector is a menu, against "one key to play". **Open**: if three styles feel like three games when heard, the selector is the fallback. |
| A2 | At the end of a game the song fades in 150 ms instead of being cut. | Hard cut. | A cut can click; nobody has heard whether it does. |
| A3 | The sound bench checks headroom over all three songs. | Theme only, as today. | The worst case is over the French-touch song, at -1.0 dBFS, and the bench does not look there. |
| A4 | No per-song levels for effects. | Offsets per song. | Measured: no effect is masked more over the new songs than over the theme. |

## Checked by the author

On 30 November the author played the game on their laptop and found the audio fine, the frame
rate fine and the display good. That closes what the deviations below list as not checked: the
mix and the fade at the end (A2) heard, 60 frames a second with tiles, the type on a real display.
Still open: the reduced-motion switch.

## Deviations in Stage B

| Package | Deviation |
| --- | --- |
| 10 | Screenshots of play, the clear, the level-up, the pause and the end are taken from the staging build, which sets the scenes up with F keys. It draws exactly as the shipped build; it only skips the title screen and never saves a best. The title screen is taken from the shipped build. The README gained the pause and the end. `PRODUCT.md` and the overview, context and containers pages had said there was no file access, three source files and no font: all three stopped being true in Stage B, and now say what is. |
| 9 | Done: the name in one colour under a mark of three tiles, the tagline in capitals, the band with its hairlines, the legend of sizes in the panel; the first piece from 1.5 cells and the well coming up in 150 ms; the song fading in 150 ms at the end (A2); the theme for the first game (A1). The fade is two steps, not a ramp: the mixer takes a volume once every 93 ms. The recording of the ending passes, with -63.6 dBFS left unexplained in its worst block against a limit of -60: that is the fade inside a block, and it leaves little margin. Still true of A2: nobody has heard whether the cut clicked, or whether the fade is better. |
| 8 | The prototype passed its gate (V8) and the author chose to ship it as it is. Frame captures at 60 a second of a sideways move, a turn, a hard drop and a four-row clear show no gap, overlap or flicker. A flash or the heat of a resting piece now lights the tile itself, where it was a white square laid over it: the cut corners would have shown. The tile takes its edges back on the last frame or two of a turn, seen frame by frame, not at speed. Not checked: that 60 frames a second holds with a full well on a real machine; the captures are from a virtual screen. Known cost: a full stack of 4- and 5-cell pieces is busier than it was. |
| 7 | Done: Barlow in two weights, tracked capitals, numbers in fixed slots, the panel's order (score, best, lines and level with ten pips, next, then, keys), key caps with arrows, the card for a pause and for the end. Added: a score of seven digits is drawn smaller (40, then 34) because 46 fits six in the panel; the target of 9,999,999 without clipping needed it. The title screen takes the typeface and a key cap for its call to play, and keeps its three-colour name until package 9. Not checked: a dense display (scale 2); the game was only run at scale 1. The binary grows by about 210 kB for the two font files. |
| 6 | Done: the count tint, the climb, the later collapse, the settle knock, the 8-unit cap, the gain label's size. Not done: the reduced-motion switch (it needs a key or a setting, which is a decision for the author) and the renaming of durations (no visible change; left for a quiet moment). Found by the existing tests: a settle knock after a stalled frame, fixed before it shipped. New limit: the clear cues' thud now comes 0.07 to 0.11 s before the stack lands for two rows or more. |
| 5 | No squash on touchdown: 4% of a cell is about one unit, not seen. The touchdown line is brighter and longer than specified (0.5 for 150 ms, not 0.25 for 90 ms). The warming reaches 30% white, not 18%, and a line under the resting cells carries the same heat, because a bone piece has little white left to take on. The touch cue sits 2 dB under the bench's audibility floor, on purpose; nobody has heard it. |
| 4, fix | Reported by the author in play: rows that lacked only the last column looked full. The palette of package 4 brought the well and the panel to a contrast of 1.09, so an empty last column read as part of the panel. The well now has an edge, `RAIL`, which the visual spec had listed and package 4 had left for later. |
| 4 | The gain label and the score's tint also take the accent, as the visual spec lists them among events; they took the colour of the piece that scored. Text and background tokens are applied with the palette. Measured contrast against the well: outline 3.1, 5.1, 11.1; locked cells 3.4 or more. |
| 3 | None. The pace now stops at level 16 (160 rows), where it stopped at level 11. |
| 2 | The roadmap asked for each shape's share to stay within 1 point. It cannot: the commonest shape is the one most often drawn again. Measured: the corner of three goes from 22.4% to 18.6%, the bar of five from 0.59% to 0.69%; most to least is 27 to 1, was 38. Repeats of the last piece 11.2% to 2.5%; two alike on screen 30.0% to 7.4%. Accepted: the mix is still strongly uneven. |
| 1 | None. Measured in the game's own code: no refusal on the first turn or in mid-well, under 3% on an empty floor. A step up taken while the piece still rests afterwards is charged twice, once by the kick and once as a move on the ground: the price errs on the side of locking. |

## Deliberately not changed

- The generator's distribution, the three sizes and colour by size.
- The scoring rule.
- The well of 12 by 22, the two previews, the landing outline as an idea.
- The one-way flow of events, and `Fx` and `Desk` as listeners.
- The hard-drop impact, the one-row clear, the level-up and the end of a game.
- The two sound materials, the three tuned notes, the balance table and the
  master level.
- macroquad, and one direct dependency.
- No modes, no power-ups, no hold piece, no settings screen, no online scores.

## Open, for the author

| # | Question | Default if not answered |
| --- | --- | --- |
| O1 | Song choice: random (A1) or the theme with a selector? | Random, theme first. |
| O2 | Barlow adds 212 KB to a 9 MB binary. Acceptable? | Yes. |
| O3 | The one-colour wordmark replaces the three-colour one on the title. | Replace. |
