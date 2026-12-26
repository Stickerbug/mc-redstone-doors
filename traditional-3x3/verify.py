"""One-input 3×3 mechanical tests. Counts bounding box using every GT state."""

from engine import Engine, decode
from pathlib import Path
from math import prod
import json, re, os

opening = {(x, y, 0) for x in range(3) for y in range(3)}
DIR = {"east": (1, 0, 0), "west": (-1, 0, 0), "north": (0, 0, -1), "south": (0, 0, 1)}


def lever(d):
    (q,) = [p for p, s in d.items() if s.startswith("lever[")]
    return q


def atomic(f, data):
    f = Path(f)
    t = f.with_name(f.name + ".tmp")
    t.write_text(json.dumps(data, ensure_ascii=False, indent=1) + "\n")
    os.replace(t, f)


def dump(d, f):
    atomic(
        f,
        {
            "version": "26.3",
            "origin": "bottom left 0 0 0",
            "blocks": [[*p, s] for p, s in sorted(d.items())],
        },
    )


def load(f):
    return {(x, y, z): s for x, y, z, s in json.loads(Path(f).read_text())["blocks"]}


def bounds(d):
    a = tuple(map(min, zip(*d)))
    b = tuple(map(max, zip(*d)))
    dims = [j - i + 1 for i, j in zip(a, b)]
    return a, b, dims, prod(dims)


def required(d):
    return {p: s for p, s in d.items() if s != "air" and not s.startswith("lever[")}


def hallway(p):
    return 0 <= p[0] < 3 and 0 <= p[1] < 3 and 0 <= p[2] < 2


def counted(d):
    # Squid Rules §4.2. Open-state passage must be clear and is tested separately.
    return {p: s for p, s in required(d).items() if not hallway(p)}


def shift(d, off):
    return {tuple(i + j for i, j in zip(p, off)): s for p, s in d.items()}


def audit(e, d, cycles=4, reload=False, cap=160, detail=True):
    l = lever(d)
    e.clear()
    e.set(d)
    lo, hi, dims, v = bounds(set(d) | opening)
    a = tuple(t - 2 for t in lo)
    b = tuple(t + 2 for t in hi)
    e.step(6, idle=True)
    start = e.get(a, b)
    if start.keys() != d.keys():
        raise ValueError("initial state changed")
    if e.call("unsupported", **{"from": a, "to": b}).get("positions"):
        raise ValueError("unsupported")
    seen = {p: [0, 0, s] for p, s in required(start).items()}
    all_cells = set(seen)
    results = []

    def clear(fr):
        return all(
            not any((x, y, z) in fr for z in range(a[2], b[2] + 1))
            for x, y, _ in opening
        )

    if not clear(start):
        raise ValueError("initial tunnel")
    for i in range(2 * cycles):
        if reload and i in [1, 2]:
            e.call("reload")
            e.step(5)
        if e.use(l)["result"] != "lever":
            raise ValueError("lever lost")
        r = e.step(
            cap, idle=True, **({"record": {"from": a, "to": b}} if detail else {})
        )
        if not r["idle"]:
            raise ValueError(("not idle", i))
        if detail:
            for tick, f in enumerate(r["frames"], 1):
                fr = decode(r, f)
                all_cells.update(required(fr))
                for p, s in counted(fr).items():
                    if p not in seen:
                        seen[p] = [i + 1, tick, s]
        else:
            fr = e.get(a, b)
        closed = i % 2 == 0
        if e.call("status")["entities"]:
            raise ValueError(("entity or drop", i))
        if closed:
            if any(fr.get(p) != "quartz_block" for p in opening):
                raise ValueError(("face", i))
            if any((x, y, z) in fr for x, y, _ in opening for z in range(a[2], 0)):
                raise ValueError("front obstructed")
        else:
            if not clear(fr):
                raise ValueError("tunnel blocked")
            if fr != start:
                raise ValueError(
                    ("reset", i, sorted(set(fr.items()) ^ set(start.items()))[:8])
                )
        results.append(
            {"action": "close" if closed else "open", "idle_gt": r["ticked"]}
        )
    lo, hi, dims, v = bounds(seen)
    extrema = {
        axis + side: [p, *seen[p]]
        for j, axis in enumerate("xyz")
        for side, limit in [("-", lo), ("+", hi)]
        for p in [next(p for p in seen if p[j] == limit[j])]
    }
    return {
        "engine": e.info,
        "input": "lever",
        "reload": reload,
        "cycles": cycles,
        "timeline": results,
        "dimensions": dims,
        "volume": v,
        "extrema_point_action_tick_state": extrema,
        "tracked_all_ticks": detail,
        "full_envelope": bounds(all_cells),
        "hallway_exclusion": [[0, 0, 0], [2, 2, 1]],
    }


if __name__ == "__main__":
    import sys

    e = Engine()
    f = Path(sys.argv[1])
    result = audit(e, load(f), reload=True)
    print(result)
    atomic(f.with_suffix(".audit.json"), result)
    e.close()
