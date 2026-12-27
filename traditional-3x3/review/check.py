"""Self-contained checks for the review. Run with CPython 3.11+ without -O."""

import json
from pathlib import Path
import packing
import routing
import trace_route

ROOT = Path(__file__).resolve().parents[1]


def read(name):
    return json.loads((ROOT / "proof" / f"{name}.json").read_text())


def normal(obj):
    return json.loads(json.dumps(obj))


def main():
    if not __debug__:
        raise SystemExit("Enable assertions for this check.")
    archive = read("archive-review")
    assert sum(archive["files"].values()) == 1405752
    a = read("motion-review")["versions"]
    groups = [s for v in a.values() for s in v["metrics"].values()]
    assert sum(s["total"] for s in groups) == 16189
    for s in groups:
        assert s["total"] == sum(
            s.get(k, 0)
            for k in [
                "fixed_in_wrong_half",
                "changed_never_correct",
                "correct_then_lost",
            ]
        )
    z = read("observer-radius-two")["groups"]
    assert sum(g["unique"] for g in z.values()) == 9316308
    assert not any(g["results"]["both_complete"] for g in z.values())
    q = read("guard-121")
    assert (q["old_outside"], q["new_outside"], q["controls"]) == (40, 0, 20)
    q = read("seed-review")["stats"]
    assert (q["total"], q["frames"], q["diff"], q["changed_start"]) == (
        300,
        19261,
        0,
        0,
    )
    p = read("packing-validated")["groups"]
    assert sum(s.get("blocked", 0) for s in p.values()) == 1596
    assert sum(s.get("first_half_pass", 0) for s in p.values()) == 8566
    q = read("acceptance-26.3")["cases"]
    for n, case in q.items():
        assert len(case["tests"]) == 16
        for z in case["tests"]:
            assert z["passed"] == (n in ("n39", "fourdelay", "onebutton"))
    for n, cost in [("fault", 10), ("fix_A", 13), ("fix_B", 24), ("n39", 0)]:
        for z in q[n]["tests"]:
            a, b = z["actions"][:2]
            assert (
                10 * (18 - a["face"].count("Q") - b["face"].count("."))
                + min(b["delta"], 8)
                == cost
            )
    print("Archives and controls OK")
    for k, v in read("packing-49")["tests"].items():
        z = normal(packing.constant(v["tag"]))
        for key, item in z.items():
            assert v[key] == item, (k, key)
        assert z["capacity"] == 8
        routes = read("packing-deeper")["trials"][k]
        assert (len(routes), sum(d["lim"] for d in routes)) == (116, 19)
        (example,) = [t for t in routes if t["usable"]]
        a = normal(trace_route.inspect(example))
        assert a == read("mobile-lifter-49")[k]
        assert a["same_all"] and len(a["steps"]) == 30
        parts = packing.Problem(example["tag"])
        assert not any(a["states"][1].replace("/", "")[i] != "." for i in parts.hole)
        print(
            k,
            "8 storage sites. Changed mechanism, 30 strokes. Identity swaps",
            a["where"],
        )
    decoded = routing.benchmark(
        read("repair-audit")["controls"]["n39"], read("repair-n39-compact")
    )
    assert decoded == read("repair-ranking")["controls"]["n39"]
    print(
        "Two-observer repair (per seed, total / no improving first move)",
        decoded["hits"]["combined"],
    )


if __name__ == "__main__":
    main()
