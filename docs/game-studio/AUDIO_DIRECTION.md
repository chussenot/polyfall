---
title: Audio direction
description: An audit of every sound Polyfall plays against the events that cause it, measurements of the four pieces of music and of each effect over each song, and the direction and prioritised recommendations that follow. Stage A, investigation and design only.
source:
  - src/sound.rs
  - level
  - MASTER
  - Desk
  - Speakers
  - src/main.rs
  - next_song
  - Game::gravity
  - audio/compose.py
  - audio/french.py
  - audio/punk.py
  - audio/sfx.py
  - tools/sound/bench.py
  - tools/sound/model.py
---

# Audio direction

Stage A: what exists, what was measured, what to do. Nothing in `src/`,
`assets/`, `audio/` or `tools/` was changed to write this page.

**Nobody in the studio can listen.** Every figure here comes from the sound
bench (`tools/sound/bench.py`), from short Python sessions on the decoded
files, and from reading the scores. No recording of the running game was made
for this page. Where a judgement needs ears, the page says "needs ears" and
does not pretend otherwise. The existing reference is
[Sound](../reference/sound.md); this page does not repeat its rules, it judges
them.

## Verdict in short

- The effects are **already good**: two materials, tuned to the music, short,
  on a coherent loudness ladder, behind a tested desk. Do not redesign them.
- The effect levels were tuned over the theme only. Over the two newer songs
  every effect is **easier** to pick out on small speakers, not harder: those
  songs carry their energy below 250 Hz. No per-song offsets are needed.
- The low end is the reverse: the weight of a landing has 10 to 15 dB less
  margin over the French and punk beds. Needs ears on headphones.
- `bench.py check` proves the headroom over the theme only. Over the French
  song the worst pile reaches -1.0 dBFS. Nothing clips; nothing guards it.
- Three songs chosen at random do not make one musical identity.
  Recommendation: the theme is the identity; the other two become a choice,
  never the first impression.

## 1. Audit: events and cues

"Against bed" is the cue's loudest 100 ms minus an ordinary moment of the
theme, both K-weighted (`bench.py sheet`). The three songs' medians lie within
1 dB of one another, so the column holds for all three. All sources verified
in `Desk::on`, `Desk::frame` and `level()`.

