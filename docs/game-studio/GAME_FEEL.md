---
title: Game feel
description: Audit of every visual answer the game gives today, a shared timing vocabulary, a specification per event, the multi-row clear in detail, a readability budget and a prioritised list of changes.
source:
  - src/fx.rs
  - src/main.rs
  - src/title.rs
  - Event
  - Fx
  - Fx::on
  - Fx::tick
  - Fx::block
  - Fx::piece_pose
  - Fx::kick_px
  - Fx::draw_under
  - Fx::draw_clear
  - Fx::draw_over
  - Game::gravity
  - Game::sidestep
  - Game::rotate
  - Game::draw_well
  - Game::draw_panel
---

# Game feel

Stage A: investigation and design. Nothing in `src/` was changed. Line numbers
refer to the source as it was read for this audit.

**Summary.** The effect layer is in good shape. It is one-way (events in,
drawing out), frame-rate independent, never delays input, and most of what it
does should be left alone. Four events have no visual answer at all. The
multi-row clear is a 1-row clear with more of everything; it has no structure
of its own. The rest is tuning and naming.

## How this was observed

- Code: `src/fx.rs` in full, the `Event` enum, `Game::update`, `Game::gravity`,
  `Game::draw*` and the main loop in `src/main.rs`, `src/title.rs`,
  [Effects](../reference/effects.md) and the 14 tests in `src/fx.rs`.
- Frames: the staging build on a private Xvfb display, captured with
  `ffmpeg -f x11grab -framerate 60`, keys sent with `xdotool`. 14 sequences:
  move, turn, soft drop, hard drop, refused move, lock delay, clears of 1, 2, 4
  and 5 rows, level-up, a lock during a clear, game over, new game.
- Frame rate obtained: ffmpeg delivered 60 frames per second (78 frames in
  1.3 s), and during a clear nearly every frame differed from the one before,
  so the game rendered at about 60 fps under software rendering.

Limits: timings below come from the constants, not from frames; a frame only
proves appearance to within 17 ms. No sound was heard (no audio device), so
nothing here judges audio-visual sync. Nobody played: this is an analysis of
captures, not a playtest. Colour was judged on PNGs, not on a calibrated screen.

## 1. Audit

Easing names: **out** is `ease_out` (cubic, `fx.rs:66`), **in-out** is
`ease_in_out` (smoothstep, `fx.rs:71`), **fade** is `fade` (quadratic decay,
`fx.rs:77`), **follow** is the exponential catch-up in `Fx::tick`
(`fx.rs:468-469`).

