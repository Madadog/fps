//! The sword, and the hammer, swung the same way. Left click swings it
//! across in front, from one side to the other, and back again the next
//! time; holding the button keeps it going. The blade (or the hammer's
//! head) sweeps a slanting arc out to the sword's reach, through whoever is
//! in it: each is cut once a swing (through the head, as a headshot) and
//! knocked on the way it goes, the blade held back a moment as it bites.
//! Crates it meets are knocked aside, and a wall stops it with a clang and
//! sparks: it springs back from there. One swing after another goes on
//! from where the last ended.
//!
//! A swing's begun only if the blade has room to get to the crosshair:
//! what's aimed at is what's hit. If a wall or the floor would stop it on
//! the way there, it starts further along instead, past whatever's in the
//! way; failing that, from the other side; failing that, it comes down
//! from overhead; and with no room for any of those, it's a stab, straight
//! at the crosshair ([`room`]). Once begun, nothing stops it short of the
//! crosshair: turning or moving into a wall meanwhile doesn't cancel it.
//!
//! The hammer's heavier: longer raised and
//! slower across ([`HAMMER`]), it hurts more ([`HAMMER_HURTS`]) and knocks
//! them all so many times as hard (a setting: ten).
//!
//! Either can be swung from a vehicle's seat, as the guns are shot from
//! it: then what it hits is knocked so many times harder again as the
//! vehicle's going in metres a second (at walking pace or slower, as
//! hard as on foot).

use bevy::prelude::*;

use crate::input::{Action, Keys};
use crate::collision::CollisionWorld;
use crate::combat::{self, Combat, Weapon};
use crate::effects::{EffectGizmos, Effects, Struck};
use crate::enemies::{Creature, Hitbox, Side, Who};
use crate::player::{AIM_HOLD, Player};
use crate::procedural::pull::Frame;
use crate::props::Props;
use crate::sfx::{Cry, Sfx, Sound};
use crate::{GameState, PlayerSettings};

/// How a swing goes (s): all of it, from raising the blade to the end of
/// the cut's follow-through; the part of it in which it cuts; the pause
/// before the next; and how long a blow that lands holds it back (the
/// blade biting: it goes on a fifth as fast meanwhile).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pace {
    pub whole: f32,
    pub cut: (f32, f32),
    pause: f32,
    bite: f32,
}

/// The sword's; and the hammer's, heavier: longer raised, slower across.
pub const SWORD: Pace = Pace { whole: 0.34, cut: (0.06, 0.2), pause: 0.05, bite: 0.04 };
pub const HAMMER: Pace = Pace { whole: 0.56, cut: (0.21, 0.37), pause: 0.1, bite: 0.08 };
/// How many times as hard as the sword the hammer hits whoever it hits (as
/// many times as long as its swings take, about).
pub const HAMMER_HURTS: f32 = 1.6;
/// How long after a swing the blade takes to come back to rest (s): another
/// begun meanwhile goes on from wherever it's got to.
const SETTLE: f32 = 0.24;

impl Pace {
    /// That of `weapon`.
    pub fn of(weapon: Weapon) -> Pace {
        if weapon == Weapon::Hammer { HAMMER } else { SWORD }
    }

    /// That of `weapon` in a creature's hand, which holds it raised `wind`
    /// s before the cut (winding up its blow), then cuts as fast.
    pub fn wound(weapon: Weapon, wind: f32) -> Pace {
        let p = Pace::of(weapon);
        Pace { whole: wind + p.whole - p.cut.0, cut: (wind, wind + p.cut.1 - p.cut.0), ..p }
    }

    /// How far through its arc the blade is (0 to 1), `t` seconds into a
    /// swing: still raised before the cut, all the way across after it.
    pub fn progress(&self, t: f32) -> f32 {
        let u = ((t - self.cut.0) / (self.cut.1 - self.cut.0)).clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    }
}

/// How far the arc the blade sweeps slants (radians: high on the side it
/// starts from). (How far either side of the crosshair it sweeps is a
/// setting, `sword_arc`.)
const SLANT: f32 = 0.4;
/// How hard a cut throws the one cut (m/s), and knocks a crate (newton
/// seconds); and the most it throws anyone, however hard it's swung (m/s).
const THROW: f32 = 5.0;
const KNOCK: f32 = 30.0;
/// How big the mark a blade leaves where the world stops it is (m across):
/// a sword's cut, its stab's nick, and a hammer's dent
/// ([`crate::effects::Effects::mark`]).
const MARK: (f32, f32, f32) = (0.42, 0.16, 0.3);
const THROW_LIMIT: f32 = 300.0;

/// The ways it's swung: across, from one side to the other; down from
/// overhead; and stabbed straight ahead.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Across,
    Over,
    Stab,
}

/// How far above the crosshair an overhead swing starts, and below it ends
/// (rad); how far along a swing may start at most, to miss what's in its
/// way (of the whole of it: the crosshair's at a half); and how much of
/// its reach a stab has as it starts.
const OVER: f32 = 1.1;
const LATEST: f32 = 0.4;
const THRUST: f32 = 0.45;

/// Which way the blade points (in the view's frame) `u` of the way
/// through a swing of `kind` (from `side`, `arc` wide: see [`blade`]),
/// and how much of its reach it has there.
pub fn blade_of(kind: Kind, side: f32, u: f32, arc: f32) -> (Vec3, f32) {
    match kind {
        Kind::Across => (blade(side, u, arc), 1.0),
        Kind::Over => (Quat::from_rotation_x(OVER * (1.0 - 2.0 * u)) * Vec3::NEG_Z, 1.0),
        Kind::Stab => (Vec3::NEG_Z, THRUST + (1.0 - THRUST) * u),
    }
}

/// Whether a blade out to `reach` from `eye` along `dir` is stopped: by a
/// wall, the ground, a vehicle (not a crate, which it knocks aside, nor
/// glass, which it breaks), through the warps it goes into.
fn stopped(world: &mut CollisionWorld, cubes: &Props, eye: Vec3, dir: Vec3, reach: f32) -> bool {
    let legs = world.warps.legs(eye, eye + dir * reach);
    for leg in &legs {
        match world.ray_past_glass(leg.from, leg.to) {
            Some(hit) if hit.body.is_none_or(|b| (b as usize) >= cubes.count()) => return true,
            Some(_) => return false,
            None => {}
        }
    }
    false
}

/// How far along a swing of `kind` from `side` has to start (0: from its
/// beginning) for the blade to get to the crosshair with nothing stopping
/// it on the way, from `eye` looking as `look` does; none if there's no
/// room for it however late it starts.
pub fn room(world: &mut CollisionWorld, cubes: &Props, (eye, look): (Vec3, Quat), (kind, side, arc): (Kind, f32, f32), reach: f32) -> Option<f32> {
    const STEP: f32 = 0.025;
    let mut start = 0.0;
    for k in 0..(0.5 / STEP) as usize {
        let u = k as f32 * STEP;
        let (dir, share) = blade_of(kind, side, u, arc);
        if stopped(world, cubes, eye, look * dir, reach * share) {
            start = u + STEP;
        }
    }
    (start <= LATEST + 1e-4).then_some(start)
}

