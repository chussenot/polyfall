#!/usr/bin/env python3
"""Shape statistics of Polyfall's piece generator and of four alternatives.

    python3 tools/studio/shapes.py            # 1,000,000 pieces per generator
    python3 tools/studio/shapes.py 200000     # fewer, faster

Prints markdown tables. Deterministic: seed 20261130.
"""

import math
import random
import sys
from collections import Counter, defaultdict
from fractions import Fraction

from polysim import (DIRS, GENERATORS, NAMES, SHAPES, STRAIGHT, always_overhangs, bbox, fixed,
                     free, grow, name, one_sided, orientations, mirror, recentre, table)

N = int(sys.argv[1]) if len(sys.argv) > 1 else 1_000_000
SEED = 20261130


def exact():
    """Exact probability of every free shape under random_piece, by enumeration.
    Given k cells, an empty neighbour cell c is added next with probability
    (cells of the piece touching c) / (sum of that over all empty neighbours)."""
    out = Counter()
    for n in (3, 4, 5):
        level = {frozenset([(0, 0)]): Fraction(1)}
        for _ in range(n - 1):
            nxt = defaultdict(Fraction)
            for s, p in level.items():
                adj = Counter((x + dx, y + dy) for x, y in s for dx, dy in DIRS if (x + dx, y + dy) not in s)
                tot = sum(adj.values())
                for c, k in adj.items():
                    nxt[s | {c}] += p * Fraction(k, tot)
            level = nxt
        for s, p in level.items():
            out[name(list(s))] += p / 3
    return out


def pct(x, d=2):
    return f"{100 * x:.{d}f}%"


def gaps(seq, pred):
    """Lengths of the runs of pieces between two pieces for which pred is true."""
    out, run = [], 0
    for s in seq:
        if pred(s):
            out.append(run)
            run = 0
        else:
            run += 1
    return out


def q(v, p):
    v = sorted(v)
    return v[min(len(v) - 1, int(p * len(v)))]