| Event | What the player sees today | Duration | Easing | Constants | Verdict |
| --- | --- | --- | --- | --- | --- |
| Move (key or repeat) | Real piece and landing outline jump at once. The drawn piece closes the gap; a 20% copy trails 1.8 times further back. | 85% in 50 ms, settled by about 80 ms | follow | `SLIDE_RATE` `fx.rs:19`, `SLIDE_MAX` `:21`, copy `main.rs:410-414` | keep |
| Turn | Drawn piece unwinds a quarter turn, brightened by 22%. | 85% in 41 ms; flash 90 ms | follow, fade | `SPIN_RATE` `:20`, `TURN_FLASH` `:22`, `fx.rs:545` | keep |
| Refused move or turn (`Blocked`) | **Nothing.** In the capture, the frames after a Left press against the wall are identical. | - | - | `fx.rs:319` | **gap** |
| Gravity row | Same glide as a move, downward, no copy. | as move | follow | `fx.rs:324` | keep |
| Soft drop (`SoftDropped`) | No effect of its own. The glide makes it a continuous fall; the drawn piece runs 0.3 to 1.3 cells behind the real one at 40 ms per row. | while held | follow | `main.rs:348`, `fx.rs:319` | keep |
| Touchdown and lock delay | **Nothing for 500 ms.** The landing outline disappears because it coincides with the piece (`main.rs:399`); that is the only cue. Resets (15 per piece) are invisible. | 500 ms | - | `LOCK_DELAY` `main.rs:112`, `LOCK_RESETS` `:113` | **gap** |
| Spawn | Piece drops in from half a cell above. Not for the first piece of a game: `Fx::default` starts with no slide. | about 50 ms | follow | `SPAWN_SLIDE` `fx.rs:23`, `:405` | keep, fix first piece |
| Lock (any) | Squash toward the lowest edge by 7 to 20%, 1-unit bulge, cells brightened 22 to 67%, cells underneath 6 to 22%, a contact line on each resting edge. | in 25, out 160; flash 140; under 182; line 180 ms | linear in, out; fade | `SQUASH_IN` `:26`, `SQUASH_OUT` `:27`, `LOCK_FLASH` `:28`, `fx.rs:128`, `:578-582`, `:736` | keep |
| Hard drop | Streak per column, ring from the bounds, at most 10 fragments, well knocked 1.5 to 4 units. All scale with `drop_power` (full at 10 rows). | trail 200, ring 260, knock 160, fragments 220 to 400 ms | linear, out, fade | `TRAIL` `:30`, `SHOCK` `:31`, `KICK` `:32`, `fx.rs:96`, `:373` | keep |
| Hard drop of 0 rows | Lock effect only. | - | - | `fx.rs:354` | keep |
| 1-row clear | Two fronts from the closing column, cell white for 50 ms, shrink in 70 ms, 2 fragments per cell, seam, pulse lines, 2-unit knock, well floor lifted 2.5%. | sweep up to 96 ms, last cell gone by 216 ms | linear sweep, out, quadratic shrink | `SWEEP_SPEED` `:36`, `HOLD` `:38`, `BURST` `:39`, `RIPPLE` `:46` | keep |
| 2 to 5-row clear | The same, with more fragments, a harder knock, longer pulse lines, and each row 12 ms after the one below. | last cell gone by 228 to 264 ms | same | `ROW_LAG` `:37`, `fx.rs:503-504`, `:412`, `:640-644` | **tune**: see section 4 |
| Stack collapse | Rows above come down, the nearest first. Nothing marks their arrival. | starts 170 ms, 150 ms per row, done by 320 to 384 ms | in-out | `COLLAPSE_AT` `:40`, `COLLAPSE_LAG` `:41`, `COLLAPSE` `:43` | tune: no landing |
| Lock during a clear | Clear runs 4 times faster, or is inherited by the new clear in 60 ms. No jump. | about 4 frames | same curves | `HURRY` `:44`, `INHERIT` `:45` | keep |
| Score | Count-up, tint in the piece colour, `+points` at 16 px. | 450 ms; tint 700; label 1000 ms | out, fade | `ROLL` `:51`, `GAIN` `:52`, `fx.rs:597`, `:604-608` | tune: label size |
| Lines counter | **Nothing.** The number changes in one frame. | - | - | `main.rs:437` | gap, minor |
| Level-up | Old number leaves upward, new one arrives highlighted with a widening underline; a 10% band rises through the well under the blocks. Later effects are up to 35% livelier. | slide 220; glow 1300; underline 600; band 600 ms | out, linear, in-out | `LEVEL_SLIDE` `:53`, `LEVEL_SWEEP` `:54`, `GLOW` `main.rs:21`, `:458` | keep |
| Game over | Final state held, then dimmed from the top down, then the box rises 10 units. | hold 450; dim 400 + 12 per row; box at 800 for 250 ms | in-out, out | `OVER_*` `fx.rs:57-61` | keep |
| New game (R) | **One-frame cut.** In the capture exactly one frame changes. | 0 | - | `main.rs:687-693` | **gap** |
| Title to play | The same cut. The title itself fades in over 800 ms. | 0 | - | `main.rs:664-668`, `FADE_IN` `title.rs:12` | **gap** |
| Pause | Overlay at once, effects frozen. | 0 | - | `main.rs:715` | keep |

Evidence, hard drop of 19 rows, 17 ms per frame:

![Hard drop: trail, ring, squash and flash over eight frames](assets/feel-hard-drop.png)

Evidence, lock delay: six frames 100 ms apart with a piece resting on the floor.
They are identical.

![A resting piece over 500 ms: nothing changes](assets/feel-lock-delay.png)

Two further findings from the frames:

- While a collapse plays, the landing outline of the next piece is drawn
  against the real well and can sit inside blocks that are still drawn high
  (visible in the 4-row sheet in section 4). This is the documented limit of
  `Fx::block`. The outline is truthful; it must stay so.
- Blue `+100` at 16 px on the panel background is the weakest text on screen.