/// The swing to begin now, the last having come from `last`: across from
/// the other side, or from the same again if there's more room that way;
/// with room for neither, from overhead; else a stab. And how far along
/// it starts.
fn choose(world: &mut CollisionWorld, cubes: &Props, view: (Vec3, Quat), last: f32, arc: f32, reach: f32) -> (Kind, f32, f32) {
    let across = [-last, last].map(|side| room(world, cubes, view, (Kind::Across, side, arc), reach).map(|start| (Kind::Across, side, start)));
    match across {
        [Some(a), Some(b)] => if b.2 < a.2 { b } else { a },
        [Some(a), None] | [None, Some(a)] => a,
        [None, None] => match room(world, cubes, view, (Kind::Over, -last, arc), reach) {
            Some(start) => (Kind::Over, -last, start),
            None => (Kind::Stab, -last, 0.0),
        },
    }
}

/// The sword in hand.
#[derive(Resource, Clone)]
pub struct Swing {
    /// Since the last swing began (s: less while the blade bit).
    pub t: f32,
    /// Which way it went: from the right (1) or from the left (-1).
    pub side: f32,
    /// How it goes (the weapon's it was begun with), and how far either
    /// side of the crosshair it sweeps (radians: as set when it began).
    pub pace: Pace,
    pub arc: f32,
    /// Which way it's swung, and how far along it started (0: from its
    /// beginning; later, to miss a wall in its way).
    pub kind: Kind,
    pub start: f32,
    /// How far through the cut it got last frame (0 to 1).
    done: f32,
    /// Those cut this swing (and which segment, of a centipede).
    struck: Vec<(Who, usize)>,
    /// It has met a wall (and stopped there) or a crate this swing.
    stopped: bool,
    knocked: Vec<u32>,
    /// How much longer the blow that landed holds it back (s).
    bite: f32,
    /// Where a wall stopped it: how far through the cut, and when (s into
    /// the swing).
    halt: Option<(f32, f32)>,
    /// How it was held as the swing began.
    from: Held,
}

impl Default for Swing {
    fn default() -> Self {
        Swing { t: 10.0, side: -1.0, pace: SWORD, arc: 1.25, kind: Kind::Across, start: 0.0, done: 1.0, struck: Vec::new(), stopped: false, knocked: Vec::new(), bite: 0.0, halt: None, from: Held::REST }
    }
}

impl Swing {
    /// Swinging just now.
    pub fn swinging(&self) -> bool {
        self.t < self.pace.whole
    }

    /// Swinging, or still on the way back to rest after it.
    pub fn out(&self) -> bool {
        self.t < self.pace.whole + SETTLE
    }

    /// How far through its arc the blade is (0 to 1).
    pub fn progress(&self) -> f32 {
        self.start + (1.0 - self.start) * self.pace.progress(self.t)
    }

    /// How it's held `u` of the way through its cut.
    fn pose(&self, u: f32) -> Held {
        match self.kind {
            Kind::Across => Held::cut(self.side, u, self.arc),
            Kind::Over => Held::chop(u),
            Kind::Stab => Held::thrust(u),
        }
    }

    /// Whether the blade's cutting just now (on its way across, not yet
    /// stopped by a wall).
    pub fn cutting(&self) -> bool {
        self.swinging() && self.halt.is_none() && self.t > self.pace.cut.0 && self.t < self.pace.cut.1
    }
}

/// Which way the blade points (from the eye, in the view's own frame:
/// -z ahead) `u` of the way through a swing from `side` that sweeps `arc`
/// radians either side of the middle: from out to that side and high,
/// across the middle, out to the other side and low.
pub fn blade(side: f32, u: f32, arc: f32) -> Vec3 {
    let across = side * arc * (2.0 * u - 1.0);
    Quat::from_rotation_z(side * SLANT) * (Quat::from_rotation_y(across) * Vec3::NEG_Z)
}

/// Which way the blade's held at rest in first person: up and back over
/// the shoulder, half way to lying flat, a little out to the side, poised
/// to swing.
pub const POISED: Vec3 = Vec3::new(0.2795, 0.6888, 0.6689);

/// How far through its arc the blade's seen to be, the hand `u` of the way
/// through the cut: behind the hand at first, then whipped on past it.
fn whipped(u: f32) -> f32 {
    (u - 0.09 * (std::f32::consts::TAU * u).sin()).clamp(0.0, 1.0)
}

/// How far through the cut the hand is, the blade seen `v` of the way
/// through its arc ([`whipped`], backwards).
fn unwhipped(v: f32) -> f32 {
    let (mut low, mut high) = (0.0f32, 1.0f32);
    for _ in 0..16 {
        let middle = (low + high) * 0.5;
        if whipped(middle) < v { low = middle } else { high = middle }
    }
    (low + high) * 0.5
}

/// How a sword (or a hammer) is held, in the view's frame.
#[derive(Clone, Copy, Debug)]
pub struct Held {
    /// Which way the blade points.
    pub blade: Vec3,
    /// Where the fist is from where it rests, as it's seen in first person
    /// (m, at the default field of view).
    pub fist: Vec3,
    /// Where the body's hand is (seen in third person), from the middle of
    /// its shoulders (m).
    pub hand: Vec3,
    /// How much it's at rest (1; 0 in a swing): in first person it's held
    /// poised then ([`POISED`]), not as the body's seen to hold it.
    pub poise: f32,
}

impl Held {
    /// At rest: the blade up, ahead, leaning in a little, the hand down by
    /// the side.
    pub const REST: Held = Held { blade: Vec3::new(-0.21974, 0.71914, -0.65921), fist: Vec3::new(0.01, 0.0, -0.05), hand: Vec3::new(0.2, -0.38, -0.25), poise: 1.0 };

    /// `u` of the way through the cut of a swing from `side`. The fist goes
    /// across with the blade, from high on that side to low on the other,
    /// furthest out ahead in the middle; the blade behind the fist at
    /// first, then whipped on past it.
    pub fn cut(side: f32, u: f32, arc: f32) -> Held {
        let across = side * arc * (2.0 * u - 1.0);
        let whip = whipped(u);
        let fist = Vec3::new(-0.065 - 0.15 * across.sin(), 0.045 * (1.0 - 2.0 * u) - 0.015, -0.025 - 0.06 * across.cos());
        // (The hand no further round than the arm reaches across the body.)
        let hand = Quat::from_rotation_y((0.95 * across).clamp(-1.3, 1.3)) * Vec3::new(0.0, -0.08 - 0.2 * u, -0.42);
        Held { blade: blade(side, whip, arc), fist, hand, poise: 0.0 }
    }

    /// `u` of the way through a swing down from overhead: the fist from up
    /// by the head down in front, the blade over and down with it.
    pub fn chop(u: f32) -> Held {
        let whip = whipped(u);
        let out = (std::f32::consts::PI * u).sin();
        let fist = Vec3::new(-0.045, 0.07 - 0.15 * u, -0.03 - 0.07 * out);
        let hand = Vec3::new(0.1, 0.18 - 0.5 * u, -0.28 - 0.14 * out);
        Held { blade: blade_of(Kind::Over, 1.0, whip, 0.0).0, fist, hand, poise: 0.0 }
    }

    /// `u` of the way through a stab: the fist from drawn back by the side
    /// out ahead, the blade straight at the crosshair.
    pub fn thrust(u: f32) -> Held {
        let fist = Vec3::new(-0.05, -0.01, 0.05 - 0.2 * u);
        let hand = Vec3::new(0.12 - 0.08 * u, -0.14, -0.12 - 0.42 * u);
        Held { blade: Vec3::NEG_Z, fist, hand, poise: 0.0 }
    }

