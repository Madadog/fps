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
//! (a wall, the floor), to hold them together that way ([`Joint`]): props,
//! vehicles and creatures alike (a crate welded onto a car's roof, a
//! trailer hinged on behind it, a load hung from the helicopter on a rope,
//! a walker roped to a post, a sheep towed behind a car: see
//! [`crate::props`] for how a creature's held); with "Unjoin", right click
//! a thing to take its joints off.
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
//! click is held, or cut a hole in it: all of that is [`crate::edit`]'s. So
//! are the tools that move, paint, mend and take down what's been put up,
//! and the blueprints, whole buildings of pieces put up at a click; and with
//! any of those in the spawn tool's hand, keys of their own turn it, raise
//! it and copy what's there ([`crate::edit::hand`]).
//!
//! The tools that act on the player: possessing a creature
//! ([`crate::possess`]), the grappling hook and blink ([`crate::tools`]).
//!
//! The remover: right click a thing to take it out of the world
//! ([`removed`]).
//!
//! The warp tool ([`crate::warps`]): right click where a pair's first end
//! goes, then where its second does (flat on a wall; stood on the ground
//! like a door, or laid on it; [`warp_end`]); as wide and as long as the
//! options say, one way or both, framed or not, falling or not. Right click
//! on a warp picks its pair: the options are then that pair's, and changing
//! them changes it, till "New pair" lets go of it.
//!
//! Whatever's aimed at through a warp is where it really is, on the far
//! side ([`aim_through`]): things are put there turned as the view is
//! there, and the world's pieces put up, cut and reshaped there. A joint's
//! never made through one (it would reach right across the world).
//!
//! The spawn tool ([`Weapon::Spawner`], carried from the start): with it in
//! hand, the trigger does all that right click does above (puts down what's
//! picked, again and again while it's held; works the tool picked; drags a
//! piece to size), the wireframe of where shows all the while, and right
//! click opens its menu ([`Picker`]) at the crosshair, in one of three looks
//! ([`Look`], a setting on the Weapons page): a wheel (the
//! pages in a ring, the things on the page the pointer's on in a ring round
//! that: hold the button, move out over one and let go, or click one), a
//! list (the pages down the side, a box to type a name into, Enter taking
//! the first found), or the grid of pictures the spawn menu is. Picking
//! from the wheel or the list shuts it.
//!
//! Z takes back the last thing done: what was spawned (all of it, if
//! several came at once), the joint made, the piece put up or taken down,
//! the stroke of a brush, then the one before, and so on.
//! (Not while driving: Z changes gear then.)

use std::sync::Arc;

use bevy::prelude::*;

use crate::edit::hand::{Library, Taken};
use crate::input::{Action, Keys};
use crate::collision::{CollisionWorld, Form, Hit, Obb, closest_segment_box, depenetrate_along};
use crate::combat::Weapon;
use crate::props::{self, Join, PhysicsSet, PropAssets, Props};
use crate::enemies::{self, Brain, Creature, CreatureAssets, CreatureRng, EnemySettings, SEGMENT, Side, Species, Who, first_hit};
use crate::physics::{self, End, Joint, JointSettings, Shape, Stuff};
use rapier3d::prelude::ImpulseJointHandle;
use crate::pickups::{self, FLOAT, Loot, PickupAssets};
use crate::player::{HALF, MoveMode, Player, RADIUS};
use crate::procedural::Mat;
use crate::procedural::additions::{Addition, Plan};
use crate::procedural::kits::Kit;
use crate::procedural::pull::Frame;
use crate::procedural::warp::{self, Map};
use crate::rooms::Fit;
use crate::structures::{self, Build, Piece};
use crate::vehicles::{self, Kind, Vehicle, VehicleAssets};
use crate::warps::{Pair, Warp, WarpLooks};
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
            Structure::Bridge => "a bridge of planks on hinges: {alt} where it starts, then where it's to reach",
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

/// What shape of hole the "Cut" tool cuts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hole {
    #[default]
    Ball,
    Block,
    Round,
}

impl Hole {
    pub const ALL: [Hole; 3] = [Hole::Ball, Hole::Block, Hole::Round];

    pub fn name(self) -> &'static str {
        match self {
            Hole::Ball => "Ball",
            Hole::Block => "Block",
            Hole::Round => "Round",
        }
    }
}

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
            Brush::Raise => "hold {alt} to raise the ground under the brush, and whatever stands on it",
            Brush::Lower => "hold {alt} to lower the ground under the brush: a pit, a trench, a moat",
            Brush::Flatten => "hold {alt} to bring the ground under the brush to the height it has where you first clicked",
            Brush::Smooth => "hold {alt} to wear down the bumps and fill the dips under the brush",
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
    /// The tools that move a piece that's up, change what it's made of, and
    /// make it whole again; several pieces put up at once, and the player's
    /// own such ([`crate::edit::hand`]).
    Move,
    Paint,
    Mend,
    Kit(Kit),
    Blueprint,
    /// The terrain tools: a brush that reshapes the ground while right
    /// click's held, and a ball cut out of the world at a click.
    Brush(Brush),
    Cut,
    /// The tools that change buildings' rooms ([`crate::rooms`]).
    Fit(Fit),
    /// A pair of warps' ends ([`crate::warps`]), put down one right click at
    /// a time; right click on one picks its pair, to change it.
    Warp,
    /// Right click a thing to take it out of the world ([`remove`]).
    Remove,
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
        + Kit::ALL.len()
        + 12;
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
        Spawnable::Vehicle(Kind::Skateboard),
        Spawnable::Vehicle(Kind::Tank),
        Spawnable::Creature(Species::Brute),
        Spawnable::Creature(Species::Bomber),
        Spawnable::Creature(Species::Spitter),
        Spawnable::Creature(Species::Hopper),
        Spawnable::Creature(Species::Statue),
        Spawnable::Creature(Species::Turtle),
        Spawnable::Creature(Species::Sheep),
        Spawnable::Creature(Species::Pigeon),
        Spawnable::Creature(Species::Stalker),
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
        Spawnable::Loot(Loot::EVERY[18]),
        Spawnable::Loot(Loot::EVERY[19]),
        Spawnable::Loot(Loot::EVERY[20]),
        Spawnable::Loot(Loot::EVERY[21]),
        Spawnable::Loot(Loot::EVERY[0]),
        Spawnable::Loot(Loot::EVERY[1]),
        Spawnable::Loot(Loot::EVERY[2]),
        Spawnable::Loot(Loot::EVERY[3]),
        Spawnable::Loot(Loot::EVERY[4]),
        Spawnable::Loot(Loot::EVERY[5]),
        Spawnable::Loot(Loot::EVERY[6]),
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
        Spawnable::Addition(Addition::Doorway),
        Spawnable::Addition(Addition::Window),
        Spawnable::Addition(Addition::Battlement),
        Spawnable::Addition(Addition::Floor),
        Spawnable::Addition(Addition::Roof),
        Spawnable::Addition(Addition::Slope),
        Spawnable::Addition(Addition::Stairs),
        Spawnable::Addition(Addition::Pillar),
        Spawnable::Addition(Addition::Arch),
        Spawnable::Addition(Addition::Fence),
        Spawnable::Move,
        Spawnable::Paint,
        Spawnable::Mend,
        Spawnable::Erase,
        Spawnable::Kit(Kit::Hut),
        Spawnable::Kit(Kit::Bunker),
        Spawnable::Kit(Kit::Watchtower),
        Spawnable::Kit(Kit::StairTower),
        Spawnable::Kit(Kit::Footbridge),
        Spawnable::Kit(Kit::Gatehouse),
        Spawnable::Kit(Kit::Fort),
        Spawnable::Blueprint,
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
        Spawnable::Warp,
        Spawnable::Remove,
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
            Spawnable::Remove => "Remover",
            Spawnable::Possess => "Possess",
            Spawnable::Grapple => "Grapple",
            Spawnable::Blink => "Blink",
            Spawnable::Structure(structure) => structure.name(),
            Spawnable::Addition(piece) => piece.name(),
            Spawnable::Erase => "Erase",
            Spawnable::Move => "Move",
            Spawnable::Paint => "Paint",
            Spawnable::Mend => "Mend",
            Spawnable::Kit(kit) => kit.name(),
            Spawnable::Blueprint => "Own blueprint",
            Spawnable::Brush(brush) => brush.name(),
            Spawnable::Cut => "Cut",
            Spawnable::Fit(tool) => tool.name(),
            Spawnable::Warp => "Warp",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Spawnable::Cube => "a wooden crate: push it, stack it, stand on it",
            Spawnable::Creature(species) => species.about(),
            Spawnable::Vehicle(Kind::Motorcycle) => "quick, and leans into turns ({use} to get on)",
            Spawnable::Vehicle(Kind::Sedan) => "fast on the flat ({use} to get in; {jump}: handbrake)",
            Spawnable::Vehicle(Kind::Jeep) => "big wheels, all of them driven, for rough ground and slopes",
            Spawnable::Vehicle(Kind::Helicopter) => "{jump} up, {walk} down; the rotor needs a moment to spin up",
            Spawnable::Vehicle(Kind::Arthropod) => "six legs, up walls and over ceilings; it faces where you look, {fire} fires its guns",
            Spawnable::Vehicle(Kind::Skateboard) => "{forward} pushes, {jump} kickflips; run into anything and you're off it ({use} to get on)",
            Spawnable::Vehicle(Kind::Tank) => "slow and heavy, on tracks: {fire} its cannon, {jump} its machine gun, both where you look; it climbs out of the holes it makes",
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
            Spawnable::Unjoin => "{alt} a thing to take off every joint holding it",
            Spawnable::Remove => "{alt} a thing to take it out of the world: a prop, a creature, a vehicle, a pickup, a pair of warps",
            Spawnable::Possess => "{alt} a creature to drive it from afar ({possess} does too); {possess} to come back",
            Spawnable::Grapple => "a grappling hook: hold {alt} to hook what the crosshair's on and be reeled in (or swing); let go to let go. From a vehicle's seat, it reels the vehicle in",
            Spawnable::Blink => "hold {alt} to see where you'd go, let go to be there in a flash",
            Spawnable::Structure(structure) => structure.about(),
            Spawnable::Addition(piece) => piece.about(),
            Spawnable::Erase => "{alt} a piece you've put up (a wall, a floor, stairs...) to take it down; with {sprint}, everything joined to it",
            Spawnable::Move => "{alt} a piece you've put up to pick it up, and again to put it down; with {sprint}, with everything joined to it",
            Spawnable::Paint => "{alt} a piece you've put up to make it of something else; with {sprint}, everything joined to it",
            Spawnable::Mend => "{alt} a piece or a building with holes in it to make it whole; with {sprint}, everything joined to it",
            Spawnable::Kit(kit) => kit.about(),
            Spawnable::Blueprint => "what you've copied ({sprint} and {build_copy} at anything you've built), put up again, all of it at a click",
            Spawnable::Brush(brush) => brush.about(),
            Spawnable::Cut => "{alt} to cut a hole where the crosshair points, in the ground or anything built: a ball, a block (a doorway, a window, a cellar) or a round one, right through or as deep as you like",
            Spawnable::Fit(tool) => tool.about(),
            Spawnable::Warp => "a pair of flat ends, whatever goes into one coming out of the other: {alt} where each goes, or on one to change its pair",
        }
    }

    /// A tool that does something to what's there (or takes more than one
    /// click to put something down), rather than put something down.
    pub fn tool(self) -> bool {
        let old = matches!(self, Spawnable::Joint(_) | Spawnable::Unjoin | Spawnable::Remove | Spawnable::Possess | Spawnable::Grapple | Spawnable::Blink);
        old || matches!(self, Spawnable::Structure(Structure::Bridge) | Spawnable::Erase | Spawnable::Move | Spawnable::Paint | Spawnable::Mend | Spawnable::Brush(_) | Spawnable::Cut | Spawnable::Fit(_) | Spawnable::Warp)
    }

    /// A tool that sees to its own clicks (and holds), rather than acting
    /// once a click through [`SpawnSettings::request`].
    pub fn own_clicks(self) -> bool {
        matches!(self, Spawnable::Possess | Spawnable::Grapple | Spawnable::Blink | Spawnable::Brush(_))
    }

    /// One that changes the world itself: [`crate::edit`] sees to it.
    pub fn edits(self) -> bool {
        let builds = matches!(self, Spawnable::Addition(_) | Spawnable::Kit(_) | Spawnable::Blueprint | Spawnable::Move | Spawnable::Paint | Spawnable::Mend);
        builds || matches!(self, Spawnable::Erase | Spawnable::Brush(_) | Spawnable::Cut | Spawnable::Fit(_))
    }

    /// One a click puts down just once, however long it's held (and never
    /// several at a time): something built, a piece of the world.
    pub fn single(self) -> bool {
        matches!(self, Spawnable::Structure(_) | Spawnable::Addition(_) | Spawnable::Kit(_) | Spawnable::Blueprint)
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
            Spawnable::Joint(_) | Spawnable::Unjoin | Spawnable::Remove | Spawnable::Possess | Spawnable::Grapple | Spawnable::Blink | Spawnable::Warp => 1.0,
            Spawnable::Structure(_) | Spawnable::Addition(_) | Spawnable::Erase | Spawnable::Brush(_) | Spawnable::Cut | Spawnable::Fit(_) => 1.0,
            Spawnable::Move | Spawnable::Paint | Spawnable::Mend | Spawnable::Kit(_) | Spawnable::Blueprint => 1.0,
            Spawnable::Creature(Species::Centipede) => 2.4,
            Spawnable::Creature(Species::Brute | Species::Stalker) => 2.0,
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
    Blueprints,
    Rooms,
    Terrain,
    Tools,
}

impl SpawnPage {
    pub const ALL: [SpawnPage; 13] = [
        SpawnPage::Creatures,
        SpawnPage::Wildlife,
        SpawnPage::Vehicles,
        SpawnPage::Weapons,
        SpawnPage::Supplies,
        SpawnPage::Props,
        SpawnPage::Joints,
        SpawnPage::Structures,
        SpawnPage::Building,
        SpawnPage::Blueprints,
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
            SpawnPage::Blueprints => "Blueprints",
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
            Spawnable::Addition(_) | Spawnable::Erase | Spawnable::Move | Spawnable::Paint | Spawnable::Mend => SpawnPage::Building,
            Spawnable::Kit(_) | Spawnable::Blueprint => SpawnPage::Blueprints,
            Spawnable::Brush(_) | Spawnable::Cut => SpawnPage::Terrain,
            Spawnable::Fit(_) => SpawnPage::Rooms,
            Spawnable::Possess | Spawnable::Grapple | Spawnable::Blink | Spawnable::Warp | Spawnable::Remove => SpawnPage::Tools,
        }
    }

    /// What's on it, in order.
    pub fn items(self) -> Vec<Spawnable> {
        Spawnable::ALL.into_iter().filter(|k| SpawnPage::of(*k) == self).collect()
    }
}

/// How the spawn tool's menu looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Look {
    /// The pages in a ring round the pointer, and round that the things on
    /// the page the pointer's on (or went out through).
    #[default]
    Wheel,
    /// The pages down the side, the things on the one picked in a list
    /// beside them, and a box to find one by name.
    List,
    /// The spawn menu's own window: a grid of pictures.
    Grid,
}

impl Look {
    pub const ALL: [Look; 3] = [Look::Wheel, Look::List, Look::Grid];

    pub fn name(self) -> &'static str {
        match self {
            Look::Wheel => "Wheel",
            Look::List => "List",
            Look::Grid => "Grid",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Look::Wheel => "The pages in a ring round the crosshair, their things in a ring round that: hold {alt}, move out over one and let go (or click it)",
            Look::List => "The pages down the side and their things in a list: click one, or type a name and press Enter",
            Look::Grid => "The spawn menu's window of pictures: a click picks, and it stays open till it's shut",
        }
    }

    /// The one named `name` (by its start, any case).
    pub fn named(name: &str) -> Option<Look> {
        let name = name.to_lowercase();
        Look::ALL.into_iter().find(|l| !name.is_empty() && l.name().to_lowercase().starts_with(&name))
    }
}

/// The spawn tool's menu, opened by right click with the tool in hand.
#[derive(Default)]
pub struct Picker {
    /// The tool's in hand, to be worked ([`wielded`]): as of this frame.
    pub wielded: bool,
    /// How long the menu's been open (s), and whether the button that
    /// opened it has been held ever since.
    pub open: f32,
    pub held: bool,
    /// The button's been let go after being held a while (true), or pressed
    /// again (false): whatever the pointer's on is to be picked, and the
    /// menu shut (the UI sees to it).
    pub take: Option<bool>,
    /// It's just been opened: where the pointer is is still to be noted
    /// (by the UI, as it first shows it).
    pub fresh: bool,
    /// Where the pointer was as it opened (the middle of the screen, where
    /// the menu is, if the window let it be put there: [`picker`]): what
    /// it's over counts only once it's moved from there.
    pub from: Option<Vec2>,
    /// It's just opened, or changed its look: the list's box is to be typed
    /// in at once.
    pub focus: bool,
}

