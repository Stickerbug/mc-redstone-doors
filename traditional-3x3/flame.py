from port49 import *


def gate49(
    c=False, lg=ou, wl="cobblestone_wall[up=true,east=tall]", g="long", variant=0
):
    d = cart(dir=lg, torch=wt("r", False), lo=False, hi=False, wall=wl)
    d[-2, 4, 0] = Z4
    d[3, 2, 0] = "obsidian"
    if g == "long":
        d[3, 4, 0] = ow
        d[4, 4, 0] = N
        d[3, 3, 0] = U
        d[4, 3, 0] = ou
        d[4, 2, 0] = Q
    elif g == "lag":
        d[3, 4, 0] = A
        d[4, 4, 0] = A
        d[3, 3, 0] = ow
        d[4, 3, 0] = L
        d[4, 2, 0] = ou
    elif g == "none":
        d = {p: u for p, u in d.items() if p[0] <= 2 or p[1] < 2}
    if c:
        for y in [0, 1]:
            if (3, y, 0) in d:
                del d[3, y, 0]
        del d[-1, 1, 0]
        d[1, 5, 0] = "lever[face=floor,facing=east,powered=true]"
        for x in range(3):
            for y in range(3):
                d[x, y, 0] = Q
            d.pop((x, -1, 0), None)
            d[x, 4, 0] = "sticky_piston[extended=true,facing=down]"
            d[x, 3, 0] = "piston_head[type=sticky,facing=down]"
    return {p: s for p, s in d.items() if s != A}


def ftrial(e, d, pr=1, off=(0, 80, 0), delay=0):
    m = shift(d, off)
    s = init(e, m)
    a, b = edges(m)
    e.step(delay) if delay else None
    e.use(lever(m))
    fs = e.trace(a, b, ticks=201)
    rev = lambda h: shift(h, tuple(-i for i in off))
    frames = [rev(s)] + [rev(f) for f in fs]
    if pr:
        last = ""
        for j, r in enumerate(frames):
            t = show(r, top=2 if pr == 1 else 4, bot=-2)
            if last != t and (pr != 3 or j % 2):
                print(j, t)
            last = t
        print(
            "idle?",
            len(fs),
            count(frames[-1]),
            "entities",
            e.call("status")["entities"],
        )
    return frames
