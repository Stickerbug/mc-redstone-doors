"""One surface control. The alternative drives that same contact with a repeater."""

from verify import lever


def topinput(d, mode=0):
    b = d.copy()
    x, y, z = key = lever(b)
    if not mode:
        return b, key
    if mode == 1:
        b[key] = "stone"
        b[x, y, z - 1] = "repeater[delay=1,facing=north,locked=false,powered=false]"
        b[x, y - 1, z - 1] = "glass"
        b[x, y, z - 2] = "stone"
        b[x, y, z - 3] = "lever[face=wall,facing=north,powered=false]"
        return b, (x, y, z - 3)
    raise ValueError(mode)
