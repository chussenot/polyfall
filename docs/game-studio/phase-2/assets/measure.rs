//! Phase 2 measurements: a greedy player driving the REAL rules through `Game::update`.
//! Scratch only; not part of the repository. Run with
//!   cargo test --release measure -- --ignored --nocapture
use super::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
static TURNS_HIST: [AtomicU32; 4] = [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)];

const DT: f32 = 1.0 / 60.0;

#[derive(Clone, Copy)]
struct Plan {
    turns: usize,
    dx: i32,
}

fn holes_heights(g: &Grid) -> (i32, i32, i32, i32) {
    let (mut holes, mut agg, mut bump, mut maxh) = (0, 0, 0, 0);
    let mut hs = [0i32; W as usize];
    for x in 0..W as usize {
        let mut top = None;
        for y in 0..H as usize {
            if g[y][x] != 0 {
                if top.is_none() {
                    top = Some(y);
                }
            } else if top.is_some() {
                holes += 1;
            }
        }
        hs[x] = top.map_or(0, |t| H - t as i32);
        agg += hs[x];
        maxh = maxh.max(hs[x]);
    }
    for x in 1..W as usize {
        bump += (hs[x] - hs[x - 1]).abs();
    }
    (holes, agg, bump, maxh)
}

fn press(g: &mut Game, input: Input) {
    g.update(input, 0.0);
}

/// Apply a plan instantly on a clone; None if a step is refused (a duplicate of a shorter plan).
fn try_plan(g: &Game, plan: Plan) -> Option<(Game, u32)> {
    let mut c = g.clone();
    c.events.clear();
    for _ in 0..plan.turns {
        let before = c.piece.cells.clone();
        press(&mut c, Input { rotate: true, ..Default::default() });
        if c.piece.cells == before && plan.turns > 0 {
            // a refused turn
            if c.events.iter().any(|e| matches!(e, Event::Blocked { dx: 0 })) {
                return None;
            }
        }
    }
    let step = plan.dx.signum();
    for _ in 0..plan.dx.abs() {
        let x = c.piece.x;
        press(&mut c, Input { pressed: step, ..Default::default() });
        if c.piece.x == x {
            return None;
        }
    }
    press(&mut c, Input { drop: true, ..Default::default() });
    let cleared = c.events.iter().find_map(|e| match e {
        Event::Locked { cleared, .. } => Some(cleared.len() as u32),
        _ => None,
    })?;
    Some((c, cleared))
}

fn choose(g: &Game) -> (Plan, usize) {
    let mut best: Option<(f32, Plan)> = None;
    let mut seen = std::collections::HashSet::new();
    let mut options = 0;
    for turns in 0..4 {
        for dx in -11..=11 {
            let plan = Plan { turns, dx };
            let Some((c, cleared)) = try_plan(g, plan) else { continue };
            if !seen.insert(c.grid) {
                continue;
            }
            options += 1;
            let (holes, agg, bump, _) = holes_heights(&c.grid);
            let mut v = -0.51 * agg as f32 + 0.76 * cleared as f32 - 0.36 * holes as f32
                - 0.18 * bump as f32;
            if c.over {
                v -= 1000.0;
            }
            // cost of the plan's key presses: break ties toward fewer
            v -= 0.001 * (turns as f32 + dx.abs() as f32);
            if best.as_ref().map_or(true, |b| v > b.0) {
                best = Some((v, plan));
            }
        }
    }
    (best.map(|b| b.1).unwrap_or(Plan { turns: 0, dx: 0 }), options)
}

#[derive(Default, Clone)]
struct Stats {
    pieces: u32,
    lines: u32,
    score: u32,
    level: u32,
    seconds: f32,
    clears: [u32; 6],
    refused_turns: u32,
    turns: u32,
    blocked_moves: u32,
    options: u64,
    shapes: HashMap<Vec<(i32, i32)>, u32>,
    same_as_last: u32,
    plan_cut: u32, // the piece locked before the plan was finished: speed beat the player
    max_height: i32,
}

/// One game. `think` and `key` are seconds of a human-like player; 0 means unhurried.
fn game(seed: u64, think: f32, key: f32, cap: u32) -> Stats {
    let mut g = Game::seeded(seed);
    let mut s = Stats::default();
    let mut last: Option<Shape> = None;
    while !g.over && s.pieces < cap {
        let shape = shape_of(&g.piece.cells);
        if last.as_ref() == Some(&shape) {
            s.same_as_last += 1;
        }
        *s.shapes.entry(shape.clone()).or_default() += 1;
        last = Some(shape);
        let (plan, options) = choose(&g);
        TURNS_HIST[plan.turns].fetch_add(1, Ordering::Relaxed);
        s.options += options as u64;
        let mut steps: Vec<Input> = Vec::new();
        for _ in 0..plan.turns {
            steps.push(Input { rotate: true, ..Default::default() });
        }
        for _ in 0..plan.dx.abs() {
            steps.push(Input { pressed: plan.dx.signum(), ..Default::default() });
        }
        steps.push(Input { drop: true, ..Default::default() });
        g.events.clear();
        let pieces_before = s.pieces;
        if think == 0.0 {
            for i in steps {
                g.update(i, 0.0);
            }
        } else {
            let mut t = 0.0;
            let mut next = 0usize;
            loop {
                let due = think + next as f32 * key;
                let input = if t >= due && next < steps.len() {
                    next += 1;
                    steps[next - 1]
                } else {
                    Input::default()
                };
                g.update(input, DT);
                t += DT;
                s.seconds += DT;
                if g.events.iter().any(|e| matches!(e, Event::Locked { .. })) {
                    if next < steps.len() {
                        s.plan_cut += 1;
                    }
                    break;
                }
                if g.over {
                    break;
                }
            }
        }
        for e in g.events.drain(..) {
            match e {
                Event::Locked { cleared, .. } => {
                    s.pieces += 1;
                    s.clears[cleared.len().min(5)] += 1;
                }
                Event::Rotated { .. } => s.turns += 1,
                Event::Blocked { dx: 0 } => {
                    s.refused_turns += 1;
                    s.turns += 1
                }
                Event::Blocked { .. } => s.blocked_moves += 1,
                _ => {}
            }
        }
        if s.pieces == pieces_before {
            break;
        }
        s.max_height = s.max_height.max(holes_heights(&g.grid).3);
    }
    s.lines = g.lines;
    s.score = g.score;
    s.level = g.level() + 1;
    s
}