## 2. Timing and easing

### In use today

About 25 different durations, in milliseconds:

| Group | Values |
| --- | --- |
| Answer to a key | 41 and 50 (catch-up), 90 (turn flash) |
| Impact | 25, 140, 160, 160, 180, 182, 200, 260 |
| Clear | 12, 50, 60, 70, 150, 170, 300, 320, 500, 600 |
| Panel | 80, 220, 300, 350, 450, 600, 700, 1000, 1300 |
| End | 250, 400, 450 |

Curves: follow, out, in-out, fade, plus four written inline: linear
(`fx.rs:662`, `:669`), `(1 - p)^2` (`:739`, `:750`, the same as fade),
`(1 - p)^1.5` (`:776`) and quadratic ease-in for the shrink (`:702`).

### Inconsistencies

- One impact uses four near-equal lengths: 140 (flash), 160 (squash), 160
  (knock), 180 (contact line). Nobody can see the difference; nobody chose it.
- Ten durations are literals in drawing code, not constants: `fx.rs:597`,
  `:604`, `:608`, `:640`, `:700`, `:726`, `:736`, `:770` and `main.rs:458`.
  `GLOW` lives in `main.rs` while `LEVEL_SLIDE` lives in `fx.rs`.
- Fade is written out by hand twice (`fx.rs:739`, `:750`).

None of this is visible to a player. It matters when a new effect is added and
its author has to pick a number.

### Proposed vocabulary

| Name | Value | Used for | Maps today's |
| --- | --- | --- | --- |
| `SNAP` | 50 ms | Answer to a key; nothing a hand causes takes longer to start arriving. | catch-up, `HOLD`, `INHERIT`, refused-move bump |
| `BEAT` | 150 ms | One impact, start to rest. | `LOCK_FLASH`, `SQUASH_OUT`, `KICK`, contact line, `COLLAPSE` |
| `SWELL` | 300 ms | Light leaving the place of an impact. | ring 260, seam 320, lift 300, gain rise 300 |
| `LINGER` | 600 ms | Slow, under the blocks or in the panel. | `LEVEL_SWEEP`, underline, `CLEAR_END`, `RIPPLE` 500 |

Named exceptions that stay as they are: `TRAIL` 200 (longer would hang over
the column the next piece may use), `ROLL` 450, `GAIN` 1000 and `GLOW` 1300
(reading time, not motion), and the game-over set.

Curves, three names plus the follow:

| Name | Function | Rule |
| --- | --- | --- |
| follow | `exp(-rate * dt)` | Anything chasing the player's input. |
| out | `ease_out` | Arrivals: things that appear or expand from an event. |
| in-out | `ease_in_out` | Things with mass that travel: collapse, dimming, the level band. |
| fade | `fade` | Light going out. |

## 3. Event by event

"Readable" names what must stay fully visible. New means new code, tune means
an existing constant changes, unchanged means leave it.

