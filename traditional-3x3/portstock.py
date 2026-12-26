"""Cross-check hard-wired left half and the shuttle, driving only the temporary R test port."""

from retro import *


def printed(d):
    return show(d, lo=-2, hi=4, top=4, bot=-2)


def gate(v, closed=False):
    d = gate49(c=closed, g="none")
    d[3, 2, 0] = "obsidian"
    if v == "note":
        d[-2, 3, 0] = N
    if v == "air":
        d.pop((3, 2, 0))
    return d


def coord(i):
    return (-10 + 10 * (i % 3), 11 * (i // 18), -11 + 4 * ((i // 3) % 6))


def pt(i, x, y, z=0):
    a, b, c = coord(i)
    return pos((x + a, y + b, z + c))


def setat(i, p, v):
    return "setblock " + pt(i, *p) + " " + v


def place(s, inds, dic, init=True):
    li = list(inds)
    for j in range(0, len(li), 16):
        cmds = []
        for i in li[j : j + 16]:
            d = dic[i]

            def first(p):
                x, y, z = p
                return (x <= 2 and (y >= 1 or x == -1 and y in [0, -1])) or p == (
                    3,
                    2,
                    0,
                )

            if init:
                for p, v in d.items():
                    if p == (-1, 1, 0):
                        cmds.append(setat(i, p, "obsidian"))
                    elif first(p) and (p not in [(-1, 0, 0), (-2, 1, 0)]):
                        cmds.append(setat(i, p, v))
            else:
                for p in [(-1, -2, 0), *opening]:
                    if p not in d:
                        cmds.append(setat(i, p, A))
                cmds.append(setat(i, (-1, 1, 0), Q))
                cmds.append(setat(i, (-1, 0, 0), E))
                cmds.append(setat(i, (-2, 1, 0), E))
                for p, v in sorted(
                    d.items(), key=lambda t: t[1].startswith("observer")
                ):
                    if not first(p):
                        cmds.append(setat(i, p, v))
        s.commands(*cmds)


def verify(s, inds, dic):
    failures = defaultdict(set)
    li = list(inds)
    for j in range(0, len(li), 14):
        cmds = []
        for i in li[j : j + 14]:
            for y in range(-2, 6):
                for x in range(-2, 5):
                    p = (x, y, 0)
                    cmds.append(
                        f"execute unless block {pt(i, x, y)} {dic[i].get(p, A)} run say DIFF_{i}_{x}_{y}"
                    )
        for line in s.commands(*cmds):
            if "DIFF_" in line:
                i, x, y = map(int, line.split("DIFF_")[-1].strip().split("_"))
                failures[i].add((x, y))
    return failures


def action(s, inds, dic, plans, ct, trace=False):
    actions = defaultdict(list)
    for i in inds:
        actions[1].append(setat(i, (1, 5, 0), dic[i][1, 5, 0]))
        for elt in plans[i]:
            t, td = elt if isinstance(elt, tuple) else (elt, elt + 2)
            actions[t].append(setat(i, (4, 1, 1), B))
            actions[td].append(setat(i, (4, 1, 1), A))
    times = sorted(actions)
    if trace:
        times = list(range(1, 57))
    tracepoints = defaultdict(dict)
    order = []
    marker = {
        "sticky_piston[extended=true]": "x",
        "piston[extended=true]": "P",
        "moving_piston": "*",
        "piston_head": "+",
        "quartz_block": "Q",
        "observer[powered=true]": "!",
    }
    for j, t in enumerate(times):
        if actions[t]:
            s.commands(*actions[t])
        s.step(1 if trace else (times[j + 1] if j + 1 < len(times) else 88) - t)
        if trace:
            cmds = []
            for a in trace:
                for x, y in [
                    (-2, 1),
                    (-1, 1),
                    (0, 1),
                    (1, 1),
                    (2, 1),
                    (3, 1),
                    (4, 1),
                    (-2, 0),
                    (-1, 0),
                    (0, 0),
                    (1, 0),
                    (2, 0),
                    (3, 0),
                    (4, 0),
                    (-2, -1),
                    (-1, -1),
                    (0, -1),
                    (1, -1),
                    (2, -1),
                    (3, -1),
                    (4, -1),
                    (-2, -2),
                    (-1, -2),
                    (0, -2),
                    (1, -2),
                    (2, -2),
                    (3, -2),
                    (4, -2),
                    (-1, 2),
                ]:
                    for v, k in marker.items():
                        cmds.append(
                            f"execute if block {pt(a, x, y)} {v} run say PT_{a}_{x}_{y}_{k}"
                        )
            for l in s.commands(*cmds):
                if "PT_" in l:
                    i, x, y, k = l.split("PT_")[-1].strip().split("_")
                    tracepoints[int(i)][int(x), int(y)] = k
            for a in trace:
                v = tracepoints[a]
                print(
                    f"{a} {ct:1}/{t:02}",
                    v.get((-1, 2), "."),
                    " ".join(
                        "".join(v.get((x, y), ".") for x in range(-2, 5))
                        for y in range(1, -3, -1)
                    ),
                    flush=True,
                )
            tracepoints.clear()
    if trace:
        s.step(32)


def trial(s, profiles, cycles=2, trace=()):
    inds = list(range(len(profiles)))
    op = [gate(v, False) for v, r in profiles]
    cl = [gate(v, True) for v, r in profiles]
    s.step(10)
    for j in sorted(set(i // 18 for i in inds)):
        s.commands(f"fill -14 {78 + j * 11} -13 15 {86 + j * 11} 11 air")
    place(s, inds, op)
    s.step(93)
    place(s, inds, op, False)
    s.step(94)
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
    if a:
        for i in list(a)[:2]:
            cand = {
                A,
                Q,
                "sticky_piston",
                "piston",
                "observer",
                "cobblestone_wall",
                "piston_head",
                "moving_piston",
                "furnace",
                ow,
                oe,
                ou,
                "redstone_wire",
            }
            print(
                "Probe",
                i,
                [
                    l.split("SEE_")[-1]
                    for l in s.commands(
                        *[
                            f"execute if block {pt(i, x, y)} {b} run say SEE_{x}_{y}_{b}"
                            for x, y in a[i]
                            for b in cand
                        ]
                    )
                    if "SEE_" in l
                ],
                flush=True,
            )
    for i in a:
        print("setup error", i, profiles[i], sorted(a[i]), flush=True)
    inds = [i for i in inds if i not in a]
    print("ready", len(inds), flush=True)
    for j in range(cycles * 2):
        if not inds:
            break
        goal = cl if j % 2 == 0 else op
        plans = [r if type(r[0]) in (int, tuple) else r[j % 2] for v, r in profiles]
        action(s, inds, goal, plans, j, trace)
        a = verify(s, inds, goal)
        for i in a:
            print("FAIL", j, i, profiles[i], sorted(a[i]), flush=True)
        inds = [i for i in inds if i not in a]
        print("pass", j, len(inds), inds[:60], flush=True)
    print("success", [(i, profiles[i]) for i in inds], flush=True)
    return inds


if __name__ == "__main__":
    v = sys.argv[1] if len(sys.argv) > 1 else "1.21.1"
    combos = [
        [5, 12],
        [6, 14],
        [7, 19],
        [6, 18],
        [6, 26],
        [3, 11],
        [5, 13],
        [7, 15],
        [3, 7, 11, 25],
        [5, 9, 16, 30],
        [3, 9],
        [5, 11],
        [3, 7, 11, 15],
        [5, 9, 13, 17],
        [3, 7, 11, 19],
        [5, 9, 13, 21],
        [3, 7, 11, 23],
        [3, 7, 11, 21],
        [5, 9, 13, 27],
        [7, 11, 15, 29],
        [9, 15],
    ]
    if len(sys.argv) > 2:
        combos = [list(map(int, t.split(","))) for t in sys.argv[2:]]
    s = Stock(v)
    try:
        trial(
            s,
            [("original", r) for r in combos],
            2,
            trace=[0] if len(combos) < 3 else [],
        )
    finally:
        s.close()
