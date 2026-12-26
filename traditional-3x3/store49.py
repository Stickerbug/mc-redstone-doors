from pack49 import *


def bay(closed=False, top=True):
    m = layout(
        {
            4: [A, A, D, D, D, A, A],
            3: [Z, oe, Q, Q, Q, ow, N],
            2: [Q, Q, A, A, A, Q, ou],
            1: [E, Q, A, A, A, Q, W],
            0: [E, Q, A, A, A, Q, W],
            -1: [A, E, U, Q, Q, oe, f("piston", "l")],
            -2: [A, A, A, U, A, A, A],
        }
    )
    m[1, 5, 0] = "lever[face=floor,facing=east,powered=false]"
    if closed:
        for x, y, _ in opening:
            if y != 2:
                m[x, y, 0] = Q
        for x in (-1, 3):
            for y in (0, 1):
                del m[x, y, 0]
        del m[1, -1, 0]
        del m[3, -1, 0]
        m[2, -1, 0] = oe
        m[1, 5, 0] = "lever[face=floor,facing=east,powered=true]"
        for x in range(3):
            m[x, 2, 0] = Q
            m[x, 3, 0] = "piston_head[type=sticky,facing=down]"
            m[x, 4, 0] = "sticky_piston[extended=true,facing=down]"
    if not top:
        m = {p: s for p, s in m.items() if p[1] < 0 or (p[0] == 1 and p[1] <= 1)}
    return m


def stor(seq):
    names = {"H": (4, -1), "C": (1, -2), "E": (-1, -1)}
    return [
        (k, [(int(i % 2 == 0), *names[x])])
        for x, *dur in seq
        for i, k in enumerate(dur)
    ]


def seqq(t=11):
    return stor(
        [("C", 2, 4), ("H", 2, 6), ("C", 2, 5), ("C", 2, 5), ("E", t, 4), ("C", 2, 6)]
    )


def auto49(
    a=ou, b=Q, d=wt("r"), l=ow, r="iron_bars[west=true]", f0=ow, g=Q, closed=False
):
    m = bay(closed)
    m[-2, -1, 0] = a
    for x, u in zip((-2, -1, 0, 2, 3, 4), (b, d, l, r, f0, g)):
        if u and u != A:
            m[x, -2, 0] = u
    return m


def r49(e, h, n=2, pr=True):
    a, b = edges(h)
    k = lever(h)
    start = init(e, h)

    def image(f):
        return show(f, top=0, bot=-2)

    if pr:
        print("st", image(start))
    log = []
    for i in range(n):
        e.use(k)
        frames = e.trace(a, b)
        for j, v in enumerate(frames):
            if pr and (j == 0 or image(frames[j - 1]) != image(v)):
                print(j + 1, image(v))
        f = frames[-1]
        log.append((len(frames), count(f), f == start))
    if pr:
        print(log)
    return log
