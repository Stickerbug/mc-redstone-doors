#![allow(dead_code)]
include!("../narrow.rs");
struct Experiment {
    t: Instant,
    tried: u64,
    hit: u64,
    finish: usize,
    opts: Vec<(usize, Vec<B>)>,
    best: (i32, i32, usize),
    directions: bool,
}
impl Experiment {
    fn test(&mut self, b: &Board) {
        self.tried += 1;
        if self.tried % 250000 == 0 {
            eprintln!(
                "{} trials {} accepted {:?}",
                self.tried,
                self.hit,
                self.t.elapsed()
            );
        }
        // inspect opening first. Envelope checks performed after basic filter.
        let mut w = nw(&b);
        if !w.use_block(q(1, 5)) {
            return;
        }
        let mut last = 0;
        for t in 1..=51 {
            w.tick();
            if w.get(q(1, 0)) != B::Air || w.get(q(1, 1)) != B::Air {
                last = t
            }
            if !w.errors.is_empty() {
                return;
            }
            if w.idle() {
                break;
            }
            if t == 51 {
                return;
            }
        }
        if last > 43 {
            return;
        }
        if !(0..3)
            .all(|x| (0..3).all(|y| w.get(q(x, y)) == B::Air) && w.get(q(x, -1)) == b[cell(1, 1)])
        {
            return;
        }
        if let Some((a, c, d, e)) = judge(b, true) {
            self.hit += 1;
            let nb = b.iter().filter(|x| **x != B::Air).count() - 3;
            let exposed = (0..56).any(|i| {
                if let B::Observer { facing, .. } = b[i] {
                    let x = p(i).rel(facing);
                    x.x < -2 || x.x > 4 || x.y < -3 || x.y > 4
                } else {
                    false
                }
            });
            if !exposed && self.directions {
                self.directions = false;
                self.best = (999, 999, 999);
            }
            let score = (a + d, a, nb);
            if (self.directions || !exposed) && score < self.best {
                self.best = score;
                eprintln!("{} best {a} {c} {d} {e} {nb} exposed={exposed}", self.tried);
            }
            if a < 29 || a + d < 44 || nb < 43 || !exposed && a + d < 55 {
                println!("{a} {c} {d} {e} {nb} {}", row(&b));
                io::stdout().flush().unwrap()
            }
        }
    }
    fn changes(&mut self, buf: &mut Board, left: usize, from: usize) {
        if left == 0 {
            self.test(buf);
            return;
        }
        for ii in from..=self.opts.len() - left {
            let i = self.opts[ii].0;
            let prev = buf[i];
            for j in 0..self.opts[ii].1.len() {
                let v = self.opts[ii].1[j];
                if v == prev {
                    continue;
                }
                buf[i] = v;
                self.changes(buf, left - 1, ii + 1);
            }
            buf[i] = prev;
        }
    }
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    let mut b = load(&args[1]);
    let depth: usize = args[2].parse().unwrap();
    let mut opts = vec![];
    let zone = &args[3];
    for &(i, vs) in match zone.as_str() {
        "left" => &[
            (0, ".QLNF^>udUDr"),
            (1, ".QLNHFB^v<>udr"),
            (2, ".QLNFHcJ^v<>udl"),
            (7, ".QLFNcJB^v<>dru"),
            (8, ".QLNFcJHF^v<>urdl"),
            (9, ".QLNFcJ^v<>urd"),
            (14, ".QLNFcJ^v<>urdP"),
            (15, ".QLNFcJ^v<>urdP"),
        ][..],
        "right" => &[
            (4, ".QLNFH^v<>du"),
            (5, ".QLHNFc^v<>u"),
            (6, ".QLNHF^v<>du"),
            (11, ".QLHNFc^v<>"),
            (12, ".QLNHFT^v<>du"),
            (13, ".QLNFcsw^v<>ud"),
            (20, ".QLNHFT^v<>du"),
        ][..],
        "mixed" => &[
            (1, ".QN^><"),
            (2, ".QNLF^v<>"),
            (4, ".QNF^v<>"),
            (5, ".QNF^v<>"),
            (8, ".NLFJ^v<>"),
            (9, ".NL^v<>"),
            (11, ".QNF^v<>"),
            (12, ".QNFT^v<>"),
            (13, ".Qs^v<>"),
            (15, ".Q^v<>"),
            (20, ".Q^v<>"),
        ][..],
        _ => panic!(),
    } {
        opts.push((i, vocab(vs)));
    }
    if args.len() > 4 {
        for pair in &args[4..] {
            let (i, c) = pair.split_once(':').unwrap();
            let i: usize = i.parse().unwrap();
            b[i] = fill(c);
            opts.retain(|(j, _)| *j != i);
        }
    }
    let mut ex = Experiment {
        t: Instant::now(),
        tried: 0,
        hit: 0,
        finish: 0,
        opts,
        best: (999, 999, 999),
        directions: true,
    };
    for n in 0..=depth {
        ex.changes(&mut b, n, 0)
    }
    eprintln!(
        "END {} trials {} accepted {:?}",
        ex.tried,
        ex.hit,
        ex.t.elapsed()
    );
}
