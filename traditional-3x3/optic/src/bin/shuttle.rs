#![allow(dead_code, unused_imports, unused_variables)]
include!("../shuttle.rs");
fn main() {
    let a = env::args().collect::<Vec<_>>();
    let mode = &a[1];
    let mut b = floor(false);
    let mut d = floor(true);
    let mut hi = 0;
    let mut seen = HashSet::new();
    let now = Instant::now();
    let mut n = 0;
    let mut best = 999;
    if mode == "one" {
        let tag = &a[2];
        move_board(&mut b, tag);
        move_board(&mut d, tag);
        let decode = |z: &str| -> Vec<i32> {
            if z.len() == 1 {
                pulses(z.chars().next().unwrap(), false)
            } else {
                z.split(',').map(|i| i.parse().unwrap()).collect()
            }
        };
        let l = decode(&a[3]);
        let r = decode(&a[4]);
        let t = run_pulses(&b, &d, false, true, &l, &r, a.len() > 5);
        println!("{t:?}");
        return;
    }
    if mode == "cmp" {
        for op in [false, true] {
            let mut u = raw49(op);
            let mut v = raw49(!op);
            for k in [&mut u, &mut v] {
                set_right(k, &a[3]);
                move_board(k, &a[2]);
            }
            let tr = fire(&u, &v, &[], 2, a[2].contains('#'), true, None);
            println!("pulse {tr:?}");
        }
        return;
    }
    let strong = mode == "full";
    let mut data = HashSet::new();
    let mut trial = |tag: String| {
        if !data.insert(tag.clone()) {
            return;
        }
        for g in [&mut b, &mut d] {
            move_board(g, &tag);
        }
        let w = nw(&b);
        if LL.iter().any(|i| !bh::can_survive(&w, &b[*i], p(*i))) {
            return;
        }
        for left in ['#', 'F'] {
            for right in ['a', 'b'] {
                n += 1;
                let l = pulses(left, false);
                let r = pulses(right, false);
                let t = run_pulses(&b, &d, false, false, &l, &r, false);
                if t.bad || t.err > if strong { 4 } else { 2 } {
                    continue;
                }
                let l = pulses(left, true);
                let r = pulses(right, true);
                let s = run_pulses(&d, &b, true, false, &l, &r, false);
                if s.bad {
                    continue;
                }
                let err = t.err + s.err;
                if err < best {
                    best = err;
                    eprintln!("{err} {tag} {left}{right} C {t:?} O {s:?}");
                }
                if err == 0 || err <= 4 && seen.insert((t.clone(), s.clone())) {
                    if err == 0 {
                        hi += 1
                    }
                    println!("{err} {tag} {left}{right} C {t:?} O {s:?}");
                    io::stdout().flush().unwrap();
                }
            }
        }
    };
    for y in ['r', 'R'] {
        for z in ['l', 'W'] {
            for upper in if strong { "FkIQL.v^<>Hd" } else { "Fk" }.chars() {
                for base in if strong { "QFLNs^v<.>z" } else { "Q" }.chars() {
                    let opt = if strong { "<>^v.LQBurl" } else { "<>^v.QB" };
                    for m in opt.chars() {
                        for j in opt.chars() {
                            for k in opt.chars() {
                                for mut dist in [
                                    format!("{m}uu{j}{k}"),
                                    format!("{m}{j}uu{k}"),
                                    format!("{m}u{j}u{k}"),
                                    format!("u{m}u{j}{k}"),
                                    format!("{m}{j}u{k}u"),
                                ] {
                                    if !dist.contains('.')
                                        || (!(dist.contains('<') || dist.contains('>'))
                                            && !dist.contains('v'))
                                    {
                                        continue;
                                    }
                                    trial(format!("{y}{dist}{z}{upper}{base}"));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    eprintln!("{n} {hi} best {best} {:?}", now.elapsed());
}
