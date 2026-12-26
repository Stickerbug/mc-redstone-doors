from hall import *


def test(e, d, n=4):
    floor = hall(d)
    floor[1, 3, -3] = Q
    feet = [1.5, 84, -2.5]
    aim = [1.5, 85.25, 0.5]
    lo = (-5, 74, -6)
    hi = (6, 88, 6)
    live = shift(d, (0, 80, 0))
    key = lever(live)
    e.clear()
    e.set(live)
    e.set(shift(floor, (0, 80, 0)), mode="update")
    e.step(30, idle=True)
    orig = e.get(lo, hi)
    assert orig.items() >= live.items()

    def walk():
        checks = []
        for side in [1, -1]:
            for x in range(3):
                for zspeed in [0.155, 0.21]:
                    a = e.call(
                        "player_probe",
                        feet=(x + 0.5, 80, -2 if side == 1 else 3),
                        speed=zspeed * side,
                        jump_step=-1,
                    )
                    assert a["clear"]
                    a.update(
                        x=x,
                        direction=side,
                        speed=zspeed,
                        crossed=a["end_z"] * side > (2 if side > 0 else 1),
                    )
                    checks.append(a)
        return checks

    info = {
        "version": e.info["version"],
        "origin": [0, 80, 0],
        "mode": "ServerPlayer, survival, empty hand, no client",
        "action": "pick and gameMode.useItemOn",
        "feet": feet,
        "aim": aim,
        "observations": [],
    }
    for i in range(2 * n):
        t = e.call("player_probe", feet=feet, aim=aim, click=True)
        assert (
            t.get("clear")
            and t.get("consumed")
            and t.get("hit") == ", ".join(map(str, key))
        ), t
        r = e.step(72, idle=True)
        assert r["idle"] and not e.call("status")["entities"]
        f = e.get(lo, hi)
        if i % 2:
            assert f == orig
        else:
            assert all(f.get((x, 80 + y, z)) == Q for x, y, z in opening)
        if i < 2:
            tests = walk()
            assert all(test["crossed"] == bool(i % 2) for test in tests), tests
            t["walk"] = tests
        t["action"] = "open" if i % 2 else "close"
        info["observations"].append(t)
    return info
