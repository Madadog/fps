//! Vehicles: a motorcycle, a sedan, a jeep and a helicopter. Some are
//! parked near the start of open-air worlds, and the spawn menu puts down
//! more. E gets in (near one) and out.
//!
//! The ones on wheels find the ground with a ray down from each wheel and
//! settle onto it, tilting with it; off it, they keep turning as they were
//! (knocks set them turning too). One left on its roof or side stays there
//! until E (near it, or in it) turns it back over. An engine drives them through a gearbox: it pulls hardest in the
//! low gears and in the middle of its revs, and changes up and down by
//! itself (or with Z and X, if the settings say so); braking, then
//! reversing, goes the other way. The tyres only hold so much: asked for
//! more (pulling away hard, landing sideways, the handbrake on, a slope too
//! steep) they spin or slide. The steering turns it about the rear axle,
//! less sharply the faster it goes, as the settings say ([`Handling`]); or,
//! as they may also say, it steers itself the way the camera looks. Slopes pull them down unless they're
//! stopped with the brakes on, and they leave ramps flying. Water drags at
//! them and, deep enough, drowns the engine. The motorcycle leans into its
//! turns. The helicopter's rotor spins up when someone's in it and lifts
//! it, then it climbs and sinks, turns, flies forwards and back, tilting
//! into it; empty, it winds down and drops.
//!
//! Each feels the world with a few spheres along its body, pushed out of
//! walls like the player is, in short steps so it can't pass through thin
//! ones; a glancing knock turns it along what it hit. Empty, a vehicle is
//! solid: its boxes join the world's moving boxes, to stand on, push against
//! and shoot at. Driving one into creatures hurts them (a spinning rotor
//! does too); into cubes and other vehicles, shoves them, each giving way
//! by its weight; into a wall, fast, hurts whoever's driving.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use crate::collision::{CollisionWorld, Contact, Form, Obb, closest_segment_box, depenetrate};
use crate::combat::{self, Combat};
use crate::props::{Props, PhysicsSet};
use crate::effects::{Burst, Effects, Struck};
use crate::enemies::{Creature, CreatureAssets, Hitbox, Who};
use crate::maze::Rng;
use crate::models::{Shape, srgb};
use crate::physics;
use crate::player::{EYE, GRAVITY, HALF, MoveMode, Player, PlayerSet, RADIUS, Seat};
use crate::sfx::{Sfx, Sound};
use crate::{CurrentWorld, GameState, Level, MazeEntity, PlayerSettings};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Motorcycle,
    Sedan,
    Jeep,
    Helicopter,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Motorcycle, Kind::Sedan, Kind::Jeep, Kind::Helicopter];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Motorcycle => "Motorcycle",
            Kind::Sedan => "Sedan",
            Kind::Jeep => "Jeep",
            Kind::Helicopter => "Helicopter",
        }
    }

    pub(crate) fn spec(self) -> &'static Spec {
        match self {
            Kind::Motorcycle => &MOTORCYCLE,
            Kind::Sedan => &SEDAN,
            Kind::Jeep => &JEEP,
            Kind::Helicopter => &HELICOPTER,
        }
    }
}

/// How a kind of vehicle is built and handles. In its own frame: -z ahead,
/// +x to the right, the origin on the ground under its middle.
pub struct Spec {
    /// What's solid of it: boxes (middle, half size).
    pub boxes: &'static [(Vec3, Vec3)],
    /// The spheres it feels the world with (middle, radius), clear of the
    /// ground when its wheels are on it.
    feel: &'static [(Vec3, f32)],
    /// Where the wheels touch the ground (x, z), the front ones first, and
    /// how big they are.
    wheels: &'static [(f32, f32)],
    wheel: (f32, f32),
    /// Top speed ahead and back (m/s); how hard it pulls away in first
    /// gear, and brakes (m/s²).
    top: f32,
    reverse: f32,
    accel: f32,
    brake: f32,
    /// How fast it goes at the red line in each gear (m/s), first gear
    /// first (none: no gearbox); how long a change takes (s); and how much
    /// of its weight is on the wheels the engine turns (what it can pull
    /// away and climb with before they spin).
    pub gears: &'static [f32],
    shift: f32,
    drive: f32,
    /// How quickly sideways sliding stops (1/s), and the sharpest steer.
    grip: f32,
    steer: f32,
    /// Where the driver's hips and eyes are; where their hands (left,
    /// right) and feet go; how far they lean back (forward, below 0); how
    /// high above it the camera turns about in third person, and how far
    /// behind.
    pub(crate) hips: Vec3,
    pub(crate) eye: Vec3,
    pub(crate) grips: [Vec3; 2],
    pub(crate) feet: [Vec3; 2],
    pub(crate) lean: f32,
    camera: (f32, f32),
    /// Leans into its turns (the motorcycle).
    leans: bool,
    /// How hard it hits what it runs into.
    weight: f32,
}

impl Spec {
    /// Its middle, which it turns about in the air.
    fn middle(&self) -> Vec3 {
        self.boxes[0].0
    }

    /// `I⁻¹ v` in its own frame, for a unit mass spread through its first
    /// box: how fast a knock turns it.
    fn inv_inertia(&self, v: Vec3) -> Vec3 {
        let h = self.boxes[0].1;
        let h2 = h * h;
        v / (Vec3::new(h2.y + h2.z, h2.x + h2.z, h2.x + h2.y) / 3.0)
    }

    /// How heavy it is (kg).
    pub fn mass(&self) -> f32 {
        self.weight * 1000.0
    }

    /// How hard the engine pulls in `gear` (1 up) at full revs' worth of
    /// pull (m/s²): as first gear does, less by how much taller the gear is.
    fn pull(&self, gear: usize) -> f32 {
        self.accel * self.gears[0] / self.gears[gear - 1]
    }

    /// How hard the air holds it back, per (m/s)²: what leaves it at its
    /// top speed flat out in top gear.
    fn drag(&self) -> f32 {
        let n = self.gears.len();
        (self.pull(n) * torque(self.top / self.gears[n - 1], 1.0) - ROLLING).max(0.0) / (self.top * self.top)
    }
}

/// How hard an engine pulls at `rev` (a share of its red line, which is at
/// `limit`), as a share of its most: over half from idle, the most at 60%,
/// tailing off towards the red line, and cut there.
fn torque(rev: f32, limit: f32) -> f32 {
    let curve = 1.0 - 0.45 * ((rev.min(1.0) - 0.6) / 0.6).powi(2);
    curve * ((limit - rev) / 0.04).clamp(0.0, 1.0)
}

const MOTORCYCLE: Spec = Spec {
    boxes: &[(Vec3::new(0.0, 0.72, 0.0), Vec3::new(0.25, 0.4, 1.0))],
    feel: &[(Vec3::new(0.0, 0.72, -0.55), 0.4), (Vec3::new(0.0, 0.72, 0.55), 0.4)],
    wheels: &[(0.0, -0.72), (0.0, 0.72)],
    wheel: (0.33, 0.13),
    top: 32.0,
    reverse: 3.0,
    accel: 16.0,
    brake: 15.0,
    gears: &[12.0, 17.0, 22.0, 27.0, 32.0, 37.0],
    shift: 0.12,
    drive: 0.85,
    grip: 9.0,
    steer: 0.55,
    hips: Vec3::new(0.0, 0.95, 0.22),
    eye: Vec3::new(0.0, 1.61, -0.23),
    grips: [Vec3::new(-0.3, 1.16, -0.42), Vec3::new(0.3, 1.16, -0.42)],
    feet: [Vec3::new(-0.22, 0.46, 0.02), Vec3::new(0.22, 0.46, 0.02)],
    lean: -0.5,
    camera: (1.6, 4.0),
    leans: true,
    weight: 0.6,
};

const SEDAN: Spec = Spec {
    boxes: &[(Vec3::new(0.0, 0.62, 0.0), Vec3::new(0.9, 0.4, 2.3)), (Vec3::new(0.0, 1.4, 0.25), Vec3::new(0.78, 0.38, 1.05))],
    feel: &[
        (Vec3::new(-0.32, 0.9, -1.65), 0.58),
        (Vec3::new(0.32, 0.9, -1.65), 0.58),
        (Vec3::new(-0.32, 0.9, -0.55), 0.58),
        (Vec3::new(0.32, 0.9, -0.55), 0.58),
        (Vec3::new(-0.32, 0.9, 0.55), 0.58),
        (Vec3::new(0.32, 0.9, 0.55), 0.58),
        (Vec3::new(-0.32, 0.9, 1.65), 0.58),
        (Vec3::new(0.32, 0.9, 1.65), 0.58),
    ],
    wheels: &[(-0.78, -1.38), (0.78, -1.38), (-0.78, 1.38), (0.78, 1.38)],
    wheel: (0.34, 0.22),
    top: 34.0,
    reverse: 7.0,
    accel: 12.0,
    brake: 13.0,
    gears: &[12.0, 19.0, 26.0, 32.0, 38.0],
    shift: 0.22,
    drive: 0.5,
    grip: 7.0,
    steer: 0.6,
    hips: Vec3::new(-0.38, 0.64, 0.25),
    eye: Vec3::new(-0.38, 1.38, 0.16),
    grips: [Vec3::new(-0.54, 1.08, -0.21), Vec3::new(-0.22, 1.08, -0.21)],
    feet: [Vec3::new(-0.48, 0.47, -0.36), Vec3::new(-0.28, 0.47, -0.36)],
    lean: 0.25,
    camera: (1.9, 6.0),
    leans: false,
    weight: 1.0,
};

const JEEP: Spec = Spec {
    boxes: &[(Vec3::new(0.0, 0.98, 0.0), Vec3::new(0.95, 0.42, 2.05))],
    feel: &[
        (Vec3::new(-0.33, 1.15, -1.45), 0.6),
        (Vec3::new(0.33, 1.15, -1.45), 0.6),
        (Vec3::new(-0.33, 1.15, -0.48), 0.6),
        (Vec3::new(0.33, 1.15, -0.48), 0.6),
        (Vec3::new(-0.33, 1.15, 0.48), 0.6),
        (Vec3::new(0.33, 1.15, 0.48), 0.6),
        (Vec3::new(-0.33, 1.15, 1.45), 0.6),
        (Vec3::new(0.33, 1.15, 1.45), 0.6),
    ],
    wheels: &[(-0.88, -1.35), (0.88, -1.35), (-0.88, 1.35), (0.88, 1.35)],
    wheel: (0.45, 0.32),
    top: 28.0,
    reverse: 7.0,
    accel: 14.0,
    brake: 13.0,
    gears: &[8.0, 13.0, 19.0, 25.0, 31.0],
    shift: 0.25,
    drive: 1.0,
    grip: 8.0,
    steer: 0.62,
    hips: Vec3::new(-0.42, 0.98, 0.25),
    eye: Vec3::new(-0.42, 1.72, 0.11),
    grips: [Vec3::new(-0.58, 1.42, -0.19), Vec3::new(-0.26, 1.42, -0.19)],
    feet: [Vec3::new(-0.52, 0.73, -0.32), Vec3::new(-0.32, 0.73, -0.32)],
    lean: 0.15,
    camera: (2.2, 6.5),
    leans: false,
    weight: 1.2,
};

const HELICOPTER: Spec = Spec {
    boxes: &[(Vec3::new(0.0, 1.05, -0.4), Vec3::new(0.9, 0.85, 1.6)), (Vec3::new(0.0, 1.4, 3.0), Vec3::new(0.2, 0.3, 2.2))],
    feel: &[
        (Vec3::new(0.0, 1.15, -0.8), 0.9),
        (Vec3::new(0.0, 1.15, 0.4), 0.9),
        (Vec3::new(0.0, 1.35, 2.0), 0.4),
        (Vec3::new(0.0, 1.45, 3.5), 0.4),
        (Vec3::new(0.0, 1.7, 5.0), 0.45),
        // The rotor's reach, fore and aft and to the sides.
        (Vec3::new(0.0, 2.45, -0.1 - ROTOR + 0.6), 0.5),
        (Vec3::new(0.0, 2.45, -0.1 + ROTOR - 0.6), 0.5),
        (Vec3::new(-ROTOR + 0.6, 2.45, -0.1), 0.5),
        (Vec3::new(ROTOR - 0.6, 2.45, -0.1), 0.5),
    ],
    wheels: &[],
    wheel: (0.0, 0.0),
    top: 30.0,
    reverse: 10.0,
    accel: 0.0,
    brake: 0.0,
    gears: &[],
    shift: 0.0,
    drive: 0.0,
    grip: 0.0,
    steer: 0.0,
    hips: Vec3::new(-0.25, 0.8, -0.45),
    eye: Vec3::new(-0.25, 1.52, -0.64),
    grips: [Vec3::new(-0.5, 0.82, -0.55), Vec3::new(-0.25, 0.98, -0.78)],
    feet: [Vec3::new(-0.35, 0.54, -0.92), Vec3::new(-0.15, 0.54, -0.92)],
    lean: 0.05,
    camera: (2.6, 11.0),
    leans: false,
    weight: 0.8,
};

/// The helicopter: how fast it climbs (m/s), turns (rad/s), and how far its
/// rotor reaches.
const CLIMB: f32 = 8.0;
const TURN: f32 = 1.4;
pub const ROTOR: f32 = 4.6;
/// What slows it with nothing pressed (m/s²): the wheels' rolling, and the
/// engine turning over, as hard as this in first gear at the red line.
const ROLLING: f32 = 0.4;
const ENGINE_BRAKE: f32 = 3.0;
/// Braking with the handbrake (m/s²), and how much of their hold the tyres
/// keep sideways with it on.
const HANDBRAKE: f32 = 9.0;
const HANDBRAKE_GRIP: f32 = 0.35;
/// The most the tyres hold, as a share of the weight on them: sliding
/// sideways, on a slope with the brakes on, pulling away.
const HOLD: f32 = 0.9;
/// An engine's revs (as shares of the red line): ticking over; slipping
/// the clutch to pull away; where the gearbox changes up; and below which,
/// in the next gear down, it changes down (pulling, and not).
const IDLE: f32 = 0.14;
const CLUTCH: f32 = 0.36;
const CHANGE_UP: f32 = 0.93;
const CHANGE_DOWN: (f32, f32) = (0.7, 0.5);
/// Holding Shift: this much more pull, and revs past the red line.
const BOOST: (f32, f32) = (1.6, 1.2);
/// How quickly water slows it, per metre deep (1/s); how deep the engine
/// starts to choke (m), and over how much more it dies.
const WATER_DRAG: f32 = 1.2;
const FORD: (f32, f32) = (0.5, 0.6);
/// How quickly the turning a knock gave it on the ground dies away (1/s),
/// and the most of it (rad/s).
const SLEW: (f32, f32) = (5.0, 3.0);
/// Running into something at least this fast turns it (m/s).
const KNOCK: f32 = 1.5;
/// Nearly stopped, the wheels' rolling slows it this much more (m/s²),
/// fading out by [`CREEP`].1 m/s: let go, it comes to rest.
const CREEP: (f32, f32) = (1.4, 4.0);
/// The fastest it falls (m/s).
const TERMINAL: f32 = 80.0;
/// Wheels feel for the ground this far up from where they touch it (to get
/// up kerbs) and down (the suspension's droop).
const REACH_UP: f32 = 0.45;
const REACH_DOWN: f32 = 0.35;
/// Going this fast it hurts creatures it hits (m/s).
const HURTS: f32 = 3.0;

/// How the wheeled ones turn (from the settings).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Handling {
    /// The most the tyres pull it sideways round a turn (m/s²): how fast it
    /// can turn at speed.
    pub grip: f32,
    /// At this speed (m/s) the steering turns the wheels half as far as
    /// standing still, a third at twice it.
    pub fade: f32,
    /// How quickly the steering goes from straight to full lock (1/s).
    pub rate: f32,
}

