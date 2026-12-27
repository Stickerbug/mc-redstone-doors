"""Read a 6x9 projection directly. Stress the actual mounted lever, no external circuitry."""

import sys, os, itertools, json, time, hashlib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from review.accept26 import trial
from verify import *
from matrix import one
from mirror import reflect
from hall import floor_test
import player
from export import nb, Schematic, state
from build import test as build_check


def read_projection(file, origin):
    opened = Schematic.load(str(file))
    doc = nb.load(str(file))
    assert len(opened.regions) == 1 and tuple(origin) == (-1, -3, 0)
    region = opened.regions[file.stem]
    raw = doc["Regions"][file.stem]
    assert (region.width, region.height, region.length) == (6, 9, 1)
    assert int(doc["MinecraftDataVersion"]) == 5023
    assert not any(
        raw.get(k) for k in ["Entities", "PendingBlockTicks", "PendingFluidTicks"]
    )
    assert [int(raw["Position"][k]) for k in "xyz"] == [0, 0, 0]
    board = {}
    for x, y in itertools.product(range(6), range(9)):
        n = region[x, y, 0].to_nbt()
        label = str(n["Name"]).removeprefix("minecraft:")
        if label == "air":
            continue
        props = sorted(n.get("Properties", {}).items())
        if props:
            label += "[" + ",".join(f"{a}={b}" for a, b in props) + "]"
        board[x - 1, y - 3, 0] = label
    assert not opening.intersection(board)
    assert all(
        v.split("[")[0]
        in {
            "sticky_piston",
            "piston",
            "lever",
            "dropper",
            "redstone_wire",
            "repeater",
            "redstone_lamp",
            "quartz_block",
            "observer",
            "cobblestone_wall",
        }
        for v in board.values()
    )
    assert len([v for v in board.values() if v.startswith("dropper[")]) == len(
        region.tile_entities
    )
    for tile in raw["TileEntities"]:
        assert str(tile["id"]) == "minecraft:dropper" and not tile.get("Items")
        assert set(tile) <= set(["x", "y", "z", "id", "Items"])
        assert board[int(tile["x"]) - 1, int(tile["y"]) - 3, int(tile["z"])].startswith(
            "dropper["
        )
    return board


def check_files(f, source):
    d = read_projection(source, (-1, -3, 0))
    assert d == load(f) and len(d) in (44, 45) and bounds(d)[2:] == ([6, 9, 1], 54)
    assert lever(d) == (1, 5, 0)
    assert all(
        load(f.with_name(f.stem + "-closed.json"))[p] == "quartz_block" for p in opening
    )

    def report(name):
        return json.loads(f.with_suffix("." + name + ".json").read_text())

    for kind in ["tiles", "cycles", "player", "stress", "hall", "audit"]:
        assert report(kind)["sha256"] == hashlib.sha256(source.read_bytes()).hexdigest()
    assert report("tiles")["passed"] == report("tiles")["tests"] == 2048
    assert report("stress")["passed"] == report("stress")["tests"] == 16
    for trial in report("stress")["cases"]:
        assert (
            trial["periods"][0] == 2
            and trial["uses"] == 16
            and trial["envelope"][3] == 54
        )
        assert all(q["visible"] == 36 and q["settled"] == 38 for q in trial["actions"])
    assert report("audit")["full_envelope"][-1] == 54
    assert len(report("cycles")["rows"]) == 8 and all(
        row[-1] == "pass" for row in report("cycles")["rows"]
    )
    assert report("build")["exact_reset"] and report("build")["steps"] == len(d)
    assert all(o["consumed"] for o in report("player")["observations"])
    assert report("vanilla")["passed"] and len(report("vanilla")["tests"]) == 16
    orders = report("direct.orders")
    assert orders["sha256"] == hashlib.sha256(f.read_bytes()).hexdigest()
    assert (
        orders["mode"] == "lever"
        and orders["passed"] == orders["planned"] == 240
        and orders["coverage"] == orders["total"]
    )
    print(source.name, len(d), "blocks incl. lever, 6x9x1 verified")


def main(e, f, source, tasks):
    out = lambda task: f.with_suffix("." + task + ".json")
    file = Path(source)
    d = read_projection(file, (-1, -3, 0))
    assert d == load(f)
    md = dict(
        engine=e.info["version"],
        sha256=hashlib.sha256(file.read_bytes()).hexdigest(),
        schematic=file.name,
    )

    def save(task, **kw):
        atomic(out(task), {**md, **kw})

    for t in tasks:
        if t == "tiles":
            rows = []
            bad = []
            clock = time.monotonic()
            heights = [-57, -35, -1, 0, 1, 16, 71, 80, 143, 201, 255, 301, 309]
            for b, board in enumerate([d, reflect(d)]):
                for r in range(4):
                    n = 0
                    for x, z in itertools.product(range(-8, 8), repeat=2):
                        h = heights[(x * 16 + z + r * 3 + b * 5) % len(heights)]
                        res = one(e, board, r, (x, h, z), False, count=1)
                        if res == "pass":
                            n += 1
                        else:
                            bad.append([b, r, x, h, z, res])
                    rows.append(dict(turn=90 * r, mirror=bool(b), passed=n, tests=256))
                    save(
                        t,
                        placement="x,z in -8..7 inclusive, one offset per in-chunk position per transform. Height index (16*x+z+3*r+5*b) mod 13. Direct use of lever. Close and reopen once each.",
                        heights=heights,
                        rows=rows,
                        failures=bad,
                        passed=256 * len(rows) - len(bad),
                        tests=256 * len(rows),
                    )
                    print(
                        t,
                        len(rows) * 256,
                        len(bad),
                        round(time.monotonic() - clock, 1),
                        flush=True,
                    )
            assert not bad, bad[:4]
        if t == "build":
            atomic(out(t), build_check(e, d, cycles=4, path=f))
        if t == "audit":
            data = audit(e, d, cycles=8, reload=True)
            print("audit", data["volume"], data["full_envelope"], flush=True)
            save(t, **{k: v for k, v in data.items() if k not in md})
        if t == "stress":
            cases = []
            for rot, mir, pos in itertools.product(
                range(4), (False, True), [(0, 75, 0), (-6, 63, 7)]
            ):
                a = trial(e, d, turn=rot, mirror=mir, translation=pos, n=16, box=54)
                print("stress", rot, mir, pos, a["passed"], a["errors"], flush=True)
                cases.append(a)
            save(
                t, tests=len(cases), passed=sum(a["passed"] for a in cases), cases=cases
            )
        if t == "player":
            z = player.test(e, d, n=8)
            print(t, len(z["observations"]), flush=True)
            save(t, **z)
        if t == "hall":
            z = [
                floor_test(e, d, n=4, mode=0, wall=w)
                for w in ("quartz_block", "obsidian")
            ]
            print(t, len(z), flush=True)
            save(t, tests=z)
        if t == "cycles":
            cases = []
            for rot, board in itertools.product(range(4), [d, reflect(d)]):
                a = one(e, board, rot, (3, 128, -5), False, count=128, reload=True)
                cases.append([rot * 90, board != d, a])
            print(t, cases, flush=True)
            save(t, cycles_each=128, rows=cases)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Enable Python assertions")
    if len(sys.argv) == 1:
        for tag, suffix in [("ferry44", "-44"), ("ferry54", "")]:
            check_files(
                Path(f"results/{tag}.json"),
                Path(f"export/Quartz-3x3-54-Ferry{suffix}-Java26.3.litematic"),
            )
    else:
        e = Engine()
        try:
            main(e, Path(sys.argv[1]), sys.argv[2], sys.argv[3:])
        finally:
            e.close()
