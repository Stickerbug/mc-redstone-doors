use redsim::{Block as B, BlockPos as P, World, behavior as bh};
use std::{
    env, fs,
    io::{self, Write},
    time::Instant,
};
type Board = [B; 63]; // box -2..4, -3..5
const fn cell(x: i32, y: i32) -> usize {
    ((y + 3) * 7 + x + 2) as usize
}
const fn p(i: usize) -> P {
    P::new((i % 7) as i32 - 2, (i / 7) as i32 - 3, 0)
}
fn s(text: &str) -> B {
    B::parse(text).unwrap()
}
fn load(file: &str) -> Board {
    let mut board = [B::Air; 63];
    let mut y = 0;
    let mut chars = [B::Air; 256];
    let mut pal = false;
    for line in fs::read_to_string(file).unwrap().lines() {
        if line.starts_with("palette:") {
            pal = true;
            continue;
        }
        if line.starts_with("layer ") {
            y = line[6..].trim_end_matches(':').parse().unwrap();
            pal = false;
            continue;
        }
        if line.starts_with("  ") && pal {
            let v = line.split_whitespace().collect::<Vec<_>>();
            chars[v[0].as_bytes()[0] as usize] = s(v[1]);
        } else if line.starts_with("  ") {
            for (x, c) in line.trim().bytes().enumerate() {
                board[cell(x as i32 - 2, y)] = chars[c as usize];
            }
        }
    }
    board
}
fn row(b: &Board) -> String {
    (0..56)
        .filter(|i| b[*i] != B::Air)
        .map(|i| {
            format!(
                "{}:{}",
                i,
                b[i].to_string().trim_start_matches("minecraft:")
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}
fn judge(b: &Board, strict: bool) -> Option<(i32, i32, i32, i32)> {
    let mut w = World::new(P::new(-5, -6, -3), [13, 15, 7]);
    for (i, v) in b.iter().enumerate() {
        if *v != B::Air {
            w.put(p(i), *v)
        }
    }
    let pass = |w: &World| (0..3).all(|x| (0..3).all(|y| w.get(P::new(x, y, 0)) == B::Air));
    let shut = |w: &World| (0..3).all(|x| (0..3).all(|y| w.get(P::new(x, y, 0)) == b[cell(1, 1)]));
    if strict
        && b.iter()
            .enumerate()
            .any(|(i, v)| !bh::can_survive(&w, v, p(i)))
    {
        return None;
    }
    let mut times = [0; 4];
    let mut rest = [B::Air; 63];
    for phase in 0..(if strict { 4 } else { 2 }) {
        if !w.use_block(P::new(1, 5, 0)) {
            return None;
        }
        let mut k = 0;
        let mut last = 0;
        loop {
            w.tick();
            k += 1;
            if if phase % 2 == 0 { !pass(&w) } else { !shut(&w) } {
                last = k;
            }
            if w.idle() {
                break;
            }
            if k >= 80 || !w.errors.is_empty() {
                return None;
            }
        }
        if last == k || !w.errors.is_empty() {
            return None;
        }
        if phase < 2 {
            times[phase * 2] = last + 1;
            times[phase * 2 + 1] = k;
        }
        if phase == 1 {
            for i in 0..63 {
                rest[i] = w.get(p(i));
                if rest[i] != b[i]
                    && (rest[i] == B::Air || b[i] == B::Air || rest[i].kind() != b[i].kind())
                {
                    return None;
                }
            }
        }
        if phase == 3 && (0..63).any(|i| w.get(p(i)) != rest[i]) {
            return None;
        }
    }
    Some((times[0], times[1], times[2], times[3]))
}
fn palette() -> Vec<B> {
    let mut vs = vec![B::Air];
    for block in [
        "stone",
        "glass",
        "obsidian",
        "target",
        "note_block",
        "dropper",
        "redstone_lamp",
        "redstone_wire",
        "redstone_wire[east=side,west=side]",
        "copper_bulb",
        "iron_trapdoor",
        "redstone_block",
    ] {
        if let Ok(v) = B::parse(block) {
            vs.push(v)
        }
    }
    for k in ["east", "west", "up", "down"] {
        vs.push(s(&format!("observer[facing={k}]")));
        vs.push(s(&format!("sticky_piston[facing={k}]")))
    }
    for k in ["east", "west"] {
        for i in 1..5 {
            vs.push(s(&format!("repeater[delay={i},facing={k}]")));
        }
    }
    vs
}
fn normal() {
    let args: Vec<String> = env::args().collect();
    let b = load(&args[1]);
    let vs = palette();
    let fixed = [
        cell(1, -2),
        cell(3, -1),
        cell(0, -1),
        cell(1, -1),
        cell(2, -1),
        cell(1, -3),
    ];
    let cells: Vec<usize> = (0..21).filter(|i| !fixed.contains(i)).collect();
    eprintln!(
        "seed {:?} {} options at {:?}",
        judge(&b, true),
        vs.len(),
        cells
    );
    let mut changes = vec![];
    for &i in &cells {
        for &v in &vs {
            if v != b[i] {
                changes.push((i, v))
            }
        }
    }
    let mut rows = Vec::new();
    let t = Instant::now();
    let mut tried = 0;
    let mut best = (100, 100);
    let mut tryit = |buf: &Board| {
        tried += 1;
        if let Some((a, b, c, d)) = judge(buf, false) {
            if judge(buf, true).is_some() {
                let blocks = buf.iter().filter(|x| **x != B::Air).count() - 1;
                let v = (a + c, blocks);
                if v < best {
                    best = v;
                    eprintln!("best {a} {b} {c} {d} {blocks} @ {tried}");
                }
                rows.push(format!("{a} {b} {c} {d} {blocks} {}", row(buf)));
            }
        }
    };
    tryit(&b);
    let start = if args.len() > 2 {
        args[2].parse().unwrap()
    } else {
        0
    };
    let stop = if args.len() > 3 {
        args[3].parse().unwrap()
    } else {
        1000
    };
    for &(i, v) in &changes {
        if i < start || i > stop {
            continue;
        }
        let mut cur = b;
        cur[i] = v;
        tryit(&cur);
        for &(j, u) in &changes {
            if j <= i {
                continue;
            }
            cur[j] = u;
            tryit(&cur);
            cur[j] = b[j];
        }
    }
    let mut out = io::BufWriter::new(io::stdout());
    for l in &rows {
        writeln!(out, "{l}").unwrap()
    }
    eprintln!(
        "{} trials {} accepted, {:?}",
        tried,
        rows.len(),
        t.elapsed()
    );
}