fn pct(v: &mut Vec<f32>, p: f32) -> f32 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[((v.len() - 1) as f32 * p).round() as usize]
}

fn report(name: &str, runs: &[Stats]) {
    let n = runs.len() as f32;
    let mut lines: Vec<f32> = runs.iter().map(|s| s.lines as f32).collect();
    let mut score: Vec<f32> = runs.iter().map(|s| s.score as f32).collect();
    let mut secs: Vec<f32> = runs.iter().map(|s| s.seconds / 60.0).collect();
    let mut lvl: Vec<f32> = runs.iter().map(|s| s.level as f32).collect();
    let pieces: u32 = runs.iter().map(|s| s.pieces).sum();
    let mut clears = [0u32; 6];
    for s in runs {
        for i in 0..6 {
            clears[i] += s.clears[i];
        }
    }
    let rows: u32 = (1..6).map(|i| clears[i] * i as u32).sum();
    let turns: u32 = runs.iter().map(|s| s.turns).sum();
    let refused: u32 = runs.iter().map(|s| s.refused_turns).sum();
    let blocked: u32 = runs.iter().map(|s| s.blocked_moves).sum();
    let cut: u32 = runs.iter().map(|s| s.plan_cut).sum();
    let opts: u64 = runs.iter().map(|s| s.options).sum();
    let same: u32 = runs.iter().map(|s| s.same_as_last).sum();
    println!("\n### {name} ({} games)", runs.len());
    println!("| | p10 | median | p90 | mean |\n|---|---|---|---|---|");
    for (label, v) in [("lines", &mut lines), ("score", &mut score), ("minutes", &mut secs), ("level reached", &mut lvl)] {
        let mean = v.iter().sum::<f32>() / n;
        println!("| {label} | {:.1} | {:.1} | {:.1} | {:.1} |", pct(v, 0.1), pct(v, 0.5), pct(v, 0.9), mean);
    }
    println!("pieces {pieces}; rows by clear size 1..5: {:?} (share of rows: {})", &clears[1..],
        (1..6).map(|i| format!("{}={:.1}%", i, 100.0 * (clears[i] * i as u32) as f32 / rows.max(1) as f32)).collect::<Vec<_>>().join(" "));
    println!("turns {turns}, refused {refused} ({:.2}%); sideways presses refused {blocked}; plans cut short by the lock {cut} ({:.1}% of pieces)",
        100.0 * refused as f32 / turns.max(1) as f32, 100.0 * cut as f32 / pieces.max(1) as f32);
    println!("placements per piece {:.1}; same shape as the piece before {:.2}%", opts as f32 / pieces.max(1) as f32, 100.0 * same as f32 / pieces.max(1) as f32);
}

#[test]
#[ignore]
fn measure() {
    let games: u64 = std::env::var("GAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
    let seeds = 20261130u64..20261130 + games;
    // the strategy layer: no time pressure, capped so a strong game ends
    let calm: Vec<Stats> = seeds.clone().map(|s| game(s, 0.0, 0.0, 3000)).collect();
    report("Unhurried greedy player, capped at 3000 pieces", &calm);
    let h: Vec<u32> = TURNS_HIST.iter().map(|a| a.load(Ordering::Relaxed)).collect();
    let t: u32 = h.iter().sum();
    println!("TURNS chosen 0..3: {:?} = {:?}%", h, h.iter().map(|v| (1000 * v / t) as f32 / 10.0).collect::<Vec<_>>());
    let mut shapes: HashMap<Vec<(i32, i32)>, u32> = HashMap::new();
    for s in &calm {
        for (k, v) in &s.shapes {
            *shapes.entry(k.clone()).or_default() += v;
        }
    }
    let total: u32 = shapes.values().sum();
    let mut v: Vec<_> = shapes.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    println!("\nfree shapes seen: {} of 19; frequency (cells: share):", v.len());
    for (k, c) in &v {
        println!("  {} cells {:?}: {:.2}%", k.len(), k, 100.0 * *c as f32 / total as f32);
    }
    // a human-paced player: 0.6 s to read a piece, then a key every 0.15 s
    for (name, think, key) in [("Human-paced player: 0.6 s to read, 0.15 s a key", 0.6, 0.15), ("Quick player: 0.35 s to read, 0.1 s a key", 0.35, 0.1)] {
        let runs: Vec<Stats> = seeds.clone().map(|s| game(s, think, key, 100_000)).collect();
        report(name, &runs);
    }
}
