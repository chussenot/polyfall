#!/usr/bin/env python3
"""How far Polyfall's pieces swing when turned, and how often a turn is refused.

    python3 tools/studio/rotation.py [pieces]     # default 100,000

Compares the current pivot (first generated cell, main.rs:74) with the cell
nearest the centroid. Game::rotate (main.rs:163) is re-implemented with its
kick order, for an EMPTY well: the stack is not modelled. Seed 20261130.
"""

import math
import random
import sys
from collections import Counter

from polysim import H, W, bbox, grow, name, orientations, recentre, table, turn

N = int(sys.argv[1]) if len(sys.argv) > 1 else 100_000
SEED = 20261130
KICKS = [(0, 0), (-1, 0), (1, 0), (-2, 0), (2, 0), (0, 1)]  # main.rs:178
KICKS_2DOWN = KICKS + [(0, 2)]


def fits(cells, x, y):
    return all(0 <= x + cx < W and 0 <= y + cy < H for cx, cy in cells)


def rotate(cells, x, y, kicks=KICKS):
    """Game::rotate in an empty well. Returns (cells, x, y, kick) or None if refused."""
    t = turn(cells)

    def wall_only(k):  # main.rs:167; with no stack, only the wall test is left
        return any(not 0 <= x + cx + k < W for cx, _ in t)

    for dx, dy in kicks:
        if abs(dx) == 2 and not wall_only(dx // 2):
            continue
        if fits(t, x + dx, y + dy):
            return t, x + dx, y + dy, (dx, dy)
    return None


def pct(x, d=1):
    return f"{100 * x:.{d}f}%"


def measure(pieces, kicks):
    n = len(pieces)
    disp = sweep = 0.0
    dmax = 0.0
    spawn = Counter()
    wait = Counter()
    mid_total = mid_ref = mid_kick = 0
    wall_total = wall_ref = 0
    any_ref = 0
    worst = Counter()
    for c in pieces:
        x0, y0, x1, y1 = bbox(c)
        bx, by = (x0 + x1) / 2, (y0 + y1) / 2
        d = math.hypot(-by - bx, bx - by)  # box centre before -> after one turn
        disp += d
        dmax = max(dmax, d)
        reach_x = max(max(abs(p[0]), abs(p[1])) for p in c)
        sweep += 2 * reach_x + 1  # columns touched over a full turn, pivot fixed
        # first turn on the spawn row: x = W/2, y = -top (main.rs:85)
        y = -y0
        r = rotate(c, W // 2, y, kicks)
        spawn["refused" if r is None else "in place" if r[3] == (0, 0) else f"kick {r[3]}"] += 1
        rows = 0
        while rotate(c, W // 2, y + rows, kicks) is None:
            rows += 1
        wait[rows] += 1
        # every turn state, every column, mid-well: does the wall refuse the turn?
        cur, refused_here = c, False
        for _ in range(4):
            for x in range(W):
                if not fits(cur, x, 10):
                    continue
                r = rotate(cur, x, 10, kicks)
                at_wall = min(x + p[0] for p in cur) == 0 or max(x + p[0] for p in cur) == W - 1
                mid_total += 1
                wall_total += at_wall
                if r is None:
                    mid_ref += 1
                    wall_ref += at_wall
                    refused_here = True
                elif r[3] != (0, 0):
                    mid_kick += 1
            cur = turn(cur)
        if refused_here:
            any_ref += 1
            worst[name(c)] += 1
    return {
        "disp": disp / n, "dmax": dmax, "sweep": sweep / n, "spawn": spawn, "wait": wait,
        "mid_ref": mid_ref / mid_total, "mid_kick": mid_kick / mid_total,
        "wall_ref": wall_ref / max(1, wall_total), "any_ref": any_ref / n, "worst": worst, "n": n,
    }


def main():
    rng = random.Random(SEED)
    pieces = [grow(rng) for _ in range(N)]
    variants = [
        ("first cell, current kicks (today)", pieces, KICKS),
        ("nearest centroid, current kicks", [recentre(c) for c in pieces], KICKS),
        ("nearest centroid, plus kick (0, 2)", [recentre(c) for c in pieces], KICKS_2DOWN),
        ("first cell, plus kick (0, 2)", pieces, KICKS_2DOWN),
    ]
    res = [(lab, measure(p, k)) for lab, p, k in variants]

    print(f"## 3. Rotation, {N:,} pieces from random_piece, seed {SEED}, empty well\n")
    # reference: the smallest box-centre shift any grid-aligned turn can have
    ideal = 0.0
    for c in pieces:
        x0, y0, x1, y1 = bbox(c)
        w, h = x1 - x0 + 1, y1 - y0 + 1
        ideal += 0.0 if (w - h) % 2 == 0 else math.hypot(0.5, 0.5)
    rows = [[lab, f"{r['disp']:.2f}", f"{r['dmax']:.2f}", f"{r['sweep']:.2f}"] for lab, r in res[:2]]
    rows.append(["box-centre pivot (reference, best possible on the grid)", f"{ideal / N:.2f}", "0.71", "-"])
    print(table(rows, ["pivot", "mean shift of box centre per turn (cells)", "largest shift",
                       "mean columns swept over a full turn"]))

    print("\n### First turn on the spawn row\n")
    keys = ["in place", "kick (0, 1)", "kick (0, 2)", "refused"]
    print(table([[lab] + [pct(r["spawn"][k] / r["n"]) for k in keys] for lab, r in res],
                ["variant"] + keys))
    print("\nRows the new piece must fall before its first turn is accepted:\n")
    mx = max(max(r["wait"]) for _, r in res)
    print(table([[lab] + [pct(r["wait"][k] / r["n"], 2) for k in range(mx + 1)] for lab, r in res],
                ["variant"] + [f"{k} rows" for k in range(mx + 1)]))

    print("\n### Turns in mid-well, every turn state and every column the piece fits in\n")
    print(table([[lab, pct(r["mid_kick"]), pct(r["mid_ref"], 2), pct(r["wall_ref"], 2), pct(r["any_ref"], 2),
                  ", ".join(f"{k} {pct(v / r['n'], 2)}" for k, v in r["worst"].most_common(4)) or "none"]
                 for lab, r in res],
                ["variant", "turn needs a sideways kick", "turn refused", "refused, piece touching a wall",
                 "pieces with at least one refused position", "which shapes (share of all pieces)"]))

    print("\n### Turns while resting on an empty floor, mid-well\n")
    up1, up2 = KICKS + [(0, -1)], KICKS + [(0, -1), (0, -2)]
    rows = []
    for lab, ps in (("first cell (today)", pieces), ("nearest centroid", variants[1][1])):
        for klab, kicks in (("current kicks", KICKS), ("plus kick (0, -1)", up1), ("plus (0, -1) and (0, -2)", up2)):
            spawn_ref = all_ref = total = lifted = 0
            for c in ps:
                cur = c
                for state in range(4):
                    y = H - 1 - max(p[1] for p in cur)
                    r = rotate(cur, W // 2, y, kicks)
                    total += 1
                    all_ref += r is None
                    spawn_ref += r is None and state == 0
                    lifted += r is not None and r[3][1] < 0
                    cur = turn(cur)
            rows.append([lab, klab, pct(spawn_ref / len(ps)), pct(all_ref / total), pct(lifted / total)])
    print(table(rows, ["pivot", "kicks", "refused, piece as it appeared", "refused, over all four turn states",
                       "turn lifts the piece"]))

    print("\n### Presses to reach a wanted turn state\n")
    one = two = 0.0
    k4 = k2 = k1 = 0
    for c in pieces:
        k = len(set(orientations(c)))
        k4 += k == 4
        k2 += k == 2
        k1 += k == 1
        one += sum(range(k)) / k
        two += sum(min(i, k - i) for i in range(k)) / k
    print(table([
        ["pieces with 4 / 2 / 1 distinct turn states", f"{pct(k4 / N)} / {pct(k2 / N)} / {pct(k1 / N)}"],
        ["mean presses, one direction (today)", f"{one / N:.2f}"],
        ["mean presses, two directions", f"{two / N:.2f}"],
        ["pieces whose wanted state can need 3 presses today", pct(k4 / N)],
        ["share of (piece, wanted state) pairs needing 3 presses today", pct(k4 / N / 4)],
    ], ["measure", "value"]))


if __name__ == "__main__":
    main()
