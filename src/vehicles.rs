//! Vehicles: a motorcycle, a sedan, a jeep and a helicopter. Some are
//! parked near the start of open-air worlds, and the spawn menu puts down
//! more. E gets in (near one) and out.
//!
//! Each is a rigid body in the simulation ([`crate::physics`]): its boxes
//! meet the world, the props and the other vehicles, sliding and tumbling
//! as anything else does (on its roof it scrapes to a stop), and it can be
//! knocked, shoved and carried by the gravity gun. The ones on wheels are
//! held up by them: before each step, a ray down from each wheel finds the
//! ground, and its spring and damper push off it there (only push, unless
//! the setting has the wheels pull towards a surface too, enough to drive
//! up walls), so off an edge with only some wheels on it, it tips over it.
//! Where each tyre touches, it grips: across the way it faces, as far as
//! the grip setting lets it; along it, the engine turns the wheels it
//! drives (the motorcycle's back one, the sedan's front ones, all the
//! jeep's), the brakes slow them all, and the handbrake locks the back ones.
//! Pushed harder than they hold, they spin or slide. One left on its roof
//! or side stays there until E (near it, or in it) turns it back over.
//!
//! An engine drives them through a gearbox: it pulls hardest in the low
//! gears and in the middle of its revs, and changes up and down by itself
//! (or with Z and X, if the settings say so); braking, then reversing, goes
//! the other way. The steering turns the front wheels, less the faster it
//! goes, as the settings say ([`Handling`]); or, as they may also say, it
//! steers itself the way the camera looks. Water drags at them and, deep
//! enough, drowns the engine. The motorcycle's rider keeps it up, and it
//! leans into its turns. The helicopter's rotor spins up when someone's in
//! it and lifts it, then it climbs and sinks, turns, flies forwards and
//! back, tilting into it; empty, it winds down and drops.
//!
//! Characters don't meet them in the simulation: a vehicle's boxes join the
//! world's moving boxes, to stand on, walk into and shoot at, and they
//! shove creatures out of their way (driven or not: rays go through the
//! one being driven, though, as the driver sees and shoots from inside it).
//! Going fast, one hurts whoever it runs into, as a prop does
//! ([`crate::gravity::blow`]), driven, rolling or thrown; a spinning rotor
//! does too. Into a wall, fast, hurts whoever's driving.
//!
//! They wear out (unless the settings say not): shots, blasts, blows and
//! crashes take off their health, and so does a share of whatever's aimed
//! at whoever's in one (the rest gets through to them). The paint dulls,
//! the engine smokes, then smokes black, then burns, burning down until
//! the vehicle blows up, throwing its driver out, and leaves a burnt wreck
//! no one can drive. The HUD shows what's left; so does the jeep's third
//! gauge. The gauges' needles show the speed and the revs (the
//! helicopter's: the rotor's, and how high it is). A car's steering wheel
//! turns with the steering, up to 120° either way at full lock, its
//! column running into the dashboard, the driver's hands turning with it.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use rapier3d::prelude::RigidBodyHandle;

