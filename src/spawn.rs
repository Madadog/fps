//! The spawn menu (Q): a picture of each thing over its name ([`crate::thumbs`]:
//! a creature as it looks on the side picked); pick something (its options
//! show: how many, which side, what it carries...), and Spawn puts it where
//! the crosshair points,
//! if there's room for it; a double click on it, or its number key, picks it
//! and spawns it at once. Creatures come as enemies or allies, and
//! walkers, flies and ghosts with a weapon if one is picked (ghosts carry
//! energy balls otherwise). While the menu is open
//! a wireframe shows where; right click while playing spawns another of the
//! thing picked, and holding it keeps spawning, four a second (unless
//! the javelin or energy balls are in hand: right click rides the one and
//! calls back the other). Vehicles appear on the ground, facing the way
//! the view does; weapons, ammunition and health float over it, to be
//! walked over. Asked for several at once, they're spread over the ground
//! round where the crosshair points, a little apart. Spawned things go with
//! the world, or with the menu's "Remove" button.
//!
//! The physics tools: shapes (boxes, balls, capsules, cylinders, cones,
//! ramps, planks, wheels) of whatever size and stuff, and joints. With a
//! joint picked, right click the first thing, then the second, or the world
//! (a wall, the floor), to hold them together that way ([`Joint`]); with
//! "Unjoin", right click a thing to take its joints off.
//!
//! The tools that act on the player: possessing a creature
//! ([`crate::possess`]), the grappling hook and blink ([`crate::tools`]).
//!
//! Z takes back the last thing done: what was spawned (all of it, if
//! several came at once) or the joint made, then the one before, and so on.
//! (Not while driving: Z changes gear then.)

use bevy::prelude::*;

use crate::collision::{CollisionWorld, Form, Obb, closest_segment_box, depenetrate};
use crate::combat::Weapon;
use crate::props::{self, Join, PhysicsSet, PropAssets, Props};
use crate::enemies::{self, Brain, CreatureAssets, CreatureRng, EnemySettings, SEGMENT, Side, Species};
use crate::physics::{self, End, Joint, JointSettings, Shape, Stuff};
use rapier3d::prelude::ImpulseJointHandle;
use crate::pickups::{self, FLOAT, Loot, PickupAssets};
use crate::player::{HALF, MoveMode, Player, RADIUS};
use crate::vehicles::{self, Kind, Vehicle, VehicleAssets};
use crate::{CurrentWorld, GameState, PlayerSettings};

/// How far away things can be put.
const REACH: f32 = 60.0;
/// Holding right click spawns this many a second.
const REPEAT: f32 = 4.0;
/// The most spawned at once.
pub const MOST: u32 = 50;
/// Where something's to go is taken (by the floor, or by other things),
/// it goes above, as far up as this (m), in steps of [`LIFT_STEP`].
pub const LIFT: f32 = 5.0;
pub const LIFT_STEP: f32 = 0.25;

/// The physics tools' shapes (their sizes are settings).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PropKind {
    Box,
    Ball,
    Capsule,
    Cylinder,
    Cone,
    Ramp,
    Plank,
    Wheel,
}

impl PropKind {
    pub const ALL: [PropKind; 8] =
        [PropKind::Box, PropKind::Ball, PropKind::Capsule, PropKind::Cylinder, PropKind::Cone, PropKind::Ramp, PropKind::Plank, PropKind::Wheel];

