---
title: Audio validation
description: Phase 2, Stage D. The state of Polyfall's music and sound effects, what the bench and the author's listening establish, and what is still open.
source:
  - src/sound.rs
  - tools/sound/bench.py
  - assets
---

# Audio validation

**Audio Director's verdict:** no demonstrated problem. The one in-game
issue is not a sound: nothing shows that sound is muted. No redesign is
proposed.

## Evidence

| Check | Result | Evidence |
| --- | --- | --- |
| Files decode at 44.1 kHz, effects normalised, loops whole blocks | All good | ran (`bench.py check`, 30 November) |
| Headroom: every single-block group and every pair of locks over all three songs | No placement over full scale; worst -1.0 dBFS | ran (`bench.py check`) |
| Seven recorded sessions (clears, loop seam, mute, game over, pause, soft drop, tour) | All good at package 9 | ran (`record.sh --all`) |
| Ending fade does not click | Fade is two mixer steps (93 ms each). The take of the ending leaves -63.6 dBFS unexplained in its worst block against a limit of -60 | ran; author ("audio is fine") |
| Pause and resume | Song fades out in 0.2 s and back in 0.3 s; sounds of the game are cut | test; ran |
| Mix balance | Effects sit from -15 dB (soft drop) to +10 dB (five-row clear) against an ordinary moment of the song | ran (`bench.py sheet`) |
| Heard by a person | The author, on their laptop, found it fine | author |

## Creative coherence

| Track | Length (loop) | Character |
| --- | --- | --- |
| Title theme | 46 s | The motif, opening |
| Theme | 100 s | The game's own song; first game of every session |
| French touch | 94 s | Same chords and cells, filtered house |
| 8-bit punk | 86 s | Same chords and cells, distorted square waves |

The three game songs share chords, cells and tempo range, so they read as one
game in three moods. Effects use two materials and three tuned notes (Stage
A). Nothing new is proposed.

## Outstanding

| # | Issue | Evidence | Proposal | Priority |
| --- | --- | --- | --- | --- |
| A-1 | No visible mute state during a game (D7) | source | The key row reads "sound on" while muted, as on the title (R-3) | P1 |
| A-2 | A game of 12 minutes hears a 90-second song about eight times | sim (game length), source (loop lengths) | Ask in the playtest (O-10). If players tire of it, the bead `pf-lrd` (a variant from level 5) is the candidate, not a new track | P2, evidence first |
| A-3 | With no sound device, the mixer's thread prints one line per sound to standard error (D13) | QA run of 28 November | Document it in the limits page; it is in `quad-snd` | P2 |
| A-4 | The fade's margin (-63.6 against -60) is small | ran | None while the author hears no click; re-check if the mixer changes | Accept |
| A-5 | Listening on other devices (headphones, small speakers) | none | Part of the playtest (O-10) | P2 |

## Not to change without a new product decision

The two sound materials, the three notes, the balance table, `MASTER`, the
songs and their rotation (theme first, then random), and the ending.