use crate::collision::{CollisionWorld, Form, Obb, closest_segment_box, depenetrate};
use crate::combat::{self, Combat, WeaponSet};
use crate::gravity::{CRUSH, Grip, blow};
use crate::spawn::{LIFT, LIFT_STEP};
use crate::props::{PhysicsSet, Props};
use crate::effects::{Burst, Debris, Effects, Struck};
use crate::enemies::{Creature, Hitbox, Who};
use crate::maze::Rng;
use crate::models::{Shape, srgb};
use crate::physics::{self, Physics};
use crate::player::{self, EYE, GRAVITY, HALF, MoveMode, Player, PlayerSet, RADIUS, Seat};
use crate::sfx::{Cry, Sfx, Sound};
use crate::{CurrentWorld, GameState, Level, MainCamera, MazeEntity, PlayerSettings};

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

    /// How much it takes before it's wrecked (as much damage as so many
    /// people's health); how much of what's aimed at whoever's in it it
    /// keeps off; where its engine is (in its own frame), where smoke and
    /// flames come out when it's had a beating.
    fn toughness(self) -> f32 {
        match self {
            Kind::Motorcycle => 160.0,
            Kind::Sedan => 450.0,
            Kind::Jeep => 600.0,
            Kind::Helicopter => 380.0,
        }
    }

    pub fn cover(self) -> f32 {
        match self {
            Kind::Motorcycle => 0.15,
            Kind::Sedan => 0.6,
            Kind::Jeep => 0.45,
            Kind::Helicopter => 0.6,
        }
    }

    fn engine(self) -> Vec3 {
        match self {
            Kind::Motorcycle => Vec3::new(0.0, 0.6, 0.05),
            Kind::Sedan => Vec3::new(0.0, 1.05, -1.7),
            Kind::Jeep => Vec3::new(0.0, 1.3, -1.5),
            Kind::Helicopter => Vec3::new(0.0, 2.05, 0.8),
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
    /// Solid only to the world and the props: the helicopter's skids.
    under: &'static [(Vec3, Vec3)],
    /// Where its weight is centred (low, so it takes a kerb or a knock to
    /// roll it over).
    pub(crate) com: Vec3,
    /// Where the wheels touch the ground (x, z), the front ones first, and
    /// how big they are; which of them the engine turns.
    wheels: &'static [(f32, f32)],
    wheel: (f32, f32),
    driven: &'static [usize],
    /// Top speed ahead and back (m/s); how hard it pulls away in first
    /// gear, and brakes (m/s²).
    top: f32,
    reverse: f32,
    accel: f32,
    brake: f32,
    /// How fast it goes at the red line in each gear (m/s), first gear
    /// first (none: no gearbox); and how long a change takes (s).
    pub gears: &'static [f32],
    shift: f32,
    /// The sharpest the front wheels turn (rad).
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
    /// Leans into its turns (the motorcycle), its rider keeping it up.
    leans: bool,
    /// How heavy it is (tonnes).
    weight: f32,
}

impl Spec {
    /// Its middle, where its weight is centred, which it turns about.
    fn middle(&self) -> Vec3 {
        self.com
    }

    /// How heavy it is (kg).
    pub fn mass(&self) -> f32 {
        self.weight * 1000.0
    }

    /// How hard it is to turn about each of its own axes: as its first box,
    /// solid, would be; the helicopter's rotor, spinning, keeps it from
    /// tipping (pitching or rolling) as much again many times over.
    fn inertia(&self) -> Vec3 {
        let h2 = self.boxes[0].1 * self.boxes[0].1;
        let steady = if self.wheels.is_empty() { 8.0 } else { 1.0 };
        Vec3::new((h2.y + h2.z) * steady, h2.x + h2.z, (h2.x + h2.y) * steady) * (self.mass() / 3.0)
    }

    /// How much of its weight wheel `k` bears standing still (kg), by how
    /// far its axle is from where the weight's centred.
    fn bears(&self, k: usize) -> f32 {
        let (front, back) = (self.wheels[0].1, self.wheels[self.wheels.len() - 1].1);
        let ahead = ((back - self.com.z) / (back - front)).clamp(0.05, 0.95);
        let axle = if k < self.wheels.len() / 2 { ahead } else { 1.0 - ahead };
        self.mass() * axle * 2.0 / self.wheels.len() as f32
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
    under: &[],
    com: Vec3::new(0.0, 0.5, 0.2),
    wheels: &[(0.0, -0.72), (0.0, 0.72)],
    wheel: (0.33, 0.13),
    driven: &[1],
    top: 32.0,
    reverse: 3.0,
    accel: 16.0,
    brake: 15.0,
    gears: &[12.0, 17.0, 22.0, 27.0, 32.0, 37.0],
    shift: 0.12,
    steer: 0.55,
    hips: Vec3::new(0.0, 1.06, 0.22),
    eye: Vec3::new(0.0, 1.72, -0.23),
    grips: [Vec3::new(-0.3, 1.16, -0.42), Vec3::new(0.3, 1.16, -0.42)],
    feet: [Vec3::new(-0.22, 0.46, 0.02), Vec3::new(0.22, 0.46, 0.02)],
    lean: -0.5,
    camera: (1.6, 4.0),
    leans: true,
    weight: 0.6,
};

const SEDAN: Spec = Spec {
    boxes: &[(Vec3::new(0.0, 0.62, 0.0), Vec3::new(0.9, 0.4, 2.3)), (Vec3::new(0.0, 1.4, 0.25), Vec3::new(0.78, 0.38, 1.05))],
    under: &[],
    com: Vec3::new(0.0, 0.5, -0.25),
    wheels: &[(-0.78, -1.38), (0.78, -1.38), (-0.78, 1.38), (0.78, 1.38)],
    wheel: (0.34, 0.22),
    driven: &[0, 1],
    top: 34.0,
    reverse: 7.0,
    accel: 12.0,
    brake: 13.0,
    gears: &[12.0, 19.0, 26.0, 32.0, 38.0],
    shift: 0.22,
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
    // The tub, and over it the windscreen's frame and the roll bar (solid
    // between them, as if roofed: upside down, it lands on them).
    boxes: &[(Vec3::new(0.0, 0.98, 0.0), Vec3::new(0.95, 0.42, 2.05)), (Vec3::new(0.0, 1.745, -0.18), Vec3::new(0.91, 0.345, 0.84))],
    under: &[],
    com: Vec3::new(0.0, 0.7, 0.0),
    wheels: &[(-0.88, -1.35), (0.88, -1.35), (-0.88, 1.35), (0.88, 1.35)],
    wheel: (0.45, 0.32),
    driven: &[0, 1, 2, 3],
    top: 28.0,
    reverse: 7.0,
    accel: 14.0,
    brake: 13.0,
    gears: &[8.0, 13.0, 19.0, 25.0, 31.0],
    shift: 0.25,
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
    under: &[(Vec3::new(-0.85, 0.06, -0.15), Vec3::new(0.05, 0.06, 1.45)), (Vec3::new(0.85, 0.06, -0.15), Vec3::new(0.05, 0.06, 1.45))],
    com: Vec3::new(0.0, 0.9, -0.2),
    wheels: &[],
    wheel: (0.0, 0.0),
    driven: &[],
    top: 30.0,
    reverse: 10.0,
    accel: 0.0,
    brake: 0.0,
    gears: &[],
    shift: 0.0,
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
/// rotor reaches (from its hub, here).
const CLIMB: f32 = 8.0;
const TURN: f32 = 1.4;
pub const ROTOR: f32 = 4.6;
const HUB: Vec3 = Vec3::new(0.0, 2.42, -0.1);
/// The helicopter's model: the hull's open top, and the bulkhead behind
/// the cabin.
const RIM: f32 = 0.98;
const BULKHEAD: f32 = 0.4;
/// What slows it with nothing pressed (m/s²): the wheels' rolling, and the
/// engine turning over, as hard as this in first gear at the red line.
const ROLLING: f32 = 0.4;
const ENGINE_BRAKE: f32 = 3.0;
/// Braking with the handbrake (m/s²), and how much of their hold the back
/// tyres keep sideways with it on.
const HANDBRAKE: f32 = 9.0;
const HANDBRAKE_GRIP: f32 = 0.35;
/// The most the tyres hold along the way they face, as a share of the
/// weight on them: pulling away, braking, parked on a slope.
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
/// Nearly stopped, the wheels' rolling slows it this much more (m/s²),
/// fading out by [`CREEP`].1 m/s: let go, it comes to rest.
const CREEP: (f32, f32) = (1.4, 4.0);
/// Wheels feel for the ground this far up from where they touch it at rest
/// (the most the springs give: then it's down on its body) and down (as
/// far as they hang).
const REACH_UP: f32 = 0.45;
const REACH_DOWN: f32 = 0.35;
/// How far each wheel's spring is pressed in by its share of the weight
/// (m), and how much of the bounce its damper takes (1: none). Pressed in
/// further than [`BUMP`], it stiffens sharply.
const SAG: f32 = 0.1;
const DAMPING: f32 = 0.7;
const BUMP: f32 = 0.25;
/// Wheels pulling towards a surface (the setting) press it as hard as this
/// much of their share of its weight would on level ground, whichever way
/// it faces: on a wall, or upside down on a ceiling, as on a floor (a
/// little harder).
const STICK: f32 = 1.5;
/// How far up towards its middle the tyres' pushes along the ground act:
/// at the ground (1), a hard turn would roll it over; at this, it takes a
/// kerb or a knock.
const ROLL: f32 = 0.25;
/// The motorcycle's rider keeps it upright (1/s), unless it's gone over
/// further than this (rad).
const BALANCE: (f32, f32) = (8.0, 1.0);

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
    /// The wheels pull towards whatever surface they're over, as well as
    /// push off it (the setting: every vehicle, driven or not), this many
    /// times as hard as [`STICK`] says (0: they don't).
    pub stick: f32,
}

#[derive(Clone, Debug)]
pub struct Vehicle {
    pub kind: Kind,
    /// Where it is (on the ground under its middle), how it's turned and
    /// how it's moving, as its body was after the last step. (Changed by
    /// hand, they go into the simulation with [`Vehicle::enter`].)
    pub pos: Vec3,
    pub rot: Quat,
    pub vel: Vec3,
    /// How fast it's turning about its own up (rad/s, left positive), and
    /// every way (world axes).
    pub turning: f32,
    pub ang: Vec3,
    /// Being turned back over (after lying the wrong way up).
    flipping: bool,
    /// At least half its wheels on something, or the helicopter on its skids.
    pub grounded: bool,
    /// Steering, eased (-1 to 1); how far the wheels have rolled (rad); how
    /// far each is pushed up from resting (m).
    pub steer: f32,
    pub rolled: f32,
    pub travel: [f32; 4],
    /// The motorcycle leaning into a turn (for show); the helicopter
    /// tilting into its flight (pitch, roll), as it means to.
    pub lean: f32,
    pub tilt: Vec2,
    /// How fast the helicopter's rotor spins (0 to 1, lifting it fully at
    /// 1), and how far round it's gone; how fast it's asked to turn (rad/s,
    /// eased).
    pub rotor: f32,
    pub spin: f32,
    veer: f32,
    /// The gear it's in (1 up; -1: reverse; 0: it has none), how long is
    /// left of changing it, and the engine's revs as a share of its red
    /// line.
    pub gear: i8,
    shifting: f32,
    pub rev: f32,
    /// How fast the tyres are sliding over the ground (m/s): sideways,
    /// locked under braking, or spinning as it pulls away; the fastest of
    /// them, and each (0 off the ground).
    pub slide: f32,
    pub skids: [f32; 4],
    /// How deep it's in the water (m; 0: out of it).
    pub wet: f32,
    /// Its body in the simulation, once it's been put there.
    pub body: Option<RigidBodyHandle>,
    /// Knocks for it at the next step: where, and the change in its speed.
    knocks: Vec<(Vec3, Vec3)>,
    /// How hard it ran into something since [`Vehicle::begin`] (m/s: the
    /// change in its speed that its own wheels and gravity didn't make).
    pub crash: f32,
    /// How fast it should be going after the coming step, all else equal.
    expect: Option<Vec3>,
}

/// `a` moved towards `b` by at most `step`.
fn toward(a: f32, b: f32, step: f32) -> f32 {
    a + (b - a).clamp(-step, step)
}

/// A body's motion for a step, pushed about here, then written back.
struct Frame {
    pos: Vec3,
    rot: Quat,
    vel: Vec3,
    ang: Vec3,
    com: Vec3,
    inv_mass: f32,
    /// One over how hard it is to turn about each of its own axes.
    inv_inertia: Vec3,
}

impl Frame {
    fn point_vel(&self, p: Vec3) -> Vec3 {
        self.vel + self.ang.cross(p - self.com)
    }

    fn inv_turn(&self, v: Vec3) -> Vec3 {
        self.rot * (self.inv_inertia * (self.rot.inverse() * v))
    }

    /// How heavy it feels pushed at `p` along `d` (a unit), as seen from
    /// `at`, where the push is meant to stop it.
    fn mass_at(&self, at: Vec3, p: Vec3, d: Vec3) -> f32 {
        let k = self.inv_mass + (at - self.com).cross(d).dot(self.inv_turn((p - self.com).cross(d)));
        1.0 / k.max(self.inv_mass * 0.1)
    }

    fn push(&mut self, j: Vec3, p: Vec3) {
        self.vel += j * self.inv_mass;
        self.ang += self.inv_turn((p - self.com).cross(j));
    }
}

/// A wheel on something, this step.
struct Wheel {
    at: Vec3,
    normal: Vec3,
    /// How hard it's pressed against it (N).
    load: f32,
    /// The way it rolls, and across it, along the surface.
    along: Vec3,
    across: Vec3,
    /// How fast the surface there is going, and whose it is if it moves.
    ground: Vec3,
    other: Option<RigidBodyHandle>,
    /// Which it is (of [`Spec::wheels`]).
    index: usize,
    front: bool,
    driven: bool,
}

impl Vehicle {
    /// Standing at `pos` (on the ground), turned by `rot` (about y).
    pub fn new(kind: Kind, pos: Vec3, rot: Quat) -> Vehicle {
        Vehicle {
            kind,
            pos,
            rot,
            vel: Vec3::ZERO,
            turning: 0.0,
            ang: Vec3::ZERO,
            flipping: false,
            grounded: false,
            steer: 0.0,
            rolled: 0.0,
            travel: [0.0; 4],
            lean: 0.0,
            tilt: Vec2::ZERO,
            rotor: 0.0,
            spin: 0.0,
            veer: 0.0,
            gear: if kind == Kind::Helicopter { 0 } else { 1 },
            shifting: 0.0,
            rev: 0.0,
            slide: 0.0,
            skids: [0.0; 4],
            wet: 0.0,
            body: None,
            knocks: Vec::new(),
            crash: 0.0,
            expect: None,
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
        !self.grounded && (self.rot * Vec3::Y).y < 0.7 && self.vel.length() < 3.0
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

    /// Its biggest size across (m).
    pub fn size(&self) -> f32 {
        let half = self.spec().boxes.iter().fold(Vec3::ZERO, |m, (c, h)| m.max(c.abs() + *h));
        half.max_element() * 2.0
    }

    /// Its solid boxes, moving as it does.
    pub fn boxes(&self) -> impl Iterator<Item = Obb> + '_ {
        let mid = self.pos + self.rot * self.spec().middle();
        self.spec().boxes.iter().map(move |&(c, half)| {
            let pos = self.pos + self.rot * c;
            Obb { pos, rot: self.rot, half, vel: self.vel + self.ang.cross(pos - mid), spin: self.ang, mass: self.spec().mass(), form: Form::Cuboid }
        })
    }

    /// Where the driver sits and sees from.
    /// A car's steering wheel: its hub (in the car's frame), and how it's
    /// turned with the steering (about its column, as far as
    /// [`WHEEL_LOCK`] at full lock). None for those without one.
    pub fn wheel_turn(&self) -> Option<(Vec3, Quat)> {
        if !matches!(self.kind, Kind::Sedan | Kind::Jeep) {
            return None;
        }
        let s = self.spec();
        let hub = (s.grips[0] + s.grips[1]) * 0.5;
        let axis = Quat::from_rotation_x(WHEEL_TILT) * Vec3::Y;
        Some((hub, Quat::from_axis_angle(axis, -self.steer * WHEEL_LOCK)))
    }

    pub fn seat(&self) -> Seat {
        let s = self.spec();
        let rot = self.shown();
        // (Hands on the wheel, turning with it.)
        let grips = match self.wheel_turn() {
            Some((hub, turn)) => s.grips.map(|g| hub + turn * (g - hub)),
            None => s.grips,
        };
        let [l, r] = grips.map(|g| g - s.hips);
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

    /// Into the simulation, where it is and moving as it is: made the first
    /// time, put straight there after.
    pub fn enter(&mut self, physics: &mut Physics) {
        match self.body.filter(|b| physics.world.bodies.contains(*b)) {
            Some(b) => physics.set_motion(b, self.pos, self.rot, self.vel, self.ang),
            None => {
                let s = self.spec();
                let boxes: Vec<(Vec3, Vec3)> = s.boxes.iter().chain(s.under).copied().collect();
                let disc = (self.kind == Kind::Helicopter).then_some((HUB, ROTOR));
                let body = physics.add_vehicle(&boxes, disc, s.mass(), s.com, s.inertia(), self.pos, self.rot);
                physics.set_motion(body, self.pos, self.rot, self.vel, self.ang);
                self.body = Some(body);
            }
        }
        self.expect = None;
    }

    /// Knocked at `point`, its speed changing by `dv` (a blast, a shove):
    /// at the next step. Off-centre, it's set turning.
    pub fn knock(&mut self, point: Vec3, dv: Vec3) {
        self.knocks.push((point, dv));
    }

    /// A new frame, before its steps: changing gear by hand (once however
    /// many steps it takes), and nothing run into yet.
    pub fn begin(&mut self, c: Controls) {
        self.crash = 0.0;
        let gears = self.spec().gears.len() as i8;
        if c.manual && c.shift != 0 && self.gear >= 1 {
            let gear = (self.gear + c.shift.signum()).clamp(1, gears.max(1));
            if gear != self.gear {
                (self.gear, self.shifting) = (gear, self.spec().shift);
            }
        }
    }

    /// Before each step of the simulation (`h` long): the wheels and the
    /// engine, or the rotor, push it as they do. `driven`: someone's in it
    /// (the engine runs, the helicopter's rotor turns). Parked and at rest
    /// (asleep in the simulation), it's left be.
    ///
    /// What they do is worked out as changes in its speed by the end of the
    /// step, then given to the simulation as steady pushes through it, as
    /// gravity is: so what holds it still against gravity holds it still
    /// all through the step.
    pub fn step(&mut self, physics: &mut Physics, water: f32, c: Controls, driven: bool, h: f32) {
        let Some(me) = self.body else { return };
        let Some(b) = physics.world.bodies.get_mut(me).filter(|b| b.is_dynamic()) else { return };
        b.reset_forces(false);
        b.reset_torques(false);
        let busy = driven || self.flipping || self.rotor > 0.0 || self.rev > 0.01 || !self.knocks.is_empty();
        if b.is_sleeping() && !busy {
            self.expect = None;
            return;
        }
        let s = self.spec();
        let mut f = Frame {
            pos: b.translation(),
            rot: *b.rotation(),
            vel: b.linvel(),
            ang: b.angvel(),
            com: b.center_of_mass(),
            inv_mass: 1.0 / s.mass(),
            inv_inertia: s.inertia().recip(),
        };
        let scale = b.gravity_scale();
        // What it ran into in the last step.
        if let Some(e) = self.expect.take() {
            self.crash = self.crash.max(f.vel.distance(e));
        }
        let (vel, ang) = (f.vel, f.ang);
        for (point, dv) in self.knocks.drain(..) {
            f.push(dv * s.mass(), point);
        }
        self.wet = (water - f.pos.y).max(0.0);
        // Water drags at it, the deeper the more.
        let drag = (-WATER_DRAG * self.wet.min(1.5) * h * if self.kind == Kind::Helicopter { 2.0 } else { 1.0 }).exp();
        f.vel *= drag;
        let mut others = Vec::new();
        match self.kind {
            Kind::Helicopter => self.fly(physics, me, &mut f, c, driven, h),
            _ => self.drive(physics, me, &mut f, c, driven, h, &mut others),
        }
        if self.flipping {
            self.right_itself(&mut f, h);
        }
        if let Some(b) = physics.world.bodies.get_mut(me) {
            let turn = f.rot * (s.inertia() * (f.rot.inverse() * (f.ang - ang)));
            b.add_force((f.vel - vel) * (s.mass() / h), true);
            b.add_torque(turn / h, true);
        }
        for (other, j, at) in others {
            if let Some(o) = physics.world.bodies.get_mut(other) {
                o.apply_impulse_at_point(j, at, true);
            }
        }
        self.expect = Some(f.vel + Vec3::NEG_Y * (GRAVITY * scale * h));
    }

    /// After the steps: where it is and how it's moving now.
    pub fn follow(&mut self, physics: &Physics) {
        let Some(b) = self.body.and_then(|b| physics.world.bodies.get(b)) else { return };
        (self.pos, self.rot, self.vel, self.ang) = (b.translation(), *b.rotation(), b.linvel(), b.angvel());
        if let Some(e) = self.expect.take() {
            self.crash = self.crash.max(self.vel.distance(e));
        }
        self.turning = self.ang.dot(self.rot * Vec3::Y);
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

    /// On wheels: each finds the ground and pushes off it, and grips it
    /// as the engine, the brakes and the steering ask. Pushes on what's
    /// under the wheels go into `others`.
    #[allow(clippy::too_many_arguments)]
    fn drive(
        &mut self,
        physics: &Physics,
        me: RigidBodyHandle,
        f: &mut Frame,
        c: Controls,
        driven: bool,
        h: f32,
        others: &mut Vec<(RigidBodyHandle, Vec3, Vec3)>,
    ) {
        let s = self.spec();
        let n_wheels = s.wheels.len();
        let mass = s.mass();
        let share = mass / n_wheels as f32;
        let (up, fwd) = (f.rot * Vec3::Y, f.rot * Vec3::NEG_Z);
        let handling = c.handling;
        // Steering turns the front wheels, less the faster it goes.
        self.steer = toward(self.steer, c.steer.clamp(-1.0, 1.0), handling.rate * h);
        let vf = f.vel.dot(fwd);
        // (No sharper than the tyres can take it round, about a grip's
        // worth sideways.)
        let base = (s.wheels[0].1 - s.wheels[n_wheels - 1].1).abs().max(0.5);
        let most = (handling.grip * base / (vf * vf).max(1e-3)).atan();
        let angle = (self.steer * s.steer / (1.0 + vf.abs() / handling.fade.max(1.0))).clamp(-most, most);
        // What gravity will add in the step: the tyres hold against that too.
        let fall = Vec3::NEG_Y * (GRAVITY * h);
        // Each wheel feels for the ground under it, and its spring and
        // damper (as stiff as the weight on it needs) push off it, and pull
        // too, if they stick.
        let mut touching: Vec<Wheel> = Vec::new();
        for (k, &(x, z)) in s.wheels.iter().enumerate() {
            let share = s.bears(k);
            let stiff = share * GRAVITY / SAG;
            let damp = 2.0 * DAMPING * share * (GRAVITY / SAG).sqrt();
            let mount = f.pos + f.rot * Vec3::new(x, REACH_UP, z);
            let reach = REACH_UP + REACH_DOWN;
            let facing = if c.stick > 0.0 { 0.0 } else { 0.3 };
            let Some((dist, normal, other)) = physics.cast(mount, -up, reach, me).filter(|(_, n, _)| n.dot(up) > facing) else {
                self.travel[k] = -REACH_DOWN;
                continue;
            };
            let pressed = REACH_UP - dist;
            self.travel[k] = pressed;
            let at = mount - up * dist;
            let ground = other.map_or(Vec3::ZERO, |o| physics.velocity_at(o, at));
            let closing = -(f.point_vel(at) - ground).dot(normal);
            let hard = 1.0 + 10.0 * ((pressed - BUMP) / (REACH_UP - BUMP)).max(0.0);
            let push = ((stiff * (SAG + pressed) + damp * closing) * hard).max(0.0);
            // Sticking, it's pulled to the surface besides: as much more as
            // gravity doesn't press it there.
            let pull = if c.stick > 0.0 { share * GRAVITY * (STICK * c.stick - normal.y).max(0.0) } else { 0.0 };
            let j = normal * ((push - pull) * h);
            f.push(j, at);
            if let Some(o) = other {
                others.push((o, -j, at));
            }
            let front = k < n_wheels / 2;
            let heading = if front { Quat::from_axis_angle(up, -angle) * fwd } else { fwd };
            let along = (heading - normal * heading.dot(normal)).normalize_or(fwd);
            let driven = s.driven.contains(&k);
            let wheel = Wheel { at, normal, load: push, along, across: along.cross(normal), ground, other, index: k, front, driven };
            touching.push(wheel);
        }
        self.grounded = touching.len() * 2 >= n_wheels;
        self.skids = [0.0; 4];
        let power = if driven { 1.0 - ((self.wet - FORD.0) / FORD.1).clamp(0.0, 1.0) } else { 0.0 };
        let limit = if c.boost { BOOST.1 } else { 1.0 };
        self.turning = f.ang.dot(up);
        if touching.is_empty() {
            // In the air: the wheels spin free.
            self.slide = 0.0;
            self.rev_to(if c.throttle != 0.0 { 0.9 * limit } else { IDLE }, power > 0.0, h);
            return;
        }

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
        // Stopped with the brakes on, it holds where it is (unless the
        // slope's too steep for the tyres).
        let parked = (throttle == 0.0 || c.handbrake) && vf.abs() < 0.4;
        // What the engine asks of the wheels it drives, and the brakes of
        // them all: changes in its speed along the way (m/s).
        let (mut engine, mut brakes) = (0.0, 0.0);
        if !parked {
            if pulling {
                // (Not while the gears are changing.)
                let most = if self.gear < 0 { 0.6 * s.accel } else { s.pull(self.gear as usize) };
                let engaged = if self.shifting > 0.0 { 0.0 } else { power * if c.boost { BOOST.0 } else { 1.0 } };
                engine = most * torque(rev, limit) * throttle * engaged * h;
            } else if throttle != 0.0 {
                brakes = s.brake * h;
            } else if self.shifting <= 0.0 {
                // Nothing pressed: the engine holds it back, the more the
                // lower the gear.
                let braking = if self.gear < 0 { 1.0 } else { s.gears[0] / span };
                engine = -vf.signum() * (ENGINE_BRAKE * braking * coupled.min(1.0) * power.max(0.3) * h).min(vf.abs());
            }
            // The road and the air hold it back.
            let creep = CREEP.0 * (1.0 - vf.abs() / CREEP.1).max(0.0) * (throttle == 0.0) as u8 as f32;
            f.vel += fwd * (toward(vf, 0.0, (ROLLING + creep + s.drag() * vf * vf) * h) - vf);
        }
        // The tyres push along the ground at a point raised towards its
        // middle (see [`ROLL`]).
        let com = f.com;
        let lift = |at: Vec3| at + up * ((com - at).dot(up) * (1.0 - ROLL));
        let total: f32 = touching.iter().map(|w| w.load).sum::<f32>().max(1.0);
        let pulled: f32 = touching.iter().filter(|w| w.driven).map(|w| w.load).sum();
        let (mut spin, mut asked) = (0.0, 0.0);
        // Each tyre's spinning (as [`Self::slide`] has it), and whether it's
        // locked, sliding along.
        let mut spun = [0.0f32; 4];
        let mut locked = [false; 4];
        let mut push = |f: &mut Frame, w: &Wheel, dir: Vec3, j: f32| {
            let (p, j) = (lift(w.at), dir * j);
            f.push(j, p);
            if let Some(o) = w.other {
                others.push((o, -j, p));
            }
        };
        for w in &touching {
            let hold = HOLD * w.load * h;
            let p = lift(w.at);
            let slip = (f.point_vel(w.at) + fall - w.ground).dot(w.along);
            let handbrake = c.handbrake && !w.front;
            let j = if parked || handbrake {
                // Held still, as far as the tyre grips.
                let most = if parked { hold } else { hold.min(HANDBRAKE * share * h) };
                let stop = -slip * f.mass_at(w.at, p, w.along);
                locked[w.index] = stop.abs() > most;
                stop.clamp(-most, most)
            } else {
                // Its part of the engine's pull (by how much weight's on it),
                // and of the brakes'.
                let mut j = 0.0;
                if w.driven && pulled > 0.0 && engine != 0.0 {
                    let ask = mass * engine * w.load / pulled;
                    asked += ask.abs();
                    j += ask.clamp(-hold, hold);
                    spin += (ask.abs() - hold).max(0.0);
                    spun[w.index] = (ask.abs() - hold).max(0.0) / mass / h * 0.4;
                }
                if brakes > 0.0 {
                    let stop = (slip.abs() * f.mass_at(w.at, p, w.along)).min(mass * brakes * w.load / total);
                    locked[w.index] = stop > hold;
                    j -= slip.signum() * stop.min(hold);
                }
                j
            };
            push(f, w, w.along, j);
        }
        // Across: each tyre stops its sliding sideways, as far as it grips
        // (the back ones much less with the handbrake on). A couple of
        // rounds, so each sees what the others did.
        let grip = handling.grip * 1.1 / GRAVITY;
        let mut held = vec![0.0f32; touching.len()];
        let mut slide: f32 = 0.0;
        for round in 0..2 {
            for (k, w) in touching.iter().enumerate() {
                let p = lift(w.at);
                let slip = (f.point_vel(w.at) + fall - w.ground).dot(w.across);
                let m = f.mass_at(w.at, p, w.across);
                let most = grip * w.load * h * if c.handbrake && !w.front { HANDBRAKE_GRIP } else { 1.0 };
                let total = (held[k] - slip * m).clamp(-most, most);
                let j = total - held[k];
                held[k] = total;
                push(f, w, w.across, j);
                if round == 1 {
                    let left = (f.point_vel(w.at) + fall - w.ground).dot(w.across);
                    slide = slide.max(left.abs());
                    let along = if locked[w.index] { (f.point_vel(w.at) + fall - w.ground).dot(w.along).abs() } else { 0.0 };
                    self.skids[w.index] = left.abs().max(along).max(spun[w.index]);
                }
            }
        }
        // Wheels spinning: how much faster they turn than it goes (m/s).
        let spin = if asked > 0.0 { spin / mass / h } else { 0.0 };
        self.slide = slide.max(spin * 0.4).max(self.skids.iter().copied().fold(0.0, f32::max));
        self.rolled = (self.rolled + (vf + spin.min(15.0) * throttle.signum()) / s.wheel.0 * h) % (TAU * 1000.0);
        self.turning = f.ang.dot(up);
        if s.leans {
            // Leaning into the turn as hard as it pulls sideways; and the
            // rider keeps it upright on the ground, unless it's gone over.
            let want = (vf * self.turning / GRAVITY).atan().clamp(-0.8, 0.8) * 0.5;
            self.lean += (want - self.lean) * (1.0 - (-6.0 * h).exp());
            let normal = touching.iter().map(|w| w.normal).sum::<Vec3>().normalize_or(Vec3::Y);
            let (a, b) = (normal - fwd * normal.dot(fwd), up - fwd * up.dot(fwd));
            let over = a.cross(b).dot(fwd).atan2(a.dot(b));
            if over.abs() < BALANCE.1 {
                f.ang += fwd * (-over * BALANCE.0 - f.ang.dot(fwd));
            }
        }
    }

    /// Being turned back over: it lifts clear, turns back onto its wheels,
    /// then drops onto them.
    fn right_itself(&mut self, f: &mut Frame, h: f32) {
        let up = f.rot * Vec3::Y;
        if up.y > 0.97 {
            self.flipping = false;
            return;
        }
        let fwd = f.rot * Vec3::NEG_Z;
        let flat = Vec3::new(fwd.x, 0.0, fwd.z).try_normalize().unwrap_or(Vec3::new(up.x, 0.0, up.z).normalize_or(Vec3::NEG_Z));
        let upright = Quat::from_rotation_y((-flat.x).atan2(-flat.z));
        let d = upright * f.rot.inverse();
        let d = if d.w < 0.0 { -d } else { d };
        let (axis, angle) = d.to_axis_angle();
        f.ang = (axis * angle * 2.5).clamp_length_max(3.0);
        f.vel = Vec3::new(f.vel.x * 0.9, f.vel.y.max(1.5 + GRAVITY * h), f.vel.z * 0.9);
    }

    /// The helicopter.
    fn fly(&mut self, physics: &Physics, me: RigidBodyHandle, f: &mut Frame, c: Controls, driven: bool, h: f32) {
        let s = self.spec();
        // Spinning up takes a couple of seconds; down, longer. Under water
        // it can't turn.
        let sunk = ((self.wet - 0.6) / 0.8).clamp(0.0, 1.0);
        let turning = driven && sunk < 1.0;
        self.rotor = toward(self.rotor, turning as u8 as f32, if turning { 0.45 } else { 0.2 + sunk } * h);
        self.spin = (self.spin + self.rotor * 28.0 * h) % TAU;
        self.rev = self.rotor;
        let lift = self.rotor * (1.0 - sunk);
        // Down on its skids (either end of either)?
        let up = f.rot * Vec3::Y;
        self.grounded = s.under.iter().flat_map(|&(c, half)| [c - Vec3::Z * half.z, c + Vec3::Z * half.z]).any(|end| {
            let from = f.pos + f.rot * end + up * 0.5;
            physics.cast(from, -up, 0.62, me).is_some_and(|(_, n, _)| n.dot(up) > 0.5)
        });
        let flying = !self.grounded || lift > 0.6;
        // Turning eases in and out (and stops on the skids).
        let want = if flying { -c.steer.clamp(-1.0, 1.0) * TURN * lift } else { 0.0 };
        self.veer += (want - self.veer) * (1.0 - (-if flying { 2.5 } else { 10.0 } * h).exp());
        let ahead = f.rot * Vec3::NEG_Z;
        let yaw = (-ahead.x).atan2(-ahead.z);
        let heading = Quat::from_rotation_y(yaw);
        let fwd = heading * Vec3::NEG_Z;
        // Ahead and back, as far as the rotor's up to it.
        let top = if c.throttle >= 0.0 { s.top } else { s.reverse } * if c.boost { 1.3 } else { 1.0 };
        let want = fwd * (c.throttle.clamp(-1.0, 1.0) * top * lift);
        let flat = Vec3::new(f.vel.x, 0.0, f.vel.z);
        let flat = flat.lerp(want, 1.0 - (-0.9 * lift * h).exp()) * (-0.05 * lift * h).exp();
        // Lift holds it up as the rotor comes up to speed (gravity's in
        // the step); up and down as asked. Sitting on its skids with
        // nothing asked, it takes only some of its weight: it stays put.
        let (climb, carry) = if self.grounded && c.lift <= 0.0 { (0.0, 0.3) } else { (1.0, 1.0) };
        let vy = f.vel.y + ((c.lift.clamp(-1.0, 1.0) * CLIMB - f.vel.y) * 2.0 * lift * climb + GRAVITY * lift * carry) * h;
        f.vel = flat + Vec3::Y * vy;
        // Nose down going ahead, banking into turns; on the skids, as it lies.
        let (vf, vr) = (f.vel.dot(fwd), f.vel.dot(heading * Vec3::X));
        let lies = heading.inverse() * up;
        let lie = Vec2::new(lies.z.atan2(lies.y), (-lies.x).clamp(-1.0, 1.0).asin());
        let want = match self.grounded && !(lift > 0.6 && c.lift > 0.0) {
            true => lie,
            false => Vec2::new(-0.25 * vf / s.top, -0.3 * vr / s.top + 0.25 * self.veer / TURN),
        };
        self.tilt += (want - self.tilt) * (1.0 - (-if self.grounded { 8.0 } else { 3.0 } * h).exp());
        // The rotor holds it to that, as far as it's spinning; off the
        // skids, at least.
        if self.grounded {
            // (The skids soon stop it rocking.)
            let tip = f.ang - up * f.ang.dot(up);
            f.ang -= tip * (1.0 - (-4.0 * h).exp());
        }
        if !self.grounded || c.lift > 0.0 {
            let target = heading * Quat::from_rotation_x(self.tilt.x) * Quat::from_rotation_z(self.tilt.y);
            let d = target * f.rot.inverse();
            let d = if d.w < 0.0 { -d } else { d };
            let (axis, angle) = d.to_axis_angle();
            let wanted = Vec3::Y * self.veer + (axis * angle * 6.0).clamp_length_max(4.0);
            f.ang = f.ang.lerp(wanted, 1.0 - (-12.0 * lift * h).exp());
        }
    }

    /// Who it's running into (of `bodies`, which move as they say, by
    /// index), how hard they're hit and which way they're thrown: as a prop
    /// would hit them ([`crate::gravity::blow`]), going fast into them. And
    /// those in the way of the helicopter's rotor while it spins.
    pub fn strikes(&self, bodies: &[(Hitbox, Vec3)]) -> Vec<(usize, f32, Vec3)> {
        let mut hits = Vec::new();
        let mass = self.spec().mass();
        let boxes: Vec<Obb> = self.boxes().collect();
        if boxes.iter().any(|b| b.vel.length() >= CRUSH) {
            for (k, (h, vel)) in bodies.iter().enumerate() {
                let near = boxes.iter().map(|b| (closest_segment_box(h.a, h.b, b), b)).min_by(|(x, _), (y, _)| {
                    x.0.distance_squared(x.1).total_cmp(&y.0.distance_squared(y.1))
                });
                let Some(((_, on_box), b)) = near.filter(|((p, q), _)| p.distance(*q) < h.r + 0.1) else { continue };
                let mid = (h.a + h.b) * 0.5;
                let towards = (mid - b.pos).normalize_or(Vec3::Y);
                let moving = b.point_velocity(on_box);
                let closing = (moving - *vel).dot(towards);
                let damage = blow(closing, mass);
                if damage <= 0.0 {
                    continue;
                }
                let away = (mid - self.pos) * Vec3::new(1.0, 0.0, 1.0);
                let dir = moving.normalize_or(towards);
                let throw = (dir + away.normalize_or_zero() * 0.5).normalize_or(dir) * closing * 0.8 + Vec3::Y * (2.0 + closing * 0.2);
                hits.push((k, damage, throw));
            }
        }
        if self.kind == Kind::Helicopter && self.rotor > 0.5 {
            let hub = self.pos + self.rot * HUB;
            let up = self.rot * Vec3::Y;
            for (k, (h, _)) in bodies.iter().enumerate() {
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
/// clear overhead), as near as there's room for. Failing that, over flat
/// ground anywhere near, dropped onto it from as little above it as clears
/// what's there (up to [`LIFT`]).
pub fn parking(world: &mut CollisionWorld, start: Vec3, facing: Vec3, kinds: &[Kind]) -> Vec<(Kind, Vec3, Quat)> {
    let yaw = (-facing.x).atan2(-facing.z);
    let rot = Quat::from_rotation_y(yaw);
    let mut placed: Vec<(Kind, Vec3, Quat)> = Vec::new();
    let mut scratch = Vec::new();
    let before = world.boxes().len();
    let lifts: Vec<f32> = (1..=(LIFT / LIFT_STEP).round() as usize).map(|k| k as f32 * LIFT_STEP).collect();
    for &kind in kinds {
        'search: for lifts in [&[0.0][..], &lifts] {
            for radius in [6.0f32, 9.0, 12.0, 16.0, 20.0, 25.0, 32.0, 40.0] {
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
                    let s = kind.spec();
                    let level = s.wheels.iter().all(|&(x, z)| {
                        let w = at + rot * Vec3::new(x, 0.0, z);
                        world.raycast_static(w + Vec3::Y * 0.5, w - Vec3::Y * 0.5).is_some_and(|(t, _)| (t - 0.5).abs() < 0.25)
                    });
                    if !level && lifts[0] == 0.0 {
                        continue;
                    }
                    for &lift in lifts {
                        let at = at + Vec3::Y * lift;
                        let v = Vehicle::new(kind, at, rot);
                        let clear = v.boxes().all(|b| !physics::overlaps(world, &b, &mut scratch));
                        let rotor = kind != Kind::Helicopter || {
                            let hub = at + Vec3::Y * 2.4;
                            (0..8).all(|k| world.clear(hub, hub + Quat::from_rotation_y(k as f32 * TAU / 8.0) * Vec3::X * (ROTOR + 0.5)))
                                && world.clear(hub, hub + Vec3::Y * 2.0)
                        };
                        if clear && rotor {
                            world.boxes_mut().extend(v.boxes());
                            placed.push((kind, at, rot));
                            break 'search;
                        }
                    }
                }
            }
        }
    }
    world.boxes_mut().truncate(before);
    placed
}

// ECS side

/// A vehicle in the world; its model's parts are children.
#[derive(Component)]
pub struct Ride {
    pub v: Vehicle,
    /// What it's asked to do this frame, and whether someone's driving it.
    pub controls: Controls,
    pub driven: bool,
    wheels: Vec<Entity>,
    /// The helicopter's rotors: main and tail.
    rotors: Option<(Entity, Entity)>,
    /// Its headlights (the helicopter's searchlight).
    lights: Vec<Entity>,
    /// Who it hit just now, not to be hit again at once.
    struck: Vec<(Who, f32)>,
    /// Until its sliding tyres next kick up dust.
    dust: f32,
    /// The gauges' needles: what each shows and where it points now.
    needles: Vec<(Entity, Dial, f32)>,
    /// A car's steering wheel, turned as it steers.
    steering: Option<Entity>,
    /// How much more it can take, as a share of new (wrecked at 0); how
    /// long it's been a wreck, if it is; until it next puffs smoke (or
    /// flames).
    pub health: f32,
    pub wrecked: Option<f32>,
    fumes: f32,
    /// The last blow it took that came from somewhere (where, how hard),
    /// to throw a wreck's pieces by as it falls apart.
    blow: Option<(Vec3, f32)>,
    /// Its parts (body, paintwork, glass, lamps), which paint it's in, and
    /// how worn it looks (0 new to 3 a wreck).
    parts: [Entity; 4],
    paint: usize,
    worn: u8,
}

/// Below this share of its health it burns, and burns down (a share a
/// second) until it blows up.
const BURNING: f32 = 0.15;
const BURN_DOWN: f32 = 0.03;
/// A wreck burns so long (s), then smokes so long, then falls apart (or
/// sooner, if it takes so much more: a share of what wrecked it, as its
/// health is).
const WRECK_FIRE: f32 = 25.0;
const WRECK_SMOKE: f32 = 90.0;
const WRECK_HEALTH: f32 = 0.4;
/// Running into something at more than this (m/s) dents it, the harder
/// the more (so much per (m/s)² over).
const CRASH_SAFE: f32 = 7.0;
const CRASH_WEAR: f32 = 0.6;
/// A vehicle blowing up: how far the blast reaches (m), how much it does
/// at its middle, and how hard it throws (m/s).
const WRECK_BLAST: (f32, f32, f32) = (6.0, 80.0, 14.0);

impl Ride {
    /// It takes `damage` (shots, blows, blasts), as the settings say: a
    /// wreck too (but not from the blast that wrecked it).
    pub fn harm(&mut self, damage: f32, settings: &PlayerSettings) {
        if settings.vehicle_damage && self.wrecked.is_none_or(|t| t > 0.25) && damage > 0.0 {
            self.health -= damage / (self.v.kind.toughness() * settings.vehicle_toughness.max(0.01));
        }
    }

    /// As [`Ride::harm`], from `at` (a wreck falling apart under it is
    /// thrown from there).
    pub fn harm_at(&mut self, damage: f32, at: Vec3, settings: &PlayerSettings) {
        self.harm(damage, settings);
        self.blow = Some((at, damage));
    }

    pub fn burning(&self) -> bool {
        match self.wrecked {
            Some(t) => t < WRECK_FIRE,
            None => self.health < BURNING,
        }
    }

    /// A wreck that's had its time, or taken all it can: it falls apart.
    pub fn done(&self) -> bool {
        self.wrecked.is_some_and(|t| t > 0.25 && (t >= WRECK_FIRE + WRECK_SMOKE || self.health <= 0.0))
    }
}

/// What a gauge shows: how fast it's going, the engine's revs (the
/// helicopter's rotor's), how much more it can take, how high it is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Dial {
    Speed,
    Revs,
    Health,
    Height,
}

/// Each kind's gauges, as its model has them: the dial's middle, how big
/// round it is, what it shows.
const DIALS: [&[(Vec3, f32, Dial)]; 4] = [
    &[(Vec3::new(0.0, 1.17, -0.575), 0.042, Dial::Speed)],
    &[(Vec3::new(-0.49, 1.03, -0.62), 0.042, Dial::Revs), (Vec3::new(-0.27, 1.03, -0.62), 0.042, Dial::Speed)],
    &[(Vec3::new(-0.53, 1.23, -0.58), 0.04, Dial::Revs), (Vec3::new(-0.31, 1.23, -0.58), 0.05, Dial::Speed), (Vec3::new(-0.12, 1.23, -0.58), 0.04, Dial::Health)],
    &[(Vec3::new(-0.22, 0.915, -1.12), 0.038, Dial::Revs), (Vec3::new(0.0, 0.915, -1.12), 0.038, Dial::Speed), (Vec3::new(0.22, 0.915, -1.12), 0.038, Dial::Height)],
];

/// A needle's sweep: from straight down-left (empty) round over the top
/// to down-right (full), in radians from straight up.
const SWEEP: f32 = 2.3;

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
    pub near: Option<Kind>,
    /// What's near (or driven) lies the wrong way up: E turns it over.
    pub overturned: bool,
    /// Why getting out didn't work, for a moment.
    pub note: Option<(String, f32)>,
    /// How much more what's driven (or near) can take (a share of new),
    /// and whether it's burning.
    pub health: f32,
    pub burning: bool,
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
    /// A car's steering wheel (it turns with the steering).
    steering: Handle<Mesh>,
    tail: Handle<Mesh>,
    base: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
    lamps: Handle<StandardMaterial>,
    /// Each paint new, worn and battered; and what a wreck's burnt to.
    paints: Vec<[Handle<StandardMaterial>; 3]>,
    charred: Handle<StandardMaterial>,
    /// A gauge's needle, a dial's radius long (pointing up, facing +z).
    needle: Handle<Mesh>,
    /// Per kind, its wreck's pieces: each one's mesh (in the vehicle's
    /// frame), its middle and how far it reaches.
    wreck: [Vec<(Handle<Mesh>, Vec3, Vec3)>; 4],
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
                (park.run_if(resource_exists_and_changed::<CurrentWorld>), drive).chain().after(crate::hands::GrabSet).before(PlayerSet),
            )
            .add_systems(Update, (register, ride_along, animate).chain().after(PhysicsSet).before(WeaponSet))
            .add_systems(Update, wear.after(WeaponSet));
    }
}

/// The vehicles' boxes after the cubes' among the world's moving boxes;
/// rays go through the one being driven (its driver is inside it, seeing
/// and shooting out), but it shoves creatures as the others do.
fn put_back(world: &mut CollisionWorld, cubes: &mut Props, driven: Option<Entity>, rides: impl Iterator<Item = (Entity, Vehicle)>) {
    world.boxes_mut().truncate(cubes.count());
    world.skip = 0..0;
    cubes.riders.clear();
    for (e, v) in rides {
        let from = world.boxes().len();
        world.boxes_mut().extend(v.boxes());
        cubes.riders.resize(world.boxes().len() - cubes.count(), e);
        if Some(e) == driven {
            world.skip = from..world.boxes().len();
        }
    }
}

/// Once the cubes have moved (and rebuilt the world's boxes), the vehicles'
/// go back in.
fn register(driving: Res<Driving>, mut cubes: ResMut<Props>, mut world: ResMut<CollisionWorld>, rides: Query<(Entity, &Ride)>) {
    put_back(&mut world, &mut cubes, driving.vehicle, rides.iter().map(|(e, r)| (e, r.v.clone())));
}

/// Parked near the start of a new open-air world, if the settings say so
/// (clear of what the world's built of, as well as of the world).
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
    let before = world.boxes().len();
    world.boxes_mut().extend(w.build.pieces.iter().map(|p| p.obb()));
    let spots = parking(&mut world, start, w.facing, &Kind::ALL);
    world.boxes_mut().truncate(before);
    for (kind, pos, rot) in spots {
        spawn(&mut commands, &assets, Vehicle::new(kind, pos, rot), &mut rng.0);
    }
}

/// Put a vehicle in the world, in a paint that suits it.
pub fn spawn(commands: &mut Commands, assets: &VehicleAssets, v: Vehicle, rng: &mut Rng) -> Entity {
    let k = v.kind as usize;
    let suits = SUITS[k];
    let paint = suits[rng.below(suits.len())];
    let placed = Transform::from_translation(v.pos).with_rotation(v.shown());
    let root = commands.spawn((MazeEntity, placed, Visibility::default())).id();
    let mut part = |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, tf: Transform| {
        commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), tf, ChildOf(root))).id()
    };
    let [body, paintwork, glass, lamps] = &assets.parts[k];
    let parts = [
        part(body, &assets.base, Transform::default()),
        part(paintwork, &assets.paints[paint][0], Transform::default()),
        part(glass, &assets.glass, Transform::default()),
        part(lamps, &assets.lamps, Transform::default()),
    ];
    // The gauges' needles, on their dials, at rest.
    let needles = DIALS[k]
        .iter()
        .map(|&(at, r, dial)| {
            let tf = Transform::from_translation(at + Vec3::Z * 0.022).with_rotation(Quat::from_rotation_z(SWEEP)).with_scale(Vec3::splat(r));
            (part(&assets.needle, &assets.lamps, tf), dial, -SWEEP)
        })
        .collect();
    let steering = v.wheel_turn().map(|(at, turn)| part(&assets.steering, &assets.base, Transform::from_translation(at).with_rotation(turn)));
    let s = v.spec();
    let wheels =
        s.wheels.iter().map(|&(x, z)| part(&assets.wheels[k], &assets.base, Transform::from_xyz(x, s.wheel.0, z))).collect();
    if v.kind == Kind::Jeep {
        // The spare on the back.
        part(&assets.wheels[k], &assets.base, Transform::from_xyz(0.0, 1.0, 2.2).with_rotation(Quat::from_rotation_y(PI / 2.0)));
    }
    let rotors = (v.kind == Kind::Helicopter).then(|| {
        let main = part(&assets.rotor, &assets.base, Transform::from_translation(HUB));
        let tail = part(&assets.tail, &assets.base, Transform::from_xyz(0.14, 1.85, 5.15));
        (main, tail)
    });
    // A light from each headlight (the helicopter's searchlight), on while
    // it's driven.
    let (at, down): (&[Vec3], f32) = match v.kind {
        Kind::Motorcycle => (&[Vec3::new(0.0, 1.0, -0.78)], 0.1),
        Kind::Sedan => (&[Vec3::new(-0.62, 0.83, -2.29), Vec3::new(0.62, 0.83, -2.29)], 0.1),
        Kind::Jeep => (&[Vec3::new(-0.55, 1.02, -2.18), Vec3::new(0.55, 1.02, -2.18)], 0.1),
        Kind::Helicopter => (&[Vec3::new(0.0, 0.42, -1.58)], 0.7),
    };
    let lamp = SpotLight { intensity: 0.0, range: 50.0, outer_angle: 0.6, inner_angle: 0.35, shadow_maps_enabled: false, ..default() };
    let aim = |at: Vec3| Transform::from_translation(at).with_rotation(Quat::from_rotation_x(-down));
    let lights = at.iter().map(|&at| commands.spawn((lamp, aim(at), ChildOf(root))).id()).collect();
    let ride = Ride {
        v,
        controls: Controls::default(),
        driven: false,
        wheels,
        rotors,
        lights,
        struck: Vec::new(),
        dust: 0.0,
        needles,
        steering,
        health: 1.0,
        wrecked: None,
        fumes: 0.0,
        blow: None,
        parts,
        paint,
        worn: 0,
    };
    commands.entity(root).insert(ride).id()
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
        stick: stick(settings),
    }
}