def summarise(label, make, detail=False):
    rng = random.Random(SEED)
    nxt = make(rng)
    pieces = [nxt() for _ in range(N)]
    names = [name(c) for c in pieces]
    cnt = Counter(names)
    sizes = [len(c) for c in pieces]

    rep = [0, 0, 0]
    for i in range(3, N):
        if names[i] == names[i - 1]:
            rep[0] += 1
        if names[i] in names[i - 2:i]:
            rep[1] += 1
        if names[i] in names[i - 3:i]:
            rep[2] += 1
    area = fill = longest = 0
    for c in pieces:
        x0, y0, x1, y1 = bbox(c)
        w, h = x1 - x0 + 1, y1 - y0 + 1
        area += w * h
        fill += len(c) / (w * h)
        longest += max(w, h)
    g_str = gaps(names, lambda s: s in STRAIGHT)
    g_long = gaps(names, lambda s: s in ("I4", "I5"))
    g_size = {k: gaps(sizes, lambda s, k=k: s == k) for k in (3, 4, 5)}
    row = [
        label,
        pct(max(cnt.values()) / N, 1) + " " + max(cnt, key=cnt.get),
        pct(min(cnt.values()) / N, 2) + " " + min(cnt, key=cnt.get),
        f"{max(cnt.values()) / min(cnt.values()):.1f}",
        pct(sum(cnt[s] for s in STRAIGHT) / N, 1),
        pct(sum(cnt[s] for s in NAMES if always_overhangs(SHAPES[s])) / N, 1),
        f"{fill / N:.3f}",
        pct(rep[0] / N, 1), pct(rep[1] / N, 1), pct(rep[2] / N, 1),
        max(max(g) for g in g_size.values()),
        f"{q(g_str, .5)} / {q(g_str, .99)} / {max(g_str)}",
        f"{q(g_long, .5)} / {q(g_long, .99)} / {max(g_long)}",
    ]
    if not detail:
        return row

    ex = exact()
    print(f"## 1. Free shapes, generator (a) current, {N:,} pieces, seed {SEED}\n")
    rows = []
    for s in sorted(NAMES, key=lambda s: -cnt[s]):
        c = SHAPES[s]
        x0, y0, x1, y1 = bbox(c)
        w, h = sorted((x1 - x0 + 1, y1 - y0 + 1))
        rows.append([s, len(c), pct(cnt[s] / N, 3), pct(float(ex[s]), 3), f"{ex[s] * 3}", f"1 in {N / cnt[s]:.0f}",
                     f"{w}x{h}", f"{len(c) / (w * h):.2f}", len(set(orientations(c) + orientations(mirror(c)))),
                     "yes" if always_overhangs(c) else ""])
    print(table(rows, ["shape", "cells", "simulated", "exact", "exact within its size", "frequency", "box",
                       "fill", "fixed forms", "always overhangs"]))
    worst = max(abs(cnt[s] / N - float(ex[s])) for s in NAMES)
    print(f"\nLargest gap between simulated and exact share: {100 * worst:.3f} percentage points.")
    print(f"Distinct shapes seen: {len(cnt)} free, {len({one_sided(c) for c in pieces})} one-sided "
          f"(turns only), {len({fixed(c) for c in pieces})} fixed (as drawn).")
    by = {k: [s for s in NAMES if len(SHAPES[s]) == k] for k in (3, 4, 5)}
    print("\n" + table(
        [[k, len(by[k]), pct(sum(cnt[s] for s in by[k]) / N), max(by[k], key=cnt.get), min(by[k], key=cnt.get),
          f"{max(cnt[s] for s in by[k]) / min(cnt[s] for s in by[k]):.1f}"] for k in (3, 4, 5)]
        + [["all", 19, "100%", max(cnt, key=cnt.get), min(cnt, key=cnt.get),
            f"{max(cnt.values()) / min(cnt.values()):.1f}"]],
        ["cells", "free shapes", "share of pieces", "most likely", "least likely", "ratio most/least"]))
    ent = -sum(v / N * math.log2(v / N) for v in cnt.values())
    print(f"\nEntropy of the free shape: {ent:.2f} bits = {2 ** ent:.1f} equally likely shapes (19 would be {math.log2(19):.2f} bits).")

    print("\n### Compactness, repeats, droughts\n")
    print(table([
        ["mean bounding-box area (cells)", f"{area / N:.2f}"],
        ["mean fill (cells / box area)", f"{fill / N:.3f}"],
        ["mean longest side", f"{longest / N:.2f}"],
        ["straight shapes I3+I4+I5", pct(sum(cnt[s] for s in STRAIGHT) / N)],
        ["straight of 4 or 5 cells", pct((cnt['I4'] + cnt['I5']) / N)],
        ["shapes that overhang in every turn (S4 F5 N5 W5 X5 Z5)",
         pct(sum(cnt[s] for s in NAMES if always_overhangs(SHAPES[s])) / N)],
        ["same free shape as the previous piece", pct(rep[0] / N)],
        ["same as either of the last 2", pct(rep[1] / N)],
        ["same as any of the last 3", pct(rep[2] / N)],
        ["sum of squared shares (expected repeat)", pct(sum((v / N) ** 2 for v in cnt.values()))],
    ], ["measure", "value"]))
    rows = []
    for lab, g in [("3 cells", g_size[3]), ("4 cells", g_size[4]), ("5 cells", g_size[5]),
                   ("any straight", g_str), ("straight of 4 or 5", g_long),
                   ("I5", gaps(names, lambda s: s == "I5")), ("I4", gaps(names, lambda s: s == "I4"))]:
        rows.append([lab, f"{sum(g) / len(g):.1f}", q(g, .5), q(g, .9), q(g, .99), max(g)])
    print("\nPieces between two appearances (a drought):\n")
    print(table(rows, ["kind", "mean", "median", "90%", "99%", "longest"]))

    print("\n### Orientation at spawn\n")
    dev, rows = 0, []
    forms = defaultdict(Counter)
    for c, s in zip(pieces, names):
        forms[s][fixed(c)] += 1
    for s in NAMES:
        k = len(forms[s])
        e = cnt[s] / k
        d = max(abs(v - e) / e for v in forms[s].values())
        dev = max(dev, d)
        chi = sum((v - e) ** 2 / e for v in forms[s].values())
        rows.append([s, k, pct(min(forms[s].values()) / cnt[s], 1), pct(max(forms[s].values()) / cnt[s], 1),
                     pct(1 / k, 1), f"{chi:.1f} ({k - 1} df)"])
    print(table(rows, ["shape", "fixed forms", "rarest form", "commonest form", "uniform would be", "chi-square"]))
    wide = sum(1 for c in pieces if bbox(c)[2] - bbox(c)[0] > bbox(c)[3] - bbox(c)[1])
    tall = sum(1 for c in pieces if bbox(c)[2] - bbox(c)[0] < bbox(c)[3] - bbox(c)[1])
    print(f"\nWider than tall {pct(wide / N, 1)}, taller than wide {pct(tall / N, 1)}, square box {pct(1 - (wide + tall) / N, 1)}.")
    hs = Counter(bbox(c)[3] - bbox(c)[1] + 1 for c in pieces)
    print("Height at spawn: " + ", ".join(f"{h} rows {pct(hs[h] / N, 1)}" for h in sorted(hs)) + ".")

    print("\n### Where the pivot sits (first cell, current; cell nearest the centroid, proposed)\n")
    rows = []
    for lab, f in [("first cell (current)", lambda c: c), ("nearest centroid (proposed)", recentre)]:
        db = dc = central = 0
        col = Counter()
        cells_from = Counter()
        for c in pieces:
            c2 = f(c)
            x0, y0, x1, y1 = bbox(c2)
            bx, by = (x0 + x1) / 2, (y0 + y1) / 2
            n = len(c2)
            gx, gy = sum(p[0] for p in c2) / n, sum(p[1] for p in c2) / n
            db += math.hypot(bx, by)
            dc += math.hypot(gx, gy)
            best = min(math.hypot(p[0] - gx, p[1] - gy) for p in c2)
            central += math.hypot(gx, gy) <= best + 1e-9
            col[bx] += 1
            cells_from[max(max(abs(p[0]), abs(p[1])) for p in c2)] += 1
        rows.append([lab, f"{db / N:.3f}", f"{dc / N:.3f}", pct(central / N, 1),
                     f"{6 + min(col):.1f} to {6 + max(col):.1f}", pct(col[0] / N + col[.5] / N + col[-.5] / N, 1),
                     ", ".join(f"{k}: {pct(cells_from[k] / N, 0)}" for k in sorted(cells_from))])
    print(table(rows, ["pivot", "mean distance pivot to box centre (cells)", "mean distance pivot to centroid",
                       "pivot is a most central cell", "spawn column of box centre",
                       "box centre within half a column of column 6", "reach: farthest cell from pivot, in cells"]))
    return row


