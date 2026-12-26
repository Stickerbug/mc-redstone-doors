"""Stress direction and location dependence. For each order pattern test one physical placement."""

from order import *
from pathlib import Path
import time, sys, hashlib

ROOT = Path(__file__).resolve().parent / "results"


def place(h):
    c = ((h + 32768) // 65536) % 16
    # split into a nearby real y,z and residual x in [-15,15]
    k = (h + 32768) % 65536 - 32768 + 128 * 31
    y, z = divmod(k + 15, 31)
    zg = (y - 128 + 15) // 31
    pos = (c * 65536 - 128 * 31 + z - 15, y - zg * 31, zg)
    assert code(pos) % LIM == h and 0 <= pos[1] < 260
    return c, pos


def plan(d, rep, only=None):
    cases = {i: [] for i in range(16)}
    for t in range(4):
        for h, m in classes(d, t, rep, only).values():
            c, pos = place(h)
            cases[c].append((t, pos, h, m))
    return cases


def run(e, path, rep, upper=False):
    design = load(path)
    only = (lambda p: p[1] > 0) if upper else None
    tag = path.stem + (".upper" if upper else "") + (".remote" if rep else ".direct")
    output = ROOT / (tag + ".orders.json")
    cases = plan(design, rep, only)
    sha = hashlib.sha256(path.read_bytes()).hexdigest()
    result = dict(
        version=e.info["version"],
        design=path.name,
        sha256=sha,
        mode="repeater" if rep else "lever",
        cycles_each=1,
        per_rotation=[len(classes(design, r, rep, only)) for r in range(4)],
        planned=sum(map(len, cases.values())),
        done=0,
        passed=0,
        coverage=0,
        total=4 * LIM,
        samples=[],
        failures=[],
        columns=["turn_90deg", "x", "y", "z", "residue", "weight"],
    )
    if output.is_file():
        old = json.loads(output.read_text())
        assert old["sha256"] == sha
        result = old
    start = time.monotonic()
    initial = e.sandbox
    already = result["done"]
    cur = 0
    print(tag, already, result["planned"], flush=True)
    for c, batch in cases.items():
        if cur + len(batch) <= already:
            cur += len(batch)
            continue
        x = c * 65536 - 128 * 31
        bounds2 = ((x - 23) // 16, -1, (x + 23) // 16, 0)
        e.sandbox = e.call("create", chunks=bounds2)["sandbox"]
        try:
            for turn, p, h, m in batch:
                cur += 1
                if cur <= already:
                    continue
                check = one(e, design, turn, p, rep, count=1)
                result["samples"].append([turn, *p, h, m])
                if check == "pass":
                    result["passed"] += 1
                else:
                    result["failures"].append([turn, *p, h, m, check])
                    print("FAIL", tag, turn, p, check, flush=True)
                result["done"] += 1
                result["coverage"] += m
                if cur % 150 == 0 or cur == result["planned"]:
                    atomic(output, result)
                    print(
                        tag,
                        cur,
                        result["passed"],
                        round(time.monotonic() - start, 2),
                        flush=True,
                    )
        finally:
            e.call("drop")
            e.sandbox = initial
    assert result["coverage"] == result["total"]


if __name__ == "__main__":
    e = Engine()
    try:
        for k in sys.argv[2:]:
            run(
                e,
                Path("results") / (sys.argv[1] + ".json"),
                k == "remote",
                k == "upper",
            )
    finally:
        e.close()
