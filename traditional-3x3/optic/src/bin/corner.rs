#![allow(dead_code)]
include!("../narrow.rs");
const AREA: [usize; 4] = [cell(3, 4), cell(4, 4), cell(4, 3), cell(4, 2)];
fn score(
    mut b: Board,
    close: bool,
    v: &[B],
    pr: bool,
) -> Option<(Vec<i32>, Vec<i32>, Vec<i32>, usize)> {
    for (i, s) in AREA.into_iter().zip(v) {
        b[i] = *s
    }
    let mut w = nw(&b);
    if AREA.iter().any(|i| !bh::can_survive(&w, &b[*i], p(*i))) {
        return None;
    }
    if !w.use_block(q(1, 5)) {
        return None;
    }
    let mut pulses = [vec![], vec![], vec![]];
    let loc = [q(4, 1), q(3, 3), q(4, 0)];
    for t in 1..=53 {
        w.tick();
        if pr {
            println!("{t} {}", draw(&w))
        }
        for i in 0..3 {
            if matches!(w.get(loc[i]), B::Piston { extended: true, .. })
                != (pulses[i].len() % 2 == 1)
            {
                pulses[i].push(t)
            }
        }
        if !w.errors.is_empty() {
            return None;
        }
        if w.idle() {
            break;
        }
        if t == 53 {
            return None;
        }
    }
    let stone = b[cell(if close { 3 } else { 0 }, 1)];
    let ft = (0..3)
        .filter(|x| (w.get(q(*x, 1)) == stone) == close)
        .count()
        + (1..=2)
            .filter(|y| (w.get(q(3, *y)) == stone) != close)
            .count();
    if AREA.iter().any(|i| w.get(p(*i)).kind() != b[*i].kind()) || w.get(q(3, 3)) != b[cell(3, 3)] {
        return None;
    }
    let [r, v, x] = pulses;
    Some((r, v, x, ft))
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    let bs = [nboard(true), nboard(false)];
    if args.len() > 1 {
        for i in 0..2 {
            println!("{:?}", score(bs[i], i == 0, &vocab(&args[1]), true));
        }
        return;
    }
    let t = Instant::now();
    let mut tried = 0;
    let mut seen = std::collections::HashSet::new();
    let mut hits = 0;
    let mut a = 0;
    let vs = vocab(".QLNHITFBPYctsw><^vudrlUDRWzJab");
    for &v0 in &vocab("<^v.NLPYtswdlruQ") {
        for &v1 in &vs {
            for &v2 in &vs {
                for &v3 in &vs {
                    let v = [v0, v1, v2, v3];
                    tried += 1;
                    if !v.iter().any(|b| matches!(b, B::Observer { .. })) {
                        continue;
                    }
                    if let Some(res) = score(bs[0], true, &v, false) {
                        if res.0.len() < 2 || res.1.len() < 2 {
                            continue;
                        }
                        a += 1;
                        if let Some(r) = score(bs[1], false, &v, false) {
                            if seen.insert((res.clone(), r.clone())) {
                                hits += 1;
                                let k = v.iter().map(|u| pretty(*u)).collect::<String>();
                                println!("{k} {res:?} {r:?}");
                            }
                        }
                    }
                }
            }
        }
    }
    eprintln!("{tried} {a} {hits} {:?}", t.elapsed());
}