    pub fn name(self) -> &'static str {
        match self {
            PropKind::Box => "Box",
            PropKind::Ball => "Ball",
            PropKind::Capsule => "Capsule",
            PropKind::Cylinder => "Cylinder",
            PropKind::Cone => "Cone",
            PropKind::Ramp => "Ramp",
            PropKind::Plank => "Plank",
            PropKind::Wheel => "Wheel",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spawnable {
    Cube,
    Creature(Species),
    Vehicle(Kind),
    /// A weapon, a box of ammunition or of health, to pick up.
    Loot(Loot),
    /// A physics shape.
    Prop(PropKind),
    /// A joint tool, and the one that takes them off.
    Joint(Joint),
    Unjoin,
    /// Right click a creature to drive it ([`crate::possess`]).
    Possess,
    /// Right click (held) to swing on, or be reeled in by, a rope; to blink
    /// to where the crosshair points ([`crate::tools`]).
    Grapple,
    Blink,
}

impl Spawnable {
    pub const COUNT: usize = 1 + Species::COUNT + Kind::ALL.len() + Loot::EVERY.len() + PropKind::ALL.len() + Joint::ALL.len() + 4;
    /// In the order of the number keys (for the first nine).
    pub const ALL: [Spawnable; Spawnable::COUNT] = [
        Spawnable::Cube,
        Spawnable::Creature(Species::Walker),
        Spawnable::Creature(Species::Fly),
        Spawnable::Creature(Species::Centipede),
        Spawnable::Creature(Species::Ghost),
        Spawnable::Vehicle(Kind::Motorcycle),
        Spawnable::Vehicle(Kind::Sedan),
        Spawnable::Vehicle(Kind::Jeep),
        Spawnable::Vehicle(Kind::Helicopter),
        Spawnable::Vehicle(Kind::Arthropod),
        Spawnable::Creature(Species::Brute),
        Spawnable::Creature(Species::Bomber),
        Spawnable::Creature(Species::Spitter),
        Spawnable::Creature(Species::Hopper),
        Spawnable::Creature(Species::Statue),
        Spawnable::Creature(Species::Turtle),
        Spawnable::Creature(Species::Sheep),
        Spawnable::Creature(Species::Pigeon),
        Spawnable::Loot(Loot::EVERY[6]),
        Spawnable::Loot(Loot::EVERY[7]),
        Spawnable::Loot(Loot::EVERY[8]),
        Spawnable::Loot(Loot::EVERY[9]),
        Spawnable::Loot(Loot::EVERY[10]),
        Spawnable::Loot(Loot::EVERY[11]),
        Spawnable::Loot(Loot::EVERY[12]),
        Spawnable::Loot(Loot::EVERY[13]),
        Spawnable::Loot(Loot::EVERY[14]),
        Spawnable::Loot(Loot::EVERY[15]),
        Spawnable::Loot(Loot::EVERY[16]),
        Spawnable::Loot(Loot::EVERY[17]),
        Spawnable::Loot(Loot::EVERY[0]),
        Spawnable::Loot(Loot::EVERY[1]),
        Spawnable::Loot(Loot::EVERY[2]),
        Spawnable::Loot(Loot::EVERY[3]),
        Spawnable::Loot(Loot::EVERY[4]),
        Spawnable::Loot(Loot::EVERY[5]),
        Spawnable::Prop(PropKind::Box),
        Spawnable::Prop(PropKind::Ball),
        Spawnable::Prop(PropKind::Capsule),
        Spawnable::Prop(PropKind::Cylinder),
        Spawnable::Prop(PropKind::Cone),
        Spawnable::Prop(PropKind::Ramp),
        Spawnable::Prop(PropKind::Plank),
        Spawnable::Prop(PropKind::Wheel),
        Spawnable::Joint(Joint::Weld),
        Spawnable::Joint(Joint::Hinge),
        Spawnable::Joint(Joint::Motor),
        Spawnable::Joint(Joint::Ball),
        Spawnable::Joint(Joint::Slider),
        Spawnable::Joint(Joint::Rope),
        Spawnable::Joint(Joint::Spring),
        Spawnable::Unjoin,
        Spawnable::Possess,
        Spawnable::Grapple,
        Spawnable::Blink,
    ];

    /// Where it is in [`Spawnable::ALL`].
    pub fn index(self) -> usize {
        Spawnable::ALL.iter().position(|k| *k == self).unwrap_or(0)
    }

    pub fn name(self) -> &'static str {
        match self {
            Spawnable::Cube => "Cube",
            Spawnable::Creature(species) => species.name(),
            Spawnable::Vehicle(kind) => kind.name(),
            Spawnable::Loot(loot) => loot.name(),
            Spawnable::Prop(kind) => kind.name(),
            Spawnable::Joint(joint) => joint.name(),
            Spawnable::Unjoin => "Unjoin",
            Spawnable::Possess => "Possess",
            Spawnable::Grapple => "Grapple",
            Spawnable::Blink => "Blink",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Spawnable::Cube => "a wooden crate: push it, stack it, stand on it",
            Spawnable::Creature(species) => species.about(),
            Spawnable::Vehicle(Kind::Motorcycle) => "quick, and leans into turns (E to get on)",
            Spawnable::Vehicle(Kind::Sedan) => "fast on the flat (E to get in; Space: handbrake)",
            Spawnable::Vehicle(Kind::Jeep) => "big wheels, all of them driven, for rough ground and slopes",
            Spawnable::Vehicle(Kind::Helicopter) => "Space up, C down; the rotor needs a moment to spin up",
            Spawnable::Vehicle(Kind::Arthropod) => "six legs, up walls and over ceilings; it faces where you look, left click fires its guns",
            Spawnable::Loot(Loot::Weapon(_)) => "walk over it to carry it from then on, with a box of what it shoots",
            Spawnable::Loot(Loot::Health) => "walk over it for 25 health",
            Spawnable::Loot(Loot::Ammo(_)) => "a box of it: walk over it to pick it up",
            Spawnable::Prop(PropKind::Box) => "a box of the size and stuff below",
            Spawnable::Prop(PropKind::Ball) => "a ball: it rolls",
            Spawnable::Prop(PropKind::Capsule) => "a pill shape",
            Spawnable::Prop(PropKind::Cylinder) => "a drum, standing up",
            Spawnable::Prop(PropKind::Cone) => "a cone, its point up",
            Spawnable::Prop(PropKind::Ramp) => "a ramp, rising away from you: drive up it",
            Spawnable::Prop(PropKind::Plank) => "a long thin board (the length below), to bridge gaps and build with",
            Spawnable::Prop(PropKind::Wheel) => "a wheel on its edge: a hinge or motor joins it to something by its face",
            Spawnable::Joint(joint) => joint.about(),
            Spawnable::Unjoin => "right click a thing to take off every joint holding it",
            Spawnable::Possess => "right click a creature to drive it from afar (P does too); P to come back",
            Spawnable::Grapple => "a grappling hook: hold right click to hook what the crosshair's on and be reeled in (or swing); let go to let go. From a vehicle's seat, it reels the vehicle in",
            Spawnable::Blink => "hold right click to see where you'd go, let go to be there in a flash",
        }
    }

    /// A tool that does something to what's there, rather than put
    /// something down.
    pub fn tool(self) -> bool {
        matches!(self, Spawnable::Joint(_) | Spawnable::Unjoin | Spawnable::Possess | Spawnable::Grapple | Spawnable::Blink)
    }

    /// A tool that sees to its own clicks (and holds), rather than acting
    /// once a click through [`SpawnSettings::request`].
    pub fn own_clicks(self) -> bool {
        matches!(self, Spawnable::Possess | Spawnable::Grapple | Spawnable::Blink)
    }

    /// How far apart to put several at once (m).
    fn spacing(self, shape: Shape) -> f32 {
        match self {
            Spawnable::Cube | Spawnable::Prop(_) => shape.size() + 0.3,
            Spawnable::Joint(_) | Spawnable::Unjoin | Spawnable::Possess | Spawnable::Grapple | Spawnable::Blink => 1.0,
            Spawnable::Creature(Species::Centipede) => 2.4,
            Spawnable::Creature(Species::Brute) => 2.0,
            Spawnable::Creature(_) => 1.4,
            Spawnable::Vehicle(kind) => {
                let v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
                let reach = v.boxes().map(|b| b.pos.xz().length() + b.half.xz().length()).fold(0.0, f32::max);
                reach * 2.0 + 0.8
            }
            Spawnable::Loot(_) => 1.5,
        }
    }

    /// The vehicle it is, if it is one.
    pub fn vehicle(self) -> Option<Kind> {
        match self {
            Spawnable::Vehicle(kind) => Some(kind),
            _ => None,
        }
    }

    /// The creature it is, if it is one.
    pub fn species(self) -> Option<Species> {
        match self {
            Spawnable::Creature(species) => Some(species),
            _ => None,
        }
    }

    /// What's to pick up, if it's that.
    pub fn loot(self) -> Option<Loot> {
        match self {
            Spawnable::Loot(loot) => Some(loot),
            _ => None,
        }
    }
}

/// The spawn menu's pages: what's on each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SpawnPage {
    #[default]
    Creatures,
    Wildlife,
    Vehicles,
    Weapons,
    Supplies,
    Props,
    Joints,
    Tools,
}

