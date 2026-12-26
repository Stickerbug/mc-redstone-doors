include!("tiny.rs");
// Coordinates for 6 by 9 door. left: x=-1 down to y=-3 + corner. right: x=4 down to y=-3; M-J columns.
const LC: [usize; 5] = [
    cell(-1, 0),
    cell(-1, -1),
    cell(-1, -2),
    cell(-1, -3),
    cell(0, -3),
];
const RC: [usize; 7] = [
    cell(4, -1),
    cell(4, -2),
    cell(4, -3),
    cell(3, -3),
    cell(3, -2),
    cell(2, -3),
    cell(2, -2),
];
const ACT: [(i32, i32); 8] = [
    (0, -2),
    (1, -2),
    (1, -3),
    (1, -1),
    (3, -1),
    (-1, 1),
    (4, 0),
    (4, 1),
];
fn foundation(op: bool) -> Board {
    let mut b = nboard(!op);
    b[cell(3, -2)] = B::Air;
    if op {
        b[cell(0, -1)] = fill("Q");
    }
    b
}
fn machine(op: bool) -> Board {
    let mut b = nboard(!op);
    b[cell(3, -2)] = B::Air;
    b
}
fn link(b: &mut Board, arr: &[usize], code: &str) {
    for (i, c) in arr.iter().copied().zip(code.chars()) {
        b[i] = rblock(c);
    }
}
fn make54(op: bool, top: &str, l: &str, r: &str) -> Board {
    let mut b = machine(op);
    link(&mut b, &SLOT, top);
    link(&mut b, &LC, l);
    link(&mut b, &RC, r);
    b
}
#[derive(Default, Debug, PartialEq, Eq, Hash, Clone)]
struct S54 {
    z: [Vec<i32>; 8],
    idle: i32,
    work: i32,
    err: i32,
    miss: i32,
    face: i32,
    free: i32,
    stop: bool,
}
fn drawing(w: &World) -> String {
    (-3..=5)
        .rev()
        .map(|y| (-1..=4).map(|x| pretty(w.get(q(x, y)))).collect::<String>())
        .collect::<Vec<_>>()
        .join(" ")
}
fn pass54(w: &mut World, goal: &Board, open: bool, pr: bool, cap: i32) -> S54 {
    let mut a = S54::default();
    let mut prev = String::new();
    w.use_block(q(1, 5));
    let st = fill("Q");
    for t in 1..=cap {
        w.tick();
        if pr {
            let st = drawing(w);
            if st != prev {
                println!("{t:2} {st}");
                prev = st;
            }
        }
        if !w.errors.is_empty()
            || !w.drops.is_empty()
            || (-3..=1).any(|y| w.get(q(-2, y)) != B::Air || w.get(q(5, y)) != B::Air)
            || (-1..=4).any(|x| w.get(q(x, -4)) != B::Air || w.get(q(x, 6)) != B::Air)
        {
            a.stop = true;
            return a;
        }
        for j in 0..ACT.len() {
            pulse(&w, ACT[j], &mut a.z[j], t)
        }
        if open || t < 26 {
            if w.get(q(1, 1)) == if open { B::Air } else { st } {
                a.work = t;
            }
        }
        if w.idle() {
            a.idle = t;
            break;
        }
    }
    for i in 0..63 {
        let loc = p(i);
        if loc.x < -1 {
            continue;
        }
        if w.get(loc) != goal[i] {
            if loc.y >= 0 && loc.x >= 0 && loc.x < 3 && loc.y < 3 {
                a.face += 1;
            }
            if loc.y < 0 {
                a.miss += 1;
            }
            if w.get(loc).kind() != goal[i].kind()
                || matches!(goal[i], B::Piston { .. } | B::Observer { .. })
            {
                a.err += 1;
            }
        }
    }
    a
}
fn mini(left: bool, op: bool) -> Board {
    let mut b = machine(op);
    for i in 0..63 {
        let pos = p(i);
        if pos.y >= 2 || pos.x > if left { 1 } else { 4 } {
            b[i] = B::Air
        }
    }
    b
}
#[derive(Default, Debug, Clone, Hash, PartialEq, Eq)]
struct Signature {
    z: [Vec<i32>; 5],
    good: bool,
    b0: bool,
    steady: bool,
}
fn testleft(buf: &Board, op: bool, pr: bool) -> Option<Signature> {
    let mut w = nw(buf);
    if LC.iter().any(|i| !bh::can_survive(&w, &buf[*i], p(*i))) {
        return None;
    }
    let t0 = if op { 5 } else { 3 };
    let mut s = Signature::default();
    let st = fill("Q");
    for t in 1..=40 {
        if t == t0 || t == t0 + 2 {
            act(&mut w, (-1, 1), t == t0);
        }
        w.tick();
        if pr {
            println!("{t} {}", drawing(&w));
        }
        if !w.errors.is_empty()
            || !w.drops.is_empty()
            || (-3..=1).any(|y| w.get(q(-2, y)) != B::Air)
            || w.get(q(-1, -4)) != B::Air
            || w.get(q(0, -4)) != B::Air
            || w.get(q(-1, 1)).kind() != buf[cell(-1, 1)].kind() && t < t0
        {
            return None;
        }
        for j in 0..4 {
            pulse(&w, ACT[j], &mut s.z[j], t);
        }
        pulse(&w, (-1, 1), &mut s.z[4], t);
        if w.idle() && t >= t0 + 2 {
            break;
        }
    }
    s.steady = w.idle()
        && LC.iter().all(|i| w.get(p(*i)).kind() == buf[*i].kind())
        && w.get(q(-1, 1)) == buf[cell(-1, 1)];
    s.b0 = w.get(q(0, 0)) == if op { B::Air } else { st }
        && w.get(q(0, -1)) == if op { st } else { B::Air }
        && w.get(q(0, -2)) == buf[cell(0, -2)];
    s.good = s.steady && s.b0;
    Some(s)
}
