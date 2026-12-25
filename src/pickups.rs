//! Boxes of ammunition and of health, lying about the world: so many
//! scattered through a new one (a setting), and more dropped by enemies as
//! they die (what they carried, if they were armed). Walking over one picks
//! it up, if there's room for what's in it; those there's no room for stay.
//! Weapons too, from the spawn menu: one not carried yet is added to those
//! that are (at the end of the list, if there's room: [`crate::CARRY`]),
//! and comes to hand, with a box of what it shoots. Y drops the weapon in
//! hand on the floor ahead ([`drop_weapon`]): picked up again, it brings no
//! ammunition with it, and not until you've stepped away from it once.
//!
//! Each floats over the floor it's put on, bobbing and turning to the view,
//! along the way up there: on a world of planetoids, out from the ground on
//! any side of one.

use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::prelude::*;

use crate::input::{Action, Keys};
use crate::combat::{Ammo, Arsenal, Combat, Weapon, WeaponSet};
use crate::enemies::{Creature, CreatureRng, Species};
use crate::facing::{self, FacingLook, Way};
use crate::maze::Rng;
use crate::collision::CollisionWorld;
use crate::player::{EYE, HALF, MoveMode, Player, RADIUS};
use crate::procedural::pull::Frame;
use crate::sfx::{Sfx, Sound};
use crate::{CurrentWorld, GameState, MainCamera, MazeEntity, PlayerSettings};

/// How near the player's middle has to come to pick one up (m): on foot,
/// and in a vehicle.
const NEAR: (f32, f32) = (1.3, 2.6);
/// How much health a box of it gives.
pub const HEALTH: f32 = 25.0;
/// How often an enemy drops something as it dies.
const DROPS: f32 = 0.4;
/// Dropped boxes kept; more and the oldest go.
const DROPPED: usize = 40;
/// How big a box's picture is (m), and a weapon's; how high above the
/// floor they float.
const SIZE: f32 = 0.55;
const WEAPON_SIZE: f32 = 0.8;
pub const FLOAT: f32 = 0.5;

/// What's in a box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loot {
    Ammo(Ammo),
    Health,
    /// One of the weapons (not empty hands).
    Weapon(Weapon),
}

impl Loot {
    pub const ALL: [Loot; 7] = [
        Loot::Ammo(Ammo::Bullets),
        Loot::Ammo(Ammo::Shells),
        Loot::Ammo(Ammo::Cells),
        Loot::Ammo(Ammo::Rockets),
        Loot::Ammo(Ammo::Grenades),
        Loot::Ammo(Ammo::Charges),
        Loot::Health,
    ];

    /// All of them: the boxes, then the weapons.
    pub const EVERY: [Loot; 22] = [
        Loot::Ammo(Ammo::Bullets),
        Loot::Ammo(Ammo::Shells),
        Loot::Ammo(Ammo::Cells),
        Loot::Ammo(Ammo::Rockets),
        Loot::Ammo(Ammo::Grenades),
        Loot::Ammo(Ammo::Charges),
        Loot::Health,
        Loot::Weapon(Weapon::Gun),
        Loot::Weapon(Weapon::Javelin),
        Loot::Weapon(Weapon::Energy),
        Loot::Weapon(Weapon::Shotgun),
        Loot::Weapon(Weapon::Smg),
        Loot::Weapon(Weapon::Rail),
        Loot::Weapon(Weapon::Rocket),
        Loot::Weapon(Weapon::Grenade),
        Loot::Weapon(Weapon::Gravity),
        Loot::Weapon(Weapon::Sword),
        Loot::Weapon(Weapon::Bow),
        Loot::Weapon(Weapon::Hammer),
        Loot::Weapon(Weapon::Chain),
        Loot::Weapon(Weapon::Charges),
        Loot::Weapon(Weapon::Spawner),
    ];

    /// Where it is in [`Loot::EVERY`].
    pub fn index(self) -> usize {
        match self {
            Loot::Ammo(a) => a as usize,
            Loot::Health => Ammo::ALL.len(),
            Loot::Weapon(w) => Ammo::ALL.len() + (w as usize).max(1),
        }
    }