impl SpawnPage {
    pub const ALL: [SpawnPage; 8] = [
        SpawnPage::Creatures,
        SpawnPage::Wildlife,
        SpawnPage::Vehicles,
        SpawnPage::Weapons,
        SpawnPage::Supplies,
        SpawnPage::Props,
        SpawnPage::Joints,
        SpawnPage::Tools,
    ];

    pub fn name(self) -> &'static str {
        match self {
            SpawnPage::Creatures => "Creatures",
            SpawnPage::Wildlife => "Wildlife",
            SpawnPage::Vehicles => "Vehicles",
            SpawnPage::Weapons => "Weapons",
            SpawnPage::Supplies => "Supplies",
            SpawnPage::Props => "Props",
            SpawnPage::Joints => "Joints",
            SpawnPage::Tools => "Tools",
        }
    }

    /// The one named `name` (by its start, any case), or `physics` for the
    /// props.
    pub fn named(name: &str) -> Option<SpawnPage> {
        let name = name.to_lowercase();
        if name == "physics" {
            return Some(SpawnPage::Props);
        }
        SpawnPage::ALL.into_iter().find(|p| !name.is_empty() && p.name().to_lowercase().starts_with(&name))
    }

    /// Which page `kind` is on.
    pub fn of(kind: Spawnable) -> SpawnPage {
        match kind {
            Spawnable::Creature(s) if s.fights() => SpawnPage::Creatures,
            Spawnable::Creature(_) => SpawnPage::Wildlife,
            Spawnable::Vehicle(_) => SpawnPage::Vehicles,
            Spawnable::Loot(Loot::Weapon(_)) => SpawnPage::Weapons,
            Spawnable::Loot(_) => SpawnPage::Supplies,
            Spawnable::Cube | Spawnable::Prop(_) => SpawnPage::Props,
            Spawnable::Joint(_) | Spawnable::Unjoin => SpawnPage::Joints,
            Spawnable::Possess | Spawnable::Grapple | Spawnable::Blink => SpawnPage::Tools,
        }
    }

    /// What's on it, in order.
    pub fn items(self) -> Vec<Spawnable> {
        Spawnable::ALL.into_iter().filter(|k| SpawnPage::of(*k) == self).collect()
    }
}

/// The spawn menu remembers this many of the last things picked.
pub const RECENT: usize = 6;

#[derive(Resource)]
pub struct SpawnSettings {
    /// What's picked: what the menu's options are for, and what its Spawn
    /// button and right click spawn (or the tool right click uses).
    pub chosen: Spawnable,
    /// Side of new cubes, in metres.
    pub cube_size: f32,
    /// Which side new creatures are on, what walkers and flies carry, and
    /// how many segments centipedes have.
    pub side: Side,
    pub weapon: Weapon,
    pub length: usize,
    /// How many to spawn at once.
    pub count: u32,
    /// The physics tools' shapes: what they're made of, the size of a box or
    /// a ramp, the radius of what's round, and the length of a capsule,
    /// cylinder, cone or plank.
    pub stuff: Stuff,
    pub size: Vec3,
    pub radius: f32,
    pub long: f32,
    /// How joints are made; the first thing picked for one (where on it, and
    /// the way out of it there, in its own frame).
    pub joints: JointSettings,
    pub first: Option<(Entity, Vec3, Vec3)>,
    /// The menu's page; what's typed to find something by name (across
    /// all the pages); the last few picked, latest first.
    pub page: SpawnPage,
    pub filter: String,
    pub recent: Vec<Spawnable>,
    /// Spawn this now (set by the menu's Spawn button, a double click or a
    /// number key; by right click), or use the tool.
    pub request: Option<Spawnable>,
    /// Remove everything spawned (set by the menu).
    pub clear: bool,
    /// What's been done, latest last, and take back the latest now (Z).
    pub history: Vec<Undo>,
    pub undo: bool,
    /// Why the last spawn didn't happen, and for how much longer to say so.
    pub note: Option<(String, f32)>,
    /// How many spawned things there are of each kind (as in
    /// [`Spawnable::ALL`]).
    pub counts: [usize; Spawnable::COUNT],
}

impl Default for SpawnSettings {
    fn default() -> Self {
        Self {
            chosen: Spawnable::Cube,
            cube_size: 1.0,
            side: Side::Enemy,
            weapon: Weapon::Empty,
            length: enemies::LENGTH,
            count: 1,
            stuff: Stuff::Wood,
            size: Vec3::ONE,
            radius: 0.4,
            long: 1.0,
            joints: JointSettings::default(),
            first: None,
            page: SpawnPage::default(),
            filter: String::new(),
            recent: Vec::new(),
            request: None,
            clear: false,
            history: Vec::new(),
            undo: false,
            note: None,
            counts: [0; Spawnable::COUNT],
        }
    }
}

