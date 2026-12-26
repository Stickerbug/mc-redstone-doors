include!("floor54.rs");
const RGN: [usize; 16] = [
    cell(-1, 0),
    cell(-1, -1),
    cell(3, -1),
    cell(4, -1),
    cell(-1, -2),
    cell(0, -2),
    cell(1, -2),
    cell(2, -2),
    cell(3, -2),
    cell(4, -2),
    cell(-1, -3),
    cell(0, -3),
    cell(1, -3),
    cell(2, -3),
    cell(3, -3),
    cell(4, -3),
];
type Genes = [u8; 19];
fn desc(g: &Genes) -> String {
    let as_str = |j: usize, l: usize| std::str::from_utf8(&g[j..l]).unwrap();
    format!(
        "{}/{}/{}/{} {} {} {}",
        as_str(0, 1),
        as_str(1, 4),
        as_str(4, 10),
        as_str(10, 16),
        g[16],
        g[17],
        g[18]
    )
}
fn gene(txt: &str, x: u8, k: u8, offset: u8) -> Genes {
    let mut out = [46; 19];
    for (i, c) in txt.bytes().filter(|c| *c != 47).enumerate() {
        out[i] = c;
    }
    out[16] = x;
    out[17] = k;
    out[18] = offset;
    out
}
fn pal0() -> [B; 256] {
    let mut v = [B::Air; 256];
    for u in ".^v<>udrlUDWRFJHINQLTscwPbZXBtiazgf56781234".bytes() {
        v[u as usize] = rblock(u as char);
    }
    v
}
fn smallbase(open: bool) -> Board {
    let mut b = machine(open);
    for i in 0..63 {
        let a = p(i);
        if a.y > 1 || a.y == 1 && a.x >= 0 && a.x != 1 {
            b[i] = B::Air
        }
    }
    b[cell(1, 2)] = fill("I");
    b[cell(0, 1)] = B::Air;
    b[cell(-1, 1)] = fill("R");
    b[cell(2, 1)] = fill("I");
    b
}
#[derive(Default, Debug, Clone, Hash, PartialEq, Eq)]
struct Mark {
    np: u16,
    tt: u16,
    idi: u16,
    mid: u16,
    end: u16,
    hot: u16,
    local: u16,
    miss: u16,
    face: u16,
    ph: u16,
    reach: u16,
    out: u16,
}
fn descm(m: &Mark) -> String {
    format!(
        "{}h{}m{}s{}a{:x}x{:x}k{:x}t{}p{}",
        m.face, m.miss, m.mid, m.end, m.hot, m.reach, m.local, m.idi, m.ph
    )
}
struct Tool54 {
    pal: [B; 256],
    bases: [Board; 2],
    stone: B,
    air: B,
    deck: [i32; 3],
    set: usize,
}
impl Tool54 {
    fn new() -> Self {
        Self {
            pal: pal0(),
            bases: [smallbase(false), smallbase(true)],
            stone: fill("Q"),
            air: B::Air,
            deck: [0; 3],
            set: 0,
        }
    }
    fn make(&self, g: &Genes, op: bool) -> Board {
        let mut d = self.bases[op as usize];
        for (i, j) in RGN.into_iter().enumerate() {
            d[j] = self.pal[g[i] as usize];
        }
        d
    }
    fn test(&self, g: &Genes, op: bool, pr: bool) -> Option<Mark> {
        let b = self.make(g, op);
        let u = &self.bases[(!op) as usize];
        let mut w = nw(&b);
        let mut mark = Mark::default();
        for r in RGN {
            if !bh::can_survive(&w, &b[r], p(r)) {
                return None;
            }
        }
        let xt = g[16] as i32;
        let k = g[17] as i32 + (if op { g[18] as i32 - 6 } else { 0 });
        let mut last = String::new();
        let mut was0 = false;
        let mut prev = [false; 16];
        for t in 1..=71 {
            let x = t - xt;
            if x == 0 || x == 6 || x == 14 {
                act(&mut w, (4, 0), true);
            }
            if x == 2 || x == 8 || x == 16 {
                act(&mut w, (4, 0), false);
            }
            if t == k {
                act(&mut w, (-1, 1), true);
            }
            if t == k + 2 {
                act(&mut w, (-1, 1), false);
            }
            w.tick();
            if pr {
                let st = drawing(&w);
                if st != last {
                    println!("{t:2} {st}");
                    last = st;
                }
            }
            if !w.errors.is_empty()
                || !w.drops.is_empty()
                || (-3..=0).any(|y| w.get(q(-2, y)) != B::Air || w.get(q(5, y)) != B::Air)
                || (-1..=4).any(|x| w.get(q(x, -4)) != B::Air)
            {
                return None;
            }
            if t == xt - 2 && !op {
                // first pulse on the down-facing piston must not send the backing column below the frame.
                let locked = (-3..=0).any(|y| {
                    !redsim::piston::is_pushable(
                        w.get(q(3, y)),
                        redsim::Dir::Down,
                        true,
                        redsim::Dir::Down,
                    )
                });
                if !locked {
                    mark.out = 1;
                }
            }
            let mut on = 0;
            for y in [-3, -2, -1] {
                for x in 0..=2 {
                    if let B::Piston { extended: true, .. } = w.get(q(x, y)) {
                        let z = ((y + 3) * 3 + x) as usize;
                        if !prev[z] {
                            mark.np += 1;
                        }
                        prev[z] = true;
                        on |= 1 << z;
                    } else {
                        prev[((y + 3) * 3 + x) as usize] = false;
                    }
                }
            }
            mark.hot |= on;
            for (r, (x, y)) in [(-1, -1), (3, -1), (-1, -2), (4, -2), (-1, -3), (4, -3)]
                .into_iter()
                .enumerate()
            {
                if let B::Piston { extended: true, .. } = w.get(q(x, y)) {
                    mark.local |= 1 << r;
                }
            }
            let mut hit = 0;
            for (r, (x, y)) in [(0, -1), (1, -1), (2, -1), (0, 0), (1, 0), (1, 1)]
                .into_iter()
                .enumerate()
            {
                if w.get(q(x, y)) == self.stone {
                    hit |= 1 << r;
                }
            }
            let got = if op {
                (hit & 7u16).count_ones() as u16
            } else {
                (hit >> 3u16).count_ones() as u16
            };
            mark.reach |= 1 << if op { hit & 7 } else { hit >> 3 };
            if got > mark.tt {
                mark.tt = got;
            }
            if t <= xt + 12 && hit & 32 != 0 && !op {
                mark.ph += 1;
            }
            let mid = !op && hit & 32 != 0 || op && w.get(q(1, 1)) == B::Air;
            if mid {
                mark.mid += 1;
                was0 = true;
            }
            if op && was0 && w.get(q(1, -2)) == self.pal['u' as usize] {
                mark.end = 1;
            }
            if op && was0 && hit & 2 != 0 {
                mark.end = 2;
            }
            if op && t >= xt + 22 && mark.hot & 128 == 0 && !pr {
                return None;
            }
            if w.idle() && x >= 16 && t >= k + 2 {
                mark.idi = t as u16;
                break;
            }
        }
        for i in 0..35 {
            let loc = p(i);
            if loc.x < -1 {
                continue;
            }
            let ex = if RGN.contains(&i) { b[i] } else { u[i] };
            if w.get(loc) != ex {
                if loc.x >= 0 && loc.x < 3 && loc.y >= 0 {
                    mark.face += 1;
                }
                if w.get(loc).kind() != ex.kind()
                    || matches!(ex, B::Piston { .. } | B::Observer { .. })
                {
                    mark.miss += 1;
                }
            }
        }
        Some(mark)
    }
}
