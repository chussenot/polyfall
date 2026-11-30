---
title: QA findings
description: What was verified about Polyfall as it stands (commit d98f628), the defects and risks found, the rules no test covers, a manual regression checklist, and what QA needs from the other disciplines before Stage B.
source:
  - random_piece
  - Game::rotate
  - Game::update
  - Game::gravity
  - Game::lock
  - Game::tick_idle
  - main
  - best::file
  - best::load
  - best::save
  - Title::spawn
  - Speakers::load
  - stage::keys
---

# QA findings

> **Status, 30 November 2026.** This page records the state of 28 November. D1 to D6 and D12 are fixed; D7 to D11 and D13 are still open. Each finding's current status and its evidence are in the [Phase 2 implementation audit](phase-2/IMPLEMENTATION_AUDIT.md#previous-qa-findings-re-checked), and the release checks in [QA and release readiness](phase-2/QA_RELEASE_READINESS.md).

Stage A, investigation only: no source was changed. Every claim is marked
**ran** (observed in the running game or in a command's output) or **code**
(read in the source, not observed). Line numbers are those of commit `d98f628`.

How the game was run: release build and staging build under `Xvfb`, keys sent
with `xdotool`, screens captured with `import`, with a scratch `HOME`. To reach
a real score in the release build, a small script read the well from
screenshots and placed pieces with Left, Right and Space until a row cleared.
The machine has no sound card, so nothing here says anything about what is heard.

## Baseline

| Check | Result |
| --- | --- |
| `cargo fmt --check` | Pass |
| `cargo clippy --all-targets --all-features -- -D warnings` | Pass |
| `cargo test --all-features` | Pass, 59 tests |
| `cargo test` | Pass, 56 tests |
| `mkdocs build --strict` | Pass |
| `python3 tools/sound/bench.py check` | Pass ("check: all good") |

The source has 60 `#[test]` functions (main 23, fx 14, sound 17, stage 4, best 2).
No single run executes all 60: the song test is compiled only without `stage`,
and the four stage tests only with it. `mise run test` runs 59.

| Build and release | Finding |
| --- | --- |
| CI | None. There is no `.github` directory. `mise run check` is the only gate and it is run by hand. |
| Tags and versions | No git tags. `Cargo.toml` says `0.1.0`. |
| `mise.toml` pins | Only `pipx:mkdocs = 1.6.1`. Rust, `watchexec` and `mr-boxington` are `latest`, so two machines can lint with different compilers. `mise` was not installed here; the commands were run directly with rustc 1.97.0. |
| Platforms | Only Linux x86-64 under Xvfb was run. Windows and macOS paths in `best::file` are **code** only. |

## Defects

Severity: **High** loses player data or breaks a rule; **Medium** is visible in
normal play; **Low** is cosmetic, rare or a stale document.

| Id | Severity | Defect | Evidence | Status | Fix size |
| --- | --- | --- | --- | --- | --- |
| D1 | Medium | Starting a game with Space hard-drops the first piece. The title accepts Space, and the same frame then runs `Game::update`, which sees the same press. | `src/main.rs:660-668` falls through to `:701`; `:320` | **ran** | Small: `continue` after starting, or start on Enter only |
| D2 | Medium | Closing the window during a game loses a new best. The best is written only on `GameOver`, on Esc to the title and on R. | `src/main.rs:627-633`, `:679`, `:688`, `:707` | **ran** (score 100, window closed with `WM_DELETE_WINDOW`, no file written) | Small: save when the best is beaten, or on quit |
| D3 | Medium | About 31% of pieces, resting on an empty floor in the orientation they appear in, refuse to turn: there is one turn direction and no kick upward. The player gets `Blocked` with no way to tell why. About 6% refuse the turn on the row they appear on. | `src/main.rs:178` (kick list); simulation of `random_piece` and `Game::rotate`, 200 000 pieces | **code** + simulation | Medium: a design decision (floor kick, second direction, or pivot choice) |
| D4 | Low | Rotation is around a hidden cell. The pivot is the first cell the generator placed, which can be an end of the shape; the previews centre the shape and do not show it. Two pieces that look the same can turn differently, and a piece can appear up to 3 columns left of column 6. | `src/main.rs:65`, `:74`, `:85`, `:469-479` | **code** + simulation | Medium |
| D5 | Low | Fall speed depends on the frame rate (already listed in [Limits](../reference/limits.md)). Measured from the code: soft drop is 15 rows/s at 30 fps, 20 at 60, 24 at 120 and 144, against a nominal 25. The fastest level is 10 rows/s at 30 fps and 12 at 60 and above, against 12.5. | `src/main.rs:346-355` | **code**, computed with `f32` arithmetic | Small: keep the remainder, loop while a step is owed |
| D6 | Low | A long frame locks a resting piece at once, whatever resets it had left: `ground += dt` has no upper bound. A stall of 0.5 s is enough. In the air the same stall costs time but moves one row at most. With Left or Right held, a stall owes every repeat it skipped, so the piece runs to the wall. | `src/main.rs:339-341`, `:311-314` | In the air: **ran** (3 s `SIGSTOP`, piece moved one row at most). On the ground and held key: **code** | Small: clamp `dt` once in `main` |
| D7 | Low | Nothing in a game shows that the sound is muted. The title shows "sound on"; the game panel always says "M mute". | `src/main.rs:502`, `src/title.rs:115` | **ran** | Small |
| D8 | Low | The column stripes move by one column between the title screen and a game. | `src/title.rs:71` starts at 0, `src/main.rs:379` at 1 | **ran** (visible in screenshots) | Trivial |
| D9 | Low | While the score counts up after a clear, BEST shows the final value and SCORE a lower one (seen: SCORE 1946, BEST 2500). | `src/main.rs:431-435` | **ran** | Trivial |
| D10 | Low | A best-score file the game cannot parse is shown as 0 and then silently replaced by the first score above 0. That includes any value above 4 294 967 295 and a file with anything after the number. The file itself is left alone until then. | `src/best.rs:30-34` | **ran** (`not a number`, `4294967296`, `-5` all show BEST 0 and are not rewritten at launch) | Small: keep the old file aside, or report it |
| D11 | Low | Two instances overwrite each other's best: each compares against the value it read at launch. The write is not atomic, so a crash in the middle leaves an empty file, read as 0. | `src/main.rs:625-633`, `src/best.rs:37-41` | **code** | Small: read again before writing; write to a temporary file and rename |
| D12 | Low | [Limits](../reference/limits.md) says "No key quits the game". Esc on the title screen quits. | `docs/reference/limits.md:43` against `src/main.rs:656` | **ran** | Trivial (documentation) |
| D13 | Low | With no sound device the game runs, but its audio thread panics ("Can't open PCM device") and standard error receives one "Audio thread died" line for each sound: 539 lines in about 40 s of play. This is in the `quad-snd` dependency, not in `Speakers::load`, which only handles a file that fails to decode. | `src/sound.rs:449-460`; `quad-snd-0.2.8/src/alsa_snd.rs:30` | **ran** | Unknown: upstream |

## Verified and working

These were checked because they looked risky. They hold.

| Behaviour | Status |
| --- | --- |
| Pieces always appear inside the well: column 6 plus at most 4 cells either way stays in 2 to 10; the top is on row 0. | **code** + test `random_pieces_spawn_inside_the_well` |
| Esc and R do nothing during play; both work when paused and after the end. P is ignored after the end. | **ran** |
| Esc from a pause saves a new best (file contained `100`), the title shows it, and the next launch shows it. | **ran** |
| A game that ends with score 0 writes no file. The staging build never writes the file (best stays at 100 after a staged 2600). | **ran** |
| The game pauses itself after 8 s without a key, and after a 9 s stall of the process. A held key that the game does not use (`a`, 10 s) prevents it. | **ran** |
| Space held for 2 s drops one piece, not several. | **ran** under Xvfb with `xdotool keydown` |
| With no `HOME` and no `XDG_DATA_HOME` the game starts and keeps the best for the run only. No message says so. | **ran** (start), **code** (rest) |
| F5 then Space clears 5 rows for 2500; F6 then one row raises the level; F7 then Space ends the game with "New best". | **ran**, staging build |
| The lock delay cannot be extended for ever: 15 restarts per piece, not refilled when the piece falls further. A piece cannot float: rows are removed only at a lock, and a piece pushed off a ledge falls again with `ground` back at 0. | **code** + tests |
| `score` cannot overflow in practice: 2500 points at most per lock needs 1.7 million five-row clears. | **code** |
| Title-screen pieces stay inside the well. At most about 20 exist at once. | **code** |

## Risks

| Id | Risk | Evidence |
| --- | --- | --- |
| R1 | The piece generator is far from uniform over shapes. One 5-cell shape (a 2 by 2 square with one extra cell) is 40% of all 5-cell pieces; the straight bar of 5 is 1.7%; the straight bar of 4 is 8%. Any change to the generator changes difficulty, and no test describes the distribution. | Simulation of `src/main.rs:72-89`, 100 000 pieces per size |
| R2 | One global random generator, seeded from the clock, serves the pieces, the title-screen drift and the song choice. The piece sequence therefore depends on how long the title screen was shown. No game can be replayed. | `src/main.rs:618`, `:603`; `src/title.rs:33-57` |
| R3 | `Game::update` reads the keyboard and the clock itself. The whole input path (which key wins, key repeat state, the order move, turn, drop) can only be tested by a person or by a window driver. | `src/main.rs:303-326` |
| R4 | A pause leaves the well, the falling piece and both previews readable under a 70% veil. A player can pause to plan. The pause box also hides rows 8 to 13 of the well, where the falling piece may be. | `src/main.rs:541-553`; **ran** |
| R5 | The game ends only when the next piece overlaps a block where it appears. Near the top, survival depends on the shape and hidden pivot of the next piece. | `src/main.rs:266` |
| R6 | A turn that fits nowhere else may move the piece one row down, anywhere in the well, not only on the top row. | `src/main.rs:178` |
| R7 | Left, Right and Down that are still held act on the next piece at once. A soft drop held through a lock starts the next piece falling fast. | `src/main.rs:306-316`, `:325` |
| R8 | A key that the window system reports as still down (focus lost while held) would stop the automatic pause for good. Not reproduced: Xvfb has no window manager. | `src/main.rs:697` |
| R9 | The five-row clear flashes about a quarter of the well white at once. Nobody has measured it against a photosensitivity guideline. | **ran** (F5, Space, capture at 0.15 s) |
| R10 | For about 0.4 s after a clear the stack is drawn above where it is, while the next piece is already live (listed in [Limits](../reference/limits.md)). Longer effects make this window longer. | **ran** |
| R11 | No CI. A change that breaks `mise run check` can be merged. | Baseline |

## Coverage gaps

What the tests cover is described in [Tests](../reference/tests.md). The rules
below have no test. They are ranked by what a regression would cost the player.

| Rank | Untested rule | Why it matters |
| --- | --- | --- |
| 1 | The loop in `main`: screen changes, which key acts in which state, when the best is saved. | D1 and D2 are both here. None of it can be tested as written. |
| 2 | `Game::update`: Left against Right, press against hold, the order of move, turn and drop, `moved`, Space on a resting piece (`rows: 0`). | Every input rule. |
| 3 | The fall interval per level, its floor of 0.08 s at level 11, and the 0.04 s soft drop. | Difficulty curve. One wrong constant changes every game. |
| 4 | Rotation beyond four cases: kicks to the right, the two-cell kick at the right wall, refusal on the floor, refusal two rows above the top, the one-row-down kick away from the top row, 5-cell pieces. | D3, D4, R6. Any change to rotation is unguarded. |
| 5 | The lock delay through `update`: a turn restarts it, a blocked move does not, restarts are kept when the piece falls further, a new piece starts with 15. | Tested only by calling `gravity` with `moved` given by hand. |
| 6 | The generator: connected shapes, cell (0, 0) present, share of each size, share of each shape. | R1. |
| 7 | Clearing rows that are not adjacent (rows 18 and 20 with 19 kept). | `lock` is tested with adjacent rows only; `fx` has a test for the drawing side. |
| 8 | The end of the game with the well in more than one state: a piece that appears next to, not on, a block; `over` stops `update`. | R5. |
| 9 | `best::file` for each platform and each environment; a number that is too large; a read-only directory. | D10, D11. |
| 10 | `tick_idle` together with the lock delay and with a pause that starts on the frame a piece would lock. | Low: both are simple, but untested together. |
| 11 | `Title::spawn` bounds and `Title::tick` with a zero first frame. `src/title.rs` has no test. | Cosmetic. |
| 12 | Long frames in game logic. `fx` has two tests for irregular frames; the game has one (`held_key_repeats_after_a_delay`). | D5, D6. |

## Manual regression checklist

Use the release build unless a step says **staging** (`cargo run --release
--features stage`, which starts in a game). Run with a scratch `HOME` so that
the real best score is not touched. The best-score file on Linux is
`$HOME/.local/share/polyfall/best`.

| No. | Steps | Expected | Today |
| --- | --- | --- | --- |
| 1 | Launch. | Title screen, BEST shows the stored value or 0, pieces drift inside the well. | Pass |
| 2 | On the title, press Enter. | A game starts; the first piece is on the top row and falling. | Pass |
| 3 | On the title, press Space. | A game starts; the first piece is on the top row, not locked at the bottom. | **Fail (D1)** |
| 4 | On the title, press M, then Enter. | The title shows "sound on"; the game shows that it is muted. | **Fail (D7)** in the game |
| 5 | On the title, press Esc. | The process exits. | Pass |
| 6 | During play, press Esc, then R. | Nothing changes. | Pass |
| 7 | During play, press P; press P again. | "Paused" box; then play resumes with the piece where it was. | Pass |
| 8 | Pause, press R. | A new game: score 0, empty well, BEST unchanged or raised. | Pass |
| 9 | Pause, press Esc; press Enter. | Title screen; then a new game. | Pass |
| 10 | During play, touch nothing for 9 s. | The game pauses itself at 8 s. P resumes it. | Pass |
| 11 | During play, hold a letter key for 10 s. | Decide the intended result. Today the game does not pause. | Open |
| 12 | Hold Space for 2 s. | One piece drops. | Pass |
| 13 | Hold Right until the piece reaches the wall; keep holding through the lock. | The piece moves once, waits 0.17 s, then repeats every 0.05 s. The next piece starts moving right at once (R7). | Not run |
| 14 | Press Left and Right together. | The piece does not move. | Not run |
| 15 | **Staging.** F8. Let a piece land. Without a key it locks after 0.5 s. With Left and Right alternated it stays for at most 15 moves, then locks. | As described. | Not run |
| 16 | **Staging.** F8. Press Space on a piece that rests on the floor before it locks. | It locks at once, with no thump and no trail. | Not run |
| 17 | **Staging.** F1, Space. Repeat with F2 to F5. | 1 to 5 rows clear; the score gains 100, 400, 900, 1600, 2500; the blocks above come down by that many rows; none is lost. | Pass for F1 and F5 |
| 18 | **Staging.** F6, F1, Space. | LEVEL rises by one, and the number is highlighted. | Pass |
| 19 | **Staging.** F7, Space. | "Game over" with the score. P does nothing. R starts a new game. Esc goes to the title. | Pass |
| 20 | **Staging.** F8, then Up four times in the middle of the well. | The piece is back as it started, in the same column and row. | Not run |
| 21 | **Staging.** F8. Let a piece rest on the floor and press Up. | Decide the intended result. Today about one piece in three refuses (D3). | Open |
| 22 | Clear one row, pause, Esc, Esc. Read the file. Launch. | The file holds the score; the title shows it. | Pass |
| 23 | Clear one row, then close the window. Read the file. | The file holds the score. | **Fail (D2)** |
| 24 | Write `not a number` to the file. Launch. Quit. | BEST 0; the file is unchanged; the game says nothing. Decide whether it should. | Pass, see D10 |
| 25 | Launch with `HOME` and `XDG_DATA_HOME` unset. | The game runs. | Pass |
| 26 | Stop the process for 3 s (`kill -STOP`, `kill -CONT`) while a piece is in the air. | The piece has moved one row at most. | Pass |
| 27 | Stop the process for 1 s while a piece rests on the floor with restarts left. | Decide the intended result. Today it locks at once (D6). | Not run |
| 28 | Play at 30, 60 and 144 frames per second and time a soft drop from the top of an empty well. | The same duration at each rate. | Expected to fail (D5); not run |
| 29 | Run `mise run check` and `mise run sound-check`. | All pass. | Pass |

## Challenges for the other disciplines

Each row is a question QA will ask of a Stage B proposal, and the tests QA will
want before it merges.

| Change | How it can do harm | What must be tested again |
| --- | --- | --- |
| Visual polish: colours, block shading, backgrounds | The three piece colours also code the cell count and "rise in lightness so they also read without hue" (`src/main.rs:25`). The landing outline is the piece colour at half strength, and the column stripes are a 2.5% tint: both vanish against a busier well. The title and the game must agree (D8). | Screens of an empty well, a full well, a pause and the end, in greyscale. Outline visible on every stripe and over every colour. Checklist 1, 7, 19. |
| Effects: shake, flashes, particles, slow motion | Effects already draw the stack where it is not for 0.4 s (R10). A longer or larger effect hides the next piece, which is live from the first frame. Shake moves the well but not the panel; the outline must stay on the true landing row. Flashes are a photosensitivity risk (R9). Effects must stay frozen in a pause and must never feed back into a rule: `Event` is write-only for the game. | `fx` tests for irregular and long frames kept and extended to every new effect. An upper bound, stated in the proposal, on how long drawn and real positions may differ. A setting or build flag that turns effects off, so that screenshots can be compared. Checklist 17, 18, 19 at 30 and 144 fps. |
| Scoring: combos, drop points, level multipliers | `Locked { points }` feeds the "+N" text and the count-up; BEST uses the real score (D9). Points for soft or hard drops make the score depend on the frame rate unless D5 is fixed first. A multiplier makes overflow reachable sooner; state the largest score. A new rule changes what the stored best means: old files stay valid `u32` numbers but are no longer comparable. | A table test: every clear size at every level. A property test that the sum of `points` in events equals `score`. The save and load path with the new largest value. Checklist 17, 22, 23. |
| Generator: bags, weights, fewer or more shapes, hold | Today's distribution is an accident of the algorithm and is the difficulty (R1). Bounds depend on column 6 and a width of at most 5; the staging stage F7 depends on "every piece appears with a cell in column 6, in rows 0 to 4" (`src/stage.rs`). The previews assume at most 5 cells either way. A bag needs state: it must live in `Game` and be reset by R. | Seeded tests: the same seed gives the same sequence; R gives a new sequence; every shape fits where it appears; shape shares within stated bounds over 100 000 pieces. Stage tests for F7. Checklist 2, 8, 19. |
| Rotation: pivots, kicks, a second direction | D3, D4 and R6 are all here, and so are four tests that pin exact cells. A kick upward lets a piece climb and needs the restart limit to hold. A second direction needs a key, a row in the key list, a sound and an effect. The two-cell kick must still never cross a block. | A table test over every shape and both walls, the floor and the top row: the result of each turn, or its refusal. Four turns restore the piece wherever no kick was needed. Restart count through `update` (gap 5). Checklist 15, 20, 21. |
| Timing: lock delay, repeat, speed curve | All three are constants read in several places and documented with their values in the reference pages. Fixing D5 makes the game faster at every frame rate, most at 30 fps: that is a difficulty change and must be announced as one. | Fall and soft-drop rates at 30, 60, 144 fps from a pure function. `repeats` unchanged. Checklist 13, 15, 26, 27, 28. |
| Sound and music | Out of what QA could run here: no sound device. `mise run sound-check` passes today. Sound must keep running through a pause and must not be needed for the game to run (D13). | `mise run sound-check` after every change to a sound or a level. One run on a machine with a sound card, muted and not. Checklist 4. |
| Screens and menus: options, confirmations, a quit key | D1 came from one key meaning two things in one frame. Every new screen adds key meanings. Each way out of a game must save the best (D2). | A table of key by screen state, as a test once `main` allows it (gap 1). Checklist 3 to 10, 22, 23. |

## What Stage B needs for determinism and testability

These are requirements on the code, in order. Without the first two, most of
the table above can only be checked by hand.

1. **A random generator owned by `Game`, with a seed.** `Game::new(seed)`;
   `random_piece` takes the generator. The title screen, the song choice and the
   effects use their own. A given seed and a given list of inputs give the same
   game on every machine.
2. **`Game::update(input, dt)` with no reads of the keyboard or the clock.**
   `input` is a small value: which of Left, Right, Up, Space were pressed this
   frame and which of Left, Right, Down are held. `main` builds it from
   macroquad. Tests then drive whole games.
3. **One place where `dt` enters, with an upper bound.** `main` reads the frame
   time once, clamps it (0.1 s is usual) and hands the same value to the game,
   the effects, the sound desk and the idle count. Fixes D6.
4. **Falling that does not depend on the frame rate.** Keep the remainder of
   `fall` and step while a step is owed, or run the rules at a fixed step.
   Fixes D5. Decide first whether the faster result is wanted.
5. **The loop of `main` as a function of state and input.** A value with the
   screen, the game and the best, and one `step(input, dt)` that returns what to
   save and what to play. D1 and D2 become unit tests.
6. **The best score saved from one place, at the moment it is beaten or on
   every way out,** written to a temporary file and renamed.
7. **A replay check in the test suite:** seed plus inputs in, final well, score
   and event list out, compared with a stored result. This is the regression
   test for every row of the challenge table.
8. **A way to run without effects** (a flag or a feature), so that screens can
   be compared exactly, and the staging keys kept working: they are what made
   this investigation possible.
9. **CI that runs `mise run check`** with both feature sets (`cargo test` and
   `cargo test --all-features`), and a pinned Rust version in `mise.toml`.

## Not verified

- Anything heard: there is no sound device on the test machine.
- Windows and macOS: the best-score path and the window behaviour.
- Real displays: scaled (high-DPI) screens, frame rates other than the one Xvfb gave, a window manager, loss of focus (R8).
- D6 on the ground, D11, checklist items marked "Not run".
- Whether D3 and D4 are intended. The code and [Rotation and kicks](../reference/rotation-and-kicks.md) describe them; nothing says they were chosen.
