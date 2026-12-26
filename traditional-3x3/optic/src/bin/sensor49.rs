// A reproducer for the fixed 7×7 test rig. No search over arbitrary doors.
// Each pulse schedules a normal observer tick. A real circuit must still
// produce the corresponding updates. The same sequence drives both halves.
#![allow(dead_code, unused_imports)]
include!("../flame.rs");

fn board(closed: bool) -> Board {
    let mut a = raw49(closed);
    // Same positions as results/test-7x7-sensor.json. The simulator uses
    // stone in lieu of quartz. testpack.py checks the real quartz palette.
    let place = [
        (-2, 4, "repeater[delay=4,facing=east]"),
        (-1, 4, ">"),
        (-2, 3, "^"),
        (-1, 3, "F"),
        (-2, 2, "F"),
        (-1, 2, "r"),
        (-2, 0, "^"),
        (-1, 0, "u"),
        (-1, -1, "v"),
        (3, 4, "<"),
        (3, 3, "^"),
        (4, 3, "^"),
        (4, 2, "u"),
    ];
    for (x, y, code) in place {
        a[cell(x, y)] = fill(code);
    }
    a
}

fn valid(w: &World) -> bool {
    w.errors.is_empty()
        && w.drops.is_empty()
        && (-2..=4).all(|i| {
            w.get(q(i, -3)) == B::Air
                && w.get(q(-3, i)) == B::Air
                && w.get(q(5, i)) == B::Air
                && (i == 1 || w.get(q(i, 5)) == B::Air)
        })
}

fn endpoint(w: &World, expected: &Board) -> bool {
    w.idle() && (7..63).all(|i| w.get(p(i)) == expected[i])
}

fn advance(w: &mut World, n: u32) -> bool {
    (0..n).all(|_| {
        w.tick();
        valid(w)
    })
}

struct Scanner {
    targets: [Board; 2],
    prefix_count: usize,
    found: usize,
}

impl Scanner {
    // Share the prefixes of all programs and advance both possible initial
    // states. Once a pair has diverged, finishing only one half cannot pass.
    fn scan(&mut self, layers: [World; 2], t: u32, path: &mut Vec<u32>) {
        self.prefix_count += 1;
        let settled = layers.iter().enumerate().all(|(j, w)| {
            let mut trial = w.clone();
            for _ in t..110 {
                if trial.idle() {
                    break;
                }
                if !advance(&mut trial, 1) {
                    return false;
                }
            }
            endpoint(&trial, &self.targets[1 - j])
        });
        if settled {
            self.found += 1;
            println!("candidate {path:?}");
        }
        if path.len() == 3 {
            return;
        }
        let mut layers = layers;
        let mut clock = t;
        let low = path.last().map(|u| u + 4).unwrap_or(24);
        for time in low..=58 {
            let now = time - 2;
            if !layers.iter_mut().all(|w| advance(w, now - clock)) {
                break;
            }
            clock = now;
            let mut next = layers.clone();
            for w in &mut next {
                facing_pulse(w, 2, q(-2, 3));
            }
            path.push(time);
            self.scan(next, now, path);
            path.pop();
        }
    }
}

fn main() {
    let targets = [board(false), board(true)];
    let mut layers = [nw(&targets[0]), nw(&targets[1])];
    for w in &mut layers {
        assert!(w.use_block(q(1, 5)));
        assert!(advance(w, 22));
    }
    let mut scan = Scanner {
        targets,
        prefix_count: 0,
        found: 0,
    };
    scan.scan(layers, 22, &mut Vec::new());
    println!(
        "programs including the empty sequence = {}, candidates = {}",
        scan.prefix_count, scan.found
    );
}
