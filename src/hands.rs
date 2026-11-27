//! Picking things up by hand (E): a prop light enough to lift, a turtle
//! (which pulls into its shell), or a bomber on the player's side (which
//! does nothing while carried, its fuse unlit). While it's carried,
//! whatever weapon was in hand is put away; it's held in front, following
//! the view (a creature with its model's middle on the crosshair), turned
//! as it was picked up, stopping short of walls (and let go of if it's
//! caught behind something). E puts it down (a bomber carries on as
//! before); left click throws it (a bomber goes off where it lands, or on
//! whoever it hits); changing weapon drops it. E is for picking up before
//! it's for vehicles: aimed at something to lift, it picks that up, not
//! get in.

use bevy::prelude::*;
use rapier3d::prelude::RigidBodyHandle;

use crate::collision::CollisionWorld;
use crate::combat::{Weapon, WeaponSet};
use crate::enemies::{Act, Creature, CreatureSet, Hitbox, Side, Species, Who, first_hit};
use crate::player::{AIM_HOLD, MoveMode, Player, PlayerSet};
use crate::props::{PhysicsSet, Prop, Props};
use crate::sfx::{Sfx, Sound};
use crate::{GameState, PlayerSettings};

/// How far off things can be reached (m), and the heaviest that can be
/// lifted (kg).
pub const REACH: f32 = 2.4;
pub const LIFT: f32 = 60.0;
/// How quickly what's carried comes to where it's held (1/s), the fastest
/// it's carried (m/s), and how far behind it may fall before it's let go.
const PULL: f32 = 14.0;
const CARRY: f32 = 14.0;
const LET_GO: f32 = 1.6;
/// How fast things are thrown (m/s) — light ones; heavier, slower.
const THROW: f32 = 11.0;

/// What's carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lifted {
    Prop(Entity),
    Creature(Entity),
}

/// What the player's hands are doing.
#[derive(Resource, Default)]
pub struct Hands {
    pub held: Option<Lifted>,
    /// The weapon put away to carry it.
    stowed: Weapon,
    /// How what's carried is turned, as seen facing the way the view does.
    turn: Quat,
    /// E was used for picking up or putting down this frame (so it doesn't
    /// also get in or out of a vehicle).
    pub took_e: bool,
    /// What the crosshair is on within reach that could be picked up: what
    /// it is and how heavy (kg), and whether that's too heavy.
    pub offer: Option<(&'static str, f32, bool)>,
    /// Left click has been let go since picking up (or play resumed).
    armed: bool,
}

impl Hands {
    pub fn full(&self) -> bool {
        self.held.is_some()
    }
}

/// Picking up and putting down: before the vehicles look at E.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct GrabSet;

pub struct HandsPlugin;

impl Plugin for HandsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Hands>()
            .add_systems(Update, grab.in_set(GrabSet).before(PlayerSet))
            .add_systems(Update, carry.after(PlayerSet).after(CreatureSet).before(PhysicsSet).before(WeaponSet));
    }
}

/// Where something `size` across is held: in front of the chest, short of
/// any wall in the way.
fn hold_point(world: &mut CollisionWorld, player: &Player, size: f32) -> Vec3 {
    // (Not right down at the feet, nor overhead: by the view's own up.)
    let eye = player.sight().0;
    let frame = player.view_frame();
    let dir = frame.look(player.yaw, player.pitch.clamp(-0.8, 0.9)) * Vec3::NEG_Z;
    let from = eye - frame.up() * 0.25;
    let reach = 0.7 + size * 0.6;
    let room = world.raycast_static(from, from + dir * (reach + size * 0.5)).map_or(reach, |(t, _)| (t * (reach + size * 0.5) - size * 0.5).max(0.2));
    from + dir * room.min(reach)
}

/// How the view's turned about its own up (not tipped up or down): what's
/// carried is turned as it was picked up, from that.
fn facing(player: &Player) -> Quat {
    player.view_frame().turned(player.yaw)
}

