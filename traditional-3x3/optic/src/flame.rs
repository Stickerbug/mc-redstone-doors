include!("narrow.rs");
use redsim::{Kind, ticks::Priority};
use std::collections::{HashMap, HashSet};
fn raw49(op: bool) -> Board {
    let mut b = nboard(!op);
    for i in 0..63 {
        let pt = p(i);
        if pt.x < 0 || pt.y < 0 || pt.x > 2 {
            b[i] = B::Air;
        }
    }
    let mut set = |x, y, c: &str| {
        b[cell(x, y)] = fill(c);
    };
    set(
        -2,
        4,
        "redstone_wire[east=side,west=side,north=side,south=side]",
    );
    set(-1, 4, "Q");
    set(-2, 3, "L");
    set(-1, 3, "redstone_wall_torch[facing=east,lit=false]");
    set(-2, 2, "^");
    set(-1, 2, "d");
    set(-2, 1, "r");
    set(-1, 0, "r");
    set(-2, 0, "iron_bars[east=true]");
    set(-2, -1, "^");
    set(-1, -1, "F");
    if !op {
        set(-1, 1, "Q");
        set(3, 1, "Q");
        set(3, 0, "Q");
        for i in 0..3 {
            set(i, -1, "Q");
        }
    }
    set(3, 2, "I");
    set(4, 1, "l");
    set(4, 0, "^");
    set(4, -1, "Q");
    set(3, -1, "u");
    for (i, c) in "R.<uu>W".chars().enumerate() {
        set(i as i32 - 2, -2, &c.to_string())
    }
    b
}
fn drawall(w: &World) -> String {
    (-2..=4)
        .rev()
        .map(|y| (-2..=4).map(|x| pretty(w.get(q(x, y)))).collect::<String>())
        .collect::<Vec<_>>()
        .join(" ")
}
fn facing_pulse(w: &mut World, t: i32, a: P) {
    if matches!(w.get(a), B::Observer { powered: false, .. })
        && !w.has_scheduled_tick(a, Kind::Observer)
    {
        w.schedule_tick(a, Kind::Observer, t, Priority::Normal);
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default)]
struct Trace {
    p: Vec<i32>,
    t: Vec<i32>,
    a: Vec<i32>,
    k: Vec<i32>,
    r: Vec<i32>,
    v: Vec<i32>,
    errors: u32,
    score: u32,
    stop: i32,
}
fn pulse(w: &World, xy: (i32, i32), ls: &mut Vec<i32>, t: i32) {
    let block = w.get(q(xy.0, xy.1));
    if matches!(
        block,
        B::Piston { extended: true, .. } | B::Observer { powered: true, .. }
    ) != (ls.len() % 2 != 0)
    {
        ls.push(t);
    }
}
fn act(w: &mut World, xy: (i32, i32), on: bool) {
    let mut pt = q(xy.0, xy.1);
    pt.z = 1;
    w.set_block_and_update(pt, if on { B::RedstoneBlock } else { B::Air });
}
fn fire(
    b: &Board,
    end: &Board,
    r: &[i32],
    sy: i32,
    wall: bool,
    pr: bool,
    other: Option<&[(i32, i32, i32)]>,
) -> Trace {
    let mut tr = Trace::default();
    let mut w = nw(&b);
    let mut last = String::new();
    w.use_block(q(1, 5));
    let mut lh = w.get(q(-2, 1));
    let mut kv = w.get(q(-1, 0));
    for t in 1..=97 {
        for i in r {
            if *i == t {
                act(&mut w, (4, 1), true)
            } else if t == *i + sy {
                act(&mut w, (4, 1), false)
            }
        }
        if let Some(seq) = other {
            for (a, i, y) in seq {
                if a.abs() == t {
                    act(&mut w, (*i, *y), *a > 0)
                }
            }
        }
        w.tick();
        if !w.errors.is_empty() {
            tr.errors = 999;
            return tr;
        }
        if pr {
            let s = drawall(&w);
            if s != last {
                println!("{t:2} {s}");
                last = s;
            }
        }
        let l = w.get(q(-2, 1));
        let k = w.get(q(-1, 0));
        if wall && k != B::Air && k == kv && l != lh {
            if matches!(l, B::Piston { extended: true, .. })
                || matches!(
                    l,
                    B::Piston {
                        extended: false,
                        ..
                    }
                )
            {
                facing_pulse(&mut w, 2, q(-2, -1));
            }
        }
        lh = l;
        kv = k;
        pulse(&w, (-2, 1), &mut tr.a, t);
        pulse(&w, (-1, 2), &mut tr.t, t);
        pulse(&w, (-1, 1), &mut tr.k, t);
        pulse(&w, (-2, -1), &mut tr.p, t);
        pulse(&w, (4, 1), &mut tr.r, t);
        pulse(&w, (4, 0), &mut tr.v, t);
        if t >= r.last().copied().unwrap_or(0) + sy
            && t >= other
                .map(|a| a.iter().map(|p| p.0.abs()).max().unwrap_or(0))
                .unwrap_or(0)
            && w.idle()
        {
            tr.stop = t;
            break;
        }
    }
    for i in 0..63 {
        let pos = p(i);
        let u = w.get(pos);
        if u != end[i] {
            if u.kind() != end[i].kind() || matches!(u, B::Piston { .. } | B::Observer { .. }) {
                tr.errors += 1;
            }
            if pos.y >= 0 && pos.y <= 1 {
                tr.score += 1;
            }
        }
    }
    tr
}