impl SpawnSettings {
    /// What the menu shows to pick from: those whose names have what's
    /// typed in them, from every page; else the page's.
    pub fn shown(&self) -> Vec<Spawnable> {
        let typed = self.filter.trim().to_lowercase();
        if typed.is_empty() {
            return self.page.items();
        }
        Spawnable::ALL.into_iter().filter(|k| k.name().to_lowercase().contains(&typed)).collect()
    }

    /// `kind` picked (in the menu, or with a number key): what the options
    /// are for and what right click does from now on; first among the
    /// recent. Nothing's spawned yet ([`SpawnSettings::spawn_chosen`]).
    pub fn pick(&mut self, kind: Spawnable) {
        self.chosen = kind;
        self.recent.retain(|k| *k != kind);
        self.recent.insert(0, kind);
        self.recent.truncate(RECENT);
    }

    /// Spawn what's picked, now (unless it's a tool: right click uses those).
    pub fn spawn_chosen(&mut self) {
        if !self.chosen.tool() {
            self.request = Some(self.chosen);
        }
    }

    /// The shape `kind` comes in (a crate, or one of the physics tools').
    pub fn shape(&self, kind: Spawnable) -> Shape {
        let (r, long) = (self.radius, self.long);
        match kind {
            Spawnable::Cube => Shape::Box(Vec3::splat(self.cube_size)),
            Spawnable::Prop(PropKind::Box) => Shape::Box(self.size),
            Spawnable::Prop(PropKind::Ball) => Shape::Ball(r),
            Spawnable::Prop(PropKind::Capsule) => Shape::Capsule(r, long),
            Spawnable::Prop(PropKind::Cylinder) => Shape::Cylinder(r, long),
            Spawnable::Prop(PropKind::Cone) => Shape::Cone(r, long),
            Spawnable::Prop(PropKind::Ramp) => Shape::Wedge(self.size),
            Spawnable::Prop(PropKind::Plank) => Shape::Box(Vec3::new(0.3, 0.06, long)),
            Spawnable::Prop(PropKind::Wheel) => Shape::Cylinder(r, (r * 0.45).clamp(0.08, 0.5)),
            _ => Shape::Box(Vec3::ONE),
        }
    }

    /// What the shape `kind` is made of.
    pub fn stuff(&self, kind: Spawnable) -> Stuff {
        if kind == Spawnable::Cube { Stuff::Crate } else { self.stuff }
    }
}

/// How `kind` is turned when put down facing `yaw`: square to the view (a
/// wheel on its edge, its axle across the view).
pub(crate) fn turned(kind: Spawnable, yaw: f32) -> Quat {
    let rot = Quat::from_rotation_y(yaw);
    if kind == Spawnable::Prop(PropKind::Wheel) { rot * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2) } else { rot }
}

/// Put there from the spawn menu.
#[derive(Component)]
pub struct Spawned(pub Spawnable);

/// Something done that Z takes back.
pub enum Undo {
    /// What was spawned at once.
    Spawned(Spawnable, Vec<Entity>),
    Joined(Joint, ImpulseJointHandle),
}

/// The most things done that Z can take back.
const UNDOS: usize = 200;

pub struct SpawnPlugin;

impl Plugin for SpawnPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpawnSettings>().add_systems(Update, (keys, spawn, preview).chain().after(PhysicsSet));
    }
}

/// Number keys pick and spawn at once while the menu is open; right click
/// spawns what's picked while it isn't (unless what's in hand uses it), again
/// and again while it's held.
#[allow(clippy::too_many_arguments)]
fn keys(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    game: Res<GameState>,
    player_settings: Res<PlayerSettings>,
    possession: Res<crate::possess::Possession>,
    player: Res<Player>,
    mut settings: ResMut<SpawnSettings>,
    mut wait: Local<f32>,
) {
    if !game.playing() {
        return;
    }
    // (Driving, Z changes gear.)
    if keys.just_pressed(KeyCode::KeyZ) && player.seat.is_none() {
        settings.undo = true;
    }
    // (The first nine of those the menu shows; the rest are picked with the
    // mouse.)
    let digits = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];
    if game.spawn_menu {
        for (key, kind) in digits.into_iter().zip(settings.shown()) {
            if keys.just_pressed(key) {
                settings.pick(kind);
                settings.spawn_chosen();
            }
        }
    }
    // (Driving a creature, right click is its special move.)
    let held = !game.spawn_menu
        && mouse.pressed(MouseButton::Right)
        && game.aiming()
        && !player_settings.weapon.uses_right_click()
        && possession.creature.is_none();
    // The tools act once a click (possessing, the hook and blinking see to
    // their own).
    if settings.chosen.own_clicks() {
        return;
    }
    if settings.chosen.tool() {
        if held && mouse.just_pressed(MouseButton::Right) {
            settings.request = Some(settings.chosen);
        }
        return;
    }
    if !held {
        // The next click spawns at once.
        *wait = 0.0;
        return;
    }
    *wait -= time.delta_secs();
    if *wait <= 0.0 {
        settings.request = Some(settings.chosen);
        *wait = (*wait + 1.0 / REPEAT).max(0.0);
    }
}

