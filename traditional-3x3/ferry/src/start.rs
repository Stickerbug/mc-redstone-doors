use redsim::{Block as B, BlockPos as P, World, behavior as bh};
use std::{
    collections::{HashMap, HashSet},
    env, fs,
};
fn s(text: &str) -> B {
    B::parse(text).unwrap()
}
fn q(x: i32, y: i32) -> P {
    P::new(x, y, 0)
}
fn text9(t: &[u8]) -> &str {
    std::str::from_utf8(t).unwrap()
}
const fn bit(i: usize) -> u64 {
    1u64 << i
}
const fn mask(q: &[usize]) -> u64 {
    let mut v = 0;
    let mut i = 0;
    while i < q.len() {
        v |= bit(q[i]);
        i += 1;
    }
    v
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
use redsim::Dir;
const NN: usize = 64;
#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
struct Gene {
    cells: [u8; NN],
    lever: [i8; 5],
} // x,y,z,attach,power
#[derive(Clone)]
struct Meta {
    low: i32,
    high: i32,
    floor: i32,
    roof: i32,
    w: usize,
    h: usize,
    op: bool,
    flex: Vec<usize>,
    rare: Vec<usize>,
    all: Vec<usize>,
    pts: [P; NN],
    rim: Vec<P>,
    f: [usize; 9],
    style: usize,
}
fn as_pos(a: [i8; 5]) -> P {
    P::new(a[0] as _, a[1] as _, a[2] as _)
}
fn face(x: i32, y: i32) -> bool {
    (0..3).contains(&x) && (0..3).contains(&y)
}
impl Meta {
    fn new(u: &str) -> (Meta, Gene) {
        let mut it = u.split_whitespace();
        let mut num = || it.next().unwrap().parse::<i32>().unwrap();
        let low = num();
        let roof = num();
        let op = num() != 0;
        let style = num() as usize;
        let lever = std::array::from_fn(|_| num() as i8);
        let data = it.next().unwrap().as_bytes();
        let w = data.iter().position(|&v| v == 47).unwrap();
        let h = (data.len() + 1) / (w + 1);
        assert!(w * h <= NN);
        let high = low + w as i32 - 1;
        let floor = roof - h as i32 + 1;
        let mut cells = [46; NN];
        let mut pts = [q(0, 0); NN];
        let mut all = Vec::new();
        let mut flex = Vec::new();
        let mut rare = Vec::new();
        let mut f = [0; 9];
        for (i, v) in data.iter().copied().filter(|&v| v != 47).enumerate() {
            let x = low + (i % w) as i32;
            let y = roof - (i / w) as i32;
            // Archived contact/twigs variants accidentally used a comma for air.
            cells[i] = if v == b',' { b'.' } else { v };
            pts[i] = q(x, y);
            all.push(i);
            if face(x, y) {
                f[(x + 3 * y) as usize] = i;
                continue;
            }
            let easy = match style {
                8 => y >= 3,
                0 => y >= 3 || y == 2 && (x < 0 || x > 2),
                1 => y < 0,
                2 => y < 0 || x < 0 || x > 2,
                3 => y >= 3 || x < 0 || x > 2,
                _ => true,
            };
            if style == 5 && x <= -1 && y >= -1 {
                rare.push(i)
            } else if easy {
                flex.push(i)
            } else {
                rare.push(i)
            }
        }
        let mut rim = Vec::new();
        for x in low..=high {
            rim.push(q(x, floor - 1));
            rim.push(q(x, roof + 1));
        }
        for y in floor..=roof {
            rim.push(q(low - 1, y));
            rim.push(q(high + 1, y));
        }
        (
            Meta {
                low,
                high,
                floor,
                roof,
                w,
                h,
                op,
                style,
                pts,
                all,
                flex,
                rare,
                rim,
                f,
            },
            Gene { cells, lever },
        )
    }
    fn name(&self, g: &Gene) -> String {
        let [x, y, z, t, p] = g.lever;
        let text = g.cells[..self.w * self.h]
            .chunks(self.w)
            .map(text9)
            .collect::<Vec<_>>()
            .join("/");
        format!(
            "{} {} {} {} {x} {y} {z} {t} {p} {text}",
            self.low, self.roof, self.op as u8, self.style
        )
    }
    fn index(&self, x: i32, y: i32) -> usize {
        (self.roof - y) as usize * self.w + (x - self.low) as usize
    }
    fn contains(&self, p: P) -> bool {
        (self.low..=self.high).contains(&p.x) && (self.floor..=self.roof).contains(&p.y) && p.z == 0
    }
    fn port(&self, g: &mut Gene, r: &mut Rnd) {
        for _ in 0..8 {
            let a = r.sample(&self.flex);
            let p = self.pts[a];
            let x = p.x as i8;
            let y = p.y as i8;
            if b".xhy12345678swtXZabA09".contains(&g.cells[a]) {
                continue;
            }
            let (x, y, z, t) = if p.y == self.roof && r.pick(3) != 0 {
                (x, y + 1, 0, 0)
            } else if p.x == self.low && r.pick(2) == 0 {
                (x - 1, y, 0, 2)
            } else if p.x == self.high && r.pick(2) == 0 {
                (x + 1, y, 0, 1)
            } else if p.y == self.floor && r.pick(2) == 0 {
                (x, y - 1, 0, 3)
            } else {
                (x, y, -1, 4)
            };
            g.lever = [x, y, z, t, r.pick(2) as _];
            return;
        }
    }
}
struct Test {
    pal: [B; 256],
    levers: [[B; 2]; 15],
    quartz: B,
    stepcap: i32,
}
#[derive(Default, Debug, Clone, Copy)]
struct Profile {
    period: i32,
    missing: [u16; 2],
    extra: [i32; 2],
    err: i32,
    stats: [u64; 2],
    prize: [u64; 2],
    moved: [u64; 2],
    t: [i32; 2],
    peak: [i32; 2],
    strokes: [u64; 2],
    mult: [u64; 2],
    power: [u64; 2],
    down: [u64; 2],
    up: [u64; 2],
    fly: [u64; 2],
    path: [i32; 2],
    jam: i32,
    setup: i32,
}
fn hword(x: u64) -> u64 {
    let v = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    let v = (v ^ (v >> 27)).wrapping_mul(0x94d049bb133111eb);
    v ^ (v >> 31)
}
impl Test {
    fn new() -> Self {
        let mut pal = [B::Air; 256];
        for row in include_str!("../inputs/blocks.txt").lines() {
            let (ch, v) = row.split_once(' ').unwrap();
            pal[ch.as_bytes()[0] as usize] = s(v.strip_prefix("minecraft:").unwrap());
        }
        let levers = std::array::from_fn(|i| {
            let t = [
                "face=floor,facing=east",
                "face=wall,facing=east",
                "face=wall,facing=west",
                "face=ceiling,facing=east",
                "face=wall,facing=north",
            ][i % 5];
            if i >= 5 {
                ["stone_button", "oak_button"].map(|name| s(&format!("{name}[{t},powered=false]")))
            } else {
                [false, true].map(|v| s(&format!("lever[{t},powered={v}]")))
            }
        });
        Self {
            pal,
            levers,
            quartz: s("quartz_block"),
            stepcap: 96,
        }
    }
    fn wire(&self, w: &mut World, a: P, mut b: B) -> B {
        for d in Dir::ALL {
            let k = a.rel(d);
            let z = w.get(k);
            b = bh::update_shape(w, b, a, d, k, z);
        }
        b
    }
    fn within(&self, m: &Meta, w: &World, pt: P) -> bool {
        w.errors.is_empty()
            && w.drops.is_empty()
            && m.rim.iter().all(|&p| p == pt || w.get(p) == B::Air)
    }
    fn check(&self, m: &Meta, w: &World, first_closed: bool) -> u16 {
        let mut miss = 0;
        for (j, &a) in m.f.iter().enumerate() {
            if w.get(m.pts[a]) != if first_closed { self.quartz } else { B::Air } {
                miss |= 1 << j;
            }
        }
        miss
    }
    fn make(&self, m: &Meta, g: &Gene, stats: &mut Profile, verbose: bool) -> Option<World> {
        let mut w = World::new(
            P::new(m.low - 2, m.floor - 2, -2),
            [m.w as i32 + 4, m.h as i32 + 4, 5],
        );
        let pt = as_pos(g.lever);
        if m.contains(pt) && g.cells[m.index(pt.x, pt.y)] != 46 {
            return None;
        }
        for &i in &m.all {
            let v = self.pal[g.cells[i] as usize];
            assert!(
                v != B::Air || g.cells[i] == b'.',
                "unknown search glyph {}",
                g.cells[i] as char
            );
            if v != B::Air {
                w.put(m.pts[i], v);
                if matches!(v, B::Comparator { .. }) {
                    w.comparator_out.insert(m.pts[i], 0);
                }
            }
        }
        let lev = self.levers[g.lever[3] as usize][g.lever[4] as usize];
        w.put(pt, lev);
        // Pre-charge the uninterrupted column of diodes pointing away from a powered lever.
        // A tick pulse caused by installing a cold repeater is not a user input.
        if g.lever[3] < 5 && g.lever[4] == 1 {
            for (dx, look) in [(-1, Dir::East), (1, Dir::West)] {
                let mut p = pt;
                for _ in 0..m.w {
                    p = q(p.x + dx, p.y);
                    if !m.contains(p) {
                        break;
                    }
                    if let B::Repeater {
                        facing,
                        delay,
                        locked,
                        ..
                    } = w.get(p)
                    {
                        if facing == look {
                            w.put(
                                p,
                                B::Repeater {
                                    facing,
                                    delay,
                                    locked,
                                    powered: true,
                                },
                            );
                            continue;
                        }
                    }
                    break;
                }
            }
        }
        if !bh::can_survive(&w, &lev, pt) {
            return None;
        }
        let mut any = false;
        for &i in &m.all {
            let p = m.pts[i];
            let b = w.get(p);
            if b == B::Air {
                continue;
            }
            if !bh::can_survive(&w, &b, p) {
                return None;
            }
            if matches!(
                b,
                B::Wire { .. } | B::Pane { .. } | B::Note { .. } | B::Repeater { .. }
            ) || b"q~:&!".contains(&g.cells[i])
            {
                let z = self.wire(&mut w, p, b);
                w.put(p, z);
            }
            if matches!(b, B::Wire { .. } | B::Observer { powered: true, .. })
                || b"abAZXtsw1234567809mn".contains(&g.cells[i])
            {
                any = true;
            }
            if matches!(b, B::PistonHead { .. })
                && g.cells[i] != b'x'
                && g.cells[i] != b'y'
                && g.cells[i] != b'o'
                && g.cells[i] != b'p'
            {
                return None;
            }
        }
        for &i in &m.all {
            let p = m.pts[i];
            let b = w.get(p);
            if let B::Piston {
                facing, extended, ..
            } = b
            {
                if extended && !matches!(w.get(p.rel(facing)), B::PistonHead { .. }) {
                    return None;
                }
                let live = redsim::piston::base::neighbor_signal(&w, p, facing);
                if live != extended {
                    stats.jam += 1;
                }
            } else if let B::PistonHead { facing, .. } = b {
                if !matches!(w.get(p.rel(facing.opposite())),B::Piston{facing:d,extended:true,..}if d==facing)
                {
                    return None;
                }
            }
        }
        if any || stats.jam != 0 || g.lever[4] != 0 {
            for &i in &m.all {
                let p = m.pts[i];
                let b = w.get(p);
                if b != B::Air && !matches!(b, B::Observer { .. } | B::PistonHead { .. }) {
                    w.neighbor_changed(p, b.kind());
                }
            }
            for t in 0..120 {
                if w.idle() {
                    break;
                }
                w.tick();
                stats.setup += 1;
                if !self.within(m, &w, pt) || w.get(pt) != lev {
                    return None;
                }
            }
            if !w.idle() || self.check(m, &w, m.op) != 0 {
                return None;
            }
        }
        if self.check(m, &w, m.op) != 0 {
            return None;
        }
        Some(w)
    }
}
