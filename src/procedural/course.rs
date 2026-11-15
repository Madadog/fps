//! A floating course: a road through the sky from a start pad, where the
//! vehicles are parked, to a finish pad with the goal, with nothing under
//! it but (if asked for) a sea far below.
//!
//! The road is laid out a metre at a time by a turtle, piece by piece:
//! straights and turns (banked into them, as steeply as the settings say
//! and the tighter the more), rising and falling in whole hills within the
//! steepest slope allowed and drifting down overall as much as asked; turns,
//! their banking and the slopes all easing in and out over about a second
//! at the speed it's built for, crests no sharper than a car that fast stays
//! down over; jumps (a kicker,
//! then a gap measured for a car leaving it at the jump speed, landing on a
//! long downslope that flattens out, so going faster lands further down it
//! rather than off the end); and loops, the road going all the way round
//! and over, shifted sideways as it goes so it comes out beside where it
//! went in. A piece that would run into the road already laid (or pass too
//! close over or under it) is thrown away and another tried.
//!
//! Along it: kerbs striped red and white round the turns, lines along the
//! edges and down the middle, barriers along both sides as the settings
//! have them (none, kerbs, rails or walls), arches over the road now and
//! then, and blocks lying on it to steer round.

use std::f32::consts::{PI, TAU};

use bevy::color::LinearRgba;
use bevy::math::{EulerRot, Quat, Vec3};

use super::mesh::{Builder, Mat, Uv, rand, scale, srgb, vary};
use super::{NavGraph, World, finish, plural};
use crate::maze::Rng;

/// What runs along the road's edges.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Barrier {
    None,
    Kerbs,
    #[default]
    Rails,
    Walls,
}

impl Barrier {
    pub const ALL: [Barrier; 4] = [Barrier::None, Barrier::Kerbs, Barrier::Rails, Barrier::Walls];