/// Where the crosshair points: a point and the surface's normal there, or
/// a spot in mid-air ahead (facing back) if nothing is in reach.
pub fn aim(world: &mut CollisionWorld, player: &Player) -> (Vec3, Vec3) {
    let (eye, dir) = player.sight();
    match world.ray(eye, eye + dir * REACH) {
        // The side we see (a 2D maze's floor is two-faced: its underside
        // lies back to back with it).
        Some(hit) => (eye + dir * (REACH * hit.t), if hit.normal.dot(dir) > 0.0 { -hit.normal } else { hit.normal }),
        None => (eye + dir * 6.0, -dir),
    }
}

/// Where to put `kind` against the surface at `point` (facing `normal`),
/// clear of the world, the cubes and the player: right there if it fits,
/// else straight above (up to [`LIFT`]), else a little nearer along the
/// surface. None if there's no room.
pub fn place(
    kind: Spawnable,
    shape: Shape,
    (point, normal): (Vec3, Vec3),
    world: &mut CollisionWorld,
    player: &Player,
    current: &CurrentWorld,
) -> Option<(Vec3, Quat)> {
    let mut scratch = Vec::new();
    let (p0, p1) = match player.mode {
        MoveMode::Walk => (player.pos - Vec3::Y * HALF, player.pos + Vec3::Y * HALF),
        _ => (player.pos, player.pos),
    };
    // Higher, then nearer along the surface, in steps of `step`.
    let back = player.sight().0 - point;
    let back = (back - normal * back.dot(normal)).normalize_or_zero();
    let tries = |base: Vec3, step: f32| {
        let up = (LIFT / LIFT_STEP).round() as usize;
        (0..=up).map(move |k| base + Vec3::Y * (k as f32 * LIFT_STEP)).chain((1..5).map(move |k| base + back * (k as f32 * step)))
    };
    if let Some(vehicle) = kind.vehicle() {
        // On the ground (or above it, to drop onto it), facing the way the
        // view does, clear of everything, and not over the player's head
        // (falling on them, it would press them through the floor).
        let rot = Quat::from_rotation_y(player.yaw);
        let base = if normal.y > 0.5 { point + Vec3::Y * 0.03 } else { point + normal * 2.5 };
        let sky = p1 + Vec3::Y * 40.0;
        return tries(base, 0.5).find_map(|pos| {
            let v = Vehicle::new(vehicle, pos, rot);
            let clear = v.boxes().all(|b| {
                let (ps, pb) = closest_segment_box(p0, sky, &b);
                (player.mode == MoveMode::Noclip || ps.distance(pb) > RADIUS + 0.05) && !physics::overlaps(world, &b, &mut scratch)
            });
            (clear && current.is_open_space(pos + Vec3::Y * 1.0, world)).then_some((pos, rot))
        });
    }
    match kind {
        Spawnable::Loot(_) => {
            // Floating over the floor; off a wall, at the height it was hit.
            let floor = if normal.y > 0.5 { point } else { point + normal * 0.45 - Vec3::Y * FLOAT };
            tries(floor, 0.3).find_map(|pos| current.is_open_space(pos + Vec3::Y * FLOAT, world).then_some((pos, Quat::IDENTITY)))
        }
        Spawnable::Joint(_) | Spawnable::Unjoin | Spawnable::Possess | Spawnable::Grapple | Spawnable::Blink => None,
        Spawnable::Cube | Spawnable::Prop(_) => {
            // Square to the view, clear of everything by its bounding box.
            let rot = turned(kind, player.yaw);
            let half = shape.form().1;
            let reach: f32 = (0..3).map(|i| half[i] * (rot * Vec3::AXES[i]).dot(normal).abs()).sum();
            let base = point + normal * (reach + 0.02);
            tries(base, 0.25 * shape.size()).find_map(|pos| {
                let obb = Obb { pos, rot, half, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 30.0, form: Form::Cuboid };
                let (ps, pb) = closest_segment_box(p0, p1, &obb);
                let clear = player.mode == MoveMode::Noclip || ps.distance(pb) > RADIUS + 0.05;
                (clear && current.is_open_space(pos, world) && !physics::overlaps(world, &obb, &mut scratch)).then_some((pos, rot))
            })
        }
        _ => {
            // All but flies stand on the ground (pigeons too, to start with).
            let walks = kind != Spawnable::Creature(Species::Fly);
            let half = if walks { HALF } else { 0.0 };
            let base = if walks && normal.y > 0.5 {
                point + Vec3::Y * (HALF + RADIUS + 0.05)
            } else {
                point + normal * (RADIUS + if walks { 0.1 } else { 0.4 })
            };
            tries(base, 0.3).find_map(|pos| {
                let mut moved = pos;
                depenetrate(world, &mut scratch, &mut moved, half, RADIUS, &mut Vec::new());
                let apart = Vec2::new(pos.x - player.pos.x, pos.z - player.pos.z).length() > 2.0 * RADIUS + 0.1
                    || (pos.y - player.pos.y).abs() > half + HALF + 2.0 * RADIUS;
                (moved.distance(pos) < 0.02 && apart && current.is_open_space(pos, world)).then_some((pos, Quat::IDENTITY))
            })
        }
    }
}

/// Spots on a square grid `gap` apart, nearest the middle first.
fn slots(n: usize) -> Vec<(i32, i32)> {
    let r = ((n as f32).sqrt() * 0.6).ceil() as i32 + 1;
    let mut all: Vec<(i32, i32)> = (-r..=r).flat_map(|a| (-r..=r).map(move |b| (a, b))).collect();
    all.sort_by_key(|(a, b)| a * a + b * b);
    all.truncate(n);
    all
}

