from base import *
from mirror import reflect
from inputs import topinput
import matrix, player, build, hall, sys
from export import write


def stress(e, d, n=120):
    h = []
    for mirrored in (0, 1):
        b = reflect(d) if mirrored else d
        for r in range(4):
            for m in (0, 1):
                z = one(e, b, r, (0, 80, 0), rep=m, count=n, reload=True)
                h.append(
                    dict(
                        mirror=bool(mirrored),
                        rotation=90 * r,
                        remote=bool(m),
                        cycles=n,
                        result=z,
                    )
                )
                assert z == "pass", (z, h[-1])
    return h


def do(e, path, cycles=24):
    d = load(path)
    assert all("slime" not in v and "honey" not in v for v in d.values())

    def log(k, r):
        atomic(path.with_suffix("." + k + ".json"), r)
        print(k, "OK", flush=True)

    log("audit", audit(e, d, cycles=8, reload=True))
    log("hall", hall.test(e, d))
    log("player", player.test(e, d))
    log("build", build.test(e, d, path=path))
    log("stress", stress(e, d, cycles))
    r = matrix.suite(
        e,
        d,
        [
            (0, 80, 0),
            (-5, -59, -4),
            (-2, 310, 2),
            (6, 20, 4),
            (8, 221, -3),
            (-3, 0, 0),
            (-1, 192, 0),
            (0, 60, -1),
            (1, 120, 1),
        ],
    )
    log("matrix", r)
    assert r["tests"] == r["passed"], [k for k in r["rows"] if k["result"] != "pass"][
        :5
    ]
    if path.stem == "n42":
        return write(
            d,
            Path("export/Quartz-3x3-56-NoDust-FullFrame-Java26.3.litematic"),
            "Java 26.3 | 7x8x1 + lever | 42 blocks including lever | open OFF | two empty droppers. Codex full-frame dustless variant of vjeux redstonepedia e78s (MIT).",
        )
    if path.stem == "n40":
        return write(
            d,
            Path("export/Quartz-3x3-56-NoDust-Java26.3.litematic"),
            "Java 26.3 | 7x8x1 + lever | 40 blocks including lever | open OFF | two empty droppers. Codex dustless variant of vjeux redstonepedia e78s (MIT).",
        )
    write(
        d,
        Path("export") / ("Quartz-3x3-" + path.stem + "-Java26.3.litematic"),
        "Java 26.3 | 7x8x1 (lever separate) | open OFF | MIT redstonepedia e78s, quartz variant by Codex. Empty dropper. Keep free space within the box.",
    )


if __name__ == "__main__":
    e = Engine()
    try:
        do(e, Path(sys.argv[1]), int(sys.argv[2]) if len(sys.argv) > 2 else 32)
    finally:
        e.close()
