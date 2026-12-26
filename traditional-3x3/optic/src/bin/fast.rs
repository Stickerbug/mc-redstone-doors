#![allow(dead_code)]
include!("../common.rs");
fn main() {
    let args: Vec<_> = env::args().collect();
    let vs = palette();
    let mut best = (90, 90, 90);
    let t = Instant::now();
    let mut n = 0;
    let mut nr = 0;
    let mut b = load(&args[1]);
    let mut out = io::BufWriter::new(io::stdout());
    let i = cell(4, 3);
    let j = cell(4, 2);
    b[i] = b[cell(-2, 3)];
    b[j] = b[cell(-2, 2)];
    let ic: [usize; 15] = [0, 1, 2, 4, 5, 6, 7, 8, 9, 11, 12, 13, 14, 15, 20];
    for &g in &ic {
        let orig = b[g];
        for &v in &vs {
            if v == orig {
                continue;
            }
            b[g] = v;
            for &h in &ic {
                if h < g {
                    continue;
                }
                let old = b[h];
                for &u in &vs {
                    if g == h && u != v {
                        continue;
                    }
                    b[h] = u;
                    n += 1;
                    if let Some((a, c, d, e)) = judge(&b, false) {
                        if judge(&b, true).is_some() {
                            nr += 1;
                            let nb = b.iter().filter(|x| **x != B::Air).count() - 3;
                            if (a + d, a, nb) < best {
                                best = (a + d, a, nb);
                                eprintln!("best {a} {c} {d} {e} {nb} ({g}={v} {h}={u}) @ {n}");
                            }
                            writeln!(out, "{a} {c} {d} {e} {nb} {}", row(&b)).unwrap();
                        }
                    }
                }
                b[h] = old;
            }
        }
        b[g] = orig;
    }
    eprintln!("{n} tried {nr} accepted in {:?}", t.elapsed());
}
