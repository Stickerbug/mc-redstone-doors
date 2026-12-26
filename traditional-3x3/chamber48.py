"""Replay an externally driven 8 x 6 x 1 mechanical assembly.

Each port is an adjacent redstone block placed with full block updates.
No internal blocks are written after the first placement. This is an experiment,
not a one-input redstone door. All recorded game ticks are checked for overflow.
"""

from collections import Counter, defaultdict
from verify import Engine, decode, atomic, load, opening, lever, bounds
from matrix import transform
from hand49 import sites
from base import Q

PORTS = {
    "A": (1, 4, 1),
    "T": (5, 3, 1),
    "Y": (-1, 3, 1),
    "H": (3, 3, 1),
    "I": (1, 3, 1),
}
PROGRAM = ("ATAHTAYY", "YYAYIYA")


def events(seq, delay=12, step=6, width=2):
    hits = defaultdict(dict)
    for j, ch in enumerate(seq):
        start = delay + step * j
        hits[start][PORTS[ch]] = "redstone_block"
        hits[start + width][PORTS[ch]] = "air"
    return hits


def replay(e, turn, origin, cycles=4, program=PROGRAM):
    d = load("results/center48.json")
    assert not set(d).intersection(PORTS.values())
    assert not any(v.startswith(("slime_block", "honey_block")) for v in d.values())
    btn = lever(d)
    machine = set(d) - {btn}
    assert all(p[2] == 0 for p in machine)
    tr = lambda p: transform(p, turn, origin)
    back = lambda p: transform(
        tuple(a - b for a, b in zip(p, origin)), (-turn) % 4, (0, 0, 0)
    )
    a, b, *_ = bounds(
        [tr((x, y, z)) for x in (-4, 7) for y in (-3, 6) for z in (-2, 2)]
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
        todo = events(program[int(op)])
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
                        if p in PORTS.values() and value == "redstone_block":
                            continue
                        occupied.add(p)
                    if any(h.get(p) != (None if op else Q) for p in opening):
                        last_error = gt
                clock += r["ticked"]
            if t in todo:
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
    assert tuple(out["mechanism_bounds"][2]) == (8, 6, 1)
    return out


def main():
    out = {
        "warning": "Lever AND five artificially driven ports. No internal replacements. Not a one-input door.",
        "program": PROGRAM,
        "delay_gt": 12,
        "period_gt": 6,
        "width_gt": 2,
        "ports": PORTS,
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
    e = Engine()
    try:
        out["version"] = e.info
        for turn in range(4):
            for orig in sites:
                out["samples"].append(replay(e, turn, orig))
    finally:
        e.close()
    assert len(out["samples"]) == 32
    atomic("proof/chamber48.json", out)
    print(
        "128 external-drive cycles",
        Counter(tuple(t[:2]) for x in out["samples"] for t in x["runs"]),
    )


if __name__ == "__main__":
    main()