    /// Its picture, in `assets/pickups`.
    pub fn file(self) -> &'static str {
        match self {
            Loot::Ammo(a) => a.name(),
            Loot::Health => "health",
            Loot::Weapon(w) => match w {
                Weapon::Empty | Weapon::Gun => "pistol",
                Weapon::Javelin => "javelin",
                Weapon::Energy => "energy",
                Weapon::Shotgun => "shotgun",
                Weapon::Smg => "machine_gun",
                Weapon::Rail => "railgun",
                Weapon::Rocket => "rocket_launcher",
                Weapon::Grenade => "grenade_launcher",
                Weapon::Gravity => "gravity_gun",
                Weapon::Sword => "sword",
                Weapon::Bow => "bow",
                Weapon::Hammer => "hammer",
                Weapon::Chain => "chain_cannon",
                Weapon::Charges => "demolition_charge",
                Weapon::Spawner => "spawn_tool",
            },
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Loot::Ammo(Ammo::Bullets) => "Bullets",
            Loot::Ammo(Ammo::Shells) => "Shells",
            Loot::Ammo(Ammo::Cells) => "Cells",
            Loot::Ammo(Ammo::Rockets) => "Rockets",
            Loot::Ammo(Ammo::Grenades) => "Grenades",
            Loot::Ammo(Ammo::Charges) => "Charges",
            Loot::Health => "Health",
            Loot::Weapon(w) => w.short(),
        }
    }

    /// One at random: bullets and shells the likeliest.
    pub fn random(rng: &mut Rng) -> Loot {
        const WEIGHTS: [usize; 7] = [6, 4, 2, 2, 2, 2, 4];
        let mut k = rng.below(WEIGHTS.iter().sum());
        for (loot, w) in Loot::ALL.into_iter().zip(WEIGHTS) {
            if k < w {
                return loot;
            }
            k -= w;
        }
        Loot::Health
    }

    /// Take it, if there's room for any of it: what to say of it. A weapon
    /// not carried yet comes to hand, if there's room for it; with a box of
    /// what it shoots unless it's one the player dropped (`fresh` false).
    pub fn take(self, arsenal: &mut Arsenal, combat: &mut Combat, settings: &mut PlayerSettings, fresh: bool) -> Option<String> {
        self.take_up_to(arsenal, combat, settings, fresh, crate::CARRY)
    }

    /// As [`Loot::take`], carrying at most `most` weapons.
    pub fn take_up_to(self, arsenal: &mut Arsenal, combat: &mut Combat, settings: &mut PlayerSettings, fresh: bool, most: usize) -> Option<String> {
        match self {
            Loot::Ammo(ammo) => {
                let taken = arsenal.add(ammo, ammo.amounts().2);
                (taken > 0).then(|| format!("+{taken} {}", ammo.name()))
            }
            Loot::Weapon(weapon) => {
                let new = !settings.carries(weapon);
                if new && !settings.give_up_to(weapon, most) {
                    return None;
                }
                let taken = weapon.ammo().filter(|_| fresh).map_or(0, |ammo| arsenal.add(ammo, ammo.amounts().2));
                if new {
                    settings.weapon = weapon;
                    return Some(format!("+ {}", weapon.name()));
                }
                (taken > 0).then(|| format!("+{taken} {}", weapon.ammo().map_or("", Ammo::name)))
            }
            Loot::Health => {
                let to = (combat.health + HEALTH).min(settings.health);
                let gained = to - combat.health;
                (gained >= 1.0).then(|| {
                    combat.health = to;
                    format!("+{gained:.0} health")
                })
            }
        }
    }
}

/// A box lying about.
#[derive(Component)]
pub struct Pickup {
    pub loot: Loot,
    /// Where it floats, over the floor it was put on, along the way up
    /// there (found once it's in the world: till then, straight up); and
    /// for how long it has.
    at: Vec3,
    floor: Vec3,
    up: Option<Vec3>,
    age: f32,
    /// Dropped by an enemy (the oldest of those go when there are many).
    dropped: bool,
    /// Dropped by the player: gives no ammunition, and isn't taken until
    /// the player has been out of its reach once (`waiting` till then).
    own: bool,
    waiting: bool,
    /// Said why it can't be taken (too many weapons carried) since the
    /// player came within its reach.
    told: bool,
}