    /// From this to `to`, `x` of the way.
    fn towards(self, to: Held, x: f32) -> Held {
        let blade = self.blade.normalize_or(Vec3::NEG_Z).slerp(to.blade.normalize_or(Vec3::NEG_Z), x);
        Held { blade, fist: self.fist.lerp(to.fist, x), hand: self.hand.lerp(to.hand, x), poise: self.poise + (to.poise - self.poise) * x }
    }
}

/// How the sword's held as `swing` goes: at rest; raised out to the side
/// (from however it was held: a swing that follows another goes straight
/// on from where that one ended); sweeping across; and after it, back to
/// rest. Stopped by a wall, it springs back from there.
pub fn held(swing: &Swing) -> Held {
    let (t, pace) = (swing.t, swing.pace);
    let ease = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let over = pace.whole + SETTLE;
    if t >= over {
        return Held::REST;
    }
    if let Some((u, at)) = swing.halt {
        let x = (t - at) / (over - at);
        // (The blade where it was stopped, not whipped on past it.)
        return swing.pose(unwhipped((u - 0.16 * ease(x * 5.0)).max(0.0))).towards(Held::REST, ease(x));
    }
    if t < pace.cut.0 {
        swing.from.towards(swing.pose(swing.start), ease(t / pace.cut.0))
    } else if t <= pace.cut.1 {
        swing.pose(swing.progress())
    } else {
        swing.pose(1.0).towards(Held::REST, ease((t - pace.cut.1) / (over - pace.cut.1)))
    }
}

/// Where the blade was last drawn, for its streak through the air: its
/// middle and its tip, and whether that's in the view's own frame (in
/// first person, where the streak stays with the view) or the world's.
/// Whoever draws the sword says, each frame it's drawn.
#[derive(Resource, Default)]
pub struct Edge {
    pub seen: Option<(Vec3, Vec3, bool)>,
    /// Where it's been this swing, and how long ago (s).
    trail: std::collections::VecDeque<(Vec3, Vec3, f32)>,
    own: bool,
}

/// How many times as hard as a sword on foot `weapon` knocks what it hits:
/// the hammer more, and either the faster the vehicle it's swung from goes.
pub fn force(weapon: Weapon, settings: &PlayerSettings, player: &Player) -> f32 {
    let hammer = if weapon == Weapon::Hammer { settings.hammer_knock } else { 1.0 };
    let riding = if player.seat.is_some() { player.vel.length().max(1.0) } else { 1.0 };
    hammer * riding
}

/// A new world: back at rest.
pub fn reset(mut swing: ResMut<Swing>) {
    *swing = Swing::default();
}

/// Swinging the sword, and what it cuts.
#[allow(clippy::too_many_arguments)]
pub fn wield(
    time: Res<Time>,
    keys: Keys,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    mut player: ResMut<Player>,
    (mut combat, mut swing): (ResMut<Combat>, ResMut<Swing>),
    mut world: ResMut<CollisionWorld>,
    mut cubes: ResMut<Props>,
    mut effects: ResMut<Effects>,
    mut sfx: ResMut<Sfx>,
    mut creatures: Query<(Entity, &mut Creature)>,
) {
    // (The player's own arm: it swings on with the simulation paused, as
    // the guns shoot and the bow draws; only what's in flight stands still.)
    let dt = if game.playing() { time.delta_secs() } else { 0.0 };
    let s = &mut *swing;
    // (A blow that's landed holds the blade back a moment.)
    s.t += if s.bite > 0.0 { dt * 0.2 } else { dt };
    s.bite -= dt;
    let weapon = settings.weapon;
    if !weapon.swung() {
        s.t = s.t.max(s.pace.whole + SETTLE);
        return;
    }
    let hammer = weapon == Weapon::Hammer;
    // A new swing, the other way from the last.
    let held = keys.pressed(Action::Fire) && game.aiming();
    if combat.trigger(game.aiming(), held) {
        let pace = Pace::of(weapon);
        combat.cooldown = pace.whole + pace.pause;
        combat.since_shot = 0.0;
        player.aim_hold = AIM_HOLD;
        s.from = self::held(s);
        // Whichever swing has room to land on the crosshair.
        let arc = settings.sword_arc.to_radians();
        let view = (player.sight().0, player.look_rotation());
        let (kind, side, start) = choose(&mut world, &cubes, view, s.side, arc, settings.sword_reach);
        (s.kind, s.side, s.start, s.arc) = (kind, side, start, arc);
        (s.t, s.pace, s.done, s.stopped, s.bite, s.halt) = (0.0, pace, start, false, 0.0, None);
        s.struck.clear();
        s.knocked.clear();
        // (The hammer's heavier: lower, a whoosh.)
        sfx.cue(Sound::SwordSwing, None, 1.0, if hammer { 0.62 } else { 1.0 });
        combat::alert(&mut creatures, player.pos);
    }
    if !s.swinging() || s.stopped || s.done >= 1.0 {
        return;
    }
    let (eye, _) = player.sight();
    // (In a vehicle: the one rays go through for whoever's driving.)
    let seat = player.seat.is_some().then(|| world.skip.clone()).filter(|boxes| !boxes.is_empty());
    let by = Wielder { eye, look: player.look_rotation(), frame: player.frame, reach: settings.sword_reach, force: self::force(weapon, &settings, &player), hammer, damage: settings.sword_damage, seat };
    let mut boxes = Vec::new();
    for (entity, c) in &creatures {
        if c.brain.alive() {
            c.brain.hitboxes(Who::Creature(entity), &mut boxes);
        }
    }
    let harmed: Vec<Hitbox> = boxes.into_iter().filter(|h| Side::Ally.firing(settings.friendly_fire).harms(h.side)).collect();
    for cut in sweep(s, &by, &mut world, &mut cubes, &mut effects, &mut sfx, &harmed) {
        let (h, dir) = (cut.hit, cut.dir);
        let Who::Creature(entity) = h.who else { continue };
        let Ok((_, mut c)) = creatures.get_mut(entity) else { continue };
        let times = c.brain.head_hit(h.part, cut.from, dir, settings.headshot);
        if times > 1.0 {
            sfx.play(Sound::Headshot);
        }
        let damage = settings.sword_damage * times * if hammer { HAMMER_HURTS } else { 1.0 };
        if c.brain.wound(h.part, damage, Who::Player) {
            combat.kills += 1;
        }
        c.brain.struck(cut.at, dir, damage, cut.throw * (THROW * by.force).min(THROW_LIMIT));
        sfx.cry(c.brain.species, Cry::Hurt, c.brain.body.pos, 1.0);
        sfx.at(if hammer { Sound::HammerHit } else { Sound::SwordHit }, cut.at);
        effects.impact(cut.at, -dir, cut.sweep, Struck::Creature(h.side), false);
    }
}

/// Who swings a blade, for [`sweep`]: where their eye is and how they
/// look, the frame they stand in, how far the blade reaches (m), how many
/// times as hard as a sword on foot it knocks things, whether it's a
/// hammer, and what a blow of it does (to crates and vehicles, here); and,
/// swung from a vehicle's seat, which of the world's boxes that vehicle's
/// are.
pub struct Wielder {
    pub seat: Option<std::ops::Range<usize>>,
    pub eye: Vec3,
    pub look: Quat,
    pub frame: Frame,
    pub reach: f32,
    pub force: f32,
    pub hammer: bool,
    pub damage: f32,
}

