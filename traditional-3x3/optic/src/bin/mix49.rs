#![allow(dead_code, unused_imports, unused_variables)]
include!("../shuttle.rs");
fn main() {
    let args = env::args().collect::<Vec<_>>();
    let start = Instant::now();
    let mut seen = HashSet::new();
    let mut signals = HashSet::new();
    let mut min = 999;
    let mut best: HashMap<String, u32> = HashMap::new();
    let mut n = 0;
    let mut optr = 0;
    let mut done = 0;
    let mut test = 0;
    let narrow = args[1] == "first";
    let mut cases = Vec::new();
    if args[1] == "load" {
        for l in fs::read_to_string(&args[2]).unwrap().lines() {
            let mut s = l.split_whitespace();
            let err = s.next().unwrap().parse::<u32>().unwrap();
            let tag = s.next().unwrap();
            let lr = s.next().unwrap();
            if err <= 2 {
                cases.push((tag.to_string(), lr.to_string()));
            }
        }
    } else {
        for y in "rR".chars() {
            for z in "lW".chars() {
                for a in if narrow { "FIkH" } else { "FIkHQ.<>^vLur" }.chars() {
                    for h in if narrow { "QF^" } else { "QF^s.<>v" }.chars() {
                        for m in if narrow { "<v^Q>" } else { "<v^Q>Lrl." }.chars() {
                            for p in if narrow { ">v^" } else { ">v^Q<Lrl." }.chars() {
                                for row in [
                                    format!(".{m}uu{p}"),
                                    format!("{m}uu{p}."),
                                    format!(".u{m}u{p}"),
                                    format!("{m}u{p}u."),
                                ] {
                                    cases.push((format!("{y}{row}{z}{a}{h}"), String::new()));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let mut cl = raw49(true);
    let mut op = raw49(false);
    let upper: Vec<&str> = args[if args[1] == "load" { 3 } else { 2 }]
        .split('/')
        .collect();
    let side = if args[1] == "load" {
        &args[4]
    } else {
        &args[3]
    };
    for (tag, _) in cases {
        if !seen.insert(tag.clone()) {
            continue;
        }
        for upper in &upper {
            set_right(&mut cl, upper);
            set_right(&mut op, upper);
            for opt in side.split('/') {
                let b = opt.as_bytes();
                let wall = b[1] == b'#';
                let full = format!("{tag}{}{}", b[1] as char, b[2] as char);
                for w in [&mut cl, &mut op] {
                    move_board(w, &full);
                    w[cell(-2, 3)] = fill(&opt[..1]);
                    w[cell(-2, 2)] = fill(if b.len() >= 4 { &opt[3..4] } else { "^" });
                    w[cell(-1, 4)] = fill(if b.len() >= 5 { &opt[4..5] } else { "Q" });
                }
                n += 1;
                if n % 100000 == 0 {
                    eprintln!("{n} {optr} {test} {done} {min} {:?}", start.elapsed());
                }
                if LL.iter().any(|j| {
                    matches!(
                        op[*j],
                        B::Wire { .. } | B::Torch { .. } | B::WallTorch { .. }
                    )
                }) {
                    let w = nw(&op);
                    if LL.iter().any(|j| !bh::can_survive(&w, &op[*j], p(*j))) {
                        continue;
                    }
                }
                let sig = fire(&cl, &op, &[], 2, wall, false, None);
                if sig.stop == 0 || sig.errors > 2 {
                    continue;
                }
                if sig.errors == 0 {
                    optr += 1;
                }
                let snd = fire(&op, &cl, &[], 2, wall, false, None);
                if snd.stop == 0 {
                    continue;
                }
                test += 1;
                let score = sig.errors + snd.errors;
                if score == 0 {
                    done += 1
                }
                if score < min {
                    min = score;
                    eprintln!("min {score} {upper} {tag} {opt} {:?}", start.elapsed());
                }
                if score == 0 || score <= 4 && signals.insert((sig.clone(), snd.clone())) {
                    println!("{score} {upper} {tag} {opt} o{sig:?} c{snd:?}");
                    io::stdout().flush().unwrap();
                }
            }
        }
    }
    eprintln!("end {n} {optr} {test} {done} {min} {:?}", start.elapsed());
}
