"""Necessary endpoint test for a *fixed* single-layer no-glue mechanism.

Labels have finite positional domains. Each possible piston origin adds push
edges along rays (even through empty gaps) and, if sticky, a pull edge. New
possible motor positions add more edges. The loose version keeps only the
initial quartz and piston bases, gives away every other cell, and allows
fictitious spacers in every ray. The tighter version recognizes known fixed
and conserved bodies and requires a possible vacancy at the end of a chain.
A failed matching means this restricted, block-conserving model cannot store
the blocks. A successful matching says nothing about simultaneous reachability.
This is NEVER a general impossibility test, nor a certification of a door.
"""

import collections

# r,l,d,u denote retracted sticky bases. j,h,e,g are their extended states.
MOTORS = "rjRlhWdeDugU"
FIXED = "FIHkJ"  # empty droppers, obsidian, hoppers and crafters
KEPT = "<>^vNBcCGLT_*$@P:i%zf"  # ignore leaves, breakables and carry no head


class Problem:
    def __init__(s, t):
        v = t.split()
        s.tag = t
        s.x, s.y, s.closed = map(int, v[:3])
        s.key = tuple(map(int, v[4:7]))
        rows = v[9].split("/")
        s.w, s.h = len(rows[0]), len(rows)
        s.board = "".join(rows)
        s.N = s.w * s.h
        s.hole = frozenset(s.index(x, y) for x in range(3) for y in range(3))
        s.delta = {
            c: r
            for g, r in zip(("rjR", "lhW", "deD", "ugU"), (1, -1, s.w, -s.w))
            for c in g
        }

    def index(s, x, y):
        return (s.y - y) * s.w + (x - s.x)

    def xy(s, j):
        return (s.x + j % s.w, s.y - j // s.w)

    def step(s, j, d):
        k = j + d
        if not 0 <= k < s.N or abs(k % s.w - j % s.w) > 1:
            return None
        return k

    def setup(s, loose=False, freer=False):
        # Freer also permits every normal base to pull.
        s.loose = loose
        s.freer = freer
        s.solid = set()
        s.motor = set()
        s.quartz = set()
        s.extra = set()
        for j, c in enumerate(s.board):
            if c in MOTORS:
                s.motor.add(j)
            elif c in "#Q":
                s.quartz.add(j)
            elif not loose and c in FIXED:
                s.solid.add(j)
            elif not loose and c in KEPT:
                s.extra.add(j)
        x, y, z = s.key
        if not loose and z == 0 and (s.x <= x < s.x + s.w and s.y - s.h < y <= s.y):
            s.solid.add(s.index(x, y))
        s.material = s.quartz | s.motor | s.extra | s.solid
        s.domain = {i: {i} for i in sorted(s.material)}
        s.reached = collections.defaultdict(set)
        for i in s.material - s.solid:
            s.reached[i] = {i}
        s.done = 0

    def closure(s, loose=False, freer=False):
        s.setup(loose, freer)
        # Find the least fixed point. Apply one iteration in parallel to avoid
        # the order of additions affecting the certain-occupancy mask.
        while True:
            fixed = {i for i, v in s.domain.items() if len(v) == 1}
            add = set()
            for m in s.motor:
                d = s.delta[s.board[m]]
                sticky = freer or s.board[m] not in "RWDU"
                for origin in s.domain[m]:
                    ray = []
                    p = origin
                    for _ in range(13):
                        p = s.step(p, d)
                        if p is None or p in s.solid:
                            break
                        ray.append(p)
                    if len(ray) < 2:
                        continue
                    if sticky and (loose or ray[0] not in fixed):
                        for i in s.reached[ray[1]]:
                            if i != m and ray[0] not in s.domain[i]:
                                add.add((i, ray[0]))
                    # The last cell of a push may be any non-forced site.
                    # Every unknown or unused cell may supply a spacer at will.
                    to = len(ray) - 1
                    if not loose:
                        while to > 0 and ray[to] in fixed:
                            to -= 1
                    for a, b in zip(ray[:to], ray[1:]):
                        for i in s.reached[a]:
                            if i != m and b not in s.domain[i]:
                                add.add((i, b))
            if not add:
                return
            for i, j in add:
                s.domain[i].add(j)
                s.reached[j].add(i)
            s.done += 1

    def match(s, opening=None):
        # Cover every real body. For a closing endpoint, also require every
        # door cell to have quartz. First cover the mandatory targets, then
        # augment the matching from the remaining unmatched bodies.
        if opening is None:
            opening = bool(s.closed)
        targets = {
            i: sorted(v if not opening and i in s.quartz else v - s.hole)
            for i, v in s.domain.items()
        }
        cnt = {}
        used = {}
        if not opening:

            def fill(j, seen):
                for i in s.quartz:
                    if j not in s.domain[i] or i in seen:
                        continue
                    seen.add(i)
                    if i not in cnt or fill(cnt[i], seen):
                        cnt[i] = j
                        used[j] = i
                        return True
                return False

            for j in sorted(s.hole):
                if not fill(j, set()):
                    return dict(ok=False, reason="unfillable", at=s.xy(j))

        def aug(i, seen):
            for j in targets[i]:
                if j in seen:
                    continue
                seen.add(j)
                if j not in used or aug(used[j], seen):
                    used[j] = i
                    cnt[i] = j
                    return True
            return False

        for i in sorted(targets, key=lambda a: len(targets[a])):
            if i in cnt:
                continue
            seen = set()
            if not aug(i, seen):
                who = {i} | {used[j] for j in seen}
                assert set().union(*(set(targets[w]) for w in who)) == seen and len(
                    seen
                ) < len(who)
                return dict(
                    ok=False,
                    reason="packing",
                    sources=[(*s.xy(q), s.board[q]) for q in sorted(who)],
                    destinations=[s.xy(q) for q in sorted(seen)],
                )
        assert len(used) == len(s.domain) and len(cnt) == len(used)
        assert all(used[cnt[i]] == i and cnt[i] in t for i, t in targets.items())
        assert opening or all(j in used and used[j] in s.quartz for j in s.hole)
        return dict(ok=True)

    def check(s, loose=False, freer=False):
        s.closure(loose, freer)
        return s.match()


def constant(t):
    # Independent first-change certificate. Use the computed stationary set as
    # a guess only. Check all rays from scratch, with arbitrary spacers.
    m = Problem(t)
    test = m.check()
    solid = m.solid
    fixed = {i for i, v in m.domain.items() if len(v) == 1}
    assert m.motor <= fixed
    edges = collections.defaultdict(set)
    rays = []
    for i in sorted(m.motor):
        c = m.board[i]
        d = m.delta[c]
        p = i
        ray = []
        while (p := m.step(p, d)) is not None and p not in solid:
            ray.append(p)
        pushes = []
        pulls = []
        for j, k in enumerate(ray[:-1]):
            if any(l not in fixed for l in ray[j + 1 :]):
                assert k not in fixed, ("could dislodge", m.xy(k), c, m.xy(i))
                pushes.append([m.xy(k), m.xy(ray[j + 1])])
                edges[k].add(ray[j + 1])
        if c not in "RWDU" and len(ray) >= 2 and ray[0] not in fixed:
            assert ray[1] not in fixed
            pulls.append([m.xy(ray[1]), m.xy(ray[0])])
            edges[ray[1]].add(ray[0])
        rays.append(
            dict(
                position=m.xy(i),
                motor=c,
                ray=[m.xy(q) for q in ray],
                push=pushes,
                pull=pulls,
            )
        )
    R = set(m.hole)
    while True:
        longer = R | {j for q in R for j in edges[q]}
        if longer == R:
            break
        R = longer
    slots = sorted(m.xy(i) for i in R - m.hole)
    assert len(slots) < 9 and not test["ok"]
    return dict(
        tag=t,
        anchors=[(*m.xy(i), m.board[i]) for i in sorted(fixed)],
        solid=[m.xy(i) for i in sorted(solid)],
        rays=rays,
        reachable_outside=slots,
        capacity=len(slots),
        subset=test,
    )
