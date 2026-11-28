#!/usr/bin/env python3
"""theme_punk: an alternative gameplay loop in 8-bit retro punk.

Same harmonic world (compose.CHORDS), the same 3 + 4 + 5 cells per 12-pulse bar and the same
motif as theme(), played by a chip band driven hard: pulse leads of two widths, square power
chords (root + fifth + octave) chugging eighths, a triangle bass on every pulse, and noise drums
with a crash on each section change. Run `python3 audio/punk.py`; deterministic (fixed seed).
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from compose import BAR, BLOCK, CHORDS, M1, M2, MELODY, OUT, RATE, Score, midi, parse  # noqa: E402
import compose  # noqa: E402

# The form, 40 bars. The loop must be a whole number of 4096-frame blocks, so the tempo is the
# one nearest to 336 pulses a minute (168 crotchets) at which 40 bars last exactly N blocks.
FORM = [
    ("I",  ["Dm9", "Dm9", "Fmaj7", "G"]),
    ("A",  ["Dm9", "Dm9", "Fmaj7", "G", "Dm9", "Dm9", "Am7", "G"]),
    ("B",  ["Bbmaj7", "C", "Am7", "Bbmaj7", "Ebmaj7", "A"]),
    ("A2", ["Dm9", "Fmaj7", "G", "Dm9", "Am7", "G", "Dm9", "A"]),
    ("BR", ["Dm9", "Bbmaj7", "Gm6", "A"]),
    ("C",  ["Dm9", "Fmaj7", "C/E", "G", "Bbmaj7", "A", "Dm9", "A"]),
    ("T",  ["Bbmaj7", "A"]),
]
BARS = sum(len(c) for _, c in FORM)
BLOCKS = round(BARS * BAR * 60 / 336 * RATE / BLOCK)
TEMPO = BARS * BAR * 60 * RATE / (BLOCKS * BLOCK)
MS = TEMPO / 60000.0
compose.MS = MS  # Score.note reads the module's millisecond for its timing spread

SEED = int(sys.argv[1]) if len(sys.argv) > 1 else 24  # the decoder pads some encodes; this one decodes to whole blocks
MASTER_TRIM = -8.7  # dB: set on the render so the median loudness matches the theme's

MEL = {
    "A": [None, None, None, None, M1, M2,
          "E4:1 B4:1 A4:1  G4:2 F4:1 E4:1  D4:1 E4:4",
          "D4:1 B4:1 A4:1  G4:2 A4:1 B4:1  D5:5"],
    "B": MELODY["B"],
    "A2": MELODY["A2"] + [M1, "A4:1 E5:1 D5:1  C#5:2 D5:1 E5:1  E5:5"],
    "BR": ["D4:2 A4:2 G4:2 F4:4 E4:2", "D4:2 C4:2 D4:8", None, None],
    "C": MELODY["C"] + ["D5:1 A5:1 G5:1  F5:2 E5:1 D5:1  C5:1 D5:4",
                        "E5:1 A5:1 G5:1  F5:2 E5:1 D5:1  C#5:1 E5:4"],
    "I": [None] * 4, "T": [None, None],
}

INSTS = f"""master gain={MASTER_TRIM}
aux space reverb preset=room gain=-6
inst lead synth gain=-14 pan=0.1 wave=pulse pw=0.25 drive=0.55 filter=lp cutoff=3800 res=0.15 keytrack=0.3 attack=0.002 decay=0.12 sustain=0.7 release=0.05 send=space:-14
inst lead2 synth gain=-20 pan=-0.25 wave=pulse pw=0.125 drive=0.4 filter=lp cutoff=4500 keytrack=0.3 attack=0.002 decay=0.1 sustain=0.6 release=0.04 send=space:-14
inst gtr synth gain=-21 wave=pulse pw=0.5 stack=2 detune=8 spread=0.6 drive=0.85 filter=lp cutoff=1700 res=0.25 keytrack=0.2 fenv=1.5 fattack=0.001 fdecay=0.06 fsustain=0.3 attack=0.001 decay=0.09 sustain=0.45 release=0.03
inst arp synth gain=-24 pan=-0.3 wave=pulse pw=0.125 filter=hp cutoff=600 attack=0.001 decay=0.07 sustain=0 release=0.04 send=space:-12
inst bass synth gain=-6 wave=triangle drive=0.3 filter=lp cutoff=900 keytrack=0.2 attack=0.001 decay=0.1 sustain=0.8 release=0.03
inst kick synth gain=-7 wave=sine pitchenv=20 pitchtime=0.03 drive=0.5 attack=0.0005 decay=0.13 sustain=0 release=0.03
inst snare synth gain=4 wave=noise filter=bp cutoff=2200 res=0.2 keytrack=0 drive=0.4 attack=0.0005 decay=0.09 sustain=0 release=0.05 send=space:-12
inst hat synth gain=-4 pan=0.2 wave=noise filter=hp cutoff=8000 keytrack=0 attack=0.0003 decay=0.025 sustain=0 release=0.015
inst crash synth gain=-5 wave=noise filter=hp cutoff=4500 res=0.1 keytrack=0 attack=0.001 decay=1.4 sustain=0 release=0.8 send=space:-10
"""


def build():
    s = Score(SEED)
    note = s.note
    bars = [(sec, i, ch) for sec, chords in FORM for i, ch in enumerate(chords)]
    starts = {n for n, (sec, i, _) in enumerate(bars) if i == 0}
    for n, (sec, i, ch) in enumerate(bars):
        t0 = n * BAR
        low, mid, high, (bass,), _ = (x.split() for x in CHORDS[ch])
        root = midi(bass)
        root = root + 12 if root < midi("C2") else root
        loud = sec in ("A2", "C")
        quiet = sec in ("I", "BR") and not (sec == "I" and i >= 2)

        # crash on every section change (and the loop top)
        if n in starts:
            note(t0, 3, "crash", 60, 112 if sec != "BR" else 80, wobble=2)

        # drums: kick on the first pulse of each cell, snare on the third, hats on every pulse
        if not (sec == "BR" and i < 2):
            kicks = (0, 3, 7, 10) if loud else (0, 3, 7)
            for k in kicks:
                note(t0 + k, 0.2, "kick", 40, 112 if k == 0 else 98, wobble=3)
            for k in (2, 5, 9, 11) if sec != "I" or i >= 2 else (5, 11):
                note(t0 + k, 0.2, "snare", 60, 104 if k in (5, 11) else 88, wobble=5)
        for k in range(BAR):
            if quiet and k % 2:
                continue
            note(t0 + k, 0.1, "hat", 60, (92 if k in (0, 3, 7) else 64), wobble=6)

        # the low cell as power chords: root + fifth + octave, chugging eighths
        if not (sec == "BR" and i < 2) and not (sec == "I" and i < 2):
            pr = midi(low[0]) + (12 if midi(low[0]) < midi("E2") else 0)
            for k in range(BAR):
                accent = k in (0, 3, 7)
                v = 104 if accent else 76
                d = 0.9 if accent else 0.45
                for iv in (0, 7, 12):
                    note(t0 + k, d, "gtr", pr + iv, v, loose_ms=3, wobble=4)

        # triangle bass: relentless eighths, octave on the cell starts in the loud sections
        if not (sec == "I" and i < 1):
            for k in range(BAR):
                p = root + (12 if loud and k in (3, 7) else 0)
                if sec == "BR" and i < 2 and k % 3:
                    continue
                note(t0 + k, 0.85, "bass", p, 100 if k in (0, 3, 7) else 84, wobble=3)

        # the middle and high cells as chip arpeggios
        if sec in ("B", "A2", "C", "BR"):
            for k, p in enumerate(mid):
                note(t0 + 3 + k, 0.4, "arp", midi(p) + 12, 80, wobble=4)
        if sec in ("A2", "C") or (sec == "BR" and i < 2):
            for k, p in enumerate(high):
                note(t0 + 7 + k, 0.4, "arp", p, 76, wobble=4)

        # melody: the motif on the 25% pulse, doubled a fifth/octave up on the thin pulse in C
        line = MEL[sec][i]
        if line:
            for at, dur, p in parse(line):
                note(t0 + at, dur * 0.85, "lead", p if sec != "BR" else midi(p) + 12, 100, loose_ms=4)
                if sec == "C":
                    note(t0 + at, dur * 0.85, "lead2", midi(p) + 12, 82, loose_ms=4)
                elif sec == "A2":
                    note(t0 + at, dur * 0.85, "lead2", midi(p) + 7, 76, loose_ms=4)

    # fills: a snare roll into B, C and the loop top
    for n in (11, 33, 39):
        for k in range(8, 12):
            for h in (0, 0.5):
                note(n * BAR + k + h, 0.1, "snare", 60, 70 + 8 * (k - 8), wobble=4)
    length = BARS * BAR
    head = (f"score 1\ntitle Polyfall: theme (8-bit punk)\n"
            f"# Generated by audio/punk.py. Do not edit: change punk.py.\n"
            f"tempo 0 {TEMPO}\nlength {length}\nloop on\nseed 23\n")
    (OUT / "theme_punk.score").write_text(head + INSTS + s.text())
    return length


if __name__ == "__main__":
    beats = build()
    print(f"theme_punk: {BARS} bars, {beats} beats, tempo {TEMPO:.4f}, "
          f"{beats / TEMPO * 60:.2f} s, {BLOCKS} blocks, {BLOCKS * BLOCK} frames")
