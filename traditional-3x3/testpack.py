"""Independent actuator tests on quartz 3x3 prototypes. All require a test bench.
Pulse times are the first ticks that see power. The 7x7 prototypes instead need
extra observer shape checks, two ticks before the listed signal times.
"""

from collections import Counter, defaultdict
from verify import Engine, decode, atomic, load, opening, lever, bounds
from matrix import transform
from hand49 import sites
from base import Q
import sys

PORTS = {
    "A": (1, 4, 1),
    "Y": (-1, 3, 1),
    "T": (5, 3, 1),
    "I": (1, 3, 1),
    "H": (3, 3, 1),
}
VERT = {k: (y, 2 - x, z) for k, (x, y, z) in PORTS.items()}
SHAPES = {"L": (-1, 4, 0), "R": (3, 3, 0)}
TESTS = {
    "8x6": (PORTS, "A12 T21 A25 Y49 Y53", "y17 A26 Y31 A33 Y38 A48"),
    "9x6": (PORTS, "A8 A29 A47", "A15 A26 Y34 A36 A56"),
    "6x9": (VERT, "", "H6 y28 I30 Y45 A52"),
    "7x7-sensor": ({"S": (-2, 3, 0)}, "S32 S36 S44", "S32 S36 S44"),
    "7x7": (SHAPES, "R21 L23 R32 L32", "R21 L23 R32 L32"),
}


def events(ports, seq, shaped=False):
    hits = defaultdict(dict)
    for signal in seq.split():
        t = int(signal[1:]) - (2 if shaped else 1)
        key = signal[0]
        p = ports[key.upper()]
        if shaped:
            hits[t][p] = "shape"
        else:
            hits[t][p] = "redstone_block"
            hits[t + (5 if key.islower() else 2)][p] = "air"
    return hits


def replay(e, name, turn, origin, cycles=4, change_delay=False):
    ports, cl, opn = TESTS[name]
    shaped = name.startswith("7x7")
    d = load(f"results/test-{name}.json")
    if shaped:
        assert all(d[p].startswith("observer") for p in ports.values())
    else:
        assert not set(d).intersection(ports.values())
    assert not any(v.startswith(("slime_block", "honey_block")) for v in d.values())
    btn = lever(d)
    machine = set(d) - {btn}
    assert all(p[2] == 0 for p in machine)
    tr = lambda p: transform(p, turn, origin)
    back = lambda p: transform(
        tuple(a - b for a, b in zip(p, origin)), (-turn) % 4, (0, 0, 0)
    )
    a, b, *_ = bounds(
        [tr((x, y, z)) for x in (-5, 7) for y in (-6, 7) for z in (-2, 2)]
    )

    def read():
        return {back(p): v for p, v in e.get(a, b).items()}

    states = e.call("rotate", states=list(d.values()), turns=turn)["states"]
    e.clear()
    e.set(dict(zip(map(tr, d), states)))
    e.call("update", kind="self", positions=list(map(tr, d)))
    e.step(80, idle=True)
    start = read()
    assert start == dict(zip(d, [v.removeprefix("minecraft:") for v in states])), (
        "initial",
        set(start.items()) ^ set(zip(d, states)),
    )
    assert e.call("status")["idle"]
    occupied = set(machine)
    out = {"origin": origin, "turn": turn, "runs": []}
    for j in range(2 * cycles):
        op = bool(j % 2)
        assert e.use(tr(btn))["result"] == "lever"
        todo = events(ports, opn if op else cl, shaped)
        clock = 0
        last_error = 0
        for t in sorted(todo) + [130]:
            if t > clock:
                r = e.step(t - clock, idle=t == 130, record={"from": a, "to": b})
                for gt, f in enumerate(r["frames"], clock + 1):
                    h = {back(p): v for p, v in decode(r, f).items()}
                    for p, value in h.items():
                        if p == btn:
                            continue
                        if (
                            not shaped
                            and p in ports.values()
                            and value == "redstone_block"
                        ):
                            continue
                        occupied.add(p)
                    if any(h.get(p) != (None if op else Q) for p in opening):
                        last_error = gt
                clock += r["ticked"]
            if t in todo:
                if change_delay:
                    assert name == "7x7-sensor"
                    # Directly set an existing repeater's delay while it is off.
                    # This is an external intervention, not a circuit or a click.
                    p = (-2, 4, 0)
                    value = states[list(d).index(p)]
                    assert "delay=4" in value and "powered=false" in value
                    delay = {30: 3, 34: 2, 42: 4}[t]
                    e.set({tr(p): value.replace("delay=4", f"delay={delay}")}, mode="update")
                elif shaped:
                    e.call("update", kind="shape", positions=[tr(p) for p in todo[t]])
                else:
                    e.set({tr(p): v for p, v in todo[t].items()}, mode="update")
        end = read()
        if j == 0:
            closed = end
        goal = start if op else closed
        status = e.call("status")
        wrong = sorted(p for p in opening if end.get(p) != (None if op else Q))
        diff = sorted(p for p in set(end) | set(goal) if end.get(p) != goal.get(p))
        out["runs"].append(
            [
                clock,
                last_error + 1,
                len(wrong),
                len(diff),
                status["entities"],
                status["idle"],
            ]
        )
        assert not wrong and not diff and status["entities"] == 0 and status["idle"], (
            turn,
            origin,
            j,
            wrong,
            diff,
            status,
        )
        e.step(70)
        assert read() == goal
    out["mechanism_bounds"] = bounds(occupied)
    assert tuple(out["mechanism_bounds"][2]) == tuple(map(int, name.partition("-")[0].split("x"))) + (1,)
    return out


def test(e, name, small=False, change_delay=False):
    ports, cl, opn = TESTS[name]
    live = sorted({v[0].upper() for v in (cl + " " + opn).split()})
    out = {
        "version": e.info,
        "name": name,
        "warning": "Mechanical fixture with extra scheduled observer updates"
        if name.startswith("7x7")
        else "Mechanical fixture with extra artificial redstone block inputs",
        "program": [cl, opn],
        "ports": {k: ports[k] for k in live},
        "fields": [
            "rest_gt",
            "final_face_gt",
            "wrong_face",
            "endpoint_changes",
            "entities_at_rest",
            "idle",
        ],
        "samples": [],
    }
    if change_delay:
        out["warning"] = "External delay changes, 4 -> 3 -> 2 -> 4, after ticks 30/34/42"
        out["target"] = [-2, 4, 0]
    cycles = 10 if name == "7x7-sensor" else 4
    for turn in range(4):
        for origin in sites[:1] if small else sites:
            out["samples"].append(
                replay(e, name, turn, origin, cycles=1 if small else cycles, change_delay=change_delay)
            )
    if change_delay:
        name += "-delay"
    if not small:
        atomic(f"proof/test-{name}.json", out)
    print(
        name,
        "fixture",
        Counter(tuple(t[:2]) for x in out["samples"] for t in x["runs"]),
        flush=True,
    )


def main():
    e = Engine()
    try:
        for name in TESTS:
            if not sys.argv[1:] or name in sys.argv or "--small" in sys.argv:
                test(e, name, "--small" in sys.argv)
                if name == "7x7-sensor":
                    test(e, name, "--small" in sys.argv, change_delay=True)
    finally:
        e.close()


if __name__ == "__main__":
    main()
