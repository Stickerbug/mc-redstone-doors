"""Classify per-wire neighbour notifications in the default Java 26.3 wire evaluator."""

from verify import *
from matrix import transform, one
from collections import Counter
from functools import lru_cache

# Center inserted first, then Direction.values(). Stable sorting preserves tied indices.
NEIGH = (0, -31, 31, -961, 961, -1, 1)
LIM = 1 << 20


def code(q):
    x, y, z = q
    return x + 31 * y + 961 * z


@lru_cache(None)
def perm(h):
    def bucket(v):
        return ((v >> 16) ^ v) & 15

    return bytes(sorted(range(7), key=lambda k: bucket(h + NEIGH[k])))


def classes(d, turn, extra=False, only=None):
    wires = sorted(
        p
        for p, v in d.items()
        if v.startswith("redstone_wire") and (only is None or only(p))
    )
    # External repeater drives a stone block directly. There is no extra wire.
    offsets = [code(transform(p, turn, (0, 0, 0))) for p in wires]
    # With a fixed low nibble only crossing a 16-bit boundary can change a bucket.
    cuts = sorted(
        {(-(delta + w)) % 65536 for delta in offsets for w in NEIGH} | {0, 65536}
    )
    signatures = {}
    for start, stop in zip(cuts, cuts[1:]):
        for h0 in range(start, min(stop, start + 16)):
            for high in range(16):
                h = h0 + 65536 * high
                sig = b"".join(perm(h + w) for w in offsets)
                count = (stop - 1 - h0) // 16 + 1
                if sig not in signatures:
                    signatures[sig] = [h, 0]
                signatures[sig][1] += count
    assert sum(m for h, m in signatures.values()) == LIM
    return signatures
