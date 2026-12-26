from verify import *
from matrix import one, suite, transform
from collections import Counter, defaultdict
from itertools import product
import time, sys

P = "sticky_piston"
sdir = {"d": "down", "u": "up", "r": "east", "l": "west", "f": "north", "b": "south"}


def f(b, d):
    return b + "[facing=" + sdir[d] + "]"


D, U, E, W = [f(P, x) for x in "durl"]
od, ou, oe, ow, of, ob = [f("observer", x) for x in "durlfb"]
N = "note_block"
T = "target"
Q = "quartz_block"
A = "air"
S = "stone"
G = "glass"
F = "furnace"
B = "redstone_block"
L = "redstone_lamp"
LL = "lever[face=wall,facing=north]"
Z = "redstone_wire[east=side,west=side]"
Z0 = "redstone_wire"
Z4 = "redstone_wire[east=side,west=side,north=side,south=side]"
RT = "redstone_torch"
SL = "smooth_stone_slab[type=top]"


def wt(k="l", lit=True):
    return (
        "redstone_wall_torch[facing="
        + sdir[k]
        + ",lit="
        + ("true" if lit else "false")
        + "]"
    )


def rep(x=1, k="l"):
    if x == 0:
        return Z
    if type(x) == str:
        return x
    return (
        "repeater[facing=" + ("east" if k == "l" else "west") + ",delay=" + str(x) + "]"
    )


def layout(rows, lo=-2):
    return {
        (x + lo, y, 0): v
        for y, r in rows.items()
        for x, v in enumerate(r)
        if v and v != A
    }


def spe(d):
    return {p: s.split("[")[0] for p, s in d.items()}


def edges(d):
    a, b, _, _ = bounds(set(d) | opening)
    return (a[0] - 1, a[1] - 1, -1), (b[0] + 1, b[1] + 1, 1)


def sym(b):
    h = b.split("[")[0]
    k = {"north": "n", "east": ">", "south": "s", "west": "<", "up": "^", "down": "v"}
    u = k.get(re.search(r"facing=(\w+)", b)[1], "") if "facing=" in b else ""
    if h == "sticky_piston":
        return u if "extended=true" not in b else dict(zip("<>^v", "LRUD"))[u]
    if h == "piston_head":
        return "+"
    if h == "moving_piston":
        return "*"
    if h == "redstone_wire":
        return "." if "power=0" in b else "%"
    if h == "repeater":
        return "-" if "powered=true" not in b else "="
    if h == "observer":
        return "!" if "powered=true" in b else "o"
    if "torch" in h:
        return "x" if "lit=false" in b else "t"
    if h == "redstone_lamp":
        return "l" if "lit=false" in b else "e"
    return {
        Q: "Q",
        A: " ",
        S: "#",
        F: "f",
        G: "g",
        B: "B",
        T: "T",
        N: "N",
        "smooth_stone_slab": "~",
    }.get(h, "?")


def show(d, lo=-2, hi=4, top=6, bot=-4):
    return " ".join(
        "".join(sym(d.get((x, y, 0), A)) for x in range(lo, hi + 1))
        for y in range(top, bot - 1, -1)
    )


def row(d, *a, **k):
    print(show(d, *a, **k).replace(" ", "_"))


def grid(d, *a, **k):
    lo, hi, top, bot = (
        k.get("lo", -2),
        k.get("hi", 4),
        k.get("top", 6),
        k.get("bot", -4),
    )
    for y in range(top, bot - 1, -1):
        print(f"{y:3}", "".join(sym(d.get((x, y, 0), A)) for x in range(lo, hi + 1)))


def count(d):
    return sum(d.get(p) == Q for p in opening)


def init(e, d, t=6, update=False):
    e.clear()
    e.set(d)
    a, b = edges(d)
    if update:
        e.set({(x, y, 1): "glass" for x, y, z in d}, mode="update")
        e.set({(x, y, 1): "air" for x, y, z in d}, mode="update")
    e.step(t, idle=True)
    return e.get(a, b)


def trace(e, d, n=2, update=False, pr=True, stop=False, delay=0):
    start = init(e, d, update=update)
    a, b = edges(d)
    rows = []
    frames = [[start]]
    if pr:
        print("0 " * 2, show(start), len(start), flush=True)
    for i in range(n):
        if e.use(lever(d))["result"] != "lever":
            raise ValueError("input lost")
        steps = e.step(110, idle=True, record={"from": a, "to": b})
        fs = [decode(steps, r) for r in steps["frames"]]
        frames.append(fs)
        if pr:
            last = show(frames[-2][-1])
            for j, f in enumerate(fs, 1):
                q = show(f)
                if q != last:
                    print("%d %2d" % (i + 1, j), q, count(f))
                last = q
        if not steps["idle"]:
            break
        if delay:
            e.step(delay)
        end = fs[-1]
        rows.append((count(end), len(fs), end == start))
        if stop and count(end) != 9:
            break
    if pr:
        print(rows, "entities", e.call("status")["entities"])
    return frames
