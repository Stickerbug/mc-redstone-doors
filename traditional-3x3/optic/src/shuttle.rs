include!("flame.rs");
const LL: [usize; 12] = [
    cell(-2, -2),
    cell(-1, -2),
    cell(0, -2),
    cell(1, -2),
    cell(2, -2),
    cell(3, -2),
    cell(4, -2),
    cell(-1, -1),
    cell(4, -1),
    cell(-2, 0),
    cell(-2, -1),
    cell(4, 0),
];
fn move_board(b: &mut Board, s: &str) {
    for (&i, c) in LL.iter().zip(s.chars()) {
        b[i] = match c {
            '#' => fill("iron_bars[east=true]"),
            'G' => fill("glass"),
            'k' => fill("chest"),
            _ => fill(&c.to_string()),
        };
    }
}
fn set_right(b: &mut Board, s: &str) {
    for ((x, y), c) in [(3, 4), (4, 4), (3, 3), (4, 3), (3, 2), (4, 2)]
        .into_iter()
        .zip(s.chars())
    {
        b[cell(x, y)] = fill(&c.to_string());
    }
}
fn floor(op: bool) -> Board {
    let mut b = raw49(op);
    for i in 0..63 {
        let a = p(i);
        if a.y > 0 || a.y == 0 && (a.x < 0 || a.x > 2 && a.x < 4) {
            b[i] = B::Air;
        }
    }
    b[cell(-2, 0)] = fill("Q");
    b[cell(3, 2)] = fill("I");
    if !op {
        b[cell(3, 0)] = fill("Q");
        b[cell(3, 1)] = fill("Q");
    }
    b
}
#[derive(Debug, Default, Clone, Hash, PartialEq, Eq)]
struct PulseStat {
    y: Vec<i32>,
    z: Vec<i32>,
    hot: [Vec<i32>; 3],
    err: i32,
    mask: i32,
    face: i32,
    rest: i32,
    bad: bool,
}
fn run_pulses(
    b: &Board,
    d: &Board,
    op: bool,
    pr: bool,
    l: &[i32],
    r: &[i32],
    rev: bool,
) -> PulseStat {
    let mut w = nw(b);
    let mut st = PulseStat::default();
    let mut old = String::new();
    let max = l.last().unwrap_or(&0).max(r.last().unwrap_or(&0));
    for t in 1..=80 {
        if rev && r.contains(&(t + 1)) {
            facing_pulse(&mut w, 2, q(4, 0));
        }
        if l.contains(&(t + 1)) {
            facing_pulse(&mut w, 2, q(-2, -1));
        }
        if !rev && r.contains(&(t + 1)) {
            facing_pulse(&mut w, 2, q(4, 0));
        }
        w.tick();
        if pr {
            let cur = drawall(&w);
            if cur != old {
                println!("{t:2} {cur}");
                old = cur;
            }
        }
        if !w.errors.is_empty()
            || !w.drops.is_empty()
            || (-2..=4).any(|x| w.get(q(x, -3)) != B::Air)
            || w.get(q(-3, -2)) != B::Air
            || w.get(q(5, -2)) != B::Air
        {
            st.bad = true;
            return st;
        }
        pulse(&w, (-2, -2), &mut st.y, t);
        pulse(&w, (4, -2), &mut st.z, t);
        for x in 0..=2 {
            pulse(&w, (x, -2), &mut st.hot[x as usize], t);
        }
        if t >= *max && w.idle() {
            st.rest = t;
            break;
        }
    }
    if st.rest == 0 {
        st.bad = true;
        return st;
    }
    for i in 7..=27 {
        let a = p(i);
        if a.y == 0 && (a.x == 3 || a.x == -1) {
            continue;
        }
        let v = w.get(a);
        if v.kind() != d[i].kind()
            || v != d[i] && matches!(v, B::Piston { .. } | B::Observer { .. })
        {
            st.err += 1;
            if a.y == 0 && a.x >= 0 && a.x < 3 {
                st.mask |= 1 << a.x;
                st.face += 1;
            }
        }
    }
    st
}
fn pulses(tag: char, op: bool) -> Vec<i32> {
    match (tag, op) {
        ('#', false) => vec![7, 13, 21, 29, 37, 41, 45],
        ('#', true) => vec![9, 21, 25, 37, 43, 47],
        ('F', false) => vec![7, 41],
        ('F', true) => vec![9, 43],
        ('^', false) => vec![9, 13, 21, 29, 37, 43, 47],
        ('^', true) => vec![43, 47],
        ('a', _) => vec![7, 11, 17, 21],
        ('b', _) => vec![7, 11, 15],
        ('c', _) => vec![7, 11, 17, 21, 25],
        ('d', _) => vec![7, 11, 15, 19, 23],
        ('e', _) => vec![7, 11, 15, 19, 23, 27],
        _ => vec![],
    }
}