impl Handling {
    pub const DEFAULT: Handling = Handling { grip: 20.0, fade: 20.0, rate: 5.0 };
}

impl Default for Handling {
    fn default() -> Self {
        Handling::DEFAULT
    }
}

/// What the driver asks for: throttle (-1 back to 1 ahead), steering (-1
/// left to 1 right), up or down (-1 to 1, the helicopter).
#[derive(Clone, Copy, Debug, Default)]
pub struct Controls {
    pub throttle: f32,
    pub steer: f32,
    pub lift: f32,
    pub handbrake: bool,
    pub boost: bool,
    /// Changing gear by hand: up (1) or down (-1) now, with the gearbox
    /// left alone otherwise (`manual`).
    pub shift: i8,
    pub manual: bool,
    pub handling: Handling,
}

/// Something it ran into this step: a cube (or other box), where, which way
/// out, and how fast it was going into it.
#[derive(Clone, Copy, Debug)]
pub struct Bump {
    pub body: Option<u32>,
    pub point: Vec3,
    pub normal: Vec3,
    pub speed: f32,
    /// How hard it hit (newton seconds): the box gets as much back.
    pub impulse: f32,
}

#[derive(Clone, Debug)]
pub struct Vehicle {
    pub kind: Kind,
    /// On the ground under its middle (when it's on the ground).
    pub pos: Vec3,
    pub rot: Quat,
    pub vel: Vec3,
    /// How fast it's turning (rad/s, left positive).
    pub turning: f32,
    /// How fast it's turning, every way (rad/s, world axes): kept in the air.
    pub ang: Vec3,
    /// Turning a knock gave it on the ground (rad/s), dying away.
    slew: f32,
    /// Being turned back over (after lying the wrong way up), and whether
    /// something under its body is holding it up.
    flipping: bool,
    propped: bool,
    /// Wheels (at least two) on the ground, or the helicopter on its skids.
    pub grounded: bool,
    /// Steering, eased (-1 to 1); how far the wheels have rolled (rad); how
    /// far each is pushed up from resting (m).
    pub steer: f32,
    pub rolled: f32,
    pub travel: [f32; 4],
    /// The motorcycle leaning into a turn, the helicopter tilting (pitch,
    /// roll), for show.
    pub lean: f32,
    pub tilt: Vec2,
    /// The helicopter's heading, how fast its rotor spins (0 to 1, lifting
    /// it fully at 1), and how far round it's gone.
    yaw: f32,
    pub rotor: f32,
    pub spin: f32,
    /// The gear it's in (1 up; -1: reverse; 0: it has none), how long is
    /// left of changing it, and the engine's revs as a share of its red
    /// line.
    pub gear: i8,
    shifting: f32,
    pub rev: f32,
    /// How fast the tyres are sliding over the ground (m/s): sideways, or
    /// spinning as it pulls away.
    pub slide: f32,
    /// How deep it's in the water (m; 0: out of it).
    pub wet: f32,
    pub bumps: Vec<Bump>,
    scratch: Vec<u32>,
    contacts: Vec<Contact>,
}

/// `a` moved towards `b` by at most `step`.
fn toward(a: f32, b: f32, step: f32) -> f32 {
    a + (b - a).clamp(-step, step)
}

/// A hit's normal, the side facing back along `dir`.
fn facing(n: Vec3, dir: Vec3) -> Vec3 {
    if n.dot(dir) > 0.0 { -n } else { n }
}

impl Vehicle {
    /// Standing at `pos` (on the ground), turned by `rot` (about y).
    pub fn new(kind: Kind, pos: Vec3, rot: Quat) -> Vehicle {
        let ahead = rot * Vec3::NEG_Z;
        Vehicle {
            kind,
            pos,
            rot,
            vel: Vec3::ZERO,
            turning: 0.0,
            ang: Vec3::ZERO,
            slew: 0.0,
            flipping: false,
            propped: false,
            grounded: false,
            steer: 0.0,
            rolled: 0.0,
            travel: [0.0; 4],
            lean: 0.0,
            tilt: Vec2::ZERO,
            yaw: (-ahead.x).atan2(-ahead.z),
            rotor: 0.0,
            spin: 0.0,
            gear: if kind == Kind::Helicopter { 0 } else { 1 },
            shifting: 0.0,
            rev: 0.0,
            slide: 0.0,
            wet: 0.0,
            bumps: Vec::new(),
            scratch: Vec::new(),
            contacts: Vec::new(),
        }
    }

