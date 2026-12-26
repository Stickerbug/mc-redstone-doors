include!("basin.rs");
const LID: [usize; 6] = [
    cell(0, 5),
    cell(-1, 5),
    cell(-1, 4),
    cell(-1, 3),
    cell(-1, 2),
    cell(-1, 1),
];
fn lidcode(s: u8, open: bool) -> B {
    if s == b'p' {
        if open {
            fill("iron_bars")
        } else {
            fill("iron_bars[east=true]")
        }
    } else {
        rblock(s as char)
    }
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
struct Prog {
    rise: u64,
    fall: u64,
    obs: u64,
}
fn heat(t: &Prog) -> String {
    let k = |n: u64| {
        (1..64)
            .filter(|u| (n >> u) & 1 == 1)
            .map(|u| u.to_string())
            .collect::<Vec<_>>()
            .join(",")
    };
    format!("{}/{}/{}", k(t.rise), k(t.fall), k(t.obs))
}
fn derive(b: &Board, op: bool, pr: bool) -> Option<Prog> {
    let mut w = nw(b);
    for j in LID {
        if !bh::can_survive(&w, &b[j], p(j)) {
            return None;
        }
    }
    let mut res = Prog::default();
    let mut prev = false;
    let mut old = false;
    let mut last = String::new();
    if !w.use_block(q(1, 5)) {
        return None;
    }
    for t in 1..55 {
        w.tick();
        if pr {
            let s = drawing(&w);
            if s != last {
                println!("{t} {s}");
                last = s;
            }
        }
        if !w.errors.is_empty()
            || !w.drops.is_empty()
            || (0..=5).any(|y| w.get(q(-2, y)) != B::Air)
            || (-1..=1).any(|x| w.get(q(x, 6)) != B::Air)
        {
            return None;
        }
        let now = matches!(w.get(q(-1, 1)), B::Piston { extended: true, .. });
        if now != prev {
            if now {
                res.rise |= 1 << t;
            } else {
                res.fall |= 1 << t;
            }
            prev = now;
        }
        let hi = matches!(w.get(q(-1, 0)), B::Observer { powered: true, .. });
        if hi && !old {
            res.obs |= 1 << t;
        }
        old = hi;
        if w.idle() {
            break;
        }
    }
    if res.rise == 0 || prev || !w.idle() || LID.iter().any(|j| w.get(p(*j)).kind() != b[*j].kind())
    {
        return None;
    }
    for x in 0..=2 {
        if !matches!(w.get(q(x,4)),B::Piston{extended,..}if extended!=op) {
            return None;
        }
    }
    Some(res)
}
fn geom(b: &mut Board) {
    let mut w = nw(b);
    for i in LID {
        if matches!(b[i], B::Pane { .. } | B::Wire { .. }) {
            let c = p(i);
            for d in redsim::Dir::ALL {
                let pos = c.rel(d);
                let u = w.get(pos);
                b[i] = bh::update_shape(&mut w, b[i], c, d, pos, u);
            }
            w.put(c, b[i]);
        }
    }
}
fn roof(code: &str, left: &str, open: bool) -> Board {
    let mut b = make54(open, code, "^", "");
    b[cell(3, -1)] = fill("I");
    for (j, v) in LID.into_iter().zip(left.bytes()) {
        b[j] = lidcode(v, open);
    }
    geom(&mut b);
    b
}
