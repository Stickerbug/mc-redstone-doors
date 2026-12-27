"""Assign every two-observer proposal a priority from its two single edit trials
and the original local connections. Uses no answer key or exact layout template.
The priority only affects ranking. The outcome of a pair is never used to sort it.
"""

import itertools as it, random, hashlib
from collections import Counter

DIR = "^>v<"


def key(t):
    return hashlib.sha256(t.encode()).hexdigest()


def rank(r):
    return r.get("rank", 10**5)


def solved(r):
    return r.get("win") in {2, 4} and rank(r) == 0


def shape(t):
    return tuple(t.get(k, -1) for k in ("op", "cl", "reset", "gt_open", "gt_close"))


def directions(t):
    w = len(t.split()[-1].split("/")[0])
    return {"<": -1, ">": 1, "^": -w - 1, "v": w + 1}


def wire(t, k, v, d):
    # Only a prior: an observer can move, or be used as a timer or support.
    # No hard deletion, even if initially facing outside.
    l0 = len(t) - len(t.split()[-1])

    def at(i):
        return t[i] if l0 <= i < len(t) else "/"

    read = at(k + d[v])
    out = at(k - d[v])
    edge = (read == "/") + (out == "/")
    x = 0
    if read in "lrduRDWUexypogjh":
        x += 2
    if read in "LNats12345678qFi":
        x += 1
    if read in DIR:
        if d[read] == -d[v]:
            x -= 4
        if read == v:
            x += 1
    if out in DIR:
        if out == v:
            x += 3
        else:
            x -= 2
    elif out in "lrduRDWUexypogjh":
        x += 2
    elif out in "NIQL#FJt12345678s":
        x += 1
    if read == ".":
        x -= 1
    if out == ".":
        x -= 2
    # A pushed observer can pulse even when it sees no in-frame cell.
    mobile = any(at(k + d[b]) == a for a, b in zip("rlud", "<>v^"))
    return x - (1 if mobile else 5) * edge


def features(start, table):
    d = directions(start)
    data = {}
    ref = table[start]
    grade = rank(ref)
    ident = shape(ref)
    sites = [k for k, v in enumerate(start) if v in DIR]
    for k in sites:
        z = wire(start, k, start[k], d)
        alts = {v: table[start[:k] + v + start[k + 1 :]] for v in DIR}
        num = Counter(shape(a) for a in alts.values())
        for v, r in alts.items():
            if v == start[k]:
                continue
            active = shape(r) != ident
            diff = wire(start, k, v, d) - z
            # A modification that changes the cycle while most alternatives
            # do nothing is worth retaining even if it temporarily worsens it.
            rarity = num[ident] - num[shape(r)]
            gain = grade - min(140, rank(r))
            sub = sum((ref[m] & ~r.get(m, 511)).bit_count() for m in ("op", "cl"))
            data[k, v] = (
                diff,
                rarity,
                active,
                gain,
                sub,
                r.get("op", 511),
                r.get("cl", 511),
                num[ident],
            )
    return data


def priorities(start, table):
    data = features(start, table)
    pairs = []
    for (i, v), (j, w) in it.combinations(list(data), 2):
        if i == j:
            continue
        ch = start[:i] + v + start[i + 1 : j] + w + start[j + 1 :]
        a, b = data[i, v], data[j, w]
        geo = a[0] + b[0]
        novel = a[1] + b[1]
        fresh = a[2] + b[2]
        gap = (a[5] & b[5]).bit_count() + (a[6] & b[6]).bit_count()
        prior = 3 * geo + 3 * novel + fresh

        def adj(x):
            return max(-8, min(24, x))

        relief = adj(a[3]) + adj(b[3])
        cont = prior + relief - 4 * gap
        links = (a[7] + b[7]) * 2 + 4 * novel + relief - 4 * gap
        combo = prior + links
        pairs.append(((geo, prior, cont, links, combo), ch, int(max(a[3], b[3]) <= 0)))
    return pairs


def evaluate(start, table, seeds):
    data = features(start, table)
    pairs = [
        (axes, solved(table[ch]), barrier)
        for axes, ch, barrier in priorities(start, table)
    ]
    selected = [ch for ch in pairs if ch[1]]
    trap = not any(not t[2] for t in selected)
    assert selected
    for seed in seeds:
        rng = random.Random(int(key(start)[:8], 16) + seed)
        dummy = list(data)
        rng.shuffle(dummy)
        rng.shuffle(pairs)

        # Locate the first complete repair, using tie order independent of success.
        def first(axis):
            best = max(x[0][axis] for x in selected)
            return (
                len(data)
                + 1
                + sum(x[0][axis] > best for x in pairs)
                + next(
                    i
                    for i, x in enumerate(x for x in pairs if x[0][axis] == best)
                    if x[1]
                )
            )

        yield trap, tuple(first(m) for m in range(5))


def edits(t, d):
    loc = [k for k, c in enumerate(t) if c in DIR]
    for sites in it.combinations(loc, d):
        for values in it.product(*(DIR.replace(t[k], "") for k in sites)):
            x = list(t)
            for k, c in zip(sites, values):
                x[k] = c
            yield "".join(x)


def benchmark(prior, palette, seeds=range(4), budget=96):
    tag = prior["healthy"]
    layouts = it.chain.from_iterable(edits(tag, d) for d in range(5))
    rows = [
        {k: v for k, v in zip(palette["fields"], r) if v is not None}
        for r in palette["rows"]
    ]
    flat = it.chain.from_iterable(palette["indices"])
    table = {c: rows[i] for c, i in zip(layouts, flat, strict=True)}
    cases = [
        c
        for c in edits(tag, 2)
        if "rank" in table[c]
        and not solved(table[c])
        and not any(solved(table[q]) for q in edits(c, 1))
    ]

    assert prior["cases_sha"] == key("\n".join(cases))
    labels = [
        "geometry",
        "geometry_and_rarity",
        "add_single_gain",
        "response_only",
        "combined",
    ]
    counts = {k: [[0, 0] for _ in seeds] for k in labels}
    trap_n = 0
    for c in cases:
        for i, (trap, ranks) in enumerate(evaluate(c, table, seeds)):
            if i == 0:
                trap_n += trap
            for k, r in zip(labels, ranks):
                counts[k][i][0] += r <= budget
                counts[k][i][1] += r <= budget and trap
    assert prior["counts"]["no_shortest_path_improves"] == trap_n
    return dict(n=len(cases), barriers=trap_n, hits=counts)
