---
title: Gameplay validation
description: Phase 2, Stages B, F and G. Whether Polyfall's central proposition holds, measured with a simulated player driving the real rules; the human playtest protocol that must confirm it; and the measurement framework that guards it.
source:
  - src/main.rs
  - docs/game-studio/phase-2/assets/measure.rs
  - docs/game-studio/phase-2/assets/measure-100-games.txt
---

# Gameplay validation

The proposition: *most falling-block games give you familiar shapes; Polyfall
takes that memory away, and every piece asks you to understand a new shape and
find a place for it.*

**Verdict of the Game Designer.** The rules support the proposition: the
shapes vary, no sequence is unfair to a careful player, turns are almost never
refused, and the landing outline is exact. Whether *people* find it engaging
rather than tiring is not known. No one but the author has played this
version. That is the largest gap in the evidence and the reason the playtest
below is the first action of this phase.

## How this was measured

A greedy player was written for this audit
([`assets/measure.rs`](assets/measure.rs)). It is not a model in Python of the
rules: it drives the game's own `Game::update` with `Input` values, on a
scratch copy of the source where `Game` can be cloned. So every kick, refusal,
lock delay and clear is the shipped rule. For each piece it tries every
number of turns and every sideways distance, drops, and keeps the placement
with the best of four common board features (heights, holes, bumpiness, rows
cleared). Games start from seeds 20261130 to 20261229. Raw output:
[`assets/measure-100-games.txt`](assets/measure-100-games.txt).

Three players were run, 100 games each:

| Player | Time model |
| --- | --- |
| Unhurried | Acts between frames; no time pressure. Capped at 3,000 pieces. Shows what the *shapes* allow. |
| Human-paced | 0.6 s to read a piece, then one key every 0.15 s, at 60 frames a second. |
| Quick | 0.35 s to read, one key every 0.1 s. |

What it is not: it makes no mistakes, never misreads a shape, does not use
the previews, does not slide under overhangs and does not aim for multi-row
clears. Read every number below as a property of the rules under a
consistent player, not as a prediction of human scores.

## Shape readability and the generator

| Measure | Value | Evidence |
| --- | --- | --- |
| Free shapes that occur | 19 of 19 | sim |
| Commonest shape | corner of three, 18.7% | sim |
| Rarest | bar of five 0.67%, plus-sign 0.98% | sim |
| Pieces by size | 3 cells 29.7%, 4 cells 34.9%, 5 cells 35.4% | sim |
| Same shape as the piece before | 2.5% | sim, test |
| Placements available per piece | 35.2 on average | sim |
| Games the unhurried player lost before 3,000 pieces | 0 of 100 | sim |

- **Diversity is real.** Nineteen shapes, two of them common, the rest
  spread from 12.5% down to under 1%. The deliberate unevenness stays: Stage A
  measured that a uniform mix makes the game much harder (G4), and nothing
  here argues otherwise.
- **The generator is not unfair.** An unhurried, mistake-free player survived
  every one of 100 games to the cap. No dealt sequence forces a loss; losses
  come from time and mistakes.
- **One side effect found.** The redraw rule (G4) redraws the 3-cell shapes
  most, because there are only two of them; 3-cell pieces fall from a third to
  29.7%. Harmless, but undocumented until now.
- **Colour by size.** The colour and the mark say the size, not the shape. Of
  the 19 shapes, size alone tells a 3-cell piece apart (two shapes); for 4 and
  5 cells the player still reads the shape. This is consistent with the
  design (V3, V4). Whether players expect colour to mean shape is a playtest
  question (observation O-2).
- **Preview.** `NEXT` is at full size, `THEN` at half size without marks. Not
  measurable without people.

## Rotation

| Measure | Human-paced | Quick | Evidence |
| --- | --- | --- | --- |
| Turns refused | 0.07% | 0.01% | sim |
| Sideways presses refused | 3,139 in 59,177 pieces | 2,228 in 223,782 | sim (almost all are the timed player arriving after gravity moved the piece) |
| Plans cut short by the lock | 1.4% of pieces | 0.1% | sim |

Turns the unhurried player's chosen placements needed:

| Turns | 0 | 1 | 2 | 3 |
| --- | --- | --- | --- | --- |
| Share of placements | 39.4% | 29.3% | 16.3% | 14.8% |

- The centred pivot and the kicks (G1, G2) work: a refusal is now a rarity.
- **Counter-rotation.** With one direction, 14.8% of placements need three
  presses where a counter-clockwise key would need one: 0.30 presses saved per
  piece, about 28% of all turn presses. Stage A estimated 0.37 and decided
  against a key (G3). The cost of a second key is small; its value to a person
  is unknown. **Recommendation: decide after the playtest**, on observation
  O-3 (players pressing Up three times, or overshooting and going round).
- Whether players *expect* the pivot is a playtest question (O-3).

## Difficulty and session length

| Measure (100 games each) | Human-paced p10 / median / p90 | Quick p10 / median / p90 |
| --- | --- | --- |
| Minutes | 9.9 / 11.8 / 15.5 | 9.5 / 23.7 / 58.5 |
| Lines | 152 / 180 / 240 | 235 / 601 / 1,503 |
| Level reached | 16 / 19 / 25 | 24 / 61 / 151 |
| Score | 17,400 / 20,300 / 27,900 | 26,600 / 68,600 / 170,500 |

- The speed curve stops at level 16 (0.08 s a row). The human-paced player
  dies soon after it gets there; the quick one can keep going for most of an
  hour, because from level 16 on **nothing gets harder**.
- A real person makes mistakes the bot does not, so real games will be
  shorter. How much shorter is exactly what the playtest must measure.
