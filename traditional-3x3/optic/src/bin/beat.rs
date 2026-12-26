#![allow(dead_code, unused_imports, unused_variables, unused_assignments)]
include!("../chords.rs");
fn main() {
    let a = env::args().collect::<Vec<_>>();
    let mode = &a[1];
    let v = Tool54::new();
    let set = cues(false);
    let s = &a[2];
    let x = a[3].parse::<u8>().unwrap();
    let g = gene(s, x, 0, 0);
    let xt = x as i32;
    let mut n = 0;
    let mut now = Instant::now();
    let mut best = 999;
    let mut best2 = 999;
    let b = v.make(&g, true);
    let d = v.make(&g, false);
    if mode == "one" {
        for op in [true, false] {
            let mut u = if op { b } else { d };
            let mut w = nw(&u);
            let left = prog(&format!("1/1/{}", a[4])).obs >> 1;
            let st = test_lower(&mut w, op, Lower { left, right: 0, xt }, true, &u, &v);
            println!("state {st:?}");
        }
        return;
    }
    if mode == "full" || mode == "close" {
        let c = Cue {
            l: a[4].to_owned(),
            r: a.get(5)
                .cloned()
                .unwrap_or(set.iter().filter(|s| s.xt == xt).next().unwrap().r.clone()),
            xt,
            left: [Prog::default(), Prog::default()],
            obs: [0; 2],
        };
        println!("{:?}", test_full(&c, &g, &v, mode == "full", true));
        return;
    }
    let mut eval = |left: u64| {
        n += 1;
        let mut wa = nw(&b);
        let mut wb = nw(&d);
        let p = left >> 1;
        let o = if mode != "cl" {
            test_lower(
                &mut wa,
                true,
                Lower {
                    left: p,
                    right: 0,
                    xt,
                },
                false,
                &b,
                &v,
            )
        } else {
            None
        };
        let c = if mode != "op" {
            test_lower(
                &mut wb,
                false,
                Lower {
                    left: p,
                    right: 0,
                    xt,
                },
                false,
                &d,
                &v,
            )
        } else {
            None
        };
        let eo = o.map(|j| j.err as i32 * 2 + j.loss as i32).unwrap_or(999);
        let ec = c
            .map(|j| {
                j.err as i32 * 2
                    + j.loss as i32
                    + j.outer as i32
                    + if j.pre == 0 || j.pre == 3 { 2 } else { 0 }
            })
            .unwrap_or(999);
        let key = heat(&Prog {
            rise: 0,
            fall: 0,
            obs: left,
        });
        if eo < best || ec < best2 {
            eprintln!("new {eo} {ec} {key} o{o:?} c{c:?}");
            best = eo.min(best);
            best2 = ec.min(best2);
        }
        if eo == 0 || ec == 0 || eo < 4 && ec < 4 {
            println!(
                "{eo} {ec} {key} {} {}",
                o.map(|j| label(&j)).unwrap_or_default(),
                c.map(|j| label(&j)).unwrap_or_default()
            );
            io::stdout().flush().unwrap();
        }
    };
    fn iter(i: i32, end: i32, n: usize, mask: u64, dmin: i32, dmax: i32, cb: &mut impl FnMut(u64)) {
        if mask != 0 {
            cb(mask);
        }
        if n == 0 {
            return;
        }
        for t in i..=if mask == 0 {
            end.min(25)
        } else {
            end.min(i + dmax - dmin)
        } {
            iter(t + dmin, end, n - 1, mask | (1u64 << t), dmin, dmax, cb);
        }
    }
    iter(
        3,
        a[4].parse().unwrap(),
        a[5].parse().unwrap(),
        0,
        4,
        a[6].parse().unwrap(),
        &mut eval,
    );
    eprintln!("{n} {best} {best2} {:?}", now.elapsed());
}