    pub fn name(self) -> &'static str {
        match self {
            Barrier::None => "None",
            Barrier::Kerbs => "Kerbs",
            Barrier::Rails => "Rails",
            Barrier::Walls => "Walls",
        }
    }

    /// How high it stands (m).
    fn height(self) -> f32 {
        match self {
            Barrier::None => 0.0,
            Barrier::Kerbs => 0.3,
            Barrier::Rails => 1.1,
            Barrier::Walls => 3.5,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CourseSettings {
    /// How long the road is, start to finish (m), and how wide (m); how
    /// much narrower it gets in places (a share of the width).
    pub length: f32,
    pub width: f32,
    pub narrowing: f32,
    /// Share of the way spent turning, and how tight the turns are (0:
    /// sweeping, 1: hairpins).
    pub curves: f32,
    pub sharpness: f32,
    /// The steepest slope (degrees); how far it comes down overall (m per
    /// km); how far turns bank at most (degrees).
    pub hills: f32,
    pub descent: f32,
    pub banking: f32,
    /// The speed it's built for (m/s): crests no sharper than a car going
    /// this fast can keep its wheels on, and turns and slopes easing in and
    /// out over about a second at it.
    pub speed: f32,
    /// Jumps: how many; how fast a car has to leave the kicker to land on
    /// the far side (m/s); the kicker's angle (degrees); the gap (m).
    pub jumps: u32,
    pub jump_speed: f32,
    pub kick: f32,
    pub gap: f32,
    /// Loops: how many, and how big round (radius, m).
    pub loops: u32,
    pub loop_radius: f32,
    /// What runs along the edges; how thick the road is (m).
    pub barrier: Barrier,
    pub thickness: f32,
    /// Blocks lying in the road (0: none, 1: plenty); arches over it now
    /// and then; a sea far below.
    pub obstacles: f32,
    pub arches: bool,
    pub sea: bool,
}

impl Default for CourseSettings {
    fn default() -> Self {
        Self {
            length: 2000.0,
            width: 14.0,
            narrowing: 0.3,
            curves: 0.55,
            sharpness: 0.45,
            hills: 10.0,
            descent: 25.0,
            banking: 18.0,
            speed: 30.0,
            jumps: 3,
            jump_speed: 24.0,
            kick: 12.0,
            gap: 18.0,
            loops: 0,
            loop_radius: 9.0,
            barrier: Barrier::Rails,
            thickness: 1.2,
            obstacles: 0.15,
            arches: true,
            sea: true,
        }
    }
}

/// Height of the start pad over nothing in particular (m).
const ALTITUDE: f32 = 200.0;
/// The pads: the start (across, deep) and the finish (square).
const START_PAD: (f32, f32) = (44.0, 36.0);
const FINISH_PAD: f32 = 26.0;
/// How fast the bank and the width change along the road (per metre).
/// (The slope's limits come from the speed: see [`Limits`].)
const BANK_RATE: f32 = 0.025;
const WIDEN_RATE: f32 = 0.08;
/// Each new slope is held at least this far (m) before the next is picked.
const HILL_HOLD: f32 = 40.0;
/// Two stretches of road closer than this over or under each other (m)
/// run into each other.
const CLEARANCE: f32 = 10.0;
/// The kicker's length, the landing's, and the straight before each jump
/// and loop to line up on (m).
const KICKER: f32 = 16.0;
const LANDING: f32 = 45.0;
const RUN_UP: f32 = 40.0;
/// The road's gravity, as the vehicles feel it.
const G: f32 = crate::player::GRAVITY;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Feature {
    Plain,
    RunUp,
    Kicker,
    Landing,
    Loop,
}

/// The road at one point along it: the middle of its surface, which way
/// it's turned (forward -z, up y, right x), its half width; whether
/// there's road here (none over a jump's gap), how fast it's turning
/// (rad/m, left positive), what it is.
#[derive(Clone, Copy)]
struct Sample {
    pos: Vec3,
    rot: Quat,
    half: f32,
    road: bool,
    turn: f32,
    feature: Feature,
}

impl Sample {
    fn right(&self) -> Vec3 {
        self.rot * Vec3::X
    }

    fn up(&self) -> Vec3 {
        self.rot * Vec3::Y
    }

    fn forward(&self) -> Vec3 {
        self.rot * Vec3::NEG_Z
    }
}

/// How the slope may change: at most `rate` (rad per metre: the sharpest
/// crest a car at the built-for speed stays down over), that rate itself
/// built up by at most `ease` a metre (so a slope eases in and out rather
/// than kinking); how long turns take to come in and go out (m).
#[derive(Clone, Copy, Debug)]
struct Limits {
    rate: f32,
    ease: f32,
    turn_in: f32,
}

impl Limits {
    fn new(s: &CourseSettings) -> Self {
        let v = s.speed.clamp(10.0, 80.0);
        let rate = (0.6 * G / (v * v)).clamp(0.004, 0.03);
        let turn_in = (v * 0.7).max(10.0);
        Limits { rate, ease: rate / turn_in, turn_in }
    }

    /// The same, `k` times as quick.
    fn quicker(self, k: f32) -> Self {
        Limits { rate: self.rate * k, ease: self.ease * k * k, turn_in: self.turn_in / k }
    }
}

#[derive(Clone, Copy)]
struct Turtle {
    pos: Vec3,
    yaw: f32,
    pitch: f32,
    /// How fast the slope's changing (rad/m).
    climb: f32,
    bank: f32,
    half: f32,
}

impl Turtle {
    fn at(pos: Vec3, half: f32) -> Self {
        Turtle { pos, yaw: 0.0, pitch: 0.0, climb: 0.0, bank: 0.0, half }
    }

    fn rot(&self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, self.bank)
    }

    fn sample(&self, turn: f32, feature: Feature) -> Sample {
        Sample { pos: self.pos, rot: self.rot(), half: self.half, road: true, turn, feature }
    }

    /// A metre on, turning at `turn` (rad/m), the slope easing towards
    /// `pitch` within `limits` (gathering pace, then easing off so as to
    /// arrive without overshooting), the bank and width towards theirs.
    fn step(&mut self, turn: f32, (pitch, bank, half): (f32, f32, f32), limits: Limits) {
        let err = pitch - self.pitch;
        let want = err.signum() * limits.rate.min((2.0 * limits.ease * err.abs()).sqrt());
        self.climb += (want - self.climb).clamp(-limits.ease, limits.ease);
        if err.abs() <= limits.ease && self.climb.abs() <= limits.ease {
            (self.pitch, self.climb) = (pitch, 0.0);
        } else {
            self.pitch += self.climb;
        }
        self.go(turn, bank, half);
    }

    /// A metre on at the slope as it is (set by the caller).
    fn go(&mut self, turn: f32, bank: f32, half: f32) {
        self.yaw += turn;
        self.bank += (bank - self.bank).clamp(-BANK_RATE, BANK_RATE);
        self.half += (half - self.half).clamp(-WIDEN_RATE, WIDEN_RATE);
        self.pos += self.rot() * Vec3::NEG_Z;
    }

    fn level(&self) -> bool {
        self.pitch.abs() < 1e-3 && self.climb == 0.0 && self.bank.abs() < 1e-3
    }
}

/// A piece of road to lay.
#[derive(Clone, Copy, Debug)]
enum Piece {
    Straight { len: f32, pitch: f32 },
    /// Through `angle` (left positive) round a curve of `radius`.
    Turn { angle: f32, radius: f32, pitch: f32 },
    Jump,
    Loop,
    /// Level out to finish.
    Finish,
}

/// Lay `piece` from where the turtle is: the road's samples (the turtle
/// left at the end).
fn lay(t: &mut Turtle, piece: Piece, s: &CourseSettings, half: f32) -> Vec<Sample> {
    let mut out = Vec::new();
    let banking = s.banking.to_radians();
    let limits = Limits::new(s);
    // Level out (at least `least` m, as long as it takes).
    let settle = |t: &mut Turtle, out: &mut Vec<Sample>, least: usize, limits: Limits, feature: Feature| {
        for k in 0..least * 4 {
            if k >= least && t.level() {
                break;
            }
            t.step(0.0, (0.0, 0.0, half), limits);
            out.push(t.sample(0.0, feature));
        }
    };
    match piece {
        Piece::Straight { len, pitch } => {
            for _ in 0..len.round() as usize {
                t.step(0.0, (pitch, 0.0, half), limits);
                out.push(t.sample(0.0, Feature::Plain));
            }
        }
        Piece::Turn { angle, radius, pitch } => {
            // Round at 1/radius in the middle, the turning (and the bank
            // with it) coming in and going out evenly either side, as long
            // as it takes the bank to come in: a clothoid, as real roads
            // are laid, so there's no sudden swerve going in or out.
            let bank = banking * (30.0 / radius).min(1.0);
            let ease = limits.turn_in.max(bank / BANK_RATE).min(angle.abs() * radius);
            let n = (angle.abs() * radius + ease).round().max(2.0) as usize;
            let shape: Vec<f32> = (0..n).map(|k| ((k as f32 + 0.5) / ease).min((n as f32 - k as f32 - 0.5) / ease).min(1.0)).collect();
            let sum: f32 = shape.iter().sum();
            for f in shape {
                let turn = angle * f / sum;
                t.step(turn, (pitch, angle.signum() * bank * f, half), limits);
                out.push(t.sample(turn, Feature::Plain));
            }
        }
        Piece::Finish => settle(t, &mut out, 30, limits.quicker(1.5), Feature::Plain),
        Piece::Jump => {
            // Line up, level.
            settle(t, &mut out, RUN_UP as usize, limits.quicker(1.3), Feature::RunUp);
            // The kicker, curving up to its angle and straight at the lip.
            let kick = s.kick.to_radians();
            let from = t.pitch;
            for k in 0..KICKER as usize {
                let f = ((k + 1) as f32 / (KICKER * 0.75)).min(1.0);
                t.pitch = from + (kick - from) * f * f * (3.0 - 2.0 * f);
                t.go(0.0, 0.0, half);
                out.push(t.sample(0.0, if k + 2 >= KICKER as usize { Feature::Kicker } else { Feature::RunUp }));
            }
            t.climb = 0.0;
            // Over the gap, as a car leaving it at the jump speed flies.
            let v = s.jump_speed.max(5.0);
            let (along, lift) = (v * t.pitch.cos(), v * t.pitch.sin());
            let time = s.gap / along;
            let flat = Vec3::new(-t.yaw.sin(), 0.0, -t.yaw.cos());
            let drop = lift * time - 0.5 * G * time * time;
            let mut gap = t.sample(0.0, Feature::Kicker);
            gap.road = false;
            out.push(gap);
            t.pos += flat * s.gap + Vec3::Y * drop;
            t.pitch = ((lift - G * time) / along).atan();
            // The landing: along the way it'd come down, flattening out.
            let from = t.pitch;
            for k in 0..LANDING as usize {
                let f = (k + 1) as f32 / LANDING;
                t.pitch = from * (1.0 - f) * (1.0 - f);
                t.pos += t.rot() * Vec3::NEG_Z;
                out.push(t.sample(0.0, Feature::Landing));
            }
        }
        Piece::Loop => {
            settle(t, &mut out, RUN_UP as usize, limits.quicker(1.3), Feature::RunUp);
            let r = s.loop_radius.max(4.0);
            let n = (TAU * r).round() as usize;
            // Over the loop, sideways by the road's width and a gap.
            let shift = 2.0 * t.half + 2.0 * Barrier::Walls.height() + 6.0;
            let side = Quat::from_rotation_y(t.yaw) * Vec3::X;
            for k in 0..n {
                let f = (k + 1) as f32 / n as f32;
                t.pitch = TAU * f;
                // (Eased in and out sideways, so it doesn't kink.)
                let ease = |f: f32| f * f * (3.0 - 2.0 * f);
                t.pos += t.rot() * Vec3::NEG_Z * (TAU * r / n as f32) + side * (shift * (ease(f) - ease(k as f32 / n as f32)));
                out.push(t.sample(0.0, Feature::Loop));
            }
            (t.pitch, t.climb) = (0.0, 0.0);
            for _ in 0..20 {
                t.step(0.0, (0.0, 0.0, half), limits);
                out.push(t.sample(0.0, Feature::RunUp));
            }
        }
    }
    out
}

/// Whether `new` runs into the road already laid (but its last stretch,
/// which it carries on from).
fn clashes(laid: &[Sample], new: &[Sample]) -> bool {
    let old = laid.len().saturating_sub(80);
    new.iter().step_by(2).any(|n| {
        laid[..old].iter().step_by(2).any(|o| {
            let d = n.pos - o.pos;
            let reach = n.half + o.half + 2.0 * Barrier::Walls.height() + 3.0;
            d.x * d.x + d.z * d.z < reach * reach && d.y.abs() < CLEARANCE
        })
    })
}

pub fn generate(s: &CourseSettings, seed: u64) -> Result<World, String> {
    let mut rng = Rng::new(seed ^ 0xC0_75E);
    let half = s.width.clamp(4.0, 40.0) * 0.5;
    let hills = s.hills.clamp(0.0, 40.0).to_radians();
    let start = Vec3::new(0.0, ALTITUDE, 0.0);
    let mut t = Turtle::at(start, half);
    let mut laid: Vec<Sample> = vec![t.sample(0.0, Feature::Plain)];
    let length = s.length.clamp(200.0, 20_000.0);
    // Where along the way the jumps and loops go: spread out evenly.
    let mut features: Vec<(f32, Piece)> = Vec::new();
    for k in 0..s.jumps {
        features.push((length * (k as f32 + 0.6) / (s.jumps as f32 + 0.5), Piece::Jump));
    }
    for k in 0..s.loops {
        features.push((length * (k as f32 + 0.35) / (s.loops as f32 + 0.3), Piece::Loop));
    }
    features.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut jumps, mut loops, mut gone, mut thrown) = (0, 0, 0.0, 0);
    // The slope being made for, and how far it's been held: a new one is
    // picked only once it's been got to and kept a while, so the road
    // rises and falls in whole hills rather than wavering.
    let (mut aim, mut held) = (0.0f32, 0.0f32);
    while gone < length {
        // The next piece: a jump or a loop when it's their turn, else a
        // straight or a turn, rising or falling (back towards the way
        // down the settings have it, if it's strayed).
        let due = features.first().filter(|(at, _)| gone >= *at).map(|(_, p)| *p);
        let mut placed = false;
        for attempt in 0..12 {
            let line = start.y - s.descent * gone / 1000.0;
            let stray = ((t.pos.y - line) / 40.0).clamp(-1.0, 1.0);
            let fresh = (rand(&mut rng, -1.0, 1.0) - stray * 0.8).clamp(-1.0, 1.0) * hills - (s.descent / 1000.0).atan().min(hills);
            let kept = attempt == 0 && ((t.pitch - aim).abs() > 0.01 || held < HILL_HOLD);
            let pitch = if kept { aim } else { fresh };
            let width = half * (1.0 - s.narrowing.clamp(0.0, 0.8) * rand(&mut rng, 0.0, 1.0));
            let piece = match due {
                Some(p) if attempt < 8 => p,
                _ if rng.chance(s.curves.clamp(0.0, 1.0)) => {
                    let radius = (150.0 - 130.0 * s.sharpness.clamp(0.0, 1.0)) * rand(&mut rng, 0.75, 1.3);
                    let radius = radius.max(half * 1.5 + 4.0);
                    let angle = rand(&mut rng, 0.5, 2.6) * if rng.chance(0.5) { 1.0 } else { -1.0 };
                    Piece::Turn { angle, radius, pitch }
                }
                // (Climbing out of trouble when nothing else fits.)
                _ if attempt >= 9 => Piece::Straight { len: 40.0, pitch: hills.max(0.12) * if attempt % 2 == 0 { 1.0 } else { -1.0 } },
                _ => Piece::Straight { len: rand(&mut rng, 25.0, 110.0), pitch },
            };
            let mut next = t;
            let samples = lay(&mut next, piece, s, width);
            if clashes(&laid, &samples) {
                continue;
            }
            match piece {
                Piece::Jump => jumps += 1,
                Piece::Loop => loops += 1,
                _ => {}
            }
            if matches!(piece, Piece::Jump | Piece::Loop) {
                features.remove(0);
            }
            gone += samples.len() as f32;
            if pitch == aim {
                held += if (next.pitch - aim).abs() < 0.01 { samples.len() as f32 } else { 0.0 };
            } else {
                (aim, held) = (pitch, 0.0);
            }
            laid.extend(samples);
            t = next;
            placed = true;
            break;
        }
        if !placed {
            // Nowhere to go from here: skip what was due, or stop.
            if due.is_some() {
                features.remove(0);
                continue;
            }
            thrown += 1;
            if thrown > 3 {
                break;
            }
        }
    }
    let last = lay(&mut t, Piece::Finish, s, half);
    laid.extend(last);

    let mut b = Builder::default();
    let tar = srgb(0.2, 0.2, 0.23);
    let under = srgb(0.36, 0.36, 0.4);
    let white = srgb(0.93, 0.93, 0.9);
    let red = srgb(0.82, 0.16, 0.14);
    let barrier = s.barrier;
    let thick = s.thickness.clamp(0.2, 6.0);
    let rail_color = match barrier {
        Barrier::Walls => srgb(0.72, 0.74, 0.78),
        _ => srgb(0.85, 0.85, 0.82),
    };
    road(&mut b, &laid, (thick, barrier), (tar, under, white, red, rail_color));

    // The pads: the start behind the road's beginning, the finish beyond
    // its end, each a slab railed round but where the road meets it.
    let pad_color = srgb(0.5, 0.5, 0.54);
    let first = laid[0];
    let start_mid = first.pos + Vec3::Z * (START_PAD.1 * 0.5);
    pad(&mut b, start_mid, Quat::IDENTITY, (START_PAD.0 * 0.5, START_PAD.1 * 0.5), thick, first.half, pad_color, barrier);
    let end = *laid.last().expect("road");
    let flat = Vec3::new(end.forward().x, 0.0, end.forward().z).normalize_or(Vec3::NEG_Z);
    let end_rot = Quat::from_rotation_y((-flat.x).atan2(-flat.z));
    let finish_mid = end.pos + flat * (FINISH_PAD * 0.5);
    pad(&mut b, finish_mid, end_rot * Quat::from_rotation_y(PI), (FINISH_PAD * 0.5, FINISH_PAD * 0.5), thick, end.half, pad_color, barrier);

    // Arches over the road now and then (and over the finish line); blocks
    // lying in it.
    let mut arches = 0;
    if s.arches {
        let mut since = 0.0;
        for (k, smp) in laid.iter().enumerate() {
            since += 1.0;
            let level = smp.up().y > 0.97 && smp.turn.abs() < 0.004;
            if since > 220.0 && smp.road && smp.feature == Feature::Plain && level && k + 60 < laid.len() {
                arch(&mut b, smp, srgb(0.95, 0.55, 0.12), thick);
                arches += 1;
                since = 0.0;
            }
        }
        arch(&mut b, &end, srgb(0.95, 0.95, 0.95), thick);
    }
    let mut blocks = 0;
    let wanted = (s.obstacles.clamp(0.0, 1.0) * length / 40.0).round() as usize;
    for _ in 0..wanted * 4 {
        if blocks >= wanted {
            break;
        }
        let k = 60 + rng.below(laid.len().saturating_sub(120).max(1));
        let Some(smp) = laid.get(k) else { continue };
        let calm = laid[k.saturating_sub(25)..(k + 25).min(laid.len())].iter().all(|q| q.road && q.feature == Feature::Plain);
        if !calm || smp.up().y < 0.9 {
            continue;
        }
        let size = rand(&mut rng, 0.7, 1.4);
        let across = rand(&mut rng, -1.0, 1.0) * (smp.half - size - 0.5).max(0.0);
        let c = smp.pos + smp.right() * across + smp.up() * size;
        let color = vary(srgb(0.9, 0.62, 0.18), &mut rng, 0.15);
        b.obox(Mat::Planks, c, smp.right() * size, smp.up() * size, smp.forward() * size, color, true);
        blocks += 1;
    }

    // A sea far below, to see how high up it all is.
    let (lo, hi) = b.solid_bounds();
    if s.sea {
        let y = lo.y - 120.0;
        let (a, c) = (lo - Vec3::splat(3000.0), hi + Vec3::splat(3000.0));
        let pts = [Vec3::new(a.x, y, a.z), Vec3::new(c.x, y, a.z), Vec3::new(c.x, y, c.z), Vec3::new(a.x, y, c.z)];
        b.poly(Mat::Water, &pts, Vec3::Y, srgb(0.2, 0.45, 0.6), Uv::World, false);
    }

    // The route: the start pad, a node every so often along the road
    // (where it's the right way up: not round a loop), across each gap by
    // a jump, the finish pad.
    let mut nav = NavGraph::default();
    let start_node = nav.add_node(start_mid);
    let mut prev = start_node;
    let mut via: Vec<Vec3> = Vec::new();
    let mut since = 0;
    let mut over_gap = false;
    for smp in &laid {
        since += 1;
        if !smp.road {
            // Over the gap: from the node at the kicker's lip to the next.
            let lip = nav.add_node(smp.pos);
            nav.add_edge(prev, lip, std::mem::take(&mut via));
            prev = lip;
            over_gap = true;
            continue;
        }
        if smp.up().y > 0.8 && (since >= 25 || over_gap) {
            let node = nav.add_node(smp.pos);
            if over_gap {
                nav.add_jumps(prev, node, std::mem::take(&mut via));
            } else {
                nav.add_edge(prev, node, std::mem::take(&mut via));
            }
            (prev, since, over_gap) = (node, 0, false);
        } else if since % 5 == 0 && !over_gap {
            via.push(smp.pos);
        }
    }
    let goal = nav.add_node(finish_mid);
    nav.add_edge(prev, goal, via);

    let summary = format!("{:.0} m of road", laid.len());
    let details = format!(
        "{:.0} m from the start pad to the finish · {} · {} · {} · {}",
        laid.len(),
        plural(jumps, "jump", "jumps"),
        plural(loops, "loop", "loops"),
        plural(arches, "arch", "arches"),
        plural(blocks, "block", "blocks"),
    );
    Ok(finish(b, nav, start_node, Some(goal), summary, details))
}