| Event | Intent | Sequence (ms) | Readable | Status |
| --- | --- | --- | --- | --- |
| Move | Speed and direction: the piece is light and obeys. | 0: real piece and outline in place. 0-50: drawn piece closes 85%, copy fades with it. | Outline, at the real column from frame 0. | unchanged |
| Turn | Direction of the turn; confirmation it happened. | 0: real cells turned. 0-41: unwinds 85%. 0-90: brightened. | Outline; final shape by 100 ms. | unchanged |
| Refused move | Consequence: the wall is solid, the key was heard. | 0: drawn piece offset 3 units toward the obstacle. 0-50: follow brings it back. Refused turn: 0.12 rad, same decay. No flash: brightness means success. | Outline does not move. Piece never leaves its cells by more than 3 units. | new (R2) |
| Soft drop | Speed: the player is pushing. | Glide at 40 ms per row, drawn piece up to 1.3 cells behind. | Outline. | unchanged |
| Touchdown | Weight: it has arrived but is not set. | 0: contact line at 25%, squash 4%. 0-90: both gone. Not after a hard drop. | Piece colour and shape. | new (R1) |
| Lock delay | Consequence pending: how long is left. | 0-500: the fill warms toward white, `0.18 * (t / 500)^2`, so the last 150 ms are clearly hot. A move that restarts the delay drops it to 0 at once. After the 15th reset it no longer drops. No blinking. | Colour identity (never more than 18% white), cell edges. | new (R1) |
| Lock | Weight: it is part of the stack now. | 0-25: squash. 25-185: recover. 0-140: flash. 0-180: contact line. | Stack and next piece from frame 0. | unchanged; durations to `BEAT` with R7 |
| Hard-drop impact | Speed and weight, scaled by distance. | 0: piece landed, next piece live. 0-200: trail. 0-260: ring. 0-160: knock up to 4 units. | Landed cells, new piece, its outline. | unchanged |
| 1-row clear | Consequence: this row is gone, quickly. | 0-96: sweep. +50: white. +70: shrink. 170-384: collapse. | Stack true by 384. | unchanged |
| Multi-row clear | Scale: a different kind of event, not a louder one. | Section 4. | Stack true by 444 at worst. | tune + new (R3) |
| Stack collapse | Weight: the stack falls and lands. | 170: starts. 320: nearest rows arrive; for 2 rows or more a settle knock of 1.5 to 3 units. | Rows keep their shape while moving. | new, small (R3) |
| Score feedback | Consequence, sized to the gain. | 0: `+points` in 80 ms, 16 to 24 px by rows. 0-450: count-up. 0-700: tint. Lines number tinted for 450. | Score digits. | tune (R5) |
| Level-up | Stakes rise: the game got faster. | 0-220: number swap. 0-600: underline, band. 0-1300: glow. | Well content; the band is under the blocks at 10%. | unchanged |
| Game over | Finality without punishment; R is live at once. | 0-450: hold. 450-1100: dim. 800-1050: box. | Final stack during the hold. | unchanged |
| New game | A clean start, felt as a start. | 0: well, piece and outline at full strength, input live. 0-150: well floor fades in from the background colour under the piece. First piece drops in from 1.5 cells. | Piece and outline from frame 0. | new (R4) |
| Title to play | Same as new game: one key from launch to play. | Same sequence. | Same. | new (R4) |

## 4. Multi-row clear

### What is wrong today

A 4-row clear follows the 1-row timeline to within 36 ms. It differs in
quantity only: 5 fragments per cell and not 2, a 5-unit knock and not 2, longer
pulse lines. The 12 ms row lag is under one frame; it shows as a slant of about
1.4 cells per row, not as a sequence. The stack then drops four rows in the
same 150 ms it takes to drop one, and lands on nothing.

1 row, 33 ms per frame:

![One row cleared](assets/feel-clear1.png)

4 rows, 33 ms per frame. Same rhythm; the outline of the next piece is visible
inside the falling stack in the lower row of frames.

![Four rows cleared](assets/feel-clear4.png)

### The six beats

| Beat | What happens | Change |
| --- | --- | --- |
| 1. Identification | At frame 0 every cell of every cleared row is tinted 25% white, before any front reaches it, fading over 80 ms. The player sees how many rows went before anything moves. 2 rows or more only. | new, in the `t < 0` branch of `Fx::draw_clear` |
| 2. Energy propagation | Fronts leave the closing column of the lowest row; each row above starts 20 ms later. The stagger becomes 20 to 80 ms, more than a frame per row: the energy visibly climbs. | `ROW_LAG` 12 to 20 ms for 2 rows or more |
| 3. Fragmentation | Unchanged: white 50 ms, shrink 70 ms, 3 to 5 fragments per cell, at most 320. | none |
| 4. Stack collapse | Starts 15 ms later per extra row, so it follows the last row and does not overlap it more than a 1-row clear does. Row time stays 150 ms. When the nearest rows arrive, the well takes a settle knock of `1 + 0.5 * (n - 1)` units over `BEAT`. | `COLLAPSE_AT + 0.015 * (n - 1)`; knock from `Fx::tick` |
| 5. Score reaction | `+points` at 16, 18, 20, 22, 24 px for 1 to 5 rows, from frame 0. Count-up unchanged. | literal in `Game::draw_panel`, rows from `Fx::gain` |
| 6. Return to gameplay | The next piece and its outline are live from frame 0. Stack true by the times below. Fragments finish alone, small, under 1 s. | none |

### Timeline

Worst case: the piece closes the rows at a wall (11.5 cells of sweep) and loose
rows sit 8 or more rows above. Milliseconds from the lock.

