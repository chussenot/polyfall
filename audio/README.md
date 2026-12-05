# Polyfall music and sound

Scores for [sonomorph](https://github.com/chussenot/sonomorph)'s advanced engine:
four of music, and seventeen sound effects in `sfx/`. The game plays them from
`assets/`: see "In the game" below.

| Score | What | Length |
| --- | --- | --- |
| `theme.score` | The gameplay loop. Seamless (`loop on`). | 29 bars, 1:40 |
| `title.score` | The title screen, until the player starts. Seamless (`loop on`). | 10 bars, 0:46 |
| `level_up.score` | The level rises. Plays over the theme. | 2.7 s and a 1.6 s tail |
| `game_over.score` | The ending. | 9.6 s and a 4 s tail |
| `sfx/*.score` | One sound effect each. See "The sound effects" below. | 0.05 to 2.1 s |

## The idea

A piece of the game has 3, 4 or 5 cells, and the well is 12 columns wide.
3 + 4 + 5 = 12. So every bar of the music has 12 pulses, split 3 + 4 + 5, and
each size has its own voice, in the order of the game's colours:

| Cell | Pulses | Voice |
| --- | --- | --- |
| 3 (blue) | 1 to 3 | celli, plucked |
| 4 (orange) | 4 to 7 | violas, short bow strokes |
| 5 (pale sand) | 8 to 12 | a glass-like synth |

Three ticks mark the first pulse of each cell. That uneven count is the thing
to remember the piece by. The melody is one motif with the same 3 + 4 + 5
shape, in D Dorian. `game_over` plays the motif once more, slower and lower,
and ends on an open fifth.

`level_up` runs the three cells upward once, six times faster than the theme,
into an open chord. It plays over the theme at whatever bar the player is in,
so it uses only D, E and A (no third: it cannot be major against a minor bar)
and has no pulse of its own (twelve notes in half a second are a gesture, not
a rhythm that could fall out of step). It starts a quarter of a second late,
after the row clear that caused it.

The theme's tempo is 207.96 pulses a minute, not 208. At that tempo its 29 bars
last exactly 1081 blocks of 4096 samples, which is what the game's mixer needs
to loop it without a glitch. `compose.py` computes the number.

`ARR-SPEC.yaml` is the full arrangement: intent, form, harmony, who plays when,
and the checks it was held to. It follows the spec layout of
[music-composition-skills](https://github.com/jtydhr88/music-composition-skills).

## The title theme

`title` plays from launch until the player starts, then crossfades into the
theme. It is the same piece at rest: the same chords (`CHORDS`), the same three
cells and the same motif, at about 156 pulses a minute instead of 208. The low
cell still counts 3 every bar; the middle cell and the glass take turns, one bar
each; a horn says only the head of the motif and leaves the middle of the bar
open; bowed strings, a double bass and a low D drone hold the chord. No synth
bass, no kick, one tick a bar. Ten bars, Dm9 to Am7, whose pad rings into the
top of the loop. Its tempo, 155.97, makes the ten bars last exactly 497 blocks,
derived like the theme's (`TITLE_TEMPO` in `compose.py`).

## The French-touch alternative

`theme_french.score` (from `french.py`, run `python3 audio/french.py`) is an
alternative gameplay loop in a filtered disco-house style, one of the three
songs a game is played to. It keeps the theme's chords, the 3 + 4 + 5 bar, the three ticks and
the motif; around them, a kick plays four to the bar (pulses 1, 4, 7, 10,
crossing the cells), off-beat chord stabs and a pad pump against a compressor
keyed by the kick, a muted pluck plays the middle cell, the bass plays the low
cell in disco octaves, and a talkbox-like lead (saws through band-pass formants)
sings the motif. A filter opens over the intro, closes into the break and opens
wider for the last section. 48 bars at 365.87 pulses a minute (a 122 BPM kick)
last 94.5 s, exactly 1017 blocks. `MASTER_TRIM` in `french.py` holds its median
K-weighted loudness within 1 dB of the theme's; a master limiter keeps the file
peak under -3 dBFS. Render it like the others, into `assets/theme_french.ogg`.

## The 8-bit punk alternative

`theme_punk.score` (from `punk.py`, run `python3 audio/punk.py`) is an
alternative gameplay loop played by a chip band driven hard, one of the three
songs a game is played to. It keeps the theme's chords, the 3 + 4 + 5 bar and the motif: the
low cell becomes square-wave power chords (root, fifth, octave) chugging every
pulse with accents on the cell heads, a triangle bass plays every pulse, the
middle and high cells are thin-pulse arpeggios, and a 25% pulse lead plays the
motif (doubled a fifth up in A2, an octave up in C). Noise drums put the kick
on each cell head and the snare on its third pulse; a crash marks every section.
40 bars at 335.95 pulses a minute (168 BPM) last 85.7 s, exactly 923 blocks.
`MASTER_TRIM` holds its median K-weighted loudness within 1 dB of the theme's.
`SEED` is one whose Ogg encode decodes to whole blocks (some encodes pad 448
frames at the end); check the frame count after any change.

## The sound effects

`sfx.py` writes one score per effect into `sfx/`. There are two materials, so
the ear can tell what kind of thing happened:

| Material | Effects | Made of |
| --- | --- | --- |
| Contact: what the piece physically does | `move_left`, `move_right`, `rotate`, `blocked`, `soft_drop`, `lock`, `hard_drop` | Short filtered noise and low sines. Dry, no pitch to speak of. |
| Glass: what the rules do | `clear_1` to `clear_5`, `pause`, `resume`, `new_game` | A struck-bar tone: three sines at 1, 2.76 and 5.40 times the pitch. |
| The studio's sting | `logo` | The Bash Games splash's 4.7 s: a thump, a chirp of glass, six plucked stamps and a held open stack, timed to the animation (`src/splash.rs`). |

Every tuned note is a D, an E or an A, the notes that sit over every chord of
the theme. A row clear plays one glass note per row, so the count can be heard.

Each effect starts on its first sample and peaks at -3 dBFS. The `TRIM` table
at the top of `sfx.py` holds the gain that brings each one there. How loud an
effect plays in the game is not in its file: it is the `level()` table in
`src/sound.rs`. `docs/reference/sound.md` is the cue sheet: which event plays
which effect, and at what level.

`soft_drop` is a loop. It lasts exactly 4 mixer blocks, for the reason the
theme lasts 1081.

## Changing the music or an effect

The `.score` files are generated. Edit `compose.py` (music) or `sfx.py`
(effects), then:

```bash
python3 audio/compose.py
python3 audio/sfx.py
mise run audio
```

The scripts need only Python 3 and always write the same files (fixed seeds).
Commit the script, the scores and the rendered files together.

After changing what an effect is made of, bring it back to -3 dBFS:
`python3 tools/sound/bench.py trim --write` measures every effect and writes
the `TRIM` table; run `sfx.py` and `mise run audio` again after it. Then
`mise run sound-check`. `python3 tools/sound/bench.py layers lock` shows the
level of each layer inside an effect. `tools/sound/README.md` has the rest.

## Hearing it

```bash
cargo install --git https://github.com/chussenot/sonomorph --tag 0.4.0 \
  --features render,render-advanced --bin sonomorph-render sonomorph
sonomorph-render audio/theme.score theme.wav
```

This needs a C compiler. The theme renders in about 8 seconds. The files
in `assets/` were rendered with Sonomorph 0.4.0 (tag `0.4.0`): install
that tag, so that re-rendering after a change to one score changes that
file and no other. A newer engine goes in with its own commit, re-rendering
everything, once its renders have been checked (`mise run sound-check`).
`sonomorph-render --measure <score>` prints a score's peak, loudness and
seam, the numbers `tools/sound/bench.py` computes from the files.

## In the game

`mise run audio` renders every score at 44100 Hz. The four music scores are
encoded to `assets/*.ogg` with ffmpeg. The effects go to `assets/sfx/*.wav` as
rendered: the game's Ogg decoder pads the end of a short file, and the
soft-drop loop must keep its exact length. All the files are committed and
compiled into the binary, so building the game needs neither sonomorph nor
ffmpeg. Run the task again after changing a score.

The theme loops while a game is in play and fades out during a pause. It is
lowered for a moment under a row clear of two rows or more and under the
level-up cue. The game-over cue replaces it until R starts a new game.
`src/sound.rs` holds these rules.

## Licence of the sounds

The orchestral samples in sonomorph's library are from VSCO 2 Community
Edition, CC0. The effects use no samples: they are synthesised. The notes and
the sounds are original to Polyfall.