| Gameplay event | Cue | Material | Balance | Against bed, dB | Verdict |
| --- | --- | --- | --- | --- | --- |
| Piece steps a column (`Moved`, `dx != 0`) | `MoveLeft`, `MoveRight` | Contact: 20 ms noise tick at 2.0 or 2.6 kHz, panned, trace of D6 or E6 | 0.32; repeats x0.7; never closer than 90 ms | -9.9, -9.7 | Good. Covered in the theme's loudest bars (see section 3). |
| Piece turns (`Rotated`) | `Rotate` | Contact: click, triangle rising D6 to A6, 50 ms | 0.40 | -4.1 | Good. The only contact cue with a clear pitch; it is a D and an A. |
| Key refused (`Blocked`) | `Blocked` | Contact: knock on D3 and D4, tap at 1.6 kHz, 30 ms | 0.40 | -8.5 | Good. Dull by design. |
| Row falls with Down held (`SoftDropped`) | `SoftDrop` (loop) | Contact: 8 ticks at 1.25 kHz, 372 ms loop | 0.16 | -15.1 | Good. Quietest sound in the game; may be masked, and that is acceptable. |
| Gravity moves the piece a row | none | | | | Correct. Silence is the right answer. |
| Piece comes to rest on the stack | **none** | | | | Gap. See below. |
| Piece joins the stack (`Locked`) | `Lock` | Contact: wooden "tok", sine on G3, triangle on G4, tap at 1.5 kHz, 60 ms | 0.53; x0.84, 0.92, 1.0 for 3, 4, 5 cells | -1.7 | Good. Its pitch is G, the one tuned note outside D, E, A (see below). |
| Lock after a hard drop (`HardDropped`) | `HardDrop` on top of `Lock` | Contact: thump falling to D2, air, crack at 2.8 kHz, 160 ms | 0.79 x `drop_power` (0.3 to 1.0) | +4.9 (+5.0 with the lock) | Good. The heaviest contact, and scaled like the drawn trail. |
| 1 to 5 rows clear | `Clear1` to `Clear5` | Glass: one note per row (D5 A5 D6 E6 A6), sweep, fragments, thud on D2 at 0.27 s; 4 and 5 add an open chord | 0.35, 0.38, 0.45, 0.70, 0.68 | +1.9, +3.7, +6.7, +8.5, +10.3 | Good. The count is audible by construction. The song ducks 0, 1.5, 3, 5, 6 dB. |
| Level rises (`LevelUp`) | `LevelUp` | Music: the three cells run upward into an open D, E, A chord, 3.8 s | 0.40; song ducks 4 dB for 1.8 s | +2.8 | Good. Written to start a quarter second late, after the clear. |
| No room for the next piece (`GameOver`) | `GameOver` | Music: the motif slower and lower, strings and horns, 11 s | 0.70 | +4.7 | Good as a cue. The song stops with a hard cut (section 2). |
| Pause, resume (P or idle) | `Pause`, `Resume` | Glass: A5 E5 down, E5 A5 up | 0.20 | -3.8, -3.4 | Good. |
| New game (R, or start from the title) | `NewGame` | Glass: D5 A5 D6 | 0.22 | -0.9 | Good. |
| Title screen opens | `Title` (loop), rising from silence over 2.5 s | Music | 0.60 | bed | Good. |
| Game starts | one of `Theme`, `ThemeFrench`, `ThemePunk` (loop) | Music | 0.60 each | bed | See section 2. |

**Events without a sound**

| Event | Assessment |
| --- | --- |
| The piece touches the stack under gravity or a soft drop. `Game::gravity` then waits `LOCK_DELAY` (0.5 s) before `lock()`. | The physical contact is silent, and the "tok" arrives half a second later, when nothing moves on screen. After a soft drop the loop stops (150 ms timeout), then 350 ms of nothing, then the knock. Only a hard drop sounds at the instant of contact. This is the one place where sound and the physical event disagree. Needs hands and ears; see R5. |
| Mute (M), Escape to the title, a new best score | No cue. Leave them: the first two are not game events, and the game-over cue already owns the third. |
| Piece spawn, lock-delay resets used up, a stack near the top | No cue. Leave them. A danger sound is the arcade habit this game avoids. |

**Sounds without a clear event.** None. Every cue has exactly one cause.

**Out of character with "restrained, precise".** Among the effects, nothing:
no cue outlasts its event, none is bright for its own sake, and the rewards
for four and five rows are an open chord and a room, not a fanfare. Three
notes:

- `ThemePunk` is by its own description "driven hard, fast, relentless":
  square-wave power chords at drive 0.85 and noise drums. On paper it is the
  one asset at odds with "restrained" and "no noisy arcade effects". Needs
  ears.
- The mixer starts sounds on 93 ms blocks, so a key is answered 0 to 93 ms
  late. For a game about precision this is the largest known compromise. It
  belongs to `quad-snd`, the desk is built around it, and it is out of scope.
- `Lock` is tuned to G3 and G4, not D, E or A. It sweeps an octave in 7 ms and
  lasts 60 ms, so it probably reads as wood, not as a note. Leave it unless
  ears hear a wrong note on the A major bars.

## 2. Music

Measured on the decoded files at game level (balance 0.60 x `MASTER` 0.71).
Loudness is K-weighted over 400 ms windows. "Low, mid, high" are the shares of
the piece's energy in 45 to 350 Hz, 350 Hz to 2.8 kHz, and 2.8 to 11 kHz, in dB
relative to the whole. "Side" is the side signal relative to the mid.

