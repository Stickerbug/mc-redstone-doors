from stockgate import *


def joint(corner="<.^^Iu", d1="P", d2="^", base="R.<uu>W", z="Q", f0="F"):
    def f(st=False):
        h = scgate(corner, st)
        for (x, y), v in [
            ((-2, 0), d1),
            ((-2, -1), d2),
            ((4, -1), z),
            ((-1, -1), f0),
        ] + [((x - 2, -2), c) for x, c in enumerate(base)]:
            if v == "P":
                continue
            val = keymap[v] if v in keymap else v
            if val == A:
                h.pop((x, y, 0), None)
            else:
                h[x, y, 0] = val
        return h

    return f


if __name__ == "__main__":
    s = Stock()
    try:
        keys = ["<.^^Iu", "..<LI^"]
        setups = [joint(k, wall) for k in keys for wall in ("P", "F", "^", "N")]
        inds, a, b = prepare(s, setups)
        print("ready", inds, flush=True)
        for i in inds:
            print("test", i, keys[i // 4], ["P", "F", "^", "N"][i % 4], flush=True)
        s.commands(*[setat(i, (1, 5, 0), b[i][1, 5, 0]) for i in inds])
        tests = [
            ("LX", -2, 1, "sticky_piston[extended=true]"),
            ("LY", -2, -1, "observer[powered=true]"),
            ("Y", -2, -2, "piston[extended=true]"),
            ("Z", 4, -2, "piston[extended=true]"),
            ("R", 4, 1, "sticky_piston[extended=true]"),
            ("0", 0, -2, "sticky_piston[extended=true]"),
            ("1", 1, -2, "sticky_piston[extended=true]"),
            ("2", 2, -2, "sticky_piston[extended=true]"),
        ]
        seq = series(s, inds, n=60, tests=tests)
        for i in inds:
            print("seq", i, seq[i], flush=True)
        print(verify(s, inds, b), flush=True)
    finally:
        s.close()
