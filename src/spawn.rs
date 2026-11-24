//! The spawn menu (Q): a picture of each thing over its name ([`crate::thumbs`]:
//! a creature as it looks on the side picked); pick something (its options
//! show: how many, which side, what it carries...), and Spawn puts it where
//! the crosshair points,
//! if there's room for it; a double click on it, or its number key, picks it
//! and spawns it at once. Creatures come as enemies or allies, and
//! walkers, flies and ghosts with a weapon if one is picked (ghosts carry
//! energy balls otherwise). While the menu is open
//! a wireframe shows where; a click on the world leaves the menu open beside
//! it, the wireframe still showing, and gives the mouse back to looking
//! round (Q brings it back to the menu). Right click while aiming (so, or
//! with the menu shut) spawns another of the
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
//! The structures: things built of props to knock down or set going
//! ([`crate::structures`]): towers of blocks, of planks and of bricks, a
//! brick wall, pyramids, a run of dominoes, a heap of crates dropped, balls
//! hung in a row from whatever's overhead, each as big as its options say,
//! standing where the crosshair points; and a bridge of planks on hinges,
//! from one right click to the next.
//!
//! The world's own: pieces put up as part of it (a block, a wall, a floor,
//! a slope, stairs, a pillar, an arch, a fence), and the terrain tools that
//! raise, lower, flatten and smooth the ground under a brush while right
//! click is held, or cut a hole in it: all of that is [`crate::edit`]'s.
//!
//! The tools that act on the player: possessing a creature
//! ([`crate::possess`]), the grappling hook and blink ([`crate::tools`]).
//!
//! Z takes back the last thing done: what was spawned (all of it, if
//! several came at once), the joint made, the piece put up or taken down,
//! the stroke of a brush, then the one before, and so on.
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
use crate::procedural::Mat;
use crate::procedural::additions::{Addition, Plan};
use crate::rooms::Fit;
use crate::structures::{self, Build};
use crate::vehicles::{self, Kind, Vehicle, VehicleAssets};
use crate::{CurrentWorld, GameState, PlayerSettings};

/// How far away things can be put.
pub const REACH: f32 = 60.0;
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

/// Things built of props, to knock down or set going
/// ([`crate::structures`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Structure {
    Tower,
    PlankTower,
    BrickTower,
    BrickWall,
    Pyramid,
    Triangle,
    Dominoes,
    Heap,
    Pendulums,
    Bridge,
}

impl Structure {
    pub const ALL: [Structure; 10] = [
        Structure::Tower,
        Structure::PlankTower,
        Structure::BrickTower,
        Structure::BrickWall,
        Structure::Pyramid,
        Structure::Triangle,
        Structure::Dominoes,
        Structure::Heap,
        Structure::Pendulums,
        Structure::Bridge,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Structure::Tower => "Tower",
            Structure::PlankTower => "Plank tower",
            Structure::BrickTower => "Brick tower",
            Structure::BrickWall => "Brick wall",
            Structure::Pyramid => "Pyramid",
            Structure::Triangle => "Triangle",
            Structure::Dominoes => "Dominoes",
            Structure::Heap => "Heap",
            Structure::Pendulums => "Pendulums",
            Structure::Bridge => "Plank bridge",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Structure::Tower => "a tower of blocks, so many across each way and so many high: knock it down",
            Structure::PlankTower => "planks three to a layer, each layer across the one under it",
            Structure::BrickTower => "a square tower laid like brickwork, hollow inside",
            Structure::BrickWall => "a wall of bricks across the view, every other course half a brick along",
            Structure::Pyramid => "a pyramid of blocks, each layer a block less each way",
            Structure::Triangle => "a flat pyramid one block deep, across the view",
            Structure::Dominoes => "a winding run of dominoes away from you: tip the first",
            Structure::Heap => "a heap of crates, dropped from a little way up",
            Structure::Pendulums => "balls in a row on ropes, hung from whatever's overhead: lift one and let go",
            Structure::Bridge => "a bridge of planks on hinges: right click where it starts, then where it's to reach",
        }
    }

    /// Built as `s` has it, on the ground at `at` turned `yaw` (the
    /// pendulums: hung from `at`; the bridge isn't built here, having two
    /// ends: [`span`]).
    pub fn build(self, s: &SpawnSettings, at: Vec3, yaw: f32, rng: &mut crate::maze::Rng) -> Build {
        let (wide, high, block, stuff) = (s.wide.max(1), s.high.max(1), s.block.max(0.05), s.stuff);
        match self {
            Structure::Tower => structures::stack(at, wide, high, block, stuff, yaw),
            Structure::PlankTower => structures::crisscross(at, high, block * 3.0, stuff, yaw),
            Structure::BrickTower => structures::brick_tower(at, wide.max(2), high, block, stuff, yaw),
            Structure::BrickWall => structures::wall(at, wide, high, block, stuff, yaw),
            Structure::Pyramid => structures::pyramid(at, wide, block, stuff, yaw),
            Structure::Triangle => structures::triangle(at, wide, block, stuff, yaw),
            Structure::Dominoes => structures::dominoes(at, s.many.max(2), Vec3::new(block * 0.2, block, block * 0.5), block * 0.6, 0.5, stuff, yaw),
            Structure::Heap => structures::heap(at, s.many.max(1), block, DROP, stuff, rng),
            Structure::Pendulums => structures::pendulums(at, Quat::from_rotation_y(yaw) * Vec3::X, wide, block * 0.5, s.long, stuff),
            Structure::Bridge => Build::default(),
        }
    }
}