| | `Title` | `Theme` | `ThemeFrench` | `ThemePunk` |
| --- | --- | --- | --- | --- |
| Written by | `compose.py` | `compose.py` | `french.py` | `punk.py` |
| Pulses per minute | 155.97 | 207.96 | 365.87 (122 BPM kick) | 335.95 (168 BPM) |
| One bar of 12 pulses | 4.62 s | 3.46 s | 1.97 s | 2.14 s |
| Bars, length, mixer blocks | 10, 46.2 s, 497 | 29, 100.4 s, 1081 | 48, 94.5 s, 1017 | 40, 85.7 s, 923 |
| Loudness, median | -25.8 | -26.0 | -25.3 | -26.3 |
| Quiet moment, loud moment (p10, p90) | -27.8, -22.8 | -35.6, -22.5 | -29.4, -24.2 | -28.0, -25.2 |
| Peak, dBFS | -10.8 | -10.9 | -11.0 | -11.2 |
| Crest, dB | 16.4 | 17.6 | 15.7 | 16.7 |
| Low, mid, high | -4.0, -2.4, -19.5 | -5.3, -2.0, -11.3 | -0.8, -9.0, -14.7 | -0.8, -9.0, -14.5 |
| Side | -8.0 | -8.5 | -16.1 | -17.5 |
| Voices | Pizzicato celli, violas, synth glass, a horn, bowed pad, drone | The same orchestra with saw bass, sine kick, ticks | Kick, clap, hats, disco bass, saw stabs under a sidechain pump, talkbox lead | Driven square power chords, triangle bass, pulse leads, noise drums, crashes |
| Keeps from the theme | Chords, 3 + 4 + 5 bar, head of the motif, one tick a bar | (is the theme) | Chords, 3 + 4 + 5 bar, three ticks, motif | Chords, 3 + 4 + 5 bar, motif. No ticks. |

What the numbers say:

- **Loudness is matched.** The four medians lie within 1 dB. The claim in
  `level()` that "the effects sit the same over each" is true of loudness.
- **Dynamics are not.** The theme moves 13 dB between a quiet and a loud
  moment: it breathes, and it has a three-bar break. The French song moves
  5 dB and the punk song 3 dB. They are a wall where the theme is a line.
- **Spectrum is not.** At equal loudness the two newer songs hold 4.5 dB more
  below 350 Hz and 7 dB less between 350 Hz and 2.8 kHz than the theme. That is
  where the effects live, which is why section 3 reads as it does.
- **Width is not.** The theme and the title are wide (side at -8 dB); the
  other two are close to mono (-16 and -17.5 dB).

### One identity?

On paper the songs are variations: the same ten chords, the same 12-pulse bar
split 3 + 4 + 5, the same motif. That is real craft, and it keeps the effects'
D, E, A tuning valid over all three.

In practice a player meets, at random, a small orchestra at 208, a filtered
house track at 366 or a chip band at 336 pulses a minute. The 3 + 4 + 5 count,
which the arrangement spec calls "the thing to remember the piece by", is
carried in the theme by three exposed ticks over sparse voices. In the French
song a four-on-the-floor kick runs across it; in the punk song the ticks are
gone and every pulse is struck. A player hears timbre, tempo and density as
identity, not a chord chart. Everything around the songs (title, level-up,
game over, wood and glass) is voiced for the theme: a punk game ends on horns
and low strings. And the first game of a session can be any of the three, so
two players in three do not hear the game's own theme first.

| Option | What it gives | What it costs |
| --- | --- | --- |
| A. Keep the rotation as it is | Variety on repeat play, no work. | The identity is a lottery. The first impression is the theme one time in three. |
| B. Tie the song to something meaningful, for example the level | A reason for each style. | A song change in mid-game with unrelated tempos needs its own transition, and a fast game would cut songs short. Medium to large, and risky without ears. |
| C. The theme is the default; the others are the player's choice | One identity; the variations become a feature the player owns. | A selector on the title screen and one stored setting. Medium. |
| C-minimal. The first game of a session is always the theme; rotation after | The first impression is right. One line. | From the second game on, still a lottery. |

