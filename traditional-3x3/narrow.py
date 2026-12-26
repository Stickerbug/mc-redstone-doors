from pack49 import *


def n48(right=False, sp=False):
    rows = {
        4: [None, D, D, D, None, None],
        3: [None, Q, Q, Q, D, None],
        2: [None, None, None, None, Q, None],
        1: [E, None, None, None, Q, W],
        0: [None, None, None, None, Q, W],
        -1: [None, Q, Q, Q, W, None],
        -2: [None, U, U, None, None, None],
        -3: [None, None, U, None, None, None],
    }
    h = layout(rows, lo=-1)
    h[1, 5, 0] = "lever[face=floor,facing=east,powered=false]"
    return h


def n48plan(k=8):
    # 2gt sticky pulses
    names = {
        "R": (4, 1),
        "V": (3, 3),
        "K": (-1, 1),
        "X": (4, 0),
        "H": (3, -1),
        "B": (0, -2),
        "C": (1, -2),
        "T": (1, -3),
        "I": (1, -1),
    }

    def plan(txt):
        return [
            (j, [(on, *names[p]) for p in a])
            for a in txt.split()
            for on, j in [(1, 2), (0, k - 2)]
        ]

    # ** T only used opening, close use C twice **
    return plan("BX C K H C R V R") + plan("BX R V K R C H T I T C")


def nsolve(s, k=7, typ=0):
    names = {
        "R": (4, 1),
        "V": (3, 3),
        "K": (-1, 1),
        "X": (4, 0),
        "H": (3, -1),
        "B": (0, -2),
        "C": (1, -2),
        "T": (1, -3),
        "I": (1, -1),
    }
    return [
        (j, [(on, *names[p]) for p in a])
        for a in s.split()
        for on, j in [(1, 2), (0, k - 2)]
    ]


def wing48(a=L, c=ou, b=Q, g=ow, k="iron_bars[east=true]", stage="close"):
    d = n48()
    d[-1, 3, 0] = k
    d[-1, 2, 0] = ou
    d[3, 4, 0] = g
    d[4, 4, 0] = a
    d[4, 3, 0] = c
    d[4, 2, 0] = b
    if stage == "open":
        d[1, 5, 0] = "lever[face=floor,facing=east,powered=true]"
        for x in range(3):
            d[x, 4, 0] = "sticky_piston[extended=true,facing=down]"
            d[x, 3, 0] = "piston_head[type=sticky,facing=down]"
            for y in range(3):
                d[x, y, 0] = Q
                d.pop((3, y, 0), None)
            d.pop((x, -1, 0))
    return d


def dual48():
    return layout(
        {
            5: [None, None, "lever[face=floor,facing=east,powered=false]"],
            4: [None, D, D, D, None, None],
            3: [None, Q, Q, Q, None, None],
            1: [E, None, None, None, Q, W],
            0: [E, None, None, None, Q, W],
            -1: [E, Q, Q, Q, Q, W],
            -2: [None, None, U, U, None, None],
            -3: [None, None, U, U, None, None],
        },
        lo=-1,
    )


def dplan(s, k=8):
    names = {
        "A": (-1, 1),
        "R": (4, 1),
        "L": (-1, -1),
        "H": (4, -1),
        "C": (1, -2),
        "D": (2, -2),
        "T": (1, -3),
        "U": (2, -3),
        "P": (1, -1),
        "G": (2, -1),
    }
    return [
        (j, [(on, *names[p]) for p in a])
        for a in s.split()
        for on, j in [(1, 2), (0, k - 2)]
    ]