/// Someone the blade went through ([`sweep`]): their hitbox, where the
/// blade came from and which way it pointed there (through a warp, as it
/// was on their side of it), where it met them, which way it was moving,
/// and which way that throws them (a direction: up a little too, the
/// harder it's swung).
pub struct Cut {
    pub hit: Hitbox,
    pub from: Vec3,
    pub dir: Vec3,
    pub at: Vec3,
    pub sweep: Vec3,
    pub throw: Vec3,
}

/// The blade of `s` swept on from where it was to where it is now, a few
/// degrees at a time, so nothing slips between frames: those of `harmed`
/// it went through (each once a swing; the blade's held back a moment as
/// it bites), for whoever swings it to hurt. Crates it meets are knocked
/// aside, glass broken, and a wall (or a vehicle, which it dents) stops
/// it, with a clang and sparks. Swung from a vehicle's seat
/// ([`Wielder::seat`]), it cuts no one the vehicle's shell is in the way
/// of (it reaches out where there's a way: an open side, a window that's
/// broken), but the vehicle's none the worse for the blade passing through
/// it, nor stops it: only aimed straight at it (where the crosshair is as
/// the blade comes to it, or a stab) does the blade strike it.
pub fn sweep(s: &mut Swing, by: &Wielder, world: &mut CollisionWorld, cubes: &mut Props, effects: &mut Effects, sfx: &mut Sfx, harmed: &[Hitbox]) -> Vec<Cut> {
    let mut cuts = Vec::new();
    if !s.swinging() || s.stopped || s.done >= 1.0 {
        return cuts;
    }
    let u = s.progress();
    let (eye, look, hammer, force) = (by.eye, by.look, by.hammer, by.force);
    let steps = ((u - s.done) / 0.04).ceil().max(1.0) as usize;
    'sweep: for k in 1..=steps {
        let at = s.done + (u - s.done) * k as f32 / steps as f32;
        let pointed = |u: f32| blade_of(s.kind, s.side, u, s.arc);
        let (dir, reach) = (look * pointed(at).0, by.reach * pointed(at).1);
        // Which way the blade's moving there: across, towards the other side
        // (a stab: on ahead).
        let sweep = (look * pointed((at + 0.02).min(1.0)).0 - look * pointed((at - 0.02).max(0.0)).0).normalize_or(dir);
        // (Thrown up a little too, the harder the more, to clear the ground
        // rather than plough along it.)
        let (flat, lift) = (by.frame.flat(dir).normalize_or_zero(), by.frame.up() * (0.15 * (force.min(60.0) - 1.0) / 59.0));
        // Out to its reach through the warps it goes into, leg by leg, each
        // as the blade goes there.
        let legs = world.warps.legs(eye, eye + dir * reach);
        for leg in &legs {
            let (eye, [dir, sweep, flat, lift]) = (leg.from, [dir, sweep, flat, lift].map(|v| combat::along(&leg.map, v)));
            let span = if legs.len() == 1 { reach } else { leg.length() };
            // (Its own vehicle's shell: met apart from the rest, as far as
            // it's in the blade's way before anything else is.)
            let own = by.seat.as_ref().filter(|_| leg.from == by.eye).and_then(|seat| world.shell_ray(seat, eye, leg.to).map(|h| (h, seat.start)));
            world.apart = by.seat.clone().unwrap_or(0..0);
            let wall = world.ray_breaking(eye, leg.to, sweep * 4.0);
            world.apart = 0..0;
            let own = own.filter(|(h, _)| wall.is_none_or(|w| h.t <= w.t));
            let wall = match own {
                Some((h, first)) => Some(crate::collision::Hit { t: h.t, normal: h.normal, body: Some(first as u32), tri: None }),
                None => wall,
            };
            let short = wall.map_or(span, |w| w.t * span);
            for h in harmed {
                let Some(d) = h.along(eye, eye + dir * short) else { continue };
                if s.struck.contains(&(h.who, h.part)) {
                    continue;
                }
                s.struck.push((h.who, h.part));
                let throw = ((sweep * 0.6 + flat).normalize_or(flat) + lift).normalize_or(flat);
                cuts.push(Cut { hit: *h, from: eye, dir, at: eye + dir * d, sweep, throw });
                s.bite = s.pace.bite;
            }
            let Some(hit) = wall else { continue };
            let point = eye + dir * short;
            let normal = if hit.normal.dot(dir) > 0.0 { -hit.normal } else { hit.normal };
            match hit.body.filter(|b| (*b as usize) < cubes.count()) {
                // A crate: knocked aside, and the blade goes on.
                Some(body) => {
                    if !s.knocked.contains(&body) {
                        s.knocked.push(body);
                        cubes.kick(body, point, (sweep + dir * 0.3) * (KNOCK * force));
                        let damage = by.damage * if hammer { 3.0 } else { 1.0 } * force.min(10.0);
                        cubes.harm(body, point, sweep * 3.0, damage);
                        effects.mark(point, normal, sweep, Struck::Prop(body), if hammer { MARK.2 } else { MARK.0 }.min(0.3), hammer);
                        sfx.at(cubes.stuff(body).map_or(Sound::Thud, Sound::thud), point);
                    }
                }
                // On its way to the crosshair, a wall doesn't stop it (the
                // swing was begun with room to get there: one in the way now
                // is from turning or moving since); it cuts no one beyond it.
                None if s.kind != Kind::Stab && at < 0.5 => {}
                // Its own vehicle, not where it's aimed (the blade's past
                // the crosshair): through it, as if it weren't there.
                None if own.is_some() && s.kind != Kind::Stab && s.done + (u - s.done) * (k - 1) as f32 / steps as f32 >= 0.5 => {}
                // A wall (or a vehicle, which it dents, the hammer badly): it
                // stops there.
                None => {
                    // (A pane of its own vehicle's glass, struck: broken.)
                    if let Some((h, _)) = own.filter(|(h, _)| h.glass)
                        && let Some(shell) = world.shells.get(h.shell)
                    {
                        world.shattered.push((shell.tag, h.piece));
                    }
                    match hit.body {
                        Some(k) => cubes.dent(k, point, by.damage * if hammer { 3.0 } else { 0.5 } * force.min(10.0)),
                        None => cubes.harm_world(hit.tri, point, sweep * 3.0, by.damage * if hammer { 3.0 } else { 1.0 } * force.min(10.0)),
                    }
                    effects.impact(point, normal, sweep, Struck::Wall, false);
                    // (Its mark on the world: a cut the way it was going,
                    // a nick from a stab, a hammer's dent. A vehicle may
                    // drive off: none on it, as a shot leaves no hole.)
                    if hit.body.is_none() {
                        let size = match (hammer, s.kind) {
                            (true, _) => MARK.2,
                            (false, Kind::Stab) => MARK.1,
                            (false, _) => MARK.0,
                        };
                        effects.mark(point, normal, sweep, Struck::Wall, size, hammer);
                    }
                    sfx.cue(Sound::SwordClang, Some(point), 1.0, if hammer { 0.55 } else { 1.0 });
                    (s.stopped, s.halt) = (true, Some((at, s.t)));
                    break 'sweep;
                }
            }
            break;
        }
    }
    s.done = u;
    cuts
}

