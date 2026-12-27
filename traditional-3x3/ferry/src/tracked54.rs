include!("start.rs");
// All physically intact stable starts enter both halves, including those failing
// every previous timing or geometry heuristic. Track a possible late recovery,
// but do not report a door on the basis of correct visible cells alone.
#[derive(Copy, Clone, Default, Debug)]
struct Finger {
    near: u16,
    late: u16,
    hold: u16,
    brief: u16,
    first_loss: u16,
    loss_tick: u16,
    near_tick: u16,
    depot: u16,
    offloaded: u16,
    interior: u16,
    diverted: u16,
    active_q: u16,
    reclaimed: u16,
    source_move: u64,
    miss_motors: u64,
    carry: [u64; 9],
    signal_last: u64,
    occ_end: u64,
    movable: u64,
    moving: u64,
    drive_diff: u64,
    diff: u64,
    events: u64,
    reset_diff: u64,
    same: u32,
    home: u32,
    ready: u32,
    phase: u16,
    wave: u64,
    earlypos: u64,
    validchain: u32,
    carried: u32,
    stamp: [u16; 18],
    backs: u32,
    kin: u64,
    pulse: [u64; 12],
    signature: u64,
    movement: u64,
    delivered: u16,
    delivmap: u64,
    activity: u64,
    contacts: u64,
    mask: u64,
    gates: u32,
    progress: u16,
    fire: [u8; 12],
    motor_at_end: u64,
    raised: u64,
    act_up: u64,
    ever_clear: u16,
    ever_q: u16,
    change: u16,
    mobile: u64,
    stages: u32,
    seen_upper: u32,
    toggle: u16,
    offedge: u64,
    arow: [u8; 8],
    err: u16,
    finish: u16,
    count: u16,
    peak: u16,
    faces: u64,
    stroke: u64,
    second: u64,
    bail: u64,
    block: u64,
    signal: u64,
    ride: u64,
    edge: u64,
    order: u64,
    route: u64,
    fold: u64,
    early: u64,
    store: u64,
    odd: u64,
    dirs: [u16; 4],
    t: u16,
    ignore: u8,
    first: u64,
    last: u64,
}
#[derive(Default, Copy, Clone)]
struct PairStats {
    z: [Finger; 2],
    setup: i32,
    settled: u8,
    won: u8,
    looped: u8,
}
fn join(a: u64, b: u64) -> u64 {
    (a.rotate_left(9) ^ b).wrapping_mul(0xd6e8feb86659fd93)
}
impl Test {
    fn cycle(&self, m: &Meta, g: &Gene, inspect: bool, recover: bool) -> Option<PairStats> {
        let mut setup = Profile::default();
        let mut w = self.make(m, g, &mut setup, false)?;
        let pt = as_pos(g.lever);
        let mode = g.lever[3] as usize;
        let power = g.lever[4] as usize;
        let mut obs = PairStats::default();
        obs.setup = setup.setup;
        let mut trace = Vec::with_capacity(6);
        let record = |w: &World| {
            let mut c = [B::Air; NN];
            for &k in &m.all {
                let p = m.pts[k];
                if p != pt {
                    c[k] = w.get(p);
                }
            }
            c
        };
        trace.push(record(&w));
        let mut notyet = 0usize;
        let mut rowix = [9usize; NN];
        let mut aperture = 0u64;
        for (i, &k) in m.f.iter().enumerate() {
            rowix[k] = i;
            aperture |= bit(k);
        }
        let visible = |i: usize| rowix[i] < 9;
        let mut ids: [u8; NN] = std::array::from_fn(|i| i as u8);
        let mut initial = 0u64;
        for &k in &m.all {
            if let B::Piston {
                sticky,
                facing,
                extended,
            } = trace[0][k]
            {
                initial = join(
                    initial,
                    k as u64 * 64 + sticky as u64 * 16 + extended as u64 * 8 + facing as u64 + 1,
                );
            }
        }
        w.motor_watch = true;
        w.motor_history.reserve(84);
        for stage in 0..12 {
            let op = if stage % 2 == 0 { m.op } else { !m.op };
            let side = if op { 0 } else { 1 };
            let expected = self.levers[mode][if mode >= 5 {
                power
            } else {
                power ^ ((stage + 1) & 1)
            }];
            let mut d = Finger::default();
            let mut early_checks = [false; 3];
            w.motor_history.clear();
            w.time += 106;
            if !w.use_block(pt) {
                return None;
            }
            let mark = |w: &World| -> u64 {
                let mut q0 = 0;
                for i in [26, 29, 30, 31, 32, 33, 37, 38, 39, 40] {
                    if matches!(
                        w.get(m.pts[i]),
                        B::Piston {
                            facing: Dir::Up,
                            ..
                        }
                    ) {
                        q0 |= 1 << i;
                    }
                }
                q0
            };
            let begin: [B; 9] = m.f.map(|i| w.get(m.pts[i]));
            let mut prev = if op { 0x1ff } else { 0 };
            let mut last = 0;
            d.signature = initial;
            let mut prevpos = ids;
            let mut prior = [false; 9];
            let mut matmask = [0usize; NN];
            for i in 0..NN {
                if ids[i] < 64 {
                    matmask[ids[i] as usize] = i;
                }
            }
            let mut last_err = 511;
            let mut firstgap = 9;
            d.near = 511;
            let source = if matches!(
                trace[0][37],
                B::Piston {
                    facing: Dir::Up,
                    ..
                }
            ) {
                37u8
            } else if matches!(
                trace[0][39],
                B::Piston {
                    facing: Dir::Up,
                    ..
                }
            ) {
                39
            } else {
                33
            };
            w.transfers.clear();
            for t in 1..=144u16 {
                w.tick();
                if !self.within(m, &w, pt) || w.get(pt).kind() != expected.kind() {
                    return None;
                }
                if stage <= 1 {
                    let mut arrivals = 0;
                    for &(motor, src, dst, mat, push) in &w.transfers {
                        if !m.contains(src) || !m.contains(dst) || !m.contains(motor) {
                            return None;
                        }
                        let i = m.index(src.x, src.y);
                        let j = m.index(dst.x, dst.y);
                        let mk = m.index(motor.x, motor.y);
                        let old = ids[i];
                        if old >= 64 {
                            return None;
                        }
                        ids[i] = 254;
                        ids[j] = old;
                        let quartz = mat == self.quartz;
                        let is_u = matches!(
                            mat,
                            B::Piston {
                                facing: Dir::Up,
                                ..
                            }
                        );
                        if inspect {
                            eprintln!(
                                "MOVE {t} {mk} {i}->{j} id{old} {} {:?}",
                                if push { "+" } else { "-" },
                                mat
                            );
                        }
                        if quartz || matches!(mat, B::Piston { .. }) {
                            d.movement = join(
                                d.movement,
                                1 + old as u64
                                    + (i as u64) * 64
                                    + (j as u64) * 4096
                                    + (mk as u64) * 262144
                                    + (push as u64) * 16777216
                                    + (quartz as u64) * 33554432,
                            );
                            d.activity |= bit(mk);
                            if is_u {
                                d.mask |= bit(j);
                            }
                        }
                        if op && quartz {
                            let home = matmask[old as usize];
                            let valid = match (home, j) {
                                (25, 26) => 0,
                                (25, 32) => 1,
                                (25, 38) => 2,
                                (31, 32) => 3,
                                (31, 31) => 4,
                                (31, 37) => 5,
                                (33, 34) => 6,
                                (33, 40) => 7,
                                (32, 33) => 8,
                                (32, 34) => 9,
                                (27, 28) => 10,
                                (27, 22) => 11,
                                (26, 27) => 12,
                                (26, 28) => 13,
                                (25, 20) => 14,
                                (32, 26) => 15,
                                _ => 30,
                            };
                            if valid < 30 {
                                d.same |= 1 << valid;
                                d.wave = join(d.wave, 1 + valid);
                                if valid < 14 {
                                    let first = match valid {
                                        0..=2 => 0,
                                        3..=5 => 3,
                                        _ => valid / 2 * 2,
                                    };
                                    if first == valid || d.validchain & (1 << (valid - 1)) != 0 {
                                        d.validchain |= 1 << valid;
                                    }
                                }
                            }
                        }
                        if quartz || is_u {
                            let seq = if op {
                                match (i, j) {
                                    (25, 26) => 0,
                                    (31, 32) => 1,
                                    (32, 31) => 2,
                                    (31, 37) => 3,
                                    (34, 40) => 4,
                                    (28, 22) => 5,
                                    (27, 28) => 6,
                                    (33, 34) => 7,
                                    (26, 32) => 8,
                                    (38, 44) => 9,
                                    (32, 38) => 10,
                                    (32, 26) => 11,
                                    (26, 20) => 12,
                                    (34, 33) => 13,
                                    (40, 34) => 14,
                                    (26, 25) => 15,
                                    (27, 26) => 16,
                                    (33, 32) => 17,
                                    _ => 18,
                                }
                            } else {
                                match (i, j) {
                                    (34, 33) => 0,
                                    (28, 27) if d.carried & 2 == 0 => 1,
                                    (37, 31) => 2,
                                    (38, 32) => 3,
                                    (32, 26) => 4,
                                    (40, 34) => 5,
                                    (22, 28) => 6,
                                    (26, 25) => 7,
                                    (27, 26) => 8,
                                    (28, 27) if d.carried & 2 != 0 => 9,
                                    (33, 32) => 10,
                                    (44, 38) => 11,
                                    (34, 40) => 12,
                                    (26, 32) => 13,
                                    (38, 44) => 14,
                                    (31, 37) => 15,
                                    (32, 33) => 16,
                                    (27, 28) => 17,
                                    _ => 18,
                                }
                            };
                            if seq < 18 {
                                d.stamp[seq] = t;
                                let k = 1 << seq;
                                d.backs |= d.carried & k;
                                d.carried |= k;
                                d.kin = d.kin.wrapping_mul(23) + seq as u64 + 1;
                            }
                        }
                        let from = matmask[old as usize];
                        if quartz {
                            let slot = if op { rowix[from] } else { rowix[j] };
                            let dst = if op { j } else { from };
                            if slot != 9 {
                                d.active_q |= 1 << slot;
                                d.carry[slot] = join(
                                    d.carry[slot],
                                    1 + i as u64 + (j as u64) * 64 + (mk as u64) * 4096,
                                );
                                if !visible(dst) {
                                    d.offloaded |= 1 << slot;
                                }
                                if op && visible(j) && d.offloaded & (1 << slot) != 0 {
                                    d.reclaimed |= 1 << slot;
                                }
                                if i != m.f[slot] && j != m.f[slot] {
                                    d.diverted |= 1 << slot;
                                }
                                d.source_move |= bit(mk);
                            }
                            if (visible(i) && visible(j)) || (!visible(i) && !visible(j)) {
                                d.interior |= if visible(i) { 1 << rowix[i] } else { 0 };
                            }
                        }
                        if matches!(mat, B::Piston { .. } | B::Observer { .. }) {
                            d.movable |= bit(from);
                            d.moving |= bit(j);
                        }
                    }
                    w.transfers.clear();
                    let mut f = 0u16;
                    let mut grounded = 0;
                    let mut paths = 0;
                    for (i, &k) in m.f.iter().enumerate() {
                        let p = m.pts[k];
                        let v = w.get(p);
                        if v == self.quartz {
                            f |= 1 << i;
                            d.ever_q |= 1 << i;
                        }
                        if v == B::Air {
                            d.ever_clear |= 1 << i;
                        }
                        if v != begin[i] {
                            d.change |= 1 << i;
                        }
                        if v == B::Air {
                            grounded += 1;
                        }
                        if let B::MovingPiston { .. } = v {
                            if let Some(r) = w.piston.be(p) {
                                if r.moved == self.quartz {
                                    let dir = if r.extending {
                                        r.direction
                                    } else {
                                        r.direction.opposite()
                                    };
                                    let o = match dir {
                                        Dir::East => 0,
                                        Dir::West => 1,
                                        Dir::Up => 2,
                                        _ => 3,
                                    };
                                    d.dirs[o] |= 1 << i;
                                    paths |= 1u64 << (4 * i + o);
                                }
                            }
                        }
                    }
                    if op {
                        let q25 = ids[26] < 64 && matmask[ids[26] as usize] == 25;
                        let spare = w.get(m.pts[32]) == B::Air;
                        let source = matches!(
                            w.get(m.pts[38]),
                            B::Piston {
                                facing: Dir::Up,
                                ..
                            }
                        );
                        let free = ids[34] >= 64 && w.get(m.pts[34]) == B::Air;
                        let onedge = ids[33] < 64 && matmask[ids[33] as usize] == 32;
                        if q25 && spare {
                            d.ready |= 1;
                        }
                        if q25 && spare && source {
                            d.ready |= 2;
                            d.phase += 1;
                        }
                        if onedge && free {
                            d.ready |= 4;
                        }
                        if q25 && spare && onedge && free {
                            d.ready |= 8;
                        }
                        if q25
                            && spare
                            && source
                            && matches!(w.get(m.pts[38]), B::Piston { extended: true, .. })
                        {
                            d.ready |= 16;
                        }
                    }
                    let up = mark(&w);
                    d.mobile |= up;
                    let err = if op {
                        let mut z = 0;
                        for (j, &k) in m.f.iter().enumerate() {
                            if w.get(m.pts[k]) != B::Air {
                                z |= 1 << j
                            }
                        }
                        z
                    } else {
                        511 ^ f
                    };
                    d.depot |= 511 ^ err;
                    if err == 0 {
                        d.hold += 1;
                        d.brief = d.brief.max(d.hold);
                    } else {
                        d.hold = 0;
                    }
                    if err.count_ones() < d.near.count_ones() {
                        d.near = err;
                        d.near_tick = t;
                        d.late = 0;
                    }
                    if err != last_err {
                        if err & !last_err != 0 && d.loss_tick == 0 {
                            d.loss_tick = t;
                            d.first_loss = err & !last_err;
                        }
                        d.events = join(d.events, 1 + err as u64);
                        d.late |= err & !last_err;
                        last_err = err;
                    }
                    if d.near_tick == t {
                        d.signal_last = d.signal;
                    }
                    let side = |j: usize| w.get(m.pts[j]) == self.quartz;
                    if op {
                        if side(37) && side(38) {
                            d.stages |= 1;
                        }
                        if w.get(m.pts[32]) == B::Air {
                            d.stages |= 2;
                        }
                        if side(19) {
                            d.stages |= 4;
                        }
                        if side(37) && side(38) && side(39) {
                            d.stages |= 8;
                        }
                    } else {
                        if side(32) && !side(39) {
                            d.stages |= 1;
                        }
                        if side(24) {
                            d.stages |= 2;
                        }
                        if side(18) && !side(19) {
                            d.stages |= 4;
                        }
                        if side(24) && side(31) {
                            d.stages |= 8;
                        }
                    }
                    if prev != f {
                        d.toggle += 1;
                        d.faces = join(d.faces, f as u64);
                        d.odd |= 1u64 << (t & 63);
                        prev = f;
                    }
                    if paths != last {
                        d.route = join(d.route, paths);
                        last = paths;
                    }
                    d.peak = d
                        .peak
                        .max(if op { grounded } else { f.count_ones() as u16 });
                    if t == 8 {
                        if op && w.get(q(2, 2)) == self.quartz {
                            d.ignore |= 1;
                        }
                        if op && !early_checks[0] {
                            d.ignore |= 2;
                        }
                    }
                    if t == 12 && op && !early_checks[1] && !early_checks[2] {
                        d.ignore |= 4;
                    }
                    if t == 22 && op && !early_checks[1] {
                        d.ignore |= 8;
                    }
                    if t < 22 && op {
                        for (j, (x, y)) in [(4, 1), (-1, 1), (-1, 2)].into_iter().enumerate() {
                            early_checks[j] |=
                                matches!(w.get(q(x, y)), B::Piston { extended: true, .. });
                        }
                    }
                    // Snapshot only changes relevant to pulses and piston carriage.
                    if t <= 66 {
                        for &k in &m.all {
                            let p = m.pts[k];
                            let v = w.get(p);
                            match v {
                                B::MovingPiston { .. } => {
                                    if let Some(r) = w.piston.be(p) {
                                        if !r.source && matches!(r.moved, B::Piston { .. }) {
                                            d.ride |= 1u64 << k;
                                        }
                                    }
                                }
                                B::Observer { powered: true, .. }
                                | B::Wire { power: 1..=15, .. }
                                | B::Repeater { powered: true, .. }
                                | B::Comparator { powered: true, .. } => d.signal |= 1u64 << k,
                                _ => {}
                            }
                        }
                    }
                }
                for &(_, p, k) in w.motor_history.iter() {
                    if !m.contains(p) {
                        continue;
                    }
                    let i = m.index(p.x, p.y);
                    let mark = 1u64 << i;
                    if k == 4 {
                        if matches!(
                            w.get(m.pts[i]),
                            B::Piston {
                                facing: Dir::Up,
                                ..
                            }
                        ) {
                            d.act_up |= mark;
                        }
                        for (a, &b) in [21, 27, 28, 34, 36, 45, 46, 10].iter().enumerate() {
                            if i == b {
                                d.arow[a] += 1;
                            }
                        }
                    }
                    if k >= 5 && k <= 7 {
                        d.offedge = join(d.offedge, (i as u64) | ((t as u64) << 8));
                    }
                    if k == 4 {
                        for (ii, kk) in [2, 4, 10, 21, 27, 34, 28, 36, 45, 46, 38, 12]
                            .into_iter()
                            .enumerate()
                        {
                            if kk == i && d.fire[ii] == 0 {
                                d.fire[ii] = t as u8;
                            }
                        }
                    }
                    if k == 4 && t < 64 {
                        for (j, base) in [24, 30, 29, 35, 16, 43, 38, 44, 50, 46, 39, 45]
                            .iter()
                            .enumerate()
                        {
                            if i == *base {
                                d.pulse[j] |= bit(t as usize)
                            }
                        }
                    }
                    if k == 4 {
                        d.second |= d.stroke & mark;
                        d.stroke |= mark;
                        d.count += 1;
                        if t <= 9 {
                            d.early |= mark;
                        }
                        if d.first == 0 {
                            d.first = mark;
                        }
                        d.last = mark;
                    }
                    if (8..=10).contains(&k) {
                        d.bail |= mark;
                    }
                    if k >= 12 {
                        d.block |= mark;
                    }
                    if k >= 4 && k < 12 {
                        let u = (i as u64) * 16 + k as u64;
                        d.order = join(d.order, u);
                        d.edge = join(d.edge, u | (t as u64) << 11);
                        if p.y <= 1 {
                            d.fold = join(d.fold, u | (t as u64 / 3) << 11);
                        }
                    }
                    if inspect && k > 3 {
                        eprint!("{}@{},{}:{} ", t, p.x, p.y, k);
                    }
                }
                w.motor_history.clear();
                if w.idle() {
                    d.t = t;
                    break;
                }
            }
            if d.t == 0 || w.get(pt) != expected {
                return None;
            }
            d.motor_at_end = mark(&w);
            let cur = record(&w);
            d.err = self.check(m, &w, !op);
            for &k in &m.all {
                if cur[k] == self.quartz {
                    d.store |= 1 << k;
                }
                if (stage & 1) == 1 && cur[k] != trace[0][k] {
                    d.finish += 1;
                    d.diff |= bit(k);
                    if matches!(
                        trace[0][k],
                        B::Piston { .. } | B::PistonHead { .. } | B::Observer { .. }
                    ) || matches!(
                        cur[k],
                        B::Piston { .. } | B::PistonHead { .. } | B::Observer { .. }
                    ) {
                        d.drive_diff |= bit(k);
                    }
                }
                if cur[k] != B::Air {
                    d.occ_end |= bit(k);
                }
            }
            if stage < 2 {
                for &i in &m.all {
                    if cur[i] != self.quartz {
                        continue;
                    }
                    let v = ids[i];
                    if v >= 64 {
                        return None;
                    }
                    let Some(src) = prevpos.iter().position(|&x| x == v) else {
                        return None;
                    };
                    if trace[stage][src] != self.quartz {
                        return None;
                    }
                    if op {
                        let good = match (src, i) {
                            (25, 38) => 0,
                            (26, 28) => 1,
                            (27, 22) => 2,
                            (31, 37) => 3,
                            (32, 34) => 4,
                            (33, 40) => 5,
                            _ => 31,
                        };
                        if good < 31 {
                            d.home |= 1 << good;
                        }
                    }
                    if (aperture & bit(src) != 0) == op && (aperture & bit(i) != 0) != op {
                        let ix = if op { src } else { i };
                        let q = m.f.iter().position(|&p| p == ix).unwrap();
                        d.delivered |= 1 << q;
                        d.delivmap = join(d.delivmap, (src * 64 + i + 1) as u64);
                    }
                }
                if inspect {
                    eprintln!(
                        "sent={:03x} contacts={:x} gates={:x} act={:x} path={:x} {:?}",
                        d.delivered, d.contacts, d.gates, d.activity, d.movement, d.fire
                    );
                }
            }
            if inspect {
                eprintln!(
                    "\n{} act={} {:x} gt={} gap={} delay={} miss={:03x} cancel={:x} move={:x} peak={}",
                    stage,
                    d.count,
                    d.stroke,
                    d.t,
                    d.finish,
                    d.ignore,
                    d.err,
                    d.bail,
                    d.ride,
                    d.peak
                );
            }
            if stage < 2 {
                obs.z[side] = d;
            }
            if d.err != 0 {
                notyet = stage + 1;
            }
            trace.push(cur);
            let end = stage + 1;
            if end % 2 == 0 {
                obs.settled = end as u8;
                if trace[end] == trace[end - 2] {
                    obs.looped = 1;
                }
                if end == 2 {
                    if notyet != 0 && (!recover || obs.looped == 1) {
                        break;
                    }
                    if w.errors.len() > 0 {
                        return None;
                    }
                } else {
                    if notyet == end || notyet == end - 1 {
                        if !recover || obs.looped == 1 {
                            break;
                        }
                    }
                    for period in [2usize, 4] {
                        if end >= 2 * period
                            && notyet <= end - 2 * period
                            && (end - 2 * period..=end - period)
                                .all(|n| trace[n] == trace[n + period])
                        {
                            obs.won = if notyet == 0 {
                                period as u8
                            } else {
                                10 + period as u8
                            };
                            return Some(obs);
                        }
                    }
                }
            }
        }
        Some(obs)
    }
}