    pub fn spec(&self) -> &'static Spec {
        self.kind.spec()
    }

    /// Its turn as shown: leaning into turns on the motorcycle.
    pub fn shown(&self) -> Quat {
        self.rot * Quat::from_rotation_z(self.lean)
    }

    /// The way it faces, and how fast it goes that way.
    pub fn ahead(&self) -> Vec3 {
        self.rot * Vec3::NEG_Z
    }

    pub fn speed(&self) -> f32 {
        self.vel.dot(self.ahead())
    }

    /// Lying the wrong way up (on its roof or its side), off its wheels and
    /// not going anywhere much: to be turned back over ([`Vehicle::flip`]).
    pub fn overturned(&self) -> bool {
        self.kind != Kind::Helicopter && !self.grounded && (self.rot * Vec3::Y).y < 0.7 && self.vel.length() < 3.0
    }

    /// Turn it back onto its wheels: it lifts clear, turns upright and
    /// drops onto them.
    pub fn flip(&mut self) {
        self.flipping = true;
    }

    pub fn flipping(&self) -> bool {
        self.flipping
    }

    /// The steering that brings it round to face `yaw` (where the camera
    /// looks): its nose towards it, whichever way it's going, easing off as
    /// it comes round.
    pub fn steer_toward(&self, yaw: f32) -> f32 {
        let f = self.ahead();
        let off = (yaw - (-f.x).atan2(-f.z) + PI).rem_euclid(TAU) - PI;
        let way = if self.kind != Kind::Helicopter && self.speed() < -0.5 { -1.0 } else { 1.0 };
        (-(off * 2.5 - self.turning * 0.6) * way).clamp(-1.0, 1.0)
    }

    /// Its solid boxes, moving as it does.
    pub fn boxes(&self) -> impl Iterator<Item = Obb> + '_ {
        let spin = self.rot * Vec3::Y * self.turning;
        self.spec().boxes.iter().map(move |&(c, half)| {
            let pos = self.pos + self.rot * c;
            Obb { pos, rot: self.rot, half, vel: self.vel + spin.cross(pos - self.pos), spin, mass: self.spec().mass(), form: Form::Cuboid }
        })
    }

    /// Where the driver sits and sees from.
    pub fn seat(&self) -> Seat {
        let s = self.spec();
        let rot = self.shown();
        let [l, r] = s.grips.map(|g| g - s.hips);
        let [lf, rf] = s.feet.map(|f| f - s.hips);
        Seat {
            hips: self.pos + rot * s.hips,
            rot,
            reach: [l, r, lf, rf],
            lean: s.lean,
            eye: self.pos + rot * s.eye,
            pivot: self.pos + Vec3::Y * s.camera.0,
            distance: s.camera.1,
        }
    }

    /// One frame: in short steps, so nothing's passed through at speed.
    /// `driven`: someone's in it (the engine runs, the helicopter's rotor
    /// turns).
    pub fn step(&mut self, world: &mut CollisionWorld, c: Controls, driven: bool, dt: f32) {
        self.bumps.clear();
        // Changing gear by hand, once however many steps the frame takes.
        let gears = self.spec().gears.len() as i8;
        if c.manual && c.shift != 0 && self.gear >= 1 {
            let gear = (self.gear + c.shift.signum()).clamp(1, gears.max(1));
            if gear != self.gear {
                (self.gear, self.shifting) = (gear, self.spec().shift);
            }
        }
        let n = ((self.vel.length() * dt / 0.15).ceil() as usize).clamp(1, 12);
        let h = dt / n as f32;
        for _ in 0..n {
            self.wet = (world.water - self.pos.y).max(0.0);
            match self.kind {
                Kind::Helicopter => self.fly(world, c, driven, h),
                _ => self.drive(world, c, driven, h),
            }
            self.collide(world);
        }
    }

    /// The gearbox, left to itself: up a gear near the red line, down one
    /// when the revs would be low in the gear below (sooner when pulling);
    /// reverse to back up, first again to pull away.
    fn change_gear(&mut self, c: Controls, vf: f32, h: f32) {
        let s = self.spec();
        self.shifting = (self.shifting - h).max(0.0);
        if c.throttle < 0.0 && vf < 0.3 {
            self.gear = -1;
            return;
        }
        if self.gear < 1 {
            if vf < -0.3 {
                return;
            }
            self.gear = 1;
        }
        if c.manual || self.shifting > 0.0 {
            return;
        }
        let (gear, speed) = (self.gear as usize, vf.abs());
        let up = CHANGE_UP * if c.boost { BOOST.1 } else { 1.0 };
        let down = if c.throttle > 0.0 { CHANGE_DOWN.0 } else { CHANGE_DOWN.1 };
        if gear < s.gears.len() && c.throttle > 0.0 && speed > up * s.gears[gear - 1] {
            (self.gear, self.shifting) = (self.gear + 1, s.shift);
        } else if gear > 1 && speed < down * s.gears[gear - 2] {
            (self.gear, self.shifting) = (self.gear - 1, s.shift * 0.6);
        }
    }

    /// The engine's revs follow `to` (a share of the red line).
    fn rev_to(&mut self, to: f32, running: bool, h: f32) {
        let to = if running { to.max(IDLE) } else { 0.0 };
        self.rev += (to - self.rev) * (1.0 - (-if running { 12.0 } else { 3.0 } * h).exp());
    }

    /// On wheels.
    fn drive(&mut self, world: &mut CollisionWorld, c: Controls, driven: bool, h: f32) {
        let s = self.spec();
        let before = self.rot;
        let up = self.rot * Vec3::Y;
        // Each wheel feels for the ground under it.
        let (r, n_wheels) = (s.wheel.0, s.wheels.len());
        let mut touch: [Option<(Vec3, Vec3)>; 4] = [None; 4];
        for (k, &(x, z)) in s.wheels.iter().enumerate() {
            let mount = self.pos + self.rot * Vec3::new(x, REACH_UP, z);
            let reach = REACH_UP + REACH_DOWN;
            touch[k] = world.ray(mount, mount - up * reach).and_then(|hit| {
                let n = facing(hit.normal, -up);
                (n.y > 0.35).then(|| (mount - up * (reach * hit.t), n))
            });
            let rest = (self.rot * Vec3::new(x, 0.0, z)).dot(up);
            self.travel[k] = touch[k].map_or(-REACH_DOWN, |(p, _)| (p - self.pos).dot(up) - rest);
        }
        let down: Vec<(Vec3, Vec3)> = touch[..n_wheels].iter().flatten().copied().collect();
        self.grounded = down.len() >= 2;
        // Water drags at it, the deeper the more.
        let drag = (-WATER_DRAG * self.wet.min(1.5) * h).exp();
        self.vel *= drag;
        let power = if driven { 1.0 - ((self.wet - FORD.0) / FORD.1).clamp(0.0, 1.0) } else { 0.0 };
        let limit = if c.boost { BOOST.1 } else { 1.0 };
        if !self.grounded {
            // Flying: falling, turning about its middle as it was; the
            // wheels spin free.
            self.vel.y = (self.vel.y - GRAVITY * h).max(-TERMINAL);
            let mid = self.pos + self.rot * s.middle();
            self.rot = (Quat::from_scaled_axis(self.ang * h) * self.rot).normalize();
            // (Lying on its roof or side, the ground soon stops it rolling.)
            self.ang *= (-if self.propped { 6.0 } else { 0.15 } * h).exp() * drag;
            self.pos = mid + self.vel * h - self.rot * s.middle();
            self.turning = self.ang.dot(self.rot * Vec3::Y);
            (self.slew, self.slide) = (0.0, 0.0);
            self.rev_to(if c.throttle != 0.0 { 0.9 * limit } else { IDLE }, power > 0.0, h);
            if self.flipping {
                self.right_itself(h);
            }
            return;
        }
        self.flipping = false;
        // The ground's slope: from the wheels where all touch, else their
        // normals.
        let mean = down.iter().map(|d| d.0).sum::<Vec3>() / down.len() as f32;
        let normal = down.iter().map(|d| d.1).sum::<Vec3>().normalize_or(Vec3::Y);
        let ground = match (n_wheels, &touch) {
            (4, [Some(fl), Some(fr), Some(rl), Some(rr)]) => {
                let right = (fr.0 + rr.0) - (fl.0 + rl.0);
                let along = (fl.0 + fr.0) - (rl.0 + rr.0);
                right.cross(along).normalize_or(normal)
            }
            (2, [Some(front), Some(rear), ..]) => {
                let along = (front.0 - rear.0).normalize_or(self.ahead());
                (normal - along * normal.dot(along)).normalize_or(normal)
            }
            _ => normal,
        };
        let ground = if ground.y < 0.0 { -ground } else { ground };
        // Settle onto it: turn to it, and sink or rise to it.
        let turn = Quat::from_rotation_arc(up, ground);
        self.rot = (Quat::IDENTITY.slerp(turn, 1.0 - (-14.0 * h).exp()) * self.rot).normalize();
        let up = self.rot * Vec3::Y;
        let gap = (mean - self.pos).dot(up);
        self.pos += up * (gap * (1.0 - (-30.0 * h).exp()));
        let fwd = self.ahead();
        let right = fwd.cross(up);
        // Bumped up off it, it comes back down.
        let vu = (self.vel.dot(up) - GRAVITY * up.y * h).max(0.0);
        let (mut vf, mut vr) = (self.vel.dot(fwd), self.vel.dot(right));
        // What the tyres can hold, along and across; and how hard the slope
        // pulls each way.
        let hold = HOLD * GRAVITY * up.y.max(0.0);
        let (slope_f, slope_r) = (-GRAVITY * fwd.y, -GRAVITY * right.y);

        // The engine, through the gear it's in.
        self.change_gear(c, vf, h);
        let throttle = c.throttle.clamp(-1.0, 1.0);
        let pulling = (throttle > 0.0 && vf > -0.3) || (throttle < 0.0 && vf < 0.3);
        // How fast it would go at the red line, and so the revs the wheels
        // turn the engine at; pulling away, the clutch slips.
        let span = if self.gear < 0 { s.reverse / 0.9 } else { s.gears[self.gear.max(1) as usize - 1] };
        let coupled = vf.abs() / span;
        let rev = if pulling { coupled.max(IDLE + (CLUTCH - IDLE) * throttle.abs()) } else { coupled };
        self.rev_to(rev, power > 0.0, h);
        let mut spin = 0.0;
        let parked = (throttle == 0.0 || c.handbrake) && vf.abs() < 0.4;
        if parked {
            // Stopped with the brakes on: it stays, unless the slope's too
            // steep for the tyres.
            let slips = slope_f.abs() - hold;
            vf = if slips > 0.0 { vf + slope_f.signum() * slips * h } else { toward(vf, 0.0, 4.0 * h) };
        } else {
            if pulling {
                // (Not while the gears are changing.)
                let most = if self.gear < 0 { 0.6 * s.accel } else { s.pull(self.gear as usize) };
                let engaged = if self.shifting > 0.0 { 0.0 } else { power * if c.boost { BOOST.0 } else { 1.0 } };
                let pull = most * torque(rev, limit) * throttle.abs() * engaged;
                // More than the driven wheels can put down, and they spin.
                let grab = hold * s.drive;
                spin = (pull - grab).max(0.0);
                vf += pull.min(grab) * throttle.signum() * h;
            } else if throttle != 0.0 {
                // The other way: braking.
                vf = toward(vf, 0.0, s.brake.min(hold) * h);
            } else if self.shifting <= 0.0 {
                // Nothing pressed: the engine holds it back, the more the
                // lower the gear.
                let braking = if self.gear < 0 { 1.0 } else { s.gears[0] / span };
                vf = toward(vf, 0.0, ENGINE_BRAKE * braking * coupled.min(1.0) * power.max(0.3) * h);
            }
            if c.handbrake {
                vf = toward(vf, 0.0, HANDBRAKE.min(hold) * h);
            }
            // The road and the air hold it back; downhill pulls it along.
            let creep = CREEP.0 * (1.0 - vf.abs() / CREEP.1).max(0.0) * (throttle == 0.0) as u8 as f32;
            vf = toward(vf, 0.0, (ROLLING + creep + s.drag() * vf * vf) * h) + slope_f * h;
        }
        // Steering turns it about the rear axle (less sharply when fast),
        // no tighter than the tyres' grip allows (about 1 g sideways); a
        // knock's turning dies away.
        let handling = c.handling;
        self.steer = toward(self.steer, c.steer.clamp(-1.0, 1.0), handling.rate * h);
        let base = (s.wheels[0].1 - s.wheels[n_wheels - 1].1).abs().max(0.5);
        let angle = self.steer * s.steer / (1.0 + vf.abs() / handling.fade.max(1.0));
        let most = handling.grip / vf.abs().max(1.0);
        self.turning = (-vf * angle.tan() / base).clamp(-most, most);
        self.slew *= (-SLEW.0 * h).exp();
        let flat = fwd * vf + right * vr;
        self.rot = (Quat::from_axis_angle(up, (self.turning + self.slew) * h) * self.rot).normalize();
        // It goes on the way it was going: the tyres pull it round to the
        // way it now faces, and hold it across a slope, as far as they can
        // (the handbrake lets them slide).
        let fwd = self.ahead();
        let right = fwd.cross(up);
        (vf, vr) = (flat.dot(fwd), flat.dot(right));
        // (Enough to keep up with the turn, however hard it's set to.)
        let grip = hold.max(handling.grip * 1.1 * up.y.max(0.0)) * if c.handbrake { HANDBRAKE_GRIP } else { 1.0 };
        // (Pulled round harder, the tyres hold their line as well as ever.)
        let recover = s.grip * (handling.grip / 10.0).max(1.0);
        let stop = (-(recover * h).min(1.0) * vr / h - slope_r).clamp(-grip, grip);
        vr += (slope_r + stop) * h;
        self.slide = vr.abs().max(spin * 0.4);
        self.vel = fwd * vf + right * vr + up * vu;
        self.rolled = (self.rolled + (vf + spin.min(15.0) * throttle.signum()) / r * h) % (TAU * 1000.0);
        // Leaning into the turn as hard as it pulls sideways.
        if s.leans {
            let want = (vf * self.turning / GRAVITY).atan().clamp(-0.8, 0.8);
            self.lean += (want - self.lean) * (1.0 - (-8.0 * h).exp());
        }
        self.pos += self.vel * h;
        // How fast it turned, to keep on turning if it leaves the ground.
        let (axis, angle) = (self.rot * before.inverse()).to_axis_angle();
        let angle = if angle > PI { angle - TAU } else { angle };
        self.ang = self.ang.lerp(axis * (angle / h), 1.0 - (-25.0 * h).exp());
    }

    /// Being turned back over: it lifts clear, turns back onto its wheels,
    /// then drops onto them.
    fn right_itself(&mut self, h: f32) {
        let up = self.rot * Vec3::Y;
        if up.y > 0.97 {
            self.flipping = false;
        } else {
            let f = self.ahead();
            let flat = Vec3::new(f.x, 0.0, f.z).try_normalize().unwrap_or(Vec3::new(up.x, 0.0, up.z).normalize_or(Vec3::NEG_Z));
            let upright = Quat::from_rotation_y((-flat.x).atan2(-flat.z));
            self.rot = self.rot.slerp(upright, 1.0 - (-2.5 * h).exp()).normalize();
            self.ang = Vec3::ZERO;
            self.pos.y += 1.5 * h;
            self.vel.y = self.vel.y.max(0.0);
        }
    }

    /// The helicopter.
    fn fly(&mut self, world: &mut CollisionWorld, c: Controls, driven: bool, h: f32) {
        let s = self.spec();
        // Spinning up takes a couple of seconds; down, longer. Under water
        // it can't turn.
        let sunk = ((self.wet - 0.6) / 0.8).clamp(0.0, 1.0);
        let turning = driven && sunk < 1.0;
        self.rotor = toward(self.rotor, turning as u8 as f32, if turning { 0.45 } else { 0.2 + sunk } * h);
        self.spin = (self.spin + self.rotor * 28.0 * h) % TAU;
        self.rev = self.rotor;
        let lift = self.rotor * (1.0 - sunk);
        let flying = !self.grounded || lift > 0.6;
        // Turning eases in and out (and stops on the skids).
        let want = if flying { -c.steer.clamp(-1.0, 1.0) * TURN * lift } else { 0.0 };
        self.turning += (want - self.turning) * (1.0 - (-if flying { 2.5 } else { 10.0 } * h).exp());
        self.yaw += self.turning * h;
        let heading = Quat::from_rotation_y(self.yaw);
        let fwd = heading * Vec3::NEG_Z;
        let top = if c.throttle >= 0.0 { s.top } else { s.reverse } * if c.boost { 1.3 } else { 1.0 };
        let want = fwd * (c.throttle.clamp(-1.0, 1.0) * top * lift);
        let drag = (-WATER_DRAG * 2.0 * self.wet.min(1.5) * h).exp();
        let flat = Vec3::new(self.vel.x, 0.0, self.vel.z) * drag;
        let flat = flat.lerp(want, 1.0 - (-0.9 * lift * h).exp()) * (-0.05 * h).exp();
        // Lift holds it up as the rotor comes up to speed; up and down as asked.
        let mut vy = self.vel.y * drag + ((c.lift.clamp(-1.0, 1.0) * CLIMB - self.vel.y) * 2.0 * lift - GRAVITY * (1.0 - lift)) * h;
        let pos = self.pos + (flat + Vec3::Y * vy) * h;
        // Down on its skids, lying as the ground does.
        self.grounded = false;
        let mut pos = pos;
        let mut lie = Vec2::ZERO;
        if vy <= 0.0
            && let Some(hit) =
                world.ray(pos + Vec3::Y * 0.6, pos - Vec3::Y * 0.05).filter(|hit| facing(hit.normal, Vec3::NEG_Y).y > 0.5)
        {
            pos.y += 0.6 - 0.65 * hit.t;
            vy = 0.0;
            self.grounded = true;
            let n = heading.inverse() * facing(hit.normal, Vec3::NEG_Y);
            lie = Vec2::new(n.z.atan2(n.y), -n.x.clamp(-1.0, 1.0).asin());
        }
        let flat = if self.grounded && c.lift <= 0.0 { flat * (-6.0 * h).exp() } else { flat };
        self.pos = pos;
        self.vel = flat + Vec3::Y * vy;
        // Nose down going ahead, banking into turns.
        let (vf, vr) = (self.vel.dot(fwd), self.vel.dot(heading * Vec3::X));
        let want = match self.grounded {
            true => lie,
            false => Vec2::new(-0.25 * vf / s.top, -0.3 * vr / s.top + 0.25 * self.turning / TURN),
        };
        self.tilt += (want - self.tilt) * (1.0 - (-if self.grounded { 8.0 } else { 3.0 } * h).exp());
        self.rot = heading * Quat::from_rotation_x(self.tilt.x) * Quat::from_rotation_z(self.tilt.y);
    }

    /// Pushed out of whatever its spheres went into, losing the speed it
    /// had into it: all of it off walls (and a little more, a bounce, when
    /// it hits them hard); off a box that can move, as much as their
    /// weights say, the box taking the rest ([`Bump::impulse`]). A knock
    /// off-centre sets it turning: every way in the air, about on the
    /// ground (so a glancing wall turns it along itself; one met square on
    /// doesn't).
    fn collide(&mut self, world: &mut CollisionWorld) {
        let s = self.spec();
        let mass = s.mass();
        let wheels = self.kind != Kind::Helicopter;
        // Every sphere as it is now, before any of them moves it.
        let mut shift = Vec3::ZERO;
        let mut touching: Vec<Contact> = Vec::new();
        for &(c, r) in s.feel {
            let p = self.pos + self.rot * c;
            let mut q = p;
            self.contacts.clear();
            depenetrate(world, &mut self.scratch, &mut q, 0.0, r, &mut self.contacts);
            // Out of them all: as far as the deepest each way.
            if let Some(dir) = (q - p).try_normalize() {
                shift += dir * (p.distance(q) - shift.dot(dir)).max(0.0);
            }
            touching.append(&mut self.contacts);
        }
        self.pos += shift;
        self.propped = touching.iter().any(|ct| ct.normal.y > 0.5);
        let mid = self.pos + self.rot * s.middle();
        let before = self.vel;
        let (mut turn, mut knocks) = (Vec3::ZERO, 0);
        for ct in &touching {
            let other = ct.body.and_then(|k| world.boxes.get(k as usize)).copied();
            let coming = other.map_or(0.0, |b| b.point_velocity(ct.point).dot(ct.normal));
            // Hard knocks bounce a little; leaning on something doesn't.
            let give = |closing: f32| {
                let bounce = 1.0 + ((closing - 2.0) / 4.0).clamp(0.0, 1.0) * if other.is_some() { 0.3 } else { 0.15 };
                bounce * other.map_or(1.0, |b| b.mass / (b.mass + mass))
            };
            // What turns it: every knock as it came, so those either side
            // of its middle cancel.
            let came = coming - before.dot(ct.normal);
            if came > KNOCK {
                turn += (ct.point - mid).cross(ct.normal * (came * give(came)));
                knocks += 1;
            }
            // What stops it: each in turn, so two spheres on one wall don't
            // stop it twice.
            let closing = coming - self.vel.dot(ct.normal);
            if closing <= 0.0 {
                continue;
            }
            let dv = closing * give(closing);
            self.vel += ct.normal * dv;
            if wheels && self.grounded {
                // Scraping along it.
                let along = self.vel - ct.normal * self.vel.dot(ct.normal);
                self.vel -= along.clamp_length_max(0.3 * dv);
            }
            // The box goes off with the rest (so another sphere meeting it
            // this step finds it already on its way).
            let impulse = if other.is_some() { dv * mass } else { 0.0 };
            if let Some(b) = ct.body.and_then(|k| world.boxes.get_mut(k as usize)) {
                b.vel -= ct.normal * (impulse / b.mass.max(1.0));
            }
            self.bumps.push(Bump { body: ct.body, point: ct.point, normal: ct.normal, speed: closing, impulse });
        }
        if wheels && knocks > 0 {
            self.spin_from(turn / knocks as f32);
        }
    }

    /// Set turning by a knock: `turn` is where it struck (from its middle)
    /// crossed with the change in its speed there.
    fn spin_from(&mut self, turn: Vec3) {
        let s = self.spec();
        if self.grounded {
            let about = s.inv_inertia(Vec3::Y).y * turn.dot(self.rot * Vec3::Y) * 0.5;
            self.slew = (self.slew + about).clamp(-SLEW.1, SLEW.1);
        } else {
            self.ang += self.rot * s.inv_inertia(self.rot.inverse() * turn) * 0.5;
        }
    }

    /// Knocked at `point`, its speed changing by `dv`: by another vehicle
    /// running into it, or a blast. Off-centre, it's set turning.
    pub fn knock(&mut self, point: Vec3, dv: Vec3) {
        let s = self.spec();
        self.vel += dv;
        if self.kind != Kind::Helicopter {
            self.spin_from((point - (self.pos + self.rot * s.middle())).cross(dv));
        }
    }

    /// Creatures it's running into (of `boxes`, by index), how hard they're
    /// hit, and which way they're thrown; and those in the way of the
    /// helicopter's rotor while it spins.
    pub fn strikes(&self, boxes: &[Hitbox]) -> Vec<(usize, f32, Vec3)> {
        let mut hits = Vec::new();
        let speed = self.vel.length();
        if speed >= HURTS {
            let bodies: Vec<Obb> = self.boxes().collect();
            let dir = self.vel / speed;
            for (k, h) in boxes.iter().enumerate() {
                let touching = bodies.iter().any(|b| {
                    let (on, at) = closest_segment_box(h.a, h.b, b);
                    on.distance(at) < h.r + 0.1
                });
                if touching {
                    let away = (h.a - self.pos) * Vec3::new(1.0, 0.0, 1.0);
                    let throw = (dir + away.normalize_or_zero() * 0.5).normalize_or(dir) * speed * 0.8 + Vec3::Y * (2.0 + speed * 0.2);
                    hits.push((k, (speed - HURTS * 0.8) * 8.0 * self.spec().weight, throw));
                }
            }
        }
        if self.kind == Kind::Helicopter && self.rotor > 0.5 {
            let hub = self.pos + self.rot * Vec3::new(0.0, 2.4, -0.1);
            let up = self.rot * Vec3::Y;
            for (k, h) in boxes.iter().enumerate() {
                // The nearest of its body to the rotor's disc.
                let (a, b) = ((h.a - hub).dot(up), (h.b - hub).dot(up));
                let t = if (a - b).abs() > 1e-4 { (a / (a - b)).clamp(0.0, 1.0) } else { 0.5 };
                let at = h.a.lerp(h.b, t) - hub;
                let out = at - up * at.dot(up);
                if at.dot(up).abs() < h.r + 0.25 && out.length() < ROTOR + h.r && !hits.iter().any(|(j, ..)| *j == k) {
                    hits.push((k, 45.0 * self.rotor, out.normalize_or(Vec3::X) * 7.0 + Vec3::Y * 3.0));
                }
            }
        }
        hits
    }

    /// Where someone getting out stands (the middle of their body): beside
    /// the driver's door, the other side, behind, ahead, or on top; None if
    /// there's no room anywhere.
    pub fn way_out(&self, world: &mut CollisionWorld) -> Option<Vec3> {
        let s = self.spec();
        let half = s.boxes.iter().fold(Vec3::ZERO, |m, (c, h)| m.max(c.abs() + *h));
        let side = half.x + RADIUS + 0.3;
        let along = half.z + RADIUS + 0.3;
        let up = HALF + RADIUS + 0.05;
        let spots = [
            Vec3::new(-side, up, s.hips.z),
            Vec3::new(side, up, s.hips.z),
            Vec3::new(0.0, up, along),
            Vec3::new(0.0, up, -along),
            Vec3::new(0.0, half.y * 2.0 + up, 0.0),
        ];
        let rot = Quat::from_rotation_y(self.rot.to_euler(EulerRot::YXZ).0);
        let seat = self.seat().eye;
        let mut scratch = Vec::new();
        spots.into_iter().map(|p| self.pos + rot * p).find(|p| {
            let mut q = *p;
            depenetrate(world, &mut scratch, &mut q, HALF, RADIUS, &mut Vec::new());
            q.distance(*p) < 0.02 && world.clear(seat, *p)
        })
    }
}