/// Put down (or thrown, at `vel`): it falls again, and the weapon comes back.
fn let_go(hands: &mut Hands, settings: &mut PlayerSettings, props: &mut Props, bodies: &Query<&Prop>, creatures: &mut Query<(Entity, &mut Creature)>, vel: Vec3) {
    match hands.held.take() {
        Some(Lifted::Prop(e)) => {
            if let Ok(p) = bodies.get(e)
                && let Some(b) = props.physics.world.bodies.get_mut(p.body)
            {
                b.set_gravity_scale(1.0, true);
                b.set_angvel(b.angvel().clamp_length_max(2.0), true);
                props.set_going(p.body, vel);
            }
        }
        Some(Lifted::Creature(e)) => {
            if let Ok((_, mut c)) = creatures.get_mut(e) {
                c.brain.carried = None;
                c.brain.body.vel = Vec3::ZERO;
                c.brain.body.launch(vel);
                // (A bomber thrown goes off where it lands, with an enemy
                // near.)
                c.brain.lobbed = c.brain.species == Species::Bomber && vel.length() > THROW * 0.5;
            }
        }
        None => return,
    }
    if settings.weapon == Weapon::Empty {
        settings.weapon = hands.stowed;
    }
}

/// What the crosshair's on within reach that could be picked up: a prop
/// (its body and weight), a turtle, or a bomber on the player's side.
fn within_reach(
    world: &mut CollisionWorld,
    player: &Player,
    props: &Props,
    bodies: &Query<&Prop>,
    creatures: &Query<(Entity, &mut Creature)>,
) -> Option<(Lifted, Option<RigidBodyHandle>, f32)> {
    let (eye, dir) = player.sight();
    // (From the eye in third person too: what's within arm's length.)
    let eye = if player.third_person { player.eye() } else { eye };
    let wall = world.ray(eye, eye + dir * REACH);
    let near = wall.map_or(REACH, |w| w.t * REACH);
    let mut boxes = Vec::new();
    for (e, c) in creatures.iter() {
        let b = &c.brain;
        if (b.alive() && b.species == Species::Turtle) || (b.ready() && b.side == Side::Ally) {
            b.hitboxes(Who::Creature(e), &mut boxes);
        }
    }
    let turtle: Option<(Hitbox, f32)> = first_hit(&boxes, (Side::None, Who::Player), eye, dir, near);
    if let Some((h, _)) = turtle
        && let Who::Creature(e) = h.who
    {
        return Some((Lifted::Creature(e), None, 5.0));
    }
    let e = wall.and_then(|w| w.body).and_then(|k| props.entity(k))?;
    let body = bodies.get(e).ok()?.body;
    let mass = props.physics.world.bodies.get(body).map_or(f32::INFINITY, |b| if b.is_fixed() { f32::INFINITY } else { b.mass() });
    Some((Lifted::Prop(e), Some(body), mass))
}

/// E: picks up what's within reach, or puts down what's carried.
#[allow(clippy::too_many_arguments)]
fn grab(
    keys: Res<ButtonInput<KeyCode>>,
    game: Res<GameState>,
    mut settings: ResMut<PlayerSettings>,
    player: Res<Player>,
    mut hands: ResMut<Hands>,
    mut world: ResMut<CollisionWorld>,
    mut props: ResMut<Props>,
    bodies: Query<&Prop>,
    mut creatures: Query<(Entity, &mut Creature)>,
    mut sfx: ResMut<Sfx>,
) {
    hands.took_e = false;
    hands.offer = None;
    if !game.playing() {
        return;
    }
    let e = keys.just_pressed(KeyCode::KeyE);
    // (Lying limp, or dead, the hands hold nothing and take nothing up.)
    let down = player.limp || player.dead;
    if hands.held.is_some() {
        // Another weapon taken up, or into a vehicle: dropped.
        if e || settings.weapon != Weapon::Empty || player.seat.is_some() || player.mode == MoveMode::Noclip || down {
            let vel = player.vel;
            let hands = &mut *hands;
            let keep = settings.weapon;
            let_go(hands, &mut settings, &mut props, &bodies, &mut creatures, vel);
            if keep != Weapon::Empty {
                settings.weapon = keep;
            }
            hands.took_e = e;
            sfx.play(Sound::GravityDrop);
        }
        return;
    }
    if player.seat.is_some() || player.mode == MoveMode::Noclip || player.free.is_some() || down {
        return;
    }
    let Some((lifted, body, mass)) = within_reach(&mut world, &player, &props, &bodies, &creatures) else { return };
    let name = match lifted {
        Lifted::Creature(e) if creatures.get(e).is_ok_and(|(_, c)| c.brain.species == Species::Bomber) => "bomber",
        Lifted::Creature(_) => "turtle",
        Lifted::Prop(e) => bodies.get(e).map_or("thing", |p| if p.stuff == crate::physics::Stuff::Crate { "crate" } else { "thing" }),
    };
    let heavy = mass > LIFT;
    hands.offer = Some((name, mass, heavy));
    if !e {
        return;
    }
    hands.took_e = true;
    if heavy {
        return;
    }
    hands.held = Some(lifted);
    hands.stowed = settings.weapon;
    hands.armed = false;
    settings.weapon = Weapon::Empty;
    let rot = match (lifted, body) {
        (_, Some(b)) => props.physics.pose(b).map_or(Quat::IDENTITY, |p| p.1),
        (Lifted::Creature(e), None) => creatures.get(e).map_or(Quat::IDENTITY, |(_, c)| c.brain.body.frame.turned(c.brain.body.yaw)),
        _ => Quat::IDENTITY,
    };
    hands.turn = facing(&player).inverse() * rot;
    if let Lifted::Creature(e) = lifted
        && let Ok((_, mut c)) = creatures.get_mut(e)
    {
        c.brain.carried = Some(Who::Player);
    }
    sfx.play(Sound::GravityGrab);
}

