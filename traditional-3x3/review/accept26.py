"""Java 26.3 direct-input audit independent of the search ranking.

Applies to idle, in-plane mechanisms in this project. No auxiliary updates,
timed edits or second actuator during a trial. It reports the exact physical
envelope apart from the input, not eligibility for a community record. Checks
footprint at tick ends, including the 3D envelope, and rechecks stable states.
"""

from pathlib import Path
import sys, json

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
from base import Engine, opening, Q, bounds, decode
from base import DIR, transform
import re


def tag(s):
    return s.partition("[")[0]


def keys(s):
    return dict(re.findall(r"(\w+)=([\w-]+)", s))


def state(n, p):
    return n + (
        "[" + ",".join(a + "=" + v for a, v in sorted(p.items())) + "]" if p else ""
    )


def vec(a, b):
    return tuple(x + y for x, y in zip(a, b))


def symmetries(t=0, m=False):
    def trans(p):
        x, y, z = p
        if m:
            x = -x
        return transform((x, y, z), t, (0, 0, 0))

    names = {v: k for k, v in DIR.items()}
    face = {k: names[trans(v)] for k, v in DIR.items()}

    def rotate(s):
        pr = keys(s)
        pp = {face.get(k, k): face.get(v, v) for k, v in pr.items()}
        if t % 2 and pr.get("axis") in ["x", "z"]:
            pp["axis"] = {"x": "z", "z": "x"}[pr["axis"]]
        if pr.get("shape", "").startswith("ascending_"):
            pp["shape"] = "ascending_" + face[pr["shape"][10:]]
        elif pr.get("shape") in {"north_south", "east_west"} and t % 2:
            pp["shape"] = "east_west" if pr["shape"] == "north_south" else "north_south"
        elif pr.get("shape") in {
            "north_east",
            "north_west",
            "south_east",
            "south_west",
        }:
            a, b = map(face.__getitem__, pr["shape"].split("_"))
            pp["shape"] = a + "_" + b if a in ("north", "south") else b + "_" + a
        if m and pr.get("shape", "").endswith(("left", "right")):
            pp["shape"] = pr["shape"].rsplit("_", 1)[0] + (
                "_left" if pr["shape"].endswith("right") else "_right"
            )
        return state(tag(s), pp)

    return trans, rotate


def normalize(e, d):
    v = e.call("normalize_states", states=list(d.values()))["states"]
    return dict(zip(d, [s.removeprefix("minecraft:") for s in v]))


ALLOWED = {
    "air",
    "stone",
    "smooth_stone_slab",
    "quartz_block",
    "obsidian",
    "dropper",
    "dispenser",
    "hopper",
    "furnace",
    "note_block",
    "target",
    "redstone_wire",
    "redstone_block",
    "redstone_lamp",
    "redstone_torch",
    "redstone_wall_torch",
    "repeater",
    "comparator",
    "observer",
    "sticky_piston",
    "piston",
    "piston_head",
    "iron_bars",
    "glass",
    "iron_trapdoor",
    "waxed_copper_bulb",
    "oak_log",
    "oak_leaves",
    "oak_fence",
    "oak_fence_gate",
    "cobblestone_wall",
    "activator_rail",
    "powered_rail",
    "lever",
    "stone_button",
    "oak_button",
}


def switches(h):
    return [
        p for p, v in h.items() if tag(v) in ("lever", "stone_button", "oak_button")
    ]


