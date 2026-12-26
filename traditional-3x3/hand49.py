"""7 x 7 x 1, one lever. Manual three-click opening. Ineligible for a single-use record."""

from collections import Counter
from base import Q, edges
from matrix import transform
from verify import load, bounds, atomic, opening, decode, Engine
from inputs import topinput
from verify import dump
import hall, sys

man = "<2<^^L/..P<.^/^Ru##l^/L<Qu.vl"
timing = (22, 31)
sites = [
    (2, 84, -1),
    (0, 84, 0),
    (5, 85, -5),
    (-4, 83, -8),
    (-9, 71, 0),
    (1, 78, 1),
    (-1, 82, 0),
    (-2, 83, -1),
]


def norm(e, d):
    lo, hi = edges(d)
    e.clear()
    e.set(d)
    pts = [
        p
        for p, v in d.items()
        if v.startswith(
            ("iron_bars", "redstone_wire", "note_block", "repeater", "oak_fence")
        )
    ]
    for rep in range(3):
        if not pts or not e.call("update", kind="shape", positions=pts)["changed"]:
            break
    data = e.get(lo, hi)
    return data


def sim(
    e,
    d,
    t=timing,
    turn=0,
    origin=(0, 80, 0),
    remote=0,
    walls=0,
    cycles=3,
    hold=75,
    frames=False,
    inv=False,
):
    d, pt = topinput(d, remote)
    box = set(p for p in d if p[1] < 5 and p[2] == 0)
    walls = hall.hall(d, 2, Q) if walls else {}
    if walls:
        assert not set(walls) & set(d)
        d = {**d, **walls}
        inner = norm(e, d)
        d.update(inner)
    if inv:
        turn += 4
    trans = lambda p: transform(p, turn, origin)
    a, b, *_ = bounds(
        [trans((x, y, z)) for x in (-4, 6) for y in (-4, 7) for z in (-4, 4)]
    )
    states = e.call("rotate", turns=turn, states=list(d.values()))["states"]
    target = dict(zip(map(trans, d), [b.removeprefix("minecraft:") for b in states]))
    e.clear()
    e.set(target)
    e.call("update", kind="self", positions=list(target))
    e.step(80, idle=True)
    initial = e.get(a, b)
    lastcl = None
    rec = {
        "turn": turn,
        "origin": origin,
        "remote": remote,
        "wall": bool(walls),
        "steps": [],
        "pass": False,
    }
    if initial != target or not e.call("status")["idle"]:
        rec["error"] = "initial mismatch"
        rec["change"] = list(initial.items() ^ target.items())[:4]
        return rec
    support = e.call("unsupported", **{"from": a, "to": b})["positions"]
    if support:
        rec["error"] = ["unsupported", support]
        return rec
    devices = {trans(p) for p in d if p not in box}
    space = {trans(p) for p in box}
    door = {trans(p) for p in opening}

    def right(s, op):
        return all(s.get(p) == (None if op else Q) for p in door)

    for i in range(cycles * 2):
        op = bool(i % 2)
        j = 0
        last_wrong = 0
        for gt in [0, *(t if op else ()), 140]:
            if gt:
                y = e.step(
                    gt - j,
                    idle=gt == 140,
                    **({"record": {"from": a, "to": b}} if frames else {}),
                )
                for k, f in enumerate(y.get("frames", []), j + 1):
                    h = decode(y, f)
                    space.update(set(h) - devices)
                    if not right(h, op):
                        last_wrong = k
                j += y["ticked"]
            if gt != 140:
                if e.use(trans(pt))["result"] != "lever":
                    rec["error"] = [
                        "input",
                        pt,
                        d.get(pt),
                        e.get(trans(pt), trans(pt)).get(trans(pt)),
                    ]
                    return rec
        f = e.get(a, b)
        status = e.call("status")
        if lastcl is None:
            lastcl = f
        req = initial if op else lastcl
        mismatch = sum(f.get(p) != req.get(p) for p in set(f) | set(req))
        errs = sum(f.get(p) != (None if op else Q) for p in door)
        row = [j, errs, mismatch, status["entities"], status["idle"]]
        if frames:
            row.append(last_wrong + 1)
        rec["steps"].append(row)
        if errs or mismatch or status["entities"] or not status["idle"]:
            return rec
        if hold:
            e.step(hold)
    if frames:
        rec["dynamic_envelope"] = bounds(space)
        if bounds(space)[3] != 49:
            return rec
    rec["pass"] = True
    return rec


