"""Clean vanilla 26.3 server, private loopback only. The caller must have accepted Mojang EULA."""

from engine import R
from pathlib import Path
import re, time, subprocess, threading, queue, tempfile, socket, sys
from verify import load, lever, DIR, opening


def xyz(p):
    x, y, z = p
    return f"{x} {y + 80} {z}"


def plus(p, q, n=1):
    return tuple(a + n * b for a, b in zip(p, q))


def server(d, cycles=3, hold=50, closed_map=None, open_clicks=(), lever_only=False):
    if len(open_clicks) % 2 or any(
        t <= s for t, s in zip(open_clicks, (0, *open_clicks))
    ):
        raise ValueError("Bad timings")
    base = R / "dedicated"
    if not (base / "eula.txt").exists():
        raise RuntimeError(
            "请先阅读并同意 Minecraft EULA，仅本机使用 .runtime/dedicated/eula.txt"
        )
    result = {
        "version": "26.3",
        "type": "official dedicated server, new flat world, tick rate 20",
        "hold_gt_min": hold,
        "cycles": cycles,
        "tests": [],
    }
    with tempfile.TemporaryDirectory(dir=base) as td:
        p = Path(td)
        (p / "eula.txt").write_text((base / "eula.txt").read_text())
        with socket.socket() as s:
            s.bind(("127.0.0.1", 0))
            port = s.getsockname()[1]
        (p / "server.properties").write_text(f"""server-ip=127.0.0.1
server-port={port}
online-mode=true
enable-query=false
enable-rcon=false
spawn-protection=0
gamemode=creative
level-type=minecraft:flat
generator-settings={{"layers":[{{"block":"minecraft:bedrock","height":1}}],"biome":"minecraft:plains"}}
generate-structures=false
difficulty=peaceful
view-distance=3
simulation-distance=3
sync-chunk-writes=false
max-players=1
""")
        proc = subprocess.Popen(
            [
                R / "jdk/bin/java",
                "-XX:ActiveProcessorCount=2",
                "-Xmx1500m",
                "-jar",
                R / "server.jar",
                "nogui",
            ],
            cwd=p,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
        )
        q = queue.Queue()
        log = open(base / ("latest" + str(len(d)) + ".log"), "w")

        def reader():
            for l in proc.stdout:
                log.write(l)
                log.flush()
                q.put(l.strip())
            q.put(None)

        thread = threading.Thread(target=reader, daemon=True)
        thread.start()

        def collect(until):
            lines = []
            while True:
                line = q.get(timeout=90)
                if line is None:
                    raise RuntimeError(lines[-10:])
                lines.append(line)
                if until in line:
                    return lines

        k = 0

        def cmds(*cmd):
            nonlocal k
            k += 1
            tag = f"BATCH_DONE_{k}_"
            proc.stdin.write("\n".join(cmd) + f"\nsay {tag}\n")
            proc.stdin.flush()
            out = collect(tag)
            for l in out:
                if any(
                    t in l.lower()
                    for t in (
                        "incorrect argument",
                        "unknown or incomplete",
                        "not loaded",
                        "expected ",
                        "<--[here]",
                        "failed to set",
                        "unknown block",
                        "unexpected error",
                    )
                ):
                    raise ValueError(l)
            return out

        def tick():
            rows = cmds("time query gametime")
            return int(
                next(
                    re.search("time is (\\d+)", l).group(1)
                    for l in rows
                    if "time is " in l
                )
            )

        def wait(n):
            start = tick()
            while tick() - start < n:
                time.sleep(0.20)

        def advance(n):
            before = tick()
            cmds(f"tick step {n}")
            deadline = time.monotonic() + max(20, n / 5)
            while (elapsed := tick() - before) < n:
                if time.monotonic() > deadline:
                    raise TimeoutError("tick step", n, elapsed)
                time.sleep(0.10)
            if elapsed != n:
                raise ValueError("overshoot", elapsed, n)

        def check(points):
            out = cmds(
                *[
                    f"execute unless block {xyz(pt)} {v} run say MISMATCH {xyz(pt)} {v}"
                    for pt, v in points.items()
                ],
                "execute if entity @e[type=item] run say MISMATCH drop",
            )
            fail = [l.split("MISMATCH ")[-1] for l in out if "MISMATCH" in l]
            if fail:
                raise ValueError(fail[:10])

        try:
            print(collect("For help, type")[-1], flush=True)
            cmds("forceload add -16 -16 15 15")
            time.sleep(1)
            if open_clicks:
                cmds("tick freeze")
                result["open_input_toggles_gt"] = [0, *open_clicks]
                result["clock"] = "vanilla tick freeze and tick step"
            L = lever(d)
            if lever_only and open_clicks:
                raise ValueError("Single toggle required")
            for mode in ["lever"] if lever_only else ["repeater"]:
                blocks = d.copy()
                if lever_only:
                    power = L
                    result["input"] = (
                        "Only the built-in lever is changed by setblock. No other sources."
                    )
                else:
                    blocks[L] = "stone"
                    blocks[plus(L, (0, 0, -1))] = (
                        "repeater[facing=north,delay=1,locked=false,powered=false]"
                    )
                    blocks[plus(L, (0, -1, -1))] = "glass"
                    power = plus(L, (0, 0, -2))
                cmds(
                    "fill -13 66 -6 13 96 6 air strict",
                    *[f"setblock {xyz(pt)} {v} strict" for pt, v in blocks.items()],
                )
                advance(10) if open_clicks else wait(10)
                check(blocks)
                for i in range(cycles * 2):
                    closed = i % 2 == 0
                    if lever_only:
                        state = (closed_map if closed else d)[L]
                        cmds("setblock " + xyz(L) + " " + state)
                    else:
                        cmds(
                            "setblock "
                            + xyz(power)
                            + " "
                            + ("redstone_block" if closed else "air")
                        )
                    if open_clicks:
                        last = 0
                        if not closed:
                            for t, power_on in zip(
                                open_clicks,
                                [True, False] * (len(open_clicks) // 2),
                                strict=True,
                            ):
                                advance(t - last)
                                cmds(
                                    "setblock "
                                    + xyz(power)
                                    + " "
                                    + ("redstone_block" if power_on else "air")
                                )
                                last = t
                        advance(hold)
                    else:
                        wait(hold)
                    req = {p: "quartz_block" if closed else "air" for p in opening}
                    if closed and closed_map:
                        req.update(
                            {
                                p: closed_map.get(p, "air")
                                for p in d.keys() | closed_map.keys()
                                if p != L
                            }
                        )
                    if not closed:
                        req.update(blocks)
                        req.update(
                            {
                                (x, y, z): "air"
                                for x, y, _ in opening
                                for z in range(-2, 4)
                            }
                        )
                    if lever_only:
                        req[L] = state
                        for x in range(-2, 5):
                            for y in range(-3, 6):
                                req.setdefault((x, y, 0), "air")
                    check(req)
                    result["tests"].append(
                        [mode, "closed" if closed else "open", len(req)]
                    )
                    print(result["tests"][-1], flush=True)
            result["passed"] = True
        finally:
            if proc.poll() is None:
                proc.stdin.write("stop\n")
                proc.stdin.flush()
                try:
                    proc.wait(timeout=40)
                except subprocess.TimeoutExpired:
                    proc.terminate()
                    proc.wait()
            thread.join()
            log.close()
    return result


if __name__ == "__main__":
    f = Path(sys.argv[1])
    report = server(
        load(f),
        cycles=int(sys.argv[2]) if len(sys.argv) > 2 else 4,
        closed_map=load(f.with_name(f.stem + "-closed.json")),
        lever_only="--lever" in sys.argv,
    )
    from verify import atomic

    atomic(f.with_suffix(".vanilla.json"), report)