| Rows | Identification | Last front starts | Last cell lit | Last cell gone | Collapse starts | Settle knock | Stack true (worst) | Today |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | - | 0 | 96 | 216 | 170 | - | 384 | 384 |
| 2 | 0-80 | 20 | 116 | 236 | 185 | 335, 1.5 units | 399 | 384 |
| 3 | 0-80 | 40 | 136 | 256 | 200 | 350, 2 units | 414 | 384 |
| 4 | 0-80 | 60 | 156 | 276 | 215 | 365, 2.5 units | 429 | 384 |
| 5 | 0-80 | 80 | 176 | 296 | 230 | 380, 3 units | 444 | 384 |

Scaling rule: every extra row adds 20 ms of climb and 15 ms before the
collapse, nothing else. The cost is at most 60 ms more before the stack is
true, for 5 rows. Budget: never above 450 ms.

What distinguishes it from 1 row after the change: a visible count at frame 0,
a climb the eye can follow, a collapse that lands, a larger gain label. No
extra fragments, no extra brightness.

### A lock during it

The `hurried` rule is unchanged and needs no new case:

- Every new time is on `Clear::clock`, so a hurried clear runs them 4 times
  faster with the rest. Worst case, a lock at 0 ms into a 5-row clear: the
  collapse starts at once (`COLLAPSE_AT.min(at)`), and the stack is true after
  `(64 + 150) / 4 = 54` ms, four frames, as today.
- A hurried clear skips the settle knock: the new lock brings its own impact.
- A clear replaced by another clear drops its tint and its knock with it;
  `Clear::inherit` is untouched.
- Input is never read by any of this. `Fx` has no reference to `Game`.

## 5. Readability and safety budget

| Limit | Budget | Today (worst) | After the changes |
| --- | --- | --- | --- |
| Well displacement | 8 units, downward only, panel never moves | 8.1 (5 rows at full energy, `fx.rs:412`) | clamp `Fx::knock` to 8 |
| Falling piece off its real cells | 2 cells while moving, 3 units when refused | 2 cells (`SLIDE_MAX`) | same |
| Area above 80% white | 15% of the view, 150 ms | 14.6% (5 lit rows), about 120 ms | same; the 25% tint is not a flash |
| Whole-well brightening | 12.5% white, fading over 300 ms | 12.5% (5 rows, `fx.rs:640`) | same, capped at that |
| Full-screen flash | none, ever | none | none |
| Bright events per second | 3 | bounded by play: one per lock | same |
| Stack drawn away from the truth | 450 ms; 4 frames after a lock | 384 ms | 444 ms |
| Effects over the piece, outline, next piece | none opaque; fragments at most 6.5 units | holds | holds |
| Effects in the panel | score, gain, lines, level only | holds; fragments are clipped (`fx.rs:766`) | holds |

Reduced motion. The game has no settings: keys are fixed in `Game::update`.
Proposal: one switch, `Fx::calm`, set from a key or an environment variable (a
decision for whoever owns controls). With it on: knock and settle knock 0,
squash 0, turn drawn without unwinding, no fragments, cleared rows fade over
`BEAT` without the sweep, level band off. Kept: catch-up of moves (it aids
tracking), lock flash, collapse, count-up, lock-delay warming. Everything is
already a function of age, so each is one multiplication.

## 6. Recommendations

Cost: S is under an hour in one function, M is several functions and a test,
L is more. In priority order.

### R1. Show the lock delay (gap, M)

- Problem: a piece rests for 500 ms with no change on screen, and the 15
  resets are invisible. Verified in frames and in `Game::gravity`.
- Why: the delay is the most consequential timer in the game and the only one
  the player cannot see. Without it, a lock at 500 ms looks arbitrary.
- Solution: the touchdown and warming of section 3. `Game::gravity` pushes
  `Event::Landed` on first contact (when `ground` was 0 and the piece did not
  just move) for the squash and line in `Fx`. The warming is state, not an
  effect: `Game::draw_well` passes `ground / LOCK_DELAY` to `draw_piece`, as
  it already passes the real landing row.
- Impact: high. Also gives sound a touchdown to answer.
- Cost: M. `Event`, `Game::gravity`, `Fx::on`, `Fx::piece_pose`,
  `Game::draw_well`.
- Downside: one more event; a warm piece is slightly less saturated. Must not
  fire on every reset.