**Recommendation: C, reached through C-minimal.** Do C-minimal now (R2).
Then give the title screen a soundtrack choice of Theme, French, Punk and
Shuffle, default Theme, stored like the best score (R3). No song is deleted;
the existing music direction is preserved and given a centre.

### Transitions

| Transition | What happens (source) | Assessment |
| --- | --- | --- |
| Title to game | `Desk::restart`: the song starts at full level from bar 1; `Title` fades out over `TITLE_FADE` 1.2 s on a sine curve; `NewGame` plays. | Good. All three songs open quietly (first 5 s at -32, -29, -29), so the title is not buried at once. The two beds and `NewGame` together cannot pass -3.3 dBFS. The "equal power" comment in the code describes half a crossfade: the song does not fade in. With two unrelated tempos overlapping for a second, the French and punk cases need ears. |
| Pause | Every cue but the song is stopped; the song fades out in 0.2 s and runs on unheard; `Pause` plays. Resume fades in over 0.3 s. | Good. The song resumes elsewhere in its form, which is fine for a loop. |
| Game over | `Order::Stop(song)` on the event; `GameOver` starts in the same block. | **Abrupt.** The only hard cut of a full-level bed in the game. A stop inside a loud, bass-heavy bar can click, and it reads as a dropped signal, not an ending. Needs ears; the fix is cheap (R4). |
| New game with R | Every cue is stopped, the next song starts, `NewGame` plays. From a pause the song is already silent: clean. After a game over, the 11 s ending is cut wherever it is. | Acceptable. The player asked for it. |
| Escape to the title | Every cue is stopped; `Title` starts at full level from its first bar. | Acceptable. The title's first bar is sparse. Could share the fade of R4. |

## 3. Effects over each bed

`bench.py heard` estimates how far each effect stands above the level at
which the bed covers it, on small speakers (315 Hz to 6.3 kHz). It reads the
bed from `theme`; for this table the other songs were put in its place in a
Python session. First figure: over an ordinary moment of the bed. Second: over
its loud moments (90th percentile). Negative means partly covered.
Not shown: `MoveRight` reads within 0.5 dB of `MoveLeft`, `Resume` 0 to 3 dB
above `Pause`, `Clear2` and `Clear3` within 1 dB of `Clear1` or above it.

| Cue | Over `Theme` | Over `ThemeFrench` | Over `ThemePunk` |
| --- | --- | --- | --- |
| `SoftDrop` | -0.4, -12.1 | +8.4, -6.2 | +6.9, -5.5 |
| `MoveLeft` | +0.6, -6.7 | +8.7, -1.0 | +5.0, -0.8 |
| `Rotate` | +5.7, -1.6 | +13.7, +4.0 | +10.0, +4.2 |
| `Blocked` | +0.3, -7.0 | +8.3, -1.3 | +4.7, -1.1 |
| `Lock` | -0.6, -7.9 | +7.4, -2.2 | +3.8, -2.0 |
| `HardDrop` | +6.7, -0.5 | +14.8, +5.1 | +12.9, +5.3 |
| `Clear1` | +15.6, +4.9 | +28.6, +12.2 | +23.8, +8.9 |
| `Clear4` | +19.5, +8.9 | +30.3, +12.2 | +27.1, +10.6 |
| `Clear5` | +23.0, +10.5 | +31.5, +16.2 | +29.7, +14.7 |
| `Pause` | +9.4, -1.7 | +16.3, +4.8 | +20.0, +3.4 |
| `NewGame` | +12.7, +1.8 | +19.6, +8.1 | +23.3, +6.7 |

