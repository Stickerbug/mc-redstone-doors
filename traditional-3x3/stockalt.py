from joint49 import *


def alts(c="<.^^Iu", walls=("P", "F", "^", "N")):
    for wall in walls:
        for y in ("R", "r"):
            for z in ("W", "l"):
                for u in (".<uu>", "<uu>."):
                    text = y + u + z
                    h = joint(c, wall, "^", text)
                    yield c, wall, text, h


def rerun(s, arr, verbose=False):
    fs = [r[-1] for r in arr]
    inds, op, cl = prepare(s, fs, False)
    print("ready", len(inds), [arr[k][:-1] for k in inds][:5], flush=True)
    for j in range(6):
        if not inds:
            break
        target = op if j % 2 else cl
        s.commands(*[setat(i, (1, 5, 0), target[i][1, 5, 0]) for i in inds])
        s.step(110)
        a = verify(s, inds, target)
        for i in a:
            if verbose or j > 0 or len(a[i]) <= 2:
                print("fail", j, arr[i][:-1], sorted(a[i]), flush=True)
        inds = [k for k in inds if k not in a]
        print("pass", j, len(inds), [arr[i][:-1] for i in inds][:12], flush=True)
    return inds


if __name__ == "__main__":
    s = Stock()
    try:
        rerun(s, [*alts(), *alts("..<LI^")])
    finally:
        s.close()
