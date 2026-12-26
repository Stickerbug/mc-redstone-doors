from compass import *


def testopen(s, tests, n=115, regress=False):
    inds, op, cl = prepare(s, [v[-1] for v in tests], False)
    print("ready", len(inds), flush=True)
    for j in range(4 if regress else 2):
        if not inds:
            break
        target = op if j % 2 else cl
        s.commands(*[setat(i, (1, 5, 0), target[i][1, 5, 0]) for i in inds])
        s.step(n)
        a = verify(s, inds, target)
        for i in a:
            print("fail", j, tests[i][:-1], sorted(a[i]), flush=True)
        if j == 0:
            fix = [
                i
                for i in inds
                if a.get(i)
                and a[i].issubset({(x, y) for x in range(3) for y in [-1, 0]})
            ]
            s.commands(
                *[
                    setat(i, (x, y, 0), target[i].get((x, y, 0), A))
                    for i in fix
                    for x, y in a[i]
                ]
            )
            s.step(87)
            a = verify(s, inds, target)
        inds = [k for k in inds if k not in a]
        print(
            "after manual correction" if j == 0 else "open pass",
            j,
            len(inds),
            [tests[i][:-1] for i in inds][:16],
            flush=True,
        )
    return inds


if __name__ == "__main__":
    s = Stock()
    try:
        turn_on()
        tests = [(v, w, joint(v, w)) for v in ("<.^^Iu",) for w in ("F",)]
        testopen(s, roll_all(tests))
    finally:
        s.close()