/// Spots to park `kinds` near `start` (a point on the ground), facing along
/// `facing`: on flat ground about level with it, every wheel on it, the
/// bodies clear of the world and each other (and the helicopter's rotor
/// clear overhead), as near as there's room for.
pub fn parking(world: &mut CollisionWorld, start: Vec3, facing: Vec3, kinds: &[Kind]) -> Vec<(Kind, Vec3, Quat)> {
    let yaw = (-facing.x).atan2(-facing.z);
    let rot = Quat::from_rotation_y(yaw);
    let mut placed: Vec<(Kind, Vec3, Quat)> = Vec::new();
    let mut scratch = Vec::new();
    let before = world.boxes.len();
    for &kind in kinds {
        'search: for radius in [6.0f32, 9.0, 12.0, 16.0, 20.0, 25.0, 32.0, 40.0] {
            for k in 0..16 {
                // Beside the way ahead first, either side.
                let a = yaw + PI * 0.5 * if k % 2 == 0 { 1.0 } else { -1.0 } + (k / 2) as f32 * TAU / 16.0;
                let p = start + Vec3::new(-a.sin(), 0.0, -a.cos()) * radius;
                // The ground itself (not what's been parked on it).
                let Some((t, normal)) = world.raycast_static(p + Vec3::Y * 4.0, p - Vec3::Y * 8.0) else { continue };
                let at = p + Vec3::Y * 4.0 - Vec3::Y * (12.0 * t);
                if normal.y.abs() < 0.94 || (at.y - start.y).abs() > 3.0 {
                    continue;
                }
                let v = Vehicle::new(kind, at, rot);
                let s = kind.spec();
                let level = s.wheels.iter().all(|&(x, z)| {
                    let w = at + rot * Vec3::new(x, 0.0, z);
                    world.raycast_static(w + Vec3::Y * 0.5, w - Vec3::Y * 0.5).is_some_and(|(t, _)| (t - 0.5).abs() < 0.25)
                });
                let clear = v.boxes().all(|b| !physics::overlaps(world, &b, &mut scratch));
                let rotor = kind != Kind::Helicopter || {
                    let hub = at + Vec3::Y * 2.4;
                    (0..8).all(|k| world.clear(hub, hub + Quat::from_rotation_y(k as f32 * TAU / 8.0) * Vec3::X * (ROTOR + 0.5)))
                        && world.clear(hub, hub + Vec3::Y * 2.0)
                };
                if level && clear && rotor {
                    world.boxes.extend(v.boxes());
                    placed.push((kind, at, rot));
                    break 'search;
                }
            }
        }
    }
    world.boxes.truncate(before);
    placed
}

// ---------------------------------------------------------------------------
// ECS side

/// A vehicle in the world; its model's parts are children.
#[derive(Component)]
pub struct Ride {
    pub v: Vehicle,
    wheels: Vec<Entity>,
    /// The helicopter's rotors: main and tail.
    rotors: Option<(Entity, Entity)>,
    light: Entity,
    /// Creatures it hit just now, not to be hit again at once.
    struck: Vec<(Entity, f32)>,
    /// Until its sliding tyres next kick up dust.
    dust: f32,
}

/// Who's driving what (and how fast, how high), and what's near enough to
/// get into: for the HUD.
#[derive(Resource, Default)]
pub struct Driving {
    pub vehicle: Option<Entity>,
    pub kind: Option<Kind>,
    pub speed: f32,
    pub height: f32,
    pub rotor: f32,
    /// The gear it's in (-1: reverse), its engine's revs (a share of the
    /// red line), and how fast its tyres are sliding (m/s).
    pub gear: i8,
    pub rev: f32,
    pub slide: f32,
    /// Every vehicle's boxes, the driven one's too: what the cubes meet.
    pub boxes: Vec<Obb>,
    pub near: Option<Kind>,
    /// What's near (or driven) lies the wrong way up: E turns it over.
    pub overturned: bool,
    /// Why getting out didn't work, for a moment.
    pub note: Option<(String, f32)>,
    /// The heading last frame: the view turns as the vehicle does.
    heading: f32,
}

#[derive(Resource)]
pub struct VehicleAssets {
    /// Per kind: the body (in its own colours), its paintwork (tinted by
    /// the paint), its glass and its lamps; and its wheel.
    parts: [[Handle<Mesh>; 4]; 4],
    wheels: [Handle<Mesh>; 4],
    rotor: Handle<Mesh>,
    tail: Handle<Mesh>,
    base: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
    lamps: Handle<StandardMaterial>,
    paints: Vec<Handle<StandardMaterial>>,
}

/// Paints, and which suit each kind.
const PAINTS: [[u8; 3]; 10] = [
    [196, 32, 38],
    [36, 84, 170],
    [200, 202, 206],
    [236, 236, 230],
    [30, 30, 34],
    [92, 108, 60],
    [190, 168, 118],
    [240, 186, 30],
    [232, 110, 30],
    [40, 120, 80],
];
const SUITS: [&[usize]; 4] = [&[0, 1, 4, 8], &[0, 1, 2, 3, 4, 9], &[5, 6, 4, 0], &[7, 0, 1, 3]];

pub struct VehiclePlugin;

impl Plugin for VehiclePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Driving>()
            .add_systems(Startup, load)
            .add_systems(
                Update,
                (park.run_if(resource_exists_and_changed::<CurrentWorld>), drive, animate).chain().after(crate::hands::GrabSet).before(PlayerSet),
            )
            .add_systems(Update, register.after(PhysicsSet));
    }
}

/// The vehicles' boxes after the cubes' among the world's moving boxes,
/// but for the one being driven (its driver is inside it).
fn put_back(world: &mut CollisionWorld, cubes: &Props, driven: Option<Entity>, rides: impl Iterator<Item = (Entity, Vehicle)>) {
    world.boxes.truncate(cubes.count());
    for (e, v) in rides {
        if Some(e) != driven {
            world.boxes.extend(v.boxes());
        }
    }
}

/// Once the cubes have moved (and rebuilt the world's boxes), the vehicles'
/// go back in.
fn register(driving: Res<Driving>, cubes: Res<Props>, mut world: ResMut<CollisionWorld>, rides: Query<(Entity, &Ride)>) {
    put_back(&mut world, &cubes, driving.vehicle, rides.iter().map(|(e, r)| (e, r.v.clone())));
}

/// Parked near the start of a new open-air world, if the settings say so.
fn park(
    mut commands: Commands,
    current: Option<Res<CurrentWorld>>,
    mut world: ResMut<CollisionWorld>,
    assets: Option<Res<VehicleAssets>>,
    mut rng: ResMut<crate::enemies::CreatureRng>,
) {
    let (Some(current), Some(assets)) = (current, assets) else { return };
    let Level::Procedural(w) = &current.level else { return };
    if !current.settings.procedural.vehicles {
        return;
    }
    let start = w.nav.nodes[w.start as usize];
    for (kind, pos, rot) in parking(&mut world, start, w.facing, &Kind::ALL) {
        spawn(&mut commands, &assets, Vehicle::new(kind, pos, rot), &mut rng.0);
    }
}

/// Put a vehicle in the world, in a paint that suits it.
pub fn spawn(commands: &mut Commands, assets: &VehicleAssets, v: Vehicle, rng: &mut Rng) -> Entity {
    let k = v.kind as usize;
    let suits = SUITS[k];
    let paint = assets.paints[suits[rng.below(suits.len())]].clone();
    let placed = Transform::from_translation(v.pos).with_rotation(v.shown());
    let root = commands.spawn((MazeEntity, placed, Visibility::default())).id();
    let mut part = |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, tf: Transform| {
        commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), tf, ChildOf(root))).id()
    };
    let [body, paintwork, glass, lamps] = &assets.parts[k];
    part(body, &assets.base, Transform::default());
    part(paintwork, &paint, Transform::default());
    part(glass, &assets.glass, Transform::default());
    part(lamps, &assets.lamps, Transform::default());
    let s = v.spec();
    let wheels =
        s.wheels.iter().map(|&(x, z)| part(&assets.wheels[k], &assets.base, Transform::from_xyz(x, s.wheel.0, z))).collect();
    if v.kind == Kind::Jeep {
        // The spare on the back.
        part(&assets.wheels[k], &assets.base, Transform::from_xyz(0.0, 1.0, 2.2).with_rotation(Quat::from_rotation_y(PI / 2.0)));
    }
    let rotors = (v.kind == Kind::Helicopter).then(|| {
        let main = part(&assets.rotor, &assets.base, Transform::from_xyz(0.0, 2.38, -0.1));
        let tail = part(&assets.tail, &assets.base, Transform::from_xyz(0.14, 1.85, 5.15));
        (main, tail)
    });
    // Headlights (a searchlight on the helicopter), on while it's driven.
    let (at, down) = match v.kind {
        Kind::Motorcycle => (Vec3::new(0.0, 1.0, -0.75), 0.1),
        Kind::Sedan => (Vec3::new(0.0, 0.85, -2.35), 0.1),
        Kind::Jeep => (Vec3::new(0.0, 1.1, -2.15), 0.1),
        Kind::Helicopter => (Vec3::new(0.0, 0.45, -1.5), 0.7),
    };
    let lamp = SpotLight { intensity: 0.0, range: 50.0, outer_angle: 0.6, inner_angle: 0.35, shadow_maps_enabled: false, ..default() };
    let aim = Transform::from_translation(at).with_rotation(Quat::from_rotation_x(-down));
    let light = commands.spawn((lamp, aim, ChildOf(root))).id();
    commands.entity(root).insert(Ride { v, wheels, rotors, light, struck: Vec::new(), dust: 0.0 }).id()
}

/// What the keys ask a vehicle to do, handling as the settings say (Z and
/// X change gear by hand if they say so; A and D steer unless the vehicle
/// steers itself where the camera looks).
fn controls(keys: &ButtonInput<KeyCode>, kind: Kind, settings: &PlayerSettings) -> Controls {
    let pressed = |k: &[KeyCode]| keys.any_pressed(k.iter().copied());
    let axis = |plus: &[KeyCode], minus: &[KeyCode]| pressed(plus) as u8 as f32 - pressed(minus) as u8 as f32;
    let up = pressed(&[KeyCode::Space]);
    Controls {
        throttle: axis(&[KeyCode::KeyW, KeyCode::ArrowUp], &[KeyCode::KeyS, KeyCode::ArrowDown]),
        steer: axis(&[KeyCode::KeyD, KeyCode::ArrowRight], &[KeyCode::KeyA, KeyCode::ArrowLeft]),
        lift: up as u8 as f32 - pressed(&[KeyCode::KeyC, KeyCode::ControlLeft, KeyCode::ControlRight]) as u8 as f32,
        handbrake: up && kind != Kind::Helicopter,
        boost: pressed(&[KeyCode::ShiftLeft, KeyCode::ShiftRight]),
        shift: keys.just_pressed(KeyCode::KeyX) as i8 - keys.just_pressed(KeyCode::KeyZ) as i8,
        manual: settings.manual_gears,
        handling: settings.handling,
    }
}

/// How near the player (walking) is to a vehicle's boxes.
fn reach(player: &Player, v: &Vehicle) -> f32 {
    let (a, b) = (player.pos - Vec3::Y * HALF, player.pos + Vec3::Y * HALF);
    v.boxes().map(|o| {
        let (p, q) = closest_segment_box(a, b, &o);
        p.distance(q)
    })
    .fold(f32::INFINITY, f32::min)
}

