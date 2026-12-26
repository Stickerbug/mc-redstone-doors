"""Witnesses for the relaxed independent-actuator problem. Not one-input builds."""

from narrow import *
from thin import rd


def replay42():
    steps = {m: defaultdict(dict) for m in ["open", "close"]}
    for ln in Path("ref/a3s.ideal").read_text().splitlines():
        if not (ln.startswith("open ") or ln.startswith("close ")):
            continue
        kind, t, m, x, y, z, *_ = ln.split()
        steps[kind][int(t)][int(x), int(y), int(z)] = B if m == "set" else A
    return steps


def replay48():
    # The roof is actually toggled by its lever. All other inputs are independent.
    plan = "RC VH KB C R X R V K R X B C H T I T C".split()
    steps = {m: defaultdict(dict) for m in ["open", "close"]}
    for m, g in (("close", plan[:6]), ("open", plan[6:])):
        t = 5
        for dur, actions in nsolve(" ".join(g)):
            for sign, x, y in actions:
                steps[m][t][x, y, 1] = B if sign else A
            t += dur
    return steps


def spec(tag):
    if tag in ("a3s", "q35"):
        h = rd("a3s")
        del h[lever(h)]
        if tag == "q35":
            h = {p: v for p, v in h.items() if p[1] >= 0 and p != (-2, 4, 0)}
        return h, replay42(), ["open", "close"]
    if tag == "n48":
        return n48(), replay48(), ["close", "open"]
    raise ValueError(tag)


def run_witness(
    e, tag, n=2, rotation=0, origin=(0, 75, 0), verbose=0, record=True, extra=None
):
    h, sched, kinds = spec(tag) if extra is None else extra
    X = lambda p: transform(p, rotation, origin)
    h0 = {
        k: v.removeprefix("minecraft:")
        for k, v in zip(
            h, e.call("rotate", turns=rotation, states=list(h.values()))["states"]
        )
    }
    leverkey = next((k for k, t in h0.items() if t.startswith("lever[")), None)
    e.clear()
    e.set({X(k): v for k, v in h0.items()})
    e.step(6, idle=True)
    a, b, dims, volume = bounds(set(h) | opening)
    lo, hi, *_ = bounds([X(p) for p in set(h) | opening])
    lo = tuple(v - 2 for v in lo)
    hi = tuple(v + 2 for v in hi)

    def rev(k):
        return transform(
            tuple(v - u for v, u in zip(k, origin)), (4 - rotation) % 4, (0, 0, 0)
        )

    def image(frame):
        return {rev(k): v for k, v in frame.items()}

    start = image(e.get(lo, hi))
    allp = set(required(start))
    allp0 = set(counted(start))
    expected = {kinds[-1]: start}
    last = None
    res = []
    seq = []
    for c in range(n):
        for m in kinds:
            lastAt = 0
            states = 0
            idle = False
            found = None
            if leverkey is not None:
                assert e.use(X(leverkey))["result"] == "lever"
            for t, u in sorted(sched[m].items()) + [(max(sched[m]) + 9, {})]:
                if t > lastAt:
                    r = e.step(t - lastAt, record={"from": lo, "to": hi})
                    for j, f in enumerate(r["frames"], lastAt + 1):
                        a1 = image(decode(r, f))
                        inner = {p: v for p, v in a1.items() if p[2] == 0}
                        allp.update(required(inner))
                        allp0.update(counted(inner))
                        # No mechanism outside the plane. All external power sources are explicitly recorded.
                        assert all(
                            p[2] == 0 or p[2] == 1 and v == B for p, v in a1.items()
                        )
                        if inner != last:
                            states += 1
                            if verbose == 2:
                                print(c, m, j, show(inner, a[0], b[0], b[1], a[1]))
                            if record and c == 0:
                                seq.append(
                                    dict(
                                        phase=m,
                                        gt=j,
                                        plane=[
                                            [x, y, z, st]
                                            for (x, y, z), st in sorted(inner.items())
                                        ],
                                    )
                                )
                            last = inner
                        valid = (
                            not (set(inner) & opening)
                            if m == "open"
                            else count(inner) == 9
                        )
                        if not valid:
                            found = None
                        elif found == None:
                            found = j
                if u:
                    e.set({X(k): v for k, v in u.items()}, mode="update")
                lastAt = t
            idle = e.step(1, idle=True)["idle"]
            assert image(e.get(lo, hi)) == last
            if verbose:
                print(
                    tag,
                    c,
                    m,
                    "stable",
                    found,
                    "end",
                    lastAt,
                    "idle",
                    idle,
                    show(last, a[0], b[0], b[1], a[1]),
                )
            assert found is not None, (tag, m, show(last, a[0], b[0], b[1], a[1]))
            assert idle and not e.call("status")["entities"] and len(a1) == len(last)
            expected.setdefault(m, last)
            assert last == expected[m], (
                m,
                sorted(set(last.items()) ^ set(expected[m].items()))[:10],
            )
            res.append(
                dict(
                    cycle=c + 1,
                    operation=m,
                    stable_aperture=found,
                    end=lastAt,
                    distinct_steps=states,
                )
            )
    sizes = bounds(allp)
    s2 = bounds(allp0)
    data = dict(
        name=tag,
        model="independent inputs with external test blocks, not a one-input door",
        version=e.info["version"],
        origin=origin,
        rotation=90 * rotation,
        volume_model=sizes,
        volume_without_passage=s2,
        closed_quartz=count(expected["close"]),
        open_clear=not bool(opening & set(expected["open"])),
        mechanical_blocks=sum(not v.startswith("lever[") for v in start.values()),
        cycles=n,
        reset=True,
        results=res,
    )
    if record:
        data.update(
            start=[[x, y, z, v] for (x, y, z), v in sorted(start.items())],
            phases=kinds,
            stimulus={
                m: [
                    [t, x, y, z, st]
                    for t, d in sorted(si.items())
                    for (x, y, z), st in d.items()
                ]
                for m, si in sched.items()
            },
            changes=seq,
        )
        atomic(Path("proof") / (tag + ".json"), data)
    return data


if __name__ == "__main__":
    e = Engine()
    try:
        out = []
        for tag in sys.argv[1:] or ["a3s", "q35", "n48"]:
            for k in range(4):
                r = run_witness(e, tag, 4, k, (k - 1, 72 + k, k - 3), record=k == 0)
                print(
                    tag, k, r["volume_model"][2:], r["cycles"], r["reset"], flush=True
                )
                out.append(
                    {
                        i: v
                        for i, v in r.items()
                        if i not in ["changes", "stimulus", "start"]
                    }
                )
        atomic("proof/mechanics.json", out)
    finally:
        e.close()