def test(e, cycles=10, path="proof/hand49.json", t=timing):
    d = load("results/hand49.json")
    case = man
    assert not any(s.startswith(("honey_block", "slime_block")) for s in d.values())
    result = {
        "description": "Manual experimental 3x3, requires 3 lever toggles to open. Not a one-interaction door.",
        "version": e.info,
        "tag": case,
        "closing_gt": [0],
        "opening_gt": [0, *t],
        "fields": [
            "elapsed_gt",
            "bad_face",
            "reset_diff",
            "entities_at_rest",
            "idle",
            "first_stable_face_gt_if_recorded",
        ],
        "blocks": len(d),
        "cycles": cycles,
        "pause": 75,
        "cases": [],
    }

    for wall, remote in [(0, 0), (0, 1), (1, 0), (1, 1)]:
        for turn in range(4):
            for i, loc in enumerate(sites if not wall else sites[:1]):
                rec = sim(
                    e,
                    d,
                    t=t,
                    turn=turn,
                    origin=loc,
                    remote=remote,
                    walls=wall,
                    cycles=cycles,
                    frames=i == 0,
                )
                result["cases"].append(rec)
                atomic(path, result)
    return Counter((c["wall"], c["remote"], c["pass"]) for c in result["cases"])


def proj():
    from export import write

    d = load("results/hand49.json")
    write(
        d,
        "export/EXPERIMENT-3x3-49-Manual-3Clicks-Java26.3.litematic",
        "Experimental, manual input only. Close once. Open with 3 toggles at 0, 22, 31 game ticks. Keep the iron bars clear during setup. A 7x7x1 core plus lever.",
    )


def assemble(e, order=None, cycles=4, check=True, rec=None):
    from verify import shift

    d = load("results/hand49.json")
    if order is None:

        def phase(p):
            x, y, z = p
            b = d[p]
            if (x, y) == (3, -2):
                return -4
            if (x, y) == (-2, 3):
                return -3
            if b.startswith("repeater"):
                return -2
            if b.startswith("lever"):
                return 20
            if b.startswith("observer"):
                return {(-1, 2): 9, (4, 2): 9}.get((x, y), 8)
            if "piston" in b:
                return 0
            if "quartz" in b:
                return 3
            return 5

        order = sorted(d, key=phase)
    assert set(d) == set(order) and len(order) == len(d)
    off = (0, 80, 0)
    tr = lambda p: (p[0], p[1] + 80, p[2])
    target = shift(d, off)
    a, b = (-5, 75, -3), (7, 87, 3)
    actions = [dict(do="place", pos=tr(p), state=d[p]) for p in order]
    e.clear()
    result = e.call("build", steps=actions, min_ticks=4, settle=170)
    end = e.get(a, b)
    rows = result["results"]
    if rec is not None:
        rec.extend(zip(order, rows))
    if result["failed_at"] != -1 or end != target:
        pos = result["failed_at"]
        return (
            pos,
            actions[pos],
            rows[-1],
            sorted(set(end.items()) ^ set(target.items()))[:8],
        )
    if not check:
        return True
    assert len(rows) == len(actions)
    assert all(
        row["idle"] and (row.get("supported", True) or "scaffold" in row)
        for row in rows
    )
    assert not e.call("unsupported", **{"from": a, "to": b})["positions"]
    assert not e.call("status")["entities"]
    logs = []
    for j in range(cycles * 2):
        if j in (1, 2):
            e.call("reload")
            e.step(7)
        assert e.use(tr((1, 5, 0)))["result"] == "lever"
        if j % 2:
            for dur in [22, 9]:
                e.step(dur)
                assert e.use(tr((1, 5, 0)))["result"] == "lever"
        u = e.step(150, idle=True)
        st = e.call("status")
        assert u["idle"] and st["entities"] == 0
        h = e.get(a, b)
        if j % 2:
            assert h == target
        else:
            assert all(h.get(tr(p)) == Q for p in opening)
            if j == 0:
                ref = h
                dump(shift(h, (0, -80, 0)), "results/hand49-closed.json")
            else:
                assert h == ref
        logs.append(u["ticked"] + (31 if j % 2 else 0))
    atomic("results/hand49.order.json", order)
    atomic(
        "proof/hand49-build.json",
        {
            "version": e.info,
            "actions": list(zip(actions, rows)),
            "idle_gt": logs,
            "reload_before": [1, 2],
        },
    )
    return logs