/// Getting in and out (E), driving, and every vehicle's step: each moves
/// with the others' boxes in the world but not its own. The driver goes
/// where the seat goes; what's driven into gets hurt or shoved.
#[allow(clippy::too_many_arguments)]
fn drive(
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    game: Res<GameState>,
    current: Option<Res<CurrentWorld>>,
    mut world: ResMut<CollisionWorld>,
    mut player: ResMut<Player>,
    mut driving: ResMut<Driving>,
    mut rides: Query<(Entity, &mut Ride)>,
    mut creatures: Query<(Entity, &mut Creature)>,
    mut combat: ResMut<Combat>,
    mut effects: ResMut<Effects>,
    mut cubes: ResMut<Props>,
    creature_assets: Option<Res<CreatureAssets>>,
    (settings, mut sfx, hands): (Res<PlayerSettings>, ResMut<Sfx>, Res<crate::hands::Hands>),
) {
    let dt = time.delta_secs().min(0.05);
    if let Some((_, left)) = &mut driving.note {
        *left -= dt;
        if *left <= 0.0 {
            driving.note = None;
        }
    }
    // The vehicle went (with the world, or removed), or the driver did (back
    // to life somewhere else).
    if driving.vehicle.is_some_and(|e| rides.get(e).is_err()) || player.seat.is_none() {
        driving.vehicle = None;
        player.seat = None;
    }
    if !game.playing() || dt <= 0.0 {
        return;
    }
    world.boxes.truncate(cubes.count());

    // E: out of this one, or into the nearest in reach.
    let near = (player.mode != MoveMode::Noclip)
        .then(|| rides.iter().map(|(e, r)| (e, reach(&player, &r.v))).filter(|(_, d)| *d < 1.6).min_by(|a, b| a.1.total_cmp(&b.1)))
        .flatten();
    let near_ride = near.and_then(|(e, _)| rides.get(e).ok()).filter(|_| driving.vehicle.is_none());
    driving.near = near_ride.map(|(_, r)| r.v.kind);
    driving.overturned = near_ride.is_some_and(|(_, r)| r.v.overturned() && !r.v.flipping());
    // (Unless E picked something up or put it down.)
    if keys.just_pressed(KeyCode::KeyE) && !hands.took_e {
        // Lying the wrong way up, near it or in it: turned back over.
        let upset = driving.vehicle.or(near.map(|(e, _)| e)).filter(|e| rides.get(*e).is_ok_and(|(_, r)| r.v.overturned() && !r.v.flipping()));
        match (upset, driving.vehicle) {
            (Some(e), _) => {
                if let Ok((_, mut ride)) = rides.get_mut(e) {
                    ride.v.flip();
                    sfx.play(Sound::GravityPunt);
                }
            }
            (None, Some(e)) => {
                let Ok((_, ride)) = rides.get(e) else { return };
                match ride.v.way_out(&mut world) {
                    Some(at) => {
                        let (v, facing) = (ride.v.vel, ride.v.ahead());
                        player.seat = None;
                        player.place(at + Vec3::Y * EYE, facing);
                        player.vel = v;
                        driving.vehicle = None;
                    }
                    None => driving.note = Some(("No room to get out".to_string(), 2.0)),
                }
            }
            (None, None) => {
                if let Some((e, _)) = near
                    && let Ok((_, ride)) = rides.get(e)
                {
                    driving.vehicle = Some(e);
                    let ahead = ride.v.ahead();
                    driving.heading = (-ahead.x).atan2(-ahead.z);
                    let p = &mut *player;
                    p.set_mode(MoveMode::Walk);
                    (p.sling, p.coast, p.dash, p.riding, p.hover) = (None, false, 0.0, false, None);
                    p.seat = Some(ride.v.seat());
                }
            }
        }
    }

    // Every vehicle's step (but those standing still on the ground, empty).
    let all: Vec<(Entity, Vec<Obb>)> = rides.iter().map(|(e, r)| (e, r.v.boxes().collect())).collect();
    let mut boxes = Vec::new();
    let mut whose = Vec::new();
    for (e, c) in &creatures {
        if c.brain.alive() {
            let from = boxes.len();
            c.brain.hitboxes(Who::Creature(e), &mut boxes);
            whose.extend(std::iter::repeat_n(e, boxes.len() - from));
        }
    }
    let limit = current.as_ref().map_or(f32::NEG_INFINITY, |c| c.fall_limit());
    // Knocks for other vehicles run into: which, where, and the change in
    // its speed.
    let mut knocks: Vec<(Entity, Vec3, Vec3)> = Vec::new();
    for (e, mut ride) in &mut rides {
        let driven = driving.vehicle == Some(e);
        let v = &mut ride.v;
        let still = !driven && v.grounded && v.vel.length() < 0.05 && v.rotor <= 0.0 && v.rev < 0.01;
        if !still {
            let base = world.boxes.len();
            let others = all.iter().filter(|(o, _)| *o != e);
            let owners: Vec<Entity> = others.clone().flat_map(|(o, b)| std::iter::repeat_n(*o, b.len())).collect();
            world.boxes.extend(others.flat_map(|(_, b)| b.iter().copied()));
            let mut c = if driven { controls(&keys, v.kind, &settings) } else { Controls::default() };
            if driven && settings.steer_by_camera {
                c.steer = v.steer_toward(player.yaw);
            }
            v.step(&mut world, c, driven, dt);
            // What it ran into gets shoved: cubes, and other vehicles.
            for b in &v.bumps {
                match b.body.map(|k| k as usize) {
                    Some(k) if k < base => cubes.kick(k as u32, b.point, -b.normal * b.impulse),
                    Some(k) => {
                        if let (Some(&other), Some(obb)) = (owners.get(k - base), world.boxes.get(k)) {
                            knocks.push((other, b.point, -b.normal * (b.impulse / obb.mass.max(1.0))));
                        }
                    }
                    None => {}
                }
            }
            world.boxes.truncate(base);
            // Into something solid, fast: whoever's driving feels it, half
            // as much as a fall that fast.
            let crash = v.bumps.iter().filter(|b| b.body.is_none()).map(|b| b.speed).fold(0.0, f32::max);
            if driven {
                combat.hurt(0.5 * combat::fall_damage(crash, &settings));
            }
            // Anything hit hard is heard.
            let knock = v.bumps.iter().map(|b| b.speed).fold(0.0, f32::max);
            if knock > 3.5 {
                sfx.cue(Sound::Crash, Some(v.pos + Vec3::Y), (knock / 16.0).clamp(0.25, 1.3), (1.2 - knock / 60.0).clamp(0.7, 1.2));
            }
            // Sliding tyres kick up dust behind.
            let ride = &mut *ride;
            ride.dust -= dt;
            let v = &ride.v;
            if v.grounded && v.slide > 4.0 && ride.dust <= 0.0 {
                ride.dust = 0.05;
                let back = v.spec().boxes[0].1.z * 0.7;
                for side in [-0.6, 0.6] {
                    effects.burst(Burst::Dust, v.pos + v.rot * Vec3::new(side, 0.1, back), Vec3::Y - v.vel.normalize_or_zero() * 0.5);
                }
            }
        }
        // Creatures it runs into get hurt, and thrown (the driver's doing).
        ride.struck.retain_mut(|(_, t)| {
            *t -= dt;
            *t > 0.0
        });
        if driven {
            for (k, damage, throw) in ride.v.strikes(&boxes) {
                let who = whose[k];
                if ride.struck.iter().any(|(c, _)| *c == who) {
                    continue;
                }
                ride.struck.push((who, 0.6));
                let Ok((_, mut c)) = creatures.get_mut(who) else { continue };
                if c.brain.wound(boxes[k].part, damage, Who::Player) {
                    combat.kills += 1;
                }
                c.brain.body.vel += throw;
                let at = (boxes[k].a + boxes[k].b) * 0.5;
                effects.impact(at, -throw.normalize_or_zero(), throw.normalize_or_zero(), Struck::Creature(boxes[k].side), false);
                if let Some(assets) = &creature_assets {
                    commands.spawn(assets.hurt_sound(c.brain.species, at));
                }
                ride.v.vel *= 0.93;
            }
        }
        if ride.v.pos.y < limit {
            commands.entity(e).despawn();
            if driven {
                // Down with it, out of the world: back to life as after a fall.
                player.seat = None;
                driving.vehicle = None;
            }
        }
    }
    for (e, point, dv) in knocks {
        if let Ok((_, mut ride)) = rides.get_mut(e) {
            ride.v.knock(point, dv);
        }
    }

    // The driver sits where the seat is now.
    driving.kind = None;
    if let Some(e) = driving.vehicle
        && let Ok((_, ride)) = rides.get(e)
    {
        let v = &ride.v;
        let seat = v.seat();
        let p = &mut *player;
        p.seat = Some(seat);
        p.pos = seat.eye - Vec3::Y * EYE;
        p.vel = v.vel;
        p.grounded = v.grounded;
        p.touches.clear();
        let ahead = v.ahead();
        p.heading = (-ahead.x).atan2(-ahead.z);
        p.turn = 0.0;
        // The view turns with it (unless it's steering where the view
        // looks).
        let turned = (p.heading - driving.heading + PI).rem_euclid(TAU) - PI;
        if !settings.steer_by_camera {
            p.yaw += turned;
        }
        driving.heading = p.heading;
        driving.kind = Some(v.kind);
        driving.overturned = v.overturned() && !v.flipping();
        driving.speed = v.speed();
        driving.rotor = v.rotor;
        (driving.gear, driving.rev, driving.slide) = (v.gear, v.rev, v.slide);
        let below = v.pos + Vec3::Y * 0.1;
        driving.height = world.ray(below, below - Vec3::Y * 500.0).map_or(500.0, |h| h.t * 500.0);
    }
    driving.boxes = rides.iter().flat_map(|(_, r)| r.v.boxes().collect::<Vec<_>>()).collect();
    put_back(&mut world, &cubes, driving.vehicle, rides.iter().map(|(e, r)| (e, r.v.clone())));
}

/// The models: where they are, wheels turning (and steering, and riding up
/// and down), rotors spinning, lights on while driven.
fn animate(
    driving: Res<Driving>,
    rides: Query<(Entity, &Ride)>,
    mut transforms: Query<&mut Transform>,
    mut lights: Query<&mut SpotLight>,
) {
    for (e, ride) in &rides {
        let v = &ride.v;
        if let Ok(mut tf) = transforms.get_mut(e) {
            (tf.translation, tf.rotation) = (v.pos, v.shown());
        }
        let s = v.spec();
        let fronts = s.wheels.len() / 2;
        for (k, (&wheel, &(x, z))) in ride.wheels.iter().zip(s.wheels).enumerate() {
            if let Ok(mut tf) = transforms.get_mut(wheel) {
                let steer = if k < fronts { -v.steer * s.steer } else { 0.0 };
                let travel = v.travel[k].clamp(-REACH_DOWN, 0.25);
                tf.translation = Vec3::new(x, s.wheel.0 + travel, z);
                tf.rotation = Quat::from_rotation_y(steer) * Quat::from_rotation_x(-v.rolled);
            }
        }
        if let Some((main, tail)) = ride.rotors {
            if let Ok(mut tf) = transforms.get_mut(main) {
                tf.rotation = Quat::from_rotation_y(v.spin);
            }
            if let Ok(mut tf) = transforms.get_mut(tail) {
                tf.rotation = Quat::from_rotation_x(v.spin * 2.7);
            }
        }
        if let Ok(mut light) = lights.get_mut(ride.light) {
            light.intensity = if driving.vehicle == Some(e) { 3.0e6 } else { 0.0 };
        }
    }
}

// ---------------------------------------------------------------------------
// Models, built from boxes, tubes and balls in their own frames.

fn load(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let builds: [fn() -> [Shape; 4]; 4] = [motorcycle, sedan, jeep, helicopter];
    let parts = builds.map(|build| build().map(|shape| meshes.add(shape.mesh())));
    let wheels = Kind::ALL.map(|k| meshes.add(wheel(k.spec().wheel).mesh()));
    let (rotor, tail) = rotors();
    // One side drawn (insides are built as such): two would show both
    // where boxes meet.
    let solid = |base_color: Color, rough: f32, reflect: f32| StandardMaterial {
        base_color,
        perceptual_roughness: rough,
        reflectance: reflect,
        ..default()
    };
    let paints = PAINTS.iter().map(|&[r, g, b]| materials.add(solid(srgb(r, g, b), 0.35, 0.6))).collect();
    commands.insert_resource(VehicleAssets {
        parts,
        wheels,
        rotor: meshes.add(rotor.mesh()),
        tail: meshes.add(tail.mesh()),
        base: materials.add(solid(Color::WHITE, 0.6, 0.3)),
        glass: materials.add(StandardMaterial {
            base_color: Color::srgba(0.45, 0.6, 0.7, 0.3),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.05,
            reflectance: 0.8,
            double_sided: true,
            cull_mode: None,
            ..default()
        }),
        lamps: materials.add(StandardMaterial { unlit: true, ..default() }),
        paints,
    });
}

/// A box from corner ranges.
fn slab(s: &mut Shape, (x0, x1): (f32, f32), (y0, y1): (f32, f32), (z0, z1): (f32, f32), color: Color) {
    let c = Vec3::new(x0 + x1, y0 + y1, z0 + z1) * 0.5;
    s.cuboid(c, Vec3::new(x1 - x0, y1 - y0, z1 - z0) * 0.5, Quat::IDENTITY, color);
}

const DARK: (u8, u8, u8) = (38, 38, 42);
const TRIM: (u8, u8, u8) = (88, 88, 94);
const METAL: (u8, u8, u8) = (170, 172, 178);
const SEAT: (u8, u8, u8) = (70, 58, 48);

fn c((r, g, b): (u8, u8, u8)) -> Color {
    srgb(r, g, b)
}

/// A tyre and its hub, the axle along x.
fn wheel((r, w): (f32, f32)) -> Shape {
    let mut s = Shape::default();
    s.tube(Vec3::X * (-w * 0.5), Vec3::X * (w * 0.5), (r, r), 14, c((28, 28, 30)));
    s.tube(Vec3::X * (-w * 0.5 - 0.006), Vec3::X * (w * 0.5 + 0.006), (r * 0.55, r * 0.55), 10, c(METAL));
    s
}

/// A steering wheel facing the driver, its column running forward to `dash`.
fn steering_wheel(s: &mut Shape, at: Vec3, dash: Vec3) {
    s.ring(at, Quat::from_rotation_x(1.15), (0.17, 0.022), (16, 4), c(DARK));
    s.tube(at, dash, (0.025, 0.025), 5, c(DARK));
}

/// Pedals under the feet (on a floor at `floor`).
fn pedals(s: &mut Shape, feet: [Vec3; 2], floor: f32) {
    for f in feet {
        slab(s, (f.x - 0.05, f.x + 0.05), (floor, floor + 0.02), (f.z - 0.12, f.z + 0.05), c(TRIM));
    }
}

fn sedan() -> [Shape; 4] {
    let [mut body, mut paint, mut glass, mut lamps] = [(); 4].map(|_| Shape::default());
    let w = Color::WHITE;
    // Bonnet and boot, cut away over the wheels; between them the doors
    // (the cabin hollow, its floor low); the roof on its pillars, high
    // enough for a head.
    for (z, y0) in [((-2.25, -1.75), 0.32), ((-1.75, -0.95), 0.72), ((1.55, 1.75), 0.72), ((1.75, 2.25), 0.32)] {
        slab(&mut paint, (-0.9, 0.9), (y0, 1.0), z, w);
    }
    for x in [(-0.9, -0.82), (0.82, 0.9)] {
        slab(&mut paint, x, (0.32, 1.0), (-0.95, 1.0), w);
        slab(&mut paint, x, (0.72, 1.0), (1.0, 1.55), w);
    }
    slab(&mut paint, (-0.76, 0.76), (1.72, 1.78), (-0.6, 1.1), w);
    for x in [-0.78f32, 0.78] {
        for (z0, z1) in [(-0.95, -0.62), (0.25, 0.25), (1.55, 1.12)] {
            paint.tube(Vec3::new(x, 1.0, z0), Vec3::new(x * 0.96, 1.73, z1), (0.045, 0.045), 4, w);
        }
    }
    let inside = Vec3::new(0.0, 1.3, 0.25);
    // Windscreen and rear window: wide at the bottom, sloping in.
    for (bottom, top) in [(-0.95, -0.6), (1.55, 1.1)] {
        let (a, b) = (Vec3::new(0.76, 1.0, bottom), Vec3::new(0.73, 1.72, top));
        let flip = Vec3::new(-1.0, 1.0, 1.0);
        glass.quad([a * flip, a, b, b * flip], inside, w);
    }
    for x in [-0.785f32, 0.785] {
        let (a, b) = (Vec3::new(x, 1.0, -0.93), Vec3::new(x, 1.0, 1.53));
        glass.quad([a, b, Vec3::new(x * 0.96, 1.72, 1.08), Vec3::new(x * 0.96, 1.72, -0.58)], inside, w);
    }
    // Underneath, bumpers, grille, the wheel wells.
    slab(&mut body, (-0.86, 0.86), (0.26, 0.32), (-2.1, 2.1), c(DARK));
    for z in [(-2.3, -2.25), (2.25, 2.3)] {
        slab(&mut body, (-0.88, 0.88), (0.36, 0.56), z, c(TRIM));
    }
    slab(&mut body, (-0.42, 0.42), (0.62, 0.8), (-2.26, -2.25), c(DARK));
    for z in [(-1.75, -0.95), (1.0, 1.75)] {
        slab(&mut body, (-0.62, 0.62), (0.32, 0.72), z, c(DARK));
    }
    // Inside: the floor (up over the rear wheels), the firewall, the
    // dashboard (behind the windscreen), the lining under the roof, seats,
    // the wheel and pedals where the driver's hands and feet go.
    slab(&mut body, (-0.82, 0.82), (0.32, 0.42), (-0.95, 1.0), c(DARK));
    slab(&mut body, (-0.82, 0.82), (0.72, 0.8), (1.0, 1.55), c(DARK));
    slab(&mut body, (-0.82, 0.82), (0.42, 0.99), (-0.95, -0.93), c(DARK));
    slab(&mut body, (-0.82, 0.82), (1.0, 1.12), (-0.86, -0.62), c(DARK));
    slab(&mut body, (-0.74, 0.74), (1.69, 1.72), (-0.58, 1.08), c(TRIM));
    for x in [-0.38f32, 0.38] {
        slab(&mut body, (x - 0.25, x + 0.25), (0.42, 0.6), (-0.15, 0.45), c(SEAT));
        slab(&mut body, (x - 0.25, x + 0.25), (0.42, 1.25), (0.45, 0.53), c(SEAT));
    }
    slab(&mut body, (-0.7, 0.7), (0.8, 0.95), (1.05, 1.45), c(SEAT));
    slab(&mut body, (-0.7, 0.7), (0.8, 1.4), (1.45, 1.53), c(SEAT));
    let s = &SEDAN;
    steering_wheel(&mut body, (s.grips[0] + s.grips[1]) * 0.5, Vec3::new(-0.38, 1.03, -0.62));
    pedals(&mut body, s.feet, 0.42);
    for x in [-0.62f32, 0.62] {
        slab(&mut lamps, (x - 0.2, x + 0.2), (0.76, 0.9), (-2.265, -2.245), Color::WHITE);
        slab(&mut lamps, (x - 0.18, x + 0.18), (0.8, 0.9), (2.245, 2.265), srgb(220, 30, 30));
    }
    [body, paint, glass, lamps]
}

