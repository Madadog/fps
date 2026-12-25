//! Demolition charges: thrown, and stuck where they land, until they're
//! set off. Left click throws one, a click each, in an arc that comes down
//! where the crosshair is if it's no further than one can be thrown (on up
//! and out, if it is); it sticks to whatever it meets, the way up that
//! surface faces: the world, something built, or something that moves
//! (a prop, a vehicle, a creature), and then goes about with that. Right
//! click sets off every one that's out, wherever it is, the first thrown
//! first and each a moment after the one before ([`RIPPLE`]), so a row of
//! them goes off along itself. No more than [`MOST`] can be out at once.
//!
//! One whose hold goes (the wall it's on blown out from under it, the crate
//! it's on broken, the creature dead) drops, and sticks where it lands.
//! Nothing but the click sets them off: not a blast by them, nor a shot.
//! Once they've been, one that's still to go stays put for its turn,
//! whatever's gone from under it meanwhile.
//!
//! Each goes off as any blast does ([`crate::explosives::Blast`]), a little
//! bigger than a grenade's: what that does to who and what's about, and to
//! the world ([`crate::destruction`]), it does by that alone.
//!
//! None of it costs anything with none out. With some out, each in the air
//! follows its arc, those on something moving are put where that is, and
//! one of the rest a frame is looked at for whether there's still something
//! under it.

use bevy::prelude::*;

use crate::collision::CollisionWorld;
use crate::combat::{self, Arsenal, Combat, Fire, Weapon};
use crate::enemies::{self, Creature, Hitbox, Side, Who};
use crate::explosives::{Blast, Blasts};
use crate::input::{Action, Keys, worded};
use crate::models::{Shape, srgb};
use crate::player::{AIM_HOLD, Player};
use crate::props::Props;
use crate::sfx::{Sfx, Sound};
use crate::{CurrentWorld, GameState, MazeEntity, PlayerSettings};

/// How fast one's thrown (m/s), how hard it falls (m/s²), and how long
/// until the next (s).
pub const THROW: (f32, f32, f32) = (20.0, 16.0, 0.42);
/// How far its blast reaches (m): a grenade's, and a bit.
pub const RADIUS: f32 = 6.5;
/// How many can be out at once.
pub const MOST: usize = 12;
/// Set off, how long each goes after the one before (s).
pub const RIPPLE: f32 = 0.09;
/// One that hasn't come down on anything in so long (s) is lost.
const LOST: f32 = 15.0;
/// How far a thrower's own speed can be (m/s) for one to be thrown at the
/// crosshair, whatever that is: faster (driven along), it's thrown as they
/// go, and lands where that takes it.
const STEADY: f32 = 9.0;
/// Its light's on and off by turns, so long each (s).
const BLINK: f32 = 0.45;
/// How heavy one is, for what it knocks landing on it (kg).
const HEFT: f32 = 1.2;
/// The blast goes off this far out of what it's stuck to (m).
const PROUD: f32 = 0.1;

/// Where a charge is: on its way; stuck to the world, that facing the way
/// its top is; or stuck to something that moves, there from it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hold {
    Air { vel: Vec3, tumble: f32 },
    World,
    On { what: Entity, rest: Transform },
}

/// A charge that's out: which it was of those thrown (the first thrown the
/// lowest), what holds it, how long it's been in the air, and, set off, how
/// long it has left.
#[derive(Component, Debug)]
pub struct Charge {
    order: u32,
    hold: Hold,
    aloft: f32,
    lit: Option<f32>,
}

/// How many are out, and how many have been thrown since the world was
/// made.
#[derive(Resource, Default, Clone, Copy, Debug)]
pub struct Charges {
    pub out: usize,
    pub thrown: u32,
    /// Whose turn it is to be looked at for something under it.
    turn: usize,
}

/// What they look like: a charge, its light, and what each is made of (the
/// light's own, to be put on and off: all of theirs at once).
#[derive(Resource)]
pub struct ChargeLook {
    charge: Handle<Mesh>,
    lamp: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    glow: Handle<StandardMaterial>,
}