- Validate: unit test that `Landed` is pushed once per touchdown and not on a
  reset; fx test that the squash is gone after 90 ms; capture with Down held
  onto the floor and compare with `feel-lock-delay.png`.

### R2. Answer a refused move (gap, S)

- Problem: `Blocked` draws nothing (`fx.rs:319`).
- Why: every key deserves an answer; today a press into a wall looks like a
  dropped input.
- Solution: `Blocked { dx }` (0 for a refused turn). `Fx::on` sets `slide.x`
  to `0.1 * dx` cells, or `spin` to 0.12 rad; the existing follow removes it.
- Impact: medium. Cost: S. `Event`, `Game::sidestep`, `Game::rotate`, `Fx::on`.
- Downside: a contract change that `sound` also reads; announce it.
- Validate: fx test: after `Blocked { dx: -1 }` the pose is 3 units left and
  under 0.5 after 100 ms; capture as the `blocked` sequence.

### R3. Give the multi-row clear its own structure (tune, M)

- Problem, why, solution: section 4.
- Impact: high for the moments the game is played for.
- Cost: M. `Clear::reached`, `Clear::row_dy`, `Fx::draw_clear`, `Fx::tick`
  (settle knock), one field on `Clear` for "knock sent".
- Downside: the stack is true up to 60 ms later for 5 rows.
- Validate: extend `a_bigger_clear_is_a_bigger_event` to assert a later last
  burst per row count; new test that the stack is true by 0.45 s for 1 to 5
  rows; `a_lock_during_a_clear_hurries_it_without_a_jump` must pass unchanged
  for 4 and 5 rows; captures with F2 to F5.

### R4. Arrive in a new game (gap, S)

- Problem: R and Enter cut to the game in one frame.
- Solution: `Fx::start()` in place of `Fx::default()` at `main.rs:667` and
  `:691`: an age that fades the well floor in over `BEAT` inside
  `Fx::draw_under`, and a first slide of -1.5 cells.
- Impact: low to medium. Cost: S. Downside: none found; nothing covers the piece.
- Validate: fx test that the fade is 0 after 150 ms and the pose is at rest
  after 300 ms; capture as `newgame`.

### R5. Size the score reaction (tune, S)

- Problem: `+100` and `+2500` look alike; the lines number has no answer.
- Solution: `Fx::gain` also returns the row count; label 16 to 24 px; lines
  number takes the score tint for 450 ms.
- Impact: low. Cost: S. `Fx::gain`, `Game::draw_panel`.
- Downside: at 24 px the label must still fit the 160-unit line; check `+2500`.
- Validate: capture F1 and F5 side by side.

### R6. Reduced motion and enforced caps (M)

- Solution: section 5. The `Fx::calm` switch, plus the 8-unit clamp in
  `Fx::knock`.
- Impact: accessibility. Cost: M. Downside: a second look to keep tested.
- Validate: fx test that `kick_px` is 0 and no fragment exists after any event
  with `calm` on; test that `kick_px` never exceeds 8 at energy 1.

### R7. Name the durations (hygiene, S)

- Solution: the four constants of section 2; move the ten literals to them.
- Impact: none visible. Do it with R3, not alone. Cost: S.
- Downside: shifts of 10 to 40 ms in six effects; the tests check behaviour.
- Validate: `mise run test`; one capture of a hard drop to confirm no change.

### Do not change

| Thing | Why |
| --- | --- |
| The one-way flow: `Event` in, drawing out | It is why effects cannot delay input or alter a rule. |
| Landing outline at the real position, from frame 0 | It is the instrument the player aims with. Never animate it. |
| Move and turn catch-up, the 20% copy | Already reads as fast and directed in 3 frames. |
| No trail under a soft drop | The documented reason holds: it would flicker on every row. |
| Hard drop: trail, ring, squash, knock, `drop_power` | The best effect in the game. Weight scales with distance. |
| The 1-row clear | It is the common case and it is quick. Do not lengthen it. |
| `hurried` and `inherit` | Correct, tested, and the reason clears never block. |
| `Spark` as it is | Closed-form, capped at 320. A general particle system is not needed. |
| Level-up and game over | Clear, restrained, interruptible. |
| Fragment counts and brightness | The goal is not more of either. |
