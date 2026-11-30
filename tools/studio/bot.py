#!/usr/bin/env python3
"""A greedy auto-player for Polyfall's rules: a PROXY for playability, not a human.

    python3 tools/studio/bot.py generators [games]   # section 2: lines before death per generator
    python3 tools/studio/bot.py scoring [games]      # section 4: scoring models, two play styles
    python3 tools/studio/bot.py speed [games]        # section 5: time-limited player, two speed curves
    python3 tools/studio/bot.py all

What it models, from src/main.rs:
  the 12 x 22 well, whole-row clears, spawn at x = 6 with the top cell on row 0,
  game over when the spawned piece does not fit (main.rs:266),
  level = lines / 10 (main.rs:273), the fall interval (main.rs:350),
  one-direction turns around the pivot, LOCK_DELAY, REPEAT_DELAY / REPEAT_RATE.
What it does not model:
  kicks, sliding under an overhang, moves during the lock delay beyond its first 0.5 s,
  the two previewed pieces (it looks at the current piece only), fatigue, mistakes.
For each piece it tries every turn state in every column, drops it straight down,
and keeps the placement with the best score of
  -0.51 * sum of column heights + 0.76 * rows cleared - 0.36 * holes - 0.18 * bumpiness
(the widely published four-feature weights; not tuned for this game).
Seeds: game g of a run uses random.Random(SEED + g), the same g for every variant,
so variants are compared on the same seeds. Uses all CPU cores.
"""

import math
import random
import statistics
import sys
from multiprocessing import Pool

from polysim import GENERATORS, H, W, table, turn

SEED = 20261130
MAX_PIECES = 30_000  # a game is stopped here and counted as it stands
FULL = (1 << W) - 1
LOCK_DELAY, REPEAT_DELAY, REPEAT_RATE = 0.5, 0.17, 0.05


def interval_current(level):
    return max(0.6 - 0.05 * level, 0.08)  # main.rs:350


def interval_proposed(level):
    return max(0.6 * 0.86 ** level, 0.08)  # section 5


def interval_gentle(level):
    return max(0.6 * 0.88 ** level, 0.08)  # section 5, the slower alternative


RATES = (4, 6, 8, 12, 16)
CURVES = {"current": interval_current, "0.86^level": interval_proposed, "0.88^level": interval_gentle}

_states = {}


def states(cells):
    """Distinct turn states of a piece: (presses, min dx, cols) with cols = per
    column of the state, (lowest cell row, highest cell row, cell count), rows
    counted from the state's top row."""
    key = tuple(cells)
    out = _states.get(key)
    if out is None:
        out, seen, cur = [], set(), list(cells)
        for presses in range(4):
            mx, my = min(c[0] for c in cur), min(c[1] for c in cur)
            n = tuple(sorted((x - mx, y - my) for x, y in cur))
            if n not in seen:
                seen.add(n)
                w = max(x for x, _ in n) + 1
                cols = []
                for cx in range(w):
                    ys = [y for x, y in n if x == cx]
                    cols.append((max(ys), min(ys), len(ys)))
                out.append((presses, mx, tuple(cols), n))
            cur = turn(cur)
        _states[key] = out
    return out


def sideways_time(d):
    """Seconds to move d columns with a held key (main.rs:282)."""
    return 0.0 if d <= 1 else REPEAT_DELAY + REPEAT_RATE * (d - 2)