/// Where to put `count` of `kind` round where the crosshair points: the
/// first right there, the rest spread over the surface about it, `gap`
/// apart, each where [`place`] finds room for it (and away from the others),
/// within sight of the first.
pub fn layout(
    kind: Spawnable,
    shape: Shape,
    count: u32,
    world: &mut CollisionWorld,
    player: &Player,
    current: &CurrentWorld,
) -> Vec<(Vec3, Quat)> {
    let (point, normal) = aim(world, player);
    let dir = player.sight().1;
    let in_air = normal == -dir;
    let count = count.clamp(1, MOST) as usize;
    let gap = kind.spacing(shape);
    let across = normal.cross(dir).normalize_or(normal.any_orthonormal_vector());
    let along = across.cross(normal);
    let mut placed: Vec<(Vec3, Quat)> = Vec::with_capacity(count);
    for (a, b) in slots(count * 3) {
        if placed.len() >= count {
            break;
        }
        let mut target = (point, normal);
        if (a, b) != (0, 0) {
            let p = point + (across * a as f32 + along * b as f32) * gap;
            // Back onto the surface there (over an edge, or out of sight
            // of the first: none there).
            let reach = gap.max(1.0) * 1.5;
            target = match world.ray(p + normal * reach, p - normal * reach) {
                Some(hit) => {
                    let n = if hit.normal.dot(normal) < 0.0 { -hit.normal } else { hit.normal };
                    (p + normal * reach - normal * (2.0 * reach * hit.t), n)
                }
                None if in_air => (p, normal),
                None => continue,
            };
            if !world.clear(point + normal * 0.3, target.0 + target.1 * 0.3) {
                continue;
            }
        }
        let Some(spot) = place(kind, shape, target, world, player, current) else { continue };
        if placed.iter().all(|(q, _)| q.distance(spot.0) > gap * 0.8) {
            placed.push(spot);
        }
    }
    placed
}

#[allow(clippy::too_many_arguments)]
fn spawn(
    mut commands: Commands,
    time: Res<Time>,
    mut settings: ResMut<SpawnSettings>,
    mut world: ResMut<CollisionWorld>,
    player: Res<Player>,
    current: Option<Res<CurrentWorld>>,
    (prop_assets, mut props, mut meshes): (Option<Res<PropAssets>>, ResMut<Props>, ResMut<Assets<Mesh>>),
    (creature_assets, pickup_assets): (Option<Res<CreatureAssets>>, Option<Res<PickupAssets>>),
    enemy_settings: Res<EnemySettings>,
    mut rng: ResMut<CreatureRng>,
    vehicle_assets: Option<Res<VehicleAssets>>,
    spawned: Query<(Entity, &Spawned)>,
    bodies: Query<&props::Prop>,
) {
    let mut counts = [0; Spawnable::COUNT];
    for (_, s) in &spawned {
        counts[s.0.index()] += 1;
    }
    settings.counts = counts;
    if let Some((_, left)) = &mut settings.note {
        *left -= time.delta_secs();
        if *left <= 0.0 {
            settings.note = None;
        }
    }
    let clear = std::mem::take(&mut settings.clear);
    if clear || current.as_ref().is_some_and(|c| c.is_changed()) {
        for (e, _) in spawned.iter().filter(|_| clear) {
            commands.entity(e).despawn();
        }
        settings.history.clear();
    }
    if std::mem::take(&mut settings.undo) {
        let note = undo(&mut commands, &mut settings.history, &mut props, &spawned);
        settings.note = Some((note, 2.0));
    }
    // The first thing for a joint went, or another tool was picked.
    if settings.first.is_some_and(|(e, ..)| bodies.get(e).is_err() || !matches!(settings.chosen, Spawnable::Joint(_))) {
        settings.first = None;
    }
    let Some(kind) = settings.request.take() else { return };
    if kind.tool() {
        settings.note = Some((use_tool(kind, &mut settings, &mut world, &player, &mut props, &bodies), 3.0));
        return;
    }
    let (Some(current), Some(prop_assets), Some(creature_assets), Some(pickup_assets)) =
        (current, prop_assets, creature_assets, pickup_assets)
    else {
        return;
    };
    let shape = settings.shape(kind);
    let spots = layout(kind, shape, settings.count, &mut world, &player, &current);
    settings.note = match spots.len() as u32 {
        0 => Some(("No room there".to_string(), 2.0)),
        n if n < settings.count => Some((format!("Room for only {n} there"), 2.0)),
        _ => None,
    };
    let mut made = Vec::new();
    for (pos, rot) in spots {
        let entity = match kind {
            Spawnable::Vehicle(vehicle) => {
                let Some(assets) = &vehicle_assets else { return };
                vehicles::spawn(&mut commands, assets, Vehicle::new(vehicle, pos, rot), &mut rng.0)
            }
            Spawnable::Cube | Spawnable::Prop(_) => {
                props::spawn(&mut commands, &prop_assets, &mut meshes, &mut props, shape, settings.stuff(kind), pos, rot)
            }
            Spawnable::Loot(loot) => pickups::spawn(&mut commands, &pickup_assets, loot, pos, false),
            Spawnable::Creature(species) => {
                // Allies are as they are; the settings toughen enemies.
                let toughness = if settings.side.against_player() { enemy_settings.toughness } else { 1.0 };
                let brain = Brain::new(species, pos, toughness, &mut rng.0).with_side(settings.side);
                let brain = brain.with_weapon(settings.weapon).with_length(settings.length);
                enemies::spawn(&mut commands, &creature_assets, brain, &mut rng.0)
            }
            Spawnable::Joint(_) | Spawnable::Unjoin | Spawnable::Possess | Spawnable::Grapple | Spawnable::Blink => return,
        };
        commands.entity(entity).insert(Spawned(kind));
        made.push(entity);
    }
    if !made.is_empty() {
        remember(&mut settings.history, Undo::Spawned(kind, made));
    }
}

/// Keeps `done` to take back, forgetting the oldest past [`UNDOS`].
fn remember(history: &mut Vec<Undo>, done: Undo) {
    history.push(done);
    if history.len() > UNDOS {
        history.remove(0);
    }
}

