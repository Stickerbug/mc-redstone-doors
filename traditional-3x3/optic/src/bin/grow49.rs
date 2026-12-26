#![allow(dead_code, unused_imports, unused_variables)]
include!("../tiny.rs");
const A49: [usize; 6] = [
    cell(3, 4),
    cell(4, 4),
    cell(3, 3),
    cell(4, 3),
    cell(3, 2),
    cell(4, 2),
];
fn put49(b: &mut Board, states: [B; 6]) {
    for (i, v) in A49.into_iter().zip(states) {
        b[i] = v;
    }
    if states
        .iter()
        .any(|s| matches!(s, B::Wire { .. } | B::Pane { .. } | B::Note { .. }))
    {
        let mut w = nw(b);
        for i in A49 {
            if matches!(b[i], B::Pane { .. } | B::Wire { .. } | B::Note { .. }) {
                let pos = p(i);
                for d in redsim::Dir::ALL {
                    let c = pos.rel(d);
                    let v = w.get(c);
                    b[i] = bh::update_shape(&mut w, b[i], pos, d, c, v);
                }
                w.put(pos, b[i]);
            }
        }
    }
}
fn cargo(v: u8) -> B {
    match v {
        b'G' => fill("glass"),
        b'K' => fill("sculk_sensor"),
        b'k' => fill("calibrated_sculk_sensor"),
        b'y' => fill("oak_leaves[persistent=true]"),
        b'j' => fill("beacon"),
        b'm' => fill("scaffolding"),
        b'h' => fill("hopper[facing=west]"),
        b'S' => fill("redstone_wire[east=side,north=side,west=side,south=side]"),
        _ => rblock(v as char),
    }
}
#[derive(Default, Debug, Hash, PartialEq, Eq, Clone)]
struct Trace49 {
    r: Vec<u8>,
    score: u16,
    flight: bool,
    full: bool,
    rest: u8,
}
fn saved(w: &World) -> String {
    (0..=4)
        .rev()
        .map(|y| (0..=4).map(|x| pretty(w.get(q(x, y)))).collect::<String>())
        .collect::<Vec<_>>()
        .join(" ")
}
fn burst(w: &mut World, y: i32, on: bool) {
    act(w, (-1, y), on)
}
fn signal(w: &mut World, op: bool, pr: bool, base: &Board) -> Trace49 {
    let mut res = Trace49 {
        score: 99,
        ..Default::default()
    };
    let st = base[cell(1, if op { 1 } else { -1 })];
    let mut last = String::new();
    let mut a = false;
    let mut n = 0;
    w.use_block(q(1, 5));
    for t in 1..=70 {
        if op {
            if [10, 14, 26, 30].contains(&t) {
                burst(w, 1, true)
            }
            if [11, 15, 27, 31].contains(&t) {
                burst(w, 1, false)
            }
        }
        w.tick();
        if !w.errors.is_empty() || !w.drops.is_empty() {
            return res;
        }
        let now = matches!(w.get(q(4, 1)), B::Piston { extended: true, .. });
        if a != now {
            res.r.push(t as u8);
            a = now;
        }
        if pr {
            let cur = saved(w);
            if cur != last {
                println!("{t:2} {cur}");
                last = cur;
            }
        }
        for (x, y) in [(3, 5), (4, 5), (5, 4), (5, 3), (5, 2), (5, 1)] {
            if w.get(q(x, y)) != B::Air {
                res.flight = true;
                return res;
            }
        }
        if t > 12 && res.r.is_empty() && w.idle() {
            return res;
        }
        if !pr && t >= 21 && res.r.is_empty() {
            return res;
        }
        if w.idle() && (!op || t >= 31) {
            res.rest = t as u8;
            break;
        }
    }
    if res.rest == 0 || res.r.len() < 3 {
        return res;
    }
    let mut score = 0;
    for (x, y, c) in [
        (0, 1, !op),
        (1, 1, !op),
        (2, 1, !op),
        (3, 1, op),
        (3, 0, op),
        (2, 2, !op),
    ] {
        if x == 0 || x == 1 && !op {
            continue;
        }
        if w.get(q(x, y)) != if c { st } else { B::Air } {
            score += 1;
        }
    }
    for (x, y) in [(3, -1), (4, 1), (4, 0)] {
        let pt = q(x, y);
        if w.get(pt) != base[cell(x, y)] {
            score += 1;
        }
    }
    res.score = score;
    res.full = score == 0;
    res
}
fn part(op: bool) -> Board {
    let mut b = raw49(op);
    for i in 0..63 {
        let pos = p(i);
        if pos.x < 0 || pos.y < 0 && pos.x < 3 {
            b[i] = B::Air;
        }
    }
    b[cell(-1, 1)] = fill("r");
    if op {
        for x in 0..=2 {
            b[cell(x, 0)] = B::Air;
        }
    }
    b
}
struct Trial {
    base: Board,
    d: Board,
    b: Board,
    now: Instant,
    n: u64,
    seen: HashSet<Trace49>,
    tried: u64,
    active: u64,
    done: u64,
    inp: [Vec<u8>; 6],
    key: [u8; 6],
    states: [B; 6],
    pal: [B; 256],
    flag: bool,
    best: i32,
}
impl Trial {
    fn tryit(&mut self, pr: bool) {
        self.n += 1;
        if self.n % 500000 == 0 {
            eprintln!(
                "n {} tried {} active {} done {} {:?} sig {} best {}",
                self.n,
                self.tried,
                self.active,
                self.done,
                self.now.elapsed(),
                self.seen.len(),
                self.best
            );
        }
        let tag = std::str::from_utf8(&self.key).unwrap();
        let mut base = self.base;
        put49(&mut base, self.states);
        let mut w = nw(&base);
        if A49.iter().any(|i| !bh::can_survive(&w, &base[*i], p(*i))) {
            return;
        }
        self.tried += 1;
        let r = signal(&mut w, true, pr, &base);
        if pr {
            println!("probe {r:?}");
        }
        if !pr && (r.flight || r.r.len() < 3 || r.score > 3) {
            return;
        }
        self.active += 1;
        let mut a = self.b;
        let mut d = self.d;
        put49(&mut a, self.states);
        put49(&mut d, self.states);
        for left in ["F", "P", "^", "N"] {
            let wall = left == "P";
            if !wall {
                a[cell(-2, 0)] = fill(left);
                d[cell(-2, 0)] = fill(left);
            } else {
                a[cell(-2, 0)] = fill("iron_bars[east=true]");
                d[cell(-2, 0)] = fill("iron_bars[east=true]");
            }
            let o = fire(&a, &d, &[], 2, wall, pr, None);
            if !pr && (o.errors > 3 || o.stop == 0) {
                continue;
            }
            let c = fire(&d, &a, &[], 2, wall, pr, None);
            let f = (o.errors as i32, c.errors as i32, c.stop != 0);
            let r = Trace49 {
                score: r.score,
                r: o.r.iter().map(|a| *a as u8).collect(),
                ..r.clone()
            };

            if pr
                || f.2
                    && (f.0 + f.1 < self.best
                        || f.0 + f.1 < 7 && self.seen.insert(r.clone())
                        || f.0 == 0 && f.1 == 0)
            {
                if f.0 == 0 && f.1 == 0 {
                    self.done += 1;
                }
                if f.2 {
                    self.best = self.best.min(f.0 + f.1);
                }
                println!("{} {tag} {left} {f:?} {r:?} c{:?}", f.0 + f.1, c.r);
                io::stdout().flush().unwrap();
            }
        }
    }
    fn scan(&mut self, i: usize, hit: bool) {
        if i == 6 {
            if hit {
                self.tryit(false)
            }
            return;
        }
        for a in 0..self.inp[i].len() {
            let c = self.inp[i][a];
            self.key[i] = c;
            self.states[i] = self.pal[c as usize];
            let h = hit || i % 2 == 0 && b"<PtbaXZA9sSwgKky1234".contains(&c);
            if i == 4 && !h {
                continue;
            }
            if i == 5
                && !b"^<>sStawZbAXludrUBRKk".contains(&c)
                && !b"^vudrtasSwB>AZXbKk1234912349".contains(&self.key[3])
                && !b"<lruBadbZXKky".contains(&self.key[4])
            {
                continue;
            }
            self.scan(i + 1, h);
        }
    }
}
fn main() {
    let a = env::args().collect::<Vec<_>>();
    let mode = &a[1];
    let wide = mode.contains("long");
    let mut pal = [B::Air; 256];
    let inp = match mode.as_str() {
        "one" => std::array::from_fn(|i| a[2].as_bytes()[i..i + 1].to_vec()),
        "slide" => [
            "<Q.LNP^vudr",
            ".QNLF^vsadul",
            "<v^Q.NPulrd",
            "v^<.LNQFdrul",
            "QIF.<^vudrl",
            "^.Q<>vudl",
        ]
        .map(|v| v.as_bytes().to_vec()),
        "sync" => [
            "<PQL.FN^vdsw",
            "LNQFv^sPdatXu",
            "<v^QLPBFNsu.",
            "LNFQJPcv^<>sudl",
            "I.FQ<uv^",
            "^LQs.",
        ]
        .map(|v| v.as_bytes().to_vec()),
        "long" => [
            "<P.LQv^swtZX",
            "<.QLNFsav^XAt",
            "<v^Q.LtXbZs",
            "^LNQFJswuvtaA",
            "<QIF.P^ubZtX",
            "^Q.s",
        ]
        .map(|v| v.as_bytes().to_vec()),
        _ => std::array::from_fn(|i| a[2 + i].as_bytes().to_vec()),
    };
    for v in inp.iter().flatten() {
        pal[*v as usize] = cargo(*v);
    }
    let mut b = part(true);
    b[cell(1, -1)] = fill("Q");
    let mut f = Trial {
        base: b,
        d: raw49(false),
        b: raw49(true),
        now: Instant::now(),
        n: 0,
        seen: HashSet::new(),
        tried: 0,
        active: 0,
        done: 0,
        inp,
        key: [0; 6],
        states: [B::Air; 6],
        pal,
        flag: wide,
        best: 999,
    };
    if mode == "one" {
        f.key.copy_from_slice(a[2].as_bytes());
        f.states = f.key.map(cargo);
        f.tryit(true);
        return;
    }
    f.scan(0, false);
    eprintln!(
        "end {} {} {} {} best {} {:?}",
        f.n,
        f.tried,
        f.active,
        f.done,
        f.best,
        f.now.elapsed()
    );
}