/// A heap's crates are dropped from this far up (m); a bridge's planks are
/// about this long and this thick, and it's no longer than this.
const DROP: f32 = 3.0;
const PLANK: (f32, f32) = (0.45, 0.08);
const SPAN: f32 = 80.0;
/// A structure's stood on the highest ground under it, looked for this far
/// above and below where the crosshair points; on ground rougher than
/// this (m), its pieces are awake from the start (they settle, or fall);
/// what the pendulums hang from is looked for this far overhead.
const GROUND: f32 = 3.0;
const ROUGH: f32 = 0.03;
const OVERHEAD: f32 = 40.0;

/// The terrain tools' brushes ([`crate::edit`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Brush {
    Raise,
    Lower,
    Flatten,
    Smooth,
}

impl Brush {
    pub const ALL: [Brush; 4] = [Brush::Raise, Brush::Lower, Brush::Flatten, Brush::Smooth];

    pub fn name(self) -> &'static str {
        match self {
            Brush::Raise => "Raise",
            Brush::Lower => "Lower",
            Brush::Flatten => "Flatten",
            Brush::Smooth => "Smooth",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Brush::Raise => "hold right click to raise the ground under the brush, and whatever stands on it",
            Brush::Lower => "hold right click to lower the ground under the brush: a pit, a trench, a moat",
            Brush::Flatten => "hold right click to bring the ground under the brush to the height it has where you first clicked",
            Brush::Smooth => "hold right click to wear down the bumps and fill the dips under the brush",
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
    /// Something built of props.
    Structure(Structure),
    /// A piece of the world to put up, and the tool that takes one down
    /// ([`crate::edit`]).
    Addition(Addition),
    Erase,
    /// The terrain tools: a brush that reshapes the ground while right
    /// click's held, and a ball cut out of the world at a click.
    Brush(Brush),
    Cut,
    /// The tools that change buildings' rooms ([`crate::rooms`]).
    Fit(Fit),
}

impl Spawnable {
    pub const COUNT: usize = 1
        + Species::COUNT
        + Kind::ALL.len()
        + Loot::EVERY.len()
        + PropKind::ALL.len()
        + Joint::ALL.len()
        + Structure::ALL.len()
        + Addition::ALL.len()
        + Fit::ALL.len()
        + Brush::ALL.len()
        + 6;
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
        Spawnable::Structure(Structure::Tower),
        Spawnable::Structure(Structure::PlankTower),
        Spawnable::Structure(Structure::BrickTower),
        Spawnable::Structure(Structure::BrickWall),
        Spawnable::Structure(Structure::Pyramid),
        Spawnable::Structure(Structure::Triangle),
        Spawnable::Structure(Structure::Dominoes),
        Spawnable::Structure(Structure::Heap),
        Spawnable::Structure(Structure::Pendulums),
        Spawnable::Structure(Structure::Bridge),
        Spawnable::Addition(Addition::Block),
        Spawnable::Addition(Addition::Wall),
        Spawnable::Addition(Addition::Floor),
        Spawnable::Addition(Addition::Slope),
        Spawnable::Addition(Addition::Stairs),
        Spawnable::Addition(Addition::Pillar),
        Spawnable::Addition(Addition::Arch),
        Spawnable::Addition(Addition::Fence),
        Spawnable::Erase,
        Spawnable::Fit(Fit::Room),
        Spawnable::Fit(Fit::Wall),
        Spawnable::Fit(Fit::Stairs),
        Spawnable::Fit(Fit::Doorway),
        Spawnable::Fit(Fit::Window),
        Spawnable::Fit(Fit::Remove),
        Spawnable::Brush(Brush::Raise),
        Spawnable::Brush(Brush::Lower),
        Spawnable::Brush(Brush::Flatten),
        Spawnable::Brush(Brush::Smooth),
        Spawnable::Cut,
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
            Spawnable::Structure(structure) => structure.name(),
            Spawnable::Addition(piece) => piece.name(),
            Spawnable::Erase => "Erase",
            Spawnable::Brush(brush) => brush.name(),
            Spawnable::Cut => "Cut",
            Spawnable::Fit(tool) => tool.name(),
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
            Spawnable::Structure(structure) => structure.about(),
            Spawnable::Addition(piece) => piece.about(),
            Spawnable::Erase => "right click a piece you've put up (a wall, a floor, stairs...) to take it down",
            Spawnable::Brush(brush) => brush.about(),
            Spawnable::Cut => "right click to cut a ball out of the world where the crosshair points: a hole in the ground, a way through a wall",
            Spawnable::Fit(tool) => tool.about(),
        }
    }

    /// A tool that does something to what's there (or takes more than one
    /// click to put something down), rather than put something down.
    pub fn tool(self) -> bool {
        let old = matches!(self, Spawnable::Joint(_) | Spawnable::Unjoin | Spawnable::Possess | Spawnable::Grapple | Spawnable::Blink);
        old || matches!(self, Spawnable::Structure(Structure::Bridge) | Spawnable::Erase | Spawnable::Brush(_) | Spawnable::Cut | Spawnable::Fit(_))
    }

    /// A tool that sees to its own clicks (and holds), rather than acting
    /// once a click through [`SpawnSettings::request`].
    pub fn own_clicks(self) -> bool {
        matches!(self, Spawnable::Possess | Spawnable::Grapple | Spawnable::Blink | Spawnable::Brush(_))
    }

    /// One that changes the world itself: [`crate::edit`] sees to it.
    pub fn edits(self) -> bool {
        matches!(self, Spawnable::Addition(_) | Spawnable::Erase | Spawnable::Brush(_) | Spawnable::Cut | Spawnable::Fit(_))
    }

    /// One a click puts down just once, however long it's held (and never
    /// several at a time): something built, a piece of the world.
    pub fn single(self) -> bool {
        matches!(self, Spawnable::Structure(_) | Spawnable::Addition(_))
    }

    /// One that can be dragged to size ([`SpawnSettings::drag`]): a piece
    /// of the world or a room (over the ground: across the view is how
    /// wide it is, and away how long), a doorway or a window (along its
    /// wall, and up).
    pub fn drags(self) -> bool {
        matches!(self, Spawnable::Addition(_) | Spawnable::Fit(Fit::Room | Fit::Doorway | Fit::Window))
    }

    /// How far apart to put several at once (m).
    fn spacing(self, shape: Shape) -> f32 {
        match self {
            Spawnable::Cube | Spawnable::Prop(_) => shape.size() + 0.3,
            Spawnable::Joint(_) | Spawnable::Unjoin | Spawnable::Possess | Spawnable::Grapple | Spawnable::Blink => 1.0,
            Spawnable::Structure(_) | Spawnable::Addition(_) | Spawnable::Erase | Spawnable::Brush(_) | Spawnable::Cut | Spawnable::Fit(_) => 1.0,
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
    Structures,
    Building,
    Rooms,
    Terrain,
    Tools,
}

impl SpawnPage {
    pub const ALL: [SpawnPage; 12] = [
        SpawnPage::Creatures,
        SpawnPage::Wildlife,
        SpawnPage::Vehicles,
        SpawnPage::Weapons,
        SpawnPage::Supplies,
        SpawnPage::Props,
        SpawnPage::Joints,
        SpawnPage::Structures,
        SpawnPage::Building,
        SpawnPage::Rooms,
        SpawnPage::Terrain,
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
            SpawnPage::Structures => "Structures",
            SpawnPage::Building => "Building",
            SpawnPage::Rooms => "Rooms",
            SpawnPage::Terrain => "Terrain",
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
            Spawnable::Structure(_) => SpawnPage::Structures,
            Spawnable::Addition(_) | Spawnable::Erase => SpawnPage::Building,
            Spawnable::Brush(_) | Spawnable::Cut => SpawnPage::Terrain,
            Spawnable::Fit(_) => SpawnPage::Rooms,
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
    /// The structures: how many blocks (or bricks) across and how many
    /// high, how big a block is (m), how many of what's counted out
    /// (dominoes, a heap's crates), and how wide a bridge's deck is (m);
    /// where the bridge being made starts.
    pub wide: u32,
    pub high: u32,
    pub block: f32,
    pub many: u32,
    pub deck: f32,
    pub from: Option<Vec3>,
    /// The pieces of the world: what they look made of, how big (across,
    /// up and away, m), how thick a wall or a floor, how far above where
    /// the crosshair points they go, and whether they're squared up (turned
    /// to the nearest eighth of a turn, on a grid of half metres).
    pub mat: Mat,
    pub span: Vec3,
    pub thick: f32,
    pub lift: f32,
    pub snap: bool,
    /// Whether the tools that can be are dragged to size: what's put up
    /// goes from where the right button's pressed to where it's let go
    /// ([`Spawnable::drags`]). The sight (from where, which way) when the
    /// button went down, while it's held; and, with the tool asked for as
    /// it's let go, that again: what the tool's to take as dragged from.
    pub drag: bool,
    pub pressed: Option<(Vec3, Vec3)>,
    pub dragged: Option<(Vec3, Vec3)>,
    /// How big what's being dragged out is by now, to be said by the
    /// crosshair (set by whichever tool it is, as it shows what it would
    /// do).
    pub readout: Option<String>,
    /// The terrain tools: how far the brush reaches (m), and how fast it
    /// works (m/s, raising and lowering).
    pub brush: f32,
    pub strength: f32,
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
    /// What's been done, latest last, and take back the latest now (Z);
    /// and what's been taken back that [`crate::edit`] is to see to.
    pub history: Vec<Undo>,
    pub undo: bool,
    pub unmade: Vec<Undo>,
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
            wide: 3,
            high: 8,
            block: 0.5,
            many: 24,
            deck: 1.6,
            from: None,
            mat: Mat::Stone,
            span: Vec3::new(4.0, 3.0, 4.0),
            thick: 0.3,
            lift: 0.0,
            snap: false,
            drag: true,
            pressed: None,
            dragged: None,
            readout: None,
            brush: 4.0,
            strength: 4.0,
            page: SpawnPage::default(),
            filter: String::new(),
            recent: Vec::new(),
            request: None,
            clear: false,
            history: Vec::new(),
            undo: false,
            unmade: Vec::new(),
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
    /// A piece of the world taken down (as it was planned, and the entity
    /// it was), and a stroke of a terrain tool (by its number):
    /// [`crate::edit`] puts them back.
    Erased(Plan, Entity),
    Shaped(u32),
    /// A building changed by a room tool (which, and as it was before):
    /// [`crate::rooms`] puts it back.
    Fitted(usize, Box<crate::procedural::building::Building>),
}

/// The most things done that Z can take back.
const UNDOS: usize = 200;

pub struct SpawnPlugin;

impl Plugin for SpawnPlugin {
    fn build(&self, app: &mut App) {
        // (What changes the world itself is [`crate::edit`]'s: after what's
        // asked for and taken back here is known.)
        app.init_resource::<SpawnSettings>()
            .init_resource::<crate::edit::Edits>()
            .init_gizmo_group::<crate::rooms::Through>()
            .add_systems(Startup, crate::rooms::through)
            .add_systems(Update, (keys, spawn, crate::rooms::work, crate::edit::work, crate::edit::solidify, preview, crate::edit::show, crate::rooms::show).chain().after(PhysicsSet));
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
    if settings.pressed.is_none() && settings.readout.is_some() {
        settings.readout = None;
    }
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
    if game.in_spawn_menu() {
        for (key, kind) in digits.into_iter().zip(settings.shown()) {
            if keys.just_pressed(key) {
                settings.pick(kind);
                settings.spawn_chosen();
            }
        }
    }
    // (Driving a creature, right click is its special move.)
    let held = mouse.pressed(MouseButton::Right)
        && game.aiming()
        && !player_settings.weapon.uses_right_click()
        && possession.creature.is_none();
    // The tools act once a click (possessing, the hook, blinking and the
    // brushes see to their own); and a click builds one structure, or puts
    // up one piece of the world, however long it's held.
    if settings.chosen.own_clicks() {
        return;
    }
    if settings.chosen.tool() || settings.chosen.single() {
        if !(settings.drag && settings.chosen.drags()) {
            settings.pressed = None;
            if held && mouse.just_pressed(MouseButton::Right) {
                settings.request = Some(settings.chosen);
            }
        } else if held && mouse.just_pressed(MouseButton::Right) {
            // Dragged to size: it's put up as the button's let go, from
            // where it went down to where the crosshair is by then.
            settings.pressed = Some(player.sight());
        } else if !held
            && let Some(from) = settings.pressed.take()
            && mouse.just_released(MouseButton::Right)
            && game.aiming()
        {
            (settings.dragged, settings.request) = (Some(from), Some(settings.chosen));
        }
        return;
    }
    settings.pressed = None;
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
    aim_along(world, player.sight())
}

/// [`aim`], along a sight (from where, which way) that needn't be the
/// player's now.
pub fn aim_along(world: &mut CollisionWorld, (eye, dir): (Vec3, Vec3)) -> (Vec3, Vec3) {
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
        // (Built, put up and reshaped in ways of their own: [`erect`],
        // [`crate::edit`].)
        Spawnable::Structure(_) | Spawnable::Addition(_) | Spawnable::Erase | Spawnable::Brush(_) | Spawnable::Cut | Spawnable::Fit(_) => None,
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
        let settings = &mut *settings;
        let note = undo(&mut commands, &mut settings.history, &mut settings.unmade, &mut props, &spawned);
        settings.note = Some((note, 2.0));
    }
    // The first thing for a joint went, or another tool was picked; the
    // same for a bridge's first end.
    if settings.first.is_some_and(|(e, ..)| bodies.get(e).is_err() || !matches!(settings.chosen, Spawnable::Joint(_))) {
        settings.first = None;
    }
    if settings.chosen != Spawnable::Structure(Structure::Bridge) {
        settings.from = None;
    }
    // (What changes the world itself is [`crate::edit`]'s to see to.)
    let Some(kind) = settings.request.filter(|k| !k.edits()) else { return };
    settings.request = None;
    if let Spawnable::Structure(structure) = kind {
        let Some(prop_assets) = prop_assets else { return };
        // A bridge, from one click to the next; anything else, where the
        // crosshair points.
        let built = match structure {
            Structure::Bridge => span(&mut settings, &mut world, &player),
            _ => erect(structure, &settings, &mut world, &player, &mut rng.0).map_err(str::to_string),
        };
        settings.note = match built {
            Ok(built) => {
                let made = props::build(&mut commands, &prop_assets, &mut meshes, &mut props, &built);
                for e in &made {
                    commands.entity(*e).insert(Spawned(kind));
                }
                remember(&mut settings.history, Undo::Spawned(kind, made));
                None
            }
            Err(why) => Some((why, 3.0)),
        };
        return;
    }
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
            Spawnable::Structure(_) | Spawnable::Addition(_) | Spawnable::Erase | Spawnable::Brush(_) | Spawnable::Cut | Spawnable::Fit(_) => return,
        };
        commands.entity(entity).insert(Spawned(kind));
        made.push(entity);
    }
    if !made.is_empty() {
        remember(&mut settings.history, Undo::Spawned(kind, made));
    }
}

