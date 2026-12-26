include!("chords.rs");
fn lit(b: B) -> bool {
    matches!(
        b,
        B::Observer { powered: true, .. } | B::Piston { extended: true, .. }
    )
}
type Grid = [B; 54];
const fn index9(x: i32, y: i32) -> usize {
    ((y + 1) * 9 + x + 3) as usize
}
const fn pos9(n: usize) -> (i32, i32) {
    (n as i32 % 9 - 3, n as i32 / 9 - 1)
}
fn text9(t: &[u8]) -> &str {
    std::str::from_utf8(t).unwrap()
}
const VAR9: [(i32, i32); 13] = [
    (-3, 4),
    (-2, 4),
    (-1, 4),
    (0, 4),
    (-3, 3),
    (-2, 3),
    (-3, -1),
    (-2, -1),
    (-1, -1),
    (0, -1),
    (-3, 0),
    (-3, 2),
    (1, -1),
];
struct Side9 {
    rev: bool,
    grid: [Grid; 2],
    pal: [B; 256],
    w: P,
    stone: B,
}
impl Side9 {
    fn p(&self, x: i32, y: i32) -> P {
        P::new(x, if self.rev { 2 - y } else { y }, 0)
    }
    fn point(&self, i: usize) -> P {
        let (x, y) = pos9(i);
        self.p(x, y)
    }
    fn new(rev: bool) -> Self {
        let mut pal = pal0();
        for i in "aAbZtXq0G9".bytes() {
            pal[i as usize] = rblock(i as char);
        }
        pal[b's' as usize] = s("redstone_wire[east=side,west=side,south=side,north=side]");
        pal[b'k' as usize] = s("chest");
        pal[b'M' as usize] = rblock('s');
        if rev {
            for (a, b) in [(b'^', b'v'), (b'u', b'd'), (b'U', b'D')] {
                pal.swap(a as usize, b as usize);
            }
        }
        let mut layers = [[B::Air; 54]; 2];
        for op in [false, true] {
            let b = &mut layers[op as usize];
            let mut c = |x, y, k: u8| {
                b[index9(x, y)] = pal[k as usize];
            };
            c(-3, 1, b'Q');
            c(-3, if rev { 0 } else { 2 }, b's');
            c(-1, 3, b'r');
            c(1, 4, b'd');
            c(1, -1, b'U');
            c(2, 3, b'I');
            c(2, 4, b'I');
            if !op {
                c(0, 3, b'Q');
                c(1, 3, b'Q');
            } else {
                c(1, 1, b'Q');
                c(1, 2, b'Q');
            }
            for j in 0..3 {
                if op {
                    b[index9(-2, j)] = s("sticky_piston[facing=east,extended=true]");
                    b[index9(-1, j)] = s("piston_head[type=sticky,facing=east]");
                    b[index9(0, j)] = fill("Q");
                } else {
                    b[index9(-2, j)] = fill("r");
                    b[index9(-1, j)] = fill("Q");
                }
            }
        }
        Self {
            rev,
            grid: layers,
            pal,
            w: P::new(-3, 1, -1),
            stone: fill("Q"),
        }
    }
    fn board(&self, g: &[u8], op: bool) -> Grid {
        let mut b = self.grid[op as usize];
        for (k, &(x, y)) in VAR9.iter().enumerate() {
            if k < g.len() {
                b[index9(x, y)] = self.pal[g[k] as usize];
            }
        }
        b
    }
    fn init(&self, b: &Grid, op: bool) -> Option<World> {
        let mut w = World::new(P::new(-4, -3, -2), [11, 9, 5]);
        w.put(
            self.w,
            if op {
                s("lever[face=wall,facing=north,powered=true]")
            } else {
                s("lever[face=wall,facing=north,powered=false]")
            },
        );
        for (i, &v) in b.iter().enumerate() {
            if v != B::Air {
                w.put(self.point(i), v)
            }
        }
        for i in 0..54 {
            let mut v = b[i];
            if v == B::Air {
                continue;
            }
            let a = self.point(i);
            if !bh::can_survive(&w, &v, a) {
                return None;
            }
            if matches!(v, B::Wire { .. } | B::Pane { .. } | B::Note { .. }) {
                for d in redsim::Dir::ALL {
                    let k = a.rel(d);
                    let o = w.get(k);
                    v = bh::update_shape(&mut w, v, a, d, k, o);
                }
                w.put(a, v);
            }
        }
        Some(w)
    }
    fn safe(&self, w: &World) -> bool {
        w.errors.is_empty()
            && w.drops.is_empty()
            && (-3..=5).all(|x| w.get(self.p(x, -2)) == B::Air && w.get(self.p(x, 5)) == B::Air)
            && (-1..=4).all(|y| w.get(self.p(-4, y)) == B::Air && w.get(self.p(6, y)) == B::Air)
    }
    fn render(&self, w: &World) -> String {
        (-1..=4)
            .rev()
            .map(|y| {
                (-3..=5)
                    .map(|x| pretty(w.get(self.p(x, y))))
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}