impl ChargeLook {
    /// Something to draw with each, for warming up (see [`crate::effects`]).
    pub fn looks(&self) -> [(Mesh3d, MeshMaterial3d<StandardMaterial>); 2] {
        [(Mesh3d(self.charge.clone()), MeshMaterial3d(self.material.clone())), (Mesh3d(self.lamp.clone()), MeshMaterial3d(self.glow.clone()))]
    }
}

pub struct ChargesPlugin;

impl Plugin for ChargesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Charges>().add_systems(Startup, load).add_systems(Update, blink.after(combat::WeaponSet).run_if(|c: Res<Charges>| c.out > 0));
    }
}

/// Where its light is, on a charge lying with its underside on nothing.
pub const LAMP: Vec3 = Vec3::new(0.055, 0.148, 0.0);

/// A charge added to `shape` at `at`, its underside there and its top along
/// `at`'s y: a block of what goes off, strapped round twice, with a box on
/// top that sets it off, wired in at its ends. (The one in hand too:
/// [`crate::models`].)
pub fn pack(shape: &mut Shape, at: Transform) {
    let (clay, strap, case, wire) = (srgb(222, 190, 118), srgb(58, 58, 62), srgb(92, 96, 88), srgb(226, 64, 70));
    let k = at.scale.x;
    let mut block = |c: Vec3, half: Vec3, color: Color| shape.cuboid(at.transform_point(c), half * k, at.rotation, color);
    block(Vec3::new(0.0, 0.055, 0.0), Vec3::new(0.17, 0.05, 0.11), clay);
    for x in [-0.1, 0.1] {
        block(Vec3::new(x, 0.055, 0.0), Vec3::new(0.018, 0.056, 0.116), strap);
    }
    block(Vec3::new(0.0, 0.122, 0.0), Vec3::new(0.075, 0.018, 0.055), case);
    for x in [-0.115, 0.115] {
        block(Vec3::new(x, 0.11, 0.03), Vec3::new(0.045, 0.006, 0.006), wire);
    }
}

fn load(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let (mut charge, mut lamp) = (Shape::default(), Shape::default());
    pack(&mut charge, Transform::IDENTITY);
    lamp.ball(LAMP, Vec3::splat(0.022), 1, srgb(255, 90, 80));
    commands.insert_resource(ChargeLook {
        charge: meshes.add(charge.mesh()),
        lamp: meshes.add(lamp.mesh()),
        material: materials.add(StandardMaterial { perceptual_roughness: 0.8, reflectance: 0.2, ..default() }),
        glow: materials.add(StandardMaterial { emissive: GLOW, perceptual_roughness: 0.4, ..default() }),
    });
}

const GLOW: LinearRgba = LinearRgba::rgb(9.0, 0.6, 0.4);

/// Their lights on and off, while any are out.
fn blink(time: Res<Time>, game: Res<GameState>, look: Option<Res<ChargeLook>>, mut materials: ResMut<Assets<StandardMaterial>>, mut on: Local<(bool, f32)>) {
    if !game.simulating() {
        return;
    }
    on.1 += time.delta_secs();
    if on.1 < BLINK {
        return;
    }
    *on = (!on.0, 0.0);
    if let Some(mut glow) = look.and_then(|l| materials.get_mut(&l.glow)) {
        glow.emissive = if on.0 { GLOW } else { LinearRgba::BLACK };
    }
}

/// A new world: those out went with the last.
pub fn reset(mut charges: ResMut<Charges>) {
    *charges = Charges::default();
}

/// How one's thrown from `from` for it to land at `target`, where the
/// crosshair is along `dir` (if it can be thrown so far: else up and out,
/// that way), by someone going at `vel`.
fn thrown(world: &CollisionWorld, from: Vec3, target: Vec3, dir: Vec3, vel: Vec3) -> Vec3 {
    let up = world.pull.up(from);
    let aimed = if vel.length() < STEADY { enemies::aim_throw_in(world.pull.frame(from), from, target, Vec3::ZERO, THROW.0, THROW.1) } else { None };
    aimed.unwrap_or_else(|| (dir + up * 0.18).normalize_or(dir) * THROW.0 + vel * 0.5)
}

