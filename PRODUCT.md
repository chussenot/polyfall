# Product

<!-- impeccable:product-schema 1 -->

## Platform

desktop

Native desktop window (Rust + macroquad), keyboard only. Not a web, iOS or Android
product; browser and touch builds are out of scope.

## Users

Players at a desk, starting with the author: played in short breaks between tasks,
at the same keyboard used for work. Since 2026-11-28 the game is meant to be
downloaded and played by others too, under the MIT licence. It still has no menus
and no onboarding: a stranger learns it from the key list beside the well.

## Product Purpose

Polyfall is a small falling-block puzzle game. Pieces fall into a well, full rows
clear, and the game speeds up as rows are cleared. Success is a session that starts
instantly, is fun for a few minutes, and can be dropped without loss.

## Positioning

Every piece is a randomly grown connected shape of 3 to 5 cells, so there is no fixed
piece set to memorise. The game is about reading an unfamiliar shape quickly and
adapting to it. Random pieces are the identity of the game, not a side feature.

## Operating Context

- Launched from a terminal with `mise run run` (or `cargo run --release`). It opens on a title
  screen with its own looping theme; Enter or Space starts a game, Esc quits.
- Sessions are short and interruptible; the player may leave at any moment.
- Keyboard only: arrows to move, rotate and soft-drop, Space to hard-drop, P to pause,
  M to mute, F for less motion, R for a new game and Esc for the title (only when paused or over).

## Capabilities and Constraints

- Well of 12 by 22 cells; pieces of 3 to 5 cells, coloured by cell count; the two
  upcoming pieces are shown; a landing outline shows where the piece will rest.
- Score is rows cleared at once, squared, times 100; level rises every 10 rows, and ten
  marks under the level show the rows toward the next one.
- Pause on P, automatic pause after 8 seconds without a key press, key repeat for
  held Left/Right.
- A title theme, three songs for play (the theme for the first game of a session, then
  another of the three at random each game), a level-up cue and a game-over cue, and a sound
  for every action of the player: move, rotate, a blocked move, soft drop, touchdown, lock,
  hard drop, row clears of 1 to 5 rows, pause, resume and new game. All composed in `audio/`.
  M mutes everything.
- One best score, kept in a file between runs and shown beside the score. No names,
  no table, no online scores.
- A piece resting on the stack locks after half a second; moving or turning it
  restarts that time, at most 15 times.
- A handful of source files: the game in `src/main.rs`, its visual effects in `src/fx.rs`,
  its sound in `src/sound.rs`, and small modules for the title screen, the type, the drawing
  of a cell and the best score. macroquad 0.4 with its audio feature, which needs the ALSA
  headers to build on Linux. `src/stage.rs` is compiled only for the sound bench in
  `tools/sound` and is not in the game as shipped.
- It is an original game in the falling-block genre. It must not copy the name,
  piece set, look or music of any existing game.

## Brand Commitments

- Name: Polyfall, set in one colour under a mark of three tiles, one of each size.
- Look: cut tiles on a dark bench. Cobalt, ember and bone mark pieces of 3, 4 and 5 cells,
  and a mark in each tile (none, a dot, a frame) tells the size without colour. Mint is for
  events only, never a piece.
- Type: Barlow, in two weights, under the SIL Open Font Licence.

## Evidence on Hand

- The running game and its unit tests in `src/`; reverse documentation in `docs/`.
- Screenshots of the title screen, play, a four-row clear and a level-up in
  `docs/assets/screens/`, and one at `docs/assets/screenshot.png`.
- Six music scores in `audio/` (the title theme, three songs, the level-up and game-over cues),
  rendered to `assets/*.ogg` and played by the game.
- Sixteen sound-effect scores in `audio/sfx/`, rendered to `assets/sfx/*.wav` and played by the game.
  Their levels were set from measurements; nobody has tuned them by ear yet.
- The studio's study of the game, its decisions and what is still open, in `docs/game-studio/`.
- No player feedback exists; none should be invented.

## Product Principles

1. Random shapes come first: any change should make unfamiliar pieces easier to read
   and more interesting to place, never more predictable.
2. Instant in, instant out: one key from launch to play. The title screen is the only
   screen before a game; it has no options and no setup, and Enter or Space leaves it.
3. Built for a player at a desk: keyboard only, no onboarding, no accounts.
4. Stay small: a feature must earn its place in a game of a handful of files.
