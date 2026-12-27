"""Track block identities after a geometric route. No power or timing."""

import re
from packing import Problem, MOTORS, KEPT

D = {"u": (0, 1), "d": (0, -1), "r": (1, 0), "l": (-1, 0)}


def add(p, v):
    return (p[0] + v[0], p[1] + v[1])


def apply(t, path):
    p = Problem(t)
    h = {
        p.xy(i): (c, i)
        for i, c in enumerate(p.board.translate(str.maketrans("ejgh", "drul")))
        if c not in "xypo.,"
    }
    all0 = [h]
    log = []
    for a in path:
        x, y, k, op = re.fullmatch(r"(-?\d+),(-?\d+)([udlr])([~+\-])", a).groups()
        motor = int(x), int(y)
        assert h[motor][0].translate(str.maketrans("RWUD", "rlud")) == k, (
            motor,
            h[motor],
        )
        d = D[k]
        first = add(motor, d)
        near = add(first, d)
        movable = []
        if op == "-":
            assert first not in h and near in h
            movable = [near]
            d = (-d[0], -d[1])
        else:
            v = first
            while v in h:
                movable.append(v)
                v = add(v, d)
            if op == "~":
                movable = movable[1:]
        assert movable
        assert all(h[i][0] in MOTORS + KEPT + "#Q" for i in movable)
        z = {q: i for q, i in h.items() if q not in movable}
        for q in movable:
            assert add(q, d) not in z
            z[add(q, d)] = h[q]
        log.append([a, [[q, add(q, d), h[q]] for q in movable]])
        h = z
        all0.append(h)
    return all0, log


def show(layout, p):
    return "/".join(
        "".join(layout.get((x, y), (".", -1))[0] for x in range(p.x, p.x + p.w))
        for y in range(p.y, p.y - p.h, -1)
    )


def inspect(z, pr=False):
    t = z["tag"]
    h, trace = apply(t, z["outbound"] + z["back"])
    p = Problem(t)
    logs = [show(a, p) for a in h]
    a = len(z["outbound"])
    st = [logs[0], logs[a], logs[-1]]
    out = dict(
        tag=t,
        states=st,
        same_all=logs[-1] == logs[0],
        where={str(p.xy(v)): k for k, (c, v) in h[-1].items() if k != p.xy(v)},
        steps=trace,
    )
    if pr:
        print("start", logs[0])
        for i, x in enumerate(trace):
            print(i + 1, x[0], logs[i + 1])
        print("same", out["same_all"], out["where"])
    return out