#[derive(Resource)]
pub struct PickupAssets {
    /// A box's, and a weapon's.
    quad: Handle<Mesh>,
    wide: Handle<Mesh>,
    /// Per [`Loot::EVERY`] (turning to face whoever sees it: see
    /// [`crate::facing`]).
    looks: [Handle<FacingLook>; Loot::EVERY.len()],
}

pub struct PickupPlugin;

impl Plugin for PickupPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load).add_systems(
            Update,
            (scatter.run_if(resource_exists_and_changed::<CurrentWorld>), drop_weapon, drops, collect).chain().after(WeaponSet),
        );
    }
}

fn load(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<FacingLook>>,
) {
    let looks = Loot::EVERY.map(|loot| {
        let nearest = |s: &mut ImageLoaderSettings| s.sampler = ImageSampler::nearest();
        let image: Handle<Image> = server.load_builder().with_settings(nearest).load(format!("pickups/{}.png", loot.file()));
        materials.add(facing::look(crate::textures::sprite_material(image, Color::WHITE)))
    });
    let (quad, wide) = (meshes.add(crate::textures::sprite_quad(SIZE)), meshes.add(crate::textures::sprite_quad(WEAPON_SIZE)));
    commands.insert_resource(PickupAssets { quad, wide, looks });
}

/// Put a box of `loot` floating over the floor at `floor` (along the way up
/// there, as [`collect`] finds it).
pub fn spawn(commands: &mut Commands, assets: &PickupAssets, loot: Loot, floor: Vec3, dropped: bool) -> Entity {
    let at = floor + Vec3::Y * FLOAT;
    let quad = if matches!(loot, Loot::Weapon(_)) { &assets.wide } else { &assets.quad };
    let look = (Mesh3d(quad.clone()), MeshMaterial3d(assets.looks[loot.index()].clone()), Way::Upright.tag());
    let pickup = Pickup { loot, at, floor, up: None, age: 0.0, dropped, own: false, waiting: false, told: false };
    commands.spawn((MazeEntity, look, Transform::from_translation(at), pickup)).id()
}

/// How far ahead a dropped weapon lands (m), from and to (nearer if a wall's
/// in the way).
const DROP_AHEAD: (f32, f32) = (1.5, 2.5);

/// Where a weapon dropped by someone with their eye at `eye`, facing
/// `ahead` (across the ground), lands: a way ahead (`ahead_by`), short of
/// any wall, on the floor there (or level with their feet if there's none:
/// `feet` is how high they are, along the way up at the eye).
pub fn drop_point(world: &mut CollisionWorld, eye: Vec3, ahead: Vec3, ahead_by: f32, feet: f32) -> Vec3 {
    let (up, level) = (world.pull.up(eye), world.pull.level());
    let from = if level { Vec3::new(eye.x, feet + 0.5, eye.z) } else { eye - up * (up.dot(eye) - feet - 0.5) };
    // (Short of a warp's end, too: what's straight on behind one isn't
    // what's there.)
    let to = from + ahead * ahead_by;
    let reach = world.ray(from, to).map(|hit| hit.t).or_else(|| world.warps.stop(from, to)).map_or(ahead_by, |t| (t * ahead_by - 0.4).max(0.0));
    let over = from + ahead * reach;
    let down = 4.0;
    let none = if level { Vec3::new(over.x, feet, over.z) } else { over - up * 0.5 };
    world.ray(over, over - up * down).map_or(none, |hit| over - up * (down * hit.t))
}

