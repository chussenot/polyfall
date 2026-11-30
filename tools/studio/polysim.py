"""Shared model of Polyfall's pieces for the studio simulations.

Everything here mirrors src/main.rs and nothing else:
  random_piece  -> grow()            (main.rs:72)
  Game::rotate  -> turn(), rotate()  (main.rs:163)
  W, H          -> W, H              (main.rs:13)

Python 3 standard library only. Every script seeds its own random.Random, so
runs are repeatable. The generator in the game is quad-rand's PCG; only the
distribution matters here, and gen_range is uniform over its integers.
"""

import random

W, H = 12, 22
DIRS = [(1, 0), (-1, 0), (0, 1), (0, -1)]  # same order as main.rs:77


# ---------------------------------------------------------------- generation
def grow(rng, n=None):
    """random_piece(): a list of cells; cells[0] == (0, 0) is the pivot."""
    if n is None:
        n = rng.randrange(3, 6)
    cells = [(0, 0)]
    while len(cells) < n:
        x, y = cells[rng.randrange(len(cells))]
        dx, dy = DIRS[rng.randrange(4)]
        c = (x + dx, y + dy)
        if c not in cells:
            cells.append(c)
    return cells


# ------------------------------------------------------------ canonical forms
def norm(cells):
    """Translate so the bounding box starts at (0, 0); sorted tuple."""
    mx = min(c[0] for c in cells)
    my = min(c[1] for c in cells)
    return tuple(sorted((x - mx, y - my) for x, y in cells))


def turn(cells):
    """The game's quarter turn: (x, y) -> (-y, x). Clockwise on screen."""
    return [(-y, x) for x, y in cells]


def mirror(cells):
    return [(-x, y) for x, y in cells]


def orientations(cells):
    """The four turns of a shape, each normalised, starting with itself."""
    out, c = [], list(cells)
    for _ in range(4):
        out.append(norm(c))
        c = turn(c)
    return out


def fixed(cells):
    return norm(cells)


def one_sided(cells):
    return min(orientations(cells))


def free(cells):
    return min(orientations(cells) + orientations(mirror(cells)))


# ------------------------------------------------------------------- naming
# Mathematical polyomino letters; '3', '4', '5' say the cell count.
_ART = {
    "I3": ["###"],
    "V3": ["#.", "##"],
    "I4": ["####"],
    "O4": ["##", "##"],
    "T4": ["###", ".#."],
    "L4": ["#.", "#.", "##"],
    "S4": [".##", "##."],
    "F5": [".##", "##.", ".#."],
    "I5": ["#####"],
    "L5": ["#.", "#.", "#.", "##"],
    "N5": [".#", ".#", "##", "#."],
    "P5": ["##", "##", "#."],
    "T5": ["###", ".#.", ".#."],
    "U5": ["#.#", "###"],
    "V5": ["#..", "#..", "###"],
    "W5": ["#..", "##.", ".##"],
    "X5": [".#.", "###", ".#."],
    "Y5": [".#", "##", ".#", ".#"],
    "Z5": ["##.", ".#.", ".##"],
}


def _cells(art):
    return [(x, y) for y, row in enumerate(art) for x, ch in enumerate(row) if ch == "#"]


SHAPES = {name: _cells(art) for name, art in _ART.items()}  # name -> cells
NAMES = list(SHAPES)
NAME_OF = {free(c): name for name, c in SHAPES.items()}  # free form -> name
STRAIGHT = {"I3", "I4", "I5"}

_name_cache = {}


def name(cells):
    k = fixed(cells)
    v = _name_cache.get(k)
    if v is None:
        v = _name_cache[k] = NAME_OF[free(cells)]
    return v


def bbox(cells):
    xs = [c[0] for c in cells]
    ys = [c[1] for c in cells]
    return min(xs), min(ys), max(xs), max(ys)


def always_overhangs(cells):
    """True if, in all four turns, the shape resting on a flat floor leaves an
    empty cell under one of its own cells: it cannot be laid down cleanly."""
    for o in orientations(cells):
        s = set(o)
        bottom = max(y for _, y in o)
        if not any((x, yy) not in s for x, y in o for yy in range(y + 1, bottom + 1)):
            return False
    return True


# --------------------------------------------------------------- generators
# A generator is make(rng) -> next() returning a cell list with the pivot first.
def gen_current(rng):
    return lambda: grow(rng)


def gen_size_bag(rng):
    """Sizes come from a shuffled bag [3,3,4,4,5,5]; growth is unchanged."""
    bag = []

    def nxt():
        if not bag:
            bag.extend([3, 3, 4, 4, 5, 5])
            rng.shuffle(bag)
        return grow(rng, bag.pop())

    return nxt


def gen_reject2(rng):
    """Current growth, drawn again while the free shape equals either of the last two."""
    last = []

    def nxt():
        while True:
            c = grow(rng)
            nm = name(c)
            if nm not in last:
                break
        last.append(nm)
        del last[:-2]
        return c

    return nxt


def gen_uniform(rng):
    """Each of the 19 free shapes equally likely, random turn and mirror, random pivot cell."""

    def nxt():
        c = list(SHAPES[NAMES[rng.randrange(len(NAMES))]])
        if rng.randrange(2):
            c = mirror(c)
        for _ in range(rng.randrange(4)):
            c = turn(c)
        px, py = c[rng.randrange(len(c))]
        c = [(x - px, y - py) for x, y in c]
        c.sort(key=lambda p: p != (0, 0))
        return c

    return nxt


def gen_hybrid(rng):
    """Recommended: current growth; ONE redraw if the free shape equals either of
    the last two. A repeat stays possible, so nothing can be counted on."""
    last = []

    def nxt():
        c = grow(rng)
        if name(c) in last:
            c = grow(rng)
        last.append(name(c))
        del last[:-2]
        return c

    return nxt


GENERATORS = {
    "a current": gen_current,
    "b size-bag": gen_size_bag,
    "c reject-2": gen_reject2,
    "d uniform": gen_uniform,
    "e hybrid": gen_hybrid,
}


# ------------------------------------------------------------------- pivots
def recentre(cells):
    """Same shape, pivot moved to the cell nearest the centroid (ties: nearest
    the bounding-box centre, then first in generation order). Pivot stays first."""
    n = len(cells)
    gx = sum(c[0] for c in cells) / n
    gy = sum(c[1] for c in cells) / n
    x0, y0, x1, y1 = bbox(cells)
    bx, by = (x0 + x1) / 2, (y0 + y1) / 2
    px, py = min(
        cells,
        key=lambda c: (
            round((c[0] - gx) ** 2 + (c[1] - gy) ** 2, 9),
            round((c[0] - bx) ** 2 + (c[1] - by) ** 2, 9),
            cells.index(c),
        ),
    )
    out = [(x - px, y - py) for x, y in cells]
    out.sort(key=lambda p: p != (0, 0))
    return out


def table(rows, header):
    """Markdown table from a list of row lists."""
    out = ["| " + " | ".join(header) + " |", "|" + "|".join(" --- " for _ in header) + "|"]
    out += ["| " + " | ".join(str(c) for c in r) + " |" for r in rows]
    return "\n".join(out)