- **Risk, not yet a finding:** the product promises "fun for a few minutes".
  A skilled player's game may run far longer, at a flat difficulty. Do not
  change the curve on this evidence. Record real game lengths first
  (observation O-6), then decide.

## Scoring

Rows by clear size, for all three players: about 88% singles, 10% doubles,
1.4% triples, 0.1% quadruples, no quintuple.

- The rule (rows² × 100) pays a four-row clear sixteen times a single. The bot
  does not plan for it, so this table shows how rarely multi-row clears happen
  *by accident*, not how often a person can build them.
- The incentive is never stated. A player learns it only by seeing `+1600`
  once. Whether players notice and chase it is observation O-7. If they do
  not, the remedy is one line of text (roadmap R-9), not a rule change.
- Scoring stays as it is (G5).

## First session

| Question | Answer from source and screenshots | Evidence |
| --- | --- | --- |
| One key from launch to play? | Yes: Enter or Space; the first piece is not dropped by it | ran |
| Controls discoverable? | Yes: every key of play is listed beside the well, arrows drawn as arrows | ran |
| Objective stated? | **No.** Nothing says "fill a row to clear it". The genre is widely known; whether that is enough is O-1 | source |
| Why the shapes are unusual? | The tagline says "random shapes, one well"; the panel shows 3, 4 and 5 cells | ran |
| Friction before play? | None found | ran |

No tutorial is proposed. If O-1 shows people do not get the objective within
a minute, the smallest fix is the objective in the title's tagline.

## Human playtest protocol (Stage F)

The agent cannot run this. The author or a facilitator runs it; it needs one
laptop, about 25 minutes a person, and nothing installed beyond the game.

### Who and how many

Five people who have never seen Polyfall. At least two who rarely play games.
One at a time. Five people find most usability problems; they do not give
statistics. **Report counts ("3 of 5"), never percentages.**

### Facilitator guide

1. Install the game from the release build on the laptop. Volume at a normal
   level. Delete the best-score file so every player starts at 0.
2. Start the game to the title screen. Say only: *"This is a game. Play it as
   you like. I can't help while you play; I'll ask questions after."*
3. Start a stopwatch when they get the keyboard. **Do not explain anything,
   do not answer questions during play.** If asked, say "do what you think".
4. Watch the first minute without a word and take notes against the score
   sheet.
5. Let them play until they stop on their own or for 15 minutes, whichever
   is first. Note when and why they stop.
6. Then the questionnaire.
7. If two or more people get stuck on the same thing for more than a minute,
   note it and help them past it, so the rest of the session still yields
   data.

### Score sheet (one per person)

| # | Observation | Record |
| --- | --- | --- |
| O-1 | Objective understood | Seconds until the first deliberate attempt to fill a row; or "not in the first minute" |
| O-2 | Shape recognition | Pieces where they hesitated more than 2 s before moving; any remark about colours or shapes |
| O-3 | Rotation | Times they turned a piece past the orientation they wanted (three presses, or going round); any surprise after a turn |
| O-4 | Placement prediction | Pieces that landed somewhere other than where they were clearly aiming |
| O-5 | Visual clarity | Any moment they treat a locked tile as the falling piece, or the outline as a piece |
| O-6 | Game length | Length of each game in minutes, level reached, why it ended |
| O-7 | Scoring | Did they comment on, or aim for, clearing several rows at once? |
| O-8 | Frustration | Moments they called unfair or confusing, with what was on screen |
| O-9 | Engagement | Did they start another game without being asked? How many? |
| O-10 | Audio | Did they turn sound off? Remark about music or sounds? |
| O-11 | Controls | Keys they tried that do nothing (Z, X, Shift, Ctrl, Esc during play) |
| O-12 | Pause and end | Did they find pause? Did they understand the end card and restart? |

### Questionnaire (after play, spoken, 5 minutes)

1. In one sentence, what is the game about?
2. Was there a moment you didn't understand what happened? Which?
3. Were any pieces hard to tell apart, or hard to see on the stack?
4. Did turning a piece ever do something you didn't expect?
5. What did the colours mean to you?
6. Would you play it again on a break? Why or why not?
7. Anything about the sound you liked or would turn off?

### What the author must collect

The twelve observations for each person, the answers, game lengths, and the
one thing each person said that surprised the facilitator. Keep this separate
from the bot's numbers: they answer different questions.

### What the results decide

| If | Then |
| --- | --- |
| 2+ people miss the objective for a minute (O-1) | Add the objective to the tagline (R-9) |
| 2+ people go round with Up repeatedly (O-3, O-11 shows Z/X attempts) | Add a counter-clockwise key (R-10) |
| 2+ people confuse locked and falling tiles (O-5) | Raise `SETTLED` to 0.18 (R-6) |
| Most games last over 20 minutes (O-6) | Reopen the speed ceiling as a product decision |
| Sound turned off by 2+ people (O-10) | Audio review of what they disliked |
| None of the above | Ship without those changes |

## Measurement framework (Stage G)

The harness above is evidence today; it should become a guard. Proposal
(roadmap R-7):

- A test module, ignored by default, that plays a fixed set of seeded games
  through `Game::update` with the greedy player, behind `cargo test --release
  -- --ignored balance`. It needs `#[derive(Clone)]` on `Game`, `Piece` and
  `Rng`, and nothing else in the rules.
- It prints, for each time model: survival time, lines, score, level reached
  (p10, median, p90); rows by clear size; shape frequencies; repeats; turns
  needed; refused turns and moves; placements per piece.
- One fast assertion runs in the normal suite: 10 seeded unhurried games of
  500 pieces, every one survives, and the shape mix stays within its current
  bounds. A rules change that makes the generator unfair, or turns refusals
  common again, fails it.
- No telemetry, no files written, no network. The numbers are for comparing a
  change with the version before it, not for tuning the game to a bot.
