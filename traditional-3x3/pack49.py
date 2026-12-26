from base import *


def cart(
    wall="cobblestone_wall[up=true,east=low]",
    rev=False,
    dir=ou,
    obs=ou,
    late=ou,
    torch=wt("r"),
    b0=ow,
    b1=oe,
    sp=False,
    lo=True,
    hi=True,
):
    d = layout(
        {
            4: [None, S, D, D, D, L, ow],
            3: [L, torch, Q, Q, Q, None, ou],
            2: [dir, D, None, None, None, (U if not rev else D), None],
            1: [E, Q, None, None, None, Q, W],
            0: [wall, E, None, None, None, Q, obs],
            -1: [late, F, Q, Q, Q, U, S],
            -2: [
                E if lo else f("piston", "r"),
                None,
                b0,
                U,
                U,
                b1,
                W if hi else f("piston", "l"),
            ],
        }
    )
    d[1, 5, 0] = "lever[face=floor,facing=east,powered=false]"
    return d


def bot(a=ow, b=oe, lo=True, hi=True):
    return {
        p: s
        for p, s in cart(b0=a, b1=b, lo=lo, hi=hi).items()
        if p[1] == -2 or p[1] == -1 and p[0] not in [-2, 4]
    }


def poke(e, h, seq, base=(0, 72, 0), pr=1, tmin=-2, tmax=1):
    c = shift(h, base)
    e.clear()
    e.set(c)
    a, b = (
        tuple(u + v for u, v in zip((-3, -3, 0), base)),
        tuple(u + v for u, v in zip((5, 6, 0), base)),
    )
    rev = lambda f: shift(f, tuple(-u for u in base))
    f = rev(e.get(a, b))
    log = []
    cur = 0
    view = lambda m: show(m, -2, 4, tmax, tmin)
    if pr:
        print(f"{cur:2}", view(f))
    for dur, commands in seq:
        if commands:
            e.set(
                shift(
                    {
                        (x, y, 1 if len(r) == 0 else r[0]): B if sign else A
                        for sign, x, y, *r in commands
                    },
                    base,
                ),
                mode="update",
            )
        z = e.step(dur, record={"from": a, "to": b})
        for r in z["frames"]:
            ff = rev(decode(z, r))
            cur += 1
            log.append(ff)
            if pr and view(ff) != view(f):
                print(f"{cur:2}", view(ff))
            f = ff
    return log


def shuttle(n=2, wait=12, x=4):
    return [
        (t, [(s, u, -2)])
        for k in range(n)
        for u in [x, 2 - x]
        for t, s in [(2, 1), (wait - 2, 0)]
    ]
