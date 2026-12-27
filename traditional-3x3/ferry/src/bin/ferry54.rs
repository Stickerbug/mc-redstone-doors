#![allow(
    dead_code,
    unused_variables,
    unused_assignments,
    unused_mut,
    unused_imports
)]
// Search the 6x9 archive with the mounted control.
// Every trial begins with a new board. A single physical control drives all phases.
include!("../tracked54.rs");

include!("../carry_metrics.rs");
const MAPS: usize = 12;
fn count17(a: u16) -> i32 {
    a.count_ones() as _
}
fn count64(a: u64) -> i32 {
    a.count_ones() as _
}
#[derive(Clone, Copy, Default)]
struct Info {
    error: u16,
    changed: u64,
    last: u64,
    act: u64,
    fail: u64,
    transit: u64,
    priority: u64,
    low: u16,
}
fn info(o: Finger, c: Finger) -> Info {
    Info {
        error: o.err | c.err,
        changed: o.diff | c.diff,
        last: o.signal_last | c.signal_last,
        act: o.signal | c.signal,
        fail: o.bail | c.bail | o.block | c.block,
        transit: o.movable | c.movable | o.moving | c.moving,
        priority: o.source_move | c.source_move,
        low: o.depot & c.depot,
    }
}
fn rate(m: &Meta, g: &Gene, z: &PairStats, style: usize) -> [(u64, i32); MAPS] {
    let [o, c] = z.z;
    let seen = (o.active_q & c.active_q).count_ones() as i32;
    let err = (o.err as u64) | ((c.err as u64) << 9);
    let en = count64(err);
    let peak = count17(o.near) + count17(c.near);
    let origin = count17(o.delivered) + count17(c.delivered);
    let diff = (o.finish + c.finish) as i32;
    let drive = count64(o.drive_diff | c.drive_diff);
    let both = count17(o.delivered & c.delivered);
    let pure = (o.err == 0) as i32 + (c.err == 0) as i32;
    let witness = (o.near == 0) as i32 + (c.near == 0) as i32;
    let stable = (diff == 0) as i32;
    let useful = count17(o.offloaded & c.offloaded) + count17(o.depot & c.depot);
    let moved = count64(o.activity & c.activity);
    let inside = count17(o.diverted | c.diverted);
    let travel = count17(o.interior | c.interior);
    let ctr = count17((o.delivered | c.delivered) & 16) + count17((o.offloaded & c.offloaded) & 16);
    let opcenter = if o.carry[4] != 0 { 1 } else { 0 };
    let peak_mid = if (o.near | c.near) & 16 == 0 { 1 } else { 0 };
    let stalled = count17(o.err & !o.depot) + count17(c.err & !c.depot);
    let tail = count17(o.err & o.depot) + count17(c.err & c.depot);
    let late = count64((o.signal ^ o.signal_last) | (c.signal ^ c.signal_last));
    let elapse = (o.t as i32 + c.t as i32).min(104);
    let strength = 3 * useful
        + 2 * seen
        + 2 * moved
        + 4 * origin
        + 2 * both
        + 4 * inside.min(6)
        + 4 * travel.min(6)
        + 10 * opcenter
        + 6 * peak_mid;
    let exact = 200 - 18 * en + 14 * pure + 19 * stable + strength / 4 - 3 * diff.min(10) - drive;
    let near = 150 - 19 * peak
        + 21 * witness
        + 2 * (o.brief.min(8) + c.brief.min(8)) as i32
        + strength / 2
        - 5 * en
        - diff.min(10);
    let complete =
        210 - 11 * en - 10 * peak + 10 * pure + 16 * witness + strength / 2 + 12 * stable
            - 3 * drive.min(12)
            - diff.min(9)
            - 3 * stalled;
    let change = 130 - 4 * en - 7 * peak + strength + 2 * inside + 18 * ctr - 2 * drive.min(11);
    let route = 95 - 6 * en + strength + 7 * opcenter + 9 * ctr + elapse / 5 + 2 * late - 4 * peak;
    let fit = match style % 6 {
        1 => near,
        2 => complete,
        3 => change,
        4 => route,
        5 => exact,
        _ => (complete + change) / 2,
    };
    let ct = g
        .lever
        .into_iter()
        .fold(0u64, |z, c| z * 256 + c as u8 as u64);
    let loss = (o.near as u64)
        | ((c.near as u64) << 9)
        | ((o.first_loss as u64) << 18)
        | ((c.first_loss as u64) << 27);
    let dest = (o.delivered as u64) | ((c.delivered as u64) << 9);
    let touch = join(o.carry[4], c.carry[4]);
    let relief = (o.err & !o.depot) as u64 | (((c.err & !c.depot) as u64) << 9);
    let reg = join(o.source_move, c.source_move);
    let motion = join(o.movement, c.movement);
    let time = join(o.order, c.order);
    let center_o = (o.delivered & 16 != 0) as i32;
    let center_c = (c.delivered & 16 != 0) as i32;
    let advanced = count17(o.delivered).min(8) + count17(c.delivered).min(8);
    let inner = if m.w == 7 && m.h == 7 {
        (o.store & mask(&[37, 38, 39])).count_ones() as i32
    } else {
        0
    };
    let via = (o.carry[4] != 0 && center_o == 1) as i32;
    let carry = 3 * advanced
        + 12 * inner
        + 18 * via
        + 15 * center_c
        + 16 * count17(o.delivered & c.delivered & 0x12)
        - 5 * en
        - 2 * drive
        + 6 * stable;
    let chain = o.validchain;
    let strokes = (chain & 16383).count_ones() as i32;
    let home = o.home.count_ones() as i32;
    let want = |n| ((chain as u64) & n != 0) as i32;
    let ready = o.ready.count_ones() as i32;
    let ch =
        35 * want(2) + 24 * want(4) + 12 * want(512) + 7 * want(8) + 7 * want(16) + 9 * want(128);
    let proof = if chain & 7 == 7 && chain & 0x30 != 0 {
        60
    } else {
        0
    };
    let step = 8 * strokes + 13 * home + ch + 4 * ready + proof
        - 9 * count17(c.err)
        - 4 * en
        - 3 * diff.min(8);
    let res = 20 * home + 7 * strokes + 4 * ready + ch / 2 + proof
        - 12 * count17(c.err)
        - 12 * en
        - 7 * diff.min(10)
        + 16 * stable
        + 19 * pure;
    let pfx = 3 * strokes + 9 * home + 2 * ch + proof + 10 * ready + (o.phase.min(18) as i32)
        - 4 * en
        - 4 * peak
        + 8 * pure;
    let cl = if c.err == 0 { 42 } else { -count17(c.err) * 17 };
    let prog = match style % 4 {
        0 => step,
        1 => res,
        2 => pfx,
        _ => step + cl,
    };
    let home = o.home as u64;
    let chain = chain as u64;
    let ready = o.ready as u64;
    let label = home + (chain << 6) + (ready << 20);
    let begin = join(o.pulse[0], o.pulse[1]);
    let end = join(o.pulse[2], o.pulse[3]);
    let v = [
        (o.signature, complete + prog),
        (join(o.store, c.store), complete + res),
        (label, step + exact + cl),
        (motion, fit + prog * 2),
        (join(o.delivmap, c.delivmap), exact + res + cl),
        (join(loss, err), near + step),
        (join(err, relief), exact + res / 2),
        (join(begin, end), pfx + cl),
        (join(o.wave, c.kin), prog + cl + fit),
        (join(o.drive_diff | c.drive_diff, err), complete + res),
        (
            join(o.movable, c.movable) ^ join(o.moving, c.moving),
            route + step,
        ),
        (join(o.events, c.events), pfx + near + cl),
    ];
    std::array::from_fn(|i| {
        let (k, w) = v[i];
        (k, w + (z.won > 0) as i32 * 1000)
    })
}
#[derive(Clone, Copy)]
struct Pick {
    cost: i32,
    g: Gene,
    a: Info,
    slot: u64,
}
#[derive(Default)]
struct Bin {
    items: Vec<Pick>,
    at: HashMap<u64, usize>,
    replace: usize,
}
impl Bin {
    fn insert(&mut self, c: Pick, rand: &mut Rnd) -> bool {
        if let Some(&i) = self.at.get(&c.slot) {
            let old = self.items[i].cost;
            if c.cost < old || c.cost == old && rand.pick(6) != 0 {
                return false;
            }
            self.items[i] = c;
            self.replace += 1;
            false
        } else {
            self.at.insert(c.slot, self.items.len());
            self.items.push(c);
            true
        }
    }
    fn choose(&self, r: &mut Rnd) -> Pick {
        let n = r.sample(&[1, 1, 2, 3, 4, 7, 14, 31, 49]);
        let mut h = r.sample(&self.items);
        for _ in 1..n {
            let j = r.sample(&self.items);
            if j.cost > h.cost {
                h = j
            }
        }
        h
    }
}
const GS: [&[u8]; 9] = [
    b"^v<>^v<>...NLFQHPI^LFJ%:udrl",
    b".^v<>^^FLLNQ.PIurldURWD",
    b"^v<>.FNLQ12345678wnm09tZAsL.P%:qizJ",
    b">^v<^v<>QILNF.^v<>.LFPudrl",
    b"uurlldudurldrURWD.<>^v^v><QNF",
    b"v^<>v<>^RWrllruu..LQFBH",
    b"^v^.LFNHLQ<>>.lLR.%PIB",
    b"^<.v>FQ.NuLPL^NS%:rRl><tAbX",
    b"<>^v^v<>^v<>.LFNQsLQPFHIF12345678bAaZt%:q~*$_&@=!rludUDWR",
];
fn lock(b: u8) -> bool {
    b"exgph yjo#".contains(&b)
}
fn explicit(m: &Meta, g: &Gene, i: usize) -> bool {
    let p = m.pts[i];
    face(p.x, p.y) || p == as_pos(g.lever) || lock(g.cells[i])
}
fn alter(m: &Meta, g: &mut Gene, k: usize, r: &mut Rnd) {
    if explicit(m, g, k) {
        return;
    }
    let p = m.pts[k];
    let v = g.cells[k];
    let isobs = b">v<^".contains(&v);
    let isp = b"rdluRWDU".contains(&v);
    let chosen = if p.y == m.floor {
        5
    } else if p.y < 0 {
        1
    } else if p.y >= 3 {
        2
    } else {
        r.pick(5)
    };
    let q = r.pick(100);
    let mut d = if q < 25 && isobs {
        r.sample(b">^<v")
    } else if q < 26 && isp {
        match v {
            b'u' | b'U' => r.sample(b"uuuU"),
            b'd' | b'D' => r.sample(b"dddD"),
            b'r' | b'R' => r.sample(b"rrrR"),
            _ => r.sample(b"lllW"),
        }
    } else if q < 42 && b"0123456789".contains(&v) {
        r.sample(b"12345678")
    } else if q < 32 && b"LNQFPH".contains(&v) {
        r.sample(b"LNQFPIHJ%:")
    } else if q < 75 {
        r.sample(GS[chosen])
    } else if q < 90 {
        r.sample(GS[8])
    } else {
        let i = r.pick(7);
        r.sample(GS[i])
    };
    if d == b'S' {
        d = b's';
    }
    g.cells[k] = d;
}
fn pickup(v: u64, r: &mut Rnd) -> usize {
    let mut z = v;
    let count = r.pick(z.count_ones() as usize);
    for _ in 0..count {
        z &= z - 1;
    }
    z.trailing_zeros() as usize
}
fn region(m: &Meta, p: &Pick, r: &mut Rnd) -> Vec<usize> {
    let a = p.a;
    let s = r.pick(15);
    let target = if s < 3 {
        a.changed
    } else if s < 5 {
        a.act & !a.last
    } else if s < 7 {
        a.fail
    } else if s < 9 {
        a.transit
    } else if s < 10 {
        a.priority
    } else {
        0
    };
    let k = if target != 0 {
        pickup(target, r)
    } else if a.error != 0 && r.pick(3) > 0 {
        m.f[pickup(a.error as u64, r)]
    } else {
        r.sample(&m.all)
    };
    let mode = r.pick(9);
    let mut data: Vec<_> = m
        .all
        .iter()
        .copied()
        .filter(|&i| !explicit(m, &p.g, i))
        .collect();
    let x = m.pts[k];
    let mut rank = [0i32; 64];
    for &i in &data {
        let b = m.pts[i];
        let dx = (x.x - b.x).abs();
        let dy = (x.y - b.y).abs();
        let lively = (a.act | a.transit | a.priority) & bit(i) != 0;
        let bias = if r.pick(6) == 0 { 3 } else { 0 };
        rank[i] = r.pick(6) as i32
            + match mode {
                0 => r.pick(30) as i32,
                1 => 5 * dx + dy,
                2 => 5 * dy + dx,
                3 => {
                    if x.y <= 1 {
                        2 * (b.y - m.floor)
                    } else {
                        2 * (m.roof - b.y)
                    }
                }
                4 | 5 => 3 * (dx + dy) + if lively { 0 } else { 6 },
                6 => {
                    3 * (dx + dy)
                        + if b.y == x.y + 1 || b.y == x.y + 2 {
                            0
                        } else {
                            5
                        }
                }
                _ => 4 * (dx + dy),
            }
            - bias;
    }
    data.sort_unstable_by_key(|k| rank[*k]);
    data
}
fn permissible(m: &Meta, g: &mut Gene, r: &mut Rnd) {
    for _ in 0..6 {
        let k = r.sample(&m.all);
        let p = m.pts[k];
        if face(p.x, p.y) || b".#oxpy12345678wstXabAZ~q".contains(&g.cells[k]) {
            continue;
        }
        let (x, y) = (p.x as i8, p.y as i8);
        let (a, b, c, t) = if r.pick(3) == 0 {
            (x, y, -1, 4)
        } else if p.y == m.roof {
            (x, y + 1, 0, 0)
        } else if p.x == m.high {
            (x + 1, y, 0, 1)
        } else if p.x == m.low {
            (x - 1, y, 0, 2)
        } else if p.y == m.floor {
            (x, y - 1, 0, 3)
        } else {
            (x, y, -1, 4)
        };
        g.lever = [
            a,
            b,
            c,
            t + if r.pick(4) < 2 { 5 } else { 0 },
            r.pick(2) as i8,
        ];
        return;
    }
}
fn comp(arms: &[Vec<u8>], sides: &[Vec<usize>], m: &Meta, g: &mut Gene, r: &mut Rnd) {
    if sides.is_empty() {
        return;
    }
    let n = r.pick(sides.len());
    let slots = &sides[n];
    let len = slots.len();
    let offs = len * r.pick(arms[n].len() / len);
    for (&k, &u) in slots.iter().zip(&arms[n][offs..]) {
        if !explicit(m, g, k) && !lock(u) {
            g.cells[k] = u;
        }
    }
}
fn main() {
    let args: Vec<String> = env::args().collect();
    let mx: f64 = args[1].parse().unwrap();
    let mut r = Rnd(args[2].parse().unwrap());
    let style: usize = args[3].parse().unwrap();
    let mut seeds = vec![];
    let first = fs::read_to_string(&args[4]).unwrap();
    let (m, root) = Meta::new(first.lines().next().unwrap());
    let mut seen0 = HashSet::new();
    for p in &args[4..] {
        for l in fs::read_to_string(p).unwrap().lines() {
            let (j, g) = Meta::new(l);
            if (j.w, j.h, j.low, j.roof, j.op) != (m.w, m.h, m.low, m.roof, m.op) {
                continue;
            }
            if seen0.insert(g) {
                seeds.push(g);
            }
        }
    }
    let mut t = Test::new();
    let mut et = Metrics::new();
    let mut trial = 0usize;
    let mut batch = vec![];
    let mut times = [0usize; 10];
    let mut yield17 = [0usize; 10];
    let mut inset = HashMap::new();
    let mut winners = 0;
    let mut all = [0usize; 11];
    let mut state = HashMap::new();
    let mut active = HashSet::new();
    let mut gridseen = HashSet::new();
    let mut maps: [Bin; MAPS] = std::array::from_fn(|_| Bin::default());
    let mut arms = vec![];
    let mut sides = vec![];
    for (p, k) in [
        ("sleft", vec![0, 1, 6, 12, 18, 24, 30]),
        ("sright", vec![3, 4, 5, 10, 11, 16, 17, 23, 29, 35]),
        ("sbottom", vec![36, 39, 41, 42, 45, 47, 48, 49, 51, 52, 53]),
        ("glead", vec![0, 1, 6, 12, 18, 24, 30]),
        ("gr", vec![3, 4, 5, 10, 11, 16, 17, 23, 29, 35]),
    ] {
        let path = format!("inputs/{p}");
        if let Ok(s) = fs::read_to_string(&path) {
            let mut d = vec![];
            for l in s.lines() {
                if l.len() == k.len() {
                    d.extend_from_slice(l.as_bytes());
                }
            }
            if !d.is_empty() {
                arms.push(d);
                sides.push(k)
            }
        }
    }
    let mut transit = HashMap::new();
    let mut flags = [0usize; 12];
    let limit = env::var("TRANSIT_MAP")
        .ok()
        .map(|a| a.parse::<u64>().unwrap())
        .unwrap_or(4096);
    let mut tick = 0;
    let mut seed = 0usize;
    let mut logs = 0;
    let mut projected = 0;
    let mut near = 0;
    let mut checked = 0;
    let mut dropped = 0;
    eprintln!(
        "initial {} seeds, {}x{} closed={} {style}",
        seeds.len(),
        m.w,
        m.h,
        m.op
    );
    let cap = env::var("TRIALS")
        .map(|x| x.parse().unwrap())
        .unwrap_or(1800000usize);
    assert_eq!((m.w, m.h, m.low, m.roof, m.op), (6, 9, -1, 5, false));
    while trial < cap {
        tick += 1;
        if tick % 128 == 0 && et.time() >= mx || tick >= 16000000 {
            break;
        }
        let (g, kind) = if seed < seeds.len() {
            seed += 1;
            (seeds[seed - 1], 9)
        } else if let Some(v) = batch.pop() {
            v
        } else {
            if et.valid == 0 {
                break;
            }
            let i = r.pick(MAPS);
            let j = r.pick(MAPS);
            let a = maps[i].choose(&mut r);
            let b = maps[j].choose(&mut r);
            let mut g = a.g;
            if r.pick(42) == 0 {
                g = r.sample(&seeds);
            }
            let mut ks = region(&m, &a, &mut r);
            if style < 6 {
                ks.retain(|k| ![7, 8, 9, 16, 29, 35, 43, 44, 46, 50].contains(k));
            }
            if ks.is_empty() {
                continue;
            }
            let x = r.pick(100);
            let k = if x < 10 {
                // Enumerate discrete local wiring changes around empirically failing motors.
                let n = if r.pick(5) == 0 { 3 } else { 2 };
                let mut cube = Vec::new();
                for &k in ks.iter().take(n) {
                    let prev = g.cells[k];
                    let mut table = [prev; 3];
                    for i in 1..=2 {
                        if i == 1 && b.g.cells[k] != prev && !lock(b.g.cells[k]) && r.pick(2) == 1 {
                            table[i] = b.g.cells[k];
                        } else {
                            alter(&m, &mut g, k, &mut r);
                            table[i] = g.cells[k];
                        }
                    }
                    cube.push((k, table));
                }
                for mut code in 1..3usize.pow(cube.len() as u32) {
                    let mut z = g;
                    for &(k, t) in &cube {
                        z.cells[k] = t[code % 3];
                        code /= 3;
                    }
                    batch.push((z, 0));
                }
                0
            } else if x < 39 {
                let n = r.sample(&[2usize, 3, 4, 5, 6, 7]);
                for &k in ks.iter().take(n) {
                    if !lock(b.g.cells[k]) {
                        g.cells[k] = b.g.cells[k];
                    }
                }
                if r.pick(2) == 0 {
                    let k = r.sample(&ks[..ks.len().min(n)]);
                    alter(&m, &mut g, k, &mut r);
                }
                1
            } else if x < 66 && !sides.is_empty() {
                comp(&arms, &sides, &m, &mut g, &mut r);
                if r.pick(4) == 0 {
                    comp(&arms, &sides, &m, &mut g, &mut r);
                }
                for _ in 0..r.pick(3) {
                    let k = r.sample(&ks);
                    alter(&m, &mut g, k, &mut r);
                }
                2
            } else if x >= 93 {
                permissible(&m, &mut g, &mut r);
                if r.pick(2) == 0 {
                    for &k in ks.iter().take(2) {
                        alter(&m, &mut g, k, &mut r);
                    }
                }
                3
            } else if x >= 84 {
                let mut motors: Vec<_> = ks
                    .iter()
                    .copied()
                    .filter(|&k| b"udrlURDW".contains(&g.cells[k]))
                    .collect();
                if let Some(&k) = motors.first() {
                    if r.pick(2) == 0 {
                        let holes: Vec<_> = ks
                            .iter()
                            .copied()
                            .filter(|&j| g.cells[j] == 46 && !explicit(&m, &g, j))
                            .collect();
                        if !holes.is_empty() {
                            let j = r.sample(&holes);
                            g.cells.swap(j, k);
                        }
                    } else {
                        g.cells[k] = r.sample(b"rrllududUDRW^v<>.u");
                    }
                }
                if r.pick(3) != 0 {
                    let k = r.sample(&ks);
                    alter(&m, &mut g, k, &mut r);
                }
                4
            } else {
                let n = r.sample(&[1usize, 1, 1, 2, 2, 3, 3, 4, 5, 6]);
                if r.pick(4) == 0 {
                    let mut u: Vec<_> = ks
                        .iter()
                        .copied()
                        .filter(|&k| b"^v<>".contains(&g.cells[k]))
                        .collect();
                    if u.len() > 1 {
                        for &k in u.iter().take(n + 1) {
                            g.cells[k] = r.sample(b"^v<>");
                        }
                    }
                } else {
                    for &k in ks.iter().take(n) {
                        alter(&m, &mut g, k, &mut r);
                    }
                }
                4 + n.min(4)
            };
            (g, k)
        };
        if style == 6 && m.op && m.w == 7 {
            if g.cells[42] != b'r'
                || g.cells[43] != b'B'
                || g.cells[44] != b'u'
                || g.cells[45] != b'>'
                || g.cells[46] != b'u'
            {
                continue;
            }
        }
        if !active.insert(g) {
            continue;
        }
        trial += 1;
        times[kind] += 1;
        let Some(mut z) = t.cycle(&m, &g, false, false) else {
            continue;
        };
        let [o, c] = z.z;
        let n = count17(o.err) + count17(c.err);
        if (n <= 1 || o.near | c.near == 0) && o.finish + c.finish > 0 && z.won == 0 {
            checked += 1;
            if let Some(v) = t.cycle(&m, &g, false, true) {
                if v.won != 0 {
                    z = v;
                }
            }
        }
        et.add(z, &m, &g);
        let qp = rate(&m, &g, &z, style);
        let meta = info(o, c);
        let mut cnt = 0;
        for (i, a) in maps.iter_mut().enumerate() {
            let (k, cost) = qp[i];
            let slot = if i == 2 || i == 6 {
                k
            } else {
                hword(k) % limit
            };
            cnt += a.insert(
                Pick {
                    g,
                    cost,
                    slot,
                    a: meta,
                },
                &mut r,
            ) as usize;
        }
        yield17[kind] += cnt;
        let impact = (
            o.err,
            c.err,
            o.near,
            c.near,
            o.delivered,
            c.delivered,
            o.finish + c.finish,
        );
        let peak = count17(o.near) + count17(c.near);
        let deep = (o.delivered & c.delivered & 16 != 0) as usize;
        all[0] += (o.err == 0) as usize;
        all[1] += (c.err == 0) as usize;
        all[2] += (n == 1) as usize;
        all[3] += (n == 1 && deep != 0) as usize;
        all[4] += (peak == 0) as usize;
        all[5] += (n == 1 && peak == 0) as usize;
        all[6] += (o.err == 0 && c.err.count_ones() == 1) as usize;
        all[7] += (n == 1 && o.finish + c.finish == 0) as usize;
        all[8] += (n == 1 && o.finish + c.finish == 0 && peak == 0) as usize;
        all[9] += (z.won == 2 || z.won == 4) as usize;
        all[10] += (z.won > 9) as usize;
        let low = tight(&z);
        let shape = (
            o.err,
            c.err,
            o.delivered,
            c.delivered,
            (o.near | c.near),
            o.finish + c.finish,
        );
        let rank = qp[4].1 + qp[5].1;
        let u = o.validchain;
        let vc = c.err == 0;
        let x = u & 7 == 7;
        let v = u & 24 == 24;
        let w = u & 0x3c0 == 0x3c0;
        let flags0 = [
            x,
            x && vc,
            x && v,
            x && v && vc,
            x && v && w,
            x && v && w && vc,
            o.ready & 2 != 0 && v,
            o.ready & 2 != 0 && v && vc,
            o.home.count_ones() >= 5 && vc,
            o.home & 1 != 0 && vc,
            o.home & 1 != 0 && v && vc,
            o.home == 63 && vc,
        ];
        for (i, v) in flags0.iter().enumerate() {
            if *v {
                flags[i] += 1;
            }
        }
        if o.home != 0 || u != 0 {
            let key = (o.home, o.validchain, o.ready, c.err, o.err);
            let value = (o.finish + c.finish, o.near.count_ones(), o.t);
            if transit.get(&key).is_none_or(|&z| value < z) {
                transit.insert(key, value);
                if (vc || x && v || n <= 1)
                    && (u.count_ones() >= 7 || o.home.count_ones() >= 4 || x || o.ready & 2 != 0)
                {
                    println!(
                        "CHAIN {low} {} {} {:x} {:x} {:x} {:x} {:x} {} {}",
                        o.err,
                        c.err,
                        o.home,
                        o.validchain,
                        o.ready,
                        o.same,
                        o.store,
                        o.stamp
                            .iter()
                            .take(11)
                            .map(|q| q.to_string())
                            .collect::<Vec<_>>()
                            .join("."),
                        m.name(&g)
                    );
                }
            }
        }
        if o.peak >= 8 && o.delivered & 16 != 0 {
            let id = (o.err, c.err, o.delivered, o.store, o.movable);
            if inset.get(&id).is_none_or(|&a| rank > a) {
                inset.insert(id, rank);
                println!(
                    "PUSH {low} {} {} {:x} {:x} {:x} {:x} {:x} {:x} {}",
                    o.err,
                    c.err,
                    o.delivered,
                    c.delivered,
                    o.store,
                    c.store,
                    o.movable,
                    c.movable,
                    m.name(&g)
                );
            }
        }
        if z.won != 0 && winners == 0 {
            eprintln!(
                "first match after {trial} trials, {} CPU seconds",
                et.time()
            );
        }
        if z.won != 0
            || n <= 2 && state.get(&impact).is_none_or(|&u| u < rank)
            || peak == 0 && n <= 5 && gridseen.insert(shape)
        {
            state.insert(impact, rank);
            let label = if z.won != 0 {
                "MATCH"
            } else if peak == 0 {
                "NEAR"
            } else {
                "EFFECT"
            };
            println!(
                "{label} {} {low} {} {} {} {} {:x} {:x} {:x} {:x} {} {} {} {} {:x} {:x} {}",
                z.won,
                o.err,
                c.err,
                o.near,
                c.near,
                o.delivered,
                c.delivered,
                o.offloaded,
                c.offloaded,
                o.brief,
                c.brief,
                o.t,
                c.t,
                o.movement,
                c.movement,
                m.name(&g)
            );
            if z.won > 0 {
                winners += 1;
            }
        }
        if et.time() > ((logs + 1) * 40) as f64 {
            logs += 1;
            et.report(trial);
            eprintln!("near {all:?} checked {checked}");
        }
    }
    et.report(trial);
    eprintln!(
        "near {all:?} recovery {checked} source {times:?} new {yield17:?} found={winners} maps {:?}",
        maps.iter()
            .map(|x| (x.items.len(), x.replace))
            .collect::<Vec<_>>()
    );
    eprintln!("stages {flags:?} records {}", transit.len());
    let mut old = HashSet::new();
    for (i, b) in maps.iter().enumerate() {
        for z in &b.items {
            if old.insert(z.g) {
                println!("SAVED {i} {} {} {}", z.cost, z.slot, m.name(&z.g));
            }
        }
    }
}