/// How a charge sits at `at` on something facing `normal`: its top out
/// from it, turned about that one way or another by which it is.
fn seated(at: Vec3, normal: Vec3, order: u32) -> Transform {
    Transform::from_translation(at).with_rotation(Quat::from_rotation_arc(Vec3::Y, normal) * Quat::from_rotation_y(order as f32 * 2.4))
}

/// Charges in the player's hand: left click throws one, right click sets
/// off those that are out.
#[allow(clippy::too_many_arguments)]
pub fn wield(
    mut commands: Commands,
    keys: Keys,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    mut player: ResMut<Player>,
    (mut combat, mut arsenal, mut charges): (ResMut<Combat>, ResMut<Arsenal>, ResMut<Charges>),
    mut world: ResMut<CollisionWorld>,
    mut sfx: ResMut<Sfx>,
    look: Option<Res<ChargeLook>>,
    mut out: Query<&mut Charge>,
) {
    if settings.weapon != Weapon::Charges {
        return;
    }
    if game.aiming() && keys.just_pressed(Action::Alt) {
        sfx.cue(Sound::Switch, None, 1.4, 1.7);
        if set_off(&mut out) == 0 {
            arsenal.say("None out to set off".to_string());
        }
        return;
    }
    let held = keys.pressed(Action::Fire) && game.aiming();
    if !combat.trigger(game.aiming(), held) {
        return;
    }
    // (A click each.)
    combat.armed = false;
    let Some(look) = look else { return };
    if charges.out >= MOST {
        sfx.play(Sound::DryFire);
        arsenal.say(worded(&format!("{MOST} out: {{alt}} sets them off")));
        return;
    }
    if arsenal.spend(Weapon::Charges, settings.unlimited_ammo, settings.reloading) != Fire::Go {
        sfx.play(Sound::DryFire);
        return;
    }
    let (eye, dir) = player.sight();
    let target = eye + dir * combat::reach(&mut world, eye, dir, 80.0);
    let from = combat::muzzle(&player, Weapon::Charges, game.models, player.fov(settings.fov), target);
    // (From the eye if the hand's past a wall, or a warp.)
    let from = if world.clear(eye, from) && world.warps.stop(eye, from).is_none() { from } else { eye };
    let vel = thrown(&world, from, target, dir, player.vel);
    let charge = Charge { order: charges.thrown, hold: Hold::Air { vel, tumble: 0.0 }, aloft: 0.0, lit: None };
    spawn(&mut commands, &look, charge, Transform::from_translation(from).with_rotation(tumbled(vel, charges.thrown, 0.0)));
    (charges.thrown, charges.out) = (charges.thrown + 1, charges.out + 1);
    sfx.cue(Sound::JavelinThrow, None, 0.8, 0.8);
    (combat.cooldown, combat.since_shot) = (THROW.2, 0.0);
    player.aim_hold = AIM_HOLD;
}

fn spawn(commands: &mut Commands, look: &ChargeLook, charge: Charge, at: Transform) {
    let [body, lamp] = look.looks();
    commands.spawn((MazeEntity, body, at, charge)).with_child((lamp, Transform::default()));
}

/// Every charge that's out set off, the first thrown first, each
/// [`RIPPLE`] after the one before (and after any set off already): how
/// many.
fn set_off(out: &mut Query<&mut Charge>) -> usize {
    let mut next = out.iter().filter_map(|c| c.lit).fold(0.0f32, |last, left| last.max(left + RIPPLE));
    let mut waiting: Vec<Mut<Charge>> = out.iter_mut().filter(|c| c.lit.is_none()).collect();
    waiting.sort_by_key(|c| c.order);
    for charge in &mut waiting {
        charge.lit = Some(next);
        next += RIPPLE;
    }
    waiting.len()
}

