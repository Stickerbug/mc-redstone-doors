"""Testing utilities for vertical 1-wide piston doors. Input on top of a stationary piston."""

from base import *


def rd(name="h5", quartz=True):
    p = Path("ref/" + name + ".txt")
    layer = None
    pal = {}
    d = {}
    for line in p.read_text().splitlines():
        if line.startswith("origin:"):
            dx, dy, dz = map(int, line.split()[1:])
        if line.startswith("layer "):
            layer = int(line.split()[1][:-1])
            z = dz
            continue
        if line.startswith("  "):
            if layer == None:
                a, b = line.split()
                v = b.removeprefix("minecraft:")
                pal[a] = Q if quartz and v == S else v
            else:
                for i, a in enumerate(line.strip()):
                    if a != ".":
                        d[dx + i, layer + dy, z] = pal[a]
                z += 1
    return d


def topinput(d, mode):
    if mode == 0:
        return d, lever(d)
    b = d.copy()
    x, y, z = lever(b)
    if mode in (1, 2, 3):
        b[x, y, z] = [S, Z4, Z0][mode - 1]
        b[x, y, z - 1] = "repeater[facing=north,delay=1,powered=false,locked=false]"
        b[x, y - 1, z - 1] = G
        b[x, y, z - 2] = S
        b[x, y, z - 3] = "lever[face=wall,facing=north,powered=false]"
        return b, (x, y, z - 3)
    if mode == 4:
        b[x, y, z] = S
        b[x, y + 1, z] = "lever[face=floor,facing=east,powered=true]"
        return b, (x, y + 1, z)
    raise ValueError(mode)


def view(f):
    return show(f, top=4, bot=-3)


def run(e, d, mode=0, n=2, pr=False, update=False, off=(0, 80, 0)):
    b, k = topinput(d, mode)
    a, c = edges(b)
    e.clear()
    e.set(shift(b, off))
    if update:
        neigh = {(x, y, 1): "glass" for x, y, z in b}
        e.set(shift(neigh, off), mode="update")
        e.set(shift({p: A for p in neigh}, off), mode="update")
    add = lambda p: tuple(i + j for i, j in zip(p, off))
    un = lambda f: shift(f, tuple(-v for v in off))
    a, c = add(a), add(c)
    e.step(70, idle=True)
    start = un(e.get(a, c))
    if pr:
        print(
            "start",
            view(start),
            sorted(set(b.items()) ^ set(start.items()))[:4],
            e.call("unsupported", **{"from": a, "to": c}),
        )
    prev = start
    ts = []
    for i in range(n):
        if e.use(add(k))["result"] != "lever":
            return "lever"
        r = e.step(130, idle=True, **({"record": {"from": a, "to": c}} if pr else {}))
        if not r["idle"]:
            return "busy"
        if pr:
            for t, frame in enumerate(r["frames"], 1):
                f = un(decode(r, frame))
                if view(f) != view(prev):
                    print(i, t, view(f), count(f))
                prev = f
        else:
            f = un(e.get(a, c))
        ts.append((count(f), r["ticked"], f == start))
        if e.call("status")["entities"]:
            return "drops"
    return ts
