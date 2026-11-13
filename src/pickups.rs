//! Boxes of ammunition and of health, lying about the world: so many
//! scattered through a new one (a setting), and more dropped by enemies as
//! they die (what they carried, if they were armed). Walking over one picks
//! it up, if there's room for what's in it; those there's no room for stay.
//! Weapons too, from the spawn menu: one not carried yet is added to those
//! that are, and comes to hand, with a box of what it shoots.

use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::prelude::*;

use crate::combat::{Ammo, Arsenal, Combat, Weapon, WeaponSet};
use crate::enemies::{Creature, CreatureRng, Species};
use crate::maze::Rng;
use crate::player::{HALF, MoveMode, Player, RADIUS};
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
    pub const ALL: [Loot; 6] = [
        Loot::Ammo(Ammo::Bullets),
        Loot::Ammo(Ammo::Shells),
        Loot::Ammo(Ammo::Cells),
        Loot::Ammo(Ammo::Rockets),
        Loot::Ammo(Ammo::Grenades),
        Loot::Health,
    ];

    /// All of them: the boxes, then the weapons.
    pub const EVERY: [Loot; 18] = [
        Loot::Ammo(Ammo::Bullets),
        Loot::Ammo(Ammo::Shells),
        Loot::Ammo(Ammo::Cells),
        Loot::Ammo(Ammo::Rockets),
        Loot::Ammo(Ammo::Grenades),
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
    ];

    /// Where it is in [`Loot::EVERY`].
    pub fn index(self) -> usize {
        match self {
            Loot::Ammo(a) => a as usize,
            Loot::Health => 5,
            Loot::Weapon(w) => 5 + (w as usize).max(1),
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
            Loot::Health => "Health",
            Loot::Weapon(w) => w.short(),
        }
    }

    /// One at random: bullets and shells the likeliest.
    pub fn random(rng: &mut Rng) -> Loot {
        const WEIGHTS: [usize; 6] = [6, 4, 2, 2, 2, 4];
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
    /// not carried yet comes to hand.
    pub fn take(self, arsenal: &mut Arsenal, combat: &mut Combat, settings: &mut PlayerSettings) -> Option<String> {
        match self {
            Loot::Ammo(ammo) => {
                let taken = arsenal.add(ammo, ammo.amounts().2);
                (taken > 0).then(|| format!("+{taken} {}", ammo.name()))
            }
            Loot::Weapon(weapon) => {
                let new = !settings.carries(weapon);
                let taken = weapon.ammo().map_or(0, |ammo| arsenal.add(ammo, ammo.amounts().2));
                if new {
                    settings.carried[weapon as usize] = true;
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
    /// Where it floats, and for how long it has.
    at: Vec3,
    age: f32,
    /// Dropped by an enemy (the oldest of those go when there are many).
    dropped: bool,
}

#[derive(Resource)]
pub struct PickupAssets {
    /// A box's, and a weapon's.
    quad: Handle<Mesh>,
    wide: Handle<Mesh>,
    /// Per [`Loot::EVERY`].
    looks: [Handle<StandardMaterial>; Loot::EVERY.len()],
}

pub struct PickupPlugin;

impl Plugin for PickupPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load).add_systems(
            Update,
            (scatter.run_if(resource_exists_and_changed::<CurrentWorld>), drops, collect).chain().after(WeaponSet),
        );
    }
}

fn load(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let looks = Loot::EVERY.map(|loot| {
        let nearest = |s: &mut ImageLoaderSettings| s.sampler = ImageSampler::nearest();
        let image: Handle<Image> = server.load_builder().with_settings(nearest).load(format!("pickups/{}.png", loot.file()));
        materials.add(StandardMaterial {
            base_color_texture: Some(image),
            alpha_mode: AlphaMode::Mask(0.5),
            unlit: true,
            double_sided: true,
            cull_mode: None,
            ..default()
        })
    });
    let (quad, wide) = (meshes.add(Rectangle::new(SIZE, SIZE)), meshes.add(Rectangle::new(WEAPON_SIZE, WEAPON_SIZE)));
    commands.insert_resource(PickupAssets { quad, wide, looks });
}

/// Put a box of `loot` floating over the floor at `floor`.
pub fn spawn(commands: &mut Commands, assets: &PickupAssets, loot: Loot, floor: Vec3, dropped: bool) -> Entity {
    let at = floor + Vec3::Y * FLOAT;
    let quad = if matches!(loot, Loot::Weapon(_)) { &assets.wide } else { &assets.quad };
    let look = (Mesh3d(quad.clone()), MeshMaterial3d(assets.looks[loot.index()].clone()));
    commands.spawn((MazeEntity, look, Transform::from_translation(at), Pickup { loot, at, age: 0.0, dropped })).id()
}

/// Boxes scattered through a newly generated world, anywhere but the start.
fn scatter(mut commands: Commands, current: Res<CurrentWorld>, settings: Res<PlayerSettings>, assets: Res<PickupAssets>) {
    let mut rng = Rng::new(current.settings.seed ^ 0xB0C5_0A44);
    let start = current.start();
    let cells: Vec<u32> = (0..current.cell_count() as u32).filter(|c| *c != start).collect();
    if cells.is_empty() {
        return;
    }
    for _ in 0..settings.pickups {
        let cell = cells[rng.below(cells.len())];
        let unit = |rng: &mut Rng| (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32 - 0.5;
        let aside = Vec3::new(unit(&mut rng), 0.0, unit(&mut rng)) * 1.2;
        // Where feet would be, standing there (the middle of a 3D maze's cell).
        let floor = current.cell_eye(cell) - Vec3::Y * (HALF + RADIUS + crate::player::EYE);
        spawn(&mut commands, &assets, Loot::random(&mut rng), floor + aside, false);
    }
}

/// What an enemy of `species`, carrying something that uses `ammo`, leaves
/// as it dies, if anything.
pub fn dropped(species: Species, ammo: Option<Ammo>, rng: &mut Rng) -> Option<Loot> {
    // A centipede comes apart into many: each piece seldom.
    let chance = if species == Species::Centipede { DROPS * 0.4 } else { DROPS };
    rng.chance(chance).then(|| ammo.map_or_else(|| Loot::random(rng), Loot::Ammo))
}

/// Enemies dying leave boxes behind.
fn drops(
    mut commands: Commands,
    assets: Option<Res<PickupAssets>>,
    mut rng: ResMut<CreatureRng>,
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
            let floor = b.body.pos - Vec3::Y * if b.body.mode == MoveMode::Walk { HALF + RADIUS } else { FLOAT };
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

/// Boxes bob and face the camera; the player walking over one takes it.
#[allow(clippy::too_many_arguments)]
fn collect(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    mut settings: ResMut<PlayerSettings>,
    player: Res<Player>,
    mut arsenal: ResMut<Arsenal>,
    mut combat: ResMut<Combat>,
    mut sfx: ResMut<Sfx>,
    cameras: Query<&Transform, (With<MainCamera>, Without<Pickup>)>,
    mut boxes: Query<(Entity, &mut Pickup, &mut Transform)>,
) {
    if !game.playing() {
        return;
    }
    let dt = time.delta_secs();
    let yaw = cameras.single().map_or(0.0, |c| c.rotation.to_euler(EulerRot::YXZ).0);
    let near = if player.seat.is_some() { NEAR.1 } else { NEAR.0 };
    let reaching = player.mode != MoveMode::Noclip;
    for (entity, mut p, mut tf) in &mut boxes {
        p.age += dt;
        tf.translation = p.at + Vec3::Y * (0.1 * (2.4 * p.age).sin());
        tf.rotation = Quat::from_rotation_y(yaw);
        if !reaching || player.pos.distance(p.at) > near {
            continue;
        }
        if let Some(said) = p.loot.take(&mut arsenal, &mut combat, &mut settings) {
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
    fn boxes_are_taken_only_when_theres_room() {
        let (mut arsenal, mut combat) = (Arsenal::default(), Combat::default());
        let mut settings = PlayerSettings { health: 100.0, ..default() };
        let s = &mut settings;
        // Health: none when it's full; up to full when it isn't.
        assert_eq!(Loot::Health.take(&mut arsenal, &mut combat, s), None);
        combat.health = 90.0;
        assert_eq!(Loot::Health.take(&mut arsenal, &mut combat, s).as_deref(), Some("+10 health"));
        combat.health = 20.0;
        assert_eq!(Loot::Health.take(&mut arsenal, &mut combat, s).as_deref(), Some("+25 health"));
        assert_eq!(combat.health, 45.0);
        // Ammunition: a boxful, or what there's room for, or none.
        let shells = Loot::Ammo(Ammo::Shells);
        assert_eq!(shells.take(&mut arsenal, &mut combat, s).as_deref(), Some("+8 shells"));
        arsenal.ammo[Ammo::Shells as usize] = Ammo::Shells.amounts().1 - 3;
        assert_eq!(shells.take(&mut arsenal, &mut combat, s).as_deref(), Some("+3 shells"));
        assert_eq!(shells.take(&mut arsenal, &mut combat, s), None);
        // A weapon not carried: carried from then on, and in hand.
        let rockets = Loot::Weapon(Weapon::Rocket);
        assert!(!s.carries(Weapon::Rocket));
        assert_eq!(rockets.take(&mut arsenal, &mut combat, s).as_deref(), Some("+ Rocket launcher"));
        assert!(s.carries(Weapon::Rocket) && s.weapon == Weapon::Rocket);
        // Another: what it shoots, while there's room for it.
        assert_eq!(rockets.take(&mut arsenal, &mut combat, s).as_deref(), Some("+4 rockets"));
        arsenal.ammo[Ammo::Rockets as usize] = Ammo::Rockets.amounts().1;
        assert_eq!(rockets.take(&mut arsenal, &mut combat, s), None);
        // One that shoots nothing, carried: stays where it is.
        assert_eq!(Loot::Weapon(Weapon::Gravity).take(&mut arsenal, &mut combat, s), None);
    }

    #[test]
    fn every_kind_of_box_turns_up_and_has_its_picture() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/pickups");
        let mut rng = Rng::new(5);
        let mut counts = [0; 6];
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