/// The button that opened the wheel, held this long (s) and let go, takes
/// what the pointer's on and shuts it; let go sooner, it was a click: the
/// wheel stays open, to be clicked in.
pub const FLICK: f32 = 0.22;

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
    /// How new stalkers are built: their body plan, and how many times as
    /// long as they're drawn their legs are ([`enemies::LEG_SPAN`]).
    pub body: enemies::Plan,
    pub leg_span: f32,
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
    /// the way out of it there, in its own frame; and from the eye's space
    /// to the one it was seen in, through warps or not).
    pub joints: JointSettings,
    pub first: Option<(Entity, Vec3, Vec3, Map)>,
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
    /// the crosshair points they go and how far round from square to the
    /// view (radians), whether they're squared up (turned
    /// to the nearest eighth of a turn, on a grid of half metres), and
    /// whether they're drawn to those already up
    /// ([`crate::procedural::snap`]).
    pub mat: Mat,
    pub span: Vec3,
    pub thick: f32,
    pub lift: f32,
    pub turn: f32,
    pub snap: bool,
    pub magnet: bool,
    /// The player's own blueprint (what they last copied, or took from
    /// those they've kept), and how many times it's been another; those
    /// kept, and the name the next is to be kept by.
    pub blueprint: Arc<Vec<Plan>>,
    pub copied: u32,
    pub library: Library,
    pub naming: String,
    /// What the "Move" tool has picked up, in a word or two (none: nothing;
    /// put to none, it goes back where it was); and whether everything
    /// spawned has just been removed, that with it.
    pub carrying: Option<String>,
    pub wiped: bool,
    /// One of the building tools is in the spawn tool's hand, and the keys
    /// that work it are its own ([`crate::edit::hand::steer`]).
    pub steered: bool,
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
    /// The "Cut" tool: what shape of hole it cuts, how big one that isn't
    /// a ball is (across, up, and into what's cut, m), and whether it goes
    /// right through whatever it's cut in, however thick.
    pub hole: Hole,
    pub opening: Vec3,
    pub through: bool,
    /// The warp tool ([`crate::warps`]): how the next pair's made (or the
    /// one picked, changed as these are), and whether an end aimed at a
    /// floor or a ceiling lies flat on it (else it stands on it like a
    /// door); the first end of the pair being put down, on its own till the
    /// second is; and the pair picked to change (by one of its ends).
    pub pair: Pair,
    pub lay_flat: bool,
    pub lone: Option<Entity>,
    pub selected: Option<Entity>,
    /// The menu's page; what's typed to find something by name (across
    /// all the pages); the last few picked, latest first.
    pub page: SpawnPage,
    pub filter: String,
    pub recent: Vec<Spawnable>,
    /// Spawn this now (set by the menu's Spawn button, a double click or a
    /// number key; by right click), or use the tool.
    pub request: Option<Spawnable>,
    /// Something's been asked of it (a spawn, a tool's click) since this
    /// was last looked at (by the game's clock: what's played with its
    /// help is marked so).
    pub used: bool,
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
    /// The spawn tool's menu.
    pub picker: Picker,
}

