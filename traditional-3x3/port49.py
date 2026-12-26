from store49 import *


def ch49(x=None, upper=False):
    d = bot(lo=False, hi=False)
    d.update(
        layout(
            {
                1: [None, None, None, None, None, Q, W],
                0: [None, None, None, None, None, Q, ou],
                -1: [ou, F, None, None, None, U, Q],
            }
        )
    )
    if x:
        for pos, v in x.items():
            if v:
                d[(*pos, 0)] = v
            else:
                d.pop((*pos, 0), None)
    return d


def nsport(r, l=(), post=15):
    return [
        (
            1,
            [
                (k, u, y)
                for u, y, p in [(4, 1, r), (-2, -2, l)]
                for k in [0, 1]
                if j - 2 + 2 * k in p
            ],
        )
        for j in range(max([*l, *r, 0]) + post)
    ]


def portjudge(e, r, l=(), pr=0):
    a = ch49()
    f = poke(e, a, nsport(r, l) * 2, pr=pr)
    return (show(f[len(f) // 2 - 1], top=1, bot=-2), show(f[-1], top=1, bot=-2))


def exit49(r=[0, 6], left=[20, 24], k=4, dur=6, off=8, pr=False, bottom=True):
    a = ch49({(3, 1): None, (3, 0): None})
    for x in range(3):
        a[x, 1, 0] = Q
        if bottom:
            a[x, 0, 0] = Q
            del a[x, -1, 0]
    a[-1, 1, 0] = E
    times = nsport([v + off for v in r], [v + off for v in left], post=18)
    for y, t in ((1, k), (0, k + dur)):
        times[t + off][1].append((y, -1, 1))
    return a, times


def exshow(e, *a, **kw):
    h, t = exit49(*a, **kw)
    f = poke(e, h, t, pr=kw.get("pr", False))[-1]
    return show(f, top=1, bot=-2)
