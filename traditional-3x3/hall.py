from base import *
from inputs import topinput


def hall(d, zmax=5, wall=Q):
    return {
        (x, y, z): wall
        for x in range(-1, 4)
        for y in range(-1, 4)
        for z in range(-zmax, zmax + 1)
        if z != 0 and (x in (-1, 3) or y in (-1, 3))
    }


def floor_test(e, d, n=4, mode=0, wall=Q):
    h, k = topinput(d, mode)
    l = (0, 80, 0)
    tr = lambda p: tuple(i + j for i, j in zip(l, p))
    outside = shift(hall(d, 5, wall), l)
    m = shift(h, l)
    assert not outside.keys() & m.keys()
    e.clear()
    e.set(m)
    e.set(outside, mode="update")
    e.step(60, idle=True)
    lo, hi = tr((-4, -5, -6)), tr((6, 8, 6))
    ref = e.get(lo, hi)
    assert ref == {**m, **outside}, list(ref.items() ^ {**m, **outside}.items())[:6]
    states = []
    closed = None
    for j in range(n * 2):
        assert e.use(tr(k))["result"] == "lever"
        r = e.step(120, idle=True, record={"from": lo, "to": hi})
        assert r["idle"] and not e.call("status")["entities"]
        frames = [decode(r, f) for f in r["frames"]]
        for f in frames:
            assert all(f.get(p) == v for p, v in outside.items())
        goal = lambda f: all(
            f.get(tr((x, y, z)), A) == (Q if j % 2 == 0 and z == 0 else A)
            for x, y, _ in opening
            for z in range(-5, 6)
        )
        settled = 1 + max([0] + [t for t, f in enumerate(frames, 1) if not goal(f)])
        f = frames[-1]
        assert goal(f)
        if j % 2:
            assert f == ref
        elif closed == None:
            closed = f
        else:
            assert closed == f
        states.append(
            dict(
                action="open" if j % 2 else "close",
                first_permanent_gt=settled,
                idle_gt=r["ticked"],
            )
        )
    return dict(
        input="repeater" if mode else "lever",
        wall=wall,
        checked_wall=len(outside),
        timeline=states,
    )


def test(e, d):
    return [floor_test(e, d, mode=m, wall=w) for w in (Q, "obsidian") for m in (0, 1)]
