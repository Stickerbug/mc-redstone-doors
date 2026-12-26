"""Rotation, translation, doubled input and save/load checks on the 26.3 server engine."""

from verify import *
import sys


def transform(p, turn, off):
    x, y, z = p
    for j in range(turn):
        x, z = -z, x
    return x + off[0], y + off[1], z + off[2]


def one(e, d, turn, off, rep=False, count=2, reload=False):
    from inputs import topinput

    b, key = topinput(d, int(rep))
    pos = lambda p: transform(p, turn, off)
    rotated = e.call("rotate", turns=turn, states=list(b.values()))["states"]
    live = dict(zip(map(pos, b), [s.removeprefix("minecraft:") for s in rotated]))
    e.clear()
    e.set(live)
    a, h, *_ = bounds(set(live) | set(map(pos, opening)))
    a = tuple(i - 2 for i in a)
    h = tuple(i + 2 for i in h)
    e.step(7)
    orig = e.get(a, h)
    if orig != live:
        return "setup"
    if e.call("unsupported", **{"from": a, "to": h})["positions"]:
        return "unsupported"
    ref = None
    for i in range(count * 2):
        if reload and i in (1, 2):
            e.call("reload")
            e.step(8)
        if e.use(pos(key))["result"] != "lever":
            return "input"
        r = e.step(120, idle=True)
        if not r["idle"]:
            return "not idle"
        e.step((i * 3 + turn) % 7 + 2)
        data = e.get(a, h)
        if e.call("status")["entities"]:
            return "drops"
        if i % 2 == 0:
            if any(data.get(pos(p)) != "quartz_block" for p in opening):
                return "closed frame"
            if any(pos((x, y, z)) in data for x, y, _ in opening for z in [-1, -2]):
                return "front"
            if ref is not None and data != ref:
                return "changed closed state"
            ref = data
        else:
            if any(pos((x, y, z)) in data for x, y, _ in opening for z in range(-2, 4)):
                return "open tunnel"
            if data != orig:
                return "reset"
    return "pass"


def suite(e, d, offsets):
    rows = []
    for turn in range(4):
        for rep in [False, True]:
            for o, off in enumerate(offsets):
                err = one(e, d, turn, off, rep, 2, o == 0)
                rows.append(
                    dict(
                        rotation=90 * turn,
                        input="repeater" if rep else "lever",
                        offset=off,
                        result=err,
                        reload=o == 0,
                    )
                )
    return dict(
        tests=len(rows),
        cycles_each=2,
        passed=sum(r["result"] == "pass" for r in rows),
        rows=rows,
    )


if __name__ == "__main__":
    e = Engine()
    for arg in sys.argv[1:]:
        f = Path(arg)
        result = suite(
            e,
            load(f),
            [
                (0, 0, 0),
                (1, 64, 0),
                (-3, 85, 2),
                (4, -12, -1),
                (-5, 78, -5),
                (6, 170, 4),
                (-1, 54, 3),
                (3, 83, -4),
            ],
        )
        atomic(f.with_suffix(".matrix.json"), result)
        print(
            arg,
            result["passed"],
            result["tests"],
            [k for k in result["rows"] if k["result"] != "pass"][:3],
            flush=True,
        )
    e.close()
