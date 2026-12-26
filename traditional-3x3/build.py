"""Rebuild 3x3 via Java item placements with the gate at (0,80,0)."""

from pathlib import Path

from engine import Engine
from verify import atomic, load, opening, shift, lever

ROOT = Path(__file__).resolve().parent
STANDARD = ROOT / "results" / "q56.json"


def steps(d, path=STANDARD):
    import json

    for p in json.loads(path.with_suffix(".order.json").read_text()):
        yield dict(do="place", pos=tuple(p), state=d[tuple(p)])


def test(e, d=None, cycles=4, offset=(0, 80, 0), path=STANDARD):
    """Build, verify a full state match, then operate the actual built structure."""
    d = load(path) if d is None else d

    def tr(p):
        return tuple(a + b for a, b in zip(p, offset))

    lo, hi = tr((-5, -6, -3)), tr((7, 9, 3))
    region = {"from": lo, "to": hi}
    actions = list(steps(d, path))
    for act in actions:
        act["pos"] = tr(act["pos"])
    reference = shift(d, offset)
    if (
        len(actions) != len(reference)
        or {t["pos"]: t["state"] for t in actions} != reference
    ):
        raise ValueError("Build sequence does not match target")
    e.clear()
    result = e.call("build", steps=actions, min_ticks=4, settle=200)
    rows = result["results"]
    if result["failed_at"] != -1:
        raise ValueError("build", actions[result["failed_at"]], rows[-1])
    if len(rows) != len(actions) or any(
        not row["idle"] or not (row.get("supported", True) or "scaffold" in row)
        for row in rows
    ):
        raise ValueError("Unsupported or unsettled build")
    actual = e.get(lo, hi)
    if actual != reference:
        raise ValueError(
            "Wrong state after build", sorted(actual.items() ^ reference.items())
        )
    if e.call("unsupported", **region)["positions"] or e.call("status")["entities"]:
        raise ValueError("Invalid build or item drops")
    toggle = lever(actual)
    timeline = []
    closed = None
    for i in range(2 * cycles):
        if i in (1, 2):
            e.call("reload")
            e.step(5)
        if e.use(toggle)["result"] != "lever":
            raise ValueError("Missing lever")
        op = e.step(160, idle=True)
        if not op["idle"] or e.call("status")["entities"]:
            raise ValueError("Unsettled operation or item drops", i)
        frame = e.get(lo, hi)
        if i % 2 == 0:
            if any(frame.get(tr(p)) != "quartz_block" for p in opening):
                raise ValueError("Closed face", i)
            if closed is not None and frame != closed:
                raise ValueError("Inconsistent closed state", i)
            closed = frame
        elif frame != reference:
            raise ValueError("Wrong state after opening", i)
        timeline.append(op["ticked"])
    return dict(
        version=e.info["version"],
        offset=offset,
        steps=len(actions),
        permanent=len(actual),
        scaffold=[t["scaffold"] for t in rows if "scaffold" in t],
        delay_clicks=sum(t.get("clicks", 0) for t in rows),
        exact_start=True,
        exact_reset=True,
        cycles=cycles,
        idle_gt=timeline,
        actions=[dict(a, **t) for a, t in zip(actions, rows)],
    )


if __name__ == "__main__":
    e = Engine()
    try:
        report = test(e)
        atomic(ROOT / "results" / "q56.build.json", report)
        print({k: v for k, v in report.items() if k != "actions"})
    finally:
        e.close()