def trial(
    e,
    source,
    turn=0,
    mirror=False,
    translation=(0, 75, 0),
    n=8,
    box=56,
    cap=192,
    reload=True,
    closed=False,
):
    # source includes the one physical control. Its support always counts.
    (k,) = switches(source)
    mode = "lever" if tag(source[k]) == "lever" else "button"
    types = set(map(tag, source.values()))
    if types - ALLOWED:
        raise ValueError(("unreviewed component", types - ALLOWED))
    transform, state = symmetries(turn, mirror)
    p = lambda q: vec(transform(q), translation)
    b = normalize(e, {p(q): state(s) for q, s in source.items()})
    key = p(k)
    body = set(b) - {key}
    aperture = {p(q) for q in opening}
    tunnel = {p((x, y, z)) for x, y, _ in opening for z in range(-3, 4)}
    a, h, d, v = bounds(body | aperture)
    lo, hi, *_ = bounds(set(b) | tunnel)
    lo = vec(lo, (-2, -2, -2))
    hi = vec(hi, (2, 2, 2))
    rec = {"from": lo, "to": hi, "block_entities": True}
    wu, wv, *_ = bounds(tunnel)
    watch = {"from": lo, "to": hi, "walk_from": wu, "walk_to": wv}
    report = dict(
        rotation=90 * turn,
        mirrored=mirror,
        translation=translation,
        initial_box=d,
        input=source[k],
        control=key,
        actions=[],
        errors=[],
        reloaded=[],
        uses=0,
    )
    errors = report["errors"]

    def err(reason):
        if reason not in errors:
            errors.append(reason)

    def stable():
        st = e.call("status")
        if st["entities"]:
            err("entity")
        if not st["idle"]:
            err("pending")
        u = e.call("unsupported", **{"from": lo, "to": hi})
        if u["positions"]:
            err("unsupported")

    def monitor(r):
        if "entity_foreign" in r or "entity_escape" in r or any(r["entity_blocked"]):
            err("entity")

    def end(fr, shut):
        face = "".join(
            "Q" if fr.get(p((x, y, 0))) == Q else "." if p((x, y, 0)) not in fr else "*"
            for y in (2, 1, 0)
            for x in range(3)
        )
        if face != ("Q" * 9 if shut else "." * 9):
            err("door plane")
        if (set(fr) & tunnel) - (aperture if shut else set()):
            err("tunnel")
        return face

    e.clear()
    e.set(b)
    warm = e.step(20, entity_watch=watch)
    monitor(warm)
    start = e.get(lo, hi)
    if start != b:
        err("start changed")
    stable()
    report["start"] = end(start, closed)
    occ = set(body)
    initdata = e.call("get", **{"from": lo, "to": hi, "block_entities": True})[
        "block_entities"
    ]
    poses = [(start, initdata)]
    for stage in range(n):
        if reload and stage in (1, 2):
            e.call("reload")
            report["reloaded"].append(stage)
        # A long wait in each state tests whether the face holds by itself.
        hold = (9, 41, 107, 241, 18, 11, 62, 128)[stage % 8]
        r = e.step(hold, entity_watch=watch)
        monitor(r)
        if poses[-1][0] != e.get(lo, hi):
            err("drift during wait")
        stable()
        if e.use(key)["result"] != mode:
            err("lost switch")
            break
        report["uses"] += 1
        r = e.step(cap, idle=True, record=rec, entity_watch=watch)
        monitor(r)
        if not r["idle"]:
            err("timeout")
        frames = [decode(r, raw) for raw in r["frames"]]
        closed = not closed
        lastwrong = 0
        for g, f in enumerate(frames, 1):
            occ.update(set(f) - {key})
            if switches(f) != [key] or tag(f[key]) != tag(b[key]):
                err("switch changed")
            if any(f.get(pos) != (Q if closed else None) for pos in aperture):
                lastwrong = g
            if any(
                any(t == edge for t, edge in zip(q, lo))
                or any(t == edge for t, edge in zip(q, hi))
                for q in f
            ):
                err("capture boundary")
        fin = frames[-1]
        face = end(fin, closed)
        stable()
        be = r["be_palette"][r["be_frames"][-1]]
        poses.append((fin, be))
        report["actions"].append(
            dict(
                was_waited=hold,
                settled=r["ticked"],
                face=face,
                visible=lastwrong + 1 if lastwrong < len(frames) else None,
                delta=sum(start.get(q) != fin.get(q) for q in set(start) | set(fin)),
            )
        )
        if not r["idle"]:
            break
    q, r, dim, vol = bounds(occ)
    if vol > box:
        err("volume")
    if dim[0 if turn % 2 else 2] > 1:
        err("depth")
    periods = [
        j for j in (2, 4, 6) if len(poses) >= 2 * j + 1 and poses[:-j] == poses[j:]
    ]
    equivalent = [
        j
        for j in (2, 4, 6)
        if len(poses) >= 2 * j + 1
        and all(w[0] == z[0] for w, z in zip(poses[:-j], poses[j:]))
    ]
    if not periods:
        err("no verified repeated internal state")
    report.update(
        envelope=[q, r, dim, vol],
        periods=periods,
        block_periods=equivalent,
        passed=len(poses) == n + 1 and not errors,
    )
    return report


def four(e):
    src = json.loads((ROOT / "results/n39.json").read_text())["blocks"]
    original = {(x, y, z): s for x, y, z, s in src}
    report = json.loads((ROOT / "proof/acceptance-26.3.json").read_text())["cases"]
    # Replay the same four machines directly from the open-state block list.
    for name in ("fault", "fix_A", "fix_B", "n39"):
        d = original.copy()
        if name in ("fault", "fix_B"):
            p = (3, -2, 0)
            d[p] = d[p].replace("facing=down", "facing=east")
        if name in ("fault", "fix_A"):
            p = (-1, -3, 0)
            d[p] = d[p].replace("facing=east", "facing=west")
        records = report[name]["tests"]
        for r in records:
            t = trial(e, d, r["rotation"] // 90, r["mirrored"], tuple(r["translation"]))
            for k in ("passed", "periods", "errors", "uses", "reloaded", "actions"):
                if t[k] != r[k]:
                    raise ValueError((name, r["rotation"], k, t[k], r[k]))
        f, g = records[0]["actions"][:2]
        misses = 9 - f["face"].count("Q") + 9 - g["face"].count(".")
        score = 10 * misses + min(8, g["delta"])
        print(name, len(records), f["face"], g["face"], g["delta"], score, flush=True)


if __name__ == "__main__":
    e = Engine()
    try:
        four(e)
    finally:
        e.close()
