include!("flame.rs");
const SLOT: [usize; 7] = [
    cell(2, 5),
    cell(3, 5),
    cell(4, 5),
    cell(3, 4),
    cell(4, 4),
    cell(4, 3),
    cell(4, 2),
];
fn rblock(c: char) -> B {
    match c {
        '1'..='4' => s(&format!("repeater[facing=west,delay={c}]")),
        '5'..='8' => s(&format!("repeater[facing=east,delay={}]", c as u8 - 52)),
        '9' => s("comparator[facing=west]"),
        '0' => s("comparator[facing=east]"),
        'q' => s("powered_rail[shape=east_west]"),
        'A' => fill("redstone_wall_torch[facing=east,lit=false]"),
        'Z' => fill("redstone_wall_torch[facing=west,lit=false]"),
        'X' => fill("redstone_torch[lit=false]"),
        'i' => fill("iron_trapdoor[facing=east,half=top]"),
        'j' => fill("iron_trapdoor[facing=west,half=top]"),
        'g' => fill("oak_fence_gate[facing=north]"),
        'f' => fill("oak_fence_gate[facing=east]"),
        'G' => fill("glass"),
        _ => fill(&c.to_string()),
    }
}
fn setup(mut b: Board, codes: &[B; 7]) -> Board {
    for (i, v) in SLOT.into_iter().zip(codes) {
        b[i] = *v
    }
    if codes
        .iter()
        .any(|s| matches!(s, B::Pane { .. } | B::Wire { .. }))
    {
        let mut w = nw(&b);
        for i in SLOT {
            if matches!(b[i], B::Pane { .. } | B::Wire { .. }) {
                let c = p(i);
                for d in redsim::Dir::ALL {
                    let pos = c.rel(d);
                    let u = w.get(pos);
                    let n = bh::update_shape(&mut w, b[i], c, d, pos, u);
                    b[i] = n;
                }
            }
        }
    }
    b
}
fn base(closing: bool, h: &str) -> Board {
    let mut b = nboard(closing);
    for i in 0..63 {
        if p(i).y < 0 || p(i).x == -1 && p(i).y > 1 {
            b[i] = B::Air
        }
    }
    b[cell(3, -1)] = fill("I");
    if h.contains("free") {
        b[cell(4, 0)] = B::Air;
        b[cell(3, 0)] = fill("I");
    }
    b
}
#[derive(Default, Debug, Hash, Clone, PartialEq, Eq)]
struct S {
    r: Vec<i32>,
    v: Vec<i32>,
    x: Vec<i32>,
    k: Vec<i32>,
    face: i32,
    err: i32,
    out: bool,
    hit: bool,
}
fn res(b: &Board, op: bool, ks: &[i32], pr: bool) -> Option<S> {
    let mut w = nw(b);
    let st = b[cell(if op { 0 } else { 3 }, 1)];
    if SLOT.into_iter().any(|i| !bh::can_survive(&w, &b[i], p(i))) {
        return None;
    }
    if !w.use_block(q(1, 5)) {
        return None;
    }
    let mut mark = S::default();
    let mut seen = String::new();
    for t in 1..=62 {
        for n in ks {
            if t == *n {
                act(&mut w, (-1, 1), true);
            } else if t == *n + 2 {
                act(&mut w, (-1, 1), false);
            }
        }
        w.tick();
        if !w.errors.is_empty() || !w.drops.is_empty() {
            return None;
        }
        if pr {
            let mut s = drawall(&w);
            s.insert_str(
                0,
                &format!(
                    "{} ",
                    (1..5).map(|x| pretty(w.get(q(x, 5)))).collect::<String>()
                ),
            );
            if s != seen {
                println!("{t} {s}");
                seen = s;
            }
        }
        if w.get(q(2, 6)) != B::Air
            || w.get(q(3, 6)) != B::Air
            || w.get(q(4, 6)) != B::Air
            || (2..6).any(|y| w.get(q(5, y)) != B::Air)
        {
            mark.out = true;
            return None;
        }
        pulse(&w, (4, 1), &mut mark.r, t);
        pulse(&w, (3, 3), &mut mark.v, t);
        pulse(&w, (4, 0), &mut mark.x, t);
        pulse(&w, (-1, 1), &mut mark.k, t);
        if t == 21 && mark.r.len() < 1 {
            return None;
        }
        if w.idle() && t >= ks.last().copied().unwrap_or(0) + 2 {
            break;
        }
        if t == 62 {
            return None;
        }
    }
    if SLOT.into_iter().any(|i| w.get(p(i)).kind() != b[i].kind()) {
        return None;
    }
    for (x, y) in [
        (1, 1),
        (2, 1),
        (3, 1),
        (3, 2),
        (3, 3),
        (4, 1),
        (4, 0),
        (-1, 1),
        (2, 4),
        (2, 3),
        (2, 2),
    ] {
        let term: bool = match (x, y) {
            (1, 1) => w.get(q(1, 1)) == st,
            (2, 1) | (2, 2) => w.get(q(x, y)) == if op { B::Air } else { st },
            (3, 1) | (3, 2) | (2, 3) => {
                if op {
                    w.get(q(x, y)) == st
                } else {
                    if y == 3 {
                        matches!(w.get(q(x, y)), B::PistonHead { .. })
                    } else {
                        w.get(q(x, y)) == B::Air
                    }
                }
            }
            (2, 4) => matches!(w.get(q(x,y)),B::Piston{extended,..}if extended!=op),
            _ => w.get(q(x, y)) == b[cell(x, y)],
        };
        if !term {
            mark.face += 1;
        }
    }
    mark.hit = mark.face == 0;
    if w.get(q(0, 1)) != B::Air {
        mark.face += 1;
    }
    mark.err = mark.face;
    for (x, y) in [(3, 0), (2, 0)] {
        if w.get(q(x, y)) != if (x == 3) == op { st } else { B::Air } {
            mark.err += 1;
        }
    }
    Some(mark)
}