/// Where a creature `size` across that's carried has its model's middle:
/// on the crosshair, in front, short of any wall in the way.
fn on_sight(world: &mut CollisionWorld, player: &Player, size: f32) -> Vec3 {
    let (eye, dir) = player.sight();
    let eye = if player.third_person { player.eye() } else { eye };
    let reach = 0.75 + size * 0.5;
    let room = world.raycast_static(eye, eye + dir * (reach + size * 0.5)).map_or(reach, |(t, _)| (t * (reach + size * 0.5) - size * 0.5).max(0.3));
    eye + dir * room.min(reach)
}

/// What's carried follows the view; left click throws it.
#[allow(clippy::too_many_arguments)]
fn carry(
    mouse: Res<ButtonInput<MouseButton>>,
    game: Res<GameState>,
    mut settings: ResMut<PlayerSettings>,
    mut player: ResMut<Player>,
    mut hands: ResMut<Hands>,
    mut world: ResMut<CollisionWorld>,
    mut props: ResMut<Props>,
    bodies: Query<&Prop>,
    mut creatures: Query<(Entity, &mut Creature)>,
    mut sfx: ResMut<Sfx>,
) {
    let Some(lifted) = hands.held else { return };
    if !game.playing() {
        hands.armed = false;
        return;
    }
    let (_, dir) = player.sight();
    let aiming = game.aiming();
    let click = mouse.pressed(MouseButton::Left);
    let throw = aiming && click && hands.armed;
    hands.armed |= aiming && !click;
    let facing = facing(&player) * hands.turn;
    let vel = player.vel;
    match lifted {
        Lifted::Prop(e) => {
            let Ok(prop) = bodies.get(e) else {
                hands.held = None;
                settings.weapon = hands.stowed;
                return;
            };
            let (size, body) = (prop.shape.size(), prop.body);
            let target = hold_point(&mut world, &player, size);
            let underfoot = player.ground_body.is_some() && player.ground_body == props.index(e);
            let Some(b) = props.physics.world.bodies.get_mut(body) else { return };
            let (pos, rot, mass) = (b.translation(), *b.rotation(), b.mass());
            let heft = (LIFT * 0.5 / mass.max(LIFT * 0.5)).sqrt();
            if throw {
                let hands = &mut *hands;
                let_go(hands, &mut settings, &mut props, &bodies, &mut creatures, dir * (THROW * heft) + vel);
                player.aim_hold = AIM_HOLD;
                sfx.play(Sound::GravityPunt);
            } else if pos.distance(target) > LET_GO || underfoot {
                let hands = &mut *hands;
                let_go(hands, &mut settings, &mut props, &bodies, &mut creatures, vel);
                sfx.play(Sound::GravityDrop);
            } else {
                b.set_gravity_scale(0.0, true);
                b.set_linvel(((target - pos) * PULL).clamp_length_max(CARRY) + vel, true);
                b.set_angvel(crate::gravity::turn_to(rot, facing), true);
            }
        }
        Lifted::Creature(e) => {
            let alive = creatures.get(e).is_ok_and(|(_, c)| c.brain.alive());
            if !alive || throw {
                let hands = &mut *hands;
                let_go(hands, &mut settings, &mut props, &bodies, &mut creatures, if throw { dir * THROW + vel + player.up() * 2.0 } else { vel });
                if throw {
                    player.aim_hold = AIM_HOLD;
                    sfx.play(Sound::GravityPunt);
                }
                return;
            }
            if let Ok((_, mut c)) = creatures.get_mut(e) {
                let b = &mut c.brain;
                // Its model's middle on the crosshair; a turtle tucked in
                // its shell while it's carried.
                let target = on_sight(&mut world, &player, b.species.size()) - b.body.up() * b.species.lift();
                if b.species == Species::Turtle {
                    b.act = Act::Shell(1.5);
                }
                b.carried = Some(Who::Player);
                b.body.pos = target;
                b.body.vel = vel;
                // (Its heading in its own frame, turned as it's held.)
                b.body.yaw = match b.body.frame.level() && player.view_frame().level() {
                    true => player.yaw + hands.turn.to_euler(EulerRot::YXZ).0,
                    false => b.body.frame.yaw(facing * Vec3::NEG_Z),
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lying_limp_the_hands_let_go_and_take_nothing_up() {
        use bevy::ecs::system::RunSystemOnce;
        let mut w = World::new();
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyE);
        w.insert_resource(keys);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings { weapon: Weapon::Empty, ..default() });
        let mut player = Player::default();
        (player.pos, player.mode, player.limp) = (Vec3::new(0.0, 0.85, 3.0), MoveMode::Walk, true);
        w.insert_resource(player);
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        w.insert_resource(CollisionWorld::new(vec![[at(-50.0, -50.0), at(50.0, 50.0), at(50.0, -50.0)]], 2.0));
        w.insert_resource(Props::default());
        w.insert_resource(Sfx::default());
        // Carrying something (the pistol put away for it), knocked limp:
        // it's let go of, and the pistol's back (to be put away with the
        // rest: see `crate::models`).
        let thing = w.spawn_empty().id();
        w.insert_resource(Hands { held: Some(Lifted::Prop(thing)), stowed: Weapon::Gun, ..default() });
        w.run_system_once(grab).unwrap();
        assert!(w.resource::<Hands>().held.is_none() && w.resource::<PlayerSettings>().weapon == Weapon::Gun);
        // And nothing's offered to pick up, nor E taken for it.
        w.run_system_once(grab).unwrap();
        let hands = w.resource::<Hands>();
        assert!(hands.held.is_none() && hands.offer.is_none() && !hands.took_e);
        // Dead, likewise.
        let mut p = w.resource_mut::<Player>();
        (p.limp, p.dead) = (false, true);
        w.resource_mut::<Hands>().held = Some(Lifted::Prop(thing));
        w.run_system_once(grab).unwrap();
        assert!(w.resource::<Hands>().held.is_none());
    }

    #[test]
    fn carried_things_are_held_in_front_and_short_of_walls() {
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let (a, b, c, d) = (at(-50.0, -50.0), at(50.0, -50.0), at(50.0, 50.0), at(-50.0, 50.0));
        // A wall across z = -2.
        let w = |x: f32, y: f32| Vec3::new(x, y, -2.0);
        let mut world = CollisionWorld::new(vec![[a, c, b], [a, d, c], [w(-9.0, 0.0), w(9.0, 0.0), w(9.0, 4.0)], [w(-9.0, 0.0), w(9.0, 4.0), w(-9.0, 4.0)]], 2.0);
        let mut p = Player::default();
        (p.pos, p.mode) = (Vec3::new(0.0, 0.85, 3.0), MoveMode::Walk);
        // In the open: in front of the chest, nearer for small things.
        let near = hold_point(&mut world, &p, 0.4);
        let far = hold_point(&mut world, &p, 1.0);
        assert!(near.z < 3.0 && near.z > 1.5 && far.z < near.z && (near.y - (p.eye().y - 0.25)).abs() < 1e-4, "{near} {far}");
        // Against the wall: this side of it.
        p.pos.z = -1.4;
        let held = hold_point(&mut world, &p, 0.6);
        assert!(held.z > -2.0 + 0.25, "{held}");
        // A creature carried: its middle on the crosshair, short of the wall.
        p.pos.z = 3.0;
        p.pitch = -0.3;
        let (eye, dir) = p.sight();
        let on = on_sight(&mut world, &p, 0.8);
        assert!((on - eye).cross(dir).length() < 1e-3 && (on - eye).dot(dir) > 0.5, "{on}");
        p.pos.z = -1.2;
        assert!(on_sight(&mut world, &p, 0.8).z > -2.0 + 0.3);
    }
}
