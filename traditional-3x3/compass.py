from stockalt import *

basept = pt


def rot(s, turn):
    dirs = ["north", "east", "south", "west"]
    return re.sub(
        r"north|east|south|west", lambda x: dirs[(dirs.index(x[0]) + turn) % 4], s
    )


def co(i):
    return -9 + (i % 3) * 9, 11 * (i // 9), -9 + ((i // 3) % 3) * 9


def spin_pt(i, x, y, z=0):
    turn = i % 4
    return pos(transform((x - 1, y, z), turn, co(i)))


def roll(g, i):
    def func(closed):
        d = g(closed)
        return {p: rot(v, i) for p, v in d.items()}

    return func


def roll_all(tests):
    return [(*args, k, roll(g, k)) for *args, g in tests for k in range(4)]


def turn_on():
    global pt
    ps.pt = pt = spin_pt

    def spun(i, p, v):
        if v == E and p in [(-1, 0, 0), (-2, 1, 0)]:
            v = rot(E, i % 4)
        return setat(i, p, v)

    ps.setat = spun


if __name__ == "__main__":
    s = Stock()
    try:
        turn_on()
        tests = [
            (v, w, joint(v, w))
            for v in ("<.^^Iu", "..<LI^", "<L.^I.")
            for w in ("P", "F", "^", "N")
        ]
        rerun(s, roll_all(tests), True)
    finally:
        s.close()
