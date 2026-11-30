#!/usr/bin/env python3
"""Fall speed by level: the current curve (main.rs:350) and the proposed one.

    python3 tools/studio/difficulty.py

No randomness. Frame counts repeat the game's own arithmetic in 32-bit floats:
`fall += dt` each frame at 60 frames a second, a step when `fall >= interval`,
then `fall = 0.0` (main.rs:346-354).
"""

import numpy as np

from polysim import H, table

LOCK_DELAY, LOCK_RESETS, SOFT = 0.5, 15, 0.04
f32 = np.float32


def current(level):
    return max(f32(0.6) - f32(0.05) * f32(level), f32(0.08))


def proposed(level):
    return max(f32(0.6) * f32(0.88) ** f32(level), f32(0.08))


def frames(interval, fps=60):
    dt, fall, n = f32(1.0 / fps), f32(0.0), 0
    while True:
        fall = f32(fall + dt)
        n += 1
        if fall >= f32(interval):
            return n


def main():
    drop = H - 2  # rows a piece two cells tall falls from the spawn row to the floor
    print("### Fall speed by level: current `(0.6 - 0.05 * level).max(0.08)`, proposed `(0.6 * 0.88^level).max(0.08)`\n")
    rows, prev = [], [None, None]
    for lvl in range(0, 18):
        row = [lvl, lvl + 1, lvl * 10]
        for i, f in enumerate((current, proposed)):
            iv = float(f(lvl))
            fr = frames(iv)
            speed = 60 / fr
            row += [f"{iv:.3f}", fr, f"{speed:.2f}", "" if prev[i] is None else f"+{100 * (speed / prev[i] - 1):.0f}%",
                    f"{drop * fr / 60:.1f}"]
            prev[i] = speed
        rows.append(row)
    cols = ["interval (s)", "frames at 60 Hz", "rows/s", "step up", f"s to floor ({drop} rows)"]
    print(table(rows, ["level()", "shown", "lines"] + ["current " + c for c in cols] + ["proposed " + c for c in cols]))
    print()
    print("### Fixed timings\n")
    print(table([
        ["soft drop", f"{SOFT} s = {frames(SOFT)} frames = {60 / frames(SOFT):.0f} rows/s; {drop * frames(SOFT) / 60:.1f} s to the floor"],
        ["lock delay", f"{LOCK_DELAY} s; never shortened by Down; Space locks at once"],
        ["longest a piece can rest", f"just under {(LOCK_RESETS + 1) * LOCK_DELAY:.0f} s: {LOCK_RESETS} restarts of {LOCK_DELAY} s, then the last {LOCK_DELAY} s"],
        ["shortest life of a piece at the cap, empty well", f"{drop * frames(0.08) / 60 + LOCK_DELAY:.1f} s if no key is pressed"],
        ["same, stack 12 rows high", f"{(drop - 12) * frames(0.08) / 60 + LOCK_DELAY:.1f} s"],
    ], ["timing", "value"]))


if __name__ == "__main__":
    main()