The same rule applied frame by frame gives the share of each song during
which a cue is plainly heard: a move tick 47 % of the theme, 78 % of the
French song, 79 % of the punk song; `Lock` 63 %, 85 %, 90 %; `Blocked` 49 %,
77 %, 81 %; `Rotate` 76 %, 94 %, 94 %; `HardDrop` and every glass cue 97 to
100 % everywhere.

**Finding 1. The newer songs do not mask the effects in the band small
speakers play. The theme is the hardest bed of the three**, because of its
loud last section (the final 25 s) and its busy 350 Hz to 2.8 kHz range. That
was already known and is listed under Limits in the reference page.

**Finding 2. The low end is the other way round.** The bench's estimate stops
at 315 Hz. Measured separately in 45 to 280 Hz, the cue's loudest frame against
the bed's ordinary level in that band:

| Cue (low part) | Over `Theme` | Over `ThemeFrench` | Over `ThemePunk` |
| --- | --- | --- | --- |
| `Lock` (body on G3) | +0.6 dB | -9.9 dB | -14.3 dB |
| `HardDrop` (thump to D2) | +15.3 dB | +4.8 dB | +0.4 dB |
| `Clear1` (thud on D2) | +12.8 dB | +2.3 dB | -2.1 dB |
| `Clear5` | +19.0 dB | +8.4 dB | +4.1 dB |

On anything with a bass, a landing has clearly less weight over the French and
punk beds: their kick and bass sit where the thump sits. The knock and crack
above 1 kHz still cut through, so the event is heard; what may be lost is the
mass. This is a level comparison, not a masking model. Needs ears on
headphones.

**Recommended fix: leave the levels alone.** Per-song effect offsets would
answer a problem the measurements do not show, and would triple the cases the
headroom check must cover. If ears confirm Finding 2, the smallest fix is in
the two scores (less bass under 150 Hz in `french.py` and `punk.py`, loudness
re-matched with `MASTER_TRIM`), not in the desk. A duck of the song on every
hard drop would pump on every piece and is out of character.

## 4. Mix

`MASTER` is 0.71 (-3 dB) on every level. The mixer has no limiter. Worst
sums, with each song as the bed (the last two columns were computed with
`model.highest` and `model.render` for this page; `bench.py check` itself
reports the first column only):

| Case | `Theme` | `ThemeFrench` | `ThemePunk` |
| --- | --- | --- | --- |
| The bed alone, peak | -10.9 dBFS | -11.0 | -11.2 |
| Everything that can start on one block, worst placement | -2.1 | **-1.0** | -2.2 |
| Two locks within a second, worst placement | -2.4 | -1.9 | -2.5 |
| Busy play, 12 times through the song | -4.2 | -3.7 | -5.0 |
| Bound if blocks vary in length (Windows) | -0.6 | -0.6 | -0.7 |

No placement passes full scale over any song. The worst pile is the same in
all three: lock, full hard drop, one row, a turn and a refused key. Over the
French song it meets the bed 23.1 s in and leaves 1.0 dB. That case is not
checked by any tool today (R1). The reference page gives -1.5 dBFS for the
theme case where the bench now prints -2.1; the page is out of step.

The balance, as loudest 100 ms against an ordinary moment of the bed, forms a
ladder: movement (`SoftDrop`, moves, `Blocked`, `Rotate`) at -15 to -4 dB;
interface (`Pause`, `Resume`, `NewGame`) at -4 to -1; the landing (`Lock`) at
-1.7; small rewards (`Clear1`, `Clear2`, `LevelUp`) at +2 to +4; the impact
(`HardDrop`) at +5; large rewards (`Clear3` to `Clear5`) at +7 to +10. What
the player does all the time sits under the music and what the rules grant
sits over it. Already good. Whether 10 dB between a move tick and the music is
the right 10 dB needs ears.

## 5. Direction