/// How one's turned in the air, end over end as it goes.
fn tumbled(vel: Vec3, order: u32, tumble: f32) -> Quat {
    let side = vel.cross(Vec3::Y).normalize_or(Vec3::X);
    Quat::from_axis_angle(side, -tumble) * Quat::from_rotation_y(order as f32 * 2.4)
}

/// Those that are out: in the air, on along their arcs, to stick to the
/// first thing they meet; stuck to something that moves, there with it;
/// what held one gone, dropped; and those set off, off as their turns come.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn fly(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    current: Option<Res<CurrentWorld>>,
    mut charges: ResMut<Charges>,
    mut world: ResMut<CollisionWorld>,
    mut blasts: ResMut<Blasts>,
    (mut cubes, mut sfx): (ResMut<Props>, ResMut<Sfx>),
    creatures: Query<(Entity, &Creature)>,
    movers: Query<(&Transform, Option<&Creature>), Without<Charge>>,
    mut out: Query<(Entity, &mut Charge, &mut Transform)>,
) {
    // (Going by those there are: any thrown this frame is there by the
    // next, and was counted as it was thrown.)
    if out.is_empty() || !game.simulating() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let floor = current.map_or(f32::NEG_INFINITY, |c| c.fall_limit());
    let mut left = out.iter().len();
    let turn = charges.turn % left;
    charges.turn = turn + 1;
    // (Whoever's there to be stuck to: looked for only with one in the air.)
    let mut bodies: Option<Vec<Hitbox>> = None;
    for (k, (entity, mut charge, mut tf)) in out.iter_mut().enumerate() {
        let c = &mut *charge;
        if let Some(wait) = c.lit {
            if wait <= 0.0 {
                let at = tf.translation + tf.rotation * Vec3::Y * PROUD;
                let spares = Some(Side::Ally.firing(settings.friendly_fire));
                blasts.0.push(Blast { at, radius: RADIUS, damage: settings.charge_damage, push: settings.blast_push, by: Who::Player, spares, splat: false });
                commands.entity(entity).despawn();
                left -= 1;
                continue;
            }
            c.lit = Some(wait - dt);
        }
        match c.hold {
            Hold::World => {
                // Is there still something under it?
                let up = tf.rotation * Vec3::Y;
                if k == turn && c.lit.is_none() && world.raycast_static(tf.translation + up * 0.06, tf.translation - up * 0.1).is_none() {
                    c.hold = Hold::Air { vel: up * 0.4, tumble: 0.0 };
                }
            }
            Hold::On { what, rest } => match movers.get(what).ok().filter(|(_, creature)| creature.is_none_or(|c| c.brain.alive())) {
                Some((on, _)) => {
                    let at = Transform { translation: on.translation + on.rotation * rest.translation, rotation: on.rotation * rest.rotation, scale: Vec3::ONE };
                    tf.set_if_neq(at);
                }
                None if c.lit.is_none() => c.hold = Hold::Air { vel: Vec3::Y * 0.4, tumble: 0.0 },
                None => {}
            },
            Hold::Air { mut vel, mut tumble } => {
                c.aloft += dt;
                let mut from = tf.translation;
                // (Taken along by a warp's end that went over it.)
                if let Some((pos, going, _)) = combat::swept(&world.warps, from, vel) {
                    (from, vel) = (pos, going);
                }
                vel += crate::effects::pulled(&world.pull, from, THROW.1) * dt;
                tumble += dt * 9.0;
                let bodies = bodies.get_or_insert_with(|| {
                    let mut all = Vec::new();
                    creatures.iter().filter(|(_, c)| c.brain.alive()).for_each(|(e, c)| c.brain.hitboxes(Who::Creature(e), &mut all));
                    all
                });
                match flown(&mut world, bodies, from, &mut vel, dt) {
                    Met::Nothing(at) => {
                        (tf.translation, tf.rotation) = (at, tumbled(vel, c.order, tumble));
                        c.hold = Hold::Air { vel, tumble };
                        if at.y < floor || c.aloft > LOST {
                            commands.entity(entity).despawn();
                            left -= 1;
                        }
                    }
                    Met::Body(who, at, normal) => {
                        let Ok((on, _)) = movers.get(who) else { continue };
                        *tf = seated(at, normal, c.order);
                        (c.hold, c.aloft) = (Hold::On { what: who, rest: held(on, *tf) }, 0.0);
                        sfx.cue(Sound::GrenadeBounce, Some(at), 0.8, 0.7);
                    }
                    Met::Solid(at, normal, body) => {
                        *tf = seated(at, normal, c.order);
                        // (A cube, a vehicle, a warp's frame: whatever it
                        // is, it moves, and the charge with it.)
                        let what = body.and_then(|b| cubes.entity(b).or(cubes.vehicle(b)).or(cubes.warp(b)));
                        if let Some(b) = body {
                            cubes.kick(b, at, vel * HEFT);
                        }
                        c.hold = match what.and_then(|e| Some((e, movers.get(e).ok()?.0))) {
                            Some((what, on)) => Hold::On { what, rest: held(on, *tf) },
                            None => Hold::World,
                        };
                        c.aloft = 0.0;
                        sfx.cue(Sound::GrenadeBounce, Some(at), 0.8, 0.7);
                    }
                }
            }
        }
    }
    if charges.out != left {
        charges.out = left;
    }
}

