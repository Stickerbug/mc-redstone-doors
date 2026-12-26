"""Write format 7.1 and check every cell with Litemapy's independent reader."""

from verify import *
import sys, time
from engine import R

sys.path.insert(0, str(R / "nbt"))
import nbtlib as nb
from nbtlib import Int, Long, String, List, Compound, LongArray
from litemapy import Schematic


def state(s):
    name, _, props = s.partition("[")
    result = Compound(Name=String("minecraft:" + name))
    if props:
        result["Properties"] = Compound(
            {
                v.split("=")[0]: String(v.split("=")[1])
                for v in props.rstrip("]").split(",")
            }
        )
    return result


def vec(d):
    return Compound({a: Int(i) for a, i in zip("xyz", d)})


def write(d, path, desc):
    path = Path(path)
    lo, hi, dims, vol = bounds(d)
    pal = {"air": 0}
    seq = []
    for y in range(lo[1], hi[1] + 1):
        for z in range(lo[2], hi[2] + 1):
            for x in range(lo[0], hi[0] + 1):
                k = d.get((x, y, z), "air")
                seq.append(pal.setdefault(k, len(pal)))
    bits = max(2, (len(pal) - 1).bit_length())
    val = sum(num << (i * bits) for i, num in enumerate(seq))
    arr = [
        ((val >> j) + (1 << 63)) % (1 << 64) - (1 << 63)
        for j in range(0, len(seq) * bits, 64)
    ]
    stamp = Long(int(time.time() * 1000))
    title = path.stem
    meta = Compound(
        Name=String(title),
        Author=String("redstonepedia / Codex"),
        Description=String(desc),
        RegionCount=Int(1),
        TotalVolume=Int(vol),
        TotalBlocks=Int(len(d)),
        TimeCreated=stamp,
        TimeModified=stamp,
        EnclosingSize=vec(dims),
    )
    block_entities = []
    for (x, y, z), block in d.items():
        kind = block.split("[")[0]
        if kind in ("dropper", "dispenser", "hopper", "furnace"):
            items = Compound(
                id=String("minecraft:" + kind),
                x=Int(x - lo[0]),
                y=Int(y - lo[1]),
                z=Int(z - lo[2]),
                Items=List[Compound](),
            )
            block_entities.append(items)
    reg = Compound(
        Position=vec((0, 0, 0)),
        Size=vec(dims),
        BlockStatePalette=List[Compound]([state(i) for i in pal]),
        BlockStates=LongArray(arr),
        TileEntities=List[Compound](block_entities),
        Entities=List[Compound](),
        PendingBlockTicks=List[Compound](),
        PendingFluidTicks=List[Compound](),
    )
    nb.File(
        dict(
            Version=Int(7),
            SubVersion=Int(1),
            MinecraftDataVersion=Int(5023),
            Metadata=meta,
            Regions=Compound({title: reg}),
        ),
        gzipped=True,
    ).save(str(path))
    s = Schematic.load(str(path))
    r = s.regions[title]
    assert len(r.tile_entities) == len(block_entities)
    for i in range(vol):
        pt = (i % dims[0], i // (dims[0] * dims[2]), i // dims[0] % dims[2])
        rel = tuple(a + b for a, b in zip(pt, lo))
        if r[pt].to_nbt() != state(d.get(rel, "air")):
            raise ValueError((pt, r[pt], d.get(rel)))
    print(path, lo, dims, "matched", vol, "cells")
