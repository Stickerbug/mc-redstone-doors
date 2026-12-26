include!("roof.rs");
#[derive(Clone)]
struct Cue {
    r: String,
    l: String,
    xt: i32,
    left: [Prog; 2],
    obs: [u64; 2],
}
fn prog(word: &str) -> Prog {
    let mut it = word.split('/').map(|c| {
        c.split(',')
            .filter_map(|v| v.parse::<usize>().ok())
            .fold(0, |a, i| a | (1u64 << i))
    });
    Prog {
        rise: it.next().unwrap(),
        fall: it.next().unwrap(),
        obs: it.next().unwrap(),
    }
}
fn cues(full: bool) -> Vec<Cue> {
    let mut seen = HashSet::new();
    let mut data = vec![];
    for v in include_str!("../chords.txt").lines() {
        let mut a = v.split_whitespace();
        let xt = a.next().unwrap().parse::<i32>().unwrap();
        let r = match xt {
            10 => "<2LQ^L^",
            14 => "<4NQ^L^",
            16 => "<41Q^L^",
            _ => panic!(),
        }
        .to_owned();
        let l = a.next().unwrap().to_owned();
        let o = prog(a.next().unwrap());
        let c = prog(a.next().unwrap());
        let mut key = (xt, o.obs, c.obs);
        if full {
            key.1 = o.rise;
            key.2 = c.rise;
        }
        if !seen.insert(key) {
            continue;
        }
        let mut rgt = 0;
        for v in [2, 6, 10, 16, 20] {
            rgt |= 1u64 << (xt + v);
        }
        let obs = [c.obs, o.obs];
        data.push(Cue {
            r,
            l,
            xt,
            left: [c, o],
            obs,
        });
    }
    data
}
fn compose(c: &Cue, g: &Genes, v: &Tool54, op: bool) -> Board {
    let mut b = roof(&c.r, &c.l, op);
    for (i, j) in RGN.into_iter().enumerate() {
        b[j] = v.pal[g[i] as usize];
    }
    b
}
fn test_full(c: &Cue, g: &Genes, v: &Tool54, op: bool, pr: bool) -> (i32, i32, i32, i32) {
    let ab = compose(c, g, v, op);
    let ba = compose(c, g, v, !op);
    let mut w = nw(&ab);
    if pr {
        println!("start {}", drawing(&w));
    }
    let mut res = [0; 4];
    for i in 0..2 {
        let opening = op != (i == 1);
        let a = pass54(&mut w, if i == 0 { &ba } else { &ab }, opening, pr, 105);
        if pr {
            println!("pass {a:?}");
        }
        if a.stop || a.idle == 0 {
            return (999, 999, 999, 999);
        }
        res[2 * i] = a.face;
        res[2 * i + 1] = a.err;
    }
    (res[0], res[1], res[2], res[3])
}
struct Rnd(u64);
impl Rnd {
    fn rng(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.rng() % n as u64) as usize
    }
    fn sample<T: Copy>(&mut self, s: &[T]) -> T {
        s[self.pick(s.len())]
    }
}
#[derive(PartialEq, Eq, Hash, Debug, Copy, Clone, Default)]
struct State {
    hub: u16,
    edge: u16,
    act: u16,
    pos: u16,
    visited: u16,
    peak: u8,
    stable: u8,
    face: u8,
    loss: u8,
    outer: u8,
    pre: u8,
    err: u8,
    rest: u8,
    combo: u32,
}
fn label(d: &State) -> String {
    format!(
        "{}-{}e{}f{}t{}s{}w{}.{:03x}:{:03x}:{:x}k{}r{}",
        d.peak,
        d.stable,
        d.err,
        d.face,
        d.rest,
        d.pre,
        d.outer,
        d.pos,
        d.hub,
        d.combo,
        d.loss,
        d.edge
    )
}
struct Lower {
    left: u64,
    right: u64,
    xt: i32,
}
fn test_lower(
    w: &mut World,
    op: bool,
    stim: Lower,
    pr: bool,
    b: &Board,
    v: &Tool54,
) -> Option<State> {
    let mut a = State::default();
    let mut old = String::new();
    let t0 = stim.xt;
    let upto = (64 - stim.left.leading_zeros() as i32).max(t0 + 21);
    let mut was = 0;
    let mut bitmask = 0u16;
    let mut peak = 0u8;
    let mut reached = 0;
    let mut code = 0u32;
    let mut centermoved = false;
    let mut arrived = false;
    let mut befores = 0;
    let mut cnt = 0;
    if pr {
        println!("init {}", drawing(&w));
    }
    for t in 1..=82 {
        if t <= 64 {
            let tbit = 1u64 << (t - 1);
            if (stim.left & tbit) != 0 {
                facing_pulse(w, 1, q(-1, 0));
            }
            if (stim.right & tbit) != 0 {
                facing_pulse(w, 1, q(4, -1));
            }
        }
        // The X piston transfers the rightmost floor block. Replaying its three strokes
        // exactly is necessary when there is a third extractor at (2,-2).
        let x = t - t0;
        if matches!(x, 0 | 6 | 14) {
            act(w, (4, 0), true);
        }
        if matches!(x, 2 | 8 | 16) {
            act(w, (4, 0), false);
        }
        w.tick();
        if pr {
            let txt = drawing(w);
            if txt != old {
                println!("{t:2} {txt}");
                old = txt;
            }
        }
        if !w.errors.is_empty() || !w.drops.is_empty() {
            return None;
        }
        if !op && x == -2 {
            a.outer = 1;
            for y in (-3..=0).rev() {
                let r = w.get(q(3, y));
                if r == B::Air {
                    break;
                }
                if !redsim::piston::is_pushable(r, redsim::Dir::Down, true, redsim::Dir::Down) {
                    a.outer = 0;
                    break;
                }
            }
        }
        let mut active = 0u16;
        for y in -3..=-1 {
            for x in 0..3 {
                let r = w.get(q(x, y));
                let j = (y + 3) * 3 + x;
                if let B::Piston { extended, .. } = r {
                    a.pos |= 1 << j;
                    if extended {
                        active |= 1 << j;
                    }
                }
            }
        }
        for (i, (x, y)) in [(-1, -1), (3, -1), (-1, -2), (4, -2), (-1, -3), (4, -3)]
            .iter()
            .enumerate()
        {
            if matches!(w.get(q(*x, *y)), B::Piston { extended: true, .. }) {
                a.edge |= 1 << i;
            }
        }
        let mut fresh = active & !was;
        was = active;
        while fresh != 0 {
            let z = fresh.trailing_zeros();
            fresh &= fresh - 1;
            if (code >> (3 * z)) & 7 < 7 {
                code += 1 << (3 * z);
            }
        }
        a.hub |= active;
        bitmask = 0;
        for (i, (x, y)) in [
            (0, -1),
            (1, -1),
            (2, -1),
            (0, 0),
            (1, 0),
            (2, 0),
            (1, 1),
            (0, 1),
            (3, 0),
        ]
        .iter()
        .enumerate()
        {
            if w.get(q(*x, *y)) == v.stone {
                bitmask |= 1 << i;
            }
        }
        if op {
            let above = w.get(q(1, 1));
            let mask = bitmask & 7;
            a.visited |= 1 << mask;
            if active & 128 != 0 {
                peak = peak.max(1)
            }
            if above == B::Air {
                centermoved = true;
                peak = peak.max(2);
                if bitmask & 16 != 0 {
                    peak = peak.max(3);
                    arrived = true;
                }
                if arrived && w.get(q(1, -2)) == v.pal[b'u' as usize] {
                    peak = peak.max(4);
                }
                if mask & 2 != 0 {
                    peak = peak.max(5);
                }
                if mask == 7 {
                    peak = 6;
                }
            }
            if peak >= 5 {
                cnt += 1;
            }
        } else {
            if t <= t0 + 14 {
                a.visited |= 1 << ((bitmask >> 3) & 7);
            }
            if bitmask & 192 != 0 {
                peak = peak.max(1);
            }
            if t == t0 + 13 || t == t0 + 14 {
                befores |= (bitmask >> 6) & 3;
            }
        }
        if t >= upto - 1 && w.idle() {
            a.rest = t as u8;
            break;
        }
    }
    a.act = bitmask;
    a.combo = code;
    a.peak = peak;
    a.pre = if op { cnt.min(10) as u8 } else { befores as u8 };
    a.stable = if op {
        (bitmask & 7).count_ones() as u8
    } else {
        ((bitmask >> 3) & 7).count_ones() as u8
    };
    a.face = if op {
        (bitmask & 248).count_ones() as u8 + (bitmask & 256 == 0) as u8
    } else {
        3 - a.stable + ((bitmask & 192).count_ones() != 1) as u8
    };
    a.err = if op {
        3 - a.stable + a.face
    } else {
        a.face + (bitmask & 7).count_ones() as u8
    };
    if a.rest == 0 {
        a.err += 3;
    }
    for j in RGN {
        let p0 = w.get(p(j));
        if p0.kind() != b[j].kind()
            || p0 != b[j] && matches!(p0, B::Observer { .. } | B::Piston { .. })
        {
            a.loss += 1;
        }
    }
    for y in -3..=1 {
        if w.get(q(-2, y)) != B::Air || w.get(q(5, y)) != B::Air {
            return None;
        }
    }
    for x in -1..=4 {
        if w.get(q(x, -4)) != B::Air {
            return None;
        }
    }
    Some(a)
}
fn pair(w: &mut World, c: &Cue, op: bool, b: &Board, v: &Tool54, pr: bool) -> Option<State> {
    let left = c.obs[op as usize] >> 1;
    test_lower(
        w,
        op,
        Lower {
            left,
            right: 0,
            xt: c.xt,
        },
        pr,
        b,
        v,
    )
}
fn seedset() -> Vec<&'static str> {
    vec![
        "^/sl^/^uu>Ls/FLuL>F",
        "^/sl^/vuu>Ls/^>uQ>F",
        "^/sl^/^uu>Ls/FLu>FF",
        "^/Hl^/^uuvv./Rvu>.W",
        "^/^l^/^uuvv./Rvu>.W",
        "^/Ll^/^uuvv^/Rvu>.W",
        "^/^l^/^uu<F^/rvu.WQ",
        "^/Ll^/^uu>v^/N<uFFQ",
        "^/Nl^/Nuuvv./r.vu>l",
        "^/^l^/Ruuv.W/<^u>FQ",
        "^/rl^/^uuvv^/<u>>FQ",
        "^/Fl^/ru.vF./.^u>FN",
        "^/^l^/r.uvv^/.<u>FQ",
        "^/Ll^/^uuvF^/L<u>lQ",
        "^/rl^/FuuuF^/<u>>FQ",
        "^/Hl^/Ruuv.W/^<uvFQ",
        "^/^l^/ru<>.W/^<uvFQ",
        "^/Ll^/ruuv.W/rvu>.W",
        "^/sl^/Luu>Ls/F>uL>N",
        "^/Fl^/^uu>Ls/L<uuLN",
    ]
}