/// `tf` as something at `on` has it, for it to be put back there as that
/// moves.
fn held(on: &Transform, tf: Transform) -> Transform {
    let back = on.rotation.inverse();
    Transform { translation: back * (tf.translation - on.translation), rotation: back * tf.rotation, scale: Vec3::ONE }
}

/// What one in the air came to in a frame: nothing (where it is now); a
/// creature, or something solid (the world, or which of its boxes): where,
/// and the way that faces.
enum Met {
    Nothing(Vec3),
    Body(Entity, Vec3, Vec3),
    Solid(Vec3, Vec3, Option<u32>),
}

/// One going at `vel` from `from` for `dt`, through the warps it goes into
/// (`vel` as it is by then), to the first thing in its way.
fn flown(world: &mut CollisionWorld, bodies: &[Hitbox], from: Vec3, vel: &mut Vec3, dt: f32) -> Met {
    let to = from + *vel * dt;
    let (going, dir) = (*vel, (to - from).normalize_or(Vec3::NEG_Y));
    let legs = world.warps.legs(from, to);
    for (n, leg) in legs.iter().enumerate() {
        let dir = combat::along(&leg.map, dir);
        *vel = combat::carried(&world.warps, legs.as_slice(), n, going);
        let span = leg.from.distance(leg.to);
        let wall = world.ray_breaking(leg.from, leg.to + dir * 0.03, *vel * 0.3);
        let reach = wall.map_or(span, |w| w.t * (span + 0.03));
        let body = bodies.iter().filter_map(|h| h.along(leg.from, leg.from + dir * (reach + 0.5)).filter(|d| *d <= reach).map(|d| (h, d))).min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((h, d)) = body
            && let Who::Creature(e) = h.who
        {
            // (In towards its middle: a body's a good deal less thick than
            // what's met of it.)
            let at = leg.from + dir * d;
            let (_, middle) = crate::collision::closest_segments(at, at, h.a, h.b);
            let out = (at - middle).normalize_or(-dir);
            return Met::Body(e, middle + out * (h.r * 0.6), out);
        }
        if let Some(w) = wall {
            let normal = if w.normal.dot(dir) > 0.0 { -w.normal } else { w.normal };
            return Met::Solid(leg.from + dir * reach, normal, w.body);
        }
    }
    Met::Nothing(legs.last().to)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::Ammo;
    use crate::player::{EYE, HALF, RADIUS as WIDE};
    use crate::possess::Possession;
    use crate::props::PropAssets;
    use bevy::ecs::system::RunSystemOnce;

    const DT: f32 = 1.0 / 60.0;

    /// A floor 80 m each way with a wall 6 m high across x = 12 (that one
    /// put up: it can be taken down), the player at the middle of it
    /// looking at the wall, charges in hand; and the wall's triangles.
    fn yard() -> (World, std::ops::Range<u32>) {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (a, b, c, d) = (at(-40.0, 0.0, -40.0), at(40.0, 0.0, -40.0), at(40.0, 0.0, 40.0), at(-40.0, 0.0, 40.0));
        let (e, f, g, h) = (at(12.0, 0.0, -40.0), at(12.0, 0.0, 40.0), at(12.0, 6.0, 40.0), at(12.0, 6.0, -40.0));
        let (floor, wall) = (vec![[a, c, b], [a, d, c]], [[e, f, g], [e, g, h]]);
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(DT));
        w.insert_resource(time);
        w.insert_resource(ButtonInput::<MouseButton>::default());
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings { weapon: Weapon::Charges, ..default() });
        w.insert_resource(Possession::default());
        w.insert_resource(Combat::default());
        let mut arsenal = Arsenal::default();
        arsenal.ammo[Ammo::Charges as usize] = 20;
        w.insert_resource(arsenal);
        w.init_resource::<Charges>();
        w.init_resource::<Blasts>();
        w.init_resource::<Sfx>();
        w.init_resource::<crate::effects::Effects>();
        w.init_resource::<crate::gravity::Grip>();
        w.init_resource::<crate::physics::PhysicsSettings>();
        w.init_resource::<crate::props::PhysicsReadout>();
        let mut player = Player::default();
        player.place(at(0.0, HALF + WIDE + EYE, 0.0), Vec3::X);
        w.insert_resource(player);
        let mut world = CollisionWorld::new(floor.clone(), 4.0);
        let first = world.add_triangles(&wall, 1);
        w.insert_resource(world);
        let mut props = Props::default();
        props.physics.set_world(&floor);
        w.insert_resource(props);
        w.insert_resource(PropAssets::blank());
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(Assets::<StandardMaterial>::default());
        w.run_system_once(load).unwrap();
        (w, first..first + 2)
    }

    fn frames(w: &mut World, n: usize) {
        for _ in 0..n {
            w.run_system_once(crate::props::simulate).unwrap();
            let mut combat = w.resource_mut::<Combat>();
            (combat.cooldown, combat.since_shot) = ((combat.cooldown - DT).max(0.0), combat.since_shot + DT);
            w.run_system_once(wield).unwrap();
            w.run_system_once(fly).unwrap();
        }
    }

    /// A click of `button` with the player looking at `at`, and so many
    /// frames after it.
    fn click(w: &mut World, button: MouseButton, at: Vec3, n: usize) {
        let mut player = w.resource_mut::<Player>();
        let way = at - player.sight().0;
        (player.yaw, player.pitch) = ((-way.x).atan2(-way.z), way.y.atan2(way.xz().length()));
        // (Up first, for it to be a click however long since the last.)
        frames(w, 1);
        w.resource_mut::<ButtonInput<MouseButton>>().press(button);
        frames(w, 1);
        let mut mouse = w.resource_mut::<ButtonInput<MouseButton>>();
        mouse.release(button);
        mouse.clear();
        frames(w, n);
    }

    /// Those that are out, the first thrown first: where, which way up, and
    /// what holds them.
    fn out(w: &mut World) -> Vec<(Vec3, Vec3, Hold)> {
        let mut all: Vec<_> = w.query::<(&Charge, &Transform)>().iter(w).map(|(c, tf)| (c.order, (tf.translation, tf.rotation * Vec3::Y, c.hold))).collect();
        all.sort_by_key(|c| c.0);
        all.into_iter().map(|c| c.1).collect()
    }

    const FLOOR: Vec3 = Vec3::new(9.0, 0.0, 2.0);
    const WALL: Vec3 = Vec3::new(12.0, 3.0, -1.0);

    #[test]
    fn a_charge_sticks_where_the_crosshair_was_the_way_up_that_faces_and_waits_there() {
        let (mut w, _) = yard();
        for (at, facing) in [(FLOOR, Vec3::Y), (WALL, Vec3::NEG_X)] {
            click(&mut w, MouseButton::Left, at, 90);
            let (stuck, up, hold) = *out(&mut w).last().expect("thrown");
            assert!(stuck.distance(at) < 0.35 && up.dot(facing) > 0.999 && hold == Hold::World, "thrown at {at}: at {stuck}, its top {up}, {hold:?}");
        }
        // Holding the button throws no more; and there they stay.
        let before = out(&mut w);
        w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        frames(&mut w, 2);
        w.resource_mut::<ButtonInput<MouseButton>>().clear();
        frames(&mut w, 600);
        w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
        assert_eq!((out(&mut w).len(), &out(&mut w)[..2]), (3, &before[..]));
        assert_eq!((w.resource::<Charges>().out, w.resource::<Charges>().thrown, w.resource::<Arsenal>().ammo[Ammo::Charges as usize]), (3, 3, 17));
        assert!(w.resource::<Blasts>().0.is_empty());
    }

    #[test]
    fn right_click_sets_off_all_that_are_out_one_after_another_the_first_thrown_first() {
        let (mut w, _) = yard();
        let targets = [FLOOR, WALL, FLOOR + Vec3::Z * 4.0, WALL + Vec3::Y];
        for at in targets {
            click(&mut w, MouseButton::Left, at, 60);
        }
        assert_eq!(out(&mut w).len(), 4);
        // How many frames in each went off.
        click(&mut w, MouseButton::Right, WALL, 0);
        let mut went = Vec::new();
        for k in 0..60 {
            let there = w.resource::<Blasts>().0.len();
            went.extend(std::iter::repeat_n(k, there - went.len()));
            frames(&mut w, 1);
        }
        let blasts = &w.resource::<Blasts>().0;
        assert_eq!(blasts.len(), 4);
        for (blast, at) in blasts.iter().zip(targets) {
            assert!(blast.at.distance(at) < 0.5 && blast.radius == RADIUS && blast.by == Who::Player, "{} for {at}", blast.at);
        }
        for pair in went.windows(2) {
            assert!((4..=8).contains(&(pair[1] - pair[0])), "{went:?}");
        }
        assert!(out(&mut w).is_empty() && w.resource::<Charges>().out == 0);
        // With none out, nothing.
        click(&mut w, MouseButton::Right, WALL, 5);
        assert_eq!(w.resource::<Blasts>().0.len(), 4);
    }

    #[test]
    fn one_on_a_crate_goes_about_with_it_and_drops_once_its_gone() {
        let (mut w, _) = yard();
        let crate_at = Vec3::new(7.0, 0.5, 0.0);
        let block = w
            .run_system_once(move |mut commands: Commands, assets: Res<PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
                crate::props::spawn_crate(&mut commands, &assets, &mut meshes, &mut props, crate_at, Quat::IDENTITY, 1.0)
            })
            .unwrap();
        frames(&mut w, 30);
        click(&mut w, MouseButton::Left, Vec3::new(6.5, 0.6, 0.0), 60);
        let (at, up, hold) = out(&mut w)[0];
        assert!(matches!(hold, Hold::On { what, .. } if what == block) && at.distance(crate_at) < 0.9 && up.dot(Vec3::NEG_X) > 0.99, "{at} {up} {hold:?}");
        // Shoved: it goes along, as far from the crate's middle as it was.
        let middle = |w: &World| *w.get::<Transform>(block).unwrap();
        let (was, off) = (middle(&w).translation, at.distance(middle(&w).translation));
        let body = (0..64).find(|b| w.resource::<Props>().entity(*b) == Some(block)).expect("its box");
        let mass = w.resource::<CollisionWorld>().boxes()[body as usize].mass;
        w.resource_mut::<Props>().kick(body, was, Vec3::new(1.0, 2.0, 5.0) * mass);
        frames(&mut w, 40);
        let now = middle(&w).translation;
        let (at, ..) = out(&mut w)[0];
        assert!(now.distance(was) > 1.0, "shoved to {now}");
        assert!((at.distance(now) - off).abs() < 0.02, "{} off it, not {off}", at.distance(now));
        // The crate gone: it falls to the floor, and sticks there.
        w.despawn(block);
        frames(&mut w, 120);
        let (at, up, hold) = out(&mut w)[0];
        assert!(at.y.abs() < 0.1 && up.dot(Vec3::Y) > 0.99 && hold == Hold::World, "{at} {up} {hold:?}");
        assert!(w.resource::<Blasts>().0.is_empty());
    }

    #[test]
    fn one_whose_wall_is_gone_drops_but_one_set_off_goes_where_it_was() {
        for set_off in [false, true] {
            let (mut w, wall) = yard();
            for k in 0..3 {
                click(&mut w, MouseButton::Left, WALL + Vec3::Z * k as f32, 60);
            }
            if set_off {
                click(&mut w, MouseButton::Right, WALL, 0);
            }
            for i in wall {
                w.resource_mut::<CollisionWorld>().remove_triangle(i);
            }
            frames(&mut w, 120);
            if set_off {
                assert!(out(&mut w).is_empty() && w.resource::<Blasts>().0.iter().all(|b| (b.at.y - WALL.y).abs() < 0.4));
            } else {
                let now = out(&mut w);
                assert!(now.len() == 3 && now.iter().all(|(at, up, hold)| at.y.abs() < 0.1 && up.y > 0.99 && *hold == Hold::World), "{now:?}");
            }
        }
    }

    #[test]
    fn one_that_meets_a_creature_sticks_to_it_before_whats_behind_it() {
        let (mut w, _) = yard();
        let who = w.spawn_empty().id();
        let foot = Vec3::new(4.0, 0.3, 0.0);
        let body = Hitbox { who: Who::Creature(who), part: 0, side: Side::Enemy, a: foot, b: foot + Vec3::Y, r: 0.3 };
        let mut world = w.resource_mut::<CollisionWorld>();
        let mut thrown_at = |from: Vec3, bodies: &[Hitbox]| flown(&mut world, bodies, from, &mut (Vec3::X * 600.0), DT * 2.0);
        // On the side it came from, as near the middle as it's thick there.
        match thrown_at(Vec3::Y, &[body]) {
            Met::Body(e, at, out) => assert!(e == who && out.dot(Vec3::NEG_X) > 0.99 && (at - Vec3::new(3.8, 1.0, 0.0)).length() < 0.05, "{at} {out}"),
            _ => panic!("went by it"),
        }
        // Over its head, or with it not there: the wall behind.
        for (from, bodies) in [(Vec3::Y * 2.0, &[body][..]), (Vec3::Y, &[])] {
            assert!(matches!(thrown_at(from, bodies), Met::Solid(at, n, None) if (at.x - 12.0).abs() < 0.01 && n.x < -0.99));
        }
    }

    #[test]
    fn only_so_many_are_out_at_once_and_none_are_thrown_with_none_left() {
        let (mut w, _) = yard();
        for k in 0..MOST + 2 {
            click(&mut w, MouseButton::Left, FLOOR + Vec3::Z * 0.5 * k as f32, 30);
        }
        assert_eq!((out(&mut w).len(), w.resource::<Charges>().out), (MOST, MOST));
        assert_eq!(w.resource::<Arsenal>().ammo[Ammo::Charges as usize], 20 - MOST as u32);
        let (mut w, _) = yard();
        w.resource_mut::<Arsenal>().ammo[Ammo::Charges as usize] = 1;
        for _ in 0..3 {
            click(&mut w, MouseButton::Left, FLOOR, 30);
        }
        assert_eq!((out(&mut w).len(), w.resource::<Arsenal>().ammo[Ammo::Charges as usize]), (1, 0));
    }
}