/// The road along `laid`: its surface (asphalt, lines along the edges and
/// down the middle, kerbs striped round the turns), its sides and
/// underside, and the barriers along it.
fn road(b: &mut Builder, laid: &[Sample], (thick, barrier): (f32, Barrier), (tar, under, white, red, rail): (LinearRgba, LinearRgba, LinearRgba, LinearRgba, LinearRgba)) {
    let tri = |b: &mut Builder, mat: Mat, p: [Vec3; 3], want: Vec3, color: LinearRgba, solid: bool| b.poly(mat, &p, want, color, Uv::World, solid);
    let quad = |b: &mut Builder, mat: Mat, q: [Vec3; 4], want: Vec3, color: LinearRgba, solid: bool| {
        tri(b, mat, [q[0], q[1], q[2]], want, color, solid);
        tri(b, mat, [q[0], q[2], q[3]], want, color, solid);
    };
    let height = barrier.height();
    let wall = if barrier == Barrier::Kerbs { 0.5 } else { 0.35 };
    let mut gone = 0.0f32;
    for w in laid.windows(2) {
        let (a, c) = (w[0], w[1]);
        if !a.road || !c.road {
            continue;
        }
        gone += a.pos.distance(c.pos);
        let up = (a.up() + c.up()).normalize_or(Vec3::Y);
        let edge = |s: &Sample, side: f32, inset: f32| s.pos + s.right() * ((s.half - inset) * side);
        let (al, ar, cl, cr) = (edge(&a, -1.0, 0.0), edge(&a, 1.0, 0.0), edge(&c, -1.0, 0.0), edge(&c, 1.0, 0.0));
        quad(b, Mat::Plain, [al, ar, cr, cl], up, tar, true);
        let (da, dc) = (a.up() * thick, c.up() * thick);
        quad(b, Mat::Plain, [al - da, ar - da, cr - dc, cl - dc], -up, scale(under, 0.7), true);
        for side in [-1.0f32, 1.0] {
            let (p, q) = (edge(&a, side, 0.0), edge(&c, side, 0.0));
            let out = (a.right() + c.right()) * side;
            quad(b, Mat::Plain, [p, q, q - dc, p - da], out, under, true);
            // Kerbs round the turns, striped; else a line in from the edge.
            let lift = |s: &Sample| s.up() * 0.02;
            let turning = a.turn.abs() > 1.0 / 90.0 || c.turn.abs() > 1.0 / 90.0;
            let (w0, w1, color) = if turning {
                (0.0, 0.9, if (gone / 2.5) as i32 % 2 == 0 { red } else { white })
            } else {
                (0.5, 0.65, white)
            };
            let band = [edge(&a, side, w0) + lift(&a), edge(&a, side, w1) + lift(&a), edge(&c, side, w1) + lift(&c), edge(&c, side, w0) + lift(&c)];
            quad(b, Mat::Plain, band, up, color, false);
            // The barrier: up from the edge, its inner face, top and outer.
            if height > 0.0 {
                let (ha, hc) = (a.up() * height, c.up() * height);
                let (oa, oc) = (a.right() * (side * wall), c.right() * (side * wall));
                let color = if barrier == Barrier::Kerbs && (gone / 2.5) as i32 % 2 == 1 { red } else { rail };
                quad(b, Mat::Plain, [p, q, q + hc, p + ha], -out, scale(color, 0.9), true);
                quad(b, Mat::Plain, [p + ha, q + hc, q + hc + oc, p + ha + oa], up, color, true);
                quad(b, Mat::Plain, [p + oa - da, q + oc - dc, q + oc + hc, p + oa + ha], out, scale(color, 0.8), true);
                quad(b, Mat::Plain, [p - da, q - dc, q + oc - dc, p + oa - da], -up, scale(color, 0.6), true);
            }
        }
        // Dashes down the middle.
        if (gone / 4.0) as i32 % 2 == 0 {
            let mid = |s: &Sample, o: f32| s.pos + s.right() * o + s.up() * 0.02;
            quad(b, Mat::Plain, [mid(&a, -0.1), mid(&a, 0.1), mid(&c, 0.1), mid(&c, -0.1)], up, white, false);
        }
    }
    // The ends of each stretch of road (at the pads, and either side of a
    // gap): closed off, the barriers along it too (else their ends are open,
    // and seen into from the pads).
    for (k, s) in laid.iter().enumerate() {
        let before = k == 0 || !laid[k - 1].road;
        let after = k + 1 == laid.len() || !laid[k + 1].road;
        if !s.road || !(before || after) {
            continue;
        }
        let (l, r, d) = (s.pos - s.right() * s.half, s.pos + s.right() * s.half, s.up() * thick);
        let out = if before { -s.forward() } else { s.forward() };
        b.poly(Mat::Plain, &[l, r, r - d, l - d], out, under, Uv::World, true);
        if height > 0.0 {
            let h = s.up() * height;
            for (p, side) in [(l, -1.0f32), (r, 1.0)] {
                let o = s.right() * (side * wall);
                b.poly(Mat::Plain, &[p - d, p + o - d, p + o + h, p + h], out, scale(rail, 0.85), Uv::World, true);
            }
        }
    }
}

