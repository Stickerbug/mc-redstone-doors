//! Search the 8×6 or 9×6 chamber. A zero face error with external ports
//! still requires independent driving signals. Replay in Java before use.
#![allow(
    dead_code,
    unused_imports,
    unused_variables,
    unused_mut,
    unused_assignments
)]
include!("../swing.rs");
const VARC: [(i32, i32); 23] = [
    (-3, 4),
    (-2, 4),
    (-1, 4),
    (0, 4),
    (2, 4),
    (3, 4),
    (4, 4),
    (5, 4),
    (-3, 3),
    (-2, 3),
    (-3, 2),
    (-3, 0),
    (5, 2),
    (5, 1),
    (5, 0),
    (-3, -1),
    (-2, -1),
    (-1, -1),
    (0, -1),
    (2, -1),
    (3, -1),
    (4, -1),
    (5, -1),
];
const MOTOR: [(i32, i32); 10] = [
    (1, 4),
    (1, -1),
    (-1, 3),
    (1, 3),
    (3, 3),
    (5, 3),
    (4, 1),
    (4, 2),
    (4, 0),
    (-2, 3),
];
type Gene = [u8; 23];
fn enc(s: &str) -> Gene {
    s.as_bytes().try_into().unwrap()
}
fn board(b: &Side9, g: &Gene, op: bool, opt: &str) -> Grid {
    let mut a = [B::Air; 54];
    for (i, &(x, y)) in VARC.iter().enumerate() {
        a[index9(x, y)] = b.pal[g[i] as usize];
    }
    for (x, y, c) in [
        (-3, 1, if opt.contains("stone") { b'Q' } else { b'L' }),
        (1, 4, b'd'),
        (1, -1, if !opt.contains("sticky") { b'U' } else { b'u' }),
        (-1, 3, b'r'),
        (0, 3, b'd'),
        (4, 3, b'l'),
        (5, 3, b'l'),
    ] {
        a[index9(x, y)] = b.pal[c as usize];
    }
    if opt.contains("other") {
        a[index9(-3, 3)] = b.pal[114];
        a[index9(-2, 3)] = b.pal[114];
        a[index9(-1, 3)] = if op { B::Air } else { b.stone };
        a[index9(0, 3)] = if op { B::Air } else { b.stone };
        a[index9(2, 3)] = b.pal[100];
        a[index9(3, 3)] = b.pal[108];
        a[index9(4, 3)] = b.pal[g[9] as usize];
        a[index9(5, 3)] = b.pal[g[8] as usize];
    }
    let slim = opt.contains("slim");
    if slim {
        for y in -1..=4 {
            a[index9(-3, y)] = B::Air;
        }
    }
    for i in 0..3 {
        a[index9(4, i)] = b.pal[b'l' as usize];
        if !op {
            a[index9(-2, i)] = b.pal[b'r' as usize];
            a[index9(-1, i)] = b.stone;
            if opt.contains("other") {
                a[index9(i - 1, 3)] = b.stone;
            } else {
                a[index9(i + 1, 3)] = b.stone;
            }
            a[index9(3, i)] = b.stone;
        } else {
            if !slim || i == 0 {
                a[index9(-2, i)] = b.grid[1][index9(-2, i)];
                a[index9(-1, i)] = b.grid[1][index9(-1, i)];
            } else {
                a[index9(-2, i)] = b.pal[114];
            }
            for x in 0..3 {
                a[index9(x, i)] = b.stone;
            }
        }
    }
    a
}
#[derive(Copy, Clone, Debug, Default)]
struct ResultC {
    act: u16,
    counts: u32,
    heat: u32,
    mask: u16,
    t: u8,
    diff: u8,
    bad: u8,
    cost: u16,
    prog: u16,
    mid: u8,
    reach: u8,
    track: u8,
}
fn step(
    b: &Side9,
    w: &mut World,
    y: &Grid,
    op: bool,
    pr: bool,
    opt: &str,
    ext: &[u16; 14],
    force: usize,
) -> Option<ResultC> {
    let mut r = ResultC::default();
    let mut prev = 0;
    let mut last = String::new();
    let finish = earliest_idle(ext);
    if finish > 100 || !w.use_block(b.w) {
        return None;
    }
    let mut z = 0u32;
    for t in 1..=100 {
        if u16::from(t) <= finish {
            for &key in ext {
                if key == 0 {
                    continue;
                }
                let when = key >> 4;
                let m = (key & 7) as usize;
                let (x, h) = MOTOR[m];
                let a = b.p(x, h).offset(0, 0, 1);
                if u16::from(t) == when {
                    w.set_block(a, fill("B"), 3);
                }
                if u16::from(t) == release_tick(key) {
                    w.set_block(a, B::Air, 3);
                }
            }
        }
        w.tick();
        if !b.safe(w) || opt.contains("slim") && (-1..=4).any(|y| w.get(b.p(-3, y)) != B::Air) {
            return None;
        }
        if pr {
            let s = b.render(w);
            if s != last {
                println!("{op} {t} {s}");
                last = s;
            }
        }
        let mut a = 0u16;
        for (j, &(x, y)) in MOTOR.iter().enumerate() {
            let x = if opt.contains("other") && y == 3 {
                2 - x
            } else {
                x
            };
            if matches!(w.get(b.p(x, y)), B::Piston { extended: true, .. }) {
                a |= 1 << j;
            }
        }
        let mut hit = a & !prev;
        while hit != 0 {
            let j = hit.trailing_zeros() * 3;
            hit &= hit - 1;
            if r.counts >> j & 7 < 7 {
                r.counts += 1 << j;
            }
        }
        r.act |= a;
        prev = a;
        for (j, &(x, y)) in VARC.iter().take(15).enumerate() {
            if !matches!(w.get(b.p(x, y)), B::Air) && lit(w.get(b.p(x, y))) {
                r.heat |= 1 << j;
            }
        }
        let cont = |x, y| {
            w.piston
                .be(b.p(x, y))
                .map(|v| v.moved)
                .unwrap_or(w.get(b.p(x, y)))
        };
        let mut m = 0;
        for j in 0..4 {
            if cont(1, j) == b.stone {
                m |= 1 << j;
            }
        }
        let h = if opt.contains("other") {
            matches!(
                cont(-1, 3),
                B::Piston {
                    facing: redsim::Dir::East,
                    ..
                }
            )
        } else {
            matches!(
                cont(3, 3),
                B::Piston {
                    facing: redsim::Dir::West,
                    ..
                }
            )
        };
        let i = matches!(
            cont(1, 3),
            B::Piston {
                facing: redsim::Dir::Up | redsim::Dir::Down,
                ..
            }
        );
        if h {
            r.track |= 1;
        }
        if i {
            r.track |= 2;
        }
        if a & 16 != 0 {
            r.track |= 4;
        }
        if a & 8 != 0 {
            r.track |= 8;
        }
        if !op {
            r.reach |= m & 7;
            if m & 4 != 0 {
                z |= 1;
            }
            if h {
                z |= 2;
            }
            if z & 3 == 3 && m & 8 != 0 {
                z |= 4;
            }
            if z & 4 != 0 && m & 6 == 6 {
                z |= 8;
            }
            if z & 8 != 0 && a & 16 != 0 {
                z |= 16;
            }
            if z & 16 != 0 && m & 8 != 0 {
                z |= 32;
            }
            if m & 7 == 7 {
                z |= 64;
            }
        } else {
            r.reach |= (!m) & 7;
            if m & 8 != 0 {
                z |= 1;
            }
            if z & 1 != 0 && i {
                z |= 2;
            }
            if z & 2 != 0 && cont(2, 3) == b.stone && m & 4 != 0 {
                z |= 4;
            }
            if z & 4 != 0 && m & 8 != 0 {
                z |= 8;
            }
            if z & 8 != 0 && i {
                z |= 16;
            }
            if z & 16 != 0 && a & 8 != 0 {
                z |= 32;
            }
            if z & 32 != 0 && m & 2 == 0 {
                z |= 64;
            }
            if z & 64 != 0 && cont(0, 3) == b.pal[100] {
                z |= 128;
            }
        }
        if u16::from(t) >= finish && w.idle() {
            for &key in ext.iter().filter(|&&k| k != 0) {
                let (x, h) = MOTOR[(key & 7) as usize];
                if w.get(b.p(x, h).offset(0, 0, 1)) != B::Air {
                    return None;
                }
            }
            r.t = t;
            break;
        }
    }
    r.prog = z as u16;
    if r.t == 0 {
        return None;
    }
    for i in 0..54 {
        let (x, h) = pos9(i);
        let v = w.get(b.point(i));
        let ex = y[i];
        if v.kind() != ex.kind()
            || v != ex
                && matches!(
                    ex,
                    B::Piston { .. } | B::Observer { .. } | B::PistonHead { .. }
                )
        {
            r.diff += 1;
            if (0..3).contains(&x) && (0..3).contains(&h) {
                r.mask |= 1 << (x * 3 + h);
            }
            if x < 0 && h < 3 || x > 2 && h < 3 || h < 0 {
                r.bad += 1;
            }
            if x == 1 && h <= 2 && h >= 0 || h == 3 && x >= 0 && x <= 3 {
                r.mid += 1;
            }
        }
    }
    r.cost = r.mask.count_ones() as u16 * 12 + 2 * r.diff as u16;
    Some(r)
}
const ALT: [&str; 23] = [
    "vFLN<..^",
    "v<>FLNQ.12s",
    "<FLNv>^..",
    "<FLNv>..",
    "<>sFLNQv..",
    "<sFLNQv.>",
    "<sFLNQv.>",
    "v^LNFQ.<s",
    "v>LNF^s",
    "<vNFQ.L^",
    "s",
    "^Fs",
    "svQFNL^",
    "QFLN>sv",
    "vNQL^>",
    "L<FN",
    "<LNF",
    "<LNF",
    "<",
    "<",
    "<LNF",
    "<LNF",
    "L<NF",
];

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
struct Trial {
    g: Gene,
    p: [[u16; 14]; 2],
}
fn release_tick(key: u16) -> u16 {
    (key >> 4) + if key & 8 == 0 { 2 } else { 5 }
}
// The world can be idle with a source still present. An earlier long
// pulse can also outlast a later short one. Keep the empty case at 2.
fn earliest_idle(ext: &[u16; 14]) -> u16 {
    ext.iter()
        .copied()
        .filter(|&k| k != 0)
        .map(release_tick)
        .max()
        .unwrap_or(2)
}
fn sign(a: &[u16; 14]) -> String {
    if a.iter().all(|&k| k == 0) {
        return "-".into();
    }
    a.iter()
        .filter(|&&e| e != 0)
        .map(|&k| {
            let mut u = "AKYIHT".as_bytes()[(k & 7) as usize] as char;
            if k & 8 != 0 {
                u = u.to_ascii_lowercase();
            }
            format!("{}{}", u, k >> 4)
        })
        .collect::<Vec<_>>()
        .join(",")
}
fn usual(t: u16, period: u16) -> [[u16; 14]; 2] {
    let mut l = [[0u16; 14]; 2];
    for (h, seq) in ["ATAHTAYY", "YYAYIYA"].iter().enumerate() {
        for (j, c) in seq.bytes().enumerate() {
            l[h][j] = (t + period * j as u16) * 16
                + "AKYIHT".as_bytes().iter().position(|&v| v == c).unwrap() as u16;
        }
    }
    l
}
fn parseit(s: &str) -> [u16; 14] {
    parse_program(s).unwrap_or_else(|| panic!("invalid pulse program {s:?}"))
}
fn parse_program(s: &str) -> Option<[u16; 14]> {
    let mut a = [0; 14];
    if s == "-" || s.is_empty() {
        return Some(a);
    }
    for (j, p) in s.split(',').enumerate() {
        let k = *p.as_bytes().first()?;
        let i = b"AKYIHT"
            .iter()
            .position(|&u| u == k.to_ascii_uppercase())? as u16;
        let start = p[1..].parse::<u16>().ok()?;
        if start == 0 {
            return None;
        }
        *a.get_mut(j)? = start.checked_mul(16)? + i + if k.is_ascii_lowercase() { 8 } else { 0 };
    }
    Some(a)
}
fn profile(p: &[[u16; 14]; 2]) -> (usize, usize, usize) {
    let mut bits = 0usize;
    let mut n = 0;
    for &k in p.iter().flatten() {
        if k > 0 {
            bits |= 1 << (k & 7);
            n += 1;
        }
    }
    (bits, n, bits.count_ones() as usize)
}
fn parse_seed(line: &str) -> Option<Trial> {
    // Old output wrote an empty field for each missing program. Recover
    // it only if the original delimiters and profile still agree.
    let parse = |v: Vec<&str>, legacy: bool| {
        if v.len() < 7 || v[3].len() != 23 || !v[3].is_ascii() {
            return None;
        }
        let p = [parse_program(v[4])?, parse_program(v[5])?];
        if legacy {
            if !v[4].is_empty() && !v[5].is_empty() {
                return None;
            }
            let expected = (v[6].parse().ok()?, v[2].parse().ok()?, v[1].parse().ok()?);
            if profile(&p) != expected {
                return None;
            }
        }
        Some(Trial { g: enc(v[3]), p })
    };
    parse(line.split_whitespace().take(7).collect(), false)
        .or_else(|| parse(line.split(' ').take(7).collect(), true))
}
fn main() {
    let a = env::args().collect::<Vec<_>>();
    let mode = &a[1];
    let mut b = Side9::new(false);
    let slim = mode.contains("slim");
    if slim {
        b.w = b.p(-2, -1).offset(0, 0, -1);
    }
    let pr = mode.contains("one");
    let mut rng = Rnd(a[2].parse().unwrap());
    let base = if slim {
        ".>v......^..sQv.L<<<L<L"
    } else {
        "..........s^sQvL<<<<<<N"
    };
    let mut init = Trial {
        g: enc(base),
        p: usual(13, 6),
    };
    if !slim {
        init.p[0][6] = 0;
        init.p[0][7] = 0;
    }
    let mut seeds = vec![init];
    if pr {
        init = Trial {
            g: enc(&a[3]),
            p: [parseit(&a[4]), parseit(&a[5])],
        };
        seeds = vec![init];
    } else if a.len() > 4 {
        for (i, l) in fs::read_to_string(&a[4]).unwrap().lines().enumerate() {
            if l.trim().is_empty() {
                continue;
            }
            if let Some(seed) = parse_seed(l) {
                seeds.push(seed)
            } else {
                eprintln!("{}:{} skipped malformed or ambiguous seed", a[4], i + 1);
            }
        }
    }
    let mut pop: Vec<(i32, Trial)> = vec![];
    let mut elite: Vec<(i32, Trial)> = vec![];
    let mut exact: Vec<(i32, Trial)> = vec![];
    let mut hist = HashMap::new();
    let mut seen = HashSet::new();
    let mut best = 99999;
    let mut costs = [9999i32; 64];
    let mut solutions = 0;
    let mut n = 0;
    let iter = if pr { 1 } else { a[3].parse().unwrap() };
    let start = Instant::now();
    for i in 0..iter {
        let mut v = if i < 1000 || pr || rng.pick(9) == 0 || pop.len() < 2 {
            rng.sample(&seeds)
        } else {
            let group = if exact.len() > 0 && rng.pick(5) <= 1 {
                &exact
            } else if elite.len() > 0 && rng.pick(4) == 0 {
                &elite
            } else {
                &pop
            };
            let mut x = rng.sample(group);
            for _ in 0..rng.pick(9) {
                let z = rng.sample(group);
                if z.0 < x.0 {
                    x = z;
                }
            }
            x.1
        };
        if !pr {
            if rng.pick(31) == 0 {
                v.p = usual((8 + rng.pick(13)) as u16, (4 + rng.pick(5)) as u16);
            }
            if rng.pick(10) == 0 && !pop.is_empty() {
                let u = rng.sample(&pop).1;
                if rng.pick(2) == 0 {
                    let j = rng.pick(2);
                    v.p[j] = u.p[j];
                } else {
                    let (l, r) = rng.sample(&[(0, 4), (0, 8), (3, 8), (4, 8), (7, 10), (12, 23)]);
                    v.g[l..r].copy_from_slice(&u.g[l..r]);
                }
            }
            let off = rng.sample(&[0u16, 2, 3, 4, 5]);
            if rng.pick(10) == 0 {
                for u in v.p.iter_mut().flatten() {
                    if *u & 7 == off {
                        *u = 0;
                    }
                }
            }
            if rng.pick(5) == 0 {
                let bag = rng.sample(&[
                    b">L>^", b">N>^", b">F>^", b"5>>^", b"F>>^", b">v.^", b"<v.^", b">>^^", b"<^<L",
                ]);
                v.g[1..4].copy_from_slice(&bag[..3]);
                v.g[9] = bag[3];
            }
            if rng.pick(4) == 0 {
                v.g[4..8].copy_from_slice(rng.sample(&[
                    b">>Lv", b">v>v", b"<F<^", b"<<^v", b"<L<^", b">Lvv", b">Nvv", b">FLv",
                    b">>vL", b"v^>v", b"v>.v",
                ]));
            }
            for _ in 0..=rng.pick(5) {
                if rng.pick(5) < 2 {
                    let k = if slim {
                        rng.sample(&[1, 2, 3, 4, 5, 6, 7, 9])
                    } else {
                        rng.pick(if mode.contains("base") { 10 } else { 23 })
                    };
                    v.g[k] = if mode.contains("alt") && rng.pick(4) == 0 {
                        rng.sample(b"^<>vrludNLFQ^1234<5ts.")
                    } else if rng.pick(3) == 0 {
                        rng.sample(b"<>v^>>.^vLNF.")
                    } else {
                        rng.sample(ALT[k].as_bytes())
                    };
                } else {
                    let j = rng.pick(2);
                    let z = if rng.pick(5) == 0 { 14 } else { 8 };
                    let k = rng.pick(z);
                    let old = v.p[j][k];
                    let now = old >> 4;
                    let mut a = if old == 0 {
                        0
                    } else {
                        let d = (now as i32 + rng.pick(11) as i32 - 5).clamp(1, 74) as u16;
                        d * 16 + (old & 15)
                    };
                    match rng.pick(10) {
                        0 | 1 | 2 => a = 0,
                        3 => a = old ^ 8,
                        4 if old > 0 => a = (old & !7) + rng.sample(&[0, 2, 3, 4, 5]),
                        5 if old == 0 => {
                            a = (1 + rng.pick(50) as u16) * 16 + rng.sample(&[0, 2, 3, 4, 5])
                        }
                        _ => {}
                    }
                    if a < 16 {
                        a = 0;
                    }
                    v.p[j][k] = a;
                }
            }
            if mode.contains("noI") {
                for k in v.p.iter_mut().flatten() {
                    if *k & 7 == 3 {
                        *k = 0;
                    }
                }
            }
            if mode.contains("autoY") {
                for k in v.p.iter_mut().flatten() {
                    if *k & 7 == 2 {
                        *k = 0;
                    }
                }
            }
            if mode.contains("noH") {
                for k in v.p.iter_mut().flatten() {
                    if *k & 7 == 4 {
                        *k = 0;
                    }
                }
            }
            if mode.contains("noT") {
                for k in v.p.iter_mut().flatten() {
                    if *k & 7 == 5 {
                        *k = 0;
                    }
                }
            }
        }
        let mut good = true;
        for r in &mut v.p {
            r.sort_by_key(|&k| if k == 0 { 65535 } else { k });
            let mut end = [0; 6];
            for &k in r.iter() {
                if k == 0 {
                    continue;
                }
                let o = (k & 7) as usize;
                if k >> 4 <= end[o] {
                    good = false;
                }
                end[o] = release_tick(k);
            }
        }
        if !good || !seen.insert(v) {
            continue;
        }
        n += 1;
        if n % 50000 == 0 {
            eprintln!(
                "n {n} solutions {solutions} best {best} {:?} {:?}",
                pop.len(),
                start.elapsed()
            );
        }
        let x = board(&b, &v.g, false, mode);
        let y = board(&b, &v.g, true, mode);
        let Some(mut w) = b.init(&x, false) else {
            continue;
        };
        let Some(c) = step(&b, &mut w, &y, false, pr, mode, &v.p[0], 0) else {
            continue;
        };
        if !pr && c.mask.count_ones() > 4 {
            continue;
        }
        let Some(o) = step(&b, &mut w, &x, true, pr, mode, &v.p[1], 0) else {
            continue;
        };
        let (mask, ncmd, ports) = profile(&v.p);
        let err =
            c.mask.count_ones() as i32 * 14 + o.mask.count_ones() as i32 * 10 + 3 * o.diff as i32;
        let applied = ports as i32 * 32 + ncmd as i32 * 3;
        let cost = err * 3 + applied;
        if err == 0 {
            solutions += 1;
        }
        if pr || cost < costs[mask] || err == 0 && cost < best {
            if err == 0 {
                best = best.min(cost);
            }
            costs[mask] = costs[mask].min(cost);
            println!(
                "{err} {ports} {ncmd} {} {} {} {mask} {cost} {} {} {:?} {:?}",
                text9(&v.g),
                sign(&v.p[0]),
                sign(&v.p[1]),
                c.t,
                o.t,
                c,
                o
            );
        }
        let score = err * 6
            + applied
            + if mode.contains("short") {
                (c.t as i32 + o.t as i32) / 2
            } else {
                0
            }
            - (o.prog.count_ones() + c.prog.count_ones()) as i32 * 3;
        let key = (
            mask, c.mask, o.mask, o.diff, c.act, o.act, c.track, o.track, c.prog, o.prog, c.counts,
            o.counts,
        );
        if let Some(&j) = hist.get(&key) {
            let k: &mut (i32, Trial) = &mut pop[j];
            if score <= k.0 {
                *k = (score, v);
            }
        } else if pop.len() < 160000 {
            hist.insert(key, pop.len());
            pop.push((score, v));
        }
        for (pool, num) in [(&mut exact, 180), (&mut elite, 240)] {
            if err != 0 && num == 180 {
                continue;
            }
            if pool.len() < num {
                pool.push((score, v));
            } else {
                let j = rng.pick(num);
                if score <= pool[j].0 {
                    pool[j] = (score, v);
                }
            }
        }
    }
    eprintln!(
        "end {n} solutions {solutions} best {best} {:?}",
        start.elapsed()
    );
}
#[cfg(test)]
mod driver_tests {
    use super::*;
    const BOARD: &str = ".>vF>>>v.^..sQv.L<<<L<L";

