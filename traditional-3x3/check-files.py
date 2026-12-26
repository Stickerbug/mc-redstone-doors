"""Read the saved projection and compare all its blocks and the key regression counts."""

import hashlib
import json
from pathlib import Path
from export import Schematic, state
from verify import load, bounds, opening, lever


def data(path):
    return json.loads(Path(path).read_text())


def test(name, tag, count):
    path = Path("results") / (name + ".json")
    report = lambda key: data(path.with_suffix("." + key + ".json"))
    d = load(path)
    assert len(d) == count
    assert not any(s.startswith(("slime_block", "honey_block")) for s in d.values())
    assert not (opening & d.keys())
    assert "powered=false" in d[lever(d)]
    assert sum(s.startswith("sticky_piston") for s in d.values()) == 11
    lo, hi, size, vol = bounds(d)
    assert tuple(size) == (7, 9, 1) and vol == 63
    f = Path("export") / ("Quartz-3x3-" + tag + "-Java26.3.litematic")
    sch = Schematic.load(str(f))
    assert len(sch.regions) == 1
    r = sch.regions[f.stem]
    assert (r.width, r.height, r.length) == (7, 9, 1)
    assert not r.entities
    assert len(r.tile_entities) == sum(s.startswith("dropper") for s in d.values())
    for x in range(7):
        for y in range(9):
            p = (x + lo[0], y + lo[1], lo[2])
            assert r[x, y, 0].to_nbt() == state(d.get(p, "air")), (f, p)
    a = report("audit")
    assert a["tracked_all_ticks"] and a["dimensions"] == [7, 8, 1]
    assert a["volume"] == a["full_envelope"][-1] == 56
    assert report("build")["exact_start"] and report("build")["exact_reset"]
    assert all(o["ok"] for o in report("player")["observations"])
    m = report("matrix")
    assert m["tests"] == m["passed"] == 72
    entries = report("stress")
    assert len(entries) == 16 and all(
        k["cycles"] >= 64 and k["result"] == "pass" for k in entries
    )
    tests = report("vanilla")
    assert (
        tests["passed"]
        and len(tests["tests"]) == tests["cycles"] * 2
        and tests["cycles"] >= 4
    )
    sha = hashlib.sha256(path.read_bytes()).hexdigest()
    if name == "q56":
        for mode in ["direct", "remote"]:
            b = report(mode + ".orders")
            assert b["done"] == b["planned"] == b["passed"] == 968
            assert b["coverage"] == b["total"] == 4 * (1 << 20)
            assert b["sha256"] == sha and not b["failures"]
    else:
        assert not any("redstone_wire" in s for s in d.values())
        b = report("tiles")
        assert (
            b["tests"] == b["passed"] == 4096
            and b["sha256"] == sha
            and not b["failures"]
        )
    print(name, count, "blocks incl. lever, projection matches all 63 cells, checks OK")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Assertions must be enabled")
    for case in [
        ("q56", "q56", 43),
        ("n40", "56-NoDust", 40),
        ("n42", "56-NoDust-FullFrame", 42),
    ]:
        test(*case)
    rows = data("proof/mechanics.json")
    assert len(rows) == 12
    for i in rows:
        assert (
            i["open_clear"]
            and i["closed_quartz"] == 9
            and i["reset"]
            and i["cycles"] == 4
        )
        assert i["volume_model"][3] == {"q35": 35, "a3s": 42, "n48": 48}[i["name"]]
    print("12 mechanical test records OK (independent input only)")
    import hand49, testpack

    hand49.check_projection()
    hand = data("proof/hand49.json")
    assert hand["closing_gt"] == [0] and hand["opening_gt"] == [0, *hand49.timing]
    assert hand["cycles"] == 10 and len(hand["cases"]) == 72
    for a in hand["cases"]:
        assert len(a["steps"]) == 20
        assert all(v[1:5] == [0, 0, 0, True] for v in a["steps"])
    assert data("proof/hand49-stock.json")["cycles"] == 4
    print("49 manual multi-click experiment, 720 cycles recorded")
    for name, (ports, cl, op) in testpack.TESTS.items():
        assert cl or op
        d = load("results/test-" + name + ".json")
        assert not (opening & d.keys())
        assert not any(v.startswith(("slime_block", "honey_block")) for v in d.values())
        doc = data("proof/test-" + name + ".json")
        assert doc["program"] == [cl, op]
        live = {a[0].upper() for a in (cl + " " + op).split()}
        assert doc["ports"] == {x: list(ports[x]) for x in live}
        size = [int(k) for k in name.partition("-")[0].split("x")] + [1]
        assert len(doc["samples"]) == 32
        assert {(r["turn"], tuple(r["origin"])) for r in doc["samples"]} == {
            (t, origin) for t in range(4) for origin in hand49.sites
        }
        cycles = 10 if name == "7x7-sensor" else 4
        for r in doc["samples"]:
            assert r["mechanism_bounds"][2:] == [size, size[0] * size[1]]
            assert len(r["runs"]) == 2 * cycles
            assert all(a[2:] == [0, 0, 0, True] and 0 < a[1] <= a[0] for a in r["runs"])
        print(name, "fixture OK,", cycles * len(doc["samples"]), "cycles with additional inputs")
    timed = data("proof/test-7x7-sensor-delay.json")
    base_doc = data("proof/test-7x7-sensor.json")
    assert timed["target"] == [-2, 4, 0]
    assert timed["samples"] == base_doc["samples"]
    print("Delay changes and shape updates gave matching results")