/// A pad: a slab centred `mid` (its top), turned by `rot`, `half` across
/// (x) and deep (z); railed round but for an opening `gap` wide either
/// side of the middle of its -z side, where the road meets it.
#[allow(clippy::too_many_arguments)]
fn pad(b: &mut Builder, mid: Vec3, rot: Quat, half: (f32, f32), thick: f32, gap: f32, color: LinearRgba, barrier: Barrier) {
    let (x, y, z) = (rot * Vec3::X, Vec3::Y, rot * Vec3::Z);
    b.obox(Mat::Stone, mid - y * (thick * 0.5), x * half.0, y * (thick * 0.5), z * half.1, color, true);
    let height = barrier.height().max(0.6);
    let rail = scale(color, 1.2);
    let wall = 0.4;
    // Back and sides whole, the front either side of the opening.
    b.obox(Mat::Plain, mid + z * (half.1 - wall * 0.5) + y * (height * 0.5), x * half.0, y * (height * 0.5), z * (wall * 0.5), rail, true);
    for s in [-1.0f32, 1.0] {
        b.obox(Mat::Plain, mid + x * (s * (half.0 - wall * 0.5)) + y * (height * 0.5), x * (wall * 0.5), y * (height * 0.5), z * (half.1 - wall), rail, true);
        let open = gap + 0.6;
        let len = (half.0 - wall - open) * 0.5;
        if len > 0.1 {
            let c = mid - z * (half.1 - wall * 0.5) + x * (s * (open + len)) + y * (height * 0.5);
            b.obox(Mat::Plain, c, x * len, y * (height * 0.5), z * (wall * 0.5), rail, true);
        }
    }
}

