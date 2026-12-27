"""Recompute the two capacities and the two capped 30-stroke examples."""

import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]


def compute(exe, tags, *args):
    rows = "\n".join(tags) + "\n"
    return subprocess.run(
        [ROOT / "work" / exe, *args],
        input=rows,
        text=True,
        capture_output=True,
        check=True,
    ).stdout.splitlines()


def main():
    if not __debug__:
        raise SystemExit("Enable assertions for this check.")
    a = json.loads((ROOT / "proof/packing-49.json").read_text())["tests"]
    b = json.loads((ROOT / "proof/packing-deeper.json").read_text())["trials"]
    tests = []
    for k in a:
        (z,) = [r for r in b[k] if r["usable"]]
        tests.append(z)
        codes = compute("packing-review", [a[k]["tag"], z["tag"]])
        print(k, codes)
        assert codes[0][-1] == "0" and codes[1][-1] == "1"
    results = compute("route-review", [r["tag"] for r in tests], "1000000")
    for t, row in zip(tests, results, strict=True):
        head, tail = row.split(" A")
        go, back = tail.split(" B")
        assert list(map(int, head.split())) == [
            t[k]
            for k in "lim states returnable exposed usable best_error reversible_error length".split()
        ]
        assert go.split() == t["outbound"] and back.split() == t["back"]
        print("Recomputed", t["length"], "strokes, capped at", t["states"], "states")


if __name__ == "__main__":
    main()