**The identity.** Polyfall sounds like small hard objects handled with care
in a quiet room, with a small orchestra counting three, four, five behind
them. What the piece does is wood and air: dry, short, unpitched or nearly,
never ringing. What the rules do is struck glass: tuned, clean, a little
room, one note per row. The music counts the game's own rule and leaves the
middle of the spectrum open for the hands. Nothing is louder, longer or
brighter than its event.

**Rules for any future cue**

| Aspect | Rule |
| --- | --- |
| Cause | One event, one cue. No cue without an event the player can see. No sound for gravity, spawn, score ticks or danger. |
| Material | Contact (filtered noise and low sines, no samples) for what the piece does. Glass (sines at 1, 2.76 and 5.40 times the pitch) for what the rules do. No third material without a third kind of event. |
| Tuning | Any audible pitch is a D, an E or an A. No thirds: a cue must fit a minor and a major bar. Low bodies fall to D. |
| Length | Contact: under 100 ms of sound (`HardDrop` 160 ms is the ceiling). Glass: under 0.5 s unless it is a reward the player rarely earns. A loop lasts a whole number of 4096-frame blocks. |
| Transient and tail | Starts on its first sample (within 5 ms). Contact has no tail and no reverb. Glass may send to a room; only four rows and more get a hall. |
| Level | The file peaks at -3 dBFS; loudness is one number in `level()`. Things the player does: at or under the bed. Things the rules grant: 2 to 10 dB over it. Nothing over `HardDrop` except a large clear. |
| Repetition | Anything that can repeat faster than 93 ms is rate-limited by the desk, and repeats are quieter than the press. |
| Music under it | A cue over 0.4 s that matters ducks the song 1.5 to 6 dB; shorter cues do not. |
| Proof | `bench.py check`, `sheet` and `heard` after any change, over every song, then a desk unit test for the rule. |

**What must not change.** Sound only listens: `Desk` takes events and returns
orders, and no rule reads it. The split between `Desk` (tested) and `Speakers`
(device). The two materials and the D, E, A tuning. One note per row in the
clears. Silent gravity. `MASTER` and the exhaustive headroom search, since no
limiter exists. Loops in whole mixer blocks and effects as WAV. And the theme:
its 3 + 4 + 5 bar, its three ticks, its motif, its break. It is the most
distinctive thing the game owns.

## 6. Recommendations

Cost: S is under an hour in one or two files, M a few hours across several.
Nothing here was implemented. In priority order: R1, R2, R4, R3, R7; R5 and R6
only after someone listens.

### R1. Check the mix over every song (S)

- **Problem and why.** `check`, `sheet` and `heard` read the bed from `theme`
  alone. Over the French song the worst pile leaves 1.0 dB, not 2.1: a level
  raised later could clip over one song while the check says `all good`.
- **Solution.** Run the room search and the audibility table over every song
  in `Cue::SONGS`; fail if any bed fails. Files: `tools/sound/bench.py`,
  `model.py`, `game.py`, `README.md`.
- **Impact and downside.** Sections 3 and 4 become one command. `check` takes
  about three times as long (seconds).
- **Validate.** `python3 tools/sound/bench.py check` prints three sets of
  results, each with 0 placements over full scale.

### R2. The first game of a session plays the theme (S)

- **Problem and why.** The first song is any of three; identity is set in the
  first minute (section 2).
- **Solution.** Start `song` so that `next_song` returns `Cue::Theme` first;
  the rotation after it is unchanged. Files: `src/main.rs`, and the reference
  page.
- **Impact and downside.** Every player meets the game's own theme first. One
  who plays a single game per session never meets the variations until R3.
- **Validate.** Unit test beside the existing one: the first call returns
  `Cue::Theme`; later calls never repeat and reach all three.

### R3. The soundtrack is the player's choice (M)

- **Problem and why.** From the second game on, style is still a lottery.
- **Solution.** A selector on the title screen: Theme (default), French,
  Punk, Shuffle, stored beside the best score. Files: `src/title.rs`,
  `src/main.rs`, `src/best.rs` or a sibling; `src/sound.rs` is untouched.