/// An arch over the road at `s`: a post either side and a beam over.
fn arch(b: &mut Builder, s: &Sample, color: LinearRgba, thick: f32) {
    let (right, up, fwd) = (s.right(), s.up(), s.forward());
    let span = s.half + 1.2;
    let high = 7.5;
    for side in [-1.0f32, 1.0] {
        let foot = s.pos + right * (span * side) - up * thick;
        b.obox(Mat::Plain, foot + up * ((high + thick) * 0.5), right * 0.4, up * ((high + thick) * 0.5), fwd * 0.4, color, true);
    }
    b.obox(Mat::Plain, s.pos + up * (high - 0.6), right * (span + 0.4), up * 0.6, fwd * 0.3, scale(color, 0.9), true);
    // A checked band along the beam's face.
    for k in 0..((span * 2.0) as i32) {
        if k % 2 == 0 {
            let c = s.pos + right * (-span + 0.5 + k as f32) + up * (high - 0.6) - fwd * 0.31;
            b.obox(Mat::Plain, c, right * 0.5, up * 0.3, fwd * 0.01, srgb(0.1, 0.1, 0.12), false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn courses_run_from_pad_to_pad_without_running_into_themselves() {
        for (seed, loops, jumps) in [(1, 0, 3), (2, 2, 2), (3, 1, 5)] {
            let s = CourseSettings { length: 1500.0, loops, jumps, ..CourseSettings::default() };
            let w = generate(&s, seed).expect("course");
            assert!(w.route > 1000.0, "seed {seed}: only {} m", w.route);
            // Jumps are crossed by jumping.
            let gaps = w.nav.edges.iter().filter(|e| e.jumps).count();
            assert!(gaps >= jumps as usize / 2, "seed {seed}: {gaps} gaps ({})", w.details);
        }
    }

    #[test]
    fn the_barriers_are_closed_where_the_road_meets_the_start_pad() {
        // Along the inside of each barrier (rails, or walls) from the pad
        // towards the road: its end is in the way, not open.
        for barrier in [Barrier::Rails, Barrier::Walls] {
            let s = CourseSettings { barrier, ..CourseSettings::default() };
            let w = generate(&s, 1).expect("course");
            let mut world = crate::collision::CollisionWorld::new(w.collision.clone(), w.cell);
            let half = s.width * 0.5;
            for side in [-1.0f32, 1.0] {
                let x = side * (half + 0.17);
                let (from, to) = (Vec3::new(x, ALTITUDE + 0.5, 3.0), Vec3::new(x, ALTITUDE + 0.5, -3.0));
                let hit = world.ray(from, to).map(|h| from.lerp(to, h.t));
                assert!(hit.is_some_and(|p| p.z.abs() < 0.05), "{barrier:?} side {side}: the ray went to {hit:?}");
            }
        }
    }

    #[test]
    fn turns_and_hills_ease_in_and_out_even_when_steep_and_sharp() {
        let s = CourseSettings { hills: 35.0, sharpness: 0.9, curves: 0.9, banking: 45.0, length: 3000.0, jumps: 0, ..CourseSettings::default() };
        let limits = Limits::new(&s);
        for seed in 1..4 {
            let mut t = Turtle::at(Vec3::ZERO, 7.0);
            let mut laid = vec![t.sample(0.0, Feature::Plain)];
            let mut rng = Rng::new(seed);
            for _ in 0..40 {
                let pitch = rand(&mut rng, -1.0, 1.0) * s.hills.to_radians();
                let piece = if rng.chance(0.6) {
                    Piece::Turn { angle: rand(&mut rng, 0.5, 2.6) * if rng.chance(0.5) { 1.0 } else { -1.0 }, radius: rand(&mut rng, 14.0, 40.0), pitch }
                } else {
                    Piece::Straight { len: rand(&mut rng, 25.0, 110.0), pitch }
                };
                laid.extend(lay(&mut t, piece, &s, 7.0));
            }
            let euler = |q: &Sample| q.rot.to_euler(EulerRot::YXZ);
            let (mut worst_turn, mut worst_climb, mut worst_bank) = (0.0f32, 0.0f32, 0.0f32);
            for w in laid.windows(3) {
                let (a, b, c) = (euler(&w[0]), euler(&w[1]), euler(&w[2]));
                worst_turn = worst_turn.max((w[2].turn - w[1].turn).abs());
                worst_climb = worst_climb.max(((c.1 - b.1) - (b.1 - a.1)).abs());
                worst_bank = worst_bank.max((c.2 - b.2).abs());
            }
            // The turning builds up over the turn's way in (no sudden
            // swerve), the slope's rate of change likewise, the bank no
            // faster than it may.
            assert!(worst_turn < 0.008, "seed {seed}: turning jumps by {worst_turn} rad/m in a metre");
            assert!(worst_climb <= limits.ease * 3.0, "seed {seed}: the slope's rate jumps by {worst_climb} ({:?})", limits);
            assert!(worst_bank <= BANK_RATE + 1e-4, "seed {seed}: the bank jumps by {worst_bank}");
        }
    }

    #[test]
    fn a_car_at_the_jump_speed_lands_on_the_landing() {
        let s = CourseSettings::default();
        let mut t = Turtle::at(Vec3::ZERO, 6.0);
        let samples = lay(&mut t, Piece::Jump, &s, 6.0);
        let lip = samples.iter().position(|p| !p.road).expect("a gap");
        let (from, dir) = (samples[lip].pos, samples[lip].forward());
        // Fly from the lip at the jump speed (and a little faster): it
        // comes down onto the landing, not short of it nor past its end.
        for speed in [s.jump_speed, s.jump_speed * 1.3] {
            let (mut p, mut v) = (from, dir * speed);
            let mut landed = None;
            for _ in 0..400 {
                v.y -= G / 120.0;
                p += v / 120.0;
                let under = samples[lip + 1..].iter().min_by(|a, b| {
                    let d = |q: &Sample| Vec3::new(q.pos.x - p.x, 0.0, q.pos.z - p.z).length();
                    d(a).total_cmp(&d(b))
                });
                if let Some(q) = under
                    && p.y <= q.pos.y
                {
                    landed = Some(q.pos.distance(from));
                    break;
                }
            }
            let at = landed.expect("it lands");
            assert!(at > s.gap * 0.9 && at < s.gap + LANDING, "at {speed} m/s it lands {at} m on");
        }
    }
}