/// How a creature's sword (or hammer) arm is doing ([`Arm`]): at rest;
/// raised, winding up a blow; or cutting.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Stage {
    #[default]
    Rest,
    Raise,
    Cut,
}

/// A creature's sword (or hammer) arm: it swings as the player's does
/// ([`Swing`]: the same arcs, picked the same way, cutting whoever the
/// blade goes through and stopped by what stops the player's), but for
/// holding the blade raised as long as its blow takes to wind up before
/// the cut ([`Pace::wound`]). Its mind says when ([`Stage`]): `fresh`, a
/// blow's just begun to be wound up (or fell with no winding up), and the
/// swing for it is still to be picked; `anyone`, driven, it cuts whoever's
/// there. `pitch` is how far up the blow's aimed (rad, in its body's
/// frame).
#[derive(Clone, Default)]
pub struct Arm {
    pub swing: Swing,
    pub stage: Stage,
    pub fresh: bool,
    pub anyone: bool,
    pub pitch: f32,
    /// The cut of this blow has begun.
    loosed: bool,
}

impl Arm {
    /// A blow begins to be wound up.
    pub fn raise(&mut self) {
        (self.stage, self.fresh, self.anyone) = (Stage::Raise, true, false);
    }

    /// The blow falls (on `anyone`, or only on those its side goes for).
    pub fn cut(&mut self, anyone: bool) {
        self.fresh |= self.stage != Stage::Raise;
        (self.stage, self.anyone) = (Stage::Cut, anyone);
    }

    /// Put by (knocked down, the weapon gone): back to rest from wherever
    /// it was.
    pub fn drop(&mut self) {
        let s = &mut self.swing;
        if self.stage != Stage::Rest && s.halt.is_none() && s.t < s.pace.cut.1 {
            s.halt = Some((s.done, s.t));
        }
        (self.stage, self.fresh) = (Stage::Rest, false);
    }

    /// Its swing `dt` on, seen from `view` (the eye, and how it looks) with
    /// a blade reaching `reach`, taking `wind` s to wind up a blow of
    /// `weapon`, `arc` wide: picked, if it's still to be ([`choose`]); held
    /// raised till the blow falls; then cutting, till it's done. True as
    /// the cut begins (it's heard), and while it's cutting.
    #[allow(clippy::too_many_arguments)]
    pub fn go(&mut self, world: &mut CollisionWorld, cubes: &Props, view: (Vec3, Quat), weapon: Weapon, wind: f32, arc: f32, reach: f32, dt: f32) -> (bool, bool) {
        let s = &mut self.swing;
        s.t += if s.bite > 0.0 { dt * 0.2 } else { dt };
        s.bite -= dt;
        if self.stage == Stage::Rest {
            return (false, false);
        }
        if std::mem::take(&mut self.fresh) {
            let from = held(s);
            let (kind, side, start) = choose(world, cubes, view, s.side, arc, reach);
            (s.kind, s.side, s.start, s.arc, s.from) = (kind, side, start, arc, from);
            (s.t, s.pace, s.done, s.stopped, s.bite, s.halt) = (0.0, Pace::wound(weapon, wind), start, false, 0.0, None);
            s.struck.clear();
            s.knocked.clear();
            self.loosed = false;
        }
        match self.stage {
            Stage::Raise => {
                s.t = s.t.min(s.pace.cut.0);
                (false, false)
            }
            _ => {
                let begun = !std::mem::replace(&mut self.loosed, true);
                s.t = s.t.max(s.pace.cut.0);
                if !s.swinging() || s.stopped {
                    self.stage = Stage::Rest;
                }
                (begun, true)
            }
        }
    }
}

/// How long the blade's streak through the air lasts (s).
const STREAK: f32 = 0.11;

