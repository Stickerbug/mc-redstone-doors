"""Controller for the redstonepedia Java bridge. Public coordinates are absolute."""

import subprocess, json, tempfile, base64, os, atexit
from pathlib import Path

ROOT = Path(__file__).resolve().parent
R = ROOT / ".runtime"


def decode(r, frame=None):
    x, y, z = r["from"]
    w, h, d = r["size"]
    pal = [s.removeprefix("minecraft:") for s in r["palette"]]
    air = pal.index("air") if "air" in pal else -1
    data = memoryview(base64.b64decode(r["data"] if frame is None else frame)).cast("H")
    return {
        (x + i % w, y + i // (w * d), z + i // w % d): pal[j]
        for i, j in enumerate(data)
        if j != air
    }


class Engine:
    def __init__(self, chunks=(-1, -1, 0, 0)):
        self.tmp = tempfile.TemporaryDirectory(dir=R)
        self.log = open(Path(self.tmp.name) / "log", "w+")
        self.proc = subprocess.Popen(
            [
                R / "jdk/bin/java",
                "-XX:ActiveProcessorCount=2",
                "-XX:+UseSerialGC",
                "-Xmx1400m",
                "-Dlog4j.configurationFile="
                + str(ROOT / "vendor/bridge/mctas-log4j2.xml"),
                "-cp",
                (R / "classpath").read_text().strip(),
                "dev.vjeux.mctas.bridge.Main",
                "--universe",
                self.tmp.name,
            ],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=self.log,
            text=True,
            cwd=self.tmp.name,
        )
        atexit.register(self.close)
        self.sandbox = 0
        self.info = self.read()
        if self.info.get("version") != "26.3":
            raise ValueError(self.info)
        self.sandbox = self.call("create", chunks=chunks)["sandbox"]

    def close(self):
        if self.proc.stdin.closed:
            return
        self.proc.stdin.close()
        try:
            self.proc.wait(timeout=6)
        except subprocess.TimeoutExpired:
            self.proc.kill()
            self.proc.wait()
        self.log.close()
        self.tmp.cleanup()

    def read(self):
        s = self.proc.stdout.readline()
        if not s:
            self.log.seek(0)
            raise RuntimeError(self.log.read()[-2000:])
        r = json.loads(s)
        if not r.get("ok", True):
            raise ValueError(r)
        return r

    def call(self, op, **kw):
        self.proc.stdin.write(
            json.dumps(dict(op=op, sandbox=self.sandbox, **kw)) + "\n"
        )
        self.proc.stdin.flush()
        return self.read()

    def clear(self):
        return self.call("clear")

    def set(self, d, mode="raw"):
        return self.call("set", blocks=[[*p, s] for p, s in d.items()], mode=mode)

    def use(self, p):
        return self.call("use", pos=p)

    def step(self, ticks=1, idle=False, **kw):
        return self.call("step", ticks=ticks, until_idle=idle, **kw)["results"][0]

    def get(self, a, b):
        return decode(self.call("get", **{"from": a, "to": b}))

    def trace(self, a, b, ticks=100):
        r = self.step(ticks, idle=True, record={"from": a, "to": b})
        return [decode(r, f) for f in r["frames"]]


if __name__ == "__main__":
    e = Engine()
    e.set(
        {
            (0, -1, 0): "stone",
            (0, 0, 0): "lever[face=floor]",
            (1, 0, 0): "sticky_piston[facing=east]",
            (2, 0, 0): "quartz_block",
        }
    )
    print(e.info, e.use((0, 0, 0)), e.trace((0, 0, 0), (4, 0, 0)), flush=True)
    e.close()