fn jeep() -> [Shape; 4] {
    let [mut body, mut paint, mut glass, mut lamps] = [(); 4].map(|_| Shape::default());
    let w = Color::WHITE;
    // The open tub: its sides (up over the rear wheels) and tailgate; the
    // bonnet between the front wheels, flat wings over them.
    for x in [(-0.92, -0.86), (0.86, 0.92)] {
        slab(&mut paint, x, (0.58, 1.38), (-0.82, 0.85), w);
        slab(&mut paint, x, (0.95, 1.38), (0.85, 1.85), w);
        slab(&mut paint, x, (0.58, 1.38), (1.85, 2.05), w);
    }
    slab(&mut paint, (-0.86, 0.86), (0.58, 1.38), (1.97, 2.05), w);
    slab(&mut paint, (-0.68, 0.68), (0.58, 1.25), (-2.05, -0.82), w);
    for x in [(-1.08, -0.68), (0.68, 1.08)] {
        slab(&mut paint, x, (0.96, 1.02), (-1.9, -0.82), w);
    }
    // Inside: the floor, the rear wheels' housings, firewall and dashboard,
    // seats front and back, the wheel and pedals.
    slab(&mut body, (-0.86, 0.86), (0.58, 0.68), (-0.82, 1.97), c(DARK));
    for x in [(-0.86, -0.6), (0.6, 0.86)] {
        slab(&mut body, x, (0.68, 0.98), (0.88, 1.82), c(DARK));
    }
    slab(&mut body, (-0.86, 0.86), (0.68, 1.1), (-0.82, -0.76), c(DARK));
    slab(&mut body, (-0.86, 0.86), (1.1, 1.36), (-0.82, -0.58), c(DARK));
    for x in [-0.42f32, 0.42] {
        slab(&mut body, (x - 0.22, x + 0.22), (0.68, 0.94), (-0.1, 0.48), c(SEAT));
        slab(&mut body, (x - 0.22, x + 0.22), (0.68, 1.62), (0.48, 0.56), c(SEAT));
    }
    slab(&mut body, (-0.58, 0.58), (0.68, 0.92), (1.05, 1.6), c(SEAT));
    slab(&mut body, (-0.58, 0.58), (0.68, 1.42), (1.6, 1.68), c(SEAT));
    let s = &JEEP;
    steering_wheel(&mut body, (s.grips[0] + s.grips[1]) * 0.5, Vec3::new(-0.42, 1.3, -0.6));
    pedals(&mut body, s.feet, 0.68);
    // Windscreen and its frame; the roll bar; bumpers and grille.
    let (a, b) = (Vec3::new(0.84, 1.38, -0.84), Vec3::new(0.84, 1.95, -0.98));
    let flip = Vec3::new(-1.0, 1.0, 1.0);
    glass.quad([a * flip, a, b, b * flip], Vec3::new(0.0, 1.6, 0.0), w);
    for x in [-0.87f32, 0.87] {
        body.tube(Vec3::new(x, 1.38, -0.84), Vec3::new(x, 1.97, -0.99), (0.035, 0.035), 5, c(DARK));
        body.tube(Vec3::new(x, 1.38, 0.62), Vec3::new(x, 2.05, 0.62), (0.045, 0.045), 6, c(DARK));
    }
    // The crossbars a hair thinner than the uprights they join.
    body.tube(Vec3::new(-0.87, 1.97, -0.99), Vec3::new(0.87, 1.97, -0.99), (0.031, 0.031), 5, c(DARK));
    body.tube(Vec3::new(-0.87, 2.05, 0.62), Vec3::new(0.87, 2.05, 0.62), (0.04, 0.04), 6, c(DARK));
    for z in [(-2.15, -2.05), (2.05, 2.12)] {
        slab(&mut body, (-0.95, 0.95), (0.5, 0.68), z, c(DARK));
    }
    slab(&mut body, (-0.5, 0.5), (0.75, 1.15), (-2.07, -2.05), c(DARK));
    for x in [-0.55f32, 0.55] {
        lamps.ball(Vec3::new(x, 1.02, -2.08), Vec3::splat(0.09), 1, Color::WHITE);
        slab(&mut lamps, (x - 0.12, x + 0.12), (0.8, 0.9), (2.12, 2.14), srgb(220, 30, 30));
    }
    [body, paint, glass, lamps]
}

fn motorcycle() -> [Shape; 4] {
    let [mut body, mut paint, mut glass, mut lamps] = [(); 4].map(|_| Shape::default());
    let w = Color::WHITE;
    paint.ball(Vec3::new(0.0, 1.0, -0.28), Vec3::new(0.15, 0.12, 0.3), 1, w);
    paint.ball(Vec3::new(0.0, 0.94, 0.58), Vec3::new(0.12, 0.08, 0.26), 1, w);
    paint.cuboid(Vec3::new(0.0, 0.72, -0.76), Vec3::new(0.08, 0.02, 0.2), Quat::from_rotation_x(0.3), w);
    // Frame, engine, seat, forks, exhaust, swingarm.
    let (head, low, back) = (Vec3::new(0.0, 1.05, -0.55), Vec3::new(0.0, 0.5, 0.0), Vec3::new(0.0, 0.92, 0.35));
    // A hair apart in size, so their sides don't lie in one plane where they meet.
    for (a, b, r) in [(head, low, 0.036), (head, back, 0.033), (low, back, 0.03)] {
        body.tube(a, b, (r, r), 5, c(TRIM));
    }
    slab(&mut body, (-0.16, 0.16), (0.38, 0.75), (-0.32, 0.14), c(TRIM));
    slab(&mut body, (-0.14, 0.14), (0.94, 1.02), (-0.05, 0.5), c(DARK));
    for x in [-0.07f32, 0.07] {
        body.tube(Vec3::new(x, 0.33, -0.72), Vec3::new(x, 1.12, -0.55), (0.025, 0.025), 5, c(METAL));
        body.tube(Vec3::new(x, 0.42, 0.0), Vec3::new(x, 0.33, 0.72), (0.025, 0.025), 5, c(TRIM));
    }
    body.tube(Vec3::new(0.15, 0.38, -0.05), Vec3::new(0.18, 0.55, 0.8), (0.04, 0.05), 6, c(METAL));
    // Handlebars where the rider's hands go, footpegs where the feet do.
    let s = &MOTORCYCLE;
    let bar = (s.grips[0] + s.grips[1]) * 0.5;
    body.tube(Vec3::new(0.0, 1.1, -0.54), bar, (0.03, 0.03), 5, c(METAL));
    body.tube(s.grips[0] - Vec3::X * 0.04, s.grips[1] + Vec3::X * 0.04, (0.018, 0.018), 5, c(METAL));
    for g in s.grips {
        body.tube(g - Vec3::X * 0.06, g + Vec3::X * 0.06, (0.026, 0.026), 6, c(DARK));
    }
    for f in s.feet {
        let peg = Vec3::new(f.x, f.y - 0.05, f.z);
        body.tube(peg * Vec3::new(0.4, 1.0, 1.0), peg + Vec3::X * f.x.signum() * 0.06, (0.02, 0.02), 5, c(METAL));
    }
    glass.quad(
        [Vec3::new(-0.13, 1.12, -0.63), Vec3::new(0.13, 1.12, -0.63), Vec3::new(0.11, 1.32, -0.58), Vec3::new(-0.11, 1.32, -0.58)],
        Vec3::new(0.0, 1.2, 0.0),
        w,
    );
    lamps.ball(Vec3::new(0.0, 1.0, -0.7), Vec3::splat(0.075), 1, Color::WHITE);
    slab(&mut lamps, (-0.06, 0.06), (0.92, 0.97), (0.84, 0.86), srgb(220, 30, 30));
    [body, paint, glass, lamps]
}

fn helicopter() -> [Shape; 4] {
    let [mut body, mut paint, mut glass, mut lamps] = [(); 4].map(|_| Shape::default());
    let w = Color::WHITE;
    // The hull low, the canopy over the cabin down to it (to see out of,
    // and in), the engine behind carrying the mast and the tail.
    let (hull, size) = (Vec3::new(0.0, 0.75, -0.2), Vec3::new(0.9, 0.45, 1.6));
    paint.ball(hull, size, 2, w);
    paint.ball(Vec3::new(0.0, 1.25, 0.8), Vec3::new(0.6, 0.45, 0.7), 1, w);
    paint.tube(Vec3::new(0.0, 1.2, 1.3), Vec3::new(0.0, 1.55, 5.15), (0.26, 0.1), 8, w);
    paint.cuboid(Vec3::new(0.0, 1.95, 5.05), Vec3::new(0.03, 0.42, 0.26), Quat::from_rotation_x(-0.25), w);
    paint.cuboid(Vec3::new(0.0, 1.48, 4.5), Vec3::new(0.55, 0.025, 0.14), Quat::IDENTITY, w);
    paint.cuboid(Vec3::new(0.0, 1.66, 0.6), Vec3::new(0.3, 0.12, 0.45), Quat::IDENTITY, w);
    glass.ball(Vec3::new(0.0, 1.35, -0.6), Vec3::new(0.88, 0.75, 1.15), 2, w);
    // Skids and their struts, the mast.
    for x in [-0.85f32, 0.85] {
        body.tube(Vec3::new(x, 0.05, -1.6), Vec3::new(x, 0.05, 1.3), (0.045, 0.045), 6, c(DARK));
        body.tube(Vec3::new(x, 0.05, -1.6), Vec3::new(x, 0.22, -1.85), (0.041, 0.041), 6, c(DARK));
        for z in [-0.8f32, 0.7] {
            body.tube(Vec3::new(x, 0.05, z), Vec3::new(x * 0.62, 0.5, z + 0.1), (0.035, 0.035), 5, c(DARK));
        }
    }
    body.tube(Vec3::new(0.0, 1.7, -0.1), Vec3::new(0.0, 2.36, -0.1), (0.06, 0.06), 6, c(DARK));
    // The cabin: lined inside, a floor, two seats, the panel and its
    // gauges, the stick between the pilot's knees and the lever by their
    // side, pedals, and a bulkhead behind.
    let mut lining = Shape::default();
    lining.ball(hull, size * 0.97, 2, c(TRIM));
    body.append(lining.inside_out());
    slab(&mut body, (-0.3, 0.3), (0.47, 0.5), (-0.95, 0.4), c(DARK));
    for x in [-0.25f32, 0.25] {
        slab(&mut body, (x - 0.2, x + 0.2), (0.5, 0.7), (-0.65, -0.25), c(SEAT));
        slab(&mut body, (x - 0.2, x + 0.2), (0.5, 1.3), (-0.25, -0.17), c(SEAT));
    }
    slab(&mut body, (-0.5, 0.5), (0.85, 1.08), (-1.35, -1.2), c(DARK));
    let s = &HELICOPTER;
    let [lever, stick] = s.grips;
    body.tube(Vec3::new(stick.x, 0.5, stick.z + 0.06), stick, (0.022, 0.022), 5, c(DARK));
    body.ball(stick, Vec3::splat(0.035), 0, c(TRIM));
    body.tube(Vec3::new(lever.x, 0.55, -0.25), lever, (0.022, 0.022), 5, c(DARK));
    body.ball(lever, Vec3::splat(0.035), 0, c(TRIM));
    pedals(&mut body, s.feet, 0.5);
    slab(&mut body, (-0.5, 0.5), (0.55, 1.3), (0.4, 0.45), c(DARK));
    for x in [-0.35f32, -0.2, 0.0, 0.2] {
        lamps.ball(Vec3::new(x, 1.0, -1.19), Vec3::splat(0.03), 0, if x < 0.0 { srgb(120, 230, 140) } else { Color::WHITE });
    }
    lamps.ball(Vec3::new(-0.9, 0.95, -0.2), Vec3::splat(0.05), 0, srgb(230, 30, 30));
    lamps.ball(Vec3::new(0.9, 0.95, -0.2), Vec3::splat(0.05), 0, srgb(40, 220, 60));
    lamps.ball(Vec3::new(0.0, 1.6, 5.2), Vec3::splat(0.05), 0, Color::WHITE);
    [body, paint, glass, lamps]
}