impl Default for SpawnSettings {
    fn default() -> Self {
        Self {
            chosen: Spawnable::Cube,
            cube_size: 1.0,
            side: Side::Enemy,
            weapon: Weapon::Empty,
            length: enemies::LENGTH,
            body: enemies::Plan::Upright,
            leg_span: 1.0,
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
            turn: 0.0,
            snap: false,
            magnet: true,
            blueprint: Arc::default(),
            copied: 0,
            library: Library::default(),
            naming: String::new(),
            carrying: None,
            wiped: false,
            steered: false,
            drag: true,
            pressed: None,
            dragged: None,
            readout: None,
            brush: 4.0,
            strength: 4.0,
            hole: Hole::Ball,
            opening: Vec3::new(1.2, 2.1, 1.0),
            through: true,
            pair: Pair::default(),
            lay_flat: false,
            lone: None,
            selected: None,
            page: SpawnPage::default(),
            filter: String::new(),
            recent: Vec::new(),
            request: None,
            used: false,
            clear: false,
            history: Vec::new(),
            undo: false,
            unmade: Vec::new(),
            note: None,
            counts: [0; Spawnable::COUNT],
            picker: Picker::default(),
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
            (self.request, self.used) = (Some(self.chosen), true);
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
    stood(kind, Frame::LEVEL, yaw)
}

/// [`turned`], standing in `frame` (its up the ground's) and facing `yaw`
/// in it.
pub(crate) fn stood(kind: Spawnable, frame: Frame, yaw: f32) -> Quat {
    let rot = frame.turned(yaw);
    if kind == Spawnable::Prop(PropKind::Wheel) { rot * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2) } else { rot }
}

/// How what's put down at `at` stands, and the heading in its frame that
/// faces the way the view does: upright along the local up there, the player's
/// own frame carried over to it (not turned about its up on the way, so
/// the player's heading means as nearly as can be the same there). In a
/// level world, the world's axes and the player's own heading.
pub fn stance(world: &CollisionWorld, player: &Player, at: Vec3) -> (Frame, f32) {
    let mut frame = player.frame;
    frame.snap(world.pull.up(at));
    (frame, player.yaw)
}

/// [`stance`], for what's put down at `at` seen through warps (`map`: from
/// the eye's space to `at`'s): facing the way the view does there, as going
/// through would turn it (or, if that's straight up or down there, the way
/// the sight goes on there). In a level world, standing in the world's
/// axes, its heading turned instead.
pub fn stance_seen(world: &CollisionWorld, player: &Player, at: Vec3, map: Map) -> (Frame, f32) {
    if map.is_same() {
        return stance(world, player, at);
    }
    let frame = if world.pull.level() {
        Frame::LEVEL
    } else {
        let mut frame = map.frame(player.frame);
        frame.snap(world.pull.up(at));
        frame
    };
    let facing = map.dir(player.frame.facing(player.yaw));
    let facing = if frame.flat(facing).length() > 0.3 { facing } else { map.dir(player.sight().1) };
    (frame, frame.yaw(facing))
}

/// A creature's starting pose, put down standing in `frame` (the ground's
/// up its up): its body's frame, and so its heading (a yaw in it), and the
/// way up for a centipede's crawling (its segments laid afresh along it).
/// In a level world, just as it was made.
pub fn standing(mut brain: Brain, frame: Frame) -> Brain {
    if frame.level() {
        return brain;
    }
    (brain.body.frame, brain.up) = (frame, frame.up());
    let segments = brain.segments.len();
    if segments > 0 { brain.with_length(segments) } else { brain }
}

/// Put there from the spawn menu.
#[derive(Component)]
pub struct Spawned(pub Spawnable);

/// Something done that Z takes back.
pub enum Undo {
    /// What was spawned at once.
    Spawned(Spawnable, Vec<Entity>),
    Joined(Joint, ImpulseJointHandle),
    /// Pieces of the world taken down, moved, painted or mended (those that
    /// are there now for it, those there were, and what to say of taking it
    /// back), and a stroke of a terrain tool (by its number):
    /// [`crate::edit`] puts them back.
    Changed { now: Vec<Entity>, was: Vec<Taken>, what: &'static str },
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
            .init_resource::<crate::edit::hand::Ghost>()
            .init_gizmo_group::<crate::rooms::Through>()
            .add_systems(Startup, (crate::rooms::through, crate::edit::hand::stock))
            .add_systems(
                Update,
                (
                    crate::edit::hand::steer,
                    keys,
                    picker,
                    spawn,
                    warp_tool,
                    crate::rooms::work,
                    crate::edit::work,
                    crate::edit::solidify,
                    preview,
                    show_warp,
                    crate::edit::show,
                    crate::edit::hand::haunt,
                    crate::rooms::show,
                )
                    .chain()
                    .after(PhysicsSet),
            );
    }
}

/// Number keys pick and spawn at once while the menu is open; right click
/// spawns what's picked while it isn't (unless what's in hand uses it), again
/// and again while it's held: or, with the spawn tool in hand, its trigger
/// ([`button`]).
#[allow(clippy::too_many_arguments)]
fn keys(
    time: Res<Time>,
    keys: Keys,
    game: Res<GameState>,
    player_settings: Res<PlayerSettings>,
    possession: Res<crate::possess::Possession>,
    player: Res<Player>,
    mut settings: ResMut<SpawnSettings>,
    mut wait: Local<f32>,
) {
    settings.picker.wielded = game.playing() && wielded(&player_settings, &player) && possession.creature.is_none() && !player.in_death_cam();
    let button = button(&player_settings, &player);
    if settings.pressed.is_none() && settings.readout.is_some() {
        settings.readout = None;
    }
    if !game.playing() {
        return;
    }
    // (Driving, Z changes gear.)
    if keys.just_pressed(Action::Undo) && player.seat.is_none() {
        settings.undo = true;
    }
    // Lying dead, watched as it lies: nothing's put in the world (whatever
    // asked for it), until the free camera's taken or the body's back.
    if player.in_death_cam() {
        (settings.request, settings.pressed, *wait) = (None, None, 0.0);
        return;
    }
    // (The first nine of those the menu shows; the rest are picked with the
    // mouse.)
    let digits = (0..9).map(Action::Slot);
    if game.in_spawn_menu() {
        for (key, kind) in digits.zip(settings.shown()) {
            if keys.just_pressed(key) {
                settings.pick(kind);
                settings.spawn_chosen();
            }
        }
    }
    // (Driving a creature, right click is its special move.)
    let held = keys.pressed(button) && button_free(&game, &player_settings, &possession);
    // The tools act once a click (possessing, the hook, blinking and the
    // brushes see to their own); and a click builds one structure, or puts
    // up one piece of the world, however long it's held.
    if settings.chosen.own_clicks() {
        return;
    }
    if settings.chosen.tool() || settings.chosen.single() {
        if !(settings.drag && settings.chosen.drags()) {
            settings.pressed = None;
            if held && keys.just_pressed(button) {
                (settings.request, settings.used) = (Some(settings.chosen), true);
            }
        } else if held && keys.just_pressed(button) {
            // Dragged to size: it's put up as the button's let go, from
            // where it went down to where the crosshair is by then.
            settings.pressed = Some(player.sight());
        } else if !held
            && let Some(from) = settings.pressed.take()
            && keys.just_released(button)
            && game.aiming()
        {
            (settings.dragged, settings.request, settings.used) = (Some(from), Some(settings.chosen), true);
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
        (settings.request, settings.used) = (Some(settings.chosen), true);
        *wait = (*wait + 1.0 / REPEAT).max(0.0);
    }
}

/// The spawn tool's menu ([`Picker`]): right click with the tool in hand
/// opens it (the mouse is the menu's from then on); let go after being held
/// since, or pressed again, the button takes what the pointer's on and
/// shuts it (the UI does, told by [`Picker::take`]). Left beside the world
/// (a click on the world: only the grid stays open so), right click brings
/// the mouse back to it. As it opens the pointer's put at the crosshair,
/// which the wheel and the list are round. And the tool's seen to work as
/// its trigger's pulled.
fn picker(
    time: Res<Time<Real>>,
    keys: Keys,
    mut game: ResMut<GameState>,
    mut settings: ResMut<SpawnSettings>,
    mut combat: ResMut<crate::combat::Combat>,
    player_settings: Res<PlayerSettings>,
    mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>,
) {
    let wielded = settings.picker.wielded;
    let worked = settings.request.is_some() || (game.aiming() && settings.chosen.own_clicks() && keys.just_pressed(Action::Fire));
    if wielded && worked && player_settings.weapon == Weapon::Spawner {
        combat.since_shot = 0.0;
    }
    let p = &mut settings.picker;
    if !wielded || !game.spawn_menu {
        (p.open, p.held, p.take) = (0.0, false, None);
        if wielded && game.aiming() && keys.just_pressed(Action::Alt) {
            (game.spawn_menu, game.spawn_aside) = (true, false);
            (p.held, p.fresh, p.focus) = (true, true, true);
            if let Ok(mut window) = windows.single_mut() {
                let middle = window.size() * 0.5;
                window.set_cursor_position(Some(middle));
            }
        }
        return;
    }
    if game.spawn_aside {
        (p.open, p.held, p.take) = (0.0, false, None);
        if player_settings.spawn_look != Look::Grid {
            (game.spawn_menu, game.spawn_aside) = (false, false);
        } else if keys.just_pressed(Action::Alt) {
            game.spawn_aside = false;
        }
        return;
    }
    p.open += time.delta_secs();
    p.held &= keys.pressed(Action::Alt) || keys.just_released(Action::Alt);
    if keys.just_released(Action::Alt) && p.held {
        p.held = false;
        if p.open >= FLICK {
            p.take = Some(true);
        }
    } else if keys.just_pressed(Action::Alt) && p.open > 0.0 {
        p.take = Some(false);
    }
}

/// Where the crosshair points: a point and the surface's normal there, or
/// a spot in mid-air ahead (facing back) if nothing is in reach; seen
/// through warps, where it really is, on the far side ([`aim_through`]).
pub fn aim(world: &mut CollisionWorld, player: &Player) -> (Vec3, Vec3) {
    aim_along(world, player.sight())
}

/// [`aim`], along a sight (from where, which way) that needn't be the
/// player's now.
pub fn aim_along(world: &mut CollisionWorld, sight: (Vec3, Vec3)) -> (Vec3, Vec3) {
    let aimed = aim_through(world, sight);
    (aimed.point, aimed.normal)
}

/// How far ahead (m) a spot in mid-air is aimed at, with nothing in reach.
const AHEAD: f32 = 6.0;

/// Where a sight points ([`aim_through`]): the point, and the way out of
/// the surface there (facing back along the sight); what the sight met
/// there (none: nothing in reach, and the point's in mid-air ahead); which
/// way the sight runs there; and from the eye's space to the point's (not
/// [`Map::SAME`] if it's seen through warps).
#[derive(Clone, Copy, Debug)]
pub struct Aim {
    pub point: Vec3,
    pub normal: Vec3,
    pub hit: Option<Hit>,
    pub way: Vec3,
    pub map: Map,
}

/// Where a sight (from where, which way) points, followed on through the
/// warps it goes into: what it meets first, or the spot in mid-air
/// [`AHEAD`] along it; each in the space it's really in. (Nothing's ever
/// met on an open warp's face: the sight goes through. With no warps in the
/// way, just what a plain ray gives.)
pub fn aim_through(world: &mut CollisionWorld, sight: (Vec3, Vec3)) -> Aim {
    let (mut air, mut last) = (None, None);
    for s in stretches(world, sight, REACH) {
        if let Some(hit) = world.ray(s.from, s.to) {
            // The side we see (a 2D maze's floor is two-faced: its underside
            // lies back to back with it).
            let normal = if hit.normal.dot(s.way) > 0.0 { -hit.normal } else { hit.normal };
            return Aim { point: s.from + s.way * (s.long * hit.t), normal, hit: Some(hit), way: s.way, map: s.map };
        }
        if air.is_none() && s.before + s.long >= AHEAD {
            air = Some(Aim { point: s.from + s.way * (AHEAD - s.before), normal: -s.way, hit: None, way: s.way, map: s.map });
        }
        last = Some(s);
    }
    let Some(s) = last else { return Aim { point: sight.0, normal: -sight.1, hit: None, way: sight.1, map: Map::SAME } };
    // (Cut short at the warps that are followed: as far as it went.)
    air.unwrap_or(Aim { point: s.to, normal: -s.way, hit: None, way: s.way, map: s.map })
}

/// A stretch of a sight followed through the warps ([`stretches`]): where
/// it starts and ends, which way it runs, how long it is, how far the sight
/// had come before it, and from the eye's space to its own.
#[derive(Clone, Copy, Debug)]
pub struct Stretch {
    pub from: Vec3,
    pub to: Vec3,
    pub way: Vec3,
    pub long: f32,
    pub before: f32,
    pub map: Map,
}

/// The sight from `eye` along `dir` (a unit vector), `reach` long, followed
/// through the warps it goes into ([`crate::procedural::warp::Warps::legs`]),
/// a stretch for each space it's in. With none in the way, one: the sight
/// itself, to the last bit as it was before there were warps.
pub fn stretches(world: &CollisionWorld, (eye, dir): (Vec3, Vec3), reach: f32) -> impl Iterator<Item = Stretch> + use<> {
    let legs = world.warps.legs(eye, eye + dir * reach);
    let one = legs.len() == 1;
    (0..legs.len()).map(move |k| {
        let leg = legs[k];
        match one {
            true => Stretch { from: eye, to: leg.to, way: dir, long: reach, before: 0.0, map: Map::SAME },
            false => Stretch { from: leg.from, to: leg.to, way: leg.map.dir(dir), long: leg.length(), before: leg.before, map: leg.map },
        }
    })
}

/// Where to put `kind` against the surface at `point` (facing `normal`),
/// clear of the world, the cubes and the player: right there if it fits,
/// else straight above (up to [`LIFT`]), else a little nearer along the
/// surface. None if there's no room. "Above" and "the floor" are by the
/// local up there (in a world of planetoids, out of the ground wherever it
/// is), and what's put down stands upright along it: how it's turned (for
/// a creature or something to pick up, the frame it stands in). Seen
/// through warps (`map`: from the eye's space to the point's; else
/// [`Map::SAME`]), it's turned as the view is there, and "nearer" is back
/// along the sight there (kept clear of the player where the player really
/// is).
pub fn place(
    kind: Spawnable,
    shape: Shape,
    (point, normal): (Vec3, Vec3),
    map: Map,
    world: &mut CollisionWorld,
    player: &Player,
    current: &CurrentWorld,
) -> Option<(Vec3, Quat)> {
    let mut scratch = Vec::new();
    let (frame, yaw) = stance_seen(world, player, point, map);
    let up = world.pull.up(point);
    let (p0, p1) = player.spine();
    // Higher, then nearer along the surface, in steps of `step`.
    let eye = if map.is_same() { player.sight().0 } else { map.point(player.sight().0) };
    let back = eye - point;
    let back = (back - normal * back.dot(normal)).normalize_or_zero();
    let tries = |base: Vec3, step: f32| {
        let lifts = (LIFT / LIFT_STEP).round() as usize;
        (0..=lifts).map(move |k| base + up * (k as f32 * LIFT_STEP)).chain((1..5).map(move |k| base + back * (k as f32 * step)))
    };
    if let Some(vehicle) = kind.vehicle() {
        // On the ground (or above it, to drop onto it), facing the way the
        // view does, clear of everything, and not over the player's head
        // (falling on them, it would press them through the floor).
        let rot = frame.turned(yaw);
        let base = if normal.dot(up) > 0.5 { point + up * 0.03 } else { point + normal * 2.5 };
        let sky = p1 + player.up() * 40.0;
        return tries(base, 0.5).find_map(|pos| {
            // (A helicopter's skids clear of a slope: let down onto it.)
            let mut v = Vehicle::new(vehicle, pos, rot);
            v.pos += up * v.sunk(world, up);
            let pos = v.pos;
            let clear = v.boxes().all(|b| {
                let (ps, pb) = closest_segment_box(p0, sky, &b);
                (player.mode == MoveMode::Noclip || ps.distance(pb) > RADIUS + 0.05) && !physics::overlaps(world, &b, &mut scratch)
            });
            (clear && current.is_open_space(pos + up * 1.0, world)).then_some((pos, rot))
        });
    }
    match kind {
        Spawnable::Loot(_) => {
            // Floating over the floor; off a wall, at the height it was hit.
            let floor = if normal.dot(up) > 0.5 { point } else { point + normal * 0.45 - up * FLOAT };
            tries(floor, 0.3).find_map(|pos| current.is_open_space(pos + up * FLOAT, world).then_some((pos, frame.0)))
        }
        Spawnable::Joint(_) | Spawnable::Unjoin | Spawnable::Remove | Spawnable::Possess | Spawnable::Grapple | Spawnable::Blink | Spawnable::Warp => None,
        // (Built, put up and reshaped in ways of their own: [`erect`],
        // [`crate::edit`].)
        Spawnable::Structure(_) | Spawnable::Addition(_) | Spawnable::Erase | Spawnable::Brush(_) | Spawnable::Cut | Spawnable::Fit(_) => None,
        Spawnable::Move | Spawnable::Paint | Spawnable::Mend | Spawnable::Kit(_) | Spawnable::Blueprint => None,
        Spawnable::Cube | Spawnable::Prop(_) => {
            // Square to the view, clear of everything by its bounding box.
            let rot = stood(kind, frame, yaw);
            let half = shape.form().1;
            let reach: f32 = (0..3).map(|i| half[i] * (rot * Vec3::AXES[i]).dot(normal).abs()).sum();
            let base = point + normal * (reach + 0.02);
            tries(base, 0.25 * shape.size()).find_map(|pos| {
                let obb = Obb { pos, rot, half, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 30.0, form: Form::Cuboid };
                (player.clear_of(&obb) && current.is_open_space(pos, world) && !physics::overlaps(world, &obb, &mut scratch)).then_some((pos, rot))
            })
        }
        _ => {
            // All but flies stand on the ground (pigeons too, to start with).
            let walks = kind != Spawnable::Creature(Species::Fly);
            let half = if walks { HALF } else { 0.0 };
            let base = if walks && normal.dot(up) > 0.5 {
                point + up * (HALF + RADIUS + 0.05)
            } else {
                point + normal * (RADIUS + if walks { 0.1 } else { 0.4 })
            };
            // (Its body standing along the up there.)
            tries(base, 0.3).find_map(|pos| {
                let mut moved = pos;
                depenetrate_along(world, &mut scratch, &mut moved, up, half, RADIUS, &mut Vec::new());
                let off = pos - player.pos;
                let apart = frame.flat(off).length() > 2.0 * RADIUS + 0.1 || frame.rise(off).abs() > half + HALF + 2.0 * RADIUS;
                (moved.distance(pos) < 0.02 && apart && current.is_open_space(pos, world)).then_some((pos, frame.0))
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
/// within sight of the first. Where up isn't the same everywhere, they're
/// spread over the ground round it across the local up, each set down on
/// the ground under it along its own local down: on a small ball, curving
/// round it ([`over_ground`]).
pub fn layout(
    kind: Spawnable,
    shape: Shape,
    count: u32,
    world: &mut CollisionWorld,
    player: &Player,
    current: &CurrentWorld,
) -> Vec<(Vec3, Quat)> {
    // (Seen through warps: all of it about the point on the far side, as
    // the sight goes on there.)
    let aimed = aim_through(world, player.sight());
    let (point, normal, dir, map) = (aimed.point, aimed.normal, aimed.way, aimed.map);
    let in_air = normal == -dir;
    let count = count.clamp(1, MOST) as usize;
    let gap = kind.spacing(shape);
    let across = normal.cross(dir).normalize_or(normal.any_orthonormal_vector());
    let along = across.cross(normal);
    let curved = !world.pull.level() && !in_air;
    let (frame, _) = stance_seen(world, player, point, map);
    let mut placed: Vec<(Vec3, Quat)> = Vec::with_capacity(count);
    for (a, b) in slots(count * 3) {
        if placed.len() >= count {
            break;
        }
        let mut target = (point, normal);
        let reach = gap.max(1.0) * 1.5;
        if (a, b) != (0, 0) && curved {
            let by = Vec3::new(a as f32, 0.0, b as f32) * gap;
            let Some((at, n, _)) = over_ground(world, point, frame, by, reach.max(GROUND), true) else { continue };
            target = (at, n);
        } else if (a, b) != (0, 0) {
            let p = point + (across * a as f32 + along * b as f32) * gap;
            // Back onto the surface there (over an edge, or out of sight
            // of the first: none there).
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
        let Some(spot) = place(kind, shape, target, map, world, player, current) else { continue };
        if placed.iter().all(|(q, _)| q.distance(spot.0) > gap * 0.8) {
            placed.push(spot);
        }
    }
    placed
}

/// Going over ground that curves, it's followed this far (m) at a time.
const STEP: f32 = 1.0;

/// Where up isn't the same everywhere: where going `by` (across the ground,
/// in `frame`'s own axes) from `from` comes out on the ground. The way goes
/// over the smooth ground the field pulls to, at the height over it `from`
/// is, a [`STEP`] at a time, each brought back to that height along the
/// local down there, the frame carried along with it (so over a small ball
/// it curves round it, still heading the same way); and the ground itself
/// is looked for under where it ends, `reach` either way along the local
/// down. The point there, the way out of the ground, and the frame carried
/// there; none if there's no ground under it or (if it's to be `sighted`)
/// something's in the way of going there.
pub fn over_ground(world: &mut CollisionWorld, from: Vec3, mut frame: Frame, by: Vec3, reach: f32, sighted: bool) -> Option<(Vec3, Vec3, Frame)> {
    let long = Vec2::new(by.x, by.z).length();
    let (way, steps) = (Vec3::new(by.x, 0.0, by.z) / long.max(1e-6), (long / STEP).ceil().max(1.0));
    let height = world.pull.height(from);
    let mut at = from;
    for _ in 0..steps as usize {
        let next = at + frame.out(way) * (long / steps);
        let pull = world.pull.at(next);
        let next = next - pull.up * (pull.height - height);
        if sighted && !world.clear(at + frame.up() * 0.5, next + pull.up * 0.5) {
            return None;
        }
        frame.snap(pull.up);
        at = next;
    }
    let up = frame.up();
    let hit = world.ray(at + up * reach, at - up * reach)?;
    let normal = if hit.normal.dot(up) < 0.0 { -hit.normal } else { hit.normal };
    Some((at + up * reach - up * (2.0 * reach * hit.t), normal, frame))
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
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
    (bodies, creatures): (Query<&props::Prop>, Query<(Entity, &Creature)>),
    (warps, loot): (Query<&Warp>, Query<(Entity, &Transform), With<pickups::Pickup>>),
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
        settings.wiped |= clear;
    }
    if std::mem::take(&mut settings.undo) {
        let settings = &mut *settings;
        // (What's been picked up to be moved: first of all, back where it
        // was.)
        let note = if settings.carrying.take().is_some() { "Put it back where it was".to_string() } else { undo(&mut commands, &mut settings.history, &mut settings.unmade, &mut props, &spawned) };
        settings.note = Some((note, 2.0));
    }
    // The first thing for a joint went, or another tool was picked; the
    // same for a bridge's first end.
    if settings.first.is_some_and(|(e, ..)| pose_of(e, &props, &bodies, &creatures).is_none() || !matches!(settings.chosen, Spawnable::Joint(_))) {
        settings.first = None;
    }
    if settings.chosen != Spawnable::Structure(Structure::Bridge) {
        settings.from = None;
    }
    // (What changes the world itself is [`crate::edit`]'s to see to; the
    // warp tool, [`warp_tool`]'s.)
    let Some(kind) = settings.request.filter(|k| !k.edits() && *k != Spawnable::Warp) else { return };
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
    if kind == Spawnable::Remove {
        let note = match removed(&mut world, &player, &props, &creatures, &warps, &loot) {
            Some((name, gone)) => {
                for e in gone {
                    commands.entity(e).despawn();
                }
                format!("Removed the {name}")
            }
            None => "Nothing to remove there".to_string(),
        };
        settings.note = Some((note, 2.0));
        return;
    }
    if kind.tool() {
        settings.note = Some((use_tool(kind, &mut settings, &mut world, &player, &mut props, &bodies, &creatures), 3.0));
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
                vehicles::spawn(&mut commands, assets, Vehicle::stood(vehicle, pos, rot, &world.pull), &mut rng.0)
            }
            Spawnable::Cube | Spawnable::Prop(_) => {
                props::spawn(&mut commands, &prop_assets, &mut meshes, &mut props, shape, settings.stuff(kind), pos, rot)
            }
            Spawnable::Loot(loot) => pickups::spawn(&mut commands, &pickup_assets, loot, pos, false),
            Spawnable::Creature(species) => {
                // Allies are as they are; the settings toughen enemies.
                let toughness = if settings.side.against_player() { enemy_settings.toughness } else { 1.0 };
                let brain = Brain::new(species, pos, toughness, &mut rng.0).with_side(settings.side);
                let brain = standing(brain.with_weapon(settings.weapon).with_length(settings.length).with_build(settings.body, settings.leg_span), Frame(rot));
                enemies::spawn(&mut commands, &creature_assets, brain, &mut rng.0)
            }
            Spawnable::Joint(_) | Spawnable::Unjoin | Spawnable::Remove | Spawnable::Possess | Spawnable::Grapple | Spawnable::Blink | Spawnable::Warp => return,
            Spawnable::Structure(_) | Spawnable::Addition(_) | Spawnable::Erase | Spawnable::Brush(_) | Spawnable::Cut | Spawnable::Fit(_) => return,
            Spawnable::Move | Spawnable::Paint | Spawnable::Mend | Spawnable::Kit(_) | Spawnable::Blueprint => return,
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
            Undo::Changed { now, was, what } => {
                // (Not if all that's there for it has gone since.)
                if !now.is_empty() && !now.iter().any(|e| spawned.contains(*e)) {
                    continue;
                }
                unmade.push(Undo::Changed { now, was, what });
                return what.to_string();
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
                return if left.len() == 1 || kind.single() { format!("Took back the {name}") } else { format!("Took back {} × {name}", left.len()) };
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
/// player (the pendulums hung from whatever's overhead); or why not. Up
/// and down there are the local ones: it's built as on level ground and
/// stood up in the frame of the ground at its base ([`Build::stood`]); a
/// run of dominoes, over ground that curves, follows it, each one stood on
/// the ground under it.
pub fn erect(structure: Structure, s: &SpawnSettings, world: &mut CollisionWorld, player: &Player, rng: &mut crate::maze::Rng) -> Result<Build, &'static str> {
    raise(structure, s, world, player, rng).map(|(built, ..)| built)
}

/// [`erect`], with where it's stood and the frame it's stood in.
fn raise(structure: Structure, s: &SpawnSettings, world: &mut CollisionWorld, player: &Player, rng: &mut crate::maze::Rng) -> Result<(Build, Vec3, Frame), &'static str> {
    // (Seen through warps: built on the far side, as the view faces there.)
    let aimed = aim_through(world, player.sight());
    let Some(_) = aimed.hit else { return Err("Nothing there to build on") };
    let (point, normal, map) = (aimed.point, aimed.normal, aimed.map);
    let up = world.pull.up(point);
    let (mut built, at, frame) = if structure == Structure::Pendulums {
        // From the underside the crosshair's on, or the first one overhead.
        let anchor = if normal.dot(up) < -0.5 {
            point
        } else {
            let from = point + normal * 0.05 + up * 0.05;
            let over = world.raycast_static(from, from + up * OVERHEAD).filter(|(_, n)| n.dot(up) < -0.3);
            let Some((t, _)) = over else { return Err("Nothing overhead to hang them from: a ceiling, a bridge, a floor put up with some lift") };
            from + up * (OVERHEAD * t)
        };
        let (frame, yaw) = stance_seen(world, player, point, map);
        let hung = structure.build(s, anchor, yaw, rng).stood(anchor, frame);
        // (Where what's overhead pulls too, they'd go up to it, not hang.)
        if !world.pull.level() && hung.pieces.iter().any(|p| world.pull.up(p.pos).dot(frame.up()) < 0.5) {
            return Err("Nothing overhead to hang them from: what's there would pull them up onto it");
        }
        (hung, anchor, frame)
    } else {
        // On the floor the crosshair's on, or the one under where it is on
        // a wall.
        let at = if normal.dot(up) > 0.5 {
            point
        } else {
            let from = point + normal * 0.3;
            let Some((t, _)) = world.raycast_static(from, from - up * 30.0).filter(|(_, n)| n.dot(up) > 0.5) else { return Err("Nothing to stand it on there") };
            from - up * (30.0 * t)
        };
        let (frame, yaw) = stance_seen(world, player, at, map);
        let up = world.pull.up(at);
        let mut built = structure.build(s, at, yaw, rng);
        if structure == Structure::Dominoes && !frame.level() {
            // Each on the ground under it, upright there, the way from the
            // first going over the ground.
            for piece in &mut built.pieces {
                let (off, half) = (piece.pos - at, piece.shape.form().1);
                let across = half.x.max(half.z) * 2.0;
                let Some((ground, n, there)) = over_ground(world, at, frame, off, GROUND, false) else { return Err("Nothing to stand it on there") };
                (piece.pos, piece.rot) = (ground + there.up() * off.y, (there.0 * piece.rot).normalize());
                piece.asleep &= n.cross(there.up()).length() * across <= ROUGH;
            }
        } else {
            // Up onto the highest of the ground under it; asleep only on
            // ground flat enough to stand on as built.
            let (lo, hi) = built.footprint();
            let mut ground: Vec<Option<f32>> = Vec::new();
            for k in 0..25 {
                let p = lo + (hi - lo) * Vec2::new((k % 5) as f32, (k / 5) as f32) / 4.0;
                let from = structures::carried(frame, at, Vec3::new(p.x, at.y + GROUND, p.y));
                ground.push(world.raycast_static(from, from - up * (2.0 * GROUND)).map(|(t, _)| at.y + GROUND * (1.0 - 2.0 * t)));
            }
            let top = ground.iter().flatten().copied().fold(at.y, f32::max);
            let rough = ground.iter().any(|g| g.is_none_or(|g| top - g > ROUGH));
            for piece in &mut built.pieces {
                piece.pos.y += top - at.y;
                piece.asleep &= !rough;
            }
            built = built.stood(at, frame);
        }
        (built, at, frame)
    };
    if built.pieces.is_empty() {
        return Err("Nothing to build");
    }
    // Room for every piece of it: clear of the world, of what's about, and
    // of the player.
    let mut scratch = Vec::new();
    for piece in &mut built.pieces {
        let obb = piece.obb();
        if !player.clear_of(&obb) || physics::overlaps(world, &obb, &mut scratch) {
            return Err("No room there");
        }
    }
    Ok((built, at, frame))
}

/// The bridge tool used: the first click is where it starts, the second
/// where it reaches (built then, lying on what's there at either end); or
/// what to say instead.
fn span(settings: &mut SpawnSettings, world: &mut CollisionWorld, player: &Player) -> Result<Build, String> {
    let aimed = aim_through(world, player.sight());
    let Some(_) = aimed.hit else { return Err("Nothing there".to_string()) };
    let point = aimed.point;
    let Some(from) = settings.from.take() else {
        settings.from = Some(point);
        return Err(crate::input::worded("Plank bridge: now {alt} where it's to reach"));
    };
    let long = from.distance(point);
    if long < 2.0 * PLANK.0 {
        settings.from = Some(from);
        return Err("Pick somewhere further off for it to reach".to_string());
    }
    // (Its planks would go through it one by one, and its hinges reach
    // from one side to the other.)
    if world.warps.pass(from, point).is_some() {
        settings.from = Some(from);
        return Err("Can't build a bridge through a warp".to_string());
    }
    if long > SPAN {
        return Err(format!("Too far for a bridge: {long:.0} m ({SPAN:.0} at most)"));
    }
    // (Its deck's top a little over the two points, so its ends lie on
    // what they were clicked on, not in it: over by the up at each, its
    // deck across the way between them.)
    let (up_from, up_to) = (world.pull.up(from), world.pull.up(point));
    let over = PLANK.1 + 0.03;
    let planks = (long / PLANK.0).round().max(2.0) as u32;
    let up = (up_from + up_to).normalize_or(up_to);
    Ok(structures::bridge_under(from + up_from * over, point + up_to * over, up, planks, settings.deck.max(0.2), PLANK.1, settings.stuff))
}

/// What the crosshair is on: the prop, the vehicle, the creature or the
/// framed warp's end (if it's one), the point and the way out of the
/// surface there (facing the eye); seen through warps, where it really is,
/// and from the eye's space to that one. None if nothing's in reach. (A
/// creature's met as a shot meets it, not one in a vehicle: that's in the
/// way. A centipede's held by its head, whichever segment's pointed at.)
fn pointed(world: &mut CollisionWorld, player: &Player, props: &Props, creatures: &Query<(Entity, &Creature)>) -> Option<(Option<Entity>, Vec3, Vec3, Map)> {
    let mut boxes = Vec::new();
    for (e, c) in creatures.iter().filter(|(_, c)| c.brain.alive() && c.brain.vehicle.is_none()) {
        c.brain.hitboxes(Who::Creature(e), &mut boxes);
    }
    for s in stretches(world, player.sight(), REACH) {
        let (eye, dir) = (s.from, s.way);
        let hit = world.ray(s.from, s.to);
        let reach = hit.map_or(s.long, |h| h.t * s.long);
        if let Some((h, d)) = first_hit(&boxes, (Side::None, Who::Player), eye, dir, reach)
            && let Who::Creature(e) = h.who
            && let Ok((_, c)) = creatures.get(e)
        {
            let head = c.brain.segments.first().map(|s| s.pos).filter(|_| c.brain.species == Species::Centipede);
            let (at, middle) = match head {
                Some(head) => (head + (eye - head).normalize_or(Vec3::Y) * SEGMENT, head),
                None => {
                    let at = eye + dir * d;
                    let ab = h.b - h.a;
                    let t = if ab.length_squared() > 1e-8 { ((at - h.a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
                    (at, h.a + ab * t)
                }
            };
            return Some((Some(e), at, (at - middle).normalize_or(-dir), s.map));
        }
        let Some(hit) = hit else { continue };
        let normal = if hit.normal.dot(dir) > 0.0 { -hit.normal } else { hit.normal };
        let thing = hit.body.and_then(|k| props.entity(k).or_else(|| props.vehicle(k)).or_else(|| props.warp(k)));
        return Some((thing, eye + dir * (s.long * hit.t), normal, s.map));
    }
    None
}

/// The body of `e` in the simulation, a prop's, a vehicle's or a warp's
/// end's.
fn body_of(e: Entity, props: &Props, bodies: &Query<&props::Prop>) -> Option<rapier3d::prelude::RigidBodyHandle> {
    bodies.get(e).ok().map(|p| p.body).or_else(|| props.vehicle_body(e)).or_else(|| warp_body(e, props))
}

/// The body of the warp's end `e`, if it's one with a frame (what a joint
/// can hold): found among the simulation's bodies by its mark.
fn warp_body(e: Entity, props: &Props) -> Option<rapier3d::prelude::RigidBodyHandle> {
    if !props.frames.contains(&e) {
        return None;
    }
    props.physics.world.bodies.iter().find(|(_, b)| physics::warp_of(b) == Some(e.to_bits())).map(|(h, _)| h)
}

/// Where `e` is and how it's turned, as a joint holds it: a prop's or a
/// vehicle's body; a living creature as its stand-in would be put
/// ([`props::creature_pose`]).
fn pose_of(e: Entity, props: &Props, bodies: &Query<&props::Prop>, creatures: &Query<(Entity, &Creature)>) -> Option<(Vec3, Quat)> {
    match creatures.get(e) {
        Ok((_, c)) => c.brain.alive().then(|| props::creature_pose(&c.brain)),
        Err(_) => body_of(e, props, bodies).and_then(|b| props.physics.pose(b)),
    }
}

/// The body a joint holds `e` by: a prop's or a vehicle's own, a living
/// creature's stand-in (made for it if it hasn't one yet).
fn hold_by(e: Entity, props: &mut Props, bodies: &Query<&props::Prop>, creatures: &Query<(Entity, &Creature)>) -> Option<rapier3d::prelude::RigidBodyHandle> {
    match creatures.get(e) {
        Ok((_, c)) => c.brain.alive().then(|| props.stand_in(e, &c.brain)),
        Err(_) => body_of(e, props, bodies),
    }
}

/// Where on a creature a joint that puts things face to face holds it:
/// the point given, unless that's inside its body as the world meets it
/// (a capsule as big as anyone's, a good deal bigger than a pigeon), then
/// straight out from its middle, level as it stands, to the capsule's side;
/// so what's put against it isn't put into it, to be pushed out again
/// and pulled back for ever. (Not a centipede's head, down on what it
/// crawls on.)
fn outside(e: Entity, point: Vec3, normal: Vec3, creatures: &Query<(Entity, &Creature)>) -> Vec3 {
    let Ok((_, c)) = creatures.get(e) else { return point };
    if c.brain.species == Species::Centipede {
        return point;
    }
    // (As it stands: a stalker out of whatever it's on.)
    let f = if c.brain.species == Species::Stalker { Frame::upright(c.brain.stood()) } else { c.brain.body.frame };
    let flat = f.flat(point - c.brain.body.pos);
    let out = flat.normalize_or(f.flat(normal).normalize_or(f.0 * Vec3::X));
    point + out * (RADIUS - flat.length()).max(0.0)
}

/// A pickup's as big as this to the remover (m, round where it floats).
const LOOT_ROUND: f32 = 0.45;

/// What the remover takes out of the world, used on what the crosshair's
/// on: what to call it, and all that goes. The first thing in the way of
/// the crosshair: a warp's end (and its twin with it: a pair goes
/// together), a pickup, a prop (a broken one's piece), a vehicle (whoever's
/// in it is left standing where they sat) or a creature, alive or lying
/// limp; seen through a warp, where it really is. Not the world itself, nor
/// what's been put up as part of it (the building tools take that down),
/// nor the dead.
fn removed(
    world: &mut CollisionWorld,
    player: &Player,
    props: &Props,
    creatures: &Query<(Entity, &Creature)>,
    warps: &Query<&Warp>,
    loot: &Query<(Entity, &Transform), With<pickups::Pickup>>,
) -> Option<(String, Vec<Entity>)> {
    let pair = |e: Entity| warps.get(e).ok().map(|w| ("warp".to_string(), std::iter::once(e).chain(w.twin).collect::<Vec<_>>()));
    let (eye, dir) = player.sight();
    if let Some(found) = pointed_warp(world, (eye, dir), props).and_then(pair) {
        return Some(found);
    }
    let met = pointed(world, player, props, creatures);
    // (A pickup floats, and nothing stops at it: one the line of sight goes
    // by before whatever else it meets, if that's seen straight.)
    let reach = match met {
        Some((_, point, _, map)) if map.is_same() => (point - eye).dot(dir),
        Some(_) => 0.0,
        None => REACH,
    };
    let along = |at: Vec3| (at - eye).dot(dir);
    let by = loot.iter().filter(|(_, tf)| (0.0..reach).contains(&along(tf.translation)) && (eye + dir * along(tf.translation)).distance(tf.translation) < LOOT_ROUND);
    if let Some((e, _)) = by.min_by(|a, b| along(a.1.translation).total_cmp(&along(b.1.translation))) {
        return Some(("pickup".to_string(), vec![e]));
    }
    let e = met?.0?;
    if let Some(found) = pair(e) {
        return Some(found);
    }
    let name = match creatures.get(e) {
        Ok((_, c)) => c.brain.species.name().to_lowercase(),
        Err(_) if props.vehicle_body(e).is_some() => "vehicle".to_string(),
        Err(_) => "prop".to_string(),
    };
    Some((name, vec![e]))
}

/// A joint tool or "Unjoin" used on what the crosshair's on (a prop, a
/// vehicle, a creature or a framed warp's end): what to say about it. Two
/// things are joined only if they were seen the same way (both straight, or
/// both through the same warps) and the line between them goes through no
/// warp: a joint's a straight line in one space, so through one it would
/// reach right across the world.
pub(crate) fn use_tool(
    kind: Spawnable,
    settings: &mut SpawnSettings,
    world: &mut CollisionWorld,
    player: &Player,
    props: &mut Props,
    bodies: &Query<&props::Prop>,
    creatures: &Query<(Entity, &Creature)>,
) -> String {
    let Some((thing, point, normal, seen)) = pointed(world, player, props, creatures) else { return "Nothing there".to_string() };
    let Spawnable::Joint(joint) = kind else {
        // Unjoin.
        let Some(e) = thing else { return crate::input::worded("{Alt} a thing to unjoin it") };
        let held: Vec<_> = props.joins.iter().filter(|j| j.a == e || j.b == Some(e)).map(|j| j.handle).collect();
        for h in &held {
            props.physics.world.remove_impulse_joint(*h);
        }
        props.joins.retain(|j| !held.contains(&j.handle));
        return format!("{} joint{} taken off", held.len(), if held.len() == 1 { "" } else { "s" });
    };
    match settings.first.take() {
        None => {
            let Some((e, (pos, rot))) = thing.and_then(|e| pose_of(e, props, bodies, creatures).map(|p| (e, p))) else {
                return format!("{}: {} a thing first, then what to join it to", joint.name(), crate::input::worded("{alt}"));
            };
            settings.first = Some((e, rot.inverse() * (point - pos), rot.inverse() * normal, seen));
            format!("{}: now {} what to join it to (or the world)", joint.name(), crate::input::worded("{alt}"))
        }
        Some((first, at, out, was)) => {
            if thing == Some(first) {
                settings.first = Some((first, at, out, was));
                return "Pick something else to join it to".to_string();
            }
            let Some((pos, rot)) = pose_of(first, props, bodies, creatures) else { return "It's gone".to_string() };
            let (from, normal_a) = (pos + rot * at, rot * out);
            if was != seen || world.warps.pass(from, point).is_some() {
                settings.first = Some((first, at, out, was));
                return "Can't join through a warp".to_string();
            }
            let Some(a) = hold_by(first, props, bodies, creatures) else { return "It's gone".to_string() };
            let (b, other) = match thing.and_then(|e| hold_by(e, props, bodies, creatures).map(|b| (b, e))) {
                Some((b, e)) => (b, Some(e)),
                None => (props.physics.ground, None),
            };
            // A warp that doesn't fall is held where it's put, as the world
            // is: joined to the world, nothing changes; and what's put face
            // to face with it is moved to it, not it to that.
            let held = props.physics.is_warp(a) && props.physics.world.bodies.get(a).is_some_and(|b| b.is_fixed());
            if held && other.is_none() {
                settings.first = Some((first, at, out, was));
                return "That warp's held where it is already: pick something to join to it".to_string();
            }
            // (Face to face with a creature: against its side, not in it.)
            let (from, point) = match joint.snaps() {
                true => (outside(first, from, normal_a, creatures), other.map_or(point, |e| outside(e, point, normal, creatures))),
                false => (from, point),
            };
            let start = End { body: a, point: from, normal: normal_a };
            let end = End { body: b, point, normal };
            let (start, end) = if held && joint.snaps() { (end, start) } else { (start, end) };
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

/// To the warp tool, a surface whose way out is nearer level than this
/// (the sine of 35°) is a wall: an end's put flat against it. An end's put
/// this far (m) off what it's on, and turned to eighths of a turn with
/// [`SpawnSettings::snap`] on.
const STEEP: f32 = 0.57;
const OFF: f32 = 0.02;
const EIGHTH: f32 = std::f32::consts::FRAC_PI_4;

/// Where the warp tool puts an end of a pair made as `pair` says, aimed as
/// `aimed` is: its middle, and how it's turned (x across it, y along it, z
/// out of its front). On a wall, flat against it, its front out of it and
/// its length upright (as up is there), centred on the point unless that's
/// so low it would go into the ground, then its foot on the ground; on the
/// ground (or a ceiling), stood on it like a door (hung from the ceiling),
/// its foot at the point, its front to the player and turned as the view
/// is (to eighths of a turn, if `snap`); with `flat`, lying on it, its front
/// out of it and its length away from the player; in mid-air, stood
/// there, its middle at the point. A frame's bars are kept that much
/// further off.
pub fn warp_end(world: &mut CollisionWorld, player: &Player, aimed: &Aim, pair: Pair, flat: bool, snap: bool) -> (Vec3, Quat) {
    let (point, normal) = (aimed.point, aimed.normal);
    let (half, thick) = (pair.half(), pair.bars().unwrap_or(0.0));
    let up = world.pull.up(point);
    let level = world.pull.frame(point);
    // The way the view faces there, across the ground (the way the sight
    // goes on there, if that's straight up or down).
    let (frame, yaw) = stance_seen(world, player, point, aimed.map);
    let across = |v: Vec3| (v - up * v.dot(up)).try_normalize();
    let mut ahead = across(frame.facing(yaw)).or(across(aimed.way)).unwrap_or(level.facing(0.0));
    if snap {
        ahead = level.facing((level.yaw(ahead) / EIGHTH).round() * EIGHTH);
    }
    if aimed.hit.is_none() {
        return (point, warp::facing(-ahead, up, ahead));
    }
    if normal.dot(up).abs() < STEEP {
        let rot = warp::facing(normal, up, ahead);
        let mut pos = point + normal * (OFF + thick * 0.5);
        // (Too low on the wall: up out of the ground under it. A frame
        // stands on the ground; with none, the end's foot is right on it,
        // where the wall's is: its hole reaches a hair past its foot
        // ([`warp::HOLE_FOOT`]), so what slides along the floor into it
        // meets no sill.)
        let length = rot * Vec3::Y;
        let drop = (half.y + thick) * length.dot(up);
        let over = if pair.frame { OFF } else { 0.0 };
        let from = point + normal * (OFF + 0.03);
        let ground = world.raycast_static(from, from - up * (drop + OFF)).filter(|(_, n)| n.dot(up).abs() > 0.5).map(|(t, _)| t * (drop + OFF));
        if let Some(below) = ground {
            pos += length * ((drop + over - below) / length.dot(up).max(0.3));
        }
        return (pos, rot);
    }
    if flat {
        let away = (ahead - normal * ahead.dot(normal)).normalize_or(normal.any_orthonormal_vector());
        return (point + normal * (OFF + thick * 0.5), warp::facing(normal, away, away));
    }
    // (Up out of the ground, or down from a ceiling.)
    let out = if normal.dot(up) > 0.0 { up } else { -up };
    (point + out * (half.y + thick + OFF), warp::facing(-ahead, up, ahead))
}

/// The spawn tool's in hand, to be worked: not put away for a vehicle's
/// own guns (from such a seat, right click spawns, as with nothing in
/// hand).
pub fn wielded(settings: &PlayerSettings, player: &Player) -> bool {
    settings.weapon == Weapon::Spawner && !player.seat.is_some_and(|s| s.armed)
}

/// What works the spawn menu's pick (puts it down, uses the tool): the
/// spawn tool's trigger, with that in hand; else right click.
pub fn button(settings: &PlayerSettings, player: &Player) -> Action {
    if wielded(settings, player) { Action::Fire } else { Action::Alt }
}

/// [`button`] is the spawn menu's just now, for what's picked there: the
/// mouse is for aiming (the menu shut, or open beside the world), the spawn
/// tool's in hand or nothing in hand uses right click, and no creature's
/// being driven (whose attack and special move the buttons would be).
pub fn button_free(game: &GameState, settings: &PlayerSettings, possession: &crate::possess::Possession) -> bool {
    game.aiming() && (settings.weapon == Weapon::Spawner || !settings.weapon.uses_right_click()) && possession.creature.is_none()
}

/// Whether there's room for an end made as `pair` says at `pos` turned
/// `rot`: a framed one's bars clear of the world, of what's about and of the
/// player. (Without a frame, there's nothing of it in anything's way.)
pub fn room_for_end(world: &mut CollisionWorld, player: &Player, pair: Pair, (pos, rot): (Vec3, Quat)) -> Result<(), &'static str> {
    let Some(thick) = pair.bars() else { return Ok(()) };
    let mut scratch = Vec::new();
    for (middle, half) in warp::bars(pair.half(), thick) {
        let obb = Obb { pos: pos + rot * middle, rot, half, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 1.0, form: Form::Cuboid };
        if !player.clear_of(&obb) {
            return Err("You're in the way of its frame");
        }
        if physics::overlaps(world, &obb, &mut scratch) {
            return Err("No room there for its frame");
        }
    }
    Ok(())
}

/// The warp's end the sight's on, if it's on one before anything else:
/// one of its frame's bars, or its face (open or closed).
fn pointed_warp(world: &mut CollisionWorld, (eye, dir): (Vec3, Vec3), props: &Props) -> Option<Entity> {
    if world.warps.is_empty() {
        return None;
    }
    let to = eye + dir * REACH;
    let hit = world.ray(eye, to);
    if let Some(e) = hit.and_then(|h| h.body).and_then(|k| props.warp(k)) {
        return Some(e);
    }
    // (A plain ray stops a hair short of an open end: that's on it too.)
    let (gate, t) = world.warps.meet(eye, to)?;
    let nearer = hit.is_none_or(|h| t <= h.t + 2.0 * warp::FLUSH / REACH);
    nearer.then(|| world.warps.gate(gate).and_then(crate::warps::entity_of)).flatten()
}

/// The lone end `end` no longer to be taken back on its own (gone, or one
/// of a pair now).
fn forget(history: &mut Vec<Undo>, end: Entity) {
    history.retain(|u| !matches!(u, Undo::Spawned(Spawnable::Warp, things) if things[..] == [end]));
}

/// The warp tool ([`Spawnable::Warp`]) at work. A right click on a warp's
/// end picks its pair (its options loaded into the tool's); anywhere else,
/// it puts an end down where [`warp_end`] says: the first of a pair on its
/// own (closed, till it has its twin), the second linked to it, and the
/// pair picked. Whichever is being made or changed (the end on its own, the
/// pair picked) is made again as the options say whenever they change. An
/// end on its own goes when the tool's put away (and the pair picked is let
/// go); each is forgotten once it's gone (taken back, removed, a new world).
#[allow(clippy::too_many_arguments)]
pub(crate) fn warp_tool(
    mut commands: Commands,
    mut settings: ResMut<SpawnSettings>,
    mut world: ResMut<CollisionWorld>,
    player: Res<Player>,
    (looks, mut meshes, mut props): (Option<Res<WarpLooks>>, ResMut<Assets<Mesh>>, ResMut<Props>),
    warps: Query<&Warp>,
) {
    let s = &mut *settings;
    if s.lone.is_some_and(|e| !warps.contains(e)) {
        s.lone = None;
    }
    if s.selected.is_some_and(|e| !warps.contains(e)) {
        s.selected = None;
    }
    if s.chosen != Spawnable::Warp {
        if let Some(e) = s.lone.take() {
            commands.entity(e).despawn();
            forget(&mut s.history, e);
        }
        s.selected = None;
        return;
    }
    let pair = s.pair.limited();
    if let Some(e) = s.lone.or(s.selected)
        && warps.get(e).is_ok_and(|w| w.pair != pair)
    {
        crate::warps::alter(&mut commands, e, pair);
    }
    if s.request != Some(Spawnable::Warp) {
        return;
    }
    s.request = None;
    let Some(looks) = looks else { return };
    let sight = player.sight();
    if let Some(e) = pointed_warp(&mut world, sight, &props).filter(|e| warps.contains(*e)) {
        if s.lone == Some(e) {
            s.note = Some((crate::input::worded("Warp: now {alt} where its other end goes"), 3.0));
            return;
        }
        // (An end put down on its own would be left without its twin.)
        if let Some(lone) = s.lone.take() {
            commands.entity(lone).despawn();
            forget(&mut s.history, lone);
        }
        s.selected = Some(e);
        s.pair = warps.get(e).map_or(pair, |w| w.pair);
        s.note = Some(("Warp: changing the pair picked (New pair lets go of it)".to_string(), 3.0));
        return;
    }
    let aimed = aim_through(&mut world, sight);
    let at = warp_end(&mut world, &player, &aimed, pair, s.lay_flat, s.snap);
    if let Err(why) = room_for_end(&mut world, &player, pair, at) {
        s.note = Some((why.to_string(), 2.0));
        return;
    }
    let end = crate::warps::spawn_end(&mut commands, &looks, &mut meshes, &mut props, pair, at);
    commands.entity(end).insert(Spawned(Spawnable::Warp));
    match s.lone.take() {
        None => {
            (s.lone, s.selected) = (Some(end), None);
            remember(&mut s.history, Undo::Spawned(Spawnable::Warp, vec![end]));
            s.note = Some((crate::input::worded("Warp: now {alt} where its other end goes"), 3.0));
        }
        Some(first) => {
            crate::warps::link(&mut commands, first, end);
            forget(&mut s.history, first);
            remember(&mut s.history, Undo::Spawned(Spawnable::Warp, vec![first, end]));
            s.selected = Some(first);
            s.note = None;
        }
    }
}

/// With the warp tool picked: the pair picked, both its ends outlined; and
/// while it can be used, where the next end would go (its outline, and
/// which way its front faces; red, if it can't go there), joined to the
/// end on its own if there is one; or, with the crosshair on a warp, that
/// pair outlined, to be picked.
#[allow(clippy::too_many_arguments)]
pub(crate) fn show_warp(
    mut gizmos: Gizmos,
    (game, player_settings, possession): (Res<GameState>, Res<PlayerSettings>, Res<crate::possess::Possession>),
    settings: Res<SpawnSettings>,
    mut world: ResMut<CollisionWorld>,
    player: Res<Player>,
    props: Res<Props>,
    warps: Query<(&Warp, &Transform)>,
) {
    if settings.chosen != Spawnable::Warp || !game.playing() || player.in_death_cam() {
        return;
    }
    let (good, bad, picked, first) = (Color::srgb(0.35, 1.0, 0.45), Color::srgb(1.0, 0.35, 0.3), Color::srgb(1.0, 0.85, 0.3), Color::srgb(0.95, 0.95, 1.0));
    // An end's outline, a little bigger than it (and its frame), so it's
    // seen round it rather than in it; where its middle is.
    fn outline(gizmos: &mut Gizmos, warps: &Query<(&Warp, &Transform)>, e: Entity, colour: Color) -> Option<Vec3> {
        let (warp, tf) = warps.get(e).ok()?;
        let rim = warp.pair.bars().unwrap_or(0.0) + 0.03;
        gizmos.rect(Isometry3d::new(tf.translation, tf.rotation), (warp.pair.half() + Vec2::splat(rim)) * 2.0, colour);
        Some(tf.translation)
    }
    let pair_of = |e: Entity| std::iter::once(e).chain(warps.get(e).ok().and_then(|(w, _)| w.twin));
    if let Some(e) = settings.selected {
        for end in pair_of(e) {
            outline(&mut gizmos, &warps, end, picked);
        }
    }
    let aiming = game.spawn_menu || button_free(&game, &player_settings, &possession);
    if !aiming {
        return;
    }
    let sight = player.sight();
    if let Some(e) = pointed_warp(&mut world, sight, &props) {
        if settings.selected.is_none_or(|s| pair_of(s).all(|end| end != e)) {
            for end in pair_of(e) {
                outline(&mut gizmos, &warps, end, first);
            }
        }
        return;
    }
    let pair = settings.pair.limited();
    let aimed = aim_through(&mut world, sight);
    let (pos, rot) = warp_end(&mut world, &player, &aimed, pair, settings.lay_flat, settings.snap);
    let colour = if room_for_end(&mut world, &player, pair, (pos, rot)).is_ok() { good } else { bad };
    gizmos.rect(Isometry3d::new(pos, rot), pair.size, colour);
    if let Some(thick) = pair.bars() {
        gizmos.rect(Isometry3d::new(pos, rot), pair.size + Vec2::splat(thick * 2.0), colour);
    }
    let front = rot * Vec3::Z;
    gizmos.arrow(pos, pos + front * (0.25 + 0.15 * pair.half().min_element()), colour);
    if let Some(lone) = settings.lone
        && let Some(at) = outline(&mut gizmos, &warps, lone, picked)
    {
        gizmos.line(at, pos, picked);
    }
}

/// While the menu is open, or the spawn tool's in hand: a wireframe of
/// what's picked, where Spawn would put it. With a joint tool, a line from the first thing picked to the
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
    (bodies, creatures): (Query<&props::Prop>, Query<(Entity, &Creature)>),
) {
    let Some(current) = current else { return };
    if !game.playing() || player.in_death_cam() {
        return;
    }
    let kind = settings.chosen;
    let good = Color::srgb(0.35, 1.0, 0.45);
    if let Some((first, at, _, was)) = settings.first
        && let Some((pos, rot)) = pose_of(first, &props, &bodies, &creatures)
    {
        let aimed = pointed(&mut world, &player, &props, &creatures);
        let to = aimed.map_or(player.sight().0 + player.sight().1 * 5.0, |p| p.1);
        // (Red, where it can't be joined: through a warp.)
        let through = aimed.is_some_and(|p| p.3 != was) || world.warps.pass(pos + rot * at, to).is_some();
        let colour = if through { Color::srgb(1.0, 0.35, 0.3) } else { Color::srgb(1.0, 0.85, 0.3) };
        gizmos.line(pos + rot * at, to, colour);
        gizmos.sphere(Isometry3d::from_translation(pos + rot * at), 0.06, colour);
    }
    // A bridge's first end, to the crosshair.
    if let Some(from) = settings.from {
        let to = pointed(&mut world, &player, &props, &creatures).map_or(player.sight().0 + player.sight().1 * 5.0, |p| p.1);
        gizmos.line(from, to, Color::srgb(1.0, 0.85, 0.3));
        gizmos.sphere(Isometry3d::from_translation(from), 0.08, Color::srgb(1.0, 0.85, 0.3));
    }
    // (What changes the world is shown by [`crate::edit`].)
    if !(game.spawn_menu || settings.picker.wielded && game.aiming()) || kind.tool() || kind.edits() {
        return;
    }
    if let Spawnable::Structure(structure) = kind {
        // Each piece's box where it would go (the box round them all, if
        // there are a great many); a cross, if it can't go there.
        match raise(structure, &settings, &mut world, &player, &mut crate::maze::Rng::new(1)) {
            Ok((built, ..)) if built.pieces.len() <= OUTLINED => {
                for p in &built.pieces {
                    gizmos.cube(Transform { translation: p.pos, rotation: p.rot, scale: p.shape.form().1 * 2.0 }, good);
                }
            }
            Ok((built, at, frame)) => {
                // (Square to the frame it's stood in.)
                let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
                for p in &built.pieces {
                    let (middle, reach) = (frame.local(p.pos - at), Piece { rot: frame.0.inverse() * p.rot, ..*p }.extent());
                    (lo, hi) = (lo.min(middle - reach), hi.max(middle + reach));
                }
                gizmos.cube(Transform { translation: at + frame.out((lo + hi) * 0.5), rotation: frame.0, scale: hi - lo }, good);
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
                // (Over the floor along the up there: `rot` is the frame
                // it's put down in.)
                let (frame, up) = (Frame(rot), rot * Vec3::Y);
                let at = pos + up * FLOAT;
                gizmos.rect(Isometry3d::new(at, frame.turned(player.yaw)), Vec2::splat(0.6), good);
                gizmos.line(pos, at - up * 0.3, good);
            }
            Spawnable::Creature(Species::Centipede) => {
                // A centipede's head, on the floor, and the coil of its body round it.
                let up = rot * Vec3::Y;
                let floor = pos - up * (HALF + RADIUS);
                gizmos.sphere(Isometry3d::from_translation(floor + up * SEGMENT), SEGMENT, good);
                let coil = Isometry3d::new(floor + up * 0.02, rot * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2));
                gizmos.circle(coil, 0.9, good);
            }
            Spawnable::Creature(species) => {
                // What of it can be hit: a ball, or two with their sides
                // joined (as it stands, in the frame it's put down in).
                let (a, b, r) = species.shape(pos, false);
                let (a, b) = (pos + rot * (a - pos), pos + rot * (b - pos));
                for at in [a, b] {
                    gizmos.sphere(Isometry3d::from_translation(at), r, good);
                }
                if a.distance(b) > 1e-3 {
                    for x in [-r, r] {
                        gizmos.line(a + rot * Vec3::X * x, b + rot * Vec3::X * x, good);
                    }
                }
            }
            Spawnable::Joint(_) | Spawnable::Unjoin | Spawnable::Remove | Spawnable::Possess | Spawnable::Grapple | Spawnable::Blink | Spawnable::Warp => {}
            Spawnable::Structure(_) | Spawnable::Addition(_) | Spawnable::Erase | Spawnable::Brush(_) | Spawnable::Cut | Spawnable::Fit(_) => {}
            Spawnable::Move | Spawnable::Paint | Spawnable::Mend | Spawnable::Kit(_) | Spawnable::Blueprint => {}
        }
    }
}

/// A structure of more pieces than this is shown, before it's built, as
/// the box round all of it.
const OUTLINED: usize = 160;

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn with_the_spawn_tool_in_hand_its_trigger_works_the_pick_and_right_click_opens_its_menu() {
        let mut w = World::new();
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings { weapon: Weapon::Gun, ..default() });
        w.init_resource::<crate::possess::Possession>();
        w.init_resource::<Player>();
        w.init_resource::<SpawnSettings>();
        w.init_resource::<crate::combat::Combat>();
        w.init_resource::<Time>();
        w.init_resource::<Time<Real>>();
        w.init_resource::<ButtonInput<MouseButton>>();
        // A frame with `button` going down (or held on, or let go), `wait`
        // seconds after the last: what was asked for, if anything.
        fn frame(w: &mut World, change: Option<(MouseButton, bool)>, wait: f32) -> Option<Spawnable> {
            w.resource_mut::<ButtonInput<MouseButton>>().clear();
            match change {
                Some((button, true)) => w.resource_mut::<ButtonInput<MouseButton>>().press(button),
                Some((button, false)) => w.resource_mut::<ButtonInput<MouseButton>>().release(button),
                None => {}
            }
            w.resource_mut::<Time<Real>>().advance_by(std::time::Duration::from_secs_f32(wait));
            w.run_system_once(keys).unwrap();
            w.run_system_once(picker).unwrap();
            w.resource_mut::<SpawnSettings>().request.take()
        }
        let (left, right) = (MouseButton::Left, MouseButton::Right);
        // With the pistol in hand: right click spawns, and left doesn't.
        assert_eq!(frame(&mut w, Some((left, true)), 0.02), None);
        frame(&mut w, Some((left, false)), 0.02);
        assert_eq!(frame(&mut w, Some((right, true)), 0.02), Some(Spawnable::Cube));
        frame(&mut w, Some((right, false)), 0.02);
        assert!(!w.resource::<SpawnSettings>().picker.wielded && !w.resource::<GameState>().spawn_menu);
        // With the tool: its trigger does, and is seen to; right click
        // opens its menu instead (the mouse the menu's), spawning nothing.
        w.resource_mut::<PlayerSettings>().weapon = Weapon::Spawner;
        w.resource_mut::<crate::combat::Combat>().since_shot = 5.0;
        assert_eq!(frame(&mut w, Some((left, true)), 0.02), Some(Spawnable::Cube));
        assert!(w.resource::<SpawnSettings>().picker.wielded && w.resource::<crate::combat::Combat>().since_shot == 0.0);
        frame(&mut w, Some((left, false)), 0.02);
        assert_eq!(frame(&mut w, Some((right, true)), 0.02), None);
        let game = w.resource::<GameState>();
        assert!(game.spawn_menu && !game.aiming() && w.resource::<SpawnSettings>().picker.held);
        // Let go at once, it was a click: the menu stays, to be clicked in
        // (and the trigger's the menu's meanwhile); pressed again, whatever
        // the pointer's on is to be taken, and the menu shut.
        assert_eq!(frame(&mut w, Some((right, false)), 0.05), None);
        assert!(w.resource::<SpawnSettings>().picker.take.is_none() && !w.resource::<SpawnSettings>().picker.held);
        assert_eq!(frame(&mut w, Some((left, true)), 0.3), None);
        frame(&mut w, Some((left, false)), 0.02);
        frame(&mut w, Some((right, true)), 0.02);
        assert_eq!(w.resource_mut::<SpawnSettings>().picker.take.take(), Some(false));
        frame(&mut w, Some((right, false)), 0.02);
        // Held a while and let go: taken as the button's let go.
        w.resource_mut::<GameState>().spawn_menu = false;
        frame(&mut w, None, 0.02);
        frame(&mut w, Some((right, true)), 0.02);
        frame(&mut w, None, FLICK);
        assert!(w.resource::<SpawnSettings>().picker.take.is_none());
        frame(&mut w, Some((right, false)), 0.02);
        assert_eq!(w.resource_mut::<SpawnSettings>().picker.take.take(), Some(true));
        // Left beside the world (the grid: a click on the world), the
        // trigger works again and right click brings the mouse back to it;
        // the wheel and the list are shut by a click on the world.
        w.resource_mut::<PlayerSettings>().spawn_look = Look::Grid;
        w.resource_mut::<GameState>().spawn_aside = true;
        assert_eq!(frame(&mut w, Some((left, true)), 0.02), Some(Spawnable::Cube));
        frame(&mut w, Some((left, false)), 0.02);
        frame(&mut w, Some((right, true)), 0.02);
        assert!(w.resource::<GameState>().in_spawn_menu());
        frame(&mut w, Some((right, false)), 0.02);
        w.resource_mut::<PlayerSettings>().spawn_look = Look::Wheel;
        w.resource_mut::<GameState>().spawn_aside = true;
        frame(&mut w, None, 0.02);
        assert!(!w.resource::<GameState>().spawn_menu && w.resource::<GameState>().aiming());
        // A tool picked is worked by the trigger too, a click at a time;
        // from a seat with guns of its own the spawn tool's put away, and
        // right click spawns as with nothing in hand.
        w.resource_mut::<SpawnSettings>().chosen = Spawnable::Remove;
        assert_eq!(frame(&mut w, Some((left, true)), 0.02), Some(Spawnable::Remove));
        assert_eq!(frame(&mut w, None, 0.5), None);
        frame(&mut w, Some((left, false)), 0.02);
        let seat = Vehicle::new(Kind::Arthropod, Vec3::ZERO, Quat::IDENTITY).seat();
        w.resource_mut::<Player>().seat = Some(crate::player::Seat { armed: true, ..seat });
        assert_eq!(frame(&mut w, Some((left, true)), 0.02), None);
        frame(&mut w, Some((left, false)), 0.02);
        assert_eq!(frame(&mut w, Some((right, true)), 0.02), Some(Spawnable::Remove));
        assert!(!w.resource::<GameState>().spawn_menu);
    }

    #[test]
    fn nothing_is_spawned_lying_dead_but_from_the_free_camera() {
        // Right click held with a crate picked (and one asked for already):
        // asked for, alive or off with the free camera while dead; lying
        // dead, watched as it lies, not (and what was asked for is let go).
        for (dead, free, wanted) in [(false, false, true), (true, false, false), (true, true, true)] {
            let mut w = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
            w.insert_resource(time);
            w.insert_resource(ButtonInput::<KeyCode>::default());
            let mut mouse = ButtonInput::<MouseButton>::default();
            mouse.press(MouseButton::Right);
            w.insert_resource(mouse);
            w.insert_resource(GameState { menu_open: false, ..default() });
            w.insert_resource(PlayerSettings::default());
            w.insert_resource(crate::possess::Possession::default());
            let free = free.then(crate::player::FreeCam::default);
            let mut player = Player::default();
            (player.dead, player.free) = (dead, free);
            w.insert_resource(player);
            let asked = dead.then_some(Spawnable::Cube);
            w.insert_resource(SpawnSettings { chosen: Spawnable::Cube, request: asked, ..default() });
            w.run_system_once(keys).unwrap();
            let request = w.resource::<SpawnSettings>().request;
            assert_eq!(request.is_some(), wanted, "dead {dead}, free camera {}: asked for {request:?}", free.is_some());
            assert_eq!(w.resource::<Player>().in_death_cam(), dead && free.is_none());
        }
    }

    #[test]
    fn the_menu_shows_a_page_or_what_is_typed_and_keeps_the_last_picked() {
        // Every one on just one page, in order.
        for kind in Spawnable::ALL {
            assert_eq!(SpawnPage::ALL.iter().filter(|p| p.items().contains(&kind)).count(), 1, "{kind:?}");
        }
        assert_eq!(SpawnPage::Tools.items(), [Spawnable::Possess, Spawnable::Grapple, Spawnable::Blink, Spawnable::Warp, Spawnable::Remove]);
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
        assert_eq!(SpawnPage::Building.items().len(), Addition::ALL.len() + 4);
        assert_eq!(SpawnPage::Blueprints.items().len(), Kit::ALL.len() + 1);
        assert_eq!(SpawnPage::Terrain.items(), [Tool(Brush::Raise), Tool(Brush::Lower), Tool(Brush::Flatten), Tool(Brush::Smooth), Spawnable::Cut]);
        assert_eq!(SpawnPage::Rooms.items(), Fit::ALL.map(Spawnable::Fit));
        assert_eq!([SpawnPage::named("struct"), SpawnPage::named("BUILD"), SpawnPage::named("terrain"), SpawnPage::named("tools")], [Some(SpawnPage::Structures), Some(SpawnPage::Building), Some(SpawnPage::Terrain), Some(SpawnPage::Tools)]);
        assert_eq!(SpawnPage::named("rooms"), Some(SpawnPage::Rooms));
        // By name (as the harness picks them, and the box finds them):
        // none of them called what anything else is, whatever's done with
        // spaces and capitals.
        let plain = |k: &Spawnable| k.name().replace(' ', "").to_lowercase();
        for a in Spawnable::ALL.iter().filter(|k| k.edits() || matches!(k, Built(_))) {
            assert_eq!(Spawnable::ALL.iter().filter(|b| plain(a) == plain(b)).count(), 1, "more than one called {}", a.name());
        }
        // What a click does with each: a structure, a piece or a blueprint
        // once, however long it's held; the bridge, Erase, Move, Paint,
        // Mend, Cut and the room tools as tools, a click each; the brushes for themselves; the world's own
        // left to the world's tools.
        for kind in Spawnable::ALL {
            let (built, piece, brush, fit) = (matches!(kind, Built(_)), matches!(kind, Piece(_)), matches!(kind, Tool(_)), matches!(kind, Spawnable::Fit(_)));
            let bridge = kind == Built(Structure::Bridge);
            let piece = piece || matches!(kind, Spawnable::Kit(_) | Spawnable::Blueprint);
            let once = matches!(kind, Spawnable::Erase | Spawnable::Move | Spawnable::Paint | Spawnable::Mend | Spawnable::Cut);
            assert_eq!(kind.single(), built || piece, "{kind:?}");
            assert_eq!(kind.edits(), piece || brush || fit || once, "{kind:?}");
            assert!(!brush || (kind.tool() && kind.own_clicks()), "{kind:?}");
            assert!(!(bridge || fit || once) || (kind.tool() && !kind.own_clicks()), "{kind:?}");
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

    /// A world of planetoids as the game has it (its collision world, with
    /// its pull, and the world): one smooth ball of radius `r` at the
    /// middle, inside a hollow one of `shell`'s radius if there's to be one.
    fn planetoid(r: f32, shell: Option<f32>) -> (CollisionWorld, CurrentWorld) {
        use crate::procedural::{Kind, PlanetoidSettings, ProcSettings, Shell};
        let ball = PlanetoidSettings { count: 1, variety: 0.0, shapes: 0.0, bumps: 0.0, trees: 0.0, size: r, bridges: false, ..default() };
        let planetoids = match shell {
            Some(radius) => PlanetoidSettings { shell: Shell::Sphere, shell_radius: radius, shell_bumps: 0.0, ..ball },
            None => ball,
        };
        let w = crate::procedural::generate(&ProcSettings { kind: Kind::Planetoids, planetoids, ..default() }, 1).expect("made");
        let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
        world.pull = w.pull.clone();
        (world, CurrentWorld { level: crate::Level::Procedural(Box::new(w)), settings: default(), generation_ms: 0.0, triangles: 0, vertices: 0 })
    }

    /// A body standing at `feet` on ground whose up is `up` (its frame
    /// upright there), looking at `target`.
    fn looking(feet: Vec3, up: Vec3, target: Vec3) -> Player {
        let mut player = Player::default();
        player.frame = Frame::upright(up);
        player.pos = feet + up * (HALF + RADIUS + 0.02);
        let d = player.frame.local((target - player.eye()).normalize());
        (player.yaw, player.pitch) = ((-d.x).atan2(-d.z), d.y.asin());
        player
    }

    /// [`looking`], flying `high` over the ground there (out of the way of
    /// what's put down round the target).
    fn hovering(feet: Vec3, up: Vec3, high: f32, target: Vec3) -> Player {
        let mut player = looking(feet, up, target);
        (player.mode, player.pos) = (MoveMode::Fly, feet + up * high);
        let d = player.frame.local((target - player.eye()).normalize());
        (player.yaw, player.pitch) = ((-d.x).atan2(-d.z), d.y.asin());
        player
    }

    /// On a ball of radius `r` about the middle (or the inside of a hollow
    /// one), the ground `metres` round from straight out along `out` (or
    /// nearly: see below), the way round it going towards `way`. (A little
    /// off the very point: where `out` is along an axis, the ball's mesh
    /// has a corner, and a long ray straight through one can miss it.)
    fn round(r: f32, out: Vec3, way: Vec3, metres: f32) -> Vec3 {
        let out = (out + Vec3::new(0.013, 0.007, -0.011)).normalize();
        let way = (way - out * way.dot(out)).normalize();
        (out * (metres / r).cos() + way * (metres / r).sin()) * r
    }

    #[test]
    fn things_are_put_standing_out_of_a_ball_wherever_it_is_aimed_at() {
        // On top of a ball, on its side, under it and part way round; and
        // on the inside of a hollow ball round it, heads to the middle.
        let (mut ball, on_ball) = planetoid(20.0, None);
        let (mut hollow, in_hollow) = planetoid(10.0, Some(60.0));
        let s = SpawnSettings::default();
        let slant = Vec3::new(0.3, -0.5, 0.8).normalize();
        for (out, inside) in [(Vec3::Y, false), (Vec3::X, false), (Vec3::NEG_Y, false), (slant, false), (Vec3::X, true), (Vec3::NEG_Y, true)] {
            let (world, current, r) = if inside { (&mut hollow, &in_hollow, 60.0) } else { (&mut ball, &on_ball, 20.0) };
            // (The way up: out of the ball, or in to the middle.)
            let up_at = |p: Vec3| if inside { -p.normalize() } else { p.normalize() };
            let height = |p: Vec3| if inside { r - p.length() } else { p.length() - r };
            let way = out.any_orthonormal_vector();
            let player = looking(round(r, out, way, 4.0), up_at(round(r, out, way, 4.0)), round(r, out, way, 0.0));
            let target = aim(world, &player);
            let up = up_at(target.0);
            assert!(target.0.distance(round(r, out, way, 0.0)) < 0.2 && target.1.dot(up) > 0.99, "{out} {inside}: aimed at {target:?}");
            // (Facing away from the player, across the ground there.)
            let ahead = |pos: Vec3, rot: Quat| {
                let away = pos - player.pos;
                (rot * Vec3::NEG_Z).dot((away - up * away.dot(up)).normalize())
            };
            for kind in [Spawnable::Cube, Spawnable::Creature(Species::Walker), Spawnable::Vehicle(Kind::Jeep), Spawnable::Loot(Loot::Health)] {
                let what = format!("{kind:?} at {out}{}", if inside { " inside" } else { "" });
                let (pos, rot) = place(kind, s.shape(kind), target, Map::SAME, world, &player, current).unwrap_or_else(|| panic!("{what}: no room"));
                // Right there, the way up there is up for it: on the
                // ground, out of it along the up (not along y).
                let over = match kind {
                    Spawnable::Cube => 0.52,
                    Spawnable::Creature(_) => HALF + RADIUS + 0.05,
                    Spawnable::Vehicle(_) => 0.03,
                    _ => 0.0,
                };
                assert!((rot * Vec3::Y).dot(up) > 0.999, "{what}: its up is {}, not {up}", rot * Vec3::Y);
                assert!((height(pos) - over).abs() < 0.08 && (pos - target.0 - up * over).length() < 0.08, "{what}: at {pos}, {} over", height(pos));
                if matches!(kind, Spawnable::Cube | Spawnable::Vehicle(_)) {
                    assert!(ahead(pos, rot) > 0.99, "{what}: facing {}", rot * Vec3::NEG_Z);
                }
            }
            // A creature put there stands in that frame from the start: a
            // centipede's coiled along the up there too.
            let mut rng = crate::maze::Rng::new(2);
            let (pos, rot) = place(Spawnable::Creature(Species::Centipede), Shape::Box(Vec3::ONE), target, Map::SAME, world, &player, current).expect("room");
            let brain = standing(Brain::new(Species::Centipede, pos, 1.0, &mut rng), Frame(rot));
            assert!(brain.body.up().dot(up) > 0.999 && brain.up.dot(up) > 0.999, "{out}: {}", brain.body.up());
            assert!(brain.segments.iter().all(|g| g.pos.distance(pos - up * (HALF + RADIUS - SEGMENT)) < 1e-3 && g.up.dot(up) > 0.999));
        }
        // In a level world, a creature's left as it was made.
        let brain = Brain::new(Species::Walker, Vec3::ONE, 1.0, &mut crate::maze::Rng::new(3));
        let (yaw, kept) = (brain.body.yaw, standing(brain, Frame::LEVEL));
        assert!(kept.body.frame == Frame::LEVEL && kept.up == Vec3::Y && kept.body.yaw == yaw);
    }

    #[test]
    fn room_is_looked_for_along_the_up_where_it_is_put() {
        // On the side of a ball: with a crate where a walker would stand, it
        // goes over the crate, out along the up there; with one beside
        // where it would stand (along y: across the ground there), it stands
        // where it would.
        let (mut world, current) = planetoid(20.0, None);
        let (out, way) = (Vec3::X, Vec3::Z);
        let player = looking(round(20.0, out, way, 4.0), round(20.0, out, way, 4.0).normalize(), round(20.0, out, way, 0.0));
        let target = aim(&mut world, &player);
        let up = target.0.normalize();
        let walker = Spawnable::Creature(Species::Walker);
        let (form, half) = Shape::Box(Vec3::ONE).form();
        let crate_at = |pos: Vec3| Obb { pos, rot: Quat::IDENTITY, half, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 30.0, form };
        for (crate_, over) in [(target.0 + up * 0.5, 1.9), (target.0 + up * (HALF + RADIUS + 0.05) + Vec3::Y, HALF + RADIUS + 0.05)] {
            *world.boxes_mut() = vec![crate_at(crate_)];
            let (pos, _) = place(walker, Shape::Box(Vec3::ONE), target, Map::SAME, &mut world, &player, &current).expect("room");
            let rise = (pos - target.0).dot(up);
            assert!((rise - over).abs() < 0.03 && (pos - target.0 - up * rise).length() < 1e-3, "{rise} up, {} aside", (pos - target.0 - up * rise).length());
        }
    }

    #[test]
    fn going_over_the_ground_keeps_to_it_round_a_small_ball() {
        // Eight metres on from the top of a ball of six, heading the same
        // way all along: over its shoulder and down its side, the frame
        // carried round with it, the ground found right under where it ends
        // (looked for no further than 0.3 m either way).
        let (mut world, _) = planetoid(6.0, None);
        let from = Vec3::new(0.07, 10.0, 0.05);
        let top = from + Vec3::NEG_Y * (10.0 * world.raycast(from, from + Vec3::NEG_Y * 10.0).expect("the top").0);
        let (at, n, frame) = over_ground(&mut world, top, Frame::upright(top.normalize()), Vec3::NEG_Z * 8.0, 0.3, true).expect("ground there");
        let round = 8.0f32 / 6.0;
        assert!(at.distance(Vec3::new(0.07, 6.0 * round.cos(), -6.0 * round.sin())) < 0.15 && n.dot(at.normalize()) > 0.99, "at {at}");
        assert!(frame.up().dot(at.normalize()) > 0.999 && frame.facing(0.0).distance(Vec3::new(0.0, -round.sin(), -round.cos())) < 0.03, "facing {}", frame.facing(0.0));
    }

    #[test]
    fn several_are_spread_over_the_ground_round_where_it_is_aimed_and_round_a_small_ball() {
        // Thirty walkers on a big ball and on a little one (where so many
        // go a good way round it), on top, at the side and underneath.
        let walker = Spawnable::Creature(Species::Walker);
        for r in [20.0, 6.0] {
            let (mut world, current) = planetoid(r, None);
            for out in [Vec3::Y, Vec3::X, Vec3::NEG_Y] {
                let way = out.any_orthonormal_vector();
                let player = hovering(round(r, out, way, 3.0), round(r, out, way, 3.0).normalize(), 4.0, round(r, out, way, 0.0));
                let spots = layout(walker, Shape::Box(Vec3::ONE), 30, &mut world, &player, &current);
                assert_eq!(spots.len(), 30, "on a ball of {r} at {out}");
                for (k, (pos, rot)) in spots.iter().enumerate() {
                    // Each standing on the ground under it, along the up
                    // there; none too near another.
                    let up = pos.normalize();
                    assert!((pos.length() - r - (HALF + RADIUS + 0.05)).abs() < 0.08 && (rot * Vec3::Y).dot(up) > 0.999, "on a ball of {r}: at {pos}, up {}", rot * Vec3::Y);
                    assert!(spots[..k].iter().all(|(q, _)| q.distance(*pos) > 1.1));
                }
                // About the point: the first right there, the rest round it.
                let middle = round(r, out, way, 0.0);
                assert!(spots[0].0.distance(middle + middle.normalize() * (HALF + RADIUS + 0.05)) < 0.1);
                let furthest = spots.iter().map(|(p, _)| p.angle_between(middle) * r).fold(0.0, f32::max);
                assert!(furthest < 10.0, "on a ball of {r}: one {furthest} m round");
            }
        }
    }

    #[test]
    fn on_a_block_things_stand_out_of_its_faces_and_round_its_edges() {
        // A world of a ball and a block beside it (the first seed that has
        // one): looking at the middle of the block's face furthest from the
        // ball, then towards that face's edge, standing on the face.
        use crate::procedural::pull::Core;
        let (mut world, current, block) = (1..40)
            .find_map(|seed| {
                use crate::procedural::{Kind, PlanetoidSettings, ProcSettings};
                let planetoids = PlanetoidSettings { count: 2, variety: 0.0, shapes: 1.0, bumps: 0.0, trees: 0.0, bridges: false, ..default() };
                let w = crate::procedural::generate(&ProcSettings { kind: Kind::Planetoids, planetoids, ..default() }, seed).ok()?;
                let block = *w.pull.masses().get(1).filter(|m| matches!(m.core, Core::Box { half } if half.min_element() > 2.0))?;
                let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
                world.pull = w.pull.clone();
                Some((world, CurrentWorld { level: crate::Level::Procedural(Box::new(w)), settings: default(), generation_ms: 0.0, triangles: 0, vertices: 0 }, block))
            })
            .expect("a block");
        let Core::Box { half } = block.core else { unreachable!() };
        let ball = world.pull.masses()[0].at;
        let k = (0..6).min_by(|a, b| {
            let face = |k: usize| (block.rot * (Vec3::AXES[k / 2] * if k.is_multiple_of(2) { 1.0 } else { -1.0 })).dot(ball - block.at);
            face(*a).total_cmp(&face(*b))
        });
        let k = k.expect("a face");
        let (axis, sign) = (k / 2, if k.is_multiple_of(2) { 1.0 } else { -1.0 });
        let normal = block.rot * (Vec3::AXES[axis] * sign);
        let side = (axis + 1) % 3;
        let on_face = |a: f32| block.at + block.rot * (Vec3::AXES[axis] * sign * (half[axis] + block.radius) + Vec3::AXES[side] * a);
        let s = SpawnSettings::default();
        for (from, to) in [(on_face(-3.0), on_face(0.0)), (on_face(half[side] - 2.5), on_face(half[side] + 2.0) - normal * 1.0)] {
            let player = looking(from, normal, to);
            let target = aim(&mut world, &player);
            let up = world.pull.up(target.0);
            for kind in [Spawnable::Cube, Spawnable::Creature(Species::Walker), Spawnable::Vehicle(Kind::Motorcycle)] {
                let (pos, rot) = place(kind, s.shape(kind), target, Map::SAME, &mut world, &player, &current).unwrap_or_else(|| panic!("{kind:?}: no room at {target:?}"));
                assert!((rot * Vec3::Y).dot(up) > 0.999 && (pos - target.0).normalize().dot(up) > 0.99, "{kind:?}: at {pos} up {}, the up there {up}", rot * Vec3::Y);
            }
        }
        // A tower in the middle of the face: out of it, and asleep (the
        // face is flat).
        let player = looking(on_face(-3.0), normal, on_face(0.0));
        let at = aim(&mut world, &player).0;
        let tower = erect(Structure::Tower, &SpawnSettings { wide: 3, high: 8, block: 0.5, ..default() }, &mut world, &player, &mut crate::maze::Rng::new(1)).expect("room");
        for p in &tower.pieces {
            let rise = (p.pos - at).dot(normal);
            assert!((p.rot * Vec3::Y).dot(normal) > 0.9999 && rise > 0.24 && rise < 4.0 && p.asleep, "a block {rise} out, up {}", p.rot * Vec3::Y);
        }
        // (The second was round the edge: up there leans over it.)
        let player = looking(on_face(half[side] - 2.5), normal, on_face(half[side] + 2.0) - normal * 1.0);
        let point = aim(&mut world, &player).0;
        let up = world.pull.up(point);
        assert!(up.dot(normal) < 0.995 && up.dot(block.rot * Vec3::AXES[side]) > 0.05, "{up}");
    }

    #[test]
    fn structures_stand_out_of_a_ball_and_a_heap_drops_onto_it_from_over_the_ground() {
        let (mut world, _) = planetoid(20.0, None);
        let mut rng = crate::maze::Rng::new(5);
        let s = SpawnSettings { wide: 2, high: 6, block: 0.5, many: 12, ..default() };
        for out in [Vec3::Y, Vec3::X, Vec3::NEG_Y, Vec3::new(0.0, -0.6, 0.8).normalize()] {
            let way = out.any_orthonormal_vector();
            let player = looking(round(20.0, out, way, 4.0), round(20.0, out, way, 4.0).normalize(), round(20.0, out, way, 0.0));
            let at = aim(&mut world, &player).0;
            let up = at.normalize();
            // A tower: every block upright along the up at its base, its
            // courses stacked along it.
            let tower = erect(Structure::Tower, &s, &mut world, &player, &mut rng).unwrap_or_else(|why| panic!("{out}: {why}"));
            assert_eq!(tower.pieces.len(), 24);
            for p in &tower.pieces {
                let rise = (p.pos - at).dot(up);
                let course = (rise / 0.5 - 0.5).round();
                assert!((p.rot * Vec3::Y).dot(up) > 0.9999, "{out}: a block's up is {}", p.rot * Vec3::Y);
                assert!((rise - (course + 0.5) * 0.5).abs() < 0.02 && (0.0..6.0).contains(&course) && (p.pos - at - up * rise).length() < 0.4, "{out}: a block {rise} up");
            }
            // A heap: dropped from over the ground there, along the up.
            let heap = erect(Structure::Heap, &s, &mut world, &player, &mut rng).unwrap_or_else(|why| panic!("{out}: {why}"));
            for p in &heap.pieces {
                let rise = (p.pos - at).dot(up);
                assert!(rise > DROP && (p.pos - at - up * rise).length() < 3.0 && !p.asleep, "{out}: a crate {rise} up, {} aside", (p.pos - at - up * rise).length());
            }
            // Nothing overhead to hang pendulums from.
            assert!(erect(Structure::Pendulums, &s, &mut world, &player, &mut rng).is_err_and(|why| why.starts_with("Nothing overhead")));
        }
    }

    #[test]
    fn dominoes_follow_a_small_ball_round_and_a_tower_stands_inside_a_hollow_one() {
        // A long run on a little ball: each one stood on the ground under
        // it, upright there, the next as far on as on the level.
        let (mut small, _) = planetoid(8.0, None);
        let mut rng = crate::maze::Rng::new(6);
        let s = SpawnSettings { block: 0.5, many: 24, ..default() };
        let (out, way) = (Vec3::X, Vec3::Z);
        let player = looking(round(8.0, out, way, 2.5), round(8.0, out, way, 2.5).normalize(), round(8.0, out, way, 0.0));
        let run = erect(Structure::Dominoes, &s, &mut small, &player, &mut rng).expect("room");
        assert_eq!(run.pieces.len(), 24);
        for (k, p) in run.pieces.iter().enumerate() {
            let up = p.pos.normalize();
            assert!((p.pos.length() - 8.0 - 0.25).abs() < 0.06 && (p.rot * Vec3::Y).dot(up) > 0.999, "domino {k} at {p:?}");
            assert!(k == 0 || (p.pos.distance(run.pieces[k - 1].pos) - 0.3).abs() < 0.05, "domino {k}");
        }
        let first = run.pieces[0].pos.normalize();
        let last = run.pieces[23].pos.normalize();
        assert!(first.angle_between(last) * 8.0 > 5.5, "the run goes only {} m round", first.angle_between(last) * 8.0);
        // Inside a hollow ball, a tower on its wall stands in towards the
        // middle; pendulums under the ball in the middle would go up onto
        // it rather than hang.
        let (mut hollow, _) = planetoid(10.0, Some(45.0));
        let s = SpawnSettings { wide: 3, high: 8, block: 0.5, ..default() };
        for out in [Vec3::NEG_Y, Vec3::X] {
            let way = out.any_orthonormal_vector();
            let player = looking(round(45.0, out, way, 4.0), -round(45.0, out, way, 4.0).normalize(), round(45.0, out, way, 0.0));
            let at = aim(&mut hollow, &player).0;
            let tower = erect(Structure::Tower, &s, &mut hollow, &player, &mut rng).unwrap_or_else(|why| panic!("{out}: {why}"));
            for p in &tower.pieces {
                let rise = (p.pos - at).dot(-at.normalize());
                assert!((p.rot * Vec3::Y).dot(-at.normalize()) > 0.9999 && rise > 0.2 && rise < 4.0, "{out}: a block {rise} in, up {}", p.rot * Vec3::Y);
            }
            let s = SpawnSettings { wide: 5, block: 0.6, long: 2.0, ..default() };
            let hung = erect(Structure::Pendulums, &s, &mut hollow, &player, &mut rng);
            assert!(hung.is_err_and(|why| why.ends_with("pull them up onto it")), "{out}");
        }
    }

    #[test]
    fn a_bridge_from_one_click_to_the_next_on_the_side_of_a_ball_lies_across_its_up() {
        let (mut world, _) = planetoid(20.0, None);
        let (out, way) = (Vec3::X, Vec3::Z);
        let feet = round(20.0, out, way, 4.0);
        let mut s = SpawnSettings { chosen: Spawnable::Structure(Structure::Bridge), deck: 1.0, ..default() };
        let [a, b] = [Vec3::Y * 1.5, Vec3::NEG_Y * 1.5].map(|off| looking(feet, feet.normalize(), round(20.0, out, way, 0.0) + off));
        let clicked = [aim(&mut world, &a).0, aim(&mut world, &b).0];
        assert!(span(&mut s, &mut world, &a).is_err());
        let built = span(&mut s, &mut world, &b).expect("a bridge");
        // Its ends a little over the ground where they were clicked, by the
        // up at each (half a plank under its deck's top); its deck facing
        // up between them.
        let (first, last) = (built.links[0].a.point, built.links[built.links.len() - 1].a.point);
        for (end, at) in [(first, clicked[0]), (last, clicked[1])] {
            assert!(end.distance(at + at.normalize() * (PLANK.1 + 0.03 - PLANK.1 * 0.5)) < 0.02, "an end at {end}, {} over", end.length() - 20.0);
        }
        for p in &built.pieces {
            assert!((p.rot * Vec3::Y).dot(p.pos.normalize()) > 0.99, "a plank's up {}", p.rot * Vec3::Y);
        }
    }

    /// Where the warp tool would put an end of `pair` (laid flat, if `flat`)
    /// for `player` as they look now.
    fn end_for(world: &mut CollisionWorld, player: &Player, pair: Pair, flat: bool) -> (Vec3, Quat) {
        let aimed = aim_through(world, player.sight());
        warp_end(world, player, &aimed, pair, flat, false)
    }

    /// The corners of an end of `pair` at `pos` turned `rot`.
    fn corners(pair: Pair, (pos, rot): (Vec3, Quat)) -> [Vec3; 4] {
        warp::Gate::new(pos, rot, pair.half()).corners()
    }

    /// A wall across the way at z = -10, from the floor at nought to 6 m up,
    /// facing the onlooker.
    fn wall() -> Vec<[Vec3; 3]> {
        let p = |x: f32, y: f32| Vec3::new(x, y, -10.0);
        vec![[p(-30.0, 0.0), p(30.0, 0.0), p(30.0, 6.0)], [p(-30.0, 0.0), p(30.0, 6.0), p(-30.0, 6.0)]]
    }

    #[test]
    fn a_warps_end_goes_flat_on_a_wall_and_stood_or_laid_on_the_ground() {
        let pair = Pair::default();
        let half = pair.half();
        let mut world = CollisionWorld::new([floor(0.0), wall()].concat(), 2.0);
        // Looking level at the wall: flat on it, 2 cm off, its front out of
        // it, its length upright, its middle where it's aimed.
        let mut player = onlooker();
        player.pitch = 0.0;
        let end = end_for(&mut world, &player, pair, false);
        assert!(corners(pair, end).iter().all(|c| (c.z - (-10.0 + OFF)).abs() < 1e-3), "{:?}", corners(pair, end));
        assert!((end.1 * Vec3::Z).distance(Vec3::Z) < 1e-4 && (end.1 * Vec3::Y).distance(Vec3::Y) < 1e-4 && end.0.distance(Vec3::new(0.0, 1.7, -10.0 + OFF)) < 1e-3, "{end:?}");
        // Aimed low on it: up out of the floor, its foot right on it, where
        // the wall's is (its hole reaches a hair past its foot, so there's
        // no sill to slide into); with a frame, the frame's foot 2 cm over
        // the floor.
        player.pitch = -(1.4f32 / 10.0).atan();
        let end = end_for(&mut world, &player, pair, false);
        let low = corners(pair, end).iter().map(|c| c.y).fold(f32::MAX, f32::min);
        assert!(low.abs() < 1e-3, "its foot at {low}");
        assert!((end.0.z - (-10.0 + OFF)).abs() < 1e-3 && (end.1 * Vec3::Z).distance(Vec3::Z) < 1e-4, "{end:?}");
        let framed = Pair { frame: true, ..pair };
        let end = end_for(&mut world, &player, framed, false);
        let low = corners(framed, end).iter().map(|c| c.y).fold(f32::MAX, f32::min) - framed.bars().unwrap();
        assert!((low - OFF).abs() < 0.01, "its frame's foot at {low}");
        // At the floor: stood on it like a door, its foot where it's aimed
        // (2 cm over), its front to the player.
        player.pitch = -0.2;
        let ahead = -1.7 / 0.2f32.tan();
        let end = end_for(&mut world, &player, pair, false);
        let foot = end.0 - end.1 * Vec3::Y * half.y;
        assert!(foot.distance(Vec3::new(0.0, OFF, ahead)) < 0.01 && (end.1 * Vec3::Y).distance(Vec3::Y) < 1e-4 && (end.1 * Vec3::Z).distance(Vec3::Z) < 1e-4, "{end:?}");
        // Framed, its frame's foot is.
        let framed = Pair { frame: true, ..pair };
        let end = end_for(&mut world, &player, framed, false);
        assert!(((end.0 - end.1 * Vec3::Y * (half.y + framed.bars().unwrap())).y - OFF).abs() < 1e-3, "{end:?}");
        // Laid flat: on it, face up, its length away from the player.
        let end = end_for(&mut world, &player, pair, true);
        assert!(corners(pair, end).iter().all(|c| (c.y - OFF).abs() < 1e-3) && end.0.distance(Vec3::new(0.0, OFF, ahead)) < 0.01, "{end:?}");
        assert!((end.1 * Vec3::Z).distance(Vec3::Y) < 1e-4 && (end.1 * Vec3::Y).distance(Vec3::NEG_Z) < 1e-4, "{end:?}");
        // Turned a little, with "grid align": square to the eighth of a turn
        // nearest the view.
        player.yaw = 0.6;
        let aimed = aim_through(&mut world, player.sight());
        let (_, rot) = warp_end(&mut world, &player, &aimed, pair, false, true);
        assert!((rot * Vec3::Z).distance(Vec3::new(1.0, 0.0, 1.0).normalize()) < 1e-4, "{}", rot * Vec3::Z);
        // Nothing in reach: stood in mid-air where the crosshair is, facing
        // back along the sight.
        let mut open = CollisionWorld::new(floor(0.0), 2.0);
        (player.yaw, player.pitch) = (0.0, 0.5);
        let (eye, dir) = player.sight();
        let end = end_for(&mut open, &player, pair, false);
        assert!(end.0.distance(eye + dir * AHEAD) < 1e-4 && (end.1 * Vec3::Y).distance(Vec3::Y) < 1e-4 && (end.1 * Vec3::Z).distance(Vec3::Z) < 1e-4, "{end:?}");
    }

    #[test]
    fn under_a_ceiling_a_warps_end_hangs_or_lies_and_on_a_slope_it_stands_upright() {
        let pair = Pair::default();
        let half = pair.half();
        let mut hall = floor(0.0);
        hall.extend(floor(5.0).into_iter().map(|[a, b, c]| [a, c, b]));
        let mut world = CollisionWorld::new(hall, 2.0);
        let mut player = onlooker();
        player.pitch = 0.4;
        // Hung from it like a door, its top 2 cm under it.
        let end = end_for(&mut world, &player, pair, false);
        let top = end.0 + end.1 * Vec3::Y * half.y;
        assert!((top.y - (5.0 - OFF)).abs() < 1e-3 && (end.1 * Vec3::Y).distance(Vec3::Y) < 1e-4 && (end.1 * Vec3::Z).distance(Vec3::Z) < 1e-4, "{end:?}");
        // Laid on it, face down, its length away.
        let end = end_for(&mut world, &player, pair, true);
        assert!(corners(pair, end).iter().all(|c| (c.y - (5.0 - OFF)).abs() < 1e-3), "{:?}", corners(pair, end));
        assert!((end.1 * Vec3::Z).distance(Vec3::NEG_Y) < 1e-4 && (end.1 * Vec3::Y).distance(Vec3::NEG_Z) < 1e-4, "{end:?}");
        // On ground rising away, a tenth: stood upright, its foot on it;
        // laid flat, lying on it, 2 cm off.
        let slope: Vec<[Vec3; 3]> = floor(0.0).into_iter().map(|t| t.map(|p| Vec3::new(p.x, -0.1 * p.z, p.z))).collect();
        let mut hill = CollisionWorld::new(slope, 2.0);
        player.pitch = -0.2;
        let end = end_for(&mut hill, &player, pair, false);
        let foot = end.0 - Vec3::Y * (half.y + OFF);
        assert!((foot.y + 0.1 * foot.z).abs() < 1e-3 && (end.1 * Vec3::Y).distance(Vec3::Y) < 1e-4 && (end.1 * Vec3::Z).distance(Vec3::Z) < 1e-4, "{end:?}");
        let end = end_for(&mut hill, &player, pair, true);
        let off = |c: &Vec3| (c.y + 0.1 * c.z) / Vec3::new(0.0, 1.0, 0.1).length();
        assert!(corners(pair, end).iter().all(|c| (off(c) - OFF).abs() < 1e-3), "{:?}", corners(pair, end).map(|c| off(&c)));
    }

    #[test]
    fn on_the_side_of_a_ball_a_warps_end_stands_out_of_it_or_lies_on_it() {
        let (mut world, _) = planetoid(20.0, None);
        let pair = Pair::default();
        let half = pair.half();
        for out in [Vec3::X, Vec3::NEG_Y, Vec3::new(0.3, -0.5, 0.8).normalize()] {
            let way = out.any_orthonormal_vector();
            let player = looking(round(20.0, out, way, 4.0), round(20.0, out, way, 4.0).normalize(), round(20.0, out, way, 0.0));
            let (point, normal) = aim(&mut world, &player);
            let up = world.pull.up(point);
            // Stood on it, along the up there, its foot where it's aimed,
            // its front to the player.
            let end = end_for(&mut world, &player, pair, false);
            let foot = end.0 - end.1 * Vec3::Y * half.y;
            assert!((end.1 * Vec3::Y).dot(up) > 0.9999 && foot.distance(point + up * OFF) < 1e-3, "{out}: {end:?}");
            assert!((end.1 * Vec3::Z).dot(player.pos - end.0) > 0.0 && (end.1 * Vec3::Z).dot(up).abs() < 1e-4, "{out}: {end:?}");
            // Laid on it: flat on the face of it there, 2 cm off; every
            // corner just over the ball (curving away under them).
            let end = end_for(&mut world, &player, pair, true);
            let off = corners(pair, end).map(|c| (c - point).dot(normal));
            let over = corners(pair, end).map(|c| c.length() - 20.0);
            assert!((end.1 * Vec3::Z).dot(normal) > 0.9999 && off.iter().all(|h| (h - OFF).abs() < 1e-3), "{out}: {off:?}");
            assert!(over.iter().all(|h| (0.0..0.15).contains(h)), "{out}: {over:?}");
        }
    }

    #[test]
    fn the_crosshair_is_followed_through_a_warp_and_with_none_in_the_way_is_where_it_was() {
        // A floor 80 m square, a wall facing west at x = 30; and (later) a
        // doorway of a pair: one end 5 m ahead of the onlooker, facing them,
        // the other 20 m east, facing east.
        let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let mut tris = vec![[p(-40.0, 0.0, -40.0), p(-40.0, 0.0, 40.0), p(40.0, 0.0, 40.0)], [p(-40.0, 0.0, -40.0), p(40.0, 0.0, 40.0), p(40.0, 0.0, -40.0)]];
        tris.extend([[p(30.0, 0.0, -40.0), p(30.0, 0.0, 40.0), p(30.0, 6.0, 40.0)], [p(30.0, 0.0, -40.0), p(30.0, 6.0, 40.0), p(30.0, 6.0, -40.0)]]);
        let mut world = CollisionWorld::new(tris, 2.0);
        let mut player = onlooker();
        let bits = |v: Vec3| v.to_array().map(f32::to_bits);
        let plain = |world: &mut CollisionWorld, (eye, dir): (Vec3, Vec3)| match world.ray(eye, eye + dir * REACH) {
            Some(hit) => (eye + dir * (REACH * hit.t), if hit.normal.dot(dir) > 0.0 { -hit.normal } else { hit.normal }),
            None => (eye + dir * 6.0, -dir),
        };
        // With no warps (and with them, out of the way): just as a plain ray
        // has it, to the last bit.
        let door = |at: Vec3, front: Vec3| warp::Gate::new(at, warp::facing(front, Vec3::Y, Vec3::NEG_Z), Vec2::new(0.7, 1.1));
        let doorway = warp::Warps::with_pairs(&[(door(p(0.0, 1.2, -5.0), Vec3::Z), door(p(20.0, 1.2, 0.0), Vec3::X))]);
        for warps in [warp::Warps::default(), doorway.clone()] {
            world.warps = warps;
            for (yaw, pitch) in [(0.0, -0.2), (0.6, 0.0), (-0.4, 0.7), (1.2, -0.05)] {
                (player.yaw, player.pitch) = (yaw, pitch);
                // (Turned, the sight goes by the doorway.)
                if world.warps.is_empty() || yaw != 0.0 {
                    let (a, b) = (aim_along(&mut world, player.sight()), plain(&mut world, player.sight()));
                    assert!(bits(a.0) == bits(b.0) && bits(a.1) == bits(b.1), "{yaw} {pitch}: {a:?} and {b:?}");
                }
            }
        }
        // Looking level through the doorway: out of the far end going east,
        // and on to the wall; the way out of it facing back along the sight
        // there.
        (player.yaw, player.pitch) = (0.0, 0.0);
        let aimed = aim_through(&mut world, player.sight());
        assert!(aimed.point.distance(p(30.0, 1.7, 0.0)) < 1e-3 && aimed.normal.distance(Vec3::NEG_X) < 1e-4, "{aimed:?}");
        assert!(aimed.way.distance(Vec3::X) < 1e-4 && aimed.hit.is_some() && aimed.map.dir(Vec3::NEG_Z).distance(Vec3::X) < 1e-4, "{aimed:?}");
        assert_eq!(aim_along(&mut world, player.sight()), (aimed.point, aimed.normal));
        // Something put there faces as the view does there (east); a crate
        // stood on the floor past the far end does too.
        let (frame, yaw) = stance_seen(&world, &player, aimed.point, aimed.map);
        assert!(frame.level() && frame.facing(yaw).distance(Vec3::X) < 1e-4, "{}", frame.facing(yaw));
        player.pitch = -0.12;
        let aimed = aim_through(&mut world, player.sight());
        assert!(aimed.point.y.abs() < 1e-3 && aimed.point.x > 20.0 && aimed.normal.distance(Vec3::Y) < 1e-4, "{aimed:?}");
        let (frame, yaw) = stance_seen(&world, &player, aimed.point, aimed.map);
        let rot = stood(Spawnable::Cube, frame, yaw);
        assert!((rot * Vec3::NEG_Z).distance(Vec3::X) < 1e-4);
        // In mid-air through it: 6 m along the sight as it goes on.
        world = CollisionWorld::new(floor(-100.0), 2.0);
        world.warps = doorway;
        player.pitch = 0.0;
        let aimed = aim_through(&mut world, player.sight());
        assert!(aimed.hit.is_none() && aimed.point.distance(p(20.0 + 1.0, 1.7, 0.0)) < 1e-2 && aimed.normal.distance(Vec3::NEG_X) < 1e-4, "{aimed:?}");
    }

    /// A world for the warp tool's systems and the spawn menu's own (for
    /// Z), and the props', as the game has them: a floor 100 m square at
    /// nought, solid to the simulation too; `player` looking about it; the
    /// warp tool picked.
    fn warp_yard(player: Player) -> World {
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(16));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings { weapon: Weapon::Empty, ..default() });
        w.insert_resource(crate::possess::Possession::default());
        w.insert_resource(player);
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let tris = vec![[at(-50.0, -50.0), at(-50.0, 50.0), at(50.0, 50.0)], [at(-50.0, -50.0), at(50.0, 50.0), at(50.0, -50.0)]];
        w.insert_resource(CollisionWorld::new(tris.clone(), 2.0));
        w.insert_resource(crate::gravity::Grip::default());
        w.insert_resource(crate::sfx::Sfx::default());
        w.insert_resource(crate::effects::Effects::default());
        w.insert_resource(crate::effects::Gibs::default());
        w.insert_resource(crate::physics::PhysicsSettings::default());
        w.insert_resource(crate::props::PhysicsReadout::default());
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(Assets::<StandardMaterial>::default());
        w.insert_resource(PropAssets::blank());
        w.insert_resource(WarpLooks::blank());
        w.insert_resource(crate::vehicles::Driving::default());
        w.insert_resource(crate::warps::Ends::default());
        w.insert_resource(EnemySettings::default());
        w.insert_resource(CreatureRng(crate::maze::Rng::new(1)));
        let mut props = Props::default();
        props.physics.set_world(&tris);
        w.insert_resource(props);
        w.insert_resource(SpawnSettings { chosen: Spawnable::Warp, ..default() });
        let mut gizmos = GizmoConfigStore::default();
        gizmos.insert(GizmoConfig::default(), DefaultGizmoConfigGroup);
        w.insert_resource(gizmos);
        w
    }

    /// A frame of the warp tool (with a right click, if `click`; its ghost
    /// drawn), and the warps' ends put in the collision world, as they are
    /// by the next frame.
    fn tool_frame(w: &mut World, click: bool) {
        if click {
            w.resource_mut::<SpawnSettings>().request = Some(Spawnable::Warp);
        }
        w.run_system_once(warp_tool).unwrap();
        w.run_system_once(crate::warps::sync).unwrap();
        w.run_system_once(show_warp).unwrap();
    }

    /// Z, as the spawn menu sees to it; then a frame of the tool.
    fn take_back(w: &mut World) {
        w.resource_mut::<SpawnSettings>().undo = true;
        w.run_system_once(spawn).unwrap();
        tool_frame(w, false);
    }

    /// The warps' ends there are.
    fn ends(w: &mut World) -> Vec<(Entity, Warp)> {
        let mut all: Vec<(Entity, Warp)> = w.query::<(Entity, &Warp)>().iter(w).map(|(e, warp)| (e, *warp)).collect();
        all.sort_by_key(|(e, _)| *e);
        all
    }

    #[test]
    fn two_clicks_make_a_pair_and_z_or_another_tool_takes_back_an_end_on_its_own() {
        let mut w = warp_yard(onlooker());
        w.resource_mut::<SpawnSettings>().pair = Pair { size: Vec2::new(2.0, 3.0), ..default() };
        // One click: an end, on its own, closed.
        tool_frame(&mut w, true);
        let lone = w.resource::<SpawnSettings>().lone.expect("an end down");
        assert!(ends(&mut w).len() == 1 && w.get::<Spawned>(lone).is_some() && !w.resource::<CollisionWorld>().warps.open(0));
        // Z: gone, and forgotten.
        take_back(&mut w);
        assert!(ends(&mut w).is_empty() && w.resource::<SpawnSettings>().lone.is_none());
        // Two clicks, turned between: two ends, each the other's twin, made
        // as the options say, both open; the pair picked. One Z takes back
        // both.
        tool_frame(&mut w, true);
        w.resource_mut::<Player>().yaw += 0.6;
        tool_frame(&mut w, true);
        let all = ends(&mut w);
        assert_eq!(all.len(), 2);
        let ((a, wa), (b, wb)) = if all[0].1.first { (all[0], all[1]) } else { (all[1], all[0]) };
        assert!(wa.twin == Some(b) && wb.twin == Some(a) && wa.first && !wb.first, "{all:?}");
        assert!(all.iter().all(|(_, warp)| warp.pair.size == Vec2::new(2.0, 3.0) && warp.open()));
        let world = w.resource::<CollisionWorld>();
        assert!(world.warps.gates().len() == 2 && (0..2).all(|i| world.warps.open(i)) && world.warps.gates()[0].half == Vec2::new(1.0, 1.5));
        let s = w.resource::<SpawnSettings>();
        assert!(s.selected == Some(a) && s.lone.is_none());
        assert!(matches!(s.history.as_slice(), [Undo::Spawned(Spawnable::Warp, things)] if things[..] == [a, b]));
        take_back(&mut w);
        assert!(ends(&mut w).is_empty() && w.resource::<SpawnSettings>().selected.is_none());
        // An end down, and another tool picked: it goes, nothing to take back.
        tool_frame(&mut w, true);
        assert_eq!(ends(&mut w).len(), 1);
        w.resource_mut::<SpawnSettings>().chosen = Spawnable::Cube;
        tool_frame(&mut w, false);
        assert!(ends(&mut w).is_empty() && w.resource::<SpawnSettings>().history.is_empty() && w.resource::<SpawnSettings>().lone.is_none());
    }

    #[test]
    fn a_click_on_a_warp_picks_its_pair_and_changing_the_options_changes_it() {
        let mut w = warp_yard(onlooker());
        let framed = Pair { frame: true, ..default() };
        w.resource_mut::<SpawnSettings>().pair = framed;
        tool_frame(&mut w, true);
        w.resource_mut::<Player>().yaw += 0.6;
        tool_frame(&mut w, true);
        tool_frame(&mut w, false);
        assert_eq!(w.resource::<CollisionWorld>().boxes().len(), 8);
        // "New pair": let go of, the options are the next pair's.
        {
            let mut s = w.resource_mut::<SpawnSettings>();
            (s.selected, s.pair) = (None, Pair { size: Vec2::new(5.0, 0.5), ..default() });
        }
        tool_frame(&mut w, false);
        assert!(ends(&mut w).iter().all(|(_, e)| e.pair == framed));
        // A click on the first end, looked at: its pair picked, its options
        // loaded (and nothing put down).
        let first = ends(&mut w).into_iter().find(|(_, e)| e.first).expect("a first end").0;
        let middle = w.get::<Transform>(first).unwrap().translation;
        {
            let mut p = w.resource_mut::<Player>();
            let d = (middle - p.eye()).normalize();
            (p.yaw, p.pitch) = (Frame::LEVEL.yaw(d), d.y.asin());
        }
        tool_frame(&mut w, true);
        assert_eq!(ends(&mut w).len(), 2);
        let s = w.resource::<SpawnSettings>();
        assert!(s.selected == Some(first) && s.pair == framed && s.lone.is_none(), "{:?} {:?}", s.selected, s.pair);
        // Wider: both ends, where they are.
        w.resource_mut::<SpawnSettings>().pair.size.x = 3.0;
        tool_frame(&mut w, false);
        tool_frame(&mut w, false);
        assert!(ends(&mut w).iter().all(|(_, e)| e.pair.size == Vec2::new(3.0, 2.2) && e.pair.frame), "{:?}", ends(&mut w));
        assert!(w.resource::<CollisionWorld>().warps.gates().iter().all(|g| g.half == Vec2::new(1.5, 1.1)));
        assert_eq!(w.get::<Transform>(first).unwrap().translation, middle);
        // Unframed: the frames' bars gone.
        w.resource_mut::<SpawnSettings>().pair.frame = false;
        tool_frame(&mut w, false);
        tool_frame(&mut w, false);
        assert!(ends(&mut w).iter().all(|(_, e)| !e.pair.frame) && w.resource::<CollisionWorld>().boxes().is_empty());
        // A click on the other pair's... on nothing: a new pair begun, as the
        // options say, the one picked let go of.
        w.resource_mut::<Player>().pitch = -0.6;
        tool_frame(&mut w, true);
        assert_eq!(ends(&mut w).len(), 3);
        let s = w.resource::<SpawnSettings>();
        assert!(s.selected.is_none() && s.lone.is_some());
    }

    #[test]
    fn a_framed_warp_is_joined_to_and_nothing_is_joined_through_one() {
        let mut w = warp_yard(onlooker());
        // Two crates, one near, one past a doorway of framed ends (both
        // facing the onlooker's way back: in at the first's front, out of
        // the second's, going back towards z = 0).
        let made = w
            .run_system_once(|mut commands: Commands, assets: Res<PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>, looks: Res<WarpLooks>| {
                let near = props::spawn(&mut commands, &assets, &mut meshes, &mut props, Shape::Box(Vec3::ONE), Stuff::Crate, Vec3::new(-2.0, 0.5, -3.0), Quat::IDENTITY);
                let far = props::spawn(&mut commands, &assets, &mut meshes, &mut props, Shape::Box(Vec3::ONE), Stuff::Crate, Vec3::new(20.0, 0.5, -3.0), Quat::IDENTITY);
                let rot = warp::facing(Vec3::Z, Vec3::Y, Vec3::NEG_Z);
                let ends = crate::warps::spawn_pair(&mut commands, &looks, &mut meshes, &mut props, Pair { frame: true, ..default() }, (Vec3::new(0.0, 1.2, -6.0), rot), (Vec3::new(20.0, 1.2, -6.0), rot));
                (near, far, ends)
            })
            .unwrap();
        let (near, far, [doorway, _]) = made;
        w.run_system_once(crate::props::simulate).unwrap();
        w.run_system_once(crate::vehicles::register).unwrap();
        w.run_system_once(crate::warps::sync).unwrap();
        // Right clicked with `tool` on what's at `at` (the player looking
        // there): what it says.
        let click = |w: &mut World, tool: Spawnable, at: Vec3| -> String {
            {
                let mut p = w.resource_mut::<Player>();
                let d = (at - p.eye()).normalize();
                (p.yaw, p.pitch) = (Frame::LEVEL.yaw(d), d.y.asin());
            }
            let used = move |mut s: ResMut<SpawnSettings>, mut world: ResMut<CollisionWorld>, p: Res<Player>, mut props: ResMut<Props>, bodies: Query<&props::Prop>, creatures: Query<(Entity, &Creature)>| {
                use_tool(tool, &mut s, &mut world, &p, &mut props, &bodies, &creatures)
            };
            w.run_system_once(used).unwrap()
        };
        let rope = Spawnable::Joint(Joint::Rope);
        // The near crate, then the far one seen through the doorway: not.
        assert_eq!(click(&mut w, rope, Vec3::new(-2.0, 0.6, -2.5)), "Rope: now right click what to join it to (or the world)");
        assert_eq!(click(&mut w, rope, Vec3::new(0.0, 1.0, -6.0)), "Can't join through a warp");
        assert!(w.resource::<Props>().joins.is_empty() && w.resource::<SpawnSettings>().first.is_some_and(|f| f.0 == near));
        // To the doorway's frame (its side bar): a rope from the crate to it.
        assert_eq!(click(&mut w, rope, Vec3::new(0.73, 1.2, -6.0)), "Rope made");
        let joins = &w.resource::<Props>().joins;
        assert!(joins.len() == 1 && joins[0].a == near && joins[0].b == Some(doorway), "{:?}", joins.iter().map(|j| (j.a, j.b)).collect::<Vec<_>>());
        // From the doorway's frame: to the world, nothing to do; to the far
        // crate through it, not; welded to the near one, made.
        let weld = Spawnable::Joint(Joint::Weld);
        assert!(click(&mut w, weld, Vec3::new(0.73, 1.0, -6.0)).starts_with("Weld: now right click"));
        assert!(click(&mut w, weld, Vec3::new(-6.0, 0.0, -6.0)).starts_with("That warp's held where it is already"));
        assert_eq!(click(&mut w, weld, Vec3::new(0.0, 1.0, -6.0)), "Can't join through a warp");
        assert_eq!(click(&mut w, weld, Vec3::new(-2.0, 0.6, -2.5)), "Weld made");
        assert!(w.resource::<Props>().joins.len() == 2 && w.get::<props::Prop>(far).is_some());
    }
}
