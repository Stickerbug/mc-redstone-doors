include!("common.rs");
fn nw(b: &Board) -> World {
    let mut w = World::new(P::new(-4, -5, -2), [11, 13, 5]);
    for (i, v) in b.iter().enumerate() {
        if *v != B::Air {
            w.put(p(i), *v)
        }
    }
    w
}
fn nboard(close: bool) -> Board {
    let mut b = [B::Air; 63];
    let mut set = |x, y, v| b[cell(x, y)] = s(v);
    let q = "stone";
    let e = "sticky_piston[facing=east]";
    let d = "sticky_piston[facing=down]";
    let u = "sticky_piston[facing=up]";
    let m = "sticky_piston[facing=west]";
    if close {
        set(1, 5, "lever[face=floor,facing=east,powered=false]");
        for x in 0..3 {
            set(x, 4, d);
            set(x, 3, q);
            set(x, -1, q);
            set(3, x, q);
        }
    } else {
        set(1, 5, "lever[face=floor,facing=east,powered=true]");
        for x in 0..3 {
            set(x, 4, "sticky_piston[facing=down,extended=true]");
            set(x, 3, "piston_head[facing=down,type=sticky]");
            for y in 0..3 {
                set(x, y, q)
            }
        }
    }
    set(
        -1,
        3,
        if close {
            "iron_bars[east=true]"
        } else {
            "iron_bars"
        },
    );
    set(-1, 2, "observer[facing=up]");
    set(-1, 1, e);
    set(3, 3, d);
    set(4, 1, m);
    set(4, 0, m);
    set(3, -1, m);
    set(0, -2, u);
    set(1, -2, u);
    set(1, -3, u);
    set(3, -2, "obsidian");
    b
}
fn fill(code: &str) -> B {
    let name = match code {
        "." => "air",
        "Q" => "stone",
        "L" => "redstone_lamp",
        "N" => "note_block",
        "H" => "hopper",
        "I" => "obsidian",
        "T" => "target",
        "F" => "dropper",
        "B" => "redstone_block",
        "P" => "iron_bars",
        "Y" => "oak_fence",
        "c" => "waxed_copper_bulb",
        "t" => "redstone_torch",
        "s" => "redstone_wire[east=side,west=side]",
        "w" => "redstone_wire",
        ">" => "observer[facing=east]",
        "<" => "observer[facing=west]",
        "^" => "observer[facing=up]",
        "v" => "observer[facing=down]",
        "u" => "sticky_piston[facing=up]",
        "d" => "sticky_piston[facing=down]",
        "r" => "sticky_piston[facing=east]",
        "l" => "sticky_piston[facing=west]",
        "U" => "piston[facing=up]",
        "D" => "piston[facing=down]",
        "R" => "piston[facing=east]",
        "W" => "piston[facing=west]",
        "z" => "iron_trapdoor",
        "J" => "crafter",
        "a" => "redstone_wall_torch[facing=east]",
        "b" => "redstone_wall_torch[facing=west]",
        _ => code,
    };
    s(name)
}
fn vocab(pal: &str) -> Vec<B> {
    pal.chars().map(|c| fill(&c.to_string())).collect()
}
fn q(x: i32, y: i32) -> P {
    P::new(x, y, 0)
}
fn pretty(b: B) -> char {
    match b {
        B::Air => '.',
        B::Lever { .. } => '|',
        B::Piston { extended: true, .. } => 'X',
        B::MovingPiston { .. } => '*',
        B::Observer { powered: true, .. } => '!',
        _ => {
            for (c, v) in ".QLNHITFBPYctsw><^vudrlUDRWzJab"
                .chars()
                .zip(vocab(".QLNHITFBPYctsw><^vudrlUDRWzJab"))
            {
                if v.kind() == b.kind()
                    && (v == b || !matches!(v, B::Observer { .. } | B::Piston { .. }))
                {
                    return c;
                }
            }
            '?'
        }
    }
}
fn draw(w: &World) -> String {
    (-3..=4)
        .rev()
        .map(|y| (-1..=4).map(|x| pretty(w.get(q(x, y)))).collect::<String>())
        .collect::<Vec<_>>()
        .join(" ")
}
