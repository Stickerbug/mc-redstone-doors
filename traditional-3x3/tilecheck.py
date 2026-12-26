"""Cycle at every horizontal origin modulo a chunk. Each trial runs the real Java engine."""

from matrix import *
from mirror import reflect
import time, sys, hashlib


def tile(e, path, options=(-1, 0)):
    out = path.with_suffix(".tiles.json")
    data = load(path)
    n = 0
    start = time.monotonic()
    F = []
    result = dict(
        version=e.info["version"],
        design=path.name,
        sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
        placement="offset into chunk x,z. origin from -8 to 7 inclusive. Rotation & mirror applied first",
        heights=[-57, -35, -1, 0, 1, 16, 71, 80, 143, 201, 255, 301, 309],
        cycles_each=1,
        tests=0,
        passed=0,
        failures=F,
        rows=[],
    )
    for flip, b in enumerate([data, reflect(data)]):
        for r in range(4):
            for m in [0, 1]:
                count = 0
                for x in range(-8, 8):
                    for z in range(-8, 8):
                        h = result["heights"][
                            (x * 16 + z + r * 3 + m + flip * 5) % len(result["heights"])
                        ]
                        outcome = one(e, b, r, (x, h, z), bool(m), count=1)
                        if outcome != "pass":
                            F.append([flip, r, m, x, h, z, outcome])
                        else:
                            count += 1
                        n += 1
                result["rows"].append(
                    dict(
                        rotation=r * 90,
                        reflected=bool(flip),
                        input="repeater" if m else "lever",
                        passed=count,
                        total=256,
                    )
                )
                result.update(tests=n, passed=n - len(F))
                print(n, len(F), round(time.monotonic() - start, 2), flush=True)
                atomic(out, result)
    assert not F, F[:2]


if __name__ == "__main__":
    e = Engine()
    try:
        tile(e, Path(sys.argv[1]))
    finally:
        e.close()
