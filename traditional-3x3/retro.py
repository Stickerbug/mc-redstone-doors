"""Test a 7x7 mechanical subassembly on the release from the advertised record."""

from engine import R
import subprocess, queue, threading, socket, sys, pathlib, tempfile, time, re
from flame import *

root = pathlib.Path(__file__).resolve().parent


class Stock:
    def __init__(self, v="1.21.1"):
        self.jar = (
            (root / "work/mc121/server.jar") if v == "1.21.1" else R / "server.jar"
        )
        self.tmp = tempfile.TemporaryDirectory(dir=R / "dedicated")
        self.dir = Path(self.tmp.name)
        self.version = v
        # Only the user's already-approved verification directory. Never put the agreement in an export.
        (self.dir / "eula.txt").write_text((R / "dedicated/eula.txt").read_text())
        with socket.socket() as so:
            so.bind(("127.0.0.1", 0))
            port = so.getsockname()[1]
        (self.dir / "server.properties").write_text(
            """server-ip=127.0.0.1
online-mode=true
enable-query=false
enable-rcon=false
spawn-protection=0
gamemode=creative
level-type=minecraft:flat
generator-settings={"layers":[{"block":"minecraft:bedrock","height":1}],"biome":"minecraft:plains"}
generate-structures=false
difficulty=peaceful
view-distance=3
simulation-distance=3
sync-chunk-writes=false
max-players=1
server-port="""
            + str(port)
            + "\n"
        )
        self.q = queue.Queue()
        self.proc = subprocess.Popen(
            [
                R / "jdk/bin/java",
                "-XX:ActiveProcessorCount=2",
                "-Xmx1350m",
                "-jar",
                self.jar,
                "nogui",
            ],
            cwd=self.dir,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
        )
        self.log = open(root / "work" / ("retro-" + v + ".log"), "w")

        def reader():
            try:
                for l in self.proc.stdout:
                    self.log.write(l)
                    self.log.flush()
                    self.q.put(l.strip())
            finally:
                self.q.put(None)

        self.thread = threading.Thread(target=reader, daemon=True)
        self.thread.start()
        self.n = 0
        print(self.collect("For help, type")[-1], flush=True)
        self.commands("forceload add -16 -16 15 15", "tick freeze", "tick rate 100")

    def collect(self, key):
        out = []
        while True:
            line = self.q.get(timeout=95)
            if line == None:
                raise RuntimeError(out[-14:])
            if key in line:
                return out + [line]
            out.append(line)

    def commands(self, *cmds):
        self.n += 1
        k = f"BATCH_DONE_{self.n}_"
        self.proc.stdin.write("\n".join(cmds) + f"\nsay {k}\n")
        self.proc.stdin.flush()
        lines = self.collect(k)
        for line in lines:
            if any(
                t in line.lower()
                for t in (
                    "incorrect argument",
                    "unknown or incomplete",
                    "not loaded",
                    "expected ",
                    "<--[here]",
                    "unknown block",
                    "unexpected error",
                )
            ):
                raise ValueError(line)
        return lines[:-1]

    def clock(self):
        return int(
            next(
                re.search("time is (\\d+)", line).group(1)
                for line in self.commands("time query gametime")
                if "time is " in line
            )
        )

    def step(self, n):
        t = self.clock()
        self.commands("tick step " + str(n))
        while True:
            c = self.clock() - t
            if c >= n:
                break
        if c != n:
            raise RuntimeError("timing error", n, c)

    def close(self):
        if self.proc.poll() == None:
            self.proc.stdin.write("stop\n")
            self.proc.stdin.flush()
            try:
                self.proc.wait(timeout=24)
            except subprocess.TimeoutExpired:
                self.proc.terminate()
                self.proc.wait()
        self.thread.join()
        self.log.close()
        self.tmp.cleanup()


def pos(p):
    x, y, z = p
    return f"{x} {80 + y} {z}"


def setup(s):
    cmds = []
    for xoff in [-7, 3]:
        for i, lg in enumerate((ou, od, ou, ou, ou)):
            d = gate49(lg=lg, g="none")
            d[-2, 4, 0] = Z0 if i == 2 else Z4
            if i == 3:
                d[-2, 0, 0] = f("piston", "d")
                del d[-2, -1, 0]
            if i == 4:
                d[-2, 3, 0] = N
            d = {p: v for p, v in d.items() if p[0] < 3}
            # Complete the torch only after the first layer is in place.
            d[-1, 3, 0] = d.pop((-1, 3, 0))
            if xoff == -7:
                d[-1, 3, 0] = wt("r", True)
            else:
                d[-1, 3, 0] = wt("r", False)
            for p, v in shift(d, (xoff, 0, i * 5 - 10)).items():
                cmds.append("setblock " + pos(p) + " " + v)
    s.commands(*cmds)


def measure(s):
    cmds = []
    for xo in [-7, 3]:
        for i in range(5):
            for j, (x, y, k) in enumerate(
                [
                    (-2, 1, "sticky_piston[extended=true]"),
                    (-1, 1, "quartz_block"),
                    (0, 1, "quartz_block"),
                    (-2, 3, "redstone_lamp[lit=true]"),
                    (-1, 3, "redstone_wall_torch[lit=true]"),
                    (-2, 2, "observer[powered=true]"),
                    (-2, 0, "piston[extended=true]"),
                    (-2, 4, "redstone_wire[power=15]"),
                    (-1, 2, "sticky_piston[extended=true]"),
                ]
            ):
                t = pos((xo + x, y, i * 5 - 10))
                cmds.append(f"execute if block {t} {k} run say PAT{int(xo > 0)}{i}{j}")
    out = [["."] * 9 for _ in range(10)]
    for l in s.commands(*cmds):
        if "PAT" in l:
            a, b, j = map(int, l.split("PAT")[-1].strip()[:3])
            out[5 * a + b][j] = "LqQlTApwV"[j]
    return ["".join(a) for a in out]


def main(s):
    s.step(10)
    setup(s)
    for t in [0, 45, 230]:
        if t:
            s.step(t)
        print("setup", t, measure(s), flush=True)
    s.commands(
        *[
            f"setblock {pos((xo + xp, 1, i * 5 - 10))} {st}"
            for xo in [-7, 3]
            for i in range(5)
            for xp, st in [(0, "air"), (-1, Q)]
        ]
    )
    s.step(16)
    print("normalized", measure(s), flush=True)
    s.commands(
        *[
            "setblock "
            + pos((xo + 1, 5, i * 5 - 10))
            + " lever[face=floor,facing=east,powered=true]"
            for xo in [-7, 3]
            for i in range(5)
        ]
    )
    last = 0
    data = {}
    for t in [1, 3, 5, 7, 9, 10, 12, 17, 22, 33, 37, 39, 41, 44, 52, 84, 230]:
        s.step(t - last)
        last = t
        r = measure(s)
        print("close", t, r, flush=True)
        data[t] = r
    atomic(root / "work" / ("retro" + s.version + ".json"), data)


if __name__ == "__main__":
    s = Stock(sys.argv[1] if len(sys.argv) > 1 else "1.21.1")
    try:
        main(s)
    finally:
        s.close()