/// Takes back the latest thing done that's still there (what was spawned
/// may have gone since, killed or removed): what to say about it.
fn undo(commands: &mut Commands, history: &mut Vec<Undo>, props: &mut Props, spawned: &Query<(Entity, &Spawned)>) -> String {
    while let Some(done) = history.pop() {
        match done {
            Undo::Spawned(kind, things) => {
                let left: Vec<Entity> = things.into_iter().filter(|e| spawned.contains(*e)).collect();
                if left.is_empty() {
                    continue;
                }
                for &e in &left {
                    commands.entity(e).despawn();
                }
                let name = kind.name().to_lowercase();
                return if left.len() == 1 { format!("Took back the {name}") } else { format!("Took back {} × {name}", left.len()) };
            }
            Undo::Joined(joint, handle) => {
                if props.physics.world.impulse_joints.get(handle).is_none() {
                    continue;
                }
                props.physics.world.remove_impulse_joint(handle);
                props.joins.retain(|j| j.handle != handle);
                return format!("Took back the {} joint", joint.name().to_lowercase());
            }
        }
    }
    "Nothing to take back".to_string()
}

/// What the crosshair is on: the prop (if it's one), the point and the way
/// out of the surface there (facing the eye). None if nothing's in reach.
fn pointed(world: &mut CollisionWorld, player: &Player, props: &Props) -> Option<(Option<Entity>, Vec3, Vec3, bool)> {
    let (eye, dir) = player.sight();
    let hit = world.ray(eye, eye + dir * REACH)?;
    let normal = if hit.normal.dot(dir) > 0.0 { -hit.normal } else { hit.normal };
    let prop = hit.body.and_then(|k| props.entity(k));
    let vehicle = hit.body.is_some() && prop.is_none();
    Some((prop, eye + dir * (REACH * hit.t), normal, vehicle))
}

/// A joint tool or "Unjoin" used on what the crosshair's on: what to say
/// about it.
fn use_tool(
    kind: Spawnable,
    settings: &mut SpawnSettings,
    world: &mut CollisionWorld,
    player: &Player,
    props: &mut Props,
    bodies: &Query<&props::Prop>,
) -> String {
    let Some((prop, point, normal, vehicle)) = pointed(world, player, props) else { return "Nothing there".to_string() };
    if vehicle {
        return "Vehicles can't be joined".to_string();
    }
    let body = |e: Entity| bodies.get(e).ok().map(|p| p.body);
    let Spawnable::Joint(joint) = kind else {
        // Unjoin.
        let Some(e) = prop else { return "Right click a thing to unjoin it".to_string() };
        let held: Vec<_> = props.joins.iter().filter(|j| j.a == e || j.b == Some(e)).map(|j| j.handle).collect();
        for h in &held {
            props.physics.world.remove_impulse_joint(*h);
        }
        props.joins.retain(|j| !held.contains(&j.handle));
        return format!("{} joint{} taken off", held.len(), if held.len() == 1 { "" } else { "s" });
    };
    match settings.first.take() {
        None => {
            let Some((e, h)) = prop.and_then(|e| body(e).map(|h| (e, h))) else {
                return format!("{}: right click a thing first, then what to join it to", joint.name());
            };
            let Some((pos, rot)) = props.physics.pose(h) else { return String::new() };
            settings.first = Some((e, rot.inverse() * (point - pos), rot.inverse() * normal));
            format!("{}: now right click what to join it to (or the world)", joint.name())
        }
        Some((first, at, out)) => {
            let Some(a) = body(first) else { return "It's gone".to_string() };
            let Some((pos, rot)) = props.physics.pose(a) else { return String::new() };
            let start = End { body: a, point: pos + rot * at, normal: rot * out };
            let (b, other) = match prop {
                Some(e) if e == first => {
                    settings.first = Some((first, at, out));
                    return "Pick something else to join it to".to_string();
                }
                Some(e) => (body(e).unwrap_or(props.physics.ground), Some(e)),
                None => (props.physics.ground, None),
            };
            let end = End { body: b, point, normal };
            match props.physics.join(joint, start, end, &settings.joints) {
                Some(handle) => {
                    props.joins.push(Join { handle, kind: joint, a: first, b: other });
                    remember(&mut settings.history, Undo::Joined(joint, handle));
                    format!("{} made", joint.name())
                }
                None => "Can't join those".to_string(),
            }
        }
    }
}