def main():
    rows = []
    for i, (label, make) in enumerate(GENERATORS.items()):
        rows.append(summarise(label, make, detail=(i == 0)))
    print(f"\n## 2. Generators compared, {N:,} pieces each\n")
    print(table(rows, ["generator", "most likely", "least likely", "ratio", "straight", "always overhang", "fill",
                       "repeat of last 1", "of last 2", "of last 3", "longest size drought",
                       "straight drought median / 99% / longest", "I4-or-I5 drought median / 99% / longest"]))
    print("\nShare of each free shape by generator:\n")
    shares = {}
    for label, make in GENERATORS.items():
        rng = random.Random(SEED)
        nxt = make(rng)
        shares[label] = Counter(name(nxt()) for _ in range(min(N, 300_000)))
    tot = min(N, 300_000)
    print(table([[s] + [pct(shares[g][s] / tot, 1) for g in GENERATORS] for s in NAMES], ["shape"] + list(GENERATORS)))

    print("\nThree pieces are on screen at once (piece, next, after). Two of them alike / all three alike:\n")
    rows = []
    for label, make in GENERATORS.items():
        rng = random.Random(SEED)
        nxt = make(rng)
        seq = [name(nxt()) for _ in range(tot)]
        kinds = [len({seq[i], seq[i - 1], seq[i - 2]}) for i in range(2, tot)]
        rows.append([label, pct(sum(k < 3 for k in kinds) / tot, 1), pct(sum(k == 1 for k in kinds) / tot)])
    print(table(rows, ["generator", "two alike", "all three alike"]) + "\n")

if __name__ == "__main__":
    main()