/// The blade's edge through the air: a fading streak along where it's been
/// this swing, as it was drawn ([`Edge`]).
pub fn trail(mut gizmos: Gizmos<EffectGizmos>, time: Res<Time>, game: Res<GameState>, swing: Res<Swing>, player: Res<Player>, mut edge: ResMut<Edge>) {
    let e = &mut *edge;
    let seen = e.seen.take();
    if !game.playing() {
        return;
    }
    let dt = time.delta_secs();
    for p in &mut e.trail {
        p.2 += dt;
    }
    while e.trail.front().is_some_and(|p| p.2 > STREAK) {
        e.trail.pop_front();
    }
    // (Only what's been drawn the same way all along: not from the view's
    // own frame on into the world's.)
    if let Some((middle, tip, own)) = seen.filter(|_| swing.cutting()) {
        if own != e.own {
            e.trail.clear();
        }
        e.own = own;
        e.trail.push_back((middle, tip, 0.0));
    }
    let (eye, _) = player.sight();
    let look = player.look_rotation();
    let placed = |p: Vec3| if e.own { eye + look * p } else { p };
    // Smoothly through where it's been (a few frames only, far apart).
    let n = e.trail.len();
    let at = |k: usize| e.trail[k.min(n.max(1) - 1)];
    let between = |a: f32, b: f32, c: f32, d: f32, x: f32| 0.5 * (2.0 * b + (c - a) * x + (2.0 * a - 5.0 * b + 4.0 * c - d) * x * x + (3.0 * b - a - 3.0 * c + d) * x * x * x);
    let curve = |k: usize, x: f32, r: f32| {
        let p = [at(k.saturating_sub(1)), at(k), at(k + 1), at(k + 2)].map(|(middle, tip, _)| middle.lerp(tip, r));
        placed(Vec3::new(
            between(p[0].x, p[1].x, p[2].x, p[3].x, x),
            between(p[0].y, p[1].y, p[2].y, p[3].y, x),
            between(p[0].z, p[1].z, p[2].z, p[3].z, x),
        ))
    };
    const STEPS: usize = 4;
    for k in 0..n.saturating_sub(1) {
        for j in 0..STEPS {
            let (x0, x1) = (j as f32 / STEPS as f32, (j + 1) as f32 / STEPS as f32);
            let age = at(k).2 + (at(k + 1).2 - at(k).2) * x0;
            let alpha = 0.5 * (1.0 - age / STREAK).clamp(0.0, 1.0);
            for r in [0.0, 0.5, 1.0] {
                gizmos.line(curve(k, x0, r), curve(k, x1, r), Color::srgba(1.0, 1.0, 1.0, alpha));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swings_go_from_one_side_across_to_the_other() {
        // Before the cut it's held out to the side it swings from, high;
        // through the middle on the way; out the other side, low, after.
        for side in [1.0f32, -1.0] {
            let (start, middle, end) = (blade(side, 0.0, 1.25), blade(side, 0.5, 1.25), blade(side, 1.0, 1.25));
            assert!(start.x * side > 0.8 && start.y > 0.2, "{side}: {start}");
            assert!(middle.distance(Vec3::NEG_Z) < 1e-4, "{side}: {middle}");
            assert!(end.x * side < -0.8 && end.y < -0.2, "{side}: {end}");
            // Set narrower, it starts and ends nearer the middle.
            let narrow = blade(side, 0.0, 0.5);
            assert!(narrow.angle_between(Vec3::NEG_Z) < start.angle_between(Vec3::NEG_Z) - 0.5 && (narrow.angle_between(Vec3::NEG_Z) - 0.5).abs() < 1e-3);
        }
        // (As wide as the setting says, by default as it always was, about.)
        assert!((PlayerSettings::default().sword_arc.to_radians() - 1.25).abs() < 0.01);
        for pace in [SWORD, HAMMER] {
            assert_eq!((pace.progress(0.0), pace.progress(pace.whole)), (0.0, 1.0));
            let half = pace.progress((pace.cut.0 + pace.cut.1) * 0.5);
            assert!(half > 0.4 && half < 0.6 && pace.cut.1 < pace.whole);
        }
        assert!(Held::REST.blade.is_normalized());
    }

    #[test]
    fn a_swing_goes_through_with_the_simulation_paused() {
        use bevy::ecs::system::RunSystemOnce;
        // The simulation paused (K), the player still goes about: a click
        // swings the sword all the way across and back to rest (it used to
        // start, with its whoosh, and hang there, again at every click).
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        w.insert_resource(time);
        let mut mouse = ButtonInput::<MouseButton>::default();
        mouse.press(MouseButton::Left);
        w.insert_resource(mouse);
        w.insert_resource(GameState { menu_open: false, frozen: true, ..default() });
        w.insert_resource(PlayerSettings { weapon: Weapon::Sword, ..default() });
        w.insert_resource(Player::default());
        let mut combat = Combat::default();
        combat.armed = true;
        w.insert_resource(combat);
        w.insert_resource(Swing::default());
        w.insert_resource(CollisionWorld::new(Vec::new(), 2.0));
        w.insert_resource(Props::default());
        w.insert_resource(Effects::default());
        w.insert_resource(Sfx::default());
        w.run_system_once(wield).unwrap();
        assert!(w.resource::<Swing>().swinging() && w.resource::<Swing>().t < 0.02);
        w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
        let (mut across, mut frames) = (0.0f32, 0);
        while w.resource::<Swing>().swinging() {
            w.run_system_once(wield).unwrap();
            across = across.max(w.resource::<Swing>().progress());
            frames += 1;
            assert!(frames < 60, "the swing never ends");
        }
        assert!(across > 0.99 && (frames as f32 / 60.0 - SWORD.whole).abs() < 0.05, "across {across} in {frames} frames");
        // With the menu up, it waits.
        let mut swing = w.resource_mut::<Swing>();
        swing.t = 0.1;
        w.resource_mut::<GameState>().menu_open = true;
        w.run_system_once(wield).unwrap();
        assert_eq!(w.resource::<Swing>().t, 0.1);
    }

    /// A world to swing in: the player at 0, 1, 0 looking down -z with
    /// `weapon`, the button held, over `tris`.
    fn arena(weapon: Weapon, tris: Vec<[Vec3; 3]>) -> World {
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        w.insert_resource(time);
        let mut mouse = ButtonInput::<MouseButton>::default();
        mouse.press(MouseButton::Left);
        w.insert_resource(mouse);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings { weapon, ..default() });
        let mut player = Player::default();
        player.pos = Vec3::new(0.0, 1.0, 0.0);
        w.insert_resource(player);
        let mut combat = Combat::default();
        combat.armed = true;
        w.insert_resource(combat);
        w.insert_resource(Swing::default());
        w.insert_resource(CollisionWorld::new(tris, 2.0));
        w.insert_resource(Props::default());
        w.insert_resource(Effects::default());
        w.insert_resource(Sfx::default());
        w
    }

    /// A wall across x = `x`, facing the middle; one across z = `z`; a
    /// ceiling at y = `y`: for [`arena`].
    fn wall_x(x: f32) -> Vec<[Vec3; 3]> {
        let p = Vec3::new;
        crate::combat::quad(p(x, -5.0, -9.0), p(x, -5.0, 9.0), p(x, 9.0, 9.0), p(x, 9.0, -9.0)).to_vec()
    }
    fn wall_z(z: f32) -> Vec<[Vec3; 3]> {
        let p = Vec3::new;
        crate::combat::quad(p(-9.0, -5.0, z), p(9.0, -5.0, z), p(9.0, 9.0, z), p(-9.0, 9.0, z)).to_vec()
    }
    fn ceiling(y: f32) -> Vec<[Vec3; 3]> {
        let p = Vec3::new;
        crate::combat::quad(p(-9.0, y, -9.0), p(9.0, y, -9.0), p(9.0, y, 9.0), p(-9.0, y, 9.0)).to_vec()
    }

    #[test]
    fn a_wall_stops_the_blade_which_springs_back_from_it() {
        use bevy::ecs::system::RunSystemOnce;
        // A wall close by on the left: the blade comes from the right (where
        // there's room), goes through the crosshair and meets the wall
        // beyond; from then on it's never seen further across than that,
        // but back towards the side it came from, and to rest.
        let mut w = arena(Weapon::Sword, wall_x(-0.8));
        let (mut met, mut after) = (None, Vec::new());
        for _ in 0..60 {
            w.run_system_once(wield).unwrap();
            let s = w.resource::<Swing>();
            match (met, s.halt) {
                (None, Some((u, _))) => met = Some((u, s.side)),
                (Some(_), _) => after.push(held(s)),
                _ => {}
            }
            w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
        }
        let (u, side) = met.expect("met the wall");
        let s = w.resource::<Swing>();
        assert!(side == 1.0 && (s.kind, s.start) == (Kind::Across, 0.0) && u > 0.5 && u < 0.8, "from {side}, met it {u} of the way across");
        let there = blade(side, u, s.arc);
        assert!(after[0].blade.angle_between(there) < 0.25, "{} just after meeting it at {there}", after[0].blade);
        // (How far out to the side it came from: no less than where it
        // stopped, for the next few frames, and more.)
        let out: Vec<f32> = after[..6].iter().map(|h| h.blade.x * side).collect();
        assert!(out.iter().all(|x| *x > there.x * side - 0.02), "it went on through: {out:?} from {}", there.x * side);
        assert!(out.iter().any(|x| *x > there.x * side + 0.05), "it never sprang back: {out:?} from {}", there.x * side);
        assert!(after.last().unwrap().blade.distance(Held::REST.blade) < 1e-4 && !w.resource::<Swing>().out());
    }

    #[test]
    fn a_wall_come_into_the_way_since_does_not_stop_a_swing_short_of_the_crosshair() {
        use bevy::ecs::system::RunSystemOnce;
        // Begun in the open; then (as if by turning) there are walls close
        // by on both sides. The one on the side it comes from doesn't stop
        // it; the one beyond the crosshair does. And turned to face a wall
        // right ahead: stopped only as it gets to the crosshair.
        for walls in [[wall_x(0.8), wall_x(-0.8)].concat(), wall_z(-1.0)] {
            let mut w = arena(Weapon::Sword, Vec::new());
            w.run_system_once(wield).unwrap();
            w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
            assert_eq!((w.resource::<Swing>().kind, w.resource::<Swing>().start), (Kind::Across, 0.0));
            w.insert_resource(CollisionWorld::new(walls, 2.0));
            let mut met = None;
            for _ in 0..60 {
                w.run_system_once(wield).unwrap();
                met = met.or(w.resource::<Swing>().halt);
            }
            let (u, _) = met.expect("met the wall beyond");
            assert!((0.5..0.8).contains(&u), "stopped {u} of the way across");
        }
    }

    #[test]
    fn swung_from_a_seat_the_blade_strikes_its_own_vehicle_only_where_its_aimed() {
        use crate::collision::{Form, Obb, Shell, ShellPart};
        use bevy::ecs::system::RunSystemOnce;
        // The player in a vehicle's seat (its box about them, which rays go
        // through; its shell one panel). The panel close by on the left, as
        // the wall that stops a swing on foot is: the blade goes on through
        // it, to the end of its swing, and the vehicle's none the worse.
        // The panel right ahead, where the crosshair is: struck as the
        // blade gets there, and dented. (A pane there instead: broken.)
        let panel = |tris: Vec<[Vec3; 3]>, glass: bool| {
            let (lo, hi) = tris.iter().flatten().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
            ShellPart { piece: 4, glass, tris: std::sync::Arc::new(tris), lo, hi, pivot: Vec3::ZERO, turn: Quat::IDENTITY }
        };
        let car = Entity::from_raw_u32(9).unwrap();
        for (part, struck) in [(panel(wall_x(-0.8), false), false), (panel(wall_z(-1.0), false), true), (panel(wall_z(-1.0), true), true)] {
            let glass = part.glass;
            let mut w = arena(Weapon::Sword, Vec::new());
            w.resource_mut::<Player>().seat = Some(crate::vehicles::Vehicle::new(crate::vehicles::Kind::Sedan, Vec3::ZERO, Quat::IDENTITY).seat());
            w.resource_mut::<Props>().riders = vec![car];
            let mut world = w.resource_mut::<CollisionWorld>();
            world.boxes_mut().push(Obb { pos: Vec3::Y, rot: Quat::IDENTITY, half: Vec3::new(1.0, 1.0, 2.0), vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 900.0, form: Form::Cuboid });
            world.skip = 0..1;
            world.shells = vec![Shell { tag: car.to_bits(), boxes: 0..1, pos: Vec3::ZERO, rot: Quat::IDENTITY, parts: vec![part] }];
            let (mut met, mut across) = (None, 0.0f32);
            for _ in 0..60 {
                w.run_system_once(wield).unwrap();
                let s = w.resource::<Swing>();
                (met, across) = (met.or(s.halt), across.max(s.progress()));
                w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
            }
            let (dents, shattered) = (w.resource::<Props>().dents.len(), w.resource::<CollisionWorld>().shattered.clone());
            match struck {
                false => assert!(met.is_none() && across > 0.99 && dents == 0 && shattered.is_empty(), "met {met:?}, {across} across, {dents} dents"),
                true => {
                    let (u, _) = met.expect("struck it");
                    assert!((0.5..0.6).contains(&u) && dents == 1, "struck {u} of the way across, {dents} dents");
                    assert_eq!(shattered, if glass { vec![(car.to_bits(), 4)] } else { vec![] });
                }
            }
        }
    }

    /// The swing begun in a world of `tris` (the eye at 0, 1.6, 0 looking
    /// as `look` does, the last swing from `last`), and what the blade
    /// first met on its way to the crosshair, if anything.
    fn begun(tris: Vec<[Vec3; 3]>, look: Quat, last: f32) -> ((Kind, f32, f32), Option<f32>) {
        let mut world = CollisionWorld::new(tris, 2.0);
        let (cubes, eye, arc, reach) = (Props::default(), Vec3::new(0.0, 1.6, 0.0), 1.25, PlayerSettings::default().sword_reach);
        let (kind, side, start) = choose(&mut world, &cubes, (eye, look), last, arc, reach);
        // Followed finely from where it starts to just short of the
        // crosshair: nothing stops it.
        let mut met = None;
        let mut u = start;
        while u < 0.495 && met.is_none() {
            let (dir, share) = blade_of(kind, side, u, arc);
            met = stopped(&mut world, &cubes, eye, look * dir, reach * share).then_some(u);
            u += 0.004;
        }
        ((kind, side, start), met)
    }

    #[test]
    fn the_swing_begun_is_one_with_room_to_land_on_the_crosshair() {
        let level = Quat::IDENTITY;
        let floor = || ceiling(0.0);
        let all = |parts: &[Vec<[Vec3; 3]>]| parts.concat();
        // In the open: across from the other side than last time, all of it.
        for last in [1.0, -1.0] {
            assert_eq!(begun(floor(), level, last), ((Kind::Across, -last, 0.0), None));
        }
        // A wall close by on the right: from the left, whichever the last
        // was from. (And on the left: from the right.)
        for last in [1.0, -1.0] {
            assert_eq!(begun(all(&[floor(), wall_x(0.8)]), level, last), ((Kind::Across, -1.0, 0.0), None));
            assert_eq!(begun(all(&[floor(), wall_x(-0.8)]), level, last), ((Kind::Across, 1.0, 0.0), None));
        }
        // One on each side (a corridor): begun further along, past where
        // the wall would have stopped it; from the other side than last.
        let ((kind, side, start), met) = begun(all(&[floor(), wall_x(0.8), wall_x(-0.8)]), level, 1.0);
        assert!(kind == Kind::Across && side == -1.0 && start > 0.2 && start <= LATEST + 1e-4 && met.is_none(), "{kind:?} from {side} at {start}, met {met:?}");
        // Too narrow for that: down from overhead, all of it under a high
        // ceiling, begun lower under a low one.
        let narrow = || all(&[floor(), wall_x(0.45), wall_x(-0.45)]);
        assert_eq!(begun(narrow(), level, 1.0), ((Kind::Over, -1.0, 0.0), None));
        let ((kind, _, start), met) = begun(all(&[narrow(), ceiling(2.6)]), level, 1.0);
        assert!(kind == Kind::Over && start > 0.1 && start <= LATEST + 1e-4 && met.is_none(), "{kind:?} at {start}, met {met:?}");
        // No room overhead either, or a wall right ahead within reach (which
        // any swing would meet before the crosshair): a stab.
        assert_eq!(begun(all(&[narrow(), ceiling(1.9)]), level, 1.0).0, (Kind::Stab, -1.0, 0.0));
        assert_eq!(begun(all(&[floor(), wall_z(-1.5)]), level, 1.0).0, (Kind::Stab, -1.0, 0.0));
        // Looking down at the ground in reach: a stab at it; a little
        // further off, out of reach, a swing as ever.
        assert_eq!(begun(floor(), Quat::from_rotation_x(-1.0), 1.0).0.0, Kind::Stab);
        assert_eq!(begun(floor(), Quat::from_rotation_x(-0.3), 1.0), ((Kind::Across, -1.0, 0.0), None));
    }

    #[test]
    fn a_stab_and_a_swing_from_overhead_hit_who_is_at_the_crosshair() {
        use crate::enemies::{Brain, Species};
        use bevy::ecs::system::RunSystemOnce;
        // A walker just ahead with a wall right behind it (a stab), or in a
        // passage too narrow to swing across (from overhead): cut all the
        // same, once.
        for (tris, wanted) in [(wall_z(-2.0), Kind::Stab), ([wall_x(0.45), wall_x(-0.45)].concat(), Kind::Over)] {
            let mut w = arena(Weapon::Sword, tris);
            let mut rng = crate::maze::Rng::new(3);
            let mut brain = Brain::new(Species::Walker, Vec3::new(0.0, 1.0, -1.3), 1.0, &mut rng);
            brain.health = 10_000.0;
            let walker = w.spawn(Creature::bare(brain)).id();
            let mut frames = 0;
            loop {
                w.run_system_once(wield).unwrap();
                w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
                assert_eq!(w.resource::<Swing>().kind, wanted);
                if !w.resource::<Swing>().swinging() {
                    break;
                }
                frames += 1;
                assert!(frames < 200, "the swing never ends");
            }
            let lost = 10_000.0 - w.get::<Creature>(walker).unwrap().brain.health;
            let s = PlayerSettings::default();
            assert!(lost == s.sword_damage || lost == s.sword_damage * s.headshot, "{wanted:?}: it lost {lost}");
        }
    }

    #[test]
    fn a_blow_that_lands_holds_the_blade_back_and_the_hammer_is_slower_and_hits_harder() {
        use crate::enemies::{Brain, Species};
        use bevy::ecs::system::RunSystemOnce;
        // A walker just ahead, or no one: how long the swing takes, and what
        // it did to the walker.
        let swung = |weapon: Weapon, someone: bool| {
            let mut w = arena(weapon, Vec::new());
            let mut rng = crate::maze::Rng::new(3);
            let mut brain = Brain::new(Species::Walker, Vec3::new(0.0, 1.0, -1.3), 1.0, &mut rng);
            brain.health = 10_000.0;
            let walker = someone.then(|| w.spawn(Creature::bare(brain)).id());
            let mut frames = 0;
            loop {
                w.run_system_once(wield).unwrap();
                w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
                if !w.resource::<Swing>().swinging() {
                    break;
                }
                frames += 1;
                assert!(frames < 200, "the swing never ends");
            }
            (frames, walker.map_or(0.0, |e| 10_000.0 - w.get::<Creature>(e).unwrap().brain.health))
        };
        let (sword, hammer) = (swung(Weapon::Sword, true), swung(Weapon::Hammer, true));
        let (sword_air, hammer_air) = (swung(Weapon::Sword, false), swung(Weapon::Hammer, false));
        assert!(sword.1 > 0.0 && (hammer.1 / sword.1 - HAMMER_HURTS).abs() < 1e-3, "sword {} hammer {}", sword.1, hammer.1);
        assert!(sword.0 > sword_air.0 && sword.0 <= sword_air.0 + 3, "sword {} frames, {} through the air", sword.0, sword_air.0);
        assert!(hammer.0 > hammer_air.0 + 2 && hammer.0 <= hammer_air.0 + 5, "hammer {} frames, {} through the air", hammer.0, hammer_air.0);
        assert!(hammer_air.0 as f32 > sword_air.0 as f32 * 1.4, "hammer {} sword {}", hammer_air.0, sword_air.0);
    }

    #[test]
    fn swings_one_after_another_go_on_from_where_the_last_ended() {
        use bevy::ecs::system::RunSystemOnce;
        // The button held through three swings and let go: from frame to
        // frame the blade and the fist never jump (as they would, were each
        // swing begun from rest), and it all ends at rest.
        for weapon in [Weapon::Sword, Weapon::Hammer] {
            let mut w = arena(weapon, Vec::new());
            let (mut last, mut swings, mut side, mut frames) = (Held::REST, 0, 0.0, 0);
            while swings < 4 || w.resource::<Swing>().out() {
                w.resource_mut::<Combat>().cooldown -= 1.0 / 60.0;
                w.run_system_once(wield).unwrap();
                let s = w.resource::<Swing>();
                if s.side != side {
                    (side, swings) = (s.side, swings + 1);
                }
                if swings == 4 {
                    w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
                }
                let now = held(w.resource::<Swing>());
                let (turned, moved) = (now.blade.angle_between(last.blade), now.fist.distance(last.fist).max(now.hand.distance(last.hand) * 0.3));
                assert!(turned < 0.75 && moved < 0.07, "{weapon:?} frame {frames}: the blade turned {turned}, the fist went {moved}");
                last = now;
                frames += 1;
                assert!(frames < 600, "never done");
            }
            assert!(last.blade.distance(Held::REST.blade) < 1e-4 && last.fist == Held::REST.fist);
        }
    }

    #[test]
    fn a_swing_cuts_someone_standing_just_through_a_warp() {
        use crate::combat::door;
        use crate::enemies::{Brain, Species};
        use crate::procedural::warp::Warps;
        use bevy::ecs::system::RunSystemOnce;
        // An end stood 0.8 m in front of the eye, facing it; its twin 20 m
        // off facing along x, and a walker a step out of that: the blade
        // reaches through to it. Without the warp, nothing's in reach.
        for warped in [true, false] {
            let mut w = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
            w.insert_resource(time);
            let mut mouse = ButtonInput::<MouseButton>::default();
            mouse.press(MouseButton::Left);
            w.insert_resource(mouse);
            w.insert_resource(GameState { menu_open: false, ..default() });
            w.insert_resource(PlayerSettings { weapon: Weapon::Sword, ..default() });
            let mut player = Player::default();
            player.pos = Vec3::new(0.0, 1.0, 0.0);
            let eye = player.eye();
            w.insert_resource(player);
            let mut combat = Combat::default();
            combat.armed = true;
            w.insert_resource(combat);
            w.insert_resource(Swing::default());
            let mut world = CollisionWorld::new(Vec::new(), 2.0);
            if warped {
                world.warps = Warps::with_pairs(&[(door(eye - Vec3::Z * 0.8, Vec3::Z), door(Vec3::new(20.0, eye.y, 0.0), Vec3::X))]);
            }
            w.insert_resource(world);
            w.insert_resource(Props::default());
            w.insert_resource(Effects::default());
            w.insert_resource(Sfx::default());
            let mut rng = crate::maze::Rng::new(3);
            let walker = w.spawn(Creature::bare(Brain::new(Species::Walker, Vec3::new(20.9, 1.0, 0.0), 1.0, &mut rng))).id();
            let full = w.get::<Creature>(walker).unwrap().brain.health;
            for _ in 0..30 {
                w.run_system_once(wield).unwrap();
            }
            let cut = w.get::<Creature>(walker).unwrap().brain.health < full;
            assert_eq!(cut, warped, "through a warp {warped}");
        }
    }

    #[test]
    fn the_hammer_knocks_harder_and_so_does_swinging_from_a_fast_vehicle() {
        let s = PlayerSettings::default();
        let mut p = Player::default();
        assert_eq!(force(Weapon::Sword, &s, &p), 1.0);
        assert_eq!(force(Weapon::Hammer, &s, &p), s.hammer_knock);
        // In a vehicle doing 20 m/s: twenty times as hard; crawling, as on foot.
        p.seat = Some(crate::vehicles::Vehicle::new(crate::vehicles::Kind::Sedan, Vec3::ZERO, Quat::IDENTITY).seat());
        p.vel = Vec3::new(0.0, 0.0, -20.0);
        assert_eq!(force(Weapon::Sword, &s, &p), 20.0);
        assert_eq!(force(Weapon::Hammer, &s, &p), 20.0 * s.hammer_knock);
        p.vel = Vec3::new(0.3, 0.0, 0.0);
        assert_eq!(force(Weapon::Sword, &s, &p), 1.0);
    }
}
