"""Run all controls of a 7 by 7 template, no auxiliary power after assembly."""

import portstock as ps
from portstock import *
from pathlib import Path

keymap = {
    ".": A,
    "Q": Q,
    "s": Z4,
    "N": N,
    "L": L,
    "T": T,
    "H": "hopper",
    "I": "obsidian",
    "F": "dropper",
    "J": "crafter",
    "P": "iron_bars",
    "G": "glass",
    "c": "waxed_copper_bulb",
    "t": RT,
    "X": "redstone_torch[lit=false]",
    "b": wt("l"),
    "a": wt("r"),
    "Z": wt("l", False),
    "A": wt("r", False),
    "w": Z0,
    "p": "light_weighted_pressure_plate",
    "h": "heavy_weighted_pressure_plate",
    "o": "oak_pressure_plate",
    "i": "stone_pressure_plate",
    "S": "sculk_sensor",
    "C": "calibrated_sculk_sensor",
    "B": B,
    "g": "oak_fence_gate",
    "z": "iron_trapdoor",
    "m": "scaffolding",
}
keymap.update(zip("udrl^v<>", [U, D, E, W, ou, od, ow, oe]))
keymap.update({i: f("piston", k) for i, k in zip("UDRW", "udrl")})
slots = ((3, 4), (4, 4), (3, 3), (4, 3), (3, 2), (4, 2))


def scgate(v, closed=False):
    if callable(v):
        return v(closed)
    h = gate49(c=closed, g="none")
    for (x, y), i in zip(slots, v):
        if i == ".":
            continue
        h[x, y, 0] = keymap[i]
    return h


def stat(
    s,
    keys,
    tests=(
        ("R", 4, 1, "sticky_piston[extended=true]"),
        ("W", 3, 3, "light_weighted_pressure_plate[power=0]"),
        ("L", 3, 4, "redstone_lamp[lit=true]"),
        ("Y", -2, -2, "piston[extended=true]"),
        ("Z", 4, -2, "piston[extended=true]"),
    ),
):
    out = defaultdict(set)
    f = s.commands(
        *[
            f"execute if block {pt(k, x, y)} {v} run say TT_{k}_{t}"
            for k in keys
            for t, x, y, v in tests
        ]
    )
    for l in f:
        if "TT_" in l:
            r, k = l.split("TT_")[-1].strip().split("_")
            out[int(r)].add(k)
    return out


def series(s, inds, n=55, tests=None):
    data = defaultdict(list)
    for t in range(1, n + 1):
        s.step(1)
        a = stat(s, inds, *([] if tests == None else [tests]))
        for i in inds:
            data[i].append(a[i])
    return {
        i: {
            k: [
                j + 1
                for j, v in enumerate(h)
                if ((k in v) != (j > 0 and k in h[j - 1]))
            ]
            for k in set().union(*h)
        }
        for i, h in data.items()
    }


def prepare(s, variants, pr=True):
    inds = list(range(len(variants)))
    op = [scgate(v, False) for v in variants]
    cl = [scgate(v, True) for v in variants]
    s.step(8)
    for j in sorted(set(i // 18 for i in inds)):
        s.commands(f"fill -14 {77 + j * 11} -13 15 {87 + j * 11} 11 air")
    place(s, inds, op)
    s.step(95)
    place(s, inds, op, False)
    s.step(108)
    a = verify(s, inds, op)
    reset = [i for i in inds if (-1, -2) in a.get(i, set())]
    if reset:
        s.commands(*[setat(i, (-2, -2, 1), B) for i in reset])
        s.step(2)
        s.commands(*[setat(i, (-2, -2, 1), A) for i in reset])
        s.step(18)
        s.commands(
            *[
                setat(i, (x, y, 0), st)
                for i in reset
                for x in [0, 1, 2]
                for y, st in [(0, A), (-1, Q)]
            ]
        )
        s.step(28)
    a = verify(s, inds, op)
    for j in range(2):
        if not a:
            break
        cmds = []
        for i, mis in a.items():
            for x, y in sorted(mis):
                if 0 <= y <= 1 and 0 <= x <= 3 or y == -1 and 0 <= x <= 2:
                    cmds.append(setat(i, (x, y, 0), op[i].get((x, y, 0), A)))
        if not cmds:
            break
        s.commands(*cmds)
        s.step(88)
        a = verify(s, inds, op)
    if a:
        # Normalize only the initial state, do not touch a running mechanism.
        for i in a:
            if pr:
                print("setup mismatch", i, variants[i], sorted(a[i]), flush=True)
    inds = [i for i in inds if i not in a]
    return inds, op, cl


def run(s, variants, ncycles=3, pr=False):
    inds, op, cl = prepare(s, variants)
    print("ready", inds, flush=True)
    for j in range(ncycles * 2):
        if not inds:
            break
        target = op if j % 2 else cl
        s.commands(*[setat(i, (1, 5, 0), target[i][1, 5, 0]) for i in inds])
        if pr and j < 2:
            seq = series(
                s,
                inds,
                n=34,
                tests=(
                    ("R", 4, 1, "sticky_piston[extended=true]"),
                    ("A", 4, 0, "observer[powered=true]"),
                    ("K", -1, 1, "sticky_piston[extended=true]"),
                ),
            )
            for k in inds:
                print("seq", k, variants[k], seq[k], flush=True)
            s.step(70)
        else:
            s.step(104)
        a = verify(s, inds, target)
        for i in a:
            print("failed", j, i, variants[i], sorted(a[i]), flush=True)
        inds = [i for i in inds if i not in a]
        print("pass", j, inds, flush=True)
    return inds


if __name__ == "__main__":
    v = sys.argv[1] if len(sys.argv) > 1 else "1.21.1"
    tests = sys.argv[2:] or [
        "..<LI^",
        "<L.^I.",
        "<L.^IQ",
        "<N.^IQ",
        "..<<I^",
        "<L<^IQ",
        "<Nu^IQ",
        "<F.^I^",
        "..sLI^",
        "<L.LI^",
    ]
    s = Stock(v)
    try:
        run(s, tests, pr=True)
    finally:
        s.close()