/// While the menu is open: a wireframe of what's picked, where Spawn would
/// put it. With a joint tool, a line from the first thing picked to the
/// crosshair.
#[allow(clippy::too_many_arguments)]
fn preview(
    mut gizmos: Gizmos,
    game: Res<GameState>,
    settings: Res<SpawnSettings>,
    mut world: ResMut<CollisionWorld>,
    player: Res<Player>,
    current: Option<Res<CurrentWorld>>,
    props: Res<Props>,
    bodies: Query<&props::Prop>,
) {
    let Some(current) = current else { return };
    if !game.playing() {
        return;
    }
    let kind = settings.chosen;
    let good = Color::srgb(0.35, 1.0, 0.45);
    if let Some((first, at, _)) = settings.first
        && let Some((pos, rot)) = bodies.get(first).ok().and_then(|p| props.physics.pose(p.body))
    {
        let to = pointed(&mut world, &player, &props).map_or(player.sight().0 + player.sight().1 * 5.0, |p| p.1);
        gizmos.line(pos + rot * at, to, Color::srgb(1.0, 0.85, 0.3));
        gizmos.sphere(Isometry3d::from_translation(pos + rot * at), 0.06, Color::srgb(1.0, 0.85, 0.3));
    }
    if !game.spawn_menu || kind.tool() {
        return;
    }
    let shape = settings.shape(kind);
    let spots = layout(kind, shape, settings.count, &mut world, &player, &current);
    if spots.is_empty() {
        let target = aim(&mut world, &player);
        gizmos.cross(Isometry3d::from_translation(target.0), 0.3, Color::srgb(1.0, 0.35, 0.3));
    }
    for (pos, rot) in spots {
        match kind {
            Spawnable::Vehicle(vehicle) => {
                for b in Vehicle::new(vehicle, pos, rot).boxes() {
                    gizmos.cube(Transform { translation: b.pos, rotation: b.rot, scale: b.half * 2.0 }, good);
                }
            }
            Spawnable::Cube | Spawnable::Prop(_) => match shape {
                Shape::Ball(r) => {
                    gizmos.sphere(Isometry3d::from_translation(pos), r, good);
                }
                _ => {
                    gizmos.cube(Transform { translation: pos, rotation: rot, scale: shape.form().1 * 2.0 }, good);
                }
            },
            Spawnable::Loot(_) => {
                let at = pos + Vec3::Y * FLOAT;
                let facing = Quat::from_rotation_y(player.yaw);
                gizmos.rect(Isometry3d::new(at, facing), Vec2::splat(0.6), good);
                gizmos.line(pos, at - Vec3::Y * 0.3, good);
            }
            Spawnable::Creature(Species::Centipede) => {
                // A centipede's head, on the floor, and the coil of its body round it.
                let floor = pos - Vec3::Y * (HALF + RADIUS);
                gizmos.sphere(Isometry3d::from_translation(floor + Vec3::Y * SEGMENT), SEGMENT, good);
                let coil = Isometry3d::new(floor + Vec3::Y * 0.02, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2));
                gizmos.circle(coil, 0.9, good);
            }
            Spawnable::Creature(species) => {
                // What of it can be hit: a ball, or two with their sides joined.
                let (a, b, r) = species.shape(pos, false);
                for at in [a, b] {
                    gizmos.sphere(Isometry3d::from_translation(at), r, good);
                }
                if a.distance(b) > 1e-3 {
                    for x in [-r, r] {
                        gizmos.line(a + Vec3::X * x, b + Vec3::X * x, good);
                    }
                }
            }
            Spawnable::Joint(_) | Spawnable::Unjoin | Spawnable::Possess | Spawnable::Grapple | Spawnable::Blink => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_shows_a_page_or_what_is_typed_and_keeps_the_last_picked() {
        // Every one on just one page, in order.
        for kind in Spawnable::ALL {
            assert_eq!(SpawnPage::ALL.iter().filter(|p| p.items().contains(&kind)).count(), 1, "{kind:?}");
        }
        assert_eq!(SpawnPage::Tools.items(), [Spawnable::Possess, Spawnable::Grapple, Spawnable::Blink]);
        assert_eq!([SpawnPage::named("physics"), SpawnPage::named("WILD"), SpawnPage::named("x")], [Some(SpawnPage::Props), Some(SpawnPage::Wildlife), None]);
        let mut s = SpawnSettings { page: SpawnPage::Vehicles, ..default() };
        assert_eq!(s.shown(), SpawnPage::Vehicles.items());
        // Typed: from every page, by any part of the name.
        s.filter = "ra".to_string();
        let names: Vec<&str> = s.shown().iter().map(|k| k.name()).collect();
        assert!(names.contains(&"Ramp") && names.contains(&"Grapple") && names.contains(&"Rail"), "{names:?}");
        // The last six picked, latest first, none twice; picking spawns
        // nothing.
        for kind in Spawnable::ALL.into_iter().take(8) {
            s.pick(kind);
        }
        s.pick(Spawnable::ALL[5]);
        assert_eq!(s.recent.len(), RECENT);
        assert_eq!(&s.recent[..3], &[Spawnable::ALL[5], Spawnable::ALL[7], Spawnable::ALL[6]]);
        assert!(s.chosen == Spawnable::ALL[5] && s.request.is_none());
        // Spawn (or a double click, or a number key) spawns what's picked;
        // a tool is only picked, for right click to use.
        s.spawn_chosen();
        assert_eq!(s.request.take(), Some(Spawnable::ALL[5]));
        s.pick(Spawnable::Grapple);
        s.spawn_chosen();
        assert!(s.chosen == Spawnable::Grapple && s.request.is_none());
        // The main menu's pages by name.
        use crate::MenuTab;
        assert_eq!([MenuTab::named("sky"), MenuTab::named("Sky and light"), MenuTab::named("settings"), MenuTab::named("")], [Some(MenuTab::Sky), Some(MenuTab::Sky), Some(MenuTab::Player), None]);
        assert!(MenuTab::ALL.iter().all(|t| MenuTab::named(t.name()) == Some(*t)));
    }

    #[test]
    fn several_go_on_a_grid_nearest_first() {
        let s = slots(9);
        assert_eq!(s[0], (0, 0));
        assert!(s[1..5].iter().all(|(a, b)| a * a + b * b == 1), "{s:?}");
        assert!(s[5..9].iter().all(|(a, b)| a * a + b * b == 2), "{s:?}");
        for n in [1, 3, 10, 50, 150] {
            let s = slots(n);
            assert_eq!(s.len(), n);
            assert!(s.windows(2).all(|w| w[0].0.pow(2) + w[0].1.pow(2) <= w[1].0.pow(2) + w[1].1.pow(2)));
        }
        // Everything spawnable has a place in the list, once.
        for (k, kind) in Spawnable::ALL.into_iter().enumerate() {
            assert_eq!(kind.index(), k);
        }
        assert!(Loot::EVERY.into_iter().all(|l| Spawnable::ALL.contains(&Spawnable::Loot(l))));
    }
}