/// How hard the wheels pull towards the surface they're on, as the
/// settings say (0: not at all).
fn stick(settings: &PlayerSettings) -> f32 {
    if settings.sticky_wheels { settings.sticky_strength } else { 0.0 }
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

/// Getting in and out (E), and what each vehicle is asked to do this
/// frame (the simulation moves them: [`crate::props`]). What came of the
/// last step: whoever's driving into a wall, fast, feels it; creatures
/// driven into get hurt and thrown.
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
    (settings, mut sfx, hands, grip): (Res<PlayerSettings>, ResMut<Sfx>, Res<crate::hands::Hands>, Res<Grip>),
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

    // E: out of this one, or into the nearest in reach.
    // (A wreck's no good to anyone.)
    let near = (player.mode != MoveMode::Noclip)
        .then(|| {
            let whole = rides.iter().filter(|(_, r)| r.wrecked.is_none());
            whole.map(|(e, r)| (e, reach(&player, &r.v))).filter(|(_, d)| *d < 1.6).min_by(|a, b| a.1.total_cmp(&b.1))
        })
        .flatten();
    let near_ride = near.and_then(|(e, _)| rides.get(e).ok()).filter(|_| driving.vehicle.is_none());
    driving.near = near_ride.map(|(_, r)| r.v.kind);
    (driving.health, driving.burning) = near_ride.map_or((1.0, false), |(_, r)| (r.health, r.burning()));
    driving.overturned = near_ride.is_some_and(|(_, r)| r.v.overturned() && !r.v.flipping());
    // (Unless E picked something up or put it down, or the free camera's
    // out: the body's left be.)
    // (Not lying limp, nor dead.)
    if keys.just_pressed(KeyCode::KeyE) && !hands.took_e && player.free.is_none() && !player.limp && !player.dead {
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

    // Who can be run into (the player, unless in a vehicle), and how
    // they're moving.
    let mut boxes = Vec::new();
    if player.seat.is_none() && player.mode != MoveMode::Noclip {
        boxes.push((Hitbox::player(&player), player.vel));
    }
    for (e, c) in &creatures {
        if c.brain.alive() {
            let mut own = Vec::new();
            c.brain.hitboxes(Who::Creature(e), &mut own);
            boxes.extend(own.into_iter().map(|h| (h, c.brain.body.vel)));
        }
    }
    let limit = current.as_ref().map_or(f32::NEG_INFINITY, |c| c.fall_limit());
    for (e, mut ride) in &mut rides {
        let ride = &mut *ride;
        let driven = driving.vehicle == Some(e);
        // Into something solid, fast: whoever's driving feels it, half as
        // much as a fall that fast; and it's heard.
        let crash = ride.v.crash;
        ride.harm((crash - CRASH_SAFE).max(0.0).powi(2) * CRASH_WEAR, &settings);
        if driven {
            combat.hurt_through(0.5 * combat::fall_damage(crash, &settings));
        }
        if crash > 3.5 {
            let v = &ride.v;
            sfx.cue(Sound::Crash, Some(v.pos + Vec3::Y), (crash / 16.0).clamp(0.25, 1.3), (1.2 - crash / 60.0).clamp(0.7, 1.2));
        }
        // What it's asked to do this frame.
        let held = driven && player.free.is_none();
        let mut c = if held { controls(&keys, ride.v.kind, &settings) } else { Controls::default() };
        if held && settings.steer_by_camera {
            c.steer = ride.v.steer_toward(player.yaw);
        }
        (c.handling, c.stick) = (settings.handling, stick(&settings));
        (ride.controls, ride.driven) = (c, driven);
        ride.v.begin(c);
        // (Paused, it stands still: no dust, no running into anyone.)
        if !game.simulating() {
            continue;
        }
        // Each tyre sliding (sideways, locked or spinning) kicks up dust
        // where it touches the ground.
        ride.dust -= dt;
        let v = &ride.v;
        if v.slide > 4.0 && ride.dust <= 0.0 {
            ride.dust = 0.05;
            for (k, &(x, z)) in v.spec().wheels.iter().enumerate().filter(|(k, _)| v.skids[*k] > 4.0) {
                effects.burst(Burst::Dust, v.pos + v.rot * Vec3::new(x, v.travel[k] + 0.05, z), Vec3::Y - v.vel.normalize_or_zero() * 0.5);
            }
        }
        // Whoever it runs into fast gets hurt, and thrown (driven or not, as
        // by a prop; not while the gravity gun holds it).
        ride.struck.retain_mut(|(_, t)| {
            *t -= dt;
            *t > 0.0
        });
        let hits = if grip.held() == Some(e) { Vec::new() } else { ride.v.strikes(&boxes) };
        for (k, damage, throw) in hits {
            let (h, _) = boxes[k];
            if ride.struck.iter().any(|(w, _)| *w == h.who) {
                continue;
            }
            ride.struck.push((h.who, 0.6));
            let at = (h.a + h.b) * 0.5;
            match h.who {
                Who::Player => {
                    combat.hurt(damage * 0.5);
                    player.launch(throw * 0.6);
                    player.knocked |= throw.length() * 0.6 >= crate::gravity::KNOCK_SPEED;
                }
                Who::Creature(who) => {
                    let Ok((_, mut c)) = creatures.get_mut(who) else { continue };
                    c.brain.violent();
                    if c.brain.wound(h.part, damage, Who::Player) {
                        combat.kills += 1;
                    }
                    c.brain.body.vel += throw;
                    c.brain.knocked |= throw.length() >= crate::gravity::KNOCK_SPEED;
                    effects.impact(at, -throw.normalize_or_zero(), throw.normalize_or_zero(), Struck::Creature(h.side), false);
                    sfx.cry(c.brain.species, Cry::Hurt, at, 1.0);
                }
            }
            sfx.cue(Sound::Thud, Some(at), (damage / 60.0).clamp(0.4, 1.3), 0.8);
            // (Each one it hits holds it back a little.)
            let slowed = -ride.v.vel * 0.07;
            ride.v.knock(at, slowed);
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
}

/// After the step: the driver sits where the seat is now, and sees from
/// there (or from behind); the HUD's numbers.
fn ride_along(
    time: Res<Time>,
    settings: Res<PlayerSettings>,
    mut world: ResMut<CollisionWorld>,
    mut player: ResMut<Player>,
    mut driving: ResMut<Driving>,
    rides: Query<&Ride>,
    mut cameras: Query<&mut Transform, With<MainCamera>>,
) {
    driving.kind = None;
    let Some(ride) = driving.vehicle.and_then(|e| rides.get(e).ok()) else { return };
    let v = &ride.v;
    let seat = v.seat();
    let p = &mut *player;
    if p.seat.is_none() {
        return;
    }
    p.seat = Some(seat);
    p.pos = seat.eye - Vec3::Y * EYE;
    p.vel = v.vel;
    p.grounded = v.grounded;
    p.touches.clear();
    let ahead = v.ahead();
    p.heading = (-ahead.x).atan2(-ahead.z);
    p.turn = 0.0;
    // The view turns with it (unless it's steering where the view looks).
    let turned = (p.heading - driving.heading + PI).rem_euclid(TAU) - PI;
    if !settings.steer_by_camera {
        p.yaw += turned;
    }
    driving.heading = p.heading;
    driving.kind = Some(v.kind);
    driving.overturned = v.overturned() && !v.flipping();
    driving.speed = v.speed();
    driving.rotor = v.rotor;
    (driving.health, driving.burning) = (ride.health, ride.burning());
    (driving.gear, driving.rev, driving.slide) = (v.gear, v.rev, v.slide);
    let below = v.pos + Vec3::Y * 0.1;
    driving.height = world.ray(below, below - Vec3::Y * 500.0).map_or(500.0, |h| h.t * 500.0);
    let at = player::view(p, &mut world, &settings, time.delta_secs());
    // (Unless the free camera's out.)
    for mut t in cameras.iter_mut().filter(|_| p.free.is_none()) {
        (t.translation, t.rotation) = (at, p.look_rotation());
    }
}

/// What wears vehicles down, and what comes of it: shots and blows at
/// them, and the share of those aimed at whoever's driving that they keep
/// off, take off their health (crashes and blasts do too: [`drive`],
/// [`crate::explosives`]). The paint dulls as it goes; worn, a vehicle
/// smokes from its engine, then black; nearly done, it burns, and burns
/// down until it blows up, throwing its driver out, and leaves a burnt
/// wreck that burns a while and smokes a while longer.
#[allow(clippy::too_many_arguments)]
fn wear(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    assets: Option<Res<VehicleAssets>>,
    mut props: ResMut<Props>,
    mut world: ResMut<CollisionWorld>,
    mut player: ResMut<Player>,
    mut driving: ResMut<Driving>,
    mut rides: Query<(Entity, &mut Ride)>,
    (mut combat, mut blasts, mut effects): (ResMut<Combat>, ResMut<crate::explosives::Blasts>, ResMut<Effects>),
    (mut sfx, mut gibs): (ResMut<Sfx>, ResMut<crate::effects::Gibs>),
) {
    let dt = time.delta_secs().min(0.05);
    let seated = driving.vehicle.filter(|_| player.seat.is_some());
    for (e, at, damage) in std::mem::take(&mut props.dents) {
        if let Ok((_, mut ride)) = rides.get_mut(e) {
            ride.harm_at(damage, at, &settings);
        }
    }
    let covered = std::mem::take(&mut combat.covered);
    if let Some(e) = seated
        && let Ok((_, mut ride)) = rides.get_mut(e)
    {
        ride.harm(covered, &settings);
    }
    combat.cover = seated.and_then(|e| rides.get(e).ok()).filter(|(_, r)| r.wrecked.is_none()).map_or(0.0, |(_, r)| r.v.kind.cover());
    let Some(assets) = assets else { return };
    if !game.simulating() || dt <= 0.0 {
        return;
    }
    for (e, mut ride) in &mut rides {
        let ride = &mut *ride;
        // Burning, it burns down.
        if ride.burning() && ride.wrecked.is_none() && settings.vehicle_damage {
            ride.health -= BURN_DOWN * dt;
        }
        if ride.health <= 0.0 && ride.wrecked.is_none() {
            // Blown up: the blast, the wreck jumping with it, its driver
            // thrown out into it; burnt black, its glass gone. (The wreck
            // can take so much more before it falls apart.)
            ride.wrecked = Some(0.0);
            ride.health = WRECK_HEALTH;
            let v = &mut ride.v;
            let at = v.pos + v.rot * (v.spec().com + Vec3::Y * 0.3);
            let (radius, damage, push) = WRECK_BLAST;
            let by = Who::Player;
            blasts.0.push(crate::explosives::Blast { at, radius, damage, push, by, spares: None, splat: false });
            v.knock(at + v.rot * Vec3::new(0.3, 0.0, 0.2), Vec3::Y * 6.0);
            // (Only if they're still in it: killed by the same blow, they've
            // gone back to the start already, and stay there.)
            if seated == Some(e) {
                let out = v.way_out(&mut world).unwrap_or(v.pos + Vec3::Y * 2.5);
                let (vel, facing) = (v.vel, v.ahead());
                player.seat = None;
                player.place(out + Vec3::Y * EYE, facing);
                player.vel = vel + Vec3::Y * 3.0;
                driving.vehicle = None;
            }
            for k in [0, 1, 3] {
                commands.entity(ride.parts[k]).insert(MeshMaterial3d(assets.charred.clone()));
            }
            commands.entity(ride.parts[2]).insert(Visibility::Hidden);
            ride.worn = 3;
        }
        if let Some(t) = &mut ride.wrecked {
            *t += dt;
        }
        // A wreck's had its time, or taken all it can: in pieces.
        if ride.done() {
            if seated == Some(e) {
                let v = &ride.v;
                let out = v.way_out(&mut world).unwrap_or(v.pos + Vec3::Y * 2.5);
                player.seat = None;
                player.place(out + Vec3::Y * EYE, v.ahead());
                driving.vehicle = None;
            }
            fall_apart(&mut commands, &assets, e, ride, (&mut effects, &mut gibs), &mut sfx);
            continue;
        }
        // The paint, dulling as it goes.
        let worn = if ride.health < 0.33 { 2 } else if ride.health < 0.66 { 1 } else { 0 };
        if ride.worn < 3 && worn != ride.worn {
            ride.worn = worn;
            commands.entity(ride.parts[1]).insert(MeshMaterial3d(assets.paints[ride.paint][worn as usize].clone()));
        }
        // Smoke from the engine, pale then black; flames; a wreck's from
        // all over it.
        ride.fumes -= dt;
        let puff = match ride.wrecked {
            Some(t) if t < WRECK_FIRE => Some((Burst::Flames, 0.04)),
            Some(t) if t < WRECK_FIRE + WRECK_SMOKE => Some((Burst::Soot, 0.3)),
            Some(_) => None,
            None if ride.burning() => Some((Burst::Flames, 0.06)),
            None if ride.health < 0.35 => Some((Burst::Soot, 0.12)),
            None if ride.health < 0.6 => Some((Burst::Fumes, 0.25)),
            None => None,
        };
        if let Some((burst, every)) = puff
            && ride.fumes <= 0.0
        {
            ride.fumes = every;
            let v = &ride.v;
            // (A wreck's flames come from all over it.)
            let from = match ride.wrecked {
                Some(t) if (t * 25.0) as i32 % 2 == 0 => v.spec().com + Vec3::Y * 0.5,
                _ => v.kind.engine(),
            };
            effects.burst(burst, v.pos + v.rot * from, Vec3::Y);
        }
    }
}

/// The models: where they are, wheels turning (and steering, and riding up
/// and down), rotors spinning, the gauges' needles moving, lights on while
/// driven.
fn animate(
    time: Res<Time>,
    driving: Res<Driving>,
    mut rides: Query<(Entity, &mut Ride)>,
    mut transforms: Query<&mut Transform>,
    mut lights: Query<&mut SpotLight>,
) {
    let ease = 1.0 - (-10.0 * time.delta_secs()).exp();
    for (e, mut ride) in &mut rides {
        let ride = &mut *ride;
        let v = &ride.v;
        // The gauges: how fast it's going (up to a little over its top
        // speed), the revs (the rotor's), what it can take yet, how high
        // it's flying (up to 150 m); a wreck's all at rest.
        let driven = driving.vehicle == Some(e);
        for (needle, dial, at) in &mut ride.needles {
            let reads = match dial {
                Dial::Speed => v.vel.length() / (v.spec().top * 1.15),
                Dial::Revs if v.kind == Kind::Helicopter => v.rotor,
                Dial::Revs => v.rev,
                Dial::Health => ride.health,
                Dial::Height => if driven { driving.height / 150.0 } else { 0.0 },
            };
            let reads = if ride.wrecked.is_some() { 0.0 } else { reads.clamp(0.0, 1.02) };
            *at += (-SWEEP + 2.0 * SWEEP * reads - *at) * ease;
            if let Ok(mut tf) = transforms.get_mut(*needle) {
                tf.rotation = Quat::from_rotation_z(-*at);
            }
        }
        if let Ok(mut tf) = transforms.get_mut(e) {
            (tf.translation, tf.rotation) = (v.pos, v.shown());
        }
        // The steering wheel turned as it steers.
        if let (Some(wheel), Some((_, turn))) = (ride.steering, v.wheel_turn())
            && let Ok(mut tf) = transforms.get_mut(wheel)
        {
            tf.rotation = turn;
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
        // (A pair each a little less bright than one alone.)
        let bright = if ride.lights.len() > 1 { 2.2e6 } else { 3.0e6 };
        for &light in &ride.lights {
            if let Ok(mut light) = lights.get_mut(light) {
                light.intensity = if driving.vehicle == Some(e) { bright } else { 0.0 };
            }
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
    let wreck = std::array::from_fn(|k| {
        // (Fewer for the motorcycle: it's small.)
        let pieces = if Kind::ALL[k] == Kind::Motorcycle { 5 } else { 10 };
        wreck_pieces(builds[k](), pieces).into_iter().map(|(shape, c, h)| (meshes.add(shape.mesh()), c, h)).collect()
    });
    // One side drawn (insides are built as such): two would show both
    // where boxes meet.
    let solid = |base_color: Color, rough: f32, reflect: f32| StandardMaterial {
        base_color,
        perceptual_roughness: rough,
        reflectance: reflect,
        ..default()
    };
    // Each paint new, then dulled and darkened with wear.
    let paints = PAINTS
        .iter()
        .map(|&[r, g, b]| {
            let mut worn = |k: f32| {
                let dull = |c: u8| (c as f32 * (1.0 - 0.28 * k) + 34.0 * k) as u8;
                materials.add(solid(srgb(dull(r), dull(g), dull(b)), 0.35 + 0.25 * k, 0.6 - 0.25 * k))
            };
            [worn(0.0), worn(1.0), worn(2.0)]
        })
        .collect();
    // A gauge's needle: a sliver tapering to its tip.
    let mut needle = Shape::default();
    needle.quad([Vec3::new(-0.12, -0.15, 0.0), Vec3::new(0.12, -0.15, 0.0), Vec3::new(0.036, 0.85, 0.0), Vec3::new(-0.036, 0.85, 0.0)], Vec3::NEG_Z, srgb(240, 70, 45));
    commands.insert_resource(VehicleAssets {
        parts,
        wheels,
        rotor: meshes.add(rotor.mesh()),
        steering: meshes.add(steering_wheel().mesh()),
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
        charred: materials.add(solid(srgb(30, 28, 27), 1.0, 0.05)),
        needle: meshes.add(needle.mesh()),
        wreck,
    });
}

/// A vehicle's body, paintwork and lamps (`parts`, as its build makes
/// them) broken into so many `pieces`, as its wreck falls apart: each closed over
/// where it broke, with its middle and how far it reaches.
fn wreck_pieces(parts: [Shape; 4], pieces: usize) -> Vec<(Shape, Vec3, Vec3)> {
    let [mut body, paint, _, lamps] = parts;
    body.append(paint);
    body.append(lamps);
    body.shatter(pieces, 7 * pieces as u64, srgb(40, 37, 35))
}

/// A wreck falls apart: its body in pieces, its wheels and rotors off, each
/// flung out (gently if it just fell apart, from where it was hit if it was
/// hit), with a puff of soot and a crash; and it's gone.
fn fall_apart(commands: &mut Commands, assets: &VehicleAssets, e: Entity, ride: &Ride, (effects, gibs): (&mut Effects, &mut crate::effects::Gibs), sfx: &mut Sfx) {
    let v = &ride.v;
    let (pos, rot, k) = (v.pos, v.shown(), v.kind as usize);
    let s = v.spec();
    let middle = pos + rot * s.com;
    let mut pieces: Vec<(Handle<Mesh>, Handle<StandardMaterial>, Vec3, Vec3)> =
        assets.wreck[k].iter().map(|(mesh, c, h)| (mesh.clone(), assets.charred.clone(), *c, *h)).collect();
    let wheel = Vec3::new(s.wheel.1 * 0.5, s.wheel.0, s.wheel.0);
    pieces.extend(s.wheels.iter().map(|&(x, z)| (assets.wheels[k].clone(), assets.base.clone(), Vec3::new(x, s.wheel.0, z), wheel)));
    if v.kind == Kind::Helicopter {
        pieces.push((assets.rotor.clone(), assets.base.clone(), HUB, Vec3::new(1.0, 0.05, 1.0)));
        pieces.push((assets.tail.clone(), assets.base.clone(), Vec3::new(0.14, 1.85, 5.15), Vec3::new(0.05, 0.4, 0.4)));
    }
    let n = gibs.budget(pieces.len());
    let mut seed = e.to_bits().wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut rand = || {
        seed ^= seed >> 29;
        seed = seed.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        (seed >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
    };
    for (mesh, material, centre, half) in pieces.into_iter().take(n) {
        let at = pos + rot * centre;
        let out = (at - middle).normalize_or(Vec3::Y);
        let vel = match ride.blow.filter(|_| ride.health <= 0.0) {
            Some((from, damage)) => {
                let away = (at - from).normalize_or(out);
                v.vel + away * (2.0 + damage / 15.0).clamp(2.0, 12.0) * (0.7 + 0.3 * rand().abs()) + Vec3::Y * (1.0 + rand().abs())
            }
            // Slumping apart.
            None => v.vel + out * (0.4 + 0.5 * rand().abs()) + Vec3::Y * 0.4 * rand().abs(),
        };
        let spin = Vec3::new(rand(), rand(), rand()) * if ride.blow.is_some() && ride.health <= 0.0 { 6.0 } else { 1.5 };
        let radius = half.min_element().clamp(0.05, 0.4);
        let debris = Debris::new(vel, spin, radius, 8.0 + 4.0 * rand().abs(), false);
        crate::effects::tear_off(commands, gibs, (Mesh3d(mesh), MeshMaterial3d(material)), Transform::from_translation(-centre), (at, rot), debris);
    }
    for _ in 0..3 {
        effects.burst(Burst::Soot, middle + Vec3::new(rand(), 0.3 * rand().abs(), rand()) * 0.8, Vec3::Y);
    }
    sfx.cue(Sound::Crash, Some(middle), 1.0, 0.8);
    commands.entity(e).despawn();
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

/// A steering wheel's column, from the wheel at `at` forward into the
/// dashboard at `dash` (the wheel itself turns: [`steering_wheel`]).
fn steering_wheel_column(s: &mut Shape, at: Vec3, dash: Vec3) {
    s.tube(at, dash, (0.025, 0.025), 5, c(DARK));
}

/// How a steering wheel is tilted towards the driver, and how far it turns
/// either way at full lock (radians).
const WHEEL_TILT: f32 = 1.15;
const WHEEL_LOCK: f32 = 120.0 * PI / 180.0;

/// A steering wheel, centred on its hub and tilted to the driver: a rim, a
/// hub and three spokes (so it's seen to turn).
fn steering_wheel() -> Shape {
    let mut s = Shape::default();
    let tilt = Quat::from_rotation_x(WHEEL_TILT);
    s.ring(Vec3::ZERO, tilt, (0.17, 0.022), (16, 4), c(DARK));
    s.ball(Vec3::ZERO, Vec3::splat(0.04), 0, c(DARK));
    for spoke in [Vec3::X, Vec3::NEG_X, Vec3::Z] {
        s.tube(Vec3::ZERO, tilt * (spoke * 0.16), (0.014, 0.01), 4, c(DARK));
    }
    s
}

/// How wide a seam is, either side of its line.
const SEAM: f32 = 0.006;

/// A panel's seam: a thin dark groove from `a` to `b` along a face whose
/// outside is `out` (a unit vector), standing a hair proud of it.
fn seam(s: &mut Shape, a: Vec3, b: Vec3, out: Vec3) {
    let along = (b - a).normalize_or(Vec3::X);
    let rot = Quat::from_mat3(&Mat3::from_cols(along, out, along.cross(out)));
    s.cuboid((a + b) * 0.5 + out * 0.002, Vec3::new(a.distance(b) * 0.5, 0.003, SEAM), rot, c(DARK));
}

/// A rectangle of seams on a face (`out` its outside), round corners
/// `a`, `b`, `c` and `d` in order: the first and third reaching over the
/// corners, the others between them (so none lies over another).
fn panel(s: &mut Shape, corners: [Vec3; 4], out: Vec3) {
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        let along = (b - a).normalize_or(Vec3::X) * SEAM;
        if k % 2 == 0 {
            seam(s, a - along, b + along, out);
        } else {
            seam(s, a + along, b - along, out);
        }
    }
}

/// A gauge on a dashboard face looking towards +z, centred `at`: a dark
/// bezel and a lit dial, with ticks round its sweep (its needle's a part
/// of its own, turned as it reads: [`DIALS`]).
fn gauge(body: &mut Shape, lamps: &mut Shape, at: Vec3, r: f32, dial: Color) {
    body.tube(at, at + Vec3::Z * 0.012, (r * 1.18, r * 1.18), 12, c(DARK));
    lamps.tube(at + Vec3::Z * 0.012, at + Vec3::Z * 0.016, (r, r), 12, dial);
    for k in 0..=8 {
        let a = -SWEEP + 2.0 * SWEEP * k as f32 / 8.0;
        let (dir, z) = (Vec3::new(a.sin(), a.cos(), 0.0), Vec3::Z * 0.0195);
        let across = Vec3::new(dir.y, -dir.x, 0.0) * (r * 0.035);
        let (a, b) = (at + z + dir * (r * 0.72), at + z + dir * (r * 0.92));
        lamps.quad([a - across, a + across, b + across, b - across], at, srgb(40, 44, 52));
    }
}

/// From the lower of `a` and `b` to the higher.
fn span(a: f32, b: f32) -> (f32, f32) {
    (a.min(b), a.max(b))
}

/// A number plate on a face looking along `out` (z), centred `at`.
fn plate(s: &mut Shape, at: Vec3, out: f32) {
    // (Each layer on the one under it.)
    slab(s, (at.x - 0.27, at.x + 0.27), (at.y - 0.065, at.y + 0.065), span(at.z, at.z + 0.008 * out), c(DARK));
    slab(s, (at.x - 0.255, at.x + 0.255), (at.y - 0.05, at.y + 0.05), span(at.z + 0.008 * out, at.z + 0.011 * out), srgb(236, 232, 214));
    for k in 0..6 {
        let x = at.x - 0.18 + k as f32 * 0.072;
        slab(s, (x - 0.018, x + 0.018), (at.y - 0.03, at.y + 0.03), span(at.z + 0.011 * out, at.z + 0.014 * out), c(DARK));
    }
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
    // Underneath (the whole width but where the tyres are), bumpers,
    // grille, the wheel wells (between the tyres, down to the underside).
    for z in [(-2.1, -1.75), (-0.95, 1.0), (1.75, 2.1)] {
        slab(&mut body, (-0.86, 0.86), (0.26, 0.32), z, c(DARK));
    }
    for z in [(-2.3, -2.25), (2.25, 2.3)] {
        slab(&mut body, (-0.88, 0.88), (0.36, 0.56), z, c(TRIM));
    }
    slab(&mut body, (-0.42, 0.42), (0.62, 0.8), (-2.26, -2.25), c(DARK));
    for z in [(-1.75, -0.95), (1.0, 1.75)] {
        slab(&mut body, (-0.62, 0.62), (0.26, 0.72), z, c(DARK));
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
    // (The back seat's back stays clear of the rear window sloping in over it.)
    slab(&mut body, (-0.7, 0.7), (0.8, 0.95), (1.0, 1.28), c(SEAT));
    slab(&mut body, (-0.7, 0.7), (0.8, 1.2), (1.28, 1.36), c(SEAT));
    let s = &SEDAN;
    steering_wheel_column(&mut body, (s.grips[0] + s.grips[1]) * 0.5, Vec3::new(-0.38, 1.03, -0.62));
    pedals(&mut body, s.feet, 0.42);
    for x in [-0.62f32, 0.62] {
        slab(&mut lamps, (x - 0.2, x + 0.2), (0.76, 0.9), (-2.265, -2.245), Color::WHITE);
        slab(&mut lamps, (x - 0.18, x + 0.18), (0.8, 0.9), (2.245, 2.265), srgb(220, 30, 30));
    }
    sedan_details(&mut body, &mut lamps);
    [body, paint, glass, lamps]
}

/// The sedan's finer points. Outside: the bonnet's and the boot's seams,
/// a badge on each and a handle on the boot; each door's outline, its
/// handle, the trim along the windows' foot, mirrors on the front doors;
/// number plates. Inside: the dashboard's gauges under their hood, its
/// vents, the glovebox; the console down the middle with its screen, and
/// the gear lever between the seats.
fn sedan_details(body: &mut Shape, lamps: &mut Shape) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    // Bonnet and boot lids, on top.
    for (z0, z1) in [(-2.22, -1.0), (1.6, 2.22)] {
        panel(body, [v(-0.86, 1.0, z0), v(0.86, 1.0, z0), v(0.86, 1.0, z1), v(-0.86, 1.0, z1)], Vec3::Y);
    }
    body.tube(v(0.0, 1.0, -2.1), v(0.0, 1.012, -2.1), (0.04, 0.04), 10, c(METAL));
    body.tube(v(0.0, 0.84, 2.25), v(0.0, 0.84, 2.262), (0.035, 0.035), 10, c(METAL));
    slab(body, (-0.16, 0.16), (0.72, 0.745), (2.25, 2.262), c(METAL));
    for side in [-1.0f32, 1.0] {
        let x = 0.9 * side;
        let out = Vec3::X * side;
        // The doors: front and back, from the sill up to the windows.
        for (z0, z1) in [(-0.93, 0.22), (0.25, 0.98)] {
            panel(body, [v(x, 0.37, z0), v(x, 0.37, z1), v(x, 0.97, z1), v(x, 0.97, z0)], out);
            let handle = z1 - 0.2;
            slab(body, span(x, x + 0.014 * side), (0.84, 0.865), (handle - 0.07, handle + 0.07), c(METAL));
        }
        // The fronts' bonnet line down the wings.
        seam(body, v(x, 0.97, -1.0), v(x, 0.74, -1.0), out);
        slab(body, span(x, x + 0.008 * side), (0.985, 1.0), (-0.93, 1.53), c(TRIM));
        // A mirror on a stalk where the windscreen meets the door.
        body.tube(v(0.88 * side, 1.04, -0.84), v(0.99 * side, 1.08, -0.8), (0.018, 0.018), 5, c(DARK));
        slab(body, span(0.97 * side, 1.1 * side), (1.03, 1.15), (-0.86, -0.76), c(DARK));
        slab(body, span(0.98 * side, 1.09 * side), (1.04, 1.14), (-0.762, -0.756), c(METAL));
    }
    plate(body, v(0.0, 0.46, -2.3), -1.0);
    plate(body, v(0.0, 0.64, 2.25), 1.0);
    // The dashboard: a hood over the gauges in front of the wheel, the
    // gauges, vents across the middle and at the ends, a glovebox; under
    // it a knee panel.
    slab(body, (-0.64, -0.12), (1.12, 1.15), (-0.8, -0.6), c(TRIM));
    for &(at, r, _) in DIALS[Kind::Sedan as usize] {
        gauge(body, lamps, at, r, srgb(210, 236, 255));
    }
    for (x0, x1) in [(-0.1, 0.1), (-0.8, -0.68), (0.68, 0.8)] {
        slab(body, (x0, x1), (1.04, 1.09), (-0.62, -0.612), c((20, 20, 22)));
        for y in [1.055, 1.075] {
            slab(body, (x0, x1), (y - 0.004, y + 0.004), (-0.612, -0.608), c(TRIM));
        }
    }
    slab(body, (-0.82, 0.82), (0.72, 1.0), (-0.93, -0.74), c(DARK));
    panel(body, [v(0.22, 0.8, -0.74), v(0.62, 0.8, -0.74), v(0.62, 0.95, -0.74), v(0.22, 0.95, -0.74)], Vec3::Z);
    slab(body, (0.38, 0.46), (0.87, 0.89), (-0.74, -0.728), c(METAL));
    // The console: up into the dashboard with its screen and buttons, and
    // on between the seats with the gear lever.
    slab(body, (-0.12, 0.12), (0.42, 0.99), (-0.745, -0.56), c(TRIM));
    lamps.cuboid(v(0.0, 0.9, -0.556), Vec3::new(0.09, 0.05, 0.004), Quat::from_rotation_x(-0.15), srgb(120, 190, 255));
    for k in 0..4 {
        let x = -0.075 + k as f32 * 0.05;
        slab(body, (x - 0.015, x + 0.015), (0.79, 0.81), (-0.56, -0.552), c(DARK));
    }
    slab(body, (-0.11, 0.11), (0.42, 0.62), (-0.56, 0.35), c(DARK));
    body.tube(v(0.0, 0.62, -0.25), v(0.0, 0.76, -0.3), (0.012, 0.012), 5, c(METAL));
    body.ball(v(0.0, 0.78, -0.31), Vec3::splat(0.03), 1, c(DARK));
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
    // Inside: the floor (between the rear tyres, clear of them), the rear
    // wheels' housings over them, firewall and dashboard, seats front and
    // back, the wheel and pedals.
    for z in [(-0.82, 0.88), (1.82, 1.97)] {
        slab(&mut body, (-0.86, 0.86), (0.58, 0.68), z, c(DARK));
    }
    slab(&mut body, (-0.6, 0.6), (0.58, 0.68), (0.88, 1.82), c(DARK));
    for s in [-1.0f32, 1.0] {
        let x = |a: f32, b: f32| if s < 0.0 { (-b, -a) } else { (a, b) };
        slab(&mut body, x(0.6, 0.66), (0.58, 0.98), (0.88, 1.82), c(DARK));
        slab(&mut body, x(0.66, 0.86), (0.94, 0.98), (0.88, 1.82), c(DARK));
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
    steering_wheel_column(&mut body, (s.grips[0] + s.grips[1]) * 0.5, Vec3::new(-0.42, 1.3, -0.6));
    pedals(&mut body, s.feet, 0.68);
    jeep_details(&mut body, &mut lamps);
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

/// The jeep's finer points. Outside: the bonnet's seams, the clamps
/// holding it down and louvres down its sides; each side's door, hinged at
/// the front, its handle; the tailgate's outline and the spare tyre on
/// it; number plates. Inside: gauges in the dashboard, the glovebox, a
/// grab handle for the passenger; the gear lever and the transfer case's
/// beside it.
fn jeep_details(body: &mut Shape, lamps: &mut Shape) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    panel(body, [v(-0.64, 1.25, -2.02), v(0.64, 1.25, -2.02), v(0.64, 1.25, -0.86), v(-0.64, 1.25, -0.86)], Vec3::Y);
    for side in [-1.0f32, 1.0] {
        let out = Vec3::X * side;
        for z in [-1.75f32, -1.1] {
            slab(body, span(0.68 * side, 0.705 * side), (1.08, 1.24), (z - 0.03, z + 0.03), c(METAL));
        }
        for k in 0..4 {
            let z = -1.62 + k as f32 * 0.1;
            slab(body, span(0.68 * side, 0.69 * side), (1.05, 1.19), (z - 0.025, z + 0.025), c((20, 20, 22)));
        }
        // The door, from just behind the wing to the seat's back.
        let x = 0.92 * side;
        panel(body, [v(x, 0.62, -0.8), v(x, 0.62, 0.52), v(x, 1.37, 0.52), v(x, 1.37, -0.8)], out);
        for y in [0.8f32, 1.2] {
            slab(body, span(x, x + 0.02 * side), (y - 0.05, y + 0.05), (-0.79, -0.71), c(METAL));
        }
        slab(body, span(x, x + 0.016 * side), (1.18, 1.21), (0.3, 0.44), c(METAL));
    }
    // The tailgate, and the spare on it.
    panel(body, [v(-0.82, 0.73, 2.05), v(0.82, 0.73, 2.05), v(0.82, 1.35, 2.05), v(-0.82, 1.35, 2.05)], Vec3::Z);
    body.tube(v(0.0, 1.08, 2.06), v(0.0, 1.08, 2.3), (0.4, 0.4), 14, c((28, 28, 30)));
    body.tube(v(0.0, 1.08, 2.3), v(0.0, 1.08, 2.31), (0.22, 0.22), 10, c(METAL));
    plate(body, v(0.0, 0.59, -2.15), -1.0);
    plate(body, v(0.0, 0.59, 2.12), 1.0);
    // The dashboard: gauges before the wheel, a glovebox, a grab handle.
    for &(at, r, _) in DIALS[Kind::Jeep as usize] {
        gauge(body, lamps, at, r, srgb(255, 236, 196));
    }
    panel(body, [v(0.22, 1.13, -0.58), v(0.66, 1.13, -0.58), v(0.66, 1.3, -0.58), v(0.22, 1.3, -0.58)], Vec3::Z);
    body.tube(v(0.26, 1.36, -0.6), v(0.26, 1.44, -0.62), (0.014, 0.014), 5, c(DARK));
    body.tube(v(0.62, 1.36, -0.6), v(0.62, 1.44, -0.62), (0.014, 0.014), 5, c(DARK));
    body.tube(v(0.24, 1.44, -0.62), v(0.64, 1.44, -0.62), (0.016, 0.016), 6, c(DARK));
    // The levers, up from the floor between the seats.
    for (x, top) in [(-0.04f32, 1.02f32), (0.08, 0.94)] {
        body.tube(v(x, 0.68, -0.3), v(x, top, -0.36), (0.013, 0.013), 5, c(METAL));
        body.ball(v(x, top + 0.02, -0.365), Vec3::splat(0.03), 1, c(DARK));
    }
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
    // The speedometer above the lamp, facing the rider.
    body.tube(Vec3::new(0.0, 1.15, -0.6), Vec3::new(0.0, 1.17, -0.58), (0.05, 0.055), 10, c(DARK));
    for &(at, r, _) in DIALS[Kind::Motorcycle as usize] {
        gauge(&mut body, &mut lamps, at, r, srgb(210, 236, 255));
    }
    slab(&mut lamps, (-0.06, 0.06), (0.92, 0.97), (0.84, 0.86), srgb(220, 30, 30));
    [body, paint, glass, lamps]
}

fn helicopter() -> [Shape; 4] {
    let [mut body, mut paint, mut glass, mut lamps] = [(); 4].map(|_| Shape::default());
    let w = Color::WHITE;
    // The hull low, open above the seats; over it a dome on the same
    // footprint, glass over the cabin (to see out of, and in) and painted
    // behind it; the engine behind carrying the mast and the tail.
    let (hull, size) = (Vec3::new(0.0, 0.75, -0.2), Vec3::new(0.9, 0.45, 1.6));
    let rim = Vec3::new(0.0, RIM, 0.0);
    let mut shell = Shape::default();
    shell.ball(hull, size, 2, w);
    paint.append(shell.clip(rim, Vec3::Y));
    // (Through the hull's rim, as wide as it is there.)
    let wide = (1.0 - ((RIM - hull.y) / size.y).powi(2)).sqrt();
    let (top, dome) = (Vec3::new(size.x * wide, 0.75, size.z * wide), Vec3::new(hull.x, RIM, hull.z));
    let half_dome = |keep: Vec3| {
        let mut d = Shape::default();
        d.ball(dome, top, 2, w);
        d.clip(rim, Vec3::NEG_Y).clip(Vec3::new(0.0, 0.0, BULKHEAD), keep)
    };
    paint.append(half_dome(Vec3::NEG_Z));
    glass.append(half_dome(Vec3::Z));
    paint.ball(Vec3::new(0.0, 1.25, 0.8), Vec3::new(0.6, 0.45, 0.7), 1, w);
    paint.tube(Vec3::new(0.0, 1.2, 1.3), Vec3::new(0.0, 1.55, 5.15), (0.26, 0.1), 8, w);
    paint.cuboid(Vec3::new(0.0, 1.95, 5.05), Vec3::new(0.03, 0.42, 0.26), Quat::from_rotation_x(-0.25), w);
    paint.cuboid(Vec3::new(0.0, 1.48, 4.5), Vec3::new(0.55, 0.025, 0.14), Quat::IDENTITY, w);
    paint.cuboid(Vec3::new(0.0, 1.66, 0.6), Vec3::new(0.3, 0.12, 0.45), Quat::IDENTITY, w);
    // Skids and their struts, the mast.
    for x in [-0.85f32, 0.85] {
        body.tube(Vec3::new(x, 0.05, -1.6), Vec3::new(x, 0.05, 1.3), (0.045, 0.045), 6, c(DARK));
        body.tube(Vec3::new(x, 0.05, -1.6), Vec3::new(x, 0.22, -1.85), (0.041, 0.041), 6, c(DARK));
        for z in [-0.8f32, 0.7] {
            body.tube(Vec3::new(x, 0.05, z), Vec3::new(x * 0.62, 0.5, z + 0.1), (0.035, 0.035), 5, c(DARK));
        }
    }
    body.tube(Vec3::new(0.0, 1.72, -0.1), Vec3::new(0.0, 2.36, -0.1), (0.06, 0.06), 6, c(DARK));
    // The cabin: lined inside, a floor, two seats, the panel and its
    // gauges, the stick between the pilot's knees and the lever by their
    // side, pedals, and a bulkhead behind.
    let mut lining = Shape::default();
    lining.ball(hull, size * 0.97, 2, c(TRIM));
    body.append(lining.clip(rim, Vec3::Y).inside_out());
    slab(&mut body, (-0.3, 0.3), (0.47, 0.5), (-0.95, 0.4), c(DARK));
    for x in [-0.25f32, 0.25] {
        slab(&mut body, (x - 0.2, x + 0.2), (0.5, 0.7), (-0.65, -0.25), c(SEAT));
        slab(&mut body, (x - 0.2, x + 0.2), (0.5, 1.3), (-0.25, -0.17), c(SEAT));
    }
    slab(&mut body, (-0.35, 0.35), (0.85, 1.08), (-1.25, -1.12), c(DARK));
    let s = &HELICOPTER;
    let [lever, stick] = s.grips;
    body.tube(Vec3::new(stick.x, 0.5, stick.z + 0.06), stick, (0.022, 0.022), 5, c(DARK));
    body.ball(stick, Vec3::splat(0.035), 0, c(TRIM));
    body.tube(Vec3::new(lever.x, 0.55, -0.25), lever, (0.022, 0.022), 5, c(DARK));
    body.ball(lever, Vec3::splat(0.035), 0, c(TRIM));
    pedals(&mut body, s.feet, 0.5);
    // The bulkhead: low across the hull, then up into the dome as it is
    // there, closing the cabin off behind.
    slab(&mut body, (-0.5, 0.5), (0.55, RIM), (BULKHEAD, BULKHEAD + 0.05), c(DARK));
    let across = ((1.0 - ((BULKHEAD - dome.z) / top.z).powi(2)).max(0.0)).sqrt() * 0.97;
    let arc = |k: usize| {
        let t = PI * k as f32 / 12.0;
        Vec3::new(t.cos() * top.x * across, RIM + t.sin() * top.y * across, BULKHEAD + 0.02)
    };
    for k in 0..12 {
        body.tri(Vec3::new(0.0, RIM, BULKHEAD + 0.02), arc(k), arc(k + 1), Vec3::new(0.0, RIM, 2.0), c(DARK));
    }
    for x in [-0.3f32, -0.15, 0.0, 0.15] {
        lamps.ball(Vec3::new(x, 1.0, -1.11), Vec3::splat(0.03), 0, if x < 0.0 { srgb(120, 230, 140) } else { Color::WHITE });
    }
    for &(at, r, _) in DIALS[Kind::Helicopter as usize] {
        gauge(&mut body, &mut lamps, at, r, srgb(255, 236, 196));
    }
    lamps.ball(Vec3::new(-0.9, 0.95, -0.2), Vec3::splat(0.05), 0, srgb(230, 30, 30));
    lamps.ball(Vec3::new(0.9, 0.95, -0.2), Vec3::splat(0.05), 0, srgb(40, 220, 60));
    lamps.ball(Vec3::new(0.0, 1.6, 5.2), Vec3::splat(0.05), 0, Color::WHITE);
    // The searchlight under the nose.
    body.ball(Vec3::new(0.0, 0.48, -1.48), Vec3::splat(0.1), 1, c(DARK));
    lamps.ball(Vec3::new(0.0, 0.44, -1.53), Vec3::splat(0.07), 1, Color::WHITE);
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

    /// The simulation and the collision world, both of the same surfaces.
    struct Rig {
        physics: Physics,
        world: CollisionWorld,
    }

    impl Rig {
        fn new(tris: Vec<[Vec3; 3]>) -> Rig {
            let mut physics = Physics::new();
            physics.set_world(&tris);
            Rig { physics, world: CollisionWorld::new(tris, 2.0) }
        }

        /// A frame of `v`, driven or not, asked to do `c`.
        fn frame(&mut self, v: &mut Vehicle, c: Controls, driven: bool) {
            if v.body.is_none() {
                v.enter(&mut self.physics);
            }
            v.begin(c);
            let water = self.world.water;
            self.physics.step_with(DT, |p, h| v.step(p, water, c, driven, h));
            v.follow(&self.physics);
        }

        /// `seconds` of several, none driven, asked to do `c`.
        fn frames(&mut self, vs: &mut [Vehicle], c: Controls, seconds: f32) {
            for _ in 0..(seconds / DT).round().max(1.0) as usize {
                for v in vs.iter_mut() {
                    if v.body.is_none() {
                        v.enter(&mut self.physics);
                    }
                    v.begin(c);
                }
                let water = self.world.water;
                self.physics.step_with(DT, |p, h| {
                    for v in vs.iter_mut() {
                        v.step(p, water, c, false, h);
                    }
                });
                for v in vs.iter_mut() {
                    v.follow(&self.physics);
                }
            }
        }

        /// Puts what's been changed of `v` by hand into the simulation.
        fn put(&mut self, v: &mut Vehicle) {
            v.enter(&mut self.physics);
        }
    }

    /// A floor 2 km across at 0, and whatever else.
    fn floor(extra: Vec<[Vec3; 3]>) -> Rig {
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let (a, b, c, d) = (at(-1000.0, -1000.0), at(1000.0, -1000.0), at(1000.0, 1000.0), at(-1000.0, 1000.0));
        let mut tris = vec![[a, c, b], [a, d, c]];
        tris.extend(extra);
        Rig::new(tris)
    }

    fn run(v: &mut Vehicle, world: &mut Rig, c: Controls, seconds: f32) {
        for _ in 0..(seconds / DT) as usize {
            world.frame(v, c, true);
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
        stick: 0.0,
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
                world.frame(&mut v, Controls { boost: true, ..AHEAD }, true);
                fastest = fastest.max(v.speed());
                let nose = v.boxes().map(|b| b.pos.z - b.half.z).fold(f32::MAX, f32::min);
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
        world.frame(&mut v, Controls { shift: 1, ..manual }, true);
        run(&mut v, &mut world, manual, 4.0);
        assert!(v.gear == 2 && v.speed() > s.gears[0] + 3.0, "in {} at {} m/s", v.gear, v.speed());
        // Pulling away in top: it does, slowly, the clutch slipping.
        let mut top = Vehicle::new(Kind::Sedan, Vec3::new(10.0, 0.0, 0.0), Quat::IDENTITY);
        for _ in 0..s.gears.len() {
            world.frame(&mut top, Controls { shift: 1, throttle: 0.0, ..manual }, true);
        }
        run(&mut top, &mut world, manual, 3.0);
        let mut first = Vehicle::new(Kind::Sedan, Vec3::new(20.0, 0.0, 0.0), Quat::IDENTITY);
        run(&mut first, &mut world, AHEAD, 3.0);
        assert!(top.gear as usize == s.gears.len() && top.speed() > 2.0 && top.speed() < 0.6 * first.speed(), "{} against {}", top.speed(), first.speed());
        // No further than the gears go.
        world.frame(&mut top, Controls { shift: 1, ..manual }, true);
        world.frame(&mut v, Controls { shift: -1, ..manual }, true);
        world.frame(&mut v, Controls { shift: -1, ..manual }, true);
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
        // Going sideways fast (thrown, landed askew): it slides to a stop
        // over a second or so, not at once.
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, NOTHING, 0.5);
        v.vel = Vec3::X * 18.0;
        world.put(&mut v);
        let (mut t, mut most) = (0.0, 0.0f32);
        while v.vel.length() > 0.5 && t < 20.0 {
            run(&mut v, &mut world, NOTHING, DT);
            most = most.max(v.slide);
            t += DT;
        }
        assert!(v.ahead().distance(Vec3::NEG_Z) < 0.05 && v.grounded, "turned to {}", v.ahead());
        assert!((0.6..1.5).contains(&t) && (5.0..14.0).contains(&v.pos.x) && most > 15.0, "slid {} m in {t} s (sliding at {most})", v.pos.x);
        // Round a bend at speed it holds its line: little sliding. With the
        // handbrake pulled, the back steps out and it comes round further.
        let bend = |handbrake: bool| {
            let mut world = floor(Vec::new());
            let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
            run(&mut v, &mut world, AHEAD, 5.0);
            let (before, mut most) = (heading(&v), 0.0f32);
            for _ in 0..(1.0 / DT) as usize {
                world.frame(&mut v, Controls { steer: 1.0, handbrake, ..AHEAD }, true);
                most = most.max(v.slide);
            }
            let across = v.vel.dot(v.ahead().cross(Vec3::Y)).abs();
            (before - heading(&v), across, most, v.speed())
        };
        let (turned, across, slid, speed) = bend(false);
        assert!(slid < 2.5 && across < 2.5 && speed > 15.0, "sliding at {slid} ({across} across) round the bend at {speed}");
        let (pulled, _, skid, _) = bend(true);
        assert!(skid > 4.0 && pulled > turned * 1.2, "with the handbrake: turned {pulled} (not {turned}), sliding at {skid}");
        // Pulling away hard, the sedan's wheels spin a little; the jeep's don't.
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, Controls { boost: true, ..AHEAD }, 0.5);
        let mut world = floor(Vec::new());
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
        // Into a crate in its way at 15 m/s: it hardly slows, and the crate
        // flies off.
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, NOTHING, 0.3);
        let cube = world.physics.add(physics::Shape::Box(Vec3::ONE), physics::Stuff::Crate, Vec3::new(0.0, 0.5, -6.0), Quat::IDENTITY);
        v.vel = Vec3::NEG_Z * 15.0;
        world.put(&mut v);
        let mut flung = 0.0f32;
        for _ in 0..30 {
            world.frame(&mut v, NOTHING, true);
            flung = flung.max(-world.physics.velocity_at(cube, world.physics.pose(cube).expect("there").0).z);
        }
        assert!(v.speed() > 12.5 && flung > 15.0, "going {} after, the crate {flung}", v.speed());
        // Into a parked car: they go on together, at about half the speed.
        let mut world = floor(Vec::new());
        let mut cars = [Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY), Vehicle::new(Kind::Sedan, Vec3::new(0.0, 0.0, -7.0), Quat::IDENTITY)];
        world.frames(&mut cars, NOTHING, 0.3);
        cars[0].vel = Vec3::NEG_Z * 15.0;
        world.put(&mut cars[0]);
        let (mut fastest, mut then) = (0.0f32, 0.0);
        for _ in 0..40 {
            world.frames(&mut cars, NOTHING, DT);
            if cars[1].speed() > fastest {
                (fastest, then) = (cars[1].speed(), cars[0].speed());
            }
        }
        assert!((5.0..11.0).contains(&fastest) && then < 10.0, "shoved to {fastest} m/s, the other at {then}");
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
            world.world.water = water;
            let mut v = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
            run(&mut v, &mut world, AHEAD, 8.0);
            (v.speed(), v.rev)
        };
        let ((dry, _), (ford, _), (deep, revs)) = (speed(f32::NEG_INFINITY), speed(0.4), speed(1.6));
        assert!(dry > 20.0 && (3.0..0.6 * dry).contains(&ford), "dry {dry}, fording {ford}");
        assert!(deep < 0.05 && revs < 0.01, "in deep water {deep} m/s at {revs} revs");
        // The helicopter can't take off from under it, nor fly through it.
        let mut world = floor(Vec::new());
        world.world.water = 3.0;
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
        let boxes = [fly(3.0, 2.5), fly(6.0, 2.5), fly(3.0, 1.0)].map(|h| (h, Vec3::ZERO));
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
            world.frame(&mut v, Controls { lift: -1.0, ..NOTHING }, true);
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

    /// A ledge: level ground at 0 where `x` < `edge` (or `z`, if `along`),
    /// 30 m above more of it.
    fn ledge(edge: f32, along: bool) -> Rig {
        let (lo, hi) = (Vec3::new(-100.0, -2.0, -100.0), Vec3::new(edge, 0.0, 100.0));
        let (lo, hi) = if along { (Vec3::new(-100.0, -2.0, edge), Vec3::new(100.0, 0.0, 100.0)) } else { (lo, hi) };
        let below = |x: f32, z: f32| Vec3::new(x, -30.0, z);
        let (a, b, c, d) = (below(-500.0, -500.0), below(500.0, -500.0), below(500.0, 500.0), below(-500.0, 500.0));
        let mut tris = block(lo, hi);
        tris.extend([[a, c, b], [a, d, c]]);
        Rig::new(tris)
    }

    #[test]
    fn upside_down_they_scrape_to_a_stop() {
        // Sliding along on its roof, it stops much sooner than rolling
        // along on its wheels.
        let coast = |rot: Quat, y: f32| {
            let mut world = floor(Vec::new());
            let mut v = Vehicle::new(Kind::Sedan, Vec3::new(0.0, y, 0.0), rot);
            run(&mut v, &mut world, NOTHING, 1.0);
            v.vel = Vec3::NEG_Z * 12.0;
            world.put(&mut v);
            run(&mut v, &mut world, NOTHING, 2.0);
            (v.vel.length(), -v.pos.z)
        };
        let (rolling, _) = coast(Quat::IDENTITY, 0.0);
        let (scraping, far) = coast(Quat::from_rotation_z(PI), 1.8);
        assert!(rolling > 5.0 && scraping < 0.3 && far < 10.0, "on its wheels {rolling} m/s, on its roof {scraping} m/s after {far} m");
    }

    #[test]
    fn half_off_an_edge_they_tip_over_it() {
        // Two wheels over the edge of a ledge: with its weight still over
        // the ledge it stays, leaning on its body; past it, it tips over and
        // falls.
        for (past, falls) in [(-0.3f32, false), (0.2, true)] {
            let mut world = ledge(0.0, false);
            let mut v = Vehicle::new(Kind::Sedan, Vec3::new(past, 0.0, 0.0), Quat::IDENTITY);
            run(&mut v, &mut world, NOTHING, 3.0);
            assert_eq!(v.pos.y < -5.0, falls, "{past} m past the edge, it ended at {} up {}", v.pos, v.rot * Vec3::Y);
        }
        // Driven off the side at an angle, it doesn't carry on as if on the
        // ground with the wheels still on it: it goes over.
        let mut world = ledge(0.0, false);
        let mut v = Vehicle::new(Kind::Jeep, Vec3::new(-6.0, 0.0, 0.0), Quat::from_rotation_y(-0.35));
        let mut t = 0.0;
        while v.pos.y > -5.0 {
            run(&mut v, &mut world, Controls { throttle: 0.4, ..AHEAD }, DT);
            t += DT;
            assert!(t < 10.0, "still up at {} (up {})", v.pos, v.rot * Vec3::Y);
        }
    }

    #[test]
    fn the_engine_drives_only_its_own_wheels() {
        // Beached on an edge, the front wheels over the drop: the sedan's
        // front wheels (the driven ones) spin in the air and it stays; the
        // jeep's back ones and the motorcycle's back one push them over.
        for (kind, goes) in [(Kind::Sedan, false), (Kind::Jeep, true), (Kind::Motorcycle, true)] {
            let edge = kind.spec().com.z - 0.4;
            let mut world = ledge(edge, true);
            let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
            run(&mut v, &mut world, NOTHING, 1.5);
            let at = v.pos;
            assert!(at.y > -1.0 && at.y < 0.0, "{kind:?} not beached: at {at}");
            run(&mut v, &mut world, AHEAD, 3.0);
            assert_eq!(v.pos.y < -5.0, goes, "{kind:?} went from {at} to {}", v.pos);
        }
    }

    #[test]
    fn crates_ride_on_vehicles_and_are_shoved_out_of_their_way() {
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, NOTHING, 0.5);
        let cube = |world: &mut Rig, at: Vec3| world.physics.add(physics::Shape::Box(Vec3::splat(0.8)), physics::Stuff::Crate, at, Quat::IDENTITY);
        // (On the back of its tub, behind the roll bar.)
        let (on, ahead) = (cube(&mut world, Vec3::new(0.0, 3.0, 1.3)), cube(&mut world, Vec3::new(0.0, 0.4, -6.0)));
        run(&mut v, &mut world, NOTHING, 1.5);
        let at = |world: &Rig, b| world.physics.pose(b).expect("there").0;
        let top = v.pos.y + 1.4 + 0.4;
        assert!((at(&world, on).y - top).abs() < 0.05, "the crate on it at {}, not {top}", at(&world, on));
        // Driven off: the one on it rides along, and isn't thrown off; the
        // one ahead is pushed along in front.
        let mut fastest = 0.0f32;
        for _ in 0..(2.5 / DT) as usize {
            world.frame(&mut v, Controls { throttle: 0.4, ..AHEAD }, true);
            fastest = fastest.max(world.physics.velocity_at(on, at(&world, on)).y.abs());
        }
        let rode = at(&world, on) - v.pos;
        assert!(fastest < 2.0 && rode.z.abs() < 1.5 && (rode.y - 1.8).abs() < 0.1, "the crate on it is {rode} from it, at up to {fastest} m/s");
        let nose = at(&world, ahead).z - (v.pos.z - 2.05);
        assert!(nose < -0.3 && at(&world, ahead).z < -8.0, "the crate in its way is {nose} from its nose, at {}", at(&world, ahead));
    }

    #[test]
    fn sticky_wheels_hold_to_walls() {
        // Put on the face of a wall, its wheels against it: it falls off,
        // unless they're pulling towards it hard enough.
        for stick in [0.0, 0.3, 1.0] {
            let below = Vec3::new(0.0, -30.0, 0.0);
            let mut tris = block(Vec3::new(0.0, -30.0, -50.0), Vec3::new(10.0, 20.0, 50.0));
            tris.extend(block(below - Vec3::new(100.0, 1.0, 100.0), below + Vec3::new(100.0, 0.0, 100.0)));
            let mut world = Rig::new(tris);
            let mut v = Vehicle::new(Kind::Jeep, Vec3::new(0.0, 10.0, 0.0), Quat::from_rotation_z(PI / 2.0));
            run(&mut v, &mut world, Controls { stick, ..NOTHING }, 2.0);
            assert_eq!(v.pos.y > 9.0, stick == 1.0, "sticking {stick}: at {}", v.pos);
            if stick == 1.0 {
                // And drives along it.
                run(&mut v, &mut world, Controls { stick, ..AHEAD }, 2.0);
                assert!(v.pos.z < -10.0 && v.pos.y > 7.0 && v.pos.x.abs() < 0.2, "drove to {}", v.pos);
            }
        }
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
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, AHEAD, 2.0);
        run(&mut v, &mut world, Controls { steer: 1.0, ..AHEAD }, 1.0);
        let rate = v.turning;
        assert!(rate < -0.2 && (v.ang.y - rate).abs() < 0.05, "turning {rate}, spinning {}", v.ang);
        v.pos.y += 8.0;
        world.put(&mut v);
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
            // Left alone, it lies there (the motorcycle on its side).
            run(&mut v, &mut world, NOTHING, 4.0);
            assert!(v.overturned() && (v.rot * Vec3::Y).y < 0.1, "{kind:?} up {}", v.rot * Vec3::Y);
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
                world.frame(&mut v, c, true);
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
            world.frame(&mut v, NOTHING, false);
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
        let boxes = [(walker(-2.6), Vec3::ZERO), (walker(-6.0), Vec3::ZERO)];
        v.vel = Vec3::NEG_Z * 15.0;
        let hits = v.strikes(&boxes);
        assert_eq!(hits.len(), 1, "{hits:?}");
        let (k, damage, throw) = hits[0];
        assert!(k == 0 && damage > 40.0 && throw.z < -5.0 && throw.y > 0.0, "{hits:?}");
        // Slowly, it only shoves them (as their boxes do).
        v.vel = Vec3::NEG_Z * 4.0;
        assert!(v.strikes(&boxes).is_empty());
        // Going away from one, or parked with one running into it: no harm.
        v.vel = Vec3::Z * 15.0;
        assert!(v.strikes(&boxes).is_empty());
        v.vel = Vec3::ZERO;
        assert!(v.strikes(&[(walker(-2.6), Vec3::Z * 10.0)]).is_empty());
        // A heavier one hits harder at the same speed.
        let mut jeep = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
        (jeep.vel, v.vel) = (Vec3::NEG_Z * 15.0, Vec3::NEG_Z * 15.0);
        let near = [(walker(-2.3), Vec3::ZERO)];
        assert!(jeep.strikes(&near)[0].1 > v.strikes(&near)[0].1);
    }

    #[test]
    fn shots_and_crashes_wear_a_vehicle_down_and_a_burning_one_burns_down() {
        let mut settings = PlayerSettings::default();
        let e = Entity::PLACEHOLDER;
        let mut ride = Ride {
            v: Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY),
            controls: Controls::default(),
            driven: false,
            wheels: Vec::new(),
            rotors: None,
            lights: Vec::new(),
            struck: Vec::new(),
            dust: 0.0,
            needles: Vec::new(),
            steering: None,
            health: 1.0,
            wrecked: None,
            fumes: 0.0,
            blow: None,
            parts: [e; 4],
            paint: 0,
            worn: 0,
        };
        // Ten pistol shots' worth, and nothing from a bump.
        ride.harm(10.0 * settings.gun_damage, &settings);
        let shot = 1.0 - ride.health;
        assert!(shot > 0.2 && shot < 0.8, "{shot}");
        let before = ride.health;
        ride.harm((5.0 - CRASH_SAFE).max(0.0).powi(2) * CRASH_WEAR, &settings);
        assert_eq!(ride.health, before);
        // Twice as tough, half the wear; with wear off, none.
        settings.vehicle_toughness = 2.0;
        ride.harm(10.0 * settings.gun_damage, &settings);
        assert!((before - ride.health - shot / 2.0).abs() < 1e-4);
        settings.vehicle_damage = false;
        let before = ride.health;
        ride.harm(1000.0, &settings);
        assert_eq!(ride.health, before);
        // Nearly done, it's on fire; a wreck, not for ever.
        ride.health = BURNING * 0.5;
        assert!(ride.burning());
        ride.wrecked = Some(WRECK_FIRE + 1.0);
        assert!(!ride.burning());
    }

    #[test]
    fn the_steering_wheel_turns_with_the_steering_and_the_hands_with_it() {
        for kind in [Kind::Sedan, Kind::Jeep] {
            let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
            let (hub, straight) = v.wheel_turn().expect("a steering wheel");
            let rest = v.seat().reach;
            assert!(straight.angle_between(Quat::IDENTITY) < 1e-5, "{kind:?}: turned at rest");
            for steer in [-1.0f32, -0.5, 0.5, 1.0] {
                v.steer = steer;
                let (_, turn) = v.wheel_turn().unwrap();
                // About its column, as far as the steering goes (±120° at
                // full lock); the grips turned round the hub likewise.
                assert!((turn.angle_between(Quat::IDENTITY) - steer.abs() * WHEEL_LOCK).abs() < 1e-3, "{kind:?} steer {steer}");
                let hips = v.spec().hips;
                let grip = v.seat().reach[0] + hips;
                let want = hub + turn * (rest[0] + hips - hub);
                assert!(grip.distance(want) < 1e-4, "{kind:?} steer {steer}: left hand at {grip}, not {want}");
            }
        }
        // The motorcycle and the helicopter have none.
        assert!(Vehicle::new(Kind::Motorcycle, Vec3::ZERO, Quat::IDENTITY).wheel_turn().is_none());
    }

    /// A world with what [`wear`] needs, the game running, a sedan in it
    /// worn to `health` (driven, if `seated`), and the player at `at`.
    fn wearing(health: f32, seated: bool, at: Vec3) -> (World, Entity) {
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(16));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings::default());
        w.insert_resource(VehicleAssets {
            parts: std::array::from_fn(|_| std::array::from_fn(|_| Handle::default())),
            wheels: std::array::from_fn(|_| Handle::default()),
            rotor: Handle::default(),
            steering: Handle::default(),
            tail: Handle::default(),
            base: Handle::default(),
            glass: Handle::default(),
            lamps: Handle::default(),
            paints: vec![std::array::from_fn(|_| Handle::default())],
            charred: Handle::default(),
            needle: Handle::default(),
            wreck: std::array::from_fn(|_| (0..3).map(|k| (Handle::default(), Vec3::X * k as f32, Vec3::splat(0.3))).collect()),
        });
        w.insert_resource(Props::default());
        w.insert_resource(floor(Vec::new()).world);
        w.insert_resource(Combat::default());
        w.insert_resource(crate::explosives::Blasts::default());
        w.insert_resource(Effects::default());
        w.insert_resource(crate::effects::Gibs::default());
        w.insert_resource(Sfx::default());
        let parts = [(); 4].map(|_| w.spawn_empty().id());
        let v = Vehicle::new(Kind::Sedan, Vec3::new(10.0, 0.0, 0.0), Quat::IDENTITY);
        let seat = v.seat();
        let ride = Ride {
            v,
            controls: Controls::default(),
            driven: seated,
            wheels: Vec::new(),
            rotors: None,
            lights: Vec::new(),
            struck: Vec::new(),
            dust: 0.0,
            needles: Vec::new(),
            steering: None,
            health,
            wrecked: None,
            fumes: 0.0,
            blow: None,
            parts,
            paint: 0,
            worn: 0,
        };
        let e = w.spawn(ride).id();
        let mut player = Player::default();
        (player.pos, player.seat) = (at, seated.then_some(seat));
        w.insert_resource(player);
        // (Still down as driving it this frame, either way: only [`drive`]
        // notices next frame that the driver's gone.)
        w.insert_resource(Driving { vehicle: Some(e), ..default() });
        (w, e)
    }

    #[test]
    fn a_driver_killed_as_the_vehicle_blows_up_stays_where_they_came_back() {
        use bevy::ecs::system::RunSystemOnce;
        // Still in it: thrown out beside it, the vehicle a wreck.
        let (mut w, e) = wearing(0.0, true, Vec3::new(10.0, 1.0, 0.0));
        w.run_system_once(wear).unwrap();
        let (p, ride) = (w.resource::<Player>(), w.get::<Ride>(e).unwrap());
        assert!(ride.wrecked.is_some() && p.seat.is_none() && p.pos.distance(Vec3::new(10.0, 1.0, 0.0)) < 4.0, "{}", p.pos);
        assert!(w.resource::<Driving>().vehicle.is_none());
        // Killed by the same blow (back at the start, out of the seat, the
        // same frame): left there.
        let start = Vec3::new(-50.0, 1.0, 30.0);
        let (mut w, e) = wearing(0.0, false, start);
        w.run_system_once(wear).unwrap();
        assert!(w.get::<Ride>(e).unwrap().wrecked.is_some());
        assert_eq!(w.resource::<Player>().pos, start);
    }

    #[test]
    fn wrecks_fall_apart_when_their_time_is_up_or_they_take_enough() {
        use bevy::ecs::system::RunSystemOnce;
        let pieces = |w: &mut World| w.query::<&Debris>().iter(w).count();
        // A wreck that has smoked its last: in pieces (its body's, and its
        // four wheels), slumping, and gone.
        let (mut w, e) = wearing(0.3, false, Vec3::new(-50.0, 1.0, 0.0));
        w.get_mut::<Ride>(e).unwrap().wrecked = Some(WRECK_FIRE + WRECK_SMOKE - 0.005);
        w.run_system_once(wear).unwrap();
        assert!(w.get_entity(e).is_err(), "still there");
        assert_eq!(pieces(&mut w), 3 + 4);
        let slow = w.query::<&Debris>().iter(&w).map(|d| d.vel.length()).fold(0.0, f32::max);
        assert!(slow < 2.0, "{slow}");
        // One that isn't yet: still there, burning then smoking.
        let (mut w, e) = wearing(0.3, false, Vec3::new(-50.0, 1.0, 0.0));
        w.get_mut::<Ride>(e).unwrap().wrecked = Some(WRECK_FIRE + 1.0);
        w.run_system_once(wear).unwrap();
        assert!(w.get_entity(e).is_ok() && pieces(&mut w) == 0);
        // Shot to pieces: thrown from where it was hit, harder.
        let mut ride = w.get_mut::<Ride>(e).unwrap();
        ride.harm_at(10_000.0, Vec3::new(8.0, 0.5, 0.0), &PlayerSettings::default());
        assert!(ride.done());
        w.run_system_once(wear).unwrap();
        assert!(w.get_entity(e).is_err());
        let fast = w.query::<&Debris>().iter(&w).map(|d| d.vel.x).fold(0.0, f32::max);
        assert!(fast > 2.0, "{fast}");
        // A new wreck holds a share of a new vehicle's health, and its own
        // blast doesn't take it.
        let (mut w, e) = wearing(0.0, false, Vec3::new(-50.0, 1.0, 0.0));
        w.run_system_once(wear).unwrap();
        let mut ride = w.get_mut::<Ride>(e).unwrap();
        assert_eq!((ride.wrecked.is_some(), ride.health), (true, WRECK_HEALTH));
        ride.harm(1000.0, &PlayerSettings::default());
        assert_eq!(ride.health, WRECK_HEALTH);
    }

    #[test]
    fn getting_out_finds_room() {
        // Out of the driver's door, unless there's a wall there.
        let mut world = floor(Vec::new());
        let v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        let out = v.way_out(&mut world.world).expect("room");
        assert!(out.x < -1.0 && (out.y - (HALF + RADIUS)).abs() < 0.1, "{out}");
        let mut world = floor(block(Vec3::new(-1.6, 0.0, -5.0), Vec3::new(-1.0, 3.0, 5.0)));
        let out = v.way_out(&mut world.world).expect("room");
        assert!(out.x > 1.0, "{out}");
    }

    #[test]
    fn parking_finds_level_room_for_each() {
        // A big block beside the start, and the start on the floor.
        let mut world = floor(block(Vec3::new(3.0, 0.0, -20.0), Vec3::new(30.0, 4.0, 20.0))).world;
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
                    *world.boxes_mut() = o.boxes().collect();
                    assert!(!physics::overlaps(&mut world, &b, &mut scratch), "{kind:?} on top of {other:?}");
                    world.boxes_mut().clear();
                }
            }
        }
    }

    #[test]
    fn parking_drops_them_over_what_is_in_the_way() {
        // Low posts all over the ground: nowhere to put a wheel down
        // between them, so they're parked just over the posts, to drop.
        let mut tris = Vec::new();
        for i in -45..=45 {
            for j in -45..=45 {
                let at = Vec3::new(i as f32, 0.0, j as f32);
                tris.extend(block(at - Vec3::new(0.35, 0.0, 0.35), at + Vec3::new(0.35, 0.3, 0.35)));
            }
        }
        let mut world = floor(tris).world;
        let spots = parking(&mut world, Vec3::ZERO, Vec3::NEG_Z, &Kind::ALL);
        assert_eq!(spots.len(), 4, "{spots:?}");
        let mut scratch = Vec::new();
        for (kind, at, rot) in &spots {
            assert!(at.y > 0.29 && at.y < LIFT, "{kind:?} at {at}");
            assert!(Vehicle::new(*kind, *at, *rot).boxes().all(|b| !physics::overlaps(&mut world, &b, &mut scratch)), "{kind:?} at {at}");
        }
    }
}
