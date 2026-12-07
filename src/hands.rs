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
//! get in. Held out into a warp, what's carried hangs out of the other end,
//! where in front really is (and it's let go of by how far it is from that
//! on its own side: see [`crate::gravity::Aimed::nearest`]); thrown or put
//! down from there, it goes on out of it as it would there. Warps' ends
//! aren't picked up by hand.

use bevy::prelude::*;

use crate::input::{Action, Keys};
use rapier3d::prelude::RigidBodyHandle;

use crate::collision::CollisionWorld;
use crate::combat::{Weapon, WeaponSet};
use crate::enemies::{Act, Creature, CreatureSet, Hitbox, Side, Species, Who, first_hit};
use crate::gravity::{Aimed, along_sight, dir_in, rot_in};
use crate::player::{AIM_HOLD, MoveMode, Player, PlayerSet};
use crate::procedural::warp::Map;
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
    /// From the player's side of the warps in front to the side what's
    /// carried is on (held out into one, it's out of the other end): let go
    /// of, it goes as the player's going would there.
    space: Map,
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

/// Where something `size` across is held: in front of the chest (on through
/// a warp there, if that's where in front is), short of any wall in the way.
fn hold_point(world: &mut CollisionWorld, player: &Player, size: f32) -> Aimed {
    // (Not right down at the feet, nor overhead: by the view's own up.)
    let eye = player.sight().0;
    let frame = player.view_frame();
    let dir = frame.look(player.yaw, player.pitch.clamp(-0.8, 0.9)) * Vec3::NEG_Z;
    let from = eye - frame.up() * 0.25;
    let reach = 0.7 + size * 0.6;
    along_sight(world, from, dir, reach, reach + size * 0.5, size * 0.5, 0.2)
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
    // (Short of a warp's end, too: what's straight on behind one isn't
    // what's seen there.)
    let near = wall.map(|w| w.t).or_else(|| world.warps.stop(eye, eye + dir * REACH)).map_or(REACH, |t| t * REACH);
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
    keys: Keys,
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
    let e = keys.just_pressed(Action::Use);
    // (Lying limp, or dead, the hands hold nothing and take nothing up.)
    let down = player.limp || player.dead;
    if hands.held.is_some() {
        // Another weapon taken up, or into a vehicle: dropped.
        if e || settings.weapon != Weapon::Empty || player.seat.is_some() || player.mode == MoveMode::Noclip || down {
            let vel = dir_in(&hands.space, player.vel);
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
    // (Nor driving a creature: the crosshair's line is the view's over that
    // one's head then, however far off the hands are.)
    if player.seat.is_some() || player.mode == MoveMode::Noclip || player.free.is_some() || player.puppet || down {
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
    (hands.armed, hands.space) = (false, Map::SAME);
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
/// on the crosshair, in front (on through a warp there), short of any wall
/// in the way.
fn on_sight(world: &mut CollisionWorld, player: &Player, size: f32) -> Aimed {
    let (eye, dir) = player.sight();
    let eye = if player.third_person { player.eye() } else { eye };
    let reach = 0.75 + size * 0.5;
    along_sight(world, eye, dir, reach, reach + size * 0.5, size * 0.5, 0.3)
}

/// What's carried follows the view; left click throws it.
#[allow(clippy::too_many_arguments)]
fn carry(
    keys: Keys,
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
    let click = keys.pressed(Action::Fire);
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
            let aimed = hold_point(&mut world, &player, size);
            let underfoot = player.ground_body.is_some() && player.ground_body == props.index(e);
            let Some(b) = props.physics.world.bodies.get_mut(body) else { return };
            let (pos, rot, mass) = (b.translation(), *b.rotation(), b.mass());
            // (From its own side of a warp in front: it goes through when its
            // own middle does.)
            let (target, behind, side) = aimed.nearest(pos);
            let space = aimed.space(side);
            hands.space = space;
            let heft = (LIFT * 0.5 / mass.max(LIFT * 0.5)).sqrt();
            if throw {
                let hands = &mut *hands;
                let_go(hands, &mut settings, &mut props, &bodies, &mut creatures, dir_in(&space, dir) * (THROW * heft) + dir_in(&space, vel));
                player.aim_hold = AIM_HOLD;
                sfx.play(Sound::GravityPunt);
            } else if behind > LET_GO || underfoot {
                let hands = &mut *hands;
                let_go(hands, &mut settings, &mut props, &bodies, &mut creatures, dir_in(&space, vel));
                sfx.play(Sound::GravityDrop);
            } else {
                b.set_gravity_scale(0.0, true);
                b.set_linvel(((target - pos) * PULL).clamp_length_max(CARRY) + dir_in(&space, vel), true);
                b.set_angvel(crate::gravity::turn_to(rot, rot_in(&space, facing)), true);
            }
        }
        Lifted::Creature(e) => {
            let (alive, size, middle) = creatures.get(e).map_or((false, 1.0, Vec3::ZERO), |(_, c)| {
                let b = &c.brain;
                (b.alive(), b.species.size(), b.body.pos + b.body.up() * b.species.lift())
            });
            // Its model's middle on the crosshair, from its own side of the
            // warps on the way (held out into one, it's out of the other
            // end): thrown or let go of, it goes as it would there.
            let aimed = on_sight(&mut world, &player, size);
            let (_, _, side) = aimed.nearest(middle);
            hands.space = aimed.space(side);
            if !alive || throw {
                let hands = &mut *hands;
                let going = dir_in(&hands.space, if throw { dir * THROW + vel + player.up() * 2.0 } else { vel });
                let_go(hands, &mut settings, &mut props, &bodies, &mut creatures, going);
                if throw {
                    player.aim_hold = AIM_HOLD;
                    sfx.play(Sound::GravityPunt);
                }
                return;
            }
            if let Ok((_, mut c)) = creatures.get_mut(e) {
                let b = &mut c.brain;
                // (Brought through a warp in front, or back: through it, as
                // a step would take it, turned as going through turns it and
                // what it keeps taken through too.)
                let space = aimed.map();
                if side != aimed.leg {
                    b.carried_through(&world.warps, aimed.space(side).inverse().then(space));
                    hands.space = space;
                }
                let target = aimed.at - b.body.up() * b.species.lift();
                // (A turtle's tucked in its shell while it's carried.)
                if b.species == Species::Turtle {
                    b.act = Act::Shell(1.5);
                }
                b.carried = Some(Who::Player);
                b.body.pos = target;
                b.body.vel = dir_in(&space, vel);
                // (Its heading in its own frame, turned as it's held.)
                b.body.yaw = match space.is_same() && b.body.frame.level() && player.view_frame().level() {
                    true => player.yaw + hands.turn.to_euler(EulerRot::YXZ).0,
                    false => b.body.frame.yaw(rot_in(&space, facing) * Vec3::NEG_Z),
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
    fn driving_a_creature_the_hands_take_nothing_up() {
        use bevy::ecs::system::RunSystemOnce;
        // Driving a creature (P), the crosshair's line is the view's over
        // that one's head: E took up whatever was within arm's length of it
        // there, a crate, a turtle, however far off the body left behind
        // stood; held out on that line, it came to the body the moment the
        // creature was let go of.
        for driving in [false, true] {
            let mut w = World::new();
            let mut keys = ButtonInput::<KeyCode>::default();
            keys.press(KeyCode::KeyE);
            w.insert_resource(keys);
            w.insert_resource(GameState { menu_open: false, ..default() });
            w.insert_resource(PlayerSettings { weapon: Weapon::Empty, ..default() });
            let mut player = Player::default();
            (player.pos, player.mode) = (Vec3::new(0.0, 0.85, 3.0), MoveMode::Walk);
            // (The view over the head of what's driven, 30 m from the body,
            // a turtle in front of it; not driving, in front of the eye.)
            let from = if driving { Vec3::new(30.0, 2.0, 3.0) } else { player.eye() };
            (player.puppet, player.pivot) = (driving, from);
            let ahead = player.sight().1;
            w.insert_resource(player);
            let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
            w.insert_resource(CollisionWorld::new(vec![[at(-50.0, -50.0), at(50.0, 50.0), at(50.0, -50.0)]], 2.0));
            w.insert_resource(Props::default());
            w.insert_resource(Sfx::default());
            w.init_resource::<Hands>();
            // (Its shell is 0.6 m under where its body's reckoned from.)
            let turtle = w.spawn(Creature::bare(crate::enemies::Brain::new(Species::Turtle, from + ahead * 1.2 + Vec3::Y * 0.6, 1.0, &mut crate::maze::Rng::new(1)))).id();
            w.run_system_once(grab).unwrap();
            let hands = w.resource::<Hands>();
            match driving {
                false => assert!(hands.held == Some(Lifted::Creature(turtle)) && hands.took_e, "in their own body: {:?}, {:?}", hands.held, hands.offer),
                true => assert!(hands.held.is_none() && hands.offer.is_none() && !hands.took_e, "driving: {:?}, {:?}", hands.held, hands.offer),
            }
        }
    }

    #[test]
    fn a_turtle_straight_on_behind_a_warps_end_is_not_taken_up_through_it() {
        use crate::procedural::warp::{Gate, Warps, facing};
        use bevy::ecs::system::RunSystemOnce;
        // What's within arm's length was found along the plain line from
        // the eye, which a warp's open end doesn't stop: with an end stood
        // in the open before the player and a turtle behind it, E took up
        // the turtle, unseen (what's seen there is what's beyond the other
        // end). With no warp there it's taken up, as ever.
        for warp in [false, true] {
            let mut w = World::new();
            let mut keys = ButtonInput::<KeyCode>::default();
            keys.press(KeyCode::KeyE);
            w.insert_resource(keys);
            w.insert_resource(GameState { menu_open: false, ..default() });
            w.insert_resource(PlayerSettings { weapon: Weapon::Empty, ..default() });
            let mut player = Player::default();
            (player.pos, player.mode) = (Vec3::new(0.0, 0.85, 3.0), MoveMode::Walk);
            let (eye, ahead) = player.sight();
            w.insert_resource(player);
            let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
            let mut world = CollisionWorld::new(vec![[at(-50.0, -50.0), at(50.0, 50.0), at(50.0, -50.0)]], 2.0);
            if warp {
                // (An end 0.6 m before the eye, facing it; the other 20 m
                // east.)
                let half = Vec2::new(0.7, 1.1);
                let (door, out) = (Gate::new(eye + ahead * 0.6, facing(-ahead, Vec3::Y, Vec3::NEG_Z), half), Gate::new(Vec3::new(20.0, 1.2, 0.0), facing(Vec3::X, Vec3::Y, Vec3::NEG_Z), half));
                world.warps = Warps::with_pairs(&[(door, out)]);
            }
            w.insert_resource(world);
            w.insert_resource(Props::default());
            w.insert_resource(Sfx::default());
            w.init_resource::<Hands>();
            // (Its shell is 0.6 m under where its body's reckoned from.)
            let turtle = w.spawn(Creature::bare(crate::enemies::Brain::new(Species::Turtle, eye + ahead * 1.2 + Vec3::Y * 0.6, 1.0, &mut crate::maze::Rng::new(1)))).id();
            w.run_system_once(grab).unwrap();
            let hands = w.resource::<Hands>();
            match warp {
                false => assert!(hands.held == Some(Lifted::Creature(turtle)) && hands.took_e, "nothing between: {:?}, {:?}", hands.held, hands.offer),
                true => assert!(hands.held.is_none() && hands.offer.is_none() && !hands.took_e, "behind a warp's end: {:?}, {:?}", hands.held, hands.offer),
            }
        }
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
        let near = hold_point(&mut world, &p, 0.4).at;
        let far = hold_point(&mut world, &p, 1.0).at;
        assert!(near.z < 3.0 && near.z > 1.5 && far.z < near.z && (near.y - (p.eye().y - 0.25)).abs() < 1e-4, "{near} {far}");
        // Against the wall: this side of it.
        p.pos.z = -1.4;
        let held = hold_point(&mut world, &p, 0.6).at;
        assert!(held.z > -2.0 + 0.25, "{held}");
        // A creature carried: its middle on the crosshair, short of the wall.
        p.pos.z = 3.0;
        p.pitch = -0.3;
        let (eye, dir) = p.sight();
        let on = on_sight(&mut world, &p, 0.8).at;
        assert!((on - eye).cross(dir).length() < 1e-3 && (on - eye).dot(dir) > 0.5, "{on}");
        p.pos.z = -1.2;
        assert!(on_sight(&mut world, &p, 0.8).at.z > -2.0 + 0.3);
    }

    #[test]
    fn carried_out_into_a_warp_things_hang_out_of_the_other_end() {
        use crate::procedural::warp::{Gate, Warps, facing};
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let mut world = CollisionWorld::new(vec![[at(-50.0, -50.0), at(50.0, 50.0), at(50.0, -50.0)], [at(-50.0, -50.0), at(-50.0, 50.0), at(50.0, 50.0)]], 2.0);
        let mut p = Player::default();
        (p.pos, p.mode) = (Vec3::new(0.0, 0.85, 3.0), MoveMode::Walk);
        // A doorway half a metre in front of the chest; its other end 20 m
        // east, facing east.
        let chest = p.eye().y - 0.25;
        let half = Vec2::new(0.7, 1.1);
        let (door, out) = (Gate::new(Vec3::new(0.0, chest, 2.5), facing(Vec3::Z, Vec3::Y, Vec3::NEG_Z), half), Gate::new(Vec3::new(20.0, 1.2, 0.0), facing(Vec3::X, Vec3::Y, Vec3::NEG_Z), half));
        world.warps = Warps::with_pairs(&[(door, out)]);
        // Something 0.4 m across is held 0.94 m out: 0.44 m out of the other
        // end, east of it; and what's still this side of the doorway is
        // brought to that point's image just beyond it, not 20 m off.
        let held = hold_point(&mut world, &p, 0.4);
        assert!(held.leg == 1 && held.at.distance(Vec3::new(20.44, 1.2, 0.0)) < 3e-3, "{held:?}");
        let (to, behind, side) = held.nearest(Vec3::new(0.0, chest, 2.6));
        assert!(side == 0 && to.z < 2.5 && behind < 0.6, "{to} {behind}");
        assert!(dir_in(&held.map(), Vec3::NEG_Z).distance(Vec3::X) < 1e-5);
        // A creature carried, likewise: on the crosshair, out of the other end.
        let on = on_sight(&mut world, &p, 0.8);
        assert!(on.leg == 1 && on.at.x > 20.0 && (on.at - out.pos).cross(Vec3::X).length() < 0.3, "{on:?}");
        // A crate carried, still just this side of the doorway while where
        // it's held is out of the other end: kept hold of, and brought on
        // into the doorway, not torn away towards the far end.
        use bevy::ecs::system::RunSystemOnce;
        use crate::physics::{Shape, Stuff};
        let mut w = World::new();
        w.init_resource::<ButtonInput<MouseButton>>();
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings { weapon: Weapon::Empty, ..default() });
        w.insert_resource(p);
        let mut props = Props::default();
        let body = props.physics.add(Shape::Box(Vec3::ONE), Stuff::Crate, Vec3::new(0.0, chest, 2.6), Quat::IDENTITY);
        w.insert_resource(props);
        w.insert_resource(world);
        w.insert_resource(Sfx::default());
        let thing = w.spawn(Prop { body, shape: Shape::Box(Vec3::ONE), stuff: Stuff::Crate, health: 100.0 }).id();
        w.insert_resource(Hands { held: Some(Lifted::Prop(thing)), stowed: Weapon::Gun, ..default() });
        w.run_system_once(carry).unwrap();
        let vel = w.resource::<Props>().physics.world.bodies[body].linvel();
        assert!(w.resource::<Hands>().held.is_some() && vel.z < -1.0 && vel.x.abs() < 0.1, "{vel}");
    }

    #[test]
    fn a_creature_held_out_of_a_warps_far_end_is_thrown_or_put_down_going_out_of_it() {
        use crate::enemies::Brain;
        use crate::procedural::warp::{Gate, Warps, facing};
        use bevy::ecs::system::RunSystemOnce;
        // A doorway half a metre in front of the chest; its other end 20 m
        // east, facing east. A turtle held up in front, this side of it.
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let mut world = CollisionWorld::new(vec![[at(-50.0, -50.0), at(50.0, 50.0), at(50.0, -50.0)], [at(-50.0, -50.0), at(-50.0, 50.0), at(50.0, 50.0)]], 2.0);
        let mut p = Player::default();
        (p.pos, p.mode) = (Vec3::new(0.0, 0.85, 3.0), MoveMode::Walk);
        let chest = p.eye().y - 0.25;
        let half = Vec2::new(0.7, 1.1);
        let (door, out) = (Gate::new(Vec3::new(0.0, chest, 2.5), facing(Vec3::Z, Vec3::Y, Vec3::NEG_Z), half), Gate::new(Vec3::new(20.0, 1.2, 0.0), facing(Vec3::X, Vec3::Y, Vec3::NEG_Z), half));
        world.warps = Warps::with_pairs(&[(door, out)]);
        let mut w = World::new();
        w.init_resource::<ButtonInput<MouseButton>>();
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings { weapon: Weapon::Empty, ..default() });
        w.insert_resource(world);
        w.insert_resource(Props::default());
        w.insert_resource(Sfx::default());
        let turtle = |w: &mut World| {
            let mut b = Brain::new(Species::Turtle, Vec3::new(0.0, 1.9, 2.7), 1.0, &mut crate::maze::Rng::new(1));
            (b.carried, b.cell) = (Some(Who::Player), Some(3));
            let e = w.spawn(Creature::bare(b)).id();
            w.insert_resource(Hands { held: Some(Lifted::Creature(e)), stowed: Weapon::Gun, armed: true, ..default() });
            e
        };
        fn brain(w: &World, e: Entity) -> &Brain {
            &w.get::<Creature>(e).unwrap().brain
        }
        // Held where the crosshair is, out of the far end: it's brought
        // through, out there, as if it had gone through (where it was in the
        // maze, say, worked out again there).
        p.vel = Vec3::new(0.0, 0.0, -3.0);
        w.insert_resource(p);
        let e = turtle(&mut w);
        w.run_system_once(carry).unwrap();
        let b = brain(&w, e);
        assert!(b.body.pos.x > 20.0 && b.carried.is_some() && (b.body.vel - Vec3::new(3.0, 0.0, 0.0)).length() < 1e-3, "at {}, going {}", b.body.pos, b.body.vel);
        assert!(b.cell.is_none() && b.body.frame.up().distance(Vec3::Y) < 1e-5);
        // Thrown, it goes on out of it, not back in: thrown as from that side.
        w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        w.run_system_once(carry).unwrap();
        let b = brain(&w, e);
        assert!(b.carried.is_none() && b.body.vel.x > THROW && b.body.vel.z.abs() < 0.5, "going {}", b.body.vel);
        // Put down (E), walking towards the doorway: going on out of it.
        w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
        let e = turtle(&mut w);
        w.run_system_once(carry).unwrap();
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyE);
        w.insert_resource(keys);
        w.run_system_once(grab).unwrap();
        let b = brain(&w, e);
        assert!(b.carried.is_none() && (b.body.vel - Vec3::new(3.0, 0.0, 0.0)).length() < 1e-3, "going {}", b.body.vel);
    }
}
