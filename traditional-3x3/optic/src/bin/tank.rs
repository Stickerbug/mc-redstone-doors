#![allow(dead_code, unused_imports)]
include!("../basin.rs");
fn main() {
    let args = env::args().collect::<Vec<_>>();
    let v = Tool54::new();
    let mode = &args[1];
    let x = args[2].parse::<u8>().unwrap();
    if mode == "one" {
        let g = gene(
            &args[3],
            x,
            args.get(4).map(|s| s.parse().unwrap()).unwrap_or(3),
            args.get(5).map(|s| s.parse().unwrap()).unwrap_or(8),
        );
        for op in [true, false] {
            println!("{:?}", v.test(&g, op, true));
        }
        return;
    }
    let mut sigs = HashSet::new();
    let now = Instant::now();
    let mut best = 999;
    let mut nn = 0;
    let mut act = 0;
    let mut c = 0;
    let opts = args[3]
        .split('/')
        .flat_map(|a| a.split(':'))
        .map(|s| s.as_bytes().to_vec())
        .collect::<Vec<_>>();
    assert_eq!(opts.len(), 16);
    let tempo = args
        .get(4)
        .map(|u| {
            u.split(',')
                .map(|s| s.parse::<i32>().unwrap())
                .collect::<Vec<_>>()
        })
        .unwrap_or_else(|| vec![3]);
    let mut g = gene("", x, 3, 8);
    let mut doit = |g: &Genes| {
        nn += 1;
        if nn % 500000 == 0 {
            eprintln!(
                "{} active {} c {c} best {} {:?} {}",
                nn,
                act,
                best,
                now.elapsed(),
                sigs.len()
            );
        }
        let Some(r) = v.test(g, true, false) else {
            return;
        };
        if r.hot & 128 == 0 || r.mid == 0 || r.idi == 0 {
            return;
        }
        act += 1;
        if r.miss > 6 {
            return;
        }
        let Some(o) = v.test(g, false, false) else {
            return;
        };
        c += 1;
        let suit = (o.out > 0) as i32;
        let err = r.face as i32 * 4
            + r.miss as i32
            + o.face as i32 * 3
            + o.miss as i32
            + 3 * suit
            + if o.ph == 0 { 3 } else { 0 };
        if err < best {
            eprintln!(
                "best {err} {} op {} cl {} {:?}",
                desc(g),
                descm(&r),
                descm(&o),
                now.elapsed()
            );
            best = err;
        }
        if (r.face == 0 || o.face == 0 || r.end > 0 || err <= 9)
            && (err == 0 || sigs.insert((r.clone(), o.clone())))
        {
            println!("{err} {} o{} c{} {suit}", desc(&g), descm(&r), descm(&o));
            io::stdout().flush().unwrap();
        }
    };
    fn scan(idx: usize, g: &mut Genes, opt: &Vec<Vec<u8>>, hit: &mut impl FnMut(&Genes)) {
        if idx == 16 {
            hit(g);
            return;
        }
        for val in &opt[idx] {
            g[idx] = *val;
            scan(idx + 1, g, opt, hit);
        }
    }
    for t in tempo {
        g[17] = t.abs() as u8;
        g[18] = if t < 0 { 6 } else { 8 };
        scan(0, &mut g, &opts, &mut doit);
    }
    eprintln!(
        "done {} active {} c {c} best {} {:?} {}",
        nn,
        act,
        best,
        now.elapsed(),
        sigs.len()
    );
}