/// The helicopter's rotors: three long blades round a hub (turning about
/// y), and the tail's two (about x).
fn rotors() -> (Shape, Shape) {
    let mut main = Shape::default();
    main.ball(Vec3::ZERO, Vec3::new(0.16, 0.08, 0.16), 1, c(DARK));
    for k in 0..3 {
        let rot = Quat::from_rotation_y(k as f32 * TAU / 3.0);
        main.cuboid(rot * Vec3::X * (ROTOR * 0.5 + 0.1), Vec3::new(ROTOR * 0.5, 0.015, 0.12), rot, c(DARK));
    }
    let mut tail = Shape::default();
    for k in 0..2 {
        // A hair apart, so their sides aren't drawn in one place.
        tail.cuboid(Vec3::X * (0.01 * k as f32), Vec3::new(0.02, 0.6, 0.06), Quat::from_rotation_x(k as f32 * PI / 2.0), c(DARK));
    }
    (main, tail)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// A closed box from `lo` to `hi`, wound outwards.
    fn block(lo: Vec3, hi: Vec3) -> Vec<[Vec3; 3]> {
        let c = |x: usize, y: usize, z: usize| Vec3::new([lo.x, hi.x][x], [lo.y, hi.y][y], [lo.z, hi.z][z]);
        let quads = [
            [c(0, 0, 0), c(0, 0, 1), c(0, 1, 1), c(0, 1, 0)],
            [c(1, 0, 0), c(1, 1, 0), c(1, 1, 1), c(1, 0, 1)],
            [c(0, 0, 0), c(1, 0, 0), c(1, 0, 1), c(0, 0, 1)],
            [c(0, 1, 0), c(0, 1, 1), c(1, 1, 1), c(1, 1, 0)],
            [c(0, 0, 0), c(0, 1, 0), c(1, 1, 0), c(1, 0, 0)],
            [c(0, 0, 1), c(1, 0, 1), c(1, 1, 1), c(0, 1, 1)],
        ];
        quads.iter().flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]).collect()
    }

    /// A floor 2 km across at 0, and whatever else.
    fn floor(extra: Vec<[Vec3; 3]>) -> CollisionWorld {
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let (a, b, c, d) = (at(-1000.0, -1000.0), at(1000.0, -1000.0), at(1000.0, 1000.0), at(-1000.0, 1000.0));
        let mut tris = vec![[a, c, b], [a, d, c]];
        tris.extend(extra);
        CollisionWorld::new(tris, 2.0)
    }

    fn run(v: &mut Vehicle, world: &mut CollisionWorld, c: Controls, seconds: f32) {
        for _ in 0..(seconds / DT) as usize {
            v.step(world, c, true, DT);
        }
    }

    const AHEAD: Controls = Controls {
        throttle: 1.0,
        steer: 0.0,
        lift: 0.0,
        handbrake: false,
        boost: false,
        shift: 0,
        manual: false,
        handling: Handling::DEFAULT,
    };
    const BRAKE: Controls = Controls { throttle: -1.0, ..AHEAD };
    const NOTHING: Controls = Controls { throttle: 0.0, ..AHEAD };

    #[test]
    fn wheels_speed_up_steer_stop_and_stay_stopped() {
        for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
            let mut world = floor(Vec::new());
            let mut v = Vehicle::new(kind, Vec3::new(0.0, 0.3, 0.0), Quat::IDENTITY);
            run(&mut v, &mut world, NOTHING, 1.0);
            assert!(v.grounded && v.pos.y.abs() < 0.05 && v.vel.length() < 0.05, "{kind:?} settled at {} going {}", v.pos, v.vel);
            run(&mut v, &mut world, AHEAD, 6.0);
            let top = kind.spec().top;
            assert!(v.speed() > 0.6 * top && v.grounded && v.pos.y.abs() < 0.1, "{kind:?}: {} m/s at {}", v.speed(), v.pos);
            assert!(v.ahead().distance(Vec3::NEG_Z) < 0.02 && v.pos.x.abs() < 0.1, "{kind:?} wandered to {}", v.pos);
            // Steering right turns it right; the motorcycle leans into it.
            run(&mut v, &mut world, Controls { steer: 1.0, ..AHEAD }, 1.0);
            assert!(v.ahead().x > 0.25, "{kind:?} heading {}", v.ahead());
            if kind == Kind::Motorcycle {
                assert!(v.lean < -0.1, "leaning {}", v.lean);
            }
            // Braking stops it, and stopped it stays.
            let mut t = 0.0;
            while v.speed() > 0.05 {
                run(&mut v, &mut world, BRAKE, DT);
                t += DT;
                assert!(t < 4.0, "{kind:?} still going {}", v.vel);
            }
            run(&mut v, &mut world, NOTHING, 0.5);
            assert!(v.vel.length() < 0.05, "{kind:?} still going {}", v.vel);
            let at = v.pos;
            run(&mut v, &mut world, NOTHING, 2.0);
            assert!(v.pos.distance(at) < 0.05 && v.grounded, "{kind:?} crept from {at} to {}", v.pos);
            // Backing up.
            run(&mut v, &mut world, BRAKE, 2.0);
            assert!(v.speed() < -2.0, "{kind:?} reversing at {}", v.speed());
        }
    }

    #[test]
    fn walls_stop_cars_however_fast() {
        // A maze's thin wall across the way, far enough to get going.
        for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
            let mut world = floor(block(Vec3::new(-30.0, 0.0, -300.25), Vec3::new(30.0, 3.0, -300.0)));
            let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
            let mut fastest = 0.0f32;
            for _ in 0..(20.0 / DT) as usize {
                v.step(&mut world, Controls { boost: true, ..AHEAD }, true, DT);
                fastest = fastest.max(v.speed());
                let nose = v.spec().feel.iter().map(|(c, r)| (v.pos + v.rot * *c).z - r).fold(f32::MAX, f32::min);
                assert!(nose > -300.05, "{kind:?} through the wall: nose at {nose} going {}", v.speed());
            }
            // Flat out with Shift, faster than its top speed without.
            assert!(fastest > kind.spec().top && v.speed().abs() < 0.5, "{kind:?}: fastest {fastest}, now {}", v.speed());
        }
    }

    #[test]
    fn gearboxes_change_up_through_the_gears_and_back_down() {
        for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
            let s = kind.spec();
            let mut world = floor(Vec::new());
            let mut v = Vehicle::new(kind, Vec3::new(0.0, 0.0, 950.0), Quat::IDENTITY);
            run(&mut v, &mut world, NOTHING, 0.5);
            assert!(v.gear == 1 && (v.rev - IDLE).abs() < 0.02, "{kind:?} idling in {} at {}", v.gear, v.rev);
            // Flat out: up a gear at a time, each one pulling less than the
            // last, the revs never over the red line; in top, its top speed.
            let (mut gear, mut changes, mut t) = (1, Vec::new(), 0.0);
            let mut pulls = vec![0.0f32; s.gears.len()];
            while t < 40.0 {
                let before = v.speed();
                run(&mut v, &mut world, AHEAD, DT);
                t += DT;
                assert!(v.rev < 1.0 && v.gear >= gear && v.gear <= gear + 1, "{kind:?}: gear {} at {} revs", v.gear, v.rev);
                if v.gear != gear {
                    changes.push((t, before));
                    gear = v.gear;
                }
                let k = v.gear as usize - 1;
                pulls[k] = pulls[k].max((v.speed() - before) / DT);
            }
            assert_eq!(gear as usize, s.gears.len(), "{kind:?} changed at {changes:?}");
            assert!(pulls.windows(2).all(|p| p[1] < p[0]), "{kind:?} pulls {pulls:?}");
            assert!((v.speed() - s.top).abs() < 0.03 * s.top, "{kind:?} tops out at {} not {}", v.speed(), s.top);
            // To 100 km/h in a few seconds; the motorcycle first.
            let to_100 = changes.iter().map(|c| c.0).zip(changes.iter().map(|c| c.1)).find(|(_, v)| *v > 27.8).map(|c| c.0);
            eprintln!("{kind:?}: changes at {changes:.1?}, pulls {pulls:.1?}, past 100 km/h by {to_100:?}");
            // Let go: it slows, coming down through the gears to a stop.
            let mut t = 0.0;
            while v.speed() > 0.05 {
                let gear = v.gear;
                run(&mut v, &mut world, NOTHING, DT);
                t += DT;
                assert!(v.gear <= gear && v.gear >= 1 && t < 60.0, "{kind:?} coasting in {} at {} m/s", v.gear, v.speed());
            }
            assert_eq!(v.gear, 1, "{kind:?} stopped in gear {}", v.gear);
            // Back: reverse; ahead again, first.
            run(&mut v, &mut world, BRAKE, 1.5);
            assert!(v.gear == -1 && v.speed() < -1.0, "{kind:?} backing in {} at {}", v.gear, v.speed());
            run(&mut v, &mut world, AHEAD, 2.0);
            assert!(v.gear >= 1 && v.speed() > 1.0, "{kind:?} ahead again in {} at {}", v.gear, v.speed());
        }
        // The motorcycle's the quickest away, then the sedan, then the jeep
        // (which wins the first few metres).
        let time_to = |kind: Kind, speed: f32| {
            let mut world = floor(Vec::new());
            let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
            let mut t = 0.0;
            while v.speed() < speed && t < 60.0 {
                run(&mut v, &mut world, AHEAD, DT);
                t += DT;
            }
            t
        };
        let [bike, sedan, jeep] = [Kind::Motorcycle, Kind::Sedan, Kind::Jeep].map(|k| time_to(k, 25.0));
        assert!(bike < sedan && sedan < jeep && bike > 2.0 && jeep < 12.0, "to 90 km/h: {bike:.1} {sedan:.1} {jeep:.1} s");
        assert!(time_to(Kind::Jeep, 6.0) < time_to(Kind::Sedan, 6.0));
    }

    #[test]
    fn gears_changed_by_hand_stay_where_they_are_put() {
        let mut world = floor(Vec::new());
        let manual = Controls { manual: true, ..AHEAD };
        let s = Kind::Sedan.spec();
        // Left in first, it runs up to the red line and no faster.
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, manual, 6.0);
        assert!(v.gear == 1 && (v.speed() - s.gears[0]).abs() < 0.6 && v.rev > 0.9, "in {} at {} m/s, {} revs", v.gear, v.speed(), v.rev);
        // Up one: it pulls on; down again at speed, the engine holds it back.
        v.step(&mut world, Controls { shift: 1, ..manual }, true, DT);
        run(&mut v, &mut world, manual, 4.0);
        assert!(v.gear == 2 && v.speed() > s.gears[0] + 3.0, "in {} at {} m/s", v.gear, v.speed());
        // Pulling away in top: it does, slowly, the clutch slipping.
        let mut top = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        for _ in 0..s.gears.len() {
            top.step(&mut world, Controls { shift: 1, throttle: 0.0, ..manual }, true, DT);
        }
        run(&mut top, &mut world, manual, 3.0);
        let mut first = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut first, &mut world, AHEAD, 3.0);
        assert!(top.gear as usize == s.gears.len() && top.speed() > 2.0 && top.speed() < 0.6 * first.speed(), "{} against {}", top.speed(), first.speed());
        // No further than the gears go.
        top.step(&mut world, Controls { shift: 1, ..manual }, true, DT);
        v.step(&mut world, Controls { shift: -1, ..manual }, true, DT);
        v.step(&mut world, Controls { shift: -1, ..manual }, true, DT);
        assert_eq!((top.gear as usize, v.gear), (s.gears.len(), 1));
    }

    /// A slope up from z = -5, `degrees` steep and 400 m wide (z up to -200).
    fn slope(degrees: f32) -> Vec<[Vec3; 3]> {
        let rise = degrees.to_radians().tan();
        let at = |x: f32, z: f32| Vec3::new(x, (-5.0 - z) * rise, z);
        let (a, b, c, d) = (at(-200.0, -5.0), at(200.0, -5.0), at(200.0, -200.0), at(-200.0, -200.0));
        vec![[a, b, c], [a, c, d]]
    }

    #[test]
    fn steep_slopes_spin_wheels_and_slide_parked_cars() {
        // From a standstill at the foot of the slope: how high each gets.
        let climb = |kind: Kind, degrees: f32| {
            let mut world = floor(slope(degrees));
            let mut v = Vehicle::new(kind, Vec3::new(0.0, 0.0, -1.0), Quat::IDENTITY);
            run(&mut v, &mut world, AHEAD, 6.0);
            v.pos.y
        };
        // All three get up 20°; the jeep, with all its wheels pulling, 35°,
        // where the sedan's spin.
        for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
            assert!(climb(kind, 20.0) > 6.0, "{kind:?} got {} m up 20°", climb(kind, 20.0));
        }
        let (sedan, jeep) = (climb(Kind::Sedan, 35.0), climb(Kind::Jeep, 35.0));
        assert!(jeep > 6.0 && sedan < 2.0, "up 35°: the jeep {jeep} m, the sedan {sedan} m");
        // Parked across a slope it stays; across one too steep it slides
        // down sideways.
        for (degrees, slides) in [(30.0f32, false), (50.0, true)] {
            let mut world = floor(slope(degrees));
            let rise = degrees.to_radians().tan();
            let mut v = Vehicle::new(Kind::Jeep, Vec3::new(0.0, 45.0 * rise + 0.3, -50.0), Quat::from_rotation_y(PI / 2.0));
            run(&mut v, &mut world, NOTHING, 1.5);
            let at = v.pos;
            run(&mut v, &mut world, NOTHING, 2.0);
            let slid = v.pos.distance(at);
            assert!(v.grounded || slides, "off the {degrees}° slope at {}", v.pos);
            assert_eq!(slid > 1.0, slides, "{degrees}°: slid {slid} m (from {at} to {})", v.pos);
            assert!(slides || slid < 0.05, "{degrees}°: crept {slid} m");
        }
    }

    #[test]
    fn tyres_only_hold_so_much() {
        let mut world = floor(Vec::new());
        // Going sideways fast (thrown, landed askew): it slides to a stop
        // over a second or so, not at once; the handbrake lets it go further.
        let slide = |handbrake: bool, world: &mut CollisionWorld| {
            let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
            run(&mut v, world, NOTHING, 0.5);
            v.vel = Vec3::X * 18.0;
            let (mut t, mut most) = (0.0, 0.0f32);
            while v.vel.length() > 0.5 && t < 20.0 {
                run(&mut v, world, Controls { handbrake, ..NOTHING }, DT);
                most = most.max(v.slide);
                t += DT;
            }
            assert!(v.ahead().distance(Vec3::NEG_Z) < 0.05 && v.grounded, "turned to {}", v.ahead());
            (t, v.pos.x, most)
        };
        let (t, far, most) = slide(false, &mut world);
        assert!((0.6..1.5).contains(&t) && (5.0..14.0).contains(&far) && most > 15.0, "slid {far} m in {t} s (sliding at {most})");
        let (t2, far2, _) = slide(true, &mut world);
        assert!(t2 > 1.8 * t && far2 > 1.8 * far, "with the handbrake {far2} m in {t2} s");
        // Round a bend at speed it holds its line: little sliding.
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, AHEAD, 5.0);
        run(&mut v, &mut world, Controls { steer: 1.0, ..AHEAD }, 1.5);
        let across = v.vel.dot(v.ahead().cross(Vec3::Y)).abs();
        assert!(v.slide < 2.5 && across < 2.5 && v.speed() > 15.0, "sliding at {} round the bend at {}", v.slide, v.speed());
        // Pulling away hard, the sedan's wheels spin a little; the jeep's don't.
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, Controls { boost: true, ..AHEAD }, 0.5);
        let mut jeep = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
        run(&mut jeep, &mut world, AHEAD, 0.5);
        assert!(v.slide > 0.5 && jeep.slide < 0.2, "spinning at {} and {}", v.slide, jeep.slide);
    }

    #[test]
    fn a_glancing_wall_turns_it_along_the_wall() {
        // A long wall along x = 6; coming at it at 30°.
        let mut world = floor(block(Vec3::new(6.0, 0.0, -400.0), Vec3::new(7.0, 3.0, 100.0)));
        for kind in [Kind::Sedan, Kind::Jeep] {
            let mut v = Vehicle::new(kind, Vec3::new(-12.0, 0.0, 0.0), Quat::from_rotation_y(-PI / 6.0));
            run(&mut v, &mut world, AHEAD, 4.0);
            // Along it now (heading -z, near enough), still going.
            let f = v.ahead();
            assert!(f.z < -0.95 && v.speed() > 8.0, "{kind:?} heading {f} at {} m/s", v.speed());
            assert!(v.pos.x < 6.0 && v.pos.x > 3.0 && v.pos.z < -30.0, "{kind:?} at {}", v.pos);
        }
    }

    #[test]
    fn what_it_rams_gives_way_by_its_weight() {
        // Into a box in its way at 15 m/s: a crate hardly slows it; another
        // car takes half its speed; and each gets as much back.
        let hit = |mass: f32| {
            let mut world = floor(Vec::new());
            let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
            run(&mut v, &mut world, NOTHING, 0.3);
            v.vel = Vec3::NEG_Z * 15.0;
            let half = Vec3::new(0.9, 0.6, 0.9);
            world.boxes.push(Obb { pos: Vec3::new(0.0, 0.6, -5.0), rot: Quat::IDENTITY, half, vel: Vec3::ZERO, spin: Vec3::ZERO, mass, form: Form::Cuboid });
            let mut impulse = 0.0;
            for _ in 0..12 {
                v.step(&mut world, NOTHING, true, DT);
                impulse += v.bumps.iter().filter(|b| b.body == Some(0)).map(|b| b.impulse).sum::<f32>();
                if impulse > 0.0 {
                    break;
                }
            }
            (v.speed(), impulse)
        };
        let (after, impulse) = hit(30.0);
        assert!(after > 13.5 && (300.0..900.0).contains(&impulse), "a crate: {after} m/s after, {impulse} Ns");
        let (after, impulse) = hit(1000.0);
        assert!((3.0..9.0).contains(&after) && impulse > 6000.0, "a car: {after} m/s after, {impulse} Ns");
        // Knocked on the corner, it's shoved and set turning.
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, NOTHING, 0.3);
        v.knock(Vec3::new(0.0, 0.6, -2.2), Vec3::X * 6.0);
        let before = heading(&v);
        run(&mut v, &mut world, NOTHING, 0.3);
        assert!(v.pos.x > 0.3 && heading(&v) < before - 0.1, "at {} turned {}", v.pos, heading(&v) - before);
    }

    #[test]
    fn water_drags_and_drowns_engines() {
        let speed = |water: f32| {
            let mut world = floor(Vec::new());
            world.water = water;
            let mut v = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
            run(&mut v, &mut world, AHEAD, 8.0);
            (v.speed(), v.rev)
        };
        let ((dry, _), (ford, _), (deep, revs)) = (speed(f32::NEG_INFINITY), speed(0.4), speed(1.6));
        assert!(dry > 20.0 && (3.0..0.6 * dry).contains(&ford), "dry {dry}, fording {ford}");
        assert!(deep < 0.05 && revs < 0.01, "in deep water {deep} m/s at {revs} revs");
        // The helicopter can't take off from under it, nor fly through it.
        let mut world = floor(Vec::new());
        world.water = 3.0;
        let mut v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, Controls { lift: 1.0, ..NOTHING }, 6.0);
        assert!(v.pos.y < 0.1 && v.rotor < 0.05, "at {} rotor {}", v.pos, v.rotor);
    }

    #[test]
    fn rotors_hit_what_they_reach() {
        let mut v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
        let who = Who::Creature(Entity::from_raw_u32(3).unwrap());
        let side = crate::enemies::Side::Enemy;
        let fly = |x: f32, y: f32| Hitbox { who, part: 0, side, a: Vec3::new(x, y, 0.0), b: Vec3::new(x, y, 0.0), r: 0.5 };
        // At the rotor's height within its reach; beyond it; under it.
        let boxes = [fly(3.0, 2.5), fly(6.0, 2.5), fly(3.0, 1.0)];
        assert!(v.strikes(&boxes).is_empty(), "the rotor's still");
        v.rotor = 1.0;
        let hits = v.strikes(&boxes);
        assert!(hits.len() == 1 && hits[0].0 == 0 && hits[0].1 > 30.0 && hits[0].2.x > 3.0, "{hits:?}");
        // Its tips stop at walls: it can't be flown into one, rotor first.
        let mut world = floor(block(Vec3::new(-30.0, 0.0, -40.5), Vec3::new(30.0, 30.0, -40.0)));
        let mut v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, Controls { lift: 1.0, ..NOTHING }, 4.0);
        run(&mut v, &mut world, AHEAD, 8.0);
        assert!(v.pos.z > -40.0 + ROTOR - 0.3 && v.pos.z < -30.0, "at {}", v.pos);
    }

    #[test]
    fn helicopters_sit_on_slopes_as_they_lie() {
        let mut world = floor(slope(15.0));
        let rise = 15f32.to_radians().tan();
        let mut v = Vehicle::new(Kind::Helicopter, Vec3::new(0.0, 45.0 * rise + 2.0, -50.0), Quat::IDENTITY);
        v.rotor = 1.0;
        for _ in 0..(6.0 / DT) as usize {
            v.step(&mut world, Controls { lift: -1.0, ..NOTHING }, true, DT);
        }
        let up = v.rot * Vec3::Y;
        let normal = Vec3::new(0.0, 1.0, rise).normalize();
        assert!(v.grounded && up.angle_between(normal) < 0.03, "lying {up}, the slope {normal}");
    }

    #[test]
    fn cars_climb_ramps_and_park_on_them() {
        // A 15° ramp up from z = -5 to -35, and level beyond.
        let slope = 15f32.to_radians().tan();
        let at = |x: f32, z: f32| Vec3::new(x, ((-5.0 - z).max(0.0) * slope).min(30.0 * slope), z);
        let mut tris = Vec::new();
        for (z0, z1) in [(-5.0, -35.0), (-35.0, -90.0)] {
            let (a, b, c, d) = (at(-10.0, z0), at(10.0, z0), at(10.0, z1), at(-10.0, z1));
            tris.extend([[a, b, c], [a, c, d]]);
        }
        let mut world = floor(tris);
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, AHEAD, 2.5);
        assert!(v.pos.z < -10.0 && v.pos.z > -30.0 && v.grounded, "at {}", v.pos);
        assert!((v.rot * Vec3::Y).y < 0.98, "not tilted with the ramp");
        // Let go on the slope: it stops, and stays.
        run(&mut v, &mut world, NOTHING, 3.0);
        let at = v.pos;
        run(&mut v, &mut world, NOTHING, 2.0);
        assert!(v.pos.distance(at) < 0.05, "rolled from {at} to {}", v.pos);
        // And on up to the top.
        let mut t = 0.0;
        while v.pos.z > -40.0 {
            run(&mut v, &mut world, AHEAD, DT);
            t += DT;
            assert!(t < 5.0, "only got to {}", v.pos);
        }
        assert!((v.pos.y - 30.0 * slope).abs() < 0.1, "at {}", v.pos);
    }

    /// Which way it faces, as an angle about y.
    fn heading(v: &Vehicle) -> f32 {
        let f = v.ahead();
        (-f.x).atan2(-f.z)
    }

    #[test]
    fn in_the_air_they_keep_turning() {
        // Thrown up spinning: it keeps spinning about its middle, which
        // falls straight down; down, it lands on its wheels.
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Sedan, Vec3::new(0.0, 30.0, 0.0), Quat::IDENTITY);
        v.ang = Vec3::new(0.0, 1.5, 0.0);
        let mid = |v: &Vehicle| v.pos + v.rot * v.spec().middle();
        let start = mid(&v);
        run(&mut v, &mut world, NOTHING, 0.5);
        assert!((heading(&v) - 0.75).abs() < 0.05, "turned {}", heading(&v));
        assert!(Vec2::new(mid(&v).x - start.x, mid(&v).z - start.z).length() < 0.01, "its middle moved to {}", mid(&v));
        run(&mut v, &mut world, NOTHING, 4.0);
        assert!(v.grounded && (v.rot * Vec3::Y).y > 0.99, "landed {:?}", v.rot);
        // Turning on the ground, then off the edge of it: on turning.
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, AHEAD, 2.0);
        run(&mut v, &mut world, Controls { steer: 1.0, ..AHEAD }, 1.0);
        let rate = v.turning;
        assert!(rate < -0.2 && (v.ang.y - rate).abs() < 0.05, "turning {rate}, spinning {}", v.ang);
        v.pos.y += 8.0;
        let before = heading(&v);
        run(&mut v, &mut world, NOTHING, 0.3);
        let turned = heading(&v) - before;
        assert!(!v.grounded && (turned - rate * 0.3).abs() < 0.05, "turned {turned} in the air, at {rate} before");
    }

    #[test]
    fn upside_down_they_stay_until_turned_back_over() {
        for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
            let mut world = floor(Vec::new());
            let mut v = Vehicle::new(kind, Vec3::new(0.0, 2.5, 0.0), Quat::from_rotation_z(PI * 0.97));
            // Left alone, it lies there.
            run(&mut v, &mut world, NOTHING, 4.0);
            assert!(v.overturned() && (v.rot * Vec3::Y).y < 0.0, "{kind:?} up {}", v.rot * Vec3::Y);
            v.flip();
            let mut t = 0.0;
            while !(v.grounded && (v.rot * Vec3::Y).y > 0.95) {
                run(&mut v, &mut world, NOTHING, DT);
                t += DT;
                assert!(t < 8.0, "{kind:?} still upset at {} up {}", v.pos, v.rot * Vec3::Y);
            }
            run(&mut v, &mut world, NOTHING, 2.0);
            assert!(v.pos.y.abs() < 0.05 && v.vel.length() < 0.1, "{kind:?} at {}", v.pos);
            assert!(!v.overturned() && !v.flipping(), "{kind:?} still flipping");
        }
    }

    #[test]
    fn they_turn_faster_at_speed_with_more_grip() {
        // Flat out round a bend for a second: how far round it gets.
        let turned = |grip: f32| {
            let mut world = floor(Vec::new());
            let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
            let fast = Controls { handling: Handling { grip, ..Handling::DEFAULT }, ..AHEAD };
            run(&mut v, &mut world, fast, 5.0);
            let (speed, before) = (v.speed(), heading(&v));
            run(&mut v, &mut world, Controls { steer: 1.0, ..fast }, 1.0);
            (before - heading(&v), speed)
        };
        let (slow, speed) = turned(10.0);
        let (fast, _) = turned(Handling::DEFAULT.grip);
        let (faster, _) = turned(40.0);
        assert!(speed > 20.0 && fast > slow * 1.6 && faster > fast * 1.3, "at {speed} m/s: {slow} {fast} {faster} rad");
    }

    #[test]
    fn steering_by_the_camera_brings_the_nose_round_to_it() {
        for (kind, look) in [(Kind::Sedan, 1.2f32), (Kind::Sedan, -2.5), (Kind::Motorcycle, 2.0), (Kind::Helicopter, -1.5)] {
            let mut world = floor(Vec::new());
            let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
            let lift = if kind == Kind::Helicopter { 1.0 } else { 0.0 };
            run(&mut v, &mut world, Controls { lift, ..NOTHING }, 3.0);
            let mut worst: f32 = 0.0;
            for k in 0..(8.0 / DT) as usize {
                let c = Controls { steer: v.steer_toward(look), lift: 0.0, ..AHEAD };
                v.step(&mut world, c, true, DT);
                let off = (look - heading(&v) + PI).rem_euclid(TAU) - PI;
                if k as f32 * DT > 5.0 {
                    worst = worst.max(off.abs());
                }
            }
            assert!(worst < 0.05, "{kind:?} looking {look}: still {worst} rad off, heading {}", heading(&v));
        }
    }

    #[test]
    fn helicopters_take_off_hover_fly_and_land() {
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
        // Spinning up on the ground, it stays put.
        run(&mut v, &mut world, NOTHING, 3.0);
        assert!(v.grounded && v.pos.y.abs() < 0.02 && v.rotor > 0.99, "at {} rotor {}", v.pos, v.rotor);
        run(&mut v, &mut world, Controls { lift: 1.0, ..NOTHING }, 2.0);
        assert!(v.pos.y > 6.0 && !v.grounded, "only up to {}", v.pos.y);
        // Left alone, it hovers.
        run(&mut v, &mut world, NOTHING, 2.0);
        let high = v.pos.y;
        run(&mut v, &mut world, NOTHING, 2.0);
        assert!((v.pos.y - high).abs() < 0.3, "drifted from {high} to {}", v.pos.y);
        // Ahead, nose down; then turning right.
        run(&mut v, &mut world, AHEAD, 4.0);
        assert!(v.pos.z < -40.0 && (v.pos.y - high).abs() < 1.0 && v.tilt.x < -0.05, "at {} tilt {}", v.pos, v.tilt);
        run(&mut v, &mut world, Controls { steer: 1.0, ..AHEAD }, 1.0);
        assert!(v.ahead().x > 0.5, "heading {}", v.ahead());
        // Down to land.
        let mut t = 0.0;
        while !v.grounded {
            run(&mut v, &mut world, Controls { lift: -1.0, ..NOTHING }, DT);
            t += DT;
            assert!(t < 8.0, "still up at {}", v.pos);
        }
        run(&mut v, &mut world, NOTHING, 1.0);
        assert!(v.pos.y.abs() < 0.02 && v.vel.length() < 0.3, "landed at {} going {}", v.pos, v.vel);
        // Empty, high up: the rotor winds down and it drops.
        let mut v = Vehicle::new(Kind::Helicopter, Vec3::new(0.0, 30.0, 0.0), Quat::IDENTITY);
        v.rotor = 1.0;
        for _ in 0..(12.0 / DT) as usize {
            v.step(&mut world, NOTHING, false, DT);
        }
        assert!(v.grounded && v.pos.y.abs() < 0.05 && v.rotor < 0.01, "at {} rotor {}", v.pos, v.rotor);
    }

    /// Do two triangles in one plane (in its coordinates) overlap by more
    /// than their edges?
    fn overlap(a: &[Vec2; 3], b: &[Vec2; 3]) -> bool {
        for (s, o) in [(a, b), (b, a)] {
            for k in 0..3 {
                let e = s[(k + 1) % 3] - s[k];
                let axis = Vec2::new(-e.y, e.x);
                let range = |t: &[Vec2; 3]| {
                    t.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.dot(axis)), hi.max(p.dot(axis))))
                };
                let ((alo, ahi), (blo, bhi)) = (range(s), range(o));
                if ahi <= blo || bhi <= alo {
                    return false;
                }
            }
        }
        true
    }

    #[test]
    fn nothing_in_the_models_is_drawn_twice() {
        // Faces in one plane, facing one way (glass both ways, as it's
        // drawn), overlapping: they'd flicker.
        let builds: [fn() -> [Shape; 4]; 4] = [motorcycle, sedan, jeep, helicopter];
        let mut wrong = Vec::new();
        for (kind, build) in Kind::ALL.into_iter().zip(builds) {
            let parts = build();
            let mut tris: Vec<[Vec3; 3]> = Vec::new();
            for (k, part) in parts.iter().enumerate() {
                for t in part.triangles() {
                    tris.push(t);
                    if k == 2 {
                        tris.push([t[0], t[2], t[1]]);
                    }
                }
            }
            let mut planes: std::collections::BTreeMap<(i64, i64, i64, i64), Vec<[Vec3; 3]>> = Default::default();
            for t in tris {
                let Some(n) = (t[1] - t[0]).cross(t[2] - t[0]).try_normalize() else { continue };
                let q = |v: f32| (v * 500.0).round() as i64;
                planes.entry((q(n.x), q(n.y), q(n.z), q(n.dot(t[0])))).or_default().push(t);
            }
            let mut found = Vec::new();
            for tris in planes.values() {
                let n = (tris[0][1] - tris[0][0]).cross(tris[0][2] - tris[0][0]).normalize();
                let (u, v) = (n.any_orthonormal_vector(), n.cross(n.any_orthonormal_vector()));
                let flat: Vec<[Vec2; 3]> = tris
                    .iter()
                    .map(|t| {
                        let c = (t[0] + t[1] + t[2]) / 3.0;
                        t.map(|p| {
                            let p = p + (c - p).normalize_or_zero() * 0.005;
                            Vec2::new(p.dot(u), p.dot(v))
                        })
                    })
                    .collect();
                for i in 0..flat.len() {
                    for j in i + 1..flat.len() {
                        if overlap(&flat[i], &flat[j]) {
                            found.push(format!("{:?} and {:?}", tris[i], tris[j]));
                        }
                    }
                }
            }
            if !found.is_empty() {
                let some: Vec<String> = found.iter().take(4).cloned().collect();
                wrong.push(format!("{kind:?}: {} pairs, e.g.\n{}", found.len(), some.join("\n")));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn running_into_creatures_hurts_them_only_at_speed() {
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        let who = Who::Creature(Entity::from_raw_u32(3).unwrap());
        let side = crate::enemies::Side::Enemy;
        let walker = |z: f32| Hitbox { who, part: 0, side, a: Vec3::new(0.0, 0.4, z), b: Vec3::new(0.0, 1.5, z), r: 0.45 };
        let boxes = [walker(-2.6), walker(-6.0)];
        v.vel = Vec3::NEG_Z * 15.0;
        let hits = v.strikes(&boxes);
        assert_eq!(hits.len(), 1, "{hits:?}");
        let (k, damage, throw) = hits[0];
        assert!(k == 0 && damage > 40.0 && throw.z < -5.0 && throw.y > 0.0, "{hits:?}");
        v.vel = Vec3::NEG_Z * 1.0;
        assert!(v.strikes(&boxes).is_empty());
    }

    #[test]
    fn getting_out_finds_room() {
        // Out of the driver's door, unless there's a wall there.
        let mut world = floor(Vec::new());
        let v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        let out = v.way_out(&mut world).expect("room");
        assert!(out.x < -1.0 && (out.y - (HALF + RADIUS)).abs() < 0.1, "{out}");
        let mut world = floor(block(Vec3::new(-1.6, 0.0, -5.0), Vec3::new(-1.0, 3.0, 5.0)));
        let out = v.way_out(&mut world).expect("room");
        assert!(out.x > 1.0, "{out}");
    }

    #[test]
    fn parking_finds_level_room_for_each() {
        // A big block beside the start, and the start on the floor.
        let mut world = floor(block(Vec3::new(3.0, 0.0, -20.0), Vec3::new(30.0, 4.0, 20.0)));
        let spots = parking(&mut world, Vec3::ZERO, Vec3::NEG_Z, &Kind::ALL);
        assert_eq!(spots.len(), 4, "{spots:?}");
        let mut scratch = Vec::new();
        for (k, (kind, at, rot)) in spots.iter().enumerate() {
            assert!(at.y.abs() < 0.01 && at.length() > 5.0, "{kind:?} at {at}");
            let v = Vehicle::new(*kind, *at, *rot);
            for b in v.boxes() {
                assert!(!physics::overlaps(&mut world, &b, &mut scratch), "{kind:?} in the block at {at}");
                for (other, oat, orot) in &spots[k + 1..] {
                    let o = Vehicle::new(*other, *oat, *orot);
                    world.boxes = o.boxes().collect();
                    assert!(!physics::overlaps(&mut world, &b, &mut scratch), "{kind:?} on top of {other:?}");
                    world.boxes.clear();
                }
            }
        }
    }
}
