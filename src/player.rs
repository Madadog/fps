//! The player's controller: walking with gravity, flying with collisions,
//! and noclip, seen in first person or (V) from behind in third person.
//!
//! In first person you go where you press, relative to the view. In third
//! person the mouse swings the camera around and the body is steered: it
//! turns towards where you press no faster than its turn time allows, at
//! speed no tighter than its turn radius, and runs the way it faces,
//! speeding up and braking at their own rates.
//!
//! Shift sprints; Ctrl crouches (and C walks slowly), going at a stroll:
//! crouched, Shift doesn't sprint (nor, kept down under something low,
//! until the body's back up).
//!
//! With the surfboard on, holding Ctrl rides it: it floats over the ground
//! on a springy hover, fast and gliding with little friction, and looking up
//! or down while going forwards lifts or lowers it a little. With the dash
//! on, jumping again in mid-air (on the board or not) dashes: where the
//! camera looks steered by the keys, the way the body faces, where the
//! camera looks or where the keys point, as set ([`DashMode`]). Once a
//! dash, until back on the ground (or the board's hover, or in the water),
//! and no sooner than the cooldown after the last one started.
//!
//! Holding on to a javelin (right click, see [`crate::javelin`]) pulls the
//! body along the javelin's arc, as fast as it was thrown and speeding up or
//! slowing down from there; letting go, it flies on with that speed, keeping
//! it through the air until it lands. A blast throws it the same way
//! ([`Player::launch`]): a rocket at the feet is a way over a wall.
//!
//! With the hang glider on, G opens it (and folds it). Off the ground it
//! flies the body as a wing would ([`glide`]): lift and drag from its
//! angle of attack, its area and the speed of the air; it banks to turn
//! where the view looks, and stalls if it's too slow or nosed too high.
//! Hanging on the grappling hook's rope ([`Rope`], [`crate::tools`]) holds
//! the body no further from the hook than the rope is long, reeling it in:
//! on foot, swimming or flying (not in noclip).
//!
//! The free camera (L) leaves the body where it is (walking, or sitting in
//! a vehicle) and flies off on its own, through walls: WASD, Space up, C
//! down, Shift faster. The weapon's put away meanwhile; spawning and the
//! physics tools work from where it looks. L again comes back.
//!
//! Up is the body's own ([`Player::frame`]): in a world whose masses pull
//! ([`CollisionWorld::pull`]) it's whichever way the nearest surface is
//! below, and everything above that was y (which way it falls, what's
//! ground and what's a wall, how high it jumps, where its head is, which
//! way it heads) is in its frame. The frame follows the pull as the body
//! goes ([`keep_upright`]): on the ground exactly, off it a little at a
//! time, so that falling from one surface onto another the view turns
//! over rather than snapping; how the body goes is reckoned in its frame
//! as it'd be stood upright where it is ([`upright`]), whichever way it's
//! seen turned meanwhile. Flying (and in noclip), the view looks the same
//! way in the frame as it comes round, bending the way it flies after the
//! ground below; or, if the settings say so, it keeps looking the same way
//! in the world, only rolling to stand upright ([`hold_look`]), so the body
//! flies straight on where it's pointed; and if they say so too, on foot
//! as well (walking, falling, gliding). In a level world it's the world's
//! own, and all of it is as it always was.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::prelude::*;

use crate::input::{Action, Keys};
use crate::collision::{CollisionWorld, Contact, depenetrate_along, depenetrate_cylinder_along};
use crate::combat::Weapon;
use crate::enemies::Landed;
use crate::javelin::{Flight, LEAD};
use crate::procedural::pull::{Frame, Pull};
use crate::procedural::warp::{Gate, MOST, Map, Passage, Warps};
use crate::sfx::{Sfx, Sound};
use crate::{CellTracker, CurrentWorld, GameState, MainCamera, OutOfBounds, PlayerSettings};

/// The body's size and how hard it falls (the worlds are made for them).
pub use procedural::body::{GRAVITY, gee, HALF, RADIUS};
/// Crouching (Ctrl, walking without the surfboard), the body's middle
/// comes down this far, its feet staying where they are: it's twice that
/// shorter, and so is the eye's height; it gets there in so long (s).
pub const CROUCH: f32 = 0.3;
const CROUCH_TIME: f32 = 0.15;
/// Eye height above the capsule centre when walking.
pub const EYE: f32 = 0.6;
/// A cylinder's flat bottom is lifted onto edges walked into up to this
/// high (m), as the settings come ([`PlayerSettings::step_height`]): a
/// capsule's round one rides over about half as much.
const STEP_UP: f32 = 0.3;
/// Contacts whose normal points at least this much upwards count as ground
/// (0.5 = slopes up to 60°, steep enough for octahedron and tetrahedron
/// floors), as the settings come ([`PlayerSettings::max_slope`]) and for
/// everything but the player's own body.
pub const GROUND_Y: f32 = 0.5;

/// [`GROUND_Y`] for slopes up to `degrees` steep.
pub fn ground_level(degrees: f32) -> f32 {
    if degrees == 60.0 { GROUND_Y } else { degrees.clamp(5.0, 85.0).to_radians().cos() }
}
/// In a surf world, only slopes up to about 45° are ground; steeper ones
/// are slid on ([`surf`]).
pub const SURF_GROUND_Y: f32 = 0.7;
/// Surfing, in the air: the keys add speed the way they point only up to
/// this (m/s, along it), at most this many walking speeds a second.
const SURF_CAP: f32 = 0.8;
const SURF_ACCEL: f32 = 100.0;
/// How far above the eye the third-person camera turns about. Shots and
/// spawns are aimed from there too: over the head, so the body isn't in the
/// way of the crosshair.
pub const PIVOT: f32 = 0.4;
/// Walking pace (C, or Ctrl with the surfboard off), as a share of the
/// walking speed setting (which is a run for these legs).
const STROLL: f32 = 0.3;
/// How long the body keeps facing where the camera looks after a shot (third
/// person, standing still).
pub const AIM_HOLD: f32 = 0.6;
/// Aiming (middle click): how long the view takes to come all the way into
/// the aim, or back out of it (s).
pub const AIM_TIME: f32 = 0.16;
/// Steered along a wall, how hard the body still leans on it (m/s), to stay
/// in touch.
const LEAN: f32 = 0.5;
/// Share of the acceleration left for steering in the air.
const AIR: f32 = 0.4;
/// The surfboard with Shift held: this much faster, and quicker to get there.
const BOOST: f32 = 1.3;
/// The hover's damping, as a share of what would stop it bouncing at all:
/// soft springing back, firm when pressed towards the ground (to catch
/// landings).
const HOVER_DAMPING: f32 = 0.3;
const HOVER_SQUASH: f32 = 0.8;
/// How quickly the board's lift follows looking up and down (1/s).
const LIFT_RATE: f32 = 4.0;
/// Where the hover looks for the ground under the board: the middle, towards
/// its ends and its sides (x right, z back, from the body's middle; all within
/// the body, so never from inside a wall).
const HOVER_RAYS: [Vec2; 5] =
    [Vec2::ZERO, Vec2::new(0.0, -0.3), Vec2::new(0.0, 0.3), Vec2::new(-0.2, 0.0), Vec2::new(0.2, 0.0)];
/// Riding a javelin, falling this far behind where it pulls (something in
/// the way) lets go of it.
const LAG: f32 = 0.75;
/// Going faster than this (m/s), the body goes through glass, breaking it.
const SMASH: f32 = 8.0;
/// Nothing falls faster than this (m/s).
const FASTEST: f32 = 60.0;
/// Off the ground, the body's frame comes round to the way up where it is
/// no faster than this (rad/s): from one surface to another overhead, the
/// view turns over in a little under a second. Coming down onto ground
/// sooner than that would take, it hurries, to land on its feet, but no
/// faster than `FLIP`.
pub const RIGHTING: f32 = 4.0;
const FLIP: f32 = 12.0;

/// How much of `v` is upwards in the frame `f`, set to `rise` (just that,
/// in a level world: `v.y = rise`).
fn with_rise(f: Frame, mut v: Vec3, rise: f32) -> Vec3 {
    if f.level() {
        v.y = rise;
    } else {
        v += f.up() * (rise - f.rise(v));
    }
    v
}

/// `v` going down no faster than [`FASTEST`].
fn capped(f: Frame, v: Vec3) -> Vec3 {
    with_rise(f, v, f.rise(v).max(-FASTEST))
}

/// The heading (yaw) in the frame `f` of `dir` across the ground (in a
/// level world worked out just as it always was).
pub fn yaw_in(f: Frame, dir: Vec3) -> f32 {
    if f.level() { (-dir.x).atan2(-dir.z) } else { f.yaw(dir) }
}

/// Which way the mid-air dash goes (with the dash on: jumping again in
/// mid-air).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DashMode {
    /// Where the camera looks (up and down too) with W or no keys, straight
    /// back along it with S, level to the side with A or D; keys held
    /// together go between (W and D halfway between the look and the right).
    #[default]
    LookKeys,
    /// Level, the way the body faces (in first person, where it looks).
    Facing,
    /// Where the camera looks, up and down too.
    Look,
    /// Level, the way the movement keys point (ahead if none are held).
    Keys,
}

/// What the player's body is to the world: a capsule, round underneath (it
/// rides over small edges, and slips off a ledge it's half over), or a
/// cylinder, flat (it stands square at an edge, and steps up onto kerbs and
/// low crates).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BodyShape {
    #[default]
    Capsule,
    Cylinder,
}

impl BodyShape {
    pub const ALL: [BodyShape; 2] = [BodyShape::Capsule, BodyShape::Cylinder];

    pub fn name(self) -> &'static str {
        match self {
            BodyShape::Capsule => "Capsule",
            BodyShape::Cylinder => "Cylinder",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            BodyShape::Capsule => "Round underneath: rides over small edges, slips off a ledge it's half over",
            BodyShape::Cylinder => "Flat underneath: stands square at edges, steps up onto kerbs and low crates",
        }
    }
}

/// Third person on foot: where the camera's kept, right behind the head or
/// over a shoulder, off to one side of it (so what's ahead of the body
/// isn't behind it on the screen). Aiming, it goes over a shoulder in any
/// case: the right one, if it's kept behind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Shoulder {
    #[default]
    Behind,
    Right,
    Left,
}

impl Shoulder {
    pub const ALL: [Shoulder; 3] = [Shoulder::Behind, Shoulder::Right, Shoulder::Left];

    pub fn name(self) -> &'static str {
        match self {
            Shoulder::Behind => "Behind",
            Shoulder::Right => "Right shoulder",
            Shoulder::Left => "Left shoulder",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Shoulder::Behind => "Right behind the head: aiming, it goes over the right shoulder",
            Shoulder::Right => "Always over the right shoulder, off to that side",
            Shoulder::Left => "Always over the left shoulder, off to that side",
        }
    }

    /// The one named `name` by the start of its name (any case).
    pub fn named(name: &str) -> Option<Shoulder> {
        let name = name.to_lowercase();
        Shoulder::ALL.into_iter().find(|s| !name.is_empty() && s.name().to_lowercase().starts_with(&name))
    }
}

/// Third person on foot: how far to the side of the head (m, to the right
/// above 0) the camera's line wants to be, `aimed` of the way into aiming:
/// where `settings` keep it, and aiming, over a shoulder (the right, if it's
/// kept behind), as far out as they say.
pub fn shoulder(settings: &PlayerSettings, aimed: f32) -> f32 {
    let out = settings.shoulder_offset.max(0.0);
    let (kept, aiming) = match settings.shoulder {
        Shoulder::Behind => (0.0, out),
        Shoulder::Right => (out, out),
        Shoulder::Left => (-out, -out),
    };
    kept + (aiming - kept) * aimed
}

impl DashMode {
    pub const ALL: [DashMode; 4] = [DashMode::LookKeys, DashMode::Facing, DashMode::Look, DashMode::Keys];

    pub fn name(self) -> &'static str {
        match self {
            DashMode::LookKeys => "Look + keys",
            DashMode::Facing => "Facing",
            DashMode::Look => "Look",
            DashMode::Keys => "Keys",
        }
    }

    /// The one named `name` (any case; spaces, + and the like don't matter).
    pub fn named(name: &str) -> Option<DashMode> {
        let plain = |n: &str| n.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
        DashMode::ALL.into_iter().find(|d| plain(d.name()) == plain(name))
    }

    pub fn about(self) -> &'static str {
        match self {
            DashMode::LookKeys => "Where the camera looks ({forward} or no keys), back along it ({back}), level to the side ({left}, {right}); keys together go between",
            DashMode::Facing => "Level, the way the body faces",
            DashMode::Look => "Where the camera looks, up and down too",
            DashMode::Keys => "Level, the way the movement keys point (ahead if none)",
        }
    }

    /// Which way to dash: `look` is where the camera looks, `yaw` its turn
    /// about the vertical, `ahead` the way the body faces (level), `keys`
    /// the movement keys held (x right, y forward).
    pub fn way(self, look: Vec3, yaw: f32, ahead: Vec3, keys: Vec2) -> Vec3 {
        self.way_in(Frame::LEVEL, look, yaw, ahead, keys)
    }

    /// [`DashMode::way`] for a body whose frame is `frame` (`yaw` its turn
    /// about its own up, "level" across its own ground).
    pub fn way_in(self, frame: Frame, look: Vec3, yaw: f32, ahead: Vec3, keys: Vec2) -> Vec3 {
        let level = |x: f32, y: f32| frame.turned(yaw) * Vec3::new(x, 0.0, -y);
        match self {
            DashMode::Look => look,
            DashMode::Keys => level(keys.x, keys.y).normalize_or(ahead),
            DashMode::Facing => ahead,
            DashMode::LookKeys => {
                let (x, y) = (keys.x.clamp(-1.0, 1.0), keys.y.clamp(-1.0, 1.0));
                (look * y + level(x, 0.0)).normalize_or(look)
            }
        }
    }
}

/// Riding a javelin (holding right click): the hand on its arc with the tip
/// [`LEAD`] further along, going at a speed that changes at a steady rate.
pub struct Sling {
    pub flight: Flight,
    /// How far along the arc the hand is (m).
    pub s: f32,
    /// How fast it goes along it (m/s), and how quickly that changes (m/s²).
    pub speed: f32,
    pub accel: f32,
    /// From the hand to the middle of the body.
    pub offset: Vec3,
}

impl Sling {
    /// How far the hand can go: the tip at the end of the arc.
    pub fn end(&self) -> f32 {
        (self.flight.length() - LEAD).max(0.0)
    }

    pub fn tip(&self) -> Vec3 {
        self.flight.at(self.s + LEAD)
    }
}

/// How a ride ended, for [`crate::javelin`] to see to the javelin.
pub struct SlingEnd {
    pub sling: Sling,
    /// The tip got to the end of the arc, into whatever is there (else it
    /// was let go and flies on).
    pub arrived: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MoveMode {
    #[default]
    Walk,
    Fly,
    Noclip,
}

impl MoveMode {
    pub fn name(self) -> &'static str {
        match self {
            MoveMode::Walk => "Walk",
            MoveMode::Fly => "Fly",
            MoveMode::Noclip => "Noclip",
        }
    }
}

/// A character pressing against one of [`CollisionWorld::boxes`]: the
/// physics pushes the box along, or feels the weight of whoever stands on it.
#[derive(Clone, Copy, Debug)]
pub struct Touch {
    pub body: u32,
    pub point: Vec3,
    /// Out of the box, towards the character.
    pub normal: Vec3,
    /// How fast the character is moving, or trying to move, into it.
    pub speed: f32,
    /// Pressed through a warp (the part of the character through an end
    /// against a box at the far end): the map from the character's side to
    /// the box's. `point` and `normal` are as the character has them
    /// ([`Contact::through`]); the box is pushed where it really is.
    pub through: Option<Map>,
}

/// Riding in a vehicle: where the body sits and how the view follows.
#[derive(Clone, Copy, Debug)]
pub struct Seat {
    /// Where the hips are, and the vehicle's turn (the body's too).
    pub hips: Vec3,
    pub rot: Quat,
    /// Where the hands go (left, right) and the feet, from the hips, in the
    /// vehicle's frame; and how far the body leans back (forward, below 0).
    pub reach: [Vec3; 4],
    pub lean: f32,
    /// In first person the eye; in third, the point the camera turns about
    /// and how far behind it stays.
    pub eye: Vec3,
    pub pivot: Vec3,
    pub distance: f32,
    /// How far sat down (1), from standing beside it (0): getting in or out.
    pub sitting: f32,
    /// Getting in or out, how far round the body's still turned from the
    /// way the seat faces (about its own up, radians, left positive): as it
    /// stood beside it, coming to 0 as it sits down. And how far it's
    /// stooped (0 to 1), getting in under the roof.
    pub turned: f32,
    pub stoop: f32,
    /// How far round the head's turned on the neck from the way the body
    /// faces, sat (left positive): stood sideways on a skateboard, back
    /// round to look ahead along it.
    pub look: f32,
    /// The view's held in its frame in third person too (from over it, in
    /// its frame), turning as it does: on a wall, the wall's the floor.
    pub framed: bool,
    /// Its own guns are worked from the seat: whatever's in hand is put
    /// away meanwhile.
    pub armed: bool,
    /// How far the body's thrown over in it by its going
    /// ([`crate::vehicles::Sway`]), from as it sits: its back forward
    /// (below 0) or back, and over to the left (above 0) or right, about the
    /// hips (radians).
    pub sway: Vec2,
    /// How far it's tilted its front up (below 0, down) after where its
    /// driver looks (the arthropod: [`crate::vehicles::Vehicle::pitch`]);
    /// the view's held as it would be untilted.
    pub tilt: f32,
}

#[derive(Resource, Default)]
pub struct Player {
    /// Centre of the collision shape.
    pub pos: Vec3,
    pub vel: Vec3,
    /// The body's own axes as they lie in the world: its y is the way up
    /// where it stands ([`Frame`]). In a level world that's the world's
    /// own, always; in one with masses that pull it follows the pull
    /// ([`CollisionWorld::pull`]) as the body goes. `yaw`, `pitch` and
    /// `heading` are angles in it, not in the world's axes.
    pub frame: Frame,
    pub yaw: f32,
    pub pitch: f32,
    pub mode: MoveMode,
    /// Mode to return to when leaving noclip.
    pub prev_mode: MoveMode,
    pub grounded: bool,
    pub ground_normal: Vec3,
    /// The box being stood on, if it's one of [`CollisionWorld::boxes`].
    pub ground_body: Option<u32>,
    /// Boxes pressed against during the last step.
    pub touches: Vec<Touch>,
    /// Breadcrumb trail (positions near the floor).
    pub trail: Vec<Vec3>,
    /// How long the player has been trying to walk without getting anywhere.
    pub stuck_time: f32,
    /// Seen from behind: the camera follows and the body is steered.
    pub third_person: bool,
    /// Which way the body faces (yaw; the view's `yaw` in first person), and
    /// how fast it's turning (rad/s, positive to the left).
    pub heading: f32,
    pub turn: f32,
    /// Where the third-person camera turns about (the eye in first person),
    /// and how far behind it the camera is.
    pub pivot: Vec3,
    pub boom: f32,
    /// Time left facing where the camera looks, after a shot.
    pub aim_hold: f32,
    /// Aiming (middle click held with a weapon that's aimed:
    /// [`Weapon::zoom`]); how far into the aim the view has come (0 to 1,
    /// over [`AIM_TIME`]: see [`Player::aimed`]), and how many times as big
    /// it makes what's ahead look all the way in (eased to the weapon's).
    pub aiming: bool,
    pub aim: f32,
    pub zoom: f32,
    /// Third person on foot: how far to the side of the head the camera's
    /// line is (m, to the right above 0; see [`shoulder`]), eased, and
    /// pulled in at once where a wall's in the way.
    pub side: f32,
    /// On the surfboard, and how far it floats above the ground (None: out
    /// of the hover's reach, or jumping off it).
    pub riding: bool,
    pub hover: Option<f32>,
    /// Time left dashing, and which way.
    pub dash: f32,
    pub dash_dir: Vec3,
    /// The dash hasn't been used since the last time on the ground (or on
    /// the board's hover, or in the water).
    can_dash: bool,
    /// Time left before another dash can start (the cooldown, s).
    pub dash_wait: f32,
    /// Going up from a jump off the board: the hover lets go until the top.
    hopping: bool,
    /// How hard looking up or down lifts the board (m/s², eased).
    lift: f32,
    /// Riding a javelin (holding right click), and how the last ride ended
    /// (for [`crate::javelin`] to pick up).
    pub sling: Option<Sling>,
    pub sling_end: Option<SlingEnd>,
    /// Flung off a javelin, or thrown by a blast: keeping its speed through
    /// the air until it lands.
    pub coast: bool,
    /// How fast it hit the ground, if it landed this step (m/s; else 0).
    pub landed: f32,
    /// In the water (its middle under the surface), swimming.
    pub swimming: bool,
    /// In a vehicle ([`crate::vehicles`]), which moves it: no walking then.
    pub seat: Option<Seat>,
    /// Driving a creature ([`crate::possess`]): the body stands idle, and
    /// the view and the aim are from behind that creature; `yaw` and
    /// `pitch` are in its frame meanwhile, `driven` (kept as it goes by
    /// [`crate::possess`]), not the body's own.
    pub puppet: bool,
    pub driven: Frame,
    /// The free camera, flying about on its own (the body left idle).
    pub free: Option<FreeCam>,
    /// The hang glider, open (G, with it on in the settings): off the
    /// ground, it flies the body as a wing does ([`glide`]).
    pub glider: Option<Glider>,
    /// Hanging on the grappling hook's rope ([`crate::tools`]).
    pub rope: Option<Rope>,
    /// Walking (or swimming), the body is a cylinder rather than a capsule
    /// ([`BodyShape`], as the settings given to [`step`] say).
    pub cylinder: bool,
    /// How high an edge a cylinder's lifted onto (m) and how nearly upright
    /// a surface's way out must be to be ground (the cosine of the steepest
    /// slope walked up), as the settings given to [`step`] say; none yet:
    /// [`STEP_UP`] and [`GROUND_Y`].
    pub limits: Option<(f32, f32)>,
    /// How long (s) it takes to come upright, come out of a warp turned
    /// ([`PlayerSettings::warp_ease`], as the settings given to [`step`]
    /// say; none: at a steady rate).
    pub warp_ease: f32,
    /// The player's own body ([`step_eased`]), not a creature's ([`step`]):
    /// a capsule goes off a ledge as it should, not following its edge down
    /// (the creatures' ways down off edges are made for how they've always
    /// gone off them).
    pub own: bool,
    /// How far it's crouched (m, up to [`CROUCH`]): its middle that much
    /// lower and that much shorter either way.
    pub crouch: f32,
    /// Knocked hard (and not dead, nor in a vehicle): to go limp, a ragdoll
    /// ([`crate::ragdoll`]); limp: no moving or fighting, the body where the
    /// ragdoll is, seen from behind; how long the ragdoll has yet to ease
    /// back into the body, up again; dead, lying as a corpse until coming
    /// back; and the weapon put away meanwhile.
    pub knocked: bool,
    pub limp: bool,
    pub rising: f32,
    pub dead: bool,
    /// Kept where it stands ([`crate::minigames`]): the keys don't walk
    /// it, nor jump it; whatever throws it still does.
    pub rooted: bool,
    /// Out of a minigame's bounds ([`crate::minigames`]): blasts hurt it
    /// even while it flies through walls.
    pub hunted: bool,
    /// Turned into something else ([`crate::minigames`]: a crate, which
    /// it's kept at): no body of its own to be seen, nor moved by the
    /// keys.
    pub crated: bool,
    /// The view taken off the body to show something ([`crate::minigames`]):
    /// where the camera is and how it's turned meanwhile.
    pub cutscene: Option<(Vec3, Quat)>,
    pub stowed: Option<Weapon>,
    /// How the last blow landed (see [`Player::struck`]): for the ragdoll it
    /// lays down, or lands on, as a creature's
    /// ([`crate::enemies::Brain::landed`]).
    pub blow: Option<Landed>,
    scratch: Vec<u32>,
    contacts: Vec<Contact>,
    /// What the body's within a hair of, standing where its going left it
    /// (only where up isn't the same everywhere: see [`touching`]).
    near: Vec<Contact>,
    /// The warps the body's middle went through in its last step ([`step`],
    /// [`step_eased`], [`carry`]: set afresh by each; [`pulled`], which
    /// comes after a step, adds to it): the map of each in turn, composed,
    /// from where it was to where it is (None: it went through none). All
    /// that's kept here in the world's axes (where it's going, its frame, a
    /// dash's way, the rope's far end, the last blow) has been taken through
    /// already; whatever else keeps something about the body in the world's
    /// axes (a creature's mind, a rope) maps it by this.
    pub warped: Option<Map>,
    /// Come out of a warp turned (in through the floor, out of a wall), its
    /// frame's coming round to the way up again ([`keep_upright`]), the
    /// line of sight held as it does whatever the settings say, in every
    /// mode; meanwhile it moves stood upright already ([`upright`]).
    pub righting: bool,
    /// Where its eye really is, if that's through a warp its middle isn't
    /// (falling feet first into one, the middle goes through before the
    /// eye: [`find_eye`]): [`Player::eye`], [`Player::look_rotation`] and
    /// (in first person) [`Player::sight`] are mapped through it. None,
    /// nearly always.
    pub through: Option<Across>,
    /// Seen from behind (on foot, in a vehicle, or driving a creature), how
    /// [`Player::pivot`] is moved and turned from the body's own space by
    /// the warps between the body's middle and it: the crosshair's line goes
    /// on from it so. None, nearly always.
    pub pivot_through: Option<Map>,
    /// And the camera, as the view last placed it.
    camera_through: Option<Map>,
}

/// An eye through a warp its body's middle isn't through
/// ([`Player::through`]): the end the line from the middle to it went into
/// (by its place in [`crate::procedural::warp::Warps::gates`] then, and by
/// its [`crate::procedural::warp::Gate::id`]), and the map from the body's
/// side to the eye's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Across {
    pub gate: u32,
    pub end: u64,
    pub map: Map,
}

impl Player {
    /// The highest edge a cylinder's lifted onto (m: [`PlayerSettings::step_height`]).
    pub fn step_most(&self) -> f32 {
        self.limits.map_or(STEP_UP, |l| l.0)
    }

    /// Contacts whose way out points at least this much upwards are ground
    /// ([`PlayerSettings::max_slope`]; [`GROUND_Y`] as it comes).
    pub fn level(&self) -> f32 {
        self.limits.map_or(GROUND_Y, |l| l.1)
    }

    /// Which way up is for the body, in the world ([`Player::frame`]).
    pub fn up(&self) -> Vec3 {
        self.frame.up()
    }

    /// What the body met in its last move and was pushed out of.
    pub fn contacts(&self) -> &[Contact] {
        &self.contacts
    }

    /// The frame `yaw` and `pitch` are in: the body's own, or the frame of
    /// the creature it drives ([`Player::driven`]).
    pub fn view_frame(&self) -> Frame {
        if self.puppet { self.driven } else { self.frame }
    }

    /// Where the eye is: [`Player::own_eye`], through the warp it's through
    /// if it's through one its middle isn't ([`Player::through`]).
    pub fn eye(&self) -> Vec3 {
        let eye = self.own_eye();
        self.through.map_or(eye, |a| a.map.point(eye))
    }

    /// Where the eye would be with no warp between it and the body's middle:
    /// over the middle walking, at it otherwise.
    pub fn own_eye(&self) -> Vec3 {
        match self.mode {
            MoveMode::Walk => self.pos + self.up() * (EYE - self.crouch),
            _ => self.pos,
        }
    }

    /// Half the length of the body's middle, walking (shorter crouched).
    pub fn half(&self) -> f32 {
        HALF - self.crouch
    }

    /// How far into the aim the view is (0 to 1), eased in and out.
    pub fn aimed(&self) -> f32 {
        let a = self.aim.clamp(0.0, 1.0);
        a * a * (3.0 - 2.0 * a)
    }

    /// How many times as big what's ahead looks just now, aiming.
    pub fn magnified(&self) -> f32 {
        1.0 + (self.zoom.max(1.0) - 1.0) * self.aimed()
    }

    /// The field of view just now (degrees), from the one set (`fov`):
    /// narrowed as far as aiming magnifies what's ahead.
    pub fn fov(&self, fov: f32) -> f32 {
        2.0 * ((fov.to_radians() * 0.5).tan() / self.magnified()).atan().to_degrees()
    }

    /// Which way the view looks: `yaw` and `pitch`, and in first person in
    /// a vehicle, tipped and rolled as the vehicle is (the yaw being turned
    /// with its heading already: [`crate::vehicles`]), so the view's fixed
    /// in the cab (the arthropod's as it would be untilted: [`Seat::tilt`]);
    /// in one that holds the view in its frame ([`Seat::framed`]), in third
    /// person too. Turned as the eye is, if that's through a warp its middle
    /// isn't ([`Player::through`]; not driving a creature: the view's that
    /// one's then).
    pub fn look_rotation(&self) -> Quat {
        let look = self.own_look();
        match self.through {
            Some(a) if !self.puppet => a.map.rot(look),
            _ => look,
        }
    }

    /// [`Player::look_rotation`] with no warp between the eye and the body's
    /// middle: in the body's own space, that it moves in.
    pub(crate) fn own_look(&self) -> Quat {
        match self.seat {
            // (In the vehicle's own axes, not the body's.)
            Some(seat) if (!self.third_person || seat.framed) && !self.puppet => {
                seat.rot * Quat::from_rotation_x(-seat.tilt) * Quat::from_rotation_y(-self.heading) * Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0)
            }
            _ => self.view_frame().look(self.yaw, self.pitch),
        }
    }

    /// Where the crosshair's line of sight starts, and which way it goes:
    /// from the eye, or in third person from the pivot (the line from the
    /// camera through the pivot, without the part behind the body); from
    /// the free camera, if it's out. (Each where it really is, warps and
    /// all: [`Player::through`], [`Player::pivot_through`].)
    pub fn sight(&self) -> (Vec3, Vec3) {
        if let Some(free) = self.free {
            return (free.pos, free.look() * Vec3::NEG_Z);
        }
        if self.third_person || self.puppet {
            let along = self.own_look() * Vec3::NEG_Z;
            return (self.pivot, self.pivot_through.map_or(along, |m| m.dir(along)));
        }
        (self.eye(), self.look_rotation() * Vec3::NEG_Z)
    }

    /// The body can be seen: from behind it (in third person, or driving a
    /// creature), or from the free camera.
    pub fn body_seen(&self) -> bool {
        // (Knocked down, lying limp or dead, at once: it's posed to go limp
        // as it is, or as the ragdoll's seen.)
        !self.crated && (self.free.is_some() || self.knocked || self.limp || self.dead || ((self.behind() || self.puppet) && self.boom > 0.6))
    }

    /// Walking along on the ground (not standing, flying or riding in a
    /// vehicle): what's in hand bobs.
    pub fn striding(&self) -> bool {
        let speed = self.frame.flat(self.vel).length();
        self.mode == MoveMode::Walk && self.grounded && self.seat.is_none() && speed > 0.5
    }

    /// How fast it goes across the ground (not up or down: in its frame).
    pub fn ground_speed(&self) -> f32 {
        self.frame.flat(self.vel).length()
    }

    /// Point used for breadcrumbs: the feet when walking, the body otherwise.
    fn marker(&self) -> Vec3 {
        match self.mode {
            MoveMode::Walk => self.pos - self.up() * (self.half() + RADIUS - 0.08),
            _ => self.pos,
        }
    }

    /// Switch mode keeping the eye where it is.
    pub fn set_mode(&mut self, mode: MoveMode) {
        if mode == self.mode {
            return;
        }
        let eye = self.own_eye();
        self.through = None;
        if self.mode != MoveMode::Noclip {
            self.prev_mode = self.mode;
        }
        self.mode = mode;
        self.crouch = 0.0;
        self.pos = if mode == MoveMode::Walk { eye - self.up() * EYE } else { eye };
        self.grounded = false;
        self.ground_body = None;
        self.dash = 0.0;
        self.hover = None;
        self.sling = None;
        self.coast = false;
    }

    /// Thrown by a blast or a blow: `dv` more speed, and, thrown hard or
    /// upwards on foot, off the ground and keeping that speed through the
    /// air until it lands (see [`coast`]).
    pub fn launch(&mut self, dv: Vec3) {
        self.vel += dv;
        if self.mode == MoveMode::Walk && (self.frame.rise(dv) > 1.0 || dv.length() > 6.0) {
            (self.grounded, self.ground_body, self.coast) = (false, None, true);
            (self.dash, self.hopping) = (0.0, false);
        }
    }

    /// Struck at `at` by a blow that pushes `dv` (m/s, as for the whole
    /// body), `thrown` of it added to how the body's going (by whatever
    /// struck it: this only remembers it). A ragdoll it lays down starts as
    /// the body was going before it, and takes it there, the rest following
    /// through the joints; one lying already is pushed by it. As a
    /// creature's ([`crate::enemies::Brain::struck`]).
    pub fn struck(&mut self, at: Vec3, dv: Vec3, thrown: Vec3) {
        self.blow = Some(Landed::at(self.blow, at, dv, thrown));
    }

    /// Caught by a blast at `at` reaching `radius` and throwing at `speed`
    /// at its middle, which threw the body `thrown` (likewise remembered:
    /// a ragdoll's parts each thrown by their own distance from it).
    pub fn blasted(&mut self, at: Vec3, radius: f32, speed: f32, thrown: Vec3) {
        self.blow = Some(Landed { push: crate::ragdoll::Push::Blast { at, radius, speed }, added: thrown, age: 0.0 });
    }

    /// Put the player at `eye`, looking horizontally along `facing` (a way
    /// in the world, across the ground of [`Player::frame`]: which the
    /// caller has set upright for there first, as
    /// `p.frame.snap(world.pull.up(eye))` does).
    pub fn place(&mut self, eye: Vec3, facing: Vec3) {
        self.crouch = 0.0;
        (self.knocked, self.limp, self.dead, self.rising, self.blow) = (false, false, false, 0.0, None);
        self.pos = if self.mode == MoveMode::Walk { eye - self.up() * EYE } else { eye };
        self.vel = Vec3::ZERO;
        self.grounded = false;
        self.ground_body = None;
        let f = self.frame.flat(facing).try_normalize().unwrap_or_else(|| self.frame.out(Vec3::NEG_Z));
        self.heading = yaw_in(self.frame, f);
        // (Driving a creature, the view's angles are the view's round that
        // one, in its frame, and steer it: it's the body that's put here.)
        if !self.puppet {
            (self.yaw, self.pitch) = (self.heading, 0.0);
        }
        self.turn = 0.0;
        self.dash = 0.0;
        self.hover = None;
        self.hopping = false;
        self.sling = None;
        self.seat = None;
        self.coast = false;
        self.glider = None;
        self.rope = None;
        self.trail.clear();
        (self.through, self.righting) = (None, false);
    }

    /// Out of a seat (stepped out, or thrown from it): standing with the
    /// body's middle at `at`, facing `heading` (yaw, in [`Player::frame`],
    /// which the caller has set upright for there) and going at `vel`. The
    /// view's left looking where it looked (in first person the body faces
    /// that way, as ever), and the trail as it was.
    pub fn alight(&mut self, at: Vec3, heading: f32, vel: Vec3) {
        self.seat = None;
        self.crouch = 0.0;
        (self.pos, self.vel) = (at, vel);
        (self.grounded, self.ground_body, self.coast) = (false, None, false);
        (self.through, self.righting) = (None, false);
        (self.heading, self.turn) = (if self.third_person { heading } else { self.yaw }, 0.0);
    }

    /// Up out of a crouch where nothing's walked (sat in a seat): a little
    /// at a time, as fast as on foot.
    pub fn uncrouch(&mut self, dt: f32) {
        self.crouch = (self.crouch - CROUCH / CROUCH_TIME * dt).max(0.0);
    }

    /// Seen from behind: in third person, or lying limp (or dead, or getting
    /// up), whatever the view was.
    pub fn behind(&self) -> bool {
        self.third_person || self.limp || self.knocked || self.dead || self.rising > 0.0
    }

    /// The body's its own to work what it holds with: on foot, swimming or
    /// flying (not in noclip), not lying limp or dead, nor left standing
    /// while a creature's driven or the free camera's off elsewhere.
    pub fn able(&self) -> bool {
        self.mode != MoveMode::Noclip && self.free.is_none() && !(self.puppet || self.limp || self.dead)
    }

    /// The line up the middle of the body, end to end (on foot; else just
    /// where it is).
    pub fn spine(&self) -> (Vec3, Vec3) {
        match self.mode {
            MoveMode::Walk => (self.pos - self.up() * HALF, self.pos + self.up() * HALF),
            _ => (self.pos, self.pos),
        }
    }

    /// Whether `solid` put down where it is would be clear of the body (in
    /// noclip, anything is).
    pub fn clear_of(&self, solid: &crate::collision::Obb) -> bool {
        let (a, b) = self.spine();
        let (on_body, on_solid) = crate::collision::closest_segment_box(a, b, solid);
        self.mode == MoveMode::Noclip || on_body.distance(on_solid) > RADIUS + 0.05
    }

    /// Lying dead, watched as it lies (not off with the free camera):
    /// nothing's put in the world from the spawn menu meanwhile.
    pub fn in_death_cam(&self) -> bool {
        self.dead && self.free.is_none()
    }

    /// Going limp, or dying where it stands: whatever it was up to is over
    /// (a javelin ridden, a dash, the board, the glider, the hook's rope),
    /// so none of it's there over the body as it lies, nor taken up again
    /// as it gets up.
    pub fn collapse(&mut self) {
        (self.sling, self.rope, self.glider) = (None, None, None);
        (self.dash, self.riding, self.hover, self.hopping, self.lift) = (0.0, false, None, false, 0.0);
    }

    /// Up again where the ragdoll lay, at `pos`, facing `yaw` (in
    /// [`Player::frame`], which the caller has set upright for there) and
    /// going at `vel`, as the ragdoll was (still falling, it falls on).
    pub fn get_up(&mut self, pos: Vec3, yaw: f32, vel: Vec3) {
        (self.limp, self.knocked, self.rising) = (false, false, crate::ragdoll::RISE + 0.05);
        let feet_up = if self.mode == MoveMode::Walk { pos } else { pos + self.up() * EYE };
        (self.pos, self.vel, self.grounded, self.ground_body, self.coast) = (feet_up, vel, false, None, false);
        (self.heading, self.turn) = (yaw, 0.0);
        if !self.third_person {
            self.yaw = yaw;
        }
    }

    /// Gliding: the hang glider open, and off the ground.
    pub fn gliding(&self) -> bool {
        self.glider.is_some() && !self.grounded && self.mode == MoveMode::Walk
    }
}

/// The hang glider, open: how far it's banked (radians, the left wing down
/// above 0), its angle of attack (radians), which way it heads (yaw) and
/// how fast it goes through the air (m/s).
#[derive(Clone, Copy, Debug)]
pub struct Glider {
    pub bank: f32,
    pub attack: f32,
    pub heading: f32,
    pub airspeed: f32,
}

impl Glider {
    pub fn new(heading: f32) -> Glider {
        Glider { bank: 0.0, attack: 0.0, heading, airspeed: 0.0 }
    }

    /// Its drag with no lift, that gives it the glide ratio `ratio` at
    /// best, and how much more drag lift brings (CD = CD0 + k CL²).
    fn drag(ratio: f32) -> (f32, f32) {
        let k = 1.0 / (PI * OSWALD * ASPECT);
        (1.0 / (4.0 * k * ratio.max(1.0).powi(2)), k)
    }

    /// The angle of attack it glides furthest at (short of stalling).
    pub fn best(ratio: f32) -> f32 {
        let (cd0, k) = Glider::drag(ratio);
        ((cd0 / k).sqrt() / LIFT_SLOPE).min(STALL * 0.85)
    }

    /// How hard it lifts and drags (as coefficients) at angle of attack
    /// `a`: lift growing with it up to the stall, falling away beyond, and
    /// the drag of a wing broadside on to the air once it's stalled.
    pub fn coefficients(a: f32, ratio: f32) -> (f32, f32) {
        let (cd0, k) = Glider::drag(ratio);
        let lift = if a.abs() <= STALL {
            LIFT_SLOPE * a
        } else {
            (LIFT_SLOPE * STALL * (1.0 - (a.abs() - STALL) / 0.4).max(0.45)).copysign(a)
        };
        let stalled = (a.sin().powi(2) - STALL.sin().powi(2)).max(0.0);
        (lift, cd0 + k * lift * lift + 2.0 * stalled)
    }
}

/// The air, the pilot and the hang glider: how dense the air is (kg/m³),
/// how heavy pilot and glider are together (kg); how fast the wing's lift
/// grows with its angle of attack (per radian), where it stalls (radians),
/// its aspect ratio and how well its span works (Oswald's factor); how
/// fast it rolls into a bank and pitches (rad/s).
const AIR_DENSITY: f32 = 1.225;
const PILOT: f32 = 90.0;
const LIFT_SLOPE: f32 = 4.7;
const STALL: f32 = 0.28;
const ASPECT: f32 = 6.0;
const OSWALD: f32 = 0.8;
const ROLL_RATE: f32 = 1.4;
const PITCH_RATE: f32 = 1.5;

/// The grappling hook's rope (or the ball and chain cannon's chain): where
/// it's hooked (kept where whatever it's in goes by [`crate::tools`]), how
/// long it is and how fast it's being reeled in (m/s); whether it's pulling
/// just now, and how much it has changed the body's velocity since
/// [`crate::tools`] last looked (for what it's hooked to to feel too).
#[derive(Clone, Copy, Debug)]
pub struct Rope {
    pub anchor: Vec3,
    pub length: f32,
    pub reel: f32,
    pub taut: bool,
    pub pull: Vec3,
    /// It's reeled in no shorter than this (m).
    pub shortest: f32,
    /// How the anchor's going (m/s): the rope's held to what's going away
    /// from the body, or towards it, as against how the body's going.
    pub going: Vec3,
    /// How much of each pull the body takes: all of it (1), what it's
    /// hooked to holding fast; less, and the other end's drawn in by the
    /// rest, as heavy as each is against the other ([`crate::chain`]).
    pub share: f32,
    /// The fastest it draws the body along, as against the anchor (m/s;
    /// no faster than it was going already): pulled sideways against a
    /// wall, what's held back doesn't turn into ever more speed up it.
    pub most: f32,
    /// The warps the body holding it went through since whatever keeps it
    /// last looked ([`Rope::through`], [`Rope::crossings`]).
    pub crossed: Crossed,
}

/// A rope's shortest unless the settings say otherwise (m).
pub const SHORTEST: f32 = 1.2;
/// How much of a rope's stretch beyond its length it takes up in each step
/// (so it pulls at so much a second for each metre of it, each second of a
/// step).
pub const TAKE_UP: f32 = 0.35;

impl Rope {
    /// A rope to `anchor`, held fast there, `length` long, reeled in at
    /// `reel` (m/s) no shorter than `shortest`.
    pub fn new(anchor: Vec3, length: f32, reel: f32, shortest: f32) -> Rope {
        let crossed = Crossed::default();
        Rope { anchor, length, reel, taut: false, pull: Vec3::ZERO, shortest, going: Vec3::ZERO, share: 1.0, most: f32::INFINITY, crossed }
    }

    /// The body holding it gone through a warp: what it keeps in the world's
    /// axes (where it's hooked, how that's going, how much it's pulled the
    /// body so far) seen as it is from the other end, for the rest of the
    /// step (whatever keeps the rope works out its far end afresh each
    /// frame, through the warps it goes through: [`Via`]); and the warp noted
    /// for that to follow ([`Rope::crossings`]).
    pub fn through(&mut self, pass: &Passage) {
        let map = pass.map;
        (self.anchor, self.going, self.pull) = (map.point(self.anchor), map.dir(self.going), map.dir(self.pull));
        self.crossed.push(pass.entrance().id, pass.exit().id);
    }

    /// The warps the body holding it went through since this was last
    /// asked (none, from now on).
    pub fn crossings(&mut self) -> Crossed {
        std::mem::take(&mut self.crossed)
    }

    /// The body at `pos`, going at `vel`, for a step of `dt`: the rope
    /// reeled in, and the body held to its length: going on out beyond it
    /// is stopped, and beyond it, it's drawn back in (so, hanging on one,
    /// it swings); of each, its share. Whether it pulled.
    pub fn hold(&mut self, pos: Vec3, vel: &mut Vec3, dt: f32) -> bool {
        self.length = (self.length - self.reel * dt).max(self.shortest.min(self.length));
        let Some((dir, more)) = self.wanted(pos, *vel, dt) else { return false };
        let mut dv = dir * (more * self.share);
        let (was, now) = (*vel - self.going, *vel + dv - self.going);
        let most = self.most.max(was.length());
        if now.length() > most {
            dv = now.normalize() * most - was;
        }
        *vel += dv;
        self.pull += dv;
        true
    }

    /// Without reeling it in or changing anything: if the rope's taut with
    /// the body at `pos` going at `vel`, which way it pulls (towards the
    /// anchor), and how much faster the two must close along it for this
    /// step of `dt`, between them (none if they already are). (Pulling,
    /// it's taut, though they may close fast enough.)
    pub fn wanted(&mut self, pos: Vec3, vel: Vec3, dt: f32) -> Option<(Vec3, f32)> {
        let d = self.anchor - pos;
        let dist = d.length();
        self.taut = dist > self.length && dist > 1e-3;
        if !self.taut {
            return None;
        }
        let dir = d / dist;
        let want = ((dist - self.length) * TAKE_UP / dt.max(1e-4)).min(30.0);
        let along = (vel - self.going).dot(dir);
        Some((dir, (want - along).max(0.0)))
    }
}

/// The warps the body holding a rope went through, one after another
/// ([`Rope::through`]): each the end it went into and the end it came out of
/// (by [`Gate::id`]); and whether there were more than are kept.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Crossed {
    ends: [(u64, u64); MOST],
    len: u8,
    lost: bool,
}

impl Crossed {
    pub fn iter(&self) -> impl Iterator<Item = (u64, u64)> + '_ {
        self.ends[..self.len as usize].iter().copied()
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0 && !self.lost
    }

    /// It went through more than are kept: what keeps the rope can't follow.
    pub fn lost(&self) -> bool {
        self.lost
    }

    pub fn push(&mut self, into: u64, out: u64) {
        match self.ends.get_mut(self.len as usize) {
            Some(end) => {
                *end = (into, out);
                self.len += 1;
            }
            None => self.lost = true,
        }
    }
}

/// The warps a rope goes through (the grappling hook's, the ball and
/// chain's), one after another from the end that holds it to the far end,
/// each by the end it goes into ([`Gate::id`]: an end's place among the
/// warps changes as others come and go); up to [`MOST`] of them. Seen from
/// the holding end through all of them, the far end is where it seems to be
/// (its image), and there the rope's a straight line, or one with bends, as
/// any is: [`Via::unfold`].
///
/// A rope keeps to the warps it goes through, as a real one would: it goes
/// through another only when one of its ends does ([`Via::near`],
/// [`Via::far`]), and it can't leave one but by an end coming back through:
/// swung so that the straight way no longer goes through the end's
/// rectangle, it's caught on the end's rim ([`Unfolded::through`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Via {
    ends: [u64; MOST],
    len: u8,
}

impl Via {
    pub fn len(&self) -> usize {
        self.len as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn ids(&self) -> &[u64] {
        &self.ends[..self.len as usize]
    }

    /// The holding end gone into the end `into`, out of `out`: if that's the
    /// first the rope goes through and it went straight there (`next`:
    /// nothing of the rope's between, no bend), the rope's through it no
    /// more; else the rope now goes back through `out` first. Whether there
    /// was room for that.
    pub fn near(&mut self, into: u64, out: u64, next: bool) -> bool {
        let n = self.len as usize;
        if next && self.ids().first() == Some(&into) {
            self.ends.copy_within(1..n, 0);
            self.len -= 1;
            return true;
        }
        if n == MOST {
            return false;
        }
        self.ends.copy_within(0..n, 1);
        (self.ends[0], self.len) = (out, self.len + 1);
        true
    }

    /// The far end gone into the end `into`, out of `out`: if it went back
    /// through the last the rope goes through (`out` is that one) straight
    /// from there (`next`), the rope's through it no more; else it now goes
    /// through `into` last. Whether there was room for that.
    pub fn far(&mut self, into: u64, out: u64, next: bool) -> bool {
        let n = self.len as usize;
        if next && self.ids().last() == Some(&out) {
            self.len -= 1;
            return true;
        }
        if n == MOST {
            return false;
        }
        (self.ends[n], self.len) = (into, self.len + 1);
        true
    }

    /// The warps as they are now (they may move, and so are looked at
    /// afresh each frame), the rope's way seen from the holding end. None if
    /// any of them is gone, or closed (a pair made one way, against it).
    pub fn unfold(&self, warps: &Warps) -> Option<Unfolded> {
        let mut u = Unfolded::plain();
        for (k, &id) in self.ids().iter().enumerate() {
            let i = warps.find(id).filter(|&i| warps.open(i))?;
            let (g, back) = (warps.gate(i)?, u.maps[k].inverse());
            u.rims[k] = Gate::new(back.point(g.pos), (back.turn * g.rot).normalize(), g.half);
            u.ends[k] = [*g, *warps.gate(g.twin)?];
            u.maps[k + 1] = u.maps[k].then(warps.map(i));
            u.len = k + 1;
        }
        Some(u)
    }
}

/// A rope's warps ([`Via`]) as they are now: how the space beyond each in
/// turn is seen from the holding end's (where the rope is unfolded), and
/// each warp's end gone into as it's seen from there.
#[derive(Clone, Copy, Debug)]
pub struct Unfolded {
    maps: [Map; MOST + 1],
    rims: [Gate; MOST],
    /// Each end gone into and the end come out of, really.
    ends: [[Gate; 2]; MOST],
    len: usize,
}

impl Unfolded {
    /// Through none: all in the one space.
    pub fn plain() -> Unfolded {
        let none = Gate::new(Vec3::ZERO, Quat::IDENTITY, Vec2::ZERO);
        Unfolded { maps: [Map::SAME; MOST + 1], rims: [none; MOST], ends: [[none; 2]; MOST], len: 0 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// From the holding end's space to the space beyond `k` of the warps
    /// (none: its own).
    pub fn map(&self, k: usize) -> Map {
        self.maps[k]
    }

    /// From the holding end's space to the far end's.
    pub fn far(&self) -> Map {
        self.maps[self.len]
    }

    /// Where `p`, really beyond `k` of the warps, is seen from the holding
    /// end.
    pub fn image(&self, k: usize, p: Vec3) -> Vec3 {
        if k == 0 { p } else { self.maps[k].inverse().point(p) }
    }

    /// The end the rope goes into `j`th (from nought), and the end it comes
    /// out of, really.
    pub fn ends(&self, j: usize) -> &[Gate; 2] {
        &self.ends[j]
    }

    /// The way the rope goes through each in turn, along `points` (as seen
    /// from the holding end, each with how many of the warps along it really
    /// is: from nought for the holding end to all of them for the far end,
    /// never fewer than the one before): where it goes through each, and
    /// whether it's caught on its rim there. Where the straight way between
    /// what's either side of one crosses it inside its rectangle, it goes
    /// straight through; else (crossing its plane outside it, or not at all)
    /// it goes round its edge, the shortest way round. (Several in a row with
    /// nothing between, each is put right against the next a few times
    /// over.)
    pub fn through(&self, points: &[(Vec3, usize)]) -> [(Vec3, bool); MOST] {
        let mut out = [(Vec3::ZERO, false); MOST];
        let n = self.len;
        if n == 0 || points.is_empty() {
            return out;
        }
        // What's on either side of each: a point, or (none) the warp before
        // or after it.
        let before = |j: usize| points.iter().rev().find(|(_, s)| *s <= j);
        let after = |j: usize| points.iter().find(|(_, s)| *s > j);
        let left: [Option<Vec3>; MOST] = std::array::from_fn(|j| before(j).filter(|(_, s)| *s == j).map(|p| p.0));
        let right: [Option<Vec3>; MOST] = std::array::from_fn(|j| after(j).filter(|(_, s)| *s == j + 1).map(|p| p.0));
        for j in 0..n {
            let a = before(j).map_or(points[0].0, |p| p.0);
            let b = after(j).map_or(a, |p| p.0);
            out[j] = (crossing(&self.rims[j], a, b), false);
        }
        let alone = (0..n).all(|j| left[j].is_some() && right[j].is_some());
        for _ in 0..if alone { 1 } else { 8 } {
            for j in 0..n {
                let a = left[j].or_else(|| j.checked_sub(1).map(|i| out[i].0)).unwrap_or(points[0].0);
                let b = right[j].or_else(|| (j + 1 < n).then(|| out[j + 1].0)).unwrap_or(a);
                out[j] = through_rim(&self.rims[j], a, b);
            }
        }
        out
    }
}

/// Where the straight way from `a` to `b` crosses the plane of end `g`, kept
/// to its rectangle (where it's nearest it, if it doesn't cross).
fn crossing(g: &Gate, a: Vec3, b: Vec3) -> Vec3 {
    let (da, db) = (g.front(a), g.front(b));
    let x = if da != db && da * db <= 0.0 { a.lerp(b, da / (da - db)) } else { a.lerp(b, 0.5) };
    let l = g.local(x);
    g.out(Vec3::new(l.x.clamp(-g.half.x, g.half.x), l.y.clamp(-g.half.y, g.half.y), 0.0))
}

/// Where a rope from `a` to `b` through end `g` goes through it: straight
/// through, where the way between them crosses it inside its rectangle; else
/// round its edge, where the way round is shortest (true: caught on the rim).
fn through_rim(g: &Gate, a: Vec3, b: Vec3) -> (Vec3, bool) {
    let (da, db) = (g.front(a), g.front(b));
    if da != db && da * db <= 0.0 {
        let x = a.lerp(b, da / (da - db));
        let l = g.local(x);
        if l.x.abs() <= g.half.x && l.y.abs() <= g.half.y {
            return (x, false);
        }
    }
    let c = g.corners();
    let round = (0..4).map(|k| nearest_round(c[k], c[(k + 1) % 4], a, b));
    let best = round.min_by(|x, y| (a.distance(*x) + x.distance(b)).total_cmp(&(a.distance(*y) + y.distance(b))));
    (best.unwrap_or(g.pos), true)
}

/// Where on the edge from `p` to `q` the way from `a` round it to `b` is
/// shortest.
fn nearest_round(p: Vec3, q: Vec3, a: Vec3, b: Vec3) -> Vec3 {
    let (e, long) = ((q - p).normalize_or_zero(), p.distance(q));
    let foot = |x: Vec3| {
        let s = (x - p).dot(e);
        (s, (x - p - e * s).length())
    };
    let ((sa, da), (sb, db)) = (foot(a), foot(b));
    // (Turned about the edge into one plane, the two ends' straight way
    // crosses it there.)
    let s = if da + db > 1e-6 { sa + (sb - sa) * da / (da + db) } else { (sa + sb) * 0.5 };
    p + e * s.clamp(0.0, long)
}

/// Which open end something went into that went through the warps by `map`
/// (as a body's [`Player::warped`] has it), if it went through only the one:
/// the one whose way through is that, as nearly as the ends' own moves since
/// leave it.
pub fn went_into(warps: &Warps, map: Map) -> Option<u32> {
    (0..warps.gates().len() as u32)
        .filter(|&i| warps.open(i))
        .find(|&i| {
            let m = warps.map(i);
            m.turn.dot(map.turn).abs() > 1.0 - 1e-5 && m.shift.distance(map.shift) < 0.05
        })
}

/// The free camera: where it is, which way it looks (`yaw` and `pitch` in
/// `frame`: the view's as it was let out, kept wherever it goes, unless a
/// warp turns it: then it comes round to the way up where it is, as a
/// flying body's does), and the weapon put away while it's out.
#[derive(Clone, Copy, Debug, Default)]
pub struct FreeCam {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub frame: Frame,
    stowed: Weapon,
    righting: bool,
}

impl FreeCam {
    pub fn look(&self) -> Quat {
        self.frame.look(self.yaw, self.pitch)
    }
}

/// All player input / movement systems.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct PlayerSet;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Player>()
            .add_systems(Update, (mouse_look, mode_keys, aim, movement, update_camera).chain().in_set(PlayerSet))
            .configure_sets(Update, ViewSet.after(PlayerSet).after(crate::vehicles::ride_along).after(crate::warps::WarpSet).before(crate::combat::WeaponSet))
            .add_systems(Update, seat_view.in_set(ViewSet));
    }
}

/// Aiming: middle click held, with a weapon in hand that's aimed
/// ([`Weapon::zoom`]), and the body free to (not lying limp, nor riding a
/// javelin, nor driving a creature, nor left for the free camera; nor in a
/// vehicle with guns of its own, the weapon put away there). The view
/// comes into the aim over [`AIM_TIME`], and back out as quickly.
fn aim(keys: Keys, time: Res<Time>, game: Res<GameState>, settings: Res<PlayerSettings>, mut player: ResMut<Player>) {
    let p = &mut *player;
    // (Seen from behind, no more than down the sights: a scope's zoom, from
    // behind the body, would fill the view with it.)
    let zoom = settings.weapon.zoom(&settings).map(|z| if p.third_person { z.min(settings.aim_zoom) } else { z });
    let free = !p.limp && !p.knocked && !p.dead && p.sling.is_none() && !p.puppet && p.free.is_none() && !p.seat.is_some_and(|s| s.armed);
    p.aiming = game.aiming() && free && zoom.is_some() && keys.pressed(Action::Aim);
    // (Still while the game's paused.)
    let dt = if game.playing() { time.delta_secs() } else { 0.0 };
    let step = dt / AIM_TIME;
    p.aim = (p.aim + if p.aiming { step } else { -step }).clamp(0.0, 1.0);
    // (Coming round to another weapon's zoom, changed to while aiming; the
    // last one's kept while the view comes back out.)
    if let Some(zoom) = zoom {
        p.zoom = if p.zoom < 1.0 || p.aim <= 0.0 { zoom } else { p.zoom + (zoom - p.zoom) * (1.0 - (-12.0 * dt).exp()) };
    }
}

fn mouse_look(
    keys: Keys,
    mut player: ResMut<Player>,
    settings: Res<PlayerSettings>,
    game: Res<GameState>,
    grip: Res<crate::gravity::Grip>,
) {
    // (With T held, the mouse turns what the gravity gun holds instead.)
    let by = keys.look();
    if !game.aiming() || by == Vec2::ZERO || grip.turning {
        return;
    }
    // (Aiming, as much slower as what's ahead is magnified: so the mouse
    // moves things across the screen as fast as ever.)
    let p = &mut *player;
    let s = settings.sensitivity * 0.002 / if p.free.is_none() { p.magnified() } else { 1.0 };
    // (The free camera turns, if it's out; the body's left as it was.)
    let (yaw, pitch) = match &mut p.free {
        Some(free) => (&mut free.yaw, &mut free.pitch),
        None => (&mut p.yaw, &mut p.pitch),
    };
    *yaw -= by.x * s;
    *pitch = (*pitch - by.y * s).clamp(-1.55, 1.55);
}

#[allow(clippy::too_many_arguments)]
fn mode_keys(
    keys: Keys,
    mut player: ResMut<Player>,
    game: Res<GameState>,
    current: Option<Res<CurrentWorld>>,
    mut world: ResMut<CollisionWorld>,
    mut settings: ResMut<PlayerSettings>,
    (hands, grip, mut sfx): (Res<crate::hands::Hands>, Res<crate::gravity::Grip>, ResMut<Sfx>),
    cameras: Query<&Transform, With<MainCamera>>,
) {
    if !game.playing() {
        return;
    }
    // G: the hang glider open, or folded. (Holding something with the
    // gravity gun, G squares it up instead.)
    // (Not lying limp, nor dead.)
    let can_glide = settings.glider && player.mode == MoveMode::Walk && player.seat.is_none() && player.sling.is_none() && !player.limp && !player.dead;
    if keys.just_pressed(Action::Glider) && can_glide && !player.puppet && player.free.is_none() && !grip.holding() && !player.swimming {
        player.glider = match player.glider {
            Some(_) => None,
            None => Some(Glider::new(if player.third_person { player.heading } else { player.yaw })),
        };
        sfx.cue(Sound::GliderOpen, None, 1.0, if player.glider.is_some() { 1.0 } else { 0.8 });
    }
    // L: the free camera out, from where the view is now, or back.
    if keys.just_pressed(Action::FreeCam) && !player.puppet && !hands.full() {
        match player.free.take() {
            Some(free) => {
                if settings.weapon == Weapon::Empty {
                    settings.weapon = free.stowed;
                }
            }
            None => {
                let at = cameras.iter().next().map_or(player.eye(), |c| c.translation);
                // (Looking as the camera looks, through whatever warp's
                // between it and the body: then it comes round.)
                let (yaw, pitch, frame) = (player.yaw, player.pitch, player.view_frame());
                let frame = player.camera_through.map_or(frame, |m| m.frame(frame));
                let righting = player.camera_through.is_some();
                player.free = Some(FreeCam { pos: at, yaw, pitch, frame, stowed: settings.weapon, righting });
                settings.weapon = Weapon::Empty;
            }
        }
    }
    if player.free.is_some() {
        // (A weapon taken up meanwhile is for when the body's back.)
        if settings.weapon != Weapon::Empty {
            if let Some(free) = &mut player.free {
                free.stowed = settings.weapon;
            }
            settings.weapon = Weapon::Empty;
        }
        return;
    }
    let before = player.mode;
    // In a vehicle: get out first.
    let seated = player.seat.is_some();
    if keys.just_pressed(Action::Fly) && !seated {
        let target = if player.mode == MoveMode::Fly { MoveMode::Walk } else { MoveMode::Fly };
        player.set_mode(target);
    }
    if keys.just_pressed(Action::Noclip) && !seated {
        let target = if player.mode == MoveMode::Noclip { player.prev_mode } else { MoveMode::Noclip };
        player.set_mode(target);
    }
    // Down out of the air (or noclip) on foot near the ground: standing on
    // it, not sunk into it; with no room there to stand, nor crouch, still
    // in the air.
    if before != MoveMode::Walk && player.mode == MoveMode::Walk && !find_feet(&mut player, &mut world) {
        let prev = player.prev_mode;
        player.set_mode(before);
        player.prev_mode = prev;
    }
    if keys.just_pressed(Action::View) {
        player.third_person = !player.third_person;
    }
    // Leaving noclip inside a wall: pop back into the middle of that cell.
    let p = &mut *player;
    if before == MoveMode::Noclip
        && p.mode != MoveMode::Noclip
        && let Some(current) = current
        && !current.is_open_space(p.pos, &mut world)
        && let Some(cell) = current.locate(p.pos, None, &mut world)
    {
        let eye = current.cell_eye(cell);
        let facing = p.look_rotation() * Vec3::NEG_Z;
        let trail = std::mem::take(&mut p.trail);
        p.frame.snap(world.pull.up(eye));
        p.place(eye, facing);
        p.trail = trail;
    }
}

/// What the player asks for in one frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct MoveInput {
    /// x: strafe right, y: forwards.
    pub dir: Vec2,
    pub sprint: bool,
    /// Jump (held), or up when flying.
    pub up: bool,
    /// Down when flying, walking pace on foot.
    pub down: bool,
    /// Crouching (on foot, without the surfboard).
    pub crouch: bool,
    /// Jump pressed just now: in mid-air, with the dash on, a dash.
    pub jump: bool,
    /// Riding the surfboard.
    pub board: bool,
    /// Holding on to a javelin being ridden.
    pub sling: bool,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn movement(
    time: Res<Time>,
    keys: Keys,
    mut player: ResMut<Player>,
    mut world: ResMut<CollisionWorld>,
    settings: Res<PlayerSettings>,
    game: Res<GameState>,
    current: Option<Res<CurrentWorld>>,
    tracker: Res<CellTracker>,
) {
    if !game.playing() {
        // (No step's taken: the warp the last one went through isn't one
        // gone through now. Left set, stopped in the very step it went
        // through, as by a goal just beyond a warp, whatever asks after it
        // took the body for going through again every frame: the weapon in
        // the hand, turned with it each time.)
        if player.warped.is_some() {
            player.warped = None;
        }
        // (Nor is anything landed on: stopped in the step it came down
        // hard, the fall's felt the once, not every frame until it goes on.)
        if player.landed != 0.0 {
            player.landed = 0.0;
        }
        return;
    }
    let dt = time.delta_secs().min(0.05);
    // The free camera flies where the keys say, the body left be.
    let free = player.free.is_some();
    if let Some(cam) = &mut player.free {
        let right = keys.axis(Action::Right, Action::Left);
        let ahead = keys.axis(Action::Forward, Action::Back);
        let up = keys.value(Action::Jump) - keys.value(Action::Walk).max(keys.value(Action::Crouch));
        // (A stick part of the way: slower.)
        let wish = (cam.look() * Vec3::new(right, 0.0, -ahead) + cam.frame.up() * up).clamp_length_max(1.0);
        let fast = if keys.pressed(Action::Sprint) { 3.0 } else { 1.0 };
        let to = cam.pos + wish * settings.fly_speed * fast * dt;
        // (Through walls, but through warps as anything else goes: out of
        // the other end, turned as it turns things, and coming round to the
        // way up there, the line of sight held.)
        match world.warps.pass(cam.pos, to) {
            Some(pass) => (cam.pos, cam.frame, cam.righting) = (pass.landed(to), pass.frame(cam.frame), true),
            None => cam.pos = to,
        }
        if cam.righting && dt > 0.0 {
            let up = world.pull.up(cam.pos);
            let (step, level) = (dt.min(0.05), world.pull.level());
            let most = if settings.warp_ease > 0.0 { (FLIP * step, share_in(settings.warp_ease, step)) } else { (RIGHTING * step, 1.0) };
            cam.righting = right_view(&mut cam.frame, &mut cam.yaw, &mut cam.pitch, up, most, level).is_none();
        }
    }
    // A vehicle moves the body; lying limp (or dead), the ragdoll does.
    // (And it's landed on nothing: a fall's felt once. Nor does it press
    // against anything: what the last step on foot touched isn't shoved or
    // weighed down while no step's taken.) Dead and not yet
    // lying as a ragdoll (in first person it waits a frame for the body to
    // be posed), it goes on as it was going, the keys let go of, not
    // stopping dead in the air.
    player.rising = (player.rising - dt).max(0.0);
    if dt <= 0.0 || player.seat.is_some() || player.limp {
        player.landed = 0.0;
        player.touches.clear();
        return;
    }
    let input = Vec2::new(keys.axis(Action::Right, Action::Left), keys.axis(Action::Forward, Action::Back));
    // With the surfboard on, Ctrl rides it (C still walks slowly).
    let ctrl = keys.pressed(Action::Crouch);
    let board = ctrl && settings.surfboard && player.mode == MoveMode::Walk;
    let input = MoveInput {
        dir: input,
        sprint: keys.pressed(Action::Sprint),
        up: keys.pressed(Action::Jump),
        down: keys.pressed(Action::Walk) || (ctrl && !board),
        crouch: ctrl && !board && player.mode == MoveMode::Walk,
        jump: keys.just_pressed(Action::Jump),
        board,
        sling: keys.pressed(Action::Alt) && game.aiming(),
    };
    // (Driving a creature, or flying the free camera, the keys are for it.)
    let input = if player.puppet || free || player.dead || player.rooted || player.crated { MoveInput::default() } else { input };
    let p = &mut *player;
    // Fast enough (dashing, gliding, falling, surfing, riding a javelin),
    // through glass; walking into it, not.
    if p.mode != MoveMode::Noclip {
        let going = if p.dash > 0.0 { p.dash_dir * settings.dash_speed } else { p.vel };
        let points = [p.pos, p.pos + p.up() * p.half(), p.pos - p.up() * p.half()];
        world.smash(&points, going, dt, RADIUS + 0.3, SMASH);
    }
    // (Driving a creature, the view goes round that: the body left standing
    // keeps facing as it was, whichever way the view's turned.)
    let facing = p.puppet.then_some(p.heading);
    step_eased(p, &mut world, &settings, input, settings.turn_ease, dt);
    if let Some(heading) = facing {
        (p.heading, p.turn) = (heading, 0.0);
    }

    // Fell out of the world: back to the start of a maze, or to the last
    // place stood on (if the settings say so: else dead, or falling on).
    // (Or got under the ground of a planetoid, not flying through walls.)
    if let Some(current) = &current
        && settings.out_of_bounds == OutOfBounds::Warp
        && (p.pos.y < current.fall_limit() || (p.mode != MoveMode::Noclip && p.seat.is_none() && world.buried(p.pos)))
    {
        let cell = current.respawn_cell(&tracker);
        let facing = if cell == current.start() { current.start_facing() } else { p.look_rotation() * Vec3::NEG_Z };
        let eye = current.cell_eye(cell);
        p.frame.snap(world.pull.up(eye));
        p.place(eye, facing);
    }

    let marker = p.marker();
    if p.trail.last().is_none_or(|last| last.distance_squared(marker) > 0.5 * 0.5) && p.trail.len() < 50_000 {
        p.trail.push(marker);
    }
}

/// The body's frame kept upright where it is ([`CollisionWorld::pull`]),
/// carried round without turning about its own up, so its headings keep
/// facing the way they did ([`Frame::follow`]). Held up by the ground (or
/// the board's hover) it's kept to the pull's up exactly (the ground never
/// turns under it faster than [`FLIP`]: landed still turned, it comes the
/// rest of the way round that fast); off the ground it comes round no
/// faster than [`RIGHTING`], so falling from one surface to another the
/// view turns over rather than snapping, hurrying only to be round before
/// it lands. Eased (`ease`, s: the player's [`PlayerSettings::turn_ease`]),
/// it comes only some of the rest of the way round each moment, about two
/// thirds of it in that long, so it trails behind as down turns, whether
/// on the ground or off it (and no faster than those, still). (How the
/// body goes isn't held up by it: see [`upright`].) In a level world it
/// stays the world's own, exactly; one that's turned is brought back to it.
/// Come out of a warp turned, it's brought round as [`right`] has it, eased
/// the same.
pub fn keep_upright(p: &mut Player, world: &CollisionWorld, ease: f32, dt: f32) {
    let dt = dt.max(0.0);
    if p.righting {
        right(p, world, dt);
        return;
    }
    if world.pull.level() {
        if !p.frame.level() && p.frame.follow(Vec3::Y, RIGHTING * dt) {
            // (Turned only about up now: the headings as they lie in the
            // world's own axes.)
            let by = Frame::LEVEL.yaw(p.frame.facing(0.0));
            (p.yaw, p.heading) = (wrap(p.yaw + by), wrap(p.heading + by));
            if let Some(g) = &mut p.glider {
                g.heading = wrap(g.heading + by);
            }
            p.frame = Frame::LEVEL;
        }
        return;
    }
    let pull = world.pull.at(p.pos);
    let held = p.mode == MoveMode::Walk && (p.grounded || (p.riding && p.hover.is_some()));
    let was = p.frame;
    let (now, angle) = (was.up(), was.up().cross(pull.up).length());
    let off = angle.atan2(now.dot(pull.up));
    let eased = |most: f32| if ease > 0.0 { most.min(off * (1.0 - (-dt / ease).exp())) } else { most };
    if held {
        p.frame.follow(pull.up, eased(FLIP * dt));
        return;
    }
    // (On foot, falling onto the ground: round by the time it's there, if
    // that's sooner.)
    let closing = -p.vel.dot(pull.up);
    let rate = match p.mode == MoveMode::Walk && closing > 0.5 {
        true => {
            let landing = (pull.height - (HALF + RADIUS)).max(0.0) / closing;
            (off / landing.max(1e-3)).clamp(RIGHTING, FLIP)
        }
        false => RIGHTING,
    };
    p.frame.follow(pull.up, eased(rate * dt));
}

/// The view held looking the way it did while the body's frame came round
/// from `was` to where it is now ([`PlayerSettings::hold_look`]), `seen`
/// being how the view was turned then: its yaw and pitch worked out again
/// in the new frame, so the line of sight stays put and only the roll about
/// it changes ([`held`]).
pub fn hold_look(p: &mut Player, was: Frame, seen: Quat) {
    if p.frame == was {
        return;
    }
    held(p.frame, &mut p.yaw, &mut p.pitch, seen);
}

/// `yaw` and `pitch` worked out again in `frame` so that the view looks
/// along the line it did when it was turned `seen`, only its roll about
/// that line changing: no further up or down than the mouse can look,
/// though (straight up or down is as near as it gets), and looking all but
/// straight up or down, facing the way the top of the view leans from it
/// (as near as can be to how it was turned).
fn held(frame: Frame, yaw: &mut f32, pitch: &mut f32, seen: Quat) {
    let sight = seen * Vec3::NEG_Z;
    let toward = if frame.flat(sight).length_squared() > 1e-4 { sight } else { seen * Vec3::Y * -frame.rise(sight).signum() };
    // (The yaw kept as near as it was, not wrapped: it's only ever been
    // turned, never wrapped, by the mouse.)
    *yaw += wrap(frame.yaw(toward) - *yaw);
    *pitch = frame.rise(sight).clamp(-1.0, 1.0).asin().clamp(-1.55, 1.55);
}

/// [`keep_upright`] for a body come out of a warp turned
/// ([`Player::righting`]): its frame brought round to the way up where it
/// is as fast as it would be (in a level world at [`RIGHTING`]; in one
/// whose masses pull, faster on the ground or about to land on it), but by
/// the way that keeps the line of sight where it is ([`right_view`]),
/// whatever the settings say: the view only rolls about it, and tips up or
/// down along it to where it'll look from upright, never swinging through
/// looking straight up or down on the way. Eased ([`Player::warp_ease`],
/// s), it comes a share of what's left each moment ([`share_in`]) and by no
/// steady rate at all: quickly at first, slowing all the way in rather than
/// stopping dead. Driving a creature (the view's that one's), the frame
/// just comes round. Upright, it's done.
fn right(p: &mut Player, world: &CollisionWorld, dt: f32) {
    let level = world.pull.level();
    let pull = if level { Pull::LEVEL } else { world.pull.at(p.pos) };
    let now = p.up();
    let off = now.cross(pull.up).length().atan2(now.dot(pull.up));
    let held = p.mode == MoveMode::Walk && (p.grounded || (p.riding && p.hover.is_some()));
    let closing = -p.vel.dot(pull.up);
    let rate = if level {
        RIGHTING
    } else if held {
        FLIP
    } else if p.mode == MoveMode::Walk && closing > 0.5 {
        let landing = (pull.height - (HALF + RADIUS)).max(0.0) / closing;
        (off / landing.max(1e-3)).clamp(RIGHTING, FLIP)
    } else {
        RIGHTING
    };
    // (Eased, it's a share of what's left each moment rather than a steady
    // rate: quick at first, though no quicker than [`FLIP`], and slowing
    // all the way in.)
    let (most, share) = if p.warp_ease > 0.0 { (FLIP * dt, share_in(p.warp_ease, dt)) } else { (rate * dt, 1.0) };
    let by = if p.puppet {
        let there = p.frame.follow(pull.up, if off <= RIGHTED { off } else { most.min(off * share) });
        there.then(|| if level { Frame::LEVEL.yaw(p.frame.facing(0.0)) } else { 0.0 })
    } else {
        right_view(&mut p.frame, &mut p.yaw, &mut p.pitch, pull.up, (most, share), level)
    };
    let Some(by) = by else { return };
    // (Its headings as they lie in the world's own axes now, in a level
    // world: the yaw's been worked out again already.)
    if level {
        p.frame = Frame::LEVEL;
        p.heading = wrap(p.heading + by);
        if let Some(g) = &mut p.glider {
            g.heading = wrap(g.heading + by);
        }
    }
    p.righting = false;
}

/// The share of the rest of the way round a view comes in `dt`, eased over
/// `ease` (s: [`PlayerSettings::turn_ease`]; about two thirds of it in that
/// long): all of it, with none.
fn share_in(ease: f32, dt: f32) -> f32 {
    if ease > 0.0 { 1.0 - (-dt / ease).exp() } else { 1.0 }
}

/// A view righting itself, eased, is there once it's this near (rad: a
/// tenth of a degree, which nobody sees it come the rest of the way by).
const RIGHTED: f32 = 2e-3;

/// A view's frame (and its `yaw` and `pitch` in it) brought round towards
/// `up`, no further than about `most.0` (radians) this time, nor than the
/// share `most.1` of the rest of the way ([`share_in`]), after a warp
/// turned it ([`righted`]), its line of sight held as it comes ([`held`]).
/// Some once it's there (in a level world, `level`, with the world's own
/// axes exactly), saying how far round headings in it turned getting there
/// (its yaw's been worked out again already: any other heading wants that
/// added); None while it's still on the way.
fn right_view(frame: &mut Frame, yaw: &mut f32, pitch: &mut f32, up: Vec3, most: (f32, f32), level: bool) -> Option<f32> {
    let (was, seen) = (*frame, frame.look(*yaw, *pitch));
    let (to, there) = righted(was, seen, up, most);
    frame.follow(to, f32::INFINITY);
    let by = there.then(|| if level { Frame::LEVEL.yaw(frame.facing(0.0)) } else { 0.0 });
    if there && level {
        *frame = Frame::LEVEL;
    }
    if *frame != was {
        held(*frame, yaw, pitch, seen);
    }
    by
}

/// The way up a view's frame (`frame`, the view turned `look` in it) is to
/// be brought round to next, righting itself after a warp: towards `up`, no
/// further than about `most.0` (radians) nor than the share `most.1` of
/// what's left (till that's next to nothing, [`RIGHTED`], and it's there),
/// by the way that keeps the line of sight as it is. The view only rolls about that line, and tips up or down
/// along it to where it'll look from upright, both a share of the way
/// there; and whether that's all the way. (So upside down it rolls over
/// about where it looks, rather than tipping over through looking straight
/// up or down; looking all but straight up or down, it doesn't roll.)
fn righted(frame: Frame, look: Quat, up: Vec3, (most, share): (f32, f32)) -> (Vec3, bool) {
    let (sight, top) = (look * Vec3::NEG_Z, look * Vec3::Y);
    // (The frame's up is the top of the view tipped that far towards its
    // line of sight: up by the pitch.)
    let pitch = frame.rise(sight).clamp(-1.0, 1.0).asin();
    let rise = up.dot(sight).clamp(-1.0, 1.0);
    let want = rise.asin().clamp(-1.55, 1.55);
    // (The top of the view as it'll be: the way up, square to the line of
    // sight.)
    let wanted = if want.abs() < 1.55 { (up - sight * rise).try_normalize().unwrap_or(top) } else { top };
    let roll = top.cross(wanted).dot(sight).atan2(top.dot(wanted));
    let left = roll.abs().max((want - pitch).abs());
    let step = |left: f32| if left <= RIGHTED { left } else { most.min(left * share) };
    if left <= step(left) {
        // (Looking all but straight up or down, upright is a degree or so
        // past where the line of sight can be held to: a view looks no
        // further up than it can. Eased, that's come by as the rest was,
        // the frame on its own and the view giving way, not in a jump now
        // the rest is done.)
        let now = frame.up();
        let off = now.angle_between(up);
        if share >= 1.0 || off <= step(off) {
            return (up, true);
        }
        return ((now + (up - now) * (step(off) / off)).normalize_or(up), false);
    }
    let k = step(left) / left;
    let (pitch, top) = (pitch + (want - pitch) * k, Quat::from_axis_angle(sight, roll * k) * top);
    (sight * pitch.sin() + top * pitch.cos(), false)
}

/// The frame `frame` stood upright with `up` up, turned about it so that
/// the heading `yaw` faces where the view (turned `look`) looks across the
/// ground there (or, looking all but straight up or down, where the top of
/// the view leans from that): where the view comes round to, righting
/// itself after a warp ([`right_view`]), and so how the body goes
/// meanwhile ([`upright`]).
fn aligned(frame: Frame, yaw: f32, look: Quat, up: Vec3) -> Frame {
    let mut f = frame;
    f.snap(up);
    let sight = look * Vec3::NEG_Z;
    let toward = if f.flat(sight).length_squared() > 1e-4 { sight } else { look * Vec3::Y * -f.rise(sight).signum() };
    let by = wrap(f.yaw(toward) - yaw);
    Frame((Quat::from_axis_angle(f.up(), by) * f.0).normalize())
}

/// The body's frame stood upright where it is now (by the shortest way
/// round, so its headings face as they do in it): what the body's going on
/// foot is reckoned in (what's ground under it and what's a wall, which way
/// it falls and jumps, what's across its ground and which way its capsule
/// stands), whichever way its own frame is still turned, coming round to
/// it ([`keep_upright`]), as it's seen. The same, on the ground; exactly
/// the body's own, in a level world. Righting itself after a warp, in any
/// world, it's stood upright already, facing where the view looks
/// ([`aligned`]: where the view's coming round to).
pub fn upright(p: &Player, world: &CollisionWorld) -> Frame {
    let mut f = p.frame;
    if p.righting {
        let up = if world.pull.level() { Vec3::Y } else { world.pull.up(p.pos) };
        if p.puppet {
            f.snap(up);
            return f;
        }
        return aligned(f, p.yaw, f.look(p.yaw, p.pitch), up);
    }
    if !world.pull.level() {
        f.snap(world.pull.up(p.pos));
    }
    f
}

/// One frame of movement in the player's current mode (a creature's body
/// too: its frame keeps up with down at once, whatever the settings say).
pub fn step(p: &mut Player, world: &mut CollisionWorld, settings: &PlayerSettings, input: MoveInput, dt: f32) {
    p.own = false;
    stepped(p, world, settings, input, 0.0, dt);
}

/// [`step`], the body's frame (the view) eased round after down as it turns
/// ([`keep_upright`]): the player's own, `ease` as the settings have it
/// ([`PlayerSettings::turn_ease`]).
///
/// Its middle going through a warp on the way (but not in noclip, which
/// goes through everything), all of it goes through ([`went_through`]) and
/// it goes on from the other end; first of all, through any that moved over
/// it since the frame before ([`Warps::swept`]). Then where its eye really
/// is is worked out again ([`find_eye`]).
///
/// [`Warps::swept`]: crate::procedural::warp::Warps::swept
pub fn step_eased(p: &mut Player, world: &mut CollisionWorld, settings: &PlayerSettings, input: MoveInput, ease: f32, dt: f32) {
    p.own = true;
    stepped(p, world, settings, input, ease, dt);
}

/// A step, the player's own body's or a creature's.
fn stepped(p: &mut Player, world: &mut CollisionWorld, settings: &PlayerSettings, input: MoveInput, ease: f32, dt: f32) {
    p.warped = None;
    if p.mode != MoveMode::Noclip
        && let Some(pass) = world.warps.swept(p.pos)
    {
        went_through(p, &pass, p.pos);
    }
    go(p, world, settings, input, ease, dt);
    find_eye(p, world);
}

/// The going of [`step_eased`].
fn go(p: &mut Player, world: &mut CollisionWorld, settings: &PlayerSettings, input: MoveInput, ease: f32, dt: f32) {
    let MoveInput { dir: input, sprint, up, down, crouch, jump, board, sling: holding } = input;
    let (righting, was, seen) = (p.righting, p.frame, p.frame.look(p.yaw, p.pitch));
    p.warp_ease = settings.warp_ease;
    keep_upright(p, world, ease, dt);
    let held = match p.mode {
        MoveMode::Fly | MoveMode::Noclip => settings.hold_look,
        MoveMode::Walk => settings.hold_look && settings.hold_look_on_foot,
    };
    // (Righting after a warp, it's held already.)
    if held && !righting && p.seat.is_none() && !p.puppet {
        hold_look(p, was, seen);
    }
    p.cylinder = settings.body == BodyShape::Cylinder;
    p.limits = Some((settings.step_height.max(0.0), ground_level(settings.max_slope)));
    p.touches.clear();
    p.aim_hold = (p.aim_hold - dt).max(0.0);
    p.dash_wait = (p.dash_wait - dt).max(0.0);
    p.landed = 0.0;
    p.swimming = false;
    // (The glider's only for walking, and not on a javelin.)
    if !settings.glider || p.mode != MoveMode::Walk || p.sling.is_some() || p.seat.is_some() {
        p.glider = None;
    }
    // (The grappling hook's rope holds on foot, swimming and flying; not in
    // noclip, on a javelin or in a seat.)
    if p.mode == MoveMode::Noclip || p.sling.is_some() || p.seat.is_some() {
        p.rope = None;
    }
    if p.sling.is_some() {
        sling(p, world, holding, dt);
        return;
    }
    // Crouching, or standing back up (if there's room overhead); not in the
    // water, nor on the board.
    // (In the water or not by where its middle is standing up: crouching
    // brings the middle down, and going by that, crouching in water just
    // too shallow to swim in set it swimming, which stood it up, out of the
    // water, to crouch again, many times a second.)
    let swimming = p.mode == MoveMode::Walk && p.pos.y + p.crouch < world.water - SUBMERGED;
    if p.mode == MoveMode::Walk {
        crouch_to(p, world, if crouch && !swimming && !p.riding { CROUCH } else { 0.0 }, dt);
    }
    // No sprinting crouched at all (held down, kept down under something
    // low, or not back up yet).
    let sprint = sprint && p.crouch <= 0.0;
    match p.mode {
        MoveMode::Walk if swimming && p.dash <= 0.0 => {
            swim(p, world, settings, input, (up, down, sprint), dt);
        }
        MoveMode::Walk => {
            // (All of it in the body's frame, stood upright where it is:
            // across its ground, and up.)
            let f = upright(p, world);
            let yaw = f.turned(p.yaw);
            let speed = settings.walk_speed * if sprint { 1.8 } else if down { STROLL } else { 1.0 };
            // (A stick part of the way: slower.)
            let mut wish = (yaw * Vec3::new(input.x, 0.0, -input.y)).clamp_length_max(1.0) * speed;
            let mut v = p.vel;
            let mut jumped = false;
            // Held up by the ground, or by the board's hover.
            let held = p.grounded || (p.riding && p.hover.is_some());
            p.can_dash |= held;
            p.coast &= !held;
            p.riding = board;
            if !board {
                (p.hover, p.hopping, p.lift) = (None, false, 0.0);
            }
            // Jumping again in mid-air: a dash, the way the setting says (no
            // sooner than the cooldown after the last one started).
            if settings.dash && jump && !held && p.can_dash && p.dash <= 0.0 && p.dash_wait <= 0.0 {
                let facing = if p.third_person { p.heading } else { p.yaw };
                let ahead = f.facing(facing);
                (p.dash, p.dash_wait) = (settings.dash_time, settings.dash_cooldown);
                p.dash_dir = settings.dash_mode.way_in(f, p.own_look() * Vec3::NEG_Z, p.yaw, ahead, input);
                (p.can_dash, p.hopping, p.coast) = (false, false, false);
            }
            if p.dash > 0.0 {
                // Straight along, gravity and all else on hold.
                p.dash = (p.dash - dt).max(0.0);
                v = p.dash_dir * settings.dash_speed;
                wish = v;
                p.hover = None;
                if !p.third_person {
                    p.heading = p.yaw;
                }
                p.turn = 0.0;
            } else if board {
                let boost = if sprint { BOOST } else { 1.0 };
                wish = wish.normalize_or_zero() * settings.board_speed * boost;
                (v, jumped) = ride(p, world, settings, f, wish, (input.normalize_or_zero().y, boost, up), dt);
            } else if p.glider.is_some() && !p.grounded {
                v = glide(p, settings, f, input, world.pull.accel(p.pos), dt);
                wish = Vec3::ZERO;
            } else {
                // Third person steers the body; first person goes where
                // it's pressed, quickly on the ground and slowly in the air.
                // Flung off a javelin, it flies on.
                let horiz = if p.coast {
                    coast(p, settings, f, wish, dt)
                } else if world.surf && !p.grounded {
                    surf(p, settings, f, wish, dt)
                } else if p.third_person {
                    steer(p, settings, f, wish, dt)
                } else {
                    p.heading = p.yaw;
                    p.turn = 0.0;
                    let rate = if p.grounded { 12.0 } else { 2.5 };
                    f.flat(v).lerp(wish, 1.0 - (-rate * dt).exp())
                };
                if p.grounded {
                    let n = p.ground_normal;
                    if up {
                        v = horiz + f.up() * (2.0 * gee() * settings.jump_height).sqrt();
                        jumped = true;
                    } else {
                        // Follow the slope, and lean into it to keep contact:
                        // the same way and pace across the ground, up or down
                        // (GROUND_Y already says how steep is too steep). At
                        // the foot of a slope, touching it and the flat
                        // before it, the one rising most the way it goes: up
                        // the slope (leaning into the flat there would slide
                        // it back off the slope's foot when walking slowly).
                        let rise_on = |n: Vec3| -n.dot(horiz) / f.rise(n);
                        let level = if world.surf { p.level().max(SURF_GROUND_Y) } else { p.level() };
                        let touched = p.contacts.iter().chain(&p.near).map(|c| c.normal);
                        let n = touched.filter(|m| f.rise(*m) > level).fold(n, |n, m| if rise_on(m) > rise_on(n) { m } else { n });
                        // (A capsule's round foot going off a ledge is on
                        // its edge, which tips further over under it as it
                        // goes: no slope to be followed down, or it would
                        // leave the ledge going down as fast as off the
                        // steepest ramp there is. Down no faster than what's
                        // really under its middle slopes: nothing, off a
                        // ledge. And there it leans straight down, not into
                        // the edge, which would hold it back from going off.)
                        // (With nothing under its middle, as what's just
                        // behind it slopes, what it's going off: off the
                        // end of a ramp, on down as fast as it came down it.)
                        let (mut rise, mut lean) = (rise_on(n), n * 2.0);
                        if rise < -0.05 && !p.cylinder && p.own {
                            let reach = p.half() + RADIUS * 2.2;
                            let back = horiz.normalize_or_zero() * (RADIUS * 1.1);
                            let mut down = |from: Vec3| world.ray(from, from - f.up() * reach).map(|hit| if f.rise(hit.normal) < 0.0 { -hit.normal } else { hit.normal });
                            let under = down(p.pos).or_else(|| down(p.pos - back));
                            let sloped = under.filter(|m| f.rise(*m) > level).map_or(0.0, |m| rise_on(m).min(0.0));
                            if sloped > rise + 0.05 {
                                (rise, lean) = (sloped, f.up() * 0.5);
                            }
                        }
                        v = horiz + f.up() * rise - lean;
                    }
                } else {
                    // Falling, as the pull where it is has it. (Against a
                    // slope too steep to stand on there's no pushing on up
                    // it: it's a wall to the keys. Not surfing, which is
                    // all on such slopes.)
                    let mut horiz = horiz;
                    if !world.surf {
                        let level = p.level();
                        for c in p.contacts.iter().filter(|c| c.body.is_none() && (0.05..level).contains(&f.rise(c.normal))) {
                            if let Some(out) = f.flat(c.normal).try_normalize() {
                                horiz -= out * horiz.dot(out).min(0.0);
                            }
                        }
                    }
                    v = capped(f, horiz + f.up() * f.rise(v) + world.pull.accel(p.pos) * dt);
                }
            }
            // On the grappling hook's rope: held to it, reeled in; pulled
            // up, off the ground; swinging on it, keeping its speed.
            if let Some(rope) = &mut p.rope
                && rope.hold(p.pos, &mut v, dt)
            {
                if f.rise(v) > 1.0 && f.rise(rope.anchor - p.pos) > 0.0 {
                    jumped = true;
                }
                p.coast |= !p.grounded || jumped;
            }
            // Standing on a moving box: ride along with it (across the
            // ground; up and down takes care of itself).
            let feet = p.pos - f.up() * (p.half() + RADIUS);
            let carry = match p.ground_body.and_then(|k| world.boxes().get(k as usize)) {
                Some(b) if p.grounded => f.flat(b.point_velocity(feet)),
                _ => Vec3::ZERO,
            };
            p.contacts.clear();
            let mut falling = -f.rise(v);
            let was = p.grounded;
            let mut moving = v + carry;
            let half = p.half();
            let went = move_body(world, p, &mut moving, dt, half, wish);
            // (Through a warp on the way: what it rode along on, how fast it
            // was falling and which way up it stands, as they are at the far
            // end.)
            let (f, carry) = match went {
                Some(m) => {
                    let f = upright(p, world);
                    falling = -f.rise(m.dir(v));
                    (f, m.dir(carry))
                }
                None => (f, carry),
            };
            v = moving - carry;
            touching(world, p, f, half);
            let mut best = Vec3::ZERO;
            let mut best_body = None;
            let mut sum = Vec3::ZERO;
            for c in &p.contacts {
                sum += c.normal;
                if f.rise(c.normal) > f.rise(best) {
                    best = c.normal;
                    // (Not a box stood on through a warp: it isn't where it
                    // seems to be, to be carried along by.)
                    best_body = c.body.filter(|_| c.through.is_none());
                }
            }
            // A single gentle slope, or several steep ones holding us up
            // together (e.g. the V-shaped floor of a tetrahedron).
            let level = if world.surf { p.level().max(SURF_GROUND_Y) } else { p.level() };
            let ground = if f.rise(best) > level {
                Some(best)
            } else {
                sum.try_normalize().filter(|s| f.rise(*s) > level)
            };
            p.grounded = ground.is_some() && !jumped;
            // (Surfing, coming down hard doesn't hurt.)
            if p.grounded && !was && !world.surf {
                p.landed = falling.max(0.0);
            }
            p.ground_normal = ground.unwrap_or(f.up());
            p.ground_body = best_body.filter(|_| p.grounded);
            p.vel = v;
            let trying = input != Vec2::ZERO || up;
            let pace = if wish == Vec3::ZERO { settings.walk_speed } else { wish.length() };
            if trying && f.flat(v).length() < 0.4 * pace {
                p.stuck_time += dt;
            } else {
                p.stuck_time = 0.0;
            }
        }
        MoveMode::Fly | MoveMode::Noclip => {
            // (Up and down along the frame's up, which comes round to
            // whatever's below as it goes.)
            let f = p.frame;
            let look = p.own_look();
            let mut wish = look * Vec3::new(input.x, 0.0, -input.y);
            if up {
                wish += f.up();
            }
            if down {
                wish -= f.up();
            }
            let noclip = p.mode == MoveMode::Noclip;
            let speed = settings.fly_speed * if sprint { 2.5 } else { 1.0 } * if noclip { 1.5 } else { 1.0 };
            let wish = wish.normalize_or_zero() * speed;
            let mut v = p.vel.lerp(wish, 1.0 - (-8.0 * dt).exp());
            // Flying on the grappling hook's rope: held to it, reeled in.
            if let Some(rope) = &mut p.rope {
                rope.hold(p.pos, &mut v, dt);
            }
            // (In noclip through warps too, as through everything.)
            let mut f = f;
            if noclip {
                p.pos += v * dt;
            } else {
                p.contacts.clear();
                if move_body(world, p, &mut v, dt, 0.0, wish).is_some() {
                    f = p.frame;
                }
            }
            p.vel = v;
            p.grounded = false;
            p.ground_body = None;
            p.stuck_time = 0.0;
            (p.riding, p.hover, p.dash, p.coast) = (false, None, 0.0, false);
            // Seen from behind, facing the way it flies (else, or aiming,
            // where the camera looks).
            let flat = f.flat(v);
            if !p.third_person {
                (p.heading, p.turn) = (p.yaw, 0.0);
            } else if flat.length() > 0.5 && !p.aiming {
                turn_towards(p, yaw_in(f, flat), PI / settings.turn_time.max(0.01), dt);
            } else {
                turn_towards(p, p.yaw, PI / settings.turn_time.max(0.01), dt);
            }
        }
    }
}

/// How far under the water's surface the body's middle is to swim, and
/// where it floats (its eyes just out).
const SUBMERGED: f32 = 0.1;
const FLOAT: f32 = 0.35;

/// In the water: swimming where it looks (and up and down as asked),
/// floating up to the surface when not going up or down, slowed by the
/// water. Jumping at the surface by a bank climbs out onto it.
fn swim(
    p: &mut Player,
    world: &mut CollisionWorld,
    settings: &PlayerSettings,
    input: Vec2,
    (up, down, sprint): (bool, bool, bool),
    dt: f32,
) {
    p.swimming = true;
    // (The water gives the dash back, as the ground does.)
    p.can_dash = true;
    (p.grounded, p.ground_body, p.hover, p.riding, p.coast, p.hopping) = (false, None, None, false, false, false);
    p.glider = None;
    let mut wish = p.own_look() * Vec3::new(input.x, 0.0, -input.y);
    if up {
        wish += Vec3::Y;
    }
    if down {
        wish -= Vec3::Y;
    }
    let mut wish = wish.normalize_or_zero() * settings.swim_speed * if sprint { 1.5 } else { 1.0 };
    let float = world.water - FLOAT;
    if !up && !down {
        wish.y += ((float - p.pos.y) * 2.0).clamp(-1.0, 1.0);
    }
    let mut v = p.vel.lerp(wish, 1.0 - (-3.0 * dt).exp());
    // At the surface, jumping hops up: well up out of it at the side (onto
    // the bank), a little in open water.
    if up && p.pos.y > float - 0.25 {
        let side = p.contacts.iter().any(|c| c.normal.y.abs() < GROUND_Y);
        let height = if side { settings.jump_height + 0.6 } else { settings.jump_height * 0.6 };
        v.y = v.y.max((2.0 * gee() * height).sqrt());
    }
    // On the grappling hook's rope: held to it and reeled in, as on land.
    if let Some(rope) = &mut p.rope {
        rope.hold(p.pos, &mut v, dt);
    }
    p.contacts.clear();
    let half = p.half();
    move_body(world, p, &mut v, dt, half, wish);
    p.vel = v;
    p.stuck_time = 0.0;
    if !p.third_person {
        (p.heading, p.turn) = (p.yaw, 0.0);
    } else if Vec2::new(v.x, v.z).length() > 0.5 {
        turn_towards(p, (-v.x).atan2(-v.z), PI / settings.turn_time.max(0.01), dt);
    }
}

/// `a` wrapped into -π..π.
pub(crate) fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

/// Turn the body towards `yaw`, no faster than `fastest` (rad/s), easing
/// into the last few degrees.
pub fn turn_towards(p: &mut Player, yaw: f32, fastest: f32, dt: f32) {
    let error = wrap(yaw - p.heading);
    p.turn = (error / 0.03).clamp(-fastest, fastest);
    if (p.turn * dt).abs() > error.abs() {
        p.turn = error / dt;
    }
    p.heading = wrap(p.heading + p.turn * dt);
}

/// Third person on foot: turn the body and say what the horizontal velocity
/// becomes, given `wish` (which way, and how fast, the player asks to go).
///
/// The body turns towards the wish at most half a turn per `turn_time`. At
/// speed its grip limits it too: it can't turn faster than `grip / speed`,
/// so the tightest circle it can run round is `turn_radius` at the normal
/// speed, and grows with the square of the speed. It runs the way it faces,
/// speeding up and braking at their set rates, slowing for sharp turns and
/// stopping to turn about. Along walls it runs along them rather than into
/// them. In the air it can turn but has little say in where it goes.
///
/// Aiming, it faces where the camera looks instead, as fast as it turns
/// about on the spot, and goes the way it's pressed, sideways or back as
/// well, at the same rates: so it can be walked about with the gun kept
/// on something.
fn steer(p: &mut Player, settings: &PlayerSettings, f: Frame, wish: Vec3, dt: f32) -> Vec3 {
    let horiz = f.flat(p.vel);
    let want = wish.length();
    let grip = settings.walk_speed.powi(2) / settings.turn_radius.max(0.05);
    // Where to face: where we're going or, standing after a shot, where the
    // camera looks; aiming, where the camera looks.
    let toward = if p.aiming {
        Some(p.yaw)
    } else if want > 0.0 {
        Some(yaw_in(f, wish))
    } else {
        (p.aim_hold > 0.0).then_some(p.yaw)
    };
    match toward {
        Some(yaw) if p.aiming => turn_towards(p, yaw, PI / settings.turn_time.max(0.01), dt),
        Some(yaw) => {
            let fastest = (PI / settings.turn_time.max(0.01)).min(grip / horiz.length().max(1e-3));
            turn_towards(p, yaw, fastest, dt);
        }
        None => p.turn = 0.0,
    }
    if !p.grounded {
        return horiz + (wish - horiz).clamp_length_max(settings.acceleration * AIR * dt);
    }
    let facing = f.facing(p.heading);
    // Slow down to turn sharply. Running, keep going round anything up to
    // about 110° (full speed within 60°); from a standstill, turn more on
    // the spot first (go within 60°, full speed within 25°).
    let left = toward.map_or(0.0, |yaw| wrap(yaw - p.heading));
    let moving = (horiz.length() / settings.walk_speed.max(0.1)).min(1.0);
    let (lo, hi) = (0.5 - 0.8 * moving, 0.9 - 0.4 * moving);
    let mut goal = if p.aiming { wish } else { facing * (want * ((left.cos() - lo) / (hi - lo)).clamp(0.0, 1.0)) };
    // Along walls rather than into them (but into cubes, to push them).
    for c in p.contacts.iter().filter(|c| c.body.is_none() && f.rise(c.normal).abs() < GROUND_Y) {
        if let Some(n) = f.flat(c.normal).try_normalize() {
            let into = goal.dot(n);
            if into < 0.0 {
                goal -= n * (into + LEAN);
            }
        }
    }
    // Speed up or brake along the way to go; sideways, grip.
    let along = goal.try_normalize().unwrap_or(facing);
    let (target, forward) = (goal.length(), horiz.dot(along));
    let side = horiz - along * forward;
    let rate = if forward < 0.0 || forward > target { settings.braking } else { settings.acceleration };
    let forward = forward + (target - forward).clamp(-rate * dt, rate * dt);
    let side = side.clamp_length_max((side.length() - grip.max(settings.braking) * dt).max(0.0));
    along * forward + side
}

/// Flung off a javelin, in the air: the horizontal velocity after `dt`. It
/// keeps going; the keys steer it a little (as hard as third person steers
/// in the air), never speeding it up beyond where it was going or the wish,
/// and never braking it. The body turns the way it flies.
fn coast(p: &mut Player, settings: &PlayerSettings, f: Frame, wish: Vec3, dt: f32) -> Vec3 {
    let flat = f.flat(p.vel);
    if !p.third_person {
        (p.heading, p.turn) = (p.yaw, 0.0);
    } else if flat.length() > 0.5 {
        turn_towards(p, yaw_in(f, flat), PI / settings.turn_time.max(0.01), dt);
    } else {
        p.turn = 0.0;
    }
    let steer = wish.normalize_or_zero() * (settings.acceleration * AIR * dt);
    (flat + steer).clamp_length_max(flat.length().max(wish.length()))
}

/// Surfing: in the air (or sliding along a ramp too steep to stand on) in
/// a surf world, the horizontal velocity after `dt`. As in the old
/// shooters, the keys add speed the way they point, quickly, but only
/// while the speed that way is under a little ([`SURF_CAP`]): so they never
/// slow it down, they turn it (strafing while turning the view), and held
/// towards a ramp they push the body into its face, which turns the push
/// up along it, holding the body up on it against gravity. The body turns
/// the way it flies.
fn surf(p: &mut Player, settings: &PlayerSettings, f: Frame, wish: Vec3, dt: f32) -> Vec3 {
    let flat = f.flat(p.vel);
    if !p.third_person {
        (p.heading, p.turn) = (p.yaw, 0.0);
    } else if flat.length() > 0.5 {
        turn_towards(p, yaw_in(f, flat), PI / settings.turn_time.max(0.01), dt);
    } else {
        p.turn = 0.0;
    }
    let Some(dir) = wish.try_normalize() else { return flat };
    let room = SURF_CAP - flat.dot(dir);
    if room <= 0.0 {
        return flat;
    }
    flat + dir * (SURF_ACCEL * settings.walk_speed * dt).min(room)
}

/// Hang gliding, off the ground: the velocity after `dt`. The wing is
/// flown as a wing is: the air going by lifts it, across the way it goes,
/// tilted with its bank, and drags it back; gravity pulls. How hard depends
/// on its angle of attack, the wing's area and how fast it goes: too slow,
/// or the nose too high, and it stalls and sinks. It turns by banking: the
/// lift tilted pulls it round. It's flown where the view looks: it banks
/// to turn that way (A and D bank it further), and sets its angle of
/// attack to fly where it's looking, looking at the horizon being its best
/// glide (W noses it down, S up). So looking down dives, and speeds it up;
/// looking up climbs, as long as the speed lasts. (Level is across the
/// ground of `f`, the body's frame upright where it is, and `gravity` is
/// the pull there.)
fn glide(p: &mut Player, settings: &PlayerSettings, f: Frame, input: Vec2, gravity: Vec3, dt: f32) -> Vec3 {
    let Some(mut g) = p.glider else { return p.vel };
    let ratio = settings.glide_ratio.max(2.0);
    let mut v = p.vel;
    if f.flat(v).length() > 1.0 {
        g.heading = yaw_in(f, v);
    }
    let most = settings.bank.to_radians();
    let bank = (wrap(p.yaw - g.heading) * 1.5 - input.x * most).clamp(-most, most);
    g.bank += (bank - g.bank).clamp(-ROLL_RATE * dt, ROLL_RATE * dt);
    let speed = v.length();
    let path = if speed > 0.5 { (f.rise(v) / speed).clamp(-1.0, 1.0).asin() } else { -FRAC_PI_2 };
    let want = p.pitch - (1.0 / ratio).atan();
    // (Short of the stall, unless asked for: looking well up, or S.)
    let most = if p.pitch > 0.5 || input.y < 0.0 { STALL + 0.12 } else { STALL * 0.95 };
    let attack = (Glider::best(ratio) + 0.45 * (want - path) - 0.12 * input.y).clamp(-0.15, most);
    g.attack += (attack - g.attack).clamp(-PITCH_RATE * dt, PITCH_RATE * dt);
    let (cl, cd) = Glider::coefficients(g.attack, ratio);
    let forward = f.facing(g.heading);
    let left = f.up().cross(forward);
    // In steps, the forces growing fast with the speed.
    let steps = 4;
    let h = dt / steps as f32;
    for _ in 0..steps {
        let speed = v.length();
        let mut accel = gravity;
        if speed > 0.3 {
            let along = v / speed;
            let up = along.cross(left).normalize_or(f.up());
            let lift = up * g.bank.cos() + up.cross(along) * g.bank.sin();
            let q = 0.5 * AIR_DENSITY * speed * speed * settings.wing_area.max(1.0);
            accel += (lift * cl - along * cd) * (q / PILOT);
        }
        v += accel * h;
    }
    v = capped(f, v);
    g.airspeed = v.length();
    p.glider = Some(g);
    if !p.third_person {
        (p.heading, p.turn) = (p.yaw, 0.0);
    } else {
        (p.heading, p.turn) = (g.heading, 0.0);
    }
    v
}

/// Riding a javelin while `held`: the hand goes along its arc, speeding up
/// (or slowing down) at the ride's rate, and the body follows through the
/// world, walls and all. It lets go when let go of, when it stalls, when the
/// body falls behind (something in the way) or when the tip gets to the end
/// of the arc; either way the body flies on at the speed it had, along the
/// arc, and keeps it through the air ([`coast`]). Carried through a warp,
/// it lets go as it goes through, and flies on out of the other end.
fn sling(p: &mut Player, world: &mut CollisionWorld, held: bool, dt: f32) {
    let Some(mut sl) = p.sling.take() else { return };
    (p.grounded, p.ground_body, p.hover, p.riding, p.dash, p.stuck_time) = (false, None, None, false, 0.0, 0.0);
    let mut arrived = false;
    let mut done = !held;
    let mut went = None;
    if held {
        sl.speed = (sl.speed + sl.accel * dt).max(0.0);
        sl.s = (sl.s + sl.speed * dt).min(sl.end());
        let target = sl.flight.at(sl.s) + sl.offset;
        if p.mode == MoveMode::Noclip {
            p.pos = target;
        } else {
            let half = if p.mode == MoveMode::Walk { p.half() } else { 0.0 };
            let pull = (target - p.pos) / dt;
            let mut v = pull;
            p.contacts.clear();
            went = move_body(world, p, &mut v, dt, half, pull);
        }
        arrived = sl.s >= sl.end() && went.is_none();
        done = arrived || went.is_some() || sl.speed <= 0.0 || p.pos.distance(target) > LAG;
    }
    let along = sl.flight.direction(sl.s);
    let along = went.map_or(along, |m| m.dir(along));
    p.vel = along * sl.speed;
    let f = upright(p, world);
    let flat = f.flat(along);
    if !p.third_person {
        p.heading = p.yaw;
    } else if flat.length() > 0.1 {
        p.heading = yaw_in(f, flat);
    }
    p.turn = 0.0;
    if done {
        p.coast = true;
        p.sling_end = Some(SlingEnd { sling: sl, arrived });
    } else {
        p.sling = Some(sl);
    }
}

/// On the surfboard: the velocity after `dt` (and whether it jumped), given
/// `wish` (which way, and how fast, the player asks to go), how much of the
/// input is forwards, how much `boost` Shift gives and whether it's to jump
/// (all in `f`, the body's frame upright where it is).
///
/// It glides, slowing by a little friction, and thrusts where it's pressed
/// up to the wished speed, but never brakes what's beyond it (from a dash or
/// down a slope). Under it the hover pushes it away from the ground like a
/// spring, along the ground's normal: so it holds the board at its height,
/// takes the bumps, and slides down slopes. Looking up or down (beyond
/// about 10°, full at 40°) while going forwards pushes it up or down too, by
/// less than gravity, so it can only move so far from its height. In third
/// person the board turns towards where it's pressed, in the turn time; it
/// doesn't have to be going that way.
fn ride(
    p: &mut Player,
    world: &mut CollisionWorld,
    settings: &PlayerSettings,
    f: Frame,
    wish: Vec3,
    (forward, boost, up): (f32, f32, bool),
    dt: f32,
) -> (Vec3, bool) {
    if p.third_person {
        let toward = match wish != Vec3::ZERO {
            true => Some(yaw_in(f, wish)),
            false => (p.aim_hold > 0.0).then_some(p.yaw),
        };
        match toward {
            Some(yaw) => turn_towards(p, yaw, PI / settings.turn_time.max(0.01), dt),
            None => p.turn = 0.0,
        }
    } else {
        (p.heading, p.turn) = (p.yaw, 0.0);
    }
    let mut flat = f.flat(p.vel);
    flat = flat.clamp_length_max((flat.length() - settings.board_friction * dt).max(0.0));
    if let Some(dir) = wish.try_normalize() {
        let target = dir * flat.dot(dir).max(wish.length());
        flat += (target - flat).clamp_length_max(settings.board_thrust * boost * dt);
    }
    let mut v = flat + f.up() * f.rise(p.vel);
    // Lift, coming on and off over a moment (all at once, it would throw
    // the board out of the hover's reach).
    let tilt = ((p.pitch.abs() - 0.2) / 0.5).clamp(0.0, 1.0).copysign(p.pitch);
    let lift = settings.board_lift.clamp(0.0, 0.95) * gee() * tilt * forward;
    p.lift += (lift - p.lift) * (1.0 - (-LIFT_RATE * dt).exp());
    let mut accel = f.up() * p.lift + world.pull.accel(p.pos);
    // The spring holds it at its height, and runs out where it has pushed
    // just as hard as gravity pulls.
    let k = (TAU * settings.hover_bounce.max(0.05)).powi(2);
    let reach = settings.hover_height.max(0.0) + gee() / k;
    if p.hopping && f.rise(v) <= 0.0 {
        p.hopping = false;
    }
    p.hover = None;
    let mut jumped = false;
    if !p.hopping
        && let Some(under) = under_board(world, p.pos, f, p.heading, reach)
    {
        if up {
            v = with_rise(f, v, f.rise(v).max(0.0) + (2.0 * gee() * settings.jump_height).sqrt());
            (p.hopping, jumped) = (true, true);
        } else {
            p.hover = Some(under.gap);
            let n = under.normal;
            let into = v.dot(n);
            let damping = if into < 0.0 { HOVER_SQUASH } else { HOVER_DAMPING };
            let push = k * (reach - under.gap.max(0.0)) - 2.0 * damping * k.sqrt() * into;
            accel += n * push.max(0.0);
            // A cube under the board feels the weight, as if stood on.
            if let Some(body) = under.body {
                p.touches.push(Touch { body, point: under.point, normal: n, speed: 0.0, through: None });
            }
        }
    }
    v += accel * dt;
    (capped(f, v), jumped)
}

/// The ground the board floats over.
struct Under {
    /// From the bottom of the body (where the board is) down to it.
    gap: f32,
    /// Facing up.
    normal: Vec3,
    /// Which cube it is, if one, and where.
    body: Option<u32>,
    point: Vec3,
}

/// The nearest ground under the board within `reach` of it (looking down
/// from around the body, whose frame is `f`, facing `heading` in it); not
/// walls or slopes too steep to stand on.
fn under_board(world: &mut CollisionWorld, pos: Vec3, f: Frame, heading: f32, reach: f32) -> Option<Under> {
    let turn = f.turned(heading);
    let length = HALF + RADIUS + reach;
    let mut best: Option<Under> = None;
    for at in HOVER_RAYS {
        let from = pos + turn * Vec3::new(at.x, 0.0, at.y);
        let to = from - f.up() * length;
        let Some(hit) = world.ray(from, to) else { continue };
        // 2D floors are two-faced: the side seen from above.
        let normal = if f.rise(hit.normal) < 0.0 { -hit.normal } else { hit.normal };
        let gap = hit.t * length - (HALF + RADIUS);
        if f.rise(normal) > GROUND_Y && best.as_ref().is_none_or(|b| gap < b.gap) {
            best = Some(Under { gap, normal, body: hit.body, point: from.lerp(to, hit.t) });
        }
    }
    best
}

/// Move with collisions in sub-steps no longer than half the radius, sliding
/// along whatever we hit. Moving boxes count by how they move: one going
/// away can be kept up with, one coming at us shoves us. Boxes get told how
/// hard we press on them (`wish` is where we're trying to go). Its middle
/// going through a warp on the way, it goes on from the far end
/// ([`crossed`]): the warps' maps, composed, if it went through any. Part
/// of it through a warp, what that part meets at the far end stops it as
/// anything this side would ([`depenetrate_along`]), and is pushed on as
/// it's pressed, where it is; pushed back over a warp's end out of
/// something, it's gone back through it ([`pushed_through`]).
fn move_body(world: &mut CollisionWorld, p: &mut Player, vel: &mut Vec3, dt: f32, half: f32, wish: Vec3) -> Option<Map> {
    let steps = ((vel.length() * dt / (RADIUS * 0.5)).ceil() as usize).clamp(1, 32);
    let h = dt / steps as f32;
    let cylinder = p.cylinder && half > 0.0;
    // (Standing along the way up where it is.)
    let mut f = upright(p, world);
    let mut up = f.up();
    let (mut wish, mut went): (Vec3, Option<Map>) = (wish, None);
    for _ in 0..steps {
        let from = p.pos;
        p.pos += *vel * h;
        // (Looked at on the move itself, before it's pushed out of anything:
        // gone into one flat on a wall, the wall behind would push it back
        // out of the wall's far side before it ever crossed.)
        if let Some(m) = crossed(world, p, from, vel, half) {
            (wish, went) = (m.dir(wish), Some(went.map_or(m, |w| w.then(m))));
            f = upright(p, world);
            up = f.up();
        }
        let mut first = p.contacts.len();
        let moved = p.pos;
        if cylinder {
            depenetrate_cylinder_along(world, &mut p.scratch, &mut p.pos, up, half, RADIUS, &mut p.contacts);
        } else {
            depenetrate_along(world, &mut p.scratch, &mut p.pos, up, half, RADIUS, &mut p.contacts);
        }
        if !world.warps.is_empty()
            && let Some(m) = pushed_through(world, p, moved, first, vel)
        {
            (wish, went) = (m.dir(wish), Some(went.map_or(m, |w| w.then(m))));
            f = upright(p, world);
            up = f.up();
            first = 0;
        }
        // (Up onto a low edge, it keeps going: through a warp, should that
        // lift it into one. Either shape steps up onto what's a little
        // higher through a warp: see [`step_up`].)
        let lifted = p.pos;
        let through = !world.warps.is_empty() && p.contacts[first..].iter().any(|c| c.through.is_some());
        let mut stepped = (cylinder || through) && step_up(world, p, f, half, first, cylinder);
        if stepped && let Some(m) = crossed(world, p, lifted, vel, half) {
            (wish, went) = (m.dir(wish), Some(went.map_or(m, |w| w.then(m))));
            f = upright(p, world);
            up = f.up();
            (first, stepped) = (p.contacts.len(), false);
        }
        for c in &p.contacts[first..] {
            let n = c.normal;
            // How fast the surface comes our way (one met through a warp, as
            // it goes where it is: its way the same to it as `n` is to us).
            let surface = c.body.and_then(|k| world.boxes().get(k as usize)).map_or(0.0, |b| match c.through {
                None => b.point_velocity(c.point).dot(n),
                Some(m) => b.point_velocity(m.point(c.point)).dot(m.dir(n)),
            });
            let vn = vel.dot(n);
            if vn < surface && !(stepped && f.rise(n).abs() < p.level()) {
                if let Some(body) = c.body {
                    p.touches.push(Touch { body, point: c.point, normal: n, speed: (-vn).max(-wish.dot(n)), through: c.through });
                }
                *vel += n * (surface - vn);
            }
        }
    }
    went
}

/// The body's middle moved from `from` to where it is now: if that took it
/// through an open warp's end, it's put out of the other end
/// ([`went_through`]), `vel` going as it would go there; and that warp's
/// map. Unless, put there, it would be pushed straight back out over the far
/// end by what's in front of it ([`blocked`]: a crate stood in the opening):
/// then there's no way through for it just now, and it's stopped a hair
/// short of the end, where what's at the far end is met through it as a
/// wall would be ([`depenetrate_along`]), as in a doorway.
fn crossed(world: &mut CollisionWorld, p: &mut Player, from: Vec3, vel: &mut Vec3, half: f32) -> Option<Map> {
    // (Not in noclip, which goes through everything.)
    let pass = world.warps.pass(from, p.pos).filter(|_| p.mode != MoveMode::Noclip)?;
    if blocked(world, p, &pass, half) {
        p.pos = pass.short();
        return None;
    }
    *vel = pass.vel(*vel);
    Some(went_through(p, &pass, p.pos))
}

/// Whether the body (as tall as `half` says), its middle gone through
/// `pass` to where it is now, would be pushed straight back out over the
/// far end's plane, put where it comes out (stood upright there): pushed
/// out of what's in front of the far end, it would go back through, or
/// (one way) be left behind the far end. Or pushed on out of it further
/// than it's wide: it would have come out inside something, and out of
/// that the far side (the ground a far end lying face down faces into:
/// under the world).
fn blocked(world: &mut CollisionWorld, p: &mut Player, pass: &Passage, half: f32) -> bool {
    let at = pass.landed(p.pos);
    let up = if world.pull.level() { Vec3::Y } else { world.pull.up(at) };
    let (mut there, mut met) = (at, Vec::new());
    if p.cylinder && half > 0.0 {
        depenetrate_cylinder_along(world, &mut p.scratch, &mut there, up, half, RADIUS, &mut met);
    } else {
        depenetrate_along(world, &mut p.scratch, &mut there, up, half, RADIUS, &mut met);
    }
    let side = if pass.front { 1.0 } else { -1.0 };
    let (out, now) = (pass.exit().front(at) * side, pass.exit().front(there) * side);
    now <= 0.0 || now - out > RADIUS
}

/// The body's middle pushed out of something (from `moved`, where it had
/// got to) over an open warp's end, inside it: that's going through it as
/// any other way would be (back to where it came from, say, out of a crate
/// at the far end, or as a box shoves it), and the warp's map. What it was
/// pushed out of in that push (its contacts from `first` on) is through
/// the end from where it is now, and stays met, so it isn't let go
/// straight back in: the rest of what it met is let go of
/// ([`went_through`]).
fn pushed_through(world: &mut CollisionWorld, p: &mut Player, moved: Vec3, first: usize, vel: &mut Vec3) -> Option<Map> {
    let pass = world.warps.pass(moved, p.pos).filter(|_| p.mode != MoveMode::Noclip)?;
    let met = p.contacts[first..].to_vec();
    *vel = pass.vel(*vel);
    let m = went_through(p, &pass, p.pos);
    let back = m.inverse();
    p.contacts.extend(met.into_iter().map(|c| Contact {
        normal: m.dir(c.normal),
        point: m.point(c.point),
        through: Some(c.through.map_or(back, |t| back.then(t))),
        ..c
    }));
    Some(m)
}

/// The body through a warp ([`Passage`]), its middle having gone on to `to`
/// past the end's plane: put where `to` is out of the other end (a hair out
/// of it), and all it keeps in the world's axes taken through with it
/// (rule: what's remembered goes through too). Its velocity goes as the
/// passage says (with the ends' own motion), its frame turned as the warp
/// turns things (its yaw, pitch and heading are angles in that, and so stay
/// as they are: the view looks out of the other end the matching way),
/// coming round again to stand upright ([`Player::righting`]); and so its
/// dash's way, what it last stood on (it's off its feet now), the rope's
/// far end, the last blow. A javelin ridden is let go of, as letting go
/// does: it flies on. Its eye's worked out again once it's moved
/// ([`find_eye`]). [`Player::warped`] has the map added. The map.
fn went_through(p: &mut Player, pass: &Passage, to: Vec3) -> Map {
    let map = pass.map;
    p.pos = pass.landed(to);
    p.vel = pass.vel(p.vel);
    p.frame = pass.frame(p.frame);
    p.righting = true;
    p.dash_dir = map.dir(p.dash_dir);
    p.ground_normal = map.dir(p.ground_normal);
    (p.grounded, p.ground_body) = (false, None);
    // (What it met on the way here is the other side's: what's met at the
    // far end is found there.)
    p.contacts.clear();
    p.near.clear();
    p.through = None;
    if let Some(sling) = p.sling.take() {
        p.sling_end = Some(SlingEnd { sling, arrived: false });
        p.coast = true;
    }
    if let Some(rope) = &mut p.rope {
        rope.through(pass);
    }
    if let Some(blow) = &mut p.blow {
        blow.push = match blow.push {
            crate::ragdoll::Push::At { at, dv } => crate::ragdoll::Push::At { at: map.point(at), dv: map.dir(dv) },
            crate::ragdoll::Push::Blast { at, radius, speed } => crate::ragdoll::Push::Blast { at: map.point(at), radius, speed },
        };
        blow.added = map.dir(blow.added);
    }
    p.warped = Some(p.warped.map_or(map, |w| w.then(map)));
    map
}

/// Where the body's eye really is ([`Player::through`]), worked out once
/// it's moved: if the straight line from its middle to where its eye would
/// be goes into an open warp's end, through that warp (so that, falling
/// feet first into one, the view goes on down through it seamlessly after
/// the middle's gone through, looking out of the far end only once the eye
/// gets there). If it was through one, and is still on the other side of
/// that end's plane from the middle (coming round after a warp turned it,
/// the eye swings round the middle, and may leave the end's rectangle
/// sideways before it's back on the body's side), still through it, as the
/// end is now. Else nowhere but where it is.
pub fn find_eye(p: &mut Player, world: &CollisionWorld) {
    if world.warps.is_empty() {
        p.through = None;
        return;
    }
    let (middle, eye) = (p.pos, p.own_eye());
    if let Some(pass) = world.warps.pass(middle, eye) {
        p.through = Some(Across { gate: pass.gate, end: pass.entrance().id, map: pass.map });
        return;
    }
    let warps = &world.warps;
    p.through = p.through.and_then(|a| {
        let i = if warps.gate(a.gate).is_some_and(|g| g.id == a.end) { a.gate } else { warps.find(a.end)? };
        let g = warps.gate(i)?;
        (warps.open(i) && g.front(middle) * g.front(eye) < 0.0).then(|| Across { gate: i, end: a.end, map: warps.map(i) })
    });
}

/// What the body's within a hair of as it stands, on foot (with its frame
/// upright where it is, `f`), as well as what it's pushed out of
/// ([`Player::near`]): its feet in a corner (where a beam meets what it
/// stands on, both ground at once there as up turns between them) are
/// pushed out of one, but are on both, and which is underfoot next is
/// whichever rises most the way they go. (Only where up isn't the same
/// everywhere: a level world's corners are as they always were.)
fn touching(world: &mut CollisionWorld, p: &mut Player, f: Frame, half: f32) {
    p.near.clear();
    if f.level() {
        return;
    }
    let mut at = p.pos;
    if p.cylinder {
        depenetrate_cylinder_along(world, &mut p.scratch, &mut at, f.up(), half, RADIUS + 0.03, &mut p.near);
    } else {
        depenetrate_along(world, &mut p.scratch, &mut at, f.up(), half, RADIUS + 0.03, &mut p.near);
    }
}

/// Crouch down towards `want` (m: see [`CROUCH`]), or stand back up
/// towards it, a little at a time: the feet staying put, the middle and the
/// top coming down (or up). Standing up only as far as there's room
/// overhead.
fn crouch_to(p: &mut Player, world: &mut CollisionWorld, want: f32, dt: f32) {
    let f = upright(p, world);
    let up = f.up();
    let step = CROUCH / CROUCH_TIME * dt;
    let mut to = p.crouch + (want - p.crouch).clamp(-step, step);
    if to < p.crouch {
        // Up: the top rises twice as far as the middle; is it clear?
        let top = p.pos + up * (p.half() + RADIUS - 0.05);
        let rise = 2.0 * (p.crouch - to) + 0.06;
        let clear = [Vec2::ZERO, Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].into_iter().all(|o| {
            let from = top + f.out(Vec3::new(o.x, 0.0, o.y)) * (RADIUS * 0.7);
            world.ray(from, from + up * rise).is_none()
        });
        if !clear {
            to = p.crouch;
        }
    }
    let from = p.pos;
    p.pos -= up * (to - p.crouch);
    p.crouch = to;
    // (Its middle moved, if only a little: through a warp, if that took it
    // through one.)
    if let Some(pass) = world.warps.pass(from, p.pos) {
        went_through(p, &pass, p.pos);
    }
}

/// Just on foot, the eye where it was in the air: if that leaves the feet
/// under the ground below it, stood on the ground instead (crouched under
/// anything over it too low to stand under), not sunk into it. False, and
/// left as it was: no room there even crouched. (Heights here are along
/// the body's own up.)
fn find_feet(p: &mut Player, world: &mut CollisionWorld) -> bool {
    let f = upright(p, world);
    let eye = p.pos + f.up() * (EYE - p.crouch);
    let feet = f.rise(p.pos) - p.half() - RADIUS;
    let Some((t, normal)) = world.raycast(eye, with_rise(f, eye, feet)) else { return true };
    if f.rise(normal) < 0.3 {
        return true;
    }
    let ground = f.rise(eye) + (feet - f.rise(eye)) * t;
    // Standing there: as tall as the body (less how far it's crouched
    // already), a little off the ground; is there room over it? (Up from
    // the eye, which is in the open, and round about it.)
    let pos = ground + p.half() + RADIUS + 0.02;
    let top = pos + p.half() + RADIUS;
    let mut room = top + 0.02;
    for o in [Vec2::ZERO, Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        let from = eye + f.out(Vec3::new(o.x, 0.0, o.y)) * (RADIUS * 0.7);
        if let Some((t, _)) = world.raycast(from, with_rise(f, from, top + 0.02)) {
            room = room.min(f.rise(from) + (top + 0.02 - f.rise(from)) * t);
        }
    }
    // (Crouched, the top comes down twice as far as the middle.)
    let crouch = ((top + 0.02 - room) * 0.5).max(0.0);
    if p.crouch + crouch > CROUCH {
        return false;
    }
    let from = p.pos;
    p.pos = with_rise(f, p.pos, pos - crouch);
    p.crouch += crouch;
    // (Moved onto its feet through a warp, should that have taken it
    // through one.)
    if let Some(pass) = world.warps.pass(from, p.pos) {
        went_through(p, &pass, p.pos);
    }
    true
}

/// Moved at `vel` for `dt` by something else (the gravity gun's hold):
/// through nothing, sliding along what it meets; not walking, not falling
/// (its frame still kept upright where it's taken). Through warps as a step
/// goes through them ([`step_eased`]).
pub fn carry(p: &mut Player, world: &mut CollisionWorld, vel: Vec3, dt: f32) {
    p.warped = None;
    let mut v = vel;
    if p.mode != MoveMode::Noclip
        && let Some(pass) = world.warps.swept(p.pos)
    {
        went_through(p, &pass, p.pos);
        v = pass.vel(v);
    }
    keep_upright(p, world, 0.0, dt);
    let half = if p.mode == MoveMode::Walk { p.half() } else { 0.0 };
    p.contacts.clear();
    p.touches.clear();
    let wish = v;
    move_body(world, p, &mut v, dt, half, wish);
    p.vel = v;
    (p.grounded, p.ground_body, p.coast, p.dash, p.stuck_time) = (false, None, false, 0.0, 0.0);
    find_eye(p, world);
}

/// Pulled `by` by a joint holding it ([`crate::props`]: its step, after the
/// body's own), and sped up `dv` as it was pulled: moved through nothing,
/// sliding along what it meets, and off its feet if that's enough (as
/// [`Player::launch`] has it). What it met on the way isn't kept: the next
/// step finds what it's against. Pulled through a warp, it goes through as
/// a step would, and the warp's added to [`Player::warped`] (the step's
/// already looked for any that moved over it).
pub fn pulled(p: &mut Player, world: &mut CollisionWorld, by: Vec3, dv: Vec3, dt: f32) {
    let mut dv = dv;
    if by.length_squared() > 1e-10 && dt > 0.0 {
        let half = if p.mode == MoveMode::Walk { p.half() } else { 0.0 };
        let (contacts, touches) = (p.contacts.len(), p.touches.len());
        let mut v = by / dt;
        if let Some(m) = move_body(world, p, &mut v, dt, half, Vec3::ZERO) {
            dv = m.dir(dv);
        }
        p.contacts.truncate(contacts);
        p.touches.truncate(touches);
        find_eye(p, world);
    }
    p.launch(dv);
}

/// The most (m) the body's lifted onto the far side's ground, seen through a
/// warp, when it walks into the edge of it there ([`step_up`]): as far as
/// the two ends of a pair are often apart against their floors (put up on
/// uneven ground), so a far floor a little higher than this side's is a
/// step, not a wall.
const STEP_THROUGH: f32 = 0.5;

/// A cylinder's flat bottom catches on the edge of a kerb or a crate that a
/// capsule's round one rides over: walked into one (of the contacts from
/// `first` on) no higher than [`STEP_UP`], with ground to stand on on top
/// and room overhead, it's lifted onto it. Either shape (`cylinder` or not)
/// is lifted so onto the edge of the world's own ground at the far end of a
/// warp it's part-way through, up to [`STEP_THROUGH`]. Whether it was.
fn step_up(world: &mut CollisionWorld, p: &mut Player, f: Frame, half: f32, first: usize, cylinder: bool) -> bool {
    // (Heights along the way up in `f`, the body's frame upright where it is.)
    let up = f.up();
    let bottom = f.rise(p.pos) - (half + RADIUS);
    let (mut lift, mut over): (f32, bool) = (0.0, false);
    for c in &p.contacts[first..] {
        let most = match (c.through, c.body) {
            (Some(_), None) => STEP_THROUGH,
            _ if cylinder => p.step_most(),
            _ => continue,
        };
        if f.rise(c.normal).abs() >= p.level() || f.rise(c.point) - bottom > most {
            continue;
        }
        // Down onto the top, just past the edge (where it really is, if
        // it's through a warp).
        let into = -f.flat(c.normal).normalize_or_zero();
        let probe = with_rise(f, c.point, bottom + most + 0.05) + into * 0.05;
        let reach = most + 0.1;
        let hit = match c.through {
            None => world.ray(probe, probe - up * reach).map(|hit| (hit.t, hit.normal)),
            Some(m) => world.ray(m.point(probe), m.point(probe - up * reach)).map(|hit| (hit.t, m.inverse().dir(hit.normal))),
        };
        if let Some((t, _)) = hit.filter(|(_, n)| f.rise(*n) > p.level()) {
            let this = f.rise(probe) - t * reach - bottom;
            (lift, over) = (lift.max(this), over || this > most);
        }
    }
    let head = p.pos + up * (half + RADIUS);
    if lift < 0.02 || over || !world.clear(head, head + up * (lift + 0.05)) {
        return false;
    }
    p.pos += up * (lift + 0.005);
    true
}

/// The camera, where [`view`] puts it.
pub(crate) fn update_camera(
    time: Res<Time>,
    settings: Res<PlayerSettings>,
    mut player: ResMut<Player>,
    mut world: ResMut<CollisionWorld>,
    mut cameras: Query<&mut Transform, With<MainCamera>>,
) {
    if let Some(free) = player.free {
        for mut t in &mut cameras {
            (t.translation, t.rotation) = (free.pos, free.look());
        }
        return;
    }
    if let Some((at, turned)) = player.cutscene {
        // (The body's own view is kept up meanwhile, to come back to.)
        view(&mut player, &mut world, &settings, time.delta_secs());
        for mut t in &mut cameras {
            (t.translation, t.rotation) = (at, turned);
        }
        return;
    }
    // (In a vehicle, the view is placed once it has moved:
    // [`crate::vehicles`], then [`seat_view`].)
    if player.seat.is_some() {
        return;
    }
    let at = view(&mut player, &mut world, &settings, time.delta_secs());
    // Gliding, the view leans a little with the wing's bank.
    let lean = match player.glider {
        Some(g) if player.gliding() && !player.third_person => Quat::from_rotation_z(g.bank * 0.3),
        _ => Quat::IDENTITY,
    };
    let look = turned(player.camera_through, player.own_look());
    for mut t in &mut cameras {
        t.translation = at;
        t.rotation = look * lean;
    }
}

/// Where the camera goes: at the eye, or in third person behind the pivot
/// (over the head, or the seat's), pulled in at once when something comes
/// between and easing back out after. On foot the pivot's off to the side
/// as far as [`shoulder`] says (short of a wall that way), and aiming the
/// camera comes in towards it, to the aiming distance.
///
/// With warps about, each where it really is: the eye where [`find_eye`]
/// has it (worked out again here, for a body lying limp), and on from it
/// the way over the head, to the side and back to the camera followed
/// through whatever warps that goes into, every ray along it too
/// ([`meets`]); so, stepping into one, the camera stays behind on the near
/// side and the body's seen through the warp from there, and at the far
/// end it keeps out of walls. (How the warps between turned the pivot and
/// the camera is kept: [`Player::pivot_through`].) In a vehicle, what
/// decides which side it's on is the vehicle's, and that's seen to after:
/// [`seat_view`].
pub fn view(p: &mut Player, world: &mut CollisionWorld, settings: &PlayerSettings, dt: f32) -> Vec3 {
    let own = p.own_look();
    let ease = 1.0 - (-4.0 * dt).exp();
    if !p.behind() || p.seat.is_some() {
        p.side = 0.0;
    }
    (p.pivot_through, p.camera_through) = (None, None);
    if let Some(seat) = p.seat {
        // In a vehicle: from the seat, or following behind.
        let look = own;
        if p.third_person {
            p.pivot = seat.pivot;
            let room = boom(world, seat.pivot, look, seat.distance);
            p.boom = if room < p.boom { room } else { p.boom + (room - p.boom) * ease };
            seat.pivot + look * Vec3::Z * p.boom
        } else {
            (p.pivot, p.boom) = (seat.eye, 0.0);
            seat.eye
        }
    } else if p.behind() {
        find_eye(p, world);
        let (eye, mut map) = (p.eye(), p.through.map(|a| a.map));
        // Over the head (along its own up), unless something's in the way.
        let (reach, above) = (PIVOT + 0.15, moved(map, p.up()));
        let up = meets(world, eye, eye + above * reach).map_or(PIVOT, |t| (t * reach - 0.15).max(0.0));
        let over;
        (over, map) = along(world, eye, eye + above * up, map);
        // Off to the side (in third person: not lying limp, seen from
        // behind), coming round to where it's wanted, but pulled in at once
        // short of a wall that way.
        let aimed = p.aimed();
        let want = if p.third_person { shoulder(settings, aimed) } else { 0.0 };
        let mut side = p.side + (want - p.side) * (1.0 - (-14.0 * dt).exp());
        let look = turned(map, own);
        if side != 0.0 {
            const GAP: f32 = 0.2;
            let reach = side.abs() + GAP;
            if let Some(t) = meets(world, over, over + look * Vec3::X * (side.signum() * reach)) {
                side = side.signum() * side.abs().min((t * reach - GAP).max(0.0));
            }
        }
        p.side = side;
        (p.pivot, map) = along(world, over, over + look * Vec3::X * side, map);
        p.pivot_through = map;
        // (The boom's how far back there's room for, eased out as ever;
        // aiming, the camera's no further back than the aiming distance.)
        let look = turned(map, own);
        let room = boom(world, p.pivot, look, settings.camera_distance);
        p.boom = if room < p.boom { room } else { p.boom + (room - p.boom) * ease };
        let near = if p.third_person { settings.aim_distance.min(settings.camera_distance) } else { settings.camera_distance };
        let back = p.boom.min(settings.camera_distance + (near - settings.camera_distance) * aimed);
        let at;
        (at, p.camera_through) = along(world, p.pivot, p.pivot + look * Vec3::Z * back, map);
        at
    } else {
        find_eye(p, world);
        let eye = p.eye();
        p.pivot = eye;
        p.boom = 0.0;
        p.pivot_through = p.through.map(|a| a.map);
        p.camera_through = p.pivot_through;
        eye
    }
}

/// How far behind `pivot` (looking along `look`) the camera can be, up to
/// `want`, keeping walls and cubes off the lens: rays back from the pivot
/// along the middle and the corners of the view (followed through warps:
/// [`meets`]).
pub fn boom(world: &mut CollisionWorld, pivot: Vec3, look: Quat, want: f32) -> f32 {
    const SIDE: f32 = 0.12;
    const GAP: f32 = 0.15;
    let back = look * Vec3::Z;
    let reach = want + GAP;
    let mut room = want;
    for (x, y) in [(0.0, 0.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        let from = pivot + look * Vec3::new(x * SIDE, y * SIDE, 0.0);
        if let Some(t) = meets(world, from, from + back * reach) {
            room = room.min(t * reach - GAP);
        }
    }
    room.max(0.05)
}

/// What the straight line from `from` to `to` meets first, followed on
/// through the warps it goes into ([`CollisionWorld::ray_through`]), and
/// how far along the whole of it (0 to 1): exactly as [`CollisionWorld::ray`]
/// has it, with no warp in the way.
pub fn meets(world: &mut CollisionWorld, from: Vec3, to: Vec3) -> Option<f32> {
    let through = world.ray_through(from, to);
    let hit = through.hit?;
    if through.legs.len() == 1 {
        return Some(hit.t);
    }
    Some((through.leg.before + hit.t * through.leg.length()) / from.distance(to).max(1e-6))
}

/// Where the straight line from `from` to `to` really ends, followed on
/// through the warps it goes into ([`crate::procedural::warp::Warps::legs`]),
/// and the map from the space it started in to there's, after `map` (the
/// map to `from`'s, if that's through warps already): `to` and `map` as
/// they are, with no warp in the way. (A line through more in a row than
/// are followed ends at the next.)
pub fn along(world: &CollisionWorld, from: Vec3, to: Vec3, map: Option<Map>) -> (Vec3, Option<Map>) {
    let legs = world.warps.legs(from, to);
    if legs.len() == 1 {
        return (to, map);
    }
    let last = legs.last();
    (last.to, Some(map.map_or(last.map, |m| m.then(last.map))))
}

/// `q` turned by `map`, if there's one (as it is, exactly, if not).
fn turned(map: Option<Map>, q: Quat) -> Quat {
    map.map_or(q, |m| m.rot(q))
}

/// The direction `v` turned by `map`, if there's one.
fn moved(map: Option<Map>, v: Vec3) -> Vec3 {
    map.map_or(v, |m| m.dir(v))
}

/// The cameras' places are all set once this is done (the player's, a
/// creature's being driven, a vehicle's): what reads the camera's place, or
/// draws from it, goes after it.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ViewSet;

/// In a vehicle, with warps about, the view as it really is:
/// [`crate::vehicles`] puts the camera (and the eye) where the seat has it,
/// as if there were no warps; here the line from the vehicle's middle (its
/// body's centre of mass, which decides which side of a warp it's on) to
/// the eye, or in third person to the point the camera turns about and on
/// back to the camera, is followed through the warps it goes into, and the
/// camera, the eye and the crosshair's line are put where that has them
/// (the camera pulled in, at once, short of what's in the way there).
pub(crate) fn seat_view(
    driving: Res<crate::vehicles::Driving>,
    rides: Query<&crate::vehicles::Ride>,
    props: Res<crate::props::Props>,
    mut player: ResMut<Player>,
    mut world: ResMut<CollisionWorld>,
    mut cameras: Query<&mut Transform, With<MainCamera>>,
) {
    let p = &mut *player;
    let Some(seat) = p.seat else { return };
    if world.warps.is_empty() {
        p.through = None;
        return;
    }
    let body = driving.vehicle.and_then(|e| rides.get(e).ok()).and_then(|r| r.v.body);
    let Some(middle) = body.and_then(|b| props.physics.world.bodies.get(b)).map(|b| b.center_of_mass()) else {
        p.through = None;
        return;
    };
    let own = p.own_look();
    let (eye, map) = along(&world, middle, seat.eye, None);
    let gate = map.and(world.warps.legs(middle, seat.eye).first().gate);
    p.through = map.zip(gate).map(|(map, i)| Across { gate: i, end: world.warps.gate(i).map_or(0, |g| g.id), map });
    let (at, look) = if p.third_person {
        let (pivot, map) = along(&world, middle, seat.pivot, None);
        let look = turned(map, own);
        let room = boom(&mut world, pivot, look, seat.distance);
        p.boom = p.boom.min(room);
        let (at, camera) = along(&world, pivot, pivot + look * Vec3::Z * p.boom, map);
        (p.pivot, p.pivot_through, p.camera_through) = (pivot, map, camera);
        (at, turned(camera, own))
    } else {
        (p.pivot, p.pivot_through, p.camera_through) = (eye, map, map);
        (eye, turned(map, own))
    };
    for mut t in cameras.iter_mut().filter(|_| p.free.is_none()) {
        (t.translation, t.rotation) = (at, look);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::{BuildParams, build};
    use crate::collision::{Form, Obb};
    use crate::geometry::{Dim, GenParams, Honeycomb, Orientation, Tiling, generate};
    use crate::maze::{Algorithm, Maze};
    use crate::procedural::{self, CityLayout, CitySettings, IslandLayout, IslandSettings, Kind, MegaSettings, PathStyle, ProcSettings};

    const DT: f32 = 1.0 / 60.0;
    const SPEED: f32 = 5.0;
    const SHRINK: f32 = 0.82;
    const WALL: f32 = 3.0;
    const TILINGS: [Tiling; 4] = [Tiling::Square, Tiling::Hexagonal, Tiling::SnubSquare, Tiling::TruncatedTrihexagonal];

    /// An open-topped 2D maze and its collision world.
    fn maze_2d(tiling: Tiling) -> (Maze, CollisionWorld) {
        let params = GenParams {
            dim: Dim::Two,
            tiling,
            honeycomb: Honeycomb::default(),
            orientation: Orientation::Upright,
            size: [6, 1, 6],
            cell_size: 4.0,
        };
        let maze = Maze::generate(generate(&params), Algorithm::Backtracker, 0.3, 7);
        let bp = BuildParams { shrink: SHRINK, wall_height: WALL, ceiling: false, texture_size: 1.6, edge_width: 0.4 };
        let world = CollisionWorld::new(build(&maze, &bp).collision, 2.0);
        (maze, world)
    }

    /// Walk a resting capsule `dist` along `dir` the way `movement` does on
    /// flat ground (walking speed plus a lean into the floor). Returns how far
    /// it strays from the straight line at constant speed.
    fn walk(world: &mut CollisionWorld, start: Vec3, dir: Vec3, dist: f32) -> f32 {
        let mut p = Player { pos: start, ..default() };
        let mut worst = 0.0f32;
        for k in 1..=(dist / (SPEED * DT)) as usize {
            let mut v = dir * SPEED - Vec3::Y * 2.0;
            p.contacts.clear();
            move_body(world, &mut p, &mut v, DT, HALF, Vec3::ZERO);
            worst = worst.max(p.pos.distance(start + dir * (SPEED * DT * k as f32)));
        }
        worst
    }

    #[test]
    fn walking_through_passages_goes_straight() {
        // From the middle of a cell through a passage to the middle of the
        // next: only floor underfoot, so nothing may deflect or slow the walk.
        for tiling in TILINGS {
            let (maze, mut world) = maze_2d(tiling);
            let geo = &maze.geo;
            for (li, link) in geo.links.iter().enumerate().filter(|(li, _)| maze.open[*li]) {
                let [a, b] = link.cells.map(|c| geo.cells[c as usize].center);
                let start = Vec3::new(a.x, HALF + RADIUS, a.z);
                let to = Vec3::new(b.x - a.x, 0.0, b.z - a.z);
                let stray = walk(&mut world, start, to.normalize(), to.length());
                assert!(stray < 1e-3, "{tiling:?} passage {li}: strayed {stray}");
            }
        }
    }

    /// Steer the real walking controller (first or third person) along
    /// `route` (points on the ground) from `start`, failing if it falls well
    /// below the route or takes too long.
    fn follow(world: &mut CollisionWorld, start: Vec3, route: &[Vec3], third_person: bool) -> Result<(), String> {
        let settings = PlayerSettings::default();
        let mut p = Player { pos: start + Vec3::Y * (HALF + RADIUS + 0.02), third_person, ..default() };
        let lowest = route.iter().fold(start.y, |m, q| m.min(q.y)) - 1.5;
        let mut prev = start;
        for &goal in route {
            let mut t = 0.0;
            let limit = Vec2::new(goal.x - prev.x, goal.z - prev.z).length() / 3.0 + 4.0;
            loop {
                let feet = p.pos - Vec3::Y * (HALF + RADIUS);
                let d = Vec2::new(goal.x - feet.x, goal.z - feet.z);
                if d.length() < 0.6 {
                    break;
                }
                p.yaw = (-d.x).atan2(-d.y);
                step(&mut p, world, &settings, MoveInput { dir: Vec2::Y, ..default() }, DT);
                t += DT;
                if feet.y < lowest {
                    return Err(format!("fell at {feet:.1} on the way to {goal:.1}"));
                }
                if t > limit {
                    return Err(format!("stuck at {feet:.1} on the way to {goal:.1}"));
                }
            }
            prev = goal;
        }
        Ok(())
    }

    /// Walk every edge of a procedural world's route graph.
    fn walk_every_edge(label: &str, settings: &ProcSettings, seed: u64) {
        let w = procedural::generate(settings, seed).expect("world");
        let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
        let mut failures = Vec::new();
        for (i, e) in w.nav.edges.iter().enumerate() {
            let mut route = e.via.clone();
            route.push(w.nav.nodes[e.b as usize]);
            if let Err(why) = follow(&mut world, w.nav.nodes[e.a as usize], &route, false) {
                failures.push(format!("edge {i}: {why}"));
            }
        }
        assert!(failures.is_empty(), "{label} seed {seed}: {} of {} edges failed:\n{}", failures.len(), w.nav.edges.len(), failures.join("\n"));
    }

    #[test]
    fn island_paths_are_walkable() {
        // Stepping stones need jumps, so they're left out.
        for path in [PathStyle::Bridge, PathStyle::Rope, PathStyle::Stairs] {
            for seed in 0..2 {
                let islands = IslandSettings { path, count: 14, ..default() };
                walk_every_edge(&format!("{path:?}"), &ProcSettings { kind: Kind::Islands, islands, ..default() }, seed);
            }
        }
    }

    /// Run and jump along `route` (the tops of footholds) from `start`:
    /// heading for each point in turn, jumping at the edge of whatever's
    /// underfoot. Fails on falling below the route or taking too long.
    fn hop(world: &mut CollisionWorld, start: Vec3, route: &[Vec3]) -> Result<(), String> {
        let settings = PlayerSettings::default();
        let mut p = Player { pos: start + Vec3::Y * (HALF + RADIUS + 0.02), ..default() };
        let lowest = route.iter().fold(start.y, |m, q| m.min(q.y)) - 1.0;
        let mut prev = start;
        for &goal in route {
            let mut t = 0.0;
            let limit = Vec2::new(goal.x - prev.x, goal.z - prev.z).length() / 2.0 + 3.0;
            loop {
                let feet = p.pos - Vec3::Y * (HALF + RADIUS);
                let d = Vec2::new(goal.x - feet.x, goal.z - feet.z);
                // Standing on it, up to or past the middle (no turning back).
                let way = Vec2::new(goal.x - prev.x, goal.z - prev.z).normalize_or_zero();
                let on = p.grounded && (feet.y - goal.y).abs() < 0.3;
                if on && (d.length() < 0.35 || (d.dot(way) < 0.0 && d.perp_dot(way).abs() < 0.5)) {
                    break;
                }
                p.yaw = (-d.x).atan2(-d.y);
                let ahead = Vec3::new(d.x, 0.0, d.y).normalize_or_zero() * 0.4;
                let edge = world.ray(feet + ahead + Vec3::Y * 0.1, feet + ahead - Vec3::Y * 0.4).is_none();
                let jump = p.grounded && edge && d.length() > 0.6;
                step(&mut p, world, &settings, MoveInput { dir: Vec2::Y, up: jump, ..default() }, DT);
                t += DT;
                if feet.y < lowest {
                    return Err(format!("fell at {feet:.1} on the way to {goal:.1}"));
                }
                if t > limit {
                    return Err(format!("stuck at {feet:.1} on the way to {goal:.1}"));
                }
            }
            prev = goal;
        }
        Ok(())
    }

    #[test]
    fn megastructures_can_be_climbed() {
        // Every doorway, flight of stairs and way in walked; every climb
        // outside run and jumped.
        for (across, deep, parkour) in [(3, 5, 0.5), (2, 3, 1.0), (4, 6, 0.3)] {
            for seed in 0..2 {
                let mega = MegaSettings { floors: 14, across, deep, parkour, ..default() };
                let w = procedural::generate(&ProcSettings { kind: Kind::Megastructure, mega, ..default() }, seed).expect("world");
                let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
                let mut failures = Vec::new();
                let jumps = w.nav.edges.iter().filter(|e| e.jumps).count();
                assert!(parkour < 0.5 || jumps > 0, "{across}x{deep} seed {seed}: no climbs outside");
                for (i, e) in w.nav.edges.iter().enumerate() {
                    let mut route = e.via.clone();
                    route.push(w.nav.nodes[e.b as usize]);
                    let from = w.nav.nodes[e.a as usize];
                    let went = if e.jumps { hop(&mut world, from, &route) } else { follow(&mut world, from, &route, false) };
                    if let Err(why) = went {
                        failures.push(format!("edge {i}{}: {why}", if e.jumps { " (jumps)" } else { "" }));
                    }
                }
                assert!(failures.is_empty(), "{across}x{deep} seed {seed}: {} of {} failed:\n{}", failures.len(), w.nav.edges.len(), failures.join("\n"));
            }
        }
    }

    #[test]
    fn descents_can_be_dropped_down() {
        // Walking off the edge of each island towards the next lands on it.
        for seed in 0..3 {
            let islands = IslandSettings { layout: IslandLayout::Descent, ..default() };
            walk_every_edge("descent", &ProcSettings { kind: Kind::Islands, islands, ..default() }, seed);
        }
    }

    #[test]
    fn city_routes_are_walkable() {
        // Every street, including up the ramps, along the decks, through
        // the trenches and over their bridges.
        for layout in CityLayout::ALL {
            for seed in 0..2 {
                let city = CitySettings { layout, size: 360.0, overpasses: 2, underpasses: 2, ..default() };
                walk_every_edge(&format!("{layout:?}"), &ProcSettings { kind: Kind::City, city, ..default() }, seed);
            }
        }
    }

    #[test]
    fn cave_ways_are_walkable() {
        // Along the tunnels and about the chambers, every way there is
        // (through the water at the bottom, on its bed).
        for seed in 0..3 {
            walk_every_edge("caves", &ProcSettings { kind: Kind::Caves, ..default() }, seed);
        }
    }

    #[test]
    fn castle_ways_are_walkable() {
        // Over the bridge and in at the gate, about the ward, up the
        // flights, along the walls and onto the towers, and through the
        // keep to its roof: every way there is.
        for (seed, round) in [(0, true), (1, false)] {
            let castle = procedural::CastleSettings { round, ..default() };
            walk_every_edge("castle", &ProcSettings { kind: Kind::Castle, castle, ..default() }, seed);
        }
    }

    #[test]
    fn flat_worlds_ways_are_walkable() {
        // Bare; between a roof's posts; along a hall's walls.
        for (walls, ceiling) in [(false, false), (false, true), (true, true)] {
            let flat = procedural::FlatSettings { width: 40.0, length: 70.0, walls, ceiling, height: 3.0, ..default() };
            walk_every_edge("flat", &ProcSettings { kind: Kind::Flat, flat, ..default() }, 1);
        }
    }

    #[test]
    fn skate_park_ways_are_walkable() {
        // About the floor and the field, up the banks, down the channel
        // into the bowl and back, and off the decks and the lips where
        // that's a drop: every way there is.
        for seed in 0..2 {
            walk_every_edge("skate park", &ProcSettings { kind: Kind::Skate, ..default() }, seed);
        }
    }

    #[test]
    fn procedural_spawns_stand_still() {
        let settings = PlayerSettings::default();
        for kind in Kind::ALL {
            for seed in 0..3 {
                let s = ProcSettings { kind, ..default() };
                let w = procedural::generate(&s, seed).expect("world");
                let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
                let feet = w.nav.nodes[w.start as usize];
                let mut p = Player { pos: feet + Vec3::Y * (HALF + RADIUS + 0.02), ..default() };
                assert!(!world.inside_solid(p.pos), "{kind:?} seed {seed}: spawn inside something");
                for _ in 0..120 {
                    step(&mut p, &mut world, &settings, MoveInput::default(), DT);
                }
                let moved = p.pos - (feet + Vec3::Y * (HALF + RADIUS));
                assert!(p.grounded && moved.length() < 0.1, "{kind:?} seed {seed}: spawn at {feet} ended at {} moved {moved}", p.pos);
            }
        }
    }

    /// A flat floor 200 m across, and maybe a wall along x = `wall`
    /// (facing -x).
    fn floor_world(wall: Option<f32>) -> CollisionWorld {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (a, b, c, d) = (at(-100.0, 0.0, -100.0), at(100.0, 0.0, -100.0), at(100.0, 0.0, 100.0), at(-100.0, 0.0, 100.0));
        let mut tris = vec![[a, c, b], [a, d, c]];
        if let Some(x) = wall {
            let (e, f, g, h) = (at(x, 0.0, -100.0), at(x, 0.0, 100.0), at(x, 3.0, 100.0), at(x, 3.0, -100.0));
            tris.extend([[e, f, g], [e, g, h]]);
        }
        CollisionWorld::new(tris, 2.0)
    }

    #[test]
    fn knocked_down_what_it_was_up_to_is_over() {
        // Riding a javelin, dashing, on the board, under the glider and on
        // the hook's rope, all at once (as none could be): knocked limp, all
        // of it's let go of; up again, it just stands there.
        let mut world = floor_world(None);
        let settings = PlayerSettings { dash: true, glider: true, surfboard: true, ..default() };
        let mut p = Player { pos: Vec3::new(0.0, 6.0, 0.0), ..default() };
        let throw = crate::javelin::Throw { origin: p.pos, vel: Vec3::new(30.0, 5.0, 0.0), gravity: 12.0 };
        let flight = Flight::new(&mut world, throw, -100.0);
        p.sling = Some(Sling { flight, s: 3.0, speed: 30.0, accel: 5.0, offset: Vec3::ZERO });
        (p.dash, p.dash_dir, p.riding, p.hover, p.hopping) = (0.2, Vec3::X, true, Some(0.3), true);
        p.glider = Some(Glider::new(0.0));
        p.rope = Some(Rope { taut: true, ..Rope::new(Vec3::new(20.0, 9.0, 0.0), 5.0, 14.0, SHORTEST) });
        (p.knocked, p.limp) = (false, true);
        p.collapse();
        assert!(p.sling.is_none() && p.rope.is_none() && p.glider.is_none() && p.dash == 0.0 && !p.riding && p.hover.is_none());
        // Up where the ragdoll lay: not flung off anywhere.
        p.get_up(Vec3::new(4.0, HALF + RADIUS, 0.0), 0.3, Vec3::ZERO);
        for _ in 0..30 {
            step(&mut p, &mut world, &settings, MoveInput::default(), DT);
        }
        assert!(p.grounded && p.vel.length() < 0.1 && (p.pos.x - 4.0).abs() < 0.05, "at {} going {}", p.pos, p.vel);
    }

    #[test]
    fn driving_a_creature_the_body_left_standing_keeps_facing_as_it_was() {
        use bevy::ecs::system::RunSystemOnce;
        // The view (and so the yaw) is the creature's while it's driven: in
        // first person the body would turn with it, standing there seen
        // from outside. It doesn't; back in the body, it faces the view again.
        for third_person in [false, true] {
            let mut w = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
            w.insert_resource(time);
            w.insert_resource(ButtonInput::<KeyCode>::default());
            w.insert_resource(ButtonInput::<MouseButton>::default());
            w.insert_resource(floor_world(None));
            w.insert_resource(PlayerSettings::default());
            w.insert_resource(GameState { menu_open: false, ..default() });
            w.insert_resource(CellTracker::default());
            let mut p = Player { pos: Vec3::new(0.0, HALF + RADIUS, 0.0), third_person, ..default() };
            (p.yaw, p.heading, p.puppet, p.aim_hold) = (0.4, 0.4, true, AIM_HOLD);
            w.insert_resource(p);
            for k in 0..20 {
                w.resource_mut::<Player>().yaw = 0.4 + 0.1 * k as f32;
                w.run_system_once(movement).unwrap();
                let p = w.resource::<Player>();
                assert!((p.heading - 0.4).abs() < 1e-6 && p.turn == 0.0, "third person {third_person}, frame {k}: heading {}", p.heading);
            }
            w.resource_mut::<Player>().puppet = false;
            w.run_system_once(movement).unwrap();
            let p = w.resource::<Player>();
            assert_eq!((p.heading - p.yaw).abs() < 1e-6, !third_person);
        }
    }

    #[test]
    fn off_the_world_the_player_is_put_back_only_if_the_settings_say_so() {
        use bevy::ecs::system::RunSystemOnce;
        // Fallen below the world: put back on it with the settings at warp
        // (as it's always been); else left to fall (or die: see
        // `crate::combat`).
        for oob in OutOfBounds::ALL {
            let mut w = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
            w.insert_resource(time);
            w.insert_resource(ButtonInput::<KeyCode>::default());
            w.insert_resource(ButtonInput::<MouseButton>::default());
            w.insert_resource(floor_world(None));
            w.insert_resource(PlayerSettings { out_of_bounds: oob, ..default() });
            w.insert_resource(GameState { menu_open: false, ..default() });
            w.insert_resource(CellTracker::default());
            let s = crate::MazeSettings { size_2d: [4, 4], ..default() };
            let maze = crate::maze::Maze::generate(crate::geometry::generate(&s.gen_params()), s.algorithm, s.braid, s.seed);
            let level = crate::Level::Maze { maze, build: s.build_params(), polygons: (0, 0) };
            let current = CurrentWorld { level, settings: s, generation_ms: 0.0, triangles: 0, vertices: 0 };
            let limit = current.fall_limit();
            w.insert_resource(current);
            w.insert_resource(Player { pos: Vec3::new(0.0, limit - 5.0, 0.0), ..default() });
            w.run_system_once(movement).unwrap();
            let p = w.resource::<Player>();
            assert_eq!(p.pos.y > limit, oob == OutOfBounds::Warp, "{oob:?}: at {}", p.pos);
        }
    }

    #[test]
    fn under_a_planetoids_ground_the_player_is_put_back_as_if_off_the_world() {
        use bevy::ecs::system::RunSystemOnce;
        use crate::procedural::{Kind, PlanetoidSettings, ProcSettings};
        // Nothing falls off the bottom of a world of planetoids: but inside
        // a ball (through its ground, however that came about) the body
        // would hang at its middle for good. So it's put back on the ground,
        // upright there, with the settings at warp, and not flying through
        // walls (which is how to look about in there); else left (or dead:
        // see `crate::combat`). Standing on the ground, nothing's done.
        let planetoids = PlanetoidSettings { count: 1, size: 16.0, variety: 0.0, shapes: 0.0, bumps: 0.0, trees: 0.0, ..default() };
        let settings = crate::MazeSettings { category: crate::Category::Procedural, procedural: ProcSettings { kind: Kind::Planetoids, planetoids, ..default() }, ..default() };
        for oob in OutOfBounds::ALL {
            for (inside, noclip) in [(true, false), (true, true), (false, false)] {
                let mut made = crate::procedural::generate(&settings.procedural, 1).expect("a world of planetoids");
                let mut world = CollisionWorld::new(std::mem::take(&mut made.collision), made.cell);
                world.pull = made.pull.clone();
                let mut w = World::new();
                let mut time = Time::<()>::default();
                time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
                w.insert_resource(time);
                w.insert_resource(ButtonInput::<KeyCode>::default());
                w.insert_resource(ButtonInput::<MouseButton>::default());
                w.insert_resource(PlayerSettings { out_of_bounds: oob, ..default() });
                w.insert_resource(GameState { menu_open: false, ..default() });
                w.insert_resource(CellTracker::default());
                w.insert_resource(CurrentWorld { level: crate::Level::Procedural(Box::new(made)), settings: settings.clone(), generation_ms: 0.0, triangles: 0, vertices: 0 });
                // On the side of the ball, or 6 m under the ground there.
                let out = Vec3::new(1.0, 0.2, -0.3).normalize();
                let mut p = Player::default();
                p.frame.snap(out);
                p.place(out * (16.0 + HALF + RADIUS + EYE + 0.02), out.any_orthonormal_vector());
                if inside {
                    p.pos = out * 10.0;
                }
                if noclip {
                    p.mode = MoveMode::Noclip;
                }
                w.insert_resource(p);
                w.insert_resource(world);
                w.run_system_once(movement).unwrap();
                let (p, world) = (w.resource::<Player>(), w.resource::<CollisionWorld>());
                let high = world.pull.height(p.pos);
                let stood = high > 0.5 && high < 2.5 && p.up().angle_between(world.pull.up(p.pos)) < 0.01;
                assert_eq!(stood, !inside || (oob == OutOfBounds::Warp && !noclip), "{oob:?}, inside {inside}, noclip {noclip}: {high} m over the ground at {}", p.pos);
            }
        }
    }

    #[test]
    fn down_out_of_the_air_near_the_ground_it_stands_on_it() {
        // Flying (or in noclip) with the eye just over the floor, F (N): on
        // foot, standing on the floor, not sunk through it. Under a slab
        // too low to stand under, crouched under it; under one too low even
        // for that, still in the air. High up, it falls as it always has.
        use bevy::ecs::system::RunSystemOnce;
        let slab = |y: f32| {
            let at = |x: f32, z: f32| Vec3::new(x, y, z);
            vec![[at(-100.0, -100.0), at(100.0, 100.0), at(100.0, -100.0)], [at(-100.0, -100.0), at(-100.0, 100.0), at(100.0, 100.0)]]
        };
        let floor = |ceiling: Option<f32>| {
            let mut world = floor_world(None);
            if let Some(y) = ceiling {
                let mut tris: Vec<[Vec3; 3]> = (0..2).map(|k| world.tri(k)).collect();
                tris.extend(slab(y));
                world = CollisionWorld::new(tris, 2.0);
            }
            world
        };
        // (From, its key; the eye's height, the slab's; on foot after, and
        // how far crouched.)
        let cases = [
            (MoveMode::Fly, KeyCode::KeyF, 0.4, None, Some(0.0)),
            (MoveMode::Noclip, KeyCode::KeyN, 0.4, None, Some(0.0)),
            (MoveMode::Fly, KeyCode::KeyF, 1.0, None, Some(0.0)),
            (MoveMode::Fly, KeyCode::KeyF, 0.5, Some(1.5), Some(0.13)),
            (MoveMode::Fly, KeyCode::KeyF, 0.4, Some(0.9), None),
        ];
        for (from, key, eye, ceiling, crouched) in cases {
            let mut w = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
            w.insert_resource(time);
            let mut keys = ButtonInput::<KeyCode>::default();
            keys.press(key);
            w.insert_resource(keys);
            w.insert_resource(ButtonInput::<MouseButton>::default());
            w.insert_resource(floor(ceiling));
            w.insert_resource(PlayerSettings::default());
            w.insert_resource(GameState { menu_open: false, ..default() });
            w.insert_resource(CellTracker::default());
            w.insert_resource(crate::hands::Hands::default());
            w.insert_resource(crate::gravity::Grip::default());
            w.insert_resource(Sfx::default());
            w.insert_resource(Player { pos: Vec3::new(0.0, eye, 0.0), mode: from, prev_mode: MoveMode::Walk, ..default() });
            w.run_system_once(mode_keys).unwrap();
            w.resource_mut::<ButtonInput<KeyCode>>().clear();
            let case = format!("{from:?}, the eye {eye} m up, under {ceiling:?}");
            let Some(crouched) = crouched else {
                let p = w.resource::<Player>();
                assert!(p.mode == from && (p.eye().y - eye).abs() < 1e-4, "{case}: {:?} with the eye at {}", p.mode, p.eye());
                continue;
            };
            for _ in 0..30 {
                w.run_system_once(movement).unwrap();
            }
            let p = w.resource::<Player>();
            let feet = p.pos.y - p.half() - RADIUS;
            assert!(p.mode == MoveMode::Walk && p.grounded && feet.abs() < 0.05, "{case}: {:?} with its feet at {feet}", p.mode);
            assert!((p.crouch - crouched).abs() < 0.05, "{case}: crouched {}", p.crouch);
        }
    }

    #[test]
    fn dead_and_not_yet_lying_limp_the_body_falls_on_the_keys_let_go_of() {
        // Killed in the air, a frame before its ragdoll's laid (in first
        // person it waits for the body to be posed): it goes on falling as
        // it was going, not stopping dead in the air; W held does nothing.
        use bevy::ecs::system::RunSystemOnce;
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        w.insert_resource(time);
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyW);
        w.insert_resource(keys);
        w.insert_resource(ButtonInput::<MouseButton>::default());
        w.insert_resource(floor_world(None));
        w.insert_resource(PlayerSettings::default());
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(CellTracker::default());
        w.insert_resource(Player { pos: Vec3::new(0.0, 30.0, 0.0), vel: Vec3::new(2.0, -30.0, 0.0), dead: true, ..default() });
        w.run_system_once(movement).unwrap();
        let p = w.resource::<Player>();
        let fell = Vec3::new(0.0, 30.0, 0.0) - p.pos;
        assert!((fell.y - 0.5).abs() < 0.05 && (p.pos.x - 2.0 / 60.0).abs() < 0.01 && p.pos.z.abs() < 1e-4, "at {}, going {}", p.pos, p.vel);
    }

    #[test]
    fn a_warp_gone_through_isnt_gone_through_again_while_the_games_stopped() {
        // Stopped in the step it went through a warp (a goal just out of
        // the far end; the menu): by the next frame it's gone through
        // nothing, though no step's taken.
        use bevy::ecs::system::RunSystemOnce;
        for won in [false, true] {
            let mut w = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
            w.insert_resource(time);
            w.insert_resource(ButtonInput::<KeyCode>::default());
            w.insert_resource(ButtonInput::<MouseButton>::default());
            w.insert_resource(floor_world(None));
            w.insert_resource(PlayerSettings::default());
            w.insert_resource(GameState { menu_open: !won, win_dialog: won, ..default() });
            w.insert_resource(CellTracker::default());
            let map = Map { turn: Quat::from_rotation_y(1.0), shift: Vec3::X * 40.0 };
            let at = Vec3::new(0.0, HALF + RADIUS, 0.0);
            w.insert_resource(Player { pos: at, warped: Some(map), ..default() });
            w.run_system_once(movement).unwrap();
            let p = w.resource::<Player>();
            assert!(p.warped.is_none() && p.pos == at, "won {won}: {:?} at {}", p.warped, p.pos);
        }
    }

    #[test]
    fn a_fall_is_felt_once_even_lying_limp_dead_or_seated() {
        use bevy::ecs::system::RunSystemOnce;
        // Landed hard the step before going limp (dead, seated): that's
        // gone by the next frame, not felt again every frame.
        for how in 0..3 {
            let mut w = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
            w.insert_resource(time);
            w.insert_resource(ButtonInput::<KeyCode>::default());
            w.insert_resource(ButtonInput::<MouseButton>::default());
            w.insert_resource(floor_world(None));
            w.insert_resource(PlayerSettings::default());
            w.insert_resource(GameState { menu_open: false, ..default() });
            w.insert_resource(CellTracker::default());
            let mut p = Player { landed: 20.0, ..default() };
            match how {
                0 => p.limp = true,
                1 => p.dead = true,
                _ => p.seat = Some(crate::vehicles::Vehicle::new(crate::vehicles::Kind::Sedan, Vec3::ZERO, Quat::IDENTITY).seat()),
            }
            w.insert_resource(p);
            w.run_system_once(movement).unwrap();
            assert_eq!(w.resource::<Player>().landed, 0.0, "case {how}");
        }
    }

    #[test]
    fn a_fall_is_felt_once_with_the_game_stopped_in_the_step_it_landed() {
        use bevy::ecs::system::RunSystemOnce;
        // Come down hard onto the goal, or the menu brought up as the feet
        // met the ground: no step's taken behind a dialog, and the landing
        // stayed as it was, to be felt again every frame the dialog was up
        // (whoever won by a long drop lay dead behind the news of it).
        for won in [false, true] {
            let mut w = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
            w.insert_resource(time);
            w.insert_resource(ButtonInput::<KeyCode>::default());
            w.insert_resource(ButtonInput::<MouseButton>::default());
            w.insert_resource(floor_world(None));
            w.insert_resource(PlayerSettings::default());
            w.insert_resource(GameState { menu_open: !won, win_dialog: won, ..default() });
            w.insert_resource(CellTracker::default());
            let at = Vec3::new(0.0, HALF + RADIUS, 0.0);
            w.insert_resource(Player { pos: at, grounded: true, landed: 20.0, ..default() });
            w.run_system_once(movement).unwrap();
            let p = w.resource::<Player>();
            assert!(p.landed == 0.0 && p.pos == at, "won {won}: landed {} at {}", p.landed, p.pos);
        }
    }

    #[test]
    fn the_view_round_a_creature_driven_stays_as_the_body_left_behind_is_put_back() {
        // Driving a creature (P) when the body left standing was killed, or
        // fell out of the world: put back at the start, it took the view's
        // angles with it, which while driving are the view's round the
        // creature and steer it, so the view swung round to the way the
        // start faces and level, and the creature turned with it.
        let eye = Vec3::new(3.0, 1.7, -2.0);
        let mut p = Player { puppet: true, yaw: 2.0, pitch: 0.4, limp: true, dead: true, vel: Vec3::X * 3.0, ..default() };
        p.place(eye, Vec3::X);
        assert!(p.yaw == 2.0 && p.pitch == 0.4, "the view round the creature: yaw {}, pitch {}", p.yaw, p.pitch);
        // (The body's put there all the same, facing the way asked, on its
        // feet and still.)
        let east = yaw_in(p.frame, Vec3::X);
        assert!((p.heading - east).abs() < 1e-6 && p.pos == eye - Vec3::Y * EYE && p.vel == Vec3::ZERO && !p.dead && !p.limp, "heading {}, at {}, going {}", p.heading, p.pos, p.vel);
        // In their own body, the view's put with it: along the way asked,
        // level.
        let mut p = Player { yaw: 2.0, pitch: 0.4, ..default() };
        p.place(eye, Vec3::X);
        assert!((p.yaw - east).abs() < 1e-6 && p.pitch == 0.0 && p.heading == p.yaw, "yaw {}, pitch {}, heading {}", p.yaw, p.pitch, p.heading);
    }

    #[test]
    fn whoever_lies_limp_presses_against_nothing() {
        use bevy::ecs::system::RunSystemOnce;
        // Knocked limp (or killed) while shoving a crate or stood on one:
        // what the last step on foot pressed against was left as it was for
        // as long as the body lay there, and the crate went on being shoved
        // and weighed down every frame, wherever it had got to.
        for (limp, dead) in [(true, false), (true, true), (false, false)] {
            let mut w = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
            w.insert_resource(time);
            w.insert_resource(ButtonInput::<KeyCode>::default());
            w.insert_resource(ButtonInput::<MouseButton>::default());
            w.insert_resource(floor_world(None));
            w.insert_resource(PlayerSettings::default());
            w.insert_resource(GameState { menu_open: false, ..default() });
            w.insert_resource(CellTracker::default());
            let at = Vec3::new(0.0, HALF + RADIUS, 0.0);
            let shove = Touch { body: 3, point: at + Vec3::X * RADIUS, normal: Vec3::NEG_X, speed: 6.0, through: None };
            let stood = Touch { body: 4, point: at - Vec3::Y * (HALF + RADIUS), normal: Vec3::Y, speed: 0.0, through: None };
            w.insert_resource(Player { pos: at, grounded: true, limp, dead, touches: vec![shove, stood], ..default() });
            w.run_system_once(movement).unwrap();
            let p = w.resource::<Player>();
            // (On its feet there's no crate in this world to press against
            // either: the step's own list, not the last one's.)
            assert!(p.touches.is_empty(), "limp {limp}, dead {dead}: {:?}", p.touches);
        }
    }

    #[test]
    fn crouched_shift_doesnt_sprint() {
        // On the flat: Shift sprints standing; crouched (Ctrl, at a stroll)
        // it doesn't, first person or third; let go of Ctrl, up again, it
        // sprints.
        let mut world = floor_world(None);
        let settings = PlayerSettings::default();
        for third_person in [false, true] {
            let mut p = Player { pos: Vec3::new(0.0, HALF + RADIUS + 0.01, 0.0), third_person, ..default() };
            for (crouch, pace) in [(false, 1.8), (true, STROLL), (false, 1.8)] {
                hold(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, sprint: true, crouch, down: crouch, ..default() }, 120);
                let speed = ground_speed(&p) / settings.walk_speed;
                assert!((speed - pace).abs() < 0.02 && (p.crouch > 0.0) == crouch, "crouched {crouch}, third person {third_person}: {speed:.2} of the walking speed");
            }
        }
    }

    #[test]
    fn crouching_in_water_too_shallow_to_swim_in_stays_crouched() {
        // Water up to just under where the middle swims, standing: crouched
        // there (the middle then under it), it stays down, not set swimming
        // and stood up again over and over; in water deep enough to swim in
        // standing, Ctrl doesn't crouch.
        let settings = PlayerSettings::default();
        for (depth, swims) in [(HALF + RADIUS + SUBMERGED - 0.05, false), (HALF + RADIUS + SUBMERGED + 0.3, true)] {
            let mut world = floor_world(None);
            world.water = depth;
            let mut p = Player { pos: Vec3::new(0.0, HALF + RADIUS + 0.01, 0.0), ..default() };
            hold(&mut p, &mut world, &settings, MoveInput::default(), 30);
            let mut changes = 0;
            for _ in 0..120 {
                let (was, crouched) = (p.swimming, p.crouch);
                step(&mut p, &mut world, &settings, MoveInput { crouch: true, down: true, ..default() }, DT);
                changes += (p.swimming != was) as u32;
                assert!(swims || p.crouch >= crouched, "water {depth} deep: up from {crouched} to {}", p.crouch);
            }
            assert_eq!((p.swimming, p.crouch >= CROUCH - 1e-3, changes), (swims, !swims, 0), "water {depth} deep: crouched {}", p.crouch);
        }
    }

    #[test]
    fn crouching_gets_under_what_standing_cant_and_stays_down_under_it() {
        // A slab 1.3 m over the floor from x = 2 on.
        let mut tris = floor_world(None).triangles().to_vec();
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        for (y, up) in [(1.3, false), (1.6, true)] {
            let (a, b, c, d) = (at(2.0, y, -50.0), at(60.0, y, -50.0), at(60.0, y, 50.0), at(2.0, y, 50.0));
            tris.extend(if up { [[a, c, b], [a, d, c]] } else { [[a, b, c], [a, c, d]] });
        }
        let (e, f, g, h) = (at(2.0, 1.3, -50.0), at(2.0, 1.3, 50.0), at(2.0, 1.6, 50.0), at(2.0, 1.6, -50.0));
        tris.extend([[e, g, f], [e, h, g]]);
        let mut world = CollisionWorld::new(tris, 2.0);
        let settings = PlayerSettings::default();
        let east = -PI / 2.0;
        for crouch in [false, true] {
            let mut p = Player { pos: at(0.0, HALF + RADIUS + 0.01, 0.0), yaw: east, ..default() };
            for _ in 0..180 {
                step(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, crouch, down: crouch, ..default() }, DT);
            }
            let under = p.pos.x > 4.0;
            assert_eq!(under, crouch, "crouching {crouch}: got to x = {}", p.pos.x);
            // Feet on the floor all the while.
            assert!((p.pos.y - p.half() - RADIUS).abs() < 0.05 && p.grounded, "feet at {}", p.pos.y - p.half() - RADIUS);
            if crouch {
                // Let go under it: standing up only as far as there's room,
                // still crouched, the top of the body under the slab.
                for _ in 0..60 {
                    step(&mut p, &mut world, &settings, MoveInput::default(), DT);
                }
                let top = p.pos.y + p.half() + RADIUS;
                assert!(p.crouch > 0.1 && top < 1.3, "stood up to {top} under the slab ({} crouched)", p.crouch);
            }
        }
    }

    #[test]
    fn landings_say_how_hard_they_were() {
        let mut world = floor_world(None);
        let settings = PlayerSettings::default();
        let mut p = Player { pos: Vec3::new(0.0, 15.0 + HALF + RADIUS, 0.0), ..default() };
        let mut landed = Vec::new();
        for _ in 0..240 {
            step(&mut p, &mut world, &settings, MoveInput::default(), DT);
            if p.landed > 0.0 {
                landed.push(p.landed);
            }
        }
        // Once, at about the speed falling 15 m comes to.
        let want = (2.0 * gee() * 15.0).sqrt();
        assert!(landed.len() == 1 && (landed[0] - want).abs() < 0.6, "{landed:?}, not {want}");
        let hurt = crate::combat::fall_damage(landed[0], &settings);
        assert!((hurt - (15.0 - settings.safe_fall) * settings.fall_damage).abs() < 3.0, "{hurt}");
        assert_eq!(crate::combat::fall_damage((2.0 * gee() * settings.safe_fall).sqrt() - 0.1, &settings), 0.0);
    }

    #[test]
    fn cylinders_step_up_kerbs_and_stand_at_edges() {
        let cylinder = PlayerSettings { body: BodyShape::Cylinder, ..default() };
        let capsule = PlayerSettings::default();
        let block = |x: f32, half: Vec3| Obb { pos: Vec3::new(x, half.y, 0.0), rot: Quat::IDENTITY, half, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 1e6, form: Form::Cuboid };
        // Walked at a kerb: a cylinder goes up onto a low one, as a capsule
        // can't; neither onto one waist high.
        for (height, settings, up) in [(0.25, &cylinder, true), (0.25, &capsule, false), (0.45, &cylinder, false)] {
            let mut world = floor_world(None);
            world.boxes_mut().push(block(12.0, Vec3::new(10.0, height * 0.5, 5.0)));
            let mut p = Player { pos: Vec3::new(0.0, HALF + RADIUS + 0.01, 0.0), yaw: -PI / 2.0, ..default() };
            for _ in 0..90 {
                step(&mut p, &mut world, settings, MoveInput { dir: Vec2::Y, ..default() }, DT);
            }
            let on = p.pos.y - (HALF + RADIUS) > height - 0.05 && p.pos.x > 2.5;
            assert_eq!(on, up, "{:?} at a {height} m kerb ended at {}", settings.body, p.pos);
        }
        // Standing still with nearly half the body out over a ledge: a
        // capsule rolls off it, a cylinder stays.
        for (settings, stays) in [(&cylinder, true), (&capsule, false)] {
            let mut world = floor_world(None);
            world.boxes_mut().push(block(0.0, Vec3::new(2.0, 1.0, 2.0)));
            let mut p = Player { pos: Vec3::new(2.0 + RADIUS * 0.9, 2.0 + HALF + RADIUS + 0.01, 0.0), ..default() };
            for _ in 0..120 {
                step(&mut p, &mut world, settings, MoveInput::default(), DT);
            }
            assert_eq!(p.pos.y > 2.5, stays, "{:?} ended at {}", settings.body, p.pos);
        }
    }

    #[test]
    fn step_height_and_the_steepest_slope_are_as_the_settings_say() {
        let block = |x: f32, half: Vec3| Obb { pos: Vec3::new(x, half.y, 0.0), rot: Quat::IDENTITY, half, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 1e6, form: Form::Cuboid };
        // A cylinder walked at a kerb 0.45 m high: onto it with steps that
        // high allowed, not as they come; with none at all, not even onto
        // one 0.25 m high.
        for (height, step_height, up) in [(0.45, 0.5, true), (0.45, 0.3, false), (0.25, 0.3, true), (0.25, 0.0, false)] {
            let settings = PlayerSettings { body: BodyShape::Cylinder, step_height, ..default() };
            let mut world = floor_world(None);
            world.boxes_mut().push(block(12.0, Vec3::new(10.0, height * 0.5, 5.0)));
            let mut p = Player { pos: Vec3::new(0.0, HALF + RADIUS + 0.01, 0.0), yaw: -PI / 2.0, ..default() };
            for _ in 0..90 {
                step_eased(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, ..default() }, 0.0, DT);
            }
            let on = p.pos.y - (HALF + RADIUS) > height - 0.05 && p.pos.x > 2.5;
            assert_eq!(on, up, "steps of {step_height} at a {height} m kerb: ended at {}", p.pos);
        }
        // A ramp rising along +x from x = 2, 40° steep: walked up as the
        // settings come (slopes up to 60°) and with 45° allowed; with 30°,
        // it's no ground: not climbed, either shape, and not stood on (put
        // on it, it slides back down).
        let slope = 40f32.to_radians().tan();
        let at = |x: f32, z: f32| Vec3::new(x, (x - 2.0).max(0.0) * slope, z);
        let quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| [[a, b, c], [a, c, d]];
        let mut tris = Vec::new();
        tris.extend(quad(at(-30.0, -10.0), at(-30.0, 10.0), at(2.0, 10.0), at(2.0, -10.0)));
        tris.extend(quad(at(2.0, -10.0), at(2.0, 10.0), at(30.0, 10.0), at(30.0, -10.0)));
        for body in BodyShape::ALL {
            for (max_slope, climbs) in [(60.0, true), (45.0, true), (30.0, false)] {
                let settings = PlayerSettings { body, max_slope, ..default() };
                let mut world = CollisionWorld::new(tris.clone(), 2.0);
                let mut p = Player { pos: Vec3::new(0.0, HALF + RADIUS + 0.01, 0.0), yaw: -PI / 2.0, ..default() };
                for _ in 0..180 {
                    step_eased(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, ..default() }, 0.0, DT);
                }
                assert_eq!(p.pos.x > 8.0, climbs, "{body:?}, slopes to {max_slope}°: ended at {}", p.pos);
                assert!(climbs || p.pos.x < 3.5, "{body:?}, slopes to {max_slope}°: got to {}", p.pos);
                if !climbs {
                    let mut p = Player { pos: at(8.0, 0.0) + Vec3::Y * (HALF + RADIUS + 0.3), ..default() };
                    for _ in 0..180 {
                        step_eased(&mut p, &mut world, &settings, MoveInput::default(), 0.0, DT);
                    }
                    assert!(p.pos.x < 3.5 && p.grounded, "{body:?}: put on it, ended at {}", p.pos);
                }
            }
        }
    }

    #[test]
    fn off_a_ledge_a_capsule_falls_from_rest_not_as_fast_as_down_the_steepest_ramp() {
        // Run off the edge of a block 6 m high: the moment it's off the
        // ground it's falling no faster than a moment's fall (its round foot
        // on the edge isn't on a slope, to be followed down at its pace),
        // and it lands as hard as a 6 m fall lands, no harder. Down a real
        // ramp and off its end, it goes on down as fast as it was going.
        let block = Obb { pos: Vec3::new(0.0, 3.0, 0.0), rot: Quat::IDENTITY, half: Vec3::new(4.0, 3.0, 4.0), vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 1e6, form: Form::Cuboid };
        let settings = PlayerSettings::default();
        let run = MoveInput { dir: Vec2::Y, sprint: true, ..default() };
        let mut world = floor_world(None);
        world.boxes_mut().push(block);
        let mut p = Player { pos: Vec3::new(0.0, 6.0 + HALF + RADIUS + 0.01, 0.0), yaw: -PI / 2.0, ..default() };
        let (mut left, mut landed) = (None, 0.0f32);
        for _ in 0..240 {
            let was = p.grounded;
            step_eased(&mut p, &mut world, &settings, run, 0.0, DT);
            if was && !p.grounded && left.is_none() && p.pos.x > 3.5 {
                left = Some(p.vel);
            }
            landed = landed.max(p.landed);
        }
        let left = left.expect("never left the ledge");
        assert!(left.y > -1.0 && left.x > 0.8 * settings.walk_speed, "left the ledge going {left}");
        let fall = (2.0 * gee() * 6.0).sqrt();
        assert!(p.grounded && p.pos.y < 1.0 && landed > 0.9 * fall && landed < 1.08 * fall, "landed at {landed} m/s (a 6 m fall: {fall})");
        // (A ramp 30° down along +x to x = 6, then nothing.)
        let at = |x: f32, z: f32| Vec3::new(x, 10.0 - x * 30f32.to_radians().tan(), z);
        let (a, b, c, d) = (at(-6.0, -5.0), at(-6.0, 5.0), at(6.0, 5.0), at(6.0, -5.0));
        let mut world = CollisionWorld::new(vec![[a, b, c], [a, c, d]], 2.0);
        let mut p = Player { pos: at(-3.0, 0.0) + Vec3::Y * (HALF + RADIUS + 0.05), yaw: -PI / 2.0, ..default() };
        let mut left = None;
        for _ in 0..120 {
            let was = (p.grounded, p.vel);
            step_eased(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, ..default() }, 0.0, DT);
            if was.0 && !p.grounded && left.is_none() && p.pos.x > 5.0 {
                left = Some((was.1, p.vel));
            }
        }
        let (on, off) = left.expect("never left the ramp");
        let down = settings.walk_speed * 30f32.to_radians().tan();
        assert!(on.y < -0.8 * down && (off.y + down).abs() < 0.8, "going {on} down the ramp, {off} off its end (down it at {down})");
    }

    #[test]
    fn swimmers_float_up_and_climb_out() {
        // A pool 3 m deep, 10 m across, in a floor at 0 (its far side a bank).
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| [[a, b, c], [a, c, d]];
        let mut tris = Vec::new();
        tris.extend(quad(at(-50.0, -3.0, -5.0), at(-50.0, -3.0, 5.0), at(5.0, -3.0, 5.0), at(5.0, -3.0, -5.0)));
        tris.extend(quad(at(5.0, 0.0, -50.0), at(5.0, 0.0, 50.0), at(50.0, 0.0, 50.0), at(50.0, 0.0, -50.0)));
        tris.extend(quad(at(5.0, -3.0, -50.0), at(5.0, -3.0, 50.0), at(5.0, 0.0, 50.0), at(5.0, 0.0, -50.0)));
        let mut world = CollisionWorld::new(tris, 2.0);
        world.water = -0.3;
        let settings = PlayerSettings::default();
        // Dropped in from high up: no fall damage, sinks a little, floats up.
        let mut p = Player { pos: at(0.0, 12.0, 0.0), yaw: -PI / 2.0, ..default() };
        let mut lowest = f32::MAX;
        for _ in 0..360 {
            step(&mut p, &mut world, &settings, MoveInput::default(), DT);
            assert_eq!(p.landed, 0.0);
            lowest = lowest.min(p.pos.y);
        }
        assert!(p.swimming && lowest < world.water - 1.0, "lowest {lowest}");
        assert!((p.pos.y - (world.water - FLOAT)).abs() < 0.1, "floats at {}", p.pos.y);
        // Swims down when told, and over to the bank, and out by jumping.
        for _ in 0..60 {
            step(&mut p, &mut world, &settings, MoveInput { down: true, ..default() }, DT);
        }
        assert!(p.pos.y < world.water - 1.5, "dived to {}", p.pos.y);
        for _ in 0..600 {
            let jump = p.pos.x > 3.5;
            step(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, up: jump, ..default() }, DT);
            if p.grounded && p.pos.x > 6.0 {
                break;
            }
        }
        assert!(p.grounded && !p.swimming && p.pos.x > 6.0, "at {} swimming {}", p.pos, p.swimming);
    }

    #[test]
    fn ramps_keep_the_way_and_pace() {
        // A 30° ramp rising along -z, 200 m across.
        let slope = 30f32.to_radians().tan();
        let at = |x: f32, z: f32| Vec3::new(x, -z * slope, z);
        let (a, b, c, d) = (at(-100.0, 100.0), at(100.0, 100.0), at(100.0, -100.0), at(-100.0, -100.0));
        let mut world = CollisionWorld::new(vec![[a, b, c], [a, c, d]], 2.0);
        let settings = PlayerSettings::default();
        for third_person in [false, true] {
            // Up and to the side, then down and to the side.
            for yaw in [0.6f32, 0.6 + PI] {
                let start = at(0.0, 0.0) + Vec3::Y * (HALF + RADIUS + 0.05);
                let mut p = Player { pos: start, yaw, heading: yaw, third_person, ..default() };
                for _ in 0..20 {
                    step(&mut p, &mut world, &settings, MoveInput::default(), DT);
                }
                assert!(p.grounded, "not standing on the ramp");
                let from = p.pos;
                for _ in 0..150 {
                    step(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, ..default() }, DT);
                }
                let went = Vec2::new(p.pos.x - from.x, p.pos.z - from.z);
                let want = Vec2::new(-yaw.sin(), -yaw.cos());
                assert!(went.normalize().angle_to(want).abs() < 0.02, "third {third_person} yaw {yaw}: went {went}");
                assert!(p.grounded && (ground_speed(&p) - settings.walk_speed).abs() < 0.05, "pace {}", ground_speed(&p));
            }
        }
    }

    #[test]
    fn walking_slowly_onto_a_steep_ramp_climbs_it() {
        // Flat ground, then a ramp up along +x from x = 2: at a stroll as at
        // a run, it goes from the flat onto the ramp and up (it used to
        // stick at the foot of steep ones, the lean into the flat sliding it
        // back off the slope).
        for degrees in [25.0f32, 40.0, 50.0, 58.0] {
            let slope = degrees.to_radians().tan();
            let at = |x: f32, z: f32| Vec3::new(x, (x.clamp(2.0, 30.0) - 2.0) * slope, z);
            let quad = |x0: f32, x1: f32| {
                let (a, b, c, d) = (at(x0, -30.0), at(x1, -30.0), at(x1, 30.0), at(x0, 30.0));
                [[a, c, b], [a, d, c]]
            };
            let mut world = CollisionWorld::new([quad(-20.0, 2.0), quad(2.0, 30.0)].concat(), 2.0);
            for speed in [1.5f32, 3.0, 5.0] {
                let settings = PlayerSettings { walk_speed: speed, ..default() };
                let mut p = Player { pos: Vec3::new(0.0, HALF + RADIUS + 0.01, 0.0), yaw: -FRAC_PI_2, heading: -FRAC_PI_2, ..default() };
                for _ in 0..240 {
                    step(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, ..default() }, DT);
                }
                let want = 4.0 * speed - 1.0;
                assert!(p.grounded && p.pos.x > want.min(25.0), "{degrees}° at {speed} m/s: got to {}", p.pos);
            }
        }
    }

    /// Someone standing on [`floor_world`] at `(x, z)` in third person,
    /// facing (and looking) along -z.
    fn third_person_at(world: &mut CollisionWorld, x: f32, z: f32) -> Player {
        let mut p = Player { pos: Vec3::new(x, HALF + RADIUS + 0.01, z), third_person: true, ..default() };
        for _ in 0..10 {
            step(&mut p, world, &PlayerSettings::default(), MoveInput::default(), DT);
        }
        assert!(p.grounded);
        p
    }

    fn ground_speed(p: &Player) -> f32 {
        Vec2::new(p.vel.x, p.vel.z).length()
    }

    #[test]
    fn third_person_turns_about_in_the_turn_time() {
        let mut world = floor_world(None);
        for turn_time in [0.15, 0.3, 0.8] {
            let settings = PlayerSettings { turn_time, ..default() };
            let mut p = third_person_at(&mut world, 0.0, 0.0);
            let start = p.pos;
            // Back towards the camera: half a turn on the spot.
            let back = MoveInput { dir: Vec2::NEG_Y, ..default() };
            let mut t = 0.0;
            while wrap(p.heading - PI).abs() > 3f32.to_radians() {
                step(&mut p, &mut world, &settings, back, DT);
                t += DT;
                assert!(t < 3.0, "turn time {turn_time}: never came about");
            }
            assert!((0.85 * turn_time..1.25 * turn_time + DT).contains(&t), "turn time {turn_time}: took {t:.3} s");
            let moved = Vec2::new(p.pos.x - start.x, p.pos.z - start.z).length();
            assert!(moved < 0.25 + turn_time, "turn time {turn_time}: wandered {moved:.2} m while turning");
        }
    }

    #[test]
    fn third_person_turns_no_tighter_than_the_turn_radius() {
        // Keep asking for 60° to the left of the way it faces: it runs round
        // in the tightest circle it can, without slowing down.
        let mut world = floor_world(None);
        for (radius, sprint) in [(1.0, false), (1.0, true), (2.5, false), (0.4, false)] {
            let settings = PlayerSettings { turn_radius: radius, ..default() };
            let mut p = third_person_at(&mut world, 0.0, 0.0);
            let input = MoveInput { dir: Vec2::Y, sprint, ..default() };
            let speed = settings.walk_speed * if sprint { 1.8 } else { 1.0 };
            // Grip widens the circle with the square of the speed; the turn
            // time sets the tightest it can be at any speed.
            let want = (radius * (speed / settings.walk_speed).powi(2)).max(speed * settings.turn_time / PI);
            let mut track = Vec::new();
            for k in 0..400 {
                p.yaw = p.heading + 60f32.to_radians();
                step(&mut p, &mut world, &settings, input, DT);
                if k >= 120 {
                    track.push(Vec2::new(p.pos.x, p.pos.z));
                }
            }
            assert!((ground_speed(&p) - speed).abs() < 0.05, "radius {radius} sprint {sprint}: speed {}", ground_speed(&p));
            // The circle through each three points a few frames apart.
            let circles: Vec<f32> = track
                .windows(9)
                .map(|w| {
                    let (a, b, c) = (w[0], w[4], w[8]);
                    let area = (b - a).perp_dot(c - a).abs() / 2.0;
                    a.distance(b) * b.distance(c) * c.distance(a) / (4.0 * area)
                })
                .collect();
            let r = circles.iter().sum::<f32>() / circles.len() as f32;
            assert!((r - want).abs() < 0.03 * want, "radius {radius} sprint {sprint}: ran round {r:.2} m, not {want:.2} m");
        }
    }

    #[test]
    fn third_person_speeds_up_and_brakes_at_the_set_rates() {
        let mut world = floor_world(None);
        for (acceleration, braking) in [(20.0, 30.0), (6.0, 60.0)] {
            let settings = PlayerSettings { acceleration, braking, ..default() };
            let mut p = third_person_at(&mut world, 0.0, 0.0);
            let full = settings.walk_speed;
            let ahead = MoveInput { dir: Vec2::Y, ..default() };
            let mut t = 0.0;
            while ground_speed(&p) < full - 0.01 {
                step(&mut p, &mut world, &settings, ahead, DT);
                t += DT;
                assert!(t < 5.0);
            }
            assert!((t - full / acceleration).abs() < 2.5 * DT, "accel {acceleration}: full speed after {t:.3} s");
            for _ in 0..30 {
                step(&mut p, &mut world, &settings, ahead, DT);
            }
            let mut t = 0.0;
            while ground_speed(&p) > 0.01 {
                step(&mut p, &mut world, &settings, MoveInput::default(), DT);
                t += DT;
                assert!(t < 5.0);
            }
            assert!((t - full / braking).abs() < 2.5 * DT, "braking {braking}: stopped after {t:.3} s");
        }
    }

    #[test]
    fn third_person_runs_along_walls() {
        // Steered at 45° into a wall, it runs along it at the speed that
        // leaves (and keeps touching it, and facing where it's steered).
        let mut world = floor_world(Some(2.0));
        let settings = PlayerSettings::default();
        let mut p = third_person_at(&mut world, 1.0, 0.0);
        p.yaw = -45f32.to_radians();
        let ahead = MoveInput { dir: Vec2::Y, ..default() };
        for _ in 0..120 {
            step(&mut p, &mut world, &settings, ahead, DT);
        }
        let along = -p.vel.z;
        let want = settings.walk_speed * 45f32.to_radians().cos();
        assert!((along - want).abs() < 0.1 * want, "slid along at {along:.2} m/s, not {want:.2}");
        assert!(p.pos.x > 2.0 - RADIUS - 0.02, "came away from the wall to x = {}", p.pos.x);
        assert!(wrap(p.heading - p.yaw).abs() < 0.01);
    }

    #[test]
    fn third_person_finds_its_way_through_mazes() {
        // Steering at each passage and cell in turn, it gets from the start
        // to the goal without getting stuck on corners.
        for tiling in TILINGS {
            let (maze, mut world) = maze_2d(tiling);
            let geo = &maze.geo;
            let mut route = Vec::new();
            for w in maze.solution.windows(2) {
                let link = maze.link_between(w[0], w[1]).expect("solution steps are linked");
                route.push(geo.links[link as usize].point);
                route.push(geo.cells[w[1] as usize].center);
            }
            let start = geo.cells[maze.start as usize].center;
            follow(&mut world, start, &route, true).unwrap_or_else(|why| panic!("{tiling:?}: {why}"));
        }
    }

    #[test]
    fn third_person_camera_keeps_out_of_walls() {
        let mut world = floor_world(Some(5.0));
        let pivot = Vec3::new(4.0, 1.5, 0.0);
        // Looking away from the wall, it's behind the camera: in close.
        let away = Quat::from_rotation_y(90f32.to_radians());
        let room = boom(&mut world, pivot, away, 3.5);
        assert!((room - 0.85).abs() < 0.02, "camera {room:.2} m back with the wall 1 m behind");
        // Looking at it, the camera has all the room it wants.
        let towards = Quat::from_rotation_y(-90f32.to_radians());
        assert_eq!(boom(&mut world, pivot, towards, 3.5), 3.5);
        // Looking up, the camera would go under the floor.
        let up = Quat::from_euler(EulerRot::YXZ, 0.0, 1.2, 0.0);
        let room = boom(&mut world, pivot, up, 3.5);
        assert!(room < 1.5 / 1.2f32.sin() - 0.1, "camera {room:.2} m back, under the floor");
    }

    /// The third-person camera on foot after `frames` frames standing at
    /// `(x, 0)` over [`floor_world`] (a wall maybe at `wall`), looking along
    /// -z (so its right is +x), `aim` into aiming: where it is, and where
    /// the pivot (the crosshair's line starts) is.
    fn camera_after(wall: Option<f32>, x: f32, settings: &PlayerSettings, aim: f32, frames: usize) -> (Vec3, Player) {
        let mut world = floor_world(wall);
        let mut p = third_person_at(&mut world, x, 0.0);
        (p.yaw, p.pitch, p.aim, p.zoom) = (0.0, 0.0, aim, 1.5);
        let mut at = Vec3::ZERO;
        for _ in 0..frames {
            at = view(&mut p, &mut world, settings, DT);
        }
        (at, p)
    }

    #[test]
    fn third_person_goes_over_a_shoulder_kept_there_or_aiming_short_of_walls() {
        let head = |p: &Player| p.eye() + Vec3::Y * PIVOT;
        let along = |at: Vec3, p: &Player| p.pivot.distance(at + p.look_rotation() * Vec3::NEG_Z * p.pivot.distance(at)) < 1e-4;
        // Behind: right behind the head, as far as the camera distance.
        let behind = PlayerSettings::default();
        let (at, p) = camera_after(None, 0.0, &behind, 0.0, 120);
        assert!(p.side == 0.0 && p.pivot.distance(head(&p)) < 1e-4 && (at - head(&p)).distance(Vec3::Z * 3.5) < 0.01, "behind: camera at {at}");
        // Aiming: over the right shoulder, in to the aiming distance.
        let (at, p) = camera_after(None, 0.0, &behind, 1.0, 120);
        let over = head(&p) + Vec3::X * behind.shoulder_offset;
        assert!(p.pivot.distance(over) < 1e-3 && (at - over).distance(Vec3::Z * behind.aim_distance) < 0.01, "aiming: camera at {at}");
        // (The crosshair's line from the camera through the pivot.)
        assert!(along(at, &p));
        // Kept over a shoulder: that one, as far out as set, aiming too.
        for (shoulder, way) in [(Shoulder::Right, 1.0), (Shoulder::Left, -1.0)] {
            let settings = PlayerSettings { shoulder, shoulder_offset: 0.5, ..default() };
            for aim in [0.0, 1.0] {
                let (at, p) = camera_after(None, 0.0, &settings, aim, 120);
                assert!((p.side - 0.5 * way).abs() < 1e-3 && along(at, &p), "{shoulder:?}, aim {aim}: {} to the side", p.side);
            }
        }
        // A wall 0.6 m to the right of the head: kept short of it, the
        // crosshair's line still from the camera through the pivot; come up
        // to it from all the way out, in at once; away from it, all the way
        // out.
        let (at, p) = camera_after(Some(0.6), 0.0, &behind, 1.0, 120);
        assert!((p.side - 0.4).abs() < 1e-3 && along(at, &p), "{} to the side by a wall 0.6 m off", p.side);
        let mut world = floor_world(Some(0.6));
        let mut p = third_person_at(&mut world, 0.0, 0.0);
        (p.yaw, p.pitch, p.aim, p.zoom, p.side) = (0.0, 0.0, 1.0, 1.5, behind.shoulder_offset);
        view(&mut p, &mut world, &behind, DT);
        assert!((p.side - 0.4).abs() < 1e-3, "{} to the side the frame the wall's there", p.side);
        let (_, p) = camera_after(Some(0.6), -2.0, &behind, 1.0, 120);
        assert!((p.side - behind.shoulder_offset).abs() < 1e-3);
        // First person: the eye.
        let mut world = floor_world(None);
        let mut p = third_person_at(&mut world, 0.0, 0.0);
        (p.third_person, p.aim) = (false, 1.0);
        assert_eq!(view(&mut p, &mut world, &behind, DT), p.eye());
        assert_eq!(p.side, 0.0);
    }

    #[test]
    fn aiming_in_third_person_it_faces_where_the_camera_looks_and_steps_sideways() {
        let mut world = floor_world(None);
        let settings = PlayerSettings::default();
        // Facing off to the left, the camera looking along -z, aiming and
        // pressing right: turned to face along -z, going along +x.
        let mut p = third_person_at(&mut world, 0.0, 0.0);
        (p.yaw, p.heading, p.aiming) = (0.0, 1.2, true);
        hold(&mut p, &mut world, &settings, MoveInput { dir: Vec2::X, ..default() }, 60);
        assert!(p.heading.abs() < 0.01, "heading {}", p.heading);
        assert!((p.vel.x - settings.walk_speed).abs() < 0.05 && p.vel.z.abs() < 0.05, "going {}", p.vel);
        // Back, still facing ahead.
        hold(&mut p, &mut world, &settings, MoveInput { dir: Vec2::NEG_Y, ..default() }, 60);
        assert!(p.heading.abs() < 0.01 && (p.vel.z - settings.walk_speed).abs() < 0.05, "heading {}, going {}", p.heading, p.vel);
        // Not aiming, it turns to run the way it's pressed.
        p.aiming = false;
        hold(&mut p, &mut world, &settings, MoveInput { dir: Vec2::X, ..default() }, 60);
        assert!(wrap(p.heading + FRAC_PI_2).abs() < 0.05, "heading {}", p.heading);
    }

    #[test]
    fn a_stick_pushed_part_of_the_way_walks_at_part_of_the_pace() {
        let mut world = floor_world(None);
        let settings = PlayerSettings::default();
        let mut p = third_person_at(&mut world, 0.0, 0.0);
        (p.yaw, p.heading, p.third_person) = (0.0, 0.0, false);
        hold(&mut p, &mut world, &settings, MoveInput { dir: Vec2::new(0.0, 0.5), ..default() }, 90);
        assert!((p.vel.z + 0.5 * settings.walk_speed).abs() < 0.05 && p.vel.x.abs() < 0.05, "going {}", p.vel);
        // All the way, and across as well (two keys held): no faster than
        // the pace.
        hold(&mut p, &mut world, &settings, MoveInput { dir: Vec2::ONE, ..default() }, 90);
        assert!((p.vel.length() - settings.walk_speed).abs() < 0.05, "going {}", p.vel);
    }

    #[test]
    fn middle_click_aims_magnifying_the_view_and_slowing_the_mouse_alike() {
        use bevy::ecs::system::RunSystemOnce;
        let app = |weapon: Weapon, player: Player| {
            let mut w = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(DT));
            w.insert_resource(time);
            let mut mouse = ButtonInput::<MouseButton>::default();
            mouse.press(MouseButton::Middle);
            w.insert_resource(mouse);
            w.insert_resource(GameState { menu_open: false, ..default() });
            w.insert_resource(PlayerSettings { weapon, ..default() });
            w.insert_resource(player);
            w.insert_resource(bevy::input::mouse::AccumulatedMouseMotion { delta: Vec2::new(10.0, 0.0) });
            w.insert_resource(crate::gravity::Grip::default());
            w
        };
        let frames = (AIM_TIME / DT).ceil() as usize;
        // The railgun, in first person: all the way in after the aim's
        // time, its scope's zoom; the view that much narrower (as the
        // tangents of half of it go) and the mouse turning that much slower.
        let mut w = app(Weapon::Rail, Player::default());
        for _ in 0..frames {
            w.run_system_once(aim).unwrap();
        }
        let s = w.resource::<PlayerSettings>().clone();
        let p = w.resource::<Player>();
        assert!(p.aiming && p.aim == 1.0 && p.magnified() == s.scope_zoom, "aim {}, zoom {}", p.aim, p.magnified());
        let tan = |deg: f32| (deg.to_radians() * 0.5).tan();
        assert!((tan(s.fov) / tan(p.fov(s.fov)) - s.scope_zoom).abs() < 1e-4);
        let yaw = p.yaw;
        w.run_system_once(mouse_look).unwrap();
        let turned = yaw - w.resource::<Player>().yaw;
        assert!((turned - 10.0 * s.sensitivity * 0.002 / s.scope_zoom).abs() < 1e-6, "turned {turned}");
        // Let go: back out as quickly.
        w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Middle);
        for _ in 0..frames {
            w.run_system_once(aim).unwrap();
        }
        let p = w.resource::<Player>();
        assert!(!p.aiming && p.aim == 0.0 && p.magnified() == 1.0 && p.fov(s.fov) == s.fov);
        // In third person, no further in than down the sights.
        let mut w = app(Weapon::Rail, Player { third_person: true, ..default() });
        for _ in 0..frames {
            w.run_system_once(aim).unwrap();
        }
        assert_eq!(w.resource::<Player>().magnified(), s.aim_zoom);
        // Not with the gravity gun (whose middle click freezes), nor lying
        // limp, nor with the mouse busy with a menu.
        let mut cases = vec![app(Weapon::Gravity, Player::default()), app(Weapon::Gun, Player { limp: true, ..default() }), app(Weapon::Gun, Player::default())];
        cases[2].resource_mut::<GameState>().menu_open = true;
        for mut w in cases {
            w.run_system_once(aim).unwrap();
            assert!(!w.resource::<Player>().aiming && w.resource::<Player>().aim == 0.0);
        }
    }

    /// Gliding from high over the floor, ahead along -z at `speed`.
    fn gliding(speed: f32) -> (Player, CollisionWorld, PlayerSettings) {
        let world = floor_world(None);
        let mut p = Player::default();
        p.place(Vec3::new(0.0, 600.0, 0.0), Vec3::NEG_Z);
        p.vel = Vec3::NEG_Z * speed;
        p.glider = Some(Glider::new(p.yaw));
        (p, world, PlayerSettings { glider: true, ..default() })
    }

    #[test]
    fn the_glider_glides_as_far_as_its_ratio_says() {
        for ratio in [6.0, 8.0, 14.0] {
            let (mut p, mut w, mut settings) = gliding(12.0);
            settings.glide_ratio = ratio;
            // Settled into its glide, looking at the horizon: so far on for
            // each metre down.
            hold(&mut p, &mut w, &settings, MoveInput::default(), 600);
            let a = p.pos;
            hold(&mut p, &mut w, &settings, MoveInput::default(), 600);
            let b = p.pos;
            let glide = Vec2::new(b.x - a.x, b.z - a.z).length() / (a.y - b.y);
            assert!((glide / ratio - 1.0).abs() < 0.15, "ratio {ratio}: glides {glide:.2} to 1");
            // About as fast as a wing that size holds that weight up at.
            let lift = Glider::coefficients(Glider::best(ratio), ratio).0;
            let speed = (2.0 * PILOT * gee() / (AIR_DENSITY * settings.wing_area * lift)).sqrt();
            assert!((p.vel.length() / speed - 1.0).abs() < 0.2, "ratio {ratio}: {} m/s, not {speed}", p.vel.length());
        }
    }

    #[test]
    fn the_glider_turns_by_banking_and_stalls_nose_high() {
        let (mut p, mut w, settings) = gliding(15.0);
        hold(&mut p, &mut w, &settings, MoveInput::default(), 300);
        // Looking a quarter turn to the left: it banks left and comes round.
        p.yaw += FRAC_PI_2;
        let mut banked: f32 = 0.0;
        for _ in 0..360 {
            step(&mut p, &mut w, &settings, MoveInput::default(), DT);
            banked = banked.max(p.glider.unwrap().bank);
        }
        let heading = p.glider.unwrap().heading;
        assert!(banked > 0.3, "banked {banked}");
        assert!(wrap(heading - p.yaw).abs() < 0.15, "heading {heading}, looking {}", p.yaw);
        // Gliding level it sinks gently; looking well up, it slows, stalls
        // and sinks a good deal faster.
        hold(&mut p, &mut w, &settings, MoveInput::default(), 300);
        let gentle = -p.vel.y;
        p.pitch = 1.0;
        hold(&mut p, &mut w, &settings, MoveInput::default(), 420);
        let g = p.glider.unwrap();
        assert!(g.attack > STALL && -p.vel.y > gentle * 1.5, "attack {}, sinking {} (was {gentle})", g.attack, -p.vel.y);
        // Folded, it falls.
        p.glider = None;
        let was = p.vel.y;
        hold(&mut p, &mut w, &settings, MoveInput::default(), 30);
        assert!(p.vel.y < was - 8.0, "{} from {was}", p.vel.y);
    }

    fn surfing() -> PlayerSettings {
        PlayerSettings { surfboard: true, ..default() }
    }

    /// With the dash on, going the way the body faces.
    fn dashing() -> PlayerSettings {
        PlayerSettings { dash: true, dash_mode: DashMode::Facing, ..surfing() }
    }

    /// Run `frames` steps of `input`.
    fn hold(p: &mut Player, world: &mut CollisionWorld, settings: &PlayerSettings, input: MoveInput, frames: usize) {
        for _ in 0..frames {
            step(p, world, settings, input, DT);
        }
    }

    /// Someone on the surfboard over [`floor_world`] at `(x, z)`, settled on
    /// its hover, facing (and looking) along -z.
    fn riding_at(world: &mut CollisionWorld, settings: &PlayerSettings, x: f32, z: f32) -> Player {
        let mut p = Player { pos: Vec3::new(x, HALF + RADIUS + 0.01, z), ..default() };
        hold(&mut p, world, settings, MoveInput { board: true, ..default() }, 400);
        p
    }

    #[test]
    fn the_surfboard_floats_at_its_height() {
        // Brought out on the floor, it springs up to its height, bounces a
        // little and settles there.
        let mut world = floor_world(None);
        for (hover_height, hover_bounce) in [(0.45, 1.1), (0.2, 2.5), (1.0, 0.6)] {
            let settings = PlayerSettings { hover_height, hover_bounce, ..surfing() };
            let p = riding_at(&mut world, &settings, 0.0, 0.0);
            let gap = p.hover.expect("over the floor");
            assert!((gap - hover_height).abs() < 0.01, "{hover_height} m at {hover_bounce} Hz: floats {gap:.3} m up");
            assert!(p.vel.length() < 0.02 && !p.grounded, "{hover_height} m at {hover_bounce} Hz: still moving {}", p.vel);
        }
    }

    #[test]
    fn the_surfboard_rises_and_sinks_only_so_far() {
        // Going forwards looking up, it floats higher; looking down, lower:
        // by the lift over the hover's stiffness. Lifting as hard as it can,
        // less than gravity, it may bounce out of the hover's reach, but not
        // far, and comes back.
        let mut world = floor_world(None);
        for (pitch, board_lift) in [(0.8, 0.6), (-0.8, 0.6), (1.2, 0.95), (-0.15, 0.6)] {
            let settings = PlayerSettings { board_lift, ..surfing() };
            let mut p = riding_at(&mut world, &settings, 0.0, 70.0);
            p.pitch = pitch;
            let ahead = MoveInput { dir: Vec2::Y, board: true, ..default() };
            let k = (TAU * settings.hover_bounce).powi(2);
            let reach = settings.hover_height + gee() / k;
            let lift = if pitch.abs() > 0.7 { pitch.signum() * board_lift * gee() } else { 0.0 };
            let mut range = (f32::INFINITY, 0.0f32);
            for _ in 0..600 {
                step(&mut p, &mut world, &settings, ahead, DT);
                let gap = p.pos.y - (HALF + RADIUS);
                range = (range.0.min(gap), range.1.max(gap));
            }
            assert!(range.0 > 0.05 && range.1 < reach + 0.1, "pitch {pitch} lift {board_lift}: {range:.3?} m up");
            let (gap, want) = (p.hover.unwrap_or_default(), settings.hover_height + lift / k);
            assert!((gap - want).abs() < 0.02, "pitch {pitch} lift {board_lift}: floats {gap:.3} m up, not {want:.3}");
        }
    }

    #[test]
    fn landing_on_the_surfboard_is_soft() {
        // Jumping off it, or dropping onto it from higher up, the hover
        // catches the board before it hits the ground, and settles (a
        // stiff, low hover only catches jumps).
        let mut world = floor_world(None);
        let (jump, both) = (&[None][..], &[None, Some(3.0)][..]);
        for (hover_height, hover_bounce, drops) in [(0.45, 1.1, both), (0.2, 2.5, jump), (1.0, 0.6, both)] {
            let settings = PlayerSettings { hover_height, hover_bounce, ..surfing() };
            for &drop in drops {
                let mut p = riding_at(&mut world, &settings, 0.0, 0.0);
                let board = MoveInput { board: true, ..default() };
                match drop {
                    None => hold(&mut p, &mut world, &settings, MoveInput { up: true, jump: true, ..board }, 1),
                    Some(h) => p.pos.y += h,
                }
                let mut lowest = f32::INFINITY;
                for _ in 0..600 {
                    hold(&mut p, &mut world, &settings, board, 1);
                    lowest = lowest.min(p.pos.y - (HALF + RADIUS));
                }
                assert!(lowest > 0.0, "{hover_height} m at {hover_bounce} Hz, {drop:?}: hit the ground");
                let gap = p.hover.unwrap_or_default();
                assert!((gap - hover_height).abs() < 0.01, "{hover_height} m, {drop:?}: settled {gap:.3} m up");
            }
        }
    }

    #[test]
    fn the_surfboard_is_fast_and_glides() {
        // Thrust takes it to its top speed (quicker with Shift); let go, it
        // glides on, slowing only by its friction.
        let mut world = floor_world(None);
        for (board_thrust, board_friction, sprint) in [(20.0, 2.0, false), (8.0, 0.5, false), (20.0, 2.0, true)] {
            let settings = PlayerSettings { board_thrust, board_friction, ..surfing() };
            let mut p = riding_at(&mut world, &settings, 0.0, 95.0);
            let boost = if sprint { BOOST } else { 1.0 };
            let top = settings.board_speed * boost;
            let ahead = MoveInput { dir: Vec2::Y, sprint, board: true, ..default() };
            let mut t = 0.0;
            while ground_speed(&p) < top - 0.01 {
                step(&mut p, &mut world, &settings, ahead, DT);
                t += DT;
                assert!(t < 5.0, "thrust {board_thrust}: never got going");
            }
            let want = top / (board_thrust * boost - board_friction);
            assert!((t - want).abs() < 2.5 * DT, "thrust {board_thrust}: top speed after {t:.3} s, not {want:.3}");
            hold(&mut p, &mut world, &settings, ahead, 30);
            assert!((ground_speed(&p) - top).abs() < 0.01, "thrust {board_thrust}: {} m/s", ground_speed(&p));
            let mut t = 0.0;
            while ground_speed(&p) > 0.01 {
                step(&mut p, &mut world, &settings, MoveInput { board: true, ..default() }, DT);
                t += DT;
                assert!(t < 40.0, "friction {board_friction}: never stopped");
            }
            let want = top / board_friction;
            assert!((t - want).abs() < 3.0 * DT, "friction {board_friction}: stopped after {t:.2} s, not {want:.2}");
        }
    }

    #[test]
    fn jumping_again_in_mid_air_dashes() {
        // With the dash on (facing), on foot or on the board, first or
        // third person: jump, and jump again in mid-air to dash the way the
        // body faces (in first person, where it looks), level, for the dash
        // time. Once until landing.
        let mut world = floor_world(None);
        let settings = dashing();
        for (third_person, board) in [(false, false), (true, false), (false, true), (true, true)] {
            let label = format!("third person {third_person}, board {board}");
            let mut p = match board {
                true => riding_at(&mut world, &settings, 0.0, 0.0),
                false => third_person_at(&mut world, 0.0, 0.0),
            };
            p.third_person = third_person;
            (p.yaw, p.heading) = (0.0, 0.5);
            let facing = if third_person { 0.5f32 } else { 0.0 };
            let facing = Vec3::new(-facing.sin(), 0.0, -facing.cos());
            let jump = MoveInput { up: true, jump: true, board, ..default() };
            let coast = MoveInput { board, ..default() };
            hold(&mut p, &mut world, &settings, jump, 1);
            hold(&mut p, &mut world, &settings, coast, 12);
            assert!(p.vel.y > 0.0 && !p.grounded && p.hover.is_none(), "{label}: didn't jump");
            let start = p.pos;
            hold(&mut p, &mut world, &settings, jump, 1);
            let mut t = DT;
            while p.dash > 0.0 {
                assert_eq!(p.pos.y, start.y, "{label}: not level");
                hold(&mut p, &mut world, &settings, coast, 1);
                t += DT;
            }
            let moved = p.pos - start;
            let want = settings.dash_speed * settings.dash_time;
            assert!((t - settings.dash_time).abs() < 1.5 * DT, "{label}: dashed for {t:.3} s");
            assert!((moved.dot(facing) - want).abs() < settings.dash_speed * DT + 0.01, "{label}: dashed {moved}");
            assert!(moved.reject_from(facing).length() < 0.05, "{label}: dashed {moved}, not along {facing}");
            // Once only, until landing; then again.
            hold(&mut p, &mut world, &settings, jump, 1);
            assert_eq!(p.dash, 0.0, "{label}: dashed twice");
            for _ in 0..300 {
                hold(&mut p, &mut world, &settings, coast, 1);
                if p.grounded || p.hover.is_some() {
                    break;
                }
            }
            hold(&mut p, &mut world, &settings, jump, 1);
            hold(&mut p, &mut world, &settings, coast, 12);
            hold(&mut p, &mut world, &settings, jump, 1);
            assert!(p.dash > 0.0, "{label}: no dash after landing");
        }
        // With the dash off (even on the board), a second jump does nothing;
        // on, it dashes without the board.
        for (settings, dashes) in [(surfing(), false), (PlayerSettings::default(), false), (PlayerSettings { dash: true, ..default() }, true)] {
            let mut p = third_person_at(&mut world, 0.0, 0.0);
            let jump = MoveInput { up: true, jump: true, ..default() };
            hold(&mut p, &mut world, &settings, jump, 1);
            hold(&mut p, &mut world, &settings, MoveInput::default(), 12);
            hold(&mut p, &mut world, &settings, jump, 1);
            assert_eq!(p.dash > 0.0, dashes, "board {} dash {}", settings.surfboard, settings.dash);
        }
    }

    #[test]
    fn the_dash_waits_out_its_cooldown() {
        // Jump held all along (on the ground it jumps, in the air it asks
        // to dash): after the first dash and landing, the next starts as
        // soon as the cooldown since the first one's start allows.
        let mut world = floor_world(None);
        let jump = MoveInput { up: true, jump: true, ..default() };
        for cooldown in [0.0, 1.0, 2.0] {
            let settings = PlayerSettings { dash: true, dash_cooldown: cooldown, ..default() };
            let mut p = third_person_at(&mut world, 0.0, 0.0);
            hold(&mut p, &mut world, &settings, jump, 1);
            hold(&mut p, &mut world, &settings, MoveInput::default(), 12);
            hold(&mut p, &mut world, &settings, jump, 1);
            assert!(p.dash > 0.0, "cooldown {cooldown}: no first dash");
            let (mut t, mut landed) = (0.0, false);
            while p.dash > 0.0 || !landed {
                hold(&mut p, &mut world, &settings, MoveInput::default(), 1);
                (t, landed) = (t + DT, landed || p.grounded);
                assert!(t < 5.0, "cooldown {cooldown}: never landed");
            }
            while p.dash <= 0.0 {
                hold(&mut p, &mut world, &settings, jump, 1);
                t += DT;
                assert!(t < 5.0, "cooldown {cooldown}: never dashed again");
            }
            // (Without a cooldown, as soon as it's off the ground again.)
            let soonest = if cooldown > 0.0 { cooldown } else { 0.4 };
            assert!(t > soonest - 1e-3 && t < soonest + 0.4, "cooldown {cooldown}: dashed again after {t:.3} s");
        }
    }

    #[test]
    fn the_water_gives_the_dash_back() {
        // A pool 3 m deep: in the water, the dash comes back as on the
        // ground; out of it straight into the air, a jump dashes.
        let quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| [[a, b, c], [a, c, d]];
        let at = |x: f32, z: f32| Vec3::new(x, -3.0, z);
        let tris = quad(at(-50.0, -50.0), at(-50.0, 50.0), at(50.0, 50.0), at(50.0, -50.0)).to_vec();
        let mut world = CollisionWorld::new(tris, 2.0);
        world.water = -0.3;
        let settings = PlayerSettings { dash: true, ..default() };
        let jump = MoveInput { up: true, jump: true, ..default() };
        for swum in [false, true] {
            let mut p = Player { pos: Vec3::new(0.0, -1.5, 0.0), ..default() };
            if swum {
                hold(&mut p, &mut world, &settings, MoveInput::default(), 1);
                assert!(p.swimming);
            }
            (p.pos, p.vel) = (Vec3::new(0.0, 6.0, 0.0), Vec3::ZERO);
            hold(&mut p, &mut world, &settings, jump, 1);
            assert_eq!(p.dash > 0.0, swum, "swum {swum}: dash {}", p.dash);
        }
    }

    #[test]
    fn look_and_keys_dashes_blend() {
        // Where the camera looks (pitch and all) with W or nothing, back
        // along it with S, level to the side with A and D; W and D halfway
        // between the look and the right.
        let (yaw, pitch) = (0.3f32, 0.4f32);
        let look = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0) * Vec3::NEG_Z;
        let right = Quat::from_rotation_y(yaw) * Vec3::X;
        let ahead = Quat::from_rotation_y(yaw) * Vec3::NEG_Z;
        let way = |x: f32, y: f32| DashMode::LookKeys.way(look, yaw, ahead, Vec2::new(x, y));
        assert!(way(0.0, 0.0).distance(look) < 1e-5 && way(0.0, 1.0).distance(look) < 1e-5);
        assert!(way(0.0, -1.0).distance(-look) < 1e-5);
        assert!(way(1.0, 0.0).distance(right) < 1e-5 && way(-1.0, 0.0).distance(-right) < 1e-5);
        let between = way(1.0, 1.0);
        assert!((between.angle_between(look) - between.angle_between(right)).abs() < 1e-4, "{between}");
        assert!((between.angle_between(look) - std::f32::consts::FRAC_PI_4).abs() < 1e-4);
        // In play: the dash goes that way.
        let mut world = floor_world(None);
        let settings = PlayerSettings { dash: true, ..default() };
        assert_eq!(settings.dash_mode, DashMode::LookKeys);
        let mut p = third_person_at(&mut world, 0.0, 0.0);
        (p.third_person, p.yaw, p.pitch) = (false, yaw, pitch);
        hold(&mut p, &mut world, &settings, MoveInput { up: true, jump: true, ..default() }, 1);
        hold(&mut p, &mut world, &settings, MoveInput::default(), 12);
        hold(&mut p, &mut world, &settings, MoveInput { dir: Vec2::new(1.0, 1.0), up: true, jump: true, ..default() }, 1);
        assert!(p.dash > 0.0 && p.dash_dir.distance(between) < 1e-4, "dashing along {}", p.dash_dir);
        // (Names as the harness gives them.)
        assert_eq!([DashMode::named("look+keys"), DashMode::named("LOOK"), DashMode::named("off")], [Some(DashMode::LookKeys), Some(DashMode::Look), None]);
    }

    #[test]
    fn the_dash_goes_the_way_it_is_set_to() {
        // Look: where the camera looks, up and down too. Keys: level, the way
        // the keys point (here, right of the view). Off: no dash at all.
        let mut world = floor_world(None);
        for dash in [Some(DashMode::Look), Some(DashMode::Keys), None] {
            let settings = PlayerSettings { dash: dash.is_some(), dash_mode: dash.unwrap_or_default(), ..surfing() };
            let mut p = third_person_at(&mut world, 0.0, 0.0);
            (p.third_person, p.yaw, p.pitch) = (false, 0.3, 0.4);
            hold(&mut p, &mut world, &settings, MoveInput { up: true, jump: true, ..default() }, 1);
            hold(&mut p, &mut world, &settings, MoveInput::default(), 12);
            let start = p.pos;
            hold(&mut p, &mut world, &settings, MoveInput { dir: Vec2::X, up: true, jump: true, ..default() }, 1);
            let want = match dash {
                Some(DashMode::Look) => p.look_rotation() * Vec3::NEG_Z,
                Some(DashMode::Keys) => Quat::from_rotation_y(0.3) * Vec3::X,
                _ => {
                    assert_eq!(p.dash, 0.0, "dashed with the dash off");
                    continue;
                }
            };
            assert!(p.dash > 0.0 && p.dash_dir.distance(want) < 1e-4, "{dash:?}: dashing {} along {}", p.dash, p.dash_dir);
            while p.dash > 0.0 {
                hold(&mut p, &mut world, &settings, MoveInput::default(), 1);
            }
            let moved = p.pos - start;
            assert!(moved.normalize().distance(want) < 0.01, "{dash:?}: dashed {moved}, not along {want}");
        }
    }

    /// Someone standing at `(x, z)` on `world` in first person, riding a
    /// javelin thrown from the eye along `dir` at `speed` (falling at
    /// 12 m/s²), its speed changing at `accel`.
    fn riding_javelin(world: &mut CollisionWorld, x: f32, z: f32, dir: Vec3, speed: f32, accel: f32) -> Player {
        let mut p = third_person_at(world, x, z);
        p.third_person = false;
        let eye = p.eye();
        let throw = crate::javelin::Throw { origin: eye, vel: dir.normalize() * speed, gravity: 12.0 };
        let flight = Flight::new(world, throw, -50.0);
        p.sling = Some(Sling { flight, s: 0.0, speed, accel, offset: p.pos - eye });
        p
    }

    #[test]
    fn riding_a_javelin_keeps_to_its_arc() {
        // Thrown up and ahead over open ground: the eye keeps to the arc, as
        // far along it as the speed (changing at its rate) has taken it.
        let mut world = floor_world(None);
        let settings = PlayerSettings::default();
        let ride = MoveInput { sling: true, ..default() };
        for accel in [0.0, 8.0, -5.0] {
            let mut p = riding_javelin(&mut world, 0.0, 0.0, Vec3::new(0.0, 0.6, -1.0), 20.0, accel);
            for k in 1..=40 {
                step(&mut p, &mut world, &settings, ride, DT);
                let sl = p.sling.as_ref().expect("still riding");
                let k = k as f32;
                let want = 20.0 * k * DT + accel * DT * DT * k * (k + 1.0) / 2.0;
                assert!((sl.s - want).abs() < 1e-3, "accel {accel}: {} m along after {k} frames, not {want}", sl.s);
                assert!(p.eye().distance(sl.flight.at(sl.s)) < 1e-3, "accel {accel}: eye off the arc at {}", p.eye());
                assert!(p.vel.distance(sl.flight.direction(sl.s) * sl.speed) < 1e-3, "accel {accel}: going {}", p.vel);
            }
        }
    }

    #[test]
    fn letting_go_of_a_javelin_flies_on() {
        // Let go of in mid-air, the ride ends going as fast as it was, along
        // the arc; the body keeps that speed through the air (no keys held)
        // and stops once it lands.
        let mut world = floor_world(None);
        let settings = PlayerSettings::default();
        let mut p = riding_javelin(&mut world, 0.0, 0.0, Vec3::new(0.0, 0.6, -1.0), 20.0, 0.0);
        hold(&mut p, &mut world, &settings, MoveInput { sling: true, ..default() }, 20);
        hold(&mut p, &mut world, &settings, MoveInput::default(), 1);
        let end = p.sling_end.take().expect("let go");
        assert!(!end.arrived && p.sling.is_none() && p.coast);
        assert!(p.vel.distance(end.sling.flight.direction(end.sling.s) * 20.0) < 1e-3, "let go at {}", p.vel);
        let flat = ground_speed(&p);
        let mut frames = 0;
        while !p.grounded {
            assert!((ground_speed(&p) - flat).abs() < 1e-3, "slowed to {} in the air", ground_speed(&p));
            step(&mut p, &mut world, &settings, MoveInput::default(), DT);
            frames += 1;
            assert!(frames < 600, "never landed");
        }
        hold(&mut p, &mut world, &settings, MoveInput::default(), 60);
        assert!(!p.coast && ground_speed(&p) < 0.1, "still going {} after landing", ground_speed(&p));
    }

    #[test]
    fn a_ridden_javelin_ends_at_walls_stalls_and_obstacles() {
        let ride = MoveInput { sling: true, ..default() };
        let settings = PlayerSettings::default();
        let until_done = |p: &mut Player, world: &mut CollisionWorld| {
            for _ in 0..300 {
                step(p, world, &settings, ride, DT);
                if p.sling.is_none() {
                    break;
                }
            }
            p.sling_end.take().expect("the ride ended")
        };
        // Into a wall across x = 15: the tip gets there, and sticks.
        let mut world = floor_world(Some(15.0));
        let mut p = riding_javelin(&mut world, 0.0, 0.0, Vec3::new(1.0, 0.3, 0.0), 20.0, 0.0);
        let end = until_done(&mut p, &mut world);
        assert!(end.arrived && end.sling.flight.hit.is_some(), "never got to the wall");
        assert!((end.sling.tip().x - 15.0).abs() < 0.01, "the tip got to {}", end.sling.tip());
        // Slowing down hard, it stalls in mid-air and lets go, standing still.
        let mut p = riding_javelin(&mut world, 0.0, 0.0, Vec3::new(1.0, 0.3, 0.0), 20.0, -60.0);
        let end = until_done(&mut p, &mut world);
        assert!(!end.arrived && end.sling.speed == 0.0 && p.vel.length() < 1e-3, "stalled going {}", p.vel);
        assert!(end.sling.s > 3.0 && end.sling.s < 3.5, "stalled {} m along", end.sling.s);
        // Over a wall the javelin clears but the body doesn't: let go there.
        let mut world = floor_world(Some(8.0));
        let mut p = riding_javelin(&mut world, 0.0, 0.0, Vec3::new(0.927, 0.375, 0.0), 20.0, 0.0);
        let end = until_done(&mut p, &mut world);
        assert!(!end.arrived && end.sling.flight.hit.is_some_and(|(n, _)| n.y > 0.5), "the javelin went over");
        assert!(p.pos.x < 8.0 - RADIUS + 0.02, "the body went through the wall to {}", p.pos);
    }

    #[test]
    fn the_surfboard_floats_over_kerbs_and_cubes() {
        // A kerb lower than the hover passes under it without a touch or a
        // slowing; the hover rises over it and down again.
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (h, near, far) = (0.3, -10.0, -30.0);
        let (a, b, c, d) = (at(-100.0, 0.0, -100.0), at(100.0, 0.0, -100.0), at(100.0, 0.0, 100.0), at(-100.0, 0.0, 100.0));
        let mut tris = vec![[a, c, b], [a, d, c]];
        let (a, b, c, d) = (at(-100.0, h, near), at(100.0, h, near), at(100.0, h, far), at(-100.0, h, far));
        tris.extend([[a, b, c], [a, c, d]]);
        for (z, out) in [(near, 1.0), (far, -1.0)] {
            let (e, f, g, k) = (at(-100.0, 0.0, z), at(100.0, 0.0, z), at(100.0, h, z), at(-100.0, h, z));
            tris.extend(if out > 0.0 { [[e, f, g], [e, g, k]] } else { [[e, g, f], [e, k, g]] });
        }
        let mut world = CollisionWorld::new(tris, 2.0);
        let settings = surfing();
        let mut p = riding_at(&mut world, &settings, 0.0, 30.0);
        let ahead = MoveInput { dir: Vec2::Y, board: true, ..default() };
        while p.pos.z > 5.0 {
            step(&mut p, &mut world, &settings, ahead, DT);
        }
        let mut highest = 0.0f32;
        while p.pos.z > far - 5.0 {
            step(&mut p, &mut world, &settings, ahead, DT);
            assert!(p.contacts.is_empty(), "touched {:?} at {}", p.contacts[0].normal, p.pos);
            assert!((ground_speed(&p) - settings.board_speed).abs() < 0.3, "slowed to {} at {}", ground_speed(&p), p.pos);
            highest = highest.max(p.pos.y - (HALF + RADIUS));
            if p.pos.z < far + 2.0 && p.pos.z > far + 1.0 {
                assert!((p.hover.unwrap_or_default() - settings.hover_height).abs() < 0.08, "{:?} over the kerb", p.hover);
            }
        }
        assert!(highest > h + 0.8 * settings.hover_height, "only rose to {highest:.2} m");
        // Over a cube, it floats on the cube and weighs it down.
        let mut world = floor_world(None);
        let half = Vec3::splat(0.5);
        world.boxes_mut().push(Obb { pos: at(0.0, 0.5, 0.0), rot: Quat::IDENTITY, half, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 30.0, form: crate::collision::Form::Cuboid });
        let mut p = Player { pos: at(0.0, 1.0 + HALF + RADIUS + 0.01, 0.0), ..default() };
        hold(&mut p, &mut world, &settings, MoveInput { board: true, ..default() }, 400);
        assert!((p.hover.unwrap_or_default() - settings.hover_height).abs() < 0.01, "{:?} over the cube", p.hover);
        assert!(p.touches.iter().any(|t| t.body == 0 && t.normal.y > 0.99), "{:?}", p.touches);
    }

    #[test]
    fn walking_along_wall_tops_goes_straight() {
        // Along the top of each wall, close to one of its edges.
        for tiling in TILINGS {
            let (maze, mut world) = maze_2d(tiling);
            let geo = &maze.geo;
            for (li, link) in geo.links.iter().enumerate().filter(|(li, _)| !maze.open[*li]) {
                let cell = &geo.cells[link.cells[0] as usize];
                let face = &cell.faces[link.faces[0] as usize];
                // This cell's half of the wall is `band` wide; start 8 cm from its edge.
                let band = (1.0 - SHRINK) * (link.point - cell.center).dot(face.normal);
                let start = link.point - face.normal * (band - 0.08) + Vec3::Y * (WALL + HALF + RADIUS);
                let to = face.verts[0] - link.point;
                let stray = walk(&mut world, start, to.normalize(), 0.5 * to.length());
                assert!(stray < 1e-3, "{tiling:?} wall {li}: strayed {stray}");
            }
        }
    }

    /// Bodies on worlds whose masses pull ([`crate::procedural::pull`]):
    /// round balls, over blocks' edges and round rings, along beams, inside
    /// shells, and from one to another.
    mod round {
        use super::*;
        use crate::procedural::pull::{Core, Field, Mass};
        use crate::procedural::{PlanetoidSettings, Shell};

        /// A triangle of `m`'s surface facing out of it (as the worlds'
        /// do: rays see it from outside).
        fn outward(m: &Mass, [a, b, c]: [Vec3; 3]) -> [Vec3; 3] {
            let (mid, n) = ((a + b + c) / 3.0, (b - a).cross(c - a));
            if m.over(mid + n * 1e-3).0 >= m.over(mid - n * 1e-3).0 { [a, b, c] } else { [a, c, b] }
        }

        /// The smooth surface of a mass that a ray out from its middle
        /// meets once (a ball, a block, a drum), in triangles: `n` by `n`
        /// on each face of a cube about it, pushed out onto it.
        fn hull(m: &Mass, n: usize) -> Vec<[Vec3; 3]> {
            let on = |dir: Vec3| {
                let (mut lo, mut hi) = (0.0, m.reach() + 1.0);
                for _ in 0..40 {
                    let mid = (lo + hi) * 0.5;
                    if m.over(m.at + dir * mid).0 < 0.0 { lo = mid } else { hi = mid }
                }
                m.at + dir * hi
            };
            let mut tris = Vec::new();
            for axis in 0..3 {
                for sign in [-1.0, 1.0] {
                    let corner = |i: usize, j: usize| {
                        let mut d = Vec3::ZERO;
                        (d[axis], d[(axis + 1) % 3], d[(axis + 2) % 3]) = (sign, i as f32 / n as f32 * 2.0 - 1.0, j as f32 / n as f32 * 2.0 - 1.0);
                        on(m.rot * d.normalize())
                    };
                    for i in 0..n {
                        for j in 0..n {
                            let (a, b, c, d) = (corner(i, j), corner(i + 1, j), corner(i + 1, j + 1), corner(i, j + 1));
                            tris.extend([outward(m, [a, b, c]), outward(m, [a, c, d])]);
                        }
                    }
                }
            }
            tris
        }

        /// A ring's surface in triangles, `n` round it and `k` round its
        /// tube.
        fn torus(m: &Mass, n: usize, k: usize) -> Vec<[Vec3; 3]> {
            let Core::Ring { radius } = m.core else { panic!("not a ring") };
            let at = |i: usize, j: usize| {
                let (u, v) = (TAU * i as f32 / n as f32, TAU * j as f32 / k as f32);
                let out = Vec3::new(u.cos(), 0.0, u.sin());
                m.at + m.rot * (out * (radius + m.radius * v.cos()) + Vec3::Y * (m.radius * v.sin()))
            };
            let mut tris = Vec::new();
            for i in 0..n {
                for j in 0..k {
                    let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
                    tris.extend([outward(m, [a, b, c]), outward(m, [a, c, d])]);
                }
            }
            tris
        }

        /// A world of `masses`, their surfaces as `tris`, each pulling.
        fn made(masses: Vec<Mass>, tris: Vec<[Vec3; 3]>) -> CollisionWorld {
            let mut world = CollisionWorld::new(tris, 2.0);
            world.pull = Field::new(masses);
            world
        }

        /// One smooth ball of radius `r` at the middle of the world.
        fn ball(r: f32) -> CollisionWorld {
            let m = Mass::ball(Vec3::ZERO, r);
            made(vec![m], hull(&m, 24))
        }

        /// A planetoid world made as the game makes one, and its collision
        /// world with its pull.
        fn planetoids(s: PlanetoidSettings, seed: u64) -> (procedural::World, CollisionWorld) {
            let w = procedural::generate(&ProcSettings { kind: Kind::Planetoids, planetoids: s, ..default() }, seed).expect("world");
            let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
            world.pull = w.pull.clone();
            (w, world)
        }

        /// Smooth round planetoids, as many as asked, `size` across.
        fn smooth(count: u32, size: f32) -> PlanetoidSettings {
            PlanetoidSettings { count, size, variety: 0.0, shapes: 0.0, bumps: 0.0, trees: 0.0, ..default() }
        }

        /// Someone on foot put over the ground at `at` (its frame upright
        /// there first), facing along `facing`, and let settle on it.
        fn stood(world: &mut CollisionWorld, at: Vec3, facing: Vec3, settings: &PlayerSettings) -> Player {
            let pull = world.pull.at(at);
            let mut p = Player::default();
            p.frame.snap(pull.up);
            p.place(at - pull.up * pull.height + pull.up * (HALF + RADIUS + EYE + 0.02), facing);
            hold(&mut p, world, settings, MoveInput::default(), 30);
            assert!(p.grounded, "not standing at {at}: at {} going {}", p.pos, p.vel);
            p
        }

        /// How high the body's middle is over the nearest surface, less how
        /// high it is standing on it.
        fn off_the_ground(world: &CollisionWorld, p: &Player) -> f32 {
            world.pull.height(p.pos) - (HALF + RADIUS)
        }

        /// The angle between two ways (radians), however small.
        fn apart(a: Vec3, b: Vec3) -> f32 {
            a.cross(b).length().atan2(a.dot(b))
        }

        #[test]
        fn walking_all_the_way_round_a_ball_comes_back_where_it_started() {
            // Due ahead from the top, over the side, under it and up again:
            // on its feet, at walking pace, keeping to the same great circle.
            // In first person, and in third (the body steered the way the
            // view looks).
            let r = 16.0;
            let mut world = ball(r);
            let settings = PlayerSettings::default();
            for third_person in [false, true] {
                let mut p = stood(&mut world, Vec3::Y * r, Vec3::NEG_Z, &settings);
                p.third_person = third_person;
                let start = p.pos;
                let (mut round, mut last, mut t) = (0.0, start, 0.0);
                let mut second = (0.0, 0);
                while round < TAU {
                    step(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, ..default() }, DT);
                    let went = apart(last, p.pos);
                    (round, last, t) = (round + went, p.pos, t + DT);
                    let label = format!("third person {third_person}, {:.0}° round at {}", round.to_degrees(), p.pos);
                    assert!(p.grounded && off_the_ground(&world, &p).abs() < 0.03, "{label}: off the ground by {}", off_the_ground(&world, &p));
                    assert!(p.pos.x.abs() < 0.05, "{label}: strayed");
                    // (A little faster for a moment over each crease between
                    // its facets, as over any in a level world; over each
                    // second, at its pace.)
                    if t > 0.5 {
                        assert!((p.ground_speed() - settings.walk_speed).abs() < 0.25, "{label}: going {}", p.ground_speed());
                        second = (second.0 + went * (r + HALF + RADIUS), second.1 + 1);
                        if second.1 == 60 {
                            assert!((second.0 - settings.walk_speed).abs() < 0.1, "{label}: went {} m in a second", second.0);
                            second = (0.0, 0);
                        }
                    }
                    assert!(t < 40.0, "{label}: never got round");
                }
                let want = TAU * (r + HALF + RADIUS) / settings.walk_speed;
                assert!(p.pos.distance(start) < 0.1 && (t - want).abs() < 0.03 * want, "third person {third_person}: back at {} from {start} after {t:.2} s, not {want:.2}", p.pos);
                // Still facing the way it set off.
                assert!(p.frame.facing(p.heading).distance(Vec3::NEG_Z) < 0.02, "third person {third_person}: facing {}", p.frame.facing(p.heading));
            }
        }

        #[test]
        fn third_person_turns_about_on_a_ball_and_goes_back_the_way_it_came() {
            // Running ahead over the side of a ball, then back (S): it turns
            // about in the turn time, as on level ground, and runs back up
            // to where it started (as near as turning about, not on the
            // spot, leaves it), the view's yaw left as it was.
            let mut world = ball(16.0);
            let settings = PlayerSettings::default();
            let mut p = stood(&mut world, Vec3::Y * 16.0, Vec3::NEG_Z, &settings);
            p.third_person = true;
            let start = p.pos;
            hold(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, ..default() }, 150);
            let mut t = 0.0;
            while wrap(p.heading - PI).abs() > 3f32.to_radians() {
                step(&mut p, &mut world, &settings, MoveInput { dir: Vec2::NEG_Y, ..default() }, DT);
                t += DT;
                assert!(t < 2.0, "never came about: heading {}", p.heading);
            }
            assert!(t < 1.25 * settings.turn_time + 0.3, "took {t:.2} s to come about");
            let mut nearest = f32::INFINITY;
            for _ in 0..240 {
                step(&mut p, &mut world, &settings, MoveInput { dir: Vec2::NEG_Y, ..default() }, DT);
                assert!(p.grounded && p.pos.x.abs() < 0.3, "at {}", p.pos);
                nearest = nearest.min(p.pos.distance(start));
            }
            assert!(nearest < 0.4 && p.yaw == 0.0, "got no nearer than {nearest} to {start}");
        }

        #[test]
        fn standing_still_anywhere_on_a_ball_it_stays_put() {
            // On top, on the side, underneath and in between, a capsule or a
            // cylinder: nowhere does it slide, nor sink, nor bob, in several
            // seconds.
            let r = 12.0;
            let mut world = ball(r);
            for way in [Vec3::Y, Vec3::X, Vec3::NEG_Y, Vec3::new(1.0, -1.0, 1.0), Vec3::new(-0.3, 0.2, -1.0)] {
                for body in BodyShape::ALL {
                    let settings = PlayerSettings { body, ..default() };
                    let way = way.normalize();
                    let mut p = stood(&mut world, way * r, way.any_orthonormal_vector(), &settings);
                    let from = p.pos;
                    for _ in 0..240 {
                        step(&mut p, &mut world, &settings, MoveInput::default(), DT);
                        assert!(p.grounded && p.pos.distance(from) < 0.01, "{way} {body:?}: moved {} to {}", p.pos.distance(from), p.pos);
                    }
                    // (Upright where it settled, a hair from where it was put.)
                    assert!(p.up().distance(world.pull.up(p.pos)) < 1e-5 && p.up().dot(way) > 0.9999, "{way} {body:?}: up {}", p.up());
                    assert!(off_the_ground(&world, &p).abs() < 0.02, "{way} {body:?}: {} off the ground", off_the_ground(&world, &p));
                }
            }
        }

        #[test]
        fn a_jump_underneath_a_ball_comes_back_down_where_it_was() {
            let mut world = ball(12.0);
            let settings = PlayerSettings::default();
            let mut p = stood(&mut world, Vec3::NEG_Y * 12.0, Vec3::X, &settings);
            let from = p.pos;
            hold(&mut p, &mut world, &settings, MoveInput { up: true, jump: true, ..default() }, 1);
            let mut highest = 0.0f32;
            for _ in 0..120 {
                step(&mut p, &mut world, &settings, MoveInput::default(), DT);
                highest = highest.max(off_the_ground(&world, &p));
            }
            // (As high as on level ground, near enough: the pull's as strong.)
            assert!((highest - settings.jump_height).abs() < 0.1, "jumped {highest} m");
            assert!(p.grounded && p.pos.distance(from) < 0.02 && p.up().distance(Vec3::NEG_Y) < 1e-4, "came down at {} from {from}", p.pos);
        }

        /// Walk ahead from `start` (on `world`'s ground) along `facing`
        /// until `done`, for `seconds` at most, failing as soon as the
        /// body's off its feet, or its middle nearer the ground than
        /// standing by more than `nearer` (in a corner) or further by more
        /// than a little.
        fn walk_on(world: &mut CollisionWorld, start: Vec3, facing: Vec3, (seconds, nearer): (f32, f32), mut done: impl FnMut(&Player) -> bool) -> Player {
            let settings = PlayerSettings::default();
            let mut p = stood(world, start, facing, &settings);
            let mut t = 0.0;
            while !done(&p) {
                step(&mut p, world, &settings, MoveInput { dir: Vec2::Y, ..default() }, DT);
                t += DT;
                let off = off_the_ground(world, &p);
                assert!(p.grounded && off > -nearer && off < 0.05, "off its feet at {} after {t:.2} s, {off} off the ground", p.pos);
                assert!(t < seconds, "never got there: at {}", p.pos);
            }
            p
        }

        #[test]
        fn walking_over_a_blocks_rounded_edges_goes_all_the_way_round_it() {
            // A block turned every which way, its edges rounded: from the
            // middle of a face, ahead over an edge, down the next face, along
            // the one opposite and back up to where it started.
            let rot = Quat::from_euler(EulerRot::YXZ, 0.6, 0.4, -0.3);
            let m = Mass { at: Vec3::new(3.0, -2.0, 1.0), rot, core: Core::Box { half: Vec3::new(5.0, 4.0, 6.0) }, radius: 1.5, hollow: false };
            let mut world = made(vec![m], hull(&m, 40));
            let top = m.at + rot * Vec3::Y * 5.5;
            let (mut round, mut last) = (0.0f32, top - m.at);
            let p = walk_on(&mut world, top, rot * Vec3::NEG_Z, (20.0, 0.03), |p| {
                let at = p.pos - m.at;
                round += apart(last, at);
                last = at;
                round > TAU
            });
            // (Its middle kept over the line round it the way it set off.)
            let local = rot.inverse() * (p.pos - m.at);
            assert!(local.x.abs() < 0.1 && p.pos.distance(top + rot * Vec3::Y * (HALF + RADIUS)) < 0.5, "ended at {local} in the block's own axes");
        }

        #[test]
        fn walking_round_a_rings_tube_goes_through_its_hole_and_back() {
            // From the outside of a ring over the top of its tube, down
            // through the hole, under it and up the outside again.
            let rot = Quat::from_rotation_x(0.5);
            let m = Mass { at: Vec3::new(0.0, 4.0, -6.0), rot, core: Core::Ring { radius: 12.0 }, radius: 4.0, hollow: false };
            let mut world = made(vec![m], torus(&m, 128, 40));
            let outside = m.at + rot * Vec3::X * 16.0;
            let core = m.at + rot * Vec3::X * 12.0;
            let (mut round, mut last, mut through) = (0.0f32, outside - core, false);
            let p = walk_on(&mut world, outside, rot * Vec3::Y, (15.0, 0.03), |p| {
                let at = p.pos - core;
                round += apart(last, at);
                last = at;
                through |= (rot.inverse() * (p.pos - m.at)).x < 9.0;
                round > TAU
            });
            assert!(through, "never went through the hole");
            assert!(p.pos.distance(outside + rot * Vec3::X * (HALF + RADIUS)) < 0.5, "ended at {}", p.pos);
        }

        #[test]
        fn walking_off_a_ball_onto_a_beam_goes_along_it_to_the_next() {
            // Two balls and the beam between them: from the first, ahead at
            // the beam's foot (standing out of the ground like a post), up
            // onto it (the ground, there), along it, off its other end onto
            // the other ball (a wall there, then the ground) and on over it.
            for seed in 0..4 {
                let (w, mut world) = planetoids(PlanetoidSettings { gap: 10.0, ..smooth(2, 12.0) }, seed);
                let [a, b, beam] = w.pull.masses()[..] else { panic!("seed {seed}: {} masses", w.pull.masses().len()) };
                assert!(matches!(beam.core, Core::Box { half } if half.y > 1.0), "seed {seed}: {beam:?}");
                // From 50° round the first from where the beam stands.
                let along = (b.at - a.at).normalize();
                let tilt = Quat::from_axis_angle(along.any_orthonormal_vector(), 50f32.to_radians());
                let start = a.at + tilt * along * a.radius;
                let field = w.pull.clone();
                let p = walk_on(&mut world, start, a.at + along * a.radius - start, (30.0, 0.3), |p| {
                    // Well onto the other: 40° round it from the beam.
                    field.at(p.pos).mass == Some(1) && (p.pos - b.at).angle_between(a.at - b.at) > 40f32.to_radians()
                });
                assert!(p.up().dot((p.pos - b.at).normalize()) > 0.999, "seed {seed}: standing at {} along {}", p.pos, p.up());
            }
        }

        #[test]
        fn jumping_under_a_ball_overhead_falls_up_onto_it_and_lands_on_its_feet() {
            // Two balls one over the other, 3.5 m apart: from the top of the
            // lower, a jump goes past halfway, and the upper pulls it the
            // rest of the way: it lands on its feet on the upper one's
            // underside, right over where it jumped. The view comes round as
            // it goes, never all at once, and so soon there's no time to be
            // round before it lands: it's the rest of the way round a moment
            // later.
            let (a, b) = (Mass::ball(Vec3::ZERO, 10.0), Mass::ball(Vec3::Y * 23.5, 10.0));
            let mut world = made(vec![a, b], [hull(&a, 24), hull(&b, 24)].concat());
            let settings = PlayerSettings::default();
            let mut p = stood(&mut world, Vec3::Y * 10.0, Vec3::NEG_Z, &settings);
            hold(&mut p, &mut world, &settings, MoveInput { up: true, jump: true, ..default() }, 1);
            let (mut landed, mut round, mut was) = (None, None, p.up());
            for k in 0..120 {
                step(&mut p, &mut world, &settings, MoveInput::default(), DT);
                assert!(apart(was, p.up()) <= FLIP * DT * 1.001, "frame {k}: turned {} rad at once", apart(was, p.up()));
                was = p.up();
                if p.grounded && landed.is_none() {
                    landed = Some(k);
                    assert!(p.pos.distance(Vec3::Y * (13.5 - HALF - RADIUS)) < 0.01, "landed at {}", p.pos);
                }
                if round.is_none() && p.up().distance(Vec3::NEG_Y) < 1e-5 {
                    round = Some(k);
                }
            }
            let (landed, round) = (landed.expect("never landed"), round.expect("never came round"));
            assert!(landed < 30 && round < landed + 12, "landed after {landed} frames, round after {round}");
            assert!(p.grounded && p.pos.distance(Vec3::Y * (13.5 - HALF - RADIUS)) < 0.01, "at {} up {}", p.pos, p.up());
        }

        #[test]
        fn walking_round_the_inside_of_a_hollow_sphere_comes_back_where_it_started() {
            // Stood on the inside of a shell 40 m round, the planetoid in
            // the middle overhead: all the way round it, over its top upside
            // down, and back.
            let s = PlanetoidSettings { shell: Shell::Sphere, shell_radius: 40.0, shell_bumps: 0.0, bridges: false, ..smooth(1, 8.0) };
            let (_, mut world) = planetoids(s, 0);
            let start = Vec3::NEG_Y * 40.0;
            let (mut round, mut last) = (0.0f32, start);
            let p = walk_on(&mut world, start, Vec3::X, (60.0, 0.03), |p| {
                round += apart(last, p.pos);
                last = p.pos;
                round > TAU
            });
            assert!(p.pos.distance(start + Vec3::Y * (HALF + RADIUS)) < 0.5 && p.pos.z.abs() < 0.2, "ended at {}", p.pos);
        }

        /// Steer the walking controller (first person) along `route`
        /// (points on the ground) from `start` (on the ground too), heading
        /// for each across its own ground in turn: failing if it's off its
        /// feet for long or well off the ground (fallen off), or takes too
        /// long.
        fn roam(world: &mut CollisionWorld, start: Vec3, route: &[Vec3]) -> Result<(), String> {
            let settings = PlayerSettings::default();
            let up = world.pull.up(start);
            let mut p = Player::default();
            p.frame.snap(up);
            p.place(start + up * (HALF + RADIUS + EYE + 0.02), route[0] - start);
            let mut prev = start;
            for &goal in route {
                let limit = prev.distance(goal) / 3.0 + 4.0;
                let (mut t, mut aloft) = (0.0, 0.0);
                loop {
                    let f = upright(&p, world);
                    let d = goal - (p.pos - f.up() * (HALF + RADIUS));
                    if f.flat(d).length() < 0.6 && f.rise(d).abs() < 1.5 {
                        break;
                    }
                    p.yaw = f.yaw(d);
                    step(&mut p, world, &settings, MoveInput { dir: Vec2::Y, ..default() }, DT);
                    (t, aloft) = (t + DT, if p.grounded { 0.0 } else { aloft + DT });
                    if aloft > 1.5 || off_the_ground(world, &p) > 3.0 {
                        return Err(format!("fell at {:.1} on the way from {prev:.1} to {goal:.1}", p.pos));
                    }
                    if t > limit {
                        return Err(format!("stuck at {:.1} on the way from {prev:.1} to {goal:.1}", p.pos));
                    }
                }
                prev = goal;
            }
            Ok(())
        }

        /// Walk every way of a planetoid world's route graph but its jumps.
        fn walk_every_way(label: &str, s: PlanetoidSettings, seed: u64) {
            let (w, mut world) = planetoids(s, seed);
            let mut failures = Vec::new();
            let walked = w.nav.edges.iter().filter(|e| !e.jumps).count();
            for (i, e) in w.nav.edges.iter().enumerate().filter(|(_, e)| !e.jumps) {
                let mut route = e.via.clone();
                route.push(w.nav.nodes[e.b as usize]);
                if let Err(why) = roam(&mut world, w.nav.nodes[e.a as usize], &route) {
                    failures.push(format!("edge {i}: {why}"));
                }
            }
            assert!(failures.is_empty(), "{label} seed {seed}: {} of {walked} ways failed:\n{}", failures.len(), failures.join("\n"));
        }

        /// Planetoids for walking every way of: as they usually are (trees
        /// and all), a few of them, in a shell not too big.
        fn few(shell: Shell) -> PlanetoidSettings {
            PlanetoidSettings { count: 5, shell, shell_radius: 70.0, shell_length: 160.0, ..default() }
        }

        #[test]
        fn planetoid_ways_are_walkable() {
            // Over every planetoid, round and geometric (hills and all),
            // along every beam, from each onto the next and back. Every way
            // there is (but jumps, where there are no beams).
            for seed in 0..4 {
                walk_every_way("open space", few(Shell::None), seed);
            }
        }

        #[test]
        fn planetoid_ways_in_a_shell_are_walkable() {
            // The same inside each shell, over its inside too, and up the
            // pillars from it to the planetoids and down them again.
            for shell in [Shell::Sphere, Shell::Bowl, Shell::Cylinder, Shell::Capped, Shell::HalfCylinder] {
                for seed in 0..2 {
                    walk_every_way(&format!("{shell:?}"), few(shell), seed);
                }
            }
        }

        #[test]
        fn flying_the_view_comes_round_to_the_ground_below() {
            // Flying (or in noclip) beside a ball, upright as for somewhere
            // else: no keys held, the view comes round to stand over the
            // ground below, a little at a time; Space goes up from it.
            let mut world = ball(12.0);
            let settings = PlayerSettings::default();
            for mode in [MoveMode::Fly, MoveMode::Noclip] {
                let mut p = Player { mode, pos: Vec3::new(14.0, 0.0, 0.0), ..default() };
                let mut t = 0.0;
                while p.up().dot(Vec3::X) < 0.9999 {
                    step(&mut p, &mut world, &settings, MoveInput::default(), DT);
                    t += DT;
                    assert!(t < 2.0, "{mode:?}: up {} after {t} s", p.up());
                }
                let want = FRAC_PI_2 / RIGHTING;
                assert!((t - want).abs() < 2.0 * DT, "{mode:?}: came round in {t:.2} s, not {want:.2}");
                let from = p.pos;
                hold(&mut p, &mut world, &settings, MoveInput { up: true, ..default() }, 30);
                let went = (p.pos - from).normalize();
                assert!(went.dot(Vec3::X) > 0.999, "{mode:?}: went up along {went}");
            }
            // Down on foot with the feet near the ground: standing on it.
            let mut p = Player { mode: MoveMode::Fly, prev_mode: MoveMode::Walk, pos: Vec3::new(12.5, 0.0, 0.0), ..default() };
            p.frame.snap(Vec3::X);
            p.set_mode(MoveMode::Walk);
            assert!(find_feet(&mut p, &mut world));
            hold(&mut p, &mut world, &settings, MoveInput::default(), 20);
            assert!(p.grounded && off_the_ground(&world, &p).abs() < 0.02, "at {}", p.pos);
        }

        #[test]
        fn flying_with_the_look_held_goes_straight_on_where_it_points() {
            // Flying ahead low over a ball, a little up from level: with the
            // look held, the line of sight stays as it was and the body goes
            // straight along it, the view only rolling round to stand upright
            // over the ground below as it goes; without, the line of sight
            // bends round after the ground (and the way it flies with it).
            let mut world = ball(12.0);
            for (mode, held) in [(MoveMode::Fly, true), (MoveMode::Noclip, true), (MoveMode::Fly, false)] {
                let settings = PlayerSettings { hold_look: held, ..default() };
                let mut p = Player { mode, pos: Vec3::new(14.0, 0.0, 0.0), ..default() };
                p.frame.snap(Vec3::X);
                (p.yaw, p.pitch) = (0.3, 0.2);
                let (from, sight) = (p.pos, p.sight().1);
                hold(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, ..default() }, 90);
                let (now, went) = (p.sight().1, (p.pos - from).normalize());
                let turned = world.pull.up(from).angle_between(world.pull.up(p.pos));
                assert!(turned > 0.5, "{mode:?}: the way up turned only {turned:.2} rad");
                if held {
                    assert!(now.angle_between(sight) < 1e-3 && went.angle_between(sight) < 0.01, "{mode:?}: looks along {now}, went along {went}, not {sight}");
                    let off = p.up().angle_between(world.pull.up(p.pos));
                    assert!(off < 0.05, "{mode:?}: the view's up {off:.3} rad off the way up");
                } else {
                    assert!(now.angle_between(sight) > 0.4, "{mode:?}: the line of sight didn't bend: {now}");
                }
            }
        }

        #[test]
        fn on_foot_too_the_look_held_keeps_its_way_walking_and_falling() {
            // Walking ahead round the side of a ball: with the look held on
            // foot too, the line of sight stays as it was, the ground ahead
            // tipping away under it (the view comes to look up from it by as
            // much as the way up's turned); held only flying, or not at all,
            // it comes round with the ground. And dropped from beside the
            // ball upright for somewhere else, falling onto it: the same.
            let mut world = ball(12.0);
            for (flying, on_foot) in [(true, true), (true, false), (false, true)] {
                let held = flying && on_foot;
                let settings = PlayerSettings { hold_look: flying, hold_look_on_foot: on_foot, ..default() };
                let mut p = stood(&mut world, Vec3::X * 12.0, Vec3::NEG_Z, &settings);
                let (from, sight) = (p.pos, p.sight().1);
                hold(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, ..default() }, 90);
                let turned = world.pull.up(from).angle_between(world.pull.up(p.pos));
                let now = p.sight().1;
                assert!(turned > 0.4 && p.grounded, "{flying} {on_foot}: walked round {turned:.2} rad, grounded {}", p.grounded);
                if held {
                    assert!(now.angle_between(sight) < 1e-3 && (p.pitch - turned).abs() < 0.02, "looks along {now}, up {:.3} from the ground", p.pitch);
                } else {
                    assert!((now.angle_between(sight) - turned).abs() < 0.02 && p.pitch.abs() < 1e-3, "{flying} {on_foot}: looks along {now}");
                }
                let mut p = Player { pos: Vec3::new(16.0, 0.0, 0.0), yaw: 0.5, pitch: 0.3, ..default() };
                let sight = p.sight().1;
                hold(&mut p, &mut world, &settings, MoveInput::default(), 40);
                let (now, off) = (p.sight().1, p.up().angle_between(Vec3::X));
                assert!(off < 0.05, "{flying} {on_foot}: falling, the view's up {off:.3} rad off the ball's");
                assert_eq!(now.angle_between(sight) < 1e-3, held, "{flying} {on_foot}: falling, looks along {now}, not {sight}");
            }
        }

        #[test]
        fn eased_the_view_trails_behind_as_down_turns() {
            // Walking ahead round the side of a ball: not eased, the view's
            // up keeps to the way up all the way; eased, it trails behind (the
            // body going the same way regardless), and stood still it comes
            // round after it, so much of the rest of the way each moment.
            let mut world = ball(12.0);
            let mut went = Vec::new();
            for ease in [0.0, 0.3] {
                let settings = PlayerSettings::default();
                let mut p = stood(&mut world, Vec3::X * 12.0, Vec3::NEG_Z, &settings);
                let mut most: f32 = 0.0;
                for _ in 0..90 {
                    step_eased(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, ..default() }, ease, DT);
                    most = most.max(p.up().angle_between(world.pull.up(p.pos)));
                }
                let turned = world.pull.up(Vec3::X).angle_between(world.pull.up(p.pos));
                assert!(turned > 0.4 && p.grounded, "eased {ease}: walked round {turned:.2} rad");
                went.push(p.pos);
                // (Not eased, it's a frame's going behind: it comes round
                // before the body goes on.)
                if ease == 0.0 {
                    assert!(most < 0.01, "not eased, the view's up was {most:.4} rad off the way up");
                    continue;
                }
                let off = p.up().angle_between(world.pull.up(p.pos));
                assert!(most > 0.08 && off > 0.08, "eased, the view's up only trailed {most:.3} rad ({off:.3} at the end)");
                keep_upright(&mut p, &world, ease, DT);
                let next = p.up().angle_between(world.pull.up(p.pos));
                let want = off * (-DT / ease).exp();
                assert!((next - want).abs() < 1e-4, "eased: {off:.4} rad off came to {next:.4}, not {want:.4}");
                for _ in 0..90 {
                    step_eased(&mut p, &mut world, &settings, MoveInput::default(), ease, DT);
                }
                let left = p.up().angle_between(world.pull.up(p.pos));
                assert!(left < off * 0.02, "eased: stood still, the view's up still {left:.4} rad off");
            }
            assert!(went[0].distance(went[1]) < 0.05, "easing the view moved the body: {} against {}", went[1], went[0]);
            // A creature's body (a plain step), whatever the settings say:
            // not eased.
            let settings = PlayerSettings { turn_ease: 0.3, ..default() };
            let mut p = stood(&mut world, Vec3::X * 12.0, Vec3::NEG_Z, &settings);
            let mut most: f32 = 0.0;
            for _ in 0..90 {
                step(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, ..default() }, DT);
                most = most.max(p.up().angle_between(world.pull.up(p.pos)));
            }
            assert!(most < 0.01, "a plain step eased: {most:.4} rad off the way up");
            // The player's own movement: eased as the settings say (stood
            // still, turned off the way up, so much of it in a frame).
            use bevy::ecs::system::RunSystemOnce;
            let mut p = stood(&mut world, Vec3::X * 12.0, Vec3::NEG_Z, &settings);
            p.frame.follow(Vec3::Y, 0.2);
            let off = p.up().angle_between(world.pull.up(p.pos));
            let mut w = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(DT));
            w.insert_resource(time);
            w.insert_resource(ButtonInput::<KeyCode>::default());
            w.insert_resource(ButtonInput::<MouseButton>::default());
            w.insert_resource(settings);
            w.insert_resource(GameState { menu_open: false, ..default() });
            w.insert_resource(CellTracker::default());
            w.insert_resource(p);
            w.insert_resource(world);
            w.run_system_once(movement).unwrap();
            let (p, world) = (w.resource::<Player>(), w.resource::<CollisionWorld>());
            let (now, want) = (p.up().angle_between(world.pull.up(p.pos)), off * (-DT / 0.3).exp());
            assert!(p.grounded && (now - want).abs() < 1e-3, "moving, {off:.4} rad off came to {now:.4}, not {want:.4}");
        }

        #[test]
        fn the_glider_glides_as_far_as_its_ratio_says_whichever_way_up_is() {
            // High over the side of a ball so big it's as good as flat
            // there, up along +x: settled into its glide, so far on across
            // it for each metre down towards it.
            let m = Mass::ball(Vec3::ZERO, 3000.0);
            let mut world = made(vec![m], vec![[Vec3::ZERO, Vec3::X, Vec3::Z]]);
            for ratio in [6.0, 14.0] {
                let settings = PlayerSettings { glider: true, glide_ratio: ratio, ..default() };
                let mut p = Player::default();
                p.frame.snap(Vec3::X);
                p.place(Vec3::X * 3600.0, Vec3::NEG_Z);
                (p.vel, p.glider) = (Vec3::NEG_Z * 12.0, Some(Glider::new(p.yaw)));
                hold(&mut p, &mut world, &settings, MoveInput::default(), 600);
                let a = p.pos;
                hold(&mut p, &mut world, &settings, MoveInput::default(), 600);
                let b = p.pos;
                // (Across at the height it flies.)
                let (across, down) = (apart(a, b) * (a.length() + b.length()) * 0.5, world.pull.height(a) - world.pull.height(b));
                assert!((across / down / ratio - 1.0).abs() < 0.15, "ratio {ratio}: glides {:.2} to 1", across / down);
                assert!(p.glider.is_some_and(|g| g.bank.abs() < 0.05) && p.up().distance(b.normalize()) < 1e-3, "ratio {ratio}: banked, or not upright");
            }
        }

        #[test]
        fn the_surfboard_floats_at_its_height_over_a_ball_and_rides_round_it() {
            // Brought out on the side of a ball, it settles at its height
            // over the ground there; ridden ahead, it keeps to it round the
            // ball, the hover holding it as the ground falls away.
            let m = Mass::ball(Vec3::ZERO, 40.0);
            let mut world = made(vec![m], hull(&m, 48));
            let settings = PlayerSettings { surfboard: true, ..default() };
            let mut p = stood(&mut world, Vec3::X * 40.0, Vec3::Y, &settings);
            hold(&mut p, &mut world, &settings, MoveInput { board: true, ..default() }, 400);
            let gap = p.hover.expect("over the ground");
            assert!((gap - settings.hover_height).abs() < 0.02 && p.vel.length() < 0.02, "floats {gap:.3} m up, going {}", p.vel);
            for _ in 0..600 {
                step(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, board: true, ..default() }, DT);
                let gap = p.hover.unwrap_or(f32::INFINITY);
                assert!(gap > 0.05 && gap < settings.hover_height + 0.25 && p.contacts.is_empty(), "at {} floating {gap}", p.pos);
            }
            assert!(apart(Vec3::X, p.pos) > 1.5 && p.pos.z.abs() < 0.3, "rode to {}", p.pos);
        }

        #[test]
        fn a_dash_goes_across_the_ground_where_it_is() {
            // On the side of a ball (up along +x): jump, and jump again to
            // dash the way the body faces, across the ground there, not
            // along the world's level.
            let mut world = ball(12.0);
            let settings = PlayerSettings { dash: true, dash_mode: DashMode::Facing, ..default() };
            let mut p = stood(&mut world, Vec3::X * 12.0, Vec3::new(0.0, 1.0, -1.0), &settings);
            let jump = MoveInput { up: true, jump: true, ..default() };
            hold(&mut p, &mut world, &settings, jump, 1);
            hold(&mut p, &mut world, &settings, MoveInput::default(), 10);
            let (up, ahead) = (world.pull.up(p.pos), Vec3::new(0.0, 1.0, -1.0));
            hold(&mut p, &mut world, &settings, jump, 1);
            let want = (ahead - up * ahead.dot(up)).normalize();
            assert!(p.dash > 0.0 && p.dash_dir.dot(up).abs() < 1e-4 && p.dash_dir.distance(want) < 0.05, "dashing along {} with up {up}", p.dash_dir);
        }

        #[test]
        fn the_free_camera_keeps_the_frame_it_was_let_out_in() {
            // On the side of a ball: L lets the camera out looking as the
            // view did; it flies by the keys in that frame (Space up from
            // the ground it was let out over), and doesn't come round to
            // the world's axes.
            use bevy::ecs::system::RunSystemOnce;
            let mut world = ball(12.0);
            let settings = PlayerSettings::default();
            let mut p = stood(&mut world, Vec3::X * 12.0, Vec3::Y, &settings);
            (p.yaw, p.pitch) = (0.4, -0.3);
            let look = p.look_rotation();
            let mut w = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(DT));
            w.insert_resource(time);
            let mut keys = ButtonInput::<KeyCode>::default();
            keys.press(KeyCode::KeyL);
            w.insert_resource(keys);
            w.insert_resource(ButtonInput::<MouseButton>::default());
            w.insert_resource(world);
            w.insert_resource(settings);
            w.insert_resource(GameState { menu_open: false, ..default() });
            w.insert_resource(CellTracker::default());
            w.insert_resource(crate::hands::Hands::default());
            w.insert_resource(crate::gravity::Grip::default());
            w.insert_resource(Sfx::default());
            w.insert_resource(p);
            w.run_system_once(mode_keys).unwrap();
            let free = w.resource::<Player>().free.expect("let out");
            assert!(free.look().angle_between(look) < 1e-5, "looking along {}", free.look() * Vec3::NEG_Z);
            let mut keys = ButtonInput::<KeyCode>::default();
            keys.press(KeyCode::Space);
            w.insert_resource(keys);
            for _ in 0..30 {
                w.run_system_once(movement).unwrap();
            }
            let now = w.resource::<Player>().free.expect("still out");
            let went = (now.pos - free.pos).normalize();
            assert!(went.distance(Vec3::X) < 1e-4 && now.look() == free.look(), "went along {went}");
        }

        #[test]
        fn in_a_level_world_the_frame_stays_the_worlds_own_and_a_turned_one_comes_back_to_it() {
            // Walking, jumping, flying: the frame's the world's, exactly.
            let mut world = floor_world(None);
            let settings = PlayerSettings::default();
            let mut p = third_person_at(&mut world, 0.0, 0.0);
            hold(&mut p, &mut world, &settings, MoveInput { dir: Vec2::new(0.4, 1.0), up: true, ..default() }, 60);
            p.set_mode(MoveMode::Fly);
            hold(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, up: true, ..default() }, 30);
            assert_eq!(p.frame, Frame::LEVEL);
            // Brought in turned (from a world of planetoids, say): it comes
            // round, the way it faces turning with it as it goes (not
            // jumping), and ends the world's own.
            let mut p = Player { pos: Vec3::new(0.0, 5.0, 0.0), ..default() };
            p.frame = Frame(Quat::from_euler(EulerRot::YXZ, 0.7, 0.9, 0.2));
            (p.yaw, p.heading) = (0.3, 0.3);
            let mut was = p.frame.facing(p.yaw);
            for _ in 0..60 {
                step(&mut p, &mut world, &settings, MoveInput::default(), DT);
                let now = p.frame.facing(p.yaw);
                assert!(now.distance(was) < RIGHTING * DT * 1.5, "facing {now}, from {was}");
                was = now;
            }
            assert_eq!(p.frame, Frame::LEVEL);
        }
    }

    /// Going through warps: the body, all it keeps, its eye and the view.
    mod through {
        use super::*;
        use crate::procedural::warp::{CLEAR, Gate, Warps, facing};

        const DOOR: Vec2 = Vec2::new(0.7, 1.1);

        /// An end stood like a door with its middle at `at`, its front
        /// facing `front`.
        fn door(at: Vec3, front: Vec3) -> Gate {
            Gate::new(at, facing(front, Vec3::Y, Vec3::NEG_Z), DOOR)
        }

        /// An end lying face up at `at`, its length north.
        fn lying(at: Vec3) -> Gate {
            Gate::new(at, facing(Vec3::Y, Vec3::Y, Vec3::NEG_Z), DOOR)
        }

        /// The ends of these pairs, each two the twins of each other, each
        /// with an id of its own.
        fn pairs(pairs: &[(Gate, Gate)]) -> Warps {
            let mut warps = Warps::with_pairs(pairs);
            let gates: Vec<Gate> = warps.gates().iter().enumerate().map(|(k, g)| Gate { id: 100 + k as u64, ..*g }).collect();
            warps.set(gates);
            warps
        }

        /// A floor 200 m across with a wall 12 m high along x = 10, facing
        /// -x.
        fn floor_and_wall() -> CollisionWorld {
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
            let (a, b, c, d) = (at(-100.0, 0.0, -100.0), at(100.0, 0.0, -100.0), at(100.0, 0.0, 100.0), at(-100.0, 0.0, 100.0));
            let (e, f, g, h) = (at(10.0, 0.0, -100.0), at(10.0, 0.0, 100.0), at(10.0, 12.0, 100.0), at(10.0, 12.0, -100.0));
            CollisionWorld::new(vec![[a, c, b], [a, d, c], [e, f, g], [e, g, h]], 2.0)
        }

        /// Standing still on the floor at `(x, z)`, looking along -z, settled.
        fn standing(world: &mut CollisionWorld, x: f32, z: f32) -> Player {
            let mut p = Player { pos: Vec3::new(x, HALF + RADIUS + 0.01, z), ..default() };
            hold(&mut p, world, &PlayerSettings::default(), MoveInput::default(), 10);
            assert!(p.grounded);
            p
        }

        /// How far `a` is from `b`, or from `b` taken through any of the
        /// warps' ends either way, whichever's least: how far apart they
        /// are, as one goes on from the other through warps.
        fn apart(warps: &Warps, a: Vec3, b: Vec3) -> f32 {
            let mut least = a.distance(b);
            for i in 0..warps.gates().len() as u32 {
                least = least.min(a.distance(warps.map(i).point(b)));
            }
            least
        }

        /// The same, for two directions (the angle between them).
        fn turned_apart(warps: &Warps, a: Vec3, b: Vec3) -> f32 {
            let mut least = a.angle_between(b);
            for i in 0..warps.gates().len() as u32 {
                least = least.min(a.angle_between(warps.map(i).dir(b)));
            }
            least
        }

        #[test]
        fn walking_through_a_doorway_pair_goes_on_straight_out_of_the_other_end_as_fast() {
            // In at the front of an end facing +z, walking along -z a little
            // to the right of its middle; out of the front of the other, 20
            // m off facing +x: on along +x as fast, a little to the right of
            // its middle there too, looking the matching way.
            let mut world = floor_world(None);
            let (a, b) = (door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(20.0, 1.1, 5.0), Vec3::X));
            world.warps = pairs(&[(a, b)]);
            let settings = PlayerSettings::default();
            let mut p = standing(&mut world, 0.2, 4.0);
            let walk = MoveInput { dir: Vec2::Y, ..default() };
            hold(&mut p, &mut world, &settings, walk, 30);
            let (mut through, mut after) = (0, Vec::new());
            for _ in 0..120 {
                let (was, going, sight) = (p.pos, p.vel, p.sight().1);
                step(&mut p, &mut world, &settings, walk, DT);
                if let Some(m) = p.warped {
                    through += 1;
                    let gone = p.pos.distance(m.point(was));
                    assert!(gone <= settings.walk_speed * DT * 1.05 + CLEAR, "went {gone} m in the step it went through");
                    assert!(p.vel.distance(m.dir(going)) < 0.05, "going {} out of it, {} into it", p.vel, going);
                    assert!(p.sight().1.angle_between(m.dir(sight)) < 1e-4 && m.dir(Vec3::NEG_Z).distance(Vec3::X) < 1e-5);
                }
                if through > 0 {
                    after.push(p.pos);
                }
            }
            assert_eq!(through, 1);
            // (On along +x, at z = 5.2: what was to its right is still.)
            assert!(after.len() > 60 && p.grounded && p.frame == Frame::LEVEL && !p.righting);
            for q in &after {
                assert!((q.z - 5.2).abs() < 2e-3 && (q.y - after[0].y).abs() < 1e-3 && q.x > 20.0, "at {q}");
            }
            let speed = (after[after.len() - 1].x - after[after.len() - 31].x) / (30.0 * DT);
            assert!((speed - settings.walk_speed).abs() < 0.02, "{speed} m/s after");
            assert!(p.sight().1.distance(Vec3::X) < 1e-3, "looking along {}", p.sight().1);
        }

        #[test]
        fn ends_turned_any_way_take_it_in_at_an_angle_and_out_at_the_matching_one() {
            // Each end turned about the up by some angle, walked into at an
            // angle to it, into its front or its back: out of the other at
            // the matching angle to it, out of its front or its back.
            let mut world = floor_world(None);
            let settings = PlayerSettings::default();
            let mut r = 0x9e37_79b9_u32;
            let mut next = move |lo: f32, hi: f32| {
                r ^= r << 13;
                r ^= r >> 17;
                r ^= r << 5;
                lo + (hi - lo) * (r as f32 / u32::MAX as f32)
            };
            for k in 0..24 {
                let (ya, yb) = (next(-PI, PI), next(-PI, PI));
                let a = door(Vec3::new(0.0, 1.1, 0.0), Quat::from_rotation_y(ya) * Vec3::Z);
                let b = door(Vec3::new(next(-30.0, 30.0), 1.1, next(-30.0, 30.0)), Quat::from_rotation_y(yb) * Vec3::Z);
                if b.pos.length() < 6.0 {
                    continue;
                }
                world.warps = pairs(&[(a, b)]);
                // (From 3 m out, in front or behind, at up to 50° to it.)
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                let slant = next(-0.87, 0.87);
                let from = a.out(Vec3::new(-slant * 3.0 * side, -0.25, 3.0 * side));
                let way = (a.pos - from).with_y(0.0).normalize();
                let mut p = standing(&mut world, from.x, from.z);
                p.yaw = yaw_in(p.frame, way);
                let (mut went, mut into) = (None, Vec3::ZERO);
                for _ in 0..120 {
                    let going = p.vel;
                    step(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, ..default() }, DT);
                    if let Some(m) = p.warped {
                        (went, into) = (Some(m), going);
                        break;
                    }
                }
                let m = went.unwrap_or_else(|| panic!("{k}: never went in"));
                hold(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, ..default() }, 20);
                // (Out of the same face it went into, the matching way.)
                let (normal_in, normal_out) = (a.normal() * side, b.normal() * side);
                let (into, out) = (into.with_y(0.0).normalize(), p.vel.with_y(0.0).normalize());
                let (angle_in, angle_out) = (into.dot(-normal_in), out.dot(normal_out));
                assert!((angle_in - angle_out).abs() < 0.01 && b.front(p.pos) * side > 0.5, "{k}: in at {angle_in}, out at {angle_out}, {} out", b.front(p.pos));
                assert!(out.distance(m.dir(into)) < 0.01, "{k}: going {out} not {}", m.dir(into));
            }
        }

        /// Dropped from `height` over the middle of the hole in the floor of
        /// [`floor_and_wall`] that lets out of its wall 6 m up, looking
        /// north and down by `pitch`.
        fn dropped(height: f32, pitch: f32) -> (Player, CollisionWorld) {
            let mut world = floor_and_wall();
            let (hole, wall) = (lying(Vec3::ZERO), door(Vec3::new(10.0, 6.0, 0.0), Vec3::NEG_X));
            world.warps = pairs(&[(hole, wall)]);
            let p = Player { pos: Vec3::new(0.1, height, 0.2), pitch, ..default() };
            (p, world)
        }

        /// Steps of `p` standing still until it's gone through a warp (in no
        /// more than two seconds).
        fn until_through(p: &mut Player, world: &mut CollisionWorld, settings: &PlayerSettings) {
            for _ in 0..120 {
                step(p, world, settings, MoveInput::default(), DT);
                if p.warped.is_some() {
                    return;
                }
            }
            panic!("never went through: at {}", p.pos);
        }

        #[test]
        fn falling_into_the_floor_it_comes_out_of_the_wall_and_stands_up_again_looking_the_same_way() {
            let (mut p, mut world) = dropped(3.0, -0.6);
            let settings = PlayerSettings::default();
            let (mut out, mut sight, mut speed) = (None, Vec3::ZERO, 0.0);
            for _ in 0..120 {
                let (going, looking) = (p.vel, p.sight().1);
                step(&mut p, &mut world, &settings, MoveInput::default(), DT);
                let own = p.own_look() * Vec3::NEG_Z;
                if let Some(m) = p.warped {
                    // Out of the wall, going out from it as fast as it fell
                    // (and a step's falling more), not landing.
                    assert!(p.vel.normalize().distance(Vec3::NEG_X) < 0.02 && p.landed == 0.0, "going {}", p.vel);
                    assert!((p.vel.length() - going.length()).abs() < gee() * DT * 1.1, "{} out from {} in", p.vel.length(), going.length());
                    // Looking along the same line as before (the eye not
                    // through yet, it's still as it was; as the body has it,
                    // it's taken through).
                    assert!(p.through.is_some() && p.sight().1.angle_between(looking) < 1e-4 && own.angle_between(m.dir(looking)) < 1e-4);
                    (out, sight, speed) = (Some(m), own, going.length());
                    break;
                }
            }
            assert!(out.is_some() && speed > 5.0 && p.righting, "fell in at {speed} m/s");
            // Stood up again within a second, the line of sight kept (to a
            // degree) all the while; and moving as one stood upright at once
            // (it falls straight down, not along its tilted frame).
            let mut t = 0.0;
            while p.righting {
                let was = p.vel;
                step(&mut p, &mut world, &settings, MoveInput::default(), DT);
                t += DT;
                assert!(t < 1.0, "still righting after a second: up {}", p.up());
                let own = p.own_look() * Vec3::NEG_Z;
                assert!(own.angle_between(sight) < 1f32.to_radians(), "looking along {own}, not {sight}");
                assert!(turned_apart(&world.warps, p.sight().1, sight) < 1f32.to_radians(), "the eye looking along {}", p.sight().1);
                assert!((p.vel.y - (was.y - gee() * DT)).abs() < 1e-3 && p.vel.x < 0.0, "going {} from {was}", p.vel);
            }
            assert!(p.frame == Frame::LEVEL && p.sight().1.angle_between(sight) < 1f32.to_radians() && p.through.is_none());
            // (It only rolled: the line of sight ends as near as can be to
            // what it was, looking up as far as it then did.)
            assert!((p.pitch - sight.y.asin()).abs() < 0.02, "pitch {} for {sight}", p.pitch);
            // Down on the floor in the end, standing.
            hold(&mut p, &mut world, &settings, MoveInput::default(), 120);
            assert!(p.grounded && p.pos.x < 10.0 && (p.pos.y - (HALF + RADIUS)).abs() < 0.02, "at {}", p.pos);
        }

        #[test]
        fn righting_itself_the_view_is_eased_as_the_settings_ease_it_where_down_turns() {
            // Fallen through the floor and out of the wall, turned a quarter
            // of the way over: with no easing it comes round at one rate
            // and stops dead; eased, as fast at first, then each step less
            // than the one before, and there in the end all the same, the
            // line of sight kept all the while.
            let turns = |ease: f32| {
                let (mut p, mut world) = dropped(3.0, -0.6);
                let settings = PlayerSettings { warp_ease: ease, ..default() };
                until_through(&mut p, &mut world, &settings);
                let sight = p.own_look() * Vec3::NEG_Z;
                let (mut by, mut up) = (Vec::new(), p.up());
                while p.righting {
                    step(&mut p, &mut world, &settings, MoveInput::default(), DT);
                    by.push(up.angle_between(p.up()));
                    up = p.up();
                    assert!((p.own_look() * Vec3::NEG_Z).angle_between(sight) < 1f32.to_radians() && by.len() < 600, "{ease}: {} steps", by.len());
                }
                assert!(p.frame == Frame::LEVEL, "{ease}: up {}", p.up());
                by
            };
            let (plain, eased) = (turns(0.0), turns(0.25));
            let even = plain[1..plain.len() - 1].iter().all(|a| (a - plain[1]).abs() < 0.2 * plain[1]);
            assert!(even && plain[plain.len() - 2] > 0.5 * plain[1], "{plain:?}");
            // (Ten steps at a time, to see past the grain of such small
            // angles: over its last second each ten turn a good deal less
            // than the ten before, down to next to nothing, where the grain
            // is all there is to see.)
            // (Quicker at first than the steady rate, never quicker than a
            // step before it was.)
            assert!(eased.len() > plain.len() + 60 && eased[0] > plain[1] && eased[0] <= FLIP * DT * 1.05, "{} steps against {}: {eased:?}", eased.len(), plain.len());
            assert!(eased[..20].windows(2).all(|w| w[1] <= w[0] * 1.001), "{eased:?}");
            let tens: Vec<f32> = eased[eased.len() - 60..].chunks(10).map(|c| c.iter().sum()).collect();
            assert!(tens.windows(2).take(3).all(|w| w[1] < 0.75 * w[0]) && tens[4].max(tens[5]) < 0.02 * plain[1] * 10.0, "{tens:?}");
        }

        #[test]
        fn righting_itself_eased_the_view_never_jumps_at_the_end_even_looking_straight_up() {
            // Looking level as it falls in, it comes out looking straight
            // up: further up than a view can look once it's upright, by a
            // degree or so. Eased, that last degree's come by as gently as
            // the rest, not in a jump once the rest is done.
            let (mut p, mut world) = dropped(3.0, 0.0);
            let settings = PlayerSettings { warp_ease: 0.25, ..default() };
            until_through(&mut p, &mut world, &settings);
            let (mut was, mut turned) = (p.own_look(), Vec::new());
            while p.righting {
                step(&mut p, &mut world, &settings, MoveInput::default(), DT);
                turned.push(p.own_look().angle_between(was));
                was = p.own_look();
                assert!(turned.len() < 900, "still righting after {} steps", turned.len());
            }
            let last = &turned[turned.len() - 20..];
            assert!(p.frame == Frame::LEVEL && last.iter().all(|a| *a < 2.0 * RIGHTED), "{last:?}");
        }

        #[test]
        fn looking_ahead_as_it_falls_in_it_comes_out_looking_straight_up_and_stays_so_without_spinning() {
            // Looking north as it falls in, it comes out of the wall looking
            // straight up; righting, it keeps looking up, the view turning
            // no faster than it rights itself (no spin as the pitch comes up
            // to as far up as the view can look).
            let (mut p, mut world) = dropped(3.0, 0.0);
            let settings = PlayerSettings::default();
            hold(&mut p, &mut world, &settings, MoveInput::default(), 1);
            until_through(&mut p, &mut world, &settings);
            assert!((p.own_look() * Vec3::NEG_Z).distance(Vec3::Y) < 1e-3 && p.righting);
            let (mut was, mut t) = (p.own_look(), 0.0);
            while p.righting {
                step(&mut p, &mut world, &settings, MoveInput::default(), DT);
                t += DT;
                assert!(t < 1.0, "still righting after a second");
                let now = p.own_look();
                assert!(now.angle_between(was) < 1.1 * FLIP * DT, "turned {} in a step", now.angle_between(was));
                assert!((now * Vec3::NEG_Z).y > 0.999, "looking along {}", now * Vec3::NEG_Z);
                was = now;
            }
            assert!(p.frame == Frame::LEVEL && p.pitch > 1.54);
        }

        #[test]
        fn floor_to_floor_it_comes_out_going_up_and_falls_back_in_for_good() {
            // Two holes in the floor 10 m apart: in at the one, out of the
            // other going up, upside down; back down into it, out of the
            // first... for ten seconds, never coming to rest, never off the
            // ends, nor drifting off across them. The view comes round each
            // time by rolling about where it looks, never swinging over
            // through looking up or down: looking north, along the way the
            // warp turns things about, or east, across it, or between.
            for yaw in [0.0, -FRAC_PI_2, 0.7] {
                let mut world = floor_world(None);
                world.warps = pairs(&[(lying(Vec3::ZERO), lying(Vec3::new(10.0, 0.0, 0.0)))]);
                let settings = PlayerSettings::default();
                let mut p = Player { pos: Vec3::new(0.1, 3.0, 0.2), yaw, ..default() };
                let (mut through, mut top, mut sight) = (0, p.look_rotation() * Vec3::Y, p.sight().1);
                for k in 0..600 {
                    let was = p.through.is_some();
                    step(&mut p, &mut world, &settings, MoveInput::default(), DT);
                    through += p.warped.is_some() as usize;
                    let near = [0.0, 10.0].iter().map(|x| Vec2::new(p.pos.x - x, p.pos.z).length()).fold(f32::MAX, f32::min);
                    assert!(near < 0.3 && !p.grounded && p.vel.with_y(0.0).length() < 1e-3, "{yaw} {k}: at {} going {}", p.pos, p.vel);
                    // (Through a warp, the body or just the eye, as it's seen
                    // from one end or the other: else just as it was.)
                    let jumped = p.warped.is_some() || p.through.is_some() != was;
                    let apart = |a: Vec3, b: Vec3| if jumped { turned_apart(&world.warps, a, b) } else { a.angle_between(b) };
                    let (now, along) = (p.look_rotation() * Vec3::Y, p.sight().1);
                    assert!(along.y.abs() < 1e-3 && apart(along, sight) < 1e-3, "{yaw} {k}: looking along {along}, from {sight}");
                    assert!(apart(now, top) < 1.1 * FLIP * DT, "{yaw} {k}: the view's top went from {top} to {now}");
                    (top, sight) = (now, along);
                }
                assert!(through >= 8, "{yaw}: {through} times through");
            }
        }

        #[test]
        fn floor_over_ceiling_at_the_fastest_fall_stays_in_the_loop_and_on_the_line() {
            // A hole in the floor that lets out of one in a ceiling right
            // over it, 8 m up: falling through it again and again, as fast as
            // anything falls, for ten seconds: never out of it, never back
            // up through it, never off the line down.
            let mut world = floor_world(None);
            let ceiling = Gate::new(Vec3::new(0.0, 8.0, 0.0), facing(Vec3::NEG_Y, Vec3::Y, Vec3::NEG_Z), DOOR);
            world.warps = pairs(&[(lying(Vec3::ZERO), ceiling)]);
            let settings = PlayerSettings::default();
            let mut p = Player { pos: Vec3::new(0.13, 6.0, -0.21), vel: Vec3::NEG_Y * FASTEST, ..default() };
            let mut through = 0;
            for _ in 0..600 {
                step(&mut p, &mut world, &settings, MoveInput::default(), DT);
                through += p.warped.is_some() as usize;
                assert!(p.pos.y > -0.1 && p.pos.y < 8.0 && p.vel.y <= 0.0, "at {} going {}", p.pos, p.vel);
                assert!((p.pos.x - 0.13).abs() < 1e-4 && (p.pos.z + 0.21).abs() < 1e-4, "drifted to {}", p.pos);
            }
            // (Each time 8 m at 60 m/s: 7.5 times a second.)
            assert!((70..=76).contains(&through) && (p.vel.y + FASTEST).abs() < 1e-3, "{through} times through, going {}", p.vel);
        }

        #[test]
        fn falling_feet_first_through_a_floor_the_eye_goes_on_down_with_no_jump() {
            // At every step of the way the eye goes on from where it was,
            // through the warp as it goes into it, no further than the body
            // went and the frame's coming round swung it; and the view's
            // look too.
            for pitch in [-0.6, 0.0, -1.5] {
                let (mut p, mut world) = dropped(2.0, pitch);
                let settings = PlayerSettings::default();
                let mut through = 0;
                for k in 0..90 {
                    let (middle, sight, was) = (p.pos, p.sight(), p.through.is_some());
                    step(&mut p, &mut world, &settings, MoveInput::default(), DT);
                    let now = p.sight();
                    through += p.through.is_some() as usize;
                    // (And where an eye can be: over the floor, out of the wall.)
                    assert!(now.0.y > 0.0 && now.0.x < 10.0, "{pitch} {k}: the eye's at {}, in the floor or the wall", now.0);
                    // (Through a warp, the body or just the eye: from one end
                    // or the other. Else as it was, but for how far the body
                    // went, and the frame coming round swung it; the line of
                    // sight kept, but for as far up as it can look.)
                    let jumped = p.warped.is_some() || p.through.is_some() != was;
                    let (gone, turned) = match jumped {
                        true => (apart(&world.warps, now.0, sight.0) - apart(&world.warps, p.pos, middle), turned_apart(&world.warps, now.1, sight.1)),
                        false => (now.0.distance(sight.0) - p.pos.distance(middle), now.1.angle_between(sight.1)),
                    };
                    assert!(gone <= 2.0 * RIGHTING * DT * EYE + 1e-3, "{pitch} {k}: the eye went from {} to {}", sight.0, now.0);
                    assert!(turned < 0.025, "{pitch} {k}: looked from {} to {}", sight.1, now.1);
                }
                // (It was through: the middle went first.)
                assert!(through >= 2, "{pitch}: the eye was through {through} times");
            }
        }

        #[test]
        fn the_eye_swinging_round_behind_the_end_it_came_out_of_stays_through_it_till_it_is_out() {
            // Come out of the end on the wall near its top edge, a hair out
            // of it, up into the wall: as the frame comes round to up, the
            // eye swings up past that edge while it's still behind the
            // wall's face. It's seen from through the warp till it's out in
            // front of the wall, never from inside it.
            let (mut p, world) = dropped(2.0, 0.0);
            let b = world.warps.gates()[1];
            p.pos = b.out(Vec3::new(0.0, 0.9, 0.05));
            let mut held = 0;
            for k in 0..=32 {
                let turn = k as f32 * 0.05;
                p.frame = Frame::upright(Vec3::X * turn.cos() + Vec3::Y * turn.sin());
                find_eye(&mut p, &world);
                let (own, eye) = (p.own_eye(), p.eye());
                assert!(eye.x < 10.0, "{k}: the eye's at {eye}, in the wall");
                assert_eq!(p.through.is_some(), own.x > 10.0, "{k}: through {:?} with the eye at {own}", p.through);
                held += (p.through.is_some() && b.local(own).y > b.half.y) as usize;
            }
            assert!(held >= 2, "held through only {held} times past the edge");
        }

        #[test]
        fn just_before_and_after_going_in_the_eye_is_on_the_near_side_of_it() {
            // The middle through, the eye not yet: the eye's where it was
            // going, over the hole, looking down into it; the line from the
            // camera there goes on through the hole to where the body is.
            let (mut p, mut world) = dropped(2.0, -1.2);
            let settings = PlayerSettings::default();
            until_through(&mut p, &mut world, &settings);
            let (eye, dir) = p.sight();
            assert!(p.through.is_some() && eye.y > 0.0 && eye.y < EYE && (eye.x - 0.1).abs() < 0.05, "eye at {eye}");
            assert!(p.pos.x > 9.0 && p.pos.x < 10.0, "middle at {}", p.pos);
            let legs = world.warps.legs(eye, eye + dir * 2.0);
            assert!(legs.len() == 2 && legs[1].from.x > 9.9, "{legs:?}");
        }

        #[test]
        fn in_noclip_through_a_closed_end_or_beside_one_it_goes_on_as_if_there_were_none() {
            let settings = PlayerSettings::default();
            let (a, b) = (door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(20.0, 1.1, 5.0), Vec3::X));
            let walk = |warps: Warps, x: f32, mode: MoveMode| -> Player {
                let mut world = floor_world(None);
                world.warps = warps;
                let mut p = standing(&mut world, x, 4.0);
                p.set_mode(mode);
                hold(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, ..default() }, 120);
                p
            };
            let none = walk(Warps::default(), 0.2, MoveMode::Walk);
            for (warps, x, mode) in [
                (pairs(&[(a, b)]), 0.2, MoveMode::Noclip),
                (pairs(&[(Gate { open: false, ..a }, b)]), 0.2, MoveMode::Walk),
                (pairs(&[(a, b)]), 0.9, MoveMode::Walk),
                (pairs(&[(a, b)]), -0.75, MoveMode::Walk),
            ] {
                let p = walk(warps, x, mode);
                assert!(p.pos.z < -4.0 && (p.pos.x - x).abs() < 1e-3 && p.warped.is_none(), "{mode:?} from x = {x}: at {}", p.pos);
                if mode == MoveMode::Walk && x == 0.2 {
                    assert_eq!(p.pos, none.pos);
                }
            }
        }

        #[test]
        fn what_it_went_through_is_said_in_that_step_and_only_then() {
            let mut world = floor_world(None);
            let (a, b) = (door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(20.0, 1.1, 5.0), Vec3::X));
            world.warps = pairs(&[(a, b)]);
            let settings = PlayerSettings::default();
            let mut p = standing(&mut world, 0.2, 2.0);
            let mut said = Vec::new();
            for k in 0..60 {
                let was = p.pos;
                step(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, ..default() }, DT);
                if let Some(m) = p.warped {
                    said.push(k);
                    assert!(m == world.warps.map(0) && b.front(p.pos) > 0.0 && a.front(was) > 0.0);
                }
            }
            assert_eq!(said.len(), 1);
            // Carried, or pulled after a step, through it: so too (pulled,
            // added to the step's).
            let mut p = standing(&mut world, 0.2, 0.3);
            carry(&mut p, &mut world, Vec3::NEG_Z * 30.0, DT);
            assert!(p.warped == Some(world.warps.map(0)) && p.pos.x > 19.0);
            carry(&mut p, &mut world, Vec3::X * 3.0, DT);
            assert!(p.warped.is_none());
            let mut p = standing(&mut world, 0.2, 0.3);
            step(&mut p, &mut world, &settings, MoveInput::default(), DT);
            assert!(p.warped.is_none());
            pulled(&mut p, &mut world, Vec3::NEG_Z * 0.5, Vec3::ZERO, DT);
            assert!(p.warped == Some(world.warps.map(0)), "{:?}", p.warped);
        }

        #[test]
        fn an_end_that_moved_over_the_body_takes_it_through() {
            // An end put down over someone standing still (moved there since
            // the frame before): through it, once.
            let mut world = floor_world(None);
            let (a, b) = (door(Vec3::new(0.0, 1.1, 0.3), Vec3::Z), door(Vec3::new(20.0, 1.1, 5.0), Vec3::X));
            world.warps = pairs(&[(a, b)]);
            let settings = PlayerSettings::default();
            let mut p = standing(&mut world, 0.2, 0.0);
            assert!(p.warped.is_none() && p.pos.z < 0.3);
            let moved = Gate { pos: Vec3::new(0.0, 1.1, -0.3), carry: crate::procedural::warp::Map { turn: Quat::IDENTITY, shift: Vec3::new(0.0, 0.0, -0.6) }, ..world.warps.gates()[0] };
            let still = world.warps.gates()[1];
            world.warps.set(vec![moved, still]);
            step(&mut p, &mut world, &settings, MoveInput::default(), DT);
            assert!(p.warped.is_some() && p.pos.x > 19.0, "at {}", p.pos);
            world.warps.set(vec![Gate { carry: Map::SAME, ..moved }, still]);
            hold(&mut p, &mut world, &settings, MoveInput::default(), 10);
            assert!(p.warped.is_none() && p.pos.x > 19.0);
        }

        #[test]
        fn a_pair_far_off_changes_nothing_to_the_last_bit() {
            // A walk with all sorts in it (turning, jumping, crouching,
            // sprinting, into a wall, flying, seen from behind and not), with
            // a pair of ends far off and with none: the same to the last
            // bit, the camera too.
            let run = |warps: Warps| -> Vec<[u32; 16]> {
                let mut world = floor_world(Some(5.0));
                world.warps = warps;
                let settings = PlayerSettings { dash: true, ..default() };
                let mut p = Player { pos: Vec3::new(0.0, HALF + RADIUS + 0.01, 0.0), ..default() };
                let mut out = Vec::new();
                for k in 0..360 {
                    let input = MoveInput {
                        dir: Vec2::new(((k / 40) % 3) as f32 - 1.0, if k % 90 < 70 { 1.0 } else { -1.0 }),
                        sprint: k % 120 > 60,
                        up: k % 50 == 10 || k % 50 == 14,
                        jump: k % 50 == 14,
                        crouch: (200..230).contains(&k),
                        down: (200..230).contains(&k),
                        ..default()
                    };
                    p.yaw += 0.013;
                    p.pitch = (k as f32 * 0.02).sin() * 0.5;
                    p.third_person = k > 180;
                    if k == 300 {
                        p.set_mode(MoveMode::Fly);
                    }
                    step_eased(&mut p, &mut world, &settings, input, 0.05, DT);
                    let at = view(&mut p, &mut world, &settings, DT);
                    let (eye, dir) = p.sight();
                    let bits = [p.pos, p.vel, at, eye, dir].map(|v| v.to_array().map(f32::to_bits));
                    out.push([bits[0][0], bits[0][1], bits[0][2], bits[1][0], bits[1][1], bits[1][2], bits[2][0], bits[2][1], bits[2][2], bits[3][0], bits[3][1], bits[3][2], bits[4][0], bits[4][1], p.yaw.to_bits(), p.boom.to_bits()]);
                }
                out
            };
            let far = pairs(&[(door(Vec3::new(80.0, 1.1, 80.0), Vec3::Z), lying(Vec3::new(-80.0, 0.0, -70.0)))]);
            assert!(run(Warps::default()) == run(far));
        }

        #[test]
        fn seen_from_behind_the_camera_follows_through_a_doorway_without_a_jump() {
            // Walking through a doorway pair in third person: the camera
            // stays behind on the near side as the body goes through (seen
            // through the warp from there), and goes on from where it was
            // each frame, as the body goes, all the way through; the
            // crosshair's line goes on from the camera through the pivot.
            let mut world = floor_world(None);
            let (a, b) = (door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(20.0, 1.1, 5.0), Vec3::X));
            world.warps = pairs(&[(a, b)]);
            let settings = PlayerSettings::default();
            let mut p = third_person_at(&mut world, 0.2, 5.0);
            p.yaw = 0.0;
            let walk = MoveInput { dir: Vec2::Y, ..default() };
            let mut at = Vec3::ZERO;
            for _ in 0..60 {
                step(&mut p, &mut world, &settings, walk, DT);
                at = view(&mut p, &mut world, &settings, DT);
            }
            let (mut behind, mut beyond) = (0, 0);
            for k in 0..150 {
                step(&mut p, &mut world, &settings, walk, DT);
                let now = view(&mut p, &mut world, &settings, DT);
                let jump = apart(&world.warps, now, at);
                assert!(jump < settings.walk_speed * DT * 1.2 + 0.02, "{k}: the camera went from {at} to {now}");
                if p.camera_through.is_some() {
                    behind += 1;
                    // (On the near side, looking at the end the body's
                    // beyond.)
                    assert!(a.front(now) > 0.0 && now.x.abs() < 1.0, "{k}: camera at {now}");
                }
                if p.pos.x > 20.0 && p.camera_through.is_none() {
                    beyond += 1;
                }
                // (The crosshair's line from the camera goes through the
                // pivot, through the warp if that's between.)
                let (from, dir) = p.sight();
                let legs = world.warps.legs(now, now + turned(p.camera_through, p.own_look()) * Vec3::NEG_Z * 20.0);
                assert!(legs.iter().any(|l| l.dir().distance(dir) < 1e-3 && (from - l.from).cross(l.dir()).length() < 1e-3), "{k}: {from} {dir} {legs:?}");
                at = now;
            }
            assert!(behind > 20 && beyond > 20, "{behind} frames behind, {beyond} beyond");
        }

        #[test]
        fn seen_from_behind_through_a_warp_the_camera_keeps_out_of_walls_on_the_near_side() {
            // A wall 2 m behind the end walked into: once the body's through,
            // the camera's still behind it on the near side, and kept short
            // of that wall there, as it was before (the rays keeping walls
            // off the lens go on through the warp too).
            let at = |x: f32, y: f32| Vec3::new(x, y, 2.0);
            let (e, f, g, h) = (at(-100.0, 0.0), at(100.0, 0.0), at(100.0, 3.0), at(-100.0, 3.0));
            let mut tris = floor_world(None).triangles().to_vec();
            tris.extend([[e, g, f], [e, h, g]]);
            let mut world = CollisionWorld::new(tris, 2.0);
            let (a, b) = (door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(20.0, 1.1, 5.0), Vec3::X));
            world.warps = pairs(&[(a, b)]);
            let settings = PlayerSettings::default();
            let mut p = third_person_at(&mut world, 0.2, 1.4);
            p.yaw = 0.0;
            // (Walked in, and stood still just past the far end: the camera
            // has all the time it needs to ease back as far as it can.)
            let (mut behind, mut went) = (0, false);
            for k in 0..120 {
                let input = if went { MoveInput::default() } else { MoveInput { dir: Vec2::Y, ..default() } };
                step(&mut p, &mut world, &settings, input, DT);
                went |= p.warped.is_some();
                let now = view(&mut p, &mut world, &settings, DT);
                if p.camera_through.is_some() {
                    behind += 1;
                }
                if a.front(now) > 0.0 && now.x.abs() < 1.0 {
                    assert!(now.z < 2.0 - 0.1, "{k}: the camera's at {now}, through the wall");
                }
            }
            assert!(behind > 60 && p.pos.x > 20.0 && p.pos.x < 21.0, "{behind} frames behind the body, at {}", p.pos);
        }

        #[test]
        fn the_free_camera_goes_through_warps_too_and_comes_round_again() {
            // Let out over the hole in the floor and flown down into it (C):
            // out of the wall, turned as the warp turns things, going out
            // from the wall; then round to stand upright, the line of sight
            // kept (to a degree) as it comes.
            use bevy::ecs::system::RunSystemOnce;
            let (_, world) = dropped(2.0, 0.0);
            let mut w = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(DT));
            w.insert_resource(time);
            let mut keys = ButtonInput::<KeyCode>::default();
            keys.press(KeyCode::KeyC);
            w.insert_resource(keys);
            w.insert_resource(ButtonInput::<MouseButton>::default());
            w.insert_resource(world);
            w.insert_resource(PlayerSettings::default());
            w.insert_resource(GameState { menu_open: false, ..default() });
            w.insert_resource(CellTracker::default());
            let free = FreeCam { pos: Vec3::new(0.1, 1.5, 0.2), pitch: -0.4, ..default() };
            w.insert_resource(Player { pos: Vec3::new(-20.0, HALF + RADIUS, 0.0), free: Some(free), ..default() });
            let (mut out, mut sight) = (None, Vec3::ZERO);
            for k in 0..120 {
                w.run_system_once(movement).unwrap();
                let free = w.resource::<Player>().free.expect("still out");
                let now = free.look() * Vec3::NEG_Z;
                match out {
                    None if free.pos.x > 5.0 => {
                        // (Out of the wall, its up into it: going out from it.)
                        // (A step round already, eased: quick at first.)
                        assert!(free.frame.up().dot(Vec3::X) > 0.95 && free.righting, "{k}: up {}", free.frame.up());
                        (out, sight) = (Some(k), now);
                    }
                    Some(_) if free.righting => assert!(now.angle_between(sight) < 1f32.to_radians(), "{k}: looking along {now}, not {sight}"),
                    _ => {}
                }
            }
            let free = w.resource::<Player>().free.unwrap();
            assert!(out.is_some_and(|k| k < 30) && !free.righting && free.frame == Frame::LEVEL, "out at {out:?}, up {}", free.frame.up());
            assert!(free.pos.x < 10.0 && (free.look() * Vec3::NEG_Z).angle_between(sight) < 1f32.to_radians());
        }

        #[test]
        fn in_a_vehicle_the_view_is_put_through_warps_once_it_has_moved() {
            // (The system that does it runs, its parts not clashing: with
            // no vehicle it leaves the view as it is.)
            use bevy::ecs::system::RunSystemOnce;
            let mut w = World::new();
            let mut world = floor_world(None);
            world.warps = pairs(&[(door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(20.0, 1.1, 5.0), Vec3::X))]);
            w.insert_resource(world);
            w.insert_resource(crate::vehicles::Driving::default());
            w.insert_resource(crate::props::Props::default());
            let seat = Seat {
                hips: Vec3::Y,
                rot: Quat::IDENTITY,
                reach: [Vec3::ZERO; 4],
                lean: 0.0,
                eye: Vec3::new(0.0, 1.5, -0.5),
                pivot: Vec3::new(0.0, 2.0, 0.0),
                distance: 4.0,
                sitting: 1.0,
                turned: 0.0,
                stoop: 0.0,
                look: 0.0,
                framed: false,
                armed: false,
                sway: Vec2::ZERO,
                tilt: 0.0,
            };
            w.insert_resource(Player { seat: Some(seat), ..default() });
            let camera = w.spawn((MainCamera, Transform::from_xyz(1.0, 2.0, 3.0))).id();
            w.run_system_once(seat_view).unwrap();
            assert_eq!(w.get::<Transform>(camera).unwrap().translation, Vec3::new(1.0, 2.0, 3.0));
        }

        /// A crate `half` its size each way at `at`, standing still.
        fn crate_at(at: Vec3, half: Vec3) -> Obb {
            Obb { pos: at, rot: Quat::IDENTITY, half, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 30.0, form: Form::Cuboid }
        }

        /// The doorway of [`walking_through_a_doorway_pair_goes_on_straight_out_of_the_other_end_as_fast`]
        /// on [`floor_world`] (in at the front of an end at the origin facing
        /// +z, walking along -z; out of the front of one at (20, ·, 5) facing
        /// +x), the far end `sunk` lower against its floor (higher, below
        /// nought).
        fn doorway(sunk: f32) -> (CollisionWorld, Gate, Gate) {
            let mut world = floor_world(None);
            let (a, b) = (door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(20.0, 1.1 - sunk, 5.0), Vec3::X));
            world.warps = pairs(&[(a, b)]);
            (world, a, b)
        }

        /// A body (a cylinder, or a capsule) standing at `(0.2, ·, z)`
        /// walked along -z for `frames`: where it was after each, and how
        /// many times it went through a warp.
        fn walk_in(world: &mut CollisionWorld, cylinder: bool, z: f32, frames: usize) -> (Player, Vec<Vec3>, usize) {
            let settings = PlayerSettings { body: if cylinder { BodyShape::Cylinder } else { BodyShape::Capsule }, ..default() };
            let mut p = standing(world, 0.2, z);
            let (mut at, mut through) = (Vec::new(), 0);
            for _ in 0..frames {
                step(&mut p, world, &settings, MoveInput { dir: Vec2::Y, ..default() }, DT);
                at.push(p.pos);
                through += p.warped.is_some() as usize;
            }
            (p, at, through)
        }

        #[test]
        fn a_crate_stood_in_front_of_the_far_end_stops_a_body_walking_in_at_the_opening() {
            // Up against the far end, or a little out from it: the body
            // walks into the near end only as far as the crate lets the part
            // of it that's through go, and stays there, never through,
            // pressing the crate away from the far end (where it is: out of
            // its face towards the end, along -x there).
            for cylinder in [false, true] {
                for gap in [0.0, 0.1, 0.2] {
                    let (mut world, ..) = doorway(0.0);
                    world.boxes_mut().push(crate_at(Vec3::new(20.5 + gap, 0.5, 5.0), Vec3::splat(0.5)));
                    let (p, at, through) = walk_in(&mut world, cylinder, 3.0, 120);
                    let held = 0.35 - gap;
                    assert!(through == 0 && (p.pos.z - held).abs() < 0.015 && (p.pos.x - 0.2).abs() < 1e-3, "{cylinder} {gap}: at {} after {through}", p.pos);
                    assert!(at[60..].iter().all(|q| q.distance(p.pos) < 0.01), "{cylinder} {gap}: didn't stay");
                    let t = p.touches.iter().find(|t| t.body == 0).unwrap_or_else(|| panic!("{cylinder} {gap}: not pressed"));
                    let m = t.through.expect("through");
                    assert!(m.dir(t.normal).distance(Vec3::NEG_X) < 1e-3 && t.speed > 0.0 && (m.point(t.point).x - (20.0 + gap)).abs() < 2e-3, "{t:?}");
                }
            }
        }

        #[test]
        fn with_room_for_a_body_beyond_the_far_end_it_goes_through_and_stands_between() {
            for cylinder in [false, true] {
                let (mut world, ..) = doorway(0.0);
                world.boxes_mut().push(crate_at(Vec3::new(21.5, 0.5, 5.0), Vec3::splat(0.5)));
                let (p, _, through) = walk_in(&mut world, cylinder, 3.0, 120);
                assert!(through == 1 && (p.pos.x - 20.65).abs() < 0.015 && (p.pos.z - 5.2).abs() < 0.01, "{cylinder}: at {} after {through}", p.pos);
                assert!(p.touches.iter().any(|t| t.body == 0 && t.through.is_none()) && p.grounded);
            }
        }

        /// A wall across x at `x` from z = 10 to 30, 3 m high, facing +x (or
        /// -x).
        fn wall_across(x: f32, facing: f32) -> [[Vec3; 3]; 2] {
            let p = |y: f32, z: f32| Vec3::new(x, y, 20.0 - z * facing);
            [[p(0.0, -10.0), p(0.0, 10.0), p(3.0, 10.0)], [p(0.0, -10.0), p(3.0, 10.0), p(3.0, -10.0)]]
        }

        #[test]
        fn a_wall_just_beyond_the_far_end_lets_a_body_in_only_as_far_as_there_is_room() {
            // One end flat on a wall (at x = 10, facing -x), its twin
            // facing another wall `gap` off: walked into, the body goes in
            // as far as that wall lets it, the wall the near end's on no
            // hindrance, and through only with room for it; backed out, it
            // comes out.
            let settings = PlayerSettings::default();
            for (gap, held) in [(0.2, Some(9.85)), (0.3, Some(9.95)), (0.6, None)] {
                let mut world = floor_world(Some(10.0));
                let tris: Vec<[Vec3; 3]> = world.triangles().iter().copied().chain(wall_across(-10.0, 1.0)).collect();
                world = CollisionWorld::new(tris, 2.0);
                world.warps = pairs(&[(door(Vec3::new(10.0, 1.1, 0.0), Vec3::NEG_X), door(Vec3::new(-10.0 + gap, 1.1, 20.0), Vec3::NEG_X))]);
                let mut p = standing(&mut world, 7.0, 0.2);
                p.yaw = yaw_in(p.frame, Vec3::X);
                let mut through = 0;
                for _ in 0..90 {
                    step(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, ..default() }, DT);
                    through += p.warped.is_some() as usize;
                    assert!(p.pos.x < 10.0 && (p.pos.z < 10.0 || p.pos.x < -10.0 + gap), "{gap}: behind an end at {}", p.pos);
                }
                match held {
                    Some(x) => assert!(through == 0 && (p.pos.x - x).abs() < 0.015, "{gap}: at {} after {through}", p.pos),
                    None => assert!(through == 1 && (p.pos.x - -9.65).abs() < 0.015 && (p.pos.z - 19.8).abs() < 0.01, "{gap}: at {}", p.pos),
                }
                hold(&mut p, &mut world, &settings, MoveInput { dir: Vec2::NEG_Y, ..default() }, 60);
                assert!(p.pos.x < 8.0 && (p.pos.z - 0.2).abs() < 0.01, "{gap}: backed out to {}", p.pos);
            }
        }

        #[test]
        fn pushed_back_over_the_end_it_came_out_of_by_a_box_it_comes_back_out_of_the_one_it_went_into_once() {
            // Stood just out of the far end, facing on out of it: a box
            // coming at it shoves it back through, and it comes out of the
            // near end backwards, facing it, and stays out while the box is
            // in the far end's mouth.
            for cylinder in [false, true] {
                let settings = PlayerSettings { body: if cylinder { BodyShape::Cylinder } else { BodyShape::Capsule }, ..default() };
                let (mut world, ..) = doorway(0.0);
                let mut p = Player { pos: Vec3::new(20.15, HALF + RADIUS + 0.01, 5.2), ..default() };
                p.yaw = yaw_in(p.frame, Vec3::X);
                hold(&mut p, &mut world, &settings, MoveInput::default(), 10);
                assert!(p.warped.is_none() && (p.pos.x - 20.15).abs() < 1e-3, "{cylinder}: {}", p.pos);
                world.boxes_mut().push(crate_at(Vec3::new(21.0, 0.5, 5.2), Vec3::splat(0.5)));
                // (Put a little further in each frame, but going nowhere: the
                // body's pushed out of it, not carried along by it.)
                let mut through = Vec::new();
                for k in 0..90 {
                    let b = &mut world.boxes_mut()[0];
                    b.pos.x = (b.pos.x - 0.04).max(20.5);
                    step(&mut p, &mut world, &settings, MoveInput::default(), DT);
                    if let Some(m) = p.warped {
                        through.push((k, m));
                    }
                }
                assert!(through.len() == 1 && through[0].1 == world.warps.map(1), "{cylinder}: {through:?}");
                assert!(p.pos.z >= 0.35 - 0.01 && (p.pos.x - 0.2).abs() < 0.01 && p.sight().1.distance(Vec3::NEG_Z) < 0.01, "{cylinder}: at {} looking {}", p.pos, p.sight().1);
            }
        }

        #[test]
        fn falling_into_a_floor_whose_far_end_has_a_block_before_it_it_stands_where_that_holds_it_and_falls_through_where_not() {
            // A hole in the floor that lets out of a wall (its end's bottom
            // on the floor there), and a block half a metre high against
            // the wall in front of the end's lower part. Over the part of
            // the hole that lets out over the block: through, onto it or
            // past it. Over the part that lets out into it: held up, stood
            // on the hole as on a floor.
            let settings = PlayerSettings::default();
            for (z, falls) in [(0.0, true), (0.75, false)] {
                let mut world = floor_and_wall();
                world.warps = pairs(&[(lying(Vec3::ZERO), door(Vec3::new(10.0, 1.1, 0.0), Vec3::NEG_X))]);
                world.boxes_mut().push(crate_at(Vec3::new(9.6, 0.25, 0.0), Vec3::new(0.4, 0.25, 1.0)));
                let mut p = Player { pos: Vec3::new(0.1, HALF + RADIUS + 0.01, z), ..default() };
                let mut through = 0;
                for _ in 0..120 {
                    step(&mut p, &mut world, &settings, MoveInput::default(), DT);
                    through += p.warped.is_some() as usize;
                }
                if falls {
                    // (Out of the wall, and down onto the block's top or the
                    // floor past it; not in it.)
                    let on = if p.pos.x > 9.2 - RADIUS { 0.5 } else { 0.0 };
                    assert!(through == 1 && p.pos.x < 10.0 - RADIUS + 0.01 && p.grounded && (p.pos.y - (on + HALF + RADIUS)).abs() < 0.02, "{z}: at {} after {through}", p.pos);
                } else {
                    assert!(through == 0 && p.pos.y > 0.0 && p.grounded && (p.pos.y - (HALF + RADIUS)).abs() < 0.02, "{z}: at {} after {through}", p.pos);
                }
            }
        }

        #[test]
        fn a_far_floor_a_little_higher_is_stepped_up_onto_and_one_lower_down_onto() {
            // The far end sunk 0.3 or 0.45 m into its floor, or standing that
            // high off it: walked in, through, and on along the far floor at
            // its height; walked back, back through and on along the near
            // floor at its. Sunk 0.8 m, there's no getting in (the far floor's
            // a wall in the way of the part of it that's through).
            for cylinder in [false, true] {
                let settings = PlayerSettings { body: if cylinder { BodyShape::Cylinder } else { BodyShape::Capsule }, ..default() };
                for sunk in [0.3, 0.45, -0.3, -0.45] {
                    let (mut world, a, b) = doorway(sunk);
                    let (mut p, at, through) = walk_in(&mut world, cylinder, 3.0, 90);
                    let stood = HALF + RADIUS;
                    assert!(through == 1 && p.pos.x > 21.0 && (p.pos.y - stood).abs() < 0.02 && p.grounded, "{cylinder} {sunk}: at {} after {through}", p.pos);
                    // (Never behind either end on the way.)
                    assert!(at.iter().all(|q| q.x > 1.0 || q.z > -0.01), "{cylinder} {sunk}: behind the near end");
                    assert!((p.vel.x - settings.walk_speed).abs() < 0.2, "{cylinder} {sunk}: going {}", p.vel);
                    p.yaw = yaw_in(p.frame, Vec3::NEG_X);
                    let mut back = 0;
                    for _ in 0..90 {
                        step(&mut p, &mut world, &settings, MoveInput { dir: Vec2::Y, ..default() }, DT);
                        back += p.warped.is_some() as usize;
                        assert!(p.pos.x < 15.0 || b.front(p.pos) > -0.01, "{cylinder} {sunk}: behind the far end at {}", p.pos);
                    }
                    assert!(back == 1 && a.front(p.pos) > 1.0 && (p.pos.y - stood).abs() < 0.02 && p.grounded, "{cylinder} {sunk}: back at {} after {back}", p.pos);
                }
                let (mut world, ..) = doorway(0.8);
                let (p, _, through) = walk_in(&mut world, cylinder, 3.0, 90);
                assert!(through == 0 && (p.pos.z - 0.35).abs() < 0.015, "{cylinder}: at {} after {through}", p.pos);
            }
        }

        #[test]
        fn out_of_a_ceiling_too_near_the_floor_for_a_body_there_is_no_way_through() {
            // The far end lying face down 0.5 m over the floor: no room to
            // come out, so walked into, the body's stopped at the opening
            // (its middle a hair short of it); 1.5 m over it, it comes out,
            // falls and stands.
            for cylinder in [false, true] {
                for (high, room) in [(0.5, false), (1.5, true)] {
                    let mut world = floor_world(None);
                    let ceiling = Gate::new(Vec3::new(20.0, high, 5.0), facing(Vec3::NEG_Y, Vec3::Y, Vec3::NEG_Z), DOOR);
                    world.warps = pairs(&[(door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), ceiling)]);
                    let (p, at, through) = walk_in(&mut world, cylinder, 3.0, 120);
                    if room {
                        assert!(through == 1 && p.grounded && (p.pos.y - (HALF + RADIUS)).abs() < 0.02 && p.pos.x > 19.0, "{cylinder} {high}: at {} after {through}", p.pos);
                    } else {
                        assert!(through == 0 && p.pos.z > 0.0 && p.pos.z < 0.01, "{cylinder} {high}: at {} after {through}", p.pos);
                        assert!(at[60..].iter().all(|q| q.z > 0.0), "{cylinder} {high}");
                    }
                }
            }
        }
    }
}