def play(args):
    """One game. Returns a dict of totals and, if asked, the list of locks."""
    gen_name, seed, style, curve, rate, keep = args
    rng = random.Random(seed)
    eye = random.Random(seed ^ 0x5EED)  # which placements a hurried player looks at; apart from the pieces
    nxt = GENERATORS[gen_name](rng)
    interval = CURVES[curve]
    rows = [0] * H  # bitmask per row, row 0 on top
    height = [0] * W
    count = [0] * W
    lines = pieces = 0
    seconds = 0.0
    locks = []  # (rows cleared, level, rows hard-dropped)
    cells = nxt()
    while pieces < MAX_PIECES:
        top = min(c[1] for c in cells)
        # main.rs:266: the game ends if the spawned piece does not fit
        if any(rows[c[1] - top] >> (W // 2 + c[0]) & 1 for c in cells):
            break
        level = lines // 10
        step = interval(level)
        cands = []
        for st in states(cells):
            presses, mx, cols, n = st
            w = len(cols)
            start = W // 2 + mx  # leftmost column of this state before any sideways move
            for x in range(W - w + 1):
                y = H
                for i in range(w):
                    v = H - height[x + i] - 1 - cols[i][0]
                    if v < y:
                        y = v
                if y < 0:
                    continue
                keys = 0.12 * presses + sideways_time(abs(x - start))
                if rate is not None and keys > y * step + LOCK_DELAY:
                    continue  # the keys do not fit in the fall to that row plus the lock delay
                cands.append((st, x, y, keys))
        if not cands:
            break  # no column takes the piece below the top: the stack is at the ceiling
        looked = len(cands)
        if rate is not None:
            # time to think: the fall onto the highest column, plus the lock delay
            free_rows = H - max(height) - (max(c[1] for c in cells) - top + 1)
            looked = max(1, min(looked, int(rate * (max(free_rows, 0) * step + LOCK_DELAY))))
            if looked < len(cands):
                cands = eye.sample(cands, looked)
        best = None
        for st, x, y, keys in cands:
            presses, mx, cols, n = st
            w = len(cols)
            # features after the placement
            cleared = 0
            touched = {}
            for cx, cy in n:
                r = y + cy
                touched[r] = touched.get(r, 0) | 1 << (x + cx)
            for r, m in touched.items():
                if rows[r] | m == FULL:
                    cleared += 1
            if cleared == 0:
                agg = holes = 0
                hs = height[:]
                for i in range(w):
                    c = x + i
                    hnew = H - (y + cols[i][1])
                    hs[c] = hnew
                    holes += hnew - count[c] - cols[i][2]
                for c in range(W):
                    agg += hs[c]
                    if c < x or c >= x + w:
                        holes += hs[c] - count[c]
            else:
                new = [rows[r] | touched.get(r, 0) for r in range(H)]
                new = [m for m in new if m != FULL]
                new = [0] * (H - len(new)) + new
                hs = [0] * W
                agg = holes = 0
                for c in range(W):
                    bit, cnt, hh = 1 << c, 0, 0
                    for r in range(H):
                        if new[r] & bit:
                            cnt += 1
                            if not hh:
                                hh = H - r
                    hs[c] = hh
                    agg += hh
                    holes += hh - cnt
            bump = 0
            for c in range(W - 1):
                bump += abs(hs[c] - hs[c + 1])
            reward = cleared
            if style == "builder":
                # refuses a single row while the stack is low: the 9.0 outweighs the 0.51 * 12
                # that removing one row takes off the summed heights
                if cleared == 1 and max(height) < 10:
                    reward = -9.0
            score = -0.51 * agg + 0.76 * reward - 0.36 * holes - 0.18 * bump
            if best is None or score > best[0]:
                best = (score, presses, x, y, n, cleared, keys)
        _, presses, x, y, n, cleared, keys = best
        for cx, cy in n:
            rows[y + cy] |= 1 << (x + cx)
        if cleared:
            kept = [m for m in rows if m != FULL]
            rows = [0] * (H - len(kept)) + kept
            for c in range(W):
                bit, cnt, hh = 1 << c, 0, 0
                for r in range(H):
                    if rows[r] & bit:
                        cnt += 1
                        if not hh:
                            hh = H - r
                height[c], count[c] = hh, cnt
        else:
            for cx, cy in n:
                c = x + cx
                count[c] += 1
                if H - (y + cy) > height[c]:
                    height[c] = H - (y + cy)
        # pace of a player who hard-drops once the piece is lined up
        think = min(looked / (rate or 8.0), 2.0) + keys + 0.1  # pace: at most 2 s of thought, then a hard drop
        seconds += min(think, y * step + LOCK_DELAY)
        if keep:
            locks.append((cleared, level, y))
        lines += cleared
        pieces += 1
        cells = nxt()
    return {"lines": lines, "pieces": pieces, "seconds": seconds, "locks": locks, "capped": pieces >= MAX_PIECES}


def run(jobs):
    with Pool() as pool:
        return pool.map(play, jobs, chunksize=1)


def stats(v):
    v = sorted(v)
    n = len(v)
    return (statistics.mean(v), statistics.pstdev(v), v[n // 10], v[n // 2], v[9 * n // 10], v[0], v[-1])


def generators(games):
    for rate, n, title in ((8, games, "time-limited bot, 8 placements weighed per second"),
                           (None, max(8, games // 10), "unlimited bot: every placement weighed, no clock")):
        print(f"## 2b. Lines before death by generator, {title} ({n} games each, same seeds, current rules)\n")
        out = []
        for g in GENERATORS:
            res = run([(g, SEED + i, "clearer", "current", rate, False) for i in range(n)])
            m, sd, p10, p50, p90, lo, hi = stats([r["lines"] for r in res])
            pm = statistics.mean(r["pieces"] for r in res)
            se = sd / math.sqrt(n)
            out.append([g, f"{m:.0f}", f"{m - 1.96 * se:.0f} to {m + 1.96 * se:.0f}", f"{sd:.0f}", f"{sd / m:.2f}",
                        p10, p50, p90, lo, hi, f"{pm:.0f}", sum(r["capped"] for r in res)])
        print(table(out, ["generator", "mean lines", "95% interval of the mean", "st. dev.", "st. dev. / mean",
                          "10%", "median", "90%", "min", "max", "mean pieces",
                          f"games stopped at {MAX_PIECES} pieces"]))
        print()


# ---- scoring models, applied to the same recorded games
def score_current(locks):
    return sum(n * n * 100 for n, _, _ in locks)


def score_streak(locks):
    """n*n*100, times 1.5, 2, 2.5, 3 (cap) for the 2nd, 3rd, 4th, 5th+ lock in a row that clears."""
    total = streak = 0
    for n, _, _ in locks:
        if n:
            total += n * n * 100 * (2 + min(streak, 4)) // 2
            streak += 1
        else:
            streak = 0
    return total


def score_level(locks):
    return sum(n * n * 100 * (lvl + 1) for n, lvl, _ in locks)


def score_drop(locks):
    return sum(n * n * 100 + 2 * d for n, _, d in locks)


MODELS = {"current n*n*100": score_current, "streak bonus": score_streak, "level multiplier": score_level,
          "drop points (2 per row)": score_drop}


def scoring(games):
    print(f"## 4. Scoring models on the same games ({games} games per style, generator a, 8 placements/s)\n")
    data = {}
    for style in ("clearer", "builder"):
        data[style] = run([("a current", SEED + i, style, "current", 8, True) for i in range(games)])
    rows = []
    for style, res in data.items():
        locks = [l for r in res for l in r["locks"]]
        clears = [l[0] for l in locks if l[0]]
        tot = len(clears)
        runs, cur = [], 0
        for r in res:
            for n, _, _ in r["locks"]:
                if n:
                    cur += 1
                elif cur:
                    runs.append(cur)
                    cur = 0
            if cur:
                runs.append(cur)
                cur = 0
        rows.append([style, f"{statistics.mean(r['lines'] for r in res):.0f}",
                     f"{statistics.median(r['lines'] for r in res):.0f}",
                     f"{100 * tot / len(locks):.1f}%"]
                    + [f"{100 * clears.count(k) / tot:.1f}%" for k in (1, 2, 3, 4, 5)]
                    + [f"{sum(n * n for n in clears) / sum(clears) * 100:.0f}",
                       f"{100 * sum(1 for x in runs if x >= 2) / len(runs):.1f}%", max(runs)])
    print(table(rows, ["style", "mean lines", "median lines", "locks that clear", "1 row", "2 rows", "3 rows",
                       "4 rows", "5 rows", "points per line today", "clearing runs of 2+ locks", "longest run"]))
    print("\nMean final score per game, and the builder's score relative to the clearer's:\n")
    rows = []
    for mname, f in MODELS.items():
        s = {st: [f(r["locks"]) for r in res] for st, res in data.items()}
        per_line = {st: sum(s[st]) / sum(r["lines"] for r in data[st]) for st in data}
        cv = statistics.pstdev(s["clearer"]) / statistics.mean(s["clearer"])
        rows.append([mname, f"{statistics.mean(s['clearer']):,.0f}", f"{statistics.mean(s['builder']):,.0f}",
                     f"{statistics.mean(s['builder']) / statistics.mean(s['clearer']):.2f}",
                     f"{per_line['clearer']:.0f}", f"{per_line['builder']:.0f}",
                     f"{per_line['builder'] / per_line['clearer']:.2f}", f"{cv:.2f}"])
    print(table(rows, ["model", "clearer", "builder", "builder / clearer", "points per line, clearer",
                       "points per line, builder", "ratio per line", "st. dev. / mean, clearer"]))
    print("\nWhere the clearer's points come from, by level reached (share of the final score):\n")
    res = data["clearer"]
    rows = []
    for mname, f in MODELS.items():
        tot = sum(f(r["locks"]) for r in res)
        parts = []
        for lo, hi in ((0, 2), (3, 5), (6, 10), (11, 10 ** 9)):
            parts.append(sum(f([l for l in r["locks"] if lo <= l[1] <= hi]) for r in res) / tot)
        # streaks are cut at the band edges; the effect on these shares is under 1 point
        rows.append([mname] + [f"{100 * p:.0f}%" for p in parts])
    print(table(rows, ["model", "levels 1-3", "levels 4-6", "levels 7-11", "levels 12+"]))
    share = sum(1 for r in res for l in r["locks"] if l[1] <= 2) / sum(len(r["locks"]) for r in res)
    print(f"\nFor comparison, levels 1-3 hold {100 * share:.0f}% of all locks. Drop points are {100 * sum(2 * l[2] for r in res for l in r['locks']) / sum(score_drop(r['locks']) for r in res):.1f}% of the drop-points score.")


def speed(games):
    print(f"## 5. Time-limited bot, current and geometric fall curves ({games} games each, generator a)\n")
    print("`rate` is how many placements the player can weigh per second. Thinking time for a piece is the fall")
    print("onto the highest column plus the 0.5 s lock delay; the bot weighs rate x that time placements, drawn at")
    print("random from the possible ones, and takes the best. Keys must also fit: 0.12 s a turn, key repeat sideways.\n")
    rows = []
    for rate in RATES:
        for curve in CURVES:
            res = run([("a current", SEED + i, "clearer", curve, rate, False) for i in range(games)])
            m, sd, p10, p50, p90, lo, hi = stats([r["lines"] for r in res])
            t = stats([r["seconds"] / 60 for r in res])
            lv = statistics.median(r["lines"] // 10 + 1 for r in res)
            rows.append([f"{rate:g} /s", curve, f"{m:.0f}", f"{sd:.0f}", p10, p50, p90, f"{lv:.0f}",
                         f"{t[0]:.1f}", f"{t[2]:.1f}", f"{t[3]:.1f}", f"{t[4]:.1f}",
                         sum(r["capped"] for r in res)])
    print(table(rows, ["rate", "curve", "mean lines", "st. dev.", "10%", "median lines", "90%",
                       "median level shown at death", "mean minutes", "10%", "median minutes", "90%",
                       "games stopped at the piece cap"]))


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else "all"
    n = int(sys.argv[2]) if len(sys.argv) > 2 else None
    if what in ("generators", "all"):
        generators(n or 400)
    if what in ("scoring", "all"):
        print()
        scoring(n or 400)
    if what in ("speed", "all"):
        print()
        speed(n or 400)
