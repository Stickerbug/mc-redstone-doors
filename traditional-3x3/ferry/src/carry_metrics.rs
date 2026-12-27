// Linux process CPU seconds, not elapsed time during other concurrent experiments.
unsafe extern "C" {
    fn clock() -> i64;
}
fn process_sec() -> f64 {
    unsafe { clock() as f64 / 1_000_000.0 }
}
#[derive(Default)]
struct Metrics {
    init: f64,
    valid: u64,
    layout: HashSet<u64>,
    controls: HashSet<[i8; 5]>,
    routes: HashSet<(u64, u64)>,
    loads: HashSet<(u16, u16)>,
    unload: HashSet<(u64, u64)>,
    near: HashSet<(u64, u64)>,
    complete: [u32; 21],
    gates: [u32; 12],
    masks: HashSet<(u16, u16, u16)>,
    best: i32,
    high: i32,
    achieve: u64,
}
fn completed(m: &Meta, z: &PairStats) -> i32 {
    let [o, c] = z.z;
    let (a, b) = if m.op { (o, c) } else { (c, o) };
    if z.won == 2 || z.won == 4 {
        return 20;
    }
    if a.err != 0 {
        return 9 - a.err.count_ones() as i32;
    }
    if b.err != 0 {
        return 18 - b.err.count_ones() as i32;
    }
    if b.finish == 0 { 19 } else { 18 }
}
fn tight(z: &PairStats) -> i32 {
    let [o, c] = z.z;
    (o.err.count_ones() + c.err.count_ones()) as i32 * 10 + (o.finish + c.finish).min(8) as i32
}
impl Metrics {
    fn new() -> Self {
        Self {
            init: process_sec(),
            best: 999,
            ..Default::default()
        }
    }
    fn time(&self) -> f64 {
        process_sec() - self.init
    }
    fn add(&mut self, z: PairStats, m: &Meta, g: &Gene) {
        self.valid += 1;
        let [o, c] = z.z;
        self.layout.insert(o.signature);
        self.controls.insert(g.lever);
        if o.movement != 0 || c.movement != 0 {
            self.routes.insert((o.movement, c.movement));
        }
        if o.delivered | c.delivered != 0 {
            self.loads.insert((o.delivered, c.delivered));
            self.unload.insert((o.delivmap, c.delivmap));
            if o.delivered.count_ones() >= 7 && c.delivered.count_ones() >= 7 {
                self.near.insert((o.delivmap, c.delivmap));
            }
        }
        self.masks.insert((o.err, c.err, o.finish + c.finish));
        let arc = completed(m, &z);
        self.complete[arc as usize] += 1;
        let lost = tight(&z);
        let b = o.contacts;
        let l = c.contacts;
        let tests = [
            b & bit(5) != 0,
            b & bit(17) != 0,
            b & bit(6) != 0,
            b & bit(12) != 0,
            b & bit(19) != 0,
            b & bit(20) != 0,
            b & bit(21) != 0,
            b & bit(8) != 0,
            b & bit(9) != 0,
            l & bit(7) != 0,
            b & bit(6) != 0 && l & bit(7) != 0,
            b & bit(12) != 0 && b & (bit(8) | bit(9)) != 0,
        ];
        let mut extra = 0;
        for (i, &v) in tests.iter().enumerate() {
            if v {
                if self.gates[i] == 0 {
                    extra |= bit(i);
                }
                self.gates[i] += 1;
            }
        }
        if extra != 0 || lost < self.best || arc > self.high || z.won > 0 {
            println!(
                "PROBE {arc} {lost} {extra:x} {:x} {:x} {:x} {:x} {} {}",
                o.delivered,
                c.delivered,
                b,
                l,
                z.won,
                m.name(g)
            );
        }
        self.high = self.high.max(arc);
        self.best = self.best.min(lost);
    }
    fn report(&self, n: usize) {
        eprintln!(
            "SCORE cpu={:.4} tried={n} runs={} mech={} ctrl={} routes={} success_masks={} maps={} maps7={} ends={} stage={} loss={} complete={} gates={:?} all={:?}",
            self.time(),
            self.valid,
            self.layout.len(),
            self.controls.len(),
            self.routes.len(),
            self.loads.len(),
            self.unload.len(),
            self.near.len(),
            self.masks.len(),
            self.high,
            self.best,
            self.complete[20],
            self.gates,
            self.complete
        );
    }
}