- **Impact and downside.** One identity, and the variations become a feature.
  It adds a control to a screen that has one key today, so the interface and
  design owners must agree; if they do not, R2 alone stands.
- **Validate.** Unit tests on the selection; the desk test
  `a_new_game_plays_its_own_song_and_the_desk_steers_that_song` already
  covers the desk.

### R4. End the song with a short fade, not a cut (S)

- **Problem and why.** At game over the bed stops on one sample, at the most
  exposed moment of a game; over a bass-heavy bar it may click. Escape does
  the same.
- **Solution.** On `GameOver`, fade the song over 0.15 to 0.25 s with the
  `Volume` orders the pause already uses, then `Stop`. The ending cue still
  starts at once. Files: `src/sound.rs` (`Desk::on`, `Desk::frame`, one
  constant, one test), and the reference page.
- **Impact and downside.** The ending reads as an ending. For a quarter second
  the two overlap; their peaks sum to -5 dBFS at worst.
- **Validate.** Desk test: after `GameOver` the song's volumes fall without
  rising to a `Stop` within the fade time, and nothing follows. Then the
  `over` recording session when the machines are free. Needs ears.

### R5. Decide what the touchdown sounds like (M, needs ears and hands)

- **Problem and why.** A piece that lands by gravity or soft drop is silent on
  contact and `Lock` sounds 0.5 s later. "Tactile" means contact is heard
  when it happens.
- **Solution, if wanted.** A `Landed` event and a very quiet contact cue
  (30 ms, about 6 dB under `Lock`, once per piece); `Lock` stays as the "set"
  sound. Files: `src/main.rs`, `src/sound.rs`, `audio/sfx.py`, assets, docs.
- **Downside.** One more sound on every piece, and it may retrigger when a
  piece slides off a ledge. Leaving it as it is remains a sound choice.
- **Validate.** Desk test for one touch per piece; `bench.py check`, `heard`.

### R6. Low-end room for landings in the two newer songs (M, needs ears)

- **Problem and why.** Finding 2: below 280 Hz the thump stands 0 to 5 dB
  over those beds, against 15 dB over the theme.
- **Solution, only if ears confirm.** A few dB less bass and kick in
  `audio/french.py` and `audio/punk.py`, `MASTER_TRIM` matched again, rendered
  again (needs sonomorph and ffmpeg).
- **Downside.** It changes two songs for an unconfirmed gain, and the punk
  seed must again decode to whole blocks.
- **Validate.** The low-band comparison of section 3; `bench.py check`.

### R7. Bring the written record up to date (S)

- **Problem.** `audio/README.md` and `audio/ARR-SPEC.yaml` say the French and
  punk songs are "not wired into the game", and the README counts four music
  scores where there are six. The reference page gives -1.5 dBFS for the
  worst pile (the bench prints -2.1) and its file table omits three scores.
- **Solution and validation.** Correct the three files; `mise run check`. No
  downside.

### Do not change

- Any effect's timbre or level. The measurements give no reason, and the
  levels were set without ears once already; a second blind pass adds nothing.
- Per-song effect levels and per-song ducks: not needed (section 3).
- The clear ducks, the level-up duck, the pause fades, `TITLE_FADE`, the move
  rate limit, the repeat level and `MASTER`.
- The theme, the title theme, the level-up and game-over cues.

### What needs ears

Whether the French and punk songs feel like Polyfall at all. The title
crossfade into the two faster songs. Whether the game-over cut clicks. The
weight of `Lock` and `HardDrop` over the two bass-heavy beds, on headphones.
Whether moves 10 dB under the music are felt or lost in the theme's last
section. The silent touchdown and the half-second wait for `Lock`. The G of
`Lock` against the A major bars. `python3 tools/sound/bench.py listen` writes
the files to start from.
