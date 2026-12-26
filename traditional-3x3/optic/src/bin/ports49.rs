#![allow(dead_code, unused_imports)]
include!("../flame.rs");
fn main() {
    let arg = env::args().collect::<Vec<_>>();
    let cmd = arg[1].as_str();
    let mut op = raw49(false);
    let mut cl = raw49(true);
    let mut b = HashSet::new();
    let mut c = HashSet::new();
    let mut left = vec![];
    let mut right = vec![];
    let now = Instant::now();
    let mut n = 0;
    for a in [&mut op, &mut cl] {
        if cmd.contains("flip") {
            a[cell(-2, -2)] = fill("r");
        }
        if cmd.contains("anti") {
            a[cell(4, -2)] = fill("l");
        }
        if cmd.contains("note") {
            a[cell(-2, 3)] = fill("N");
        }
        if cmd.contains("drop") {
            a[cell(4, -1)] = fill("F");
        }
        if !cmd.contains("wall") {
            a[cell(-2, 0)] = fill("F");
        }
        if cmd.contains("rev") {
            for (i, c) in "R<uu>.W".chars().enumerate() {
                a[cell(i as i32 - 2, -2)] = fill(&c.to_string());
            }
        }
    }
    let wall = cmd.contains("wall");
    let mut scan = |events: &[(i32, i32)]| {
        n += 1;
        let ev = events
            .iter()
            .flat_map(|&(t, m)| [(t, 4, 1), (-m, 4, 1)])
            .collect::<Vec<_>>();
        let x = fire(&op, &cl, &[], 2, wall, false, Some(&ev));
        if x.stop == 0 || x.errors > 0 {
            return;
        }
        let y = fire(&cl, &op, &[], 2, wall, false, Some(&ev));
        let k = x.r.clone();
        if y.stop == 0 || y.errors > 0 {
            if b.insert(k.clone()) {
                left.push(k);
            }
            return;
        }
        if c.insert((x.r.clone(), y.r.clone())) {
            eprintln!("good {:?} -> {:?} {:?}", events, x.r, y.r);
        }
        println!("{events:?}");
        io::stdout().flush().unwrap();
        right.push(ev);
    };

    let end = if cmd.contains("long") { 59 } else { 36 };
    for a in 1..=21 {
        for b in 1..=6 {
            for c in a + b + 1..=end {
                for d in 1..=4 {
                    scan(&[(a, a + b), (c, c + d)]);
                    if a % 2 == 1 && c % 2 == 1 && b % 2 == 0 && d % 2 == 0 && c <= 27 {
                        for k in (c + d + 2..=end).step_by(2) {
                            scan(&[(a, a + b), (c, c + d), (k, k + 2)]);
                        }
                    }
                }
            }
        }
    }
    eprintln!(
        "{} seeds {} signals {} good {:?}",
        n,
        left.len(),
        right.len(),
        now.elapsed()
    );
}