/// Y drops the weapon in hand (not empty hands, nor a javelin being ridden)
/// on the floor ahead; what's in hand goes to the one before it in the
/// list (or empty hands). What the gravity gun held, it puts down as it
/// goes ([`crate::gravity::wield`] sees it put away).
#[allow(clippy::too_many_arguments)]
pub fn drop_weapon(
    mut commands: Commands,
    keys: Keys,
    game: Res<GameState>,
    mut settings: ResMut<PlayerSettings>,
    player: Res<Player>,
    mut world: ResMut<CollisionWorld>,
    assets: Option<Res<PickupAssets>>,
    mut arsenal: ResMut<Arsenal>,
    mut rng: Local<Option<Rng>>,
) {
    let Some(assets) = assets else { return };
    if !keys.just_pressed(Action::Drop) || !game.aiming() || player.free.is_some() {
        return;
    }
    let weapon = settings.weapon;
    if weapon == Weapon::Empty || player.sling.is_some() {
        return;
    }
    let rng = rng.get_or_insert_with(|| Rng::new(0xD20F));
    let facing = if player.third_person { player.heading } else { player.yaw };
    let ahead = player.frame.facing(facing);
    // (How high the feet are along the way up there, as `drop_point` has it.)
    let up = world.pull.up(player.eye());
    let feet = up.dot(player.pos) - if player.mode == MoveMode::Walk { player.half() + RADIUS } else { EYE + HALF + RADIUS };
    let by = DROP_AHEAD.0 + (DROP_AHEAD.1 - DROP_AHEAD.0) * (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
    let floor = drop_point(&mut world, player.eye(), ahead, by, feet);
    settings.drop_weapon(weapon);
    let e = spawn(&mut commands, &assets, Loot::Weapon(weapon), floor, false);
    commands.entity(e).entry::<Pickup>().and_modify(|mut p| (p.own, p.waiting) = (true, true));
    arsenal.say(format!("Dropped the {}", weapon.name().to_lowercase()));
}

/// Boxes scattered through a newly generated world, anywhere but the start
/// (and out of doors).
fn scatter(mut commands: Commands, current: Res<CurrentWorld>, settings: Res<PlayerSettings>, assets: Res<PickupAssets>, rules: Option<Res<crate::modes::Match>>) {
    // (Not in a minigame: it's played with what it gives.)
    // (Nor in the tutorial.)
    if rules.is_some_and(|m| m.mode.minigame()) || current.tutorial().is_some() {
        return;
    }
    let mut rng = Rng::new(current.settings.seed ^ 0xB0C5_0A44);
    let start = current.start();
    let cells: Vec<u32> = current.outdoor_cells().into_iter().filter(|c| *c != start).collect();
    if cells.is_empty() {
        return;
    }
    for _ in 0..settings.pickups {
        let cell = cells[rng.below(cells.len())];
        let unit = |rng: &mut Rng| (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32 - 0.5;
        let aside = Vec3::new(unit(&mut rng), 0.0, unit(&mut rng)) * 1.2;
        // Where feet would be, standing there (the middle of a 3D maze's
        // cell), and a little aside across the ground.
        let eye = current.cell_eye(cell);
        let up = current.up(eye);
        let floor = eye - up * (HALF + RADIUS + crate::player::EYE);
        spawn(&mut commands, &assets, Loot::random(&mut rng), floor + Frame::upright(up).out(aside), false);
    }
}

/// What an enemy of `species`, carrying something that uses `ammo`, leaves
/// as it dies, if anything.
pub fn dropped(species: Species, ammo: Option<Ammo>, rng: &mut Rng) -> Option<Loot> {
    // A centipede comes apart into many: each piece seldom.
    let chance = if species == Species::Centipede { DROPS * 0.4 } else { DROPS };
    rng.chance(chance).then(|| ammo.map_or_else(|| Loot::random(rng), Loot::Ammo))
}

/// Enemies dying leave boxes behind, on the ground under them.
fn drops(
    mut commands: Commands,
    assets: Option<Res<PickupAssets>>,
    mut rng: ResMut<CreatureRng>,
    world: Res<CollisionWorld>,
    creatures: Query<(Entity, &Creature)>,
    boxes: Query<(Entity, &Pickup)>,
    mut seen: Local<Vec<Entity>>,
) {
    let Some(assets) = assets else { return };
    seen.retain(|e| creatures.get(*e).is_ok());
    for (entity, c) in &creatures {
        let b = &c.brain;
        if b.alive() || seen.contains(&entity) {
            continue;
        }
        seen.push(entity);
        if !b.side.against_player() || !b.species.fights() {
            continue;
        }
        if let Some(loot) = dropped(b.species, b.weapon.ammo(), &mut rng.0) {
            let up = world.pull.up(b.body.pos);
            let floor = b.body.pos - up * if b.body.mode == MoveMode::Walk { HALF + RADIUS } else { FLOAT };
            spawn(&mut commands, &assets, loot, floor, true);
        }
    }
    let mut old: Vec<(f32, Entity)> = boxes.iter().filter(|(_, p)| p.dropped).map(|(e, p)| (p.age, e)).collect();
    if old.len() > DROPPED {
        old.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, e) in &old[..old.len() - DROPPED] {
            commands.entity(*e).try_despawn();
        }
    }
}

/// Boxes bob and face the camera (turned about the way up where each is);
/// the player walking over one takes it.
#[allow(clippy::too_many_arguments)]
fn collect(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    mut settings: ResMut<PlayerSettings>,
    player: Res<Player>,
    world: Res<CollisionWorld>,
    mut arsenal: ResMut<Arsenal>,
    mut combat: ResMut<Combat>,
    mut sfx: ResMut<Sfx>,
    cameras: Query<&Transform, (With<MainCamera>, Without<Pickup>)>,
    mut boxes: Query<(Entity, &mut Pickup, &mut Transform)>,
) {
    // New ones: over their floor along the way up there.
    for (_, mut p, mut tf) in &mut boxes {
        if p.up.is_none() {
            let up = world.pull.up(p.floor);
            if !world.pull.level() {
                p.at = p.floor + up * FLOAT;
                tf.translation = p.at;
            }
            p.up = Some(up);
        }
    }
    if !game.playing() {
        return;
    }
    let dt = time.delta_secs();
    let camera = cameras.single().ok();
    let yaw = camera.map_or(0.0, |c| c.rotation.to_euler(EulerRot::YXZ).0);
    let near = if player.seat.is_some() { NEAR.1 } else { NEAR.0 };
    let reaching = player.mode != MoveMode::Noclip;
    for (entity, mut p, mut tf) in &mut boxes {
        p.age += dt;
        let up = p.up.unwrap_or(Vec3::Y);
        tf.translation = p.at + up * (0.1 * (2.4 * p.age).sin());
        tf.rotation = match world.pull.level() {
            true => Quat::from_rotation_y(yaw),
            // (Turned about its own up to face the way the view looks.)
            false => {
                let frame = Frame::upright(up);
                frame.turned(camera.map_or(0.0, |c| frame.yaw(c.rotation * Vec3::NEG_Z)))
            }
        };
        if !reaching || player.pos.distance(p.at) > near {
            (p.waiting, p.told) = (false, false);
            continue;
        }
        if p.waiting {
            continue;
        }
        // A new weapon with too many carried already: left lying (and said
        // so, once while the player's there).
        if let Loot::Weapon(w) = p.loot
            && !settings.carries(w)
            && settings.carried.len() >= crate::CARRY
        {
            if !p.told {
                p.told = true;
                arsenal.say(format!("Carrying {}: Y drops one", crate::CARRY));
            }
            continue;
        }
        if let Some(said) = p.loot.take(&mut arsenal, &mut combat, &mut settings, !p.own) {
            arsenal.say(said);
            let sound = match p.loot {
                Loot::Health => Sound::PickupHealth,
                Loot::Weapon(_) => Sound::Switch,
                Loot::Ammo(_) => Sound::PickupAmmo,
            };
            sfx.play(sound);
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_stands_upright_turned_to_face_whoever_sees_it() {
        let mut w = World::new();
        let assets = PickupAssets { quad: default(), wide: default(), looks: std::array::from_fn(|_| default()) };
        let e = spawn(&mut w.commands(), &assets, Loot::Health, Vec3::ZERO, false);
        w.flush();
        assert_eq!(w.get::<bevy::mesh::MeshTag>(e), Some(&Way::Upright.tag()));
    }

    #[test]
    fn boxes_are_taken_only_when_theres_room() {
        let (mut arsenal, mut combat) = (Arsenal::default(), Combat::default());
        let mut settings = PlayerSettings { health: 100.0, ..default() };
        let s = &mut settings;
        // Health: none when it's full; up to full when it isn't.
        assert_eq!(Loot::Health.take(&mut arsenal, &mut combat, s, true), None);
        combat.health = 90.0;
        assert_eq!(Loot::Health.take(&mut arsenal, &mut combat, s, true).as_deref(), Some("+10 health"));
        combat.health = 20.0;
        assert_eq!(Loot::Health.take(&mut arsenal, &mut combat, s, true).as_deref(), Some("+25 health"));
        assert_eq!(combat.health, 45.0);
        // Ammunition: a boxful, or what there's room for, or none.
        let shells = Loot::Ammo(Ammo::Shells);
        assert_eq!(shells.take(&mut arsenal, &mut combat, s, true).as_deref(), Some("+8 shells"));
        arsenal.ammo[Ammo::Shells as usize] = Ammo::Shells.amounts().1 - 3;
        assert_eq!(shells.take(&mut arsenal, &mut combat, s, true).as_deref(), Some("+3 shells"));
        assert_eq!(shells.take(&mut arsenal, &mut combat, s, true), None);
        // A weapon not carried: carried from then on, and in hand.
        let rockets = Loot::Weapon(Weapon::Rocket);
        assert!(!s.carries(Weapon::Rocket));
        assert_eq!(rockets.take(&mut arsenal, &mut combat, s, true).as_deref(), Some("+ Rocket launcher"));
        assert!(s.carries(Weapon::Rocket) && s.weapon == Weapon::Rocket);
        // Another: what it shoots, while there's room for it.
        assert_eq!(rockets.take(&mut arsenal, &mut combat, s, true).as_deref(), Some("+4 rockets"));
        arsenal.ammo[Ammo::Rockets as usize] = Ammo::Rockets.amounts().1;
        assert_eq!(rockets.take(&mut arsenal, &mut combat, s, true), None);
        // One that shoots nothing, carried: stays where it is.
        assert_eq!(Loot::Weapon(Weapon::Gravity).take(&mut arsenal, &mut combat, s, true), None);
    }

    #[test]
    fn weapons_are_carried_in_the_order_picked_up_up_to_a_limit() {
        let (mut arsenal, mut combat) = (Arsenal::default(), Combat::default());
        let mut s = PlayerSettings::default();
        // (The spawn tool, carried from the start too, put by.)
        assert_eq!(s.carried, [Weapon::Gun, Weapon::Gravity, Weapon::Spawner]);
        s.carried.truncate(2);
        // Each new one goes on the end, and comes to hand.
        for w in [Weapon::Hammer, Weapon::Javelin] {
            assert!(Loot::Weapon(w).take_up_to(&mut arsenal, &mut combat, &mut s, true, 4).is_some());
            assert_eq!(s.weapon, w);
        }
        assert_eq!(s.carried, [Weapon::Gun, Weapon::Gravity, Weapon::Hammer, Weapon::Javelin]);
        // At the limit, another is left lying (nothing changes); one already
        // carried still gives what it shoots.
        let bullets = arsenal.ammo[Ammo::Bullets as usize];
        assert_eq!(Loot::Weapon(Weapon::Rocket).take_up_to(&mut arsenal, &mut combat, &mut s, true, 4), None);
        assert!(!s.carries(Weapon::Rocket) && s.carried.len() == 4 && s.weapon == Weapon::Javelin);
        assert!(Loot::Weapon(Weapon::Gun).take_up_to(&mut arsenal, &mut combat, &mut s, true, 4).is_some());
        assert_eq!(arsenal.ammo[Ammo::Bullets as usize], bullets + Ammo::Bullets.amounts().2);
        assert!(!s.give_up_to(Weapon::Bow, 4) && s.give_up_to(Weapon::Gun, 4));
        // Dropping one: gone from the list, and the hand goes to the one
        // before it (empty hands, from the first).
        s.weapon = Weapon::Hammer;
        assert!(s.drop_weapon(Weapon::Hammer) && !s.drop_weapon(Weapon::Hammer));
        assert_eq!((s.carried.clone(), s.weapon), (vec![Weapon::Gun, Weapon::Gravity, Weapon::Javelin], Weapon::Gravity));
        s.weapon = Weapon::Gun;
        assert!(s.drop_weapon(Weapon::Gun));
        assert_eq!(s.weapon, Weapon::Empty);
        // Dropped, then taken again: back on the end, with nothing to shoot
        // in it; a fresh one brings a box of what it shoots.
        let shells = arsenal.ammo[Ammo::Shells as usize];
        assert!(Loot::Weapon(Weapon::Shotgun).take(&mut arsenal, &mut combat, &mut s, true).is_some());
        assert_eq!(arsenal.ammo[Ammo::Shells as usize], shells + Ammo::Shells.amounts().2);
        assert!(s.drop_weapon(Weapon::Shotgun));
        assert!(Loot::Weapon(Weapon::Shotgun).take(&mut arsenal, &mut combat, &mut s, false).is_some());
        assert_eq!(arsenal.ammo[Ammo::Shells as usize], shells + Ammo::Shells.amounts().2);
        assert_eq!(s.carried.last(), Some(&Weapon::Shotgun));
        // Fifteen at most: every weapon there is.
        assert_eq!(crate::CARRY, Weapon::ALL.len() - 1);
    }

    #[test]
    fn dropped_weapons_land_ahead_short_of_walls() {
        // A floor at y = 0 and a wall across z = -2 (facing +z).
        let tris = vec![
            [Vec3::new(-9.0, 0.0, -9.0), Vec3::new(-9.0, 0.0, 9.0), Vec3::new(9.0, 0.0, 9.0)],
            [Vec3::new(-9.0, 0.0, -9.0), Vec3::new(9.0, 0.0, 9.0), Vec3::new(9.0, 0.0, -9.0)],
            [Vec3::new(-9.0, 0.0, -2.0), Vec3::new(9.0, 0.0, -2.0), Vec3::new(9.0, 3.0, -2.0)],
            [Vec3::new(-9.0, 0.0, -2.0), Vec3::new(9.0, 3.0, -2.0), Vec3::new(-9.0, 3.0, -2.0)],
        ];
        let mut world = CollisionWorld::new(tris, 1.0);
        let eye = Vec3::new(0.0, 1.7, 0.0);
        // Away from the wall: as far ahead as asked, on the floor.
        let at = drop_point(&mut world, eye, Vec3::Z, 2.0, 0.0);
        assert!(at.distance(Vec3::new(0.0, 0.0, 2.0)) < 1e-3, "{at}");
        // Towards it: short of it.
        let at = drop_point(&mut world, eye, Vec3::NEG_Z, 2.5, 0.0);
        assert!(at.z > -2.0 + 0.3 && at.z < -1.0 && at.y.abs() < 1e-3, "{at}");
    }

    #[test]
    fn dropped_weapons_land_on_the_ground_ahead_on_any_side_of_a_planetoid() {
        // Stood on the side of a ball 10 m round, and on its underside (the
        // feet 10 m up from its middle, either way): ahead, across the
        // ground there, and on it.
        let mut world = crate::effects::ball_world(10.0, None);
        for (eye, ahead) in [(Vec3::new(11.6, 0.0, 0.0), Vec3::Z), (Vec3::new(0.0, -11.6, 0.0), Vec3::X)] {
            let at = drop_point(&mut world, eye, ahead, 2.0, 10.0);
            assert!((at.length() - 10.0).abs() < 0.05 && (at.dot(ahead) - 2.0).abs() < 0.1, "dropped from {eye} onto {at}");
        }
    }

    /// What [`collect`] needs, with boxes of health over `world` at `floors`.
    fn collecting(world: CollisionWorld, floors: &[Vec3]) -> World {
        use bevy::ecs::system::RunSystemOnce;
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings::default());
        let mut player = Player::default();
        player.pos = Vec3::new(0.0, 500.0, 0.0);
        w.insert_resource(player);
        w.insert_resource(world);
        w.insert_resource(Arsenal::default());
        w.insert_resource(Combat::default());
        w.insert_resource(Sfx::default());
        let floors = floors.to_vec();
        w.run_system_once(move |mut commands: Commands| {
            let assets = PickupAssets { quad: default(), wide: default(), looks: std::array::from_fn(|_| default()) };
            for floor in &floors {
                spawn(&mut commands, &assets, Loot::Health, *floor, false);
            }
        })
        .unwrap();
        w
    }

    #[test]
    fn boxes_float_over_the_ground_on_any_side_of_a_planetoid() {
        use bevy::ecs::system::RunSystemOnce;
        // On a ball's side, under it and on its top: each over the ground
        // there along the way up, bobbing along it, upright on it.
        let floors = [Vec3::new(10.0, 0.0, 0.0), Vec3::new(0.0, -10.0, 0.0), Vec3::new(0.0, 6.0, 8.0)];
        let mut w = collecting(crate::effects::ball_world(10.0, None), &floors);
        for _ in 0..40 {
            w.run_system_once(collect).unwrap();
            for (p, tf) in w.query::<(&Pickup, &Transform)>().iter(&w) {
                let up = p.floor.normalize();
                let over = tf.translation - p.floor;
                assert!((over.dot(up) - FLOAT).abs() <= 0.1001 && over.reject_from(up).length() < 1e-4, "over {} at {}", p.floor, tf.translation);
                assert!((tf.rotation * Vec3::Y).distance(up) < 1e-4, "over {}: upright along {}", p.floor, tf.rotation * Vec3::Y);
            }
        }
        // Over level ground, as they always were: straight up, turned to
        // the view about the world's y.
        let floor = vec![[Vec3::new(-9.0, 0.0, -9.0), Vec3::new(-9.0, 0.0, 9.0), Vec3::new(9.0, 0.0, 9.0)]];
        let mut w = collecting(CollisionWorld::new(floor, 1.0), &[Vec3::new(-3.0, 0.0, 4.0)]);
        for _ in 0..40 {
            w.run_system_once(collect).unwrap();
            let (p, tf) = w.query::<(&Pickup, &Transform)>().single(&w).unwrap();
            assert_eq!(tf.translation, Vec3::new(-3.0, 0.0, 4.0) + Vec3::Y * FLOAT + Vec3::Y * (0.1 * (2.4 * p.age).sin()));
            assert_eq!(tf.rotation, Quat::from_rotation_y(0.0));
        }
    }

    #[test]
    fn every_kind_of_box_turns_up_and_has_its_picture() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/pickups");
        let mut rng = Rng::new(5);
        let mut counts = [0; 7];
        for _ in 0..600 {
            counts[Loot::random(&mut rng).index()] += 1;
        }
        for (loot, n) in Loot::ALL.into_iter().zip(counts) {
            assert!(n > 20, "{loot:?} only {n} times in 600");
        }
        for (k, loot) in Loot::EVERY.into_iter().enumerate() {
            assert_eq!(loot.index(), k);
            assert!(dir.join(format!("{}.png", loot.file())).is_file(), "no picture of {loot:?}");
        }
        assert!(Weapon::ALL.into_iter().skip(1).all(|w| Loot::EVERY.contains(&Loot::Weapon(w))));
        assert!(counts[0] > counts[2] && counts[1] > counts[3]);
        // Armed enemies drop what they shoot; the rest, anything; not always.
        let mut some = 0;
        for _ in 0..200 {
            if let Some(loot) = dropped(Species::Walker, Some(Ammo::Rockets), &mut rng) {
                assert_eq!(loot, Loot::Ammo(Ammo::Rockets));
                some += 1;
            }
        }
        assert!((50..110).contains(&some), "{some} drops in 200");
        let pieces = (0..400).filter(|_| dropped(Species::Centipede, None, &mut rng).is_some()).count();
        assert!((35..100).contains(&pieces), "{pieces} drops from 400 pieces of centipede");
    }
}