    #[test]
    fn idle_must_wait_for_every_release() {
        for (s, end) in [
            ("-", 2),
            ("A17", 19),
            ("a17", 22),
            ("a17,Y18", 22),
            ("y17,A21", 23),
            ("y17,A26,Y31,A33,Y38,A48", 50),
            ("t95", 100),
            ("t96", 101),
            ("H256", 258),
        ] {
            assert_eq!(earliest_idle(&parseit(s)), end, "{s}");
        }
    }
    #[test]
    fn legacy_long_tail_and_empty_row() {
        let line = "30 3 7 .Q.r^.vQF.s^sQvL<<<<<<N A13,T18,a25,T37,a43 I37,A49 41 207 45 53";
        let p = parse_seed(line).unwrap().p;
        assert_eq!(earliest_idle(&p[0]), 48);
        assert_eq!(earliest_idle(&p[1]), 51);
        let empty = "42 0 0 .N>>vF>Q.^s^sQvL<<<<<<N   0 126 28 32";
        assert_eq!(parse_seed(empty).unwrap().p, [[0; 14]; 2]);
    }
    #[test]
    fn programs_round_trip_in_both_columns() {
        for cl in ["-", "A12,t21,A25,Y49,Y53"] {
            for op in ["-", "y17,A26,Y31,A33,Y38,A48"] {
                let p = [parseit(cl), parseit(op)];
                let (mask, n, ports) = profile(&p);
                let row = format!(
                    "0 {ports} {n} {BOARD} {} {} {mask} 54 60 60",
                    sign(&p[0]),
                    sign(&p[1])
                );
                assert_eq!(row.split_whitespace().count(), 10);
                let tr = parse_seed(&row).unwrap();
                assert_eq!(tr.g, enc(BOARD));
                assert_eq!(tr.p, p);
                assert_eq!(sign(&tr.p[0]), cl);
                assert_eq!(sign(&tr.p[1]), op);
                let old = row.replace('-', "");
                assert_eq!(parse_seed(&old).unwrap().p, p);
                if cl == "-" || op == "-" {
                    let collapsed = old.split_whitespace().collect::<Vec<_>>().join(" ");
                    assert!(parse_seed(&collapsed).is_none());
                }
            }
        }
    }
    #[test]
    fn damaged_seeds_do_not_shift_columns() {
        for s in [
            "0",
            "Z9",
            "t0",
            "A4096",
            "T5,,A3",
            "A1,A2,A3,A4,A5,A6,A7,A8,A9,A10,A11,A12,A13,A14,A15",
        ] {
            assert!(parse_program(s).is_none(), "{s}");
        }
        assert!(parse_seed(&format!("0 2 2 {BOARD}  A7 1 0 7 9")).is_none());
    }
}