/// Keeps `done` to take back, forgetting the oldest past [`UNDOS`].
pub(crate) fn remember(history: &mut Vec<Undo>, done: Undo) {
    history.push(done);
    if history.len() > UNDOS {
        history.remove(0);
    }
}

/// Takes back the latest thing done that's still there (what was spawned
/// may have gone since, killed or removed): what to say about it. What
/// was done to the world itself goes into `unmade`, for [`crate::edit`]
/// to put back.
fn undo(commands: &mut Commands, history: &mut Vec<Undo>, unmade: &mut Vec<Undo>, props: &mut Props, spawned: &Query<(Entity, &Spawned)>) -> String {
    while let Some(done) = history.pop() {
        match done {
            Undo::Erased(plan, was) => {
                let name = plan.kind.name().to_lowercase();
                unmade.push(Undo::Erased(plan, was));
                return format!("Put the {name} back");
            }
            Undo::Shaped(stroke) => {
                unmade.push(Undo::Shaped(stroke));
                return "Took back the reshaping".to_string();
            }
            Undo::Fitted(building, was) => {
                unmade.push(Undo::Fitted(building, was));
                return "Put the building back as it was".to_string();
            }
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

/// `structure` built where the crosshair points, as the options say: stood
/// on the highest ground under it there, clear of everything and of the
/// player (the pendulums hung from whatever's overhead); or why not.
pub fn erect(structure: Structure, s: &SpawnSettings, world: &mut CollisionWorld, player: &Player, rng: &mut crate::maze::Rng) -> Result<Build, &'static str> {
    let (eye, dir) = player.sight();
    let Some(hit) = world.ray(eye, eye + dir * REACH) else { return Err("Nothing there to build on") };
    let point = eye + dir * (REACH * hit.t);
    let normal = if hit.normal.dot(dir) > 0.0 { -hit.normal } else { hit.normal };
    let mut built = if structure == Structure::Pendulums {
        // From the underside the crosshair's on, or the first one overhead.
        let anchor = if normal.y < -0.5 {
            point
        } else {
            let from = point + normal * 0.05 + Vec3::Y * 0.05;
            let over = world.raycast_static(from, from + Vec3::Y * OVERHEAD).filter(|(_, n)| n.y < -0.3);
            let Some((t, _)) = over else { return Err("Nothing overhead to hang them from: a ceiling, a bridge, a floor put up with some lift") };
            from + Vec3::Y * (OVERHEAD * t)
        };
        structure.build(s, anchor, player.yaw, rng)
    } else {
        // On the floor the crosshair's on, or the one under where it is on
        // a wall.
        let at = if normal.y > 0.5 {
            point
        } else {
            let from = point + normal * 0.3;
            let Some((t, _)) = world.raycast_static(from, from - Vec3::Y * 30.0).filter(|(_, n)| n.y > 0.5) else { return Err("Nothing to stand it on there") };
            from - Vec3::Y * (30.0 * t)
        };
        let mut built = structure.build(s, at, player.yaw, rng);
        // Up onto the highest of the ground under it; asleep only on
        // ground flat enough to stand on as built.
        let (lo, hi) = built.footprint();
        let mut ground: Vec<Option<f32>> = Vec::new();
        for k in 0..25 {
            let p = lo + (hi - lo) * Vec2::new((k % 5) as f32, (k / 5) as f32) / 4.0;
            let from = Vec3::new(p.x, at.y + GROUND, p.y);
            ground.push(world.raycast_static(from, from - Vec3::Y * (2.0 * GROUND)).map(|(t, _)| at.y + GROUND * (1.0 - 2.0 * t)));
        }
        let top = ground.iter().flatten().copied().fold(at.y, f32::max);
        let rough = ground.iter().any(|g| g.is_none_or(|g| top - g > ROUGH));
        for piece in &mut built.pieces {
            piece.pos.y += top - at.y;
            piece.asleep &= !rough;
        }
        built
    };
    if built.pieces.is_empty() {
        return Err("Nothing to build");
    }
    // Room for every piece of it: clear of the world, of what's about, and
    // of the player.
    let (p0, p1) = match player.mode {
        MoveMode::Walk => (player.pos - Vec3::Y * HALF, player.pos + Vec3::Y * HALF),
        _ => (player.pos, player.pos),
    };
    let mut scratch = Vec::new();
    for piece in &mut built.pieces {
        let obb = piece.obb();
        let (ps, pb) = closest_segment_box(p0, p1, &obb);
        let clear = player.mode == MoveMode::Noclip || ps.distance(pb) > RADIUS + 0.05;
        if !clear || physics::overlaps(world, &obb, &mut scratch) {
            return Err("No room there");
        }
    }
    Ok(built)
}

/// The bridge tool used: the first click is where it starts, the second
/// where it reaches (built then, lying on what's there at either end); or
/// what to say instead.
fn span(settings: &mut SpawnSettings, world: &mut CollisionWorld, player: &Player) -> Result<Build, String> {
    let (eye, dir) = player.sight();
    let Some(hit) = world.ray(eye, eye + dir * REACH) else { return Err("Nothing there".to_string()) };
    let point = eye + dir * (REACH * hit.t);
    let Some(from) = settings.from.take() else {
        settings.from = Some(point);
        return Err("Plank bridge: now right click where it's to reach".to_string());
    };
    let long = from.distance(point);
    if long < 2.0 * PLANK.0 {
        settings.from = Some(from);
        return Err("Pick somewhere further off for it to reach".to_string());
    }
    if long > SPAN {
        return Err(format!("Too far for a bridge: {long:.0} m ({SPAN:.0} at most)"));
    }
    // (Its deck's top a little over the two points, so its ends lie on
    // what they were clicked on, not in it.)
    let over = Vec3::Y * (PLANK.1 + 0.03);
    let planks = (long / PLANK.0).round().max(2.0) as u32;
    Ok(structures::bridge(from + over, point + over, planks, settings.deck.max(0.2), PLANK.1, settings.stuff))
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
    // A bridge's first end, to the crosshair.
    if let Some(from) = settings.from {
        let to = pointed(&mut world, &player, &props).map_or(player.sight().0 + player.sight().1 * 5.0, |p| p.1);
        gizmos.line(from, to, Color::srgb(1.0, 0.85, 0.3));
        gizmos.sphere(Isometry3d::from_translation(from), 0.08, Color::srgb(1.0, 0.85, 0.3));
    }
    // (What changes the world is shown by [`crate::edit`].)
    if !game.spawn_menu || kind.tool() || kind.edits() {
        return;
    }
    if let Spawnable::Structure(structure) = kind {
        // Each piece's box where it would go (the box round them all, if
        // there are a great many); a cross, if it can't go there.
        match erect(structure, &settings, &mut world, &player, &mut crate::maze::Rng::new(1)) {
            Ok(built) if built.pieces.len() <= OUTLINED => {
                for p in &built.pieces {
                    gizmos.cube(Transform { translation: p.pos, rotation: p.rot, scale: p.shape.form().1 * 2.0 }, good);
                }
            }
            Ok(built) => {
                let ((lo, hi), top) = (built.footprint(), built.top());
                let low = built.pieces.iter().map(|p| p.pos.y - p.extent().y).fold(f32::MAX, f32::min);
                let (middle, size) = (Vec3::new((lo.x + hi.x) * 0.5, (low + top) * 0.5, (lo.y + hi.y) * 0.5), Vec3::new(hi.x - lo.x, top - low, hi.y - lo.y));
                gizmos.cube(Transform { translation: middle, rotation: Quat::IDENTITY, scale: size }, good);
            }
            Err(_) => {
                let target = aim(&mut world, &player);
                gizmos.cross(Isometry3d::from_translation(target.0), 0.3, Color::srgb(1.0, 0.35, 0.3));
            }
        }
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
            Spawnable::Structure(_) | Spawnable::Addition(_) | Spawnable::Erase | Spawnable::Brush(_) | Spawnable::Cut | Spawnable::Fit(_) => {}
        }
    }
}

/// A structure of more pieces than this is shown, before it's built, as
/// the box round all of it.
const OUTLINED: usize = 160;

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

    /// A floor 60 m square at `y`, facing up; and a body stood on a floor
    /// at 0, at the origin, looking along -z and down a little.
    fn floor(y: f32) -> Vec<[Vec3; 3]> {
        let p = |x: f32, z: f32| Vec3::new(x, y, z);
        vec![[p(-30.0, -30.0), p(-30.0, 30.0), p(30.0, 30.0)], [p(-30.0, -30.0), p(30.0, 30.0), p(30.0, -30.0)]]
    }

    fn onlooker() -> Player {
        let mut player = Player::default();
        player.place(Vec3::new(0.0, 1.7, 0.0), Vec3::NEG_Z);
        player.pitch = -0.2;
        player
    }

    #[test]
    fn the_new_pages_hold_what_is_built_put_up_and_reshaped_and_every_name_is_its_own() {
        use Spawnable::{Addition as Piece, Brush as Tool, Structure as Built};
        assert_eq!(SpawnPage::Structures.items().len(), Structure::ALL.len());
        assert_eq!(SpawnPage::Building.items().len(), Addition::ALL.len() + 1);
        assert_eq!(SpawnPage::Terrain.items(), [Tool(Brush::Raise), Tool(Brush::Lower), Tool(Brush::Flatten), Tool(Brush::Smooth), Spawnable::Cut]);
        assert_eq!(SpawnPage::Rooms.items(), Fit::ALL.map(Spawnable::Fit));
        assert_eq!([SpawnPage::named("struct"), SpawnPage::named("BUILD"), SpawnPage::named("terrain"), SpawnPage::named("tools")], [Some(SpawnPage::Structures), Some(SpawnPage::Building), Some(SpawnPage::Terrain), Some(SpawnPage::Tools)]);
        assert_eq!(SpawnPage::named("rooms"), Some(SpawnPage::Rooms));
        // By name (as the harness picks them, and the box finds them):
        // none of them called what anything else is, whatever's done with
        // spaces and capitals.
        let plain = |k: &Spawnable| k.name().replace(' ', "").to_lowercase();
        for a in Spawnable::ALL.iter().filter(|k| matches!(k, Built(_) | Piece(_) | Tool(_) | Spawnable::Erase | Spawnable::Cut | Spawnable::Fit(_))) {
            assert_eq!(Spawnable::ALL.iter().filter(|b| plain(a) == plain(b)).count(), 1, "more than one called {}", a.name());
        }
        // What a click does with each: a structure or a piece once, however
        // long it's held; the bridge, Erase, Cut and the room tools as
        // tools, a click each; the brushes for themselves; the world's own
        // left to the world's tools.
        for kind in Spawnable::ALL {
            let (built, piece, brush, fit) = (matches!(kind, Built(_)), matches!(kind, Piece(_)), matches!(kind, Tool(_)), matches!(kind, Spawnable::Fit(_)));
            let bridge = kind == Built(Structure::Bridge);
            assert_eq!(kind.single(), built || piece, "{kind:?}");
            assert_eq!(kind.edits(), piece || brush || fit || matches!(kind, Spawnable::Erase | Spawnable::Cut), "{kind:?}");
            assert!(!brush || (kind.tool() && kind.own_clicks()), "{kind:?}");
            assert!(!(bridge || fit || matches!(kind, Spawnable::Erase | Spawnable::Cut)) || (kind.tool() && !kind.own_clicks()), "{kind:?}");
            assert!(!(built && !bridge || piece) || !kind.tool(), "{kind:?}");
        }
        let mut s = SpawnSettings::default();
        s.pick(Piece(Addition::Wall));
        s.spawn_chosen();
        assert_eq!(s.request.take(), Some(Piece(Addition::Wall)));
        s.pick(Tool(Brush::Raise));
        s.spawn_chosen();
        assert!(s.request.is_none());
    }

    #[test]
    fn structures_stand_where_the_crosshair_points_if_there_is_room() {
        let mut rng = crate::maze::Rng::new(4);
        let mut world = CollisionWorld::new(floor(0.0), 2.0);
        let player = onlooker();
        let s = SpawnSettings { wide: 3, high: 8, block: 0.5, many: 12, ..default() };
        // (The crosshair's on the floor 1.7 m down at a fifth of a radian:
        // about 8.4 m ahead.)
        let ahead = -1.7 / 0.2f32.tan();
        for structure in Structure::ALL.into_iter().filter(|s| !matches!(s, Structure::Bridge | Structure::Pendulums)) {
            let built = erect(structure, &s, &mut world, &player, &mut rng).unwrap_or_else(|why| panic!("{structure:?}: {why}"));
            let (lo, hi) = built.footprint();
            let low = built.pieces.iter().map(|p| p.pos.y - p.extent().y).fold(f32::MAX, f32::min);
            assert!(!built.pieces.is_empty() && built.links.is_empty(), "{structure:?}");
            // On the floor (a heap over it, to drop), about where it was
            // aimed (a run of dominoes: from there on), asleep if it stands.
            let dropped = structure == Structure::Heap;
            assert!(if dropped { low > 2.5 } else { low.abs() < 1e-3 }, "{structure:?}: its lowest at {low}");
            assert!(lo.x < 0.3 && hi.x > -0.3 && lo.y < ahead + 0.5 && hi.y > ahead - 0.5, "{structure:?}: from {lo} to {hi}");
            assert!(built.pieces.iter().all(|p| p.asleep != dropped), "{structure:?}");
        }
        let tower = erect(Structure::Tower, &s, &mut world, &player, &mut rng).unwrap();
        assert_eq!((tower.pieces.len(), tower.top()), (72, 4.0));
        // On ground that isn't level it stands on the highest of it, awake.
        let slope: Vec<[Vec3; 3]> = floor(0.0).into_iter().map(|t| t.map(|p| Vec3::new(p.x, -0.1 * p.z, p.z))).collect();
        let mut hill = CollisionWorld::new(slope, 2.0);
        let leaning = erect(Structure::Tower, &s, &mut hill, &player, &mut rng).unwrap();
        let (lo, hi) = leaning.footprint();
        let low = leaning.pieces.iter().map(|p| p.pos.y - p.extent().y).fold(f32::MAX, f32::min);
        assert!((low - (-0.1 * lo.y)).abs() < 0.02 && hi.y > lo.y && leaning.pieces.iter().all(|p| !p.asleep), "its lowest at {low}, from {lo} to {hi}");
        // Something in the way, or the player: no room. Nothing in reach:
        // nothing to build on.
        let (form, half) = Shape::Box(Vec3::splat(1.0)).form();
        world.boxes_mut().push(Obb { pos: Vec3::new(0.0, 0.5, ahead), rot: Quat::IDENTITY, half, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 30.0, form });
        assert_eq!(erect(Structure::Pyramid, &s, &mut world, &player, &mut rng), Err("No room there"));
        world.boxes_mut().clear();
        let mut down = onlooker();
        down.pitch = -1.45;
        assert_eq!(erect(Structure::Tower, &s, &mut world, &down, &mut rng), Err("No room there"));
        down.pitch = 0.5;
        assert_eq!(erect(Structure::Tower, &s, &mut world, &down, &mut rng), Err("Nothing there to build on"));
        // Pendulums hang from what's overhead: under open sky, they don't;
        // under a ceiling (from the floor under it, or looking up at it),
        // on ropes from it, clear of the floor.
        assert!(erect(Structure::Pendulums, &s, &mut world, &player, &mut rng).is_err_and(|why| why.starts_with("Nothing overhead")));
        let mut hall = floor(0.0);
        hall.extend(floor(5.0).into_iter().map(|[a, b, c]| [a, c, b]));
        let mut world = CollisionWorld::new(hall, 2.0);
        let s = SpawnSettings { wide: 5, block: 0.6, long: 2.0, ..default() };
        for pitch in [-0.2, 0.4] {
            let mut player = onlooker();
            player.pitch = pitch;
            let hung = erect(Structure::Pendulums, &s, &mut world, &player, &mut rng).unwrap();
            assert_eq!((hung.pieces.len(), hung.links.len()), (5, 5));
            assert!(hung.links.iter().all(|l| l.kind == Joint::Rope && l.b.piece.is_none() && (l.b.point.y - 5.0).abs() < 1e-3 && (l.a.point.distance(l.b.point) - 2.0).abs() < 1e-3));
            assert!(hung.pieces.iter().all(|p| (p.pos.y - (5.0 - 2.0 - 0.3)).abs() < 1e-3 && p.shape == Shape::Ball(0.3)));
        }
    }

    #[test]
    fn a_bridge_goes_from_one_click_to_the_next() {
        // Two banks 6 m apart, the far one half a metre higher: clicked on
        // the near edge, then (looking further out) on the far one.
        let bank = |z0: f32, z1: f32, y: f32| {
            let p = |x: f32, z: f32| Vec3::new(x, y, z);
            [[p(-20.0, z0), p(-20.0, z1), p(20.0, z1)], [p(-20.0, z0), p(20.0, z1), p(20.0, z0)]]
        };
        let mut world = CollisionWorld::new([bank(-4.0, 10.0, 0.0), bank(-30.0, -10.0, 0.5)].concat(), 2.0);
        let mut s = SpawnSettings { chosen: Spawnable::Structure(Structure::Bridge), deck: 2.0, ..default() };
        let mut player = onlooker();
        player.pitch = -(1.7f32 / 3.5).atan();
        assert_eq!(span(&mut s, &mut world, &player), Err("Plank bridge: now right click where it's to reach".to_string()));
        let from = s.from.expect("a first end");
        assert!(from.distance(Vec3::new(0.0, 0.0, -3.5)) < 0.01, "{from}");
        // (Clicked again in the same place: too near; the first end's kept.)
        assert!(span(&mut s, &mut world, &player).is_err() && s.from == Some(from));
        player.pitch = -(1.2f32 / 11.0).atan();
        let built = span(&mut s, &mut world, &player).unwrap();
        let to = Vec3::new(0.0, 0.5, -11.0);
        let long = from.distance(to);
        assert!(s.from.is_none() && built.pieces.len() == (long / PLANK.0).round() as usize && built.links.len() == built.pieces.len() + 1, "{} planks", built.pieces.len());
        // Hinged to the world at either end, where they were clicked (a
        // plank's thickness over); the planks 2 m wide, end to end between.
        let (first, last) = (built.links[0], built.links[built.links.len() - 1]);
        assert!(first.b.piece.is_none() && last.b.piece.is_none() && first.kind == Joint::Hinge);
        assert!(first.a.point.distance(from + Vec3::Y * 0.07) < 0.05 && last.a.point.distance(to + Vec3::Y * 0.07) < 0.05, "{} {}", first.a.point, last.a.point);
        for (k, p) in built.pieces.iter().enumerate() {
            let Shape::Box(size) = p.shape else { panic!("a plank that's no box") };
            assert!((size.z - 2.0).abs() < 1e-4 && (size.x - long / built.pieces.len() as f32).abs() < 0.07, "{size}");
            assert!(k == 0 || (p.pos.distance(built.pieces[k - 1].pos) - long / built.pieces.len() as f32).abs() < 1e-3);
            assert!((p.rot * Vec3::X).dot((to - from).normalize()) > 0.999 && (p.rot * Vec3::Z).y.abs() < 1e-4);
        }
        // Begun too far off (and walked away from) for one; and with the
        // crosshair on nothing, the first end's kept for another go.
        s.from = Some(Vec3::new(0.0, 0.0, 95.0));
        assert!(span(&mut s, &mut world, &player).is_err_and(|why| why.starts_with("Too far")) && s.from.is_none());
        s.from = Some(from);
        player.pitch = 0.6;
        assert!(span(&mut s, &mut world, &player) == Err("Nothing there".to_string()) && s.from == Some(from));
    }

    #[test]
    fn a_tower_built_from_the_menu_stands_and_one_on_a_slope_comes_down() {
        // As the props' simulation has it: the tower's blocks where they
        // were stood after three seconds; on a hillside, well away.
        let stands = |tris: Vec<[Vec3; 3]>| {
            let mut world = CollisionWorld::new(tris.clone(), 2.0);
            let s = SpawnSettings { wide: 2, high: 10, block: 0.5, stuff: Stuff::Wood, ..default() };
            let built = erect(Structure::Tower, &s, &mut world, &onlooker(), &mut crate::maze::Rng::new(1)).unwrap();
            let mut physics = crate::physics::Physics::new();
            physics.set_world(&tris);
            let bodies: Vec<_> = built.pieces.iter().map(|p| physics.add_built(p.shape, p.stuff, p.pos, p.rot, p.asleep)).collect();
            physics.settle();
            (0..180).for_each(|_| physics.step(1.0 / 60.0));
            let moved = bodies.iter().zip(&built.pieces).map(|(b, p)| physics.pose(*b).unwrap().0.distance(p.pos)).fold(0.0, f32::max);
            (moved, built.pieces.iter().all(|p| p.asleep))
        };
        let (moved, asleep) = stands(floor(0.0));
        assert!(moved < 0.02 && asleep, "on the flat, a block {moved} m from where it stood");
        let steep: Vec<[Vec3; 3]> = floor(0.0).into_iter().map(|t| t.map(|p| Vec3::new(p.x, -0.5 * p.z, p.z))).collect();
        let (moved, asleep) = stands(steep);
        assert!(moved > 1.0 && !asleep, "on a hillside, the furthest only {moved} m off");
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