def tolerance(
    e, deltas=range(5, 16), lead=range(5, 37), path="proof/hand49-window.json"
):
    d = load("results/hand49.json")
    tag = man
    rows = []
    for a in lead:
        for b in deltas:
            ok = []
            for turn in [0, 1, 2, 3]:
                test = sim(e, d, t=(a, a + b), turn=turn, cycles=1, hold=0)
                if not test["pass"]:
                    break
                ok.append(turn)
            if ok:
                rows.append((a, a + b, ok))
        atomic(
            path,
            {
                "tag": tag,
                "lead_gt": list(lead),
                "separation_gt": list(deltas),
                "counts": "Test four rotations in sequence, stop each on first failure. Only rows passing rotation 0 listed.",
                "opening_gt_after_initial_click": rows,
            },
        )
    return [(a, b) for a, b, g in rows if len(g) == 4]


def person(e, n=3):
    from verify import lever, shift

    d = load("results/hand49.json")
    outside = hall.hall(d)
    outside[1, 3, -3] = Q
    data = {**d, **outside}
    data.update(norm(e, data))
    feet = [1.5, 84, -2.5]
    aim = [1.5, 85.25, 0.5]
    lo = (-5, 74, -6)
    hi = (6, 88, 6)
    orig = shift(data, (0, 80, 0))
    key = lever(orig)
    e.clear()
    e.set(orig)
    e.call("update", kind="self", positions=list(orig))
    e.step(68, idle=True)
    assert orig == e.get(lo, hi)

    def walk(op):
        checks = []
        for side in [1, -1]:
            for x in range(3):
                for zspeed in [0.155, 0.21]:
                    a = e.call(
                        "player_probe",
                        feet=(x + 0.5, 80, -2 if side == 1 else 3),
                        speed=zspeed * side,
                        jump_step=-1,
                    )
                    assert a["clear"]
                    a.update(
                        x=x,
                        direction=side,
                        speed=zspeed,
                        crossed=a["end_z"] * side > (2 if side > 0 else 1),
                    )
                    assert a["crossed"] == op
                    checks.append(a)
        return checks

    info = {
        "version": e.info["version"],
        "mode": "ServerPlayer survival, empty hand clicks. One toggle to close, three to open.",
        "observations": [],
    }
    for i in range(2 * n):
        clicks = []
        op = bool(i % 2)
        for gap in [0, 22, 9] if op else [0]:
            if gap:
                e.step(gap)
            t = e.call("player_probe", feet=feet, aim=aim, click=True)
            assert (
                t.get("clear")
                and t.get("consumed")
                and t.get("hit") == ", ".join(map(str, key))
            ), t
            clicks.append(t)
        r = e.step(100, idle=True)
        assert r["idle"] and not e.call("status")["entities"]
        f = e.get(lo, hi)
        if op:
            assert f == orig
        else:
            assert all(f.get((x, 80 + y, z)) == Q for x, y, z in opening)
        info["observations"].append(
            {
                "type": "open" if op else "close",
                "clicks": clicks,
                "walks": walk(op) if i < 2 else [],
            }
        )
    atomic("proof/hand49-player.json", info)
    return len(info["observations"])


def check_projection():
    from export import Schematic, state
    from pathlib import Path

    d = load("results/hand49.json")
    f = Path("export/EXPERIMENT-3x3-49-Manual-3Clicks-Java26.3.litematic")
    sch = Schematic.load(str(f))
    (r,) = sch.regions.values()
    assert not r.entities and not r.tile_entities
    assert (r.width, r.height, r.length) == (7, 8, 1)
    lo, _, _, _ = bounds(d)
    for x in range(7):
        for y in range(8):
            p = (x + lo[0], y + lo[1], lo[2])
            assert r[x, y, 0].to_nbt() == state(d.get(p, "air")), p
    print(f, "56/56 cells, no entities or block entities")


if __name__ == "__main__":
    if sys.argv[1:] == ["stock"]:
        from dedicated import server

        t = server(
            load("results/hand49.json"),
            cycles=4,
            hold=42,
            closed_map=load("results/hand49-closed.json"),
            open_clicks=timing,
        )
        atomic("proof/hand49-stock.json", t)
    elif sys.argv[1:] == ["check"]:
        check_projection()
    elif sys.argv[1:] == []:
        e = Engine()
        try:
            print(assemble(e))
            print(person(e))
            outcomes = test(e)
            assert sum(outcomes.values()) == 72 and all(k[-1] for k in outcomes)
            print(outcomes)
            valid = tolerance(e)
            assert valid == [timing], valid
            print(valid)
        finally:
            e.close()
    else:
        raise SystemExit("python3 hand49.py [check|stock]")
