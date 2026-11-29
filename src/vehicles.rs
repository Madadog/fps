//! Vehicles: a motorcycle, a sedan, a jeep, a helicopter, the arthropod (a
//! walker on six legs) and a skateboard. Some are parked near the start of
//! open-air worlds (not the arthropod; the skateboard only in a skate
//! park), and the spawn menu puts down more.
//! E gets in (stood by one of its sides: not over its nose or its
//! tail) and out, by the door on that side ([`Boarding`]): the body goes to
//! stand by it, clear of its swing as it opens, steps round into the
//! doorway, stoops in under the roof and between the pillars onto the
//! seat, and sits back (across to it, from the side away from it; the
//! motorcycle's rider swings a leg over), the controls taken only once sat
//! down; out is the same the other way, the door shutting by itself after.
//! At once, if it's going fast. Stood before a car's nose or behind its
//! tail, E opens its bonnet or its boot instead (the jeep's tailgate), to
//! stay open until it's shut the same way. The motorcycle (no door, nothing
//! round its seat) is got onto from anywhere near it: from before its nose
//! or behind its tail the rider goes round to the nearer side with room;
//! stood over it, as high as its seat, they get straight down onto it.
//! Parked, it leans over onto its side stand; on it, the rider lifts it
//! off (they get on it leaning, and off it upright, the stand going down
//! after).
//!
//! All but the arthropod have seats besides the driver's ([`Kind::seats`]):
//! the sedan and the jeep one beside the driver and two behind (the
//! sedan's, on a low bench between its back wheels' arches, by its back
//! doors; the jeep's, open over its bench, climbed into over the side from
//! the flare over its back wheel), the helicopter one beside the pilot,
//! the motorcycle its pillion. E gets into whichever the settings say
//! ([`SeatPick`]): the nearest free one; or the driver's, unless the
//! crosshair's on another (and with the driver's taken, the nearest). Each
//! is got into and out of by its own doorway, across from the other side
//! as the driver's is. Whoever's in the driver's seat drives it; the others
//! ride along (the view turning with it), and with no one in the driver's
//! seat it goes nowhere. The motorcycle's pillion is left be with no one on
//! it to ride behind: no one gets onto the back of it by mistake.
//!
//! Whoever's in a seat is thrown about in it as the vehicle goes
//! ([`Sway`]): forward as it slows, back into the seat as it speeds up, out
//! of a turn (on the motorcycle, into it, leaning with it), pressed down
//! into the seat and slumping as it lands and lifted off it as it drops,
//! hardest in a crash, swinging back and settling after; as far as they
//! can without letting go of what they hold. In first person the view goes
//! with their head, if the settings say so (else it's held steady).
//!
//! Each is a rigid body in the simulation ([`crate::physics`]): its boxes
//! meet the world, the props and the other vehicles, sliding and tumbling
//! as anything else does (on its roof it scrapes to a stop), and it can be
//! knocked, shoved and carried by the gravity gun, and held by the spawn
//! menu's joints ([`crate::spawn`]) to props, to the other vehicles or to
//! the world, as a prop is: whatever's joined to it goes with it, adding
//! to the weight its wheels (or its rotor, or its legs) bear. The ones on
//! wheels are held up by them: before each step, a ray down from each
//! wheel finds the ground, and its spring and damper push off it there
//! (only push, unless the setting has the wheels pull towards a surface
//! too, enough to drive up walls), so off an edge with only some wheels on
//! it, it tips over it.
//! Where each tyre touches, it grips: across the way it faces, as far as
//! the grip setting lets it; along it, the engine turns the wheels it
//! drives (the motorcycle's back one, the sedan's front ones, all the
//! jeep's), the brakes slow them all, and the handbrake locks the back ones.
//! Pushed harder than they hold, they spin or slide. One left on its roof
//! or side stays there until E (near it, or in it) turns it back over.
//!
//! Where down isn't straight down (a world of planetoids:
//! [`crate::procedural::pull`]), each goes by the world's pull where it is:
//! the simulation pulls its body so, and its tyres hold against that, its
//! rotor holds it up against it, its legs bear it. Each keeps a frame
//! ([`Vehicle::frame`]), upright for the way up there and carried round
//! with it as a body's is: its heading, what counts as upright, its rider's
//! balance, its seats' views and the body of whoever's in it (whose frame
//! it is meanwhile) are in that. So a car drives on round a ball and parks
//! on its underside; thrown off, it falls to the nearest; the helicopter
//! climbs and sinks along that up, and flying from one planetoid to another
//! it turns over after the way up as that turns over between them.
//!
//! An engine drives them through a gearbox: it pulls hardest in the low
//! gears and in the middle of its revs, and changes up and down by itself
//! (or with Z and X, if the settings say so); braking, then reversing, goes
//! the other way. The steering turns the front wheels, less the faster it
//! goes, as the settings say ([`Handling`]); or, as they may also say, it
//! steers itself the way the camera looks. Water drags at them and, deep
//! enough, drowns the engine. The motorcycle's rider keeps it up, and it
//! leans into its turns. The helicopter's rotor spins up when someone's in
//! it and lifts it, then it climbs and sinks, turns, flies forwards and
//! back, tilting into it; empty, it winds down and drops.
//!
//! The arthropod walks ([`Vehicle::walk`]): its legs feel for what's under
//! it and hold it up off that, as high as Space and C ask, on a wall or a
//! ceiling as on a floor: walking into a wall it climbs onto it, and over
//! an edge with nothing in reach beyond, down the far side. It always faces
//! where its driver looks (W/S walk it ahead and back, A/D sideways),
//! tilting its front up or down after them too, and the view's held in its
//! frame (as it would stand untilted), third person too
//! ([`player::Seat::framed`]): on a wall, the wall's the floor. Its two
//! turrets aim at what's under the crosshair and left click fires them by
//! turns ([`gunnery`]); whatever's in hand is put away while someone's in
//! it. Empty, its legs fold and it lies on its belly (letting go of any
//! wall), and it's got into so; to get out, it lets itself down first. Its
//! legs step three at a time ([`Vehicle::tread`]), each planted until it's
//! too far from where it would stand, and it goes no faster than lets them
//! keep up without reaching further than they can: high up, where they've
//! less room, they take shorter, quicker steps (running, it's slower). Each
//! leg bends only as its joints let it ([`bend`]): its thigh within a cone
//! round the stub it's hinged on, its knee bent up and out, never folded
//! back on itself nor in under it; its feet are set down only where that
//! lets them reach, and step off before it doesn't. It's held no higher
//! than leaves them some of their length spare, however it's tilted; and a
//! foot with nothing in reach under it (past an edge, or over a thin wall)
//! swings on down round for something to stand on.
//!
//! The skateboard has no engine: its rider pushes it along with a foot (W),
//! up to a jogging pace (downhill, faster), and it rolls on when they stop
//! pushing, slowing a little (nothing holds it: up a bank, it rolls back
//! down); S drags a foot. It's stood on sideways, the
//! left foot forward, knees bent, the arms out and the head turned back
//! round to look ahead along it ([`Place::turned`]), and got onto from
//! anywhere near it, as the motorcycle is. Its deck tips over a little on
//! its trucks as it carves. Space, in place of a handbrake, kickflips it:
//! popped up off the ground, it spins once round under its rider's feet as
//! they hop up off it (the spin's only drawn: [`Vehicle::drawn`]), and
//! lands back under them. Its rider's body, from the shins up to the head,
//! is tested against what's solid after each step ([`Vehicle::bails`]):
//! run into something with it (a bar across the way at knee height, a
//! ledge, a wall, a parked car), or with the board stopping dead under
//! them, or into water over their shins, they're thrown off, going on as
//! they were, limp (a ragdoll, as the settings let it), and it rolls on
//! without them. (Nor can they get on where they wouldn't fit standing: by
//! a wall, under something low.) A creature riding it feels ahead for
//! curbs and rails as well as walls, to keep clear of them. A creature riding
//! it is thrown off the same way. Worn out (shot, say), it doesn't smoke,
//! burn or blow up: it breaks in pieces.
//!
//! Walkers drive them too, if the settings say so
//! ([`crate::enemies::EnemySettings::drive`]): one that means to get into
//! one free near it ([`Car`]) goes to it, and gets in by its side as the
//! player does, seated from the start ([`Crew`], [`carry`]), into the
//! driver's seat, or riding along (one of its own side driving it, or on
//! the way to, a seat free for it: the nearest), the driver waiting a
//! while for those on their way to it, and for anyone getting in or out;
//! allies with no one to fight get in with the player, stopped near them.
//! Those riding along get out once no one's driving it and it's stopped.
//! The driver drives it where it means to go ([`Vehicle::autopilot`]): a
//! car (or the motorcycle) brought round towards it, no faster than lets it
//! stop short of it, take the turn and stop short of a wall, going round what's in
//! the way to the clearer side and round those on its own side (slowing
//! for them), stopping short of a drop, backing up when it gets nowhere
//! and giving up after a few tries; running someone down, at where they'll
//! be, fast, on past and round again; the helicopter spun up, up over the
//! ground (higher over what's ahead), there and down well short of it; the
//! arthropod turned to it and walked there, standing off from someone
//! it's after with its guns at them ([`gunnery`]). Its engine's heard from
//! where it is ([`crate::sfx::engines`]). To get out, it stops (the
//! helicopter lands, the arthropod lets itself down) and goes out by the
//! door; a wreck throws everyone out. Whoever it runs into, it hurts; into
//! a wall, it hurts all in it. The player can't get into one those not on
//! their side are in.
//!
//! Characters don't meet them in the simulation: a vehicle's boxes join the
//! world's moving boxes, to stand on, walk into and shoot at, and they
//! shove creatures out of their way (driven or not: rays go through the
//! one being driven, though, as the driver sees and shoots from inside it).
//! Going fast, one hurts whoever it runs into, as a prop does
//! ([`crate::gravity::blow`]), driven, rolling or thrown; a spinning rotor
//! does too. Into a wall, fast, hurts whoever's driving.
//!
//! They wear out (unless the settings say not): shots, blasts, blows and
//! crashes take off their health, and so does a share of whatever's aimed
//! at whoever's in one (the rest gets through to them). Each also wears
//! the parts where it lands (a crash, the side that hit): their paint
//! dulls, then is battered; glass shatters; lamps go dark; doors and lids
//! come loose, swinging with how the vehicle moves (the wind lifts a
//! bonnet at speed), then fall off; rims come off and roll away. The
//! engine smokes, then smokes black, then burns, burning down until the
//! vehicle blows up (its glass shattering, its doors and lids flung open,
//! its rims off), throwing its driver out, and leaves a burnt wreck no one
//! can drive, which in time falls apart: its shell in pieces, what's still
//! on it thrown whole. The HUD shows what's left; so does the jeep's
//! third gauge, and the sedan's small one. The gauges' needles show the
//! speed and the revs (the helicopter's: the rotor's, and how high it is).
//! A car's steering wheel
//! turns with the steering, up to 120° either way at full lock, its
//! column running into the dashboard, the driver's hands turning with it.
//! Its pedals go down as they're pressed, the right foot on whichever is
//! (the brake slowing, the throttle pulling away or backing up); the
//! handbrake comes up while it's held, and the gear stick goes through its
//! gate as the gears change, the right hand going to each, the left foot
//! pushing the clutch down while it does. The
//! helicopter's cyclic leans as it tilts, its collective rises as it
//! climbs and its pedals go with its turn; the motorcycle's bars, fork and
//! front wheel turn together about its steering head (its headlamp,
//! indicators and dials with them), its brake lever squeezes back as it
//! brakes and its clutch lever as the gear changes, and its fork's sliders
//! ride up and down with the front wheel, its swingarm with the back one.
//!
//! Their lamps are lit as they're used ([`Signals`]): the lights (and the
//! beams they cast) while someone's in it, unless O has switched them off;
//! unlit, a lamp shows its lens, and broken it's dark for good. The sedan
//! and the jeep have the rest of a car's (the motorcycle most of them):
//! brake lamps (the sedan's with a high one in its rear window; the
//! motorcycle's lit by either of its brakes) lit while it brakes,
//! reversing lamps while it backs up, indicators that flash by themselves
//! while the steering's held over at low speed, if the settings say so
//! (their relay ticking for the driver; off by default), a dashboard that
//! lights up with someone in it (its dials, the sedan's screen, and
//! tell-tales for the lights, the indicators, the handbrake and a beaten
//! engine); the sedan a light in the roof that's on while a door's open.
//! The helicopter's lights are its searchlight under its nose, red and
//! green on its stabiliser's tips and white on its tail; its panel lights
//! up with someone in it, and its beacons (on top and under its belly)
//! flash while it runs, its lights on or not. J sounds the horn of
//! anything on wheels: wildlife in earshot takes fright. The exhausts (the
//! helicopter's too, out of its cowling) puff as they tick over and pull
//! away, and the cars' aerials (on the sedan's roof, on a spring at the
//! jeep's back corner) whip as they speed up and slow.
//!
//! Their models are built in parts, each turning about its own pivot: the
//! shell in three zones along it (front, cabin, back; the helicopter's
//! nose, cabin and tail), the doors (hinged at their front edges, the
//! windows on them, trimmed inside; the sedan's windows framed, with a
//! rubber seal, and its mirrors on its front doors), the bonnet (an engine
//! under it) and the boot lid (a floor under it; the jeep's tailgate,
//! hinged at its side and swinging out, with the spare on it), each pane
//! of glass, each lamp, a rim on each wheel, and the controls. The jeep's
//! open top has a cage over it, from its windscreen's frame (leaning back,
//! a mirror either side) to the roll bar; its frame, axles, springs and
//! driveline are seen under it. The motorcycle's fork, swingarm (with the
//! chain), levers and side stand are parts of their own; its frame, engine
//! and pipes are in the open. The helicopter's pod is glass in front (down
//! to its chin) and over its roof, its doors glazed above their sills; its
//! main rotor's blades hang on their hinges on its hub, drooping at rest
//! and coning up as the rotor spins up. The arthropod's all but a ball of
//! a shell (a thick one, its doors too) is open on top, a door in either
//! side; its spotlights, eyes and turrets are on its front, its exhausts up
//! out of its back, and its sticks (and its turrets) move as they're
//! worked; its legs are entities of their own, each hinged at the end of a
//! stub out from its side, a thigh and a shin bent at the knee to reach
//! its foot. It's painted as a car is, over plain dark parts and steel
//! legs; one in a hundred is as it was first drawn (teal, a lime belly,
//! lavender inside, pink legs and brass turrets).

use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_6, PI, TAU};

use bevy::prelude::*;
use rapier3d::prelude::RigidBodyHandle;

use crate::collision::{CollisionWorld, Form, Obb, closest_segment_box, depenetrate_along, ray_box};
use crate::combat::{self, Combat, Weapon, WeaponSet};
use crate::gravity::{CRUSH, Grip, blow};
use crate::spawn::{LIFT, LIFT_STEP};
use crate::props::{PhysicsSet, Props};
use crate::effects::{Burst, Debris, Effects, Gibs, Struck};
use crate::enemies::{Creature, Hitbox, Side, Who};
use crate::maze::Rng;
use crate::models::{HIPS, Shape, srgb};
use crate::physics::{self, Physics};
use crate::player::{self, EYE, GRAVITY, HALF, MoveMode, PIVOT, Player, PlayerSet, RADIUS, Seat, wrap};
use crate::procedural::pull::{Field, Frame, Pull};
use crate::procedural::warp::Passage;
use crate::sfx::{Cry, Sfx, Sound};
use crate::{CurrentWorld, GameState, Level, MainCamera, MazeEntity, PlayerSettings};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Motorcycle,
    Sedan,
    Jeep,
    Helicopter,
    Arthropod,
    Skateboard,
}

impl Kind {
    pub const ALL: [Kind; 6] = [Kind::Motorcycle, Kind::Sedan, Kind::Jeep, Kind::Helicopter, Kind::Arthropod, Kind::Skateboard];
    /// Those parked near the start of a new open-air world (not the
    /// arthropod: it's only had from the spawn menu; nor the skateboard,
    /// but in a skate park).
    pub const PARKED: [Kind; 4] = [Kind::Motorcycle, Kind::Sedan, Kind::Jeep, Kind::Helicopter];

    /// Those parked near the start of a new open-air world of `world`'s
    /// kind ([`Kind::PARKED`]); in a skate park, a skateboard as well,
    /// nearest the start.
    pub fn parked_in(world: crate::procedural::Kind) -> Vec<Kind> {
        let board = (world == crate::procedural::Kind::Skate).then_some(Kind::Skateboard);
        board.into_iter().chain(Kind::PARKED).collect()
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::Motorcycle => "Motorcycle",
            Kind::Sedan => "Sedan",
            Kind::Jeep => "Jeep",
            Kind::Helicopter => "Helicopter",
            Kind::Arthropod => "Arthropod",
            Kind::Skateboard => "Skateboard",
        }
    }

    /// How much it takes before it's wrecked (as much damage as so many
    /// people's health); how much of what's aimed at whoever's in it it
    /// keeps off; where its engine is (in its own frame), where smoke and
    /// flames come out when it's had a beating.
    fn toughness(self) -> f32 {
        match self {
            Kind::Motorcycle => 160.0,
            Kind::Sedan => 450.0,
            Kind::Jeep => 600.0,
            Kind::Helicopter => 380.0,
            Kind::Arthropod => 520.0,
            Kind::Skateboard => 60.0,
        }
    }

    /// How high its horn sounds (the sedan's as it's recorded).
    fn horn(self) -> f32 {
        match self {
            Kind::Motorcycle => 1.4,
            Kind::Jeep => 0.8,
            _ => 1.0,
        }
    }

    pub fn cover(self) -> f32 {
        match self {
            Kind::Motorcycle => 0.15,
            Kind::Sedan => 0.6,
            Kind::Jeep => 0.45,
            Kind::Helicopter => 0.6,
            Kind::Arthropod => 0.45,
            Kind::Skateboard => 0.0,
        }
    }

    /// Whether it has an engine and fuel: worn, it smokes, then burns, and
    /// burns down till it blows up, leaving a burnt wreck. The skateboard
    /// hasn't: worn out, it just breaks ([`wear`]).
    fn burns(self) -> bool {
        self != Kind::Skateboard
    }

    /// Turned back over ([`Vehicle::flip`]): how fast it's lifted (m/s),
    /// and turned upright (how much of the way there a second, and at the
    /// most, rad/s). The skateboard's flipped over in a small, quick hop,
    /// as with a foot.
    fn righting(self) -> (f32, f32, f32) {
        match self {
            Kind::Skateboard => (1.0, 8.0, 14.0),
            _ => (1.5, 2.5, 3.0),
        }
    }

    /// How high over the ground under it (m) a creature driving it feels
    /// ahead for walls in its way: the skateboard's as low as a curb (its
    /// wheels go up no higher); closer than a rail's thick (8 cm) as high
    /// as rails go, the deck going under them, its rider's knees not; and
    /// up to its rider's head.
    fn feelers(self) -> &'static [f32] {
        match self {
            Kind::Skateboard => &[0.1, 0.3, 0.37, 0.44, 0.51, 0.58, 0.8, 1.05, 1.3],
            _ => &[0.8],
        }
    }

    /// (The skateboard's has none: where its deck's middle is.)
    fn engine(self) -> Vec3 {
        match self {
            Kind::Motorcycle => Vec3::new(0.0, 0.7, -0.15),
            Kind::Sedan => Vec3::new(0.0, 1.05, -1.7),
            Kind::Jeep => Vec3::new(0.0, 1.3, -1.5),
            Kind::Helicopter => Vec3::new(0.0, 2.05, 0.8),
            Kind::Arthropod => Vec3::new(0.0, 0.75, 0.82),
            Kind::Skateboard => Vec3::new(0.0, DECK.0, 0.0),
        }
    }

    /// Where its tailpipe ends (in its own frame), if its model has one:
    /// where its exhaust puffs from.
    fn exhaust(self) -> Option<Vec3> {
        match self {
            Kind::Motorcycle => Some(Vec3::new(0.2, 0.395, 0.945)),
            Kind::Sedan => Some(Vec3::new(0.5, 0.22, 2.37)),
            Kind::Jeep => Some(Vec3::new(0.3, 0.43, 2.18)),
            Kind::Helicopter => Some(HELI_EXHAUST),
            Kind::Arthropod => Some(PIPES[1].1),
            Kind::Skateboard => None,
        }
    }

    /// What its lid at the back is called (the front one's a bonnet).
    fn boot(self) -> &'static str {
        if self == Kind::Jeep { "tailgate" } else { "boot" }
    }

    /// What getting into it and out of it are called: onto the motorcycle
    /// (and the skateboard) and off it, into the others and out.
    pub fn get(self) -> (&'static str, &'static str) {
        if matches!(self, Kind::Motorcycle | Kind::Skateboard) { ("get on", "get off") } else { ("get in", "get out") }
    }

    pub(crate) fn spec(self) -> &'static Spec {
        match self {
            Kind::Motorcycle => &MOTORCYCLE,
            Kind::Sedan => &SEDAN,
            Kind::Jeep => &JEEP,
            Kind::Helicopter => &HELICOPTER,
            Kind::Arthropod => &ARTHROPOD,
            Kind::Skateboard => &SKATEBOARD,
        }
    }

    /// Whether it walks (the arthropod) rather than rolls or flies.
    pub fn walks(self) -> bool {
        self == Kind::Arthropod
    }

    /// Its seats, the driver's first ([`Place`]).
    /// How far whoever's in seat `k` ([`Kind::seats`]) can be thrown over
    /// in it ([`Sway`]): forward, back, and to either side (radians), their
    /// hands still on what they hold. A seat's back stops them going back
    /// far (on the motorcycle, with none, the bars do; the pillion, holding
    /// its rail, goes further); holding the arthropod's two sticks, they
    /// hardly go over to the side at all.
    pub fn sways(self, k: usize) -> (f32, f32, f32) {
        match (self, k) {
            (Kind::Motorcycle, 0) => (0.5, 0.06, 0.3),
            (Kind::Motorcycle, _) => (0.5, 0.3, 0.5),
            (Kind::Arthropod, _) => (0.5, 0.03, 0.1),
            (Kind::Skateboard, _) => (0.3, 0.2, 0.25),
            _ => (0.5, 0.06, 0.4),
        }
    }

    pub fn seats(self) -> &'static [Place] {
        match self {
            Kind::Motorcycle => &MOTORCYCLE_SEATS,
            Kind::Sedan => &SEDAN_SEATS,
            Kind::Jeep => &JEEP_SEATS,
            Kind::Helicopter => &HELICOPTER_SEATS,
            Kind::Arthropod => &ARTHROPOD_SEATS,
            Kind::Skateboard => &SKATEBOARD_SEATS,
        }
    }
}

/// A solid box of a vehicle, in its frame: its middle, its half size, and
/// how it's turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid {
    pub at: Vec3,
    pub half: Vec3,
    pub turn: Quat,
}

impl Solid {
    /// A box level with the vehicle.
    const fn level(at: Vec3, half: Vec3) -> Solid {
        Solid { at, half, turn: Quat::IDENTITY }
    }

    /// How far it reaches from the vehicle's middle each way (in the
    /// vehicle's frame).
    fn reach(&self) -> Vec3 {
        let m = Mat3::from_quat(self.turn);
        self.at.abs() + m.x_axis.abs() * self.half.x + m.y_axis.abs() * self.half.y + m.z_axis.abs() * self.half.z
    }

    /// The point of it nearest `p` (in the vehicle's frame).
    fn nearest(&self, p: Vec3) -> Vec3 {
        self.at + self.turn * (self.turn.inverse() * (p - self.at)).clamp(-self.half, self.half)
    }

    /// The point `p` of it (-1 to 1 each way across it).
    fn point(&self, p: Vec3) -> Vec3 {
        self.at + self.turn * (p * self.half)
    }
}

/// How a kind of vehicle is built and handles. In its own frame: -z ahead,
/// +x to the right, the origin on the ground under its middle.
pub struct Spec {
    /// What's solid of it: boxes.
    pub boxes: &'static [Solid],
    /// Solid only to the world and the props: the helicopter's skids.
    under: &'static [(Vec3, Vec3)],
    /// Where its weight is centred (low, so it takes a kerb or a knock to
    /// roll it over).
    pub(crate) com: Vec3,
    /// Where the wheels touch the ground (x, z), the front ones first, and
    /// how big they are; which of them the engine turns.
    wheels: &'static [(f32, f32)],
    wheel: (f32, f32),
    driven: &'static [usize],
    /// Top speed ahead and back (m/s); how hard it pulls away in first
    /// gear, and brakes (m/s²).
    top: f32,
    reverse: f32,
    accel: f32,
    brake: f32,
    /// How fast it goes at the red line in each gear (m/s), first gear
    /// first (none: no gearbox); and how long a change takes (s).
    pub gears: &'static [f32],
    shift: f32,
    /// The sharpest the front wheels turn (rad).
    steer: f32,
    /// Where the driver's hips and eyes are; where their hands (left,
    /// right) and feet go; how far they lean back (forward, below 0); how
    /// high above it the camera turns about in third person, and how far
    /// behind.
    pub(crate) hips: Vec3,
    pub(crate) eye: Vec3,
    pub(crate) grips: [Vec3; 2],
    pub(crate) feet: [Vec3; 2],
    pub(crate) lean: f32,
    /// The cab's controls: the floor its pedals hang over; where the gear
    /// stick stands and its knob is, and where the handbrake's hinged (a
    /// car's; the helicopter's cyclic and collective stand there, their
    /// grips the hands').
    pub(crate) floor: f32,
    pub(crate) stick: (Vec3, Vec3),
    pub(crate) lever: Vec3,
    camera: (f32, f32),
    /// Leans into its turns (the motorcycle; the skateboard tips its deck
    /// over on its trucks), its rider keeping it up.
    leans: bool,
    /// How heavy it is (tonnes: the skateboard's with its rider's weight,
    /// what it goes with).
    weight: f32,
    /// How far over and under where each wheel rests it feels for the
    /// ground (m): how far its springs push it up, at the most, and reach
    /// down after the ground; and how far they're pushed up before they
    /// stiffen (so that it lands on its wheels, not its bottom).
    reach: (f32, f32, f32),
    /// Pushed along by its rider's foot (the skateboard), not an engine:
    /// up to its top speed only (going downhill, faster), nothing holding
    /// it back but its wheels rolling and the air.
    pushed: bool,
}

impl Spec {
    /// If `at` (in its frame) is out of its body (its boxes), how high its
    /// body is under it (the middle of the box it's over), where it is.
    fn out_of_body(&self, at: Vec3) -> Option<f32> {
        let inside = |b: &Solid, p: Vec3| (b.turn.inverse() * (p - b.at)).abs().cmple(b.half).all();
        if self.boxes.iter().any(|b| inside(b, at)) {
            return None;
        }
        self.boxes.iter().find(|b| inside(b, Vec3::new(at.x, b.at.y, at.z))).map(|b| b.at.y)
    }

    /// Where the foot goes on pedal `k`: a car's brake (0) and throttle
    /// (1), under the feet, and its clutch (2), left of them (the
    /// helicopter's: left and right); and where that pedal's hinged, at the
    /// top of its arm.
    pub(crate) fn pedal(&self, k: usize) -> Vec3 {
        if k < 2 { self.feet[k] } else { self.feet[0] + Vec3::new(-0.17, 0.0, 0.0) }
    }

    fn pedal_hinge(&self, k: usize) -> Vec3 {
        let f = self.pedal(k);
        Vec3::new(f.x, self.floor + 0.14, f.z - 0.14)
    }

    /// Its middle, where its weight is centred, which it turns about.
    fn middle(&self) -> Vec3 {
        self.com
    }

    /// How heavy it is (kg).
    pub fn mass(&self) -> f32 {
        self.weight * 1000.0
    }

    /// How hard it is to turn about each of its own axes: as its first box,
    /// solid, would be; the helicopter's rotor, spinning, keeps it from
    /// tipping (pitching or rolling) as much again many times over.
    fn inertia(&self) -> Vec3 {
        let h2 = self.boxes[0].half * self.boxes[0].half;
        let steady = if self.wheels.is_empty() { 8.0 } else { 1.0 };
        Vec3::new((h2.y + h2.z) * steady, h2.x + h2.z, (h2.x + h2.y) * steady) * (self.mass() / 3.0)
    }

    /// How much of its weight wheel `k` bears standing still (kg), by how
    /// far its axle is from where the weight's centred.
    fn bears(&self, k: usize) -> f32 {
        let (front, back) = (self.wheels[0].1, self.wheels[self.wheels.len() - 1].1);
        let ahead = ((back - self.com.z) / (back - front)).clamp(0.05, 0.95);
        let axle = if k < self.wheels.len() / 2 { ahead } else { 1.0 - ahead };
        self.mass() * axle * 2.0 / self.wheels.len() as f32
    }

    /// How hard the engine pulls in `gear` (1 up) at full revs' worth of
    /// pull (m/s²): as first gear does, less by how much taller the gear is.
    fn pull(&self, gear: usize) -> f32 {
        self.accel * self.gears[0] / self.gears[gear - 1]
    }

    /// How hard the air holds it back, per (m/s)²: what leaves it at its
    /// top speed flat out in top gear.
    fn drag(&self) -> f32 {
        let n = self.gears.len();
        (self.pull(n) * torque(self.top / self.gears[n - 1], 1.0) - ROLLING).max(0.0) / (self.top * self.top)
    }
}

/// How hard an engine pulls at `rev` (a share of its red line, which is at
/// `limit`), as a share of its most: over half from idle, the most at 60%,
/// tailing off towards the red line, and cut there.
fn torque(rev: f32, limit: f32) -> f32 {
    let curve = 1.0 - 0.45 * ((rev.min(1.0) - 0.6) / 0.6).powi(2);
    curve * ((limit - rev) / 0.04).clamp(0.0, 1.0)
}

const MOTORCYCLE: Spec = Spec {
    boxes: &[Solid::level(Vec3::new(0.0, 0.72, 0.0), Vec3::new(0.25, 0.4, 1.0))],
    under: &[],
    com: Vec3::new(0.0, 0.5, 0.2),
    wheels: &[(0.0, -0.72), (0.0, 0.72)],
    wheel: (0.33, 0.13),
    driven: &[1],
    top: 32.0,
    reverse: 3.0,
    accel: 16.0,
    brake: 15.0,
    gears: &[12.0, 17.0, 22.0, 27.0, 32.0, 37.0],
    shift: 0.12,
    steer: 0.55,
    hips: Vec3::new(0.0, 1.06, 0.22),
    eye: Vec3::new(0.0, 1.72, -0.23),
    grips: [Vec3::new(-0.3, 1.16, -0.42), Vec3::new(0.3, 1.16, -0.42)],
    feet: [Vec3::new(-0.22, 0.46, 0.02), Vec3::new(0.22, 0.46, 0.02)],
    lean: -0.5,
    floor: 0.0,
    stick: (Vec3::ZERO, Vec3::ZERO),
    lever: Vec3::ZERO,
    camera: (1.6, 4.0),
    leans: true,
    weight: 0.6,
    reach: (REACH_UP, REACH_DOWN, BUMP),
    pushed: false,
};

const SEDAN: Spec = Spec {
    boxes: &[Solid::level(Vec3::new(0.0, 0.62, 0.0), Vec3::new(0.9, 0.4, 2.3)), Solid::level(Vec3::new(0.0, 1.4, 0.25), Vec3::new(0.78, 0.38, 1.05))],
    under: &[],
    com: Vec3::new(0.0, 0.5, -0.25),
    wheels: &[(-0.78, -1.38), (0.78, -1.38), (-0.78, 1.38), (0.78, 1.38)],
    wheel: (0.34, 0.22),
    driven: &[0, 1],
    top: 34.0,
    reverse: 7.0,
    accel: 12.0,
    brake: 13.0,
    gears: &[12.0, 19.0, 26.0, 32.0, 38.0],
    shift: 0.22,
    steer: 0.6,
    hips: Vec3::new(-0.38, 0.64, 0.25),
    eye: Vec3::new(-0.38, 1.38, 0.16),
    grips: [Vec3::new(-0.54, 1.08, -0.21), Vec3::new(-0.22, 1.08, -0.21)],
    feet: [Vec3::new(-0.48, 0.47, -0.36), Vec3::new(-0.28, 0.47, -0.36)],
    lean: 0.25,
    floor: 0.42,
    stick: (Vec3::new(0.0, 0.62, -0.25), Vec3::new(0.0, 0.779, -0.307)),
    lever: Vec3::new(0.0, 0.64, -0.02),
    camera: (1.9, 6.0),
    leans: false,
    weight: 1.0,
    reach: (REACH_UP, REACH_DOWN, BUMP),
    pushed: false,
};

const JEEP: Spec = Spec {
    // The tub, and over it the cage: from the windscreen's frame to the roll
    // bar, under its grille roof (rising a little towards the back, as the
    // roof does: upside down, it lands on it).
    boxes: &[
        Solid::level(Vec3::new(0.0, 0.98, 0.0), Vec3::new(0.95, 0.42, 2.05)),
        Solid { at: Vec3::new(0.0, 1.73, -0.0675), half: Vec3::new(0.91, 0.331, 0.7425), turn: Quat::from_xyzw(-0.021036, 0.0, 0.0, 0.999779) },
    ],
    under: &[],
    com: Vec3::new(0.0, 0.7, 0.0),
    wheels: &[(-0.88, -1.35), (0.88, -1.35), (-0.88, 1.35), (0.88, 1.35)],
    wheel: (0.45, 0.32),
    driven: &[0, 1, 2, 3],
    top: 28.0,
    reverse: 7.0,
    accel: 14.0,
    brake: 13.0,
    gears: &[8.0, 13.0, 19.0, 25.0, 31.0],
    shift: 0.25,
    steer: 0.62,
    hips: Vec3::new(-0.42, 0.98, 0.25),
    eye: Vec3::new(-0.42, 1.72, 0.11),
    grips: [Vec3::new(-0.58, 1.42, -0.19), Vec3::new(-0.26, 1.42, -0.19)],
    feet: [Vec3::new(-0.52, 0.73, -0.32), Vec3::new(-0.32, 0.73, -0.32)],
    lean: 0.15,
    floor: 0.68,
    stick: (Vec3::new(-0.04, 0.68, -0.3), Vec3::new(-0.04, 1.04, -0.364)),
    lever: Vec3::new(0.16, 0.7, -0.05),
    camera: (2.2, 6.5),
    leans: false,
    weight: 1.2,
    reach: (REACH_UP, REACH_DOWN, BUMP),
    pushed: false,
};

const HELICOPTER: Spec = Spec {
    boxes: &[Solid::level(Vec3::new(0.0, 1.05, -0.4), Vec3::new(0.9, 0.85, 1.6)), Solid::level(Vec3::new(0.0, 1.4, 3.0), Vec3::new(0.2, 0.3, 2.2))],
    under: &[(Vec3::new(-0.85, 0.06, -0.15), Vec3::new(0.05, 0.06, 1.45)), (Vec3::new(0.85, 0.06, -0.15), Vec3::new(0.05, 0.06, 1.45))],
    com: Vec3::new(0.0, 0.9, -0.2),
    wheels: &[],
    wheel: (0.0, 0.0),
    driven: &[],
    top: 30.0,
    reverse: 10.0,
    accel: 0.0,
    brake: 0.0,
    gears: &[],
    shift: 0.0,
    steer: 0.0,
    hips: Vec3::new(-0.25, 0.8, -0.45),
    eye: Vec3::new(-0.25, 1.52, -0.64),
    grips: [Vec3::new(-0.5, 0.82, -0.55), Vec3::new(-0.25, 0.98, -0.78)],
    feet: [Vec3::new(-0.35, 0.54, -0.92), Vec3::new(-0.15, 0.54, -0.92)],
    lean: 0.05,
    floor: 0.5,
    stick: (Vec3::new(-0.25, 0.5, -0.72), Vec3::new(-0.25, 0.98, -0.78)),
    lever: Vec3::new(-0.5, 0.55, -0.25),
    camera: (2.6, 11.0),
    leans: false,
    weight: 0.8,
    reach: (REACH_UP, REACH_DOWN, BUMP),
    pushed: false,
};

const ARTHROPOD: Spec = Spec {
    // (Its ball of a body; its legs aren't solid.)
    boxes: &[Solid::level(Vec3::new(0.0, 0.87, 0.0), Vec3::new(0.95, 0.87, 1.1))],
    under: &[],
    com: Vec3::new(0.0, 0.7, 0.05),
    wheels: &[],
    wheel: (0.0, 0.0),
    driven: &[],
    top: WALK.0,
    reverse: WALK.0 * WALK.1,
    accel: 0.0,
    brake: 0.0,
    gears: &[],
    shift: 0.0,
    steer: 0.0,
    hips: Vec3::new(0.0, 1.08, 0.36),
    eye: Vec3::new(0.0, 1.82, 0.25),
    grips: [STICKS[0].1, STICKS[1].1],
    feet: [Vec3::new(-0.16, 0.87, -0.28), Vec3::new(0.16, 0.87, -0.28)],
    lean: 0.15,
    floor: 0.79,
    stick: (Vec3::ZERO, Vec3::ZERO),
    lever: Vec3::ZERO,
    camera: (2.6, 8.0),
    leans: false,
    weight: 1.8,
    reach: (REACH_UP, REACH_DOWN, BUMP),
    pushed: false,
};

/// A seat in a vehicle ([`Kind::seats`]: the driver's first, as its
/// [`Spec`] has it): where whoever sits in it has their hips and eyes,
/// where their hands and feet go and how far they lean back (in its frame,
/// as the spec's are); which way in it's got into by ([`Kind::doorway`]: 0
/// by the front doors, 1 by the back ones), and what it's called. And how
/// far round from the way it faces the body's turned in it (about its up,
/// left positive): stood sideways on the skateboard; sat facing ahead in
/// the rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub hips: Vec3,
    pub eye: Vec3,
    pub grips: [Vec3; 2],
    pub feet: [Vec3; 2],
    pub lean: f32,
    pub row: usize,
    pub turned: f32,
    pub name: &'static str,
}

impl Place {
    /// The driver's seat, as `s` has it.
    const fn driver(s: &Spec, name: &'static str) -> Place {
        Place { hips: s.hips, eye: s.eye, grips: s.grips, feet: s.feet, lean: s.lean, row: 0, turned: 0.0, name }
    }

    /// Its turn about the up, from the vehicle's ([`Place::turned`]).
    fn turn(&self) -> Quat {
        Quat::from_rotation_y(self.turned)
    }

    /// Which side it's on (-1 left, 1 right; one in the middle, the left).
    pub fn side(&self) -> f32 {
        if self.hips.x > 0.01 { 1.0 } else { -1.0 }
    }

    /// The same seat on the other side, across from this one, its hands
    /// and feet as this one's (the left the right's).
    const fn across(self, name: &'static str) -> Place {
        const fn x(p: Vec3) -> Vec3 {
            Vec3::new(-p.x, p.y, p.z)
        }
        let (g, f) = (self.grips, self.feet);
        Place { hips: x(self.hips), eye: x(self.eye), grips: [x(g[1]), x(g[0])], feet: [x(f[1]), x(f[0])], name, ..self }
    }
}

/// The motorcycle's: the rider's, and the pillion behind it, the feet on
/// its pegs, the hands on the grab rail round it.
const MOTORCYCLE_SEATS: [Place; 2] = [
    Place::driver(&MOTORCYCLE, "seat"),
    Place {
        hips: Vec3::new(0.0, 1.075, 0.64),
        eye: Vec3::new(0.0, 1.815, 0.425),
        grips: [Vec3::new(-0.15, 0.95, 0.58), Vec3::new(0.15, 0.95, 0.58)],
        feet: [Vec3::new(-0.22, 0.55, 0.55), Vec3::new(0.22, 0.55, 0.55)],
        lean: 0.0,
        row: 1,
        turned: 0.0,
        name: "pillion",
    },
];

/// A front passenger's, its hands in its lap, its feet on the floor;
/// the sedan's back seats on the bench behind (got into by the back
/// doors).
const SEDAN_PASSENGER: Place = Place {
    hips: Vec3::new(-0.38, 0.64, 0.25),
    eye: Vec3::new(-0.38, 1.38, 0.16),
    grips: [Vec3::new(-0.5, 0.79, -0.02), Vec3::new(-0.26, 0.79, -0.02)],
    feet: [Vec3::new(-0.49, 0.47, -0.4), Vec3::new(-0.27, 0.47, -0.4)],
    lean: 0.25,
    row: 0,
    turned: 0.0,
    name: "passenger seat",
};
const SEDAN_BACK: Place = Place {
    hips: Vec3::new(-0.36, 0.62, 0.97),
    eye: Vec3::new(-0.36, 1.362, 0.78),
    grips: [Vec3::new(-0.48, 0.76, 0.72), Vec3::new(-0.24, 0.76, 0.72)],
    feet: [Vec3::new(-0.47, 0.47, 0.6), Vec3::new(-0.25, 0.47, 0.6)],
    lean: 0.05,
    row: 1,
    turned: 0.0,
    name: "back left",
};
const SEDAN_SEATS: [Place; 4] = [Place::driver(&SEDAN, "driver's seat"), SEDAN_PASSENGER.across("passenger seat"), SEDAN_BACK, SEDAN_BACK.across("back right")];

/// The jeep's: the front passenger's as the sedan's; the bench behind,
/// open over it, climbed into over the side.
const JEEP_PASSENGER: Place = Place {
    hips: Vec3::new(-0.42, 0.98, 0.25),
    eye: Vec3::new(-0.42, 1.72, 0.11),
    grips: [Vec3::new(-0.54, 1.13, -0.02), Vec3::new(-0.3, 1.13, -0.02)],
    feet: [Vec3::new(-0.53, 0.73, -0.36), Vec3::new(-0.31, 0.73, -0.36)],
    lean: 0.15,
    row: 0,
    turned: 0.0,
    name: "passenger seat",
};
const JEEP_BACK: Place = Place {
    hips: Vec3::new(-0.3, 0.97, 1.3),
    eye: Vec3::new(-0.3, 1.71, 1.16),
    grips: [Vec3::new(-0.42, 1.12, 1.03), Vec3::new(-0.18, 1.12, 1.03)],
    feet: [Vec3::new(-0.41, 0.72, 0.9), Vec3::new(-0.19, 0.72, 0.9)],
    lean: 0.15,
    row: 1,
    turned: 0.0,
    name: "back left",
};
const JEEP_SEATS: [Place; 4] = [Place::driver(&JEEP, "driver's seat"), JEEP_PASSENGER.across("passenger seat"), JEEP_BACK, JEEP_BACK.across("back right")];

/// The helicopter's: the pilot's, and the other beside it, the hands in
/// its lap.
const HELICOPTER_SEATS: [Place; 2] = [
    Place::driver(&HELICOPTER, "pilot's seat"),
    Place {
        hips: Vec3::new(0.25, 0.8, -0.45),
        eye: Vec3::new(0.25, 1.52, -0.64),
        grips: [Vec3::new(0.13, 0.94, -0.72), Vec3::new(0.37, 0.94, -0.72)],
        feet: [Vec3::new(0.15, 0.54, -0.98), Vec3::new(0.35, 0.54, -0.98)],
        lean: 0.05,
        row: 0,
        turned: 0.0,
        name: "passenger seat",
    },
];

/// The arthropod's: only the driver's.
const ARTHROPOD_SEATS: [Place; 1] = [Place::driver(&ARTHROPOD, "seat")];

/// The skateboard's deck: how high its top is, its half length and half
/// width, and how thick it is (wood and grip tape); its trucks' axles, how
/// far ahead and behind its middle, and how far out the middles of their
/// wheels are; how high its tail and nose kick up at their ends.
const DECK: (f32, f32, f32, f32) = (0.11, 0.4, 0.105, 0.014);
const TRUCKS: (f32, f32) = (0.28, 0.085);
const KICK: f32 = 0.06;

/// Its rider stands sideways on it (turned to the right, the left foot
/// forward), knees bent, the head turned back round to look ahead along
/// it, the arms out for balance, one ahead and one behind.
const SIDEWAYS: f32 = -FRAC_PI_2;

const SKATEBOARD: Spec = Spec {
    boxes: &[Solid::level(Vec3::new(0.0, DECK.0 - DECK.3 * 0.5 + 0.007, 0.0), Vec3::new(DECK.2, DECK.3 * 0.5 + 0.007, 0.41))],
    under: &[],
    com: Vec3::new(0.0, 0.07, 0.0),
    wheels: &[(-TRUCKS.1, -TRUCKS.0), (TRUCKS.1, -TRUCKS.0), (-TRUCKS.1, TRUCKS.0), (TRUCKS.1, TRUCKS.0)],
    wheel: (0.03, 0.034),
    driven: &[0, 1, 2, 3],
    top: 8.0,
    reverse: 1.5,
    accel: 3.0,
    brake: 3.5,
    gears: &[8.0],
    shift: 0.0,
    steer: 0.4,
    hips: Vec3::new(-0.06, 0.74, -0.01),
    eye: Vec3::new(0.088, 1.487, -0.186),
    grips: [Vec3::new(0.12, 0.78, -0.39), Vec3::new(0.12, 0.75, 0.37)],
    feet: [Vec3::new(0.04, DECK.0 + 0.04, -0.23), Vec3::new(0.04, DECK.0 + 0.04, 0.21)],
    lean: -0.12,
    floor: DECK.0,
    stick: (Vec3::ZERO, Vec3::ZERO),
    lever: Vec3::ZERO,
    camera: (1.5, 3.5),
    leans: true,
    weight: 0.08,
    reach: (0.2, 0.25, 0.03),
    pushed: true,
};

const SKATEBOARD_SEATS: [Place; 1] = [Place { turned: SIDEWAYS, ..Place::driver(&SKATEBOARD, "deck") }];
/// How much of the way round they're turned from it someone turned in a
/// seat ([`Place::turned`]) turns their head back to look ahead.
const LOOK_ROUND: f32 = 0.8;

/// The arthropod walking: how fast ahead (m/s), backing up and sideways
/// (shares of that), and how much faster with Shift; how quickly it gets
/// to that (m/s²).
const WALK: (f32, f32, f32, f32) = (5.0, 0.6, 0.75, 1.7);
const STRIDE: f32 = 14.0;
/// How high it stands its belly off what it's on: the lowest it's let down
/// to, how high it stands to start with, the highest it's lifted (m); how
/// fast Space and C lift and lower it (m/s); how much further than it
/// stands its legs reach for something to stand on; how long folding or
/// unfolding them takes (s).
const STANCE: (f32, f32, f32) = (0.5, 1.2, 2.1);
const LIFTING: f32 = 1.0;
const REACH: f32 = 1.0;
const FOLDING: f32 = 0.9;
/// Its legs hold it up: how stiffly (rad/s), how much of its bouncing they
/// take (1: all), and at the most how hard (m/s², besides its weight).
const HOLD_UP: (f32, f32, f32) = (7.0, 0.85, 25.0);
/// How fast it turns to face where its driver looks (1/s: of how far it has
/// to turn, a second) and at the most (rad/s); how fast it comes round onto
/// a surface (1/s) and at the most (rad/s), and in the air back upright.
const FACE: (f32, f32) = (7.0, 3.5);
const SETTLE: (f32, f32, f32) = (6.0, 4.0, 2.0);
/// How far it tilts its front up or down after where its driver looks (of
/// how far up or down they look), at the most (rad), and how fast it comes
/// round to that (1/s: of how far it has to go, a second).
const TILT: (f32, f32, f32) = (0.5, FRAC_PI_6, 5.0);
/// Walking at something steep (tilted down, its front would run into it as
/// it comes round onto it), it straightens up first: from this much further
/// off than it starts to climb onto it (of that far: [`CLIMB_AHEAD`]), till
/// it's come round onto it (or round an edge) to within so far of it (rad;
/// within half that, it's wholly tilted again).
const UPRIGHT: (f32, f32) = (1.0, 0.3);
/// Where it feels for what's under it, from its middle's height (x, z in
/// its frame): under its middle and out towards each side and end.
const FEELERS: [(f32, f32); 5] = [(0.0, 0.0), (-0.8, 0.0), (0.8, 0.0), (0.0, -1.0), (0.0, 1.0)];
/// Walking into something steep, it starts to climb onto it this far off
/// (m, beyond its body), and further the faster it's going (so much more for
/// each m/s), wholly on it by the time it's against it.
const CLIMB_AHEAD: (f32, f32) = (0.9, 0.3);

/// The helicopter: how fast it climbs (m/s), turns (rad/s), and how far its
/// rotor reaches (from its hub, here); how many times its tail rotor turns
/// to the main one's once.
const CLIMB: f32 = 8.0;
const TURN: f32 = 1.4;
pub const ROTOR: f32 = 4.6;
const HUB: Vec3 = Vec3::new(0.0, 2.42, -0.1);
const TAIL: f32 = 2.7;
/// The helicopter's model: the bulkhead behind the cabin.
const BULKHEAD: f32 = 0.4;
/// What slows it with nothing pressed (m/s²): the wheels' rolling, and the
/// engine turning over, as hard as this in first gear at the red line.
const ROLLING: f32 = 0.4;
const ENGINE_BRAKE: f32 = 3.0;
/// Braking with the handbrake (m/s²), and how much of their hold the back
/// tyres keep sideways with it on.
const HANDBRAKE: f32 = 9.0;
const HANDBRAKE_GRIP: f32 = 0.35;
/// The most the tyres hold along the way they face, as a share of the
/// weight on them: pulling away, braking, parked on a slope.
const HOLD: f32 = 0.9;
/// An engine's revs (as shares of the red line): ticking over; slipping
/// the clutch to pull away; where the gearbox changes up; and below which,
/// in the next gear down, it changes down (pulling, and not).
const IDLE: f32 = 0.14;
const CLUTCH: f32 = 0.36;
const CHANGE_UP: f32 = 0.93;
const CHANGE_DOWN: (f32, f32) = (0.7, 0.5);
/// Holding Shift: this much more pull, and revs past the red line.
const BOOST: (f32, f32) = (1.6, 1.2);
/// How quickly water slows it, per metre deep (1/s); how deep the engine
/// starts to choke (m), and over how much more it dies.
const WATER_DRAG: f32 = 1.2;
const FORD: (f32, f32) = (0.5, 0.6);
/// Nearly stopped, the wheels' rolling slows it this much more (m/s²),
/// fading out by [`CREEP`].1 m/s: let go, it comes to rest.
const CREEP: (f32, f32) = (1.4, 4.0);
/// Wheels feel for the ground this far up from where they touch it at rest
/// (the most the springs give: then it's down on its body) and down (as
/// far as they hang).
const REACH_UP: f32 = 0.45;
const REACH_DOWN: f32 = 0.35;
/// How far each wheel's spring is pressed in by its share of the weight
/// (m), and how much of the bounce its damper takes (1: none). Pressed in
/// further than [`BUMP`], it stiffens sharply.
const SAG: f32 = 0.1;
/// Where its springs reach past its body (the skateboard), how hard they
/// push it up at the most, besides stopping it (g).
const SPRING_LIFT: f32 = 2.0;
const DAMPING: f32 = 0.7;
const BUMP: f32 = 0.25;
/// Wheels pulling towards a surface (the setting) press it as hard as this
/// much of their share of its weight would on level ground, whichever way
/// it faces: on a wall, or upside down on a ceiling, as on a floor (a
/// little harder).
const STICK: f32 = 1.5;
/// How far up towards its middle the tyres' pushes along the ground act:
/// at the ground (1), a hard turn would roll it over; at this, it takes a
/// kerb or a knock.
const ROLL: f32 = 0.25;
/// The motorcycle's rider keeps it upright (1/s), unless it's gone over
/// further than this (rad).
const BALANCE: (f32, f32) = (8.0, 1.0);
/// The skateboard: how far over its deck tips on its trucks, at the most
/// (rad); how hard its wheels hold it back rolling (m/s²), and the air
/// (per (m/s)²).
const CARVE: f32 = 0.18;
const PUSHED: (f32, f32) = (0.15, 0.004);
/// Slower than this along the ground (m/s) and turning slower than this
/// (rad/s), on ground less steep than this (the share of its weight
/// pulling it along it), the skateboard's held still.
const STILL: (f32, f32, f32) = (0.05, 0.05, 0.02);
/// A kickflip: how fast it pops up off the ground (m/s), how long its spin
/// takes (s), how far up towards its rider's feet the board comes as it
/// spins, and how far they hop up off it (the hips, and the feet tucked
/// further) to let it under them (m).
const FLIP: (f32, f32, f32, f32, f32) = (5.5, 0.42, 0.1, 0.12, 0.24);
/// Its rider's body, as it's tested against what it runs into: from this
/// high over the deck (the shins) up to the eyes, this far round (m); and
/// how hard the board can stop dead under them (its speed along the
/// ground changing by so much more than its wheels and gravity changed it,
/// m/s), before they're thrown off it; and how deep in water they can
/// ride it (up their shins, m).
const BAIL: (f32, f32, f32, f32) = (0.12, 0.2, 4.5, 0.3);
/// How fast its frame ([`Vehicle::frame`]) comes round to the way up where
/// it is (rad/s): on the ground (quicker than the ground's ever turned under
/// it), and in the air (flying or falling from one surface to another, the
/// view turning over rather than snapping round).
const REFRAME: (f32, f32) = (12.0, 4.0);

/// How the wheeled ones turn (from the settings).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Handling {
    /// The most the tyres pull it sideways round a turn (m/s²): how fast it
    /// can turn at speed.
    pub grip: f32,
    /// At this speed (m/s) the steering turns the wheels half as far as
    /// standing still, a third at twice it.
    pub fade: f32,
    /// How quickly the steering goes from straight to full lock (1/s).
    pub rate: f32,
}

impl Handling {
    pub const DEFAULT: Handling = Handling { grip: 20.0, fade: 20.0, rate: 5.0 };
}

impl Default for Handling {
    fn default() -> Self {
        Handling::DEFAULT
    }
}

/// What the driver asks for: throttle (-1 back to 1 ahead), steering (-1
/// left to 1 right), up or down (-1 to 1, the helicopter).
#[derive(Clone, Copy, Debug, Default)]
pub struct Controls {
    pub throttle: f32,
    pub steer: f32,
    pub lift: f32,
    pub handbrake: bool,
    pub boost: bool,
    /// Changing gear by hand: up (1) or down (-1) now, with the gearbox
    /// left alone otherwise (`manual`).
    pub shift: i8,
    pub manual: bool,
    pub handling: Handling,
    /// The wheels pull towards whatever surface they're over, as well as
    /// push off it (the setting: every vehicle, driven or not), this many
    /// times as hard as [`STICK`] says (0: they don't).
    pub stick: f32,
    /// Its indicators flash by themselves while the steering's held over
    /// at low speed (the setting; off, they don't: [`Ride::indicate`]).
    pub indicate: bool,
    /// The arthropod: how far round from the way it faces its driver looks
    /// (rad, left positive), which it turns to, and how far up (below 0,
    /// down), which it tilts after ([`TILT`]); and down on its belly, its
    /// legs folded (to be got out of).
    pub turn: f32,
    pub pitch: f32,
    pub kneel: bool,
    /// The skateboard: a kickflip, just asked for (Space, in place of a
    /// handbrake).
    pub flip: bool,
}

#[derive(Clone, Debug)]
pub struct Vehicle {
    pub kind: Kind,
    /// Where it is (on the ground under its middle), how it's turned and
    /// how it's moving, as its body was after the last step. (Changed by
    /// hand, they go into the simulation with [`Vehicle::enter`].)
    pub pos: Vec3,
    pub rot: Quat,
    pub vel: Vec3,
    /// How fast it's turning about its own up (rad/s, left positive), and
    /// every way (world axes).
    pub turning: f32,
    pub ang: Vec3,
    /// Its frame: upright for the way up where it is (the world's pull),
    /// carried round as it goes and never turned about its own up, as a
    /// body's is ([`Player::frame`]): its yaw ([`Vehicle::yaw`]) is an angle
    /// in it, and so are those of whoever's in it, whose frame it is while
    /// they're in it. Coming round on the ground quickly, in the air a
    /// little at a time ([`REFRAME`]). And how falling speeds it up where it
    /// is (m/s²). In a level world, the world's own axes and straight down,
    /// always.
    pub frame: Frame,
    pub gravity: Vec3,
    /// How far its frame was turned back about the up this frame, coming
    /// level again in a level world after a warp turned it
    /// ([`Ride::warped`]): its headings in it (its facing, its riders')
    /// turned on as far, so they face as they did.
    pub reframed: f32,
    /// Being turned back over (after lying the wrong way up).
    flipping: bool,
    /// At least half its wheels on something, or the helicopter on its skids.
    pub grounded: bool,
    /// Steering, eased (-1 to 1); how far each wheel has turned (rad) and
    /// how fast it's turning (rad/s: rolling over the ground, spinning as
    /// it pulls away, locked under the handbrake or hard braking, turning
    /// on freely in the air); how far each is pushed up from resting (m).
    pub steer: f32,
    pub rolled: [f32; 4],
    pub spins: [f32; 4],
    pub travel: [f32; 4],
    /// The motorcycle leaning into a turn (for show), and how far down its
    /// side stand is (0 up to 1 down, leaning it over onto it: for show
    /// too); the helicopter tilting into its flight (pitch, roll), as it
    /// means to.
    pub lean: f32,
    pub stand: f32,
    pub tilt: Vec2,
    /// The skateboard: a kickflip asked for since the frame began (done at
    /// its next step, if its wheels are on the ground then), and how far
    /// through one it is (0 to 1; 0 none): popped up off the ground, it
    /// spins once round under its rider's feet, who hop up off it as it
    /// does.
    kick: bool,
    pub flip: f32,
    /// How fast the helicopter's rotor spins (0 to 1, lifting it fully at
    /// 1), and how far round it's gone; how fast it's asked to turn (rad/s,
    /// eased).
    pub rotor: f32,
    pub spin: f32,
    veer: f32,
    /// The arthropod: how far its legs are unfolded (0 folded, its belly on
    /// what it's on, to 1); how high it's asked to stand (its belly off
    /// what's under it, m: see [`STANCE`]) and how high it stands now, felt
    /// along its own down (m); the way it faces in its own frame (a yaw
    /// about its own up, its driver's view turning with it: on a wall,
    /// where a yaw about the world's up means nothing); how its turrets are
    /// turned (yaw, left positive, and pitch, up positive, in its frame).
    pub fold: f32,
    pub stance: f32,
    pub height: f32,
    pub facing: f32,
    pub aim: Vec2,
    /// The arthropod: how far it's tilted its front up (below 0, down)
    /// after where its driver looks, about its middle (rad). It stands,
    /// walks and turns, and its driver's view's held, as it would untilted
    /// ([`Vehicle::untilt`]). And how fast it was last turned so (rad/s).
    pub pitch: f32,
    tilting: f32,
    /// The arthropod's feet (see [`Foot`]), in the order of [`leg`].
    pub feet: [Foot; 6],
    /// How the driver works the cab's controls (for show).
    pub cab: Cab,
    /// The gear it's in (1 up; -1: reverse; 0: it has none), how long is
    /// left of changing it, and the engine's revs as a share of its red
    /// line.
    pub gear: i8,
    shifting: f32,
    pub rev: f32,
    /// How fast the tyres are sliding over the ground (m/s): sideways,
    /// locked under braking, or spinning as it pulls away; the fastest of
    /// them, and each (0 off the ground).
    pub slide: f32,
    pub skids: [f32; 4],
    /// How deep it's in the water (m; 0: out of it).
    pub wet: f32,
    /// Its body in the simulation, once it's been put there.
    pub body: Option<RigidBodyHandle>,
    /// Knocks for it at the next step: where, and the change in its speed.
    knocks: Vec<(Vec3, Vec3)>,
    /// How hard it ran into something since [`Vehicle::begin`] (m/s: the
    /// change in its speed that its own wheels and gravity didn't make), and
    /// that change.
    pub crash: f32,
    dent: Vec3,
    /// How fast it should be going after the coming step, all else equal.
    expect: Option<Vec3>,
}

/// How the driver works the cab's controls, for show: each eased towards
/// what's asked ([`Vehicle::work`]).
#[derive(Clone, Copy, Debug, Default)]
pub struct Cab {
    /// How far the pedals are pushed: a car's brake and throttle (0 up to 1
    /// down); the helicopter's left and right (-1 back to 1 forward, one
    /// coming back as the other goes forward). Where a car's driver's right
    /// foot is: 0 on the throttle, 1 on the brake.
    pub pedals: [f32; 2],
    pub foot: f32,
    /// A car's clutch (0 up to 1 down): down while the gear's changed, the
    /// left foot on it.
    pub clutch: f32,
    /// The handbrake (0 down to 1 up); the gear stick's knob, in its gate
    /// (across, and along: ahead below 0); where the right hand is: on the
    /// wheel (0), or on the gear stick or the handbrake (1).
    pub handbrake: f32,
    pub knob: Vec2,
    pub hand: f32,
    /// The helicopter's collective (-1 down to 1 up).
    pub collective: f32,
    /// The arthropod's sticks (left, right), how far over each is pushed
    /// (right, and ahead: -1 to 1): the left with how it's asked to walk,
    /// the right with how it's turning and asked up or down.
    pub sticks: [Vec2; 2],
}

/// How far a pedal turns pushed down (or forward), the handbrake up and the
/// collective up (rad); how far the cyclic leans as far as the helicopter
/// tilts.
const PEDAL_TRAVEL: f32 = 0.4;
const LEVER_UP: f32 = 0.45;
const COLLECTIVE_UP: f32 = 0.3;
const CYCLIC_LEAN: f32 = 1.6;
/// How far the arthropod's sticks lean pushed right over (rad).
const STICK_LEAN: f32 = 0.35;
/// The gear stick's gate: where its knob goes for each gear (first up;
/// reverse last), across and along (m).
const GATE: [Vec2; 6] = [
    Vec2::new(-0.035, -0.04),
    Vec2::new(-0.035, 0.04),
    Vec2::new(0.0, -0.04),
    Vec2::new(0.0, 0.04),
    Vec2::new(0.035, -0.04),
    Vec2::new(0.035, 0.04),
];
/// How fast the knob goes through the gate (m/s).
const KNOB_SPEED: f32 = 0.7;

/// The knob of a gear stick at `knob` moved towards `to` by `step`, as the
/// gate lets it: back to the middle, across, then on.
fn through_gate(knob: Vec2, to: Vec2, step: f32) -> Vec2 {
    if (knob.x - to.x).abs() > 1e-4 {
        if knob.y.abs() > 1e-4 {
            return Vec2::new(knob.x, toward(knob.y, 0.0, step));
        }
        return Vec2::new(toward(knob.x, to.x, step), 0.0);
    }
    Vec2::new(to.x, toward(knob.y, to.y, step))
}

/// `a` (a unit vector) turned towards `b` (another) by the share `t` of
/// the way.
fn turned_toward(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    Quat::IDENTITY.slerp(Quat::from_rotation_arc(a, b), t) * a
}

/// `at` (a little way on from `from`) carried down or up to as high over
/// the ground `field` pulls to as `from` is, and which way up is there:
/// what's on ahead over ground that curves, round its curve (round a ball,
/// down as the ground falls away). In a level world, as it is, up straight
/// up.
fn along_ground(field: &Field, from: Vec3, at: Vec3) -> (Vec3, Vec3) {
    if field.level() {
        return (at, Vec3::Y);
    }
    let (high, there) = (field.height(from), field.at(at));
    (at - there.up * (there.height - high), there.up)
}

/// Where going `by` (across the ground, in `frame`'s own axes) from `from`
/// comes out, over ground `field` pulls to that curves: round it, a metre
/// at a time, keeping as high over it as `from` is; and `frame` carried
/// there (not turned about its up on the way, so its headings mean the
/// same there).
fn carried(field: &Field, from: Vec3, mut frame: Frame, by: Vec3) -> (Vec3, Frame) {
    let steps = by.length().ceil().max(1.0);
    let (high, mut at) = (field.height(from), from);
    for _ in 0..steps as usize {
        let next = at + frame.out(by / steps);
        let there = field.at(next);
        at = next - there.up * (there.height - high);
        frame.snap(there.up);
    }
    (at, frame)
}

/// Which way something turned `rot` faces (its -z), as a yaw.
fn yaw_of(rot: Quat) -> f32 {
    let ahead = rot * Vec3::NEG_Z;
    (-ahead.x).atan2(-ahead.z)
}

/// `a` moved towards `b` by at most `step`.
fn toward(a: f32, b: f32, step: f32) -> f32 {
    a + (b - a).clamp(-step, step)
}

/// A body's motion for a step, pushed about here, then written back.
struct Motion {
    pos: Vec3,
    rot: Quat,
    vel: Vec3,
    ang: Vec3,
    com: Vec3,
    inv_mass: f32,
    /// One over how hard it is to turn about each of its own axes.
    inv_inertia: Vec3,
    /// The world's pull where it is (which way up is, and how hard), and
    /// how gravity speeds it up in the step (m/s²: as the pull has it, none
    /// while the gravity gun holds it).
    pull: Pull,
    gravity: Vec3,
}

impl Motion {
    fn point_vel(&self, p: Vec3) -> Vec3 {
        self.vel + self.ang.cross(p - self.com)
    }

    fn inv_turn(&self, v: Vec3) -> Vec3 {
        self.rot * (self.inv_inertia * (self.rot.inverse() * v))
    }

    /// How heavy it feels pushed at `p` along `d` (a unit), as seen from
    /// `at`, where the push is meant to stop it.
    fn mass_at(&self, at: Vec3, p: Vec3, d: Vec3) -> f32 {
        let k = self.inv_mass + (at - self.com).cross(d).dot(self.inv_turn((p - self.com).cross(d)));
        1.0 / k.max(self.inv_mass * 0.1)
    }

    fn push(&mut self, j: Vec3, p: Vec3) {
        self.vel += j * self.inv_mass;
        self.ang += self.inv_turn((p - self.com).cross(j));
    }
}

/// One of the arthropod's feet: where it is (in the world); stepping,
/// where from and to, and how far through (0 to 1); and whether it's
/// planted on something in its leg's reach (bearing its share, and keeping
/// it from going further than its leg reaches).
#[derive(Clone, Copy, Debug, Default)]
pub struct Foot {
    pub at: Vec3,
    from: Vec3,
    to: Vec3,
    pub step: Option<f32>,
    planted: bool,
}

/// A wheel on something, this step.
struct Wheel {
    at: Vec3,
    normal: Vec3,
    /// How hard it's pressed against it (N).
    load: f32,
    /// The way it rolls, and across it, along the surface.
    along: Vec3,
    across: Vec3,
    /// How fast the surface there is going, and whose it is if it moves.
    ground: Vec3,
    other: Option<RigidBodyHandle>,
    /// Which it is (of [`Spec::wheels`]).
    index: usize,
    front: bool,
    driven: bool,
}

impl Vehicle {
    /// Standing at `pos` (on the ground), turned by `rot` (about its up:
    /// where up isn't the same everywhere, `rot` stands it upright there,
    /// and its frame's set for there as it goes into the simulation,
    /// [`Vehicle::enter`], or before that by [`Vehicle::stand_in`]).
    pub fn new(kind: Kind, pos: Vec3, rot: Quat) -> Vehicle {
        Vehicle {
            kind,
            pos,
            rot,
            vel: Vec3::ZERO,
            turning: 0.0,
            ang: Vec3::ZERO,
            frame: Frame::LEVEL,
            gravity: Vec3::NEG_Y * GRAVITY,
            flipping: false,
            grounded: false,
            steer: 0.0,
            rolled: [0.0; 4],
            spins: [0.0; 4],
            travel: [0.0; 4],
            lean: 0.0,
            stand: 0.0,
            tilt: Vec2::ZERO,
            reframed: 0.0,
            kick: false,
            flip: 0.0,
            rotor: 0.0,
            spin: 0.0,
            veer: 0.0,
            fold: 0.0,
            stance: STANCE.1,
            height: 0.0,
            facing: yaw_of(rot),
            aim: Vec2::ZERO,
            pitch: 0.0,
            tilting: 0.0,
            feet: match kind.walks() {
                true => std::array::from_fn(|k| {
                    let (_, _, folded) = leg(k);
                    let at = pos + rot * Vec3::new(folded.x, 0.0, folded.y);
                    Foot { at, from: at, to: at, step: None, planted: false }
                }),
                false => [Foot::default(); 6],
            },
            cab: Cab::default(),
            gear: if kind.spec().gears.is_empty() { 0 } else { 1 },
            shifting: 0.0,
            rev: 0.0,
            slide: 0.0,
            skids: [0.0; 4],
            wet: 0.0,
            body: None,
            knocks: Vec::new(),
            crash: 0.0,
            dent: Vec3::ZERO,
            expect: None,
        }
    }

    pub fn spec(&self) -> &'static Spec {
        self.kind.spec()
    }

    /// [`Vehicle::new`], its frame set for where it stands as `field` pulls
    /// there ([`Vehicle::stand_in`]): from the first, not only once it's in
    /// the simulation.
    pub fn stood(kind: Kind, pos: Vec3, rot: Quat, field: &Field) -> Vehicle {
        let mut v = Vehicle::new(kind, pos, rot);
        v.stand_in(field);
        v
    }

    /// Its frame ([`Vehicle::frame`]) set upright for where it is now, as
    /// `field` pulls there, and its fall with it.
    pub fn stand_in(&mut self, field: &Field) {
        self.frame.snap(field.up(self.pos));
        self.gravity = field.accel(self.pos);
    }

    /// Which way up is for it (its frame's up: the world's where it is).
    pub fn up(&self) -> Vec3 {
        self.frame.up()
    }

    /// Its turn as shown: the motorcycle leaning into its turns, or parked
    /// over onto its side stand.
    pub fn shown(&self) -> Quat {
        self.rot * Quat::from_rotation_z(self.lean + self.stand * STAND_LEAN)
    }

    /// Where its model's drawn, and how it's turned: as it's shown; the
    /// skateboard, partway through a kickflip, popped up towards its
    /// rider's feet and spun round under them about its deck (its rider
    /// isn't: [`Vehicle::shown`] is what they stand on).
    pub fn drawn(&self) -> (Vec3, Quat) {
        let rot = self.shown();
        if self.flip <= 0.0 {
            return (self.pos, rot);
        }
        let t = self.flip.clamp(0.0, 1.0);
        let axis = Vec3::new(0.0, DECK.0 - DECK.3 * 0.5, 0.0);
        let spun = rot * Quat::from_rotation_z(-TAU * t * t * (3.0 - 2.0 * t));
        (self.pos + rot * (axis + Vec3::Y * FLIP.2 * (PI * t).sin()) - spun * axis, spun)
    }

    /// The skateboard's rider partway through a kickflip: how far up off
    /// their stance their hips go, and their feet (tucked up out of the
    /// spinning board's way), in its frame.
    fn hop(&self) -> (f32, f32) {
        let up = (PI * self.flip.clamp(0.0, 1.0)).sin() * (self.flip > 0.0) as u8 as f32;
        (FLIP.3 * up, FLIP.4 * up)
    }

    /// Where wheel `k`'s middle is shown (in its frame): up from resting as
    /// far as it's pushed (the motorcycle's no further than its fork and
    /// its swingarm go: the front one along its fork, the back one round
    /// the swingarm's pivot).
    pub fn hub(&self, k: usize) -> Vec3 {
        let s = self.spec();
        let (x, z) = s.wheels[k];
        let rest = Vec3::new(x, s.wheel.0, z);
        // (The skateboard's are on its trucks: they don't move.)
        if self.kind == Kind::Skateboard {
            return rest;
        }
        if self.kind != Kind::Motorcycle {
            return rest + Vec3::Y * self.travel[k].clamp(-s.reach.1, 0.25);
        }
        let travel = self.travel[k].clamp(-SPRUNG.0, SPRUNG.1);
        let fork = (HEAD - AXLE).normalize();
        if k == 0 {
            return rest + fork * (travel / fork.y);
        }
        let arm = rest - SWINGARM;
        let y = arm.y + travel;
        SWINGARM + Vec3::new(arm.x, y, (arm.length_squared() - y * y).max(0.0).sqrt())
    }

    /// How far the helicopter's main rotor's blades rise from level at
    /// their hinges (rad): drooping under their own weight at rest, coning
    /// up as the rotor spins up to speed, more as the collective lifts.
    pub fn flap(&self) -> f32 {
        let spun = self.rotor.clamp(0.0, 1.0).powi(2);
        DROOP * (1.0 - spun) + (CONING.0 + CONING.1 * self.cab.collective) * spun
    }

    /// Where the helicopter's main rotor's blade `k` is on its hub: out at
    /// its hinge, turned round to its place and up as far as it rises.
    fn blade(&self, k: usize) -> Transform {
        let round = Quat::from_rotation_y(TAU * k as f32 / BLADES as f32);
        Transform::from_translation(round * Vec3::X * BLADE_ROOT).with_rotation(round * Quat::from_rotation_z(self.flap()))
    }

    /// The way it faces, and how fast it goes that way.
    pub fn ahead(&self) -> Vec3 {
        self.rot * Vec3::NEG_Z
    }

    pub fn speed(&self) -> f32 {
        self.vel.dot(self.ahead())
    }

    /// Lying the wrong way up (on its roof or its side), off its wheels and
    /// not going anywhere much: to be turned back over ([`Vehicle::flip`]).
    pub fn overturned(&self) -> bool {
        !self.grounded && self.frame.rise(self.rot * Vec3::Y) < 0.7 && self.vel.length() < 3.0
    }

    /// Turn it back onto its wheels: it lifts clear, turns upright and
    /// drops onto them.
    pub fn flip(&mut self) {
        self.flipping = true;
    }

    pub fn flipping(&self) -> bool {
        self.flipping
    }

    /// The steering that brings it round to face `yaw` (where the camera
    /// looks, a yaw in its frame): its nose towards it, whichever way it's
    /// going, easing off as it comes round.
    pub fn steer_toward(&self, yaw: f32) -> f32 {
        let off = wrap(yaw - self.yaw());
        let way = if self.kind != Kind::Helicopter && self.speed() < -0.5 { -1.0 } else { 1.0 };
        (-(off * 2.5 - self.turning * 0.6) * way).clamp(-1.0, 1.0)
    }

    /// Its biggest size across (m).
    pub fn size(&self) -> f32 {
        let half = self.spec().boxes.iter().fold(Vec3::ZERO, |m, b| m.max(b.reach()));
        half.max_element() * 2.0
    }

    /// Its solid boxes, moving as it does.
    pub fn boxes(&self) -> impl Iterator<Item = Obb> + '_ {
        let mid = self.pos + self.rot * self.spec().middle();
        self.spec().boxes.iter().map(move |b| {
            let pos = self.pos + self.rot * b.at;
            let (rot, half) = (self.rot * b.turn, b.half);
            Obb { pos, rot, half, vel: self.vel + self.ang.cross(pos - mid), spin: self.ang, mass: self.spec().mass(), form: Form::Cuboid }
        })
    }

    /// A car's steering wheel: its hub (in the car's frame), and how it's
    /// turned with the steering (about its column, as far as
    /// [`WHEEL_LOCK`] at full lock). None for those without one.
    pub fn wheel_turn(&self) -> Option<(Vec3, Quat)> {
        if !matches!(self.kind, Kind::Sedan | Kind::Jeep) {
            return None;
        }
        let s = self.spec();
        let hub = (s.grips[0] + s.grips[1]) * 0.5;
        let axis = Quat::from_rotation_x(WHEEL_TILT) * Vec3::Y;
        Some((hub, Quat::from_axis_angle(axis, -self.steer * WHEEL_LOCK)))
    }

    /// The cab's controls worked as `c` asks (driven; or let be), for
    /// `dt`: a car's pedals down, the right foot on whichever's pressed
    /// (the brake when slowing, the throttle pulling away or backing up),
    /// the handbrake up while it's held, the gear stick through its gate to
    /// each gear (the right hand going to it to change, and to the
    /// handbrake while that's held); the motorcycle's front brake (as a
    /// car's brake pedal, its lever on the bars), clutch and back brake (as
    /// a car's handbrake) likewise; the helicopter's pedals with its turn,
    /// its collective with its climb.
    pub fn work(&mut self, c: Controls, driven: bool, dt: f32) {
        let ease = |rate: f32| 1.0 - (-rate * dt).exp();
        let cab = &mut self.cab;
        match self.kind {
            Kind::Helicopter => {
                let yaw = if driven { self.veer / TURN } else { 0.0 };
                for (k, want) in [yaw, -yaw].into_iter().enumerate() {
                    cab.pedals[k] += (want.clamp(-1.0, 1.0) - cab.pedals[k]) * ease(10.0);
                }
                let lift = if driven { c.lift.clamp(-1.0, 1.0) } else { 0.0 };
                cab.collective += (lift - cab.collective) * ease(8.0);
            }
            Kind::Arthropod => {
                let walking = Vec2::new(c.steer, c.throttle).clamp(Vec2::NEG_ONE, Vec2::ONE);
                let turning = Vec2::new(-c.turn * 2.0, c.lift).clamp(Vec2::NEG_ONE, Vec2::ONE);
                for (k, want) in [walking, turning].into_iter().enumerate() {
                    let want = if driven { want } else { Vec2::ZERO };
                    cab.sticks[k] += (want - cab.sticks[k]) * ease(10.0);
                }
            }
            Kind::Sedan | Kind::Jeep | Kind::Motorcycle => {
                let pressed = if driven { c.throttle.clamp(-1.0, 1.0) } else { 0.0 };
                let braking = (pressed < 0.0 && self.gear > 0) || (pressed > 0.0 && self.gear < 0);
                let want = [if braking { pressed.abs() } else { 0.0 }, if braking { 0.0 } else { pressed.abs() }];
                for k in 0..2 {
                    cab.pedals[k] += (want[k] - cab.pedals[k]) * ease(12.0);
                }
                // (The foot stays on the brake until it's let go.)
                let foot = if braking || (cab.foot > 0.5 && pressed == 0.0 && cab.pedals[0] > 0.05) { 1.0 } else { 0.0 };
                cab.foot += (foot - cab.foot) * ease(14.0);
                let held = driven && c.handbrake;
                cab.handbrake += (held as u8 as f32 - cab.handbrake) * ease(14.0);
                // The hand to the stick, then the stick through the gate.
                let gate = if self.gear < 0 { GATE[5] } else { GATE[(self.gear.max(1) as usize - 1).min(4)] };
                let changing = self.shifting > 0.0 || cab.knob.distance(gate) > 1e-3;
                if cab.hand > 0.7 || !driven {
                    cab.knob = through_gate(cab.knob, gate, KNOB_SPEED * dt);
                }
                cab.clutch += ((driven && changing) as u8 as f32 - cab.clutch) * ease(18.0);
                let hand = (driven && (changing || held)) as u8 as f32;
                cab.hand += (hand - cab.hand) * ease(20.0);
            }
            // (Nothing worked on it but its deck, with the feet.)
            Kind::Skateboard => {}
        }
    }

    /// Where a control (by its part's role) is hinged in its frame, and how
    /// it's turned now: the steering wheel; the motorcycle's bars and
    /// fork, about its steering head, its levers on the bars (where they're
    /// carried with them: [`Vehicle::carried`]), its swingarm and its side
    /// stand; the pedals, handbrake and gear stick; the helicopter's cyclic,
    /// with how it tilts, and collective.
    pub fn control(&self, role: Role) -> Option<(Vec3, Quat)> {
        let s = self.spec();
        let cab = &self.cab;
        match role {
            Role::Steering => self.wheel_turn(),
            Role::Bars | Role::Fork => {
                let axis = (HEAD - AXLE).normalize();
                Some((HEAD, Quat::from_axis_angle(axis, -self.steer * s.steer)))
            }
            // (Squeezed back towards the grip: the brake as it brakes, the
            // clutch as the gear changes.)
            Role::Lever(k) => {
                let (_, bars) = self.control(Role::Bars)?;
                let (pulled, side) = if k == 0 { (cab.pedals[0], 1.0) } else { (cab.clutch, -1.0) };
                Some((LEVERS[k], bars * Quat::from_rotation_y(-side * SQUEEZE * pulled.clamp(0.0, 1.0))))
            }
            Role::Swingarm => {
                let rest = Vec3::new(0.0, s.wheel.0, s.wheels[1].1) - SWINGARM;
                Some((SWINGARM, Quat::from_rotation_arc(rest.normalize(), (self.hub(1) - SWINGARM).normalize())))
            }
            Role::Stand => {
                let (pivot, foot) = STAND;
                let fold = Quat::from_rotation_arc((foot - pivot).normalize(), STAND_FOLDED.normalize());
                Some((pivot, Quat::IDENTITY.slerp(fold, 1.0 - self.stand)))
            }
            Role::Pedal(k) => {
                let pushed = if k < 2 { cab.pedals[k] } else { cab.clutch };
                Some((s.pedal_hinge(k), Quat::from_rotation_x(PEDAL_TRAVEL * pushed)))
            }
            Role::Handbrake => Some((s.lever, Quat::from_rotation_x(-LEVER_UP * cab.handbrake))),
            Role::Gear => {
                let long = s.stick.0.distance(s.stick.1).max(0.05);
                Some((s.stick.0, Quat::from_rotation_x(cab.knob.y / long) * Quat::from_rotation_z(-cab.knob.x / long)))
            }
            Role::Cyclic => Some((s.stick.0, Quat::from_rotation_x(self.tilt.x * CYCLIC_LEAN) * Quat::from_rotation_z(self.tilt.y * CYCLIC_LEAN))),
            Role::Collective => Some((s.lever, Quat::from_rotation_x(COLLECTIVE_UP * cab.collective))),
            Role::Stick(k) => {
                let lean = cab.sticks[k] * STICK_LEAN;
                Some((STICKS[k].0, Quat::from_rotation_x(-lean.y) * Quat::from_rotation_z(-lean.x)))
            }
            Role::Turret(k) => Some((TURRETS[k], Quat::from_rotation_y(self.aim.x) * Quat::from_rotation_x(self.aim.y))),
            _ => None,
        }
    }

    /// How far a control's hinge is carried from where it's built (in its
    /// frame): the motorcycle's levers round with its bars, its fork's
    /// sliders up and down with its front wheel.
    fn carried(&self, role: Role) -> Vec3 {
        match role {
            Role::Lever(k) => self.on(Role::Bars, LEVERS[k]) - LEVERS[k],
            Role::Fork => self.hub(0) - AXLE,
            _ => Vec3::ZERO,
        }
    }

    /// `p` (in its frame) on the control `role`, where it is now.
    fn on(&self, role: Role, p: Vec3) -> Vec3 {
        self.control(role).map_or(p, |(at, turn)| at + self.carried(role) + turn * (p - at))
    }

    /// Where a part (by its role, and where it pivots) has been moved to as
    /// it's worked, and how it's turned, if it moves so: its controls; and
    /// on the motorcycle, whatever else pivots on its steering axis (its
    /// lamps and dials there), turning with its bars.
    fn placed(&self, role: Role, pivot: Vec3) -> Option<(Vec3, Quat)> {
        let steered = self.kind == Kind::Motorcycle && matches!(role, Role::Lamp(_)) && (pivot - AXLE).cross(HEAD - AXLE).length() < 1e-4;
        let role = if steered { Role::Bars } else { role };
        self.control(role).map(|(_, turn)| (pivot + self.carried(role), turn))
    }

    /// Where the driver sits and sees from, and where their hands and feet
    /// are on its controls now.
    pub fn seat(&self) -> Seat {
        let s = self.spec();
        let rot = self.shown();
        // The hands on what they hold, as it's turned: a car's wheel (the
        // right going to the gear stick to change and to the handbrake while
        // it's held); the motorcycle's bars; the helicopter's collective and
        // cyclic. The feet on the pedals as they're pushed (a car's right
        // on whichever's pressed, the left beside them), or the footpegs.
        let cab = &self.cab;
        let (grips, feet) = match self.kind {
            Kind::Sedan | Kind::Jeep => {
                let wheel = s.grips.map(|g| self.on(Role::Steering, g));
                let lever = self.on(Role::Handbrake, s.lever + Vec3::new(0.0, 0.03, 0.2));
                let other = if cab.handbrake > 0.01 { lever } else { self.on(Role::Gear, s.stick.1) };
                let right = wheel[1].lerp(other, cab.hand.clamp(0.0, 1.0));
                let pedal = |k: usize| self.on(Role::Pedal(k), s.pedal(k));
                // (The left foot waits over the clutch, a little back.)
                let rest = s.pedal(2) + Vec3::new(0.0, 0.0, 0.06);
                ([wheel[0], right], [rest.lerp(pedal(2), cab.clutch.clamp(0.0, 1.0)), pedal(1).lerp(pedal(0), cab.foot.clamp(0.0, 1.0))])
            }
            Kind::Motorcycle => (s.grips.map(|g| self.on(Role::Bars, g)), s.feet),
            Kind::Helicopter => {
                let feet = [0, 1].map(|k| self.on(Role::Pedal(k), s.pedal(k)));
                ([self.on(Role::Collective, s.grips[0]), self.on(Role::Cyclic, s.grips[1])], feet)
            }
            Kind::Arthropod => ([0, 1].map(|k| self.on(Role::Stick(k), s.grips[k])), s.feet),
            // (On the skateboard, the arms out and the feet on its deck.)
            Kind::Skateboard => (s.grips, s.feet),
        };
        // (Hopping up off the skateboard as it flips, the feet tucked up.)
        let (hop, tuck) = self.hop();
        let hips = s.hips + Vec3::Y * hop;
        let place = &self.kind.seats()[0];
        let from = |q: Vec3| place.turn().inverse() * (q - hips);
        let [l, r] = grips.map(from);
        let [lf, rf] = feet.map(|f| from(f + Vec3::Y * tuck));
        // (The arthropod holds the view in its frame as it would stand
        // untilted: its third-person camera's over it as it lies, on a wall
        // or a ceiling too.)
        let walks = self.kind.walks();
        let (at, level) = self.untilt(self.pos, self.rot);
        let pivot = if walks { at + level * Vec3::Y * s.camera.0 } else { self.pos + self.up() * s.camera.0 };
        Seat {
            hips: self.pos + rot * hips,
            rot,
            reach: [l, r, lf, rf],
            lean: s.lean,
            eye: self.pos + rot * (s.eye + Vec3::Y * hop),
            pivot,
            distance: s.camera.1,
            sitting: 1.0,
            turned: place.turned,
            look: -place.turned * LOOK_ROUND,
            stoop: 0.0,
            framed: walks,
            armed: walks,
            sway: Vec2::ZERO,
            tilt: self.pitch,
        }
    }

    /// Where whoever's in seat `k` ([`Kind::seats`]) sits and sees from,
    /// and where their hands and feet are: the driver's on its controls
    /// ([`Vehicle::seat`]), the others' at rest (in their laps, on the
    /// pillion's rail), each seen from behind it in third person as the
    /// driver is.
    pub fn seat_at(&self, k: usize) -> Seat {
        let seat = self.seat();
        let Some(p) = self.kind.seats().get(k).filter(|_| k > 0) else { return seat };
        let rot = self.shown();
        let from = |q: Vec3| p.turn().inverse() * (q - p.hips);
        let reach = [from(p.grips[0]), from(p.grips[1]), from(p.feet[0]), from(p.feet[1])];
        let (turned, look) = (p.turned, -p.turned * LOOK_ROUND);
        Seat { hips: self.pos + rot * p.hips, eye: self.pos + rot * p.eye, reach, lean: p.lean, turned, look, framed: false, armed: false, ..seat }
    }

    /// Into the simulation, where it is and moving as it is: made the first
    /// time, put straight there after.
    pub fn enter(&mut self, physics: &mut Physics) {
        match self.body.filter(|b| physics.world.bodies.contains(*b)) {
            Some(b) => physics.set_motion(b, self.pos, self.rot, self.vel, self.ang),
            None => {
                let s = self.spec();
                let level = s.under.iter().map(|&(at, half)| Solid::level(at, half));
                let boxes: Vec<(Vec3, Vec3, Quat)> = s.boxes.iter().copied().chain(level).map(|b| (b.at, b.half, b.turn)).collect();
                let disc = (self.kind == Kind::Helicopter).then_some((HUB, ROTOR));
                let body = physics.add_vehicle(&boxes, disc, s.mass(), s.com, s.inertia(), self.pos, self.rot);
                physics.set_motion(body, self.pos, self.rot, self.vel, self.ang);
                self.body = Some(body);
            }
        }
        self.stand_in(physics.field());
        self.expect = None;
    }

    /// Gone through a warp in the steps just taken, before it's followed:
    /// what it knows of where it was and how it was going taken through
    /// with it (see [`Ride::warped`]).
    pub fn warped(&mut self, p: &Passage) {
        (self.pos, self.rot, self.vel, self.ang) = (p.point(self.pos), p.rot(self.rot), p.vel(self.vel), p.dir(self.ang));
        // (Its frame turned as it's turned: up for it isn't up there, it
        // comes round as it goes on, as it does on the ground or in the air.)
        (self.frame, self.gravity, self.dent) = (p.frame(self.frame), p.dir(self.gravity), p.dir(self.dent));
        self.expect = self.expect.map(|e| p.vel(e));
        for foot in &mut self.feet {
            (foot.at, foot.from, foot.to) = (p.point(foot.at), p.point(foot.from), p.point(foot.to));
        }
        for (at, dv) in &mut self.knocks {
            (*at, *dv) = (p.point(*at), p.dir(*dv));
        }
    }

    /// Knocked at `point`, its speed changing by `dv` (a blast, a shove):
    /// at the next step. Off-centre, it's set turning.
    pub fn knock(&mut self, point: Vec3, dv: Vec3) {
        self.knocks.push((point, dv));
    }

    /// A new frame, before its steps: changing gear by hand (once however
    /// many steps it takes), and nothing run into yet.
    pub fn begin(&mut self, c: Controls) {
        (self.crash, self.reframed) = (0.0, 0.0);
        // (A kickflip asked for now, or none: not one left over from before.)
        self.kick = c.flip && self.kind == Kind::Skateboard;
        let gears = self.spec().gears.len() as i8;
        if c.manual && c.shift != 0 && self.gear >= 1 {
            let gear = (self.gear + c.shift.signum()).clamp(1, gears.max(1));
            if gear != self.gear {
                (self.gear, self.shifting) = (gear, self.spec().shift);
            }
        }
    }

    /// Before each step of the simulation (`h` long): the wheels and the
    /// engine, or the rotor, push it as they do. `driven`: someone's in it
    /// (the engine runs, the helicopter's rotor turns). Parked and at rest
    /// (asleep in the simulation), it's left be.
    ///
    /// What they do is worked out as changes in its speed by the end of the
    /// step, then given to the simulation as steady pushes through it, as
    /// gravity is: so what holds it still against gravity holds it still
    /// all through the step.
    pub fn step(&mut self, physics: &mut Physics, water: f32, c: Controls, driven: bool, h: f32) {
        let Some(me) = self.body else { return };
        let Some(b) = physics.world.bodies.get_mut(me).filter(|b| b.is_dynamic()) else { return };
        b.reset_forces(false);
        b.reset_torques(false);
        let busy = driven || self.flipping || self.rotor > 0.0 || self.rev > 0.01 || self.fold > 0.0 || self.flip > 0.0 || !self.knocks.is_empty();
        if b.is_sleeping() && !busy {
            self.expect = None;
            return;
        }
        let s = self.spec();
        let mut f = Motion {
            pos: b.translation(),
            rot: *b.rotation(),
            vel: b.linvel(),
            ang: b.angvel(),
            com: b.center_of_mass(),
            inv_mass: 1.0 / s.mass(),
            inv_inertia: s.inertia().recip(),
            pull: Pull::LEVEL,
            gravity: Vec3::ZERO,
        };
        let scale = b.gravity_scale();
        // The pull on it, as the simulation will have it: where it'll be
        // halfway through the step ([`Physics::gravity_on`]: but woken now,
        // if it's asleep). Its frame comes round to the way up where it is.
        f.pull = physics.field().at(f.com + f.vel * (h * 0.5));
        f.gravity = f.pull.accel() * scale;
        self.gravity = f.pull.accel();
        let rate = if self.grounded { REFRAME.0 } else { REFRAME.1 };
        let upright = self.frame.follow(physics.field().up(f.pos), rate * h);
        // (In a level world, upright again after a warp turned it, its
        // frame's the world's again: as the body's is, [`player::keep_upright`].)
        if upright && !self.frame.level() && physics.field().level() {
            let by = Frame::LEVEL.yaw(self.frame.facing(0.0));
            (self.facing, self.reframed) = (wrap(self.facing + by), wrap(self.reframed + by));
            self.frame = Frame::LEVEL;
        }
        // What it ran into in the last step.
        if let Some(e) = self.expect.take() {
            self.crashed(f.vel - e);
        }
        let (vel, ang) = (f.vel, f.ang);
        for (point, dv) in self.knocks.drain(..) {
            f.push(dv * s.mass(), point);
        }
        self.wet = (water - f.pos.y).max(0.0);
        // Water drags at it, the deeper the more.
        let drag = (-WATER_DRAG * self.wet.min(1.5) * h * if self.kind == Kind::Helicopter { 2.0 } else { 1.0 }).exp();
        f.vel *= drag;
        let mut others = Vec::new();
        match self.kind {
            Kind::Helicopter => self.fly(physics, me, &mut f, c, driven, h),
            Kind::Arthropod => self.walk(physics, me, &mut f, c, driven, h, &mut others),
            _ => self.drive(physics, me, &mut f, c, driven, h, &mut others),
        }
        if self.flipping {
            self.right_itself(&mut f, h);
        }
        if let Some(b) = physics.world.bodies.get_mut(me) {
            let turn = f.rot * (s.inertia() * (f.rot.inverse() * (f.ang - ang)));
            b.add_force((f.vel - vel) * (s.mass() / h), true);
            b.add_torque(turn / h, true);
        }
        for (other, j, at) in others {
            if let Some(o) = physics.world.bodies.get_mut(other) {
                o.apply_impulse_at_point(j, at, true);
            }
        }
        self.expect = Some(f.vel + f.gravity * h);
        // (A kickflip's spin goes on, in the air or not, till it's round.)
        if self.flip > 0.0 {
            self.flip += h / FLIP.1;
            if self.flip >= 1.0 {
                self.flip = 0.0;
            }
        }
    }

    /// After the steps: where it is and how it's moving now.
    pub fn follow(&mut self, physics: &Physics) {
        let Some(b) = self.body.and_then(|b| physics.world.bodies.get(b)) else { return };
        let was = self.rot;
        (self.pos, self.rot, self.vel, self.ang) = (b.translation(), *b.rotation(), b.linvel(), b.angvel());
        // (Its facing goes round as it's turned about its own up: the
        // arthropod's as it stands, its tilt aside.)
        let tilt = Quat::from_rotation_x(self.pitch);
        let d = tilt * was.inverse() * self.rot * tilt.inverse();
        self.facing = wrap(self.facing + 2.0 * d.y.atan2(d.w));
        if let Some(e) = self.expect.take() {
            self.crashed(self.vel - e);
        }
        self.turning = self.ang.dot(self.rot * tilt.inverse() * Vec3::Y);
    }

    /// Its speed changed by `dv` more than it would have: if that's the
    /// hardest yet, that's how hard it ran into something.
    fn crashed(&mut self, dv: Vec3) {
        if dv.length() > self.crash {
            (self.crash, self.dent) = (dv.length(), dv);
        }
    }

    /// Whether the skateboard's rider (stood on it, as [`Vehicle::seat`]
    /// has them, hopping up off it partway through a kickflip) has run into
    /// something solid with their body, from their shins up to their head
    /// (the world, a prop, another vehicle), or it's stopped dead under
    /// them since the frame began, harder than they can stay on through
    /// ([`BAIL`]), or it's ridden into water deeper than their shins: any
    /// way, they're thrown off it. If so, how far their
    /// body's to be moved to be clear of what it ran into.
    pub fn bails(&self, world: &mut CollisionWorld) -> Option<Vec3> {
        if self.kind != Kind::Skateboard {
            return None;
        }
        if self.stopped_dead() || self.wet > BAIL.3 {
            return Some(Vec3::ZERO);
        }
        self.rider_in_the_way(world)
    }

    /// Whether the skateboard's rider, stood on it as [`Vehicle::bails`]
    /// has them, would be in something solid: if so, how far their body's
    /// to be moved to be clear of it.
    fn rider_in_the_way(&self, world: &mut CollisionWorld) -> Option<Vec3> {
        let (s, rot) = (self.spec(), self.shown());
        let up = rot * Vec3::Y;
        let (hop, _) = self.hop();
        let foot = self.pos + rot * Vec3::new(s.hips.x, DECK.0 + hop + BAIL.0 + BAIL.1, s.hips.z);
        let head = self.pos + rot * Vec3::new(s.hips.x, s.eye.y + hop, s.hips.z);
        let (middle, half) = ((foot + head) * 0.5, foot.distance(head) * 0.5);
        let (mut at, mut contacts) = (middle, Vec::new());
        depenetrate_along(world, &mut Vec::new(), &mut at, (head - foot).normalize_or(up), half, BAIL.1, &mut contacts);
        // (Not its own deck, should the body reach it: the feet are on it.)
        let own: Vec<Obb> = self.boxes().collect();
        let mine = |k: u32| world.boxes().get(k as usize).is_some_and(|b| own.iter().any(|o| o.pos.distance(b.pos) < 1e-3));
        // (Run in only so far, in a frame: deeper, pushed out the long way.)
        contacts.iter().any(|c| !c.body.is_some_and(mine)).then_some((at - middle).clamp_length_max(BAIL.1 + 0.1))
    }

    /// Whether there's room to stand on it (anywhere for the rest: they're
    /// sat in them): not against a wall, nor under something low, where
    /// they'd be thrown off it at once ([`Vehicle::bails`]).
    pub fn room_to_stand(&self, world: &mut CollisionWorld) -> bool {
        self.kind != Kind::Skateboard || self.rider_in_the_way(world).is_none()
    }

    /// How fast whoever's thrown off the skateboard ([`Vehicle::bails`])
    /// goes on: as it goes; or, stopped dead under them, as it went before
    /// (`was`: before the frame's steps).
    fn thrown_off(&self, was: Vec3) -> Vec3 {
        if self.stopped_dead() { was } else { self.vel }
    }

    /// Whether it's stopped dead (its speed along the ground changed so
    /// much more than its wheels and gravity changed it, since the frame
    /// began) harder than the skateboard's rider can stay on through.
    fn stopped_dead(&self) -> bool {
        let up = self.shown() * Vec3::Y;
        self.crash > BAIL.2 && (self.dent - up * self.dent.dot(up)).length() > BAIL.2
    }

    /// Where on it the hardest thing it ran into lately hit it (on its
    /// boxes, the side that met it).
    pub fn crashed_at(&self) -> Vec3 {
        let main = self.spec().boxes[0];
        let way = self.rot.inverse() * -self.dent.normalize_or(Vec3::NEG_Z);
        self.pos + self.rot * main.nearest(main.at + way * main.half.length())
    }

    /// The gearbox, left to itself: up a gear near the red line, down one
    /// when the revs would be low in the gear below (sooner when pulling);
    /// reverse to back up, first again to pull away.
    fn change_gear(&mut self, c: Controls, vf: f32, h: f32) {
        let s = self.spec();
        self.shifting = (self.shifting - h).max(0.0);
        if c.throttle < 0.0 && vf < 0.3 {
            self.gear = -1;
            return;
        }
        if self.gear < 1 {
            if vf < -0.3 {
                return;
            }
            self.gear = 1;
        }
        if c.manual || self.shifting > 0.0 {
            return;
        }
        let (gear, speed) = (self.gear as usize, vf.abs());
        let up = CHANGE_UP * if c.boost { BOOST.1 } else { 1.0 };
        let down = if c.throttle > 0.0 { CHANGE_DOWN.0 } else { CHANGE_DOWN.1 };
        if gear < s.gears.len() && c.throttle > 0.0 && speed > up * s.gears[gear - 1] {
            (self.gear, self.shifting) = (self.gear + 1, s.shift);
        } else if gear > 1 && speed < down * s.gears[gear - 2] {
            (self.gear, self.shifting) = (self.gear - 1, s.shift * 0.6);
        }
    }

    /// The engine's revs follow `to` (a share of the red line).
    fn rev_to(&mut self, to: f32, running: bool, h: f32) {
        let to = if running { to.max(IDLE) } else { 0.0 };
        self.rev += (to - self.rev) * (1.0 - (-if running { 12.0 } else { 3.0 } * h).exp());
    }

    /// On wheels: each finds the ground and pushes off it, and grips it
    /// as the engine, the brakes and the steering ask. Pushes on what's
    /// under the wheels go into `others`.
    #[allow(clippy::too_many_arguments)]
    fn drive(
        &mut self,
        physics: &Physics,
        me: RigidBodyHandle,
        f: &mut Motion,
        c: Controls,
        driven: bool,
        h: f32,
        others: &mut Vec<(RigidBodyHandle, Vec3, Vec3)>,
    ) {
        let s = self.spec();
        let n_wheels = s.wheels.len();
        let mass = s.mass();
        let share = mass / n_wheels as f32;
        let (up, fwd) = (f.rot * Vec3::Y, f.rot * Vec3::NEG_Z);
        let handling = c.handling;
        // Steering turns the front wheels, less the faster it goes.
        self.steer = toward(self.steer, c.steer.clamp(-1.0, 1.0), handling.rate * h);
        let vf = f.vel.dot(fwd);
        // (No sharper than the tyres can take it round, about a grip's
        // worth sideways.)
        let base = (s.wheels[0].1 - s.wheels[n_wheels - 1].1).abs().max(0.5);
        let most = (handling.grip * base / (vf * vf).max(1e-3)).atan();
        let angle = (self.steer * s.steer / (1.0 + vf.abs() / handling.fade.max(1.0))).clamp(-most, most);
        // What gravity will add in the step (the way down where it is): the
        // tyres hold against that too.
        let fall = f.pull.accel() * h;
        // Each wheel feels for the ground under it, and its spring and
        // damper (as stiff as the weight on it needs) push off it, and pull
        // too, if they stick.
        let mut touching: Vec<Wheel> = Vec::new();
        let (above, below, bump) = s.reach;
        for (k, &(x, z)) in s.wheels.iter().enumerate() {
            let share = s.bears(k);
            let stiff = share * GRAVITY / SAG;
            let damp = 2.0 * DAMPING * share * (GRAVITY / SAG).sqrt();
            let mount = f.pos + f.rot * Vec3::new(x, above, z);
            let reach = above + below;
            let facing = if c.stick > 0.0 { 0.0 } else { 0.3 };
            // (Where it starts feeling from is out of its body (the
            // skateboard's, over its deck): with the way out there from its
            // body not clear, as lying wheels up on the ground, what it'd
            // feel is the ground from underneath, not under its wheels.)
            let out = s.out_of_body(Vec3::new(x, above, z));
            let through = out.is_some_and(|from| physics.cast(f.pos + f.rot * Vec3::new(x, from, z), up, above - from, me).is_some());
            let Some((dist, normal, other)) = physics.cast(mount, -up, reach, me).filter(|(_, n, _)| n.dot(up) > facing && !through) else {
                self.travel[k] = -below;
                continue;
            };
            let pressed = above - dist;
            self.travel[k] = pressed;
            let at = mount - up * dist;
            let ground = other.map_or(Vec3::ZERO, |o| physics.velocity_at(o, at));
            let closing = -(f.point_vel(at) - ground).dot(normal);
            let hard = 1.0 + 10.0 * ((pressed - bump) / (above - bump)).max(0.0);
            let push = ((stiff * (SAG + pressed) + damp * closing) * hard).max(0.0);
            // (Its body within its springs' reach (the skateboard's deck),
            // landing hard it's down on that as they're pressed in: they
            // stop it, and hold it up a little more than its weight, and no
            // more; else the two together throw it back up.)
            let push = if out.is_some() { push.min(share * (closing.max(0.0) / h + GRAVITY * SPRING_LIFT)) } else { push };
            // Sticking, it's pulled to the surface besides: as much more as
            // gravity doesn't press it there.
            let weighed = normal.dot(f.pull.up) * f.pull.strength;
            let pull = if c.stick > 0.0 { share * GRAVITY * (STICK * c.stick - weighed).max(0.0) } else { 0.0 };
            let j = normal * ((push - pull) * h);
            f.push(j, at);
            if let Some(o) = other {
                others.push((o, -j, at));
            }
            let front = k < n_wheels / 2;
            let heading = if front { Quat::from_axis_angle(up, -angle) * fwd } else { fwd };
            let along = (heading - normal * heading.dot(normal)).normalize_or(fwd);
            let driven = s.driven.contains(&k);
            let wheel = Wheel { at, normal, load: push, along, across: along.cross(normal), ground, other, index: k, front, driven };
            touching.push(wheel);
        }
        self.grounded = touching.len() * 2 >= n_wheels;
        self.skids = [0.0; 4];
        // A kickflip, on the ground: popped up off it (along its own up),
        // the board to spin under its rider's feet while it's in the air.
        if std::mem::take(&mut self.kick) && self.grounded && self.flip == 0.0 {
            f.vel += up * (FLIP.0 - f.vel.dot(up)).max(0.0);
            self.flip = 1e-4;
            return;
        }
        let power = if driven { 1.0 - ((self.wet - FORD.0) / FORD.1).clamp(0.0, 1.0) } else { 0.0 };
        let limit = if c.boost { BOOST.1 } else { 1.0 };
        self.turning = f.ang.dot(up);
        if touching.is_empty() {
            // In the air: the wheels spin free.
            self.slide = 0.0;
            self.rev_to(if c.throttle != 0.0 { 0.9 * limit } else { IDLE }, power > 0.0, h);
            self.roll_wheels(&[], c, power, h);
            return;
        }

        // The engine, through the gear it's in.
        self.change_gear(c, vf, h);
        let throttle = c.throttle.clamp(-1.0, 1.0);
        let pulling = (throttle > 0.0 && vf > -0.3) || (throttle < 0.0 && vf < 0.3);
        // How fast it would go at the red line, and so the revs the wheels
        // turn the engine at; pulling away, the clutch slips.
        let span = if self.gear < 0 { s.reverse / 0.9 } else { s.gears[self.gear.max(1) as usize - 1] };
        let coupled = vf.abs() / span;
        let rev = if pulling { coupled.max(IDLE + (CLUTCH - IDLE) * throttle.abs()) } else { coupled };
        self.rev_to(rev, power > 0.0, h);
        // Stopped with the brakes on, it holds where it is (unless the
        // slope's too steep for the tyres). (The skateboard has none: let be,
        // up a bank, it rolls back down; only a creature riding it holds it,
        // to get off.)
        let parked = (if s.pushed { c.handbrake } else { throttle == 0.0 || c.handbrake }) && vf.abs() < 0.4;
        // What the engine asks of the wheels it drives, and the brakes of
        // them all: changes in its speed along the way (m/s).
        let (mut engine, mut brakes) = (0.0, 0.0);
        if !parked {
            if pulling {
                // (Not while the gears are changing.)
                let most = if self.gear < 0 { 0.6 * s.accel } else { s.pull(self.gear as usize) };
                let engaged = if self.shifting > 0.0 { 0.0 } else { power * if c.boost { BOOST.0 } else { 1.0 } };
                engine = most * torque(rev, limit) * throttle * engaged * h;
            } else if throttle != 0.0 {
                brakes = s.brake * h;
            } else if self.shifting <= 0.0 && !s.pushed {
                // Nothing pressed: the engine holds it back, the more the
                // lower the gear. (Pushed along, it rolls on.)
                let braking = if self.gear < 0 { 1.0 } else { s.gears[0] / span };
                engine = -vf.signum() * (ENGINE_BRAKE * braking * coupled.min(1.0) * power.max(0.3) * h).min(vf.abs());
            }
            // The road and the air hold it back (in gear, an engine ticking
            // over creeps it along).
            let held = match s.pushed {
                true => PUSHED.0 + PUSHED.1 * vf * vf,
                false => ROLLING + CREEP.0 * (1.0 - vf.abs() / CREEP.1).max(0.0) * (throttle == 0.0) as u8 as f32 + s.drag() * vf * vf,
            };
            f.vel += fwd * (toward(vf, 0.0, held * h) - vf);
        }
        // The tyres push along the ground at a point raised towards its
        // middle (see [`ROLL`]).
        let com = f.com;
        let lift = |at: Vec3| at + up * ((com - at).dot(up) * (1.0 - ROLL));
        let total: f32 = touching.iter().map(|w| w.load).sum::<f32>().max(1.0);
        let pulled: f32 = touching.iter().filter(|w| w.driven).map(|w| w.load).sum();
        let (mut spin, mut asked) = (0.0, 0.0);
        // Each tyre's spinning (as [`Self::slide`] has it), and whether it's
        // locked, sliding along.
        let mut spun = [0.0f32; 4];
        let mut locked = [false; 4];
        let mut push = |f: &mut Motion, w: &Wheel, dir: Vec3, j: f32| {
            let (p, j) = (lift(w.at), dir * j);
            f.push(j, p);
            if let Some(o) = w.other {
                others.push((o, -j, p));
            }
        };
        for w in &touching {
            let hold = HOLD * w.load * h;
            let p = lift(w.at);
            let slip = (f.point_vel(w.at) + fall - w.ground).dot(w.along);
            let handbrake = c.handbrake && !w.front;
            let j = if parked || handbrake {
                // Held still, as far as the tyre grips.
                let most = if parked { hold } else { hold.min(HANDBRAKE * share * h) };
                let stop = -slip * f.mass_at(w.at, p, w.along);
                locked[w.index] = stop.abs() > most;
                stop.clamp(-most, most)
            } else {
                // Its part of the engine's pull (by how much weight's on it),
                // and of the brakes'.
                let mut j = 0.0;
                if w.driven && pulled > 0.0 && engine != 0.0 {
                    let ask = mass * engine * w.load / pulled;
                    asked += ask.abs();
                    j += ask.clamp(-hold, hold);
                    spin += (ask.abs() - hold).max(0.0);
                    spun[w.index] = (ask.abs() - hold).max(0.0) / mass / h * 0.4;
                }
                if brakes > 0.0 {
                    let stop = (slip.abs() * f.mass_at(w.at, p, w.along)).min(mass * brakes * w.load / total);
                    locked[w.index] = stop > hold;
                    j -= slip.signum() * stop.min(hold);
                }
                j
            };
            push(f, w, w.along, j);
        }
        // Across: each tyre stops its sliding sideways, as far as it grips
        // (the back ones much less with the handbrake on). A couple of
        // rounds, so each sees what the others did.
        let grip = handling.grip * 1.1 / GRAVITY;
        let mut held = vec![0.0f32; touching.len()];
        let mut slide: f32 = 0.0;
        for round in 0..2 {
            for (k, w) in touching.iter().enumerate() {
                let p = lift(w.at);
                let slip = (f.point_vel(w.at) + fall - w.ground).dot(w.across);
                let m = f.mass_at(w.at, p, w.across);
                let most = grip * w.load * h * if c.handbrake && !w.front { HANDBRAKE_GRIP } else { 1.0 };
                let total = (held[k] - slip * m).clamp(-most, most);
                let j = total - held[k];
                held[k] = total;
                push(f, w, w.across, j);
                if round == 1 {
                    let left = (f.point_vel(w.at) + fall - w.ground).dot(w.across);
                    slide = slide.max(left.abs());
                    let along = if locked[w.index] { (f.point_vel(w.at) + fall - w.ground).dot(w.along).abs() } else { 0.0 };
                    self.skids[w.index] = left.abs().max(along).max(spun[w.index]);
                }
            }
        }
        // Wheels spinning: how much faster they turn than it goes (m/s).
        let spin = if asked > 0.0 { spin / mass / h } else { 0.0 };
        self.slide = slide.max(spin * 0.4).max(self.skids.iter().copied().fold(0.0, f32::max));
        // Each wheel on the ground turns as fast as it rolls over it (the
        // ones the engine's spinning, faster; locked ones not at all).
        let rolling: Vec<(usize, f32)> = touching
            .iter()
            .map(|w| {
                let over = (f.point_vel(w.at) - w.ground).dot(w.along);
                let spun = if w.driven && spun[w.index] > 0.0 { spin.min(15.0) * throttle.signum() } else { 0.0 };
                (w.index, if locked[w.index] { 0.0 } else { (over + spun) / s.wheel.0 })
            })
            .collect();
        self.roll_wheels(&rolling, c, power, h);
        self.turning = f.ang.dot(up);
        if s.leans {
            // Leaning into the turn as hard as it pulls sideways; and the
            // rider keeps it upright on the ground, unless it's gone over:
            // square to what it's on; where up isn't the same everywhere, to
            // the way up there (on a ball, the ground under each wheel is
            // tilted as its facet is).
            // (The skateboard's deck no further than its trucks let it.)
            let most = if self.kind == Kind::Skateboard { CARVE } else { 0.4 };
            let want = ((vf * self.turning / GRAVITY).atan() * 0.5).clamp(-most, most);
            self.lean += (want - self.lean) * (1.0 - (-6.0 * h).exp());
            let normal = match physics.field().level() {
                true => touching.iter().map(|w| w.normal).sum::<Vec3>().normalize_or(Vec3::Y),
                false => f.pull.up,
            };
            let (a, b) = (normal - fwd * normal.dot(fwd), up - fwd * up.dot(fwd));
            let over = a.cross(b).dot(fwd).atan2(a.dot(b));
            if over.abs() < BALANCE.1 {
                f.ang += fwd * (-over * BALANCE.0 - f.ang.dot(fwd));
            }
        }
        // (The skateboard, let be all but still on the level, is held there
        // by its wheels' bearings, rather than creeping off as its rider
        // keeps it level: not on a slope, where it rolls away.)
        if s.pushed && throttle == 0.0 && !c.handbrake {
            let normal = touching.iter().map(|w| w.normal).sum::<Vec3>().normalize_or(up);
            let ground = touching[0].ground;
            let rel = f.vel - ground;
            let (along, turn) = (rel - normal * rel.dot(normal), f.ang.dot(normal));
            let level = (fall - normal * fall.dot(normal)).length() < STILL.2 * GRAVITY * h;
            if level && along.length() < STILL.0 && turn.abs() < STILL.1 {
                f.vel -= along;
                f.ang -= normal * turn;
            }
        }
    }

    /// The wheels turned on by a step of `h`: those on the ground (`rolling`:
    /// which, and how fast each turns, rad/s) as they roll; those in the
    /// air freely: the ones the engine drives spun up to what it turns
    /// them at in the gear it's in, while the throttle's down (`power`: how
    /// much the engine has to give); stopped by the brakes (the throttle
    /// against the gear) or, the back ones, by the handbrake; else turning
    /// on as they were, slowing little by little.
    fn roll_wheels(&mut self, rolling: &[(usize, f32)], c: Controls, power: f32, h: f32) {
        let s = self.spec();
        let n = s.wheels.len();
        let throttle = c.throttle.clamp(-1.0, 1.0);
        let reversing = self.gear < 0;
        let span = if reversing { s.reverse / 0.9 } else { s.gears[self.gear.max(1) as usize - 1] };
        for k in 0..n.min(4) {
            if let Some(&(_, rate)) = rolling.iter().find(|(on, _)| *on == k) {
                self.spins[k] = rate;
            } else {
                let braking = throttle != 0.0 && (throttle < 0.0) != reversing;
                let (to, rate) = if braking || (c.handbrake && k >= n / 2) {
                    (0.0, 14.0)
                } else if s.driven.contains(&k) && throttle != 0.0 && power > 0.0 {
                    (throttle.signum() * self.rev * span / s.wheel.0, 5.0)
                } else {
                    (0.0, 0.35)
                };
                self.spins[k] += (to - self.spins[k]) * (1.0 - (-rate * h).exp());
            }
            self.rolled[k] = (self.rolled[k] + self.spins[k] * h) % (TAU * 1000.0);
        }
    }

    /// Being turned back over: it lifts clear, turns back onto its wheels,
    /// then drops onto them.
    fn right_itself(&mut self, f: &mut Motion, h: f32) {
        // (Upright for the way up where it is, and lifted along it.)
        let stood = Frame::upright(f.pull.up);
        let up = f.rot * Vec3::Y;
        let (lift, rate, most) = self.kind.righting();
        // (Upright: done, no longer tumbling over, to drop onto its wheels
        // level.)
        if stood.rise(up) > 0.97 {
            self.flipping = false;
            f.ang = stood.up() * f.ang.dot(stood.up());
            return;
        }
        let fwd = f.rot * Vec3::NEG_Z;
        let flat = stood.flat(fwd).try_normalize().unwrap_or(stood.flat(up).normalize_or(stood.out(Vec3::NEG_Z)));
        let upright = stood.turned(stood.yaw(flat));
        let d = upright * f.rot.inverse();
        let d = if d.w < 0.0 { -d } else { d };
        let (axis, angle) = d.to_axis_angle();
        f.ang = (axis * angle * rate).clamp_length_max(most);
        let v = stood.local(f.vel);
        f.vel = stood.out(Vec3::new(v.x * 0.9, v.y.max(lift + GRAVITY * h), v.z * 0.9));
    }

    /// The helicopter.
    fn fly(&mut self, physics: &Physics, me: RigidBodyHandle, f: &mut Motion, c: Controls, driven: bool, h: f32) {
        let s = self.spec();
        // Spinning up takes a couple of seconds; down, longer. Under water
        // it can't turn.
        let sunk = ((self.wet - 0.6) / 0.8).clamp(0.0, 1.0);
        let turning = driven && sunk < 1.0;
        self.rotor = toward(self.rotor, turning as u8 as f32, if turning { 0.45 } else { 0.2 + sunk } * h);
        // (Round once the tail rotor's come round too: it turns [`TAIL`]
        // times to the main one's once, a whole number of turns in ten.)
        self.spin = (self.spin + self.rotor * 28.0 * h) % (TAU * 10.0);
        self.rev = self.rotor;
        let lift = self.rotor * (1.0 - sunk);
        // Down on its skids (either end of either; where the ground may
        // curve away under them, round a ball, their middles too)?
        let up = f.rot * Vec3::Y;
        let middles = if physics.field().level() { 0..0 } else { 0..s.under.len() };
        let ends = s.under.iter().flat_map(|&(c, half)| [c - Vec3::Z * half.z, c + Vec3::Z * half.z]);
        self.grounded = ends.chain(middles.map(|k| s.under[k].0)).any(|end| {
            let from = f.pos + f.rot * end + up * 0.5;
            physics.cast(from, -up, 0.62, me).is_some_and(|(_, n, _)| n.dot(up) > 0.5)
        });
        let flying = !self.grounded || lift > 0.6;
        // Turning eases in and out (and stops on the skids).
        let want = if flying { -c.steer.clamp(-1.0, 1.0) * TURN * lift } else { 0.0 };
        self.veer += (want - self.veer) * (1.0 - (-if flying { 2.5 } else { 10.0 } * h).exp());
        // (Its heading, climbing and sinking, and flying ahead and back are
        // all as it stands upright in its frame: for the way up where it is,
        // on a planet round it; crossing from one to another, where the way
        // up turns over, turning over after it, not all at once, so it's
        // well over the other by the time it's round.)
        let stood = self.frame;
        let ahead = f.rot * Vec3::NEG_Z;
        let heading = stood.turned(stood.yaw(ahead));
        let fwd = heading * Vec3::NEG_Z;
        // Ahead and back, as far as the rotor's up to it.
        let top = if c.throttle >= 0.0 { s.top } else { s.reverse } * if c.boost { 1.3 } else { 1.0 };
        let want = fwd * (c.throttle.clamp(-1.0, 1.0) * top * lift);
        let flat = stood.flat(f.vel);
        let flat = flat.lerp(want, 1.0 - (-0.9 * lift * h).exp()) * (-0.05 * lift * h).exp();
        // Lift holds it up as the rotor comes up to speed (gravity's in
        // the step: however hard it pulls, and whichever way, its frame
        // turning still); up and down as asked. Sitting on its skids with
        // nothing asked, it takes only some of its weight: it stays put.
        let (climb, carry) = if self.grounded && c.lift <= 0.0 { (0.0, 0.3) } else { (1.0, 1.0) };
        let (rise, weight) = (stood.rise(f.vel), stood.rise(f.pull.accel()));
        let vy = rise + ((c.lift.clamp(-1.0, 1.0) * CLIMB - rise) * 2.0 * lift * climb - weight * lift * carry) * h;
        let aside = f.pull.accel() - stood.up() * weight;
        f.vel = flat + stood.up() * vy - aside * (lift * carry * h);
        // Nose down going ahead, banking into turns; on the skids, as it lies.
        let (vf, vr) = (f.vel.dot(fwd), f.vel.dot(heading * Vec3::X));
        let lies = heading.inverse() * up;
        let lie = Vec2::new(lies.z.atan2(lies.y), (-lies.x).clamp(-1.0, 1.0).asin());
        let want = match self.grounded && !(lift > 0.6 && c.lift > 0.0) {
            true => lie,
            false => Vec2::new(-0.25 * vf / s.top, -0.3 * vr / s.top + 0.25 * self.veer / TURN),
        };
        self.tilt += (want - self.tilt) * (1.0 - (-if self.grounded { 8.0 } else { 3.0 } * h).exp());
        // The rotor holds it to that, as far as it's spinning; off the
        // skids, at least.
        if self.grounded {
            // (The skids soon stop it rocking.)
            let tip = f.ang - up * f.ang.dot(up);
            f.ang -= tip * (1.0 - (-4.0 * h).exp());
        }
        if !self.grounded || c.lift > 0.0 {
            let target = heading * Quat::from_rotation_x(self.tilt.x) * Quat::from_rotation_z(self.tilt.y);
            let d = target * f.rot.inverse();
            let d = if d.w < 0.0 { -d } else { d };
            let (axis, angle) = d.to_axis_angle();
            let wanted = stood.up() * self.veer + (axis * angle * 6.0).clamp_length_max(4.0);
            f.ang = f.ang.lerp(wanted, 1.0 - (-12.0 * lift * h).exp());
        }
    }

    /// The arthropod. Its legs feel for what's under it along its own down
    /// (from its middle's height: under its middle and out towards each
    /// side and end), and hold it up off that as high as it's asked, its
    /// weight off them, on a wall or a ceiling as on a floor. Its up comes
    /// round to what they're on; walking into something steep (a wall, a
    /// ceiling at a wall's top), round onto that; walking over an edge with
    /// nothing in their reach beyond it, round the edge and down its far
    /// side. It walks as it's asked, ahead, back and sideways, turning to
    /// face where its driver looks. With nothing in their reach it falls,
    /// coming upright. Folded (with no one in it), they let go: it lies on
    /// its belly, held where it lies on anything not too steep. What it
    /// stands on bears it (pushes into `others`).
    #[allow(clippy::too_many_arguments)]
    fn walk(
        &mut self,
        physics: &Physics,
        me: RigidBodyHandle,
        f: &mut Motion,
        c: Controls,
        driven: bool,
        h: f32,
        others: &mut Vec<(RigidBodyHandle, Vec3, Vec3)>,
    ) {
        let s = self.spec();
        // Unfolding with someone in it (not while it's let down for them to
        // get out); lifted and lowered as asked.
        self.fold = toward(self.fold, (driven && !c.kneel) as u8 as f32, h / FOLDING);
        if driven {
            self.stance = (self.stance + c.lift.clamp(-1.0, 1.0) * LIFTING * h).clamp(STANCE.0, STANCE.2);
        }
        // (Tilted after where its driver looks, it stands, walks and turns as
        // it would untilted: in that frame.)
        let (pos, rot) = self.untilt(f.pos, f.rot);
        let (up, fwd, right) = (rot * Vec3::Y, rot * Vec3::NEG_Z, rot * Vec3::X);
        // (No higher than leaves its legs some of their length spare, each
        // hip no further over what it stands on than that lets it reach down
        // as its joints let it, however it's tilted (its stub's turned up
        // with it): room to go on stepping.)
        let highest = (0..6).map(|k| deepest((f.rot * coxa(k)).dot(up)) - LEG_SPARE.3 - (f.pos + f.rot * leg(k).0 - pos).dot(up)).fold(f32::MAX, f32::min);
        let stand = (self.stance * self.fold * self.fold * (3.0 - 2.0 * self.fold)).min(highest);
        // What's under it: where, which way it faces, how far under its
        // belly, and whose it is if it moves.
        let middle = s.boxes[0].at.y;
        let reach = middle + self.height.max(stand) + REACH;
        let mut under: Vec<(Vec3, Vec3, f32, Option<RigidBodyHandle>)> = Vec::new();
        for &(x, z) in &FEELERS {
            let from = pos + rot * Vec3::new(x, middle, z);
            if let Some((t, n, o)) = physics.cast(from, -up, reach, me).filter(|(_, n, _)| n.dot(up) > 0.2) {
                under.push((from - up * t, n, t - middle, o));
            }
        }
        let felt = under.len();
        let held = self.fold > 0.0 && felt >= 2;
        self.grounded = if self.fold > 0.0 { held } else { up.dot(f.pull.up) > 0.3 && under.iter().any(|u| u.2 < 0.25) };
        let ground = under.iter().map(|u| u.1).sum::<Vec3>().normalize_or(up);
        self.height = if felt > 0 { under.iter().map(|u| u.2).sum::<f32>() / felt as f32 } else { reach - middle };
        let moving = under.iter().filter_map(|u| u.3.map(|o| physics.velocity_at(o, u.0))).sum::<Vec3>() / felt.max(1) as f32;
        // How it's asked to walk, along what it's on.
        let along = |v: Vec3| (v - ground * v.dot(ground)).normalize_or_zero();
        let (throttle, aside) = (c.throttle.clamp(-1.0, 1.0), c.steer.clamp(-1.0, 1.0));
        let fast = WALK.0 * if c.boost { WALK.3 } else { 1.0 };
        let back = if throttle < 0.0 { WALK.1 } else { 1.0 };
        let want = match driven && held {
            true => ((along(fwd) * throttle * back + along(right) * aside * WALK.2) * fast).clamp_length_max(fast),
            false => Vec3::ZERO,
        };
        // Its feet step as they must; it goes only as fast as lets them keep
        // up (what's asked of its walking and its turning, both).
        let yaw = if driven { (c.turn * FACE.0).clamp(-FACE.1, FACE.1) } else { 0.0 };
        // (Its legs out, they reach for what's in reach even while it isn't
        // held up off it: cresting a thin wall, its belly's feelers on
        // either side of it.)
        let pace = self.tread(physics, me, f, self.fold > 0.0, (want, yaw), h);
        // Which way up it means to be: as what it's on; walking into
        // something steep, coming round onto it as it nears it; over an
        // edge, round it as far as its middle's past it.
        let mut aim = ground;
        // And how far it tilts its front up or down after where its driver
        // looks (as far as its legs are out).
        let mut tip = if driven { (c.pitch * TILT.0).clamp(-TILT.1, TILT.1) * self.fold } else { 0.0 };
        if held && want.length() > 0.1 {
            let way = want.normalize();
            let local = rot.inverse() * way;
            let half = s.boxes[0].half;
            let extent = local.x.abs() * half.x + local.z.abs() * half.z;
            let centre = pos + up * middle;
            let ahead = CLIMB_AHEAD.0 + CLIMB_AHEAD.1 * (f.vel - moving).dot(way).max(0.0);
            let steep = physics.cast(centre, way, extent + ahead, me).filter(|(_, n, _)| n.dot(way) < -0.5 && n.dot(ground) < 0.8);
            if let Some((t, n, _)) = steep {
                aim = turned_toward(aim, n, (1.0 - (t - extent) / ahead).clamp(0.0, 1.0));
            } else {
                let front = centre + way * extent;
                if physics.cast(front, -up, reach, me).is_none() {
                    let below = front - up * (middle + self.height + 0.3);
                    if let Some((t, n, _)) = physics.cast(below, -way, extent * 2.0, me).filter(|(_, n, _)| n.dot(way) > 0.3) {
                        aim = turned_toward(aim, n, (t / extent).clamp(0.0, 1.0));
                    }
                }
            }
            // (Walking at something steep, it's straightened up by the time
            // it starts to come round onto it, and stays so till it's round.)
            let further = ahead * (1.0 + UPRIGHT.0);
            if let Some((t, ..)) = physics.cast(centre, way, extent + further, me).filter(|(_, n, _)| n.dot(way) < -0.5 && n.dot(ground) < 0.8) {
                tip *= ((t - extent - ahead) / (further - ahead)).clamp(0.0, 1.0);
            }
        }
        // (Coming round onto something, or round an edge, it turns over more
        // than it walks: its feet don't hold it back, stepping as they can.)
        let round = (2.0 * up.angle_between(aim) / UPRIGHT.1 - 1.0).clamp(0.0, 1.0);
        let pace = if held { pace.max(round) } else { pace };
        if held {
            tip *= 1.0 - round;
        }
        let was = self.pitch;
        self.pitch += (tip - self.pitch) * (1.0 - (-TILT.2 * h).exp());
        if held {
            // Held up off it as high as it's asked (its weight off it, however
            // it lies), walking along it.
            let rel = f.vel - moving;
            let (stiff, damp, most) = HOLD_UP;
            let lift = (stiff * stiff * (stand - self.height) - 2.0 * damp * stiff * rel.dot(up)).clamp(-most, most);
            let push = up * lift - f.gravity;
            f.vel += push * h;
            // (Its feet planted, it can stop quicker than it gets going.)
            let flat = rel - up * rel.dot(up);
            let change = want * pace - flat;
            f.vel += change.clamp_length_max(STRIDE * h * if change.dot(flat) < 0.0 { 2.0 } else { 1.0 });
            for u in &under {
                if let Some(o) = u.3 {
                    others.push((o, -push * (s.mass() * h / felt as f32), u.0));
                }
            }
        } else if self.grounded {
            // Lying on its belly: held where it lies, as a parked car is,
            // soon still.
            let flat = f.vel - moving - up * (f.vel - moving).dot(up);
            f.vel -= flat.clamp_length_max(HOLD * f.gravity.length() * h);
            f.ang *= (-4.0 * h).exp();
        }
        // Its up round to what it's on (in the air, upright), turning to
        // face where its driver looks, while its legs are out.
        if self.fold > 0.0 {
            let (axis, angle) = Quat::from_rotation_arc(up, if held { aim } else { f.pull.up }).to_axis_angle();
            let tilt = (axis * angle * if held { SETTLE.0 } else { SETTLE.2 }).clamp_length_max(SETTLE.1);
            // (Turned as it tilts, exactly: not eased in with the rest, as its
            // frame would then not be as it stands meanwhile.)
            let tilting = (self.pitch - was) / h;
            let ang = f.ang - right * self.tilting;
            f.ang = ang.lerp(tilt + up * yaw * pace, 1.0 - (-15.0 * h).exp()) + right * tilting;
            self.tilting = tilting;
        } else {
            self.tilting = 0.0;
        }
        // (Its motors, for the sound of them: busier walking and turning.)
        let busy = (want.length() / WALK.0).min(1.5) * 0.5 + (c.turn.abs() * 0.4).min(0.3) + c.lift.abs() * 0.15;
        self.rev_to(0.12 + busy, driven, h);
    }

    /// The arthropod's feet, for a step of `h`. Its legs out (`standing`),
    /// each stays planted where it is until it's too far from where it
    /// would stand ([`foothold`]: out under where it rests, a little ahead
    /// the way it's going; the further down its legs must reach, the nearer
    /// in, and the shorter and quicker its steps), or its hip would take it
    /// out of its leg's reach within a step's time; then it steps there,
    /// lifted on the way, three at a time (the front and back on one side
    /// and the middle on the other, together) by turns, or before its hip
    /// takes it beyond what its joints let it reach ([`bend`]); a foot
    /// standing on nothing, or already out of its leg's reach (or about to
    /// be, as its joints let it), at once. With nothing under where it
    /// rests that its joints let it reach, it swings round for something to
    /// stand on ([`swing`]); with nothing there either, a step goes on to
    /// where it was going, a foot planted in reach keeps its hold, and any
    /// other hangs towards what's under it. Folded, they go to how they
    /// rest (hanging, or drawn in against it). How much of what's asked of
    /// it (its walking, and its turning: `asked`) it can do for them: as
    /// much as keeps each foot that's waiting to step in its leg's reach
    /// till it can.
    fn tread(&mut self, physics: &Physics, me: RigidBodyHandle, f: &Motion, standing: bool, asked: (Vec3, f32), h: f32) -> f32 {
        // (Where it would stand, as it would untilted; its hips as they are.)
        let (pos, rot) = self.untilt(f.pos, f.rot);
        let up = rot * Vec3::Y;
        let (middle, height, stance) = (self.spec().boxes[0].at.y, self.height, self.stance);
        let unfolded = self.fold * self.fold * (3.0 - 2.0 * self.fold);
        let going = f.vel - up * f.vel.dot(up);
        let time = GAIT.1 / (1.0 + going.length() / 4.0);
        let reach = THIGH + SHIN - LEG_SPARE.0;
        let hip = |k: usize| f.pos + f.rot * leg(k).0;
        // How the hip of leg `k`'s asked to go: with its walking and its
        // turning about its middle.
        let (want, yaw) = asked;
        let moving = |k: usize| want + (up * yaw).cross(hip(k) - f.com);
        let rest = |k: usize| {
            let (_, stand, folded) = leg(k);
            folded.lerp(stand, unfolded)
        };
        // (Whether leg `k`'s joints let it reach `foot`, as its body's turned;
        // and whether they will once it's gone on as it's going for `t`.)
        let joints = |k: usize, foot: Vec3| bend(hip(k), foot, f.rot * coxa(k), f.rot * Vec3::Y).is_some();
        let later = |k: usize, foot: Vec3, t: f32| {
            let turn = Quat::from_scaled_axis(f.ang * t);
            let hip = f.com + f.vel * t + turn * (hip(k) - f.com);
            bend(hip, foot, turn * f.rot * coxa(k), turn * f.rot * Vec3::Y).is_some()
        };
        let hang = |k: usize| pos + rot * Vec3::new(rest(k).x, -stance * unfolded, rest(k).y);
        // What each foot would stand on: what's under where it rests; or,
        // with nothing there in its leg's reach (over an edge, round a
        // corner), the first thing it meets swung on down from there and in
        // under it ([`swing`]), set down just there. Where on it, and which
        // way it faces; else where it hangs towards. Its steps are as long
        // as its most stretched leg's (the further down a leg reaches, the
        // less room it has round under its hip: [`leeway`]), and quicker
        // the shorter they are.
        let mut ground: [Option<(Vec3, Vec3, bool)>; 6] = [None; 6];
        let mut toward: [Vec3; 6] = std::array::from_fn(hang);
        let mut stride = 1.0f32;
        for k in (0..6).filter(|_| standing) {
            let from = pos + rot * Vec3::new(rest(k).x, middle, rest(k).y);
            let below = physics.cast(from, -up, middle + height + REACH + 0.5, me).map(|(t, n, _)| (from - up * t, n));
            ground[k] = match below.filter(|(p, n)| (hip(k) - *p).dot(*n).abs() < SET_DOWN) {
                Some((p, n)) => Some((p, n, false)),
                None => swing(physics, me, hip(k), hang(k), up, (f.rot * coxa(k), f.rot * Vec3::Y)).map(|(p, n)| (p, n, true)),
            };
            if let Some((p, n, _)) = ground[k] {
                stride = stride.min(leeway((hip(k) - p).dot(n)).1);
            } else if let Some((p, _)) = below {
                toward[k] = p;
            }
        }
        let time = time * (SHORTEN.1 + (1.0 - SHORTEN.1) * stride);
        // (Ahead the way its hip's going, turning too.)
        let lead = |k: usize| {
            let u = f.point_vel(hip(k));
            (u - up * u.dot(up)) * (time * GAIT.3)
        };
        let ease = 1.0 - (-GAIT.4 * h).exp();
        let mut due = [false; 6];
        for k in 0..6 {
            let foot = &mut self.feet[k];
            // (Somewhere else altogether: put there by hand, say.)
            if foot.at.distance(hip(k)) > 2.0 * (THIGH + SHIN) {
                *foot = Foot { at: hang(k), from: hang(k), to: hang(k), step: None, planted: false };
            }
            // (With nothing in reach now, a step on its way goes on to where it
            // was going, and a foot planted where its leg still reaches keeps
            // its hold; folded, or with nothing in reach at all, it hangs.)
            // (Where it's set down: as its joints let it reach there, with
            // room to turn; else wherever else it finds they do, as with
            // nothing under it.)
            let fits = |at: &Vec3| at.distance(hip(k)) <= SET_DOWN + 1e-4 && bent(hip(k), *at, f.rot * coxa(k), f.rot * Vec3::Y, SET_CONE).is_some();
            let at = |(p, n, swung): (Vec3, Vec3, bool)| match swung {
                true => Some(p),
                false => Some(foothold(hip(k), p, n, lead(k), stride))
                    .filter(fits)
                    .or_else(|| swing(physics, me, hip(k), hang(k), up, (f.rot * coxa(k), f.rot * Vec3::Y)).map(|(p, _)| p)),
            };
            let spot = match ground[k].and_then(at) {
                Some(spot) => spot,
                None if standing && foot.step.is_some() && foot.to.distance(hip(k)) <= reach && joints(k, foot.to) => foot.to,
                None => {
                    if !(standing && foot.planted && foot.step.is_none() && foot.at.distance(hip(k)) <= reach && joints(k, foot.at)) {
                        (foot.step, foot.planted) = (None, false);
                        foot.at = foot.at.lerp(toward[k], ease);
                    }
                    continue;
                }
            };
            foot.to = spot;
            match &mut foot.step {
                Some(t) => {
                    *t += h / time;
                    if *t >= 1.0 {
                        (foot.at, foot.step, foot.planted) = (spot, None, true);
                    } else {
                        let u = *t * *t * (3.0 - 2.0 * *t);
                        foot.at = foot.from.lerp(spot, u) + up * (GAIT.2 * (PI * *t).sin());
                    }
                }
                // (Not standing on anything, or out of its leg's reach already,
                // or as its joints let it by the end of this step, turned away
                // over an edge or round: it steps at once, out of turn.)
                None if !foot.planted || foot.at.distance(hip(k)) > reach || !later(k, foot.at, h) => {
                    (foot.from, foot.step) = (foot.at, Some(0.0));
                }
                None => {
                    // (As its hip's going now, or as it's asked to go: held
                    // back by the foot, it would otherwise wait on it.)
                    let u = f.point_vel(hip(k));
                    let short = |u: Vec3| u.length() > 1e-3 && room(foot.at, hip(k), u.normalize(), reach) < u.length() * (time + LEG_SPARE.2);
                    let bent = !later(k, foot.at, time + LEG_SPARE.2);
                    due[k] = foot.at.distance(spot) > GAIT.0 * stride || short(u - up * u.dot(up)) || short(moving(k)) || bent;
                }
            }
        }
        // Three at a time, by turns: once one is due to step and the other
        // three are down, its three step together.
        let stepping = [0, 1].map(|g| (0..6).any(|k| tripod(k) == g && self.feet[k].step.is_some()));
        if let Some(g) = (0..6).find(|k| due[*k]).map(tripod).filter(|g| !stepping[1 - g]) {
            for (_, foot) in self.feet.iter_mut().enumerate().filter(|(k, f)| tripod(*k) == g && ground[*k].is_some() && f.step.is_none()) {
                (foot.from, foot.step) = (foot.at, Some(0.0));
            }
        }
        // As fast as lets each foot that's planted and waiting for the other
        // three to land stay in reach until they have (and a moment more).
        let wait = |g: usize| (0..6).filter(|j| tripod(*j) == g).filter_map(|j| self.feet[j].step).map(|t| (1.0 - t) * time).fold(0.0, f32::max);
        let mut pace = 1.0f32;
        for k in (0..6).filter(|k| standing && self.feet[*k].planted && self.feet[*k].step.is_none()) {
            let u = moving(k);
            if u.length() > 1e-3 {
                let room = room(self.feet[k].at, hip(k), u.normalize(), reach);
                pace = pace.min(room / (u.length() * (wait(1 - tripod(k)) + LEG_SPARE.2)));
            }
        }
        pace.clamp(0.0, 1.0)
    }

    /// Who it's running into (of `bodies`, which move as they say, by
    /// index), how hard they're hit and which way they're thrown: as a prop
    /// would hit them ([`crate::gravity::blow`]), going fast into them. And
    /// those in the way of the helicopter's rotor while it spins.
    pub fn strikes(&self, bodies: &[(Hitbox, Vec3)]) -> Vec<(usize, f32, Vec3)> {
        let mut hits = Vec::new();
        let mass = self.spec().mass();
        let boxes: Vec<Obb> = self.boxes().collect();
        if boxes.iter().any(|b| b.vel.length() >= CRUSH) {
            for (k, (h, vel)) in bodies.iter().enumerate() {
                let near = boxes.iter().map(|b| (closest_segment_box(h.a, h.b, b), b)).min_by(|(x, _), (y, _)| {
                    x.0.distance_squared(x.1).total_cmp(&y.0.distance_squared(y.1))
                });
                let Some(((_, on_box), b)) = near.filter(|((p, q), _)| p.distance(*q) < h.r + 0.1) else { continue };
                let mid = (h.a + h.b) * 0.5;
                let towards = (mid - b.pos).normalize_or(self.up());
                let moving = b.point_velocity(on_box);
                let closing = (moving - *vel).dot(towards);
                let damage = blow(closing, mass);
                if damage <= 0.0 {
                    continue;
                }
                // (Thrown away from it across the ground, and up.)
                let away = self.frame.flat(mid - self.pos);
                let dir = moving.normalize_or(towards);
                let throw = (dir + away.normalize_or_zero() * 0.5).normalize_or(dir) * closing * 0.8 + self.up() * (2.0 + closing * 0.2);
                hits.push((k, damage, throw));
            }
        }
        if self.kind == Kind::Helicopter && self.rotor > 0.5 {
            let hub = self.pos + self.rot * HUB;
            let up = self.rot * Vec3::Y;
            for (k, (h, _)) in bodies.iter().enumerate() {
                // The nearest of its body to the rotor's disc.
                let (a, b) = ((h.a - hub).dot(up), (h.b - hub).dot(up));
                let t = if (a - b).abs() > 1e-4 { (a / (a - b)).clamp(0.0, 1.0) } else { 0.5 };
                let at = h.a.lerp(h.b, t) - hub;
                let out = at - up * at.dot(up);
                if at.dot(up).abs() < h.r + 0.25 && out.length() < ROTOR + h.r && !hits.iter().any(|(j, ..)| *j == k) {
                    hits.push((k, 45.0 * self.rotor, out.normalize_or(Vec3::X) * 7.0 + self.up() * 3.0));
                }
            }
        }
        hits
    }

    /// Where someone getting out of seat `k` stands (the middle of their
    /// body): beside its own door (the driver's, the left one, or the
    /// motorcycle's, on its left), the other side, behind, ahead, or on
    /// top; None if there's no room anywhere.
    pub fn way_out(&self, world: &mut CollisionWorld, k: usize) -> Option<Vec3> {
        let s = self.spec();
        let half = s.boxes.iter().fold(Vec3::ZERO, |m, b| m.max(b.reach()));
        let along = half.z + RADIUS + 0.3;
        // (By a door: where they'd stand to open it, out by its doorway.)
        let own = self.kind.seats()[k].side();
        if let Some(by) = [own, -own].into_iter().find_map(|side| self.by_door(world, side, k)) {
            return Some(by);
        }
        let ends = [along, -along].map(|z| self.stand_by(world, 0.0, z));
        let top = self.pos + self.up() * (half.y * 2.0 + HALF + RADIUS + 0.05);
        ends.into_iter().chain([top]).find(|p| self.room_at(world, *p, k))
    }

    /// Where someone stands by the door on `side` for seat `k` (the middle
    /// of their body), to open it or having got out of it, if there's room:
    /// on the ground there, or a little further out from the vehicle if it
    /// leans out over that (on a slope: its boxes are solid to them). Not
    /// nearer it, nor along it: the door's swing wouldn't be clear of them.
    fn by_door(&self, world: &mut CollisionWorld, side: f32, k: usize) -> Option<Vec3> {
        let by = self.kind.doorway(self.kind.seats()[k].row).by;
        let spot = self.stand_by(world, by.0 * side, by.1);
        let mut out = spot;
        depenetrate_along(world, &mut Vec::new(), &mut out, self.up(), HALF, RADIUS, &mut Vec::new());
        let moved = self.heading().inverse() * (out - spot);
        let spot = if moved.length() < 0.02 { spot } else { out };
        (moved.length() < STAND_OUT && moved.x * side > -0.02 && moved.z.abs() < 0.05 && self.room_at(world, spot, k)).then_some(spot)
    }

    /// Where someone stands `x` to its right and `z` behind its middle (the
    /// middle of their body, just clear of the ground): on the ground as
    /// it is there, if that's within a step ([`STAND_STEP`]) of where the
    /// vehicle's on it; else level with that.
    fn stand_by(&self, world: &mut CollisionWorld, x: f32, z: f32) -> Vec3 {
        // (Heights along its up: in its frame's axes, the world's in a
        // level world.)
        let f = self.frame;
        let over = self.pos + self.heading() * Vec3::new(x, 0.0, z);
        let (top, reach) = (over + f.up() * STAND_STEP, 2.0 * STAND_STEP);
        let (o, t) = (f.local(over), f.local(top));
        let ground = world.ray(top, top - f.up() * reach).map_or(o.y, |h| t.y - h.t * reach);
        f.out(Vec3::new(o.x, ground + HALF + RADIUS + 0.05, o.z))
    }

    /// Which of its sides `pos` (the middle of a body) is by, if either
    /// (-1 left, 1 right): out beyond it, and not past its ends (in front
    /// of its nose or behind its tail). It's got into, and out of, by its
    /// sides: from there the way to its door goes round nothing of it.
    pub fn beside(&self, pos: Vec3) -> Option<f32> {
        let main = self.spec().boxes[0];
        let p = self.heading().inverse() * (pos - self.pos) - main.at;
        (p.x.abs() > main.half.x - 0.05 && p.z.abs() < main.half.z + 0.25).then(|| p.x.signum())
    }

    /// Which side someone at `pos` (the middle of a body) gets into it by,
    /// if any: the side they're beside ([`Vehicle::beside`]). Onto the
    /// motorcycle (no door, nothing round its seat) from anywhere near: from
    /// before its nose or behind its tail by the nearer side (going round to
    /// it), from over it straight down ([`Vehicle::over`]).
    pub fn way_in(&self, pos: Vec3) -> Option<f32> {
        if self.kind.doorway(0).door.is_some() {
            return self.beside(pos);
        }
        let p = self.heading().inverse() * (pos - self.pos);
        Some(self.beside(pos).unwrap_or(if p.x < 0.0 { -1.0 } else { 1.0 }))
    }

    /// Whether someone at `pos` (the middle of a body) stands over it, their
    /// feet about as high as its seat or higher: onto one with no door (the
    /// motorcycle) they get straight down from there.
    pub fn over(&self, pos: Vec3) -> bool {
        let feet = (self.rot.inverse() * (pos - self.pos)).y - HALF - RADIUS;
        self.kind.doorway(0).door.is_none() && feet > self.spec().hips.y - OVER
    }

    /// The corner someone at `from` (the middle of a body) goes round on
    /// their way to `spot` beside it (both in the world), if they're before
    /// its nose or behind its tail: out as far as the spot, a little past
    /// that end. None from beside it.
    fn corner(&self, from: Vec3, spot: Vec3) -> Option<Vec3> {
        if self.beside(from).is_some() {
            return None;
        }
        let main = self.spec().boxes[0];
        let turn = self.heading();
        let (f, s) = (turn.inverse() * (from - self.pos), turn.inverse() * (spot - self.pos));
        let end = main.at.z + if f.z < main.at.z { -1.0 } else { 1.0 } * (main.half.z + 0.3);
        Some(self.pos + turn * Vec3::new(s.x, s.y, end))
    }

    /// Where someone at `from` stands to get into seat `k` by the door on
    /// `side` (the middle of their body, both), if there's room to stand
    /// there and nothing between them and it (or between them and the
    /// corner they go round to it: [`Vehicle::corner`]).
    pub fn door_spot(&self, world: &mut CollisionWorld, side: f32, from: Vec3, k: usize) -> Option<Vec3> {
        self.by_door(world, side, k).filter(|spot| match self.corner(from, *spot) {
            Some(corner) => world.clear(from, corner) && world.clear(corner, *spot),
            None => world.clear(from, *spot),
        })
    }

    /// Whether it can be got into by every seat's doorway from either side,
    /// as what's round it in `world` stands (its own boxes not among the
    /// world's): room to stand by each ([`Vehicle::door_spot`]'s), and each
    /// door clear of everything as it opens (`swings`: its kind's,
    /// [`VehicleAssets::swings`]).
    pub fn doors_clear(&self, world: &mut CollisionWorld, swings: &[Solid], scratch: &mut Vec<u32>) -> bool {
        let stand = (0..self.kind.seats().len()).all(|k| [-1.0, 1.0].into_iter().all(|side| self.by_door(world, side, k).is_some()));
        stand
            && swings.iter().all(|s| {
                let (pos, rot) = (self.pos + self.rot * s.at, self.rot * s.turn);
                let door = Obb { pos, rot, half: s.half, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 1.0, form: Form::Cuboid };
                !physics::overlaps(world, &door, scratch)
            })
    }

    /// Its turn about the up only (its heading, upright in its frame): what
    /// spots beside it are placed by.
    pub fn heading(&self) -> Quat {
        let f = self.frame.0;
        f * Quat::from_rotation_y((f.inverse() * self.rot).to_euler(EulerRot::YXZ).0)
    }

    /// Which way it faces, as a yaw in its frame (as [`Player::heading`] is
    /// in the body's): the arthropod as it stands, its tilt aside.
    pub fn yaw(&self) -> f32 {
        self.yaw_in(self.frame)
    }

    /// The same, as a yaw in `frame` (a body's).
    pub fn yaw_in(&self, frame: Frame) -> f32 {
        frame.yaw(self.untilt(self.pos, self.rot).1 * Vec3::NEG_Z)
    }

    /// Where the arthropod would be and how it would be turned (`pos` and
    /// `rot` its body's) untilted, about its middle (of its weight, as it
    /// turns), from how it's tilted after where its driver looks
    /// ([`Vehicle::pitch`]): what it stands, walks and turns in, and holds
    /// its driver's view in.
    pub fn untilt(&self, pos: Vec3, rot: Quat) -> (Vec3, Quat) {
        let middle = self.spec().com;
        let level = rot * Quat::from_rotation_x(-self.pitch);
        (pos + rot * middle - level * middle, level)
    }

    /// Whether someone could stand at `p` (the middle of their body) having
    /// got out of seat `k`, or to get into it: nothing in the way there, nor
    /// between there and the seat: no wall, and nothing else solid but the
    /// vehicle itself (its own boxes are among the world's, unless it's the
    /// one driven: as far in as those, then).
    pub fn room_at(&self, world: &mut CollisionWorld, p: Vec3, k: usize) -> bool {
        let mut q = p;
        depenetrate_along(world, &mut Vec::new(), &mut q, self.up(), HALF, RADIUS, &mut Vec::new());
        let eye = self.seat_at(k).eye;
        let own = self.boxes().filter_map(|b| ray_box(&b, p, eye - p)).map(|(t, _)| t).fold(1.0, f32::min);
        q.distance(p) < 0.02 && world.raycast_static(eye, p).is_none() && world.clear(p, p + (eye - p) * (own - 0.02).max(0.0))
    }

    /// What a creature driving it asks of it, for `dt`, to go as `goal`
    /// says (none: to stop; the helicopter, to come down and land), keeping
    /// clear of those at `clear` (where, and how far round they reach), as
    /// `a` has its driving gone so far. On wheels: its nose brought round
    /// towards it, going no faster than lets it stop short of it (on past
    /// a point on the way; running someone down, at where they'll be, as
    /// fast as it dares), take the turn, stop short of a wall ahead or one
    /// of those it keeps clear of, steering away from that wall (to the
    /// clearer side) and round them, and stopping short of a drop; getting
    /// nowhere, or going round and round near it, it backs up a moment and
    /// tries again, and, getting no nearer for all that (or gone by someone
    /// it's running down so many times), it gives up
    /// ([`Autopilot::beaten`]). The helicopter waits on its skids for its
    /// rotor to come up to speed, climbs to fly over the ground (higher over
    /// what's ahead), turns to it and flies there, and comes down near it.
    /// The arthropod turns to face it and walks there, stopping short of it
    /// (still turning to face it). Where up isn't the same everywhere, it
    /// goes over the ground as it curves (round a ball, the ground falling
    /// away ahead is no drop), by how far it is over the ground
    /// ([`Vehicle::apart`]); to somewhere on another of the world's masses
    /// (another planetoid), a car gives up, the arthropod stands facing it,
    /// and the helicopter flies straight at it, up or down as it is, till
    /// it's over it.
    pub fn autopilot(&self, world: &mut CollisionWorld, goal: Option<Goal>, clear: &[(Vec3, f32)], a: &mut Autopilot, dt: f32) -> Controls {
        let mut c = Controls::default();
        match self.kind {
            Kind::Helicopter => self.fly_to(world, goal, &mut c),
            Kind::Arthropod => self.walk_to(&world.pull, goal, clear, a, &mut c, dt),
            _ => self.drive_to(world, goal, clear, a, &mut c, dt),
        }
        c
    }

    /// How far `to` is from it over the ground (m), and whether it's on (or
    /// over) the same of `field`'s masses as it is: from where it'd stand on
    /// the smooth ground under it to where it would under `to` (round a
    /// ball, straight through it). In a level world, how far across it is,
    /// up and down aside.
    pub fn apart(&self, field: &Field, to: Vec3) -> (f32, bool) {
        if field.level() {
            return ((to - self.pos).xz().length(), true);
        }
        let (here, there) = (field.at(self.pos), field.at(to));
        let under = |p: Vec3, pull: Pull| p - pull.up * pull.height;
        (under(self.pos, here).distance(under(to, there)), here.mass == there.mass)
    }

    /// Whether, as `a` has it, getting no nearer to `dist` away it should
    /// back up and try again (`stuck`: trying to go and going nowhere;
    /// `circling`: trying to go, near it but not there): if so it counts a
    /// try, and too many give up.
    fn retry(a: &mut Autopilot, dist: f32, stuck: bool, circling: bool, dt: f32) -> bool {
        if a.nearest.is_none_or(|n| dist < n - 2.0) {
            (a.nearest, a.tries, a.since) = (Some(dist), 0, 0.0);
        }
        a.stuck = if stuck { a.stuck + dt } else { (a.stuck - dt).max(0.0) };
        a.since = if circling && dist < STUCK.3 { a.since + dt } else { 0.0 };
        if a.stuck < STUCK.0 && a.since < STUCK.2 {
            return false;
        }
        (a.stuck, a.since, a.tries) = (0.0, 0.0, a.tries + 1);
        a.beaten |= a.tries > TRIES;
        true
    }

    /// Of those at `clear` (where, and how far round they reach), the
    /// nearest in its way ahead of `nose` within `feel` (along `fwd`, as wide
    /// as it is either side, `half`, not much above or below it: `up` its
    /// up, `field` the world's pull, over ground that curves), and which way
    /// to steer round them all (left below 0), the nearer the harder.
    fn in_the_way(field: &Field, clear: &[(Vec3, f32)], (nose, fwd, up): (Vec3, Vec3, Vec3), half: f32, feel: f32) -> (f32, f32) {
        let right = fwd.cross(up);
        let (mut near, mut dodge) = (feel, 0.0);
        for &(p, r) in clear {
            let rel = p - nose;
            let (along, across) = (rel.dot(fwd), rel.dot(right));
            let rise = if field.level() { rel.y } else { field.height(p) - field.height(nose) };
            if along > -1.0 && along < feel && across.abs() < half + r + 0.6 && rise.abs() < 3.0 {
                near = near.min(along.max(0.0));
                dodge += if across > 0.0 { -1.0 } else { 1.0 } * (1.0 - along.max(0.0) / feel);
            }
        }
        (near, dodge)
    }

    /// On wheels ([`Vehicle::autopilot`]).
    fn drive_to(&self, world: &mut CollisionWorld, goal: Option<Goal>, clear: &[(Vec3, f32)], a: &mut Autopilot, c: &mut Controls, dt: f32) {
        let speed = self.speed();
        // Stopping: braking (backing up, the other way), then held.
        let Some(goal) = goal else {
            match speed {
                s if s > 0.5 => c.throttle = -1.0,
                s if s < -0.5 => c.throttle = 1.0,
                _ => c.handbrake = true,
            }
            (a.stuck, a.backing) = (0.0, 0.0);
            return;
        };
        let s = self.spec();
        // Running someone down: at where they'll be by the time it gets
        // there; on them (or past them, near), it runs on straight till
        // it's well clear, then comes round for another go; gone by them so
        // many times, it gives up.
        let ram = goal.how == Approach::Ram;
        let f = self.frame;
        let to = match ram {
            true => {
                let near = self.apart(&world.pull, goal.at).0;
                let behind = wrap(f.yaw(goal.at - self.pos) - self.yaw()).abs() > FRAC_PI_2;
                if near < RAM_BY.0 || (near < RAM_BY.0 * 2.0 && behind) {
                    a.close = true;
                } else if a.close && near > RAM_BY.1 {
                    a.close = false;
                    a.passes += 1;
                    a.beaten |= a.passes >= RAM_GOES;
                }
                match a.close {
                    true => self.pos + self.heading() * Vec3::NEG_Z * RAM_BY.1 * 2.0,
                    false => goal.at + goal.vel * (near / speed.abs().max(4.0)).min(1.5),
                }
            }
            false => goal.at,
        };
        let short = match goal.how {
            Approach::Stop(short) => short,
            _ => 0.0,
        };
        let d = to - self.pos;
        let (dist, same) = self.apart(&world.pull, to);
        let want = f.yaw(d);
        // (Somewhere on another planetoid: no way there on wheels.)
        if !same {
            (c.throttle, c.handbrake, a.beaten) = (0.0, speed.abs() < 0.5, true);
            return;
        }
        // Backing out of where it got stuck: its nose coming round to the
        // way it's going round what's in its way (else towards where it's
        // going).
        if a.backing > 0.0 {
            a.backing -= dt;
            c.throttle = -1.0;
            c.steer = if a.round != 0.0 { a.round } else { self.steer_toward(want) };
            return;
        }
        let main = s.boxes[0];
        let heading = self.heading();
        let (fwd, up) = (heading * Vec3::NEG_Z, f.up());
        // Feeling from its nose for walls (not the ground rising): ahead, a
        // little either way, and towards where it's going; and under where
        // it'll be for the ground (over ground that curves, round its curve).
        let feel = FEEL.0 + FEEL.1 * speed.max(0.0);
        // (The skateboard's lower and higher besides: [`Kind::feelers`].)
        let nose_at = |high: f32| self.pos + heading * Vec3::new(0.0, high, main.at.z - main.half.z - 0.15);
        let nose = nose_at(0.8);
        let mut wall = |dir: Vec3| {
            let mut feel_at = |nose: Vec3| world.ray(nose, nose + dir * feel).filter(|h| f.rise(h.normal).abs() < 0.6).map_or(feel, |h| h.t * feel);
            self.kind.feelers().iter().map(|&high| feel_at(nose_at(high))).fold(feel, f32::min)
        };
        let turned = |dir: Vec3, turn: f32| Quat::from_axis_angle(up, turn) * dir;
        let (left, ahead, right) = (wall(turned(fwd, 0.4)), wall(fwd), wall(turned(fwd, -0.4)));
        let there = f.flat(d).normalize_or(fwd);
        // Something in the way there: round it, to whichever side's clearer,
        // that side kept to until the way there's clear again.
        if wall(there) >= feel.min(dist - 1.0) {
            a.round = 0.0;
        } else if a.round == 0.0 {
            a.round = if wall(turned(there, 0.8)) >= wall(turned(there, -0.8)) { 1.0 } else { -1.0 };
        }
        let (over, above) = along_ground(&world.pull, nose + up * 0.5, nose + fwd * (2.0 + 0.5 * speed.max(0.0)) + up * 0.5);
        let ground = world.raycast_static(over, over - above * (1.3 + DROP)).is_some();
        // Those it keeps clear of, in its way.
        let (them, dodge) = Self::in_the_way(&world.pull, clear, (nose, fwd, up), main.half.x, feel);
        // How fast: no faster than lets it stop short of where it's going
        // (if it stops there), round the turn it's taking, and short of a
        // wall or those in its way; not over a drop.
        let want = want + a.round * 1.2;
        let off = wrap(want - self.yaw());
        let top = if ram { (s.top * CRUISE).min(RAM) } else { s.top * CRUISE };
        let arrive = if matches!(goal.how, Approach::Stop(_)) { (2.0 * ARRIVE.1 * (dist - short).max(0.0)).sqrt() } else { top };
        let round = (top * (1.0 - off.abs() / PI).powi(2)).max(4.0);
        let room = (2.0 * ARRIVE.2 * (ahead.min(them) - 2.0).max(0.0)).sqrt();
        let go = if ground { top.min(arrive).min(round).min(if them < ahead { room } else { room.max(1.5) }) } else { 0.0 };
        // Steering towards it (or round what's in the way), away from a wall
        // ahead (the way it's going round, or to the clearer side), and round
        // those in its way.
        let mut steer = self.steer_toward(want);
        if ahead < feel {
            let away = if a.round != 0.0 { -a.round } else if left > right { -1.0 } else { 1.0 };
            steer += away * 2.0 * (1.0 - ahead / feel);
        }
        c.steer = (steer + 1.5 * dodge).clamp(-1.0, 1.0);
        // (Only forward: slowing, it brakes no further than to a stop.)
        let push = (go - speed) * 0.5;
        c.throttle = if speed > 0.5 { push.clamp(-1.0, 1.0) } else { push.clamp(0.0, 1.0) };
        if go < 0.3 && speed.abs() < 0.5 {
            (c.throttle, c.handbrake) = (0.0, true);
        }
        let blocked = (go > 1.0 && speed.abs() < 0.6) || (!ground && dist > short && speed.abs() < 0.5);
        // (Running someone down, it goes round and round them on purpose.)
        let circling = go > 1.0 && !ram && dist > short + 2.0;
        if Self::retry(a, dist, blocked, circling, dt) {
            a.backing = STUCK.1;
        }
    }

    /// The helicopter ([`Vehicle::autopilot`]).
    fn fly_to(&self, world: &mut CollisionWorld, goal: Option<Goal>, c: &mut Controls) {
        // How high it is over the ground (or what's under it).
        let f = self.frame;
        let up = f.up();
        let below = self.pos + up * 0.1;
        let high = world.raycast_static(below, below - up * 300.0).map_or(300.0, |(t, _)| t * 300.0);
        // Coming down: fast high up, gently near the ground, then sat there.
        let land = |c: &mut Controls| c.lift = if self.grounded { 0.0 } else { -(0.3 + high / 15.0).min(1.0) };
        let Some(goal) = goal else { return land(c) };
        // (Waiting on its skids for its rotor.)
        if self.rotor < 0.9 {
            return;
        }
        let d = goal.at - self.pos;
        let (dist, same) = self.apart(&world.pull, goal.at);
        let want = f.yaw(d);
        c.steer = self.steer_toward(want);
        let off = wrap(want - self.yaw());
        // Somewhere on another planetoid: straight at it, climbing or
        // sinking as it is from here (clear of the ground), till that's what
        // it's over.
        if !same {
            let rise = (f.rise(d) / 10.0).clamp(-1.0, 1.0);
            c.lift = if high < CRUISE_HIGH.0 * 0.5 { 1.0 } else { (rise - f.rise(self.vel) * 0.1).clamp(-1.0, 1.0) };
            c.throttle = if high > 4.0 { (f.flat(d).length() / 40.0).clamp(0.25, 1.0) * off.cos().max(0.0) } else { 0.0 };
            return;
        }
        // Near: slowing (flying back against how fast it's closing), coming
        // down; from far enough off to stop short of it, not on it (on past
        // a point on the way).
        let closing = self.vel.dot(f.flat(d).normalize_or_zero());
        if goal.how != Approach::Pass && dist < ARRIVE.0 * 2.0 + closing.max(0.0) * 1.5 {
            c.throttle = (-0.2 * closing).clamp(-1.0, 0.0);
            return land(c);
        }
        // Over the ground, higher over anything ahead.
        let fwd = self.heading() * Vec3::NEG_Z;
        let from = self.pos + up * 1.0;
        let ahead = world.raycast_static(from, from + fwd * 30.0).is_some() || world.raycast_static(from, from + (fwd - up * 0.3) * 30.0).is_some();
        let aim = CRUISE_HIGH.0 + if ahead { CRUISE_HIGH.1 } else { 0.0 };
        c.lift = ((aim - high) * 0.3 - f.rise(self.vel) * 0.3).clamp(-1.0, 1.0);
        c.throttle = if high > 4.0 && !ahead { (dist / 40.0).clamp(0.25, 1.0) * off.cos().max(0.0) } else { 0.0 };
    }

    /// The arthropod ([`Vehicle::autopilot`]).
    fn walk_to(&self, field: &Field, goal: Option<Goal>, clear: &[(Vec3, f32)], a: &mut Autopilot, c: &mut Controls, dt: f32) {
        let Some(goal) = goal else { return };
        let d = goal.at - self.pos;
        let (dist, same) = self.apart(field, goal.at);
        let short = match goal.how {
            Approach::Stop(short) => short,
            _ => 0.0,
        };
        c.turn = wrap(self.frame.yaw(d) - self.facing);
        // (Somewhere on another planetoid: it stands, facing it.)
        let go = if same { ((dist - short) / 4.0).clamp(0.0, 1.0) } else { 0.0 };
        // (Stood still for those in its way.)
        let fwd = self.heading() * Vec3::NEG_Z;
        let (nose, half) = (self.pos + fwd * self.spec().boxes[0].half.z, self.spec().boxes[0].half.x);
        let (them, _) = Self::in_the_way(field, clear, (nose, fwd, self.up()), half, 3.0);
        c.throttle = if them < 3.0 { 0.0 } else { go * (1.0 - c.turn.abs() / 0.8).clamp(0.0, 1.0) };
        // Getting nowhere: back a moment.
        if a.backing > 0.0 {
            a.backing -= dt;
            c.throttle = -1.0;
            return;
        }
        let blocked = c.throttle > 0.5 && self.vel.length() < 0.3 && self.fold >= 1.0;
        if Self::retry(a, dist, blocked, go > 0.5 && dist > short + 2.0, dt) {
            a.backing = STUCK.1;
        }
    }
}

/// Spots to park `kinds` near `start` (a point on the ground), facing along
/// `facing`: on flat ground about level with it, every wheel on it, the
/// bodies clear of the world and each other (and the helicopter's rotor
/// clear overhead), each one far enough from the others and the world to be
/// got into by every door (`swings`: [`VehicleAssets::swings`]), as near as
/// there's room for. Failing that, over flat ground anywhere near, dropped
/// onto it from as little above it as clears what's there (up to
/// [`LIFT`]); and failing that, the same with no room kept by the doors.
/// Where up isn't the same everywhere, each spot's so far from the start
/// over the ground as it curves (round a ball, round it), each upright
/// there, facing as the start's frame carried there has `facing`.
/// How far apart vehicles are parked, at the least, as seen from above
/// (m).
const PARK_GAP: f32 = 0.3;

/// Whether `a` and `b` come within `gap` of each other as seen from above
/// (along the way up between them): their boxes' footprints, however high
/// each is. (Not if they're further apart than they reach: one round the
/// far side of a ball from the other.)
fn crowded(a: &Vehicle, b: &Vehicle, gap: f32) -> bool {
    let reach = |v: &Vehicle| v.boxes().map(|o| o.pos.distance(v.pos) + o.half.length()).fold(0.0, f32::max);
    if a.pos.distance(b.pos) > reach(a) + reach(b) + gap {
        return false;
    }
    let up = (a.up() + b.up()).normalize_or(a.up());
    let corners = |o: &Obb| -> [Vec3; 8] {
        std::array::from_fn(|k| o.pos + o.rot * (o.half * Vec3::new([-1.0, 1.0][k & 1], [-1.0, 1.0][(k >> 1) & 1], [-1.0, 1.0][(k >> 2) & 1])))
    };
    a.boxes().any(|p| {
        b.boxes().any(|q| {
            let (cp, cq) = (corners(&p), corners(&q));
            let axes = [p.rot * Vec3::X, p.rot * Vec3::Z, q.rot * Vec3::X, q.rot * Vec3::Z].map(|v| (v - up * v.dot(up)).try_normalize());
            axes.into_iter().flatten().all(|axis| {
                let span = |c: &[Vec3; 8]| c.iter().map(|x| x.dot(axis)).fold((f32::MAX, f32::MIN), |(lo, hi), d| (lo.min(d), hi.max(d)));
                let ((a0, a1), (b0, b1)) = (span(&cp), span(&cq));
                a0 < b1 + gap && b0 < a1 + gap
            })
        })
    })
}

pub fn parking(world: &mut CollisionWorld, start: Vec3, facing: Vec3, kinds: &[Kind], swings: &[Vec<Solid>]) -> Vec<(Kind, Vec3, Quat)> {
    let level = world.pull.level();
    let here = Frame::upright(world.pull.up(start));
    let yaw = here.yaw(facing);
    // (How high a point is, to be about level with the start: over the
    // ground the world pulls to, where that curves.)
    let high = |world: &CollisionWorld, p: Vec3| if level { p.y } else { world.pull.height(p) };
    let mut parked: Vec<Vehicle> = Vec::new();
    let mut scratch = Vec::new();
    let before = world.boxes().len();
    // The world's boxes as they were, and those of the vehicles parked (but
    // the one at `but`).
    let others = |world: &mut CollisionWorld, parked: &[Vehicle], but: Option<usize>| {
        world.boxes_mut().truncate(before);
        for (_, v) in parked.iter().enumerate().filter(|(k, _)| Some(*k) != but) {
            world.boxes_mut().extend(v.boxes());
        }
    };
    let lifts: Vec<f32> = (1..=(LIFT / LIFT_STEP).round() as usize).map(|k| k as f32 * LIFT_STEP).collect();
    for &kind in kinds {
        'search: for (doors, lifts) in [(true, &[0.0][..]), (true, &lifts), (false, &[0.0][..]), (false, &lifts)] {
            for radius in [6.0f32, 9.0, 12.0, 16.0, 20.0, 25.0, 32.0, 40.0] {
                for k in 0..16 {
                    // Beside the way ahead first, either side.
                    let a = yaw + PI * 0.5 * if k % 2 == 0 { 1.0 } else { -1.0 } + (k / 2) as f32 * TAU / 16.0;
                    let way = Vec3::new(-a.sin(), 0.0, -a.cos()) * radius;
                    // The ground itself (not what's been parked on it), and
                    // the frame there.
                    let found = match level {
                        true => {
                            let p = start + way;
                            world.raycast_static(p + Vec3::Y * 4.0, p - Vec3::Y * 8.0).map(|(t, normal)| (p + Vec3::Y * 4.0 - Vec3::Y * (12.0 * t), normal, Frame::LEVEL))
                        }
                        false => {
                            let (p, frame) = carried(&world.pull, start + here.up(), here, way);
                            let up = frame.up();
                            world.raycast_static(p + up * 4.0, p - up * 4.0).map(|(t, normal)| (p + up * 4.0 - up * (8.0 * t), normal, frame))
                        }
                    };
                    let Some((at, normal, frame)) = found else { continue };
                    let (up, rot) = (frame.up(), frame.turned(yaw));
                    if frame.rise(normal).abs() < 0.94 || (high(world, at) - high(world, start)).abs() > 3.0 {
                        continue;
                    }
                    let s = kind.spec();
                    let flat = s.wheels.iter().all(|&(x, z)| {
                        let w = at + rot * Vec3::new(x, 0.0, z);
                        world.raycast_static(w + up * 0.5, w - up * 0.5).is_some_and(|(t, _)| (t - 0.5).abs() < 0.25)
                    });
                    if !flat && lifts[0] == 0.0 {
                        continue;
                    }
                    for &lift in lifts {
                        let at = at + up * lift;
                        let mut v = Vehicle::new(kind, at, rot);
                        v.stand_in(&world.pull);
                        others(world, &parked, None);
                        // (Nor over or under one parked already: the
                        // skateboard's low enough to go under a motorcycle.)
                        let clear = v.boxes().all(|b| !physics::overlaps(world, &b, &mut scratch)) && !parked.iter().any(|o| crowded(&v, o, PARK_GAP));
                        let rotor = kind != Kind::Helicopter || {
                            let hub = at + up * 2.4;
                            (0..8).all(|k| world.clear(hub, hub + frame.out(Quat::from_rotation_y(k as f32 * TAU / 8.0) * Vec3::X) * (ROTOR + 0.5)))
                                && world.clear(hub, hub + up * 2.0)
                        };
                        if !(clear && rotor) {
                            continue;
                        }
                        // (Nor in the way of those parked already.)
                        parked.push(v);
                        let mut doors_clear = |k: usize| {
                            others(world, &parked, Some(k));
                            parked[k].doors_clear(world, &swings[parked[k].kind as usize], &mut scratch)
                        };
                        if !doors || (0..parked.len()).all(&mut doors_clear) {
                            break 'search;
                        }
                        parked.pop();
                    }
                }
            }
        }
    }
    world.boxes_mut().truncate(before);
    parked.iter().map(|v| (v.kind, v.pos, v.rot)).collect()
}

// ECS side

/// A vehicle in the world; its model's parts are children.
#[derive(Component)]
pub struct Ride {
    pub v: Vehicle,
    /// What it's asked to do this frame, and whether someone's driving it.
    pub controls: Controls,
    pub driven: bool,
    wheels: Vec<Entity>,
    /// The helicopter's rotors: main and tail; the main one's blades (on
    /// it, each turned about its hinge as it droops or rises).
    rotors: Option<(Entity, Entity)>,
    blades: Vec<Entity>,
    /// Its headlights (the helicopter's searchlight).
    lights: Vec<Entity>,
    /// Who it hit just now, not to be hit again at once.
    struck: Vec<(Who, f32)>,
    /// Until its sliding tyres next kick up dust.
    dust: f32,
    /// The gauges' needles: what each shows and where it points now.
    needles: Vec<(Entity, Dial, f32)>,
    /// How much more it can take, as a share of new (wrecked at 0); how
    /// long it's been a wreck, if it is; until it next puffs smoke (or
    /// flames).
    pub health: f32,
    pub wrecked: Option<f32>,
    fumes: f32,
    /// The last blow it took that came from somewhere (where, how hard),
    /// to throw a wreck's pieces by as it falls apart.
    blow: Option<(Vec3, f32)>,
    /// Its model's parts (as its kind's [`Look`]s, in order) and its
    /// wheels' rims, as they are; which paint it's in.
    pieces: Vec<Piece>,
    rims: Vec<Rim>,
    paint: usize,
    /// How it was going last frame (what's loose on it swings as that
    /// changes).
    was: Vec3,
    /// Its lights' switch (on: they're lit while someone's in it). Which
    /// way it's indicating (-1 left, 1 right; 0: it isn't), how far towards
    /// starting to the steering's been held over (-1 to 1) and how long
    /// it's been flashing (s).
    pub lamps: bool,
    pub signal: f32,
    aim: f32,
    blink: f32,
    /// How long the light in its roof stays on yet (s), and that light (if
    /// its model has the lamp).
    cabin: f32,
    glow: Option<Entity>,
    /// Until its exhaust next puffs (s).
    puff: f32,
    /// The arthropod's legs, as they go; the flash at each of its turrets'
    /// muzzles, and how long it shows yet (s); which turret fires next, and
    /// how long until it can (s).
    legs: Vec<Leg>,
    flashes: Vec<(Entity, f32)>,
    gun: usize,
    reload: f32,
    /// Which looks its model's parts are (its kind's, or the arthropod as
    /// it was first drawn: [`DRAWN_LOOKS`]).
    look: usize,
    /// The creatures in it (getting in, sat or getting out), each in a seat
    /// of its own: whoever's in the driver's drives it.
    pub crew: Vec<Crew>,
    /// The seat the player's in, if they're in it (as [`Driving`] has it,
    /// from the start of each frame's [`drive`]).
    pub player: Option<usize>,
    /// How whoever's in each seat (as [`Kind::seats`]) is thrown about in it.
    pub sways: Vec<Sway>,
}

/// A creature in a vehicle ([`crate::enemies::Brain::vehicle`]): who, and
/// in which seat ([`Kind::seats`]: 0 driving it); getting in or out, if it
/// is; letting the arthropod down onto its belly to get out; how it's
/// driving ([`Autopilot`]); where it's to be put out at once, if it is
/// (thrown out, or getting out off a wall); how its firing's going; and,
/// driving, how long it's waited for those on their way to ride with it.
#[derive(Clone, Copy, Debug)]
pub struct Crew {
    pub who: Entity,
    pub seat: usize,
    boarding: Option<Boarding>,
    kneeling: bool,
    pilot: Autopilot,
    out: Option<Vec3>,
    /// At the arthropod's guns: how long it fires them yet, in this burst
    /// (s; below 0, how long since it stopped).
    burst: f32,
    waited: f32,
}

impl Crew {
    fn new(who: Entity, seat: usize, boarding: Option<Boarding>) -> Crew {
        Crew { who, seat, boarding, kneeling: false, pilot: Autopilot::default(), out: None, burst: BURST.0, waited: 0.0 }
    }
}

/// How whoever's in a seat is thrown about in it ([`Sway`]): how far their
/// back goes over (radians) for each g they're pushed forward, back or
/// sideways, and forward (slumping) for each g more they're pressed down
/// into the seat; and how far they sink into it (m) for each g more.
const SWAY: (f32, f32) = (0.25, 0.08);
const SINK: f32 = 0.03;
/// How quickly the back and the hips come back (as springs: rad/s, about
/// twice a second and three and a half times), and how damped (1: they'd
/// settle without swinging past; less, they swing to and fro a little).
const SWAY_SPRING: (f32, f32) = (13.0, 0.4);
const SINK_SPRING: (f32, f32) = (22.0, 0.35);
/// The furthest the hips sink into the seat and lift off it (m).
const SINK_MOST: (f32, f32) = (0.06, 0.05);
/// The most a seat's speed is felt to change in a frame (m/s: a crash
/// harder than that, as that).
const JOLT: f32 = 30.0;

/// How whoever's in a seat of a vehicle is thrown about in it as it goes
/// ([`Ride::sways`], one for each seat, sat in or not; [`Seat::sway`]):
/// their back forward (below 0) or back, and over to the left (above 0)
/// or right, about the hips (radians); how far down they're pressed into
/// the seat (m); how fast each is going; and how fast the seat was going
/// last frame (none yet at first).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sway {
    pub over: Vec2,
    pub sink: f32,
    swing: Vec2,
    sinking: f32,
    was: Option<Vec3>,
}

impl Sway {
    /// Seat `k` of `v` gone on `dt`: what's felt there, in its frame
    /// (gravity, as the world pulls where it is, less how it's speeding up,
    /// slowing and turning; the arthropod's along its own down, on a wall
    /// too, as its view is) pushes
    /// the body over, and the seat and the body's own back push it back
    /// again, as springs: thrown forward as it slows, back into the seat as
    /// it speeds up, out of a turn; slumped and pressed down into the seat
    /// over a bump, lifted off it as it drops. Riding the motorcycle, they
    /// lean into a turn instead, as the pull has it (as far as the bike
    /// doesn't lean).
    fn feel(&mut self, v: &Vehicle, k: usize, dt: f32) {
        let Some(place) = v.kind.seats().get(k).filter(|_| dt > 0.0) else { return };
        let going = v.vel + v.ang.cross(v.rot * (place.hips - v.spec().com));
        let was = self.was.replace(going).unwrap_or(going);
        let speeding = (going - was).clamp_length_max(JOLT) / dt;
        let fall = if v.kind.walks() { v.rot * Vec3::NEG_Y * v.gravity.length() } else { v.gravity };
        let felt = v.shown().inverse() * (fall - speeding);
        // (Pressed down harder than by gravity alone, above 0; less, below.)
        let pressed = -felt.y / GRAVITY - 1.0;
        let bike = v.kind == Kind::Motorcycle;
        let side = if bike { (felt.x / (-felt.y).max(0.5 * GRAVITY)).atan() } else { -SWAY.0 * felt.x / GRAVITY };
        let want = Vec2::new(SWAY.0 * felt.z / GRAVITY - SWAY.1 * pressed.max(0.0), side);
        let most = v.kind.sways(k);
        let ((w, z), (ws, zs)) = (SWAY_SPRING, SINK_SPRING);
        // (In steps short enough for the stiffest spring, however long the
        // frame: stopped dead at the furthest each goes.)
        let dt = dt.min(0.05);
        let n = (dt * 240.0).ceil().max(1.0);
        let h = dt / n;
        for _ in 0..n as usize {
            self.swing += (w * w * (want - self.over) - 2.0 * z * w * self.swing) * h;
            self.over += self.swing * h;
            self.sinking += (ws * ws * (SINK * pressed - self.sink) - 2.0 * zs * ws * self.sinking) * h;
            self.sink += self.sinking * h;
            let stop = |at: &mut f32, going: &mut f32, low: f32, high: f32| {
                if *at < low || *at > high {
                    *at = at.clamp(low, high);
                    *going = 0.0;
                }
            };
            stop(&mut self.over.x, &mut self.swing.x, -most.0, most.1);
            stop(&mut self.over.y, &mut self.swing.y, -most.2, most.2);
            stop(&mut self.sink, &mut self.sinking, -SINK_MOST.1, SINK_MOST.0);
        }
    }

    /// `seat` with whoever's in it thrown about in it now (as far as
    /// they're sat down in it, getting in or out): the hips pressed down
    /// into it (their hands and feet left where they are), the back over,
    /// and the eyes going with the head ([`crate::models::thrown`]).
    pub fn on(&self, mut seat: Seat) -> Seat {
        let sat = seat.sitting.clamp(0.0, 1.0) * (1.0 - seat.stoop.clamp(0.0, 1.0));
        if sat <= 0.0 {
            return seat;
        }
        // (Turned round in it, the body's thrown over in its own frame as
        // the seat's thrown in the vehicle's.)
        let over = Quat::from_rotation_y(-seat.turned) * Vec3::new(self.over.x, 0.0, self.over.y);
        seat.sway = Vec2::new(over.x, over.z) * sat;
        let sink = self.sink * sat;
        let rot = seat.rot * Quat::from_rotation_y(seat.turned);
        seat.hips -= rot * Vec3::Y * sink;
        for r in &mut seat.reach {
            r.y += sink;
        }
        seat.eye += rot * (crate::models::thrown(seat.lean, seat.sway, seat.look) - Vec3::Y * sink);
        seat
    }
}

/// Where a creature driving means to go ([`Vehicle::autopilot`]): to `at`
/// (someone there going at `vel`, maybe), and how.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goal {
    pub at: Vec3,
    pub vel: Vec3,
    pub how: Approach,
}

/// How a creature driving goes where it's going: to stop so far short of it
/// (m); on past it (a point on the way there); or into it (someone to run
/// down: where they'll be by then, as fast as it dares, and round again for
/// another go).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Approach {
    Stop(f32),
    Pass,
    Ram,
}

/// How a creature's driving is going ([`Vehicle::autopilot`]): how long
/// it's been trying to go and getting nowhere, how long it's backing out of
/// that yet (s); which way it's going round what's in its way (1 left, -1
/// right; 0: nothing is); how many times it's backed out since it last got
/// any nearer where it's going, the nearest it's got (m) and how long
/// since, near it (s); running someone down, whether it's close to them
/// now and how many times it's gone by them; and whether it's given up on
/// getting there (or on running them down).
#[derive(Clone, Copy, Debug, Default)]
pub struct Autopilot {
    stuck: f32,
    backing: f32,
    round: f32,
    tries: u32,
    nearest: Option<f32>,
    since: f32,
    close: bool,
    passes: u32,
    pub beaten: bool,
}

/// Running someone down: no faster than this (m/s); within the first of them
/// (m) it's on them, and once it's further than the second again it's gone
/// by; so many goes and it gives up (gets out to fight on foot).
const RAM: f32 = 16.0;
const RAM_BY: (f32, f32) = (3.5, 14.0);
const RAM_GOES: u32 = 3;

/// How creatures drive ([`Vehicle::autopilot`]): they stop this far short of
/// where they're going (m), slowing for it no harder than this (m/s²), and
/// short of a wall ahead as hard as this (m/s²); they go no faster than this
/// share of its top speed, and look ahead for walls this far, and so much
/// further for each m/s (m); a drop deeper than this ahead is no way to go
/// (m).
const ARRIVE: (f32, f32, f32) = (6.0, 4.0, 6.0);
/// A creature driving waits for those on their way to ride along with it
/// while they're within this of it (m), for at most this long (s).
const WAIT: (f32, f32) = (14.0, 6.0);
const CRUISE: f32 = 0.7;
const FEEL: (f32, f32) = (5.0, 0.8);
const DROP: f32 = 2.5;
/// Getting nowhere for this long while trying (s), it backs up for this
/// long (s) and tries again; nearer than the fourth (m), going round and
/// round it for the third (s), the same; this many tries without getting
/// any nearer, and it gives up.
const STUCK: (f32, f32, f32, f32) = (1.2, 1.5, 8.0, 15.0);
const TRIES: u32 = 4;
/// The helicopter: how high over the ground it flies (m), and how much higher
/// to clear what's ahead (m).
const CRUISE_HIGH: (f32, f32) = (14.0, 8.0);

/// One of the arthropod's legs as it's shown: its thigh's entity and its
/// shin's (placed to reach its foot: [`Vehicle::feet`]); whether its foot
/// was stepping last frame (its tread's heard as it lands).
struct Leg {
    thigh: Entity,
    shin: Entity,
    stepping: bool,
}

/// A part of a vehicle's model as it is: what it is, where it turns about
/// (in the vehicle's frame), its entity there (turned as it moves) and its
/// layers' (children of that, as it has them: body, paintwork, glass,
/// lamps); its middle and half size (in the vehicle's frame); how it opens,
/// if it does (a door, a lid: the axis it turns about, and how far).
struct Piece {
    role: Role,
    pivot: Vec3,
    entity: Entity,
    layers: [Option<Entity>; 4],
    middle: Vec3,
    half: Vec3,
    hinge: Option<(Vec3, f32)>,
    /// How much harm's come near it (a share of the vehicle's health: see
    /// [`Ride::harm_at`]); what's come of it, only ever going on: its
    /// paint (0 new, 1 worn, 2 battered), its glass shattered, (a lamp)
    /// gone dark, (a door, a lid) its latch gone, and fallen off.
    harm: f32,
    worn: u8,
    shattered: bool,
    dark: bool,
    loose: bool,
    gone: bool,
    /// How far open it is (radians), and how fast it's swinging (an
    /// aerial: how far it's bent back, and how fast it's whipping).
    open: f32,
    swing: f32,
    /// (A lamp) lit just now; (a lid) opened by hand, staying open.
    lit: bool,
    held: bool,
}

impl Piece {
    fn new(look: &Look, entity: Entity, layers: [Option<Entity>; 4]) -> Piece {
        let (role, pivot, middle, half, hinge) = (look.role, look.pivot, look.middle, look.half, look.hinge);
        let (harm, worn, open, swing) = (0.0, 0, 0.0, 0.0);
        let (shattered, dark, loose, gone, lit, held) = (false, false, false, false, false, false);
        Piece { role, pivot, entity, layers, middle, half, hinge, harm, worn, shattered, dark, loose, gone, open, swing, lit, held }
    }

    /// How it's turned about its pivot (open as far as it is).
    fn turned(&self) -> Quat {
        self.hinge.map_or(Quat::IDENTITY, |(axis, _)| Quat::from_axis_angle(axis, self.open))
    }

    /// Where `p` (on it, as it's built, in the vehicle's frame) is now.
    fn moved(&self, p: Vec3) -> Vec3 {
        self.pivot + self.turned() * (p - self.pivot)
    }

    /// Loose on its hinge, `feel` the way things are pushed in the
    /// vehicle's frame (gravity and how it's speeding up and turning) and
    /// `wind` the air going by: it swings with them for `dt`, banging to a
    /// stop either end.
    fn swing(&mut self, feel: Vec3, wind: Vec3, dt: f32) {
        let Some((axis, most)) = self.hinge.filter(|_| self.loose && !self.gone) else { return };
        let r = self.turned() * (self.middle - self.pivot);
        // (As a plate turning about its edge, as far from it as its middle
        // is; the wind pushing on it, the harder the faster; a bonnet's
        // lifted at its front edge, less the higher it's lifted.)
        let arm = r - axis * r.dot(axis);
        let mut push = feel + wind * wind.length() * WIND;
        if self.role == Role::Bonnet {
            push += self.turned() * Vec3::Y * UPLIFT * wind.z.max(0.0).powi(2) * self.open.cos();
        }
        let speeding = r.cross(push).dot(axis) / (arm.length_squared() * 4.0 / 3.0).max(0.01);
        self.swing += (speeding - SWING_DAMP * self.swing) * dt;
        self.open += self.swing * dt;
        if self.open < 0.0 || self.open > most {
            self.open = self.open.clamp(0.0, most);
            self.swing *= -BANG;
        }
    }
}

/// A wheel's rim (on the wheel, as its entity is): its middle and half
/// size in the vehicle's frame, how much harm's come near it, and whether
/// it's come off.
struct Rim {
    entity: Entity,
    middle: Vec3,
    half: Vec3,
    harm: f32,
    off: bool,
}

/// How far doors open (radians), lids, and the jeep's tailgate (swung out
/// past square to the back).
const DOOR_OPEN: f32 = 1.2;
const LID_OPEN: f32 = 1.3;
const GATE_OPEN: f32 = 1.75;
/// A loose door or lid: how quickly its swinging dies away (1/s), how much
/// of it is left banging to a stop, and how hard the wind of its going
/// pushes it back (per (m/s)²).
const SWING_DAMP: f32 = 1.2;
const BANG: f32 = 0.3;
const WIND: f32 = 0.04;
/// How hard the wind lifts a loose bonnet (per (m/s)²: above 20 m/s it's
/// lifted against its weight).
const UPLIFT: f32 = GRAVITY / 400.0;

/// How a part opens (see [`Piece::hinge`]), its middle `r` from its pivot.
fn hinge(role: Role, r: Vec3) -> Option<(Vec3, f32)> {
    match role {
        Role::Door(side) => Some((Vec3::Y * side, DOOR_OPEN)),
        Role::Bonnet => Some((Vec3::X, LID_OPEN)),
        // (A lid lying behind its hinge lifts at the back; the jeep's
        // tailgate, hinged at its side, swings out round it.)
        Role::Boot if r.x.abs() > r.z.abs() => Some((Vec3::Y * -r.x.signum(), GATE_OPEN)),
        Role::Boot => Some((Vec3::NEG_X, LID_OPEN)),
        _ => None,
    }
}

/// How fast a lid opens by hand, and shuts (rad/s).
const LID_SPEED: (f32, f32) = (2.6, 3.4);
/// Indicating: how far over the steering's held (a share of full lock) and
/// for how long (s) before it starts, slower than so fast (m/s); how long
/// after the steering's let go it stops (s); and how often it flashes (a
/// second).
const INDICATE: (f32, f32, f32) = (0.6, 0.3, 16.0);
const INDICATE_OFF: f32 = 0.7;
const FLASH: f32 = 1.5;
/// The light in the roof: how long it stays on after the doors are shut
/// (s), fading over the last of it; how bright it is.
const CABIN_STAYS: (f32, f32) = (2.5, 0.6);
const CABIN_LIGHT: f32 = 16_000.0;
/// An aerial whipping: how far it bends for each m/s² (rad) and for each
/// (m/s)² of wind; how fast it springs back (rad/s) and how much of that
/// dies away; the furthest it bends (rad).
const WHIP: (f32, f32) = (0.012, 0.0003);
const WHIP_SPRING: (f32, f32) = (19.0, 0.1);
const WHIP_MOST: f32 = 0.7;
/// A horn's heard by wildlife this far off (m), which takes fright.
const HORN: f32 = 18.0;
/// The beacons flash so many times a second, lit for this share of each.
const BEACON: (f32, f32) = (1.1, 0.18);
/// The exhaust puffs this often pulling away (below so fast, m/s) or
/// changing gear, and this often ticking over (s).
const PUFF: (f32, f32, f32) = (0.12, 5.0, 1.4);

/// What a vehicle's lamps go by, this frame: its lights on; braking;
/// backing up; the side whose indicators are lit just now (0: neither);
/// someone in it (its dashboard lit); the handbrake on; the engine having
/// had a beating; the light in the roof on; its beacon flashing just now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Signals {
    pub lights: bool,
    pub braking: bool,
    pub reversing: bool,
    pub flash: f32,
    pub ignition: bool,
    pub handbrake: bool,
    pub warning: bool,
    pub cabin: bool,
    pub beacon: bool,
}

impl Signals {
    /// As a letter for each that's on, in order: L(ights), B(raking),
    /// R(eversing), < or > (an indicator lit just now), D(ashboard),
    /// H(andbrake), W(arning), C(abin light), A (the beacon, lit just now).
    /// For the log.
    pub fn letters(&self) -> String {
        let flash = if self.flash < 0.0 { '<' } else { '>' };
        let on = [
            (self.lights, 'L'),
            (self.braking, 'B'),
            (self.reversing, 'R'),
            (self.flash != 0.0, flash),
            (self.ignition, 'D'),
            (self.handbrake, 'H'),
            (self.warning, 'W'),
            (self.cabin, 'C'),
            (self.beacon, 'A'),
        ];
        on.into_iter().filter(|(on, _)| *on).map(|(_, letter)| letter).collect()
    }

    /// Whether `lamp` is lit.
    pub fn shines(&self, lamp: Lamp) -> bool {
        match lamp {
            Lamp::Head(_) | Lamp::Tail => self.lights,
            Lamp::Brake => self.braking,
            Lamp::Reverse => self.reversing,
            Lamp::Turn(side) => self.flash == side,
            Lamp::Dash => self.ignition,
            Lamp::Handbrake => self.handbrake,
            Lamp::Warning => self.warning,
            Lamp::Cabin => self.cabin,
            Lamp::Beacon => self.beacon,
        }
    }
}

/// Damage by place: a hit counts this many times over at the parts where it
/// lands, less the farther off they are, to nothing this far off (m); harm
/// from nowhere in particular counts this share of itself on every part.
const NEAR: (f32, f32) = (3.0, 1.5);
const SPREAD: f32 = 0.3;
/// The harm at which a part's paint is worn, then battered; its glass
/// shatters; a lamp goes dark; a door's or a lid's latch goes, then it
/// falls off; a rim comes off. (Whatever's been hit, worn below half its
/// health it's worn all over, and burning, battered.)
const WORN: [f32; 2] = [0.25, 0.6];
const SHATTER: f32 = 0.33;
const DIM: f32 = 0.25;
const LOOSE: (f32, f32) = (0.55, 1.1);
const RIM_OFF: f32 = 0.5;
/// How many shards a pane breaks into, from and to, and how thick they are.
const SHARDS: (usize, usize) = (6, 11);
const THICK: f32 = 0.01;

/// Below this share of its health it burns, and burns down (a share a
/// second) until it blows up.
const BURNING: f32 = 0.15;
const BURN_DOWN: f32 = 0.03;
/// A wreck burns so long (s), then smokes so long, then falls apart (or
/// sooner, if it takes so much more: a share of what wrecked it, as its
/// health is).
const WRECK_FIRE: f32 = 25.0;
const WRECK_SMOKE: f32 = 90.0;
const WRECK_HEALTH: f32 = 0.4;
/// Running into something at more than this (m/s) dents it, the harder
/// the more (so much per (m/s)² over).
const CRASH_SAFE: f32 = 7.0;
const CRASH_WEAR: f32 = 0.6;
/// A vehicle blowing up: how far the blast reaches (m), how much it does
/// at its middle, and how hard it throws (m/s).
const WRECK_BLAST: (f32, f32, f32) = (6.0, 80.0, 14.0);

impl Ride {
    /// Gone through a warp in the steps just taken (its body's on the other
    /// side already, going on as `p` has it, [`crate::physics::Physics::step_with`]),
    /// before it's followed: all it knows of where it was and how it was
    /// going taken through with it, so the turn on the way is no turn of
    /// its own (its facing, its driver's view: they turn with its frame),
    /// and the change in its speed no crash and no jolt. Whoever's in it
    /// comes along with it, sat where they were.
    pub fn warped(&mut self, p: &Passage) {
        self.v.warped(p);
        self.was = p.vel(self.was);
        for sway in &mut self.sways {
            sway.was = sway.was.map(|w| p.vel(w));
        }
        self.blow = self.blow.map(|(at, k)| (p.point(at), k));
        // (Nearer where it's going, or further, it's somewhere else now.)
        for crew in &mut self.crew {
            crew.out = crew.out.map(|at| p.point(at));
            crew.pilot.nearest = None;
        }
    }

    /// The share of its health `damage` takes, as the settings say (none:
    /// it doesn't take it; a wreck does, but not from the blast that
    /// wrecked it).
    fn taken(&self, damage: f32, settings: &PlayerSettings) -> Option<f32> {
        let takes = settings.vehicle_damage && self.wrecked.is_none_or(|t| t > 0.25) && damage > 0.0;
        takes.then(|| damage / (self.v.kind.toughness() * settings.vehicle_toughness.max(0.01)))
    }

    /// It takes `damage` (shots, blows, blasts) from nowhere in particular:
    /// off its health, and a little on each of its parts.
    pub fn harm(&mut self, damage: f32, settings: &PlayerSettings) {
        let Some(share) = self.taken(damage, settings) else { return };
        self.health -= share;
        for harm in self.pieces.iter_mut().map(|p| &mut p.harm).chain(self.rims.iter_mut().map(|r| &mut r.harm)) {
            *harm += share * SPREAD;
        }
    }

    /// As [`Ride::harm`], at `at` (in the world; from off it, at the
    /// nearest place on it): the parts there take it, those near less, the
    /// rest none. (A wreck falling apart under it is thrown from there.)
    pub fn harm_at(&mut self, damage: f32, at: Vec3, settings: &PlayerSettings) {
        self.blow = Some((at, damage));
        let Some(share) = self.taken(damage, settings) else { return };
        self.health -= share;
        self.dent(share, at);
    }

    /// Worn down to `health` by shots from all round (not from under it)
    /// landing anywhere on it, `seed` saying where.
    pub fn worn_to(&mut self, health: f32, seed: u64) {
        let mut rng = Rng::new(seed);
        let mut unit = || (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
        let boxes = self.v.spec().boxes;
        while self.health > health {
            let b = boxes[(unit() * boxes.len() as f32) as usize % boxes.len()];
            let mut p = Vec3::new(unit(), unit(), unit()) * 2.0 - Vec3::ONE;
            let axis = (unit() * 3.0) as usize % 3;
            p[axis] = if unit() < 0.5 && axis != 1 { -1.0 } else { 1.0 };
            let share = 0.05f32.min(self.health - health);
            self.health -= share;
            self.dent(share, self.v.pos + self.v.rot * b.point(p));
        }
    }

    /// `share` of its health taken at `at` (as [`Ride::harm_at`]): on its
    /// parts there, and near.
    fn dent(&mut self, share: f32, at: Vec3) {
        let v = &self.v;
        let local = v.rot.inverse() * (at - v.pos);
        let at = v.spec().boxes.iter().map(|b| b.nearest(local)).min_by(|a, b| a.distance(local).total_cmp(&b.distance(local))).unwrap_or(local);
        let near = |middle: Vec3, half: Vec3| {
            let off = ((at - middle).abs() - half).max(Vec3::ZERO).length();
            share * NEAR.0 * (1.0 - off / NEAR.1).max(0.0)
        };
        for p in &mut self.pieces {
            p.harm += near(p.middle, p.half);
        }
        for r in &mut self.rims {
            r.harm += near(r.middle, r.half);
        }
    }

    pub fn burning(&self) -> bool {
        self.v.kind.burns() && match self.wrecked {
            Some(t) => t < WRECK_FIRE,
            None => self.health < BURNING,
        }
    }

    /// What its lamps go by now ([`Signals`]), `driven` if someone's in it:
    /// a wreck's are all out.
    pub fn signals(&self, driven: bool) -> Signals {
        let v = &self.v;
        let whole = self.wrecked.is_none();
        let on = driven && whole;
        // (The motorcycle's back brake, as a car's handbrake, lights them too.)
        let braked = v.cab.pedals[0] > 0.1 || (v.kind == Kind::Motorcycle && v.cab.handbrake > 0.3);
        Signals {
            lights: on && self.lamps,
            braking: on && !v.spec().wheels.is_empty() && braked,
            reversing: on && v.gear < 0,
            flash: if on && (self.blink * FLASH).fract() < 0.5 { self.signal } else { 0.0 },
            ignition: on,
            handbrake: on && v.cab.handbrake > 0.3,
            warning: on && self.health < 0.6,
            cabin: whole && self.cabin > 0.0,
            beacon: on && (self.blink * BEACON.0).fract() < BEACON.1,
        }
    }

    /// Which of its lamps of the kind `lamp` are lit (each of its parts
    /// that's one, in order): for checking.
    #[cfg(test)]
    fn lit(&self, lamp: Lamp) -> Vec<bool> {
        self.pieces.iter().filter(|p| p.role == Role::Lamp(lamp)).map(|p| p.lit).collect()
    }

    /// The lid someone at `pos` (the middle of their body) is stood by:
    /// the bonnet from before its nose, the boot from behind its tail (not
    /// from its sides, where it's got into); which of its parts that is, if
    /// it has one there still latched, and whether it's open.
    pub fn lid_by(&self, pos: Vec3) -> Option<(usize, bool)> {
        let v = &self.v;
        let main = v.spec().boxes[0];
        let p = v.heading().inverse() * (pos - v.pos) - main.at;
        if v.beside(pos).is_some() || p.z.abs() < main.half.z {
            return None;
        }
        let role = if p.z < 0.0 { Role::Bonnet } else { Role::Boot };
        let k = self.pieces.iter().position(|q| q.role == role && !q.gone && !q.loose)?;
        Some((k, self.pieces[k].held))
    }

    /// Its indicators, for `dt`: the steering held well over for a moment
    /// while it's going slowly starts them flashing that way; let go for a
    /// moment, they stop. (Only if its model has them, and the settings
    /// have them flash by themselves: [`Controls::indicate`].)
    fn indicate(&mut self, dt: f32) {
        let turns = self.controls.indicate && self.pieces.iter().any(|p| matches!(p.role, Role::Lamp(Lamp::Turn(_))));
        let steer = self.controls.steer;
        let asked = self.driven && turns && steer.abs() > INDICATE.0 && self.v.vel.length() < INDICATE.2;
        self.blink += dt;
        if !self.driven || !turns {
            (self.aim, self.signal) = (0.0, 0.0);
        } else if asked {
            let way = steer.signum();
            if self.aim * way < 0.0 {
                self.aim = 0.0;
            }
            self.aim = (self.aim + way * dt / INDICATE.1).clamp(-1.0, 1.0);
            if self.aim.abs() >= 1.0 && self.signal != way {
                (self.signal, self.blink) = (way, 0.0);
            }
        } else {
            self.aim = toward(self.aim, 0.0, dt / INDICATE_OFF);
            if self.aim == 0.0 {
                self.signal = 0.0;
            }
        }
    }

    /// A wreck that's had its time, or taken all it can: it falls apart.
    pub fn done(&self) -> bool {
        self.wrecked.is_some_and(|t| t > 0.25 && (t >= WRECK_FIRE + WRECK_SMOKE || self.health <= 0.0))
    }

    /// Whether seat `k` is taken (by the player or a creature: getting in,
    /// sat there or getting out).
    pub fn occupied(&self, k: usize) -> bool {
        self.player == Some(k) || self.crew.iter().any(|c| c.seat == k)
    }

    /// Whether seat `k` may be got into: it's free, and it isn't the
    /// motorcycle's pillion with no one on it to ride behind (left be,
    /// that, so no one gets onto the back of it by mistake).
    pub fn open(&self, k: usize) -> bool {
        !self.occupied(k) && (self.v.kind != Kind::Motorcycle || k == 0 || self.occupied(0))
    }

    /// The seats that may be got into ([`Ride::open`]).
    pub fn open_seats(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.v.kind.seats().len()).filter(|k| self.open(*k))
    }

    /// The creature driving it (in the driver's seat), if one is.
    pub fn driver(&self) -> Option<&Crew> {
        self.crew.iter().find(|c| c.seat == 0)
    }

    /// Someone's in the driver's seat (the player or a creature).
    pub fn manned(&self) -> bool {
        self.occupied(0)
    }
}

/// Which of the seats in `open` someone at `pos` (the middle of their
/// body) gets into, as `pick` says: the nearest (its hips nearest them);
/// or the driver's, unless they look (from `sight`'s first point, along
/// its second) straight at another, that one; with the driver's taken
/// and none looked at, the nearest. None: none's free.
pub fn choose_seat(v: &Vehicle, open: &[usize], pos: Vec3, sight: Option<(Vec3, Vec3)>, pick: SeatPick) -> Option<usize> {
    let nearest = open.iter().copied().min_by(|a, b| {
        let d = |k: usize| v.seat_at(k).hips.distance(pos);
        d(*a).total_cmp(&d(*b))
    });
    match pick {
        SeatPick::Nearest => nearest,
        SeatPick::Aimed => sight.and_then(|s| aimed_seat(v, open, s)).or(open.contains(&0).then_some(0)).or(nearest),
    }
}

/// Which of the seats in `open` the crosshair's on, looking from `from`
/// along `dir` (a unit): the one whose middle (over its hips, where the
/// body sits) passes nearest the line of sight, within [`AIM_SEAT`] of it.
pub fn aimed_seat(v: &Vehicle, open: &[usize], (from, dir): (Vec3, Vec3)) -> Option<usize> {
    let off = |k: usize| {
        let seat = v.seat_at(k);
        let middle = seat.hips + v.shown() * Vec3::Y * AIM_SEAT_UP;
        let along = (middle - from).dot(dir);
        if along > 0.0 { (middle - from - dir * along).length() } else { f32::INFINITY }
    };
    open.iter().copied().map(|k| (k, off(k))).filter(|(_, d)| *d < AIM_SEAT).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(k, _)| k)
}

/// The crosshair's on a seat when it passes within this of the middle of
/// whoever'd sit there (m), that middle so far over the seat's hips (m).
const AIM_SEAT: f32 = 0.32;
const AIM_SEAT_UP: f32 = 0.3;

/// Which seat E gets into ([`crate::PlayerSettings::seat_pick`]): the
/// nearest free one; or the driver's, unless the crosshair's on another
/// ([`choose_seat`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SeatPick {
    Nearest,
    #[default]
    Aimed,
}

/// What a gauge shows: how fast it's going, the engine's revs (the
/// helicopter's rotor's), how much more it can take, how high it is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Dial {
    Speed,
    Revs,
    Health,
    Height,
}

/// Each kind's gauges, as its model has them: the dial's middle, how big
/// round it is, what it shows.
const DIALS: [&[(Vec3, f32, Dial)]; 6] = [
    &[(Vec3::new(-0.062, 1.13, -0.53), 0.04, Dial::Speed), (Vec3::new(0.062, 1.13, -0.53), 0.04, Dial::Revs)],
    &[(Vec3::new(-0.49, 1.03, -0.6), 0.042, Dial::Revs), (Vec3::new(-0.27, 1.03, -0.6), 0.042, Dial::Speed), (Vec3::new(-0.38, 1.06, -0.6), 0.022, Dial::Health)],
    &[(Vec3::new(-0.53, 1.23, -0.58), 0.04, Dial::Revs), (Vec3::new(-0.31, 1.23, -0.58), 0.05, Dial::Speed), (Vec3::new(-0.12, 1.23, -0.58), 0.04, Dial::Health)],
    // (On the helicopter's panel, leaning back: [`PANEL`].)
    &[
        (Vec3::new(-0.29, 1.012_54, -1.186_25), 0.048, Dial::Speed),
        (Vec3::new(-0.165, 1.012_54, -1.186_25), 0.048, Dial::Height),
        (Vec3::new(-0.29, 0.897_90, -1.150_79), 0.048, Dial::Revs),
        (Vec3::new(-0.165, 0.897_90, -1.150_79), 0.048, Dial::Health),
    ],
    // (The arthropod has none: its eyes light up instead. Nor has the
    // skateboard.)
    &[],
    &[],
];

/// How far each kind's dials lean back from facing straight back at the
/// driver (rad): the motorcycle's look up at its rider from its bars, the
/// helicopter's panel leans back a little.
const DIAL_TILT: [f32; 6] = [0.75, 0.0, 0.0, 0.3, 0.0, 0.0];

/// How a kind's dials face: turned from facing +z as far as they lean back.
fn dial_face(kind: Kind) -> Quat {
    Quat::from_rotation_x(-DIAL_TILT[kind as usize])
}

/// A needle's sweep: from straight down-left (empty) round over the top
/// to down-right (full), in radians from straight up.
const SWEEP: f32 = 2.3;

/// Who's driving what (and how fast, how high), and what's near enough to
/// get into: for the HUD.
#[derive(Resource, Default)]
pub struct Driving {
    /// What the player's in, and in which seat ([`Kind::seats`]: 0
    /// driving it, the others riding along).
    pub vehicle: Option<Entity>,
    pub seat: usize,
    pub kind: Option<Kind>,
    /// Which seat that is, or (near one) which E would get into, by name,
    /// and whether there are others free; whether someone's driving it
    /// (its engine's running).
    pub place: Option<&'static str>,
    pub others: bool,
    pub running: bool,
    pub speed: f32,
    pub height: f32,
    pub rotor: f32,
    /// The gear it's in (-1: reverse), its engine's revs (a share of the
    /// red line), and how fast its tyres are sliding (m/s).
    pub gear: i8,
    pub rev: f32,
    pub slide: f32,
    pub near: Option<Kind>,
    /// What's near is near by one of its sides: E gets in there (it's not
    /// got into over its nose or its tail).
    pub door: bool,
    /// What's near is near by its nose or its tail, where it has a lid to
    /// open or shut with E: what the lid's called, and whether it's open.
    pub lid: Option<(&'static str, bool)>,
    /// What the lamps of the one driven go by just now.
    pub signals: Signals,
    /// What's near (or driven) lies the wrong way up: E turns it over.
    pub overturned: bool,
    /// Why getting out didn't work, for a moment.
    pub note: Option<(String, f32)>,
    /// How much more what's driven (or near) can take (a share of new),
    /// and whether it's burning.
    pub health: f32,
    pub burning: bool,
    /// The heading last frame: the view turns as the vehicle does.
    heading: f32,
    /// Getting in or out of the one driven; getting out of the arthropod,
    /// waiting for it to let itself down onto its belly first.
    pub boarding: Option<Boarding>,
    pub kneeling: bool,
    /// What was in hand before getting into the arthropod (its guns are
    /// worked from its seat), to be taken up again getting out.
    pub stowed: Option<Weapon>,
}

/// A vehicle as the creatures see it ([`crate::enemies::Senses::vehicles`]):
/// which, what kind, where it is (on the ground under its middle), how
/// it's turned and which way up is there (its frame's up:
/// [`Vehicle::frame`]); whether it'll go (whole, not burning, not on its roof, its
/// engine not drowned), and whether it'll take a driver (as well, standing
/// the right way up, its driver's seat free, nothing holding it, not
/// going fast); which creature's on its way to drive it, if one is; who's
/// in its driver's seat (getting in, sat or getting out), and who's in it
/// at all; how many more it'll take riding along (its other seats free:
/// the motorcycle's pillion only with someone to ride behind, or on the
/// way), standing so, and which creatures are on their way to; and which
/// of the world's boxes are its own (to be seen out of from inside).
#[derive(Clone, Debug)]
pub struct Car {
    pub entity: Entity,
    pub kind: Kind,
    pub pos: Vec3,
    pub rot: Quat,
    pub up: Vec3,
    pub fit: bool,
    pub free: bool,
    pub claimed: Option<Entity>,
    pub driver: Option<Who>,
    pub aboard: Vec<Who>,
    pub room: usize,
    pub riders: Vec<Entity>,
    pub boxes: std::ops::Range<usize>,
}

impl Car {
    /// Where someone at `from` (the middle of a body) walks to, to get in
    /// (to the front doors, or for a seat behind, to those): to stand by
    /// the door on the nearer side; from before its nose or behind its
    /// tail, round that end first.
    pub fn way_in(&self, from: Vec3, behind: bool) -> Vec3 {
        let main = self.kind.spec().boxes[0];
        // (Its heading, upright for the way up there: [`Vehicle::heading`].)
        let f = Frame::upright(self.up).0;
        let turn = f * Quat::from_rotation_y((f.inverse() * self.rot).to_euler(EulerRot::YXZ).0);
        let p = turn.inverse() * (from - self.pos);
        let side = if p.x < 0.0 { -1.0 } else { 1.0 };
        let row = if behind && self.kind.seats().iter().any(|s| s.row > 0) { 1 } else { 0 };
        let (out, back, _) = self.kind.doorway(row).by;
        let end = main.half.z + 0.6;
        let along = p.z - main.at.z;
        let at = match along.abs() > main.half.z && p.x.abs() < main.half.x + 0.3 {
            true => Vec3::new((main.half.x + 0.8).max(out) * side, 0.0, main.at.z + end * along.signum()),
            false => Vec3::new(out * side, 0.0, back),
        };
        self.pos + turn * at + self.up * (HALF + RADIUS)
    }
}

/// The vehicles as creatures see them ([`Car`]): `held` the one the gravity
/// gun holds (it'll take no driver), `claimed` those creatures are on
/// their way to get into (which, who, and whether to ride along rather
/// than drive).
pub fn cars<'a>(rides: impl Iterator<Item = (Entity, &'a Ride)>, cubes: &Props, held: Option<Entity>, claimed: &[(Entity, Entity, bool)]) -> Vec<Car> {
    let first = cubes.count();
    rides
        .map(|(e, r)| {
            let v = &r.v;
            let mine = cubes.riders.iter().enumerate().filter(|(_, o)| **o == e).map(|(k, _)| first + k);
            let boxes = mine.clone().min().map_or(0..0, |lo| lo..mine.max().unwrap_or(lo) + 1);
            // (The arthropod goes on walls and ceilings: it's no matter which
            // way up it is, but it's got into the right way up.)
            let upright = v.frame.rise(v.rot * Vec3::Y) > 0.6;
            let upset = !v.kind.walks() && (v.overturned() || v.frame.rise(v.rot * Vec3::Y) < 0.5);
            let fit = r.wrecked.is_none() && !r.burning() && !upset && v.wet < 0.5;
            let still = fit && upright && held != Some(e) && v.vel.length() < BOARD_SPEED;
            let free = still && !r.occupied(0);
            let claimed_by = claimed.iter().find(|(v, _, riding)| *v == e && !riding).map(|(_, by, _)| *by);
            let riders = claimed.iter().filter(|(v, _, riding)| *v == e && *riding).map(|(_, by, _)| *by).collect();
            let who = |c: &Crew| Who::Creature(c.who);
            let driver = r.driver().map(who).or((r.player == Some(0)).then_some(Who::Player));
            let aboard = r.crew.iter().map(who).chain(r.player.map(|_| Who::Player)).collect();
            // (The pillion only behind someone, or someone on their way.)
            let behind = r.occupied(0) || claimed_by.is_some();
            let room = (1..v.kind.seats().len()).filter(|k| !r.occupied(*k) && (v.kind != Kind::Motorcycle || behind)).count();
            let room = if still { room } else { 0 };
            Car { entity: e, kind: v.kind, pos: v.pos, rot: v.rot, up: v.up(), fit, free, claimed: claimed_by, driver, aboard, room, riders, boxes }
        })
        .collect()
}

/// A moment of getting in (or, taken the other way, out), in the vehicle's
/// frame: where the hips and the eyes are, how far round from the way the
/// seat faces the body's turned (a yaw, left positive), how far sat down
/// (0 standing, 1 as the seat has it) and stooped (0 to 1: bent to get in
/// under what's over the doorway), and how far open the door is (0 to 1);
/// how long getting here from the moment before takes (s), and whether
/// it's gone on through without stopping.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    pub hips: Vec3,
    pub eye: Vec3,
    pub turned: f32,
    pub sitting: f32,
    pub stoop: f32,
    pub door: f32,
    pub time: f32,
    pub through: bool,
}

impl Key {
    /// Standing, the hips at `hips` and the eyes at `eye`, turned `turned`.
    fn standing(hips: Vec3, eye: Vec3, turned: f32) -> Key {
        Key { hips, eye, turned, sitting: 0.0, stoop: 0.0, door: 0.0, time: 0.0, through: false }
    }

    /// All that changes from one moment to the next, as numbers.
    fn numbers(&self) -> [f32; 10] {
        let (h, e) = (self.hips, self.eye);
        [h.x, h.y, h.z, e.x, e.y, e.z, self.turned, self.sitting, self.stoop, self.door]
    }

    /// This moment with what changes as `n` has it ([`Key::numbers`]; how
    /// far sat, stooped and open kept between none and all the way).
    fn with(&self, n: [f32; 10]) -> Key {
        let within = |x: f32| x.clamp(0.0, 1.0);
        Key { hips: Vec3::new(n[0], n[1], n[2]), eye: Vec3::new(n[3], n[4], n[5]), turned: n[6], sitting: within(n[7]), stoop: within(n[8]), door: within(n[9]), ..*self }
    }
}

/// How a kind is got into by its side, the same on either (so `x` here is
/// out from its middle to that side, and turns are towards it): how wide
/// its door opens for it (rad; none: it has no door, and a leg's swung over
/// it). Where the body stands by to open the door, clear of its swing (out
/// and back, the height being the ground's), and how far round towards the
/// vehicle it's turned there; where it then steps to, square to the
/// doorway in the angle of the open door (out and back). In the doorway:
/// where its hips are (still outside), how far round it's turned, how far
/// stooped and how far sat, its head then in under the roof, between the
/// pillars. Inside: on the front of the seat on that side, likewise (the
/// head kept forward of the pillar behind until it's well in); from there
/// it sits back, or, from the side away from the seat, across. With no
/// door, it may climb up beside it first (`climb`: its hips, how far round,
/// stooped and sat), before a leg's swung over.
struct Doorway {
    door: Option<f32>,
    by: (f32, f32, f32),
    square: (f32, f32),
    way: (Vec3, f32, f32, f32),
    inside: (Vec3, f32, f32, f32),
    climb: Option<(Vec3, f32, f32, f32)>,
}

impl Kind {
    /// How its seats in `row` are got into ([`Place::row`]: 0 the front
    /// ones, 1 those behind).
    fn doorway(self, row: usize) -> Doorway {
        let v = Vec3::new;
        match (self, row) {
            (Kind::Sedan, 0) => Doorway {
                door: Some(BOARD_DOOR),
                by: (1.42, 0.45, 0.3),
                square: (1.45, -0.09),
                way: (v(0.93, 0.7, -0.02), 1.5, 0.9, 0.2),
                inside: (v(0.45, 0.66, 0.1), 1.5, 0.5, 0.6),
                climb: None,
            },
            // (The back doors: stood by behind one, then crouched low in
            // through it, the head kept under the front seat's headrest and
            // clear of the pillar behind, onto the bench.)
            (Kind::Sedan, _) => Doorway {
                door: Some(BOARD_DOOR),
                by: (1.42, 1.45, 0.3),
                square: (1.38, 1.0),
                way: (v(0.97, 0.5, 0.74), 1.5, 0.4, 0.3),
                inside: (v(0.45, 0.62, 1.0), 1.3, 0.1, 0.7),
                climb: None,
            },
            (Kind::Jeep, 0) => Doorway {
                door: Some(BOARD_DOOR),
                by: (1.3, 0.75, 0.3),
                square: (1.5, 0.2),
                way: (v(0.95, 0.85, 0.24), 1.5, 1.0, 0.2),
                inside: (v(0.49, 1.0, 0.17), 1.5, 0.4, 0.6),
                climb: None,
            },
            // (The back, open over its bench, has no doors: stood by in
            // front of the back wheel, up onto its flare, a leg over the
            // tub's side and down onto the bench.)
            (Kind::Jeep, _) => Doorway {
                door: None,
                by: (1.45, 0.75, 1.2),
                square: (1.45, 0.75),
                way: (v(0.62, 1.55, 1.1), 1.5, 0.3, 0.55),
                inside: (Vec3::ZERO, 0.0, 0.0, 0.0),
                climb: Some((v(1.15, 1.5, 0.95), 1.5, 0.3, 0.3)),
            },
            // (Its door, a deep scoop of hull and dome hinged at its outer
            // front edge, opens right round forwards, against the nose:
            // any less, and its top's still across the doorway.)
            (Kind::Helicopter, _) => Doorway {
                door: Some(2.9),
                by: (1.4, 0.55, 0.3),
                square: (1.3, -0.3),
                way: (v(0.86, 0.72, -0.36), 1.5, 1.0, 0.2),
                inside: (v(0.3, 0.8, -0.45), 1.5, 1.0, 0.8),
                climb: None,
            },
            // (Folded down on its belly: its door's sill is low, and the
            // seat's in its middle, across from either side. The door
            // swings right round forwards, out of the way.)
            (Kind::Arthropod, _) => Doorway {
                door: Some(1.6),
                by: (1.8, 0.75, 0.3),
                square: (1.55, 0.35),
                way: (v(1.05, 1.13, 0.2), 1.5, 0.5, 0.2),
                inside: (v(0.38, 1.11, 0.3), 1.5, 0.3, 0.6),
                climb: None,
            },
            // (No door: a leg swung over it, the hips up over the seat; the
            // pillion's the same, further back.)
            (Kind::Motorcycle, 0) => Doorway {
                door: None,
                by: (0.66, 0.25, 0.0),
                square: (0.66, 0.25),
                way: (v(0.22, 1.34, 0.22), 0.0, 0.0, 0.55),
                inside: (Vec3::ZERO, 0.0, 0.0, 0.0),
                climb: None,
            },
            (Kind::Motorcycle, _) => Doorway {
                door: None,
                by: (0.66, 0.65, 0.0),
                square: (0.66, 0.65),
                way: (v(0.22, 1.36, 0.64), 0.0, 0.0, 0.55),
                inside: (Vec3::ZERO, 0.0, 0.0, 0.0),
                climb: None,
            },
            // (Stood beside it, then a step up onto it, turning sideways
            // as the feet go onto its deck: as its stance has it, from
            // either side.)
            (Kind::Skateboard, _) => Doorway {
                door: None,
                by: (0.55, 0.0, 0.0),
                square: (0.55, 0.0),
                way: (v(0.0, SKATEBOARD.hips.y + 0.12, SKATEBOARD.hips.z), SIDEWAYS, 0.0, 0.5),
                inside: (Vec3::ZERO, 0.0, 0.0, 0.0),
                climb: None,
            },
        }
    }
}

/// Getting in or out of a vehicle (seated all the while): which, how far
/// through (0 to 1, of all its moments' times together), which side it's by
/// (-1 left, 1 right), and its moments in order (the first `count`). In:
/// from standing where E was pressed to standing by the door, clear of its
/// swing; the door opened; a step round square to the doorway; stooped in
/// it, the head in under the roof and between the pillars; onto the front
/// of the seat; sat back (or, from the side away from the seat, across to
/// it). Out, the other way, as far as standing by clear of the open door
/// (which shuts by itself after, as it does behind whoever's got in).
/// With no room by either side, out is straight to wherever there's room.
/// Into (or out of) which seat ([`Kind::seats`]): it goes by that seat's
/// doorway, and across to it from the other side.
#[derive(Clone, Copy, Debug)]
pub struct Boarding {
    pub out: bool,
    pub t: f32,
    pub side: f32,
    pub seat: usize,
    keys: [Key; KEYS],
    count: usize,
}

/// How many moments getting in or out has at the most.
const KEYS: usize = 8;

/// How far above or below where a vehicle's on the ground the ground
/// beside it can be for someone to stand on it there, getting in or out
/// (m); and how much further out from it than they would they can stand by
/// its door, where it leans out over that.
const STAND_STEP: f32 = 0.7;
const STAND_OUT: f32 = 0.3;

/// Faster than this (m/s), getting in or out is done at once; how wide a
/// door opens for it (rad), unless its kind says otherwise.
const BOARD_SPEED: f32 = 6.0;
const BOARD_DOOR: f32 = 1.0;
/// Getting in: how fast the body goes to stand by the door (m/s, and
/// turning, rad/s), and the least and the most that takes (s); how long
/// opening the door takes (as
/// wide as [`BOARD_DOOR`]: wider, longer), stepping round square to the
/// doorway, stooping into it, getting onto the seat's front and sitting
/// back (s; across from the far side, longer by so much for each metre);
/// and how long straight out takes, with no room by the sides.
const BOARD_WALK: (f32, f32, f32, f32) = (3.2, 10.0, 0.1, 0.9);
const BOARD_TIMES: [f32; 5] = [0.16, 0.16, 0.22, 0.18, 0.22];
const BOARD_ACROSS: f32 = 0.2;
const BOARD_STRAIGHT: f32 = 0.35;
/// The motorcycle: how long swinging a leg up over it takes, and settling
/// onto the seat from there (s).
const BOARD_OVER: (f32, f32) = (0.3, 0.24);
/// Where the eyes are from the hips, standing (up), and stooped right over
/// (up, and out ahead the way the body faces).
const STAND_EYE: f32 = HIPS + EYE;
const STOOP_EYE: (f32, f32) = (0.56, 0.45);

impl Boarding {
    /// Into seat `seat` of `v` from standing at `stand` (the body's
    /// middle, in the world; the eyes at `eye`) facing `yaw` (in `v`'s
    /// frame, as [`Vehicle::yaw`] is), by way of
    /// standing at `door` (the same: [`Vehicle::door_spot`]; none: by the
    /// door, level with `stand`); or out of it to `stand`. (Onto the
    /// motorcycle from before its nose or behind its tail: round that end
    /// to its side, by `door`; from over it, straight down.)
    fn new(v: &Vehicle, seat: usize, stand: Vec3, eye: Vec3, yaw: f32, door: Option<Vec3>, out: bool) -> Boarding {
        let s = v.kind.seats()[seat];
        // (In its own frame, as it lies: the way in goes with it.)
        let frame = v.shown();
        let local = |p: Vec3| frame.inverse() * (p - v.pos);
        let over = !out && v.over(stand);
        let side = if over { None } else { v.beside(stand).or_else(|| door.and_then(|d| v.beside(d))) };
        // (Its hips below its middle, along the way up where it is.)
        let up = v.up();
        let corner = door.and_then(|d| v.corner(stand, d)).filter(|_| !over).map(|c| local(c - up * HIPS));
        let feet = Key::standing(local(stand - up * HIPS), local(eye), wrap(yaw - v.yaw()));
        let stand = local(stand);
        let sat = Key { hips: s.hips, eye: s.eye, turned: s.turned, sitting: 1.0, stoop: 0.0, door: 0.0, time: 0.0, through: false };
        let mut keys: Vec<Key> = Vec::new();
        match side {
            // By a side: through its doorway.
            Some(side) => {
                let d = v.kind.doorway(s.row);
                let open = d.door.is_some() as u8 as f32;
                // (Standing by: on the ground as it is at the door, as far
                // as that's known; else as it is where they stand.)
                let ground = door.map_or(feet.hips, |at| local(at - up * HIPS));
                let standing = |x: f32, z: f32, turn: f32, stoop: f32| {
                    let hips = Vec3::new(x * side, ground.y, z);
                    Key { stoop, door: open, ..Key::standing(hips, hips + Vec3::Y * STAND_EYE, turn * side) }
                };
                let by = match door {
                    Some(_) => Key { door: open, ..Key::standing(ground, ground + Vec3::Y * STAND_EYE, d.by.2 * side) },
                    None => standing(d.by.0, d.by.1, d.by.2, 0.0),
                };
                let square = Key { through: true, ..standing(d.square.0, d.square.1, d.way.1, 0.1) };
                // Bent in at the doorway, then on the seat's front: the
                // eyes out ahead of the hips as far as it's stooped, and on
                // towards where they'll be sat.
                let bent = |(hips, turned, stoop, sitting): (Vec3, f32, f32, f32)| {
                    let (hips, turned) = (Vec3::new(hips.x * side, hips.y, hips.z), turned * side);
                    let ahead = Quat::from_rotation_y(turned) * Vec3::NEG_Z;
                    let over = (Vec3::Y * STAND_EYE).lerp(Vec3::Y * STOOP_EYE.0 + ahead * STOOP_EYE.1, stoop).lerp(s.eye - s.hips, sitting);
                    Key { hips, eye: hips + over, turned, sitting, stoop, door: open, time: 0.0, through: true }
                };
                let (mut way, inside, climb) = (bent(d.way), bent(d.inside), d.climb.map(bent));
                // (Turned in it as it stands, not to whichever side.)
                if s.turned != 0.0 {
                    way.turned = s.turned;
                }
                let [door, step, stoop, seat, sit] = BOARD_TIMES;
                // (A door that opens wider takes longer about it.)
                let door = door * (d.door.unwrap_or(BOARD_DOOR) / BOARD_DOOR).max(1.0).sqrt();
                let at = |key: Key, time: f32| Key { time, ..key };
                let walk = |a: &Key, b: &Key| (a.hips.distance(b.hips) / BOARD_WALK.0).max((a.turned - b.turned).abs() / BOARD_WALK.1).clamp(BOARD_WALK.2, BOARD_WALK.3);
                match (d.door.is_some(), out) {
                    (true, false) => {
                        // (From the side away from the seat: across to it.)
                        let sit = sit + BOARD_ACROSS * (inside.hips.x - s.hips.x).abs();
                        keys.extend([feet, at(Key { door: 0.0, ..by }, walk(&feet, &by)), at(by, door), at(square, step), at(way, stoop), at(inside, seat), at(Key { door: 1.0, ..sat }, sit)]);
                    }
                    (true, true) => {
                        let sit = sit + BOARD_ACROSS * (inside.hips.x - s.hips.x).abs();
                        keys.extend([sat, at(Key { door: 1.0, ..sat }, door * 0.75), at(inside, sit), at(way, seat), at(square, stoop), at(Key { door: 1.0, ..feet }, step.max(walk(&square, &feet)))]);
                    }
                    // (No door: up over the seat and down onto it, or off;
                    // from before or behind it, round its end first, facing
                    // the way they go from there; up beside it first, if
                    // it's climbed into.)
                    (false, false) => {
                        keys.push(feet);
                        let mut from = feet;
                        if let Some(hips) = corner {
                            let ahead = by.hips - hips;
                            let turned = feet.turned + wrap((-ahead.x).atan2(-ahead.z) - feet.turned);
                            let round = Key { through: true, ..Key::standing(hips, hips + Vec3::Y * STAND_EYE, turned) };
                            keys.push(at(round, walk(&feet, &round)));
                            from = round;
                        }
                        keys.push(at(by, walk(&from, &by)));
                        keys.extend(climb.map(|c| at(c, BOARD_OVER.0)));
                        keys.extend([at(way, BOARD_OVER.0), at(sat, BOARD_OVER.1)]);
                    }
                    (false, true) => {
                        keys.extend([sat, at(way, BOARD_OVER.1)]);
                        keys.extend(climb.map(|c| at(c, BOARD_OVER.0)));
                        keys.push(at(feet, BOARD_OVER.0));
                    }
                }
            }
            // No side to go by (out, with no room by either; onto the
            // motorcycle from over it): straight there.
            None if out => keys.extend([sat, Key { time: BOARD_STRAIGHT, ..feet }]),
            None => keys.extend([feet, Key { time: BOARD_STRAIGHT, ..sat }]),
        }
        let count = keys.len().min(KEYS);
        let side = side.unwrap_or(if stand.x < 0.0 { -1.0 } else { 1.0 });
        Boarding { out, t: 0.0, side, seat, keys: std::array::from_fn(|k| keys[k.min(count - 1)]), count }
    }

    /// Done at once (going too fast to be at it a moment longer).
    fn hurry(&mut self) {
        self.t = 1.0;
    }

    /// How long it all takes (s).
    fn total(&self) -> f32 {
        self.keys[1..self.count].iter().map(|k| k.time).sum::<f32>().max(1e-3)
    }

    /// Where it's got to, between two of its moments: on a curve through
    /// them all, at rest at each one it stops at and going through each of
    /// the others as fast as takes it from the one before to the one after
    /// in the time between (so nothing about it starts or stops short, or
    /// turns a corner, but where it's meant to stand a moment).
    fn at(&self) -> Key {
        let n = self.count;
        if self.t >= 1.0 {
            return self.keys[n - 1];
        }
        let mut left = self.t.clamp(0.0, 1.0) * self.total();
        for k in 1..n {
            let (from, to) = (&self.keys[k - 1], &self.keys[k]);
            if left > to.time && k + 1 < n {
                left -= to.time;
                continue;
            }
            // How fast each number's changing through moment `i` (a second).
            let speed = |i: usize| -> [f32; 10] {
                if !self.keys[i].through || i == 0 || i + 1 >= n {
                    return [0.0; 10];
                }
                let (before, after) = (self.keys[i - 1].numbers(), self.keys[i + 1].numbers());
                let time = (self.keys[i].time + self.keys[i + 1].time).max(1e-4);
                std::array::from_fn(|j| (after[j] - before[j]) / time)
            };
            let time = to.time.max(1e-4);
            let u = (left / time).clamp(0.0, 1.0);
            let (a, b, va, vb) = (from.numbers(), to.numbers(), speed(k - 1), speed(k));
            let (u2, u3) = (u * u, u * u * u);
            let (h00, h10, h01, h11) = (2.0 * u3 - 3.0 * u2 + 1.0, u3 - 2.0 * u2 + u, 3.0 * u2 - 2.0 * u3, u3 - u2);
            return to.with(std::array::from_fn(|j| h00 * a[j] + h10 * time * va[j] + h01 * b[j] + h11 * time * vb[j]));
        }
        self.keys[0]
    }

    /// How far sat down.
    fn sitting(&self) -> f32 {
        self.at().sitting
    }

    /// Where it ends (the last of its moments).
    fn last(&self) -> &Key {
        &self.keys[self.count - 1]
    }

    /// `seat` (in `v`) as it is this far through: the hips and the eyes
    /// where this moment has them; the body upright standing by (turned as
    /// it stands there), coming to the vehicle's lean (and the view tipping
    /// with it) as it bends in at the doorway and sits down (so it goes in
    /// under the roof of one lying on a slope as it does on the level); in
    /// third person the camera going from behind the body (`afoot` m
    /// behind, as on foot) to behind the vehicle.
    fn seat(&self, v: &Vehicle, mut seat: Seat, afoot: f32) -> Seat {
        let key = self.at();
        // (Getting off the skateboard partway through a kickflip, from up off
        // it as they hop.)
        let hop = Vec3::Y * v.hop().0 * key.sitting;
        let place = |p: Vec3| v.pos + v.shown() * (p + hop);
        (seat.hips, seat.eye) = (place(key.hips), place(key.eye));
        let through = self.t * self.t * (3.0 - 2.0 * self.t);
        let driving = if self.out { 1.0 - through } else { through };
        seat.pivot = (seat.eye + v.up() * PIVOT).lerp(seat.pivot, driving);
        seat.distance = afoot + (seat.distance - afoot) * driving;
        seat.rot = v.heading().slerp(seat.rot, key.sitting.max(key.stoop));
        (seat.turned, seat.sitting, seat.stoop) = (key.turned, key.sitting, key.stoop);
        // (The head turned back round to look ahead along the skateboard as
        // they get onto it: walking up to it, it faces the way they go.)
        seat.look *= key.sitting;
        seat
    }

    /// How far open the door it goes through is (0 to 1 of how wide it
    /// opens for this).
    fn door(&self) -> f32 {
        self.at().door
    }
}

#[derive(Resource)]
pub struct VehicleAssets {
    /// Per kind: its model's parts (and after them, the arthropod's as it
    /// was first drawn: [`DRAWN_LOOKS`]); its wheels' tyres (a front one's
    /// and a back one's: the motorcycle's back one has the sprocket) and rim.
    looks: Vec<Vec<Look>>,
    wheels: [[Handle<Mesh>; 2]; 6],
    rims: [Handle<Mesh>; 6],
    /// The helicopter's main rotor's hub, one of its blades, its tail rotor.
    rotor: Handle<Mesh>,
    blade: Handle<Mesh>,
    tail: Handle<Mesh>,
    base: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
    lamps: Handle<StandardMaterial>,
    /// A lamp that isn't lit (its lens, in its own colour; a light on the
    /// dashboard, all but black); one gone dark; a shard of glass (a unit
    /// box, scaled to its size).
    lens: Handle<StandardMaterial>,
    unlit: Handle<StandardMaterial>,
    dark: Handle<StandardMaterial>,
    shard: Handle<Mesh>,
    /// Each paint new, worn and battered; and what a wreck's burnt to.
    paints: Vec<[Handle<StandardMaterial>; 3]>,
    charred: Handle<StandardMaterial>,
    /// A gauge's needle, a dial's radius long (pointing up, facing +z).
    needle: Handle<Mesh>,
    /// Per kind, its wreck's pieces: each one's mesh (in the vehicle's
    /// frame), its middle and how far it reaches.
    wreck: [Vec<(Handle<Mesh>, Vec3, Vec3)>; 6],
    /// The arthropod's legs (as it usually is, and as first drawn): a
    /// thigh, from its hip along z to its knee, and a shin, from its knee
    /// along z to the tip of its foot (each hinged about its x); the flash
    /// at a turret's muzzle.
    legs: [[Handle<Mesh>; 2]; 2],
    flash: Handle<Mesh>,
}

impl VehicleAssets {
    /// Each kind's doors (in [`Kind::ALL`]'s order) on their way open, as
    /// wide as getting in by them opens them: a third, two thirds and all
    /// the way. Boxes in its frame, each round a door as it is shut, turned
    /// about its hinge. What's kept clear where they're parked
    /// ([`Vehicle::doors_clear`]).
    pub fn swings(&self) -> Vec<Vec<Solid>> {
        Kind::ALL
            .iter()
            .map(|&kind| {
                let mut rows: Vec<usize> = kind.seats().iter().map(|s| s.row).collect();
                rows.sort();
                rows.dedup();
                let mut swings = Vec::new();
                for side in [-1.0, 1.0] {
                    // (The front one for the front seats, the back one for
                    // those behind, as getting in opens them.)
                    let mut doors: Vec<&Look> = self.looks[kind as usize].iter().filter(|l| l.role == Role::Door(side)).collect();
                    doors.sort_by(|a, b| a.pivot.z.total_cmp(&b.pivot.z));
                    for &row in &rows {
                        let (Some(wide), Some(door)) = (kind.doorway(row).door, doors.get(row).or(doors.first())) else { continue };
                        for share in [1.0 / 3.0, 2.0 / 3.0, 1.0] {
                            let turn = Quat::from_axis_angle(Vec3::Y * side, wide * share);
                            let swing = Solid { at: door.pivot + turn * (door.middle - door.pivot), half: door.half, turn };
                            if !swings.contains(&swing) {
                                swings.push(swing);
                            }
                        }
                    }
                }
                swings
            })
            .collect()
    }

    /// What a lamp `half` in size (its half size) is made of while it isn't
    /// lit: its lens; the smallest (the lights on a dashboard), all but
    /// black.
    fn off(&self, half: Vec3) -> &Handle<StandardMaterial> {
        if half.max_element() > SPECK { &self.lens } else { &self.unlit }
    }
}

/// A part of a kind's model, as made: what it is, where it turns about, a
/// mesh for each layer it has (body in its own colours, paintwork tinted
/// by the paint, glass, lamps; about the pivot), its middle and half size.
struct Look {
    role: Role,
    pivot: Vec3,
    meshes: [Option<Handle<Mesh>>; 4],
    middle: Vec3,
    half: Vec3,
    hinge: Option<(Vec3, f32)>,
    /// Places on its glass (in the vehicle's frame), and which way the glass
    /// faces out there: where its shards fly from.
    glass: Vec<(Vec3, Vec3)>,
}

/// Paints, and which suit each kind.
const PAINTS: [[u8; 3]; 11] = [
    [196, 32, 38],
    [36, 84, 170],
    [200, 202, 206],
    [236, 236, 230],
    [30, 30, 34],
    [92, 108, 60],
    [190, 168, 118],
    [240, 186, 30],
    [232, 110, 30],
    [40, 120, 80],
    [70, 206, 200],
];
const SUITS: [&[usize]; 6] = [&[0, 1, 4, 8], &[0, 1, 2, 3, 4, 9], &[5, 6, 4, 0], &[7, 0, 1, 3], &[0, 1, 2, 3, 4, 7, 8, 9], &[0, 1, 4, 7, 8, 9, 10]];

pub struct VehiclePlugin;

impl Plugin for VehiclePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Driving>()
            .add_systems(Startup, load)
            .add_systems(
                Update,
                (park.run_if(resource_exists_and_changed::<CurrentWorld>), drive).chain().after(crate::hands::GrabSet).before(PlayerSet),
            )
            .add_systems(Update, (register, jostle, ride_along, carry, gunnery, animate, stride).chain().after(PhysicsSet).before(WeaponSet))
            .add_systems(Update, wear.after(WeaponSet));
    }
}

/// The vehicles' boxes after the cubes' among the world's moving boxes;
/// rays go through the one being driven (its driver is inside it, seeing
/// and shooting out), but it shoves creatures as the others do.
fn put_back(world: &mut CollisionWorld, cubes: &mut Props, driven: Option<Entity>, rides: impl Iterator<Item = (Entity, Vehicle)>) {
    world.boxes_mut().truncate(cubes.count());
    world.skip = 0..0;
    cubes.riders.clear();
    for (e, v) in rides {
        let from = world.boxes().len();
        world.boxes_mut().extend(v.boxes());
        cubes.riders.resize(world.boxes().len() - cubes.count(), e);
        if Some(e) == driven {
            world.skip = from..world.boxes().len();
        }
    }
}

/// Once the cubes have moved (and rebuilt the world's boxes), the vehicles'
/// go back in.
pub(crate) fn register(driving: Res<Driving>, mut cubes: ResMut<Props>, mut world: ResMut<CollisionWorld>, rides: Query<(Entity, &Ride)>) {
    put_back(&mut world, &mut cubes, driving.vehicle, rides.iter().map(|(e, r)| (e, r.v.clone())));
}

/// After the step: whoever's in each seat of each vehicle (or would be)
/// thrown about in it as it's gone ([`Sway`]).
fn jostle(time: Res<Time>, game: Res<GameState>, mut rides: Query<&mut Ride>) {
    let dt = if game.simulating() { time.delta_secs() } else { 0.0 };
    for mut ride in &mut rides {
        let Ride { v, sways, .. } = &mut *ride;
        sways.resize(v.kind.seats().len(), Sway::default());
        for (k, sway) in sways.iter_mut().enumerate() {
            sway.feel(v, k, dt);
        }
    }
}

/// Parked near the start of a new open-air world, if the settings say so
/// (clear of what the world's built of, as well as of the world).
fn park(
    mut commands: Commands,
    current: Option<Res<CurrentWorld>>,
    mut world: ResMut<CollisionWorld>,
    assets: Option<Res<VehicleAssets>>,
    mut rng: ResMut<crate::enemies::CreatureRng>,
) {
    let (Some(current), Some(assets)) = (current, assets) else { return };
    let Level::Procedural(w) = &current.level else { return };
    if !current.settings.procedural.vehicles || !w.park {
        return;
    }
    let start = w.nav.nodes[w.start as usize];
    let before = world.boxes().len();
    world.boxes_mut().extend(w.build.pieces.iter().map(|p| p.obb()));
    let spots = parking(&mut world, start, w.facing, &Kind::parked_in(current.settings.procedural.kind), &assets.swings());
    world.boxes_mut().truncate(before);
    for (kind, pos, rot) in spots {
        spawn(&mut commands, &assets, Vehicle::stood(kind, pos, rot, &world.pull), &mut rng.0);
    }
}

/// A vehicle of `kind`'s model standing still, at rest, in the first paint
/// that suits it, facing -z, every part of it on `layers` (they aren't
/// passed down): for a picture of it. Its root.
pub fn still_model(commands: &mut Commands, assets: &VehicleAssets, kind: Kind, layers: &bevy::camera::visibility::RenderLayers) -> Entity {
    let k = kind as usize;
    let root = commands.spawn((Transform::default(), Visibility::default(), layers.clone())).id();
    let materials = [&assets.base, &assets.paints[SUITS[k][0]][0], &assets.glass, &assets.lamps];
    let mut part = |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, tf: Transform, on: Entity| {
        commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), tf, ChildOf(on), layers.clone())).id()
    };
    for look in &assets.looks[k] {
        for (n, mesh) in look.meshes.iter().enumerate() {
            if let Some(mesh) = mesh {
                part(mesh, materials[n], Transform::from_translation(look.pivot), root);
            }
        }
    }
    let v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
    let s = v.spec();
    for (n, &(x, z)) in s.wheels.iter().enumerate() {
        let wheel = part(&assets.wheels[k][(n >= s.wheels.len() / 2) as usize], &assets.base, Transform::from_xyz(x, s.wheel.0, z), root);
        part(&assets.rims[k], &assets.base, Transform::default(), wheel);
    }
    if kind == Kind::Helicopter {
        let main = part(&assets.rotor, &assets.base, Transform::from_translation(HUB), root);
        for k in 0..BLADES {
            part(&assets.blade, &assets.base, v.blade(k), main);
        }
        part(&assets.tail, &assets.base, Transform::from_translation(TAIL_HUB), root);
    }
    // (The arthropod up on its legs, as it stands.)
    if kind.walks() {
        for k in 0..6 {
            let (_, stand, _) = leg(k);
            let (upper, lower) = leg_pose(k, Vec3::new(stand.x, -STANCE.1, stand.y));
            part(&assets.legs[0][0], &assets.base, upper, root);
            part(&assets.legs[0][1], &assets.base, lower, root);
        }
    }
    root
}

/// Put a vehicle in the world, in a paint that suits it (the arthropod, one
/// in so many, as it was first drawn: [`DRAWN_ONE_IN`]).
pub fn spawn(commands: &mut Commands, assets: &VehicleAssets, v: Vehicle, rng: &mut Rng) -> Entity {
    spawn_as(commands, assets, v, rng, None)
}

/// As [`spawn`]; the arthropod as it was first drawn or not as `drawn` says,
/// if it does.
pub fn spawn_as(commands: &mut Commands, assets: &VehicleAssets, v: Vehicle, rng: &mut Rng, drawn: Option<bool>) -> Entity {
    let k = v.kind as usize;
    let drawn = v.kind.walks() && drawn.unwrap_or_else(|| rng.below(DRAWN_ONE_IN) == 0);
    let suits = SUITS[k];
    let paint = if drawn { DRAWN_PAINT } else { suits[rng.below(suits.len())] };
    let look = if drawn { DRAWN_LOOKS } else { k };
    let placed = Transform::from_translation(v.pos).with_rotation(v.shown());
    let root = commands.spawn((MazeEntity, placed, Visibility::default())).id();
    // Each part at its pivot, its layers on it.
    let materials = [&assets.base, &assets.paints[paint][0], &assets.glass, &assets.lamps];
    let mut pieces = Vec::new();
    for look in &assets.looks[look] {
        let entity = commands.spawn((Transform::from_translation(look.pivot), Visibility::default(), ChildOf(root))).id();
        // (A lamp starts unlit: [`animate`] lights it.)
        let lamp = matches!(look.role, Role::Lamp(_));
        let layers = std::array::from_fn(|n| {
            let mesh = look.meshes[n].clone()?;
            let material = if lamp && n == LAMPS { assets.off(look.half) } else { materials[n] };
            Some(commands.spawn((Mesh3d(mesh), MeshMaterial3d(material.clone()), Transform::default(), ChildOf(entity))).id())
        });
        pieces.push(Piece::new(look, entity, layers));
    }
    // The light in the roof, under its lamp.
    let glow = pieces.iter().find(|p| p.role == Role::Lamp(Lamp::Cabin)).map(|p| {
        // (It doesn't reach the ground under the car: nothing's in its way.)
        let light = PointLight { intensity: 0.0, range: 1.6, color: Color::srgb(1.0, 0.94, 0.8), shadow_maps_enabled: false, ..default() };
        commands.spawn((light, Transform::from_translation(p.middle - Vec3::Y * 0.06), ChildOf(root))).id()
    });
    let mut part = |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, tf: Transform, on: Entity| {
        commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), tf, ChildOf(on))).id()
    };
    // The gauges' needles, on their dials (on the dashboard, as it moves:
    // the motorcycle's turn with its bars), at rest.
    let (dash, from) = pieces.iter().find(|p| p.role == Role::Lamp(Lamp::Dash)).map_or((root, Vec3::ZERO), |p| (p.entity, p.pivot));
    let face = dial_face(v.kind);
    let needles = DIALS[k]
        .iter()
        .map(|&(at, r, dial)| {
            let tf = Transform::from_translation(at + face * Vec3::Z * 0.022 - from).with_rotation(face * Quat::from_rotation_z(SWEEP)).with_scale(Vec3::splat(r));
            (part(&assets.needle, &assets.lamps, tf, dash), dial, -SWEEP)
        })
        .collect();
    let s = v.spec();
    let fronts = s.wheels.len() / 2;
    let wheels: Vec<Entity> = (0..s.wheels.len()).map(|n| part(&assets.wheels[k][(n >= fronts) as usize], &assets.base, Transform::from_translation(v.hub(n)), root)).collect();
    let rims = wheels
        .iter()
        .zip(s.wheels)
        .map(|(&wheel, &(x, z))| {
            let entity = part(&assets.rims[k], &assets.base, Transform::default(), wheel);
            let (middle, half) = (Vec3::new(x, s.wheel.0, z), Vec3::new(s.wheel.1 * 0.5, s.wheel.0, s.wheel.0));
            Rim { entity, middle, half, harm: 0.0, off: false }
        })
        .collect();
    let rotors = (v.kind == Kind::Helicopter).then(|| {
        let main = part(&assets.rotor, &assets.base, Transform::from_translation(HUB), root);
        let tail = part(&assets.tail, &assets.base, Transform::from_translation(TAIL_HUB), root);
        (main, tail)
    });
    let blades = match rotors {
        Some((main, _)) => (0..BLADES).map(|k| part(&assets.blade, &assets.base, v.blade(k), main)).collect(),
        None => Vec::new(),
    };
    // The arthropod's legs (folded, as it lies), and the flash at each of
    // its turrets' muzzles (there all along, all but nothing while it isn't
    // firing: so it shows the first time it is).
    let legs = match v.kind.walks() {
        true => (0..6)
            .map(|k| {
                let (upper, lower) = leg_pose(k, v.rot.inverse() * (v.feet[k].at - v.pos));
                let thigh = part(&assets.legs[drawn as usize][0], &assets.base, upper, root);
                let shin = part(&assets.legs[drawn as usize][1], &assets.base, lower, root);
                Leg { thigh, shin, stepping: false }
            })
            .collect(),
        false => Vec::new(),
    };
    let flashes = (0..2)
        .filter_map(|k| pieces.iter().find(|p| p.role == Role::Turret(k)))
        .map(|p| (part(&assets.flash, &assets.lamps, Transform::from_translation(Vec3::NEG_Z * BARREL).with_scale(Vec3::splat(1e-4)), p.entity), 0.0))
        .collect();
    // A light from each headlight (the helicopter's searchlight), on while
    // it's driven.
    let (at, down): (&[Vec3], f32) = match v.kind {
        Kind::Motorcycle => (&[Vec3::new(0.0, 0.98, -0.7)], 0.1),
        Kind::Sedan => (&[Vec3::new(-0.61, 0.79, -2.29), Vec3::new(0.61, 0.79, -2.29)], 0.1),
        Kind::Jeep => (&[Vec3::new(-0.55, 1.02, -2.12), Vec3::new(0.55, 1.02, -2.12)], 0.1),
        Kind::Helicopter => (&[SEARCHLIGHT.0 + Quat::from_rotation_x(-SEARCHLIGHT.1) * Vec3::NEG_Z * 0.085], SEARCHLIGHT.1),
        Kind::Arthropod => (&SPOTLIGHTS, 0.15),
        Kind::Skateboard => (&[], 0.0),
    };
    let lamp = SpotLight { intensity: 0.0, range: 50.0, outer_angle: 0.6, inner_angle: 0.35, shadow_maps_enabled: false, ..default() };
    let aim = |at: Vec3| Transform::from_translation(at).with_rotation(Quat::from_rotation_x(-down));
    let lights = at.iter().map(|&at| commands.spawn((lamp, aim(at), ChildOf(root))).id()).collect();
    let ride = Ride {
        v,
        controls: Controls::default(),
        driven: false,
        wheels,
        rotors,
        blades,
        lights,
        struck: Vec::new(),
        dust: 0.0,
        needles,
        health: 1.0,
        wrecked: None,
        fumes: 0.0,
        blow: None,
        pieces,
        rims,
        paint,
        was: Vec3::ZERO,
        lamps: true,
        signal: 0.0,
        aim: 0.0,
        blink: 0.0,
        cabin: 0.0,
        glow,
        puff: 0.0,
        legs,
        flashes,
        gun: 0,
        reload: 0.0,
        look,
        crew: Vec::new(),
        player: None,
        sways: Vec::new(),
    };
    commands.entity(root).insert(ride).id()
}

/// The body `p` going into a vehicle whose frame is `frame`
/// ([`Vehicle::frame`]): that's its frame while it's in it, its heading and
/// the view's yaw and pitch angles in it, the view looking just as it was.
/// (In a level world, they're the same frame already.)
fn take_frame(p: &mut Player, frame: Frame) {
    if p.frame == frame {
        return;
    }
    let look = p.frame.look(p.yaw, p.pitch) * Vec3::NEG_Z;
    p.heading = frame.yaw(p.frame.facing(p.heading));
    (p.yaw, p.pitch) = (frame.yaw(look), frame.rise(look).clamp(-1.0, 1.0).asin());
    p.frame = frame;
}

/// The body `p` out of a seat of `v`, stood with its middle at `at` going
/// at `vel` ([`Player::alight`]): its frame (the vehicle's, while it sat
/// in it) set upright for there, facing as the vehicle does.
fn step_out(p: &mut Player, world: &CollisionWorld, v: &Vehicle, at: Vec3, vel: Vec3) {
    p.frame = v.frame;
    p.frame.snap(world.pull.up(at));
    p.alight(at, v.yaw_in(p.frame), vel);
}

/// What the keys ask a vehicle to do, handling as the settings say (Z and
/// X change gear by hand if they say so; A and D steer unless the vehicle
/// steers itself where the camera looks). Space: the handbrake; the
/// skateboard's kickflip, as it's pressed.
fn controls(keys: &ButtonInput<KeyCode>, kind: Kind, settings: &PlayerSettings) -> Controls {
    let pressed = |k: &[KeyCode]| keys.any_pressed(k.iter().copied());
    let axis = |plus: &[KeyCode], minus: &[KeyCode]| pressed(plus) as u8 as f32 - pressed(minus) as u8 as f32;
    let up = pressed(&[KeyCode::Space]);
    let board = kind == Kind::Skateboard;
    Controls {
        throttle: axis(&[KeyCode::KeyW, KeyCode::ArrowUp], &[KeyCode::KeyS, KeyCode::ArrowDown]),
        steer: axis(&[KeyCode::KeyD, KeyCode::ArrowRight], &[KeyCode::KeyA, KeyCode::ArrowLeft]),
        lift: up as u8 as f32 - pressed(&[KeyCode::KeyC, KeyCode::ControlLeft, KeyCode::ControlRight]) as u8 as f32,
        handbrake: up && !matches!(kind, Kind::Helicopter | Kind::Arthropod | Kind::Skateboard),
        flip: board && keys.just_pressed(KeyCode::Space),
        boost: pressed(&[KeyCode::ShiftLeft, KeyCode::ShiftRight]),
        shift: keys.just_pressed(KeyCode::KeyX) as i8 - keys.just_pressed(KeyCode::KeyZ) as i8,
        manual: settings.manual_gears,
        handling: settings.handling,
        stick: stick(settings),
        indicate: settings.auto_indicators,
        turn: 0.0,
        pitch: 0.0,
        kneel: false,
    }
}

/// How hard the wheels pull towards the surface they're on, as the
/// settings say (0: not at all).
fn stick(settings: &PlayerSettings) -> f32 {
    if settings.sticky_wheels { settings.sticky_strength } else { 0.0 }
}

/// How near the player (walking) is to a vehicle's boxes.
fn reach(player: &Player, v: &Vehicle) -> f32 {
    let (a, b) = (player.pos - player.up() * HALF, player.pos + player.up() * HALF);
    v.boxes().map(|o| {
        let (p, q) = closest_segment_box(a, b, &o);
        p.distance(q)
    })
    .fold(f32::INFINITY, f32::min)
}

/// Getting in and out (E), and what each vehicle is asked to do this
/// frame (the simulation moves them: [`crate::props`]). What came of the
/// last step: whoever's driving into a wall, fast, feels it; creatures
/// driven into get hurt and thrown.
#[allow(clippy::too_many_arguments)]
fn drive(
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    game: Res<GameState>,
    current: Option<Res<CurrentWorld>>,
    mut world: ResMut<CollisionWorld>,
    mut player: ResMut<Player>,
    mut driving: ResMut<Driving>,
    mut rides: Query<(Entity, &mut Ride)>,
    mut creatures: Query<(Entity, &mut Creature)>,
    mut combat: ResMut<Combat>,
    mut effects: ResMut<Effects>,
    (settings, mut sfx, hands, grip): (Res<PlayerSettings>, ResMut<Sfx>, Res<crate::hands::Hands>, Res<Grip>),
    cfg: Res<crate::enemies::EnemySettings>,
) {
    let dt = time.delta_secs().min(0.05);
    if let Some((_, left)) = &mut driving.note {
        *left -= dt;
        if *left <= 0.0 {
            driving.note = None;
        }
    }
    // The vehicle went (with the world, or removed), or the driver did (back
    // to life somewhere else).
    if driving.vehicle.is_some_and(|e| rides.get(e).is_err()) || player.seat.is_none() {
        driving.vehicle = None;
        player.seat = None;
        driving.boarding = None;
    }
    if driving.vehicle.is_none() {
        driving.kneeling = false;
    }
    // (Each knows which seat the player's in, if they're in it.)
    for (e, mut ride) in &mut rides {
        let seat = (driving.vehicle == Some(e)).then_some(driving.seat);
        if ride.player != seat {
            ride.player = seat;
        }
    }
    if !game.playing() || dt <= 0.0 {
        return;
    }

    // Who'd ride with whom: those on the same side (the player with the
    // allies), and those on no side with no one.
    let sides: Vec<(Entity, Side)> = creatures.iter().map(|(e, c)| (e, c.brain.side)).collect();
    let welcome = |r: &Ride, side: Side| {
        let friend = |other: Side| other == side && !side.hostile(other);
        (r.player.is_none() || friend(Side::Ally)) && r.crew.iter().all(|c| sides.iter().any(|(e, s)| *e == c.who && friend(*s)))
    };

    // E: out of this one, or into the nearest in reach, into a seat free in
    // it (the one [`choose_seat`] picks).
    // (A wreck's no good to anyone; nor one those not on their side are in.)
    let near = (player.mode != MoveMode::Noclip)
        .then(|| {
            let whole = rides.iter().filter(|(_, r)| r.wrecked.is_none() && welcome(r, Side::Ally));
            whole.map(|(e, r)| (e, reach(&player, &r.v))).filter(|(_, d)| *d < 1.6).min_by(|a, b| a.1.total_cmp(&b.1))
        })
        .flatten();
    let near_ride = near.and_then(|(e, _)| rides.get(e).ok()).filter(|_| driving.vehicle.is_none());
    let open: Vec<usize> = near_ride.map_or(Vec::new(), |(_, r)| r.open_seats().collect());
    let pick = near_ride.and_then(|(_, r)| choose_seat(&r.v, &open, player.pos, Some(player.sight()), settings.seat_pick));
    driving.others = open.len() > 1;
    driving.near = near_ride.map(|(_, r)| r.v.kind);
    driving.door = near_ride.is_some_and(|(_, r)| r.v.way_in(player.pos).is_some());
    driving.place = match (driving.vehicle.and_then(|e| rides.get(e).ok()), near_ride) {
        (Some((_, r)), _) => r.v.kind.seats().get(driving.seat).map(|s| s.name),
        (None, Some((_, r))) => pick.map(|k| r.v.kind.seats()[k].name),
        (None, None) => None,
    };
    let lid = near_ride.and_then(|(e, r)| r.lid_by(player.pos).map(|(k, open)| (e, k, open)));
    driving.lid = lid.and_then(|(e, k, open)| {
        let (_, r) = rides.get(e).ok()?;
        Some((if r.pieces[k].role == Role::Bonnet { "bonnet" } else { r.v.kind.boot() }, open))
    });
    (driving.health, driving.burning) = near_ride.map_or((1.0, false), |(_, r)| (r.health, r.burning()));
    driving.overturned = near_ride.is_some_and(|(_, r)| r.v.overturned() && !r.v.flipping());
    // (Unless E picked something up or put it down, or the free camera's
    // out: the body's left be.)
    // (Not lying limp, nor dead; nor getting in or out already.)
    let busy = player.limp || player.dead || driving.boarding.is_some() || driving.kneeling;
    if keys.just_pressed(KeyCode::KeyE) && !hands.took_e && player.free.is_none() && !busy {
        // Lying the wrong way up, near it or in it: turned back over.
        let upset = driving.vehicle.or(near.map(|(e, _)| e)).filter(|e| rides.get(*e).is_ok_and(|(_, r)| r.v.overturned() && !r.v.flipping()));
        match (upset, driving.vehicle) {
            (Some(e), _) => {
                if let Ok((_, mut ride)) = rides.get_mut(e) {
                    ride.v.flip();
                    sfx.play(Sound::GravityPunt);
                }
            }
            (None, Some(e)) => {
                let Ok((_, ride)) = rides.get(e) else { return };
                let (v, seat) = (&ride.v, driving.seat);
                // (Out of the arthropod: on a floor, it lets itself down
                // onto its belly first, and they get out once it's down; on
                // a wall or a ceiling, they let go and drop off it at once,
                // out over its rim, and it lets go too.)
                let floor = v.frame.rise(v.rot * Vec3::Y) > 0.6;
                if v.kind.walks() && floor && v.fold > 0.0 {
                    driving.kneeling = true;
                } else if v.kind.walks() && !floor {
                    let over = v.pos + v.rot * Vec3::new(0.0, v.spec().eye.y + 0.4, v.spec().hips.z);
                    match Some(over).filter(|at| v.room_at(&mut world, *at, seat)).or_else(|| v.way_out(&mut world, seat)) {
                        Some(at) => {
                            step_out(&mut player, &world, v, at, v.vel);
                            driving.vehicle = None;
                        }
                        None => driving.note = Some(("No room to get out".to_string(), 2.0)),
                    }
                    return;
                }
                if driving.kneeling {
                    return;
                }
                // Out the door (over the side) by the seat they're in,
                // unless it's going too fast for that: then at once.
                match v.way_out(&mut world, seat) {
                    Some(at) if v.vel.length() <= BOARD_SPEED => driving.boarding = Some(Boarding::new(v, seat, at, at + v.up() * EYE, v.yaw(), None, true)),
                    Some(at) => {
                        step_out(&mut player, &world, v, at, v.vel);
                        driving.vehicle = None;
                    }
                    None => driving.note = Some(("No room to get out".to_string(), 2.0)),
                }
            }
            (None, None) => {
                // By its nose or its tail: the bonnet, or the boot, opened
                // (to stay open) or shut. By one of its sides (a car isn't
                // got into over its nose or its tail), with room to stand at
                // the door there: in, to the seat picked. Onto the
                // motorcycle from anywhere: round to whichever side has
                // room, the nearer first; from over it, straight down onto
                // it.
                if let Some((e, k, open)) = lid {
                    if let Ok((_, mut ride)) = rides.get_mut(e) {
                        ride.pieces[k].held = !open;
                        let at = ride.v.pos + ride.v.rot * ride.pieces[k].middle;
                        sfx.cue(Sound::Door, Some(at), 0.8, if open { 0.8 } else { 1.15 });
                    }
                } else if let Some((e, _)) = near
                    && let Ok((_, ride)) = rides.get(e)
                    && let Some(side) = ride.v.way_in(player.pos)
                {
                    let v = &ride.v;
                    let slow = v.vel.length() <= BOARD_SPEED;
                    let over = v.over(player.pos);
                    let sides = if v.beside(player.pos).is_some() { vec![side] } else { vec![side, -side] };
                    let door = pick.filter(|_| !over).and_then(|seat| sides.into_iter().find_map(|side| v.door_spot(&mut world, side, player.pos, seat)));
                    if pick.is_none() {
                        driving.note = Some(("No seat free".to_string(), 2.0));
                    } else if slow && door.is_none() && !over {
                        let room = if v.kind.doorway(0).door.is_some() { "No room at the door" } else { "No room beside it" };
                        driving.note = Some((room.to_string(), 2.0));
                    } else if !v.room_to_stand(&mut world) {
                        driving.note = Some(("No room to stand on it".to_string(), 2.0));
                    } else if let Some(seat) = pick {
                        (driving.vehicle, driving.seat) = (Some(e), seat);
                        driving.heading = ride.v.yaw();
                        // (On foot from here: what was being ridden's let go
                        // of, the glider folded. A crouch is stood up out of
                        // on the way in: the body's middle is where it'd be
                        // standing.)
                        let p = &mut *player;
                        let eye = p.eye();
                        p.set_mode(MoveMode::Walk);
                        (p.sling, p.coast, p.dash, p.riding, p.hover, p.glider) = (None, false, 0.0, false, None, None);
                        let stand = p.pos + p.up() * p.crouch;
                        // (Its frame the body's from now on, the view
                        // looking as it looked.)
                        take_frame(p, ride.v.frame);
                        // To the door on this side, in through it and sat
                        // down, seated from the start; at once, if it's
                        // going too fast.
                        driving.boarding = slow.then(|| Boarding::new(&ride.v, seat, stand, eye, p.heading, door, false));
                        let sat = ride.v.seat_at(seat);
                        p.seat = Some(driving.boarding.map_or(sat, |b| b.seat(&ride.v, sat, settings.camera_distance)));
                        if let Ok((_, mut ride)) = rides.get_mut(e) {
                            ride.player = Some(seat);
                        }
                    }
                } else if near.is_none()
                    && let Some((_, r)) = rides.iter().find(|(_, r)| !r.crew.is_empty() && reach(&player, &r.v) < 1.6)
                {
                    let what = if r.driver().is_some() { "Someone's driving it" } else { "Someone's in it" };
                    driving.note = Some((what.to_string(), 2.0));
                }
            }
        }
    }

    // Creatures getting in: one that means to get into a vehicle that'll
    // take it, by its side and in reach, with room at the door there (onto
    // the motorcycle, from anywhere near), as the player does; seated from
    // the start, it goes in through the doorway ([`carry`]). Into the
    // driver's seat, if it means to drive and that's free; else (riding
    // along, or someone's got there first) the nearest other free, with
    // its own side in it (or no one).
    for (who, mut c) in creatures.iter_mut().filter(|_| cfg.drive) {
        let b = &mut c.brain;
        let Some(e) = b.mount.filter(|_| b.vehicle.is_none() && b.alive() && !b.limp && !b.held && b.carried.is_none()) else { continue };
        let Ok((_, mut ride)) = rides.get_mut(e) else { continue };
        let ride = &mut *ride;
        let v = &ride.v;
        let fit = grip.held() != Some(e) && ride.wrecked.is_none() && v.frame.rise(v.rot * Vec3::Y) > 0.6 && welcome(ride, b.side);
        let open: Vec<usize> = ride.open_seats().collect();
        let others: Vec<usize> = open.iter().copied().filter(|k| *k > 0).collect();
        let seat = if !b.passenger && open.contains(&0) { Some(0) } else { choose_seat(v, &others, b.body.pos, None, SeatPick::Nearest) };
        let Some(seat) = seat.filter(|_| fit) else { continue };
        let Some(side) = v.way_in(b.body.pos).filter(|_| reach(&b.body, v) < 1.2 && v.vel.length() <= BOARD_SPEED) else { continue };
        let over = v.over(b.body.pos);
        let sides = if v.beside(b.body.pos).is_some() { vec![side] } else { vec![side, -side] };
        let door = if over { None } else { sides.into_iter().find_map(|side| v.door_spot(&mut world, side, b.body.pos, seat)) };
        if (door.is_none() && !over) || !v.room_to_stand(&mut world) {
            continue;
        }
        let (at, eye) = (b.body.pos, b.eye());
        take_frame(&mut b.body, v.frame);
        let boarding = Boarding::new(v, seat, at, eye, b.body.yaw, door, false);
        b.got_in(e, boarding.seat(v, v.seat_at(seat), 0.0), seat > 0);
        ride.crew.push(Crew::new(who, seat, Some(boarding)));
        sfx.cue(Sound::Door, Some(v.pos + v.up()), 0.7, 1.0);
    }
    // (Those on their way to ride along in each, and where they are: its
    // driver waits a while for them.)
    let coming: Vec<(Entity, Vec3)> = creatures
        .iter()
        .filter(|(_, c)| c.brain.passenger && c.brain.vehicle.is_none() && c.brain.alive())
        .filter_map(|(_, c)| c.brain.mount.map(|m| (m, c.brain.body.pos)))
        .collect();

    // Who can be run into (the player, unless in a vehicle; creatures, but
    // those in one), and how they're moving.
    // (And where each of them is, how far round it, and on whose side: for
    // creatures driving to keep clear of those they wouldn't go after.)
    let mut boxes = Vec::new();
    let mut bodies: Vec<(Who, crate::enemies::Side, Vec3, f32)> = Vec::new();
    if player.seat.is_none() && player.mode != MoveMode::Noclip {
        boxes.push((Hitbox::player(&player), player.vel));
        bodies.push((Who::Player, crate::enemies::Side::Ally, player.pos, RADIUS));
    }
    for (e, c) in &creatures {
        if c.brain.alive() && !c.brain.in_vehicle() {
            let mut own = Vec::new();
            c.brain.hitboxes(Who::Creature(e), &mut own);
            boxes.extend(own.into_iter().map(|h| (h, c.brain.body.vel)));
            bodies.push((Who::Creature(e), c.brain.side, c.brain.body.pos, c.brain.species.girth() * 0.5));
        }
    }
    // (Off the bottom of the world, gone; unless the settings say it falls
    // on.)
    let limit = match settings.out_of_bounds {
        crate::OutOfBounds::Nothing => f32::NEG_INFINITY,
        _ => current.as_ref().map_or(f32::NEG_INFINITY, |c| c.fall_limit()),
    };
    for (e, mut ride) in &mut rides {
        let ride = &mut *ride;
        // (In it, and in the driver's seat.)
        let mine = driving.vehicle == Some(e);
        let driven = mine && driving.seat == 0;
        // Into something solid, fast: it's dented on the side that hit;
        // whoever's in it feels it, half as much as a fall that fast; and
        // it's heard.
        let crash = ride.v.crash;
        if crash > CRASH_SAFE {
            ride.harm_at((crash - CRASH_SAFE).powi(2) * CRASH_WEAR, ride.v.crashed_at(), &settings);
        }
        let felt = 0.5 * combat::fall_damage(crash, &settings);
        if mine {
            combat.hurt_through(felt);
        }
        for crew in ride.crew.iter().filter(|_| felt > 0.0) {
            if let Ok((_, mut c)) = creatures.get_mut(crew.who) {
                c.brain.harm(0, felt);
            }
        }
        if crash > 3.5 {
            let v = &ride.v;
            sfx.cue(Sound::Crash, Some(v.pos + v.up()), (crash / 16.0).clamp(0.25, 1.3), (1.2 - crash / 60.0).clamp(0.7, 1.2));
        }
        // What it's asked to do this frame.
        // (Not while getting in or out.)
        // The arthropod let down on its belly to be got out of: out of it
        // now, by the door.
        if driven && driving.kneeling && ride.v.fold == 0.0 {
            driving.kneeling = false;
            let v = &ride.v;
            match v.way_out(&mut world, 0) {
                Some(at) => driving.boarding = Some(Boarding::new(v, 0, at, at + v.up() * EYE, v.yaw(), None, true)),
                None => driving.note = Some(("No room to get out".to_string(), 2.0)),
            }
        }
        // The creatures in it. One driving it: going where it means to, or
        // stopping to get out (the helicopter landing first, the arthropod
        // letting itself down; off a wall, the arthropod's let go of at
        // once, out over its rim). (Nothing asked of it while anyone gets
        // in or out, nor while it waits a moment for those on their way to
        // ride along.) It keeps clear of those it wouldn't go after (but
        // whoever it's after: it runs them down). Those riding along: out
        // when they mean to be, once it's stopped.
        let mut npc = None;
        let boarding = (mine && driving.boarding.is_some()) || ride.crew.iter().any(|c| c.boarding.is_some());
        let v = &mut ride.v;
        let awaited = coming.iter().any(|(m, at)| *m == e && at.distance(v.pos) < WAIT.0);
        for crew in &mut ride.crew {
            let ask = creatures.get(crew.who).ok().map(|(_, c)| (c.brain.drive, c.brain.alight, c.brain.side, c.brain.quarry));
            let (goal, leave, side, quarry) = ask.unwrap_or((None, true, Side::None, None));
            let (seat, drives) = (crew.seat, crew.seat == 0);
            let leave = leave || (drives && crew.pilot.beaten) || !cfg.drive;
            if drives && v.kind.walks() {
                v.facing = v.yaw();
            }
            let still = v.vel.length() < 1.5 && (v.kind != Kind::Helicopter || v.grounded);
            let out = |v: &Vehicle, world: &mut CollisionWorld| v.way_out(world, seat).map(|at| Boarding::new(v, seat, at, at + v.up() * EYE, v.yaw(), None, true));
            let was = crew.boarding.is_some();
            if crew.boarding.is_none() && crew.out.is_none() {
                if crew.kneeling && v.fold == 0.0 {
                    crew.kneeling = false;
                    crew.boarding = out(v, &mut world);
                } else if leave && !crew.kneeling && v.kind.walks() && v.frame.rise(v.rot * Vec3::Y) <= 0.6 {
                    let over = v.pos + v.rot * Vec3::new(0.0, v.spec().eye.y + 0.4, v.spec().hips.z);
                    crew.out = Some(over).filter(|at| v.room_at(&mut world, *at, seat)).or_else(|| v.way_out(&mut world, seat));
                } else if leave && !crew.kneeling && still {
                    if drives && v.kind.walks() && v.fold > 0.0 {
                        crew.kneeling = true;
                    } else {
                        crew.boarding = out(v, &mut world);
                    }
                }
            }
            if !was && crew.boarding.is_some() {
                sfx.cue(Sound::Door, Some(v.pos + v.up()), 0.7, 0.9);
            }
            if !drives {
                continue;
            }
            let goal = goal.filter(|_| !leave);
            let waits = goal.is_some() && awaited && crew.waited < WAIT.1;
            crew.waited = if awaited { crew.waited + dt } else { 0.0 };
            let busy = boarding || crew.boarding.is_some() || crew.kneeling || waits;
            let clear: Vec<(Vec3, f32)> = bodies
                .iter()
                .filter(|(who, other, ..)| *who != Who::Creature(crew.who) && Some(*who) != quarry && !side.hostile(*other))
                .map(|(_, _, at, r)| (*at, *r))
                .collect();
            npc = Some((if busy { Controls::default() } else { v.autopilot(&mut world, goal, &clear, &mut crew.pilot, dt) }, busy));
        }
        let held = driven && player.free.is_none() && driving.boarding.is_none() && !driving.kneeling;
        let mut c = if held { controls(&keys, ride.v.kind, &settings) } else { npc.map_or_else(Controls::default, |(c, _)| c) };
        let walks = ride.v.kind.walks();
        if held && settings.steer_by_camera && !walks {
            c.steer = ride.v.steer_toward(player.yaw);
        }
        // (The arthropod turns to face where its driver looks, and tilts up
        // or down after it; let down on its belly while they get in or out.
        // Empty, its facing's its yaw: as it is when someone gets in. A
        // creature driving it turns it as it means to go.)
        if walks {
            if npc.is_none() {
                c.turn = if held { wrap(player.yaw - ride.v.facing) } else { 0.0 };
                c.pitch = if held { player.pitch } else { 0.0 };
            }
            c.kneel = (driven && (driving.boarding.is_some() || driving.kneeling)) || npc.is_some_and(|(_, busy)| busy);
            if !driven {
                ride.v.facing = ride.v.yaw();
            }
        }
        (c.handling, c.stick) = (settings.handling, stick(&settings));
        (ride.controls, ride.driven) = (c, driven || ride.driver().is_some());
        ride.v.begin(c);
        // Its horn (J: wildlife in earshot takes fright), and its lights'
        // switch (O).
        if held && keys.just_pressed(KeyCode::KeyJ) && !matches!(ride.v.kind, Kind::Helicopter | Kind::Arthropod | Kind::Skateboard) {
            let at = ride.v.pos + ride.v.rot * Vec3::new(0.0, 0.8, -1.5);
            sfx.cue(Sound::Horn, Some(at), 1.0, ride.v.kind.horn());
            for (_, mut c) in creatures.iter_mut().filter(|(_, c)| c.brain.alive() && c.brain.body.pos.distance(at) < HORN) {
                c.brain.startle(at);
            }
        }
        if held && keys.just_pressed(KeyCode::KeyO) {
            ride.lamps = !ride.lamps;
            sfx.cue(Sound::Flashlight, None, 0.8, if ride.lamps { 1.0 } else { 0.85 });
        }
        // (Paused, it stands still: no dust, no running into anyone.)
        if !game.simulating() {
            continue;
        }
        // Each tyre sliding (sideways, locked or spinning) kicks up dust
        // where it touches the ground.
        ride.dust -= dt;
        let v = &ride.v;
        if v.slide > 4.0 && ride.dust <= 0.0 {
            ride.dust = 0.05;
            for (k, &(x, z)) in v.spec().wheels.iter().enumerate().filter(|(k, _)| v.skids[*k] > 4.0) {
                effects.burst(Burst::Dust, v.pos + v.rot * Vec3::new(x, v.travel[k] + 0.05, z), v.up() - v.vel.normalize_or_zero() * 0.5);
            }
        }
        // Its exhaust: a puff now and then ticking over, more pulling away
        // and at each change of gear (not with the pipe under water).
        ride.puff -= dt;
        if ride.driven && ride.puff <= 0.0 && ride.wrecked.is_none()
            && let Some(pipe) = v.kind.exhaust()
        {
            let working = c.throttle != 0.0 && (v.speed().abs() < PUFF.1 || v.shifting > 0.0);
            ride.puff = if working { PUFF.0 } else { PUFF.2 };
            if v.wet < 0.2 && v.rev > 0.05 {
                effects.burst(Burst::Exhaust, v.pos + v.rot * pipe, v.rot * Vec3::Z + v.up() * 0.2);
            }
        }
        // Whoever it runs into fast gets hurt, and thrown (driven or not, as
        // by a prop; not while the gravity gun holds it).
        ride.struck.retain_mut(|(_, t)| {
            *t -= dt;
            *t > 0.0
        });
        let hits = if grip.held() == Some(e) { Vec::new() } else { ride.v.strikes(&boxes) };
        // (Run down by a creature driving it, it's that creature's doing.)
        let by = ride.driver().map_or(Who::Player, |c| Who::Creature(c.who));
        for (k, damage, throw) in hits {
            let (h, _) = boxes[k];
            if ride.struck.iter().any(|(w, _)| *w == h.who) {
                continue;
            }
            ride.struck.push((h.who, 0.6));
            let at = (h.a + h.b) * 0.5;
            match h.who {
                Who::Player => {
                    combat.hurt(damage * 0.5);
                    player.launch(throw * 0.6);
                    player.struck(at, throw * 0.6, throw * 0.6);
                    player.knocked |= throw.length() * 0.6 >= crate::gravity::KNOCK_SPEED;
                }
                Who::Creature(who) => {
                    let Ok((_, mut c)) = creatures.get_mut(who) else { continue };
                    c.brain.violent();
                    if c.brain.wound(h.part, damage, by) && by == Who::Player {
                        combat.kills += 1;
                    }
                    c.brain.struck(at, throw.normalize_or_zero(), damage, throw);
                    c.brain.knocked |= throw.length() >= crate::gravity::KNOCK_SPEED;
                    effects.impact(at, -throw.normalize_or_zero(), throw.normalize_or_zero(), Struck::Creature(h.side), false);
                    sfx.cry(c.brain.species, Cry::Hurt, at, 1.0);
                }
            }
            sfx.cue(Sound::Thud, Some(at), (damage / 60.0).clamp(0.4, 1.3), 0.8);
            // (Each one it hits holds it back a little.)
            let slowed = -ride.v.vel * 0.07;
            ride.v.knock(at, slowed);
        }
        if ride.v.pos.y < limit {
            commands.entity(e).despawn();
            if mine {
                // Down with it, out of the world: back to life as after a fall.
                player.seat = None;
                driving.vehicle = None;
            }
        }
    }
}

/// After the step: the driver sits where the seat is now, and sees from
/// there (or from behind); the HUD's numbers.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ride_along(
    time: Res<Time>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    mut world: ResMut<CollisionWorld>,
    mut player: ResMut<Player>,
    mut driving: ResMut<Driving>,
    mut rides: Query<&mut Ride>,
    mut cameras: Query<&mut Transform, With<MainCamera>>,
) {
    (driving.kind, driving.signals) = (None, Signals::default());
    let Some(mut ride) = driving.vehicle.and_then(|e| rides.get_mut(e).ok()) else { return };
    let walks = ride.v.kind.walks();
    // (The arthropod holds the view in its frame, about its facing: the
    // way it faces about its own up, the view not turning with it, as it
    // turns to face the view; nor tilting with it, as it tilts after it.
    // Upright, its facing's its yaw: brought round to that, the view's kept
    // where it looks.)
    if walks && player.seat.is_some() && ride.v.frame.rise(ride.v.untilt(ride.v.pos, ride.v.rot).1 * Vec3::Y) > 0.6 {
        let drift = wrap(ride.v.yaw() - ride.v.facing);
        if drift != 0.0 {
            ride.v.facing = wrap(ride.v.facing + drift);
            player.yaw += drift;
        }
    }
    let ride = &*ride;
    let v = &ride.v;
    let k = driving.seat;
    let mut seat = v.seat_at(k);
    let p = &mut *player;
    if p.seat.is_none() {
        return;
    }
    // Getting in or out: on through it; in, it's done; out, they're
    // standing beside it. (Going too fast for it, it's done at once.)
    let dt = if game.simulating() { time.delta_secs() } else { 0.0 };
    let mut settle = 0.0;
    if let Some(b) = &mut driving.boarding {
        let was = b.sitting();
        b.t = (b.t + dt / b.total()).min(1.0);
        if v.vel.length() > BOARD_SPEED {
            b.hurry();
        }
        // (Getting in: this much of what's left of the way to sat down.)
        if !b.out {
            settle = ((b.sitting() - was) / (1.0 - was).max(1e-4)).clamp(0.0, 1.0);
        }
        seat = b.seat(v, seat, settings.camera_distance);
        if b.t >= 1.0 {
            // (Where it's got to by now, if there's still room there; else
            // wherever there's room; else they stay put.)
            let out = b.out.then(|| v.pos + v.shown() * b.last().hips + v.up() * HIPS);
            let out = out.and_then(|at| if v.room_at(&mut world, at, k) { Some(at) } else { v.way_out(&mut world, k) });
            if b.out && out.is_none() {
                driving.note = Some(("No room to get out".to_string(), 2.0));
                seat = v.seat_at(k);
            }
            driving.boarding = None;
            if let Some(at) = out {
                step_out(p, &world, v, at, v.vel);
                driving.vehicle = None;
                return;
            }
        }
    }
    // Thrown off the skateboard, their body run into something (or it
    // stopped dead under them: going on as it was going before):
    // standing where they were, clear of what they hit, knocked limp (a
    // ragdoll, as the settings let it); the board rolls on without them.
    if driving.boarding.is_none() && k == 0 && dt > 0.0
        && let Some(clear) = v.bails(&mut world)
    {
        step_out(p, &world, v, seat.eye - v.up() * EYE + clear, v.thrown_off(ride.was));
        p.knocked = true;
        driving.vehicle = None;
        return;
    }
    // (Thrown about in it as it goes: the view with the head, if the
    // settings say so; else held where the seat has it.)
    let still = seat.eye;
    let mut seat = ride.sways.get(k).copied().unwrap_or_default().on(seat);
    if !settings.view_sway {
        seat.eye = still;
    }
    // (Its frame the body's while it's in it: the view's yaw and pitch, and
    // the body's heading, are in it.)
    p.seat = Some(seat);
    p.frame = v.frame;
    p.pos = seat.eye - p.up() * EYE;
    p.vel = v.vel;
    p.grounded = v.grounded;
    p.touches.clear();
    // (Got in crouching: up out of it.)
    p.uncrouch(dt);
    p.heading = if walks { v.facing } else { v.yaw() };
    p.turn = 0.0;
    // The view turns with it (unless they're driving it and it steers
    // where the view looks, or it turns to face where the view looks).
    let turned = wrap(p.heading - driving.heading);
    if !(settings.steer_by_camera && k == 0) && !walks {
        p.yaw += turned;
    } else if v.reframed != 0.0 {
        // (Its frame come level again, the view's yaw in it too.)
        p.yaw += v.reframed;
    }
    driving.heading = p.heading;
    // Getting in, in first person: the view comes round to look ahead out
    // of it, level, by the time they're sat down (in third person it's
    // left where it looks, round the vehicle).
    if settle > 0.0 && !p.third_person && p.free.is_none() {
        p.yaw += wrap(p.heading - p.yaw) * settle;
        p.pitch -= p.pitch * settle;
    }
    driving.kind = Some(v.kind);
    driving.running = ride.manned();
    driving.signals = ride.signals(ride.manned());
    driving.overturned = v.overturned() && !v.flipping();
    driving.speed = v.speed();
    driving.rotor = v.rotor;
    (driving.health, driving.burning) = (ride.health, ride.burning());
    (driving.gear, driving.rev, driving.slide) = (v.gear, v.rev, v.slide);
    let below = v.pos + v.up() * 0.1;
    driving.height = if walks { v.height } else { world.ray(below, below - v.up() * 500.0).map_or(500.0, |h| h.t * 500.0) };
    let at = player::view(p, &mut world, &settings, time.delta_secs());
    // (Unless the free camera's out.)
    for mut t in cameras.iter_mut().filter(|_| p.free.is_none()) {
        (t.translation, t.rotation) = (at, p.look_rotation());
    }
}

/// After the step, creatures in vehicles ([`Crew`]): getting in or out, on
/// through it (the door opening and shutting as it does for the player:
/// [`animate`]); sat where the seat is now, going as it goes; out, standing
/// by it, not to go for another for a while. A wreck throws them out, as
/// does anything else that takes them (the gravity gun, a knock); killed
/// in one, they're left where they sat (and come apart there:
/// [`crate::models`]). One that's lost its vehicle (gone with the world, or
/// off it) is out where it is.
fn carry(
    time: Res<Time>,
    game: Res<GameState>,
    mut world: ResMut<CollisionWorld>,
    mut rides: Query<(Entity, &mut Ride)>,
    mut creatures: Query<(Entity, &mut Creature, &mut Transform)>,
) {
    let dt = if game.simulating() { time.delta_secs().min(0.05) } else { 0.0 };
    for (_, mut ride) in &mut rides {
        let Ride { v, crew, wrecked, sways, was, .. } = &mut *ride;
        let wrecked = wrecked.is_some();
        crew.retain_mut(|crew| {
            let Ok((_, mut c, mut tf)) = creatures.get_mut(crew.who) else { return false };
            let b = &mut c.brain;
            if !b.alive() {
                b.vehicle = None;
                return false;
            }
            let thrown = wrecked || b.held || b.limp || b.carried.is_some();
            let k = crew.seat;
            // (Out, stood upright for where they're put, facing as it does.)
            let out = |b: &mut crate::enemies::Brain, world: &CollisionWorld, at: Vec3, vel: Vec3| {
                b.body.frame = v.frame;
                b.body.frame.snap(world.pull.up(at));
                b.got_out(at, v.yaw_in(b.body.frame), vel);
            };
            if thrown || crew.out.is_some() {
                let at = crew.out.or_else(|| v.way_out(&mut world, k)).unwrap_or(v.pos + v.up() * 2.5);
                let kick = if wrecked { v.up() * 3.0 } else { Vec3::ZERO };
                out(b, &world, at, v.vel + kick);
                tf.translation = b.body.pos;
                return false;
            }
            // Thrown off the skateboard, as the player is ([`ride_along`]).
            if k == 0 && crew.boarding.is_none() && dt > 0.0
                && let Some(clear) = v.bails(&mut world)
            {
                out(b, &world, v.seat_at(0).eye - v.up() * EYE + clear, v.thrown_off(*was));
                b.knocked = true;
                tf.translation = b.body.pos;
                return false;
            }
            let mut seat = v.seat_at(k);
            if let Some(boarding) = &mut crew.boarding {
                boarding.t = (boarding.t + dt / boarding.total()).min(1.0);
                // (Going too fast for it, it's done at once.)
                if v.vel.length() > BOARD_SPEED {
                    boarding.hurry();
                }
                seat = boarding.seat(v, seat, 0.0);
                if boarding.t >= 1.0 {
                    let done = *boarding;
                    crew.boarding = None;
                    // Out where it's got to, if there's still room there; else
                    // wherever there's room; else back in its seat.
                    if done.out {
                        let at = v.pos + v.shown() * done.last().hips + v.up() * HIPS;
                        match Some(at).filter(|at| v.room_at(&mut world, *at, k)).or_else(|| v.way_out(&mut world, k)) {
                            Some(at) => {
                                out(b, &world, at, v.vel);
                                tf.translation = b.body.pos;
                                return false;
                            }
                            None => seat = v.seat_at(k),
                        }
                    }
                }
            }
            let seat = sways.get(k).copied().unwrap_or_default().on(seat);
            let body = &mut b.body;
            (body.seat, body.frame) = (Some(seat), v.frame);
            (body.pos, body.vel, body.grounded) = (seat.eye - body.up() * EYE, v.vel, v.grounded);
            body.yaw = if v.kind.walks() { v.facing } else { v.yaw() } + seat.turned;
            tf.translation = body.pos;
            true
        });
    }
    // (One that's lost its vehicle, living: out where it is.)
    for (who, mut c, _) in &mut creatures {
        let b = &mut c.brain;
        if let Some(e) = b.vehicle
            && b.alive()
            && !rides.get(e).is_ok_and(|(_, r)| r.crew.iter().any(|c| c.who == who))
        {
            let (at, yaw, vel) = (b.body.pos, b.body.yaw, b.body.vel);
            b.got_out(at, yaw, vel);
        }
    }
}

/// What wears vehicles down, and what comes of it: shots and blows at
/// them, and the share of those aimed at whoever's driving that they keep
/// off, take off their health (crashes and blasts do too: [`drive`],
/// [`crate::explosives`]), and wear the parts where they land
/// ([`Ride::break_parts`]). Worn, a vehicle smokes from its engine, then
/// black; nearly done, it burns, and burns down until it blows up,
/// throwing its driver out, and leaves a burnt wreck that burns a while and
/// smokes a while longer. (The skateboard has nothing to burn: worn out, it
/// just breaks.)
#[allow(clippy::too_many_arguments)]
fn wear(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    assets: Option<Res<VehicleAssets>>,
    mut props: ResMut<Props>,
    mut world: ResMut<CollisionWorld>,
    mut player: ResMut<Player>,
    mut driving: ResMut<Driving>,
    mut rides: Query<(Entity, &mut Ride)>,
    (mut combat, mut blasts, mut effects): (ResMut<Combat>, ResMut<crate::explosives::Blasts>, ResMut<Effects>),
    (mut sfx, mut gibs, mut rng): (ResMut<Sfx>, ResMut<Gibs>, Local<Option<Rng>>),
) {
    let dt = time.delta_secs().min(0.05);
    let rng = rng.get_or_insert_with(|| Rng::new(0xCA75));
    let seated = driving.vehicle.filter(|_| player.seat.is_some());
    for (e, at, damage) in std::mem::take(&mut props.dents) {
        if let Ok((_, mut ride)) = rides.get_mut(e) {
            ride.harm_at(damage, at, &settings);
        }
    }
    let covered = std::mem::take(&mut combat.covered);
    if let Some(e) = seated
        && let Ok((_, mut ride)) = rides.get_mut(e)
    {
        ride.harm(covered, &settings);
    }
    combat.cover = seated.and_then(|e| rides.get(e).ok()).filter(|(_, r)| r.wrecked.is_none()).map_or(0.0, |(_, r)| r.v.kind.cover());
    let Some(assets) = assets else { return };
    if !game.simulating() || dt <= 0.0 {
        return;
    }
    for (e, mut ride) in &mut rides {
        let ride = &mut *ride;
        // Burning, it burns down.
        if ride.burning() && ride.wrecked.is_none() && settings.vehicle_damage {
            ride.health -= BURN_DOWN * dt;
        }
        // (Worn out, the skateboard breaks under whoever's on it, and its
        // pieces fly apart: nothing to burn, nothing to blow up.)
        if ride.health <= 0.0 && ride.wrecked.is_none() && !ride.v.kind.burns() {
            if seated == Some(e) {
                let v = &ride.v;
                let out = v.way_out(&mut world, driving.seat).unwrap_or(v.pos + v.up() * EYE);
                step_out(&mut player, &world, v, out, v.vel);
                driving.vehicle = None;
            }
            let mut b = Breaking { commands: &mut commands, assets: &assets, effects: &mut effects, gibs: &mut gibs, sfx: &mut sfx, rng };
            fall_apart(&mut b, e, ride);
            continue;
        }
        if ride.health <= 0.0 && ride.wrecked.is_none() {
            // Blown up: the blast, the wreck jumping with it, its driver
            // thrown out into it; burnt black, its glass gone. (The wreck
            // can take so much more before it falls apart.)
            ride.wrecked = Some(0.0);
            ride.health = WRECK_HEALTH;
            let v = &mut ride.v;
            let at = v.pos + v.rot * (v.spec().com + Vec3::Y * 0.3);
            let (radius, damage, push) = WRECK_BLAST;
            let by = Who::Player;
            blasts.0.push(crate::explosives::Blast { at, radius, damage, push, by, spares: None, splat: false });
            v.knock(at + v.rot * Vec3::new(0.3, 0.0, 0.2), v.up() * 6.0);
            // (Only if they're still in it: killed by the same blow, they've
            // gone back to the start already, and stay there.)
            if seated == Some(e) {
                let out = v.way_out(&mut world, driving.seat).unwrap_or(v.pos + v.up() * 2.5);
                step_out(&mut player, &world, v, out, v.vel + v.up() * 3.0);
                driving.vehicle = None;
            }
            // Its glass in shards, doors and lids flung open, rims off.
            for layers in ride.pieces.iter().filter(|p| !p.gone).map(|p| p.layers) {
                for e in [layers[BODY], layers[PAINT], layers[LAMPS]].into_iter().flatten() {
                    commands.entity(e).insert(MeshMaterial3d(assets.charred.clone()));
                }
            }
            let mut b = Breaking { commands: &mut commands, assets: &assets, effects: &mut effects, gibs: &mut gibs, sfx: &mut sfx, rng };
            ride.break_parts(&mut b, true);
        }
        if let Some(t) = &mut ride.wrecked {
            *t += dt;
        }
        // A wreck's had its time, or taken all it can: in pieces.
        if ride.done() {
            if seated == Some(e) {
                let v = &ride.v;
                let out = v.way_out(&mut world, driving.seat).unwrap_or(v.pos + v.up() * 2.5);
                step_out(&mut player, &world, v, out, Vec3::ZERO);
                driving.vehicle = None;
            }
            let mut b = Breaking { commands: &mut commands, assets: &assets, effects: &mut effects, gibs: &mut gibs, sfx: &mut sfx, rng };
            fall_apart(&mut b, e, ride);
            continue;
        }
        // Its parts, worn where it's been hit.
        if ride.wrecked.is_none() {
            let mut b = Breaking { commands: &mut commands, assets: &assets, effects: &mut effects, gibs: &mut gibs, sfx: &mut sfx, rng };
            ride.break_parts(&mut b, false);
        }
        // Smoke from the engine, pale then black; flames; a wreck's from
        // all over it.
        ride.fumes -= dt;
        let puff = match ride.wrecked {
            _ if !ride.v.kind.burns() => None,
            Some(t) if t < WRECK_FIRE => Some((Burst::Flames, 0.04)),
            Some(t) if t < WRECK_FIRE + WRECK_SMOKE => Some((Burst::Soot, 0.3)),
            Some(_) => None,
            None if ride.burning() => Some((Burst::Flames, 0.06)),
            None if ride.health < 0.35 => Some((Burst::Soot, 0.12)),
            None if ride.health < 0.6 => Some((Burst::Fumes, 0.25)),
            None => None,
        };
        if let Some((burst, every)) = puff
            && ride.fumes <= 0.0
        {
            ride.fumes = every;
            let v = &ride.v;
            // (A wreck's flames come from all over it.)
            let from = match ride.wrecked {
                Some(t) if (t * 25.0) as i32 % 2 == 0 => v.spec().com + Vec3::Y * 0.5,
                _ => v.kind.engine(),
            };
            effects.burst(burst, v.pos + v.rot * from, v.up());
        }
    }
}

/// What breaking a vehicle's parts takes: commands (to spawn what flies
/// off), the models, the effects, the pieces that may be made, sounds, and
/// dice.
struct Breaking<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    assets: &'a VehicleAssets,
    effects: &'a mut Effects,
    gibs: &'a mut Gibs,
    sfx: &'a mut Sfx,
    rng: &'a mut Rng,
}

impl Breaking<'_, '_, '_> {
    /// From 0 to 1.
    fn unit(&mut self) -> f32 {
        (self.rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// From -1 to 1, each way.
    fn any(&mut self) -> Vec3 {
        Vec3::new(self.unit(), self.unit(), self.unit()) * 2.0 - Vec3::ONE
    }

    /// `part` (an entity of a vehicle's) off it, whole: on a piece of debris
    /// of its own placed at `at`, `offset` from it; or, if no more pieces
    /// may be made this frame, gone.
    fn throw(&mut self, part: Entity, offset: Transform, (at, rot): (Vec3, Quat), debris: Debris) {
        if self.gibs.left() == 0 {
            self.commands.entity(part).despawn();
            return;
        }
        self.gibs.spend(1);
        let root = self.commands.spawn((MazeEntity, Transform::from_translation(at).with_rotation(rot), Visibility::default(), debris)).id();
        self.commands.entity(part).insert((ChildOf(root), offset));
    }

    /// `p`'s glass (as `look` has it), on a vehicle at `pos` turned `rot`
    /// going at `vel`: gone, in shards flying out from where it was, with a
    /// crash of glass.
    fn shatter(&mut self, look: &Look, p: &Piece, (pos, rot, vel): (Vec3, Quat, Vec3)) {
        if let Some(layer) = p.layers[GLASS] {
            self.commands.entity(layer).insert(Visibility::Hidden);
        }
        let Some(&(first, _)) = look.glass.first() else { return };
        let pitch = 0.95 + 0.2 * self.unit();
        self.sfx.cue(Sound::GlassBreak, Some(pos + rot * p.moved(first)), 0.9, pitch);
        let n = self.gibs.budget(SHARDS.0 + self.rng.below(SHARDS.1 - SHARDS.0 + 1));
        for _ in 0..n {
            let (on, out) = look.glass[self.rng.below(look.glass.len())];
            let (at, out) = (pos + rot * p.moved(on), rot * (p.turned() * out));
            let size = Vec3::new(0.05 + 0.1 * self.unit(), 0.05 + 0.1 * self.unit(), THICK);
            let vel = vel + out * (0.8 + 1.8 * self.unit()) + self.any() * 0.6;
            let debris = Debris::new(vel, self.any() * 9.0, THICK, 3.0 + 3.0 * self.unit(), false);
            let look = (Mesh3d(self.assets.shard.clone()), MeshMaterial3d(self.assets.glass.clone()));
            let turned = rot * Quat::from_scaled_axis(self.any() * PI);
            crate::effects::tear_off(self.commands, self.gibs, look, Transform::from_scale(size), (at, turned), debris);
        }
    }
}

impl Ride {
    /// Its parts, as they've come to harm ([`Ride::harm_at`]): the paint
    /// worn, then battered (and all over, worn below half its health, and
    /// battered burning); glass shattering; lamps going dark; doors and
    /// lids coming loose, then falling off; rims coming off and rolling
    /// away; each with a puff of sparks or dust. Blown up (`blown`): all its
    /// glass shatters, its doors and lids spring open and its rims come off.
    fn break_parts(&mut self, b: &mut Breaking, blown: bool) {
        let floor = if self.burning() { 2 } else if self.health < 0.5 { 1 } else { 0 };
        let (pos, rot, vel) = (self.v.pos, self.v.shown(), self.v.vel);
        let com = self.v.spec().com;
        let looks = &b.assets.looks[self.look];
        for (p, look) in self.pieces.iter_mut().zip(looks) {
            if p.gone {
                continue;
            }
            let at = pos + rot * p.moved(p.middle);
            let out = rot * (p.middle - com).normalize_or(Vec3::Y);
            // (A puff where it was hit, not all over as it wears.)
            let worn = (WORN.iter().filter(|w| p.harm >= **w).count() as u8).max(floor);
            if let Some(layer) = p.layers[PAINT].filter(|_| worn > p.worn && self.wrecked.is_none()) {
                if WORN.get(worn as usize - 1).is_some_and(|w| p.harm >= *w) {
                    b.effects.burst(Burst::Dust, at, out);
                }
                p.worn = worn;
                b.commands.entity(layer).insert(MeshMaterial3d(b.assets.paints[self.paint][worn as usize].clone()));
            }
            if p.layers[GLASS].is_some() && !p.shattered && (blown || p.harm >= SHATTER) {
                p.shattered = true;
                b.shatter(look, p, (pos, rot, vel));
            }
            if matches!(p.role, Role::Lamp(_)) && !p.dark && (blown || p.harm >= DIM) {
                p.dark = true;
                if let Some(layer) = p.layers[LAMPS].filter(|_| self.wrecked.is_none()) {
                    b.commands.entity(layer).insert(MeshMaterial3d(b.assets.dark.clone()));
                }
                b.effects.burst(Burst::Sparks, at, out);
                b.sfx.cue(Sound::GlassBreak, Some(at), 0.35, 1.6);
            }
            if p.hinge.is_none() {
                continue;
            }
            // Its latch gone: ajar, swinging; blown, flung open.
            if !p.loose && (blown || p.harm >= LOOSE.0) {
                p.loose = true;
                p.swing = if blown { 4.0 + 3.0 * b.unit() } else { 1.0 };
                b.effects.burst(Burst::Sparks, at, out);
            }
            if !blown && p.harm >= LOOSE.1 {
                p.gone = true;
                let middle = p.moved(p.middle);
                let offset = Transform::from_translation(p.pivot - middle).with_rotation(p.turned());
                let debris = Debris::new(vel + out * 1.5 + self.v.up(), b.any() * 2.0, p.half.min_element().max(0.05), 8.0, false);
                b.throw(p.entity, offset, (pos + rot * middle, rot), debris);
                b.effects.burst(Burst::Sparks, at, out);
                b.sfx.cue(Sound::Thud, Some(at), 0.8, 1.1);
            }
        }
        // A rim off its wheel, rolling away.
        for r in &mut self.rims {
            if r.off || !(blown || r.harm >= RIM_OFF) {
                continue;
            }
            r.off = true;
            let side = rot * Vec3::X * if r.middle.x < 0.0 { -1.0 } else { 1.0 };
            let at = pos + rot * r.middle + side * r.half.x;
            let roll = vel + side * (1.0 + b.unit()) + rot * Vec3::Z * (b.unit() - 0.5) * 3.0;
            let debris = Debris::new(roll, side * 12.0, r.half.y * 0.55, 6.0 + 2.0 * b.unit(), false);
            b.commands.entity(r.entity).despawn();
            let look = (Mesh3d(b.assets.rims[self.v.kind as usize].clone()), MeshMaterial3d(b.assets.base.clone()));
            crate::effects::tear_off(b.commands, b.gibs, look, Transform::IDENTITY, (at, rot), debris);
            b.effects.burst(Burst::Sparks, at, side);
        }
    }
}

/// The models: where they are, wheels turning (and steering, and riding up
/// and down), rotors spinning, the gauges' needles moving, loose doors and
/// lids swinging, lids opened by hand staying open, the aerial whipping;
/// each lamp lit as it should be ([`Signals`]: the lights on while driven
/// unless they're switched off, brake lamps, reversing lamps, indicators,
/// the dashboard, the light in the roof), the headlights' beams with them.
#[allow(clippy::too_many_arguments)]
fn animate(
    time: Res<Time>,
    game: Res<GameState>,
    driving: Res<Driving>,
    assets: Option<Res<VehicleAssets>>,
    mut rides: Query<(Entity, &mut Ride)>,
    mut transforms: Query<&mut Transform>,
    mut lights: Query<&mut SpotLight>,
    mut glows: Query<&mut PointLight>,
    mut materials: Query<&mut MeshMaterial3d<StandardMaterial>>,
) {
    // (With the simulation paused they stand as they are: no loose door
    // swings on, no needle or pedal settles.)
    let dt = if game.simulating() { time.delta_secs().min(0.05) } else { 0.0 };
    let ease = 1.0 - (-10.0 * dt).exp();
    for (e, mut ride) in &mut rides {
        let ride = &mut *ride;
        // (Whoever's getting in or out of it.)
        let mine = driving.boarding.filter(|_| driving.vehicle == Some(e));
        let boardings: Vec<Boarding> = mine.into_iter().chain(ride.crew.iter().filter_map(|c| c.boarding)).collect();
        if dt > 0.0 {
            ride.v.work(ride.controls, ride.driven, dt);
            ride.indicate(dt);
            // The motorcycle's side stand: down, leaning it over onto it,
            // while it stands parked; up once someone's on it (they get on
            // it as it leans, then lift it; and get off it upright).
            let v = &mut ride.v;
            if v.kind == Kind::Motorcycle {
                let astride = ride.driven && !boardings.iter().any(|b| b.seat == 0 && !b.out);
                let parked = !astride && v.grounded && v.vel.length() < 0.5;
                v.stand = toward(v.stand, parked as u8 as f32, dt / STAND_TIME);
            }
        }
        // How things are pushed about in it (gravity, its speeding up and
        // slowing down and turning), and the wind of its going.
        let v = &ride.v;
        let speeding = if dt > 0.0 { ((v.vel - ride.was) / dt).clamp_length_max(60.0) } else { Vec3::ZERO };
        ride.was = v.vel;
        let back = v.shown().inverse();
        let (feel, wind) = (back * (v.gravity - speeding), back * -v.vel);
        // The door on the side someone's getting in or out by, for the
        // seat they're getting into (the front one, or for a seat behind,
        // the back one), opens and shuts again (if it's still latched;
        // loose, it swings as it will); any other latched one's shut.
        let door_of = |b: &Boarding| {
            let row = v.kind.seats()[b.seat].row;
            let wide = v.kind.doorway(row).door?;
            let mut doors: Vec<(usize, f32)> = ride.pieces.iter().enumerate().filter(|(_, p)| p.role == Role::Door(b.side)).map(|(k, p)| (k, p.pivot.z)).collect();
            doors.sort_by(|a, b| a.1.total_cmp(&b.1));
            doors.get(row).or(doors.first()).map(|(k, _)| (*k, b.door() * wide))
        };
        let doors: Vec<(usize, f32)> = boardings.iter().filter_map(door_of).collect();
        for (k, p) in ride.pieces.iter_mut().enumerate().filter(|(_, p)| p.hinge.is_some() && !p.gone) {
            let door = doors.iter().filter(|(d, _)| *d == k).map(|(_, open)| *open).reduce(f32::max);
            if p.loose {
                if dt > 0.0 {
                    p.swing(feel, wind, dt);
                }
            } else {
                p.open = match (door, p.hinge) {
                    (Some(open), _) => open,
                    (_, Some((_, most))) if p.held => toward(p.open, most, LID_SPEED.0 * dt),
                    _ => toward(p.open, 0.0, if p.held { LID_SPEED.1 } else { 3.0 } * dt),
                };
            }
            if let Ok(mut tf) = transforms.get_mut(p.entity) {
                tf.rotation = p.turned();
            }
        }
        // The aerial whips back as it speeds up and forward as it slows,
        // and leans back in the wind of its going.
        for p in ride.pieces.iter_mut().filter(|p| p.role == Role::Aerial && !p.gone) {
            let rest = (feel.z * WHIP.0 + wind.z * wind.z.abs() * WHIP.1).clamp(-WHIP_MOST, WHIP_MOST);
            let (spring, damp) = WHIP_SPRING;
            p.swing += (spring * spring * (rest - p.open) - 2.0 * damp * spring * p.swing) * dt;
            p.open = (p.open + p.swing * dt).clamp(-WHIP_MOST, WHIP_MOST);
            if let Ok(mut tf) = transforms.get_mut(p.entity) {
                tf.rotation = Quat::from_rotation_x(p.open);
            }
        }
        // The light in the roof: on while a door's open, and a while after.
        if ride.pieces.iter().any(|p| matches!(p.role, Role::Door(_)) && !p.gone && p.open > 0.03) {
            ride.cabin = CABIN_STAYS.0;
        } else {
            ride.cabin = (ride.cabin - dt).max(0.0);
        }
        // The gauges: how fast it's going (up to a little over its top
        // speed), the revs (the rotor's), what it can take yet, how high
        // it's flying (up to 150 m); a wreck's all at rest.
        let driven = driving.vehicle == Some(e);
        let face = dial_face(v.kind);
        for (needle, dial, at) in &mut ride.needles {
            let reads = match dial {
                Dial::Speed => v.vel.length() / (v.spec().top * 1.15),
                Dial::Revs if v.kind == Kind::Helicopter => v.rotor,
                Dial::Revs => v.rev,
                Dial::Health => ride.health,
                Dial::Height => if driven { driving.height / 150.0 } else { 0.0 },
            };
            let reads = if ride.wrecked.is_some() { 0.0 } else { reads.clamp(0.0, 1.02) };
            *at += (-SWEEP + 2.0 * SWEEP * reads - *at) * ease;
            if let Ok(mut tf) = transforms.get_mut(*needle) {
                tf.rotation = face * Quat::from_rotation_z(-*at);
            }
        }
        if let Ok(mut tf) = transforms.get_mut(e) {
            (tf.translation, tf.rotation) = v.drawn();
        }
        // The controls as they're worked: the steering wheel (the
        // motorcycle's bars, and what's on them) turned as it steers, the
        // pedals, levers and sticks; the motorcycle's fork and swingarm
        // with its wheels, its side stand up or down.
        for p in ride.pieces.iter().filter(|p| !p.gone) {
            if let Some((at, turn)) = v.placed(p.role, p.pivot)
                && let Ok(mut tf) = transforms.get_mut(p.entity)
            {
                (tf.translation, tf.rotation) = (at, turn);
            }
        }
        let s = v.spec();
        let fronts = s.wheels.len() / 2;
        for (k, &wheel) in ride.wheels.iter().enumerate() {
            if let Ok(mut tf) = transforms.get_mut(wheel) {
                let steer = if k < fronts { -v.steer * s.steer } else { 0.0 };
                tf.translation = v.hub(k);
                // (The motorcycle's turns with its fork, about its head.)
                let turned = match v.control(Role::Bars).filter(|_| k < fronts) {
                    Some((_, turn)) => turn,
                    None => Quat::from_rotation_y(steer),
                };
                tf.rotation = turned * Quat::from_rotation_x(-v.rolled[k]);
            }
        }
        if let Some((main, tail)) = ride.rotors {
            if let Ok(mut tf) = transforms.get_mut(main) {
                tf.rotation = Quat::from_rotation_y(v.spin);
            }
            if let Ok(mut tf) = transforms.get_mut(tail) {
                tf.rotation = Quat::from_rotation_x(v.spin * TAIL);
            }
        }
        for (k, &blade) in ride.blades.iter().enumerate() {
            if let Ok(mut tf) = transforms.get_mut(blade) {
                *tf = v.blade(k);
            }
        }
        // Each lamp lit or not, as it should be now (one that's broken stays
        // dark; a wreck's are burnt with the rest of it).
        let signals = ride.signals(ride.driven);
        let whole = ride.wrecked.is_none();
        for p in ride.pieces.iter_mut().filter(|p| !p.gone) {
            let Role::Lamp(lamp) = p.role else { continue };
            let works = whole && !p.dark;
            let lit = works && signals.shines(lamp);
            if lit != p.lit
                && works
                && let Some(assets) = &assets
                && let Some(mut material) = p.layers[LAMPS].and_then(|layer| materials.get_mut(layer).ok())
            {
                material.0 = if lit { assets.lamps.clone() } else { assets.off(p.half).clone() };
            }
            p.lit = lit;
        }
        // The headlights' beams, each while its lamp's lit and whole. (A
        // pair each a little less bright than one alone.)
        let bright = if ride.lights.len() > 1 { 2.2e6 } else { 3.0e6 };
        for (k, &light) in ride.lights.iter().enumerate() {
            let whole = !ride.pieces.iter().any(|p| p.role == Role::Lamp(Lamp::Head(k)) && (p.dark || p.gone));
            if let Ok(mut light) = lights.get_mut(light) {
                light.intensity = if signals.lights && whole { bright } else { 0.0 };
            }
        }
        // The light in the roof (fading out), while its lamp's whole.
        if let Some(mut glow) = ride.glow.and_then(|e| glows.get_mut(e).ok()) {
            let whole = !ride.pieces.iter().any(|p| p.role == Role::Lamp(Lamp::Cabin) && (p.dark || p.gone));
            let on = if signals.cabin && whole { (ride.cabin / CABIN_STAYS.1).min(1.0) } else { 0.0 };
            glow.intensity = CABIN_LIGHT * on;
        }
    }
}

/// The arthropod's guns: how often they fire, by turns (s); what a shot
/// does, how widely they scatter (rad), and how far they reach (m); how
/// long a flash shows at a muzzle (s).
const GUNS: (f32, f32, f32, f32) = (0.1, 14.0, 0.012, 250.0);
const MUZZLE_FLASH: f32 = 0.05;
/// A creature at them: how often it fires them, by turns (s); what a shot
/// does (for an enemy, as strong as the settings make them), how widely
/// they scatter (rad), how far off it fires at what it's after (m); in
/// bursts so long, so long apart (s); once they're round to it as near as
/// this (rad).
const CREW_GUNS: (f32, f32, f32, f32) = (0.2, 6.0, 0.03, 45.0);
const BURST: (f32, f32) = (1.2, 1.8);
const ON_TARGET: f32 = 0.1;

/// The arthropod's guns. While someone's in it, whatever they had in hand
/// is put away (its seat is [`player::Seat::armed`]: their hands are on its
/// sticks), to be taken up again once they're out. Its turrets swivel
/// together, as far as they turn, to aim at what's under its driver's
/// crosshair (straight ahead, with no one in it); left click, held, fires
/// them by turns, each from its muzzle at that (once they're round to it;
/// till then, where they point), a flash at it and a tracer from it. A
/// creature driving it aims them at the head of what it's after, and fires
/// them at it in bursts once they're round to it, while it's near enough
/// and in plain sight of the muzzle (glass aside): its shots fly as a
/// creature's do ([`crate::enemies::Attacks`]).
#[allow(clippy::too_many_arguments)]
fn gunnery(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    game: Res<GameState>,
    (mut settings, player, mut driving): (ResMut<PlayerSettings>, Res<Player>, ResMut<Driving>),
    mut rides: Query<(Entity, &mut Ride)>,
    mut creatures: Query<(Entity, &mut Creature)>,
    (mut world, mut cubes, mut effects): (ResMut<CollisionWorld>, ResMut<Props>, ResMut<Effects>),
    (mut combat, mut sfx, mut ragdolls): (ResMut<Combat>, ResMut<Sfx>, ResMut<crate::ragdoll::Ragdolls>),
    (cfg, mut attacks): (Res<crate::enemies::EnemySettings>, ResMut<crate::enemies::Attacks>),
    mut rng: Local<Option<Rng>>,
) {
    let dt = if game.simulating() { time.delta_secs().min(0.05) } else { 0.0 };
    // What was in hand put away while seated, and back after.
    let armed = player.seat.is_some_and(|s| s.armed);
    if armed {
        if driving.stowed.is_none() {
            driving.stowed = Some(settings.weapon);
        }
        if settings.weapon != Weapon::Empty {
            settings.weapon = Weapon::Empty;
        }
    } else if let Some(weapon) = driving.stowed.take()
        && settings.weapon == Weapon::Empty
    {
        settings.weapon = weapon;
    }
    let aiming = driving.vehicle.filter(|_| armed && driving.boarding.is_none() && !driving.kneeling && game.aiming() && player.free.is_none());
    let rng = rng.get_or_insert_with(|| Rng::new(0x007A_27E7));
    for (e, mut ride) in &mut rides {
        let ride = &mut *ride;
        if !ride.v.kind.walks() {
            continue;
        }
        for (_, left) in &mut ride.flashes {
            *left = (*left - dt).max(0.0);
        }
        ride.reload = (ride.reload - dt).max(0.0);
        // At what's under the crosshair, from between them; a creature at
        // them, at the head of what it's after.
        let (pos, rot) = (ride.v.pos, ride.v.shown());
        let gunner = ride.driver().filter(|c| c.boarding.is_none() && !c.kneeling && ride.wrecked.is_none());
        let gunner = gunner.and_then(|c| creatures.get(c.who).ok()).filter(|(_, c)| c.brain.alive() && c.brain.hunting());
        let gunner = gunner.and_then(|(who, c)| c.brain.focus.map(|at| (who, c.brain.side, c.brain.strength(&cfg), at)));
        let target = match (aiming == Some(e), gunner) {
            (true, _) => {
                let (eye, dir) = player.sight();
                Some(eye + dir * world.ray(eye, eye + dir * GUNS.3).map_or(GUNS.3, |h| h.t * GUNS.3))
            }
            (false, Some((.., at))) => Some(at),
            (false, None) => None,
        };
        let want = target.map_or(Vec2::ZERO, |t| {
            let d = rot.inverse() * (t - pos) - (TURRETS[0] + TURRETS[1]) * 0.5;
            Vec2::new((-d.x).atan2(-d.z).clamp(-TRAVERSE.0, TRAVERSE.0), d.y.atan2(d.xz().length()).clamp(TRAVERSE.1, TRAVERSE.2))
        });
        let aim = &mut ride.v.aim;
        *aim = Vec2::new(toward(aim.x, want.x, SWIVEL * dt), toward(aim.y, want.y, SWIVEL * dt));
        let Some(target) = target else { continue };
        // A creature at them: in bursts, once they're round to it, near
        // enough and in plain sight.
        if let Some((who, side, strength, _)) = gunner {
            let Some(crew) = ride.crew.iter_mut().find(|c| c.seat == 0) else { continue };
            crew.burst -= dt;
            if crew.burst <= -BURST.1 {
                crew.burst = BURST.0;
            }
            let k = ride.gun;
            let v = &ride.v;
            let muzzle = pos + rot * v.on(Role::Turret(k), TURRETS[k] + Vec3::NEG_Z * BARREL);
            let barrel = rot * (Quat::from_rotation_y(v.aim.x) * Quat::from_rotation_x(v.aim.y) * Vec3::NEG_Z);
            let at = (target - muzzle).normalize_or(barrel);
            let ready = crew.burst > 0.0 && ride.reload <= 0.0 && dt > 0.0 && at.angle_between(barrel) < ON_TARGET;
            if !ready || target.distance(muzzle) > CREW_GUNS.3 || !world.clear_past_glass(muzzle, target) {
                continue;
            }
            (ride.gun, ride.reload) = (1 - k, CREW_GUNS.0);
            let dir = combat::scatter(at, CREW_GUNS.2, rng);
            attacks.push(who, side, crate::enemies::Attack::Shot { from: muzzle, dir, damage: CREW_GUNS.1 * strength, weapon: Weapon::Gun });
            if let Some(flash) = ride.flashes.get_mut(k) {
                flash.1 = MUZZLE_FLASH;
            }
            ride.v.knock(muzzle, -dir * 0.02);
            continue;
        }
        if !mouse.pressed(MouseButton::Left) || ride.reload > 0.0 || ride.wrecked.is_some() || dt <= 0.0 {
            continue;
        }
        let k = ride.gun;
        (ride.gun, ride.reload) = (1 - k, GUNS.0);
        let v = &ride.v;
        let muzzle = pos + rot * v.on(Role::Turret(k), TURRETS[k] + Vec3::NEG_Z * BARREL);
        let barrel = rot * (Quat::from_rotation_y(v.aim.x) * Quat::from_rotation_x(v.aim.y) * Vec3::NEG_Z);
        let at = (target - muzzle).normalize_or(barrel);
        let dir = combat::scatter(if at.dot(barrel) > 0.995 { at } else { barrel }, GUNS.2, rng);
        let mut boxes = Vec::new();
        for (entity, c) in &creatures {
            if c.brain.alive() {
                c.brain.hitboxes(Who::Creature(entity), &mut boxes);
            }
        }
        let by = (crate::enemies::Side::Ally.firing(settings.friendly_fire), Who::Player);
        let (shot, hit) = combat::shoot(&mut world, &mut cubes, &mut effects, &boxes, by, muzzle, dir, GUNS.1);
        effects.tracer_along(shot.drawn(muzzle));
        sfx.cue(Sound::GunFire, None, 0.9, 0.68 + 0.08 * k as f32);
        shot.nudge(&mut ragdolls, GUNS.1, false);
        if let Some(h) = hit
            && let Who::Creature(entity) = h.who
            && let Ok((_, mut c)) = creatures.get_mut(entity)
        {
            let (from, along) = shot.line();
            let times = c.brain.head_hit(h.part, from, along, settings.headshot);
            if c.brain.wound(h.part, GUNS.1 * times, Who::Player) {
                combat.kills += 1;
            }
            let middle = (h.a + h.b) * 0.5;
            c.brain.struck(from + along * along.dot(middle - from).max(0.0), along, GUNS.1 * times, Vec3::ZERO);
            sfx.cry(c.brain.species, Cry::Hurt, c.brain.body.pos, 1.0);
        }
        if let Some(flash) = ride.flashes.get_mut(k) {
            flash.1 = MUZZLE_FLASH;
        }
        ride.v.knock(muzzle, -dir * 0.02);
        combat::alert(&mut creatures, pos);
    }
}

/// How the arthropod steps: how far a foot gets from where it would stand
/// before it steps there (m); how long a step takes (s, less the faster it
/// goes) and how high the foot's lifted; how far ahead the way it's going
/// it steps (as a share of how far it goes in a step's time); how quickly
/// its feet go to how they rest off the ground, hanging or folded (1/s).
const GAIT: (f32, f32, f32, f32, f32) = (0.45, 0.3, 0.26, 1.0, 10.0);

/// How far short of straight the arthropod's legs reach, standing (m); how
/// much of that a foot's set down within, leaving it room to go; how long
/// a foot waiting to step keeps in reach before it can, to spare (s); and
/// how much less than as far as they're set down they're stood on at the
/// most (m: it's held no higher than leaves them that spare, however it's
/// tilted, with room to go on stepping).
const LEG_SPARE: (f32, f32, f32, f32) = (0.08, 0.92, 0.08, 0.2);
/// How far from its hip a foot's set down at the most (m).
const SET_DOWN: f32 = (THIGH + SHIN - LEG_SPARE.0) * LEG_SPARE.1;

/// How the arthropod's steps shorten, the further down its legs must reach
/// to stand: how much room round under a hip its leg has to set its foot
/// down in (m: see [`leeway`]) for steps as long as they go; how quick the
/// shorter ones are (the shortest, of a whole step's time); and how short
/// they get at the most (of as long as they go).
const SHORTEN: (f32, f32, f32) = (2.2, 0.5, 0.25);

/// Swinging a foot round for something to stand on ([`swing`]): how far
/// round it goes (rad, down from level: past straight down, in under it),
/// in steps of so far; and how far out from the hip, by turns (of as far as
/// it's set down: drawn in, its knee bent more, it goes further round).
const SWING: (f32, f32, [f32; 4]) = (2.6, 0.2, [1.0, 0.75, 0.55, 0.4]);
/// Failing that, it looks straight out from its hip ([`swing`]): this far
/// down from level (rad: past straight down, in under it), and this far
/// round either way from where its foot would rest.
const LOOK: ([f32; 7], [f32; 7]) = ([0.2, 0.6, 1.0, 1.35, 1.7, 2.05, 2.4], [-1.5, -1.0, -0.5, 0.0, 0.5, 1.0, 1.5]);

/// How far a hip at `hip` can go along `way` (a unit) before a foot planted
/// at `foot` is out of its leg's `reach`: none, if it is already (unless it's
/// going back towards it).
fn room(foot: Vec3, hip: Vec3, way: Vec3, reach: f32) -> f32 {
    let d = hip - foot;
    let (b, c) = (d.dot(way), d.length_squared() - reach * reach);
    if c > 0.0 {
        return if b < 0.0 { f32::INFINITY } else { 0.0 };
    }
    -b + (b * b - c).max(0.0).sqrt()
}

/// Where the arthropod sets down a foot of a leg hinged at `hip`, on what
/// it would rest on at `rest` (facing `normal`), going `lead` further the
/// way it's going, its steps `stride` as long as they go ([`SHORTEN`]): as
/// far out from under the hip as `rest` is, and `lead` ahead of that, as
/// far as its steps are long (with them shorter, nearer in), and no
/// further than its leg has room to set it down ([`leeway`]).
fn foothold(hip: Vec3, rest: Vec3, normal: Vec3, lead: Vec3, stride: f32) -> Vec3 {
    let high = (hip - rest).dot(normal);
    let under = hip - normal * high;
    let out = (rest + lead - under) * stride;
    under + (out - normal * out.dot(normal)).clamp_length_max(leeway(high).0)
}

/// How far down from its hip a leg reaches to set its foot down, as its
/// joints let it, the stub it's hinged on turned `rise` up (the sine of its
/// slope): its thigh as far down as it's set down with ([`SET_CONE`]), its
/// knee bent up as far as it must, reaching [`SET_DOWN`] from the hip.
fn deepest(rise: f32) -> f32 {
    let along = (THIGH * THIGH - SHIN * SHIN + SET_DOWN * SET_DOWN) / (2.0 * SET_DOWN);
    let bent = (THIGH * THIGH - along * along).max(0.0).sqrt().atan2(along);
    SET_DOWN * (SET_CONE + bent - rise.clamp(-1.0, 1.0).asin()).min(FRAC_PI_2).sin()
}

/// How much room a leg has to set its foot down in round under its hip,
/// the hip `high` over what it stands on (m), and how long its steps are
/// for that ([`SHORTEN`]).
fn leeway(high: f32) -> (f32, f32) {
    let room = (SET_DOWN * SET_DOWN - high * high).max(0.0).sqrt();
    (room, (room / SHORTEN.0).clamp(SHORTEN.2, 1.0))
}

/// Where a leg hinged at `hip` (`up` its body's up as it stands) finds
/// something to stand on, reaching its foot out towards `toward` and
/// swinging it on from there, down round below it and on in under it
/// ([`SWING`]) as far as its joints let it (`joints`: the stub it's hinged
/// on standing out along `joints.0`, its body's up `joints.1`, as it's
/// tilted: [`bend`]); as far out as it sets it down, then drawn in nearer
/// (its knee bent more, it goes further round): the first thing it meets
/// on the way, whichever way that faces (round an edge, onto the top of a
/// thin wall or over it to its far side), and which way that is. Failing
/// that, of what it sees straight out from its hip, round from where it
/// would rest and down ([`LOOK`]), what its joints let it reach nearest
/// there.
fn swing(physics: &Physics, me: RigidBodyHandle, hip: Vec3, toward: Vec3, up: Vec3, joints: (Vec3, Vec3)) -> Option<(Vec3, Vec3)> {
    let reaches = |p: Vec3| bend(hip, p, joints.0, joints.1).is_some();
    let d = toward - hip;
    let out = (d - up * d.dot(up)).normalize_or_zero();
    if out == Vec3::ZERO {
        return None;
    }
    let first = (-d.dot(up)).atan2(d.dot(out)).min(SWING.0);
    let n = ((SWING.0 - first) / SWING.1).ceil().max(1.0) as usize;
    let side = up.cross(out);
    let looked = || {
        let mut seen = LOOK.0.iter().flat_map(|down| LOOK.1.iter().map(move |round| (*down, *round))).filter_map(|(down, round)| {
            let dir = (out * round.cos() + side * round.sin()) * down.cos() - up * down.sin();
            let (t, normal, _) = physics.cast(hip, dir, SET_DOWN, me)?;
            let p = hip + dir * t;
            (normal.length() > 0.5 && reaches(p)).then_some((p, normal))
        });
        seen.next().map(|first| seen.fold(first, |best, x| if x.0.distance(toward) < best.0.distance(toward) { x } else { best }))
    };
    SWING.2.iter().find_map(|share| {
        let at = |i: usize| {
            let a = first + (SWING.0 - first) * i as f32 / n as f32;
            hip + (out * a.cos() - up * a.sin()) * (SET_DOWN * share)
        };
        // (From the hip, so the whole way's clear of anything up to what it
        // meets; starting in something, it meets nothing.)
        let mut from = hip;
        for i in 0..=n {
            let to = at(i);
            let way = (to - from).normalize_or_zero();
            if let Some((t, normal, _)) = physics.cast(from, way, from.distance(to), me) {
                let p = from + way * t;
                return (normal.length() > 0.5 && reaches(p)).then_some((p, normal));
            }
            if !reaches(to) {
                return None;
            }
            from = to;
        }
        None
    })
    .or_else(looked)
}

/// Which three of the arthropod's legs step together (0 or 1): the front
/// and back on one side and the middle on the other.
fn tripod(k: usize) -> usize {
    (k / 2 + k % 2) % 2
}

/// The arthropod's legs as it goes: each thigh and shin placed to reach its
/// foot where it is ([`Vehicle::feet`]: its steps are taken with the
/// simulation), the knee bent up between as its joints let it ([`knee`]); a
/// tread heard as each foot lands.
/// And the flashes at its turrets' muzzles, while they show.
fn stride(game: Res<GameState>, mut sfx: ResMut<Sfx>, mut rides: Query<&mut Ride>, mut transforms: Query<&mut Transform>) {
    for mut ride in &mut rides {
        let ride = &mut *ride;
        if ride.legs.is_empty() {
            continue;
        }
        let v = &ride.v;
        let (pos, rot) = (v.pos, v.shown());
        for (k, leg) in ride.legs.iter_mut().enumerate() {
            let foot = v.feet[k];
            if leg.stepping && foot.step.is_none() && foot.planted && game.simulating() {
                sfx.cue(Sound::Step, Some(foot.at), 0.3, 0.55);
            }
            leg.stepping = foot.step.is_some();
            let (upper, lower) = leg_pose(k, rot.inverse() * (foot.at - pos));
            for (e, tf) in [(leg.thigh, upper), (leg.shin, lower)] {
                if let Ok(mut t) = transforms.get_mut(e) {
                    *t = tf;
                }
            }
        }
        // (A flash's turned a different way round each time it shows.)
        for (k, &(flash, left)) in ride.flashes.iter().enumerate() {
            if let Ok(mut t) = transforms.get_mut(flash) {
                let roll = Quat::from_rotation_z((ride.blink * 37.0 + k as f32 * 2.0) % TAU);
                (t.scale, t.rotation) = if left > 0.0 { (Vec3::ONE, roll) } else { (Vec3::splat(1e-4), Quat::IDENTITY) };
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Models, built from boxes, tubes and balls in their own frames.

fn load(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.insert_resource(assets(&mut |m| meshes.add(m), &mut |m| materials.add(m), true));
}

/// The models, made into meshes by `mesh`, and their materials by
/// `material` (their wrecks' pieces too, if `wrecks`: they take a while).
fn assets(
    mesh: &mut impl FnMut(Mesh) -> Handle<Mesh>,
    material: &mut impl FnMut(StandardMaterial) -> Handle<StandardMaterial>,
    wrecks: bool,
) -> VehicleAssets {
    let builds: [fn() -> Vec<Part>; 7] = [motorcycle, sedan, jeep, helicopter, arthropod, skateboard, arthropod_drawn];
    let looks = builds.map(|build| {
        let look = |part: Part| {
            let bounds = part.layers.iter().filter_map(|l| l.bounds()).map(|(c, h)| (c - h, c + h));
            let (lo, hi) = bounds.fold((Vec3::MAX, Vec3::MIN), |(lo, hi), (a, b)| (lo.min(a), hi.max(b)));
            let middle = (lo + hi) * 0.5;
            let glass = on_glass(&part.layers[GLASS]);
            let hinge = hinge(part.role, middle - part.pivot);
            let meshes = part.layers.map(|l| (!l.is_empty()).then(|| mesh(l.moved(-part.pivot).mesh())));
            Look { role: part.role, pivot: part.pivot, meshes, middle, half: (hi - lo) * 0.5, hinge, glass }
        };
        build().into_iter().map(look).collect::<Vec<Look>>()
    });
    let wheels = Kind::ALL.map(|kind| [false, true].map(|back| wheel(kind, back)));
    let (rotor, blade, tail) = rotors();
    let legs = [&PLAIN, &DRAWN].map(arthropod_legs);
    let wreck = std::array::from_fn(|k| {
        // (Fewer for the motorcycle and the skateboard: they're small.)
        let pieces = match Kind::ALL[k] {
            Kind::Motorcycle => 5,
            Kind::Skateboard => 3,
            _ => 10,
        };
        let pieces = if wrecks { wreck_pieces(&builds[k](), pieces) } else { Vec::new() };
        pieces.into_iter().map(|(shape, c, h)| (mesh(shape.mesh()), c, h)).collect()
    });
    // One side drawn (insides are built as such): two would show both
    // where boxes meet.
    let solid = |base_color: Color, rough: f32, reflect: f32| StandardMaterial {
        base_color,
        perceptual_roughness: rough,
        reflectance: reflect,
        ..default()
    };
    // Each paint new, then dulled and darkened with wear.
    let paints = PAINTS
        .iter()
        .map(|&[r, g, b]| {
            let mut worn = |k: f32| {
                let dull = |c: u8| (c as f32 * (1.0 - 0.28 * k) + 34.0 * k) as u8;
                material(solid(srgb(dull(r), dull(g), dull(b)), 0.35 + 0.25 * k, 0.6 - 0.25 * k))
            };
            [worn(0.0), worn(1.0), worn(2.0)]
        })
        .collect();
    // A gauge's needle: a sliver tapering to its tip.
    let mut needle = Shape::default();
    needle.quad([Vec3::new(-0.12, -0.15, 0.0), Vec3::new(0.12, -0.15, 0.0), Vec3::new(0.036, 0.85, 0.0), Vec3::new(-0.036, 0.85, 0.0)], Vec3::NEG_Z, srgb(240, 70, 45));
    VehicleAssets {
        looks: looks.into(),
        wheels: wheels.clone().map(|pair| pair.map(|(tyre, _)| mesh(tyre.mesh()))),
        rims: wheels.map(|[(_, rim), _]| mesh(rim.mesh())),
        rotor: mesh(rotor.mesh()),
        blade: mesh(blade.mesh()),
        tail: mesh(tail.mesh()),
        base: material(solid(Color::WHITE, 0.6, 0.3)),
        glass: material(StandardMaterial {
            base_color: Color::srgba(0.45, 0.6, 0.7, 0.3),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.05,
            reflectance: 0.8,
            double_sided: true,
            cull_mode: None,
            ..default()
        }),
        lamps: material(StandardMaterial { unlit: true, ..default() }),
        lens: material(solid(srgb(150, 150, 158), 0.12, 0.6)),
        unlit: material(solid(srgb(46, 46, 50), 0.4, 0.3)),
        dark: material(solid(srgb(90, 90, 92), 0.25, 0.5)),
        shard: mesh(Cuboid::from_size(Vec3::ONE).into()),
        paints,
        charred: material(solid(srgb(30, 28, 27), 1.0, 0.05)),
        needle: mesh(needle.mesh()),
        wreck,
        legs: legs.map(|pair| pair.map(|l| mesh(l.mesh()))),
        flash: mesh(muzzle_flash().mesh()),
    }
}

/// Places on `glass` (a part's), spread over it, and which way it faces
/// there (out, as built).
fn on_glass(glass: &Shape) -> Vec<(Vec3, Vec3)> {
    let tris = glass.triangles();
    let area = |t: &[Vec3; 3]| (t[1] - t[0]).cross(t[2] - t[0]).length() * 0.5;
    let whole: f32 = tris.iter().map(area).sum();
    let mut out = Vec::new();
    // (A place a step apart over each triangle, the big ones more.)
    for t in &tris {
        let n = ((area(t) / whole.max(1e-6)) * 24.0).round().max(1.0) as usize;
        let face = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or(Vec3::Y);
        for k in 0..n {
            let (a, b) = ((k as f32 + 0.5) / n as f32, ((k * 7 + 3) % (n + 1)) as f32 / (n + 1) as f32);
            let (a, b) = if a + b > 1.0 { (1.0 - a, 1.0 - b) } else { (a, b) };
            out.push((t[0] + (t[1] - t[0]) * a + (t[2] - t[0]) * b, face));
        }
    }
    out
}

/// A vehicle's shell (its body, paintwork and lamps, as its build makes
/// them: the parts that come off are thrown whole) broken into so many
/// `pieces`, as its wreck falls apart: each closed over where it broke,
/// with its middle and how far it reaches.
fn wreck_pieces(parts: &[Part], pieces: usize) -> Vec<(Shape, Vec3, Vec3)> {
    let mut shell = Shape::default();
    for part in parts.iter().filter(|p| matches!(p.role, Role::Shell(_))) {
        for k in [BODY, PAINT, LAMPS] {
            shell.append(part.layers[k].clone());
        }
    }
    shell.shatter(pieces, 7 * pieces as u64, srgb(40, 37, 35))
}

/// A part smaller than this (its half size, m) is one of the lights on a
/// dashboard: black while it isn't lit, and not thrown as a wreck falls
/// apart.
const SPECK: f32 = 0.03;

/// What a wreck throws as it falls apart: a piece of its shell (its mesh
/// and material), or something of it whole (its entity, placed so from its
/// middle).
enum Thrown {
    Piece(Handle<Mesh>, Handle<StandardMaterial>),
    Whole(Entity, Transform),
}

/// A wreck falls apart: its shell in pieces, what's still on it (doors,
/// lids, wheels, rotors) whole, each flung out (gently if it just fell
/// apart, from where it was hit if it was hit), with a puff of soot (from
/// a burnt one) and a crash; and it's gone.
fn fall_apart(b: &mut Breaking, e: Entity, ride: &Ride) {
    let v = &ride.v;
    let (pos, rot, k) = (v.pos, v.shown(), v.kind as usize);
    let s = v.spec();
    let middle = pos + rot * s.com;
    // (A burnt wreck's charred; the skateboard's just broken.)
    let charred = if v.kind.burns() { &b.assets.charred } else { &b.assets.base };
    let mut thrown: Vec<(Thrown, Vec3, Vec3)> =
        b.assets.wreck[k].iter().map(|(mesh, c, h)| (Thrown::Piece(mesh.clone(), charred.clone()), *c, *h)).collect();
    let wheel = Vec3::new(s.wheel.1 * 0.5, s.wheel.0, s.wheel.0);
    thrown.extend(ride.wheels.iter().zip(s.wheels).map(|(&w, &(x, z))| (Thrown::Whole(w, Transform::IDENTITY), Vec3::new(x, s.wheel.0, z), wheel)));
    if let Some((main, tail)) = ride.rotors {
        thrown.push((Thrown::Whole(main, Transform::IDENTITY), HUB, Vec3::new(1.0, 0.05, 1.0)));
        thrown.push((Thrown::Whole(tail, Transform::IDENTITY), TAIL_HUB, Vec3::new(0.05, 0.6, 0.6)));
    }
    // (The arthropod's legs, each thigh and shin whole.)
    for (k, leg) in ride.legs.iter().enumerate() {
        let (upper, lower) = leg_pose(k, rot.inverse() * (v.feet[k].at - pos));
        for (part, at, long) in [(leg.thigh, upper, THIGH), (leg.shin, lower, SHIN)] {
            let centre = at.transform_point(Vec3::Z * long * 0.5);
            let offset = Transform::from_translation(at.translation - centre).with_rotation(at.rotation);
            thrown.push((Thrown::Whole(part, offset), centre, Vec3::new(0.07, 0.07, long * 0.5)));
        }
    }
    // (The doors and lids before what's inside.)
    // (Not the smallest of them, the lights on the dashboard: too small to see go.)
    let mut whole: Vec<&Piece> =
        ride.pieces.iter().filter(|p| !p.gone && !matches!(p.role, Role::Shell(_) | Role::Pane) && p.half.max_element() > SPECK).collect();
    whole.sort_by_key(|p| p.hinge.is_none());
    for p in whole {
        let centre = p.moved(p.middle);
        thrown.push((Thrown::Whole(p.entity, Transform::from_translation(p.pivot - centre).with_rotation(p.turned())), centre, p.half));
    }
    let n = b.gibs.budget(thrown.len());
    let mut seed = e.to_bits().wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut rand = || {
        seed ^= seed >> 29;
        seed = seed.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        (seed >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
    };
    let up = v.up();
    for (what, centre, half) in thrown.into_iter().take(n) {
        let at = pos + rot * centre;
        let out = (at - middle).normalize_or(up);
        let vel = match ride.blow.filter(|_| ride.health <= 0.0) {
            Some((from, damage)) => {
                let away = (at - from).normalize_or(out);
                v.vel + away * (2.0 + damage / 15.0).clamp(2.0, 12.0) * (0.7 + 0.3 * rand().abs()) + up * (1.0 + rand().abs())
            }
            // Slumping apart.
            None => v.vel + out * (0.4 + 0.5 * rand().abs()) + up * 0.4 * rand().abs(),
        };
        let spin = Vec3::new(rand(), rand(), rand()) * if ride.blow.is_some() && ride.health <= 0.0 { 6.0 } else { 1.5 };
        let radius = half.min_element().clamp(0.05, 0.4);
        let debris = Debris::new(vel, spin, radius, 8.0 + 4.0 * rand().abs(), false);
        match what {
            Thrown::Piece(mesh, material) => {
                crate::effects::tear_off(b.commands, b.gibs, (Mesh3d(mesh), MeshMaterial3d(material)), Transform::from_translation(-centre), (at, rot), debris);
            }
            Thrown::Whole(part, offset) => b.throw(part, offset, (at, rot), debris),
        }
    }
    for _ in (0..3).filter(|_| v.kind.burns()) {
        b.effects.burst(Burst::Soot, middle + v.frame.out(Vec3::new(rand(), 0.3 * rand().abs(), rand()) * 0.8), up);
    }
    // (A wreck's panels and parts coming down; the skateboard's deck
    // snapping.)
    match v.kind.burns() {
        true => b.sfx.at(Sound::Wreck, middle),
        false => b.sfx.cue(Sound::WoodBreak, Some(middle), 0.8, 1.3),
    }
    b.commands.entity(e).despawn();
}

/// A box from corner ranges.
fn slab(s: &mut Shape, (x0, x1): (f32, f32), (y0, y1): (f32, f32), (z0, z1): (f32, f32), color: Color) {
    let c = Vec3::new(x0 + x1, y0 + y1, z0 + z1) * 0.5;
    s.cuboid(c, Vec3::new(x1 - x0, y1 - y0, z1 - z0) * 0.5, Quat::IDENTITY, color);
}

const DARK: (u8, u8, u8) = (38, 38, 42);
const TRIM: (u8, u8, u8) = (88, 88, 94);
const METAL: (u8, u8, u8) = (170, 172, 178);
const SEAT: (u8, u8, u8) = (70, 58, 48);

fn c((r, g, b): (u8, u8, u8)) -> Color {
    srgb(r, g, b)
}

/// A solid turned about the x axis through `at`: `profile` its outline, as
/// (along the axis, out from it), going round it with the outside on its
/// left; `sides` sided; each stretch of the outline in the colour `color`
/// gives it.
fn lathe(s: &mut Shape, at: Vec3, profile: &[(f32, f32)], sides: usize, color: impl Fn(usize) -> Color) {
    let ring = |x: f32, r: f32, k: usize| {
        let t = TAU * k as f32 / sides as f32;
        at + Vec3::new(x, r * t.cos(), r * t.sin())
    };
    for (n, pair) in profile.windows(2).enumerate() {
        let ((x0, r0), (x1, r1)) = (pair[0], pair[1]);
        for k in 0..sides {
            let t = TAU * (k as f32 + 0.5) / sides as f32;
            let out = Vec3::new(r0 - r1, (x1 - x0) * t.cos(), (x1 - x0) * t.sin()).normalize_or_zero();
            let q = [ring(x0, r0, k), ring(x0, r0, k + 1), ring(x1, r1, k + 1), ring(x1, r1, k)];
            let inside = (q[0] + q[1] + q[2] + q[3]) * 0.25 - out;
            // (On the axis, a ring's a point.)
            if r0 <= 0.0 {
                s.tri(q[0], q[2], q[3], inside, color(n));
            } else if r1 <= 0.0 {
                s.tri(q[0], q[1], q[2], inside, color(n));
            } else {
                s.quad(q, inside, color(n));
            }
        }
    }
}

/// A flat piece: `outline` one face of it (a convex one, its corners in
/// order round it), the other `back` from that; closed round its edge.
fn prism(s: &mut Shape, outline: &[Vec3], back: Vec3, color: Color) {
    let n = outline.len();
    let middle = outline.iter().sum::<Vec3>() / n as f32 + back * 0.5;
    for k in 1..n - 1 {
        s.tri(outline[0], outline[k], outline[k + 1], middle, color);
        s.tri(outline[0] + back, outline[k] + back, outline[k + 1] + back, middle, color);
    }
    for k in 0..n {
        let (a, b) = (outline[k], outline[(k + 1) % n]);
        s.quad([a, b, b + back, a + back], middle, color);
    }
}

/// A wing over a wheel: a panel from `x.0` (its inside) out to `x.1`, from
/// `z.0` to `z.1` along and from `y.0` up to `y.1`, with an arch cut
/// through it round the wheel at `hub` (along, up), `r` in radius: no
/// wider than the panel, its top as high as the panel's (the panel's
/// fanned to it from its top corners: lower, and a gap's left over it).
/// (Its top and its ends, against the body, are left open.)
fn wing(s: &mut Shape, x: (f32, f32), z: (f32, f32), y: (f32, f32), hub: (f32, f32), r: f32, color: Color) {
    const STEPS: usize = 8;
    let at = |x: f32, p: Vec2| Vec3::new(x, p.y, p.x);
    // Where the arch meets the panel's foot, as an angle up from level.
    let foot = ((y.0 - hub.1) / r).clamp(-1.0, 1.0).asin();
    let middle = (x.0 + x.1) * 0.5;
    for (end, from) in [(z.0, PI - foot), (z.1, foot)] {
        // From the foot of the arch on this side up to its top, and the
        // corner of the panel over it: the panel's a fan from there.
        let arc: Vec<Vec2> = (0..=STEPS)
            .map(|k| {
                let a = from + (PI * 0.5 - from) * k as f32 / STEPS as f32;
                Vec2::new(hub.0 + r * a.cos(), hub.1 + r * a.sin())
            })
            .collect();
        let (corner, low) = (Vec2::new(end, y.1), Vec2::new(end, y.0));
        let mut fan = vec![low];
        fan.extend(&arc);
        for pair in fan.windows(2).filter(|p| p[0].distance(p[1]) > 2e-3) {
            for (face, behind) in [(x.1, x.0), (x.0, x.1)] {
                s.tri(at(face, corner), at(face, pair[0]), at(face, pair[1]), at(behind, (corner + pair[0] + pair[1]) / 3.0), color);
            }
        }
        // The arch's lip, facing the wheel; the panel's foot, facing down.
        for pair in arc.windows(2) {
            let mid = at(middle, (pair[0] + pair[1]) * 0.5);
            let away = mid * 2.0 - at(middle, Vec2::new(hub.0, hub.1));
            s.quad([at(x.0, pair[0]), at(x.1, pair[0]), at(x.1, pair[1]), at(x.0, pair[1])], away, color);
        }
        if low.distance(arc[0]) > 2e-3 {
            let mid = at(middle, (low + arc[0]) * 0.5);
            s.quad([at(x.0, low), at(x.1, low), at(x.1, arc[0]), at(x.0, arc[0])], mid + Vec3::Y, color);
        }
    }
}

/// A kind's tyre and its rim (a `back` wheel's, else a front one's), the
/// axle along x.
fn wheel(kind: Kind, back: bool) -> (Shape, Shape) {
    let (r, w) = kind.spec().wheel;
    let (mut tyre, mut rim) = (Shape::default(), Shape::default());
    if kind == Kind::Motorcycle {
        return bike_wheel(back);
    }
    if kind == Kind::Sedan {
        // The tyre, its shoulders rounded off, round a steel wheel; over
        // that a cap either side (the rim that comes off): dished, slotted
        // (so it's seen to turn), a boss in its middle.
        let h = w * 0.5;
        let bore = r * 0.58;
        lathe(&mut tyre, Vec3::ZERO, &[(-h, bore), (-h, r * 0.9), (-h * 0.7, r), (h * 0.7, r), (h, r * 0.9), (h, bore), (-h, bore)], 16, |_| c((28, 28, 30)));
        tyre.tube(Vec3::X * -0.03, Vec3::X * 0.03, (bore, bore), 16, c((52, 52, 56)));
        let face = [(h + 0.004, 0.0), (h + 0.004, 0.036), (h - 0.002, 0.046), (h - 0.005, 0.15), (h + 0.002, 0.168), (h + 0.002, bore - 0.004), (h - 0.012, bore + 0.003)];
        let mut outline: Vec<(f32, f32)> = face.iter().map(|&(x, r)| (-x, r)).collect();
        outline.extend(face.iter().rev());
        let n = outline.len() - 1;
        lathe(&mut rim, Vec3::ZERO, &outline, 16, |k| c(if k == 2 || k == n - 3 { (126, 128, 134) } else { METAL }));
        for side in [-1.0f32, 1.0] {
            for k in 0..8 {
                let a = TAU * k as f32 / 8.0;
                let at = |r: f32, da: f32| Vec3::new((h + 0.0005) * side, r * (a + da).cos(), r * (a + da).sin());
                rim.quad([at(0.08, -0.16), at(0.08, 0.16), at(0.135, 0.13), at(0.135, -0.13)], Vec3::ZERO, c((18, 18, 20)));
            }
        }
        return (tyre, rim);
    }
    if kind == Kind::Jeep {
        // A knobbly tyre: square-shouldered, the blocks of its tread in
        // two rows round it, each a half step on from the other's. In it a
        // steel wheel, its middle sunk well in: a cap over the hub, five
        // nuts round it, a flat ring with holes round it, the rim's flange.
        let h = w * 0.5;
        let bore = r * 0.56;
        let carcass = r - 0.025;
        let rubber = c((28, 28, 30));
        let outline = [(-h, bore), (-h, r * 0.8), (-h + 0.02, carcass - 0.012), (-h + 0.035, carcass), (h - 0.035, carcass), (h - 0.02, carcass - 0.012), (h, r * 0.8), (h, bore), (-h, bore)];
        lathe(&mut tyre, Vec3::ZERO, &outline, 16, |_| rubber);
        for k in 0..18 {
            for (row, x) in [(0.0f32, -0.07f32), (0.5, 0.07)] {
                let turn = Quat::from_rotation_x(TAU * (k as f32 + row) / 18.0);
                tyre.cuboid(turn * Vec3::new(x, carcass + 0.01, 0.0), Vec3::new(0.06, 0.016, 0.035), turn, rubber);
            }
        }
        tyre.tube(Vec3::X * -0.05, Vec3::X * 0.05, (bore, bore), 16, c((52, 52, 56)));
        let face = [(h - 0.03, 0.0), (h - 0.03, 0.045), (h - 0.055, 0.06), (h - 0.055, 0.12), (h - 0.025, 0.15), (h - 0.025, 0.2), (h + 0.004, bore - 0.012), (h + 0.004, bore - 0.002), (h - 0.012, bore + 0.003)];
        let mut outline: Vec<(f32, f32)> = face.iter().map(|&(x, r)| (-x, r)).collect();
        outline.extend(face.iter().rev());
        let n = outline.len() - 2;
        lathe(&mut rim, Vec3::ZERO, &outline, 16, |k| c(if k == 0 || k == n { METAL } else { (104, 106, 108) }));
        for side in [-1.0f32, 1.0] {
            for k in 0..5 {
                let a = TAU * k as f32 / 5.0;
                let at = |x: f32, r: f32| Vec3::new(x * side, r * a.cos(), r * a.sin());
                rim.tube(at(h - 0.055, 0.09), at(h - 0.04, 0.09), (0.011, 0.011), 6, c(METAL));
                // A hole, between two nuts.
                let (a, hole) = (a + TAU / 10.0, at(h - 0.022, 0.0));
                let round = |j: usize| {
                    let t = TAU * j as f32 / 8.0;
                    hole + Vec3::new(0.0, 0.175 * a.cos() + 0.018 * t.cos(), 0.175 * a.sin() + 0.018 * t.sin())
                };
                let middle = hole + Vec3::new(0.0, 0.175 * a.cos(), 0.175 * a.sin());
                for j in 0..8 {
                    rim.tri(middle, round(j), round(j + 1), middle - Vec3::X * side, c((18, 18, 20)));
                }
            }
        }
        return (tyre, rim);
    }
    if kind == Kind::Skateboard {
        // A urethane wheel, its edges rounded; the bearing in its middle
        // (what comes off), a little proud of it either side.
        let (h, bore) = (w * 0.5, 0.011);
        let outline = [(-h, bore), (-h, r * 0.8), (-h * 0.75, r * 0.96), (-h * 0.4, r), (h * 0.4, r), (h * 0.75, r * 0.96), (h, r * 0.8), (h, bore), (-h, bore)];
        lathe(&mut tyre, Vec3::ZERO, &outline, 14, |_| c((236, 228, 206)));
        rim.tube(Vec3::X * (-h - 0.002), Vec3::X * (h + 0.002), (bore - 0.0005, bore - 0.0005), 8, c(METAL));
        return (tyre, rim);
    }
    tyre.tube(Vec3::X * (-w * 0.5), Vec3::X * (w * 0.5), (r, r), 14, c((28, 28, 30)));
    rim.tube(Vec3::X * (-w * 0.5 - 0.006), Vec3::X * (w * 0.5 + 0.006), (r * 0.55, r * 0.55), 10, c(METAL));
    (tyre, rim)
}

/// The skateboard: its deck, grip tape on the wood, its underside painted,
/// flat between its trucks and kicked up at the nose and the tail, rounded
/// off at both; under it, a truck at either end: its baseplate screwed to
/// the deck, the kingpin down through the bushings to the hanger, and the
/// axle through the hanger out to the wheels (which are on their own:
/// [`wheel`]).
fn skateboard() -> Vec<Part> {
    let mut m = Model::default();
    let [mut body, mut paint, glass, lamps] = [(); 4].map(|_| Shape::default());
    let v = Vec3::new;
    let (top, half, wide, thick) = DECK;
    // (Where the kicks begin, and how steeply they rise.)
    let flat = half - 0.1;
    let rise = KICK.atan2(half - flat);
    // Top down: the grip tape, the wood and the paint under it.
    let grip = 0.003;
    for (from, to, color) in [(0.0, grip, Some(c((26, 26, 28)))), (grip, thick - grip, Some(c((206, 170, 120)))), (thick - grip, thick, None)] {
        let (shape, color) = match color {
            Some(color) => (&mut body, color),
            None => (&mut paint, Color::WHITE),
        };
        let middle = [(-wide, -flat), (wide, -flat), (wide, flat), (-wide, flat)].map(|(x, z)| v(x, top - from, z));
        prism(shape, &middle, Vec3::NEG_Y * (to - from), color);
        for end in [-1.0f32, 1.0] {
            // Along the kick, up from where it begins, and out of it.
            let along = v(0.0, rise.sin(), end * rise.cos());
            let out = v(0.0, rise.cos(), -end * rise.sin());
            let long = (half - flat) / rise.cos();
            let start = v(0.0, top, end * flat) - out * from;
            let round = (long - wide).max(0.0);
            let at = |u: f32, w: f32| start + along * u + Vec3::X * w;
            let mut outline = vec![at(0.0, -wide)];
            outline.extend((0..=8).map(|k| {
                let a = -FRAC_PI_2 + PI * k as f32 / 8.0;
                at(round + wide * a.cos(), wide * a.sin())
            }));
            outline.push(at(0.0, wide));
            prism(shape, &outline, -out * (to - from), color);
        }
    }
    // The trucks.
    for end in [-1.0f32, 1.0] {
        let z = end * TRUCKS.0;
        let under = top - thick;
        slab(&mut body, (-0.032, 0.032), (under - 0.008, under), span(z - end * 0.055, z - end * 0.005), c(ALLOY));
        body.tube(v(0.0, under - 0.008, z - end * 0.03), v(0.0, 0.052, z), (0.016, 0.014), 10, c((214, 64, 44)));
        body.tube(v(0.0, under - 0.004, z - end * 0.03), v(0.0, 0.04, z + end * 0.004), (0.0045, 0.0045), 6, c(METAL));
        body.cuboid(v(0.0, 0.042, z), v(0.06, 0.011, 0.015), Quat::IDENTITY, c(ALLOY));
        body.tube(v(-TRUCKS.1 - 0.024, SKATEBOARD.wheel.0, z), v(TRUCKS.1 + 0.024, SKATEBOARD.wheel.0, z), (0.004, 0.004), 6, c(METAL));
    }
    m.shell([body, paint, glass, lamps], (-0.15, 0.15));
    m.done()
}

/// A steering wheel's column, from the wheel at `at` forward into the
/// dashboard at `dash` (the wheel itself turns: [`steering_wheel`]).
fn steering_wheel_column(s: &mut Shape, at: Vec3, dash: Vec3) {
    s.tube(at, dash, (0.025, 0.025), 5, c(DARK));
}

/// How a steering wheel is tilted towards the driver, and how far it turns
/// either way at full lock (radians).
const WHEEL_TILT: f32 = 1.15;
const WHEEL_LOCK: f32 = 120.0 * PI / 180.0;

/// A steering wheel, centred on its hub and tilted to the driver: a rim, a
/// hub and three spokes (so it's seen to turn).
fn steering_wheel() -> Shape {
    let mut s = Shape::default();
    let tilt = Quat::from_rotation_x(WHEEL_TILT);
    s.ring(Vec3::ZERO, tilt, (0.17, 0.022), (16, 4), c(DARK));
    s.ball(Vec3::ZERO, Vec3::splat(0.04), 0, c(DARK));
    for spoke in [Vec3::X, Vec3::NEG_X, Vec3::Z] {
        s.tube(Vec3::ZERO, tilt * (spoke * 0.16), (0.014, 0.01), 4, c(DARK));
    }
    s
}

/// How wide a seam is, either side of its line.
const SEAM: f32 = 0.006;

/// A panel's seam: a thin dark groove from `a` to `b` along a face whose
/// outside is `out` (a unit vector), standing a hair proud of it.
fn seam(s: &mut Shape, a: Vec3, b: Vec3, out: Vec3) {
    let along = (b - a).normalize_or(Vec3::X);
    let rot = Quat::from_mat3(&Mat3::from_cols(along, out, along.cross(out)));
    s.cuboid((a + b) * 0.5 + out * 0.002, Vec3::new(a.distance(b) * 0.5, 0.003, SEAM), rot, c(DARK));
}

/// A rectangle of seams on a face (`out` its outside), round corners
/// `a`, `b`, `c` and `d` in order: the first and third reaching over the
/// corners, the others between them (so none lies over another).
fn panel(s: &mut Shape, corners: [Vec3; 4], out: Vec3) {
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        let along = (b - a).normalize_or(Vec3::X) * SEAM;
        if k % 2 == 0 {
            seam(s, a - along, b + along, out);
        } else {
            seam(s, a + along, b - along, out);
        }
    }
}

/// A gauge on a dashboard face looking towards +z (turned `face`: see
/// [`dial_face`]), centred `at`: a dark bezel and a lit dial, with ticks
/// round its sweep (its needle's a part of its own, turned as it reads:
/// [`DIALS`]).
fn gauge(body: &mut Shape, lamps: &mut Shape, at: Vec3, r: f32, dial: Color, face: Quat) {
    let out = face * Vec3::Z;
    body.tube(at, at + out * 0.012, (r * 1.18, r * 1.18), 12, c(DARK));
    lamps.tube(at + out * 0.012, at + out * 0.016, (r, r), 12, dial);
    for k in 0..=8 {
        let a = -SWEEP + 2.0 * SWEEP * k as f32 / 8.0;
        let (dir, z) = (face * Vec3::new(a.sin(), a.cos(), 0.0), out * 0.0195);
        let across = face * Vec3::new(a.cos(), -a.sin(), 0.0) * (r * 0.035);
        let (a, b) = (at + z + dir * (r * 0.72), at + z + dir * (r * 0.92));
        lamps.quad([a - across, a + across, b + across, b - across], at, srgb(40, 44, 52));
    }
}

/// From the lower of `a` and `b` to the higher.
fn span(a: f32, b: f32) -> (f32, f32) {
    (a.min(b), a.max(b))
}

/// A number plate on a face looking along `out` (z), centred `at`.
fn plate(s: &mut Shape, at: Vec3, out: f32) {
    // (Each layer on the one under it.)
    slab(s, (at.x - 0.27, at.x + 0.27), (at.y - 0.065, at.y + 0.065), span(at.z, at.z + 0.008 * out), c(DARK));
    slab(s, (at.x - 0.255, at.x + 0.255), (at.y - 0.05, at.y + 0.05), span(at.z + 0.008 * out, at.z + 0.011 * out), srgb(236, 232, 214));
    for k in 0..6 {
        let x = at.x - 0.18 + k as f32 * 0.072;
        slab(s, (x - 0.018, x + 0.018), (at.y - 0.03, at.y + 0.03), span(at.z + 0.011 * out, at.z + 0.014 * out), c(DARK));
    }
}

/// What a part of a vehicle's model is: how it moves, and what wear does
/// to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role {
    /// The shell, fixed, in a zone (0 the front, 1 the cabin, 2 the back;
    /// the helicopter's nose, cabin and tail): wear is had zone by zone.
    Shell(usize),
    /// A door on side `.0` (-1 left, 1 right), hinged along its front edge
    /// (its pivot); its window rides on it.
    Door(f32),
    /// The bonnet, hinged at the windscreen end; the boot lid (the jeep's
    /// tailgate), hinged at its front (its foot).
    Bonnet,
    Boot,
    /// A pane of glass.
    Pane,
    /// A lamp, and what it's for (which says when it's lit).
    Lamp(Lamp),
    /// The controls: a car's steering wheel; the motorcycle's handlebar
    /// with its fork; a pedal (a car's brake 0 and throttle 1; the
    /// helicopter's left 0 and right 1); the handbrake; the gear stick; the
    /// helicopter's cyclic and collective.
    Steering,
    Bars,
    Pedal(usize),
    Handbrake,
    Gear,
    Cyclic,
    Collective,
    /// The motorcycle's: the sliders of its fork (and what's on them: the
    /// mudguard, the brake), turning with its bars and sliding up and down
    /// with its front wheel; its swingarm, rising and falling about its
    /// pivot with its back wheel; a lever on its bars (its front brake 0,
    /// on the right; its clutch 1, on the left); its side stand, hinged
    /// under the left footpeg, down while it's parked.
    Fork,
    Swingarm,
    Lever(usize),
    Stand,
    /// A radio aerial, standing on its foot (its pivot), whipping back and
    /// forth as the vehicle speeds up and slows.
    Aerial,
    /// The arthropod's: a stick in its cab (0 the left, that it walks by;
    /// 1 the right, that turns it), leaning on its foot as it's pushed; a
    /// turret (0 the left, 1 the right) on its ball, turned as it aims.
    Stick(usize),
    Turret(usize),
}

/// What a lamp is for: when it's lit ([`Ride::shines`]). Unlit, its lens
/// shows; broken, it's dark for good.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lamp {
    /// A headlight (the helicopter's searchlight), casting that one of the
    /// vehicle's lights: lit with the lights.
    Head(usize),
    /// A tail lamp, or any other that's lit with the lights (the
    /// helicopter's at its sides and tail, the dashboard's tell-tale).
    Tail,
    /// Lit while it brakes; while it's backing up; flashing as it turns to
    /// side `.0` (-1 left, 1 right: outside, and the arrow on the dashboard).
    Brake,
    Reverse,
    Turn(f32),
    /// The dashboard's dials and its screen: lit while someone's in it.
    Dash,
    /// The dashboard's warnings: the handbrake's on; the engine's had a
    /// beating.
    Handbrake,
    Warning,
    /// The light in the roof: on while a door's open, and a little after.
    Cabin,
    /// The helicopter's anti-collision beacons: flashing while it's
    /// running (whether its lights are on or not).
    Beacon,
}
/// in the vehicle's frame), and its four layers (body, paintwork, glass,
/// lamps), built in the vehicle's frame.
pub(crate) struct Part {
    pub role: Role,
    pub pivot: Vec3,
    pub layers: [Shape; 4],
}

/// The layers, by index.
const BODY: usize = 0;
const PAINT: usize = 1;
const GLASS: usize = 2;
const LAMPS: usize = 3;

/// A vehicle's model in the making: its parts.
#[derive(Default)]
struct Model(Vec<Part>);

impl Model {
    /// The layers of the part with `role` about `pivot` (made the first
    /// time it's asked for).
    fn part(&mut self, role: Role, pivot: Vec3) -> &mut [Shape; 4] {
        let k = match self.0.iter().position(|p| p.role == role && p.pivot == pivot) {
            Some(k) => k,
            None => {
                self.0.push(Part { role, pivot, layers: Default::default() });
                self.0.len() - 1
            }
        };
        &mut self.0[k].layers
    }

    /// The shell's layers, `whole`, split into its zones at `cuts` along z
    /// (in front of the first, behind the second, between).
    fn shell(&mut self, whole: [Shape; 4], cuts: (f32, f32)) {
        for (k, layer) in whole.into_iter().enumerate() {
            let front = layer.clone().clip(Vec3::Z * cuts.0, Vec3::Z);
            let back = layer.clone().clip(Vec3::Z * cuts.1, Vec3::NEG_Z);
            let middle = layer.clip(Vec3::Z * cuts.0, Vec3::NEG_Z).clip(Vec3::Z * cuts.1, Vec3::Z);
            for (zone, piece) in [front, middle, back].into_iter().enumerate() {
                if !piece.is_empty() {
                    self.part(Role::Shell(zone), Vec3::ZERO)[k].append(piece);
                }
            }
        }
    }

    fn done(self) -> Vec<Part> {
        self.0.into_iter().filter(|p| p.layers.iter().any(|l| !l.is_empty())).collect()
    }
}

/// Pedals under the feet (over the cab's floor), each hinged at the top
/// of its arm (where [`Vehicle::control`] has it): a car's the brake, the
/// throttle right of it and the clutch left of it, each on a bracket
/// standing on the floor.
fn pedals(m: &mut Model, s: &Spec) {
    let floor = s.floor;
    let car = !s.gears.is_empty();
    for k in 0..if car { 3 } else { 2 } {
        let f = s.pedal(k);
        let pivot = s.pedal_hinge(k);
        let pedal = &mut m.part(Role::Pedal(k), pivot)[BODY];
        pedal.cuboid(Vec3::new(f.x, floor + 0.05, f.z - 0.04), Vec3::new(0.045, 0.01, 0.075), Quat::from_rotation_x(-0.5), c(TRIM));
        pedal.tube(Vec3::new(f.x, floor + 0.07, f.z - 0.1), pivot, (0.01, 0.01), 4, c(DARK));
        if car {
            let bracket = &mut m.part(Role::Shell(1), Vec3::ZERO)[BODY];
            slab(bracket, (f.x - 0.016, f.x + 0.016), (floor, pivot.y + 0.012), (pivot.z - 0.03, pivot.z - 0.012), c(DARK));
            bracket.tube(pivot - Vec3::X * 0.024, pivot + Vec3::X * 0.024, (0.007, 0.007), 4, c(METAL));
        }
    }
}

/// A gear stick standing where the spec says, up to its knob.
fn gear_stick(m: &mut Model, s: &Spec) {
    let (base, knob) = s.stick;
    let stick = &mut m.part(Role::Gear, base)[BODY];
    stick.tube(base, knob - (knob - base).normalize() * 0.02, (0.012, 0.012), 5, c(METAL));
    stick.ball(knob, Vec3::splat(0.03), 1, c(DARK));
}

/// A handbrake lever lying back from its hinge where the spec says
/// (lifted while on).
fn handbrake(m: &mut Model, s: &Spec) {
    let at = s.lever;
    let lever = &mut m.part(Role::Handbrake, at)[BODY];
    lever.cuboid(at + Vec3::new(0.0, 0.015, 0.1), Vec3::new(0.02, 0.015, 0.12), Quat::IDENTITY, c(DARK));
    lever.cuboid(at + Vec3::new(0.0, 0.02, 0.2), Vec3::new(0.022, 0.018, 0.035), Quat::IDENTITY, c(TRIM));
    m.part(Role::Shell(1), Vec3::ZERO)[BODY].cuboid(at - Vec3::Y * 0.02, Vec3::new(0.03, 0.02, 0.05), Quat::IDENTITY, c(DARK));
}

/// A door's inside on side `side` (its inner face at `x`): a trim panel
/// from `y` low to high and `z` front to back, an armrest with the window's
/// switch on it (or, `crank`, a winder on the panel), a pull handle above
/// it and a pocket low down. (What's on the panel is sunk into it, each a
/// little deeper than the last, so none of their faces lie in one plane.)
fn door_inside(s: &mut Shape, side: f32, x: f32, (y0, y1): (f32, f32), (z0, z1): (f32, f32), crank: bool) {
    let inward = -side;
    let x1 = x + inward * 0.02;
    let from = |deep: f32, out: f32| span(x1 - inward * deep, x1 + inward * out);
    slab(s, span(x, x1), (y0, y1), (z0 + 0.06, z1 - 0.03), c(TRIM));
    let mid = (z0 + z1) * 0.5;
    let arm = y0 + (y1 - y0) * 0.55;
    slab(s, from(0.004, 0.06), (arm - 0.03, arm + 0.02), (mid - 0.18, z1 - 0.08), c(SEAT));
    slab(s, from(0.008, 0.03), (arm + 0.06, arm + 0.09), (mid - 0.24, mid - 0.12), c(METAL));
    slab(s, from(0.012, 0.04), (y0 + 0.04, y0 + 0.16), (z0 + 0.1, z1 - 0.12), c(DARK));
    if crank {
        let at = Vec3::new(x1 - inward * 0.006, arm + 0.15, mid + 0.1);
        s.tube(at, at + Vec3::X * inward * 0.036, (0.012, 0.012), 4, c(METAL));
        s.tube(at + Vec3::X * inward * 0.036, at + Vec3::new(inward * 0.036, -0.06, 0.02), (0.008, 0.008), 4, c(METAL));
        s.ball(at + Vec3::new(inward * 0.056, -0.06, 0.02), Vec3::splat(0.014), 0, c(DARK));
    } else {
        slab(s, span(x1 + inward * 0.012, x1 + inward * 0.05), (arm + 0.019, arm + 0.03), (mid - 0.02, mid + 0.06), c(DARK));
    }
}

/// A box with no top (an engine bay, a boot): its floor at `y0`, walls up
/// to `y1`, `t` thick, from `x` side to side and `z` front to back. (The
/// floor between the walls, the ends between the sides: none of their
/// faces lie over another's.)
fn bay(s: &mut Shape, (x0, x1): (f32, f32), (y0, y1): (f32, f32), (z0, z1): (f32, f32), t: f32, color: Color) {
    slab(s, (x0 + t, x1 - t), (y0, y0 + t), (z0 + t, z1 - t), color);
    slab(s, (x0, x0 + t), (y0, y1), (z0, z1), color);
    slab(s, (x1 - t, x1), (y0, y1), (z0, z1), color);
    slab(s, (x0 + t, x1 - t), (y0, y1), (z0, z0 + t), color);
    slab(s, (x0 + t, x1 - t), (y0, y1), (z1 - t, z1), color);
}

/// An engine block on a bay's floor at `at` (its middle), `size` its half
/// size: a cover on top, the exhaust's pipes down one side, a cap on the
/// cover (all of it under `size.y * 2 + 0.07`).
fn engine(s: &mut Shape, at: Vec3, size: Vec3) {
    s.cuboid(at + Vec3::Y * size.y, size, Quat::IDENTITY, c((54, 54, 58)));
    s.cuboid(at + Vec3::Y * (size.y * 2.0 + 0.015), Vec3::new(size.x * 0.8, 0.015, size.z * 0.85), Quat::IDENTITY, c(METAL));
    for k in 0..4 {
        let z = at.z - size.z * 0.6 + k as f32 * size.z * 0.4;
        s.tube(Vec3::new(at.x + size.x, at.y + size.y * 1.5, z), Vec3::new(at.x + size.x + 0.08, at.y + size.y * 0.8, z), (0.025, 0.025), 5, c(TRIM));
    }
    s.cuboid(at + Vec3::new(-size.x * 0.5, size.y * 2.0 + 0.045, -size.z * 0.6), Vec3::new(0.06, 0.025, 0.06), Quat::IDENTITY, c((150, 40, 30)));
}

/// The part of `glass` (a side window) between `z0` and `z1`.
fn window_part(glass: &Shape, (z0, z1): (f32, f32)) -> Shape {
    glass.clone().clip(Vec3::Z * z0, Vec3::NEG_Z).clip(Vec3::Z * z1, Vec3::Z)
}

/// The sedan's doors on each side, front then back: from and to along it,
/// and whether the window's wound by hand.
const SEDAN_DOORS: [(f32, f32, bool); 2] = [(-0.93, 0.22, false), (0.25, 0.98, true)];
/// How big round the arches over its wheels are.
const ARCH: f32 = 0.38;
/// Its lamps' colours: indicators, tail lamps, brake lamps, the dials.
const AMBER: (u8, u8, u8) = (255, 168, 40);
const TAIL_RED: (u8, u8, u8) = (176, 24, 24);
const BRAKE_RED: (u8, u8, u8) = (255, 52, 40);
const DIAL: (u8, u8, u8) = (210, 236, 255);

/// The sedan's side glass on side `side`: where its point `z` along and
/// `y` up is (it leans in as it rises), and which way it faces out.
fn side_glass(side: f32, z: f32, y: f32) -> Vec3 {
    Vec3::new(side * (0.785 - 0.0314 * (y - 1.0) / 0.72), y, z)
}

fn side_glass_out(side: f32) -> Vec3 {
    Vec3::new(side, 0.0314 / 0.72, 0.0).normalize()
}

/// The outline of the glass in the sedan's door `k` (0 the front), round it
/// from where it comes up out of the door at the front to where it goes
/// back in, as (along, up): the front door's leaning back along the
/// windscreen's pillar.
fn sedan_door_glass(k: usize) -> [Vec2; 4] {
    let (z0, z1, _) = SEDAN_DOORS[k];
    let front = if k == 0 { Vec2::new(-0.58, 1.72) } else { Vec2::new(z0, 1.72) };
    [Vec2::new(z0, 1.0), front, Vec2::new(z1, 1.72), Vec2::new(z1, 1.0)]
}

/// A frame round a window, inside its edges: the band from `from` to `to`
/// in from each edge of `outline` (the window's corners, round it from
/// where it comes up out of the door to where it goes back in, as (along,
/// up)), mitred at the corners and cut off level at the door's top (`foot`),
/// `deep` thick across the glass: `on` puts a point of the outline on the
/// glass, which faces `out`. Its rubber seal, `seal` wide along the frame's
/// inner edge, lines that edge and both its faces there (3 mm proud of
/// them), in `rubber`.
#[allow(clippy::too_many_arguments)]
fn window_frame(
    (s, rubber): (&mut [Shape; 4], Color),
    outline: &[Vec2],
    (from, to, seal): (f32, f32, f32),
    foot: f32,
    deep: f32,
    on: impl Fn(Vec2) -> Vec3,
    out: Vec3,
    color: Color,
) {
    let n = outline.len();
    let centre = outline.iter().sum::<Vec2>() / n as f32;
    let along: Vec<Vec2> = (0..n - 1).map(|k| (outline[k + 1] - outline[k]).normalize()).collect();
    let inward: Vec<Vec2> = (0..n - 1)
        .map(|k| {
            let m = along[k].perp();
            if m.dot(centre - outline[k]) < 0.0 { -m } else { m }
        })
        .collect();
    // Where the band's edge `t` in is at corner `k`: mitred between the
    // edges either side of it; at either end, where it meets the door.
    let at = |k: usize, t: f32| {
        if k == 0 || k == n - 1 {
            let e = if k == 0 { 0 } else { n - 2 };
            let p = outline[k] + inward[e] * t;
            p + along[e] * ((foot - p.y) / along[e].y)
        } else {
            let (a, b) = (inward[k - 1], inward[k]);
            outline[k] + (a + b) * (t / (1.0 + a.dot(b)))
        }
    };
    let proud = 0.003;
    for k in 0..n - 1 {
        let quad = [at(k, from), at(k + 1, from), at(k + 1, to), at(k, to)].map(|p| on(p) - out * (deep * 0.5));
        prism(&mut s[PAINT], &quad, out * deep, color);
        // The seal: on each face, and along the inner edge between them.
        let strip = [at(k, to - seal), at(k + 1, to - seal), at(k + 1, to), at(k, to)].map(&on);
        let middle = strip.iter().sum::<Vec3>() / 4.0;
        for way in [1.0f32, -1.0] {
            let lift = out * way * (deep * 0.5 + proud);
            s[BODY].quad(strip.map(|p| p + lift), middle, rubber);
        }
        let edge = [at(k, to + proud), at(k + 1, to + proud)].map(&on);
        let across = out * (deep * 0.5);
        s[BODY].quad([edge[0] - across, edge[1] - across, edge[1] + across, edge[0] + across], middle, rubber);
    }
}

/// How a door's window frame lies in from the glass's edges (m), and how
/// wide its seal is along its inner edge; how thick it is across the
/// glass; where its foot is, down in the door.
const FRAME: (f32, f32, f32) = (-0.01, 0.04, 0.008);
const FRAME_DEEP: f32 = 0.032;
const FRAME_FOOT: f32 = 0.995;

/// A door of the sedan's: its part's pivot (its hinge, at its front edge).
fn sedan_door(side: f32, z0: f32) -> (Role, Vec3) {
    (Role::Door(side), Vec3::new(0.86 * side, 0.66, z0))
}

fn sedan() -> Vec<Part> {
    let mut m = Model::default();
    let [mut body, mut paint, glass, lamps] = [(); 4].map(|_| Shape::default());
    let w = Color::WHITE;
    let s = &SEDAN;
    // The engine bay and the boot, open on top (their lids are parts of
    // their own), down to the wheel wells and the underside; the wings
    // between, arched over the wheels; the doors parts of their own, the
    // pillars between those the shell's; the roof on its pillars, high
    // enough for a head.
    // (Their floors above the wheels, solid down to the underside beyond.)
    for z in [(-2.25, -1.76), (1.76, 2.25)] {
        slab(&mut paint, (-0.9, 0.9), (0.32, 0.72), z, w);
    }
    bay(&mut paint, (-0.9, 0.9), (0.72, 0.97), (-2.25, -0.95), 0.06, w);
    bay(&mut paint, (-0.9, 0.9), (0.72, 0.97), (1.6, 2.25), 0.06, w);
    slab(&mut paint, (-0.9, 0.9), (0.72, 1.0), (1.55, 1.6), w);
    for side in [-1.0f32, 1.0] {
        let x = if side < 0.0 { (-0.9, -0.82) } else { (0.82, 0.9) };
        for z in [(-0.95, -0.93), (0.22, 0.25), (0.98, 1.0)] {
            slab(&mut paint, x, (0.32, 1.0), z, w);
        }
        slab(&mut paint, x, (0.72, 1.0), (1.0, 1.55), w);
        // The wings, and the wells behind them lined: over the tyre, and
        // before and behind it.
        let lined = span(0.62 * side, 0.82 * side);
        for (z, hub) in [((-1.76, -0.95), s.wheels[0].1), ((1.0, 1.76), s.wheels[2].1)] {
            wing(&mut paint, (0.82 * side, 0.9 * side), z, (0.32, 0.72), (hub, s.wheel.0), ARCH, w);
            slab(&mut body, lined, (0.7, 0.72), z, c(DARK));
            slab(&mut body, lined, (0.32, 0.7), (z.0, z.0 + 0.015), c(DARK));
            slab(&mut body, lined, (0.32, 0.7), (z.1 - 0.015, z.1), c(DARK));
        }
        // The doors, hinged along their front edges.
        for (z0, z1, crank) in SEDAN_DOORS {
            let (role, pivot) = sedan_door(side, z0);
            let door = m.part(role, pivot);
            slab(&mut door[PAINT], x, (0.32, 1.0), (z0, z1), w);
            door_inside(&mut door[BODY], side, 0.82 * side, (0.42, 0.98), (z0, z1), crank);
        }
    }
    slab(&mut paint, (-0.76, 0.76), (1.72, 1.78), (-0.6, 1.1), w);
    for x in [-0.78f32, 0.78] {
        for (z0, z1) in [(-0.95, -0.62), (0.25, 0.25), (1.55, 1.12)] {
            paint.tube(Vec3::new(x, 1.0, z0), Vec3::new(x * 0.96, 1.73, z1), (0.045, 0.045), 4, w);
        }
    }
    // The lids: the bonnet hinged at the windscreen, the boot at its front.
    slab(&mut m.part(Role::Bonnet, Vec3::new(0.0, 1.0, -0.95))[PAINT], (-0.9, 0.9), (0.97, 1.0), (-2.25, -0.95), w);
    slab(&mut m.part(Role::Boot, Vec3::new(0.0, 1.0, 1.6))[PAINT], (-0.9, 0.9), (0.97, 1.0), (1.6, 2.25), w);
    let inside = Vec3::new(0.0, 1.3, 0.25);
    // Windscreen and rear window: wide at the bottom, sloping in; the side
    // windows, each door's riding on it.
    for (bottom, top) in [(-0.95, -0.6), (1.55, 1.1)] {
        let (a, b) = (Vec3::new(0.76, 1.0, bottom), Vec3::new(0.73, 1.72, top));
        let flip = Vec3::new(-1.0, 1.0, 1.0);
        m.part(Role::Pane, (a + b * flip) * 0.5)[GLASS].quad([a * flip, a, b, b * flip], inside, w);
    }
    for side in [-1.0f32, 1.0] {
        let x = 0.785 * side;
        let mut window = Shape::default();
        let glass = |z: f32, y: f32| side_glass(side, z, y);
        window.quad([glass(-0.93, 1.0), glass(1.53, 1.0), glass(1.08, 1.72), glass(-0.58, 1.72)], inside, w);
        for (z0, z1, _) in SEDAN_DOORS {
            let (role, pivot) = sedan_door(side, z0);
            m.part(role, pivot)[GLASS].append(window_part(&window, (z0, z1)));
        }
        m.part(Role::Pane, Vec3::new(x, 1.3, 1.2))[GLASS].append(window_part(&window, (0.98, 1.53)));
    }
    sedan_ends(&mut m, &mut body);
    sedan_sides(&mut m, &mut body);
    sedan_under(&mut body);
    sedan_bays(&mut body);
    sedan_cabin(&mut m, &mut body, s);
    m.shell([body, paint, glass, lamps], (-0.95, 1.55));
    m.done()
}

/// The sedan's nose and tail. Bumpers wrapped round the corners, a rubber
/// strip along each, an air dam under the front one; the grille's slats in
/// their frame, with a badge; the headlamps in their bezels, fluted, and
/// the indicators round the corners beside them; behind, the lamps in a
/// row each side (indicator, tail over brake, reversing), the boot's
/// handle and badge; number plates; the lids' seams, the washers' jets,
/// the wipers lying on the windscreen's foot.
fn sedan_ends(m: &mut Model, body: &mut Shape) {
    let v = Vec3::new;
    for (out, z) in [(-1.0f32, -2.25f32), (1.0, 2.25)] {
        let far = z + 0.05 * out;
        slab(body, (-0.9, 0.9), (0.36, 0.56), span(z, far), c(TRIM));
        for side in [-1.0f32, 1.0] {
            slab(body, span(0.9 * side, 0.925 * side), (0.38, 0.54), span(far, z - 0.23 * out), c(TRIM));
            // (The strip stops short of the front plate, which is on it.)
            let from = if out < 0.0 { 0.3 } else { 0.0 };
            slab(body, span(from * side, 0.9 * side), (0.44, 0.48), span(far, far + 0.008 * out), c(DARK));
        }
    }
    slab(body, (-0.84, 0.84), (0.2, 0.32), (-2.24, -2.1), c(DARK));
    plate(body, v(0.0, 0.46, -2.3), -1.0);
    plate(body, v(0.0, 0.64, 2.25), 1.0);
    // The grille between the headlamps.
    slab(body, (-0.4, 0.4), (0.66, 0.88), (-2.262, -2.25), c((20, 20, 22)));
    for k in 0..4 {
        let y = 0.695 + k as f32 * 0.05;
        slab(body, (-0.39, 0.39), (y - 0.008, y + 0.008), (-2.27, -2.262), c(METAL));
    }
    for y in [(0.645, 0.66), (0.88, 0.895)] {
        slab(body, (-0.415, 0.415), y, (-2.268, -2.25), c(METAL));
    }
    body.tube(v(0.0, 0.77, -2.256), v(0.0, 0.77, -2.278), (0.05, 0.05), 10, c(METAL));
    for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        // In front: a headlamp, and the indicator round the corner.
        slab(body, span(0.42 * side, 0.8 * side), (0.68, 0.9), (-2.258, -2.25), c(DARK));
        let head = &mut m.part(Role::Lamp(Lamp::Head(k)), v(0.61 * side, 0.79, -2.26))[LAMPS];
        slab(head, span(0.44 * side, 0.78 * side), (0.7, 0.88), (-2.27, -2.258), Color::WHITE);
        for x in [0.525f32, 0.61, 0.695] {
            slab(head, span((x - 0.006) * side, (x + 0.006) * side), (0.71, 0.87), (-2.273, -2.27), srgb(196, 208, 226));
        }
        let turn = &mut m.part(Role::Lamp(Lamp::Turn(side)), v(0.86 * side, 0.79, -2.25))[LAMPS];
        slab(turn, span(0.805 * side, 0.9 * side), (0.7, 0.88), (-2.27, -2.25), c(AMBER));
        slab(turn, span(0.9 * side, 0.912 * side), (0.7, 0.88), (-2.27, -2.13), c(AMBER));
        // Behind: the lamps in their surround, from the corner in.
        slab(body, span(0.4 * side, 0.9 * side), (0.72, 0.92), (2.25, 2.256), c(DARK));
        let turn = &mut m.part(Role::Lamp(Lamp::Turn(side)), v(0.83 * side, 0.82, 2.26))[LAMPS];
        slab(turn, span(0.74 * side, 0.9 * side), (0.74, 0.9), (2.256, 2.27), c(AMBER));
        slab(turn, span(0.9 * side, 0.912 * side), (0.74, 0.9), (2.14, 2.27), c(AMBER));
        let x = span(0.58 * side, 0.74 * side);
        slab(&mut m.part(Role::Lamp(Lamp::Tail), v(0.66 * side, 0.86, 2.26))[LAMPS], x, (0.82, 0.9), (2.256, 2.268), c(TAIL_RED));
        slab(&mut m.part(Role::Lamp(Lamp::Brake), v(0.66 * side, 0.78, 2.26))[LAMPS], x, (0.74, 0.82), (2.256, 2.268), c(BRAKE_RED));
        let back = &mut m.part(Role::Lamp(Lamp::Reverse), v(0.51 * side, 0.82, 2.26))[LAMPS];
        slab(back, span(0.44 * side, 0.58 * side), (0.74, 0.9), (2.256, 2.266), srgb(236, 238, 240));
    }
    // The boot's handle over the plate, its badge and its name.
    slab(body, (-0.16, 0.16), (0.72, 0.745), (2.25, 2.262), c(METAL));
    body.tube(v(0.0, 0.84, 2.25), v(0.0, 0.84, 2.262), (0.035, 0.035), 10, c(METAL));
    slab(body, (-0.34, -0.2), (0.8, 0.826), (2.25, 2.257), c(METAL));
    // The lids, on top.
    let bonnet = &mut m.part(Role::Bonnet, v(0.0, 1.0, -0.95))[BODY];
    panel(bonnet, [v(-0.86, 1.0, -2.22), v(0.86, 1.0, -2.22), v(0.86, 1.0, -1.0), v(-0.86, 1.0, -1.0)], Vec3::Y);
    for x in [-0.32f32, 0.32] {
        bonnet.tube(v(x, 1.0, -1.1), v(x, 1.012, -1.095), (0.014, 0.01), 5, c(DARK));
    }
    panel(&mut m.part(Role::Boot, v(0.0, 1.0, 1.6))[BODY], [v(-0.86, 1.0, 1.64), v(0.86, 1.0, 1.64), v(0.86, 1.0, 2.22), v(-0.86, 1.0, 2.22)], Vec3::Y);
    // The wipers: each an arm from its spindle at the windscreen's foot, the
    // blade lying along it, a little off the glass.
    let on_glass = |x: f32, up: f32| v(x, 1.0 + up * 0.899, -0.95 + up * 0.437) + v(0.0, 0.437, -0.899) * 0.014;
    for x in [-0.5f32, 0.08] {
        body.tube(v(x, 0.995, -0.955), on_glass(x, 0.02), (0.016, 0.012), 5, c(DARK));
        body.tube(on_glass(x, 0.02), on_glass(x + 0.3, 0.055), (0.006, 0.006), 4, c(DARK));
        body.tube(on_glass(x + 0.08, 0.05), on_glass(x + 0.52, 0.06), (0.011, 0.011), 4, c((20, 20, 22)));
    }
}

/// The sedan's sides, its roof and what hangs under them. Each door's
/// outline, the frame round its window (in its paint, a rubber seal inside
/// it), its handle in a recess, a keyhole (the front ones), a rubbing strip
/// along it and on over the wings, the trim along the windows' foot;
/// a mirror on each front door, in the corner of its window; the bonnet's
/// line down the wings, a repeater on each; the filler's flap; mud flaps
/// behind the wheels; gutters along the roof, and an aerial on it.
fn sedan_sides(m: &mut Model, body: &mut Shape) {
    let v = Vec3::new;
    for side in [-1.0f32, 1.0] {
        let x = 0.9 * side;
        let out = Vec3::X * side;
        let proud = |by: f32| span(x, x + by * side);
        for (k, (z0, z1, _)) in SEDAN_DOORS.into_iter().enumerate() {
            let (role, pivot) = sedan_door(side, z0);
            let parts = m.part(role, pivot);
            let (outline, glass) = (sedan_door_glass(k), |p: Vec2| side_glass(side, p.x, p.y));
            window_frame((parts, c(DARK)), &outline, FRAME, FRAME_FOOT, FRAME_DEEP, glass, side_glass_out(side), Color::WHITE);
            let door = &mut parts[BODY];
            panel(door, [v(x, 0.37, z0), v(x, 0.37, z1), v(x, 0.97, z1), v(x, 0.97, z0)], out);
            let handle = z1 - 0.2;
            slab(door, proud(0.004), (0.825, 0.89), (handle - 0.09, handle + 0.09), c(DARK));
            slab(door, span(x + 0.004 * side, x + 0.018 * side), (0.85, 0.875), (handle - 0.07, handle + 0.07), c(METAL));
            slab(door, proud(0.008), (0.985, 1.0), (z0, z1), c(TRIM));
            slab(door, proud(0.007), (0.6, 0.632), (z0 + 0.03, z1 - 0.03), c(DARK));
            // Inside, a capping along the window's foot (from behind the
            // dashboard), with the lock's pin.
            let from = z0 + if k == 0 { 0.2 } else { 0.06 };
            slab(door, span(0.76 * side, 0.82 * side), (0.98, 1.0), (from, z1 - 0.03), c(DARK));
            door.tube(v(0.772 * side, 1.0, z1 - 0.12), v(0.772 * side, 1.035, z1 - 0.12), (0.007, 0.007), 5, c(METAL));
            if k > 0 {
                continue;
            }
            door.tube(v(x, 0.79, handle + 0.05), v(x + 0.007 * side, 0.79, handle + 0.05), (0.012, 0.012), 6, c(METAL));
            // The mirror, on a black corner piece where the window meets
            // the pillar: its stalk, its shell, its glass looking back.
            // (The corner piece either side of the glass, not in its plane.)
            let glass = 0.779 * side;
            prism(door, &[v(glass, 1.0, -0.925), v(glass, 1.0, -0.77), v(glass - 0.005 * side, 1.13, -0.862)], out * 0.012, c(DARK));
            door.tube(v(glass + 0.01 * side, 1.045, -0.86), v(0.97 * side, 1.075, -0.82), (0.02, 0.018), 5, c(DARK));
            slab(door, span(0.96 * side, 1.09 * side), (1.02, 1.14), (-0.87, -0.77), c(DARK));
            slab(door, span(0.97 * side, 1.08 * side), (1.03, 1.13), (-0.77, -0.765), srgb(150, 168, 186));
        }
        for z in [(0.22, 0.25), (0.98, 1.53)] {
            slab(body, proud(0.008), (0.985, 1.0), z, c(TRIM));
        }
        // The strip, on over the wings (clear of the arches) to the ends.
        for z in [(-2.2, -1.66), (-1.1, -0.95), (1.0, 1.1), (1.66, 2.2)] {
            slab(body, proud(0.007), (0.6, 0.632), z, c(DARK));
        }
        seam(body, v(x, 0.962, -1.0), v(x, 0.74, -1.0), out);
        let repeater = &mut m.part(Role::Lamp(Lamp::Turn(side)), v(x, 0.84, -1.2))[LAMPS];
        slab(repeater, proud(0.01), (0.82, 0.86), (-1.25, -1.15), c(AMBER));
        for z in [(-0.965, -0.95), (1.745, 1.76)] {
            slab(body, span(0.66 * side, 0.9 * side), (0.17, 0.32), z, c((20, 20, 22)));
        }
        slab(body, span(0.76 * side, 0.778 * side), (1.742, 1.766), (-0.58, 1.08), c(DARK));
    }
    panel(body, [v(0.9, 0.8, 1.14), v(0.9, 0.8, 1.32), v(0.9, 0.93, 1.32), v(0.9, 0.93, 1.14)], Vec3::X);
    // The aerial, on its foot at the back of the roof.
    let foot = v(0.45, 1.78, 0.92);
    slab(body, (foot.x - 0.03, foot.x + 0.03), (1.78, 1.792), (foot.z - 0.04, foot.z + 0.04), c(DARK));
    m.part(Role::Aerial, foot)[BODY].tube(foot, foot + v(0.0, 0.52, 0.3), (0.006, 0.003), 4, c(DARK));
}

/// Under the sedan: the floor between the wheels, their wells (between the
/// tyres, down to the underside), the sump under the engine; the exhaust
/// from there back, by way of a box under the cabin, to the silencer
/// across the tail and out by the tailpipe; the tank beside that.
fn sedan_under(body: &mut Shape) {
    let v = Vec3::new;
    for z in [(-2.1, -1.76), (-0.95, 1.0), (1.76, 2.1)] {
        slab(body, (-0.86, 0.86), (0.26, 0.32), z, c(DARK));
    }
    for z in [(-1.76, -0.95), (1.0, 1.76)] {
        slab(body, (-0.62, 0.62), (0.26, 0.72), z, c(DARK));
    }
    let steel = c((64, 62, 62));
    slab(body, (-0.2, 0.16), (0.19, 0.26), (-1.74, -1.36), steel);
    body.tube(v(0.3, 0.225, -1.4), v(0.3, 0.225, 1.84), (0.022, 0.022), 6, c(TRIM));
    body.tube(v(0.16, 0.225, -1.5), v(0.3, 0.225, -1.4), (0.024, 0.024), 6, c(TRIM));
    body.tube(v(0.3, 0.225, 0.1), v(0.3, 0.225, 0.62), (0.045, 0.045), 8, c(TRIM));
    slab(body, (0.08, 0.6), (0.18, 0.258), (1.84, 2.06), c(TRIM));
    body.tube(v(0.5, 0.22, 2.06), v(0.5, 0.22, 2.35), (0.03, 0.03), 8, c(METAL));
    body.tube(v(0.5, 0.22, 2.349), v(0.5, 0.22, 2.353), (0.022, 0.022), 8, c((14, 14, 15)));
    slab(body, (-0.56, -0.02), (0.2, 0.26), (1.8, 2.08), steel);
}

/// Under the sedan's lids. The engine in its bay: its block and cover, the
/// air cleaner's drum beside it, the radiator across the front with a hose
/// back to the engine, the battery, the washers' bottle, the tops of the
/// front struts. In the boot: its floor, a spare wheel sunk in it, a
/// toolbox and a can.
fn sedan_bays(body: &mut Shape) {
    let v = Vec3::new;
    engine(body, v(0.0, 0.78, -1.65), v(0.3, 0.06, 0.36));
    body.tube(v(-0.56, 0.78, -1.64), v(-0.56, 0.87, -1.64), (0.15, 0.15), 10, c(METAL));
    body.tube(v(-0.56, 0.87, -1.64), v(-0.56, 0.885, -1.64), (0.12, 0.12), 10, c(DARK));
    body.tube(v(-0.41, 0.84, -1.64), v(-0.3, 0.86, -1.66), (0.035, 0.035), 6, c(DARK));
    slab(body, (-0.36, 0.36), (0.78, 0.94), (-2.17, -2.11), c((30, 30, 33)));
    slab(body, (-0.38, 0.38), (0.94, 0.958), (-2.18, -2.1), c(METAL));
    body.tube(v(0.2, 0.9, -2.11), v(0.16, 0.9, -1.98), (0.028, 0.028), 6, c((20, 20, 22)));
    slab(body, (0.46, 0.74), (0.78, 0.93), (-1.27, -1.05), c((30, 30, 33)));
    for (x, colour) in [(0.53f32, (190, 40, 34)), (0.67, (40, 40, 44))] {
        body.tube(v(x, 0.93, -1.16), v(x, 0.952, -1.16), (0.016, 0.016), 6, c(colour));
    }
    slab(body, (0.5, 0.76), (0.78, 0.9), (-2.1, -1.9), srgb(214, 220, 226));
    body.tube(v(0.63, 0.9, -2.0), v(0.63, 0.92, -2.0), (0.035, 0.035), 8, srgb(40, 90, 200));
    for x in [-0.7f32, 0.7] {
        body.tube(v(x, 0.78, -1.38), v(x, 0.815, -1.38), (0.085, 0.085), 8, c(TRIM));
        body.tube(v(x, 0.815, -1.38), v(x, 0.835, -1.38), (0.03, 0.03), 6, c(METAL));
    }
    // The boot.
    slab(body, (-0.84, 0.84), (0.78, 0.8), (1.66, 2.19), c(TRIM));
    let spare = v(-0.5, 0.8, 1.93);
    body.tube(spare, spare + Vec3::Y * 0.09, (0.24, 0.24), 14, c((28, 28, 30)));
    body.tube(spare + Vec3::Y * 0.09, spare + Vec3::Y * 0.098, (0.13, 0.13), 10, c(METAL));
    body.tube(spare + Vec3::Y * 0.098, spare + Vec3::Y * 0.108, (0.035, 0.035), 6, c(DARK));
    slab(body, (0.3, 0.68), (0.8, 0.91), (1.74, 1.94), srgb(176, 44, 36));
    slab(body, (0.42, 0.56), (0.91, 0.925), (1.82, 1.86), c(METAL));
    slab(body, (-0.08, 0.14), (0.8, 0.94), (1.98, 2.14), srgb(64, 96, 60));
    body.tube(v(0.08, 0.94, 2.06), v(0.08, 0.958, 2.06), (0.025, 0.025), 6, c(DARK));
}

/// The sedan's cabin. The floor (up over the rear wheels behind the bench,
/// their arches boxed in either side of it) with its mats,
/// the firewall, the lining under the roof with the sun visors, the mirror
/// and the light; the dashboard inside the glass, with the dials and
/// tell-tales in their binnacle under a hood before the driver, vents, the
/// glovebox, and the console down the middle with its screen, buttons and
/// knobs; the steering wheel on its column, shrouded, with its stalks;
/// pedals, the gear stick and the handbrake; the front seats on their
/// bases, their backs leaning, headrests on them; the bench behind, low
/// between the arches, the shelf behind that with its speakers and the
/// high brake lamp.
fn sedan_cabin(m: &mut Model, body: &mut Shape, s: &Spec) {
    let v = Vec3::new;
    slab(body, (-0.82, 0.82), (0.32, 0.42), (-0.95, 1.0), c(DARK));
    slab(body, (-0.82, 0.82), (0.72, 0.8), (1.24, 1.55), c(DARK));
    for side in [-1.0f32, 1.0] {
        slab(body, span(0.6 * side, 0.82 * side), (0.72, 0.8), (1.004, 1.24), c(DARK));
        slab(body, span(0.58 * side, 0.6 * side), (0.42, 0.795), (1.004, 1.24), c(DARK));
    }
    slab(body, (-0.82, 0.82), (0.42, 0.99), (-0.95, -0.93), c(DARK));
    slab(body, (-0.76, 0.76), (1.0, 1.12), (-0.86, -0.62), c(DARK));
    slab(body, (-0.74, 0.74), (1.69, 1.72), (-0.58, 1.08), c(TRIM));
    let mat = c((58, 54, 52));
    for side in [-1.0f32, 1.0] {
        slab(body, span(0.14 * side, 0.78 * side), (0.423, 0.43), (-0.9, -0.18), mat);
        slab(body, span(0.14 * side, 0.78 * side), (0.423, 0.43), (0.58, 0.74), mat);
        slab(body, span(0.16 * side, 0.62 * side), (1.652, 1.684), (-0.56, -0.38), c((104, 104, 110)));
    }
    body.tube(v(0.0, 1.69, -0.545), v(0.0, 1.625, -0.532), (0.012, 0.012), 4, c(DARK));
    slab(body, (-0.11, 0.11), (1.57, 1.64), (-0.545, -0.52), c(DARK));
    slab(body, (-0.1, 0.1), (1.58, 1.63), (-0.52, -0.516), srgb(150, 168, 186));
    slab(&mut m.part(Role::Lamp(Lamp::Cabin), v(0.0, 1.68, 0.3))[LAMPS], (-0.05, 0.05), (1.674, 1.69), (0.24, 0.36), srgb(255, 244, 214));
    // The dashboard: under it a knee panel with the glovebox; vents across
    // the middle and at the ends, and slots at the windscreen's foot.
    slab(body, (-0.79, 0.79), (0.72, 1.0), (-0.93, -0.74), c(DARK));
    panel(body, [v(0.22, 0.8, -0.74), v(0.62, 0.8, -0.74), v(0.62, 0.95, -0.74), v(0.22, 0.95, -0.74)], Vec3::Z);
    slab(body, (0.38, 0.46), (0.87, 0.89), (-0.74, -0.728), c(METAL));
    for (x0, x1) in [(-0.1, 0.1), (-0.74, -0.66), (0.64, 0.74)] {
        slab(body, (x0, x1), (1.04, 1.09), (-0.62, -0.612), c((20, 20, 22)));
        for y in [1.055, 1.075] {
            slab(body, (x0, x1), (y - 0.004, y + 0.004), (-0.612, -0.608), c(TRIM));
        }
    }
    for x in [-0.4f32, 0.4] {
        slab(body, (x - 0.2, x + 0.2), (1.12, 1.124), (-0.84, -0.815), c((20, 20, 22)));
    }
    // The binnacle: the dials and the tell-tales under them, lit while
    // someone's in it; the hood over them.
    slab(body, (-0.64, -0.12), (0.935, 1.115), (-0.7, -0.6), c((28, 28, 31)));
    slab(body, (-0.66, -0.1), (1.12, 1.15), (-0.8, -0.555), c(TRIM));
    let dash = v(-0.38, 1.03, -0.6);
    for &(at, r, _) in DIALS[Kind::Sedan as usize] {
        gauge(body, &mut m.part(Role::Lamp(Lamp::Dash), dash)[LAMPS], at, r, c(DIAL), Quat::IDENTITY);
    }
    let green = srgb(70, 230, 110);
    let lit = |m: &mut Model, lamp: Lamp, x: f32, color: Color| {
        let at = v(x, 0.962, -0.6);
        let part = &mut m.part(Role::Lamp(lamp), at)[LAMPS];
        match lamp {
            // (An arrow, pointing the way it turns.)
            Lamp::Turn(side) => prism(part, &[at + v(0.014 * side, 0.0, 0.0), at + v(-0.01 * side, 0.012, 0.0), at + v(-0.01 * side, -0.012, 0.0)], Vec3::Z * 0.004, color),
            _ => slab(part, (x - 0.011, x + 0.011), (0.951, 0.973), (-0.6, -0.596), color),
        }
    };
    lit(m, Lamp::Turn(-1.0), -0.5, green);
    lit(m, Lamp::Tail, -0.44, srgb(90, 170, 255));
    lit(m, Lamp::Handbrake, -0.38, c(BRAKE_RED));
    lit(m, Lamp::Warning, -0.32, c(AMBER));
    lit(m, Lamp::Turn(1.0), -0.26, green);
    // The console: up into the dashboard with its screen, buttons and the
    // heater's knobs, and on between the seats.
    slab(body, (-0.12, 0.12), (0.42, 0.99), (-0.745, -0.56), c(TRIM));
    m.part(Role::Lamp(Lamp::Dash), dash)[LAMPS].cuboid(v(0.0, 0.9, -0.556), Vec3::new(0.09, 0.05, 0.004), Quat::from_rotation_x(-0.15), srgb(120, 190, 255));
    for k in 0..4 {
        let x = -0.075 + k as f32 * 0.05;
        slab(body, (x - 0.015, x + 0.015), (0.79, 0.81), (-0.56, -0.552), c(DARK));
    }
    for x in [-0.065f32, 0.0, 0.065] {
        body.tube(v(x, 0.71, -0.56), v(x, 0.71, -0.544), (0.02, 0.018), 8, c(DARK));
        slab(body, (x - 0.003, x + 0.003), (0.712, 0.728), (-0.544, -0.541), c(METAL));
    }
    slab(body, (-0.11, 0.11), (0.42, 0.62), (-0.56, 0.35), c(DARK));
    // The wheel on its column (along the wheel's own axis, down into the
    // knee panel), a shroud behind the wheel with a stalk either side.
    let hub = (s.grips[0] + s.grips[1]) * 0.5;
    let along = Quat::from_rotation_x(WHEEL_TILT) * Vec3::NEG_Y;
    steering_wheel_column(body, hub, hub + along * 0.61);
    body.tube(hub + along * 0.05, hub + along * 0.2, (0.045, 0.05), 6, c((28, 28, 31)));
    for side in [-1.0f32, 1.0] {
        let from = hub + along * 0.12;
        let to = from + v(0.15 * side, 0.025, -0.01);
        body.tube(from, to, (0.009, 0.007), 4, c(DARK));
        body.ball(to, Vec3::splat(0.013), 0, c(DARK));
    }
    m.part(Role::Steering, hub)[BODY].append(steering_wheel().moved(hub));
    pedals(m, s);
    gear_stick(m, s);
    m.part(Role::Gear, s.stick.0)[BODY].tube(s.stick.0.lerp(s.stick.1, -0.05), s.stick.0.lerp(s.stick.1, 0.42), (0.04, 0.016), 6, c((24, 24, 26)));
    handbrake(m, s);
    // The front seats: a base on the floor, the cushion, the back leaning
    // as whoever's in it does, a headrest on two stems.
    let lean = Quat::from_rotation_x(0.22);
    for x in [-0.38f32, 0.38] {
        slab(body, (x - 0.22, x + 0.22), (0.42, 0.5), (-0.1, 0.42), c(DARK));
        slab(body, (x - 0.25, x + 0.25), (0.5, 0.6), (-0.15, 0.45), c(SEAT));
        let back = v(x, 0.92, 0.525);
        body.cuboid(back, Vec3::new(0.24, 0.34, 0.045), lean, c(SEAT));
        let top = back + lean * Vec3::Y * 0.34;
        for post in [-0.07f32, 0.07] {
            body.tube(top + v(post, -0.01, 0.0), top + v(post, 0.0, 0.0) + lean * Vec3::Y * 0.07, (0.008, 0.008), 4, c(METAL));
        }
        body.cuboid(top + lean * Vec3::Y * 0.14, Vec3::new(0.13, 0.08, 0.04), lean, c(SEAT));
    }
    // The bench, low between the arches (its back clear of the rear
    // window sloping in over it), and the shelf from it to the window's
    // foot.
    slab(body, (-0.58, 0.58), (0.42, 0.5), (0.76, 1.24), c(DARK));
    slab(body, (-0.57, 0.57), (0.5, 0.58), (0.7, 1.21), c(SEAT));
    body.cuboid(v(0.0, 0.89, 1.2), Vec3::new(0.57, 0.31, 0.045), Quat::from_rotation_x(0.12), c(SEAT));
    slab(body, (-0.8, 0.8), (0.965, 0.995), (1.27, 1.55), c(TRIM));
    for x in [-0.5f32, 0.5] {
        body.tube(v(x, 0.995, 1.46), v(x, 0.999, 1.46), (0.07, 0.07), 10, c((20, 20, 22)));
    }
    let high = v(0.0, 1.025, 1.47);
    slab(body, (-0.13, 0.13), (0.995, 1.05), (1.44, 1.5), c(DARK));
    slab(&mut m.part(Role::Lamp(Lamp::Brake), high)[LAMPS], (-0.12, 0.12), (1.005, 1.042), (1.5, 1.504), c(BRAKE_RED));
}

/// The jeep's rear arches: how big round they are; how far out the
/// flares round them reach, and how wide they are.
const JEEP_ARCH: f32 = 0.52;
const FLARE: (f32, f32) = (1.06, 0.08);
/// Its windscreen: where its foot is (up, along: on the cowl), and how
/// far back it leans for each metre it rises.
const SCREEN: (f32, f32, f32) = (1.38, -0.86, 0.2034);
/// Its tailgate's hinge, out from its left edge (it swings out round it).
const GATE_HINGE: Vec3 = Vec3::new(-0.74, 1.04, 2.09);
/// The warm light of its dials.
const DIAL_WARM: (u8, u8, u8) = (255, 236, 196);

/// The point `x` across and `y` up on the jeep's windscreen.
fn screen(x: f32, y: f32) -> Vec3 {
    Vec3::new(x, y, SCREEN.1 + (y - SCREEN.0) * SCREEN.2)
}

/// Which way the jeep's windscreen faces out (ahead, a little up).
fn screen_out() -> Vec3 {
    Vec3::new(0.0, SCREEN.2, -1.0).normalize()
}

/// A flare round a wheel's arch, out from a panel at `x.0` to `x.1`: a
/// band round the wheel at `hub` (along, up) from `r.0` out to `r.1`, from
/// where the arch meets the panel's foot at `foot` up over the wheel and
/// down again. (Its face against the panel is left open; its lip lies as
/// [`wing`]'s does, on from it.)
fn flare(s: &mut Shape, x: (f32, f32), hub: (f32, f32), r: (f32, f32), foot: f32, color: Color) {
    const STEPS: usize = 16;
    let from = ((foot - hub.1) / r.0).clamp(-1.0, 1.0).asin();
    let angle = |k: usize| from + (PI - 2.0 * from) * k as f32 / STEPS as f32;
    let at = |x: f32, r: f32, a: f32| Vec3::new(x, hub.1 + r * a.sin(), hub.0 + r * a.cos());
    let (middle, round) = ((x.0 + x.1) * 0.5, (r.0 + r.1) * 0.5);
    let centre = Vec3::new(middle, hub.1, hub.0);
    for k in 0..STEPS {
        let (a, b) = (angle(k), angle(k + 1));
        let mid = at(middle, round, (a + b) * 0.5);
        // Its face, the lip facing the wheel, and the rim facing out.
        s.quad([at(x.1, r.0, a), at(x.1, r.1, a), at(x.1, r.1, b), at(x.1, r.0, b)], mid - Vec3::X * (x.1 - x.0), color);
        s.quad([at(x.0, r.0, a), at(x.1, r.0, a), at(x.1, r.0, b), at(x.0, r.0, b)], mid, color);
        s.quad([at(x.0, r.1, a), at(x.1, r.1, a), at(x.1, r.1, b), at(x.0, r.1, b)], centre, color);
    }
    for a in [angle(0), angle(STEPS)] {
        s.quad([at(x.0, r.0, a), at(x.1, r.0, a), at(x.1, r.1, a), at(x.0, r.1, a)], at(middle, round, PI * 0.5), color);
    }
}

fn jeep() -> Vec<Part> {
    let mut m = Model::default();
    let [mut body, mut paint, glass, lamps] = [(); 4].map(|_| Shape::default());
    let w = Color::WHITE;
    let s = &JEEP;
    // The open tub: its sides arched over the rear wheels, a door each
    // side (hinged at the front), the tailgate between its back corners
    // over a sill (hinged at its left edge); the cowl across before the
    // doors, under the windscreen; the bonnet over its bay between the
    // front wheels, flat wings over those sloping down to the bumper.
    let hub = s.wheels[2].1;
    for side in [-1.0f32, 1.0] {
        let x = span(0.86 * side, 0.92 * side);
        slab(&mut paint, x, (0.58, 1.38), (-0.82, -0.8), w);
        slab(&mut paint, x, (0.58, 1.38), (0.52, 0.8), w);
        // (The arch's top as high as the panel it's cut through: the panel
        // is fanned to it from its corners.)
        let top = s.wheel.0 + JEEP_ARCH;
        wing(&mut paint, (0.86 * side, 0.92 * side), (0.8, 1.9), (0.58, top), (hub, s.wheel.0), JEEP_ARCH, w);
        slab(&mut paint, x, (top, 1.38), (0.8, 1.9), w);
        slab(&mut paint, x, (0.58, 1.38), (1.9, 2.05), w);
        slab(&mut paint, span(0.7 * side, 0.86 * side), (0.58, 1.38), (1.97, 2.05), w);
        let door = m.part(Role::Door(side), Vec3::new(0.89 * side, 0.98, -0.8));
        slab(&mut door[PAINT], x, (0.58, 1.38), (-0.8, 0.52), w);
        door_inside(&mut door[BODY], side, 0.86 * side, (0.68, 1.36), (-0.8, 0.52), true);
        // Before the door the cowl's side, down to the wing; the wing, its
        // nose sloping down to the bumper.
        slab(&mut paint, span(0.68 * side, 0.92 * side), (0.58, 1.22), (-0.84, -0.82), w);
        slab(&mut paint, span(0.68 * side, 1.08 * side), (0.96, 1.02), (-1.86, -0.84), w);
        let nose = [(-1.86, 1.02), (-2.04, 0.7), (-1.99, 0.7), (-1.86, 0.96)].map(|(z, y)| Vec3::new(0.68 * side, y, z));
        prism(&mut paint, &nose, Vec3::X * (0.4 * side), w);
    }
    slab(&mut paint, (-0.7, 0.7), (0.58, 0.68), (1.97, 2.05), w);
    slab(&mut m.part(Role::Boot, GATE_HINGE)[PAINT], (-0.7, 0.7), (0.68, 1.38), (1.97, 2.05), w);
    slab(&mut paint, (-0.92, 0.92), (1.22, 1.38), (-0.9, -0.82), w);
    bay(&mut paint, (-0.68, 0.68), (0.58, 1.22), (-2.05, -0.82), 0.05, w);
    slab(&mut m.part(Role::Bonnet, Vec3::new(0.0, 1.25, -0.9))[PAINT], (-0.68, 0.68), (1.22, 1.25), (-2.05, -0.9), w);
    // Inside: the floor, up over the rear wheels' housings (lined, ends
    // and all, so the arches show nothing of the tub through them).
    slab(&mut body, (-0.86, 0.86), (0.58, 0.68), (-0.82, 0.82), c(DARK));
    slab(&mut body, (-0.6, 0.6), (0.58, 0.68), (0.82, 1.88), c(DARK));
    slab(&mut body, (-0.86, 0.86), (0.58, 0.68), (1.88, 1.97), c(DARK));
    for side in [-1.0f32, 1.0] {
        let x = |a: f32, b: f32| span(a * side, b * side);
        slab(&mut body, x(0.6, 0.66), (0.58, 1.04), (0.82, 1.88), c(DARK));
        slab(&mut body, x(0.66, 0.86), (1.0, 1.04), (0.82, 1.88), c(DARK));
        for z in [(0.82, 0.84), (1.86, 1.88)] {
            slab(&mut body, x(0.66, 0.86), (0.58, 1.0), z, c(DARK));
        }
    }
    // The windscreen, leaning back, its glass held in a painted frame.
    let out = screen_out();
    let mut frame = |(x0, x1): (f32, f32), (y0, y1): (f32, f32)| {
        let face = [screen(x0, y0), screen(x1, y0), screen(x1, y1), screen(x0, y1)].map(|p| p - out * 0.02);
        prism(&mut paint, &face, out * 0.04, w);
    };
    for side in [-1.0f32, 1.0] {
        frame(span(0.82 * side, 0.9 * side), (1.38, 1.97));
    }
    frame((-0.82, 0.82), (1.38, 1.43));
    frame((-0.82, 0.82), (1.91, 1.97));
    let pane = [screen(-0.83, 1.425), screen(0.83, 1.425), screen(0.83, 1.915), screen(-0.83, 1.915)];
    m.part(Role::Pane, screen(0.0, 1.67))[GLASS].quad(pane, Vec3::new(0.0, 1.6, 0.0), w);
    jeep_ends(&mut m, &mut body);
    jeep_sides(&mut m, &mut body);
    jeep_cage(&mut body);
    jeep_under(&mut body);
    jeep_bay(&mut body);
    jeep_cabin(&mut m, &mut body, &mut paint, s);
    m.shell([body, paint, glass, lamps], (-0.84, 0.82));
    m.done()
}

/// The jeep's nose and tail. In front: slots down the grille between the
/// headlamps, each in its ring, an indicator under each; the bumper, a
/// tow hook either end of it, the plate. Behind: each back corner's lamps
/// in a column in their housing (indicator, tail, brake, reversing); the
/// bumper, the plate to the left of the hitch under it; the tailgate's
/// outline, its hinges at its left edge and its latch at its right, the
/// spare on its carrier.
fn jeep_ends(m: &mut Model, body: &mut Shape) {
    let v = Vec3::new;
    for k in 0..9 {
        let x = -0.32 + k as f32 * 0.08;
        slab(body, (x - 0.022, x + 0.022), (0.74, 1.14), (-2.055, -2.05), c((16, 16, 18)));
    }
    for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let at = v(0.55 * side, 1.02, -2.05);
        body.tube(at, at - Vec3::Z * 0.03, (0.1, 0.1), 14, c(METAL));
        let head = &mut m.part(Role::Lamp(Lamp::Head(k)), at - Vec3::Z * 0.04)[LAMPS];
        head.tube(at - Vec3::Z * 0.026, at - Vec3::Z * 0.04, (0.084, 0.084), 14, Color::WHITE);
        head.ball(at - Vec3::Z * 0.04, v(0.08, 0.08, 0.02), 1, Color::WHITE);
        let turn = v(0.55 * side, 0.83, -2.05);
        body.tube(turn, turn - Vec3::Z * 0.012, (0.05, 0.05), 10, c(DARK));
        m.part(Role::Lamp(Lamp::Turn(side)), turn - Vec3::Z * 0.02)[LAMPS].tube(turn - Vec3::Z * 0.01, turn - Vec3::Z * 0.026, (0.04, 0.04), 10, c(AMBER));
        body.ring(v(0.62 * side, 0.59, -2.16), Quat::from_rotation_z(PI / 2.0), (0.035, 0.012), (8, 4), c(METAL));
    }
    slab(body, (-0.95, 0.95), (0.5, 0.68), (-2.15, -2.05), c(DARK));
    plate(body, v(0.0, 0.59, -2.15), -1.0);
    // Behind.
    slab(body, (-0.95, 0.95), (0.5, 0.68), (2.05, 2.12), c(DARK));
    plate(body, v(-0.5, 0.59, 2.12), 1.0);
    slab(body, (-0.04, 0.04), (0.42, 0.5), (1.95, 2.2), c(DARK));
    body.tube(v(0.0, 0.5, 2.17), v(0.0, 0.53, 2.17), (0.012, 0.012), 6, c(METAL));
    body.ball(v(0.0, 0.55, 2.17), Vec3::splat(0.025), 1, c(METAL));
    for side in [-1.0f32, 1.0] {
        slab(body, span(0.71 * side, 0.91 * side), (0.86, 1.24), (2.05, 2.058), c(DARK));
        let x = span(0.73 * side, 0.89 * side);
        for (lamp, y, color) in [(Lamp::Turn(side), 1.19, c(AMBER)), (Lamp::Tail, 1.1, c(TAIL_RED)), (Lamp::Brake, 1.0, c(BRAKE_RED)), (Lamp::Reverse, 0.91, srgb(236, 238, 240))] {
            slab(&mut m.part(Role::Lamp(lamp), v(0.81 * side, y, 2.06))[LAMPS], x, (y - 0.04, y + 0.04), (2.058, 2.068), color);
        }
    }
    // The tailgate's hinges: their knuckles on the body, the straps on it.
    // (What's on it sunk into it, through its seams' backs.)
    let gate = &mut m.part(Role::Boot, GATE_HINGE)[BODY];
    for y in [0.76f32, 1.3] {
        let knuckle = v(GATE_HINGE.x, y, GATE_HINGE.z);
        body.tube(knuckle - Vec3::Y * 0.04, knuckle + Vec3::Y * 0.04, (0.018, 0.018), 8, c(METAL));
        slab(body, (-0.79, -0.755), (y - 0.03, y + 0.03), (2.05, 2.09), c(DARK));
        slab(gate, (-0.74, -0.42), (y - 0.025, y + 0.025), (2.045, 2.058), c(DARK));
        slab(gate, (-0.74, -0.71), (y - 0.025, y + 0.025), (2.058, 2.09), c(DARK));
    }
    panel(gate, [v(-0.66, 0.72, 2.05), v(0.66, 0.72, 2.05), v(0.66, 1.34, 2.05), v(-0.66, 1.34, 2.05)], Vec3::Z);
    slab(gate, (0.56, 0.66), (1.0, 1.12), (2.045, 2.06), c(DARK));
    slab(gate, (0.58, 0.64), (1.03, 1.09), (2.06, 2.075), c(METAL));
    // The spare, on its carrier.
    slab(gate, (-0.1, 0.1), (0.93, 1.11), (2.05, 2.08), c(DARK));
    gate.tube(v(0.0, 1.02, 2.08), v(0.0, 1.02, 2.17), (0.04, 0.04), 8, c(DARK));
    let (tyre, rim) = wheel(Kind::Jeep, false);
    for shape in [tyre, rim] {
        gate.append(shape.turned(Quat::from_rotation_y(PI / 2.0)).moved(v(0.0, 1.02, 2.31)));
    }
}

/// The jeep's sides. Each door's outline, its hinges, its handle in a
/// recess, a rubber capping along its top; the capping along the tub's
/// top behind it and over the back corner; a flare round the rear arch, a
/// mud flap behind it; the bonnet's clamps and the louvres down its sides,
/// a repeater on each wing. The bonnet's seams, two ribs along it and its
/// hinges; the filler's cap; the aerial on its spring at the left back
/// corner.
fn jeep_sides(m: &mut Model, body: &mut Shape) {
    let v = Vec3::new;
    let s = &JEEP;
    for side in [-1.0f32, 1.0] {
        let x = 0.92 * side;
        let out = Vec3::X * side;
        let door = &mut m.part(Role::Door(side), v(0.89 * side, 0.98, -0.8))[BODY];
        panel(door, [v(x, 0.62, -0.8), v(x, 0.62, 0.52), v(x, 1.37, 0.52), v(x, 1.37, -0.8)], out);
        for y in [0.8f32, 1.2] {
            slab(door, span(x, x + 0.02 * side), (y - 0.05, y + 0.05), (-0.79, -0.71), c(METAL));
        }
        slab(door, span(x, x + 0.004 * side), (1.16, 1.23), (0.28, 0.46), c(DARK));
        slab(door, span(x + 0.004 * side, x + 0.018 * side), (1.18, 1.205), (0.3, 0.44), c(METAL));
        slab(door, span(0.855 * side, 0.925 * side), (1.38, 1.392), (-0.79, 0.51), c(DARK));
        slab(body, span(0.855 * side, 0.925 * side), (1.38, 1.392), (0.53, 2.05), c(DARK));
        slab(body, span(0.7 * side, 0.855 * side), (1.38, 1.392), (1.97, 2.05), c(DARK));
        flare(body, (0.92 * side, FLARE.0 * side), (s.wheels[2].1, s.wheel.0), (JEEP_ARCH, JEEP_ARCH + FLARE.1), 0.58, c(DARK));
        slab(body, span(0.72 * side, 1.02 * side), (0.24, 0.58), (1.95, 1.965), c((20, 20, 22)));
        for z in [-1.75f32, -1.1] {
            slab(body, span(0.68 * side, 0.705 * side), (1.08, 1.24), (z - 0.03, z + 0.03), c(METAL));
        }
        for k in 0..4 {
            let z = -1.62 + k as f32 * 0.1;
            slab(body, span(0.68 * side, 0.69 * side), (1.05, 1.19), (z - 0.025, z + 0.025), c((20, 20, 22)));
        }
        let repeater = &mut m.part(Role::Lamp(Lamp::Turn(side)), v(1.085 * side, 0.99, -1.15))[LAMPS];
        slab(repeater, span(1.08 * side, 1.09 * side), (0.968, 1.012), (-1.2, -1.1), c(AMBER));
    }
    let bonnet = m.part(Role::Bonnet, v(0.0, 1.25, -0.9));
    panel(&mut bonnet[BODY], [v(-0.64, 1.25, -2.02), v(0.64, 1.25, -2.02), v(0.64, 1.25, -0.94), v(-0.64, 1.25, -0.94)], Vec3::Y);
    for x in [-0.3f32, 0.3] {
        slab(&mut bonnet[PAINT], (x - 0.025, x + 0.025), (1.25, 1.256), (-1.98, -0.98), Color::WHITE);
        body.tube(v(x - 0.05, 1.25, -0.905), v(x + 0.05, 1.25, -0.905), (0.012, 0.012), 6, c(METAL));
    }
    body.tube(v(-0.92, 1.2, 1.62), v(-0.935, 1.2, 1.62), (0.06, 0.06), 10, c(DARK));
    body.tube(v(-0.935, 1.2, 1.62), v(-0.95, 1.2, 1.62), (0.045, 0.045), 10, c(METAL));
    slab(body, (-0.97, -0.92), (1.2, 1.28), (1.95, 2.01), c(DARK));
    let foot = v(-0.945, 1.28, 1.98);
    let aerial = &mut m.part(Role::Aerial, foot)[BODY];
    aerial.tube(foot, foot + Vec3::Y * 0.08, (0.012, 0.012), 6, c(DARK));
    aerial.tube(foot + Vec3::Y * 0.08, foot + v(0.0, 1.3, 0.1), (0.006, 0.003), 4, c(DARK));
}

/// The jeep's cage: the roll bar behind the front seats (padded across its
/// top, on plates on the tub's capping), stays from it back to the tail,
/// rails from it forward to the windscreen's frame and a grid of bars
/// between them for a roof. The windscreen's hinges at its foot, a mirror
/// on its frame either side, the wipers hanging from its top.
fn jeep_cage(body: &mut Shape) {
    let v = Vec3::new;
    let front = screen(0.0, 2.0).z;
    for x in [-0.87f32, 0.87] {
        for z in [(0.56, 0.68), (1.84, 1.96)] {
            slab(body, (x - 0.06, x + 0.06), (1.392, 1.402), z, c(DARK));
        }
        body.tube(v(x, 1.402, 0.62), v(x, 2.05, 0.62), (0.045, 0.045), 6, c(DARK));
        body.tube(v(x, 1.96, 0.66), v(x, 1.402, 1.9), (0.03, 0.03), 6, c(DARK));
        body.tube(screen(x, 2.0), v(x, 2.05, 0.62), (0.033, 0.033), 5, c(DARK));
    }
    body.tube(screen(-0.87, 2.0), screen(0.87, 2.0), (0.031, 0.031), 5, c(DARK));
    body.tube(v(-0.87, 2.05, 0.62), v(0.87, 2.05, 0.62), (0.04, 0.04), 6, c(DARK));
    body.tube(v(-0.5, 2.05, 0.62), v(0.5, 2.05, 0.62), (0.065, 0.065), 8, c((24, 24, 26)));
    for k in 1..8 {
        let t = k as f32 / 8.0;
        let (y, z) = (2.0 + 0.05 * t, front + (0.62 - front) * t);
        body.tube(v(-0.86, y, z), v(0.86, y, z), (0.014, 0.014), 4, c(DARK));
    }
    for x in [-0.43f32, 0.0, 0.43] {
        body.tube(v(x, 2.005, front), v(x, 2.055, 0.62), (0.012, 0.012), 4, c(DARK));
    }
    let out = screen_out();
    for side in [-1.0f32, 1.0] {
        let foot = screen(0.86 * side, 1.38) + out * 0.03;
        body.tube(foot - Vec3::X * 0.05, foot + Vec3::X * 0.05, (0.016, 0.016), 6, c(METAL));
        // The mirror, on an arm out from the frame, looking back.
        let arm = screen(0.9 * side, 1.66);
        let head = v(1.09 * side, 1.66, arm.z - 0.01);
        body.tube(arm, head - Vec3::X * (0.06 * side), (0.012, 0.012), 5, c(DARK));
        slab(body, span(1.03 * side, 1.15 * side), (1.61, 1.71), (head.z - 0.035, head.z + 0.005), c(DARK));
        slab(body, span(1.04 * side, 1.14 * side), (1.62, 1.7), (head.z + 0.005, head.z + 0.01), srgb(150, 168, 186));
    }
    let on = |x: f32, y: f32, off: f32| screen(x, y) + out * off;
    for x in [-0.46f32, 0.12] {
        body.tube(on(x, 1.94, 0.02), on(x, 1.94, 0.04), (0.012, 0.01), 6, c(DARK));
        body.tube(on(x, 1.94, 0.035), on(x + 0.03, 1.62, 0.028), (0.006, 0.006), 4, c(DARK));
        body.tube(on(x + 0.02, 1.89, 0.022), on(x + 0.035, 1.53, 0.022), (0.009, 0.009), 4, c((20, 20, 22)));
    }
}

/// Under the jeep: its frame (a rail either side, crossmembers between),
/// an axle under each end on its springs, its differential off the middle;
/// the front wheels' knuckles and the rod between them; shock absorbers;
/// the gearbox and the transfer case behind it, under a skid plate, and
/// the shafts from that to each axle; the sump; the exhaust down the right
/// by way of the silencer, over the rear axle and out under the bumper;
/// the tank behind the rear axle.
fn jeep_under(body: &mut Shape) {
    let v = Vec3::new;
    let steel = c((64, 62, 62));
    for side in [-1.0f32, 1.0] {
        slab(body, span(0.36 * side, 0.44 * side), (0.53, 0.58), (-2.05, 2.05), steel);
    }
    for z in [(-2.05, -1.97), (-0.1, 0.0), (1.97, 2.05)] {
        slab(body, (-0.36, 0.36), (0.53, 0.58), z, steel);
    }
    for z in [-1.35f32, 1.35] {
        body.tube(v(-0.7, 0.45, z), v(0.7, 0.45, z), (0.04, 0.04), 8, steel);
        body.ball(v(0.16, 0.45, z), v(0.13, 0.13, 0.11), 1, steel);
        for side in [-1.0f32, 1.0] {
            // (Each leaf shorter than the one over it.)
            slab(body, span(0.37 * side, 0.43 * side), (0.51, 0.53), (z - 0.42, z + 0.42), c(DARK));
            slab(body, span(0.37 * side, 0.43 * side), (0.494, 0.51), (z - 0.26, z + 0.26), c(DARK));
        }
    }
    for side in [-1.0f32, 1.0] {
        body.ball(v(0.69 * side, 0.45, -1.35), Vec3::splat(0.06), 1, steel);
        body.tube(v(0.69 * side, 0.42, -1.33), v(0.62 * side, 0.39, -1.18), (0.014, 0.014), 5, steel);
        body.tube(v(0.52 * side, 0.47, -1.25), v(0.47 * side, 0.57, -1.15), (0.022, 0.022), 6, c(DARK));
        body.tube(v(0.55 * side, 0.46, 1.48), v(0.5 * side, 0.575, 1.66), (0.022, 0.022), 6, c(DARK));
    }
    body.tube(v(-0.62, 0.39, -1.18), v(0.62, 0.39, -1.18), (0.016, 0.016), 6, steel);
    slab(body, (-0.1, 0.1), (0.47, 0.58), (-0.82, -0.42), steel);
    slab(body, (0.0, 0.26), (0.44, 0.58), (-0.42, -0.12), steel);
    slab(body, (-0.12, 0.34), (0.41, 0.43), (-0.5, -0.04), c(TRIM));
    body.tube(v(0.16, 0.48, -0.42), v(0.16, 0.45, -1.24), (0.025, 0.025), 6, c(DARK));
    body.tube(v(0.16, 0.48, -0.12), v(0.16, 0.45, 1.24), (0.025, 0.025), 6, c(DARK));
    slab(body, (-0.28, 0.02), (0.49, 0.58), (-1.25, -0.95), steel);
    let pipe = c(TRIM);
    body.tube(v(0.38, 0.79, -1.24), v(0.3, 0.505, -1.0), (0.024, 0.024), 6, pipe);
    body.tube(v(0.3, 0.505, -1.0), v(0.3, 0.505, 0.1), (0.022, 0.022), 6, pipe);
    body.tube(v(0.3, 0.505, 0.1), v(0.3, 0.505, 0.6), (0.06, 0.06), 8, pipe);
    body.tube(v(0.3, 0.505, 0.6), v(0.3, 0.52, 1.6), (0.022, 0.022), 6, pipe);
    body.tube(v(0.3, 0.52, 1.6), v(0.3, 0.43, 1.85), (0.022, 0.022), 6, pipe);
    body.tube(v(0.3, 0.43, 1.85), v(0.3, 0.43, 2.16), (0.026, 0.026), 8, c(METAL));
    body.tube(v(0.3, 0.43, 2.159), v(0.3, 0.43, 2.163), (0.019, 0.019), 8, c((14, 14, 15)));
    slab(body, (-0.34, 0.2), (0.46, 0.58), (1.6, 1.95), steel);
}

/// Under the jeep's bonnet: the engine, the exhaust's pipes gathered down
/// its right; the radiator behind the grille with its cap, the fan before
/// the engine and a hose to it; the air cleaner's drum on its stand on the
/// left, piped in; the battery on the right; the brake's master cylinder
/// on the firewall before the driver.
fn jeep_bay(body: &mut Shape) {
    let v = Vec3::new;
    engine(body, v(0.0, 0.63, -1.5), v(0.3, 0.2, 0.4));
    body.tube(v(0.38, 0.79, -1.78), v(0.38, 0.79, -1.24), (0.03, 0.03), 6, c(TRIM));
    slab(body, (-0.42, 0.42), (0.63, 1.15), (-1.99, -1.95), c((30, 30, 33)));
    slab(body, (-0.44, 0.44), (1.15, 1.17), (-2.0, -1.94), c(METAL));
    body.tube(v(0.0, 1.17, -1.97), v(0.0, 1.19, -1.97), (0.025, 0.025), 8, c(METAL));
    body.tube(v(0.0, 0.85, -1.945), v(0.0, 0.85, -1.93), (0.17, 0.17), 10, c(DARK));
    body.tube(v(0.2, 1.08, -1.95), v(0.15, 0.98, -1.9), (0.026, 0.026), 6, c((20, 20, 22)));
    body.tube(v(-0.47, 0.63, -1.15), v(-0.47, 0.95, -1.15), (0.03, 0.03), 6, c(DARK));
    body.tube(v(-0.47, 0.95, -1.15), v(-0.47, 1.09, -1.15), (0.12, 0.12), 10, c(METAL));
    body.tube(v(-0.47, 1.09, -1.15), v(-0.47, 1.105, -1.15), (0.1, 0.1), 10, c(DARK));
    body.tube(v(-0.36, 1.0, -1.15), v(-0.24, 0.98, -1.3), (0.035, 0.035), 6, c(DARK));
    slab(body, (0.4, 0.6), (0.63, 0.8), (-1.12, -0.92), c((30, 30, 33)));
    for (x, colour) in [(0.45f32, (190, 40, 34)), (0.55, (40, 40, 44))] {
        body.tube(v(x, 0.8, -1.02), v(x, 0.82, -1.02), (0.016, 0.016), 6, c(colour));
    }
    body.tube(v(-0.42, 1.05, -0.87), v(-0.42, 1.05, -0.98), (0.035, 0.035), 8, c(METAL));
    slab(body, (-0.47, -0.37), (1.085, 1.14), (-0.97, -0.9), srgb(214, 220, 226));
}

/// The jeep's cabin. The firewall; the dashboard, painted, a padded roll
/// along its top with a grab handle on it for the passenger: its dials and
/// the tell-tales beside them (lit while someone's in it), switches under
/// them, the glovebox. The steering wheel on its column (along its own
/// axis, into the dashboard), shrouded, with its stalks; the pedals; a
/// tunnel down the middle, the gear stick and the transfer case's lever
/// through it in their boots, the handbrake beside it; mats. The front
/// seats on their bases, their backs leaning, headrests on them; the bench
/// behind, a can behind that.
fn jeep_cabin(m: &mut Model, body: &mut Shape, paint: &mut Shape, s: &Spec) {
    let v = Vec3::new;
    slab(body, (-0.84, 0.84), (0.68, 1.08), (-0.82, -0.76), c(DARK));
    slab(paint, (-0.84, 0.84), (1.08, 1.32), (-0.82, -0.58), Color::WHITE);
    slab(body, (-0.84, 0.84), (1.32, 1.38), (-0.82, -0.57), c(DARK));
    body.tube(v(-0.835, 1.35, -0.57), v(0.835, 1.35, -0.57), (0.03, 0.03), 6, c(DARK));
    for x in [0.26f32, 0.62] {
        body.tube(v(x, 1.38, -0.7), v(x, 1.46, -0.72), (0.014, 0.014), 5, c(DARK));
    }
    body.tube(v(0.24, 1.46, -0.72), v(0.64, 1.46, -0.72), (0.016, 0.016), 6, c(DARK));
    let dash = v(-0.3, 1.23, -0.58);
    for &(at, r, _) in DIALS[Kind::Jeep as usize] {
        gauge(body, &mut m.part(Role::Lamp(Lamp::Dash), dash)[LAMPS], at, r, c(DIAL_WARM), Quat::IDENTITY);
    }
    let green = srgb(70, 230, 110);
    let lit = |m: &mut Model, lamp: Lamp, x: f32, color: Color| {
        let at = v(x, 1.23, -0.58);
        let part = &mut m.part(Role::Lamp(lamp), at)[LAMPS];
        match lamp {
            // (An arrow, pointing the way it turns.)
            Lamp::Turn(side) => prism(part, &[at + v(0.014 * side, 0.0, 0.0), at + v(-0.01 * side, 0.012, 0.0), at + v(-0.01 * side, -0.012, 0.0)], Vec3::Z * 0.004, color),
            _ => slab(part, (x - 0.011, x + 0.011), (1.219, 1.241), (-0.58, -0.576), color),
        }
    };
    lit(m, Lamp::Turn(-1.0), -0.02, green);
    lit(m, Lamp::Tail, 0.03, srgb(90, 170, 255));
    lit(m, Lamp::Handbrake, 0.08, c(BRAKE_RED));
    lit(m, Lamp::Warning, 0.13, c(AMBER));
    lit(m, Lamp::Turn(1.0), 0.18, green);
    for (x, colour) in [(-0.62f32, DARK), (-0.2, DARK), (-0.12, METAL)] {
        body.tube(v(x, 1.13, -0.58), v(x, 1.13, -0.562), (0.016, 0.014), 8, c(colour));
    }
    panel(body, [v(0.24, 1.12, -0.58), v(0.66, 1.12, -0.58), v(0.66, 1.29, -0.58), v(0.24, 1.29, -0.58)], Vec3::Z);
    body.tube(v(0.45, 1.25, -0.58), v(0.45, 1.25, -0.566), (0.014, 0.014), 6, c(METAL));
    // The wheel on its column, a shroud behind the wheel with a stalk
    // either side.
    let hub = (s.grips[0] + s.grips[1]) * 0.5;
    let along = Quat::from_rotation_x(WHEEL_TILT) * Vec3::NEG_Y;
    steering_wheel_column(body, hub, hub + along * 0.5);
    body.tube(hub + along * 0.05, hub + along * 0.2, (0.045, 0.05), 6, c((28, 28, 31)));
    for side in [-1.0f32, 1.0] {
        let from = hub + along * 0.12;
        let to = from + v(0.15 * side, 0.025, -0.01);
        body.tube(from, to, (0.009, 0.007), 4, c(DARK));
        body.ball(to, Vec3::splat(0.013), 0, c(DARK));
    }
    m.part(Role::Steering, hub)[BODY].append(steering_wheel().moved(hub));
    pedals(m, s);
    gear_stick(m, s);
    handbrake(m, s);
    let boot = c((24, 24, 26));
    slab(body, (-0.12, 0.12), (0.68, 0.8), (-0.76, 0.0), c(DARK));
    let (base, knob) = s.stick;
    m.part(Role::Gear, base)[BODY].tube(base.lerp(knob, 0.33), base.lerp(knob, 0.53), (0.04, 0.015), 6, boot);
    let lever = (v(0.08, 0.68, -0.3), v(0.08, 0.94, -0.36));
    body.tube(lever.0, lever.1, (0.013, 0.013), 5, c(METAL));
    body.ball(lever.1 + v(0.0, 0.02, -0.005), Vec3::splat(0.03), 1, c(DARK));
    body.tube(lever.0.lerp(lever.1, 0.46), lever.0.lerp(lever.1, 0.7), (0.036, 0.014), 6, boot);
    for side in [-1.0f32, 1.0] {
        slab(body, span(0.14 * side, 0.8 * side), (0.683, 0.69), (-0.74, -0.14), c((44, 44, 46)));
    }
    // The front seats: a base on the floor, the cushion, the back leaning
    // as whoever's in it does, a headrest on two stems.
    let lean = Quat::from_rotation_x(0.12);
    for x in [-0.42f32, 0.42] {
        slab(body, (x - 0.18, x + 0.18), (0.68, 0.78), (-0.06, 0.44), c(DARK));
        slab(body, (x - 0.23, x + 0.23), (0.78, 0.92), (-0.12, 0.46), c(SEAT));
        let back = v(x, 1.23, 0.515);
        body.cuboid(back, Vec3::new(0.23, 0.31, 0.045), lean, c(SEAT));
        let top = back + lean * Vec3::Y * 0.31;
        for post in [-0.07f32, 0.07] {
            body.tube(top + v(post, -0.01, 0.0), top + v(post, 0.0, 0.0) + lean * Vec3::Y * 0.07, (0.008, 0.008), 4, c(METAL));
        }
        body.cuboid(top + lean * Vec3::Y * 0.13, Vec3::new(0.12, 0.07, 0.04), lean, c(SEAT));
    }
    // The bench, and a can stood behind it.
    slab(body, (-0.56, 0.56), (0.68, 0.78), (1.1, 1.55), c(DARK));
    slab(body, (-0.58, 0.58), (0.78, 0.92), (1.05, 1.6), c(SEAT));
    body.cuboid(v(0.0, 1.17, 1.65), Vec3::new(0.57, 0.25, 0.04), Quat::from_rotation_x(0.15), c(SEAT));
    let can = srgb(64, 96, 60);
    slab(body, (0.16, 0.5), (0.68, 1.14), (1.74, 1.9), can);
    for x in [0.22f32, 0.4] {
        body.tube(v(x, 1.14, 1.82), v(x, 1.165, 1.82), (0.01, 0.01), 4, can);
    }
    body.tube(v(0.2, 1.17, 1.82), v(0.42, 1.17, 1.82), (0.012, 0.012), 5, can);
    body.tube(v(0.46, 1.14, 1.86), v(0.46, 1.175, 1.86), (0.018, 0.018), 6, c(METAL));
}

/// Where the motorcycle's steering head is (its fork turns about the line
/// through it from the front axle, raked back 18°), and the axle.
const HEAD: Vec3 = Vec3::new(0.0, 1.08, -0.47);
const AXLE: Vec3 = Vec3::new(0.0, 0.33, -0.72);
/// Where its swingarm pivots.
const SWINGARM: Vec3 = Vec3::new(0.0, 0.43, 0.12);
/// How far its wheels are shown going down from where they rest, and up
/// (m): as far as its fork and its swingarm go.
const SPRUNG: (f32, f32) = (0.1, 0.08);
/// Where its levers are hinged on its bars (the front brake's, on the
/// right; the clutch's), and how far one turns squeezed right back (rad).
const LEVERS: [Vec3; 2] = [Vec3::new(0.205, 1.16, -0.485), Vec3::new(-0.205, 1.16, -0.485)];
const SQUEEZE: f32 = 0.28;
/// Its side stand: where it's hinged, and where its foot is put down (on
/// the ground, as far over as it leans on it); which way it lies folded
/// up; how far over it leans on it (rad), and how long putting it down or
/// up takes (s).
const STAND: (Vec3, Vec3) = (Vec3::new(-0.12, 0.33, 0.1), Vec3::new(-0.3, 0.039, 0.04));
const STAND_FOLDED: Vec3 = Vec3::new(-0.05, 0.6, 1.0);
const STAND_LEAN: f32 = 0.13;
const STAND_TIME: f32 = 0.5;
/// Someone's over it, to get straight down onto it, with their feet no
/// further than this under its rider's hips (m).
const OVER: f32 = 0.15;

/// Its engine's cases, its chrome, its tyres' and grips' rubber.
const ALLOY: (u8, u8, u8) = (156, 158, 164);
const CHROME: (u8, u8, u8) = (206, 208, 214);
const RUBBER: (u8, u8, u8) = (24, 24, 26);

/// The point `along` (m) up the motorcycle's steering axis from its front
/// axle.
fn steering(along: f32) -> Vec3 {
    AXLE + (HEAD - AXLE).normalize() * along
}

/// A rounded solid along z (a tank, a seat): through `sections` in order
/// (each where it is along, its middle's height, its half width and half
/// height), round each a superellipse (`square` 2 an ellipse, more for
/// squarer), `sides` sided; its ends closed. Centred on x = 0.
fn loft(sections: &[(f32, f32, f32, f32)], square: f32, sides: usize, color: Color) -> Shape {
    let mut s = Shape::default();
    let e = 2.0 / square;
    let ring = |&(z, y, w, h): &(f32, f32, f32, f32)| -> Vec<Vec3> {
        (0..sides)
            .map(|k| {
                let (sin, cos) = (TAU * k as f32 / sides as f32).sin_cos();
                Vec3::new(w * cos.signum() * cos.abs().powf(e), y + h * sin.signum() * sin.abs().powf(e), z)
            })
            .collect()
    };
    let rings: Vec<Vec<Vec3>> = sections.iter().map(ring).collect();
    let middle = |k: usize| Vec3::new(0.0, sections[k].1, sections[k].0);
    for k in 0..rings.len() - 1 {
        let inside = (middle(k) + middle(k + 1)) * 0.5;
        for j in 0..sides {
            let i = (j + 1) % sides;
            s.quad([rings[k][j], rings[k][i], rings[k + 1][i], rings[k + 1][j]], inside, color);
        }
    }
    for (k, toward) in [(0, 1), (rings.len() - 1, rings.len() - 2)] {
        let inside = middle(k).lerp(middle(toward), 0.1);
        for j in 0..sides {
            s.tri(middle(k), rings[k][j], rings[k][(j + 1) % sides], inside, color);
        }
    }
    s
}

/// A band bent round the x axis through `centre` (a mudguard): its
/// `section` (a convex outline, as (across, out from `r`)) swept round
/// from angle `from` to `to` (from straight up, the front positive), in
/// `steps`; its ends closed.
fn arc_band(s: &mut Shape, centre: Vec3, r: f32, section: &[(f32, f32)], (from, to): (f32, f32), steps: usize, color: Color) {
    let at = |a: f32, (x, out): (f32, f32)| centre + Vec3::new(x, (r + out) * a.cos(), -(r + out) * a.sin());
    let n = section.len();
    let mid = section.iter().fold((0.0, 0.0), |m, p| (m.0 + p.0 / n as f32, m.1 + p.1 / n as f32));
    let angle = |k: usize| from + (to - from) * k as f32 / steps as f32;
    for k in 0..steps {
        let (a, b) = (angle(k), angle(k + 1));
        let inside = at((a + b) * 0.5, mid);
        for j in 0..n {
            let (p, q) = (section[j], section[(j + 1) % n]);
            s.quad([at(a, p), at(a, q), at(b, q), at(b, p)], inside, color);
        }
    }
    for (a, toward) in [(from, to), (to, from)] {
        let inside = at(a + (toward - a) * 0.02, mid);
        for j in 1..n - 1 {
            s.tri(at(a, section[0]), at(a, section[j]), at(a, section[j + 1]), inside, color);
        }
    }
}

/// Points along a smooth curve through `points`, `n` steps from each to
/// the next: a pipe's bends.
fn smooth(points: &[Vec3], n: usize) -> Vec<Vec3> {
    let last = points.len() - 1;
    let mut out = vec![points[0]];
    for k in 0..last {
        let (p0, p1, p2, p3) = (points[k.saturating_sub(1)], points[k], points[k + 1], points[(k + 2).min(last)]);
        for j in 1..=n {
            let t = j as f32 / n as f32;
            let (t2, t3) = (t * t, t * t * t);
            out.push(0.5 * (2.0 * p1 + (p2 - p0) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2 + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t3));
        }
    }
    out
}

/// A pipe through `points`, `r` round, a ball in each bend.
fn pipe(s: &mut Shape, points: &[Vec3], r: f32, color: Color) {
    for pair in points.windows(2) {
        s.tube(pair[0], pair[1], (r, r), 8, color);
    }
    for &p in &points[1..points.len() - 1] {
        s.ball(p, Vec3::splat(r), 1, color);
    }
}

/// A lamp's lens, a shallow dome `r` round, its foot at `at`, bulging out
/// along `out` (z, either way).
fn lens(s: &mut Shape, at: Vec3, r: f32, out: f32, color: Color) {
    let mut dome = Shape::default();
    lathe(&mut dome, Vec3::ZERO, &[(-0.002, r), (r * 0.35, r * 0.75), (r * 0.5, 0.0)], 12, |_| color);
    s.append(dome.turned(Quat::from_rotation_y(-out * PI / 2.0)).moved(at));
}

/// The motorcycle's wheel: a round-crowned tyre; in it the hub, the
/// brake's disc on its right, drilled, and (a `back` one) the sprocket on
/// its left; the rim (what comes off), its spokes laced to the hub's
/// flanges, crossing from either side.
fn bike_wheel(back: bool) -> (Shape, Shape) {
    let (r, w) = MOTORCYCLE.wheel;
    let h = w * 0.5;
    let (mut tyre, mut rim) = (Shape::default(), Shape::default());
    let bore = 0.215;
    let crown = [(-h, bore), (-h, 0.265), (-h * 0.88, 0.296), (-h * 0.6, 0.316), (-h * 0.25, r), (h * 0.25, r), (h * 0.6, 0.316), (h * 0.88, 0.296), (h, 0.265), (h, bore), (-h, bore)];
    lathe(&mut tyre, Vec3::ZERO, &crown, 20, |_| c((28, 28, 30)));
    let hub = [(-0.062, 0.0), (-0.062, 0.028), (-0.042, 0.032), (-0.04, 0.052), (-0.032, 0.052), (-0.03, 0.036), (0.03, 0.036), (0.032, 0.052), (0.04, 0.052), (0.042, 0.032), (0.062, 0.028), (0.062, 0.0)];
    lathe(&mut tyre, Vec3::ZERO, &hub, 12, |_| c(ALLOY));
    // The disc on its carrier, bolted on, drilled in two rings.
    lathe(&mut tyre, Vec3::ZERO, &[(0.058, 0.026), (0.058, 0.078), (0.072, 0.078), (0.072, 0.026), (0.058, 0.026)], 10, |_| c(DARK));
    lathe(&mut tyre, Vec3::ZERO, &[(0.071, 0.074), (0.071, 0.135), (0.077, 0.135), (0.077, 0.074), (0.071, 0.074)], 24, |_| c((150, 150, 154)));
    let round = |x: f32, r: f32, a: f32| Vec3::new(x, r * a.cos(), r * a.sin());
    for k in 0..12 {
        for (out, turn) in [(0.098, 0.0), (0.12, 0.26)] {
            let a = TAU * k as f32 / 12.0 + turn;
            let at = round(0.078, out, a);
            let (up, across) = (round(0.0, 0.005, a), round(0.0, 0.005, a + PI / 2.0));
            tyre.quad([at - up - across, at - up + across, at + up + across, at + up - across], at - Vec3::X, c((20, 20, 22)));
        }
    }
    for k in 0..5 {
        let a = TAU * k as f32 / 5.0;
        tyre.tube(round(0.07, 0.052, a), round(0.079, 0.052, a), (0.006, 0.006), 6, c(METAL));
    }
    if back {
        // The sprocket, its teeth round it, holes through it, on its carrier.
        lathe(&mut tyre, Vec3::ZERO, &[(-0.074, 0.026), (-0.074, 0.05), (-0.06, 0.05), (-0.06, 0.026), (-0.074, 0.026)], 10, |_| c(DARK));
        let steel = c((112, 112, 116));
        lathe(&mut tyre, Vec3::ZERO, &[(-0.079, 0.045), (-0.079, 0.094), (-0.071, 0.094), (-0.071, 0.045), (-0.079, 0.045)], 18, |_| steel);
        for k in 0..36 {
            let a = TAU * k as f32 / 36.0;
            tyre.cuboid(round(-0.075, 0.099, a), Vec3::new(0.0035, 0.0062, 0.0042), Quat::from_rotation_x(a), steel);
        }
        for k in 0..5 {
            let a = TAU * (k as f32 + 0.5) / 5.0;
            let p = |r: f32, da: f32| round(-0.0802, r, a + da);
            tyre.quad([p(0.056, -0.22), p(0.056, 0.22), p(0.082, 0.18), p(0.082, -0.18)], Vec3::ZERO, c((20, 20, 22)));
        }
    }
    // The rim, flanged either side of the tyre's bead, and the spokes from
    // the hub's flanges to its well, each leaning round the way the other
    // side's don't.
    let band = [(-0.07, 0.2), (-0.07, 0.226), (-0.064, 0.226), (-0.064, 0.214), (0.064, 0.214), (0.064, 0.226), (0.07, 0.226), (0.07, 0.2), (-0.07, 0.2)];
    lathe(&mut rim, Vec3::ZERO, &band, 24, |_| c(CHROME));
    for k in 0..32 {
        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
        let a = TAU * k as f32 / 32.0;
        rim.tube(round(0.036 * side, 0.05, a + 0.32 * side), round(0.012 * side, 0.205, a), (0.0026, 0.0026), 4, c(CHROME));
    }
    (tyre, rim)
}

/// The motorcycle: a roadster, its twin's cylinders upright in a cradle
/// frame, a tank over them, a bench seat behind on a painted tail; round
/// lamps; a pipe down either side; wire wheels with discs, the back one
/// driven by a chain. Its fork (sliders, mudguard and brake), swingarm,
/// levers and side stand are parts of their own, moving as they're worked
/// ([`Vehicle::control`]); its headlamp, indicators and dials ride on its
/// bars.
fn motorcycle() -> Vec<Part> {
    let mut m = Model::default();
    let [mut body, mut paint, glass, lamps] = [(); 4].map(|_| Shape::default());
    let v = Vec3::new;
    let w = Color::WHITE;
    // The tank: its front low, under the top yoke's sweep at full lock,
    // swelling back over the engine and narrowing to the seat; its cap,
    // knee pads and badges.
    let tank = [(-0.4, 0.985, 0.07, 0.06), (-0.33, 1.0, 0.12, 0.075), (-0.24, 1.03, 0.152, 0.108), (-0.12, 1.035, 0.16, 0.11), (-0.02, 1.02, 0.142, 0.096), (0.06, 1.0, 0.1, 0.075), (0.1, 0.99, 0.06, 0.05)];
    paint.append(loft(&tank, 2.6, 16, w));
    body.tube(v(0.0, 1.128, -0.15), v(0.0, 1.151, -0.15), (0.034, 0.034), 12, c(CHROME));
    body.tube(v(0.0, 1.151, -0.15), v(0.0, 1.156, -0.15), (0.024, 0.024), 12, c(METAL));
    for side in [-1.0f32, 1.0] {
        slab(&mut body, span(0.12 * side, 0.146 * side), (0.985, 1.055), (-0.07, 0.03), c(RUBBER));
        slab(&mut body, span(0.148 * side, 0.159 * side), (1.02, 1.05), (-0.23, -0.15), c(CHROME));
    }
    // The seat; under it, the side covers over the airbox and the battery,
    // a badge on each; the tail behind them.
    let seat = [(0.04, 0.925, 0.07, 0.03), (0.1, 0.94, 0.12, 0.045), (0.3, 0.945, 0.135, 0.05), (0.5, 0.955, 0.135, 0.05), (0.72, 0.965, 0.12, 0.045), (0.8, 0.958, 0.085, 0.035)];
    body.append(loft(&seat, 3.0, 16, c((30, 30, 33))));
    slab(&mut body, (-0.1, 0.1), (0.64, 0.86), (0.06, 0.38), c(DARK));
    for side in [-1.0f32, 1.0] {
        let cover = [(0.1, 0.7), (0.17, 0.66), (0.3, 0.66), (0.36, 0.72), (0.36, 0.83), (0.3, 0.87), (0.1, 0.875)].map(|(z, y)| v(0.115 * side, y, z));
        prism(&mut paint, &cover, Vec3::X * (0.016 * side), w);
        slab(&mut body, span(0.131 * side, 0.134 * side), (0.76, 0.785), (0.18, 0.28), c(CHROME));
    }
    let tail = [(0.36, 0.86, 0.105, 0.04), (0.7, 0.875, 0.1, 0.05), (0.86, 0.885, 0.085, 0.045), (0.93, 0.89, 0.065, 0.035)];
    paint.append(loft(&tail, 3.0, 16, w));
    bike_frame(&mut body);
    bike_engine(&mut body);
    bike_exhaust(&mut body);
    bike_front(&mut m);
    bike_back(&mut m, &mut body);
    m.shell([body, paint, glass, lamps], (-0.45, 0.45));
    m.done()
}

/// The motorcycle's frame: the head tube, between the yokes; the backbone
/// from it under the tank; a down tube either side, round under the
/// engine (a cradle) and up behind it, through the plates the swingarm
/// pivots in, to the seat; the rails under the seat, stayed from the
/// plates; crossmembers. The horn under the head; the footpegs, the back
/// brake's pedal and the gear lever; the side stand's bracket.
fn bike_frame(body: &mut Shape) {
    let v = Vec3::new;
    let frame = c(DARK);
    body.tube(steering(0.6), steering(0.775), (0.03, 0.03), 8, frame);
    body.tube(steering(0.74), v(0.0, 0.97, 0.1), (0.024, 0.024), 8, frame);
    for side in [-1.0f32, 1.0] {
        let x = |a: f32| a * side;
        let down = [steering(0.63) + v(x(0.02), 0.0, 0.01), v(x(0.065), 0.64, -0.425), v(x(0.065), 0.37, -0.335), v(x(0.065), 0.29, -0.24), v(x(0.065), 0.29, 0.02), v(x(0.08), 0.36, 0.11), v(x(0.085), 0.6, 0.14), v(x(0.08), 0.93, 0.11)];
        pipe(body, &smooth(&down, 3), 0.017, frame);
        body.tube(v(x(0.08), 0.93, 0.11), v(x(0.085), 0.915, 0.86), (0.016, 0.016), 6, frame);
        body.tube(v(x(0.085), 0.58, 0.16), v(x(0.085), 0.915, 0.55), (0.015, 0.015), 6, frame);
        slab(body, span(x(0.077), x(0.095)), (0.36, 0.56), (0.07, 0.19), frame);
        // The shock absorber's top bolt, out from the rail.
        body.tube(v(x(0.08), 0.895, 0.6), v(x(0.158), 0.895, 0.6), (0.009, 0.009), 6, c(METAL));
        // The footpeg on its hanger, rubbered.
        slab(body, span(x(0.095), x(0.106)), (0.38, 0.47), (-0.03, 0.09), frame);
        body.tube(v(x(0.1), 0.41, 0.02), v(x(0.28), 0.41, 0.02), (0.011, 0.011), 6, c(METAL));
        body.tube(v(x(0.15), 0.41, 0.02), v(x(0.274), 0.41, 0.02), (0.018, 0.018), 8, c(RUBBER));
    }
    for (y, z) in [(0.915, 0.86), (0.92, 0.5), (0.29, -0.1)] {
        body.tube(v(-0.085, y, z), v(0.085, y, z), (0.013, 0.013), 6, frame);
    }
    body.tube(SWINGARM - Vec3::X * 0.138, SWINGARM + Vec3::X * 0.138, (0.011, 0.011), 6, c(METAL));
    // The horn, under the lower yoke, on a bracket from the down tubes.
    body.tube(v(0.0, 0.82, -0.537), v(0.0, 0.82, -0.517), (0.032, 0.026), 12, c(DARK));
    body.tube(v(0.0, 0.82, -0.542), v(0.0, 0.82, -0.535), (0.022, 0.022), 12, c(METAL));
    slab(body, (-0.06, 0.06), (0.805, 0.835), (-0.512, -0.49), frame);
    // The back brake's pedal under the right foot; the gear lever under
    // the left's toe, on its shaft out of the case.
    pipe(body, &[v(0.11, 0.41, 0.0), v(0.165, 0.4, -0.1), v(0.19, 0.405, -0.135)], 0.008, c(METAL));
    body.cuboid(v(0.2, 0.408, -0.14), v(0.026, 0.007, 0.02), Quat::IDENTITY, c(METAL));
    body.tube(v(-0.125, 0.475, -0.04), v(-0.155, 0.475, -0.04), (0.01, 0.01), 6, c(METAL));
    body.tube(v(-0.15, 0.475, -0.04), v(-0.17, 0.47, -0.15), (0.007, 0.007), 5, c(METAL));
    body.tube(v(-0.165, 0.475, -0.15), v(-0.235, 0.475, -0.15), (0.009, 0.009), 6, c(RUBBER));
    // The side stand's bracket, off the cradle.
    slab(body, (-0.135, -0.07), (0.31, 0.35), (0.08, 0.12), frame);
}

/// The motorcycle's engine: an air-cooled twin, its cylinders leaning
/// forward, finned, and the head finned too under its polished rocker
/// cover; the crankcase, the alternator's cover on its left and the
/// clutch's on its right, the gearbox narrower behind (its sprocket out on
/// the left under a cover); the carburettors behind the head into the
/// airbox; the starter behind the cylinders.
fn bike_engine(body: &mut Shape) {
    let v = Vec3::new;
    let case = c(ALLOY);
    let crank = [(-0.28, 0.42), (-0.25, 0.36), (-0.19, 0.335), (-0.02, 0.335), (-0.02, 0.56), (-0.24, 0.56), (-0.28, 0.5)].map(|(z, y)| v(-0.13, y, z));
    prism(body, &crank, Vec3::X * 0.26, case);
    let gearbox = [(-0.06, 0.345), (0.09, 0.345), (0.09, 0.53), (-0.06, 0.53)].map(|(z, y)| v(-0.065, y, z));
    prism(body, &gearbox, Vec3::X * 0.13, case);
    lathe(body, v(-0.13, 0.445, -0.17), &[(-0.036, 0.0), (-0.035, 0.04), (-0.026, 0.074), (-0.012, 0.088), (0.004, 0.09)], 14, |_| case);
    body.tube(v(-0.163, 0.445, -0.17), v(-0.168, 0.445, -0.17), (0.03, 0.03), 12, c(CHROME));
    lathe(body, v(0.13, 0.45, -0.115), &[(-0.004, 0.095), (0.012, 0.093), (0.025, 0.08), (0.034, 0.045), (0.036, 0.0)], 14, |_| case);
    body.tube(v(0.159, 0.5, -0.09), v(0.169, 0.5, -0.09), (0.014, 0.014), 8, c(DARK));
    body.tube(v(-0.086, 0.42, 0.05), v(-0.1, 0.42, 0.05), (0.068, 0.068), 12, c((58, 58, 62)));
    // The cylinders and the head, finned.
    let tilt = Quat::from_rotation_x(-0.21);
    let (up, back) = (tilt * Vec3::Y, tilt * Vec3::Z);
    let base = v(0.0, 0.55, -0.15);
    let core = c((62, 62, 66));
    body.cuboid(base + up * 0.11, v(0.112, 0.11, 0.068), tilt, core);
    for k in 0..7 {
        body.cuboid(base + up * (0.03 + k as f32 * 0.03), v(0.138, 0.0045, 0.092), tilt, case);
    }
    body.cuboid(base + up * 0.272, v(0.118, 0.052, 0.072), tilt, core);
    for k in 0..3 {
        body.cuboid(base + up * (0.246 + k as f32 * 0.026), v(0.142, 0.0045, 0.096), tilt, case);
    }
    body.cuboid(base + up * 0.338, v(0.1, 0.016, 0.06), tilt, c((196, 198, 204)));
    for x in [-0.07f32, 0.07] {
        for z in [-0.04f32, 0.04] {
            body.tube(base + up * 0.352 + back * z + Vec3::X * x, base + up * 0.36 + back * z + Vec3::X * x, (0.007, 0.007), 6, c(METAL));
        }
        // A spark plug's cap and lead, at the head's back.
        let plug = base + up * 0.3 + back * 0.07 + Vec3::X * x;
        body.tube(plug, plug + back * 0.03 + up * 0.02, (0.011, 0.011), 6, c(RUBBER));
        // The carburettor, its float bowl under it, a rubber into the airbox.
        let intake = base + up * 0.27 + back * 0.06 + Vec3::X * x;
        body.tube(intake, v(x, 0.8, -0.03), (0.026, 0.026), 8, case);
        body.cuboid(v(x, 0.765, -0.085), v(0.024, 0.02, 0.026), Quat::IDENTITY, case);
        body.tube(v(x, 0.8, -0.035), v(x, 0.78, 0.07), (0.022, 0.022), 8, c(RUBBER));
    }
    body.tube(v(-0.07, 0.59, 0.0), v(0.07, 0.59, 0.0), (0.035, 0.035), 10, c(DARK));
}

/// The motorcycle's exhaust: from each port at the head's front, a pipe
/// down before the engine (outside the down tubes, clear of the front
/// tyre), under it beside the cradle and back to a silencer, rising
/// gently along its side to its tail.
fn bike_exhaust(body: &mut Shape) {
    let v = Vec3::new;
    let chrome = c(CHROME);
    let tilt = Quat::from_rotation_x(-0.21);
    let port = v(0.0, 0.55, -0.15) + tilt * v(0.0, 0.27, -0.06);
    for side in [-1.0f32, 1.0] {
        let x = |a: f32| a * side;
        let start = port + Vec3::X * x(0.06);
        body.tube(start, start - tilt * Vec3::Z * 0.03, (0.027, 0.027), 8, chrome);
        let path = [start, start + v(x(0.012), -0.04, -0.06), v(x(0.105), 0.62, -0.355), v(x(0.122), 0.46, -0.34), v(x(0.13), 0.34, -0.3), v(x(0.15), 0.29, -0.18), v(x(0.18), 0.29, 0.04), v(x(0.2), 0.305, 0.22), v(x(0.2), 0.312, 0.29)];
        pipe(body, &smooth(&path, 3), 0.019, chrome);
        body.tube(v(x(0.2), 0.312, 0.28), v(x(0.2), 0.322, 0.36), (0.02, 0.044), 10, chrome);
        body.tube(v(x(0.2), 0.322, 0.36), v(x(0.2), 0.39, 0.9), (0.044, 0.044), 10, chrome);
        body.tube(v(x(0.2), 0.39, 0.9), v(x(0.2), 0.394, 0.935), (0.044, 0.03), 10, chrome);
        body.tube(v(x(0.2), 0.394, 0.93), v(x(0.2), 0.395, 0.939), (0.018, 0.018), 8, c((14, 14, 15)));
    }
}

/// The motorcycle's front. On its bars (turning about its steering axis):
/// the yokes, the stanchions through them, capped; the headlamp between
/// those on its ears, an indicator out either side; the dials in their
/// pods, the tell-tales between them; the handlebar on its risers, its
/// grips, switches and throttle, the front brake's master cylinder and the
/// clutch's perch, the mirrors on their stems, the cables and the brake's
/// hose. The levers on their own, hinged on their perches; the fork's
/// sliders on their own (sliding on the stanchions): the axle through their
/// feet, the brake's caliper on the right one, the mudguard stayed between.
fn bike_front(m: &mut Model) {
    let v = Vec3::new;
    let s = &MOTORCYCLE;
    let mut bars = Shape::default();
    let rake = Quat::from_rotation_arc(Vec3::Y, (HEAD - AXLE).normalize());
    bars.cuboid(steering(0.79), v(0.15, 0.013, 0.036), rake, c(ALLOY));
    bars.cuboid(steering(0.58), v(0.15, 0.016, 0.042), rake, c(ALLOY));
    bars.tube(steering(0.8), steering(0.82), (0.017, 0.017), 6, c(CHROME));
    for side in [-1.0f32, 1.0] {
        let x = Vec3::X * (0.115 * side);
        bars.tube(steering(0.12) + x, steering(0.806) + x, (0.019, 0.019), 8, c(CHROME));
        bars.tube(steering(0.8) + x, steering(0.824) + x, (0.021, 0.021), 8, c(DARK));
        bars.tube(steering(0.665) + x, steering(0.705) + x, (0.025, 0.025), 8, c(DARK));
        bars.tube(v(0.075 * side, 0.98, -0.6), steering(0.685) + x * 0.85, (0.01, 0.01), 6, c(DARK));
        bars.tube(steering(0.66) + x * 1.15, v(0.19 * side, 0.955, -0.585), (0.007, 0.007), 5, c(DARK));
        bars.tube(v(0.2 * side, 0.955, -0.565), v(0.2 * side, 0.955, -0.6), (0.026, 0.033), 12, c(DARK));
        lens(&mut m.part(Role::Lamp(Lamp::Turn(side)), steering(0.66))[LAMPS], v(0.2 * side, 0.955, -0.6), 0.031, -1.0, c(AMBER));
    }
    // The headlamp: its shell, the chrome rim, the lens.
    let lamp = v(0.0, 0.98, -0.66);
    let ahead = Quat::from_rotation_y(PI / 2.0);
    let mut shell = Shape::default();
    lathe(&mut shell, Vec3::ZERO, &[(-0.11, 0.0), (-0.108, 0.035), (-0.08, 0.068), (-0.035, 0.086), (0.0, 0.089)], 16, |_| c(DARK));
    lathe(&mut shell, Vec3::ZERO, &[(-0.006, 0.081), (-0.006, 0.097), (0.01, 0.097), (0.016, 0.087), (0.016, 0.081), (-0.006, 0.081)], 16, |_| c(CHROME));
    bars.append(shell.turned(ahead).moved(lamp));
    let mut glass = Shape::default();
    lathe(&mut glass, Vec3::ZERO, &[(0.004, 0.083), (0.016, 0.07), (0.024, 0.04), (0.027, 0.0)], 16, |_| Color::WHITE);
    m.part(Role::Lamp(Lamp::Head(0)), steering(0.7))[LAMPS].append(glass.turned(ahead).moved(lamp));
    // The dials, looking up at the rider, in their pods on a bracket off
    // the top yoke; between them the tell-tales: the indicators' arrows,
    // the lights' and the engine's warning.
    let face = dial_face(Kind::Motorcycle);
    let out = face * Vec3::Z;
    let mut dials = Shape::default();
    for &(at, r, _) in DIALS[Kind::Motorcycle as usize] {
        bars.tube(at - out * 0.05, at, (r * 1.12, r * 1.12), 12, c(DARK));
        gauge(&mut bars, &mut dials, at, r, srgb(236, 238, 228), face);
    }
    m.part(Role::Lamp(Lamp::Dash), steering(0.83))[LAMPS].append(dials);
    bars.cuboid(v(0.0, 1.085, -0.535), v(0.09, 0.006, 0.035), Quat::IDENTITY, c(DARK));
    let mid = v(0.0, 1.13, -0.53);
    bars.cuboid(mid + out * 0.004, v(0.016, 0.034, 0.004), face, c(DARK));
    for (lamp, x, y, color) in [(Lamp::Turn(-1.0), -0.0075, 0.016, srgb(70, 230, 110)), (Lamp::Turn(1.0), 0.0075, 0.016, srgb(70, 230, 110)), (Lamp::Tail, -0.0075, -0.012, srgb(90, 170, 255)), (Lamp::Warning, 0.0075, -0.012, c(AMBER))] {
        let at = mid + face * v(x, y, 0.0) + out * 0.008;
        let part = &mut m.part(Role::Lamp(lamp), steering(0.82))[LAMPS];
        match lamp {
            // (An arrow, pointing the way it turns.)
            Lamp::Turn(side) => prism(part, &[at + face * v(0.0065 * side, 0.0, 0.0), at + face * v(-0.005 * side, 0.0065, 0.0), at + face * v(-0.005 * side, -0.0065, 0.0)], out * 0.003, color),
            _ => part.cuboid(at + out * 0.0015, v(0.0055, 0.0055, 0.0015), face, color),
        }
    }
    // The handlebar, swept back to the grips, on its risers.
    let along = |side: f32| v(side, 0.0, 0.3).normalize();
    let [gl, gr] = s.grips;
    let bar = [gl + along(-1.0) * 0.07, gl - along(-1.0) * 0.07, v(-0.12, 1.15, -0.468), v(0.12, 1.15, -0.468), gr - along(1.0) * 0.07, gr + along(1.0) * 0.07];
    pipe(&mut bars, &smooth(&bar, 3), 0.011, c(CHROME));
    for (g, side) in [(gl, -1.0f32), (gr, 1.0)] {
        let a = along(side);
        let turn = Quat::from_rotation_arc(Vec3::X * side, a);
        bars.tube(g - a * 0.06, g + a * 0.06, (0.017, 0.017), 8, c(RUBBER));
        bars.tube(g + a * 0.059, g + a * 0.075, (0.013, 0.013), 8, c(CHROME));
        bars.cuboid(g - a * 0.093, v(0.017, 0.02, 0.022), turn, c(DARK));
        bars.cuboid(v(0.045 * side, 1.12, -0.468), v(0.016, 0.03, 0.016), Quat::IDENTITY, c(ALLOY));
        bars.cuboid(v(0.045 * side, 1.15, -0.468), v(0.019, 0.017, 0.019), Quat::IDENTITY, c(ALLOY));
        // The perch: on the right the front brake's master cylinder, its
        // reservoir on it; on the left the clutch's; the mirror's stem up
        // from it, its head looking back.
        let perch = g - a * 0.125;
        bars.tube(perch - a * 0.01, perch + a * 0.01, (0.016, 0.016), 8, c(DARK));
        if side > 0.0 {
            bars.cuboid(perch + v(0.0, 0.016, -0.028), v(0.03, 0.016, 0.02), turn, c(DARK));
            bars.cuboid(perch + v(0.0, 0.042, -0.024), v(0.018, 0.012, 0.016), turn, c(ALLOY));
        } else {
            bars.cuboid(perch + v(0.0, 0.008, -0.025), v(0.02, 0.012, 0.02), turn, c(DARK));
        }
        bars.tube(perch + v(0.0, 0.01, -0.012), v(0.3 * side, 1.29, -0.505), (0.0065, 0.0065), 5, c(CHROME));
        bars.tube(v(0.315 * side, 1.325, -0.518), v(0.315 * side, 1.325, -0.495), (0.046, 0.046), 12, c(DARK));
        bars.tube(v(0.315 * side, 1.325, -0.497), v(0.315 * side, 1.325, -0.491), (0.04, 0.04), 12, srgb(150, 168, 186));
        // The cable (the throttle's on the right, the clutch's on the left)
        // down to the head.
        let from = if side > 0.0 { g - a * 0.066 + v(0.0, -0.016, -0.01) } else { perch + v(0.0, -0.005, -0.03) };
        pipe(&mut bars, &smooth(&[from, v(0.19 * side, 1.04, -0.475), v(0.12 * side, 0.95, -0.47), v(0.05 * side, 0.93, -0.465)], 3), 0.0045, c(RUBBER));
        // The levers, out in front of the grips.
        let k = if side > 0.0 { 0 } else { 1 };
        let pivot = LEVERS[k];
        let lever = &mut m.part(Role::Lever(k), pivot)[BODY];
        let tip = v(0.335 * side, 1.155, -0.462);
        pipe(lever, &[pivot, pivot + v(0.035 * side, -0.002, -0.006), tip], 0.0065, c(METAL));
        lever.ball(tip, Vec3::splat(0.009), 1, c(METAL));
        lever.tube(pivot - Vec3::Y * 0.012, pivot + Vec3::Y * 0.012, (0.008, 0.008), 6, c(DARK));
    }
    let perch = gr - along(1.0) * 0.125;
    pipe(&mut bars, &smooth(&[perch + v(0.0, 0.012, -0.046), v(0.2, 1.08, -0.53), v(0.17, 0.95, -0.56), v(0.155, 0.76, -0.555)], 3), 0.005, c(RUBBER));
    m.part(Role::Bars, HEAD)[BODY].append(bars);
    // The fork's sliders, a dust seal at each one's top; the axle through
    // their feet; the brake's caliper on its mount behind the right one,
    // its hose; the mudguard, stayed to them.
    let [mut fork, mut guard] = [Shape::default(), Shape::default()];
    for side in [-1.0f32, 1.0] {
        let x = Vec3::X * (0.115 * side);
        fork.tube(steering(-0.035) + x, steering(0.36) + x, (0.028, 0.028), 8, c((52, 52, 56)));
        fork.tube(steering(0.355) + x, steering(0.375) + x, (0.031, 0.031), 8, c(RUBBER));
        fork.tube(AXLE + x * 1.25, AXLE + x * 1.36, (0.016, 0.016), 6, c(METAL));
        let on = |a: f32| AXLE + v(0.074 * side, 0.375 * a.cos(), -0.375 * a.sin());
        fork.tube(on(0.45), steering(0.26) + x * 0.8, (0.005, 0.005), 5, c(CHROME));
        fork.tube(on(-0.15), steering(0.355) + x * 0.8, (0.006, 0.006), 5, c(CHROME));
    }
    fork.tube(AXLE - Vec3::X * 0.15, AXLE + Vec3::X * 0.15, (0.011, 0.011), 6, c(METAL));
    let back = v(0.0, 0.45, 0.89).normalize();
    let turn = Quat::from_rotation_arc(Vec3::Y, back);
    fork.cuboid(AXLE + back * 0.112 + Vec3::X * 0.084, v(0.022, 0.02, 0.038), turn, c((64, 64, 68)));
    fork.cuboid(AXLE + back * 0.07 + Vec3::X * 0.105, v(0.008, 0.045, 0.026), turn, c(DARK));
    pipe(&mut fork, &smooth(&[AXLE + back * 0.13 + v(0.1, 0.0, 0.0), v(0.15, 0.55, -0.6), v(0.155, 0.78, -0.552)], 3), 0.005, c(RUBBER));
    let section = [(-0.075, 0.0), (-0.075, 0.01), (-0.05, 0.018), (0.05, 0.018), (0.075, 0.01), (0.075, 0.0)];
    arc_band(&mut guard, AXLE, 0.36, &section, (1.15, -0.55), 14, Color::WHITE);
    let fork_part = m.part(Role::Fork, HEAD);
    fork_part[BODY].append(fork);
    fork_part[PAINT].append(guard);
}

/// The motorcycle's back. The swingarm, on its own: its arms from the
/// pivot, the brace between them, the axle through their ends with its
/// adjusters; the chain from the gearbox's sprocket round the wheel's, a
/// guard over it; the back brake's caliper on its carrier, stayed to the
/// arm; the shock absorbers' feet. On the frame: the shock absorbers up to
/// the rails, their springs round them; the mudguard over the tyre; the
/// tail lamp over the brake lamp at the tail's end, the plate under them
/// on its bracket with its lamp, the indicators out either side; the grab
/// rail round the seat's back; the pillion's pegs, a stay from each to the
/// silencer under it. The side stand, on its own.
fn bike_back(m: &mut Model, body: &mut Shape) {
    let v = Vec3::new;
    let s = &MOTORCYCLE;
    let frame = c(DARK);
    let mut arm = Shape::default();
    let axle = v(0.0, s.wheel.0, s.wheels[1].1);
    let dir = (axle - SWINGARM).normalize();
    let along = Quat::from_rotation_arc(Vec3::Z, dir);
    arm.tube(SWINGARM - Vec3::X * 0.13, SWINGARM + Vec3::X * 0.13, (0.022, 0.022), 8, frame);
    arm.tube(SWINGARM + dir * 0.17 - Vec3::X * 0.115, SWINGARM + dir * 0.17 + Vec3::X * 0.115, (0.016, 0.016), 6, frame);
    arm.tube(axle - Vec3::X * 0.15, axle + Vec3::X * 0.15, (0.011, 0.011), 6, c(METAL));
    for side in [-1.0f32, 1.0] {
        let x = Vec3::X * (0.115 * side);
        let (from, to) = (SWINGARM + x + dir * 0.015, axle + x - dir * 0.05);
        arm.cuboid((from + to) * 0.5, v(0.014, 0.024, from.distance(to) * 0.5), along, frame);
        arm.cuboid(axle + x - dir * 0.01, v(0.018, 0.03, 0.055), along, frame);
        arm.tube(axle + x + dir * 0.045, axle + x + dir * 0.06, (0.005, 0.005), 6, c(METAL));
        arm.tube(axle + x * 1.25, axle + x * 1.36, (0.016, 0.016), 6, c(METAL));
        // The shock absorber: its foot on a lug on the arm (its eye, the
        // damper, the spring's seat), the rest on the frame (its rod into
        // the damper, the spring, its top and eye).
        let (foot, top) = (v(0.138 * side, 0.4, 0.64), v(0.138 * side, 0.895, 0.6));
        let up = (top - foot).normalize();
        slab(&mut arm, span(0.129 * side, 0.147 * side), (0.355, 0.4), (0.625, 0.655), frame);
        arm.tube(foot - Vec3::X * (0.014 * side), foot + Vec3::X * (0.014 * side), (0.014, 0.014), 8, c(METAL));
        arm.tube(foot + up * 0.012, foot + up * 0.14, (0.02, 0.02), 8, frame);
        arm.tube(foot + up * 0.12, foot + up * 0.13, (0.036, 0.036), 10, c(METAL));
        body.tube(foot + up * 0.02, top - up * 0.06, (0.009, 0.009), 6, c(CHROME));
        let coil = Quat::from_rotation_arc(Vec3::Y, up);
        for k in 0..9 {
            body.ring(foot + up * (0.15 + k as f32 * 0.034), coil, (0.031, 0.0055), (10, 4), c(CHROME));
        }
        body.tube(top - up * 0.075, top - up * 0.012, (0.03, 0.026), 10, frame);
        body.tube(top - Vec3::X * (0.012 * side), top + Vec3::X * (0.012 * side), (0.014, 0.014), 8, frame);
    }
    // The back brake's caliper, below the axle ahead of it, its carrier off
    // the axle and its stay to the arm.
    let down = v(0.0, -0.52, -0.85).normalize();
    let turn = Quat::from_rotation_arc(Vec3::Y, down);
    let caliper = axle + down * 0.112 + Vec3::X * 0.084;
    arm.cuboid(caliper, v(0.022, 0.02, 0.036), turn, c((64, 64, 68)));
    arm.cuboid(axle + down * 0.06 + Vec3::X * 0.105, v(0.006, 0.05, 0.022), turn, frame);
    arm.tube(caliper + v(0.02, 0.0, -0.02), v(0.115, 0.36, 0.42), (0.006, 0.006), 5, frame);
    // The chain: its runs between the sprockets (their touching lines),
    // their links, and round the back of the wheel's; a guard over the top
    // run.
    let (a, ra, b, rb) = (Vec2::new(0.05, 0.42), 0.045, Vec2::new(axle.z, axle.y), 0.1);
    let x = -0.076;
    let at = |q: Vec2| v(x, q.y, q.x);
    let u = (b - a).normalize();
    let (cos, p) = ((rb - ra) / a.distance(b), Vec2::new(-u.y, u.x));
    let sin = (1.0 - cos * cos).sqrt();
    let [low, high] = [sin, -sin].map(|sn| {
        let n = u * cos + p * sn;
        (a - n * ra, b - n * rb)
    });
    let (links, plates) = (c((44, 44, 48)), c((96, 96, 102)));
    for (from, to) in [low, high] {
        let (f, t) = (at(from), at(to));
        let turn = Quat::from_rotation_arc(Vec3::Z, (t - f).normalize());
        arm.cuboid((f + t) * 0.5, v(0.005, 0.004, f.distance(t) * 0.5), turn, links);
        let n = (f.distance(t) / 0.025) as usize;
        for k in 0..n {
            arm.cuboid(f.lerp(t, (k as f32 + 0.5) / n as f32), v(0.0085, 0.0075, 0.0075), turn, plates);
        }
    }
    let angle = |q: Vec2| (q.y - b.y).atan2(q.x - b.x);
    let (first, last) = (angle(high.1), angle(low.1));
    let last = if last > first { last - TAU } else { last };
    for k in 0..14 {
        let t = first + (last - first) * (k as f32 + 0.5) / 14.0;
        let along = Vec3::new(0.0, t.cos(), -t.sin());
        arm.cuboid(at(b + Vec2::new(t.cos(), t.sin()) * (rb + 0.002)), v(0.0085, 0.0075, 0.0075), Quat::from_rotation_arc(Vec3::Z, along), plates);
    }
    let (f, t) = (at(high.0), at(high.1));
    let (turn, over) = (Quat::from_rotation_arc(Vec3::Z, (t - f).normalize()), Quat::from_rotation_arc(Vec3::Z, (t - f).normalize()) * Vec3::Y);
    let (g0, g1) = (f.lerp(t, 0.22), f.lerp(t, 0.58));
    arm.cuboid((g0 + g1) * 0.5 + over * 0.016 + Vec3::X * -0.003, v(0.011, 0.0022, g0.distance(g1) * 0.5), turn, frame);
    arm.cuboid((g0 + g1) * 0.5 + over * 0.005 + Vec3::X * -0.0168, v(0.0025, 0.01, g0.distance(g1) * 0.5 - 0.004), turn, frame);
    m.part(Role::Swingarm, SWINGARM)[BODY].append(arm);
    // The mudguard over the tyre, clear of it as high as it rises.
    arc_band(body, axle, 0.415, &[(-0.07, 0.0), (-0.07, 0.006), (0.07, 0.006), (0.07, 0.0)], (0.25, -0.68), 12, frame);
    // The lamps at the tail's end, in their housing: the tail lamp over the
    // brake lamp.
    slab(body, (-0.058, 0.058), (0.86, 0.918), (0.9, 0.948), frame);
    slab(&mut m.part(Role::Lamp(Lamp::Tail), v(0.0, 0.905, 0.95))[LAMPS], (-0.052, 0.052), (0.894, 0.913), (0.948, 0.956), c(TAIL_RED));
    slab(&mut m.part(Role::Lamp(Lamp::Brake), v(0.0, 0.877, 0.95))[LAMPS], (-0.052, 0.052), (0.865, 0.891), (0.948, 0.956), c(BRAKE_RED));
    // The plate on its bracket under them, its lamp over it.
    slab(body, (-0.025, 0.025), (0.78, 0.86), (0.93, 0.966), frame);
    slab(body, (-0.1, 0.1), (0.655, 0.795), (0.966, 0.972), frame);
    slab(body, (-0.092, 0.092), (0.663, 0.787), (0.972, 0.975), srgb(236, 232, 214));
    for k in 0..4 {
        let x = -0.06 + k as f32 * 0.04;
        slab(body, (x - 0.012, x + 0.012), (0.7, 0.75), (0.975, 0.978), frame);
    }
    slab(&mut m.part(Role::Lamp(Lamp::Tail), v(0.0, 0.8, 0.97))[LAMPS], (-0.014, 0.014), (0.795, 0.806), (0.966, 0.972), srgb(240, 240, 232));
    for side in [-1.0f32, 1.0] {
        // An indicator out on its stalk.
        body.tube(v(0.07 * side, 0.86, 0.86), v(0.16 * side, 0.855, 0.872), (0.007, 0.007), 5, frame);
        body.tube(v(0.175 * side, 0.855, 0.86), v(0.175 * side, 0.855, 0.895), (0.026, 0.033), 12, frame);
        lens(&mut m.part(Role::Lamp(Lamp::Turn(side)), v(0.175 * side, 0.855, 0.9))[LAMPS], v(0.175 * side, 0.855, 0.895), 0.031, 1.0, c(AMBER));
        // The pillion's peg on its hanger; a stay down to the silencer.
        body.tube(v(0.09 * side, 0.648, 0.24), v(0.165 * side, 0.5, 0.55), (0.011, 0.011), 6, frame);
        body.tube(v(0.16 * side, 0.5, 0.55), v(0.255 * side, 0.5, 0.55), (0.01, 0.01), 6, c(METAL));
        body.tube(v(0.18 * side, 0.5, 0.55), v(0.25 * side, 0.5, 0.55), (0.016, 0.016), 8, c(RUBBER));
        body.tube(v(0.17 * side, 0.5, 0.555), v(0.2 * side, 0.392, 0.6), (0.008, 0.008), 5, frame);
        body.tube(v(0.135 * side, 0.92, 0.52), v(0.085 * side, 0.915, 0.52), (0.008, 0.008), 5, frame);
    }
    let rail = [v(-0.135, 0.92, 0.5), v(-0.135, 0.935, 0.76), v(-0.1, 0.945, 0.84), v(0.1, 0.945, 0.84), v(0.135, 0.935, 0.76), v(0.135, 0.92, 0.5)];
    pipe(body, &smooth(&rail, 3), 0.011, c(CHROME));
    // The side stand: its leg down from its pivot, its foot flat on the
    // ground as it leans on it, the tang to kick it down by.
    let (pivot, foot) = STAND;
    let leg = (foot - pivot).normalize();
    let flat = Quat::from_rotation_z(-STAND_LEAN);
    let stand = &mut m.part(Role::Stand, pivot)[BODY];
    stand.tube(pivot, foot - leg * 0.012, (0.013, 0.011), 6, frame);
    stand.cuboid(foot + flat * Vec3::Y * 0.006, v(0.024, 0.006, 0.03), flat, frame);
    stand.tube(pivot + leg * 0.04, pivot + leg * 0.04 + v(-0.06, 0.02, 0.03), (0.006, 0.006), 5, frame);
    stand.tube(pivot - Vec3::X * 0.02, pivot + Vec3::X * 0.02, (0.016, 0.016), 8, c(METAL));
}

/// The helicopter's doors either side of the cabin: from just behind the
/// windscreen (their hinges) to the bulkhead, from the floor up into the
/// roof (as far in as `ROOF_RAIL`).
const CABIN_DOOR: (f32, f32) = (-0.62, 0.36);
const CABIN_SILL: f32 = 0.5;
const ROOF_RAIL: f32 = 0.45;

/// The helicopter's canopy: the line its glass comes down to on the doors
/// (their windows' sills), sloping down from the doors' front to its chin
/// (where along, how high), and along the chin round the nose; where the
/// glass over the roof ends behind.
const BELT: f32 = 0.98;
const CHIN: (f32, f32) = (-1.25, 0.58);
const ROOF_GLASS: f32 = -0.36;

/// The helicopter's pod: sections along it, nose first (each where it is
/// along, the height it's widest at, its half width there, and how far it
/// reaches down and up from there), a bubble in front, its belly flat,
/// tapering behind the cabin into the boom; how square it is round below
/// its widest and above. Lined inside this far in.
const POD: [(f32, f32, f32, f32, f32); 15] = [
    (-1.95, 0.71, 0.015, 0.01, 0.01),
    (-1.935, 0.71, 0.16, 0.11, 0.15),
    (-1.9, 0.71, 0.29, 0.18, 0.26),
    (-1.83, 0.72, 0.43, 0.25, 0.4),
    (-1.72, 0.73, 0.55, 0.3, 0.55),
    (-1.55, 0.75, 0.655, 0.355, 0.7),
    (-1.3, 0.775, 0.735, 0.405, 0.835),
    (-0.95, 0.8, 0.785, 0.44, 0.94),
    (-0.5, 0.815, 0.81, 0.455, 0.995),
    (0.0, 0.83, 0.815, 0.46, 1.01),
    (0.4, 0.85, 0.79, 0.45, 0.96),
    (0.75, 0.93, 0.65, 0.4, 0.78),
    (1.05, 1.07, 0.45, 0.31, 0.53),
    (1.3, 1.24, 0.26, 0.24, 0.26),
    (1.5, 1.31, 0.11, 0.13, 0.11),
];
const POD_SQUARE: (f32, f32) = (3.0, 2.2);
const LINING: f32 = 0.025;

/// The cowling over the engine on the pod's back: along it, how high its
/// edges are (where they sink into the pod or the boom) and its top.
const COWL: [(f32, f32, f32); 10] = [
    (-0.34, 1.81, 1.835),
    (-0.26, 1.79, 1.9),
    (-0.14, 1.77, 1.99),
    (0.05, 1.75, 2.05),
    (0.4, 1.72, 2.06),
    (0.75, 1.6, 2.02),
    (1.05, 1.45, 1.92),
    (1.3, 1.32, 1.79),
    (1.5, 1.34, 1.66),
    (1.68, 1.36, 1.5),
];

/// The tail boom: from its root in the pod to its end (its middle, how
/// big round), where it narrows to the tail light.
const BOOM: [(Vec3, f32); 2] = [(Vec3::new(0.0, 1.3, 0.95), 0.205), (Vec3::new(0.0, 1.585, 5.05), 0.085)];

/// The darker paint under its belly: up to this high along the cabin,
/// then rising behind the bulkhead this steeply to the boom's underside.
const BELLY: (f32, f32) = (0.49, 0.711);
const BELLY_TINT: (u8, u8, u8) = (80, 80, 84);

/// The canopy's frame, the skids and the cross tubes they hang from.
const CANOPY_FRAME: (u8, u8, u8) = (30, 30, 33);
const SKID: (u8, u8, u8) = (128, 130, 136);

/// The middle of the helicopter's instrument panel's face (it leans back
/// as [`DIAL_TILT`] says).
const PANEL: Vec3 = Vec3::new(0.0, 0.96, -1.17);

/// The main rotor: how many blades, how far out from the hub their
/// hinges are; how far they droop at rest (rad, from level) and rise
/// (coning) spun up, more as the collective lifts.
const BLADES: usize = 3;
const BLADE_ROOT: f32 = 0.3;
const DROOP: f32 = -0.035;
const CONING: (f32, f32) = (0.03, 0.012);
/// The tail rotor's hub, and the end of the exhaust (in its frame).
const TAIL_HUB: Vec3 = Vec3::new(0.16, 1.8, 5.16);
const HELI_EXHAUST: Vec3 = Vec3::new(0.15, 1.9, 1.34);
/// The searchlight under the nose: its middle, and how far down from
/// ahead it looks (rad).
const SEARCHLIGHT: (Vec3, f32) = (Vec3::new(0.0, 0.27, -1.5), 0.7);

/// A rounded body along z, smooth through its sections (each where it is
/// along, the height it's widest at, its half width there, and how far it
/// reaches down and up from there): round each a superellipse, `square`
/// below its widest and above (2 an ellipse, more for squarer).
struct Pod {
    sections: Vec<(f32, f32, f32, f32, f32)>,
    square: (f32, f32),
}

impl Pod {
    /// Its section at `z`, `inset` in from its skin: the height it's
    /// widest at, its half width, how far it reaches down and up. (Between
    /// its sections, a curve through them that never swells past either.)
    fn at(&self, z: f32, inset: f32) -> (f32, f32, f32, f32) {
        let s = &self.sections;
        let n = s.len();
        let k = s.iter().rposition(|p| p.0 <= z).unwrap_or(0).min(n - 2);
        let (z0, z1) = (s[k].0, s[k + 1].0);
        let t = ((z - z0) / (z1 - z0)).clamp(0.0, 1.0);
        let get = |j: usize, f: usize| [s[j].1, s[j].2, s[j].3, s[j].4][f];
        let secant = |j: usize, f: usize| (get(j + 1, f) - get(j, f)) / (s[j + 1].0 - s[j].0);
        // How steep it is at section `j`: between the stretches either
        // side, level where it turns.
        let slope = |j: usize, f: usize| {
            let (a, b) = (secant(j.saturating_sub(1), f), secant(j.min(n - 2), f));
            let most = 3.0 * a.abs().min(b.abs());
            if a * b <= 0.0 { 0.0 } else { ((a + b) * 0.5).clamp(-most, most) }
        };
        let h = z1 - z0;
        let (t2, t3) = (t * t, t * t * t);
        let value = |f: usize| {
            (2.0 * t3 - 3.0 * t2 + 1.0) * get(k, f) + (t3 - 2.0 * t2 + t) * h * slope(k, f) + (3.0 * t2 - 2.0 * t3) * get(k + 1, f) + (t3 - t2) * h * slope(k + 1, f)
        };
        (value(0), (value(1) - inset).max(0.0), (value(2) - inset).max(0.0), (value(3) - inset).max(0.0))
    }

    /// The point on it at `z`, `t` round its section from its widest on
    /// the right (π/2 its top, -π/2 its foot), `inset` in.
    fn point(&self, z: f32, t: f32, inset: f32) -> Vec3 {
        let (mid, w, down, up) = self.at(z, inset);
        let (s, c) = t.sin_cos();
        let (h, square) = if s >= 0.0 { (up, self.square.1) } else { (down, self.square.0) };
        let e = 2.0 / square;
        Vec3::new(w * c.signum() * c.abs().powf(e), mid + h * s.signum() * s.abs().powf(e), z)
    }

    /// Which way it faces at `z`, `t` round (out).
    fn normal(&self, z: f32, t: f32) -> Vec3 {
        let (dt, dz) = (0.01, 0.01);
        let round = self.point(z, t + dt, 0.0) - self.point(z, t - dt, 0.0);
        let along = self.point(z + dz, t, 0.0) - self.point(z - dz, t, 0.0);
        round.cross(along).normalize_or(Vec3::X)
    }

    /// How far round its section at `z` it's as high as `y`, on the side
    /// `side` (-1 left, 1 right).
    fn round_to_y(&self, z: f32, y: f32, side: f32, inset: f32) -> f32 {
        let (mid, _, down, up) = self.at(z, inset);
        let s = if y >= mid {
            ((y - mid) / up.max(1e-6)).clamp(0.0, 1.0).powf(self.square.1 / 2.0)
        } else {
            -((mid - y) / down.max(1e-6)).clamp(0.0, 1.0).powf(self.square.0 / 2.0)
        };
        if side > 0.0 { s.asin() } else { PI - s.asin() }
    }

    /// How far round its section at `z` it's out as far as `x` (on that
    /// side), over its top (or under its foot, if `low`).
    fn round_to_x(&self, z: f32, x: f32, low: bool, inset: f32) -> f32 {
        let (_, w, ..) = self.at(z, inset);
        let square = if low { self.square.0 } else { self.square.1 };
        let t = (x.abs() / w.max(1e-6)).clamp(0.0, 1.0).powf(square / 2.0).acos();
        let t = if low { -t } else { t };
        if x >= 0.0 { t } else { PI - t }
    }

    /// Whether `p` is inside it (`inset` in from its skin).
    fn inside(&self, p: Vec3, inset: f32) -> bool {
        let s = &self.sections;
        if p.z < s[0].0 || p.z > s[s.len() - 1].0 {
            return false;
        }
        let (mid, w, down, up) = self.at(p.z, inset);
        let (h, square) = if p.y >= mid { (up, self.square.1) } else { (down, self.square.0) };
        (p.x.abs() / w.max(1e-6)).powf(square) + ((p.y - mid).abs() / h.max(1e-6)).powf(square) <= 1.0
    }

    /// Where a line out from `from` (inside it) along `dir` comes out
    /// through its skin, `inset` in.
    fn exit(&self, from: Vec3, dir: Vec3, inset: f32) -> Vec3 {
        let (mut lo, mut hi) = (0.0, 4.0);
        for _ in 0..40 {
            let t = (lo + hi) * 0.5;
            if self.inside(from + dir * t, inset) { lo = t } else { hi = t }
        }
        from + dir * lo
    }

    /// Which way it faces (out) where a line out from `from` along `dir`
    /// comes out through it.
    fn exit_normal(&self, from: Vec3, dir: Vec3) -> Vec3 {
        let p = self.exit(from, dir, 0.0);
        let (u, v) = (dir.any_orthonormal_vector(), dir.cross(dir.any_orthonormal_vector()));
        let at = |d: Vec3| self.exit(from + d * 0.01, dir, 0.0);
        let n = (at(u) - at(-u)).cross(at(v) - at(-v)).normalize_or(dir);
        if n.dot(p - from) < 0.0 { -n } else { n }
    }

    /// Its skin, `inset` in, in rings along it a step or so apart, `sides`
    /// round; its ends closed. Only over its top (from its widest on one
    /// side to the other's), if `arch`: open below.
    fn shape(&self, inset: f32, sides: usize, arch: bool, color: Color) -> Shape {
        let s = &self.sections;
        let mut zs = vec![s[0].0];
        for pair in s.windows(2) {
            let n = ((pair[1].0 - pair[0].0) / 0.08).ceil().max(1.0) as usize;
            zs.extend((1..=n).map(|k| pair[0].0 + (pair[1].0 - pair[0].0) * k as f32 / n as f32));
        }
        let (round, count) = if arch { (PI, sides + 1) } else { (TAU, sides) };
        let rings: Vec<Vec<Vec3>> = zs.iter().map(|&z| (0..count).map(|k| self.point(z, round * k as f32 / sides as f32, inset)).collect()).collect();
        let middle = |k: usize| Vec3::new(0.0, self.at(zs[k], inset).0, zs[k]);
        let mut out = Shape::default();
        for k in 0..rings.len() - 1 {
            let inside = (middle(k) + middle(k + 1)) * 0.5;
            for j in 0..sides {
                let i = (j + 1) % count;
                out.quad([rings[k][j], rings[k][i], rings[k + 1][i], rings[k + 1][j]], inside, color);
            }
        }
        for (k, toward) in [(0, 1), (rings.len() - 1, rings.len() - 2)] {
            let inside = middle(k).lerp(middle(toward), 0.1);
            for j in 0..sides {
                out.tri(middle(k), rings[k][j], rings[k][(j + 1) % count], inside, color);
            }
        }
        out
    }
}

/// The helicopter's pod.
fn pod() -> Pod {
    Pod { sections: POD.to_vec(), square: POD_SQUARE }
}

/// The boom's middle and how big round it is at `z`.
fn boom_at(z: f32) -> (Vec3, f32) {
    let [(a, ra), (b, rb)] = BOOM;
    let t = (z - a.z) / (b.z - a.z);
    (a.lerp(b, t), ra + (rb - ra) * t)
}

/// The helicopter's cowling: an arch over the pod's back, its edges just
/// inside the pod's skin (or the boom's) where they meet it.
fn cowl(pod: &Pod) -> Pod {
    let sections = COWL
        .iter()
        .map(|&(z, edge, top)| {
            let on_pod = if z <= POD[POD.len() - 1].0 { pod.point(z, pod.round_to_y(z, edge, 1.0, 0.0), 0.0).x } else { 0.0 };
            let (middle, r) = boom_at(z);
            let on_boom = (r * r - (edge - middle.y).powi(2)).max(0.0).sqrt() * (PI / 14.0).cos();
            (z, edge, on_pod.max(on_boom) - 0.006, 0.0, top - edge)
        })
        .collect();
    Pod { sections, square: (2.0, 2.6) }
}

/// The two sides of the plane through `at` facing `n`: behind it, and
/// before it.
fn split(shape: Shape, at: Vec3, n: Vec3) -> (Shape, Shape) {
    (shape.clone().clip(at, n), shape.clip(at, -n))
}

/// The helicopter's belt line, ahead of the doors: which way the plane of
/// it faces (up and forward).
fn belt_normal() -> Vec3 {
    Vec3::new(0.0, CABIN_DOOR.0 - CHIN.0, -(BELT - CHIN.1)).normalize()
}

/// How high the helicopter's belt line is at `z` ahead of the doors (along
/// its chin, ahead of where that starts).
fn belt_at(z: f32) -> f32 {
    CHIN.1 + (z - CHIN.0).max(0.0) * (BELT - CHIN.1) / (CABIN_DOOR.0 - CHIN.0)
}

/// What of `shape` is on the helicopter's door on `side`: out beyond
/// `x`, between the door's front and back, above its sill; and the rest.
fn door_cut(shape: &Shape, side: f32, x: f32) -> (Shape, Shape) {
    let out = Vec3::X * side;
    let door = shape
        .clone()
        .clip(out * x, -out)
        .clip(Vec3::Z * CABIN_DOOR.0, Vec3::NEG_Z)
        .clip(Vec3::Z * CABIN_DOOR.1, Vec3::Z)
        .clip(Vec3::Y * CABIN_SILL, Vec3::NEG_Y);
    // What's left: inside x, or outside it but before, behind or under the
    // door.
    let beyond = shape.clone().clip(out * x, -out);
    let mut rest = shape.clone().clip(out * x, out);
    rest.append(beyond.clone().clip(Vec3::Z * CABIN_DOOR.0, Vec3::Z));
    rest.append(beyond.clone().clip(Vec3::Z * CABIN_DOOR.1, Vec3::NEG_Z));
    rest.append(beyond.clip(Vec3::Z * CABIN_DOOR.0, Vec3::NEG_Z).clip(Vec3::Z * CABIN_DOOR.1, Vec3::Z).clip(Vec3::Y * CABIN_SILL, Vec3::Y));
    (door, rest)
}

/// What of the helicopter's pod (as it's left once its doors are cut from
/// it) is glass, and the rest: ahead of the doors, down to the belt line
/// and along the chin; over the cabin between the doors' tops, back to
/// where the roof's glass ends.
fn canopy(shape: Shape) -> (Shape, Shape) {
    let (front, back) = split(shape, Vec3::Z * CABIN_DOOR.0, Vec3::Z);
    let (low, upper) = split(front, Vec3::new(0.0, CHIN.1, CHIN.0), belt_normal());
    let (chin, mut glass) = split(upper, Vec3::Y * CHIN.1, Vec3::Y);
    let (roof, mut rest) = split(back, Vec3::Z * ROOF_GLASS, Vec3::Z);
    let (under, over) = split(roof, Vec3::Y * 1.2, Vec3::Y);
    glass.append(over);
    for piece in [low, chin, under] {
        rest.append(piece);
    }
    (glass, rest)
}

/// The helicopter's paint, darker under its belly line.
fn two_tone(shape: Shape) -> Shape {
    let (low, high) = split(shape, Vec3::Y * BELLY.0, Vec3::Y);
    let (under, mut out) = split(high, Vec3::new(0.0, BELLY.0, BULKHEAD), Vec3::new(0.0, 1.0, -BELLY.1).normalize());
    out.append(low.coloured(c(BELLY_TINT)));
    out.append(under.coloured(c(BELLY_TINT)));
    out
}

/// A rod along `points` (a smooth enough line of them), `r` round, `sides`
/// sided, its ends closed.
fn sweep(s: &mut Shape, points: &[Vec3], r: f32, sides: usize, color: Color) {
    let n = points.len();
    if n < 2 {
        return;
    }
    let along = |k: usize| (points[(k + 1).min(n - 1)] - points[k.saturating_sub(1)]).normalize_or(Vec3::Z);
    // Round each point, square to the line there, turning no more than it
    // does from one to the next.
    let mut across = along(0).any_orthonormal_vector();
    let mut rings = Vec::with_capacity(n);
    for (k, &p) in points.iter().enumerate() {
        let t = along(k);
        if k > 0 {
            across = Quat::from_rotation_arc(along(k - 1), t) * across;
        }
        across = (across - t * across.dot(t)).normalize_or(t.any_orthonormal_vector());
        let other = t.cross(across);
        let round = |j: usize| (TAU * j as f32 / sides as f32).sin_cos();
        rings.push((0..sides).map(|j| p + (across * round(j).1 + other * round(j).0) * r).collect::<Vec<_>>());
    }
    for k in 0..n - 1 {
        let inside = (points[k] + points[k + 1]) * 0.5;
        for j in 0..sides {
            let i = (j + 1) % sides;
            s.quad([rings[k][j], rings[k][i], rings[k + 1][i], rings[k + 1][j]], inside, color);
        }
    }
    for (k, toward) in [(0, 1), (n - 1, n - 2)] {
        let inside = points[k].lerp(points[toward], 0.1);
        for j in 1..sides - 1 {
            s.tri(rings[k][0], rings[k][j], rings[k][j + 1], inside, color);
        }
    }
}

/// From `a` to `b` in `n` steps (both ends).
fn steps(a: f32, b: f32, n: usize) -> impl Iterator<Item = f32> {
    (0..=n).map(move |k| a + (b - a) * k as f32 / n as f32)
}

/// How far in from the pod's skin its canopy's and doors' frames run
/// (between it and its lining), and how thick they are.
const FRAME_IN: f32 = 0.012;
const FRAME_R: (f32, f32) = (0.022, 0.02);

/// Round the pod at `z` on the side `side`, from as high as `y` up to as
/// far in as `x` over its top: a doorway's edge.
fn edge_up(pod: &Pod, z: f32, y: f32, x: f32, side: f32) -> Vec<Vec3> {
    let (t0, t1) = (pod.round_to_y(z, y, side, FRAME_IN), pod.round_to_x(z, x * side, false, FRAME_IN));
    steps(t0, t1, 18).map(|t| pod.point(z, t, FRAME_IN)).collect()
}

/// Along the pod from `z0` to `z1` on the side `side`, as high as `y`.
fn edge_along_y(pod: &Pod, (z0, z1): (f32, f32), y: f32, side: f32) -> Vec<Vec3> {
    steps(z0, z1, 16).map(|z| pod.point(z, pod.round_to_y(z, y, side, FRAME_IN), FRAME_IN)).collect()
}

/// Along the pod from `z0` to `z1` over its top, as far out as `x`.
fn edge_along_x(pod: &Pod, (z0, z1): (f32, f32), x: f32) -> Vec<Vec3> {
    steps(z0, z1, 16).map(|z| pod.point(z, pod.round_to_x(z, x, false, FRAME_IN), FRAME_IN)).collect()
}

/// The canopy's frame (the pod's own, round its glass and its doorways):
/// the post down the middle of the windscreen from the roof's glass over
/// the nose to the chin; the line along the chin and up to the doors;
/// each doorway's edge (its front the windscreen's pillar), the rail over
/// it and its sill; the bow across the roof where its glass ends.
fn canopy_frame(s: &mut Shape, pod: &Pod) {
    let frame = c(CANOPY_FRAME);
    let r = FRAME_R.0;
    // Where the chin line meets the middle, under the nose.
    let (mut lo, mut hi) = (POD[0].0, CHIN.0);
    for _ in 0..30 {
        let z = (lo + hi) * 0.5;
        let (mid, _, down, _) = pod.at(z, FRAME_IN);
        if mid - down > CHIN.1 { lo = z } else { hi = z }
    }
    let nose = hi;
    // (Closer together towards the nose, where it rounds over fastest.)
    let mut post: Vec<Vec3> = steps(0.0, 1.0, 40).map(|u| pod.point(ROOF_GLASS + (POD[0].0 - ROOF_GLASS) * (1.0 - (1.0 - u).powi(3)), PI / 2.0, FRAME_IN)).collect();
    post.extend(steps(0.0, 1.0, 6).skip(1).map(|u| pod.point(POD[0].0 + (nose - POD[0].0) * u, -PI / 2.0, FRAME_IN)));
    post.dedup_by(|a, b| a.distance(*b) < 1e-3);
    sweep(s, &post, r, 6, frame);
    let door = (CABIN_DOOR.0 - 0.023, CABIN_DOOR.1 + 0.023);
    let mut chin: Vec<Vec3> = steps(door.0, CHIN.0, 12).map(|z| pod.point(z, pod.round_to_y(z, belt_at(z), 1.0, FRAME_IN), FRAME_IN)).collect();
    chin.extend(steps(0.0, 1.0, 14).skip(1).map(|u| {
        let z = CHIN.0 + (nose - CHIN.0) * (1.0 - (1.0 - u).powi(2));
        pod.point(z, pod.round_to_y(z, CHIN.1, 1.0, FRAME_IN), FRAME_IN)
    }));
    let mut round: Vec<Vec3> = chin.iter().rev().map(|p| Vec3::new(-p.x, p.y, p.z)).collect();
    round.extend(chin.iter().skip(1));
    round.dedup_by(|a, b| a.distance(*b) < 1e-3);
    sweep(s, &round, r, 6, frame);
    for side in [-1.0f32, 1.0] {
        let x = ROOF_RAIL - 0.022;
        for z in [door.0, door.1] {
            sweep(s, &edge_up(pod, z, CABIN_SILL - 0.015, x, side), r, 6, frame);
        }
        sweep(s, &edge_along_y(pod, door, CABIN_SILL - 0.015, side), r, 6, frame);
        sweep(s, &edge_along_x(pod, door, x * side), r, 6, frame);
        // The door's hinges, on the pillar.
        for y in [0.62f32, 0.92] {
            s.tube(Vec3::new(0.8 * side, y - 0.03, CABIN_DOOR.0), Vec3::new(0.8 * side, y + 0.03, CABIN_DOOR.0), (0.014, 0.014), 8, c(METAL));
        }
    }
    let x = ROOF_RAIL - 0.022;
    let (t0, t1) = (pod.round_to_x(ROOF_GLASS, x, false, FRAME_IN), pod.round_to_x(ROOF_GLASS, -x, false, FRAME_IN));
    sweep(s, &steps(t0, t1, 12).map(|t| pod.point(ROOF_GLASS, t, FRAME_IN)).collect::<Vec<_>>(), r, 6, frame);
}

/// The frame round the helicopter's door on `side` (as it is shut): its
/// edges, and its window's sill; its handle outside.
fn door_frame(s: &mut Shape, pod: &Pod, side: f32) {
    let frame = c(CANOPY_FRAME);
    let r = FRAME_R.1;
    let door = (CABIN_DOOR.0 + 0.023, CABIN_DOOR.1 - 0.023);
    let x = ROOF_RAIL + 0.022;
    for z in [door.0, door.1] {
        sweep(s, &edge_up(pod, z, CABIN_SILL + 0.015, x, side), r, 6, frame);
    }
    sweep(s, &edge_along_y(pod, door, CABIN_SILL + 0.015, side), r, 6, frame);
    sweep(s, &edge_along_y(pod, door, BELT, side), r, 6, frame);
    sweep(s, &edge_along_x(pod, door, x * side), r, 6, frame);
    // The handle: a bar on two stand-offs, under the window towards the back.
    let (z, y) = (CABIN_DOOR.1 - 0.17, BELT - 0.07);
    let t = pod.round_to_y(z, y, side, 0.0);
    let (at, out) = (pod.point(z, t, 0.0), pod.normal(z, t));
    for dz in [-0.05f32, 0.05] {
        s.tube(at + Vec3::Z * dz - out * 0.005, at + Vec3::Z * dz + out * 0.025, (0.007, 0.007), 6, c(METAL));
    }
    s.tube(at + out * 0.03 - Vec3::Z * 0.065, at + out * 0.03 + Vec3::Z * 0.065, (0.011, 0.011), 8, c(METAL));
}

/// A plate lying flat from `y0` up to `y1`: along z through `zs`, as wide
/// either side as `half` says at each.
fn deck(s: &mut Shape, zs: &[f32], half: impl Fn(f32) -> f32, (y0, y1): (f32, f32), color: Color) {
    let at = |z: f32, side: f32, y: f32| Vec3::new(half(z) * side, y, z);
    let mid = (y0 + y1) * 0.5;
    for pair in zs.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let inside = Vec3::new(0.0, mid, (a + b) * 0.5);
        for y in [y0, y1] {
            s.quad([at(a, -1.0, y), at(a, 1.0, y), at(b, 1.0, y), at(b, -1.0, y)], inside, color);
        }
        for side in [-1.0f32, 1.0] {
            s.quad([at(a, side, y0), at(b, side, y0), at(b, side, y1), at(a, side, y1)], inside, color);
        }
    }
    for (z, toward) in [(zs[0], zs[1]), (zs[zs.len() - 1], zs[zs.len() - 2])] {
        s.quad([at(z, -1.0, y0), at(z, 1.0, y0), at(z, 1.0, y1), at(z, -1.0, y1)], Vec3::new(0.0, mid, toward), color);
    }
}

/// A lamp's lens, `r` round, bulging out from `at` along `out`.
fn dome(s: &mut Shape, at: Vec3, r: f32, out: Vec3, color: Color) {
    let mut lens = Shape::default();
    lathe(&mut lens, Vec3::ZERO, &[(-0.002, r), (r * 0.4, r * 0.8), (r * 0.7, 0.0)], 12, |_| color);
    s.append(lens.turned(Quat::from_rotation_arc(Vec3::X, out)).moved(at));
}

/// The helicopter: a light two-seater. Its pod a bubble of glass in front
/// (down to its chin, over the roof, a post down its middle), its doors
/// glazed above their sills, its paint darker under the belly line; an
/// arched cowling over the engine on its back, the mast out of it; the
/// boom tapering back to the fins, a stabiliser across it, the tail
/// rotor on the right of the fin; skids on arched cross tubes. Its
/// doors, cyclic, collective and pedals are parts of their own; its
/// rotors are made apart ([`rotors`]).
fn helicopter() -> Vec<Part> {
    let mut m = Model::default();
    let [mut body, mut paint, glass, lamps] = [(); 4].map(|_| Shape::default());
    let v = Vec3::new;
    let w = Color::WHITE;
    let pod = pod();
    // The pod, lined inside (back to the bulkhead) where it isn't glass;
    // a door each side, hinged at its front, glazed above its sill.
    let mut skin = pod.shape(0.0, 40, false, w);
    let mut lining = pod.shape(LINING, 40, false, c(TRIM)).inside_out().clip(Vec3::Z * (BULKHEAD + 0.02), Vec3::Z);
    for side in [-1.0f32, 1.0] {
        let door = m.part(Role::Door(side), v(0.8 * side, 0.9, CABIN_DOOR.0));
        let (cut, rest) = door_cut(&skin, side, ROOF_RAIL);
        skin = rest;
        let (low, high) = split(cut, Vec3::Y * BELT, Vec3::Y);
        door[PAINT].append(two_tone(low));
        door[GLASS].append(high);
        let (cut, rest) = door_cut(&lining, side, ROOF_RAIL);
        lining = rest;
        door[BODY].append(cut.clip(Vec3::Y * BELT, Vec3::Y));
        door_frame(&mut door[BODY], &pod, side);
        door_inside(&mut door[BODY], side, 0.73 * side, (0.6, 0.9), (CABIN_DOOR.0 + 0.12, CABIN_DOOR.1 - 0.08), false);
    }
    let (screen, rest) = canopy(skin);
    m.part(Role::Pane, v(0.0, 1.3, -1.2))[GLASS].append(screen);
    paint.append(two_tone(rest));
    body.append(canopy(lining).1);
    canopy_frame(&mut body, &pod);
    heli_cabin(&mut m, &mut body, &pod);
    heli_top(&mut m, &mut body, &mut paint, &pod);
    heli_tail(&mut m, &mut body, &mut paint);
    heli_under(&mut m, &mut body, &pod);
    m.shell([body, paint, glass, lamps], (-0.95, 0.45));
    m.done()
}

/// The helicopter's cabin: the floor, mats in front of the seats; the
/// instrument panel on its pedestal between them, under a glare shield (the
/// dials, the map's screen, the radios under it, tell-tales, switches,
/// breakers and a clock); the seats, a harness on each; the cyclic between
/// the pilot's knees, the collective by their side, the pedals on a bar;
/// the bulkhead behind, a bag and an extinguisher stowed before it.
fn heli_cabin(m: &mut Model, body: &mut Shape, pod: &Pod) {
    let v = Vec3::new;
    let s = &HELICOPTER;
    let floor = s.floor;
    let zs: Vec<f32> = steps(-1.62, BULKHEAD, 20).collect();
    let inset = LINING + 0.012;
    deck(body, &zs, |z| pod.point(z, pod.round_to_y(z, floor, 1.0, inset), inset).x, (floor - 0.03, floor), c(DARK));
    for x in [-0.25f32, 0.25] {
        slab(body, (x - 0.13, x + 0.13), (floor, floor + 0.006), (-1.14, -0.72), c((30, 30, 32)));
    }
    // The panel, leaning back, on its pedestal; the glare shield over it.
    let face = dial_face(Kind::Helicopter);
    let at = |x: f32, y: f32, out: f32| PANEL + face * v(x, y, out);
    body.cuboid(at(0.0, 0.0, -0.025), v(0.42, 0.17, 0.025), face, c(DARK));
    body.cuboid(at(0.0, 0.18, 0.012), v(0.43, 0.01, 0.05), face * Quat::from_rotation_x(0.12), c((44, 44, 48)));
    slab(body, (-0.085, 0.085), (floor - 0.02, 0.82), (-1.28, -1.1), c(DARK));
    let (dash, mut dials) = (at(0.0, 0.0, 0.0), Shape::default());
    for &(centre, r, _) in DIALS[Kind::Helicopter as usize] {
        gauge(body, &mut dials, centre, r, c(DIAL_WARM), face);
    }
    // The map's screen in its bezel: land, a lake, the track, the aircraft.
    body.cuboid(at(0.0, 0.05, 0.006), v(0.085, 0.062, 0.006), face, c((20, 20, 22)));
    let flat = |s: &mut Shape, corners: &[(f32, f32)], out: f32, color: Color| {
        let pts: Vec<Vec3> = corners.iter().map(|&(x, y)| at(x, y, out)).collect();
        for k in 1..pts.len() - 1 {
            s.tri(pts[0], pts[k], pts[k + 1], at(0.0, 0.05, out - 0.01), color);
        }
    };
    flat(&mut dials, &[(-0.07, 0.0), (0.07, 0.0), (0.07, 0.1), (-0.07, 0.1)], 0.0155, srgb(52, 104, 70));
    flat(&mut dials, &[(-0.065, 0.06), (-0.035, 0.05), (-0.01, 0.065), (-0.015, 0.09), (-0.05, 0.095), (-0.066, 0.08)], 0.0185, srgb(60, 110, 190));
    flat(&mut dials, &[(-0.004, 0.0), (0.004, 0.0), (0.05, 0.1), (0.042, 0.1)], 0.0185, srgb(220, 60, 200));
    flat(&mut dials, &[(0.019, 0.034), (0.033, 0.034), (0.026, 0.056)], 0.0215, Color::WHITE);
    // The radios in the pedestal, their windows lit with the panel.
    for y in [0.75f32, 0.67] {
        slab(body, (-0.075, 0.075), (y - 0.032, y + 0.032), (-1.1, -1.094), c((48, 48, 52)));
        slab(&mut dials, (-0.04, 0.03), (y + 0.004, y + 0.02), (-1.094, -1.091), c(AMBER));
        for x in [-0.055f32, 0.05] {
            body.tube(v(x, y - 0.012, -1.094), v(x, y - 0.012, -1.078), (0.009, 0.009), 8, c(METAL));
        }
    }
    m.part(Role::Lamp(Lamp::Dash), dash)[LAMPS].append(dials);
    // The tell-tales: the lights on, the engine's had a beating.
    for (lamp, x, color) in [(Lamp::Tail, 0.12, srgb(70, 230, 110)), (Lamp::Warning, 0.16, c(AMBER))] {
        m.part(Role::Lamp(lamp), at(x, 0.13, 0.0))[LAMPS].cuboid(at(x, 0.13, 0.004), v(0.011, 0.011, 0.004), face, color);
    }
    // Switches; breakers in rows; the clock, its hands at ten to two.
    for k in 0..6 {
        let x = 0.14 + 0.04 * k as f32;
        body.cuboid(at(x, -0.02, 0.004), v(0.009, 0.013, 0.004), face, c(METAL));
        body.tube(at(x, -0.02, 0.008), at(x, -0.01, 0.026), (0.003, 0.003), 4, c(METAL));
        for y in [-0.085f32, -0.12] {
            body.tube(at(x, y, 0.0), at(x, y, 0.009), (0.007, 0.007), 6, c((14, 14, 15)));
        }
    }
    body.tube(at(0.3, 0.08, 0.0), at(0.3, 0.08, 0.01), (0.04, 0.04), 12, c(DARK));
    body.tube(at(0.3, 0.08, 0.01), at(0.3, 0.08, 0.013), (0.033, 0.033), 12, srgb(226, 222, 206));
    for (a, long) in [(-1.05f32, 0.02), (1.05, 0.028)] {
        let tip = at(0.3 + a.sin() * long, 0.08 + a.cos() * long, 0.016);
        body.tube(at(0.3, 0.08, 0.016), tip, (0.0018, 0.0018), 4, c((14, 14, 15)));
    }
    // The seats: a box under each, the cushion, the back leaning as whoever's
    // in it does; a harness on each, its buckle on the cushion.
    let cushion = [(-0.7, 0.645, 0.17, 0.035), (-0.67, 0.655, 0.2, 0.05), (-0.4, 0.66, 0.2, 0.055), (-0.17, 0.655, 0.2, 0.05), (-0.13, 0.64, 0.18, 0.035)];
    let back = [(0.0, 0.0, 0.18, 0.03), (0.04, 0.0, 0.2, 0.045), (0.56, 0.0, 0.2, 0.045), (0.63, 0.0, 0.17, 0.03)];
    let lean = Quat::from_rotation_x(0.1) * Quat::from_rotation_x(-PI / 2.0);
    for x in [-0.25f32, 0.25] {
        slab(body, (x - 0.2, x + 0.2), (floor - 0.01, 0.62), (-0.68, -0.12), c(TRIM));
        body.append(loft(&cushion, 3.5, 16, c(SEAT)).moved(Vec3::X * x));
        let mut rest = loft(&back, 3.5, 16, c(SEAT));
        for strap in [-0.07f32, 0.07] {
            rest.cuboid(v(strap, 0.049, 0.32), v(0.022, 0.003, 0.28), Quat::IDENTITY, c((32, 32, 36)));
        }
        body.append(rest.turned(lean).moved(v(x, 0.66, -0.1)));
        body.cuboid(v(x, 0.715, -0.4), v(0.035, 0.006, 0.025), Quat::IDENTITY, c(METAL));
    }
    // The cyclic: a boot over its foot, the stick, the grip with its
    // trigger and button.
    let (foot, grip) = s.stick;
    let up = (grip - foot).normalize();
    let cyclic = &mut m.part(Role::Cyclic, foot)[BODY];
    cyclic.tube(foot - up * 0.02, foot + up * 0.12, (0.055, 0.02), 8, c((24, 24, 26)));
    cyclic.tube(foot + up * 0.1, grip - up * 0.06, (0.012, 0.012), 6, c(DARK));
    cyclic.tube(grip - up * 0.07, grip + up * 0.045, (0.019, 0.017), 8, c((24, 24, 26)));
    cyclic.ball(grip + up * 0.05, Vec3::splat(0.008), 1, srgb(190, 30, 30));
    cyclic.cuboid(grip + up * 0.01 + Vec3::NEG_Z * 0.022, v(0.006, 0.012, 0.008), Quat::IDENTITY, c(DARK));
    // The collective: hinged by the seat, its throttle a twist grip, the
    // switch box on its end.
    let (hinge, hand) = (s.lever, s.grips[0]);
    let along = (hand - hinge).normalize();
    let turn = Quat::from_rotation_arc(Vec3::Z, along);
    slab(body, (hinge.x - 0.035, hinge.x + 0.035), (floor - 0.01, hinge.y + 0.02), (hinge.z - 0.06, hinge.z + 0.04), c(DARK));
    let collective = &mut m.part(Role::Collective, hinge)[BODY];
    collective.tube(hinge - Vec3::X * 0.04, hinge + Vec3::X * 0.04, (0.012, 0.012), 6, c(METAL));
    collective.tube(hinge, hand - along * 0.06, (0.015, 0.015), 6, c(DARK));
    collective.tube(hand - along * 0.065, hand + along * 0.05, (0.022, 0.022), 8, c((24, 24, 26)));
    collective.cuboid(hand + along * 0.085, v(0.024, 0.026, 0.036), turn, c(DARK));
    collective.ball(hand + along * 0.085 + turn * v(0.0, 0.028, 0.0), Vec3::splat(0.007), 1, srgb(190, 30, 30));
    // The pedals, on a bar between brackets off the floor.
    pedals(m, s);
    let bar = s.pedal_hinge(0).y;
    let (x0, x1) = (s.pedal(0).x - 0.07, s.pedal(1).x + 0.07);
    let z = s.pedal_hinge(0).z - 0.012;
    body.tube(v(x0, bar, z), v(x1, bar, z), (0.012, 0.012), 6, c(DARK));
    for x in [x0, x1] {
        slab(body, (x - 0.012, x + 0.012), (floor - 0.015, bar + 0.01), (z - 0.03, z + 0.02), c(DARK));
    }
    // The bulkhead (where the lining ends behind), and before it a bag
    // and an extinguisher in its bracket.
    let middle = v(0.0, pod.at(BULKHEAD, LINING).0, BULKHEAD);
    let ring: Vec<Vec3> = steps(0.0, TAU, 40).map(|t| pod.point(BULKHEAD, t, LINING)).collect();
    for pair in ring.windows(2) {
        body.tri(middle, pair[0], pair[1], middle + Vec3::Z, c(TRIM));
    }
    let bag = [(0.0, 0.0, 0.16, 0.09), (0.05, 0.0, 0.2, 0.12), (0.3, 0.0, 0.2, 0.12), (0.35, 0.0, 0.16, 0.09)];
    body.append(loft(&bag, 2.4, 12, srgb(70, 80, 56)).turned(Quat::from_rotation_y(PI / 2.0)).moved(v(0.08, floor + 0.11, 0.18)));
    body.tube(v(0.0, floor + 0.235, 0.18), v(0.24, floor + 0.235, 0.18), (0.008, 0.008), 5, c(DARK));
    body.tube(v(-0.5, floor + 0.01, 0.3), v(-0.5, floor + 0.36, 0.3), (0.05, 0.05), 10, srgb(190, 30, 28));
    body.tube(v(-0.5, floor + 0.36, 0.3), v(-0.5, floor + 0.42, 0.3), (0.03, 0.022), 8, c(DARK));
    body.tube(v(-0.5, floor + 0.405, 0.3), v(-0.5, floor + 0.39, 0.24), (0.008, 0.008), 5, c(DARK));
    for y in [0.12f32, 0.28] {
        slab(body, (-0.556, -0.444), (floor + y, floor + y + 0.025), (0.245, 0.355), c(METAL));
    }
}

/// On the helicopter's back: the cowling (intakes either side, the exhaust
/// out behind, the beacon and an aerial on top); the mast up out of its
/// fairing, the swashplate's still half round it; the fuel's filler.
fn heli_top(m: &mut Model, body: &mut Shape, paint: &mut Shape, pod: &Pod) {
    let v = Vec3::new;
    let cowl = cowl(pod);
    paint.append(cowl.shape(0.0, 24, true, Color::WHITE));
    for side in [-1.0f32, 1.0] {
        // (A plane leaning in as the cowling's side does there.)
        let (z0, z1, y0, y1) = (0.1, 0.42, 1.8, 1.93);
        let x = |y: f32| cowl.point(0.26, cowl.round_to_y(0.26, y, 1.0, 0.0), 0.0).x + 0.004;
        let corners = [v(x(y0) * side, y0, z0), v(x(y0) * side, y0, z1), v(x(y1) * side, y1, z1), v(x(y1) * side, y1, z0)];
        prism(body, &corners, Vec3::X * (-0.014 * side), c((20, 20, 22)));
        for k in 0..4 {
            let y = y0 + (y1 - y0) * (k as f32 + 0.5) / 4.0;
            let p = v(x(y) * side + 0.004 * side, y, (z0 + z1) * 0.5);
            body.cuboid(p, v(0.004, 0.006, (z1 - z0) * 0.5 - 0.01), Quat::from_rotation_z(0.3 * side), c(METAL));
        }
    }
    let soot = c((52, 50, 48));
    body.tube(v(0.1, 1.8, 0.98), HELI_EXHAUST - Vec3::Z * 0.04, (0.06, 0.062), 12, soot);
    body.tube(HELI_EXHAUST - Vec3::Z * 0.045, HELI_EXHAUST, (0.07, 0.07), 12, soot);
    body.tube(HELI_EXHAUST - Vec3::Z * 0.003, HELI_EXHAUST + Vec3::Z * 0.004, (0.056, 0.056), 12, c((14, 13, 12)));
    // The mast's fairing, the mast, the swashplate's still half.
    let mut fairing = Shape::default();
    lathe(&mut fairing, Vec3::ZERO, &[(0.0, 0.0), (0.0, 0.15), (0.06, 0.12), (0.12, 0.075), (0.125, 0.0)], 16, |_| Color::WHITE);
    paint.append(fairing.turned(Quat::from_rotation_z(PI / 2.0)).moved(v(HUB.x, 1.97, HUB.z)));
    body.tube(v(HUB.x, 2.05, HUB.z), v(HUB.x, HUB.y - 0.03, HUB.z), (0.042, 0.042), 10, c(METAL));
    let mut plate = Shape::default();
    lathe(&mut plate, Vec3::ZERO, &[(2.15, 0.05), (2.15, 0.1), (2.175, 0.1), (2.175, 0.05), (2.15, 0.05)], 14, |_| c(ALLOY));
    body.append(plate.turned(Quat::from_rotation_z(PI / 2.0)).moved(v(HUB.x, 0.0, HUB.z)));
    // The beacon on the cowling, an aerial behind it.
    let top = |z: f32| cowl.point(z, PI / 2.0, 0.0).y;
    let beacon = v(0.0, top(0.75) + 0.01, 0.75);
    body.tube(beacon - Vec3::Y * 0.03, beacon, (0.03, 0.034), 10, c(DARK));
    dome(&mut m.part(Role::Lamp(Lamp::Beacon), beacon)[LAMPS], beacon, 0.032, Vec3::Y, srgb(240, 40, 30));
    let foot = top(1.15);
    prism(body, &[v(-0.004, foot - 0.02, 1.08), v(-0.004, foot - 0.02, 1.2), v(-0.004, foot + 0.12, 1.25), v(-0.004, foot + 0.12, 1.21)], Vec3::X * 0.008, c(DARK));
    // The filler, behind the left door.
    let t = pod.round_to_y(0.58, 1.12, -1.0, 0.0);
    let (at, out) = (pod.point(0.58, t, 0.0), pod.normal(0.58, t));
    body.tube(at - out * 0.01, at + out * 0.008, (0.045, 0.045), 12, c(METAL));
    body.tube(at + out * 0.006, at + out * 0.014, (0.02, 0.02), 6, c(DARK));
}

/// The helicopter's tail: the boom, narrowing to a cone with the tail light
/// on its end; the stabiliser across it, an end plate on each tip with a
/// light on it (red on the left, green on the right); the fin over its
/// end and the one under it, the stinger off that guarding the tail
/// rotor; the tail rotor's gearbox on the right of the fin.
fn heli_tail(m: &mut Model, body: &mut Shape, paint: &mut Shape) {
    let v = Vec3::new;
    let w = Color::WHITE;
    let [(root, r0), (end, r1)] = BOOM;
    paint.tube(root, end, (r0, r1), 14, w);
    let tip = v(0.0, 1.6, 5.45);
    paint.tube(end, tip, (r1, 0.03), 14, w);
    lens(&mut m.part(Role::Lamp(Lamp::Tail), tip)[LAMPS], tip, 0.032, 1.0, Color::WHITE);
    let (y0, y1) = (1.512, 1.54);
    prism(paint, &[v(-0.62, y1, 4.16), v(0.0, y1, 4.06), v(0.62, y1, 4.16), v(0.62, y1, 4.36), v(-0.62, y1, 4.36)], Vec3::Y * (y0 - y1), w);
    for (side, color) in [(-1.0f32, srgb(230, 30, 30)), (1.0, srgb(40, 220, 60))] {
        let x = 0.62 * side;
        prism(paint, &[v(x, 1.42, 4.12), v(x, 1.42, 4.4), v(x, 1.72, 4.43), v(x, 1.72, 4.22)], Vec3::X * (0.02 * side), w);
        let light = v(0.64 * side, 1.62, 4.3);
        dome(&mut m.part(Role::Lamp(Lamp::Tail), light)[LAMPS], light, 0.032, Vec3::X * side, color);
    }
    prism(paint, &[v(-0.016, 1.58, 4.66), v(-0.016, 2.3, 5.16), v(-0.016, 2.3, 5.4), v(-0.016, 1.58, 5.36)], Vec3::X * 0.032, w);
    prism(paint, &[v(-0.013, 1.62, 4.98), v(-0.013, 1.62, 5.36), v(-0.013, 1.16, 5.38), v(-0.013, 1.16, 5.26)], Vec3::X * 0.026, w);
    body.tube(v(0.0, 1.2, 5.3), v(0.0, 1.06, 5.6), (0.016, 0.014), 6, c(SKID));
    body.ball(v(0.0, 1.06, 5.6), Vec3::splat(0.02), 1, c(SKID));
    body.cuboid(v(0.044, TAIL_HUB.y, TAIL_HUB.z), v(0.03, 0.055, 0.075), Quat::IDENTITY, c(ALLOY));
    body.tube(v(0.07, TAIL_HUB.y, TAIL_HUB.z), v(TAIL_HUB.x - 0.015, TAIL_HUB.y, TAIL_HUB.z), (0.016, 0.016), 8, c(METAL));
}

/// Under the helicopter: the skids, turned up in front, on their shoes;
/// the cross tubes arching up into the belly, clamped to them, a step on
/// the front one by each door; the searchlight hung under the nose, the
/// pitot tube out of it; the beacon under the belly.
fn heli_under(m: &mut Model, body: &mut Shape, pod: &Pod) {
    let v = Vec3::new;
    let skid = c(SKID);
    for side in [-1.0f32, 1.0] {
        let x = 0.85 * side;
        let line = [v(x, 0.29, -2.02), v(x, 0.2, -1.93), v(x, 0.09, -1.76), v(x, 0.045, -1.55), v(x, 0.045, 1.2), v(x, 0.062, 1.36), v(x, 0.09, 1.43)];
        sweep(body, &smooth(&line, 4), 0.038, 8, skid);
        for (z0, z1) in [(-1.4f32, -0.6f32), (0.2, 1.0)] {
            slab(body, (x - 0.018, x + 0.018), (0.004, 0.016), (z0, z1), c(METAL));
        }
    }
    for (z, middle) in [(-0.9f32, 0.42f32), (0.65, 0.48)] {
        let half = [v(0.85, 0.06, z), v(0.84, 0.2, z), v(0.77, 0.33, z), v(0.62, middle - 0.05, z), v(0.35, middle - 0.01, z), v(0.0, middle, z)];
        let mut line: Vec<Vec3> = half.iter().map(|p| v(-p.x, p.y, p.z)).collect();
        line.extend(half.iter().rev().skip(1));
        sweep(body, &smooth(&line, 4), 0.033, 8, skid);
        for x in [-0.85f32, 0.85] {
            body.tube(v(x, 0.05, z - 0.075), v(x, 0.05, z + 0.075), (0.05, 0.05), 10, c(ALLOY));
        }
    }
    for side in [-1.0f32, 1.0] {
        slab(body, span(0.69 * side, 0.83 * side), (0.3, 0.312), (-0.9, -0.74), c(METAL));
        body.tube(v(0.76 * side, 0.3, -0.76), v(0.77 * side, 0.27, -0.88), (0.008, 0.008), 5, c(METAL));
    }
    // The searchlight: in a yoke off a post under the nose, looking ahead
    // and down.
    let (light, down) = SEARCHLIGHT;
    let aim = Quat::from_rotation_x(-down) * Vec3::NEG_Z;
    let bottom = pod.point(light.z, -PI / 2.0, 0.0).y;
    body.tube(v(0.0, bottom + 0.03, light.z), v(0.0, light.y + 0.06, light.z), (0.02, 0.02), 8, c(DARK));
    body.tube(v(-0.088, light.y + 0.06, light.z), v(0.088, light.y + 0.06, light.z), (0.012, 0.012), 6, c(DARK));
    for x in [-0.088f32, 0.088] {
        body.tube(v(x, light.y + 0.066, light.z), v(x, light.y, light.z), (0.011, 0.011), 8, c(DARK));
    }
    body.tube(v(-0.092, light.y, light.z), v(0.092, light.y, light.z), (0.009, 0.009), 6, c(METAL));
    let mut lamp = Shape::default();
    lathe(&mut lamp, Vec3::ZERO, &[(-0.07, 0.0), (-0.07, 0.04), (-0.04, 0.065), (0.06, 0.068), (0.072, 0.074), (0.072, 0.06), (0.06, 0.06), (0.06, 0.0)], 16, |k| c(if k >= 3 { CHROME } else { DARK }));
    body.append(lamp.turned(Quat::from_rotation_arc(Vec3::X, aim)).moved(light));
    dome(&mut m.part(Role::Lamp(Lamp::Head(0)), light)[LAMPS], light + aim * 0.06, 0.06, aim, Color::WHITE);
    // The pitot tube, out of the chin.
    let nose = v(0.0, 0.545, -1.88);
    body.tube(nose, nose + Vec3::NEG_Z * 0.1, (0.014, 0.01), 6, c(METAL));
    body.tube(nose + Vec3::NEG_Z * 0.1, nose + Vec3::NEG_Z * 0.17, (0.006, 0.006), 6, c(METAL));
    // The beacon under the belly.
    let beacon = v(0.0, pod.point(0.15, -PI / 2.0, 0.0).y - 0.01, 0.15);
    body.tube(beacon + Vec3::Y * 0.03, beacon, (0.034, 0.03), 10, c(DARK));
    dome(&mut m.part(Role::Lamp(Lamp::Beacon), beacon)[LAMPS], beacon, 0.032, Vec3::NEG_Y, srgb(240, 40, 30));
}

/// The helicopter's rotors: the main one's hub (turning about y; its
/// grips, their hinges and pitch horns, the links down to the swashplate's
/// turning half); one of its blades (from its hinge out along x, its
/// leading edge ahead of it as it turns, -z; a doubler at its root, its
/// tip striped); and the tail rotor (turning about x: its hub, two
/// blades striped red and white at their tips).
fn rotors() -> (Shape, Shape, Shape) {
    let v = Vec3::new;
    let mut hub = Shape::default();
    let mut boss = Shape::default();
    lathe(&mut boss, Vec3::ZERO, &[(-0.05, 0.0), (-0.05, 0.08), (-0.03, 0.11), (0.03, 0.11), (0.045, 0.08), (0.06, 0.05), (0.085, 0.0)], 14, |_| c(ALLOY));
    lathe(&mut boss, Vec3::ZERO, &[(-0.235, 0.055), (-0.235, 0.11), (-0.205, 0.11), (-0.205, 0.055), (-0.235, 0.055)], 14, |_| c(METAL));
    hub.append(boss.turned(Quat::from_rotation_z(PI / 2.0)));
    for k in 0..BLADES {
        let turn = Quat::from_rotation_y(TAU * k as f32 / BLADES as f32);
        let (out, ahead) = (turn * Vec3::X, turn * Vec3::NEG_Z);
        hub.tube(out * 0.09, out * BLADE_ROOT, (0.032, 0.028), 8, c(ALLOY));
        hub.tube(out * BLADE_ROOT + ahead * 0.035, out * BLADE_ROOT - ahead * 0.035, (0.02, 0.02), 8, c(METAL));
        let horn = out * 0.17 + ahead * 0.075 - Vec3::Y * 0.02;
        hub.tube(out * 0.17, horn, (0.012, 0.01), 6, c(ALLOY));
        hub.ball(horn, Vec3::splat(0.014), 1, c(METAL));
        let foot = turn * v(0.08, -0.215, -0.06);
        hub.tube(horn - Vec3::Y * 0.01, foot, (0.008, 0.008), 6, c(METAL));
    }
    // A blade: its section an aerofoil, its root in a cuff, a doubler over
    // that; a white stripe short of its tip.
    let long = ROTOR - BLADE_ROOT;
    let section = [(-0.06, 0.0), (-0.045, 0.009), (-0.01, 0.013), (0.06, 0.008), (0.14, 0.0), (0.06, -0.005), (-0.01, -0.008), (-0.045, -0.007)];
    let mut blade = Shape::default();
    let cut = |x: f32, scale: Vec2| section.map(|(z, y)| v(x, y * scale.y, z * scale.x)).to_vec();
    blade.tube(v(-0.035, 0.0, 0.0), v(0.2, 0.0, 0.0), (0.03, 0.026), 8, c(METAL));
    prism(&mut blade, &cut(0.12, Vec2::new(1.06, 1.6)), Vec3::X * 0.42, c((60, 60, 64)));
    for (x0, x1, color) in [(0.16, long - 0.3, DARK), (long - 0.3, long - 0.16, (228, 228, 220)), (long - 0.16, long, DARK)] {
        prism(&mut blade, &cut(x0, Vec2::ONE), Vec3::X * (x1 - x0), c(color));
    }
    // The tail rotor: its hub, a cap on it; the blades pitched a little.
    let mut tail = Shape::default();
    tail.tube(v(-0.02, 0.0, 0.0), v(0.045, 0.0, 0.0), (0.035, 0.035), 10, c(ALLOY));
    tail.tube(v(0.045, 0.0, 0.0), v(0.08, 0.0, 0.0), (0.028, 0.006), 10, c(ALLOY));
    let section = [(0.03, 0.0), (0.02, 0.006), (-0.01, 0.007), (-0.06, 0.0), (-0.01, -0.005), (0.02, -0.005)];
    let pitch = Quat::from_rotation_y(0.15);
    let mut one = Shape::default();
    for (y0, y1, color) in [(0.03, 0.42, DARK), (0.42, 0.48, (228, 228, 220)), (0.48, 0.54, (200, 30, 30)), (0.54, 0.62, (228, 228, 220))] {
        let outline: Vec<Vec3> = section.iter().map(|&(z, x)| pitch * v(x, y0, z) + v(0.01, 0.0, 0.0)).collect();
        prism(&mut one, &outline, Vec3::Y * (y1 - y0), c(color));
    }
    tail.append(one.clone());
    tail.append(one.turned(Quat::from_rotation_x(PI)));
    (hub, blade, tail)
}

/// The arthropod's shell, all but a ball (an egg on its side, a little
/// wider behind): how far it reaches along (either way from its middle),
/// out to either side, how high its middle is, and how far it reaches down
/// and up from there; how square it is round below its widest and above.
/// It's this thick (its lining this far in from its skin).
const SHELL: (f32, f32, f32, f32, f32) = (1.1, 0.92, 0.88, 0.8, 0.84);
const SHELL_SQUARE: (f32, f32) = (2.2, 2.1);
const SHELL_THICK: f32 = 0.075;

/// The arthropod's shell: sections along it, closer together towards its
/// ends, where it rounds off fastest.
fn shell() -> Pod {
    let (long, wide, mid, down, up) = SHELL;
    let n = 28;
    let sections = (0..=n)
        .map(|k| {
            let z = -long * (PI * k as f32 / n as f32).cos();
            let f = (1.0 - (z / long).powi(2)).max(0.0).sqrt().max(0.012);
            (z, mid, wide * f * (1.0 + 0.05 * z / long), down * f, up * f)
        })
        .collect();
    Pod { sections, square: SHELL_SQUARE }
}

/// The arthropod's sticks (left, right): where each stands on its console
/// (it leans about there), and its knob, where the hand grips it.
const STICKS: [(Vec3, Vec3); 2] = [(Vec3::new(-0.37, 1.07, -0.07), Vec3::new(-0.37, 1.34, -0.1)), (Vec3::new(0.37, 1.07, -0.07), Vec3::new(0.37, 1.34, -0.1))];
/// Its turrets (left, right): each one's ball, which it turns about, set
/// a little out from the shell low on its front; how far its muzzle is
/// ahead of that, and how far either way it turns (yaw) and down and up
/// (rad); how fast (rad/s).
const TURRETS: [Vec3; 2] = [Vec3::new(-0.2696, 0.3963, -0.877), Vec3::new(0.2696, 0.3963, -0.877)];
const BARREL: f32 = 0.58;
const TRAVERSE: (f32, f32, f32) = (0.7, -0.6, 0.75);
const SWIVEL: f32 = 4.0;
/// Its spotlights (left, right): where each is on its front, and its bulb
/// (sunk in it, the glass bulging out over it).
const SPOTS: [Vec3; 2] = [Vec3::new(-0.4, 0.88, -0.9796), Vec3::new(0.4, 0.88, -0.9796)];
const SPOTLIGHTS: [Vec3; 2] = [Vec3::new(-0.4133, 0.88, -1.0008), Vec3::new(0.4133, 0.88, -1.0008)];
/// Its eyes, over its spotlights (left, right).
const EYES: [Vec3; 2] = [Vec3::new(-0.16, 1.2, -0.9995), Vec3::new(0.16, 1.2, -0.9995)];
/// Its exhausts (left, right): where each pipe comes up out of its back,
/// and where it ends.
const PIPES: [(Vec3, Vec3); 2] = [(Vec3::new(-0.24, 1.15, 0.88), Vec3::new(-0.5, 1.82, 1.3)), (Vec3::new(0.24, 1.15, 0.88), Vec3::new(0.5, 1.82, 1.3))];
/// Its legs, the right ones (the left ones mirror them), front to back:
/// where each is hinged, at the end of a stub standing out from its side
/// low down (how far out from its shell); where its foot goes as it stands,
/// and folded (out to the side, and back, from its middle). How long a
/// thigh is (hip to knee), and a shin (knee to the tip of its foot).
const LEGS: [(Vec3, Vec2, Vec2); 3] = [
    (Vec3::new(0.6529, 0.45, -0.8214), Vec2::new(1.9, -2.0), Vec2::new(1.5, -1.42)),
    (Vec3::new(0.9846, 0.45, 0.0197), Vec2::new(2.55, 0.0), Vec2::new(1.95, -0.2)),
    (Vec3::new(0.6688, 0.45, 0.8414), Vec2::new(1.9, 2.1), Vec2::new(1.5, 1.52)),
];
const COXA: f32 = 0.18;
const THIGH: f32 = 1.55;
const SHIN: f32 = 1.55;
/// How far round a thigh goes from the way the stub it's hinged on stands
/// out, at the most (rad: a cone 120° across).
const HIP_CONE: f32 = FRAC_PI_3;
/// A knee: how far it folds at the most (rad, the least angle between its
/// thigh and shin), and how far round it bends from straight up, about the
/// line from its hip to its foot (rad: never down, nor in under).
const KNEE: (f32, f32) = (0.6, FRAC_PI_2);
/// How far round from its stub a foot's set down with its thigh at the
/// most, where it would rest (rad: inside its cone, with room to turn).
const SET_CONE: f32 = HIP_CONE - 0.15;

/// The rim of the arthropod's open top, along it (where, how high): its
/// shell's cut away over it. High over its front, its cowl, and dropping
/// steeply behind that; low along its doors; up again behind the seat,
/// over its back.
const RIM: [(f32, f32); 10] = [(-1.5, 3.0), (-0.92, 3.0), (-0.84, 1.4), (-0.62, 1.27), (-0.4, 1.22), (0.5, 1.22), (0.7, 1.32), (0.85, 1.5), (0.95, 1.9), (1.5, 3.0)];
/// Its doors: from and to along it (hinged at the front), their sills, and
/// how far out from its middle they're cut from its shell.
const HATCH: (f32, f32, f32, f32) = (-0.4, 0.5, 0.6, 0.45);
/// The line of its belly comes up to this high round it, waving up and
/// down so far, so many times round.
const BELLY_LINE: (f32, f32, usize) = (0.5, 0.035, 14);

/// How high the rim of the arthropod's open top is at `z`.
fn rim_at(z: f32) -> f32 {
    let k = RIM.iter().rposition(|r| r.0 <= z).unwrap_or(0).min(RIM.len() - 2);
    let ((z0, y0), (z1, y1)) = (RIM[k], RIM[k + 1]);
    y0 + (y1 - y0) * ((z - z0) / (z1 - z0)).clamp(0.0, 1.0)
}

/// Which way the face of the cut at the arthropod's rim looks at `z` (up,
/// out of the shell).
fn rim_normal(z: f32) -> Vec3 {
    let k = RIM.iter().rposition(|r| r.0 <= z).unwrap_or(0).min(RIM.len() - 2);
    let ((z0, y0), (z1, y1)) = (RIM[k], RIM[k + 1]);
    Vec3::new(0.0, z1 - z0, -(y1 - y0)).normalize()
}

/// What of `shape` is under the rim of the arthropod's open top.
fn under_rim(shape: Shape) -> Shape {
    let mut out = Shape::default();
    for pair in RIM.windows(2) {
        let ((z0, y0), (z1, y1)) = (pair[0], pair[1]);
        let slab = shape.clone().clip(Vec3::Z * z0, Vec3::NEG_Z).clip(Vec3::Z * z1, Vec3::Z);
        out.append(slab.clip(Vec3::new(0.0, y0, z0), Vec3::new(0.0, z1 - z0, -(y1 - y0)).normalize()));
    }
    out
}

/// Where the rim of the arthropod's open top starts (at its front) and ends
/// (at its back) on its shell `inset` in from its skin: where the rim's as
/// high as the shell's top.
fn rim_ends(pod: &Pod, inset: f32) -> (f32, f32) {
    let over = |z: f32| {
        let (mid, _, _, up) = pod.at(z, inset);
        rim_at(z) - (mid + up)
    };
    let end = |(mut a, mut b): (f32, f32)| {
        for _ in 0..40 {
            let z = (a + b) * 0.5;
            if (over(z) > 0.0) == (over(a) > 0.0) { a = z } else { b = z }
        }
        (a + b) * 0.5
    };
    (end((RIM[1].0, RIM[3].0)), end((RIM[6].0, RIM[8].0)))
}

/// The face of the cut through the arthropod's shell at its rim, on its
/// right (or, `side` -1, its left), from `z0` to `z1` along it: across the
/// shell's thickness from its skin in to its lining (and where the lining's
/// all under the rim, near its ends, on across to its middle, closing it
/// over).
fn rim_cap(pod: &Pod, (z0, z1): (f32, f32), side: f32, color: Color) -> Shape {
    let (skin, lining) = (rim_ends(pod, 0.0), rim_ends(pod, SHELL_THICK));
    let (z0, z1) = (z0.max(skin.0), z1.min(skin.1));
    let at = |z: f32, inset: f32| pod.point(z, pod.round_to_y(z, rim_at(z), 1.0, inset), inset);
    let across = |z: f32| {
        let inner = if z > lining.0 && z < lining.1 { at(z, SHELL_THICK) } else { Vec3::new(0.0, rim_at(z), z) };
        [at(z, 0.0), inner].map(|p| Vec3::new(p.x * side, p.y, p.z))
    };
    // (Close together, the rim's corners and the lining's ends among them.)
    let mut zs: Vec<f32> = steps(z0, z1, ((z1 - z0) / 0.003).ceil() as usize).collect();
    zs.extend(RIM.iter().map(|r| r.0).chain([lining.0, lining.1]).filter(|z| *z > z0 && *z < z1));
    zs.sort_by(f32::total_cmp);
    let mut kept: Vec<f32> = Vec::new();
    for (k, &z) in zs.iter().enumerate() {
        let corner = RIM.iter().any(|r| r.0 == z) || z == lining.0 || z == lining.1 || k + 1 == zs.len();
        if kept.last().is_none_or(|&last| corner || across(z)[0].distance(across(last)[0]) > 0.02) {
            kept.push(z);
        }
    }
    let mut out = Shape::default();
    for pair in kept.windows(2) {
        let ([a, b], [c, d]) = (across(pair[0]), across(pair[1]));
        let middle = (a + b + c + d) * 0.25 - rim_normal((pair[0] + pair[1]) * 0.5) * 0.05;
        for t in [[a, c, d], [a, d, b]] {
            if (t[1] - t[0]).cross(t[2] - t[0]).length() > 1e-7 {
                out.tri(t[0], t[1], t[2], middle, color);
            }
        }
    }
    out
}

/// What of `shape` is on the arthropod's door on `side`, and the rest.
fn hatch_cut(shape: &Shape, side: f32) -> (Shape, Shape) {
    let out = Vec3::X * side;
    let (z0, z1, sill, x) = HATCH;
    let beyond = shape.clone().clip(out * x, -out);
    let door = beyond.clone().clip(Vec3::Z * z0, Vec3::NEG_Z).clip(Vec3::Z * z1, Vec3::Z).clip(Vec3::Y * sill, Vec3::NEG_Y);
    let mut rest = shape.clone().clip(out * x, out);
    rest.append(beyond.clone().clip(Vec3::Z * z0, Vec3::Z));
    rest.append(beyond.clone().clip(Vec3::Z * z1, Vec3::NEG_Z));
    rest.append(beyond.clip(Vec3::Z * z0, Vec3::NEG_Z).clip(Vec3::Z * z1, Vec3::Z).clip(Vec3::Y * sill, Vec3::Y));
    (door, rest)
}

/// The faces of the cuts through the arthropod's shell round its door on
/// `side` (across its thickness, from its skin in to its lining): up its
/// front and back from its sill to the rim, and along its sill. The door's
/// own (`door`: looking out of it), or the doorway's (looking into it).
fn hatch_caps(pod: &Pod, side: f32, door: bool, color: Color) -> Shape {
    let (z0, z1, sill, _) = HATCH;
    let across = |z: f32, y: f32| [0.0, SHELL_THICK].map(|inset| pod.point(z, pod.round_to_y(z, y, side, inset), inset));
    let mut out = Shape::default();
    let strip = |out: &mut Shape, edge: &[[Vec3; 2]], looks: Vec3| {
        for pair in edge.windows(2) {
            let ([a, b], [c, d]) = (pair[0], pair[1]);
            out.quad([a, c, d, b], (a + b + c + d) * 0.25 - looks * 0.05, color);
        }
    };
    let away = if door { 1.0 } else { -1.0 };
    for (z, ahead) in [(z0, -1.0), (z1, 1.0)] {
        let edge: Vec<[Vec3; 2]> = steps(sill, rim_at(z), 14).map(|y| across(z, y)).collect();
        strip(&mut out, &edge, Vec3::Z * ahead * away);
    }
    let edge: Vec<[Vec3; 2]> = steps(z0, z1, 18).map(|z| across(z, sill)).collect();
    strip(&mut out, &edge, Vec3::NEG_Y * away);
    out
}

/// What of `shape` (the arthropod's shell) is under the line of its belly,
/// waving round it, and the rest: in narrow wedges round its middle, each
/// cut by the plane through its middle and where the line meets its skin
/// either side of the wedge.
fn belly_cut(pod: &Pod, shape: Shape) -> (Shape, Shape) {
    let (low, mut high) = split(shape, Vec3::Y * (BELLY_LINE.0 + 0.12), Vec3::Y);
    let mut belly = Shape::default();
    let wedges = BELLY_LINE.2 * 4;
    let middle = Vec3::Y * SHELL.2;
    let round = |k: usize| TAU * k as f32 / wedges as f32;
    let way = |a: f32| Vec3::new(a.sin(), 0.0, a.cos());
    let line = |a: f32| {
        let y = BELLY_LINE.0 + BELLY_LINE.1 * (a * BELLY_LINE.2 as f32).sin();
        pod.exit(Vec3::Y * y, way(a), 0.0)
    };
    for k in 0..wedges {
        let (a, b) = (round(k), round(k + 1));
        let past = |t: f32| Vec3::new(t.cos(), 0.0, -t.sin());
        let wedge = low.clone().clip(Vec3::ZERO, -past(a)).clip(Vec3::ZERO, past(b));
        let (pa, pb) = (line(a), line(b));
        let n = (pa - middle).cross(pb - middle).normalize();
        let n = if n.y < 0.0 { -n } else { n };
        let (under, over) = split(wedge, middle, n);
        belly.append(under);
        high.append(over);
    }
    (belly, high)
}

/// What the arthropod's made of besides its paint: its belly, its lining,
/// its seat and consoles, its legs and their joints, its turrets (their
/// barrels, and the balls they're on), its pipes.
struct Livery {
    belly: (u8, u8, u8),
    lining: (u8, u8, u8),
    seat: (u8, u8, u8),
    console: (u8, u8, u8),
    leg: (u8, u8, u8),
    joint: (u8, u8, u8),
    barrel: (u8, u8, u8),
    ball: (u8, u8, u8),
    pipe: (u8, u8, u8),
}

/// As it usually is: dark underneath and inside, steel legs, gunmetal
/// turrets (its paint a car's).
const PLAIN: Livery = Livery {
    belly: (50, 52, 56),
    lining: (96, 96, 102),
    seat: (58, 58, 64),
    console: (78, 78, 84),
    leg: (150, 152, 158),
    joint: (62, 62, 68),
    barrel: (100, 102, 108),
    ball: (66, 68, 74),
    pipe: (150, 152, 156),
};

/// As it was first drawn (now and then: [`DRAWN_ONE_IN`]): a lime belly,
/// lavender inside, pink legs, brass turrets (its paint teal).
const DRAWN: Livery = Livery {
    belly: (118, 176, 64),
    lining: (178, 172, 206),
    seat: (150, 140, 184),
    console: (128, 120, 160),
    leg: (226, 176, 186),
    joint: (150, 112, 124),
    barrel: (214, 146, 64),
    ball: (120, 84, 44),
    pipe: (150, 152, 156),
};

/// One arthropod in so many is as it was first drawn ([`DRAWN`]), in its
/// own paint; where its looks are among the kinds'.
const DRAWN_ONE_IN: usize = 100;
const DRAWN_PAINT: usize = 10;
const DRAWN_LOOKS: usize = 6;

/// The arthropod, as it usually is.
fn arthropod() -> Vec<Part> {
    arthropod_in(&PLAIN)
}

/// The arthropod, as it was first drawn.
fn arthropod_drawn() -> Vec<Part> {
    arthropod_in(&DRAWN)
}

/// The arthropod (in `livery`): all but a ball of a body on six legs, open
/// on top. Its shell (thick: its cut edges closed across) painted over its
/// belly (the line between them waving round it), lined inside; a door in
/// either side under the rim's dip there; its spotlights on its front,
/// glass bulging over each sunk bulb, its eyes over them; its two turrets
/// low under them on their balls; two exhausts up out of its back. In its
/// cab: the seat in its middle, its back standing up out of the top; a
/// console either side with a stick on it (the left to walk with, the
/// right to turn), a screen ahead, a footrest. Its legs are made apart
/// ([`arthropod_legs`]), each hinged at the end of a stub out from its side.
fn arthropod_in(livery: &Livery) -> Vec<Part> {
    let mut m = Model::default();
    let [mut body, mut paint, glass, lamps] = [(); 4].map(|_| Shape::default());
    let w = Color::WHITE;
    let pod = shell();
    let mut skin = under_rim(pod.shape(0.0, 56, false, w));
    let mut lining = under_rim(pod.shape(SHELL_THICK, 56, false, c(livery.lining)).inside_out());
    let (z0, z1, sill, _) = HATCH;
    for side in [-1.0f32, 1.0] {
        // The shell's cut at its rim, before and behind the door.
        paint.append(rim_cap(&pod, (-2.0, z0), side, w));
        paint.append(rim_cap(&pod, (z1, 2.0), side, w));
        paint.append(hatch_caps(&pod, side, false, w));
        // The door, hinged at its front edge (and the cut along its top).
        let hinge = pod.point(z0, pod.round_to_y(z0, (sill + rim_at(z0)) * 0.5, side, 0.0), 0.0);
        let door = m.part(Role::Door(side), hinge);
        let (cut, rest) = hatch_cut(&skin, side);
        skin = rest;
        door[PAINT].append(cut);
        let (cut, rest) = hatch_cut(&lining, side);
        lining = rest;
        door[BODY].append(cut);
        door[PAINT].append(rim_cap(&pod, (z0, z1), side, w));
        door[PAINT].append(hatch_caps(&pod, side, true, w));
        // Its handle: a bar on two stand-offs, outside towards the back.
        let (z, y) = (z1 - 0.15, rim_at(z1) - 0.12);
        let t = pod.round_to_y(z, y, side, 0.0);
        let (at, out) = (pod.point(z, t, 0.0), pod.normal(z, t));
        for dz in [-0.05f32, 0.05] {
            door[BODY].tube(at + Vec3::Z * dz - out * 0.005, at + Vec3::Z * dz + out * 0.03, (0.008, 0.008), 6, c(METAL));
        }
        door[BODY].tube(at + out * 0.035 - Vec3::Z * 0.07, at + out * 0.035 + Vec3::Z * 0.07, (0.013, 0.013), 8, c(METAL));
    }
    let (belly, top) = belly_cut(&pod, skin);
    body.append(belly.coloured(c(livery.belly)));
    paint.append(top);
    body.append(lining);
    arthropod_front(&mut m, &mut body, &pod, livery);
    arthropod_cab(&mut m, &mut body, &pod, livery);
    // The exhausts, up out of its back: each pipe a darker band near its
    // end, its mouth sooty.
    for (from, to) in PIPES {
        let way = (to - from).normalize();
        body.tube(from, to - way * 0.12, (0.06, 0.06), 10, c(livery.pipe));
        body.tube(to - way * 0.12, to - way * 0.07, (0.067, 0.067), 10, c(TRIM));
        body.tube(to - way * 0.07, to, (0.06, 0.06), 10, c(livery.pipe));
        body.tube(to - way * 0.01, to + way * 0.003, (0.045, 0.045), 10, c((20, 20, 22)));
    }
    // A stub out from its side for each leg, a collar at its end, where the
    // leg's hinged.
    for k in 0..6 {
        let (hip, ..) = leg(k);
        let out = (hip * Vec3::new(1.0, 0.0, 1.0)).normalize();
        let base = hip - out * (COXA + 0.08);
        body.tube(base, hip - out * 0.04, (0.11, 0.095), 12, c(livery.joint));
        body.tube(hip - out * 0.075, hip - out * 0.035, (0.13, 0.13), 14, c(livery.belly));
    }
    m.shell([body, paint, glass, lamps], (-0.6, 0.6));
    m.done()
}

/// The arthropod's front: its spotlights (a ring standing out from the
/// shell round a bowl sunk in it, its bulb in that, glass bulging out over
/// it), its eyes over them (lit while someone's in it), and its turrets
/// low under them, each a barrel on a ball in a socket.
fn arthropod_front(m: &mut Model, body: &mut Shape, pod: &Pod, livery: &Livery) {
    let ahead = |p: Vec3| p * Vec3::new(1.0, 1.0, 0.0);
    for k in 0..2 {
        let at = SPOTS[k];
        let out = pod.exit_normal(ahead(at), Vec3::NEG_Z);
        let lamp = m.part(Role::Lamp(Lamp::Head(k)), at);
        let place = |shape: Shape| shape.turned(Quat::from_rotation_arc(Vec3::X, out)).moved(at);
        let mut ring = Shape::default();
        lathe(&mut ring, Vec3::ZERO, &[(-0.005, 0.135), (-0.005, 0.162), (0.054, 0.162), (0.06, 0.154), (0.06, 0.135), (-0.005, 0.135)], 24, |_| c(TRIM));
        lamp[BODY].append(place(ring));
        let mut bowl = Shape::default();
        lathe(&mut bowl, Vec3::ZERO, &[(0.048, 0.136), (0.002, 0.036), (-0.003, 0.0)], 24, |_| c((250, 246, 228)));
        bowl.ball(Vec3::X * 0.022, Vec3::splat(0.026), 1, c((255, 250, 235)));
        lamp[LAMPS].append(place(bowl));
        let mut lens = Shape::default();
        dome(&mut lens, Vec3::X * 0.06, 0.145, Vec3::X, c((210, 225, 235)));
        lamp[GLASS].append(place(lens));
        // An eye: a red lens in a dark ring.
        let eye = EYES[k];
        let out = pod.exit_normal(ahead(eye), Vec3::NEG_Z);
        body.tube(eye - out * 0.004, eye + out * 0.022, (0.085, 0.085), 14, c(DARK));
        dome(&mut m.part(Role::Lamp(Lamp::Dash), (EYES[0] + EYES[1]) * 0.5)[LAMPS], eye + out * 0.02, 0.064, out, c((255, 64, 52)));
        // A turret: in its socket, a ball with the barrel on it, a collar
        // round the barrel and a ring round its muzzle, its bore dark.
        let at = TURRETS[k];
        let out = pod.exit_normal(ahead(at), Vec3::NEG_Z);
        let skin = at - out * 0.035;
        body.tube(skin - out * 0.005, skin + out * 0.025, (0.15, 0.15), 18, c(DARK));
        let turret = &mut m.part(Role::Turret(k), at)[BODY];
        turret.ball(at, Vec3::splat(0.11), 2, c(livery.ball));
        let along = |d: f32| at + Vec3::NEG_Z * d;
        turret.tube(along(0.07), along(BARREL - 0.07), (0.045, 0.04), 12, c(livery.barrel));
        turret.tube(along(0.12), along(0.19), (0.068, 0.068), 12, c(livery.barrel));
        turret.tube(along(BARREL - 0.08), along(BARREL), (0.055, 0.055), 12, c(livery.barrel));
        turret.tube(along(BARREL - 0.02), along(BARREL + 0.003), (0.028, 0.028), 10, c((24, 22, 20)));
    }
}

/// The arthropod's cab: its floor (and under it, at either door, a panel
/// down to the sill), a footrest at its front; the seat in its middle, its
/// back standing up out of the top, rounded; a console either side, a
/// stick on each (parts of their own, leaning as they're pushed); a screen
/// across its front.
fn arthropod_cab(m: &mut Model, body: &mut Shape, pod: &Pod, livery: &Livery) {
    let v = Vec3::new;
    let floor = ARTHROPOD.floor;
    let inset = SHELL_THICK + 0.01;
    let zs: Vec<f32> = steps(-0.8, 0.82, 24).collect();
    deck(body, &zs, |z| pod.point(z, pod.round_to_y(z, floor, 1.0, inset), inset).x, (floor - 0.03, floor), c(DARK));
    let (z0, z1, sill, _) = HATCH;
    let x = steps(z0, z1, 8).map(|z| pod.point(z, pod.round_to_y(z, sill, 1.0, inset), inset).x).fold(f32::MAX, f32::min);
    for side in [-1.0f32, 1.0] {
        slab(body, span(side * (x - 0.03), side * x), (sill - 0.01, floor - 0.03), (z0 + 0.01, z1 - 0.01), c(livery.console));
    }
    body.cuboid(v(0.0, floor + 0.065, -0.35), v(0.26, 0.015, 0.075), Quat::from_rotation_x(0.5), c(TRIM));
    slab(body, (-0.24, 0.24), (floor, floor + 0.055), (-0.4, -0.3), c(DARK));
    // The seat: its cushion on a pedestal, its back rounded off at the top.
    let seat = c(livery.seat);
    let hips = ARTHROPOD.hips.y;
    slab(body, (-0.16, 0.16), (floor, hips - 0.17), (0.18, 0.5), c(DARK));
    let cushion = hips - 0.11;
    body.append(loft(&[(0.1, cushion, 0.2, 0.05), (0.13, cushion + 0.01, 0.245, 0.065), (0.52, cushion + 0.01, 0.245, 0.065), (0.56, cushion, 0.2, 0.05)], 3.0, 16, seat));
    let back = loft(&[(0.0, 0.0, 0.23, 0.05), (0.03, 0.0, 0.245, 0.065), (0.7, 0.0, 0.245, 0.065), (0.84, 0.0, 0.22, 0.065), (0.92, 0.0, 0.16, 0.06), (0.96, 0.0, 0.06, 0.04)], 3.0, 16, seat);
    body.append(back.turned(Quat::from_rotation_x(0.2) * Quat::from_rotation_x(-PI / 2.0)).moved(v(0.0, hips - 0.07, 0.6)));
    // The consoles, and the sticks on them, each in its boot.
    for (k, &(foot, knob)) in STICKS.iter().enumerate() {
        let x = foot.x;
        slab(body, span(x - 0.09, x + 0.09), (floor, foot.y - 0.01), (-0.34, 0.1), c(livery.console));
        body.tube(foot - Vec3::Y * 0.012, foot + Vec3::Y * 0.02, (0.045, 0.032), 10, c(DARK));
        let stick = &mut m.part(Role::Stick(k), foot)[BODY];
        stick.tube(foot, knob - (knob - foot).normalize() * 0.025, (0.014, 0.012), 8, c(METAL));
        stick.ball(knob, Vec3::new(0.034, 0.042, 0.034), 1, c(DARK));
        stick.cuboid(knob + v(0.0, 0.0, -0.035), v(0.008, 0.012, 0.01), Quat::IDENTITY, c((190, 40, 36)));
    }
    // The screen, on a panel across its front.
    let tilt = Quat::from_rotation_x(-0.45);
    let panel = v(0.0, 1.2, -0.68);
    body.cuboid(panel, v(0.32, 0.09, 0.02), tilt, c(DARK));
    // (A map of what's about on it: rings round the middle, lines across.)
    let at = |x: f32, y: f32, out: f32| panel + tilt * v(x, y, out);
    let screen = &mut m.part(Role::Lamp(Lamp::Dash), panel)[LAMPS];
    screen.cuboid(at(0.0, 0.0, 0.022), v(0.2, 0.065, 0.003), tilt, c((90, 220, 196)));
    let line = c((30, 110, 100));
    for x in [-0.13f32, -0.065, 0.065, 0.13] {
        screen.cuboid(at(x, 0.0, 0.0285), v(0.0025, 0.06, 0.0005), tilt, line);
    }
    screen.cuboid(at(0.0, 0.0, 0.0325), v(0.195, 0.0025, 0.0005), tilt, line);
    for r in [0.03f32, 0.06] {
        screen.ring(at(0.0, 0.0, 0.038), tilt * Quat::from_rotation_x(PI / 2.0), (r, 0.0025), (24, 3), line);
    }
}

/// The arthropod's leg `k` (0 the left front, 1 the right front, then the
/// middle ones and the back ones): its hip, and where its foot goes
/// standing and folded (out, back).
fn leg(k: usize) -> (Vec3, Vec2, Vec2) {
    let (hip, stand, folded) = LEGS[k / 2];
    let side = if k.is_multiple_of(2) { -1.0 } else { 1.0 };
    (hip * Vec3::new(side, 1.0, 1.0), stand * Vec2::new(side, 1.0), folded * Vec2::new(side, 1.0))
}

/// Which way the stub the arthropod's leg `k` is hinged on stands out (in
/// its frame): level, out from its middle.
fn coxa(k: usize) -> Vec3 {
    (leg(k).0 * Vec3::new(1.0, 0.0, 1.0)).normalize()
}

/// Where the knee of a leg hinged at `hip` (on a stub standing out along
/// `out`, `up` its body's up) is with its foot at `foot`, as far as its
/// joints let it reach there: its thigh no further round from `out` than
/// [`HIP_CONE`], its knee bent no tighter, and no further round from up,
/// than [`KNEE`]; as near bent straight up as that lets it. None, if they
/// don't let it reach there.
fn bend(hip: Vec3, foot: Vec3, out: Vec3, up: Vec3) -> Option<Vec3> {
    bent(hip, foot, out, up, HIP_CONE)
}

/// As [`bend`], its thigh no further round from `out` than `cone`.
fn bent(hip: Vec3, foot: Vec3, out: Vec3, up: Vec3, cone: f32) -> Option<Vec3> {
    let d = foot.distance(hip);
    let closest = (THIGH * THIGH + SHIN * SHIN - 2.0 * THIGH * SHIN * KNEE.0.cos()).sqrt();
    if d > THIGH + SHIN || d < closest {
        return None;
    }
    let way = (foot - hip) / d;
    let along = (THIGH * THIGH - SHIN * SHIN + d * d) / (2.0 * d);
    let r = (THIGH * THIGH - along * along).max(0.0).sqrt();
    // (Round the line from the hip to the foot, the knee goes round a
    // circle: `e1` bent straight up (up and out over the stub, as it would
    // be with the foot straight below: with the foot anywhere up or down
    // straight out from the stub, that's just up), `e2` a quarter round.)
    let lift = up + out;
    let e1 = (lift - way * lift.dot(way)).try_normalize().unwrap_or_else(|| way.any_orthonormal_vector());
    let e2 = way.cross(e1);
    // Its thigh's in the cone where its share along `out` (as far round as
    // `a`) is enough: round from `phase`, as far as `w` either way.
    let (a1, a2) = (r * e1.dot(out), r * e2.dot(out));
    let (need, amp) = (THIGH * cone.cos() - along * way.dot(out), (a1 * a1 + a2 * a2).sqrt());
    let a = if need <= -amp {
        0.0
    } else if need > amp {
        return None;
    } else {
        let (phase, w) = (a2.atan2(a1), (need / amp).clamp(-1.0, 1.0).acos());
        if wrap(phase).abs() <= w {
            0.0
        } else {
            [wrap(phase - w), wrap(phase + w)].into_iter().filter(|a| a.abs() <= KNEE.1).min_by(|x, y| x.abs().total_cmp(&y.abs()))?
        }
    };
    Some(hip + way * along + (e1 * a.cos() + e2 * a.sin()) * r)
}

/// Where a leg hinged at `hip` (on a stub standing out along `out`, `up`
/// its body's up) with its foot at `foot` has its knee: as its joints let
/// it reach there ([`bend`]); with the foot out of their reach, reaching
/// as near it as they let it (as far towards it as it reaches, or its
/// thigh at the edge of its cone).
fn knee(hip: Vec3, foot: Vec3, out: Vec3, up: Vec3) -> Vec3 {
    if let Some(knee) = bend(hip, foot, out, up) {
        return knee;
    }
    let closest = (THIGH * THIGH + SHIN * SHIN - 2.0 * THIGH * SHIN * KNEE.0.cos()).sqrt();
    let way = (foot - hip).normalize_or(out);
    let d = foot.distance(hip).clamp(closest + 1e-3, THIGH + SHIN - 1e-3);
    if let Some(knee) = bend(hip, hip + way * d, out, up) {
        return knee;
    }
    // (Its thigh as near pointing the way it'd bend up towards the foot as
    // its cone lets it.)
    let along = (THIGH * THIGH - SHIN * SHIN + d * d) / (2.0 * d);
    let lift = (up + out - way * (up + out).dot(way)).normalize_or(out);
    let thigh = (way * along + lift * (THIGH * THIGH - along * along).max(0.0).sqrt()).normalize_or(out);
    hip + within(thigh, out, HIP_CONE) * THIGH
}

/// `dir` (a unit), turned towards `axis` (a unit) as far as it must be to be
/// no further round from it than `most` (rad).
fn within(dir: Vec3, axis: Vec3, most: f32) -> Vec3 {
    if dir.angle_between(axis) <= most {
        return dir;
    }
    let side = (dir - axis * dir.dot(axis)).normalize_or(axis.any_orthonormal_vector());
    axis * most.cos() + side * most.sin()
}

/// Where the arthropod's leg `k`'s thigh and shin are (each placed where
/// it's hinged and turned along it), its foot at `foot` (all in its frame):
/// as its joints let it reach there ([`knee`]); out of their reach, its
/// shin no further round from its thigh than its knee folds, short of it.
fn leg_pose(k: usize, foot: Vec3) -> (Transform, Transform) {
    let (hip, ..) = leg(k);
    let knee = knee(hip, foot, coxa(k), Vec3::Y);
    let thigh = (knee - hip).normalize_or(coxa(k));
    let foot = knee + within((foot - knee).normalize_or(thigh), thigh, PI - KNEE.0) * SHIN;
    let (upper, lower) = limbs(hip, knee, foot);
    (Transform::from_translation(hip).with_rotation(upper), Transform::from_translation(knee).with_rotation(lower))
}

/// How a leg's thigh and shin are turned to go from `hip` through `knee`
/// to `foot` (each lying along its own z from where it's hinged, its x the
/// hinge's axis).
fn limbs(hip: Vec3, knee: Vec3, foot: Vec3) -> (Quat, Quat) {
    let hinge = (knee - hip).cross(foot - knee).normalize_or((knee - hip).any_orthonormal_vector());
    let along = |a: Vec3, b: Vec3| {
        let z = (b - a).normalize_or(Vec3::NEG_Y);
        let x = (hinge - z * hinge.dot(z)).normalize_or(z.any_orthonormal_vector());
        Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z))
    };
    (along(hip, knee), along(knee, foot))
}

/// The arthropod's legs (in `livery`; see [`VehicleAssets::legs`]): a
/// thigh, its ball at the hip, tapering out to the ball of its knee, a
/// collar round it short of that; a shin, tapering from the knee to its
/// ankle (a collar round it there), then its foot to a point.
fn arthropod_legs(livery: &Livery) -> [Shape; 2] {
    let along = |z: f32| Vec3::Z * z;
    let (leg, joint) = (c(livery.leg), c(livery.joint));
    let mut thigh = Shape::default();
    thigh.ball(Vec3::ZERO, Vec3::splat(0.1), 1, joint);
    thigh.tube(along(0.05), along(THIGH - 0.06), (0.085, 0.066), 10, leg);
    thigh.tube(along(THIGH - 0.24), along(THIGH - 0.19), (0.08, 0.08), 12, joint);
    thigh.ball(along(THIGH), Vec3::splat(0.092), 1, joint);
    let mut shin = Shape::default();
    let ankle = SHIN - 0.4;
    shin.tube(along(0.06), along(SHIN - 0.12), (0.066, 0.034), 10, leg);
    shin.tube(along(ankle - 0.03), along(ankle + 0.03), (0.07, 0.07), 12, joint);
    shin.tube(along(SHIN - 0.14), along(SHIN), (0.04, 0.003), 8, joint);
    [thigh, shin]
}

/// The flash at a turret's muzzle (its middle on it, out along -z).
fn muzzle_flash() -> Shape {
    let mut s = Shape::default();
    let hot = srgb(255, 226, 150);
    for k in 0..3 {
        let turn = Quat::from_rotation_z(PI * k as f32 / 3.0);
        let (a, b) = (turn * Vec3::new(-0.07, 0.0, 0.0), turn * Vec3::new(0.07, 0.0, 0.0));
        s.quad([a, b, b + Vec3::NEG_Z * 0.04, a + Vec3::NEG_Z * 0.04], turn * Vec3::Y, hot);
        s.quad([a, b, b + Vec3::NEG_Z * 0.04, a + Vec3::NEG_Z * 0.04], turn * Vec3::NEG_Y, hot);
    }
    s.tube(Vec3::ZERO, Vec3::NEG_Z * 0.2, (0.05, 0.0), 6, hot);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// A closed box from `lo` to `hi`, wound outwards.
    fn block(lo: Vec3, hi: Vec3) -> Vec<[Vec3; 3]> {
        let c = |x: usize, y: usize, z: usize| Vec3::new([lo.x, hi.x][x], [lo.y, hi.y][y], [lo.z, hi.z][z]);
        let quads = [
            [c(0, 0, 0), c(0, 0, 1), c(0, 1, 1), c(0, 1, 0)],
            [c(1, 0, 0), c(1, 1, 0), c(1, 1, 1), c(1, 0, 1)],
            [c(0, 0, 0), c(1, 0, 0), c(1, 0, 1), c(0, 0, 1)],
            [c(0, 1, 0), c(0, 1, 1), c(1, 1, 1), c(1, 1, 0)],
            [c(0, 0, 0), c(0, 1, 0), c(1, 1, 0), c(1, 0, 0)],
            [c(0, 0, 1), c(1, 0, 1), c(1, 1, 1), c(0, 1, 1)],
        ];
        quads.iter().flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]).collect()
    }

    /// The simulation and the collision world, both of the same surfaces.
    struct Rig {
        physics: Physics,
        world: CollisionWorld,
    }

    impl Rig {
        fn new(tris: Vec<[Vec3; 3]>) -> Rig {
            let mut physics = Physics::new();
            physics.set_world(&tris);
            Rig { physics, world: CollisionWorld::new(tris, 2.0) }
        }

        /// A frame of `v`, driven or not, asked to do `c`.
        fn frame(&mut self, v: &mut Vehicle, c: Controls, driven: bool) {
            if v.body.is_none() {
                v.enter(&mut self.physics);
            }
            v.begin(c);
            let water = self.world.water;
            self.physics.step_with(DT, |p, h| v.step(p, water, c, driven, h));
            if let Some((_, p)) = self.physics.warped.iter().find(|(b, _)| Some(*b) == v.body) {
                v.warped(p);
            }
            v.follow(&self.physics);
        }

        /// `seconds` of several, none driven, asked to do `c`.
        fn frames(&mut self, vs: &mut [Vehicle], c: Controls, seconds: f32) {
            for _ in 0..(seconds / DT).round().max(1.0) as usize {
                for v in vs.iter_mut() {
                    if v.body.is_none() {
                        v.enter(&mut self.physics);
                    }
                    v.begin(c);
                }
                let water = self.world.water;
                self.physics.step_with(DT, |p, h| {
                    for v in vs.iter_mut() {
                        v.step(p, water, c, false, h);
                    }
                });
                for v in vs.iter_mut() {
                    v.follow(&self.physics);
                }
            }
        }

        /// Puts what's been changed of `v` by hand into the simulation.
        fn put(&mut self, v: &mut Vehicle) {
            v.enter(&mut self.physics);
        }
    }

    /// A floor 2 km across at 0, and whatever else.
    /// Whether the arthropod `v`'s foot `k` is where its leg's joints let it
    /// reach ([`bend`]).
    fn jointed(v: &Vehicle, k: usize) -> bool {
        bend(leg(k).0, v.rot.inverse() * (v.feet[k].at - v.pos), coxa(k), Vec3::Y).is_some()
    }

    /// Whether anything in `world` is where the arthropod `v`'s leg `k` could
    /// set its foot down, as its joints let it: looking every way from its hip.
    fn footing(v: &Vehicle, world: &Rig, k: usize) -> bool {
        let (hip, me) = (v.pos + v.rot * leg(k).0, v.body.unwrap());
        (0..40).flat_map(|i| (0..20).map(move |j| (i as f32 / 40.0 * TAU, (j as f32 / 19.0 - 0.5) * PI))).any(|(round, up)| {
            let dir = Vec3::new(up.cos() * round.cos(), up.sin(), up.cos() * round.sin());
            world.physics.cast(hip, dir, SET_DOWN, me).is_some_and(|(t, n, _)| {
                let at = v.rot.inverse() * (hip + dir * t - v.pos);
                n.length() > 0.5 && bend(leg(k).0, at, coxa(k), Vec3::Y).is_some()
            })
        })
    }

    fn floor(extra: Vec<[Vec3; 3]>) -> Rig {
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let (a, b, c, d) = (at(-1000.0, -1000.0), at(1000.0, -1000.0), at(1000.0, 1000.0), at(-1000.0, 1000.0));
        let mut tris = vec![[a, c, b], [a, d, c]];
        tris.extend(extra);
        Rig::new(tris)
    }

    fn run(v: &mut Vehicle, world: &mut Rig, c: Controls, seconds: f32) {
        for _ in 0..(seconds / DT) as usize {
            world.frame(v, c, true);
        }
    }

    const AHEAD: Controls = Controls {
        throttle: 1.0,
        steer: 0.0,
        lift: 0.0,
        handbrake: false,
        boost: false,
        shift: 0,
        manual: false,
        handling: Handling::DEFAULT,
        stick: 0.0,
        indicate: false,
        turn: 0.0,
        pitch: 0.0,
        kneel: false,
        flip: false,
    };
    const BRAKE: Controls = Controls { throttle: -1.0, ..AHEAD };
    const NOTHING: Controls = Controls { throttle: 0.0, ..AHEAD };

    #[test]
    fn wheels_speed_up_steer_stop_and_stay_stopped() {
        for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
            let mut world = floor(Vec::new());
            let mut v = Vehicle::new(kind, Vec3::new(0.0, 0.3, 0.0), Quat::IDENTITY);
            run(&mut v, &mut world, NOTHING, 1.0);
            assert!(v.grounded && v.pos.y.abs() < 0.05 && v.vel.length() < 0.05, "{kind:?} settled at {} going {}", v.pos, v.vel);
            run(&mut v, &mut world, AHEAD, 6.0);
            let top = kind.spec().top;
            assert!(v.speed() > 0.6 * top && v.grounded && v.pos.y.abs() < 0.1, "{kind:?}: {} m/s at {}", v.speed(), v.pos);
            assert!(v.ahead().distance(Vec3::NEG_Z) < 0.02 && v.pos.x.abs() < 0.1, "{kind:?} wandered to {}", v.pos);
            // Steering right turns it right; the motorcycle leans into it.
            run(&mut v, &mut world, Controls { steer: 1.0, ..AHEAD }, 1.0);
            assert!(v.ahead().x > 0.25, "{kind:?} heading {}", v.ahead());
            if kind == Kind::Motorcycle {
                assert!(v.lean < -0.1, "leaning {}", v.lean);
            }
            // Braking stops it, and stopped it stays.
            let mut t = 0.0;
            while v.speed() > 0.05 {
                run(&mut v, &mut world, BRAKE, DT);
                t += DT;
                assert!(t < 4.0, "{kind:?} still going {}", v.vel);
            }
            run(&mut v, &mut world, NOTHING, 0.5);
            assert!(v.vel.length() < 0.05, "{kind:?} still going {}", v.vel);
            let at = v.pos;
            run(&mut v, &mut world, NOTHING, 2.0);
            assert!(v.pos.distance(at) < 0.05 && v.grounded, "{kind:?} crept from {at} to {}", v.pos);
            // Backing up.
            run(&mut v, &mut world, BRAKE, 2.0);
            assert!(v.speed() < -2.0, "{kind:?} reversing at {}", v.speed());
        }
    }

    #[test]
    fn walls_stop_cars_however_fast() {
        // A maze's thin wall across the way, far enough to get going.
        for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
            let mut world = floor(block(Vec3::new(-30.0, 0.0, -300.25), Vec3::new(30.0, 3.0, -300.0)));
            let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
            let mut fastest = 0.0f32;
            for _ in 0..(20.0 / DT) as usize {
                world.frame(&mut v, Controls { boost: true, ..AHEAD }, true);
                fastest = fastest.max(v.speed());
                let nose = v.boxes().map(|b| b.pos.z - b.half.z).fold(f32::MAX, f32::min);
                assert!(nose > -300.05, "{kind:?} through the wall: nose at {nose} going {}", v.speed());
            }
            // Flat out with Shift, faster than its top speed without.
            assert!(fastest > kind.spec().top && v.speed().abs() < 0.5, "{kind:?}: fastest {fastest}, now {}", v.speed());
        }
    }

    #[test]
    fn gearboxes_change_up_through_the_gears_and_back_down() {
        for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
            let s = kind.spec();
            let mut world = floor(Vec::new());
            let mut v = Vehicle::new(kind, Vec3::new(0.0, 0.0, 950.0), Quat::IDENTITY);
            run(&mut v, &mut world, NOTHING, 0.5);
            assert!(v.gear == 1 && (v.rev - IDLE).abs() < 0.02, "{kind:?} idling in {} at {}", v.gear, v.rev);
            // Flat out: up a gear at a time, each one pulling less than the
            // last, the revs never over the red line; in top, its top speed.
            let (mut gear, mut changes, mut t) = (1, Vec::new(), 0.0);
            let mut pulls = vec![0.0f32; s.gears.len()];
            while t < 40.0 {
                let before = v.speed();
                run(&mut v, &mut world, AHEAD, DT);
                t += DT;
                assert!(v.rev < 1.0 && v.gear >= gear && v.gear <= gear + 1, "{kind:?}: gear {} at {} revs", v.gear, v.rev);
                if v.gear != gear {
                    changes.push((t, before));
                    gear = v.gear;
                }
                let k = v.gear as usize - 1;
                pulls[k] = pulls[k].max((v.speed() - before) / DT);
            }
            assert_eq!(gear as usize, s.gears.len(), "{kind:?} changed at {changes:?}");
            assert!(pulls.windows(2).all(|p| p[1] < p[0]), "{kind:?} pulls {pulls:?}");
            assert!((v.speed() - s.top).abs() < 0.03 * s.top, "{kind:?} tops out at {} not {}", v.speed(), s.top);
            // To 100 km/h in a few seconds; the motorcycle first.
            let to_100 = changes.iter().map(|c| c.0).zip(changes.iter().map(|c| c.1)).find(|(_, v)| *v > 27.8).map(|c| c.0);
            eprintln!("{kind:?}: changes at {changes:.1?}, pulls {pulls:.1?}, past 100 km/h by {to_100:?}");
            // Let go: it slows, coming down through the gears to a stop.
            let mut t = 0.0;
            while v.speed() > 0.05 {
                let gear = v.gear;
                run(&mut v, &mut world, NOTHING, DT);
                t += DT;
                assert!(v.gear <= gear && v.gear >= 1 && t < 60.0, "{kind:?} coasting in {} at {} m/s", v.gear, v.speed());
            }
            assert_eq!(v.gear, 1, "{kind:?} stopped in gear {}", v.gear);
            // Back: reverse; ahead again, first.
            run(&mut v, &mut world, BRAKE, 1.5);
            assert!(v.gear == -1 && v.speed() < -1.0, "{kind:?} backing in {} at {}", v.gear, v.speed());
            run(&mut v, &mut world, AHEAD, 2.0);
            assert!(v.gear >= 1 && v.speed() > 1.0, "{kind:?} ahead again in {} at {}", v.gear, v.speed());
        }
        // The motorcycle's the quickest away, then the sedan, then the jeep
        // (which wins the first few metres).
        let time_to = |kind: Kind, speed: f32| {
            let mut world = floor(Vec::new());
            let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
            let mut t = 0.0;
            while v.speed() < speed && t < 60.0 {
                run(&mut v, &mut world, AHEAD, DT);
                t += DT;
            }
            t
        };
        let [bike, sedan, jeep] = [Kind::Motorcycle, Kind::Sedan, Kind::Jeep].map(|k| time_to(k, 25.0));
        assert!(bike < sedan && sedan < jeep && bike > 2.0 && jeep < 12.0, "to 90 km/h: {bike:.1} {sedan:.1} {jeep:.1} s");
        assert!(time_to(Kind::Jeep, 6.0) < time_to(Kind::Sedan, 6.0));
    }

    #[test]
    fn gears_changed_by_hand_stay_where_they_are_put() {
        let mut world = floor(Vec::new());
        let manual = Controls { manual: true, ..AHEAD };
        let s = Kind::Sedan.spec();
        // Left in first, it runs up to the red line and no faster.
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, manual, 6.0);
        assert!(v.gear == 1 && (v.speed() - s.gears[0]).abs() < 0.6 && v.rev > 0.9, "in {} at {} m/s, {} revs", v.gear, v.speed(), v.rev);
        // Up one: it pulls on; down again at speed, the engine holds it back.
        world.frame(&mut v, Controls { shift: 1, ..manual }, true);
        run(&mut v, &mut world, manual, 4.0);
        assert!(v.gear == 2 && v.speed() > s.gears[0] + 3.0, "in {} at {} m/s", v.gear, v.speed());
        // Pulling away in top: it does, slowly, the clutch slipping.
        let mut top = Vehicle::new(Kind::Sedan, Vec3::new(10.0, 0.0, 0.0), Quat::IDENTITY);
        for _ in 0..s.gears.len() {
            world.frame(&mut top, Controls { shift: 1, throttle: 0.0, ..manual }, true);
        }
        run(&mut top, &mut world, manual, 3.0);
        let mut first = Vehicle::new(Kind::Sedan, Vec3::new(20.0, 0.0, 0.0), Quat::IDENTITY);
        run(&mut first, &mut world, AHEAD, 3.0);
        assert!(top.gear as usize == s.gears.len() && top.speed() > 2.0 && top.speed() < 0.6 * first.speed(), "{} against {}", top.speed(), first.speed());
        // No further than the gears go.
        world.frame(&mut top, Controls { shift: 1, ..manual }, true);
        world.frame(&mut v, Controls { shift: -1, ..manual }, true);
        world.frame(&mut v, Controls { shift: -1, ..manual }, true);
        assert_eq!((top.gear as usize, v.gear), (s.gears.len(), 1));
    }

    /// A slope up from z = -5, `degrees` steep and 400 m wide (z up to -200).
    fn slope(degrees: f32) -> Vec<[Vec3; 3]> {
        let rise = degrees.to_radians().tan();
        let at = |x: f32, z: f32| Vec3::new(x, (-5.0 - z) * rise, z);
        let (a, b, c, d) = (at(-200.0, -5.0), at(200.0, -5.0), at(200.0, -200.0), at(-200.0, -200.0));
        vec![[a, b, c], [a, c, d]]
    }

    #[test]
    fn steep_slopes_spin_wheels_and_slide_parked_cars() {
        // From a standstill at the foot of the slope: how high each gets.
        let climb = |kind: Kind, degrees: f32| {
            let mut world = floor(slope(degrees));
            let mut v = Vehicle::new(kind, Vec3::new(0.0, 0.0, -1.0), Quat::IDENTITY);
            run(&mut v, &mut world, AHEAD, 6.0);
            v.pos.y
        };
        // All three get up 20°; the jeep, with all its wheels pulling, 35°,
        // where the sedan's spin.
        for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
            assert!(climb(kind, 20.0) > 6.0, "{kind:?} got {} m up 20°", climb(kind, 20.0));
        }
        let (sedan, jeep) = (climb(Kind::Sedan, 35.0), climb(Kind::Jeep, 35.0));
        assert!(jeep > 6.0 && sedan < 2.0, "up 35°: the jeep {jeep} m, the sedan {sedan} m");
        // Parked across a slope it stays; across one too steep it slides
        // down sideways.
        for (degrees, slides) in [(30.0f32, false), (50.0, true)] {
            let mut world = floor(slope(degrees));
            let rise = degrees.to_radians().tan();
            let mut v = Vehicle::new(Kind::Jeep, Vec3::new(0.0, 45.0 * rise + 0.3, -50.0), Quat::from_rotation_y(PI / 2.0));
            run(&mut v, &mut world, NOTHING, 1.5);
            let at = v.pos;
            run(&mut v, &mut world, NOTHING, 2.0);
            let slid = v.pos.distance(at);
            assert!(v.grounded || slides, "off the {degrees}° slope at {}", v.pos);
            assert_eq!(slid > 1.0, slides, "{degrees}°: slid {slid} m (from {at} to {})", v.pos);
            assert!(slides || slid < 0.05, "{degrees}°: crept {slid} m");
        }
    }

    #[test]
    fn tyres_only_hold_so_much() {
        // Going sideways fast (thrown, landed askew): it slides to a stop
        // over a second or so, not at once.
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, NOTHING, 0.5);
        v.vel = Vec3::X * 18.0;
        world.put(&mut v);
        let (mut t, mut most) = (0.0, 0.0f32);
        while v.vel.length() > 0.5 && t < 20.0 {
            run(&mut v, &mut world, NOTHING, DT);
            most = most.max(v.slide);
            t += DT;
        }
        assert!(v.ahead().distance(Vec3::NEG_Z) < 0.05 && v.grounded, "turned to {}", v.ahead());
        assert!((0.6..1.5).contains(&t) && (5.0..14.0).contains(&v.pos.x) && most > 15.0, "slid {} m in {t} s (sliding at {most})", v.pos.x);
        // Round a bend at speed it holds its line: little sliding. With the
        // handbrake pulled, the back steps out and it comes round further.
        let bend = |handbrake: bool| {
            let mut world = floor(Vec::new());
            let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
            run(&mut v, &mut world, AHEAD, 5.0);
            let (before, mut most) = (heading(&v), 0.0f32);
            for _ in 0..(1.0 / DT) as usize {
                world.frame(&mut v, Controls { steer: 1.0, handbrake, ..AHEAD }, true);
                most = most.max(v.slide);
            }
            let across = v.vel.dot(v.ahead().cross(Vec3::Y)).abs();
            (before - heading(&v), across, most, v.speed())
        };
        let (turned, across, slid, speed) = bend(false);
        assert!(slid < 2.5 && across < 2.5 && speed > 15.0, "sliding at {slid} ({across} across) round the bend at {speed}");
        let (pulled, _, skid, _) = bend(true);
        assert!(skid > 4.0 && pulled > turned * 1.2, "with the handbrake: turned {pulled} (not {turned}), sliding at {skid}");
        // Pulling away hard, the sedan's wheels spin a little; the jeep's don't.
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, Controls { boost: true, ..AHEAD }, 0.5);
        let mut world = floor(Vec::new());
        let mut jeep = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
        run(&mut jeep, &mut world, AHEAD, 0.5);
        assert!(v.slide > 0.5 && jeep.slide < 0.2, "spinning at {} and {}", v.slide, jeep.slide);
    }

    #[test]
    fn a_glancing_wall_turns_it_along_the_wall() {
        // A long wall along x = 6; coming at it at 30°.
        let mut world = floor(block(Vec3::new(6.0, 0.0, -400.0), Vec3::new(7.0, 3.0, 100.0)));
        for kind in [Kind::Sedan, Kind::Jeep] {
            let mut v = Vehicle::new(kind, Vec3::new(-12.0, 0.0, 0.0), Quat::from_rotation_y(-PI / 6.0));
            run(&mut v, &mut world, AHEAD, 4.0);
            // Along it now (heading -z, near enough), still going.
            let f = v.ahead();
            assert!(f.z < -0.95 && v.speed() > 8.0, "{kind:?} heading {f} at {} m/s", v.speed());
            assert!(v.pos.x < 6.0 && v.pos.x > 3.0 && v.pos.z < -30.0, "{kind:?} at {}", v.pos);
        }
    }

    #[test]
    fn what_it_rams_gives_way_by_its_weight() {
        // Into a crate in its way at 15 m/s: it hardly slows, and the crate
        // flies off.
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, NOTHING, 0.3);
        let cube = world.physics.add(physics::Shape::Box(Vec3::ONE), physics::Stuff::Crate, Vec3::new(0.0, 0.5, -6.0), Quat::IDENTITY);
        v.vel = Vec3::NEG_Z * 15.0;
        world.put(&mut v);
        let mut flung = 0.0f32;
        for _ in 0..30 {
            world.frame(&mut v, NOTHING, true);
            flung = flung.max(-world.physics.velocity_at(cube, world.physics.pose(cube).expect("there").0).z);
        }
        assert!(v.speed() > 12.5 && flung > 15.0, "going {} after, the crate {flung}", v.speed());
        // Into a parked car: they go on together, at about half the speed.
        let mut world = floor(Vec::new());
        let mut cars = [Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY), Vehicle::new(Kind::Sedan, Vec3::new(0.0, 0.0, -7.0), Quat::IDENTITY)];
        world.frames(&mut cars, NOTHING, 0.3);
        cars[0].vel = Vec3::NEG_Z * 15.0;
        world.put(&mut cars[0]);
        let (mut fastest, mut then) = (0.0f32, 0.0);
        for _ in 0..40 {
            world.frames(&mut cars, NOTHING, DT);
            if cars[1].speed() > fastest {
                (fastest, then) = (cars[1].speed(), cars[0].speed());
            }
        }
        assert!((5.0..11.0).contains(&fastest) && then < 10.0, "shoved to {fastest} m/s, the other at {then}");
        // Knocked on the corner, it's shoved and set turning.
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, NOTHING, 0.3);
        v.knock(Vec3::new(0.0, 0.6, -2.2), Vec3::X * 6.0);
        let before = heading(&v);
        run(&mut v, &mut world, NOTHING, 0.3);
        assert!(v.pos.x > 0.3 && heading(&v) < before - 0.1, "at {} turned {}", v.pos, heading(&v) - before);
    }

    #[test]
    fn water_drags_and_drowns_engines() {
        let speed = |water: f32| {
            let mut world = floor(Vec::new());
            world.world.water = water;
            let mut v = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
            run(&mut v, &mut world, AHEAD, 8.0);
            (v.speed(), v.rev)
        };
        let ((dry, _), (ford, _), (deep, revs)) = (speed(f32::NEG_INFINITY), speed(0.4), speed(1.6));
        assert!(dry > 20.0 && (3.0..0.6 * dry).contains(&ford), "dry {dry}, fording {ford}");
        assert!(deep < 0.05 && revs < 0.01, "in deep water {deep} m/s at {revs} revs");
        // The helicopter can't take off from under it, nor fly through it.
        let mut world = floor(Vec::new());
        world.world.water = 3.0;
        let mut v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, Controls { lift: 1.0, ..NOTHING }, 6.0);
        assert!(v.pos.y < 0.1 && v.rotor < 0.05, "at {} rotor {}", v.pos, v.rotor);
    }

    #[test]
    fn rotors_hit_what_they_reach() {
        let mut v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
        let who = Who::Creature(Entity::from_raw_u32(3).unwrap());
        let side = crate::enemies::Side::Enemy;
        let fly = |x: f32, y: f32| Hitbox { who, part: 0, side, a: Vec3::new(x, y, 0.0), b: Vec3::new(x, y, 0.0), r: 0.5 };
        // At the rotor's height within its reach; beyond it; under it.
        let boxes = [fly(3.0, 2.5), fly(6.0, 2.5), fly(3.0, 1.0)].map(|h| (h, Vec3::ZERO));
        assert!(v.strikes(&boxes).is_empty(), "the rotor's still");
        v.rotor = 1.0;
        let hits = v.strikes(&boxes);
        assert!(hits.len() == 1 && hits[0].0 == 0 && hits[0].1 > 30.0 && hits[0].2.x > 3.0, "{hits:?}");
        // Its tips stop at walls: it can't be flown into one, rotor first.
        let mut world = floor(block(Vec3::new(-30.0, 0.0, -40.5), Vec3::new(30.0, 30.0, -40.0)));
        let mut v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, Controls { lift: 1.0, ..NOTHING }, 4.0);
        run(&mut v, &mut world, AHEAD, 8.0);
        assert!(v.pos.z > -40.0 + ROTOR - 0.3 && v.pos.z < -30.0, "at {}", v.pos);
    }

    #[test]
    fn helicopters_sit_on_slopes_as_they_lie() {
        let mut world = floor(slope(15.0));
        let rise = 15f32.to_radians().tan();
        let mut v = Vehicle::new(Kind::Helicopter, Vec3::new(0.0, 45.0 * rise + 2.0, -50.0), Quat::IDENTITY);
        v.rotor = 1.0;
        for _ in 0..(6.0 / DT) as usize {
            world.frame(&mut v, Controls { lift: -1.0, ..NOTHING }, true);
        }
        let up = v.rot * Vec3::Y;
        let normal = Vec3::new(0.0, 1.0, rise).normalize();
        assert!(v.grounded && up.angle_between(normal) < 0.03, "lying {up}, the slope {normal}");
    }

    #[test]
    fn cars_climb_ramps_and_park_on_them() {
        // A 15° ramp up from z = -5 to -35, and level beyond.
        let slope = 15f32.to_radians().tan();
        let at = |x: f32, z: f32| Vec3::new(x, ((-5.0 - z).max(0.0) * slope).min(30.0 * slope), z);
        let mut tris = Vec::new();
        for (z0, z1) in [(-5.0, -35.0), (-35.0, -90.0)] {
            let (a, b, c, d) = (at(-10.0, z0), at(10.0, z0), at(10.0, z1), at(-10.0, z1));
            tris.extend([[a, b, c], [a, c, d]]);
        }
        let mut world = floor(tris);
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, AHEAD, 2.5);
        assert!(v.pos.z < -10.0 && v.pos.z > -30.0 && v.grounded, "at {}", v.pos);
        assert!((v.rot * Vec3::Y).y < 0.98, "not tilted with the ramp");
        // Let go on the slope: it stops, and stays.
        run(&mut v, &mut world, NOTHING, 3.0);
        let at = v.pos;
        run(&mut v, &mut world, NOTHING, 2.0);
        assert!(v.pos.distance(at) < 0.05, "rolled from {at} to {}", v.pos);
        // And on up to the top.
        let mut t = 0.0;
        while v.pos.z > -40.0 {
            run(&mut v, &mut world, AHEAD, DT);
            t += DT;
            assert!(t < 5.0, "only got to {}", v.pos);
        }
        assert!((v.pos.y - 30.0 * slope).abs() < 0.1, "at {}", v.pos);
    }

    /// A ledge: level ground at 0 where `x` < `edge` (or `z`, if `along`),
    /// 30 m above more of it.
    fn ledge(edge: f32, along: bool) -> Rig {
        let (lo, hi) = (Vec3::new(-100.0, -2.0, -100.0), Vec3::new(edge, 0.0, 100.0));
        let (lo, hi) = if along { (Vec3::new(-100.0, -2.0, edge), Vec3::new(100.0, 0.0, 100.0)) } else { (lo, hi) };
        let below = |x: f32, z: f32| Vec3::new(x, -30.0, z);
        let (a, b, c, d) = (below(-500.0, -500.0), below(500.0, -500.0), below(500.0, 500.0), below(-500.0, 500.0));
        let mut tris = block(lo, hi);
        tris.extend([[a, c, b], [a, d, c]]);
        Rig::new(tris)
    }

    #[test]
    fn upside_down_they_scrape_to_a_stop() {
        // Sliding along on its roof, it stops much sooner than rolling
        // along on its wheels.
        let coast = |rot: Quat, y: f32| {
            let mut world = floor(Vec::new());
            let mut v = Vehicle::new(Kind::Sedan, Vec3::new(0.0, y, 0.0), rot);
            run(&mut v, &mut world, NOTHING, 1.0);
            v.vel = Vec3::NEG_Z * 12.0;
            world.put(&mut v);
            run(&mut v, &mut world, NOTHING, 2.0);
            (v.vel.length(), -v.pos.z)
        };
        let (rolling, _) = coast(Quat::IDENTITY, 0.0);
        let (scraping, far) = coast(Quat::from_rotation_z(PI), 1.8);
        assert!(rolling > 5.0 && scraping < 0.3 && far < 10.0, "on its wheels {rolling} m/s, on its roof {scraping} m/s after {far} m");
    }

    #[test]
    fn half_off_an_edge_they_tip_over_it() {
        // Two wheels over the edge of a ledge: with its weight still over
        // the ledge it stays, leaning on its body; past it, it tips over and
        // falls.
        for (past, falls) in [(-0.3f32, false), (0.2, true)] {
            let mut world = ledge(0.0, false);
            let mut v = Vehicle::new(Kind::Sedan, Vec3::new(past, 0.0, 0.0), Quat::IDENTITY);
            run(&mut v, &mut world, NOTHING, 3.0);
            assert_eq!(v.pos.y < -5.0, falls, "{past} m past the edge, it ended at {} up {}", v.pos, v.rot * Vec3::Y);
        }
        // Driven off the side at an angle, it doesn't carry on as if on the
        // ground with the wheels still on it: it goes over.
        let mut world = ledge(0.0, false);
        let mut v = Vehicle::new(Kind::Jeep, Vec3::new(-6.0, 0.0, 0.0), Quat::from_rotation_y(-0.35));
        let mut t = 0.0;
        while v.pos.y > -5.0 {
            run(&mut v, &mut world, Controls { throttle: 0.4, ..AHEAD }, DT);
            t += DT;
            assert!(t < 10.0, "still up at {} (up {})", v.pos, v.rot * Vec3::Y);
        }
    }

    #[test]
    fn the_engine_drives_only_its_own_wheels() {
        // Beached on an edge, the front wheels over the drop: the sedan's
        // front wheels (the driven ones) spin in the air and it stays; the
        // jeep's back ones and the motorcycle's back one push them over.
        for (kind, goes) in [(Kind::Sedan, false), (Kind::Jeep, true), (Kind::Motorcycle, true)] {
            let edge = kind.spec().com.z - 0.4;
            let mut world = ledge(edge, true);
            let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
            run(&mut v, &mut world, NOTHING, 1.5);
            let at = v.pos;
            assert!(at.y > -1.0 && at.y < 0.0, "{kind:?} not beached: at {at}");
            run(&mut v, &mut world, AHEAD, 3.0);
            assert_eq!(v.pos.y < -5.0, goes, "{kind:?} went from {at} to {}", v.pos);
        }
    }

    #[test]
    fn crates_ride_on_vehicles_and_are_shoved_out_of_their_way() {
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, NOTHING, 0.5);
        let cube = |world: &mut Rig, at: Vec3| world.physics.add(physics::Shape::Box(Vec3::splat(0.8)), physics::Stuff::Crate, at, Quat::IDENTITY);
        // (On the back of its tub, behind the roll bar.)
        let (on, ahead) = (cube(&mut world, Vec3::new(0.0, 3.0, 1.3)), cube(&mut world, Vec3::new(0.0, 0.4, -6.0)));
        run(&mut v, &mut world, NOTHING, 1.5);
        let at = |world: &Rig, b| world.physics.pose(b).expect("there").0;
        let top = v.pos.y + 1.4 + 0.4;
        assert!((at(&world, on).y - top).abs() < 0.05, "the crate on it at {}, not {top}", at(&world, on));
        // Driven off: the one on it rides along, and isn't thrown off; the
        // one ahead is pushed along in front.
        let mut fastest = 0.0f32;
        for _ in 0..(2.5 / DT) as usize {
            world.frame(&mut v, Controls { throttle: 0.4, ..AHEAD }, true);
            fastest = fastest.max(world.physics.velocity_at(on, at(&world, on)).y.abs());
        }
        let rode = at(&world, on) - v.pos;
        assert!(fastest < 2.0 && rode.z.abs() < 1.5 && (rode.y - 1.8).abs() < 0.1, "the crate on it is {rode} from it, at up to {fastest} m/s");
        let nose = at(&world, ahead).z - (v.pos.z - 2.05);
        assert!(nose < -0.3 && at(&world, ahead).z < -8.0, "the crate in its way is {nose} from its nose, at {}", at(&world, ahead));
    }

    #[test]
    fn sticky_wheels_hold_to_walls() {
        // Put on the face of a wall, its wheels against it: it falls off,
        // unless they're pulling towards it hard enough.
        for stick in [0.0, 0.3, 1.0] {
            let below = Vec3::new(0.0, -30.0, 0.0);
            let mut tris = block(Vec3::new(0.0, -30.0, -50.0), Vec3::new(10.0, 20.0, 50.0));
            tris.extend(block(below - Vec3::new(100.0, 1.0, 100.0), below + Vec3::new(100.0, 0.0, 100.0)));
            let mut world = Rig::new(tris);
            let mut v = Vehicle::new(Kind::Jeep, Vec3::new(0.0, 10.0, 0.0), Quat::from_rotation_z(PI / 2.0));
            run(&mut v, &mut world, Controls { stick, ..NOTHING }, 2.0);
            assert_eq!(v.pos.y > 9.0, stick == 1.0, "sticking {stick}: at {}", v.pos);
            if stick == 1.0 {
                // And drives along it.
                run(&mut v, &mut world, Controls { stick, ..AHEAD }, 2.0);
                assert!(v.pos.z < -10.0 && v.pos.y > 7.0 && v.pos.x.abs() < 0.2, "drove to {}", v.pos);
            }
        }
    }

    /// Which way it faces, as an angle about y.
    fn heading(v: &Vehicle) -> f32 {
        let f = v.ahead();
        (-f.x).atan2(-f.z)
    }

    #[test]
    fn in_the_air_they_keep_turning() {
        // Thrown up spinning: it keeps spinning about its middle, which
        // falls straight down; down, it lands on its wheels.
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Sedan, Vec3::new(0.0, 30.0, 0.0), Quat::IDENTITY);
        v.ang = Vec3::new(0.0, 1.5, 0.0);
        let mid = |v: &Vehicle| v.pos + v.rot * v.spec().middle();
        let start = mid(&v);
        run(&mut v, &mut world, NOTHING, 0.5);
        assert!((heading(&v) - 0.75).abs() < 0.05, "turned {}", heading(&v));
        assert!(Vec2::new(mid(&v).x - start.x, mid(&v).z - start.z).length() < 0.01, "its middle moved to {}", mid(&v));
        run(&mut v, &mut world, NOTHING, 4.0);
        assert!(v.grounded && (v.rot * Vec3::Y).y > 0.99, "landed {:?}", v.rot);
        // Turning on the ground, then off the edge of it: on turning.
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, AHEAD, 2.0);
        run(&mut v, &mut world, Controls { steer: 1.0, ..AHEAD }, 1.0);
        let rate = v.turning;
        assert!(rate < -0.2 && (v.ang.y - rate).abs() < 0.05, "turning {rate}, spinning {}", v.ang);
        v.pos.y += 8.0;
        world.put(&mut v);
        let before = heading(&v);
        run(&mut v, &mut world, NOTHING, 0.3);
        let turned = heading(&v) - before;
        assert!(!v.grounded && (turned - rate * 0.3).abs() < 0.05, "turned {turned} in the air, at {rate} before");
    }

    #[test]
    fn each_wheel_turns_as_it_rolls_spins_or_is_held() {
        // Rolling along: every wheel turning as fast as it goes over the
        // ground (the sedan's are 0.34 m: v / r).
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, AHEAD, 3.0);
        run(&mut v, &mut world, NOTHING, 0.5);
        let rate = v.speed() / 0.34;
        assert!(v.speed() > 8.0 && v.spins.iter().all(|s| (s - rate).abs() < 0.05 * rate), "{:?} at {} m/s", v.spins, v.speed());
        let before = v.rolled;
        run(&mut v, &mut world, NOTHING, 0.1);
        assert!((0..4).all(|k| v.rolled[k] > before[k] + 0.05 * rate), "{:?} from {before:?}", v.rolled);
        // The handbrake locks the back ones: they slide, not turning; the
        // front ones roll on.
        run(&mut v, &mut world, Controls { handbrake: true, ..NOTHING }, 0.2);
        assert!(v.speed() > 4.0 && v.spins[2] == 0.0 && v.spins[3] == 0.0 && v.spins[0] > 0.5 * v.speed() / 0.34, "{:?} at {} m/s", v.spins, v.speed());
        // Off the ground with the throttle down: the wheels the engine
        // drives (the sedan's front ones) spin up; the back ones don't.
        let mut v = Vehicle::new(Kind::Sedan, Vec3::new(0.0, 40.0, 0.0), Quat::IDENTITY);
        world.put(&mut v);
        run(&mut v, &mut world, AHEAD, 0.6);
        assert!(!v.grounded && v.spins[0] > 15.0 && v.spins[1] > 15.0 && v.spins[2].abs() < 0.1 && v.rolled[0] > 3.0 && v.rolled[2].abs() < 0.1, "{:?}", v.spins);
        // Let go, they turn on, slowing only little by little; braked, they stop.
        let fast = v.spins[0];
        run(&mut v, &mut world, NOTHING, 0.3);
        assert!(!v.grounded && v.spins[0] > 0.8 * fast && v.spins[0] < fast, "{} from {fast}", v.spins[0]);
        run(&mut v, &mut world, BRAKE, 0.3);
        assert!(!v.grounded && v.spins[0].abs() < 0.05 * fast, "{}", v.spins[0]);
        // Driving off an edge at speed, they're still turning in the air.
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, AHEAD, 3.0);
        let rate = v.spins[2];
        v.pos.y += 30.0;
        world.put(&mut v);
        run(&mut v, &mut world, NOTHING, 0.2);
        assert!(!v.grounded && rate > 10.0 && v.spins.iter().all(|s| *s > 0.8 * rate), "{:?} from {rate}", v.spins);
    }

    #[test]
    fn the_tail_rotor_turns_evenly_all_the_way_round() {
        // The main rotor's turn is kept within so many turns; the tail
        // rotor's is that times [`TAIL`]: where the one wraps round, the
        // other must come round whole too, not jump.
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, NOTHING, 3.0);
        let tail = |v: &Vehicle| Quat::from_rotation_x(v.spin * TAIL);
        let (mut last, mut wrapped) = ((v.spin, tail(&v)), false);
        for _ in 0..600 {
            world.frame(&mut v, NOTHING, true);
            let turned = last.1.angle_between(tail(&v));
            assert!((turned - v.rotor * 28.0 * DT * TAIL).abs() < 0.02, "the tail rotor turned {turned} in a frame at {}", v.rotor);
            wrapped |= v.spin < last.0;
            last = (v.spin, tail(&v));
        }
        assert!(wrapped && v.rotor > 0.99);
    }

    #[test]
    fn upside_down_they_stay_until_turned_back_over() {
        for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
            let mut world = floor(Vec::new());
            let mut v = Vehicle::new(kind, Vec3::new(0.0, 2.5, 0.0), Quat::from_rotation_z(PI * 0.97));
            // Left alone, it lies there (the motorcycle on its side).
            run(&mut v, &mut world, NOTHING, 4.0);
            assert!(v.overturned() && (v.rot * Vec3::Y).y < 0.1, "{kind:?} up {}", v.rot * Vec3::Y);
            v.flip();
            let mut t = 0.0;
            while !(v.grounded && (v.rot * Vec3::Y).y > 0.95) {
                run(&mut v, &mut world, NOTHING, DT);
                t += DT;
                assert!(t < 8.0, "{kind:?} still upset at {} up {}", v.pos, v.rot * Vec3::Y);
            }
            run(&mut v, &mut world, NOTHING, 2.0);
            assert!(v.pos.y.abs() < 0.05 && v.vel.length() < 0.1, "{kind:?} at {}", v.pos);
            assert!(!v.overturned() && !v.flipping(), "{kind:?} still flipping");
        }
    }

    #[test]
    fn the_jeeps_cage_box_follows_its_roof() {
        // The top of its upper box along the grille roof's rails, as drawn:
        // lower at the windscreen's frame than at the roll bar.
        let cage = JEEP.boxes[1];
        let top = |z: f32| {
            // (Where the box's top face is over z.)
            let up = cage.turn * Vec3::Y;
            let on = cage.at + up * cage.half.y;
            on.y - (z - on.z) * up.z / up.y
        };
        for (z, rail) in [(screen(0.0, 2.0).z, 2.0f32 + 0.033), (0.62, 2.05 + 0.04)] {
            assert!((top(z) - rail).abs() < 0.03, "top {} over z {z}, rail at {rail}", top(z));
        }
        // Standing on the roof at its front, the player stands as high as it
        // is there.
        let v = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
        let mut world = floor(Vec::new()).world;
        world.boxes_mut().extend(v.boxes());
        let mut p = Player::default();
        p.pos = Vec3::new(0.0, 3.5, -0.6);
        let settings = PlayerSettings::default();
        for _ in 0..120 {
            player::step(&mut p, &mut world, &settings, player::MoveInput::default(), DT);
        }
        let feet = p.pos.y - HALF - RADIUS;
        assert!(p.grounded && (feet - top(-0.6)).abs() < 0.05, "feet at {feet}, roof at {}", top(-0.6));
    }

    #[test]
    fn they_turn_faster_at_speed_with_more_grip() {
        // Flat out round a bend for a second: how far round it gets.
        let turned = |grip: f32| {
            let mut world = floor(Vec::new());
            let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
            let fast = Controls { handling: Handling { grip, ..Handling::DEFAULT }, ..AHEAD };
            run(&mut v, &mut world, fast, 5.0);
            let (speed, before) = (v.speed(), heading(&v));
            run(&mut v, &mut world, Controls { steer: 1.0, ..fast }, 1.0);
            (before - heading(&v), speed)
        };
        let (slow, speed) = turned(10.0);
        let (fast, _) = turned(Handling::DEFAULT.grip);
        let (faster, _) = turned(40.0);
        assert!(speed > 20.0 && fast > slow * 1.6 && faster > fast * 1.3, "at {speed} m/s: {slow} {fast} {faster} rad");
    }

    #[test]
    fn steering_by_the_camera_brings_the_nose_round_to_it() {
        for (kind, look) in [(Kind::Sedan, 1.2f32), (Kind::Sedan, -2.5), (Kind::Motorcycle, 2.0), (Kind::Helicopter, -1.5)] {
            let mut world = floor(Vec::new());
            let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
            let lift = if kind == Kind::Helicopter { 1.0 } else { 0.0 };
            run(&mut v, &mut world, Controls { lift, ..NOTHING }, 3.0);
            let mut worst: f32 = 0.0;
            for k in 0..(8.0 / DT) as usize {
                let c = Controls { steer: v.steer_toward(look), lift: 0.0, ..AHEAD };
                world.frame(&mut v, c, true);
                let off = (look - heading(&v) + PI).rem_euclid(TAU) - PI;
                if k as f32 * DT > 5.0 {
                    worst = worst.max(off.abs());
                }
            }
            assert!(worst < 0.05, "{kind:?} looking {look}: still {worst} rad off, heading {}", heading(&v));
        }
    }

    #[test]
    fn helicopters_take_off_hover_fly_and_land() {
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
        // Spinning up on the ground, it stays put.
        run(&mut v, &mut world, NOTHING, 3.0);
        assert!(v.grounded && v.pos.y.abs() < 0.02 && v.rotor > 0.99, "at {} rotor {}", v.pos, v.rotor);
        run(&mut v, &mut world, Controls { lift: 1.0, ..NOTHING }, 2.0);
        assert!(v.pos.y > 6.0 && !v.grounded, "only up to {}", v.pos.y);
        // Left alone, it hovers.
        run(&mut v, &mut world, NOTHING, 2.0);
        let high = v.pos.y;
        run(&mut v, &mut world, NOTHING, 2.0);
        assert!((v.pos.y - high).abs() < 0.3, "drifted from {high} to {}", v.pos.y);
        // Ahead, nose down; then turning right.
        run(&mut v, &mut world, AHEAD, 4.0);
        assert!(v.pos.z < -40.0 && (v.pos.y - high).abs() < 1.0 && v.tilt.x < -0.05, "at {} tilt {}", v.pos, v.tilt);
        run(&mut v, &mut world, Controls { steer: 1.0, ..AHEAD }, 1.0);
        assert!(v.ahead().x > 0.5, "heading {}", v.ahead());
        // Down to land.
        let mut t = 0.0;
        while !v.grounded {
            run(&mut v, &mut world, Controls { lift: -1.0, ..NOTHING }, DT);
            t += DT;
            assert!(t < 8.0, "still up at {}", v.pos);
        }
        run(&mut v, &mut world, NOTHING, 1.0);
        assert!(v.pos.y.abs() < 0.02 && v.vel.length() < 0.3, "landed at {} going {}", v.pos, v.vel);
        // Empty, high up: the rotor winds down and it drops.
        let mut v = Vehicle::new(Kind::Helicopter, Vec3::new(0.0, 30.0, 0.0), Quat::IDENTITY);
        v.rotor = 1.0;
        for _ in 0..(12.0 / DT) as usize {
            world.frame(&mut v, NOTHING, false);
        }
        assert!(v.grounded && v.pos.y.abs() < 0.05 && v.rotor < 0.01, "at {} rotor {}", v.pos, v.rotor);
    }

    /// `seconds` of a creature driving `v` to stop short of `to` (none: to
    /// stop), as `a` has its driving gone, as [`drive`] has it (the
    /// arthropod's facing its yaw): true once it's there (near it, and
    /// still), as soon as it is.
    fn chauffeur(v: &mut Vehicle, rig: &mut Rig, to: Option<Vec3>, a: &mut Autopilot, seconds: f32) -> bool {
        for _ in 0..(seconds / DT) as usize {
            if v.kind.walks() {
                v.facing = v.yaw();
            }
            let goal = to.map(|at| Goal { at, vel: Vec3::ZERO, how: Approach::Stop(ARRIVE.0) });
            let mut c = v.autopilot(&mut rig.world, goal, &[], a, DT);
            c.handling = Handling::DEFAULT;
            rig.frame(v, c, true);
            // (The helicopter lands well short of it, clear of its rotor.)
            let near = to.is_some_and(|to| (to - v.pos).xz().length() < ARRIVE.0 * if v.kind == Kind::Helicopter { 3.5 } else { 1.5 });
            if near && v.vel.length() < 0.3 && v.grounded {
                return true;
            }
        }
        false
    }

    #[test]
    fn creatures_drive_each_kind_where_they_mean_to_and_stop_there() {
        // Off behind it and to its right (the helicopter's further: it's
        // got to take off and land).
        for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep, Kind::Helicopter, Kind::Arthropod] {
            let mut rig = floor(Vec::new());
            let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
            let to = Vec3::new(40.0, 0.0, 30.0) * if kind == Kind::Helicopter { 2.0 } else { 1.0 };
            let mut a = Autopilot::default();
            // (The arthropod unfolds first, stood still.)
            let there = chauffeur(&mut v, &mut rig, Some(to), &mut a, 45.0);
            assert!(there && !a.beaten, "{kind:?} at {} going {} (from {to})", v.pos, v.vel);
            // (Not on top of it: the helicopter's rotor would hit it.)
            let short = (to - v.pos).xz().length();
            assert!(kind != Kind::Helicopter || short > ROTOR + 4.0, "landed {short} m from it");
            // Asked to stop, it stays stopped (the helicopter on the ground).
            chauffeur(&mut v, &mut rig, None, &mut a, 2.0);
            let at = v.pos;
            chauffeur(&mut v, &mut rig, None, &mut a, 2.0);
            // (The arthropod stands on its legs.)
            let low = v.pos.y < if kind.walks() { STANCE.1 + 0.2 } else { 0.3 };
            assert!(v.pos.distance(at) < 0.1 && v.grounded && low, "{kind:?} went on from {at} to {}", v.pos);
        }
    }

    /// `seconds` of a creature driving `v` as `goal` says, keeping clear of
    /// those at `clear`, `each` told how it is after every frame.
    fn drive_for(v: &mut Vehicle, rig: &mut Rig, goal: Goal, clear: &[(Vec3, f32)], a: &mut Autopilot, seconds: f32, mut each: impl FnMut(&Vehicle, &Autopilot)) {
        for _ in 0..(seconds / DT) as usize {
            let mut c = v.autopilot(&mut rig.world, Some(goal), clear, a, DT);
            c.handling = Handling::DEFAULT;
            rig.frame(v, c, true);
            each(v, a);
        }
    }

    /// How near `v`'s boxes come to someone standing at `at` (their feet).
    fn gap(v: &Vehicle, at: Vec3) -> f32 {
        v.boxes().map(|b| closest_segment_box(at, at + Vec3::Y * 1.6, &b)).map(|(p, q)| p.distance(q)).fold(f32::INFINITY, f32::min)
    }

    #[test]
    fn creatures_run_down_whoever_theyre_after_and_go_round_their_own() {
        for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
            // Someone standing 40 m off: into them fast enough to hurt, on
            // past, round and back again; so many goes and it gives up.
            let mut rig = floor(Vec::new());
            let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
            let mut a = Autopilot::default();
            let them = Vec3::new(10.0, 0.0, -40.0);
            let goal = Goal { at: them, vel: Vec3::ZERO, how: Approach::Ram };
            let mut hits: Vec<f32> = Vec::new();
            let mut on = false;
            drive_for(&mut v, &mut rig, goal, &[], &mut a, 60.0, |v, a| {
                let near = gap(v, them);
                if near < 0.4 && !on && !a.beaten {
                    hits.push(v.vel.length());
                }
                on = near < 0.4;
            });
            assert!(a.beaten && hits.len() >= 2, "{kind:?}: {} goes, hit {hits:?}", a.passes);
            assert!(hits.iter().all(|s| *s > crate::gravity::CRUSH && *s < RAM + 2.0), "{kind:?}: hit at {hits:?} m/s");
        }
        // Someone of its own standing in its way: round them, not into them,
        // on to where it's going.
        let mut rig = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        let mut a = Autopilot::default();
        let friend = Vec3::new(0.3, 0.0, -25.0);
        let goal = Goal { at: Vec3::new(0.0, 0.0, -70.0), vel: Vec3::ZERO, how: Approach::Stop(ARRIVE.0) };
        let mut nearest = f32::INFINITY;
        drive_for(&mut v, &mut rig, goal, &[(friend + Vec3::Y * 0.9, RADIUS)], &mut a, 30.0, |v, _| {
            nearest = nearest.min(gap(v, friend));
        });
        assert!(nearest > 0.5 && (goal.at - v.pos).xz().length() < ARRIVE.0 * 1.5, "came within {nearest} m of them, ended at {}", v.pos);
    }

    #[test]
    fn creatures_drive_round_a_wall_in_their_way_but_not_off_an_edge() {
        let wall = block(Vec3::new(-10.0, 0.0, -21.0), Vec3::new(10.0, 3.0, -20.0));
        for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
            let mut rig = floor(wall.clone());
            let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
            let mut a = Autopilot::default();
            let to = Vec3::new(0.0, 0.0, -50.0);
            assert!(chauffeur(&mut v, &mut rig, Some(to), &mut a, 60.0) && !a.beaten, "{kind:?} at {} beaten {}", v.pos, a.beaten);
        }
        // A skateboard round a curb, a ledge and a rail in its way (lower
        // than a car's nose feels for walls; the rail over its deck), its
        // rider never thrown off.
        for (top, kerb) in [(0.15, "curb"), (0.45, "ledge"), (0.5, "rail")] {
            let low = top - if kerb == "rail" { 0.08 } else { top };
            let mut rig = floor(block(Vec3::new(-3.0, low, -21.0), Vec3::new(3.0, top, -20.0)));
            let mut v = Vehicle::new(Kind::Skateboard, Vec3::ZERO, Quat::IDENTITY);
            let mut a = Autopilot::default();
            let to = Some(Vec3::new(0.0, 0.0, -40.0));
            let (mut thrown, mut there) = (None, false);
            for _ in 0..(30.0 / DT) as usize {
                there = chauffeur(&mut v, &mut rig, to, &mut a, DT);
                thrown = thrown.or(v.bails(&mut rig.world).map(|_| v.pos));
                if there {
                    break;
                }
            }
            assert!(there && thrown.is_none() && !a.beaten, "{kerb}: thrown off at {thrown:?}, at {}", v.pos);
        }
        // Over an edge (the ground ends 20 m ahead): it stops short of it,
        // backs and tries again, and gives up.
        let mut rig = ledge(-20.0, true);
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        let mut a = Autopilot::default();
        chauffeur(&mut v, &mut rig, Some(Vec3::new(0.0, 0.0, -60.0)), &mut a, 60.0);
        assert!(a.beaten && v.pos.y > -0.2 && v.pos.z > -19.0, "at {} beaten {}", v.pos, a.beaten);
    }

    /// `v` (an arthropod) driven for `seconds`, asked to do `c`, eprinting
    /// where it is now and then if `log`.
    fn walk(v: &mut Vehicle, world: &mut Rig, c: Controls, seconds: f32, log: bool) {
        for k in 0..(seconds / DT).round() as usize {
            world.frame(v, c, true);
            if log && k % 15 == 0 {
                eprintln!("at {:.2} up {:.2} ahead {:.2} height {:.2} held {} vel {:.2}", v.pos, v.rot * Vec3::Y, v.ahead(), v.height, v.grounded, v.vel);
            }
        }
    }

    #[test]
    fn the_arthropods_fittings_sit_on_its_shell() {
        // Its spotlights, eyes and turrets' sockets on its front (where a
        // line straight ahead through them leaves the shell), and its legs'
        // hips under its belly's edge (out from its middle).
        let pod = shell();
        let on = |at: Vec3, from: Vec3, dir: Vec3| pod.exit(from, dir, 0.0).distance(at);
        let ahead = |p: Vec3| p * Vec3::new(1.0, 1.0, 0.0);
        for (name, at) in [("spotlight", SPOTS[1]), ("eye", EYES[1])] {
            assert!(on(at, ahead(at), Vec3::NEG_Z) < 2e-3, "{name} at {at}, the shell at {}", pod.exit(ahead(at), Vec3::NEG_Z, 0.0));
        }
        // (A turret's ball stands out a little from the shell.)
        let skin = TURRETS[1] - pod.exit_normal(ahead(TURRETS[1]), Vec3::NEG_Z) * 0.035;
        assert!(on(skin, ahead(skin), Vec3::NEG_Z) < 2e-3, "turret at {}, the shell under it at {}", TURRETS[1], pod.exit(ahead(skin), Vec3::NEG_Z, 0.0));
        let bulb = SPOTS[1] + pod.exit_normal(ahead(SPOTS[1]), Vec3::NEG_Z) * 0.025;
        assert!(bulb.distance(SPOTLIGHTS[1]) < 2e-3, "bulb at {}, not {bulb}", SPOTLIGHTS[1]);
        // (A leg's hinged at the end of a stub standing out from the shell.)
        for (k, &(hip, ..)) in LEGS.iter().enumerate() {
            let out = (hip * Vec3::new(1.0, 0.0, 1.0)).normalize();
            let base = hip - out * COXA;
            assert!(on(base, Vec3::Y * hip.y, out) < 2e-3, "hip {k} at {hip}, the shell at {}", pod.exit(Vec3::Y * hip.y, out, 0.0));
        }
    }

    #[test]
    fn the_arthropods_legs_keep_up_steadily_rather_than_overreach() {
        // Walking every way (and turning), low down, as high as it starts and
        // as high as it goes, level and tilted after its driver looking right
        // up or right down: no foot planted is ever further from its hip than
        // its leg reaches, nor any left hanging, nor stood on beyond its
        // joints' reach a moment longer than it takes to step off (a frame).
        // It walks as fast as it's
        // asked, steadily: the higher it stands, the shorter and quicker its
        // steps. Running (Shift), as high as it goes, its feet can't keep up
        // with it going ahead, and it goes slower, but steadily so.
        let fast = |c: &Controls| WALK.0 * if c.throttle < 0.0 { WALK.1 } else if c.throttle == 0.0 { WALK.2 } else { 1.0 } * if c.boost { WALK.3 } else { 1.0 };
        let turning = Controls { turn: 1.0, ..NOTHING };
        let mut wrong = Vec::new();
        for stance in [STANCE.0, STANCE.1, STANCE.2] {
            for look in [0.0, 1.5, -1.5] {
                for c in [AHEAD, Controls { boost: true, ..AHEAD }, Controls { steer: 1.0, ..NOTHING }, Controls { steer: 1.0, boost: true, ..NOTHING }, BRAKE, turning] {
                    let c = Controls { pitch: look, ..c };
                    let mut world = floor(Vec::new());
                    let mut v = Vehicle::new(Kind::Arthropod, Vec3::ZERO, Quat::IDENTITY);
                    v.stance = stance;
                    walk(&mut v, &mut world, Controls { pitch: look, ..NOTHING }, 2.5, false);
                    let (mut speeds, mut worst, mut hanging, from) = (Vec::new(), 0.0f32, 0, v.pos);
                    let (mut bent, mut longest) = ([0; 6], 0);
                    for k in 0..240 {
                        world.frame(&mut v, c, true);
                        if k >= 120 {
                            speeds.push(v.vel.length());
                        }
                        for (k, foot) in v.feet.iter().enumerate() {
                            if foot.planted && foot.step.is_none() {
                                worst = worst.max(foot.at.distance(v.pos + v.rot * leg(k).0));
                            }
                            hanging += (!foot.planted && foot.step.is_none()) as usize;
                            bent[k] = if foot.planted && foot.step.is_none() && !jointed(&v, k) { bent[k] + 1 } else { 0 };
                            longest = longest.max(bent[k]);
                        }
                    }
                    let speed = speeds.iter().sum::<f32>() / speeds.len() as f32;
                    let swing = speeds.iter().map(|s| (s - speed).abs()).fold(0.0, f32::max);
                    let label = format!("stance {stance}, looking {look}, {c:?}");
                    if worst > THIGH + SHIN - LEG_SPARE.0 + 0.01 || hanging > 0 || longest > 1 {
                        wrong.push(format!("{label}: a foot {worst} m from its hip, {hanging} hanging, one beyond its joints {longest} frames running"));
                    } else if c.turn != 0.0 {
                        if v.pos.distance(from) > 0.5 {
                            wrong.push(format!("{label}: wandered to {}", v.pos));
                        }
                    } else if swing > 0.05 {
                        wrong.push(format!("{label}: going {speed}, give or take {swing}"));
                    } else if stance == STANCE.2 && look == 0.0 && c.boost && c.throttle > 0.0 {
                        if speed > fast(&c) - 0.5 || speed < fast(&c) * 0.6 {
                            wrong.push(format!("{label}: going {speed}"));
                        }
                    } else if !c.boost && (speed - fast(&c)).abs() > 0.05 {
                        wrong.push(format!("{label}: going {speed}"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn the_arthropods_legs_bend_only_as_their_joints_let_them() {
        // Every leg, its foot anywhere round its hip: where its joints let it
        // reach, its thigh and shin as long as they are, the thigh no further
        // round from its stub than its cone, the knee folded no tighter than
        // it goes and bent up (and out), never down nor in under; as drawn,
        // reaching anywhere, its thigh never out of its cone nor its knee
        // folded back further than it goes. And as it lies
        // folded, and stands at every height, every foot where they let it.
        let mut reached = 0;
        for k in 0..6 {
            let (hip, out) = (leg(k).0, coxa(k));
            for x in -12..=12 {
                for y in -12..=6 {
                    for z in -12..=12 {
                        let foot = hip + Vec3::new(x as f32, y as f32, z as f32) * 0.25;
                        let (upper, lower) = leg_pose(k, foot);
                        let (thigh, shin) = (upper.rotation * Vec3::Z, lower.rotation * Vec3::Z);
                        let drawn = (thigh.angle_between(out), PI - thigh.angle_between(shin));
                        assert!(drawn.0 < HIP_CONE + 1e-3 && drawn.1 > KNEE.0 - 1e-3, "leg {k} drawn reaching {foot}: its thigh {} rad round, its knee folded to {} rad", drawn.0, drawn.1);
                        let Some(knee) = bend(hip, foot, out, Vec3::Y) else { continue };
                        reached += 1;
                        let (thigh, shin) = (knee - hip, foot - knee);
                        let way = (foot - hip).normalize();
                        let lift = (Vec3::Y + out - way * (Vec3::Y + out).dot(way)).normalize_or_zero();
                        let off = knee - hip - way * (knee - hip).dot(way);
                        let side = if off.length() < 1e-3 || lift == Vec3::ZERO { 0.0 } else { off.angle_between(lift) };
                        assert!((thigh.length() - THIGH).abs() < 1e-3 && (shin.length() - SHIN).abs() < 1e-3, "leg {k} reaching {foot}: {thigh} {shin}");
                        assert!(thigh.angle_between(out) < HIP_CONE + 1e-3, "leg {k} reaching {foot}: its thigh {} rad round", thigh.angle_between(out));
                        assert!(PI - thigh.angle_between(shin) > KNEE.0 - 1e-3 && side < KNEE.1 + 1e-3, "leg {k} reaching {foot}: its knee folded to {} rad, {side} round", PI - thigh.angle_between(shin));
                    }
                }
            }
            let (_, stand, folded) = leg(k);
            for (rest, low) in [(folded, 0.0), (stand, STANCE.0), (stand, STANCE.1), (stand, STANCE.2)] {
                assert!(bend(hip, Vec3::new(rest.x, -low, rest.y), out, Vec3::Y).is_some(), "leg {k} resting at {rest} {low} m down");
            }
        }
        assert!(reached > 10_000, "only {reached} places reached");
    }

    #[test]
    fn the_arthropod_keeps_its_legs_some_length_spare() {
        // As high as it goes, tilted right up or right down after where its
        // driver looks: held lower, each hip no further over the ground than
        // leaves its leg its spare, reaching down as its joints let it (its
        // stub tilted up or down with it: [`deepest`]), the most stretched
        // just so; every foot down, where its joints let it reach. Level
        // again, as high as it goes again.
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Arthropod, Vec3::ZERO, Quat::IDENTITY);
        v.stance = STANCE.2;
        for look in [1.5, -1.5, 0.0] {
            walk(&mut v, &mut world, Controls { pitch: look, ..NOTHING }, 2.5, false);
            let spare = (0..6).map(|k| deepest((v.rot * coxa(k)).y) - LEG_SPARE.3 - (v.pos + v.rot * leg(k).0).y).fold(f32::MAX, f32::min);
            let level = (v.untilt(v.pos, v.rot).0.y - STANCE.2).abs() < 0.05;
            assert!(spare > -0.02 && (look == 0.0 || spare < 0.05) && (look != 0.0 || level), "looking {look}: {spare} m to spare, at {}", v.pos);
            assert!((0..6).all(|k| v.feet[k].planted && jointed(&v, k)), "looking {look}: {:?}", v.feet);
        }
    }

    #[test]
    fn the_arthropods_feet_find_footing_round_an_edge_and_over_a_wall() {
        // Over the end of a block (5 m high, its end at z = -4) and down its
        // face; and up walls (thin to thick, low and high, their near face at
        // z = -6), over their tops and down their far sides: no foot's left
        // hanging in the air more than a moment (8 frames) with anything its
        // joints let it reach to stand on (those past an edge swing down
        // round it onto the face beyond, or the top, or the far side, or
        // reach out from the hip for it), nor planted further than its leg
        // reaches, nor stood on beyond its joints' reach a moment longer than
        // it takes to step off (a frame); and it's round each within 7 s, and
        // round them all as soon as it was with its feet left hanging there
        // (2030 frames: coming round, it turns over more than it walks, and
        // its feet don't hold it back).
        let mut ways = vec![("the end of a block".to_string(), block(Vec3::new(-10.0, 0.0, -4.0), Vec3::new(10.0, 5.0, 10.0)), Vec3::new(0.0, 5.0, 0.0))];
        for (thick, high) in [(0.3, 3.5), (0.3, 6.0), (0.5, 3.5), (0.5, 6.0), (4.0, 3.5), (4.0, 6.0)] {
            ways.push((format!("a wall {thick} m thick, {high} m high"), block(Vec3::new(-10.0, 0.0, -6.0 - thick), Vec3::new(10.0, high, -6.0)), Vec3::ZERO));
        }
        let (mut wrong, mut took) = (Vec::new(), 0);
        for (name, tris, from) in ways {
            let mut world = floor(tris);
            let mut v = Vehicle::new(Kind::Arthropod, from, Quat::IDENTITY);
            walk(&mut v, &mut world, NOTHING, 2.0, false);
            let far = if from.y > 0.0 { -6.0 } else { -6.0 - (v.pos.z - from.z).abs() };
            let (mut hanging, mut worst, mut round) = (0, 0.0f32, None);
            let (mut bent, mut longest, mut hung) = ([0; 6], 0, [0; 6]);
            for k in 0..480 {
                world.frame(&mut v, AHEAD, true);
                for (j, foot) in v.feet.iter().enumerate() {
                    hung[j] = if !foot.planted && foot.step.is_none() && footing(&v, &world, j) { hung[j] + 1 } else { 0 };
                    hanging = hanging.max(hung[j]);
                    if foot.planted && foot.step.is_none() {
                        worst = worst.max(foot.at.distance(v.pos + v.rot * leg(j).0));
                    }
                    bent[j] = if foot.planted && foot.step.is_none() && !jointed(&v, j) { bent[j] + 1 } else { 0 };
                    longest = longest.max(bent[j]);
                }
                // (Down off it, past it.)
                if round.is_none() && v.grounded && v.pos.y < STANCE.1 + 0.2 && v.pos.z < far - 2.0 {
                    round = Some(k);
                }
            }
            if hanging > 8 || worst > THIGH + SHIN || longest > 1 || round.is_none_or(|k| k > 420) {
                wrong.push(format!("{name}: a foot hanging with footing in reach {hanging} frames running, a foot planted {worst} m from its hip, one beyond its joints {longest} frames running, round it by {round:?}"));
            }
            took += round.unwrap_or(480);
        }
        assert!(wrong.is_empty() && took < 2100, "round them all in {took} frames\n{}", wrong.join("\n"));
    }

    #[test]
    fn the_arthropod_stands_walks_turns_and_folds() {
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Arthropod, Vec3::ZERO, Quat::IDENTITY);
        // Empty, it lies on its belly.
        for _ in 0..30 {
            world.frame(&mut v, NOTHING, false);
        }
        assert!(v.grounded && v.pos.y.abs() < 0.02 && v.fold == 0.0, "at {}", v.pos);
        // Someone in it: up on its legs, as high as it's asked.
        walk(&mut v, &mut world, NOTHING, 2.5, false);
        assert!(v.grounded && v.fold == 1.0 && (v.pos.y - STANCE.1).abs() < 0.05 && v.vel.length() < 0.05, "at {} going {}", v.pos, v.vel);
        // Space lifts it, C lets it down, within limits.
        walk(&mut v, &mut world, Controls { lift: 1.0, ..NOTHING }, 2.0, false);
        walk(&mut v, &mut world, NOTHING, 1.0, false);
        assert!((v.stance - STANCE.2).abs() < 1e-4 && (v.pos.y - STANCE.2).abs() < 0.05, "at {}", v.pos);
        walk(&mut v, &mut world, Controls { lift: -1.0, ..NOTHING }, 3.0, false);
        walk(&mut v, &mut world, NOTHING, 1.0, false);
        assert!((v.stance - STANCE.0).abs() < 1e-4 && (v.pos.y - STANCE.0).abs() < 0.05, "at {}", v.pos);
        // Walking ahead, back, sideways: as fast as it walks that way, level.
        for (c, speed) in [(AHEAD, WALK.0), (BRAKE, WALK.0 * WALK.1), (Controls { steer: 1.0, ..NOTHING }, WALK.0 * WALK.2)] {
            walk(&mut v, &mut world, c, 2.0, false);
            assert!((v.vel.length() - speed).abs() < 0.1 && (v.rot * Vec3::Y).y > 0.999 && (v.pos.y - STANCE.0).abs() < 0.05, "{c:?}: going {} at {}", v.vel, v.pos);
        }
        assert!(v.vel.x > 0.0);
        walk(&mut v, &mut world, NOTHING, 1.0, false);
        assert!(v.vel.length() < 0.05);
        // Asked to turn left (its driver looking that way), it comes round
        // to face there; its facing goes round with it.
        let (yaw, facing) = (v.yaw(), v.facing);
        for _ in 0..90 {
            let turn = wrap(yaw + 1.0 - v.facing);
            world.frame(&mut v, Controls { turn, ..NOTHING }, true);
        }
        assert!((wrap(v.yaw() - yaw) - 1.0).abs() < 0.02 && (wrap(v.facing - facing) - 1.0).abs() < 0.02, "yaw {} facing {}", v.yaw(), v.facing);
        // Let down to get out of: folded, on its belly; and so with no one in it.
        walk(&mut v, &mut world, Controls { kneel: true, ..NOTHING }, 1.5, false);
        assert!(v.fold == 0.0 && v.pos.y.abs() < 0.03, "at {}", v.pos);
        walk(&mut v, &mut world, NOTHING, 2.0, false);
        for _ in 0..120 {
            world.frame(&mut v, NOTHING, false);
        }
        assert!(v.fold == 0.0 && v.pos.y.abs() < 0.03 && v.grounded && v.vel.length() < 0.05, "at {}", v.pos);
    }

    #[test]
    fn the_arthropod_tilts_after_where_its_driver_looks() {
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Arthropod, Vec3::ZERO, Quat::IDENTITY);
        let nose = |v: &Vehicle| (v.rot * Vec3::NEG_Z).y.asin();
        let middle = |v: &Vehicle| v.pos + v.rot * v.spec().com;
        // (No foot planted any further from its hip than its leg reaches,
        // all the while.)
        let mut worst = 0.0f32;
        let mut go = |v: &mut Vehicle, world: &mut Rig, c: Controls, seconds: f32| {
            for _ in 0..(seconds / DT).round() as usize {
                world.frame(v, c, true);
                for (k, foot) in v.feet.iter().enumerate().filter(|(_, f)| f.planted && f.step.is_none()) {
                    worst = worst.max(foot.at.distance(v.pos + v.rot * leg(k).0));
                }
            }
        };
        go(&mut v, &mut world, NOTHING, 2.5);
        // Its driver looking up a little, a long way, down a long way: it
        // tilts its front up half as far, as far as it goes at the most,
        // about its middle, standing as high and as still as it did, level
        // as it stands. Looking ahead again, it's level again.
        let was = middle(&v);
        for (look, tilt) in [(0.4, 0.2), (1.5, TILT.1), (-1.5, -TILT.1), (0.0, 0.0)] {
            go(&mut v, &mut world, Controls { pitch: look, ..NOTHING }, 2.0);
            let (at, level) = v.untilt(v.pos, v.rot);
            assert!((nose(&v) - tilt).abs() < 0.01 && (v.pitch - tilt).abs() < 1e-3, "looking {look}: tilted {} ({})", nose(&v), v.pitch);
            assert!((level * Vec3::Y).y > 0.9999 && at.y < STANCE.1 + 0.05 && at.y > STANCE.1 - 0.1 && v.vel.length() < 0.05, "looking {look}: at {at} going {}", v.vel);
            assert!(middle(&v).distance(was) < 0.1, "looking {look}: its middle at {}, not {was}", middle(&v));
        }
        // Looking down, walking ahead and sideways as fast as it walks, as
        // high; and asked to turn left, coming round to face there, its
        // facing going round with it, tilted as it is.
        for (c, speed) in [(AHEAD, WALK.0), (Controls { steer: 1.0, ..NOTHING }, WALK.0 * WALK.2)] {
            go(&mut v, &mut world, Controls { pitch: -1.0, ..c }, 2.0);
            let (at, level) = v.untilt(v.pos, v.rot);
            assert!((v.vel.length() - speed).abs() < 0.1 && (level * Vec3::Y).y > 0.999 && (at.y - STANCE.1).abs() < 0.05, "{c:?}: going {} at {at}", v.vel);
            assert!((nose(&v) + 0.5).abs() < 0.02, "{c:?}: tilted {}", nose(&v));
        }
        // Walking ahead, its driver looking right up and right down by turns:
        // as fast, as high and as level as it stands all the while (it's
        // turned as it tilts).
        go(&mut v, &mut world, AHEAD, 1.0);
        let (mut slowest, mut level, mut off) = (f32::MAX, 1.0f32, 0.0f32);
        for k in 0..360 {
            go(&mut v, &mut world, Controls { pitch: if (k / 30) % 2 == 0 { 1.5 } else { -1.5 }, ..AHEAD }, DT);
            let (at, rot) = v.untilt(v.pos, v.rot);
            (slowest, level, off) = (slowest.min(v.vel.length()), level.min((rot * Vec3::Y).y), off.max((at.y - STANCE.1).abs()));
        }
        assert!(slowest > WALK.0 - 0.1 && level > 0.998 && off < 0.1, "as slow as {slowest}, up as low as {level}, {off} m off its stance");
        go(&mut v, &mut world, Controls { pitch: -1.0, ..NOTHING }, 1.0);
        let (yaw, facing) = (v.yaw(), v.facing);
        for _ in 0..90 {
            let turn = wrap(yaw + 1.0 - v.facing);
            go(&mut v, &mut world, Controls { turn, pitch: -1.0, ..NOTHING }, DT);
        }
        assert!((wrap(v.yaw() - yaw) - 1.0).abs() < 0.02 && (wrap(v.facing - facing) - 1.0).abs() < 0.02, "yaw {} facing {}", v.yaw(), v.facing);
        // Let down to get out of, looking up: folded, level, on its belly.
        go(&mut v, &mut world, Controls { kneel: true, pitch: 1.0, ..NOTHING }, 1.5);
        assert!(v.fold == 0.0 && v.pos.y.abs() < 0.03 && nose(&v).abs() < 0.01 && v.pitch.abs() < 0.01, "at {} tilted {} ({})", v.pos, nose(&v), v.pitch);
        assert!(worst < THIGH + SHIN - LEG_SPARE.0 + 0.01, "a foot {worst} m from its hip");
    }

    #[test]
    fn the_arthropod_straightens_up_to_climb_onto_something_and_tilts_again_on_it() {
        // Walking at a wall (its face at z = -14) looking down: straightened
        // up by the time it starts to come round onto it, and so till it's
        // nearly round; on it, tilted down (towards it) again, as high off it
        // as it stood.
        let mut world = floor(block(Vec3::new(-20.0, 0.0, -18.0), Vec3::new(20.0, 30.0, -14.0)));
        let mut v = Vehicle::new(Kind::Arthropod, Vec3::ZERO, Quat::IDENTITY);
        walk(&mut v, &mut world, Controls { pitch: -0.6, ..NOTHING }, 2.0, false);
        assert!((v.pitch + 0.3).abs() < 1e-3, "tilted {}", v.pitch);
        let mut most = 0.0f32;
        for _ in 0..300 {
            world.frame(&mut v, Controls { pitch: -0.6, ..AHEAD }, true);
            let up = v.untilt(v.pos, v.rot).1 * Vec3::Y;
            if up.y < UPRIGHT.1.cos() && up.z < UPRIGHT.1.cos() {
                most = most.max(v.pitch.abs());
            }
        }
        let (at, level) = v.untilt(v.pos, v.rot);
        assert!(most < 0.05, "tilted {most} coming round onto it");
        assert!((level * Vec3::Y).z > 0.999 && v.grounded && (at.z + 14.0 - STANCE.1).abs() < 0.05 && at.y > 5.0, "at {at} up {}", level * Vec3::Y);
        assert!((v.pitch + 0.3).abs() < 1e-3 && ((v.rot * Vec3::NEG_Z).z + 0.3f32.sin()).abs() < 0.01, "tilted {} ({})", v.pitch, v.rot * Vec3::NEG_Z);
    }

    #[test]
    fn the_arthropod_climbs_a_wall_onto_the_ceiling_and_hangs_there() {
        // A wall ahead (its face at z = -6), a ceiling out from its top (its
        // underside 8 m up).
        let mut tris = block(Vec3::new(-20.0, 0.0, -10.0), Vec3::new(20.0, 12.0, -6.0));
        tris.extend(block(Vec3::new(-20.0, 8.0, -6.0), Vec3::new(20.0, 9.0, 20.0)));
        let mut world = floor(tris);
        let mut v = Vehicle::new(Kind::Arthropod, Vec3::ZERO, Quat::IDENTITY);
        walk(&mut v, &mut world, NOTHING, 2.0, false);
        // Up the wall, not stopping at its foot...
        let (mut on_wall, mut slowest) = (false, f32::MAX);
        walk(&mut v, &mut world, AHEAD, 0.5, false);
        for _ in 0..200 {
            world.frame(&mut v, AHEAD, true);
            let up = v.rot * Vec3::Y;
            on_wall |= up.z > 0.98 && v.pos.y > 3.0 && v.grounded;
            slowest = slowest.min(v.vel.length());
        }
        assert!(on_wall && slowest > 2.0, "at {} up {}, as slow as {slowest}", v.pos, v.rot * Vec3::Y);
        // ...and onto the ceiling, walking along it upside down.
        walk(&mut v, &mut world, AHEAD, 2.5, false);
        let up = v.rot * Vec3::Y;
        assert!(up.y < -0.98 && v.grounded && v.pos.z > 0.0 && v.pos.z < 18.5 && (v.pos.y - (8.0 - STANCE.1)).abs() < 0.1, "at {} up {up}", v.pos);
        // Let go of the keys, it hangs there.
        walk(&mut v, &mut world, NOTHING, 2.0, false);
        let at = v.pos;
        walk(&mut v, &mut world, NOTHING, 2.0, false);
        assert!(v.pos.distance(at) < 0.02 && v.grounded, "from {at} to {}", v.pos);
        // With no one in it, it lets go and drops.
        for _ in 0..240 {
            world.frame(&mut v, NOTHING, false);
        }
        assert!(v.pos.y < 2.0, "still up at {}", v.pos);
    }

    #[test]
    fn the_arthropod_walks_round_an_edge_and_down_the_far_side() {
        // A block 5 m high, the arthropod on top of it, walking off its end
        // (at z = -4): round the edge, down its face to the floor.
        let mut world = floor(block(Vec3::new(-10.0, 0.0, -4.0), Vec3::new(10.0, 5.0, 10.0)));
        let mut v = Vehicle::new(Kind::Arthropod, Vec3::new(0.0, 5.0, 0.0), Quat::IDENTITY);
        walk(&mut v, &mut world, NOTHING, 2.0, false);
        assert!((v.pos.y - 5.0 - STANCE.1).abs() < 0.05);
        let mut on_face = false;
        for _ in 0..360 {
            world.frame(&mut v, AHEAD, true);
            let up = v.rot * Vec3::Y;
            on_face |= up.z < -0.98 && v.grounded && v.pos.y < 4.0;
            assert!(v.grounded || v.pos.y > 4.5, "let go at {} up {up}", v.pos);
        }
        let up = v.rot * Vec3::Y;
        assert!(on_face && up.y > 0.98 && v.pos.y < STANCE.1 + 0.2 && v.pos.z < -6.0, "at {} up {up}", v.pos);
    }

    /// Do two triangles in one plane (in its coordinates) overlap by more
    /// than their edges?
    fn overlap(a: &[Vec2; 3], b: &[Vec2; 3]) -> bool {
        for (s, o) in [(a, b), (b, a)] {
            for k in 0..3 {
                let e = s[(k + 1) % 3] - s[k];
                let axis = Vec2::new(-e.y, e.x);
                let range = |t: &[Vec2; 3]| {
                    t.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.dot(axis)), hi.max(p.dot(axis))))
                };
                let ((alo, ahi), (blo, bhi)) = (range(s), range(o));
                if ahi <= blo || bhi <= alo {
                    return false;
                }
            }
        }
        true
    }

    #[test]
    fn nothing_in_the_models_is_drawn_twice() {
        // Faces in one plane, facing one way (glass both ways, as it's
        // drawn), overlapping: they'd flicker.
        let builds: [fn() -> Vec<Part>; 6] = [motorcycle, sedan, jeep, helicopter, arthropod, skateboard];
        let mut wrong = Vec::new();
        for (kind, build) in Kind::ALL.into_iter().zip(builds) {
            let mut tris: Vec<[Vec3; 3]> = Vec::new();
            for part in build() {
                for (k, layer) in part.layers.iter().enumerate() {
                    for t in layer.triangles() {
                        tris.push(t);
                        if k == GLASS {
                            tris.push([t[0], t[2], t[1]]);
                        }
                    }
                }
            }
            let mut planes: std::collections::BTreeMap<(i64, i64, i64, i64), Vec<[Vec3; 3]>> = Default::default();
            for t in tris {
                let Some(n) = (t[1] - t[0]).cross(t[2] - t[0]).try_normalize() else { continue };
                let q = |v: f32| (v * 500.0).round() as i64;
                planes.entry((q(n.x), q(n.y), q(n.z), q(n.dot(t[0])))).or_default().push(t);
            }
            let mut found = Vec::new();
            for tris in planes.values() {
                let n = (tris[0][1] - tris[0][0]).cross(tris[0][2] - tris[0][0]).normalize();
                let (u, v) = (n.any_orthonormal_vector(), n.cross(n.any_orthonormal_vector()));
                let flat: Vec<[Vec2; 3]> = tris
                    .iter()
                    .map(|t| {
                        let c = (t[0] + t[1] + t[2]) / 3.0;
                        // (Drawn in a little from its edges, so those sharing
                        // one don't count: a small one by a share of itself.)
                        t.map(|p| {
                            let p = p + (c - p) * (0.005 / (c - p).length().max(1e-6)).min(0.3);
                            Vec2::new(p.dot(u), p.dot(v))
                        })
                    })
                    .collect();
                for i in 0..flat.len() {
                    for j in i + 1..flat.len() {
                        if overlap(&flat[i], &flat[j]) {
                            found.push(format!("{:?} and {:?}", tris[i], tris[j]));
                        }
                    }
                }
            }
            if !found.is_empty() {
                let some: Vec<String> = found.iter().take(4).cloned().collect();
                wrong.push(format!("{kind:?}: {} pairs, e.g.\n{}", found.len(), some.join("\n")));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn running_into_creatures_hurts_them_only_at_speed() {
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        let who = Who::Creature(Entity::from_raw_u32(3).unwrap());
        let side = crate::enemies::Side::Enemy;
        let walker = |z: f32| Hitbox { who, part: 0, side, a: Vec3::new(0.0, 0.4, z), b: Vec3::new(0.0, 1.5, z), r: 0.45 };
        let boxes = [(walker(-2.6), Vec3::ZERO), (walker(-6.0), Vec3::ZERO)];
        v.vel = Vec3::NEG_Z * 15.0;
        let hits = v.strikes(&boxes);
        assert_eq!(hits.len(), 1, "{hits:?}");
        let (k, damage, throw) = hits[0];
        assert!(k == 0 && damage > 40.0 && throw.z < -5.0 && throw.y > 0.0, "{hits:?}");
        // Slowly, it only shoves them (as their boxes do).
        v.vel = Vec3::NEG_Z * 4.0;
        assert!(v.strikes(&boxes).is_empty());
        // Going away from one, or parked with one running into it: no harm.
        v.vel = Vec3::Z * 15.0;
        assert!(v.strikes(&boxes).is_empty());
        v.vel = Vec3::ZERO;
        assert!(v.strikes(&[(walker(-2.6), Vec3::Z * 10.0)]).is_empty());
        // A heavier one hits harder at the same speed.
        let mut jeep = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
        (jeep.vel, v.vel) = (Vec3::NEG_Z * 15.0, Vec3::NEG_Z * 15.0);
        let near = [(walker(-2.3), Vec3::ZERO)];
        assert!(jeep.strikes(&near)[0].1 > v.strikes(&near)[0].1);
    }

    #[test]
    fn shots_and_crashes_wear_a_vehicle_down_and_a_burning_one_burns_down() {
        let mut settings = PlayerSettings::default();
        let mut ride = Ride {
            v: Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY),
            controls: Controls::default(),
            driven: false,
            wheels: Vec::new(),
            rotors: None,
            blades: Vec::new(),
            lights: Vec::new(),
            struck: Vec::new(),
            dust: 0.0,
            needles: Vec::new(),
            health: 1.0,
            wrecked: None,
            fumes: 0.0,
            blow: None,
            pieces: Vec::new(),
            rims: Vec::new(),
            paint: 0,
            was: Vec3::ZERO,
            lamps: true,
            signal: 0.0,
            aim: 0.0,
            blink: 0.0,
            cabin: 0.0,
            glow: None,
            puff: 0.0,
            legs: Vec::new(),
            flashes: Vec::new(),
            gun: 0,
            reload: 0.0,
            look: Kind::Sedan as usize,
            crew: Vec::new(),
            player: None,
            sways: Vec::new(),
        };
        // Ten pistol shots' worth, and nothing from a bump.
        ride.harm(10.0 * settings.gun_damage, &settings);
        let shot = 1.0 - ride.health;
        assert!(shot > 0.2 && shot < 0.8, "{shot}");
        let before = ride.health;
        ride.harm((5.0 - CRASH_SAFE).max(0.0).powi(2) * CRASH_WEAR, &settings);
        assert_eq!(ride.health, before);
        // Twice as tough, half the wear; with wear off, none.
        settings.vehicle_toughness = 2.0;
        ride.harm(10.0 * settings.gun_damage, &settings);
        assert!((before - ride.health - shot / 2.0).abs() < 1e-4);
        settings.vehicle_damage = false;
        let before = ride.health;
        ride.harm(1000.0, &settings);
        assert_eq!(ride.health, before);
        // Nearly done, it's on fire; a wreck, not for ever.
        ride.health = BURNING * 0.5;
        assert!(ride.burning());
        ride.wrecked = Some(WRECK_FIRE + 1.0);
        assert!(!ride.burning());
    }

    #[test]
    fn the_steering_wheel_turns_with_the_steering_and_the_hands_with_it() {
        for kind in [Kind::Sedan, Kind::Jeep] {
            let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
            let (hub, straight) = v.wheel_turn().expect("a steering wheel");
            let rest = v.seat().reach;
            assert!(straight.angle_between(Quat::IDENTITY) < 1e-5, "{kind:?}: turned at rest");
            for steer in [-1.0f32, -0.5, 0.5, 1.0] {
                v.steer = steer;
                let (_, turn) = v.wheel_turn().unwrap();
                // About its column, as far as the steering goes (±120° at
                // full lock); the grips turned round the hub likewise.
                assert!((turn.angle_between(Quat::IDENTITY) - steer.abs() * WHEEL_LOCK).abs() < 1e-3, "{kind:?} steer {steer}");
                let hips = v.spec().hips;
                let grip = v.seat().reach[0] + hips;
                let want = hub + turn * (rest[0] + hips - hub);
                assert!(grip.distance(want) < 1e-4, "{kind:?} steer {steer}: left hand at {grip}, not {want}");
            }
        }
        // The motorcycle and the helicopter have none.
        assert!(Vehicle::new(Kind::Motorcycle, Vec3::ZERO, Quat::IDENTITY).wheel_turn().is_none());
    }

    /// `v`'s cab worked as `c` asks (driven) for `secs`.
    fn work(v: &mut Vehicle, c: Controls, secs: f32) {
        for _ in 0..(secs * 60.0) as usize {
            v.work(c, true, 1.0 / 60.0);
        }
    }

    #[test]
    fn the_pedals_go_down_with_the_controls_and_the_right_foot_to_whichever_is_pressed() {
        for kind in [Kind::Sedan, Kind::Jeep] {
            let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
            let s = v.spec();
            let foot = |v: &Vehicle| v.seat().reach[3] + s.hips;
            let pad = |v: &Vehicle, k: usize| v.on(Role::Pedal(k), s.feet[k]);
            // Pulling away: the throttle down, the foot on it.
            work(&mut v, Controls { throttle: 1.0, ..default() }, 0.5);
            assert!(v.cab.pedals[1] > 0.95 && v.cab.pedals[0] < 0.05, "{kind:?} {:?}", v.cab);
            assert!(foot(&v).distance(pad(&v, 1)) < 1e-3 && pad(&v, 1).distance(s.feet[1]) > 0.02);
            // Slowing (going ahead in a gear): the brake, the foot moving over.
            work(&mut v, Controls { throttle: -1.0, ..default() }, 0.5);
            assert!(v.cab.pedals[0] > 0.95 && v.cab.pedals[1] < 0.05 && foot(&v).distance(pad(&v, 0)) < 1e-2, "{kind:?} {:?}", v.cab);
            // Backing up (in reverse), it's the throttle again.
            v.gear = -1;
            work(&mut v, Controls { throttle: -1.0, ..default() }, 0.5);
            assert!(v.cab.pedals[1] > 0.95 && foot(&v).distance(pad(&v, 1)) < 1e-2, "{kind:?} {:?}", v.cab);
            // Let go, they come up; the left foot rests beside them.
            work(&mut v, Controls::default(), 0.5);
            assert!(v.cab.pedals.iter().all(|p| *p < 0.01));
            assert!((v.seat().reach[2] + s.hips).distance(s.feet[0]) > 0.1);
        }
    }

    #[test]
    fn the_handbrake_comes_up_with_the_right_hand_on_it_and_the_gear_stick_moves_through_its_gate() {
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        let s = v.spec();
        let hand = |v: &Vehicle| v.seat().reach[1] + s.hips;
        work(&mut v, Controls::default(), 0.5);
        assert!(v.cab.knob.distance(GATE[0]) < 1e-3 && v.cab.hand < 0.01, "in first, the hand on the wheel: {:?}", v.cab);
        let wheel = hand(&v);
        // Held: up, the hand on it; let go, down, the hand back.
        work(&mut v, Controls { handbrake: true, ..default() }, 0.5);
        let grip = v.on(Role::Handbrake, s.lever + Vec3::new(0.0, 0.03, 0.2));
        assert!(v.cab.handbrake > 0.95 && hand(&v).distance(grip) < 1e-2 && grip.y > s.lever.y + 0.08, "{:?}", v.cab);
        work(&mut v, Controls::default(), 0.5);
        assert!(v.cab.handbrake < 0.01 && hand(&v).distance(wheel) < 1e-2);
        // Changing up: the hand to the stick, the knob back through the
        // middle and on to second; then the hand back on the wheel.
        (v.gear, v.shifting) = (2, s.shift);
        let (mut middle, mut on_knob) = (false, false);
        for _ in 0..30 {
            v.work(Controls::default(), true, 1.0 / 60.0);
            v.shifting = (v.shifting - 1.0 / 60.0).max(0.0);
            middle |= v.cab.knob.y.abs() < 0.005;
            on_knob |= hand(&v).distance(v.on(Role::Gear, s.stick.1)) < 0.03;
        }
        assert!(middle && on_knob && v.cab.knob.distance(GATE[1]) < 1e-3, "{:?}", v.cab);
        work(&mut v, Controls::default(), 0.5);
        assert!(hand(&v).distance(wheel) < 1e-2);
        // The stick leans with its knob: second is back from first.
        let knob = v.on(Role::Gear, s.stick.1);
        assert!(knob.z > s.stick.1.z + 0.02, "{knob}");
    }

    #[test]
    fn the_helicopter_cyclic_tilts_with_it_and_the_collective_and_pedals_go_with_its_climb_and_turn() {
        let mut v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
        let s = v.spec();
        let [lever, stick] = s.grips;
        // Nose down (going ahead): the cyclic forward, the right hand with it.
        v.tilt = Vec2::new(-0.2, 0.0);
        let top = v.on(Role::Cyclic, stick);
        assert!(top.z < stick.z - 0.05 && (v.seat().reach[1] + s.hips).distance(top) < 1e-4, "{top}");
        // Banking left: it leans left.
        v.tilt = Vec2::new(0.0, 0.2);
        assert!(v.on(Role::Cyclic, stick).x < stick.x - 0.05);
        // Climbing: the collective up, the left hand with it.
        work(&mut v, Controls { lift: 1.0, ..default() }, 1.0);
        let up = v.on(Role::Collective, lever);
        assert!(up.y > lever.y + 0.05 && (v.seat().reach[0] + s.hips).distance(up) < 1e-4, "{up}");
        // Turning left: the left pedal forward, the right back.
        v.veer = TURN;
        work(&mut v, Controls::default(), 1.0);
        let feet = [0, 1].map(|k| v.on(Role::Pedal(k), s.feet[k]));
        assert!(feet[0].z < s.feet[0].z - 0.02 && feet[1].z > s.feet[1].z + 0.02, "{feet:?}");
        assert!((v.seat().reach[2] + s.hips).distance(feet[0]) < 1e-4);
    }

    #[test]
    fn the_motorcycle_bars_fork_and_front_wheel_turn_as_one_with_the_hands_on_the_grips() {
        use bevy::ecs::system::RunSystemOnce;
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(16));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(Driving::default());
        let mut v = Vehicle::new(Kind::Motorcycle, Vec3::ZERO, Quat::IDENTITY);
        v.steer = 0.8;
        let e = spawned(&mut w, v.clone());
        w.run_system_once(animate).unwrap();
        let ride = w.get::<Ride>(e).unwrap();
        let (head, turn) = ride.v.control(Role::Bars).unwrap();
        let bars = ride.pieces.iter().find(|p| p.role == Role::Bars).unwrap();
        assert_eq!(bars.pivot, head);
        assert!(w.get::<Transform>(bars.entity).unwrap().rotation.angle_between(turn) < 1e-3);
        let wheel = w.get::<Transform>(ride.wheels[0]).unwrap().rotation * Quat::from_rotation_x(ride.v.rolled[0]);
        assert!(wheel.angle_between(turn) < 1e-3 && turn.angle_between(Quat::IDENTITY) > 0.3);
        // About the steering head: the axle stays where it is; the grips
        // turn with the bars, and the hands with them.
        assert!((head + turn * (AXLE - head)).distance(AXLE) < 1e-4);
        let s = v.spec();
        let grip = head + turn * (s.grips[1] - head);
        assert!(grip.distance(s.grips[1]) > 0.1 && (v.seat().reach[1] + s.hips).distance(grip) < 1e-4);
    }

    /// A world where E can be pressed by a sedan (with what [`drive`],
    /// [`ride_along`] and [`animate`] need, the game running), the player
    /// standing on the floor at `at` (x, z: in the sedan's frame), and
    /// `extra` in the world.
    fn by_a_sedan(x: f32, z: f32, extra: Vec<[Vec3; 3]>) -> (World, Entity) {
        by_a(Kind::Sedan, x, z, extra)
    }

    /// The same, by a vehicle of `kind`.
    fn by_a(kind: Kind, x: f32, z: f32, extra: Vec<[Vec3; 3]>) -> (World, Entity) {
        let mut w = World::new();
        w.insert_resource(Time::<()>::default());
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings::default());
        w.insert_resource(ButtonInput::<KeyCode>::default());
        w.insert_resource(floor(extra).world);
        let mut player = Player::default();
        player.pos = Vec3::new(x, HALF + RADIUS, z);
        w.insert_resource(player);
        w.insert_resource(Driving::default());
        w.insert_resource(Combat::default());
        w.insert_resource(Effects::default());
        w.insert_resource(Sfx::default());
        w.insert_resource(crate::hands::Hands::default());
        w.insert_resource(Grip::default());
        w.insert_resource(Props::default());
        w.insert_resource(ButtonInput::<MouseButton>::default());
        w.insert_resource(crate::ragdoll::Ragdolls::default());
        w.insert_resource(crate::enemies::EnemySettings::default());
        w.insert_resource(crate::enemies::Attacks::default());
        let e = spawned(&mut w, Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY));
        // (Its boxes among the world's, as they are from its first frame.)
        bevy::ecs::system::RunSystemOnce::run_system_once(&mut w, register).unwrap();
        (w, e)
    }

    /// A frame of `w`, the keys `held` (each just pressed).
    fn frame(w: &mut World, held: &[KeyCode]) {
        use bevy::ecs::system::RunSystemOnce;
        w.resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        let mut keys = w.resource_mut::<ButtonInput<KeyCode>>();
        keys.clear();
        keys.release_all();
        for k in held {
            keys.press(*k);
        }
        w.run_system_once(drive).unwrap();
        w.run_system_once(register).unwrap();
        w.run_system_once(jostle).unwrap();
        w.run_system_once(ride_along).unwrap();
        w.run_system_once(carry).unwrap();
        w.run_system_once(gunnery).unwrap();
        w.run_system_once(animate).unwrap();
        w.run_system_once(stride).unwrap();
    }

    /// Frames of `w` (the keys `held` each one) until whoever's getting in
    /// or out of a vehicle is done: how many it took.
    fn until_done(w: &mut World, held: &[KeyCode]) -> usize {
        let mut frames = 0;
        while w.resource::<Driving>().boarding.is_some() {
            frame(w, held);
            frames += 1;
            assert!(frames < 200, "never done getting in (or out)");
        }
        frames
    }

    #[test]
    fn getting_in_goes_by_the_door_and_getting_out_ends_where_the_way_out_is() {
        let (mut w, e) = by_a_sedan(-1.5, -0.3, Vec::new());
        let standing = w.resource::<Player>().eye();
        frame(&mut w, &[KeyCode::KeyE]);
        let door = |w: &World| {
            let ride = w.get::<Ride>(e).unwrap();
            ride.pieces.iter().filter(|p| p.role == Role::Door(-1.0)).min_by(|a, b| a.pivot.z.total_cmp(&b.pivot.z)).unwrap().open
        };
        // Seated from the start, but standing where they were.
        let p = w.resource::<Player>();
        assert!(p.seat.is_some_and(|s| s.sitting < 0.1) && p.eye().distance(standing) < 0.2, "{}", p.eye());
        assert!(w.resource::<Driving>().boarding.is_some_and(|b| !b.out && b.side < 0.0));
        // On the way in: first to the door, standing clear of it as it
        // opens (not past the car's side until it's wide); then stooped in
        // through the doorway; the keys not heeded (E nor W) till it's done.
        let (mut stooped, mut frames) = (false, 0);
        while w.resource::<Driving>().boarding.is_some() {
            frame(&mut w, &[KeyCode::KeyW, KeyCode::KeyE]);
            frames += 1;
            let seat = w.resource::<Player>().seat.expect("seated");
            if seat.hips.x > -1.2 {
                assert!(door(&w) > 0.9, "in at the doorway (hips at {}) with the door {} rad open", seat.hips, door(&w));
            }
            stooped |= seat.stoop > 0.8 && seat.hips.x < -0.85;
            let boarding = w.resource::<Driving>().boarding.is_some();
            assert!(!boarding || w.get::<Ride>(e).unwrap().controls.throttle == 0.0);
            assert!(frames < 200);
        }
        assert!(stooped && frames > 50, "in after {frames} frames, stooped at the doorway: {stooped}");
        // Done in its time: sat down, driving; the door shuts behind.
        let seat = w.get::<Ride>(e).unwrap().v.seat();
        let p = w.resource::<Player>();
        assert!(p.seat.is_some_and(|s| s.sitting == 1.0 && s.stoop == 0.0) && p.eye().distance(seat.eye) < 1e-3);
        frame(&mut w, &[KeyCode::KeyW]);
        assert!(w.get::<Ride>(e).unwrap().controls.throttle > 0.0);
        for _ in 0..40 {
            frame(&mut w, &[]);
        }
        assert!(door(&w) < 0.05, "{}", door(&w));
        // Out: still seated until it's done, then standing at the way out,
        // by the door (clear of it: it's open still, and shuts by itself).
        let v = w.get::<Ride>(e).unwrap().v.clone();
        let out = v.way_out(&mut w.resource_mut::<CollisionWorld>(), 0).unwrap();
        assert_eq!(v.beside(out), Some(-1.0));
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Player>().seat.is_some() && w.resource::<Driving>().boarding.is_some_and(|b| b.out));
        until_done(&mut w, &[]);
        let p = w.resource::<Player>();
        assert!(p.seat.is_none() && w.resource::<Driving>().vehicle.is_none() && p.pos.distance(out) < 0.05, "{} {out}", p.pos);
        assert!(door(&w) > 0.5);
        for _ in 0..40 {
            frame(&mut w, &[]);
        }
        assert!(door(&w) < 0.05);
        // Going fast, in and out at once.
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Driving>().boarding.is_some());
        until_done(&mut w, &[]);
        w.get_mut::<Ride>(e).unwrap().v.vel = Vec3::NEG_Z * 10.0;
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Player>().seat.is_none() && w.resource::<Driving>().boarding.is_none());
    }

    /// `sway` in seat `k` of `v` on for `secs` of frames, `go` putting it
    /// where it is and how it's going each (by the time since they began).
    fn sway_for(sway: &mut Sway, v: &mut Vehicle, k: usize, secs: f32, go: impl Fn(&mut Vehicle, f32)) {
        for n in 0..(secs * 60.0).round() as usize {
            go(v, n as f32 / 60.0);
            sway.feel(v, k, 1.0 / 60.0);
        }
    }

    #[test]
    fn riders_are_thrown_about_as_it_goes() {
        let car = || Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        let thrown = |v: &mut Vehicle, k: usize, secs: f32, go: &dyn Fn(&mut Vehicle, f32)| {
            let mut sway = Sway::default();
            sway_for(&mut sway, v, k, secs, go);
            sway
        };
        // Standing still: sat as the seat has it.
        let still = thrown(&mut car(), 0, 1.0, &|_, _| {});
        assert!(still.over.length() < 1e-5 && still.sink.abs() < 1e-5, "{still:?}");
        // Braking hard (0.8 g): thrown forward, the driver and those behind.
        for k in [0, 2] {
            let braking = thrown(&mut car(), k, 0.6, &|v, t| v.vel = Vec3::NEG_Z * (20.0 - 0.8 * GRAVITY * t));
            assert!(braking.over.x < -0.12 && braking.over.y.abs() < 1e-3 && braking.sink.abs() < 1e-3, "seat {k}: {braking:?}");
        }
        // Speeding up: back into the seat's back, and no further.
        let speeding = thrown(&mut car(), 0, 0.6, &|v, t| v.vel = Vec3::NEG_Z * 0.5 * GRAVITY * t);
        assert!(speeding.over.x > 0.05 && speeding.over.x <= Kind::Sedan.sways(0).1, "{speeding:?}");
        // Round a bend to the left (15 m/s, pulled 0.6 g sideways): thrown out
        // of it, to the right.
        let bend = |v: &mut Vehicle, t: f32| {
            let turning = 0.6 * GRAVITY / 15.0;
            v.rot = Quat::from_rotation_y(turning * t);
            (v.vel, v.ang) = (v.rot * Vec3::NEG_Z * 15.0, Vec3::Y * turning);
        };
        let out = thrown(&mut car(), 0, 1.0, &bend);
        assert!(out.over.y < -0.09 && out.over.x.abs() < 0.02, "{out:?}");
        // On the motorcycle, leaning into the bend (half as far as it
        // pulls, as it does): the rider leans in further.
        let bike = &|v: &mut Vehicle, t: f32| {
            bend(v, t);
            v.lean = (15.0 * v.ang.y / GRAVITY).atan() * 0.5;
        };
        let rider = thrown(&mut Vehicle::new(Kind::Motorcycle, Vec3::ZERO, Quat::IDENTITY), 0, 1.0, bike);
        assert!(rider.over.y > 0.1, "{rider:?}");
        // Dropping, lifted off the seat; landing, pressed into it, slumped.
        let (mut sway, mut v) = (Sway::default(), car());
        sway_for(&mut sway, &mut v, 0, 0.3, |v, t| v.vel = Vec3::NEG_Y * GRAVITY * t);
        assert!(sway.sink < -0.02 && sway.over.length() < 0.02, "{sway:?}");
        sway_for(&mut sway, &mut v, 0, 0.05, |v, _| v.vel = Vec3::ZERO);
        assert!(sway.sink > 0.02 && sway.over.x < -0.02, "{sway:?}");
        // Settling back as it was.
        sway_for(&mut sway, &mut v, 0, 3.0, |_, _| {});
        assert!(sway.over.length() < 1e-3 && sway.sink.abs() < 1e-3, "{sway:?}");
        // The arthropod up a wall: its own down's the floor.
        let wall = Quat::from_rotation_z(FRAC_PI_2);
        let up = thrown(&mut Vehicle::new(Kind::Arthropod, Vec3::ZERO, wall), 0, 1.0, &|_, _| {});
        assert!(up.over.length() < 1e-4 && up.sink.abs() < 1e-4, "{up:?}");
    }

    #[test]
    fn whoever_rides_in_it_is_thrown_about_in_their_seat() {
        let brake = |w: &mut World, e: Entity| {
            for n in 0..30 {
                w.get_mut::<Ride>(e).unwrap().v.vel = Vec3::NEG_Z * (20.0 - 0.8 * GRAVITY * n as f32 / 60.0);
                frame(w, &[]);
            }
        };
        // The player at the wheel: forward, the view held steady; with the
        // setting, going with their head.
        let (mut w, e) = by_a_sedan(-1.5, -0.3, Vec::new());
        frame(&mut w, &[KeyCode::KeyE]);
        until_done(&mut w, &[]);
        assert_eq!(w.resource::<Driving>().vehicle, Some(e));
        brake(&mut w, e);
        let (seat, sat) = (w.resource::<Player>().seat.unwrap(), w.get::<Ride>(e).unwrap().v.seat());
        assert!(seat.sway.x < -0.1 && seat.eye.distance(sat.eye) < 1e-4, "{:?}: eye at {}, not {}", seat.sway, seat.eye, sat.eye);
        w.resource_mut::<PlayerSettings>().view_sway = true;
        brake(&mut w, e);
        let (seat, sat) = (w.resource::<Player>().seat.unwrap(), w.get::<Ride>(e).unwrap().v.seat());
        assert!(seat.sway.x < -0.1 && seat.eye.z < sat.eye.z - 0.05, "{:?}: eye at {}, not {}", seat.sway, seat.eye, sat.eye);
        // A walker at the wheel: the same.
        let (mut w, e) = by_a_sedan(6.0, 6.0, Vec::new());
        let who = walker_by(&mut w, (-1.5, -0.3), e, true);
        for _ in 0..200 {
            frame(&mut w, &[]);
        }
        assert!(w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.who == who && c.boarding.is_none()));
        brake(&mut w, e);
        let seat = brain(&mut w, who).body.seat.unwrap();
        assert!(seat.sway.x < -0.1, "{:?}", seat.sway);
    }

    /// A walker standing at `at` (x, z: in the vehicle's frame) in `w`,
    /// meaning to get into `e` if `mount`.
    fn walker_by(w: &mut World, at: (f32, f32), e: Entity, mount: bool) -> Entity {
        let mut brain = crate::enemies::Brain::new(crate::enemies::Species::Walker, Vec3::new(at.0, HALF + RADIUS, at.1), 1.0, &mut Rng::new(2));
        brain.mount = mount.then_some(e);
        w.spawn((Creature::bare(brain), Transform::default())).id()
    }

    fn brain(w: &mut World, who: Entity) -> Mut<'_, crate::enemies::Brain> {
        w.get_mut::<Creature>(who).unwrap().map_unchanged(|c| &mut c.brain)
    }

    #[test]
    fn creatures_get_in_by_the_door_drive_and_get_out_again() {
        // (The player well out of the way.)
        let (mut w, e) = by_a_sedan(6.0, 6.0, Vec::new());
        // Before its nose, near as it is: not got into.
        let ahead = walker_by(&mut w, (0.3, -3.2), e, true);
        frames(&mut w, &[], 5);
        assert!(w.get::<Ride>(e).unwrap().crew.is_empty() && brain(&mut w, ahead).vehicle.is_none());
        w.despawn(ahead);
        // By the driver's door: in through it, seated from the start, the
        // door opening; the vehicle asked nothing till it's sat down.
        let who = walker_by(&mut w, (-1.5, -0.3), e, true);
        frame(&mut w, &[]);
        assert!(w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.who == who && c.boarding.is_some()));
        let b = brain(&mut w, who);
        assert!(b.vehicle == Some(e) && b.mount.is_none() && b.body.seat.is_some_and(|s| s.sitting < 0.1), "{:?}", b.body.seat);
        brain(&mut w, who).drive = Some(Goal { at: Vec3::new(0.0, 0.0, -60.0), vel: Vec3::ZERO, how: Approach::Stop(ARRIVE.0) });
        let (mut opened, mut frames_in) = (0.0f32, 0);
        while w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_some()) {
            let ride = w.get::<Ride>(e).unwrap();
            opened = opened.max(ride.pieces.iter().filter(|p| p.role == Role::Door(-1.0)).map(|p| p.open).fold(0.0, f32::max));
            assert!(ride.controls.throttle == 0.0);
            frame(&mut w, &[]);
            frames_in += 1;
            assert!(frames_in < 200, "never in");
        }
        assert!(opened > 0.9 && frames_in > 40, "in after {frames_in} frames, the door {opened} rad open at most");
        // In: sat down, driving it off where it means to go, its lights on.
        let seat = w.get::<Ride>(e).unwrap().v.seat();
        let b = brain(&mut w, who);
        assert!(b.body.seat.is_some_and(|s| s.sitting == 1.0) && b.body.eye().distance(seat.eye) < 1e-3);
        frame(&mut w, &[]);
        let ride = w.get::<Ride>(e).unwrap();
        assert!(ride.driven && ride.controls.throttle > 0.0 && ride.lit(Lamp::Head(0)).iter().all(|l| *l), "{:?}", ride.controls);
        // Its engine heard from it.
        w.insert_resource(crate::sfx::SfxAssets::none());
        let engines = |w: &mut World| {
            bevy::ecs::system::RunSystemOnce::run_system_once(&mut *w, crate::sfx::engines).unwrap();
            w.query::<&crate::sfx::Engine>().iter(w).filter(|on| on.0 == e).count()
        };
        assert_eq!(engines(&mut w), 1);
        assert_eq!(engines(&mut w), 1);
        // Not to be got into by the player meanwhile.
        w.resource_mut::<Player>().pos = Vec3::new(1.5, HALF + RADIUS, -0.3);
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Driving>().vehicle.is_none() && w.resource::<Player>().seat.is_none());
        assert!(w.resource::<Driving>().note.as_ref().is_some_and(|(n, _)| n.starts_with("Someone")));
        // Out: stopped, by its door; out of it once that's done, standing by
        // it, no longer in it.
        brain(&mut w, who).alight = true;
        frame(&mut w, &[]);
        assert!(w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_some_and(|b| b.out)));
        let mut frames_out = 0;
        while !w.get::<Ride>(e).unwrap().crew.is_empty() {
            frame(&mut w, &[]);
            frames_out += 1;
            assert!(frames_out < 200, "never out");
        }
        let v = w.get::<Ride>(e).unwrap().v.clone();
        let b = brain(&mut w, who);
        assert!(b.vehicle.is_none() && b.body.seat.is_none() && v.beside(b.body.pos) == Some(-1.0), "out at {}", b.body.pos);
        assert_eq!(engines(&mut w), 0);
        frame(&mut w, &[]);
        assert!(!w.get::<Ride>(e).unwrap().driven);
        // In again, and killed in it: left where it sat, the vehicle let go.
        brain(&mut w, who).mount = Some(e);
        frame(&mut w, &[]);
        assert!(brain(&mut w, who).vehicle == Some(e));
        brain(&mut w, who).wound(0, 1e6, Who::Player);
        frame(&mut w, &[]);
        let b = brain(&mut w, who);
        assert!(b.vehicle.is_none() && b.body.seat.is_some() && w.get::<Ride>(e).unwrap().crew.is_empty());
    }

    #[test]
    fn e_gets_into_the_nearest_seat_or_the_drivers_unless_another_is_looked_at() {
        let v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        let all = [0, 1, 2, 3];
        // Stood by its left side, towards its back, looking straight at
        // one seat or another, or at none.
        let at = Vec3::new(-1.6, HALF + RADIUS, 1.2);
        let eye = at + Vec3::Y * EYE;
        let look = |k: usize| (eye, (v.seat_at(k).hips + Vec3::Y * AIM_SEAT_UP - eye).normalize());
        assert_eq!(choose_seat(&v, &all, at, Some(look(0)), SeatPick::Nearest), Some(2));
        assert_eq!(choose_seat(&v, &all, at, Some((eye, Vec3::X)), SeatPick::Aimed), Some(0));
        for k in all {
            assert_eq!(choose_seat(&v, &all, at, Some(look(k)), SeatPick::Aimed), Some(k), "looking at {k}");
        }
        // The driver's taken and nothing looked at: the nearest. None free:
        // none.
        assert_eq!(choose_seat(&v, &[1, 2, 3], at, Some((eye, Vec3::Y)), SeatPick::Aimed), Some(2));
        assert_eq!(choose_seat(&v, &[1, 3], at, Some(look(2)), SeatPick::Aimed), Some(3));
        assert_eq!(choose_seat(&v, &[], at, Some(look(2)), SeatPick::Aimed), None);
    }

    #[test]
    fn passengers_go_in_by_their_own_doors_and_ride_along_without_driving() {
        // By the sedan's left side, towards its back, nearest the back seat.
        let (mut w, e) = by_a_sedan(-1.5, 1.4, Vec::new());
        w.resource_mut::<PlayerSettings>().seat_pick = SeatPick::Nearest;
        frame(&mut w, &[]);
        assert_eq!(w.resource::<Driving>().place, Some("back left"));
        // In by the back door on that side (not the front one).
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Driving>().seat == 2 && w.resource::<Driving>().boarding.is_some_and(|b| b.seat == 2 && b.side < 0.0));
        let doors = |w: &World| {
            let ride = w.get::<Ride>(e).unwrap();
            let mut doors: Vec<&Piece> = ride.pieces.iter().filter(|p| p.role == Role::Door(-1.0)).collect();
            doors.sort_by(|a, b| a.pivot.z.total_cmp(&b.pivot.z));
            (doors[0].open, doors[1].open)
        };
        let mut opened = (0.0f32, 0.0f32);
        while w.resource::<Driving>().boarding.is_some() {
            frame(&mut w, &[KeyCode::KeyW]);
            let (front, back) = doors(&w);
            opened = (opened.0.max(front), opened.1.max(back));
            assert!(w.get::<Ride>(e).unwrap().controls.throttle == 0.0);
        }
        assert!(opened.1 > 0.9 && opened.0 < 0.01, "the doors opened {opened:?}");
        // Sat there: no one's driving it, W or not; it lies still.
        let seat = w.get::<Ride>(e).unwrap().v.seat_at(2);
        assert!(w.resource::<Player>().eye().distance(seat.eye) < 1e-3);
        frames(&mut w, &[KeyCode::KeyW], 30);
        let ride = w.get::<Ride>(e).unwrap();
        assert!(ride.controls.throttle == 0.0 && !ride.driven && ride.player == Some(2) && ride.v.vel.length() < 0.1);
        assert!(!w.resource::<Driving>().running && w.resource::<Driving>().place == Some("back left"));
        // Out by the same door, to stand beside its back.
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Driving>().boarding.is_some_and(|b| b.out && b.seat == 2));
        until_done(&mut w, &[]);
        let (p, v) = (w.resource::<Player>().pos, w.get::<Ride>(e).unwrap().v.clone());
        assert!(w.resource::<Player>().seat.is_none() && v.beside(p) == Some(-1.0) && p.z > 1.0, "out at {p}");
        // From there, looking ahead, the other way of picking: the driver's.
        w.resource_mut::<PlayerSettings>().seat_pick = SeatPick::Aimed;
        frames(&mut w, &[], 2);
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Driving>().seat == 0 && w.resource::<Driving>().boarding.is_some_and(|b| b.seat == 0));
    }

    #[test]
    fn the_motorcycles_pillion_is_left_be_with_no_one_on_it_to_ride_behind() {
        // Behind it, nearer its pillion than its seat, no one on it: onto
        // its seat all the same (the pillion's not even offered).
        let (mut w, e) = by_a(Kind::Motorcycle, 0.6, 1.4, Vec::new());
        w.resource_mut::<PlayerSettings>().seat_pick = SeatPick::Nearest;
        assert_eq!(w.get::<Ride>(e).unwrap().open_seats().collect::<Vec<_>>(), [0]);
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Driving>().seat == 0 && w.resource::<Driving>().boarding.is_some_and(|b| b.seat == 0));
        // An ally on it: the pillion's offered, and got onto from there;
        // the rider waits for them.
        let (mut w, e) = by_a(Kind::Motorcycle, 0.6, 1.4, Vec::new());
        w.resource_mut::<PlayerSettings>().seat_pick = SeatPick::Nearest;
        let who = walker_by(&mut w, (-0.7, 0.0), e, true);
        brain(&mut w, who).side = Side::Ally;
        frame(&mut w, &[]);
        assert!(w.get::<Ride>(e).unwrap().driver().is_some_and(|c| c.who == who));
        assert_eq!(w.get::<Ride>(e).unwrap().open_seats().collect::<Vec<_>>(), [1]);
        brain(&mut w, who).drive = Some(Goal { at: Vec3::new(0.0, 0.0, -60.0), vel: Vec3::ZERO, how: Approach::Stop(ARRIVE.0) });
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Driving>().seat == 1 && w.resource::<Driving>().place == Some("pillion"));
        while w.resource::<Driving>().boarding.is_some() || w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_some()) {
            assert!(w.get::<Ride>(e).unwrap().controls.throttle == 0.0);
            frame(&mut w, &[]);
        }
        let seat = w.get::<Ride>(e).unwrap().v.seat_at(1);
        assert!(w.resource::<Player>().eye().distance(seat.eye) < 1e-3);
        // Off it goes, with them on the back.
        frame(&mut w, &[]);
        assert!(w.get::<Ride>(e).unwrap().controls.throttle > 0.0);
    }

    #[test]
    fn creatures_ride_along_in_a_free_seat_with_their_own_side_and_drivers_wait_for_them() {
        // The player driving the sedan: an ally meaning to ride along, by
        // its right side, gets into the seat there; an enemy, nowhere.
        let (mut w, e) = by_a_sedan(-1.5, -0.3, Vec::new());
        frame(&mut w, &[KeyCode::KeyE]);
        until_done(&mut w, &[]);
        let ally = walker_by(&mut w, (1.5, -0.3), e, true);
        let enemy = walker_by(&mut w, (1.6, 1.4), e, true);
        {
            let mut b = brain(&mut w, ally);
            (b.side, b.passenger) = (Side::Ally, true);
        }
        brain(&mut w, enemy).passenger = true;
        frame(&mut w, &[]);
        let ride = w.get::<Ride>(e).unwrap();
        assert!(ride.crew.len() == 1 && ride.crew[0].who == ally && ride.crew[0].seat == 1, "{:?}", ride.crew.iter().map(|c| (c.who, c.seat)).collect::<Vec<_>>());
        assert!(brain(&mut w, ally).vehicle == Some(e) && brain(&mut w, ally).passenger && brain(&mut w, enemy).vehicle.is_none());
        // In by the front door on that side; sat there as it goes, the
        // player driving it.
        let mut opened = 0.0f32;
        while w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_some()) {
            let ride = w.get::<Ride>(e).unwrap();
            opened = opened.max(ride.pieces.iter().filter(|p| p.role == Role::Door(1.0)).map(|p| p.open).fold(0.0, f32::max));
            frame(&mut w, &[]);
        }
        let seat = w.get::<Ride>(e).unwrap().v.seat_at(1);
        assert!(opened > 0.9 && brain(&mut w, ally).body.eye().distance(seat.eye) < 1e-3);
        frame(&mut w, &[KeyCode::KeyW]);
        assert!(w.get::<Ride>(e).unwrap().controls.throttle > 0.0 && w.get::<Ride>(e).unwrap().driven);
        // Meaning to get out: once it's stopped, out by its door.
        brain(&mut w, ally).alight = true;
        frames(&mut w, &[], 60);
        let mut frames_out = 0;
        while !w.get::<Ride>(e).unwrap().crew.is_empty() {
            frame(&mut w, &[]);
            frames_out += 1;
            assert!(frames_out < 300, "never out");
        }
        let (at, v) = (brain(&mut w, ally).body.pos, w.get::<Ride>(e).unwrap().v.clone());
        assert!(brain(&mut w, ally).vehicle.is_none() && !brain(&mut w, ally).passenger && v.beside(at) == Some(1.0), "out at {at}");
        // A creature driving: it waits a while (from getting in) for one on
        // its way to ride along with it, then goes.
        let (mut w, e) = by_a_sedan(6.0, 6.0, Vec::new());
        let driver = walker_by(&mut w, (-1.5, -0.3), e, true);
        let rider = walker_by(&mut w, (-6.0, 4.0), e, true);
        brain(&mut w, rider).passenger = true;
        frame(&mut w, &[]);
        brain(&mut w, driver).drive = Some(Goal { at: Vec3::new(0.0, 0.0, -60.0), vel: Vec3::ZERO, how: Approach::Stop(ARRIVE.0) });
        let mut waited = 1;
        while w.get::<Ride>(e).unwrap().controls.throttle == 0.0 {
            frame(&mut w, &[]);
            waited += 1;
            assert!(waited < 600, "never went");
        }
        assert!(waited as f32 / 60.0 > WAIT.1 - 0.2, "went after {waited} frames");
        // (With no one coming, at once.)
        let (mut w, e) = by_a_sedan(6.0, 6.0, Vec::new());
        let driver = walker_by(&mut w, (-1.5, -0.3), e, true);
        frame(&mut w, &[]);
        brain(&mut w, driver).drive = Some(Goal { at: Vec3::new(0.0, 0.0, -60.0), vel: Vec3::ZERO, how: Approach::Stop(ARRIVE.0) });
        while w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_some()) {
            frame(&mut w, &[]);
        }
        frame(&mut w, &[]);
        assert!(w.get::<Ride>(e).unwrap().controls.throttle > 0.0);
    }

    #[test]
    fn a_creature_in_the_arthropod_fires_its_guns_at_what_its_after_in_bursts() {
        let (mut w, e) = by_a(Kind::Arthropod, 6.0, 6.0, Vec::new());
        let who = walker_by(&mut w, (-2.0, 0.0), e, true);
        let mut frames_in = 0;
        while !(brain(&mut w, who).vehicle == Some(e) && w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_none())) {
            frame(&mut w, &[]);
            frames_in += 1;
            assert!(frames_in < 300, "never in");
        }
        // After someone 20 m ahead: its guns at them, by turns, in bursts.
        let target = Vec3::new(0.0, 1.5, -20.0);
        {
            let mut b = brain(&mut w, who);
            b.alert(Who::Player);
            b.focus = Some(target);
        }
        let mut shots = Vec::new();
        for k in 0..180 {
            frame(&mut w, &[]);
            let fired = std::mem::take(&mut w.resource_mut::<crate::enemies::Attacks>().0);
            shots.extend(fired.into_iter().map(|(by, side, attack)| (k, by, side, attack)));
        }
        let (pos, rot) = (w.get::<Ride>(e).unwrap().v.pos, w.get::<Ride>(e).unwrap().v.shown());
        for (_, by, side, attack) in &shots {
            let crate::enemies::Attack::Shot { from, dir, .. } = *attack else { panic!("{attack:?}") };
            let off = dir.angle_between(target - from);
            let turret = TURRETS.iter().map(|t| from.distance(pos + rot * *t)).fold(f32::INFINITY, f32::min);
            assert!(*by == who && *side == crate::enemies::Side::Enemy && off < 0.12 && turret < BARREL + 0.1, "off {off} rad, {turret} m from a turret");
        }
        // (Three seconds: one burst and some of the next; never two at once.)
        let firing = BURST.0 / CREW_GUNS.0;
        assert!(shots.len() as f32 > firing * 0.8 && (shots.len() as f32) < 3.0 / CREW_GUNS.0 * 0.8, "{} shots", shots.len());
        // Nothing to go after: they're quiet.
        brain(&mut w, who).calm();
        frames(&mut w, &[], 30);
        assert!(w.resource::<crate::enemies::Attacks>().0.is_empty());
    }

    #[test]
    fn it_is_got_into_by_its_sides_only_with_room_at_the_door() {
        // In front of its nose, or behind its tail, near as it is: E does
        // nothing (and the hint says to go round).
        for (x, z) in [(0.3, -3.2), (-0.4, 3.2)] {
            let (mut w, _) = by_a_sedan(x, z, Vec::new());
            frame(&mut w, &[KeyCode::KeyE]);
            let d = w.resource::<Driving>();
            assert!(d.near == Some(Kind::Sedan) && !d.door && d.vehicle.is_none() && w.resource::<Player>().seat.is_none(), "at {x}, {z}");
        }
        // By either side: in, by that side's door.
        for (x, side) in [(-1.5, -1.0), (1.5, 1.0)] {
            let (mut w, _) = by_a_sedan(x, 1.2, Vec::new());
            frame(&mut w, &[]);
            assert!(w.resource::<Driving>().door);
            frame(&mut w, &[KeyCode::KeyE]);
            assert!(w.resource::<Driving>().boarding.is_some_and(|b| b.side == side) && w.resource::<Player>().seat.is_some());
            until_done(&mut w, &[]);
            assert!(w.resource::<Player>().seat.is_some_and(|s| s.sitting == 1.0));
        }
        // A wall where they'd stand to open the door (they're beside its
        // nose, this side of the wall): no room, said so; not in.
        let (mut w, _) = by_a_sedan(-1.4, -1.6, block(Vec3::new(-3.0, 0.0, -0.4), Vec3::new(-1.0, 3.0, 1.4)));
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Player>().seat.is_none() && w.resource::<Driving>().note.is_some());
        // Every kind, either side, on the level and lying on a slope (rolled
        // over towards one side), its own boxes solid in the world as any's
        // are that isn't being driven: room at its door, clear of it.
        for kind in Kind::ALL {
            for roll in [0.0f32, 0.2] {
                let slope = |x: f32, z: f32| Vec3::new(x, -roll.tan() * x, z);
                let (a, b, c, d) = (slope(-50.0, -50.0), slope(50.0, -50.0), slope(50.0, 50.0), slope(-50.0, 50.0));
                let mut rig = Rig::new(vec![[a, c, b], [a, d, c]]);
                let v = Vehicle::new(kind, Vec3::ZERO, Quat::from_rotation_z(-roll));
                rig.world.boxes_mut().extend(v.boxes());
                for side in [-1.0f32, 1.0] {
                    let from = slope(side * (kind.doorway(0).by.0 + 0.5), -0.4) + Vec3::Y * (HALF + RADIUS);
                    let spot = v.door_spot(&mut rig.world, side, from, 0);
                    assert!(spot.is_some_and(|p| v.beside(p) == Some(side)), "{kind:?}, rolled {roll}, side {side}: {spot:?}");
                    let spot = spot.unwrap();
                    let (near, _) = v.boxes().map(|o| closest_segment_box(spot - Vec3::Y * HALF, spot + Vec3::Y * HALF, &o)).map(|(p, q)| (p.distance(q), 0)).fold((f32::MAX, 0), |m, d| if d.0 < m.0 { d } else { m });
                    assert!(near > RADIUS - 0.03, "{kind:?}, rolled {roll}, side {side}: {near} m from it");
                }
                // (And out again by the driver's door, driven: rays go
                // through it then.)
                rig.world.skip = 0..rig.world.boxes().len();
                assert!(v.way_out(&mut rig.world, 0).is_some_and(|p| v.beside(p) == Some(-1.0)), "{kind:?}, rolled {roll}: out at {:?}", v.way_out(&mut rig.world, 0));
            }
        }
        // A thin wall between them and the door (room at it, the other
        // side): the same.
        let (mut w, _) = by_a_sedan(-2.35, 0.45, block(Vec3::new(-2.0, 0.0, -2.0), Vec3::new(-1.9, 3.0, 3.0)));
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Driving>().near == Some(Kind::Sedan) && w.resource::<Driving>().door);
        assert!(w.resource::<Player>().seat.is_none() && w.resource::<Driving>().note.is_some());
    }

    #[test]
    fn getting_in_and_out_nothing_jumps() {
        // Standing to the sedan's left, facing it (it faces -z: so facing
        // +x, a quarter turn to its right), looking a little down, crouched
        // and with the glider open.
        let (mut w, e) = by_a_sedan(-1.5, -0.3, Vec::new());
        w.resource_mut::<PlayerSettings>().glider = true;
        let facing = -PI / 2.0;
        {
            let mut p = w.resource_mut::<Player>();
            (p.yaw, p.heading, p.pitch) = (facing, facing, -0.4);
            p.crouch = player::CROUCH;
            p.pos.y -= player::CROUCH;
            p.glider = Some(player::Glider::new(facing));
            p.trail.push(Vec3::ZERO);
        }
        let (eye, feet) = (w.resource::<Player>().eye(), w.resource::<Player>().pos.y - (HALF - player::CROUCH + RADIUS));
        frame(&mut w, &[KeyCode::KeyE]);
        // The first frame: the glider's folded; the body's hips where they
        // were standing (its middle [`HIPS`] over them, that far over its
        // feet as ever), upright, still turned as it stood; the eye where
        // it was.
        let p = w.resource::<Player>();
        let seat = p.seat.expect("seated");
        assert!(p.glider.is_none(), "the glider's still open");
        assert!((seat.hips.y + HIPS - (feet + HALF + RADIUS)).abs() < 0.03, "hips at {}, feet at {feet}", seat.hips.y);
        assert!((seat.turned - facing).abs() < 0.05 && seat.rot.angle_between(Quat::IDENTITY) < 0.05, "turned {} rot {}", seat.turned, seat.rot);
        assert!(seat.eye.distance(eye) < 0.08, "the eye went from {eye} to {}", seat.eye);
        // On in: nothing moves far in a frame (the eye, the hips, the way
        // the body's turned, the view), and it's up out of the crouch soon.
        let mut last = (seat, p.yaw, p.pitch);
        for k in 0..100 {
            frame(&mut w, &[]);
            let p = w.resource::<Player>();
            let seat = p.seat.expect("seated");
            assert!(seat.eye.distance(last.0.eye) < 0.12 && seat.hips.distance(last.0.hips) < 0.1, "frame {k}: the eye {} m, the hips {} m", seat.eye.distance(last.0.eye), seat.hips.distance(last.0.hips));
            assert!((seat.turned - last.0.turned).abs() < 0.2 && wrap(p.yaw - last.1).abs() < 0.15 && (p.pitch - last.2).abs() < 0.05, "frame {k}: turned {} from {}", seat.turned, last.0.turned);
            last = (seat, p.yaw, p.pitch);
        }
        // Sat down: facing as the seat does, the view ahead and level (first
        // person), the crouch gone.
        let v = w.get::<Ride>(e).unwrap().v.clone();
        let p = w.resource::<Player>();
        assert!(w.resource::<Driving>().boarding.is_none() && last.0.turned == 0.0 && last.0.rot.angle_between(v.shown()) < 1e-4);
        assert!(wrap(p.yaw - v.yaw()).abs() < 1e-3 && p.pitch.abs() < 1e-3 && p.crouch == 0.0, "yaw {} pitch {} crouch {}", p.yaw, p.pitch, p.crouch);
        assert!((p.eye() - last.0.eye).length() < 1e-4);
        // Out, looking off to the side and up: the view's left as it is, all
        // the way out, and so's the trail.
        {
            let mut p = w.resource_mut::<Player>();
            (p.yaw, p.pitch) = (p.yaw + 1.0, 0.3);
        }
        let look = (w.resource::<Player>().yaw, 0.3);
        frame(&mut w, &[KeyCode::KeyE]);
        until_done(&mut w, &[]);
        let p = w.resource::<Player>();
        assert!(p.seat.is_none() && (p.yaw, p.pitch) == look && p.trail.len() == 1, "yaw {} pitch {} (was {look:?})", p.yaw, p.pitch);
        // In third person the view's left alone getting in, too; the body
        // ends up facing as the vehicle does, stepping out.
        let (mut w, e) = by_a_sedan(-1.5, -0.3, Vec::new());
        {
            let mut p = w.resource_mut::<Player>();
            (p.third_person, p.yaw, p.heading, p.pitch) = (true, 2.0, facing, -0.4);
        }
        frame(&mut w, &[KeyCode::KeyE]);
        until_done(&mut w, &[]);
        let p = w.resource::<Player>();
        assert!(p.seat.is_some() && (p.yaw, p.pitch) == (2.0, -0.4));
        frame(&mut w, &[KeyCode::KeyE]);
        until_done(&mut w, &[]);
        let p = w.resource::<Player>();
        assert!(p.seat.is_none() && (p.yaw, p.pitch) == (2.0, -0.4) && wrap(p.heading - w.get::<Ride>(e).unwrap().v.yaw()).abs() < 1e-3);
    }

    #[test]
    fn stood_beside_a_tilted_vehicle_the_body_and_the_view_are_upright() {
        // A sedan rolled 0.3 rad to its right: getting in, the body (and the
        // view with it) starts upright and leans over with it as it sits
        // down; getting out, it ends upright.
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::from_rotation_z(-0.3));
        v.vel = Vec3::ZERO;
        let stand = Vec3::new(-1.5, HALF + RADIUS, 0.2);
        for out in [false, true] {
            let mut b = Boarding::new(&v, 0, stand, stand + Vec3::Y * EYE, 0.4, None, out);
            let standing = if out { 1.0 } else { 0.0 };
            b.t = standing;
            let seat = b.seat(&v, v.seat(), 3.5);
            assert!((seat.rot * Vec3::Y).angle_between(Vec3::Y) < 1e-3 && seat.sitting < 1e-3, "out {out}: {}", seat.rot * Vec3::Y);
            assert!((seat.pivot - (stand + Vec3::Y * (EYE + PIVOT))).length() < 1e-3 && (seat.distance - 3.5).abs() < 1e-3);
            b.t = 1.0 - standing;
            let seat = b.seat(&v, v.seat(), 3.5);
            assert!(seat.rot.angle_between(v.shown()) < 1e-3 && seat.turned.abs() < 1e-4 && seat.pivot == v.seat().pivot && seat.distance == v.seat().distance);
        }
    }

    #[test]
    fn stepping_onto_a_skateboard_the_head_turns_round_only_as_they_do() {
        // Stood beside it, facing it, the head's straight on the body; on
        // it, sideways, turned back round to look ahead along it.
        let v = Vehicle::new(Kind::Skateboard, Vec3::ZERO, Quat::IDENTITY);
        let stand = Vec3::new(0.7, HALF + RADIUS, 0.0);
        for out in [false, true] {
            let mut b = Boarding::new(&v, 0, stand, stand + Vec3::Y * EYE, FRAC_PI_2, None, out);
            b.t = if out { 1.0 } else { 0.0 };
            let seat = b.seat(&v, v.seat(), 3.5);
            assert!(seat.look.abs() < 1e-3, "out {out}: {}", seat.look);
            b.t = 1.0 - b.t;
            let seat = b.seat(&v, v.seat(), 3.5);
            assert!((seat.look - v.seat().look).abs() < 1e-3 && seat.look > 1.0, "out {out}: {}", seat.look);
        }
        // Getting off partway through a kickflip: from where they are, up
        // off it as they hop, not dropped back onto it at once.
        let mut v = v;
        v.flip = 0.5;
        let b = Boarding::new(&v, 0, stand, stand + Vec3::Y * EYE, FRAC_PI_2, None, true);
        let seat = b.seat(&v, v.seat(), 3.5);
        assert!(seat.hips.distance(v.seat().hips) < 1e-3 && seat.eye.distance(v.seat().eye) < 1e-3, "{} {}", seat.hips, v.seat().hips);
    }

    /// The triangles of `kind`'s model that a body getting in by `side`
    /// mustn't go through, the door on that side for the seats in `row`
    /// open by `open` (rad: the front one, or for those behind, the back
    /// one): its bodywork (the paint: sides, pillars, roof, the doors), its
    /// glass, its steering wheel, and what's over the cab (of the shell's
    /// own layer, what's all above `over`: a roof's lining, a cage's bars;
    /// not the seats, the floor and the dashboard, which whoever's in it
    /// sits up against).
    fn in_the_way(kind: Kind, side: f32, row: usize, open: f32, over: f32) -> Vec<[Vec3; 3]> {
        let builds: [fn() -> Vec<Part>; 6] = [motorcycle, sedan, jeep, helicopter, arthropod, skateboard];
        let parts = builds[kind as usize]();
        let mut doors: Vec<f32> = parts.iter().filter(|p| p.role == Role::Door(side)).map(|p| p.pivot.z).collect();
        doors.sort_by(f32::total_cmp);
        let opened = doors.get(row).or(doors.first()).copied();
        let mut tris = Vec::new();
        for part in &parts {
            let turn = match part.role {
                Role::Door(s) if s == side && Some(part.pivot.z) == opened => Quat::from_axis_angle(Vec3::Y * side, open),
                _ => Quat::IDENTITY,
            };
            let placed = |t: [Vec3; 3]| t.map(|p| part.pivot + turn * (p - part.pivot));
            let layers: &[usize] = match part.role {
                Role::Shell(_) | Role::Door(_) | Role::Bonnet | Role::Boot | Role::Pane => &[BODY, PAINT, GLASS],
                Role::Steering | Role::Bars => &[BODY],
                _ => &[],
            };
            for &layer in layers {
                let inside = layer == BODY && matches!(part.role, Role::Shell(_));
                tris.extend(part.layers[layer].triangles().into_iter().filter(|t| !inside || t.iter().all(|p| p.y > over)).map(placed));
            }
        }
        tris
    }

    /// How far `p` is from the nearest of `tris`.
    fn clear_of(tris: &[[Vec3; 3]], p: Vec3) -> f32 {
        tris.iter().map(|[a, b, c]| crate::collision::closest_point_triangle(p, *a, *b, *c).distance(p)).fold(f32::MAX, f32::min)
    }

    #[test]
    fn the_way_in_and_out_goes_through_the_doorway() {
        use crate::models::{HEAD_ROUND, body_in};
        // (Each way's first fault, if any.)
        let mut wrong = Vec::new();
        for kind in Kind::ALL {
            let v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
            let main = v.spec().boxes[0];
            // Into every seat, by its own doorway.
            for (k, place) in kind.seats().iter().enumerate() {
                let way = kind.doorway(place.row);
                let wide = way.door.unwrap_or(0.0);
                let over = place.eye.y - 0.05;
                // How it sits when it's in: the head as near what's over it
                // as it'll be (in the helicopter, a little through its low
                // dome).
                let sat = clear_of(&in_the_way(kind, 1.0, place.row, 0.0, over), body_in(&v.seat_at(k))[0]) - HEAD_ROUND;
                for side in [-1.0f32, 1.0] {
                    let middle = |x: f32, z: f32| Vec3::new(side * x, HALF + RADIUS, z);
                    // In from by the door, from up by its nose and from back
                    // by its tail; out to where it's stood by.
                    // Onto the motorcycle (or the skateboard) from behind its
                    // tail or before its nose too, round that end to where
                    // it's stood by.
                    let mut ways = vec![
                        ("in", false, middle(way.by.0 + 0.15, way.by.1 - 0.5), None),
                        ("in from the nose", false, middle(way.by.0, main.at.z - main.half.z), None),
                        ("in from the tail", false, middle(way.by.0 + 0.3, main.at.z + main.half.z), None),
                        ("out", true, middle(way.by.0, way.by.1), None),
                    ];
                    if kind.doorway(0).door.is_none() {
                        let by = Some(middle(way.by.0, way.by.1));
                        ways.push(("round from behind its tail", false, middle(0.1, main.at.z + main.half.z + 0.7), by));
                        ways.push(("round from before its nose", false, middle(0.25, main.at.z - main.half.z - 0.9), by));
                    }
                    'ways: for (label, out, stand, door) in ways {
                        let label = format!("{kind:?} {}, side {side}, {label}", place.name);
                        assert_eq!(v.way_in(stand), Some(side), "{label}");
                        let mut b = Boarding::new(&v, k, stand, stand + Vec3::Y * EYE, v.yaw() + 0.4 * side, door, out);
                        assert!(b.count >= 3 && b.total() < 2.2, "{label}: {} moments, {} s", b.count, b.total());
                        let frames = (b.total() * 60.0).ceil() as usize;
                        let mut last: Option<Seat> = None;
                        // (The head's furthest into anything, and where.)
                        let mut worst: Option<(f32, f32, Vec3)> = None;
                        for f in 0..=frames {
                            b.t = f as f32 / frames as f32;
                            let seat = b.seat(&v, v.seat_at(k), 3.5);
                            let [head, hips] = body_in(&seat);
                            let tris = in_the_way(kind, side, place.row, b.door() * wide, over);
                            // The head through nothing (no further than it
                            // is sat), nor the hips; the view's own point
                            // well clear of everything.
                            let (head, hips, view) = (clear_of(&tris, head) - HEAD_ROUND, clear_of(&tris, hips) - 0.08, clear_of(&tris, seat.eye));
                            let through = b.t * 100.0;
                            if head < sat.min(0.0) - 0.02 && worst.is_none_or(|(w, ..)| -head > w) {
                                worst = Some((-head, through, seat.hips));
                            }
                            if hips < 0.0 || view < 0.08 {
                                wrong.push(format!("{label}, {through:.0}% through: hips {hips:.3} (at {}), view {view:.3}", seat.hips));
                            }
                            // Nothing jumps from one frame to the next.
                            if let Some(was) = last {
                                let moved = (seat.hips.distance(was.hips), seat.eye.distance(was.eye), (seat.turned - was.turned).abs());
                                if moved.0 > 0.13 || moved.1 > 0.13 || moved.2 > 0.3 {
                                    wrong.push(format!("{label}, {through:.0}% through: moved {moved:?} in a frame"));
                                }
                            }
                            last = Some(seat);
                            if wrong.last().is_some_and(|w| w.starts_with(&label)) {
                                continue 'ways;
                            }
                        }
                        if let Some((into, through, hips)) = worst {
                            wrong.push(format!("{label}, {through:.0}% through: the head's {into:.3} m into something (hips at {hips})"));
                            continue 'ways;
                        }
                        // It starts and ends standing there, or sat.
                        let (first, end) = ({ b.t = 0.0; b.seat(&v, v.seat_at(k), 3.5) }, last.unwrap());
                        let (afoot, sat) = if out { (end, first) } else { (first, end) };
                        assert!((afoot.hips + Vec3::Y * HIPS).distance(stand) < 1e-4 && afoot.sitting == 0.0 && afoot.stoop == 0.0, "{label}: standing at {}", afoot.hips);
                        let there = v.seat_at(k);
                        assert!(sat.hips.distance(there.hips) < 1e-4 && sat.eye.distance(there.eye) < 1e-4 && sat.sitting == 1.0 && sat.stoop == 0.0 && sat.turned == place.turned, "{label}");
                    }
                }
            }
            // Not beside it in front of its nose, behind its tail or on top
            // of it: a car isn't got into from there, the motorcycle (and
            // the skateboard) is.
            for at in [Vec3::new(0.3, 0.85, main.at.z - main.half.z - 0.8), Vec3::new(-0.3, 0.85, main.at.z + main.half.z + 0.8), Vec3::new(main.half.x * 0.4, 2.6, 0.0)] {
                assert_eq!(v.beside(at), None, "{kind:?}: beside it at {at}");
                assert_eq!(v.way_in(at).is_some(), kind.doorway(0).door.is_none(), "{kind:?}: in from {at}");
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn the_arthropod_is_got_into_folded_its_guns_in_hand_and_lets_itself_down_to_be_got_out_of() {
        let (mut w, e) = by_a(Kind::Arthropod, -1.6, 0.3, Vec::new());
        w.resource_mut::<PlayerSettings>().weapon = Weapon::Gun;
        let ride = |w: &World| w.get::<Ride>(e).unwrap().v.clone();
        let controls = |w: &World| w.get::<Ride>(e).unwrap().controls;
        // Got into folded, by its door: kept folded down meanwhile, the gun
        // put away (the hands are for its sticks).
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Driving>().boarding.is_some_and(|b| !b.out && b.side < 0.0));
        assert!(controls(&w).kneel && w.resource::<Player>().seat.is_some_and(|s| s.armed && s.framed));
        until_done(&mut w, &[]);
        assert!(w.resource::<PlayerSettings>().weapon == Weapon::Empty && w.resource::<Driving>().stowed == Some(Weapon::Gun));
        frame(&mut w, &[KeyCode::KeyW]);
        assert!(!controls(&w).kneel && controls(&w).throttle == 1.0);
        // Stood up: E lets it down on its belly first (its keys let go of
        // meanwhile), and once it's down, out by the door.
        w.get_mut::<Ride>(e).unwrap().v.fold = 1.0;
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Driving>().kneeling && w.resource::<Driving>().boarding.is_none() && w.resource::<Player>().seat.is_some());
        frame(&mut w, &[KeyCode::KeyW, KeyCode::KeyE]);
        assert!(controls(&w).kneel && controls(&w).throttle == 0.0 && w.resource::<Driving>().kneeling);
        w.get_mut::<Ride>(e).unwrap().v.fold = 0.0;
        frame(&mut w, &[]);
        assert!(!w.resource::<Driving>().kneeling && w.resource::<Driving>().boarding.is_some_and(|b| b.out));
        until_done(&mut w, &[]);
        frame(&mut w, &[]);
        let p = w.resource::<Player>();
        assert!(p.seat.is_none() && ride(&w).beside(p.pos) == Some(-1.0), "out at {}", p.pos);
        assert!(w.resource::<PlayerSettings>().weapon == Weapon::Gun && w.resource::<Driving>().stowed.is_none());
    }

    #[test]
    fn the_arthropod_holds_the_view_in_its_frame_and_aims_and_fires_its_guns_where_it_looks() {
        let (mut w, e) = by_a(Kind::Arthropod, -1.6, 0.3, Vec::new());
        frame(&mut w, &[KeyCode::KeyE]);
        until_done(&mut w, &[]);
        // Up a wall (its nose straight up, its belly to the wall at its
        // back): the view, ahead and level in its frame, looks up the wall,
        // in third person as in first; and a little to its left, as far
        // round in its frame.
        let wall = Quat::from_rotation_x(PI / 2.0);
        for third in [false, true] {
            w.resource_mut::<Player>().third_person = third;
            {
                let mut ride = w.get_mut::<Ride>(e).unwrap();
                (ride.v.rot, ride.v.facing) = (wall, 0.7);
            }
            let mut p = w.resource_mut::<Player>();
            (p.yaw, p.pitch) = (0.7, 0.0);
            frame(&mut w, &[]);
            let p = w.resource::<Player>();
            assert!((p.look_rotation() * Vec3::NEG_Z).distance(Vec3::Y) < 1e-3, "third {third}: looking {}", p.look_rotation() * Vec3::NEG_Z);
            assert!((p.heading - 0.7).abs() < 1e-5 && w.get::<Ride>(e).unwrap().controls.turn.abs() < 1e-5);
            w.resource_mut::<Player>().yaw = 0.9;
            frame(&mut w, &[]);
            let p = w.resource::<Player>();
            let look = p.look_rotation() * Vec3::NEG_Z;
            assert!((look - Vec3::new(-0.2f32.sin(), 0.2f32.cos(), 0.0)).length() < 1e-3, "{look}");
            assert!((w.get::<Ride>(e).unwrap().controls.turn - 0.2).abs() < 1e-4);
        }
        // Back upright, its facing comes to its yaw, the view kept where it
        // looks.
        {
            let mut ride = w.get_mut::<Ride>(e).unwrap();
            (ride.v.rot, ride.v.facing) = (Quat::from_rotation_y(0.3), 1.0);
        }
        w.resource_mut::<Player>().third_person = false;
        frame(&mut w, &[]);
        let before = w.resource::<Player>().look_rotation() * Vec3::NEG_Z;
        frame(&mut w, &[]);
        let (v, p) = (w.get::<Ride>(e).unwrap().v.clone(), w.resource::<Player>());
        assert!((v.facing - 0.3).abs() < 1e-4 && (p.look_rotation() * Vec3::NEG_Z).distance(before) < 1e-4);
        // Looking down and to its right: its turrets come round to that
        // (together, as far as they go: at the ground where the view meets
        // it, from low on its front, a little down); holding the trigger,
        // they fire by turns, each with a flash.
        {
            let mut p = w.resource_mut::<Player>();
            (p.yaw, p.pitch) = (v.facing - 0.3, -0.25);
        }
        for _ in 0..30 {
            frame(&mut w, &[]);
        }
        let aim = w.get::<Ride>(e).unwrap().v.aim;
        assert!(aim.x < -0.3 && aim.y < -0.04 && aim.y > TRAVERSE.1, "{aim}");
        w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        let mut fired = [0usize; 2];
        for _ in 0..30 {
            let was = w.get::<Ride>(e).unwrap().gun;
            frame(&mut w, &[]);
            let ride = w.get::<Ride>(e).unwrap();
            if ride.gun != was {
                fired[was] += 1;
                assert!(ride.flashes[was].1 > 0.0);
            }
        }
        assert!(fired[0] >= 2 && fired[1] >= 2 && fired[0].abs_diff(fired[1]) <= 1, "{fired:?}");
    }

    #[test]
    fn the_arthropod_tilts_after_where_its_driver_looks_the_view_staying_where_it_looks() {
        let (mut w, e) = by_a(Kind::Arthropod, -1.6, 0.3, Vec::new());
        let controls = |w: &World| w.get::<Ride>(e).unwrap().controls;
        // Not while they get in.
        frame(&mut w, &[KeyCode::KeyE]);
        w.resource_mut::<Player>().pitch = 0.5;
        frame(&mut w, &[]);
        assert!(w.resource::<Driving>().boarding.is_some() && controls(&w).pitch == 0.0);
        until_done(&mut w, &[]);
        // In, looking up and to its left: it's asked to tilt after that.
        // Tilted so (about its middle), the view looks just where it did
        // untilted, in first person as in third (the camera over it as it
        // stands); the seat, and the eye in first person, tilted with it.
        let yaw = 0.3;
        let (level, tilted) = (Quat::from_rotation_y(yaw), Quat::from_rotation_y(yaw) * Quat::from_rotation_x(0.25));
        let want = Quat::from_euler(EulerRot::YXZ, yaw + 0.4, 0.5, 0.0) * Vec3::NEG_Z;
        let stood = w.get::<Ride>(e).unwrap().v.pos;
        for third in [false, true] {
            {
                let mut ride = w.get_mut::<Ride>(e).unwrap();
                (ride.v.pos, ride.v.rot, ride.v.facing, ride.v.pitch) = (stood, level, yaw, 0.0);
                let mut p = w.resource_mut::<Player>();
                (p.third_person, p.yaw, p.pitch) = (third, yaw + 0.4, 0.5);
            }
            frame(&mut w, &[]);
            let (before, look) = (w.resource::<Player>().seat.unwrap(), w.resource::<Player>().look_rotation() * Vec3::NEG_Z);
            assert!(controls(&w).pitch == 0.5 && look.distance(want) < 1e-4, "third {third}: looking {look}, not {want}");
            {
                let mut ride = w.get_mut::<Ride>(e).unwrap();
                let com = ride.v.spec().com;
                (ride.v.pos, ride.v.rot, ride.v.pitch) = (stood + level * com - tilted * com, tilted, 0.25);
            }
            frame(&mut w, &[]);
            let p = w.resource::<Player>();
            let (seat, look) = (p.seat.unwrap(), p.look_rotation() * Vec3::NEG_Z);
            assert!(look.distance(want) < 1e-4 && (p.yaw - yaw - 0.4).abs() < 1e-5, "third {third}: looking {look}, not {want}");
            assert!(seat.pivot.distance(before.pivot) < 1e-4 && seat.rot.angle_between(tilted) < 1e-4 && seat.tilt == 0.25, "third {third}: {seat:?}");
            assert!(third || seat.eye.distance(before.eye) > 0.1, "the eye at {}, as it was", seat.eye);
        }
    }

    /// `n` frames of `w`, the keys `held` each one.
    fn frames(w: &mut World, held: &[KeyCode], n: usize) {
        for _ in 0..n {
            frame(w, held);
        }
    }

    #[test]
    fn its_lamps_are_lit_as_it_is_driven() {
        use Lamp::*;
        let (mut w, e) = by_a_sedan(-1.5, -0.3, Vec::new());
        // Every lamp of that kind is lit (or none is).
        let all = |w: &World, lamp: Lamp, on: bool| {
            let lit = w.get::<Ride>(e).unwrap().lit(lamp);
            !lit.is_empty() && lit.iter().all(|l| *l == on)
        };
        let beams = |w: &World| w.get::<Ride>(e).unwrap().lights.iter().map(|l| w.get::<SpotLight>(*l).unwrap().intensity > 0.0).collect::<Vec<_>>();
        let glow = |w: &World| w.get::<PointLight>(w.get::<Ride>(e).unwrap().glow.unwrap()).unwrap().intensity;
        let every = [Head(0), Head(1), Tail, Brake, Reverse, Turn(-1.0), Turn(1.0), Dash, Handbrake, Warning, Cabin];
        // Parked: all out.
        frame(&mut w, &[]);
        assert!(every.iter().all(|l| all(&w, *l, false)) && beams(&w) == [false, false] && glow(&w) == 0.0);
        // Getting in: the light in the roof comes on as the door opens.
        frame(&mut w, &[KeyCode::KeyE]);
        until_done(&mut w, &[]);
        assert!(all(&w, Cabin, true) && glow(&w) > 0.0);
        // Sat in it: its lights on (their beams with them), the dashboard
        // lit; no brake lamps, reversing lamps, indicators nor warnings.
        assert!([Head(0), Head(1), Tail, Dash].iter().all(|l| all(&w, *l, true)) && beams(&w) == [true, true]);
        assert!([Brake, Reverse, Turn(-1.0), Turn(1.0), Handbrake, Warning].iter().all(|l| all(&w, *l, false)));
        // The door shut, the light in the roof stays on a while, then goes out.
        frames(&mut w, &[], 30);
        assert!(all(&w, Cabin, true));
        frames(&mut w, &[], (CABIN_STAYS.0 * 60.0) as usize);
        assert!(all(&w, Cabin, false) && glow(&w) == 0.0);
        // Braking (S, in a gear ahead): the brake lamps, all three; let go, out.
        frames(&mut w, &[KeyCode::KeyS], 12);
        assert!(all(&w, Brake, true) && w.get::<Ride>(e).unwrap().lit(Brake).len() == 3 && all(&w, Reverse, false));
        frames(&mut w, &[], 30);
        assert!(all(&w, Brake, false));
        // Backing up: the reversing lamps, and S is the throttle (no brake lamps).
        w.get_mut::<Ride>(e).unwrap().v.gear = -1;
        frames(&mut w, &[KeyCode::KeyS], 12);
        assert!(all(&w, Reverse, true) && all(&w, Brake, false));
        w.get_mut::<Ride>(e).unwrap().v.gear = 1;
        // The handbrake held: its light on the dashboard.
        frames(&mut w, &[KeyCode::Space], 12);
        assert!(all(&w, Handbrake, true) && all(&w, Reverse, false));
        frames(&mut w, &[], 30);
        assert!(all(&w, Handbrake, false));
        // O switches the lights off, and on again: the dashboard stays lit.
        frame(&mut w, &[KeyCode::KeyO]);
        assert!([Head(0), Head(1), Tail].iter().all(|l| all(&w, *l, false)) && beams(&w) == [false, false] && all(&w, Dash, true));
        frame(&mut w, &[KeyCode::KeyO]);
        assert!([Head(0), Head(1), Tail].iter().all(|l| all(&w, *l, true)) && beams(&w) == [true, true]);
        // The steering held over: as the settings are at first, the
        // indicators don't flash by themselves.
        frames(&mut w, &[KeyCode::KeyA], 90);
        assert!(w.get::<Ride>(e).unwrap().signal == 0.0 && all(&w, Turn(-1.0), false) && all(&w, Turn(1.0), false));
        frames(&mut w, &[], (INDICATE_OFF * 60.0) as usize + 2);
        w.resource_mut::<PlayerSettings>().auto_indicators = true;
        // Set to: held over to the left, after a moment the left
        // indicators flash, all four together (front, back, side, and the
        // arrow on the dashboard); never the right ones.
        frames(&mut w, &[KeyCode::KeyA], 6);
        assert!(w.get::<Ride>(e).unwrap().signal == 0.0, "at a touch");
        let (mut on, mut off) = (0, 0);
        for _ in 0..90 {
            frame(&mut w, &[KeyCode::KeyA]);
            assert!(all(&w, Turn(1.0), false) && w.get::<Ride>(e).unwrap().lit(Turn(-1.0)).len() == 4);
            on += all(&w, Turn(-1.0), true) as usize;
            off += all(&w, Turn(-1.0), false) as usize;
        }
        assert!(on > 25 && off > 25 && on + off == 90, "lit {on} frames, unlit {off}");
        // Let go, they stop soon after; to the right, the right ones.
        frames(&mut w, &[], (INDICATE_OFF * 60.0) as usize + 2);
        assert!(w.get::<Ride>(e).unwrap().signal == 0.0 && all(&w, Turn(-1.0), false));
        frames(&mut w, &[KeyCode::KeyD], 30);
        assert!(w.get::<Ride>(e).unwrap().signal == 1.0 && all(&w, Turn(-1.0), false));
        // Worn, the engine's warning; a lamp that's broken stays dark.
        w.get_mut::<Ride>(e).unwrap().health = 0.5;
        let mut ride = w.get_mut::<Ride>(e).unwrap();
        let head = ride.pieces.iter().position(|p| p.role == Role::Lamp(Head(0))).unwrap();
        ride.pieces[head].dark = true;
        frame(&mut w, &[]);
        assert!(all(&w, Warning, true) && all(&w, Head(0), false) && all(&w, Head(1), true) && beams(&w) == [false, true]);
        // Out of it: all out again, but the light in the roof.
        frame(&mut w, &[KeyCode::KeyE]);
        until_done(&mut w, &[]);
        frame(&mut w, &[]);
        assert!(every.iter().filter(|l| **l != Cabin).all(|l| all(&w, *l, false)) && beams(&w) == [false, false]);
        assert!(all(&w, Cabin, true));
    }

    #[test]
    fn its_bonnet_and_boot_are_opened_and_shut_from_its_ends() {
        let open = |w: &World, e: Entity, role: Role| w.get::<Ride>(e).unwrap().pieces.iter().find(|p| p.role == role).unwrap().open;
        // Stood behind its tail: E opens the boot, which stays open; no
        // one's got in.
        let (mut w, e) = by_a_sedan(0.3, 3.0, Vec::new());
        frame(&mut w, &[]);
        assert_eq!((w.resource::<Driving>().lid, w.resource::<Driving>().door), (Some(("boot", false)), false));
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Driving>().vehicle.is_none() && w.resource::<Player>().seat.is_none());
        assert!(w.resource::<Sfx>().asked(Sound::Door));
        frames(&mut w, &[], 60);
        assert!((open(&w, e, Role::Boot) - LID_OPEN).abs() < 1e-4 && open(&w, e, Role::Bonnet) == 0.0);
        assert_eq!(w.resource::<Driving>().lid, Some(("boot", true)));
        // Again: shut.
        frame(&mut w, &[KeyCode::KeyE]);
        frames(&mut w, &[], 60);
        assert!(open(&w, e, Role::Boot) == 0.0 && w.resource::<Driving>().lid == Some(("boot", false)));
        // Before its nose: the bonnet.
        w.resource_mut::<Player>().pos = Vec3::new(-0.2, HALF + RADIUS, -3.0);
        frame(&mut w, &[]);
        assert_eq!(w.resource::<Driving>().lid, Some(("bonnet", false)));
        frame(&mut w, &[KeyCode::KeyE]);
        frames(&mut w, &[], 60);
        assert!((open(&w, e, Role::Bonnet) - LID_OPEN).abs() < 1e-4 && open(&w, e, Role::Boot) == 0.0);
        // Its latch gone, it's not opened or shut by hand: it swings as it will.
        let mut ride = w.get_mut::<Ride>(e).unwrap();
        let bonnet = ride.pieces.iter().position(|p| p.role == Role::Bonnet).unwrap();
        ride.pieces[bonnet].loose = true;
        frame(&mut w, &[]);
        assert_eq!(w.resource::<Driving>().lid, None);
        // By its side there's no lid to open: E gets in. (The jeep's is a
        // tailgate; the motorcycle has none.)
        w.resource_mut::<Player>().pos = Vec3::new(-1.5, HALF + RADIUS, -0.3);
        frame(&mut w, &[]);
        assert!(w.resource::<Driving>().lid.is_none() && w.resource::<Driving>().door);
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Driving>().vehicle == Some(e));
        for (kind, lid) in [(Kind::Jeep, Some(("tailgate", false))), (Kind::Motorcycle, None)] {
            let (mut w, e) = by_a_sedan(0.3, 3.0, Vec::new());
            w.despawn(e);
            let v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
            w.resource_mut::<Player>().pos.z = v.spec().boxes[0].half.z + 0.6;
            spawned(&mut w, v);
            frame(&mut w, &[]);
            assert_eq!((w.resource::<Driving>().near, w.resource::<Driving>().lid), (Some(kind), lid));
        }
    }

    #[test]
    fn the_horn_is_heard_and_frightens_wildlife_in_earshot() {
        use crate::enemies::{Brain, Species};
        let (mut w, _) = by_a_sedan(-1.5, -0.3, Vec::new());
        let mut rng = Rng::new(3);
        let mut sheep = |w: &mut World, at: Vec3| w.spawn(Creature::bare(Brain::new(Species::Sheep, at, 1.0, &mut rng))).id();
        let (near, far) = (sheep(&mut w, Vec3::new(4.0, 0.5, -8.0)), sheep(&mut w, Vec3::new(4.0, 0.5, -8.0 - 2.0 * HORN)));
        // Not from outside it.
        frame(&mut w, &[KeyCode::KeyJ]);
        assert!(!w.resource::<Sfx>().asked(Sound::Horn));
        frame(&mut w, &[KeyCode::KeyE]);
        until_done(&mut w, &[]);
        frame(&mut w, &[KeyCode::KeyJ]);
        assert!(w.resource::<Sfx>().asked(Sound::Horn));
        assert!(w.get::<Creature>(near).unwrap().brain.afraid() && !w.get::<Creature>(far).unwrap().brain.afraid());
    }

    #[test]
    fn the_clutch_goes_down_for_each_change_of_gear_with_the_left_foot_on_it() {
        for kind in [Kind::Sedan, Kind::Jeep] {
            let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
            let s = v.spec();
            let left = |v: &Vehicle| v.seat().reach[2] + s.hips;
            let pad = |v: &Vehicle| v.on(Role::Pedal(2), s.pedal(2));
            let pulling = Controls { throttle: 1.0, ..default() };
            // In gear: up, the foot waiting over it.
            work(&mut v, pulling, 0.5);
            assert!(v.cab.clutch < 0.01 && pad(&v).distance(s.pedal(2)) < 1e-3 && left(&v).distance(pad(&v)) > 0.04, "{kind:?} {:?}", v.cab);
            // Changing: down, the foot on it.
            (v.gear, v.shifting) = (2, s.shift);
            work(&mut v, pulling, 0.2);
            assert!(v.cab.clutch > 0.9 && pad(&v).distance(s.pedal(2)) > 0.02 && left(&v).distance(pad(&v)) < 0.01, "{kind:?} {:?}", v.cab);
            // Changed (the stick in its place): up again.
            v.shifting = 0.0;
            work(&mut v, pulling, 0.6);
            assert!(v.cab.clutch < 0.01 && v.cab.knob.distance(GATE[1]) < 1e-3, "{kind:?} {:?}", v.cab);
        }
        // Their models have it, left of the brake; the helicopter's two only.
        let builds: [fn() -> Vec<Part>; 6] = [motorcycle, sedan, jeep, helicopter, arthropod, skateboard];
        for (kind, pedals) in [(Kind::Sedan, 3), (Kind::Jeep, 3), (Kind::Helicopter, 2), (Kind::Motorcycle, 0)] {
            let parts = builds[kind as usize]();
            assert_eq!(parts.iter().filter(|p| matches!(p.role, Role::Pedal(_))).count(), pedals, "{kind:?}");
            if let Some(clutch) = parts.iter().find(|p| p.role == Role::Pedal(2)) {
                assert!(clutch.pivot.x < kind.spec().pedal_hinge(0).x - 0.1 && clutch.pivot == kind.spec().pedal_hinge(2));
            }
        }
    }

    #[test]
    fn the_sedan_has_its_lamps_its_mirrors_on_its_doors_and_its_arches_clear_of_its_tyres() {
        use Lamp::*;
        let parts = sedan();
        let count = |lamp: Lamp| parts.iter().filter(|p| p.role == Role::Lamp(lamp)).count();
        // Headlamps; tail lamps (and their light on the dashboard); brake
        // lamps (and the high one); reversing lamps; each side's indicators
        // (front, back, on the wing, and the arrow on the dashboard).
        assert_eq!([count(Head(0)), count(Head(1)), count(Tail), count(Brake), count(Reverse), count(Turn(-1.0)), count(Turn(1.0))], [1, 1, 3, 3, 2, 4, 4]);
        assert_eq!([count(Dash), count(Handbrake), count(Warning), count(Cabin)], [1; 4]);
        let reach = |part: &Part, layer: usize| part.layers[layer].bounds().map_or(Vec3::ZERO, |(c, h)| c.abs() + h);
        for part in &parts {
            match part.role {
                // A lamp's all lamp (nothing of it stays as it is when it's lit);
                // the dashboard's lights are the small ones.
                Role::Lamp(lamp) => {
                    assert!(part.layers[BODY].is_empty() && part.layers[PAINT].is_empty() && !part.layers[LAMPS].is_empty(), "{lamp:?}");
                    let small = part.layers[LAMPS].bounds().unwrap().1.max_element() <= SPECK;
                    assert_eq!(small, matches!(lamp, Handbrake | Warning) || (small && matches!(lamp, Tail | Turn(_))), "{lamp:?}");
                }
                // The mirrors are on the front doors (and go with them), out
                // beyond the car's sides; nothing of the shell's that far out.
                Role::Door(side) => assert_eq!(reach(part, BODY).x > 1.05, part.pivot.z == SEDAN_DOORS[0].0, "door {side} at {}", part.pivot.z),
                Role::Shell(zone) => assert!(reach(part, BODY).x < 0.95 && reach(part, PAINT).x < 0.91, "zone {zone}"),
                _ => {}
            }
        }
        assert_eq!(parts.iter().filter(|p| p.role == Role::Aerial).count(), 1);
        // The wings come down over the wheels, and none of the paintwork's
        // inside the arches: clear of the tyres all round.
        let s = &SEDAN;
        assert!(ARCH > s.wheel.0 + 0.03 && ARCH < s.wheel.0 + 0.08);
        let paint: Vec<Vec3> = parts.iter().filter(|p| matches!(p.role, Role::Shell(_))).flat_map(|p| p.layers[PAINT].triangles()).flatten().collect();
        for &(x, z) in s.wheels {
            let hub = Vec2::new(z, s.wheel.0);
            let by = |p: &&Vec3| (p.x - x).abs() < 0.15 && p.y < 0.75;
            let nearest = paint.iter().filter(by).map(|p| Vec2::new(p.z, p.y).distance(hub)).fold(f32::MAX, f32::min);
            // (The arch is so many straight pieces: a hair inside the round.)
            assert!(nearest > ARCH - 0.003 && nearest < ARCH + 1e-3, "wheel at {x}, {z}: paint {nearest} from its hub");
            let low = paint.iter().filter(by).filter(|p| (p.z - z).abs() > ARCH).map(|p| p.y).fold(f32::MAX, f32::min);
            assert!(low < s.wheel.0, "wheel at {x}, {z}: the wing comes down to {low}");
        }
        // The steering column runs along the wheel's own axis.
        let v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        let (hub, _) = v.wheel_turn().unwrap();
        let axis = Quat::from_rotation_x(WHEEL_TILT) * Vec3::Y;
        let shell: Vec<Vec3> = parts.iter().filter(|p| p.role == Role::Shell(1)).flat_map(|p| p.layers[BODY].triangles()).flatten().collect();
        // (Its far end is there, down in the knee panel under the dials.)
        let end = hub - axis * 0.61;
        assert!(shell.iter().any(|p| p.distance(end) < 0.03) && end.z < -0.74 && end.y < 0.9, "{end}");
        // The dials sit on the binnacle's face, clear of each other.
        let dials = DIALS[Kind::Sedan as usize];
        for (k, (at, r, _)) in dials.iter().enumerate() {
            assert!(at.z == -0.6 && at.y + r * 1.18 < 1.115 && at.y - r * 1.18 > 0.935, "dial {k}");
            assert!(dials.iter().skip(k + 1).all(|(o, q, _)| o.distance(*at) > (r + q) * 1.18));
        }
    }

    #[test]
    fn the_jeep_has_its_lamps_its_spare_on_its_tailgate_and_its_tyres_clear_of_it() {
        use Lamp::*;
        let parts = jeep();
        let count = |lamp: Lamp| parts.iter().filter(|p| p.role == Role::Lamp(lamp)).count();
        // Headlamps; tail lamps (and their light on the dashboard); brake
        // and reversing lamps; each side's indicators (front, back, on the
        // wing, and the arrow on the dashboard); no light in its open top.
        assert_eq!([count(Head(0)), count(Head(1)), count(Tail), count(Brake), count(Reverse), count(Turn(-1.0)), count(Turn(1.0))], [1, 1, 3, 2, 2, 4, 4]);
        assert_eq!([count(Dash), count(Handbrake), count(Warning), count(Cabin)], [1, 1, 1, 0]);
        for p in parts.iter().filter(|p| matches!(p.role, Role::Lamp(_))) {
            assert!(p.layers[BODY].is_empty() && p.layers[PAINT].is_empty() && !p.layers[LAMPS].is_empty(), "{:?}", p.role);
        }
        // Parked, nothing of either car glows: all that's lit is its lamps'.
        for (kind, parts) in [(Kind::Sedan, sedan()), (Kind::Jeep, jeep())] {
            assert!(parts.iter().filter(|p| !matches!(p.role, Role::Lamp(_))).all(|p| p.layers[LAMPS].is_empty()), "{kind:?}");
        }
        // Nothing of it in the way of a tyre (the axles' ends and knuckles,
        // in the wheel's middle, aside).
        let s = &JEEP;
        let shell: Vec<Vec3> = parts.iter().filter(|p| p.role != Role::Boot).flat_map(|p| p.layers.iter().flat_map(|l| l.triangles())).flatten().collect();
        for &(x, z) in s.wheels {
            for p in &shell {
                let round = Vec2::new(p.z - z, p.y - s.wheel.0).length();
                let beside = (p.x - x).abs() < s.wheel.1 * 0.5 + 0.02;
                assert!(!beside || round < s.wheel.0 * 0.56 || round > s.wheel.0 + 0.02, "wheel at {x}, {z}: {p} is {round} from its hub");
            }
        }
        assert!(JEEP_ARCH > s.wheel.0 + 0.05);
        // The steering column runs along the wheel's own axis, into the
        // dashboard; the dials are on its face, clear of each other.
        let v = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
        let (hub, _) = v.wheel_turn().unwrap();
        let end = hub - Quat::from_rotation_x(WHEEL_TILT) * Vec3::Y * 0.5;
        assert!(end.z < -0.58 && (1.08..1.32).contains(&end.y), "{end}");
        let dials = DIALS[Kind::Jeep as usize];
        for (k, (at, r, _)) in dials.iter().enumerate() {
            assert!(at.z == -0.58 && at.y + r * 1.18 < 1.32 && at.y - r * 1.18 > 1.08, "dial {k}");
            assert!(dials.iter().skip(k + 1).all(|(o, q, _)| o.distance(*at) > (r + q) * 1.18));
        }
        // The windscreen leans back, its top behind its foot.
        let glass = parts.iter().find(|p| p.role == Role::Pane).unwrap().layers[GLASS].triangles();
        let (low, high) = glass.iter().flatten().fold((Vec3::splat(9.0), Vec3::splat(-9.0)), |(l, h), p| (if p.y < l.y { *p } else { l }, if p.y > h.y { *p } else { h }));
        assert!(high.z > low.z + 0.05, "foot {low}, top {high}");
        // The spare's on the tailgate, which swings out round its left
        // edge (not down, which would put the spare through the bumper).
        let gate = parts.iter().find(|p| p.role == Role::Boot).unwrap();
        let (middle, half) = gate.layers[BODY].bounds().unwrap();
        assert!(middle.z + half.z > 2.4 && half.y > 0.4, "{middle} {half}");
        let (axis, _) = hinge(Role::Boot, middle - gate.pivot).unwrap();
        assert!(axis.y.abs() > 0.99 && gate.pivot.x < -0.7);
        let swung = gate.pivot + Quat::from_axis_angle(axis, GATE_OPEN) * (Vec3::new(0.7, 1.0, 2.05) - gate.pivot);
        assert!(swung.z > 2.5, "the gate's free edge swings to {swung}");
    }

    #[test]
    fn the_aerial_whips_back_as_it_pulls_away_and_stands_again() {
        let (mut w, e) = by_a_sedan(-4.0, 6.0, Vec::new());
        let bent = |w: &World| w.get::<Ride>(e).unwrap().pieces.iter().find(|p| p.role == Role::Aerial).unwrap().open;
        frames(&mut w, &[], 10);
        assert!(bent(&w).abs() < 1e-3, "{}", bent(&w));
        // Speeding up ahead at 12 m/s² for a third of a second: bent back.
        let mut most = 0.0f32;
        for k in 1..=20 {
            w.get_mut::<Ride>(e).unwrap().v.vel = Vec3::NEG_Z * (0.2 * k as f32);
            frame(&mut w, &[]);
            most = most.max(bent(&w));
        }
        assert!(most > 0.1 && most < WHIP_MOST, "{most}");
        // Going steadily, it settles (leaning a little in the wind).
        frames(&mut w, &[], 240);
        assert!(bent(&w).abs() < 0.02, "{}", bent(&w));
        // Slowing hard: forward.
        let mut least = 0.0f32;
        for k in (0..20).rev() {
            w.get_mut::<Ride>(e).unwrap().v.vel = Vec3::NEG_Z * (0.2 * k as f32);
            frame(&mut w, &[]);
            least = least.min(bent(&w));
        }
        assert!(least < -0.1, "{least}");
    }

    #[test]
    fn getting_out_ends_where_theres_room_by_then() {
        // A wall 3 m to the left: room to get out on the left at first; then,
        // rolled over to it as they get out, not into it but out the other
        // side.
        let (mut w, e) = by_a_sedan(-1.5, -0.3, block(Vec3::new(-4.0, 0.0, -5.0), Vec3::new(-3.0, 3.0, 5.0)));
        frame(&mut w, &[KeyCode::KeyE]);
        until_done(&mut w, &[]);
        assert!(w.resource::<Driving>().boarding.is_none() && w.resource::<Player>().seat.is_some());
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Driving>().boarding.is_some_and(|b| b.out && b.side < 0.0));
        w.get_mut::<Ride>(e).unwrap().v.pos.x = -1.6;
        until_done(&mut w, &[]);
        let p = w.resource::<Player>();
        assert!(p.seat.is_none() && p.pos.x > -3.0 + RADIUS && p.pos.x > -1.6, "out at {}", p.pos);
        // With no room anywhere by then, still in it.
        let (mut w, e) = by_a_sedan(-1.5, -0.3, Vec::new());
        frame(&mut w, &[KeyCode::KeyE]);
        until_done(&mut w, &[]);
        frame(&mut w, &[KeyCode::KeyE]);
        let shut = [block(Vec3::new(-4.0, 0.0, -9.0), Vec3::new(-1.0, 3.0, 9.0)), block(Vec3::new(1.0, 0.0, -9.0), Vec3::new(4.0, 3.0, 9.0))].concat();
        let shut = [shut, block(Vec3::new(-4.0, 0.0, -9.0), Vec3::new(4.0, 3.0, -2.4)), block(Vec3::new(-4.0, 0.0, 2.4), Vec3::new(4.0, 3.0, 9.0))].concat();
        let shut = [shut, block(Vec3::new(-4.0, 1.9, -9.0), Vec3::new(4.0, 2.2, 9.0))].concat();
        w.insert_resource(floor(shut).world);
        let _ = e;
        until_done(&mut w, &[]);
        assert!(w.resource::<Player>().seat.is_some() && w.resource::<Driving>().note.is_some());
    }

    #[test]
    fn on_a_slope_the_door_is_stood_by_on_the_ground_as_it_is_there() {
        // Ground rising to its left (0.15 m a metre), the sedan lying on it.
        let slope = |x: f32, z: f32| Vec3::new(x, -0.15 * x, z);
        let (a, b, c, d) = (slope(-50.0, -50.0), slope(50.0, -50.0), slope(50.0, 50.0), slope(-50.0, 50.0));
        let mut rig = Rig::new(vec![[a, c, b], [a, d, c]]);
        let v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::from_rotation_z(-(0.15f32).atan()));
        let standing = |at: Vec3| at.y - slope(at.x, at.z).y - (HALF + RADIUS);
        for side in [-1.0f32, 1.0] {
            // Room at either door, stood on the ground there: up the slope
            // and down it (not level with the vehicle's middle, in the
            // ground or over it).
            let from = slope(side * 1.9, -1.2) + Vec3::Y * (HALF + RADIUS);
            let spot = v.door_spot(&mut rig.world, side, from, 0).expect("room at the door");
            assert!(v.beside(spot) == Some(side) && (0.0..0.1).contains(&standing(spot)), "side {side}: {spot}, {} m over standing there", standing(spot));
            // The way in stands them there (not floating, nor sunk in).
            let mut b = Boarding::new(&v, 0, from, from + Vec3::Y * EYE, 0.0, Some(spot), false);
            b.t = b.keys[1].time / b.total();
            let by = b.seat(&v, v.seat(), 3.5);
            assert!((by.hips + Vec3::Y * HIPS).distance(spot) < 1e-3 && by.sitting == 0.0, "side {side}: hips {} by the door at {spot}", by.hips);
        }
        // Out by the driver's door likewise, though the ground's higher there.
        let out = v.way_out(&mut rig.world, 0).expect("room");
        assert!(v.beside(out) == Some(-1.0) && (0.0..0.1).contains(&standing(out)), "out at {out}");
        // Past a drop too far to step down, it's level with the vehicle.
        let ledge = block(Vec3::new(-1.2, -3.0, -4.0), Vec3::new(50.0, 0.0, 4.0));
        let mut rig = Rig::new(ledge);
        let v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        assert!((v.stand_by(&mut rig.world, -1.42, 0.45).y - (HALF + RADIUS + 0.05)).abs() < 1e-4);
        assert!((v.stand_by(&mut rig.world, 1.42, 0.45).y - (HALF + RADIUS + 0.05)).abs() < 1e-4);
    }

    #[test]
    fn the_motorcycle_rider_swings_a_leg_over() {
        let mut v = Vehicle::new(Kind::Motorcycle, Vec3::ZERO, Quat::IDENTITY);
        v.steer = 0.0;
        let stand = Vec3::new(-1.0, HALF + RADIUS, 0.2);
        let mut b = Boarding::new(&v, 0, stand, stand + Vec3::Y * EYE, 0.0, None, false);
        let seat = v.seat();
        // Over the seat on the way: the hips well above where they end up.
        let highest = (0..=100).map(|k| { b.t = k as f32 / 100.0; b.seat(&v, seat, 3.5).hips.y }).fold(f32::MIN, f32::max);
        assert!(highest > seat.hips.y + 0.2, "{highest} over a seat at {}", seat.hips.y);
        b.t = 1.0;
        assert!(b.seat(&v, seat, 3.5).hips.distance(seat.hips) < 1e-5 && b.door() < 1e-5);
    }

    #[test]
    fn the_motorcycle_is_got_onto_from_anywhere_near_it() {
        // From behind its tail or before its nose: E (the hint says so),
        // round that end to the nearer side, and a leg over.
        for (x, z, side) in [(0.2f32, 2.2f32, 1.0f32), (-0.3, -2.3, -1.0)] {
            let (mut w, _) = by_a(Kind::Motorcycle, x, z, Vec::new());
            frame(&mut w, &[]);
            assert!(w.resource::<Driving>().door, "at {x}, {z}");
            frame(&mut w, &[KeyCode::KeyE]);
            assert!(w.resource::<Driving>().boarding.is_some_and(|b| b.side == side && b.count == 5), "at {x}, {z}");
            until_done(&mut w, &[]);
            assert!(w.resource::<Player>().seat.is_some_and(|s| s.sitting == 1.0), "at {x}, {z}");
        }
        // A wall along the nearer side: round to the other. Walled in on
        // both: no room beside it, said so; not on.
        let wall = |side: f32| block(Vec3::new(side * 0.3, 0.0, -1.5), Vec3::new(side * 0.6, 3.0, 1.5));
        let (mut w, _) = by_a(Kind::Motorcycle, 0.2, 2.2, wall(1.0));
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Driving>().boarding.is_some_and(|b| b.side == -1.0));
        let (mut w, _) = by_a(Kind::Motorcycle, 0.2, 2.2, [wall(1.0), wall(-1.0)].concat());
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Player>().seat.is_none() && w.resource::<Driving>().note.as_ref().is_some_and(|(n, _)| n == "No room beside it"));
        // Stood on a crate beside it as high as its seat: straight down
        // onto it.
        let (mut w, _) = by_a(Kind::Motorcycle, 0.9, 0.2, block(Vec3::new(0.55, 0.0, -0.5), Vec3::new(1.5, 1.0, 0.9)));
        w.resource_mut::<Player>().pos.y = 1.0 + HALF + RADIUS;
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Driving>().boarding.is_some_and(|b| b.count == 2));
        until_done(&mut w, &[]);
        assert!(w.resource::<Player>().seat.is_some_and(|s| s.sitting == 1.0));
    }

    #[test]
    fn the_motorcycle_leans_on_its_stand_parked_and_its_levers_fork_and_swingarm_go_as_it_is_ridden() {
        use Lamp::*;
        let (mut w, e) = by_a(Kind::Motorcycle, -1.2, 0.2, Vec::new());
        w.get_mut::<Ride>(e).unwrap().v.grounded = true;
        let piece = |w: &World, role: Role| {
            let ride = w.get::<Ride>(e).unwrap();
            let p = ride.pieces.iter().find(|p| p.role == role).unwrap();
            *w.get::<Transform>(p.entity).unwrap()
        };
        // Parked: over on its stand, its foot on the ground; the dials dark.
        frames(&mut w, &[], 40);
        let v = w.get::<Ride>(e).unwrap().v.clone();
        assert!(v.stand == 1.0 && (v.shown() * STAND.1).y.abs() < 0.002, "{}", v.stand);
        assert!(piece(&w, Role::Stand).rotation.angle_between(Quat::IDENTITY) < 1e-4);
        assert_eq!(w.get::<Ride>(e).unwrap().lit(Dash), [false]);
        // Getting on, it stays on its stand; on, it's lifted off it, the
        // stand folded up clear of the ground; the dials lit.
        frame(&mut w, &[KeyCode::KeyE]);
        frames(&mut w, &[], 20);
        assert_eq!(w.get::<Ride>(e).unwrap().v.stand, 1.0);
        until_done(&mut w, &[]);
        frames(&mut w, &[], 40);
        let v = w.get::<Ride>(e).unwrap().v.clone();
        assert!(v.stand == 0.0 && v.shown().angle_between(v.rot) < 1e-5);
        let (pivot, foot) = STAND;
        assert!(v.on(Role::Stand, foot).y > 0.25 && piece(&w, Role::Stand).rotation.angle_between(Quat::IDENTITY) > 1.0);
        assert_eq!(w.get::<Ride>(e).unwrap().lit(Dash), [true]);
        assert!(v.on(Role::Stand, pivot).distance(pivot) < 1e-5);
        // The back brake (Space) lights the brake lamp.
        frames(&mut w, &[KeyCode::Space], 12);
        assert_eq!(w.get::<Ride>(e).unwrap().lit(Brake), [true]);
        frames(&mut w, &[], 30);
        assert_eq!(w.get::<Ride>(e).unwrap().lit(Brake), [false]);
        // The front brake squeezes its lever back towards the right grip,
        // the clutch its own towards the left; each the other one not.
        let mut v = Vehicle::new(Kind::Motorcycle, Vec3::ZERO, Quat::IDENTITY);
        let tips = [Vec3::new(0.335, 1.155, -0.462), Vec3::new(-0.335, 1.155, -0.462)];
        let back = |v: &Vehicle, k: usize| v.on(Role::Lever(k), tips[k]).z - tips[k].z;
        v.cab.pedals[0] = 1.0;
        assert!(back(&v, 0) > 0.03 && back(&v, 1).abs() < 1e-5);
        (v.cab.pedals[0], v.cab.clutch) = (0.0, 1.0);
        assert!(back(&v, 1) > 0.03 && back(&v, 0).abs() < 1e-5);
        // Steered, the levers go round with the bars.
        v.steer = 1.0;
        let (_, bars) = v.control(Role::Bars).unwrap();
        assert!(v.on(Role::Lever(0), LEVERS[0]).distance(HEAD + bars * (LEVERS[0] - HEAD)) < 1e-5);
        // The fork's sliders ride up and down with the front wheel, along
        // the fork; the swingarm's end with the back one. No further than
        // they go.
        let rear = Vec3::new(0.0, MOTORCYCLE.wheel.0, MOTORCYCLE.wheels[1].1);
        for (travel, shown) in [(0.05f32, 0.05f32), (-0.08, -0.08), (0.3, SPRUNG.1), (-REACH_DOWN, -SPRUNG.0)] {
            v.travel = [travel; 4];
            assert!((v.hub(0).y - AXLE.y - shown).abs() < 1e-5 && (v.hub(1).y - rear.y - shown).abs() < 1e-5, "{travel}");
            assert!((v.hub(0) - AXLE).cross(HEAD - AXLE).length() < 1e-5);
            assert!(v.on(Role::Fork, AXLE).distance(v.hub(0)) < 1e-4 && v.on(Role::Swingarm, rear).distance(v.hub(1)) < 1e-4, "{travel}");
        }
        // As shown: the wheel and the fork where they are.
        w.get_mut::<Ride>(e).unwrap().v.travel = [0.06; 4];
        frame(&mut w, &[]);
        let ride = w.get::<Ride>(e).unwrap();
        let hub = ride.v.hub(0);
        assert!(w.get::<Transform>(ride.wheels[0]).unwrap().translation.distance(hub) < 1e-4);
        assert!(piece(&w, Role::Fork).translation.distance(HEAD + hub - AXLE) < 1e-4);
    }

    #[test]
    fn the_motorcycle_has_its_lamps_its_dials_on_its_bars_and_nothing_in_its_tyres_way() {
        use Lamp::*;
        let parts = motorcycle();
        let count = |lamp: Lamp| parts.iter().filter(|p| p.role == Role::Lamp(lamp)).count();
        // A headlamp; the tail lamp, the plate's and the lights' tell-tale;
        // a brake lamp; each side's indicators (front, back and the arrow
        // by the dials); the dials and the engine's warning.
        let lamps = [Head(0), Tail, Brake, Reverse, Turn(-1.0), Turn(1.0), Dash, Handbrake, Warning, Cabin];
        assert_eq!(lamps.map(count), [1, 3, 1, 0, 3, 3, 1, 0, 1, 0]);
        for p in &parts {
            let lamp = matches!(p.role, Role::Lamp(_));
            assert!(!lamp || (p.layers[BODY].is_empty() && p.layers[PAINT].is_empty()), "{:?}", p.role);
            assert_eq!(lamp, !p.layers[LAMPS].is_empty(), "{:?}", p.role);
        }
        // Unlit, all but the tell-tales and the plate's lamp show their lenses
        // (they're no specks).
        let big = |p: &&Part| p.layers[LAMPS].bounds().is_some_and(|(_, half)| half.max_element() > SPECK);
        assert_eq!(parts.iter().filter(|p| matches!(p.role, Role::Lamp(_))).filter(big).count(), 8);
        // The lamps in front (the headlamp, the indicators, the dials and
        // their tell-tales) turn with the bars; those behind stay.
        let mut v = Vehicle::new(Kind::Motorcycle, Vec3::ZERO, Quat::IDENTITY);
        v.steer = 1.0;
        let (_, bars) = v.control(Role::Bars).unwrap();
        for p in parts.iter().filter(|p| matches!(p.role, Role::Lamp(_))) {
            let (middle, _) = p.layers[LAMPS].bounds().unwrap();
            let turned = v.placed(p.role, p.pivot).map(|(_, turn)| turn);
            assert_eq!(turned, (middle.z < 0.0).then_some(bars), "{:?} at {middle}", p.role);
        }
        // The dials look up at the rider's eyes.
        let s = &MOTORCYCLE;
        for &(at, _, _) in DIALS[Kind::Motorcycle as usize] {
            assert!((dial_face(Kind::Motorcycle) * Vec3::Z).dot((s.eye - at).normalize()) > 0.9, "{at}");
        }
        // Nothing of it in the way of a tyre, however far the wheels ride
        // up or down and the bars turn (the tyre's as wide as its profile
        // so far out from its hub).
        let (r, h) = (s.wheel.0, s.wheel.1 * 0.5);
        let profile = [(0.215, h), (0.265, h), (0.296, 0.88 * h), (0.316, 0.6 * h), (r, 0.25 * h)];
        let width = |round: f32| {
            let k = profile.iter().position(|(o, _)| *o >= round).unwrap_or(profile.len() - 1).max(1);
            let ((a, wa), (b, wb)) = (profile[k - 1], profile[k]);
            wa + (wb - wa) * ((round - a) / (b - a)).clamp(0.0, 1.0)
        };
        for (travel, steer) in [(-SPRUNG.0, -1.0), (0.0, 0.0), (SPRUNG.1, 1.0), (SPRUNG.1, -1.0), (-SPRUNG.0, 1.0), (SPRUNG.1, 0.0)] {
            (v.travel, v.steer) = ([travel; 4], steer);
            let wheels = [(v.hub(0), v.control(Role::Bars).unwrap().1), (v.hub(1), Quat::IDENTITY)];
            for part in &parts {
                let placed = v.placed(part.role, part.pivot);
                for p in part.layers.iter().flat_map(|l| l.triangles()).flatten() {
                    let p = placed.map_or(p, |(at, turn)| at + turn * (p - part.pivot));
                    for (k, &(hub, turn)) in wheels.iter().enumerate() {
                        let q = turn.inverse() * (p - hub);
                        let round = Vec2::new(q.y, q.z).length();
                        let clear = round < 0.215 || round > r + 0.004 || q.x.abs() > width(round) + 0.002;
                        assert!(clear, "{:?} at {p} is in wheel {k}'s way ({travel} up, steered {steer})", part.role);
                    }
                }
            }
        }
        // Its stand's foot is flat on the ground as it leans on it.
        assert!((Quat::from_rotation_z(STAND_LEAN) * STAND.1).y.abs() < 0.002);
    }

    #[test]
    fn the_helicopter_has_its_lamps_its_dials_on_its_panel_and_its_rotors_clear_of_it() {
        use Lamp::*;
        let parts = helicopter();
        let count = |lamp: Lamp| parts.iter().filter(|p| p.role == Role::Lamp(lamp)).count();
        // The searchlight; the lights on the stabiliser's tips and the
        // tail, and the lights' tell-tale; the dials (and the map's screen
        // and the radios' windows); the engine's warning; a beacon on top
        // and one under.
        let lamps = [Head(0), Tail, Brake, Reverse, Turn(-1.0), Turn(1.0), Dash, Handbrake, Warning, Cabin, Beacon];
        assert_eq!(lamps.map(count), [1, 4, 0, 0, 0, 0, 1, 0, 1, 0, 2]);
        for p in &parts {
            let lamp = matches!(p.role, Role::Lamp(_));
            assert!(!lamp || (p.layers[BODY].is_empty() && p.layers[PAINT].is_empty()), "{:?}", p.role);
            assert_eq!(lamp, !p.layers[LAMPS].is_empty(), "{:?}", p.role);
        }
        // Unlit, all but the tell-tales show their lenses.
        let big = |p: &&Part| p.layers[LAMPS].bounds().is_some_and(|(_, half)| half.max_element() > SPECK);
        assert_eq!(parts.iter().filter(|p| matches!(p.role, Role::Lamp(_))).filter(big).count(), 7);
        // The dials are on the panel's face, looking at the pilot's eyes.
        let s = &HELICOPTER;
        let out = dial_face(Kind::Helicopter) * Vec3::Z;
        for &(at, _, _) in DIALS[Kind::Helicopter as usize] {
            assert!((at - PANEL).dot(out).abs() < 1e-4, "{at}");
            assert!(out.dot((s.eye - at).normalize()) > 0.8, "{at}");
        }
        // Nothing of it is in the main rotor's way, even with its blades
        // drooping at rest (their tips lowest), nor in the tail rotor's
        // (however it's turned); and the two never meet.
        let (_, _, tail) = rotors();
        let tail: Vec<Vec3> = tail.triangles().into_iter().flatten().filter(|p| Vec2::new(p.y, p.z).length() > 0.05).collect();
        let (lo, hi) = tail.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.x), hi.max(p.x)));
        let reach = tail.iter().map(|p| Vec2::new(p.y, p.z).length()).fold(0.0, f32::max);
        assert!(Vec2::new(TAIL_HUB.x - HUB.x, TAIL_HUB.z - reach - HUB.z).length() > ROTOR);
        for part in &parts {
            for p in part.layers.iter().flat_map(|l| l.triangles()).flatten() {
                let out = Vec2::new(p.x - HUB.x, p.z - HUB.z).length();
                let under = HUB.y + (out - BLADE_ROOT) * DROOP.tan() - 0.04;
                assert!(out < BLADE_ROOT + 0.1 || out > ROTOR || p.y < under, "{:?} at {p} is in the blades' way", part.role);
                let q = p - TAIL_HUB;
                let round = Vec2::new(q.y, q.z).length();
                assert!(round < 0.05 || round > reach + 0.01 || q.x < lo - 0.01 || q.x > hi + 0.01, "{:?} at {p} is in the tail rotor's way", part.role);
            }
        }
        // The blades droop parked, and cone up spun up, the more as the
        // collective lifts.
        let mut v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
        assert!(v.flap() < -0.03);
        v.rotor = 1.0;
        let level = v.flap();
        v.cab.collective = 1.0;
        assert!(level > 0.02 && v.flap() > level, "{level}, {}", v.flap());
        let tip = |v: &Vehicle| v.blade(1).transform_point(Vec3::X * (ROTOR - BLADE_ROOT));
        assert!(tip(&v).y > 0.1 && Vec2::new(tip(&v).x, tip(&v).z).length() > ROTOR - 0.01, "{}", tip(&v));
    }

    #[test]
    fn the_helicopters_beacons_flash_while_it_runs_and_its_blades_follow_its_rotor() {
        use Lamp::*;
        let (mut w, e) = by_a(Kind::Helicopter, -1.8, -0.2, Vec::new());
        let lit = |w: &World| w.get::<Ride>(e).unwrap().lit(Beacon);
        let tip = |w: &World| {
            let ride = w.get::<Ride>(e).unwrap();
            (w.get::<Transform>(ride.blades[0]).unwrap().rotation * Vec3::X).y
        };
        frame(&mut w, &[]);
        assert!(lit(&w) == [false, false] && tip(&w) < -0.03, "{}", tip(&w));
        frame(&mut w, &[KeyCode::KeyE]);
        until_done(&mut w, &[]);
        // In it: both flash together, about once a second, briefly; with its
        // lights switched off too.
        let (mut on, mut flashes, mut was) = (0, 0, false);
        for k in 0..240 {
            frame(&mut w, if k == 120 { &[KeyCode::KeyO] } else { &[] });
            let now = lit(&w);
            assert_eq!(now[0], now[1]);
            flashes += (now[0] && !was) as usize;
            (on, was) = (on + now[0] as usize, now[0]);
        }
        assert!((4..=5).contains(&flashes) && (25..70).contains(&on), "{flashes} flashes, lit {on} frames");
        assert!(!w.get::<Ride>(e).unwrap().lamps);
        // Spun up (as it would be by now, flying), the blades rise.
        w.get_mut::<Ride>(e).unwrap().v.rotor = 1.0;
        frame(&mut w, &[]);
        assert!(tip(&w) > 0.02, "{}", tip(&w));
        // Out of it, they're dark.
        frame(&mut w, &[KeyCode::KeyE]);
        until_done(&mut w, &[]);
        frame(&mut w, &[]);
        assert_eq!(lit(&w), [false, false]);
    }

    /// The models' assets, none of them made into meshes (each wreck in
    /// three pieces).
    fn fake_assets() -> VehicleAssets {
        let mut a = assets(&mut |_| Handle::default(), &mut |_| Handle::default(), false);
        a.wreck = std::array::from_fn(|_| (0..3).map(|k| (Handle::default(), Vec3::X * k as f32, Vec3::splat(0.3))).collect());
        a
    }

    /// `v` put in the world `w` (with the models' assets, if it has none
    /// yet) as [`spawn`] puts it.
    fn spawned(w: &mut World, v: Vehicle) -> Entity {
        if !w.contains_resource::<VehicleAssets>() {
            w.insert_resource(fake_assets());
        }
        let assets = w.remove_resource::<VehicleAssets>().unwrap();
        let e = spawn(&mut w.commands(), &assets, v, &mut Rng::new(1));
        w.flush();
        w.insert_resource(assets);
        e
    }

    /// A world with what [`wear`] needs, the game running, a sedan in it
    /// worn to `health` (driven, if `seated`), and the player at `at`.
    fn wearing(health: f32, seated: bool, at: Vec3) -> (World, Entity) {
        wearing_a(Kind::Sedan, health, seated, at)
    }

    /// As [`wearing`], a vehicle of `kind`.
    fn wearing_a(kind: Kind, health: f32, seated: bool, at: Vec3) -> (World, Entity) {
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(16));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings::default());
        w.insert_resource(Props::default());
        w.insert_resource(floor(Vec::new()).world);
        w.insert_resource(Combat::default());
        w.insert_resource(crate::explosives::Blasts::default());
        w.insert_resource(Effects::default());
        w.insert_resource(crate::effects::Gibs::default());
        w.insert_resource(Sfx::default());
        let v = Vehicle::new(kind, Vec3::new(10.0, 0.0, 0.0), Quat::IDENTITY);
        let seat = v.seat();
        let e = spawned(&mut w, v);
        w.get_mut::<Ride>(e).unwrap().driven = seated;
        w.get_mut::<Ride>(e).unwrap().health = health;
        let mut player = Player::default();
        (player.pos, player.seat) = (at, seated.then_some(seat));
        w.insert_resource(player);
        // (Still down as driving it this frame, either way: only [`drive`]
        // notices next frame that the driver's gone.)
        w.insert_resource(Driving { vehicle: Some(e), ..default() });
        (w, e)
    }

    #[test]
    fn a_prop_going_fast_into_a_vehicle_dents_it() {
        // An iron ball (0.3 m across, 110 kg) sent at a sedan's side: at 30
        // m/s, it's dented, about where it hit, much as by a rocket; at 5
        // m/s, not at all. (The sedan hardly moves either way: by how
        // suddenly it's set going, it wouldn't be hurt.)
        use bevy::ecs::system::RunSystemOnce;
        let mut dented = Vec::new();
        for speed in [30.0, 5.0] {
            let (mut w, e) = by_a_sedan(-20.0, 0.0, Vec::new());
            w.resource_mut::<Props>().physics = floor(Vec::new()).physics;
            w.insert_resource(physics::PhysicsSettings::default());
            w.insert_resource(crate::props::PhysicsReadout::default());
            w.insert_resource(crate::props::PropAssets::blank());
            w.insert_resource(Assets::<Mesh>::default());
            let frames = |w: &mut World, n: usize| {
                for _ in 0..n {
                    w.resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
                    w.run_system_once(crate::props::simulate).unwrap();
                    w.run_system_once(register).unwrap();
                }
            };
            frames(&mut w, 30);
            w.resource_mut::<Props>().dents.clear();
            let side = w.get::<Ride>(e).unwrap().v.pos + Vec3::new(-3.0, 0.75, 0.0);
            w.run_system_once(move |mut commands: Commands, assets: Res<crate::props::PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
                let ball = physics::Shape::Ball(0.15);
                crate::props::launch(&mut commands, &assets, &mut meshes, &mut props, ball, physics::Stuff::Steel, (side, Quat::IDENTITY), Vec3::X * speed);
            })
            .unwrap();
            frames(&mut w, 60);
            let dents: Vec<(Vec3, f32)> = w.resource::<Props>().dents.iter().filter(|d| d.0 == e).map(|d| (d.1, d.2)).collect();
            if let Some((at, _)) = dents.first() {
                assert!(at.x < 0.0 && at.y > 0.3 && at.z.abs() < 1.0, "at {speed} m/s, dented at {at}");
            }
            dented.push(dents.iter().map(|d| d.1).sum::<f32>());
        }
        assert!(dented[0] > 40.0 && dented[0] < 150.0 && dented[1] == 0.0, "dented {dented:?}");
    }

    #[test]
    fn the_joint_tools_hold_a_vehicle_as_they_hold_a_prop() {
        // A sedan on the floor, the player beside it: the weld tool, right
        // clicked on its side and then on the floor, holds it where it is
        // however hard it's driven; Unjoin on it lets it go, and it drives
        // off.
        use crate::spawn::{SpawnSettings, Spawnable};
        use bevy::ecs::system::RunSystemOnce;
        let (mut w, e) = by_a_sedan(3.5, 0.0, Vec::new());
        w.resource_mut::<Props>().physics = floor(Vec::new()).physics;
        w.insert_resource(physics::PhysicsSettings::default());
        w.insert_resource(crate::props::PhysicsReadout::default());
        w.insert_resource(SpawnSettings::default());
        let frames = |w: &mut World, throttle: f32, n: usize| {
            for _ in 0..n {
                w.resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
                let mut ride = w.get_mut::<Ride>(e).unwrap();
                (ride.controls, ride.driven) = (Controls { throttle, ..default() }, throttle != 0.0);
                w.run_system_once(crate::props::simulate).unwrap();
                w.run_system_once(register).unwrap();
            }
        };
        // Right clicked with `tool` on what's at `at`: what it says.
        let click = |w: &mut World, tool: Spawnable, at: Vec3| -> String {
            {
                let mut p = w.resource_mut::<Player>();
                let d = (at - p.eye()).normalize();
                (p.yaw, p.pitch) = (Frame::LEVEL.yaw(d), d.y.asin());
            }
            let used = move |mut s: ResMut<SpawnSettings>,
                             mut world: ResMut<CollisionWorld>,
                             p: Res<Player>,
                             mut props: ResMut<Props>,
                             bodies: Query<&crate::props::Prop>,
                             creatures: Query<(Entity, &crate::enemies::Creature)>| {
                crate::spawn::use_tool(tool, &mut s, &mut world, &p, &mut props, &bodies, &creatures)
            };
            w.run_system_once(used).unwrap()
        };
        frames(&mut w, 0.0, 30);
        let at = |w: &World| w.get::<Ride>(e).unwrap().v.pos;
        let start = at(&w);
        let weld = Spawnable::Joint(physics::Joint::Weld);
        assert_eq!(click(&mut w, weld, start + Vec3::Y * 0.8), "Weld: now right click what to join it to (or the world)");
        assert_eq!(click(&mut w, weld, Vec3::new(3.5, 0.0, -1.5)), "Weld made");
        let joins = &w.resource::<Props>().joins;
        assert!(joins.len() == 1 && joins[0].a == e && joins[0].b.is_none());
        frames(&mut w, 1.0, 120);
        assert!(at(&w).distance(start) < 0.05, "welded, it went from {start} to {}", at(&w));
        let side = at(&w) + Vec3::Y * 0.8;
        assert_eq!(click(&mut w, Spawnable::Unjoin, side), "1 joint taken off");
        frames(&mut w, 1.0, 120);
        assert!(at(&w).distance(start) > 3.0, "let go, it only went from {start} to {}", at(&w));
    }

    #[test]
    fn a_driver_killed_as_the_vehicle_blows_up_stays_where_they_came_back() {
        use bevy::ecs::system::RunSystemOnce;
        // Still in it: thrown out beside it, the vehicle a wreck.
        let (mut w, e) = wearing(0.0, true, Vec3::new(10.0, 1.0, 0.0));
        w.run_system_once(wear).unwrap();
        let (p, ride) = (w.resource::<Player>(), w.get::<Ride>(e).unwrap());
        assert!(ride.wrecked.is_some() && p.seat.is_none() && p.pos.distance(Vec3::new(10.0, 1.0, 0.0)) < 4.0, "{}", p.pos);
        assert!(w.resource::<Driving>().vehicle.is_none());
        // Killed by the same blow (back at the start, out of the seat, the
        // same frame): left there.
        let start = Vec3::new(-50.0, 1.0, 30.0);
        let (mut w, e) = wearing(0.0, false, start);
        w.run_system_once(wear).unwrap();
        assert!(w.get::<Ride>(e).unwrap().wrecked.is_some());
        assert_eq!(w.resource::<Player>().pos, start);
    }

    #[test]
    fn a_worn_out_skateboard_breaks_without_burning_or_blowing_up() {
        use bevy::ecs::system::RunSystemOnce;
        // Nearly worn out: no smoke, no fire, not burning down.
        let (mut w, e) = wearing_a(Kind::Skateboard, BURNING * 0.5, false, Vec3::new(-50.0, 1.0, 0.0));
        assert!(!w.get::<Ride>(e).unwrap().burning());
        for _ in 0..30 {
            w.run_system_once(wear).unwrap();
        }
        // (A puff sets the time till the next one; none, it runs down.)
        let ride = w.get::<Ride>(e).unwrap();
        assert!(ride.health == BURNING * 0.5 && ride.fumes < 0.0, "{} {}", ride.health, ride.fumes);
        // Worn out under its rider: they're off it, beside it, and it's in
        // pieces (gone), with no blast.
        let (mut w, e) = wearing_a(Kind::Skateboard, 0.0, true, Vec3::new(10.0, 1.0, 0.0));
        w.run_system_once(wear).unwrap();
        assert!(w.get::<Ride>(e).is_none(), "still whole");
        assert!(w.resource::<crate::explosives::Blasts>().0.is_empty(), "it blew up");
        let p = w.resource::<Player>();
        assert!(p.seat.is_none() && p.pos.distance(Vec3::new(10.0, 1.0, 0.0)) < 2.0, "{}", p.pos);
        assert!(w.resource::<Driving>().vehicle.is_none());
        // A sedan worn out blows up, as ever.
        let (mut w, e) = wearing(0.0, false, Vec3::new(-50.0, 1.0, 0.0));
        w.run_system_once(wear).unwrap();
        assert!(w.get::<Ride>(e).unwrap().wrecked.is_some() && !w.resource::<crate::explosives::Blasts>().0.is_empty());
    }

    /// The sedan's part that's `role`, nearest `near` (its pivot).
    fn part_of(ride: &Ride, role: Role, near: Vec3) -> &Piece {
        let parts = ride.pieces.iter().filter(|p| p.role == role);
        parts.min_by(|a, b| a.pivot.distance(near).total_cmp(&b.pivot.distance(near))).expect("no such part")
    }

    /// A pistol shot into the vehicle `e` at `local` (in its frame), and what
    /// comes of it.
    fn shoot(w: &mut World, e: Entity, local: Vec3) {
        use bevy::ecs::system::RunSystemOnce;
        let settings = PlayerSettings::default();
        let mut ride = w.get_mut::<Ride>(e).unwrap();
        let at = ride.v.pos + ride.v.rot * local;
        ride.harm_at(settings.gun_damage, at, &settings);
        w.run_system_once(wear).unwrap();
    }

    #[test]
    fn a_hit_on_the_left_door_wears_it_more_than_the_right() {
        let (mut w, e) = wearing(1.0, false, Vec3::new(-50.0, 1.0, 0.0));
        let settings = PlayerSettings::default();
        let mut ride = w.get_mut::<Ride>(e).unwrap();
        let at = ride.v.pos + Vec3::new(-0.9, 0.7, -0.3);
        ride.harm_at(settings.gun_damage, at, &settings);
        let door = |side: f32| part_of(&ride, Role::Door(side), Vec3::new(side, 0.7, -0.9)).harm;
        let (left, right) = (door(-1.0), door(1.0));
        assert!(left > 0.1 && right < left * 0.2, "{left} {right}");
        // Nothing at the far end; from a blast off to the left, the nearest
        // side of it; from nowhere in particular, a little everywhere.
        let boot = |ride: &Ride| part_of(ride, Role::Boot, Vec3::ZERO).harm;
        assert_eq!(boot(&ride), 0.0);
        let left_back = |ride: &Ride| part_of(ride, Role::Door(-1.0), Vec3::new(-1.0, 0.7, 0.3)).harm;
        let (before, right) = (left_back(&ride), door(1.0));
        let off = ride.v.pos + Vec3::new(-4.0, 0.7, 0.6);
        ride.harm_at(settings.gun_damage, off, &settings);
        let door = |side: f32| part_of(&ride, Role::Door(side), Vec3::new(side, 0.7, -0.9)).harm;
        assert!(left_back(&ride) > before + 0.1 && boot(&ride) < left_back(&ride) * 0.5 && door(1.0) == right, "{}", left_back(&ride));
        ride.harm(settings.gun_damage, &settings);
        assert!(boot(&ride) > 0.0 && boot(&ride) < 0.1, "{}", boot(&ride));
    }

    #[test]
    fn parts_break_in_stages_that_only_go_forward() {
        use bevy::ecs::system::RunSystemOnce;
        let (mut w, e) = wearing(1.0, false, Vec3::new(-50.0, 1.0, 0.0));
        let shards = |w: &mut World| w.query::<&Debris>().iter(w).count();
        let door = |w: &World| {
            let p = part_of(w.get::<Ride>(e).unwrap(), Role::Door(-1.0), Vec3::new(-1.0, 0.7, -0.9));
            (p.worn, p.shattered, p.loose, p.gone)
        };
        // The driver's door's window: whole after one shot, after two in
        // shards.
        let window = Vec3::new(-0.8, 1.3, -0.4);
        shoot(&mut w, e, window);
        assert_eq!((door(&w), shards(&mut w)), ((0, false, false, false), 0));
        shoot(&mut w, e, window);
        assert!(door(&w).1 && shards(&mut w) > 3, "{:?}", door(&w));
        // On: the paint battered, the latch gone (it swings), then off it
        // (whole, on debris of its own).
        while !door(&w).2 {
            shoot(&mut w, e, window);
        }
        assert_eq!(door(&w).0, 2);
        while !door(&w).3 {
            shoot(&mut w, e, window);
        }
        let gone = part_of(w.get::<Ride>(e).unwrap(), Role::Door(-1.0), Vec3::new(-1.0, 0.7, -0.9)).entity;
        let on = w.get::<ChildOf>(gone).unwrap().parent();
        assert!(on != e && w.get::<Debris>(on).is_some());
        // A headlight shot out goes dark, its light with it.
        let lamp = Vec3::new(-0.62, 0.83, -2.3);
        shoot(&mut w, e, lamp);
        shoot(&mut w, e, lamp);
        let ride = w.get::<Ride>(e).unwrap();
        assert!(part_of(ride, Role::Lamp(Lamp::Head(0)), lamp).dark && !part_of(ride, Role::Lamp(Lamp::Head(1)), lamp).dark);
        w.resource_mut::<Driving>().vehicle = Some(e);
        w.get_mut::<Ride>(e).unwrap().driven = true;
        w.run_system_once(animate).unwrap();
        let ride = w.get::<Ride>(e).unwrap();
        let lit = ride.lights.iter().map(|l| w.get::<SpotLight>(*l).unwrap().intensity > 0.0).collect::<Vec<_>>();
        assert_eq!(lit, [false, true]);
        // Only forward: all that harm forgotten, they stay as they came to be.
        let was: Vec<_> = ride.pieces.iter().map(|p| (p.worn, p.shattered, p.dark, p.loose, p.gone)).collect();
        for p in &mut w.get_mut::<Ride>(e).unwrap().pieces {
            p.harm = 0.0;
        }
        w.run_system_once(wear).unwrap();
        let now: Vec<_> = w.get::<Ride>(e).unwrap().pieces.iter().map(|p| (p.worn, p.shattered, p.dark, p.loose, p.gone)).collect();
        assert_eq!(was, now);
    }

    #[test]
    fn a_half_worn_vehicle_shows_several_broken_things_and_a_burning_one_is_battered_all_over() {
        for seed in 1..9 {
            let (mut w, e) = wearing(1.0, false, Vec3::new(-50.0, 1.0, 0.0));
            let mut rng = Rng::new(seed);
            let mut unit = || (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
            // Shots from all round (not from under it), landing anywhere on it.
            let mut anywhere = || {
                let boxes = SEDAN.boxes;
                let b = boxes[(unit() * boxes.len() as f32) as usize % boxes.len()];
                let mut p = Vec3::new(unit(), unit(), unit()) * 2.0 - Vec3::ONE;
                let axis = (unit() * 3.0) as usize % 3;
                p[axis] = if unit() < 0.5 && axis != 1 { -1.0 } else { 1.0 };
                b.point(p)
            };
            let health = |w: &World| w.get::<Ride>(e).unwrap().health;
            while health(&w) > 0.5 {
                shoot(&mut w, e, anywhere());
            }
            let ride = w.get::<Ride>(e).unwrap();
            let broken = ride.pieces.iter().filter(|p| p.shattered || p.dark || p.loose).count() + ride.rims.iter().filter(|r| r.off).count();
            assert!(broken >= 3, "seed {seed}: {broken} broken at half");
            while !w.get::<Ride>(e).unwrap().burning() {
                shoot(&mut w, e, anywhere());
            }
            let ride = w.get::<Ride>(e).unwrap();
            assert!(ride.pieces.iter().filter(|p| p.layers[PAINT].is_some() && !p.gone).all(|p| p.worn == 2));
        }
    }

    #[test]
    fn blown_up_its_glass_shatters_its_doors_spring_open_and_its_rims_come_off() {
        use bevy::ecs::system::RunSystemOnce;
        let (mut w, e) = wearing(0.0, false, Vec3::new(-50.0, 1.0, 0.0));
        w.run_system_once(wear).unwrap();
        let ride = w.get::<Ride>(e).unwrap();
        assert!(ride.wrecked.is_some());
        assert!(ride.pieces.iter().filter(|p| p.layers[GLASS].is_some()).all(|p| p.shattered));
        assert!(ride.pieces.iter().filter(|p| p.hinge.is_some()).all(|p| p.loose && p.swing > 3.0));
        assert!(ride.rims.len() == 4 && ride.rims.iter().all(|r| r.off));
        // And they swing open.
        w.run_system_once(animate).unwrap();
        let ride = w.get::<Ride>(e).unwrap();
        assert!(ride.pieces.iter().filter(|p| p.hinge.is_some()).all(|p| p.open > 0.0));
    }

    #[test]
    fn loose_doors_and_lids_swing_with_how_it_moves() {
        let assets = fake_assets();
        let looks = &assets.looks[Kind::Sedan as usize];
        let loose = |role: Role, near: Vec3| {
            let look = looks.iter().filter(|l| l.role == role).min_by(|a, b| a.pivot.distance(near).total_cmp(&b.pivot.distance(near))).unwrap();
            let mut p = Piece::new(look, Entity::PLACEHOLDER, [None; 4]);
            p.loose = true;
            p
        };
        let run = |p: &mut Piece, feel: Vec3, wind: Vec3| {
            for _ in 0..60 {
                p.swing(feel, wind, 1.0 / 60.0);
            }
            p.open
        };
        let parked = Vec3::NEG_Y * GRAVITY;
        // Parked level, a door stays shut and the bonnet down.
        let mut door = loose(Role::Door(1.0), Vec3::new(1.0, 0.7, -0.9));
        let mut bonnet = loose(Role::Bonnet, Vec3::ZERO);
        assert_eq!((run(&mut door, parked, Vec3::ZERO), run(&mut bonnet, parked, Vec3::ZERO)), (0.0, 0.0));
        // Ajar, braking hard (pushed forwards, -z), the doors swing open;
        // turning left (pushed right, +x), the right one does.
        let mut left = loose(Role::Door(-1.0), Vec3::new(-1.0, 0.7, -0.9));
        (door.open, left.open) = (0.15, 0.15);
        let braking = parked + Vec3::NEG_Z * 8.0;
        assert!(run(&mut door, braking, Vec3::ZERO) > 0.5 && run(&mut left, braking, Vec3::ZERO) > 0.5);
        let mut door = loose(Role::Door(1.0), Vec3::new(1.0, 0.7, -0.9));
        door.open = 0.15;
        assert!(run(&mut door, parked + Vec3::X * 6.0, Vec3::ZERO) > 0.5);
        // At speed the wind lifts a loose bonnet ajar; the doors it pushes
        // shut.
        bonnet.open = 0.05;
        assert!(run(&mut bonnet, parked, Vec3::Z * 25.0) > 0.3, "{}", bonnet.open);
        let mut door = loose(Role::Door(1.0), Vec3::new(1.0, 0.7, -0.9));
        door.open = 0.8;
        assert!(run(&mut door, parked, Vec3::Z * 25.0) < 0.3);
        // Never past its stops.
        assert!(door.open >= 0.0 && bonnet.open <= LID_OPEN);
    }

    #[test]
    fn with_the_simulation_paused_nothing_on_them_moves() {
        use bevy::ecs::system::RunSystemOnce;
        // A loose bonnet lifted (as by the wind at speed), the car now
        // standing: it falls shut; but not while the simulation's paused.
        let (mut w, e) = wearing(1.0, false, Vec3::new(-50.0, 1.0, 0.0));
        let lifted = |w: &mut World| {
            let mut ride = w.get_mut::<Ride>(e).unwrap();
            let bonnet = ride.pieces.iter_mut().find(|p| p.role == Role::Bonnet).unwrap();
            if !bonnet.loose {
                (bonnet.loose, bonnet.open) = (true, 0.6);
            }
            bonnet.open
        };
        lifted(&mut w);
        w.resource_mut::<GameState>().frozen = true;
        for _ in 0..30 {
            w.run_system_once(animate).unwrap();
        }
        assert_eq!(lifted(&mut w), 0.6);
        w.resource_mut::<GameState>().frozen = false;
        for _ in 0..30 {
            w.run_system_once(animate).unwrap();
        }
        assert!(lifted(&mut w) < 0.5, "{}", lifted(&mut w));
    }

    #[test]
    fn a_crash_dents_the_side_that_hit() {
        let mut v = Vehicle::new(Kind::Sedan, Vec3::new(5.0, 0.0, 0.0), Quat::IDENTITY);
        // Thrown back (+z): it hit something ahead.
        v.crashed(Vec3::Z * 12.0);
        let at = v.crashed_at() - v.pos;
        assert!(at.z < -2.0 && at.x.abs() < 0.5, "{at}");
        v.crashed(Vec3::X * 3.0);
        assert!(v.crashed_at().z - v.pos.z < -2.0, "the hardest one counts");
        v.crashed(Vec3::NEG_X * 20.0);
        assert!(v.crashed_at().x - v.pos.x > 0.8, "{}", v.crashed_at());
    }

    #[test]
    fn wrecks_fall_apart_when_their_time_is_up_or_they_take_enough() {
        use bevy::ecs::system::RunSystemOnce;
        let pieces = |w: &mut World| w.query::<&Debris>().iter(w).count();
        // A wreck that has smoked its last: in pieces (its body's, and its
        // four wheels), slumping, and gone.
        let (mut w, e) = wearing(0.3, false, Vec3::new(-50.0, 1.0, 0.0));
        w.get_mut::<Ride>(e).unwrap().wrecked = Some(WRECK_FIRE + WRECK_SMOKE - 0.005);
        let on_it = |p: &&Piece| !matches!(p.role, Role::Shell(_) | Role::Pane);
        let ride = w.get::<Ride>(e).unwrap();
        let (whole, specks) = (ride.pieces.iter().filter(on_it).count(), ride.pieces.iter().filter(on_it).filter(|p| p.half.max_element() <= SPECK).count());
        w.run_system_once(wear).unwrap();
        assert!(w.get_entity(e).is_err(), "still there");
        // (Its shell in pieces, and what's on it whole: its wheels; its
        // doors, lids and lamps, the aerial, and the controls inside; all
        // but the lights on the dashboard, too small to see go.)
        assert_eq!((whole, specks, pieces(&mut w)), (35, 5, 3 + 4 + 30));
        let slow = w.query::<&Debris>().iter(&w).map(|d| d.vel.length()).fold(0.0, f32::max);
        assert!(slow < 2.0, "{slow}");
        // One that isn't yet: still there, burning then smoking.
        let (mut w, e) = wearing(0.3, false, Vec3::new(-50.0, 1.0, 0.0));
        w.get_mut::<Ride>(e).unwrap().wrecked = Some(WRECK_FIRE + 1.0);
        w.run_system_once(wear).unwrap();
        assert!(w.get_entity(e).is_ok() && pieces(&mut w) == 0);
        // Shot to pieces: thrown from where it was hit, harder.
        let mut ride = w.get_mut::<Ride>(e).unwrap();
        ride.harm_at(10_000.0, Vec3::new(8.0, 0.5, 0.0), &PlayerSettings::default());
        assert!(ride.done());
        w.run_system_once(wear).unwrap();
        assert!(w.get_entity(e).is_err());
        let fast = w.query::<&Debris>().iter(&w).map(|d| d.vel.x).fold(0.0, f32::max);
        assert!(fast > 2.0, "{fast}");
        // A new wreck holds a share of a new vehicle's health, and its own
        // blast doesn't take it.
        let (mut w, e) = wearing(0.0, false, Vec3::new(-50.0, 1.0, 0.0));
        w.run_system_once(wear).unwrap();
        let mut ride = w.get_mut::<Ride>(e).unwrap();
        assert_eq!((ride.wrecked.is_some(), ride.health), (true, WRECK_HEALTH));
        ride.harm(1000.0, &PlayerSettings::default());
        assert_eq!(ride.health, WRECK_HEALTH);
    }

    #[test]
    fn getting_out_finds_room() {
        // Out of the driver's door, unless there's a wall there.
        let mut world = floor(Vec::new());
        let v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        let out = v.way_out(&mut world.world, 0).expect("room");
        assert!(out.x < -1.0 && (out.y - (HALF + RADIUS)).abs() < 0.1, "{out}");
        let mut world = floor(block(Vec3::new(-1.6, 0.0, -5.0), Vec3::new(-1.0, 3.0, 5.0)));
        let out = v.way_out(&mut world.world, 0).expect("room");
        assert!(out.x > 1.0, "{out}");
    }

    #[test]
    fn parking_finds_level_room_for_each() {
        // A big block beside the start, and the start on the floor.
        let mut world = floor(block(Vec3::new(3.0, 0.0, -20.0), Vec3::new(30.0, 4.0, 20.0))).world;
        let spots = parking(&mut world, Vec3::ZERO, Vec3::NEG_Z, &Kind::ALL, &fake_assets().swings());
        assert_eq!(spots.len(), Kind::ALL.len(), "{spots:?}");
        let mut scratch = Vec::new();
        for (k, (kind, at, rot)) in spots.iter().enumerate() {
            assert!(at.y.abs() < 0.01 && at.length() > 5.0, "{kind:?} at {at}");
            let v = Vehicle::new(*kind, *at, *rot);
            for b in v.boxes() {
                assert!(!physics::overlaps(&mut world, &b, &mut scratch), "{kind:?} in the block at {at}");
                for (other, oat, orot) in &spots[k + 1..] {
                    let o = Vehicle::new(*other, *oat, *orot);
                    *world.boxes_mut() = o.boxes().collect();
                    assert!(!physics::overlaps(&mut world, &b, &mut scratch), "{kind:?} on top of {other:?}");
                    world.boxes_mut().clear();
                }
            }
        }
        // Each can be got into by every door, the others parked round it
        // (nor does it stop them being got into).
        let swings = fake_assets().swings();
        for (k, (kind, at, rot)) in spots.iter().enumerate() {
            *world.boxes_mut() = spots.iter().enumerate().filter(|(j, _)| *j != k).flat_map(|(_, (o, p, r))| Vehicle::new(*o, *p, *r).boxes().collect::<Vec<_>>()).collect();
            let v = Vehicle::new(*kind, *at, *rot);
            assert!(v.doors_clear(&mut world, &swings[*kind as usize], &mut scratch), "{kind:?} at {at} blocked: {spots:?}");
        }
    }

    #[test]
    fn doors_are_kept_clear() {
        // Every kind with a door has one that swings out past where it's
        // stood by to get in.
        let swings = fake_assets().swings();
        for kind in Kind::ALL {
            let doored = kind.seats().iter().any(|s| kind.doorway(s.row).door.is_some());
            assert_eq!(!swings[kind as usize].is_empty(), doored, "{kind:?}");
        }
        // A sedan with a jeep beside it, a stride from its side: in by
        // neither door on that side. Further off, the sedan's doors clear
        // it, and room to stand by them.
        let mut world = floor(Vec::new()).world;
        let mut scratch = Vec::new();
        let sedan = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        for (x, clear) in [(2.6, false), (3.4, true)] {
            *world.boxes_mut() = Vehicle::new(Kind::Jeep, Vec3::new(x, 0.0, 0.0), Quat::IDENTITY).boxes().collect();
            assert_eq!(sedan.doors_clear(&mut world, &swings[Kind::Sedan as usize], &mut scratch), clear, "the jeep {x} m off");
        }
        // A post where its right front door would be, open (out of the way
        // of where it's stood by to get in): room to stand, but no way in.
        let open = swings[Kind::Sedan as usize].iter().filter(|s| s.at.z < 0.0).max_by(|a, b| a.at.x.total_cmp(&b.at.x)).unwrap().at;
        let mut world = floor(block(open - Vec3::splat(0.05), open + Vec3::splat(0.05))).world;
        assert!((0..SEDAN_SEATS.len()).all(|k| [-1.0, 1.0].into_iter().all(|side| sedan.by_door(&mut world, side, k).is_some())));
        assert!(!sedan.doors_clear(&mut world, &swings[Kind::Sedan as usize], &mut scratch), "the door at {open} opens into the post");
    }

    #[test]
    fn parking_drops_them_over_what_is_in_the_way() {
        // Low posts all over the ground: nowhere to put a wheel down
        // between them (narrower than the skateboard), so they're parked
        // just over the posts, to drop.
        let mut tris = Vec::new();
        for i in -45..=45 {
            for j in -45..=45 {
                let at = Vec3::new(i as f32, 0.0, j as f32);
                tris.extend(block(at - Vec3::new(0.4, 0.0, 0.4), at + Vec3::new(0.4, 0.3, 0.4)));
            }
        }
        let mut world = floor(tris).world;
        let spots = parking(&mut world, Vec3::ZERO, Vec3::NEG_Z, &Kind::ALL, &fake_assets().swings());
        assert_eq!(spots.len(), Kind::ALL.len(), "{spots:?}");
        let mut scratch = Vec::new();
        for (kind, at, rot) in &spots {
            assert!(at.y > 0.29 && at.y < LIFT, "{kind:?} at {at}");
            assert!(Vehicle::new(*kind, *at, *rot).boxes().all(|b| !physics::overlaps(&mut world, &b, &mut scratch)), "{kind:?} at {at}");
        }
    }

    /// Vehicles where down isn't straight down: on a ball, between two, in
    /// a can.
    mod round {
        use super::*;
        use crate::procedural::pull::Mass;

        /// The simulation and the collision world of `tris`, both pulled by
        /// `field`.
        fn pulled(tris: Vec<[Vec3; 3]>, field: Field) -> Rig {
            let mut rig = Rig::new(tris);
            rig.physics.set_field(field.clone());
            rig.world.pull = field;
            rig
        }

        /// A smooth ball `r` round at the middle of the world, pulling.
        fn ball(r: f32) -> Rig {
            pulled(crate::physics::tests::globe(Vec3::ZERO, r, 48, false), Field::new(vec![Mass::ball(Vec3::ZERO, r)]))
        }

        /// A `kind` stood on the ground of `rig` under `over` (along the
        /// way up there), facing along `facing` as near as it can there.
        fn stood(rig: &mut Rig, kind: Kind, over: Vec3, facing: Vec3) -> Vehicle {
            let pull = rig.world.pull.at(over);
            let frame = Frame::upright(pull.up);
            let reach = pull.height + 5.0;
            let hit = rig.world.ray(over, over - pull.up * reach).expect("ground under it");
            let at = over - pull.up * reach * hit.t;
            let mut v = Vehicle::new(kind, at + pull.up * 0.03, frame.turned(frame.yaw(facing)));
            v.stand_in(&rig.world.pull);
            v
        }

        /// How far round from `b` `a` is (radians), however small.
        fn apart(a: Vec3, b: Vec3) -> f32 {
            a.cross(b).length().atan2(a.dot(b))
        }

        #[test]
        fn parked_on_the_top_the_side_and_the_underside_of_a_ball_each_rests_upright() {
            let r = 16.0;
            let ways = [Vec3::Y, Vec3::X, Vec3::new(-1.0, -1.0, 0.5).normalize(), Vec3::NEG_Y];
            for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep, Kind::Helicopter] {
                for way in ways {
                    let mut rig = ball(r);
                    let facing = way.any_orthonormal_vector();
                    let mut v = stood(&mut rig, kind, way * (r + 1.0), facing);
                    rig.frames(std::slice::from_mut(&mut v), NOTHING, 1.5);
                    let (at, mut rocking) = (v.pos, 0.0f32);
                    for _ in 0..120 {
                        rig.frames(std::slice::from_mut(&mut v), NOTHING, DT);
                        rocking = rocking.max(v.ang.length());
                    }
                    let label = format!("{kind:?} parked on the ball at {way}");
                    assert!(rocking < 0.02, "{label}: rocking at {rocking} rad/s");
                    let up = v.pos.normalize();
                    assert!(apart(up, way) < 0.02 && v.pos.distance(at) < 0.03, "{label}: crept from {at} to {}", v.pos);
                    assert!((v.pos.length() - r).abs() < 0.12, "{label}: {} m from the middle", v.pos.length());
                    assert!(apart(v.rot * Vec3::Y, up) < 0.08 && v.up().distance(up) < 1e-3, "{label}: its up {}", v.rot * Vec3::Y);
                    assert!(v.grounded && v.vel.length() < 0.05 && !v.overturned(), "{label}: going {}, on the ground {}", v.vel, v.grounded);
                }
            }
        }

        /// Ahead at about `speed` (m/s), the throttle eased to hold it.
        fn cruise(v: &Vehicle, speed: f32) -> Controls {
            Controls { throttle: ((speed - v.speed()) * 0.5).clamp(-1.0, 1.0), ..AHEAD }
        }

        #[test]
        fn driven_ahead_round_a_ball_it_comes_back_where_it_started_on_its_wheels() {
            // Over the top, down its side, along under it and up again, at
            // a steady pace, its driver holding the heading it set off on (in
            // its frame, carried round with it: straight on), on the same
            // great circle; the motorcycle round a small one too, kept up by
            // its rider all the way.
            for (kind, r, speed) in [(Kind::Jeep, 40.0, 14.0), (Kind::Sedan, 40.0, 12.0), (Kind::Motorcycle, 40.0, 12.0), (Kind::Motorcycle, 16.0, 8.0)] {
                let mut rig = ball(r);
                let mut v = stood(&mut rig, kind, Vec3::Y * (r + 1.0), Vec3::NEG_Z);
                rig.frames(std::slice::from_mut(&mut v), NOTHING, 0.5);
                let (start, yaw) = (v.pos, v.yaw());
                let (mut round, mut last, mut t) = (0.0, start, 0.0);
                while round < TAU {
                    let c = Controls { steer: v.steer_toward(yaw), ..cruise(&v, speed) };
                    rig.frame(&mut v, c, true);
                    (round, last, t) = (round + apart(last, v.pos), v.pos, t + DT);
                    let label = format!("{kind:?} round a ball {r} m round, {:.0}° round at {}", round.to_degrees(), v.pos);
                    let up = v.pos.normalize();
                    assert!(v.pos.x.abs() < 0.75 && (v.pos.length() - r).abs() < 0.2, "{label}: strayed");
                    assert!(v.grounded && apart(v.rot * Vec3::Y, up) < 0.12, "{label}: off its wheels, its up {}", v.rot * Vec3::Y);
                    assert!(apart(v.up(), up) < 0.01, "{label}: its frame's up {}", v.up());
                    assert!(wrap(v.yaw() - yaw).abs() < 0.05, "{label}: heading {} from {yaw}", v.yaw());
                    if t > 3.0 {
                        assert!((v.speed() - speed).abs() < 1.0, "{label}: going {}", v.speed());
                    }
                    assert!(t < 3.0 + TAU * r / speed * 1.2, "{label}: never got round");
                }
                assert!(v.pos.distance(start) < 1.5, "{kind:?}: back at {} from {start}", v.pos);
            }
        }

        /// Two balls `r` round, their middles `apart` along x.
        fn two(r: f32, apart: f32) -> Rig {
            let (a, b) = (Vec3::ZERO, Vec3::X * apart);
            let mut tris = crate::physics::tests::globe(a, r, 48, false);
            tris.extend(crate::physics::tests::globe(b, r, 48, false));
            pulled(tris, Field::new(vec![Mass::ball(a, r), Mass::ball(b, r)]))
        }

        #[test]
        fn let_go_between_two_balls_it_falls_to_the_nearer_and_lands_on_its_wheels() {
            // Ten metres between them; let go of three metres from the one
            // or the other, turned any way, it comes down on that one and
            // turns over onto its wheels (E, if it lands wrong).
            let r = 10.0;
            for (kind, from, onto) in [(Kind::Sedan, 13.0, 0.0), (Kind::Jeep, 17.0, 30.0), (Kind::Motorcycle, 13.5, 0.0), (Kind::Sedan, 15.5, 30.0)] {
                let mut rig = two(r, 30.0);
                let turn = Quat::from_rotation_z(0.6) * Quat::from_rotation_x(-0.4);
                let mut v = Vehicle::new(kind, Vec3::new(from, 0.5, 0.0), turn);
                v.stand_in(&rig.world.pull);
                rig.frames(std::slice::from_mut(&mut v), NOTHING, 4.0);
                if v.overturned() {
                    v.flip();
                    rig.frames(std::slice::from_mut(&mut v), NOTHING, 3.0);
                }
                let middle = Vec3::X * onto;
                let (out, label) = ((v.pos - middle).normalize(), format!("{kind:?} let go of at x = {from}"));
                assert!((v.pos.distance(middle) - r).abs() < 0.2, "{label}: at {}, {} m from the middle of the one at x = {onto}", v.pos, v.pos.distance(middle));
                assert!(v.grounded && apart(v.rot * Vec3::Y, out) < 0.12 && v.vel.length() < 0.2, "{label}: at {} its up {} going {} on its wheels {}", v.pos, v.rot * Vec3::Y, v.vel, v.grounded);
                assert!(apart(v.up(), out) < 0.01, "{label}: its frame's up {} at {}", v.up(), v.pos);
            }
        }

        #[test]
        fn on_its_roof_on_the_side_of_a_ball_it_stays_till_turned_back_over_for_the_way_up_there() {
            // Upside down on the side of a ball (up along x): wrong way up
            // for there, it stays so; turned back over, it's on its wheels,
            // upright for there.
            let r = 16.0;
            let mut rig = ball(r);
            let mut v = Vehicle::new(Kind::Sedan, Vec3::X * (r + 2.2), Quat::from_rotation_arc(Vec3::Y, Vec3::NEG_X));
            v.stand_in(&rig.world.pull);
            rig.frames(std::slice::from_mut(&mut v), NOTHING, 3.0);
            assert!(v.overturned() && apart(v.rot * Vec3::Y, Vec3::NEG_X) < 0.3, "at {} its up {}", v.pos, v.rot * Vec3::Y);
            v.flip();
            rig.frames(std::slice::from_mut(&mut v), NOTHING, 4.0);
            let up = v.pos.normalize();
            assert!(!v.overturned() && !v.flipping() && v.grounded && apart(v.rot * Vec3::Y, up) < 0.1, "at {} its up {}", v.pos, v.rot * Vec3::Y);
        }

        #[test]
        fn the_helicopter_lifts_off_the_side_of_a_ball_hovers_and_comes_back_down() {
            // On the side of a ball (up along x): up along x as it climbs,
            // upright for it; held there, it hovers; and down again.
            let r = 16.0;
            let mut rig = ball(r);
            let mut v = stood(&mut rig, Kind::Helicopter, Vec3::X * (r + 1.0), Vec3::NEG_Z);
            rig.frames(std::slice::from_mut(&mut v), NOTHING, 0.5);
            let sat = v.pos;
            let lift = |k: f32| Controls { throttle: 0.0, lift: k, ..AHEAD };
            run(&mut v, &mut rig, lift(0.0), 3.0);
            assert!(v.rotor > 0.9 && v.grounded && v.pos.distance(sat) < 0.1, "spun up on its skids, at {} from {sat}", v.pos);
            run(&mut v, &mut rig, lift(1.0), 2.0);
            let high = v.pos.length() - r;
            assert!(high > 8.0 && !v.grounded, "climbed to {} ({high} m up)", v.pos);
            assert!(Vec2::new(v.pos.y, v.pos.z).length() < 0.5, "climbed along its up, to {}", v.pos);
            assert!(apart(v.rot * Vec3::Y, Vec3::X) < 0.1 && apart(v.up(), Vec3::X) < 0.01, "its up {}", v.rot * Vec3::Y);
            // (Held, it stops climbing and stays there.)
            run(&mut v, &mut rig, lift(0.0), 2.0);
            let held = v.pos;
            run(&mut v, &mut rig, lift(0.0), 3.0);
            assert!(v.pos.distance(held) < 0.5 && v.vel.length() < 0.3, "drifted from {held} to {} going {}", v.pos, v.vel);
            // Down onto its skids.
            run(&mut v, &mut rig, lift(-1.0), 6.0);
            run(&mut v, &mut rig, lift(0.0), 1.0);
            assert!(v.grounded && (v.pos.length() - r).abs() < 0.2 && apart(v.rot * Vec3::Y, v.pos.normalize()) < 0.1, "landed at {} its up {}", v.pos, v.rot * Vec3::Y);
        }

        #[test]
        fn the_helicopter_flies_round_a_ball_and_hovers_where_the_pull_between_two_is_weak() {
            // Ahead, round a ball, a steady height over its ground all the way
            // round; and between two balls, where their pulls all but cancel
            // out, it hangs there, neither flung off nor spun about.
            let r = 16.0;
            let mut rig = ball(r);
            let mut v = stood(&mut rig, Kind::Helicopter, Vec3::Y * (r + 1.0), Vec3::NEG_Z);
            run(&mut v, &mut rig, Controls { throttle: 0.0, lift: 1.0, ..AHEAD }, 4.0);
            let (start, yaw) = (v.pos.length(), v.yaw());
            let (mut round, mut last, mut t) = (0.0, v.pos, 0.0);
            while round < TAU {
                // (Holding its height over the ground: climbing as it sinks.)
                let lift = ((start - v.pos.length()) * 0.5 - v.frame.rise(v.vel) * 0.3).clamp(-1.0, 1.0);
                let c = Controls { throttle: 0.6, lift, steer: v.steer_toward(yaw), ..AHEAD };
                run(&mut v, &mut rig, c, DT);
                (round, last, t) = (round + apart(last, v.pos), v.pos, t + DT);
                let label = format!("{:.0}° round at {}", round.to_degrees(), v.pos);
                assert!((v.pos.length() - start).abs() < 3.0 && v.pos.x.abs() < 3.0, "{label}: strayed from {start} m out");
                assert!(apart(v.up(), v.pos.normalize()) < 0.15 && apart(v.rot * Vec3::Y, v.pos.normalize()) < 0.5, "{label}: its up {}", v.rot * Vec3::Y);
                assert!(t < 30.0, "{label}: never got round");
            }
            let mut rig = two(10.0, 30.0);
            let mut v = Vehicle::new(Kind::Helicopter, Vec3::new(15.0, 0.0, 0.0), Quat::from_rotation_z(-FRAC_PI_2));
            (v.rotor, v.vel) = (1.0, Vec3::new(1.0, 0.5, 0.0));
            v.stand_in(&rig.world.pull);
            for k in 0..(5.0 / DT) as usize {
                run(&mut v, &mut rig, Controls { throttle: 0.0, lift: 0.0, ..AHEAD }, DT);
                assert!(v.vel.length() < 8.0 && v.ang.length() < 5.0 && v.pos.is_finite(), "frame {k}: at {} going {} turning {}", v.pos, v.vel, v.ang);
            }
            assert!(v.pos.distance(Vec3::new(15.0, 0.0, 0.0)) < 6.0 && v.vel.length() < 1.5, "wandered off to {} going {}", v.pos, v.vel);
        }

        #[test]
        fn the_helicopter_climbs_from_one_ball_over_to_another_and_lands_on_it() {
            // The other ball overhead, 20 m off (room for its rotor as it
            // turns over): climbing on and on, it's carried well over the way
            // up turning over between them (its frame turning after it), and
            // let down, it lands on the other.
            let r = 10.0;
            let mut rig = two(r, 40.0);
            let mut v = stood(&mut rig, Kind::Helicopter, Vec3::X * (r + 1.0), Vec3::NEG_Z);
            let lift = |k: f32| Controls { throttle: 0.0, lift: k, ..AHEAD };
            run(&mut v, &mut rig, lift(0.0), 3.0);
            let mut t = 0.0;
            while v.pos.x < 24.0 {
                run(&mut v, &mut rig, lift(1.0), DT);
                t += DT;
                assert!(t < 6.0 && v.pos.y.abs() < 2.0 && v.pos.z.abs() < 2.0, "climbing, at {} after {t:.1} s", v.pos);
                assert!(v.pos.x < 13.0 || v.vel.x > 5.0, "turned back, at {} going {}", v.pos, v.vel);
            }
            run(&mut v, &mut rig, lift(-1.0), 6.0);
            run(&mut v, &mut rig, lift(0.0), 1.0);
            let out = (v.pos - Vec3::X * 40.0).normalize();
            assert!(v.grounded && (v.pos.distance(Vec3::X * 40.0) - r).abs() < 0.3, "down at {}", v.pos);
            assert!(apart(v.rot * Vec3::Y, out) < 0.1 && apart(v.up(), out) < 0.02, "its up {} at {}", v.rot * Vec3::Y, v.pos);
        }

        #[test]
        fn sticky_wheels_on_the_side_of_a_ball_press_as_hard_as_on_its_top() {
            // (Pulled towards the ground as much more as the field doesn't
            // press them onto it: on the side of a ball, it does, all of it.)
            let r = 16.0;
            let sticky = Controls { stick: 1.0, ..NOTHING };
            let rest = |way: Vec3| {
                let mut rig = ball(r);
                let mut v = stood(&mut rig, Kind::Sedan, way * (r + 1.0), way.any_orthonormal_vector());
                run(&mut v, &mut rig, sticky, 2.0);
                v.pos.length()
            };
            let (top, side) = (rest(Vec3::Y), rest(Vec3::X));
            assert!((top - side).abs() < 0.01, "{top} m out on top, {side} on its side");
        }

        #[test]
        fn the_arthropod_falling_beside_a_ball_comes_round_upright_for_it_before_it_lands() {
            // Let go of over the side of a ball (up along x), turned over a
            // long way, its legs out: it comes round to the way up there as
            // it falls, and lands on its feet.
            let r = 16.0;
            let mut rig = ball(r);
            let mut v = Vehicle::new(Kind::Arthropod, Vec3::X * (r + 7.0), Quat::from_rotation_arc(Vec3::Y, Vec3::new(0.3, 1.0, 0.0).normalize()));
            v.stand_in(&rig.world.pull);
            run(&mut v, &mut rig, NOTHING, 1.0);
            let mut t = 0.0;
            while !v.grounded {
                run(&mut v, &mut rig, NOTHING, DT);
                t += DT;
                assert!(t < 3.0, "never landed, at {}", v.pos);
            }
            assert!(apart(v.rot * Vec3::Y, Vec3::X) < 0.4, "landed at {} its up {}", v.pos, v.rot * Vec3::Y);
        }

        #[test]
        fn the_arthropod_stands_and_walks_on_the_underside_of_a_ball() {
            // Under a ball (up along -y), it gets up off its belly, stands as
            // high as it's asked, upright for the way up there, and walks.
            let r = 16.0;
            let mut rig = ball(r);
            let mut v = stood(&mut rig, Kind::Arthropod, Vec3::NEG_Y * (r + 1.0), Vec3::NEG_Z);
            rig.frames(std::slice::from_mut(&mut v), NOTHING, 1.0);
            assert!(v.grounded && v.vel.length() < 0.1 && apart(v.rot * Vec3::Y, Vec3::NEG_Y) < 0.1, "on its belly at {} going {}", v.pos, v.vel);
            run(&mut v, &mut rig, NOTHING, 2.0);
            let label = |v: &Vehicle| format!("at {} up {} standing {}", v.pos, v.rot * Vec3::Y, v.height);
            assert!(v.fold == 1.0 && (v.height - STANCE.1).abs() < 0.15 && apart(v.rot * Vec3::Y, v.pos.normalize()) < 0.1, "stood: {}", label(&v));
            let from = v.pos;
            run(&mut v, &mut rig, AHEAD, 3.0);
            let up = v.pos.normalize();
            assert!(apart(from, v.pos) * r > 6.0 && (v.height - STANCE.1).abs() < 0.3, "walked: {}", label(&v));
            assert!(apart(v.rot * Vec3::Y, up) < 0.15 && apart(v.up(), up) < 0.01 && v.grounded, "walked: {}", label(&v));
            // Let down, it lies on its belly where it is.
            run(&mut v, &mut rig, Controls { kneel: true, ..NOTHING }, 2.0);
            rig.frames(std::slice::from_mut(&mut v), NOTHING, 1.0);
            assert!(v.fold == 0.0 && v.grounded && v.vel.length() < 0.1 && (v.pos.length() - r).abs() < 0.3, "let down: {}", label(&v));
        }

        /// What [`by_a`] sets up, on the side of a ball `r` round (up along
        /// x): a `kind` there, facing -z, and the player standing upright
        /// on the ground beside it, `x` to its right and `z` behind its
        /// middle, facing it.
        fn by_a_on_the_side(kind: Kind, r: f32, x: f32, z: f32) -> (World, Entity) {
            let (mut w, e) = by_a(kind, 0.0, 0.0, Vec::new());
            let mut rig = ball(r);
            let v = stood(&mut rig, kind, Vec3::X * (r + 1.0), Vec3::NEG_Z);
            let over = v.pos + v.heading() * Vec3::new(x, 0.0, z) + v.up() * 2.0;
            let up = rig.world.pull.up(over);
            let hit = rig.world.ray(over, over - up * 4.0).expect("ground beside it");
            let mut p = Player::default();
            p.frame = v.frame;
            p.frame.snap(up);
            p.pos = over - up * 4.0 * hit.t + up * (HALF + RADIUS);
            (p.yaw, p.heading) = (p.frame.yaw(v.pos - p.pos), p.frame.yaw(v.pos - p.pos));
            w.insert_resource(p);
            w.insert_resource(rig.world);
            w.get_mut::<Ride>(e).unwrap().v = v;
            bevy::ecs::system::RunSystemOnce::run_system_once(&mut w, register).unwrap();
            (w, e)
        }

        #[test]
        fn on_the_side_of_a_ball_it_is_got_into_and_out_of_standing_upright_there() {
            let r = 16.0;
            for third in [false, true] {
                let (mut w, e) = by_a_on_the_side(Kind::Sedan, r, -1.5, -0.3);
                w.resource_mut::<Player>().third_person = third;
                let v = w.get::<Ride>(e).unwrap().v.clone();
                let looked = w.resource::<Player>().look_rotation() * Vec3::NEG_Z;
                frame(&mut w, &[KeyCode::KeyE]);
                // In by the door, its frame the body's from the start, the view
                // still looking where it looked.
                let p = w.resource::<Player>();
                assert!(p.seat.is_some() && w.resource::<Driving>().boarding.is_some_and(|b| !b.out && b.side < 0.0), "third person {third}");
                assert!(p.frame == v.frame && (p.look_rotation() * Vec3::NEG_Z).angle_between(looked) < 0.02, "third person {third}: looking {}, not {looked}", p.look_rotation() * Vec3::NEG_Z);
                until_done(&mut w, &[]);
                // Sat: in first person, looking ahead out of it, upright as
                // it is; in third, from behind and over it as the planet's up
                // has it.
                let p = w.resource::<Player>();
                let seat = v.seat();
                assert!(p.seat.is_some_and(|s| s.sitting == 1.0) && p.eye().distance(seat.eye) < 1e-3, "third person {third}: at {}", p.eye());
                let (look, up) = (p.look_rotation(), v.pos.normalize());
                if third {
                    assert!(p.pivot.distance(v.pos + up * Kind::Sedan.spec().camera.0) < 1e-3 && apart(p.frame.up(), up) < 0.01, "the camera over {}", p.pivot);
                } else {
                    assert!((look * Vec3::NEG_Z).angle_between(v.ahead()) < 0.03 && apart(look * Vec3::Y, up) < 0.03, "looking {} up {}", look * Vec3::NEG_Z, look * Vec3::Y);
                }
                // Gone on ahead round the ball, a third of the way to its
                // top: the view (and the body's frame) round with it.
                let (was, turn) = (p.look_rotation(), Quat::from_rotation_y(0.6));
                {
                    let mut ride = w.get_mut::<Ride>(e).unwrap();
                    let v = &mut ride.v;
                    (v.pos, v.rot, v.frame) = (turn * v.pos, turn * v.rot, Frame(turn * v.frame.0));
                }
                frame(&mut w, &[]);
                let (p, up) = (w.resource::<Player>(), turn * up);
                let label = format!("third person {third}, gone on round");
                assert!(p.frame == w.get::<Ride>(e).unwrap().v.frame && apart(p.up(), up) < 0.01, "{label}: its up {}", p.up());
                assert!((p.look_rotation() * Vec3::NEG_Z).angle_between(turn * (was * Vec3::NEG_Z)) < 0.01, "{label}: looking {}", p.look_rotation() * Vec3::NEG_Z);
                let v = w.get::<Ride>(e).unwrap().v.clone();
                // Out: stood on the ground by its door, upright for there,
                // facing as it does.
                frame(&mut w, &[KeyCode::KeyE]);
                until_done(&mut w, &[]);
                let mut p = std::mem::take(&mut *w.resource_mut::<Player>());
                let label = format!("third person {third}: out at {}, up {}", p.pos, p.up());
                assert!(p.seat.is_none() && w.resource::<Driving>().vehicle.is_none(), "{label}");
                assert!(v.beside(p.pos) == Some(-1.0) && (p.pos.length() - (r + HALF + RADIUS)).abs() < 0.12, "{label}");
                assert!(apart(p.up(), p.pos.normalize()) < 0.01 && (wrap(p.heading - v.yaw_in(p.frame))).abs() < 0.05, "{label}: heading {}", p.heading);
                // And it stands there.
                let (settings, mut world) = (PlayerSettings::default(), w.remove_resource::<CollisionWorld>().unwrap());
                for _ in 0..30 {
                    crate::player::step(&mut p, &mut world, &settings, crate::player::MoveInput::default(), DT);
                }
                assert!(p.grounded && (p.pos.length() - (r + HALF + RADIUS)).abs() < 0.05 && apart(p.up(), p.pos.normalize()) < 0.01, "{label}: then at {}", p.pos);
            }
        }

        #[test]
        fn on_the_side_of_a_ball_a_creature_gets_in_rides_round_and_gets_out_upright_there() {
            let r = 16.0;
            let (mut w, e) = by_a_on_the_side(Kind::Sedan, r, 6.0, 6.0);
            // (A walker stood by its driver's door, upright there.)
            let v = w.get::<Ride>(e).unwrap().v.clone();
            let over = v.pos + v.heading() * Vec3::new(-1.5, 0.0, -0.3) + v.up() * 2.0;
            let mut world = w.resource_mut::<CollisionWorld>();
            let up = world.pull.up(over);
            let ground = over - up * 4.0 * world.ray(over, over - up * 4.0).expect("ground by its door").t;
            let walker = crate::enemies::Brain::new(crate::enemies::Species::Walker, ground + up * (HALF + RADIUS), 1.0, &mut Rng::new(2));
            let mut frame_there = v.frame;
            frame_there.snap(up);
            let mut walker = crate::spawn::standing(walker, frame_there);
            walker.mount = Some(e);
            let who = w.spawn((Creature::bare(walker), Transform::default())).id();
            frame(&mut w, &[]);
            assert!(brain(&mut w, who).vehicle == Some(e), "not in");
            let mut frames_in = 0;
            while w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_some()) {
                frame(&mut w, &[]);
                frames_in += 1;
                assert!(frames_in < 200, "never in");
            }
            // Sat in it, its frame the body's; gone on round with it, still.
            let turn = Quat::from_rotation_y(0.6);
            {
                let mut ride = w.get_mut::<Ride>(e).unwrap();
                let v = &mut ride.v;
                (v.pos, v.rot, v.frame) = (turn * v.pos, turn * v.rot, Frame(turn * v.frame.0));
            }
            frame(&mut w, &[]);
            let v = w.get::<Ride>(e).unwrap().v.clone();
            let b = brain(&mut w, who);
            assert!(b.body.frame == v.frame, "seated in {:?}, not {:?}", b.body.frame, v.frame);
            assert!(b.body.eye().distance(v.seat().eye) < 0.05, "seated at {}, not {}", b.body.eye(), v.seat().eye);
            assert!(wrap(b.body.yaw - v.yaw()).abs() < 1e-3, "facing {} in it, not {}", b.body.yaw, v.yaw());
            // Out by its door, stood upright there.
            brain(&mut w, who).alight = true;
            let mut frames_out = 0;
            while !w.get::<Ride>(e).unwrap().crew.is_empty() {
                frame(&mut w, &[]);
                frames_out += 1;
                assert!(frames_out < 200, "never out");
            }
            let b = brain(&mut w, who);
            let label = format!("out at {} up {}", b.body.pos, b.body.up());
            assert!(b.vehicle.is_none() && v.beside(b.body.pos) == Some(-1.0) && (b.body.pos.length() - (r + HALF + RADIUS)).abs() < 0.12, "{label}");
            assert!(apart(b.body.up(), b.body.pos.normalize()) < 0.01 && wrap(b.body.yaw - v.yaw_in(b.body.frame)).abs() < 0.05, "{label}");
        }

        /// A world of planetoids as the game makes one, `size` across (one
        /// smooth ball, unless `count` says more), in the simulation.
        fn planetoids(count: u32, size: f32, seed: u64) -> (crate::procedural::World, Rig) {
            within(crate::procedural::PlanetoidSettings { count, size, variety: 0.0, shapes: 0.0, bumps: 0.0, trees: 0.0, ..default() }, seed)
        }

        /// The same, as `planetoids` has it.
        fn within(planetoids: crate::procedural::PlanetoidSettings, seed: u64) -> (crate::procedural::World, Rig) {
            use crate::procedural::ProcSettings;
            let w = crate::procedural::generate(&ProcSettings { kind: crate::procedural::Kind::Planetoids, planetoids, ..default() }, seed).expect("world");
            let rig = pulled(w.collision.clone(), w.pull.clone());
            (w, rig)
        }

        /// A creature driving `v` to stop short of `to` for up to `seconds`:
        /// whether it got there (near it over the ground, and stopped).
        fn chauffeured(v: &mut Vehicle, rig: &mut Rig, to: Vec3, a: &mut Autopilot, seconds: f32, mut each: impl FnMut(&Vehicle)) -> bool {
            for _ in 0..(seconds / DT) as usize {
                if v.kind.walks() {
                    v.facing = v.yaw();
                }
                let goal = Goal { at: to, vel: Vec3::ZERO, how: Approach::Stop(ARRIVE.0) };
                let mut c = v.autopilot(&mut rig.world, Some(goal), &[], a, DT);
                c.handling = Handling::DEFAULT;
                rig.frame(v, c, true);
                each(v);
                let (near, same) = v.apart(&rig.world.pull, to);
                if same && near < ARRIVE.0 * if v.kind == Kind::Helicopter { 3.5 } else { 1.5 } && v.vel.length() < 0.3 && v.grounded {
                    return true;
                }
            }
            false
        }

        #[test]
        fn creatures_drive_each_kind_round_a_ball_where_they_mean_to_and_stop_there() {
            // A good way round a ball from its top, the ground falling away
            // ahead all the way (no drop, for all that), on its wheels; the
            // helicopter flying over it, the arthropod walking.
            let r = 16.0;
            let round = 2.4f32;
            let to = Vec3::new(0.0, round.cos(), -round.sin()) * (r + 1.0);
            for kind in Kind::ALL {
                let mut rig = ball(r);
                let mut v = stood(&mut rig, kind, Vec3::Y * (r + 1.0), Vec3::NEG_Z);
                let mut a = Autopilot::default();
                let there = chauffeured(&mut v, &mut rig, to, &mut a, 60.0, |v| {
                    assert!(v.pos.length() < r + 30.0 && v.pos.x.abs() < 3.0, "{kind:?} strayed to {}", v.pos);
                });
                assert!(there && !a.beaten, "{kind:?} at {} going {} (for {to})", v.pos, v.vel);
                let up = v.pos.normalize();
                assert!(apart(v.rot * Vec3::Y, up) < 0.2 && apart(v.up(), up) < 0.01, "{kind:?} at {}: its up {}", v.pos, v.rot * Vec3::Y);
            }
        }

        #[test]
        fn the_ground_falling_away_ahead_round_a_ball_is_no_drop_to_a_creature_driving() {
            // Going fast over the top of a small ball, somewhere a good way
            // on round it: it keeps going (no braking for a drop), where off
            // the edge of a block, it stops.
            let r = 12.0;
            let mut rig = ball(r);
            let mut v = stood(&mut rig, Kind::Sedan, Vec3::Y * (r + 1.0), Vec3::NEG_Z);
            v.vel = v.ahead() * 10.0;
            let round = 3.0f32;
            let goal = Goal { at: Vec3::new(0.0, round.cos(), -round.sin()) * (r + 1.0), vel: Vec3::ZERO, how: Approach::Stop(ARRIVE.0) };
            let c = v.autopilot(&mut rig.world, Some(goal), &[], &mut Autopilot::default(), DT);
            assert!(c.throttle >= 0.0 && !c.handbrake, "{c:?}");
            let mut rig = floor(block(Vec3::new(-20.0, 0.0, -10.0), Vec3::new(20.0, 10.0, 10.0)));
            let mut v = Vehicle::new(Kind::Sedan, Vec3::new(0.0, 10.0, 0.0), Quat::IDENTITY);
            v.vel = v.ahead() * 15.0;
            let goal = Goal { at: Vec3::new(0.0, 0.0, -60.0), ..goal };
            let c = v.autopilot(&mut rig.world, Some(goal), &[], &mut Autopilot::default(), DT);
            assert!(c.throttle < 0.0, "{c:?}");
        }

        #[test]
        fn a_car_driven_to_another_planetoid_gives_up_and_the_helicopter_flies_there() {
            // Two balls 20 m apart: on wheels there's no way from the one to
            // the other, and it stays put; the helicopter flies over and
            // lands on the other.
            let r = 10.0;
            let to = Vec3::new(40.0, r + 1.0, 0.0);
            for kind in [Kind::Sedan, Kind::Helicopter] {
                let mut rig = two(r, 40.0);
                let mut v = stood(&mut rig, kind, Vec3::Y * (r + 1.0), Vec3::X);
                let (from, mut a) = (v.pos, Autopilot::default());
                let there = chauffeured(&mut v, &mut rig, to, &mut a, 40.0, |v| {
                    assert!(v.pos.is_finite() && v.vel.length() < 40.0, "{kind:?} at {} going {}", v.pos, v.vel);
                });
                match kind {
                    Kind::Helicopter => assert!(there && v.pos.distance(Vec3::X * 40.0) < r + 0.3, "{kind:?} at {} for {to}", v.pos),
                    _ => assert!(!there && a.beaten && v.pos.distance(from) < 0.5, "{kind:?} at {} from {from}, given up {}", v.pos, a.beaten),
                }
            }
        }

        #[test]
        fn in_a_can_it_drives_along_its_wall_and_up_round_onto_its_end() {
            // A can 30 m round and 90 long (along z), rounded 9 m where its
            // wall meets its ends: from the wall at its bottom, ahead towards
            // an end, round the corner and up the end as it goes on, on its
            // wheels all the way.
            use crate::procedural::{PlanetoidSettings, Shell};
            let can = PlanetoidSettings { count: 1, size: 6.0, variety: 0.0, shapes: 0.0, bumps: 0.0, trees: 0.0, shell: Shell::Capped, shell_radius: 30.0, shell_length: 90.0, shell_bumps: 0.0, ..default() };
            for kind in [Kind::Jeep, Kind::Sedan] {
                let (_, mut rig) = within(can.clone(), 2);
                let mut v = stood(&mut rig, kind, Vec3::new(0.0, -28.0, 15.0), Vec3::Z);
                assert!(apart(v.up(), Vec3::Y) < 0.01, "{kind:?}: up {} on the can's wall", v.up());
                rig.frames(std::slice::from_mut(&mut v), NOTHING, 0.5);
                let yaw = v.yaw();
                let mut t = 0.0;
                while !(v.pos.z > 44.0 && v.pos.y > -18.0) {
                    let c = Controls { steer: v.steer_toward(yaw), ..cruise(&v, 7.0) };
                    rig.frame(&mut v, c, true);
                    t += DT;
                    let label = format!("{kind:?} at {} its up {}, after {t:.1} s", v.pos, v.rot * Vec3::Y);
                    assert!(v.grounded && v.pos.x.abs() < 0.5 && apart(v.rot * Vec3::Y, v.up()) < 0.15, "{label}");
                    assert!(t < 12.0, "{label}: never got onto the end");
                }
                // On the end (its up along -z), upright for it.
                assert!(apart(v.rot * Vec3::Y, Vec3::NEG_Z) < 0.1 && apart(v.up(), Vec3::NEG_Z) < 0.05, "{kind:?} at {} its up {}", v.pos, v.rot * Vec3::Y);
            }
        }

        #[test]
        fn parked_at_the_start_of_a_planetoid_world_each_stands_on_the_ground_round_it_with_room() {
            // Round the start on top of the first planetoid, each upright for
            // the way up where it is, clear of the others with room by its
            // doors, about level with the start; and they stay so.
            for (size, seed) in [(16.0, 3), (40.0, 5)] {
                let (w, mut rig) = planetoids(1, size, seed);
                assert!(w.park, "parking on");
                let start = w.nav.nodes[w.start as usize];
                let swings = fake_assets().swings();
                let spots = parking(&mut rig.world, start, w.facing, &Kind::PARKED, &swings);
                assert_eq!(spots.len(), Kind::PARKED.len(), "{size}: {spots:?}");
                let mut vs: Vec<Vehicle> = spots.iter().map(|&(kind, at, rot)| Vehicle::new(kind, at, rot)).collect();
                let mut scratch = Vec::new();
                for (k, v) in vs.iter_mut().enumerate() {
                    v.stand_in(&rig.world.pull);
                    let label = format!("{size}: {:?} at {}", v.kind, v.pos);
                    let up = rig.world.pull.up(v.pos);
                    assert!(apart(v.rot * Vec3::Y, up) < 0.05 && rig.world.pull.height(v.pos).abs() < 0.2 && v.pos.distance(start) > 4.0, "{label}");
                    // (Clear of the world, and the others, with room by its doors.)
                    *rig.world.boxes_mut() = spots.iter().enumerate().filter(|(j, _)| *j != k).flat_map(|(_, &(kind, at, rot))| {
                        let mut o = Vehicle::new(kind, at, rot);
                        o.stand_in(&rig.world.pull);
                        o.boxes().collect::<Vec<_>>()
                    }).collect();
                    assert!(v.boxes().all(|b| !physics::overlaps(&mut rig.world, &b, &mut scratch)), "{label}: in the way");
                    assert!(v.doors_clear(&mut rig.world, &swings[v.kind as usize], &mut scratch), "{label}: no room by its doors");
                }
                rig.world.boxes_mut().clear();
                let at: Vec<Vec3> = vs.iter().map(|v| v.pos).collect();
                rig.frames(&mut vs, NOTHING, 3.0);
                for (v, was) in vs.iter().zip(at) {
                    let up = rig.world.pull.up(v.pos);
                    assert!(v.pos.distance(was) < 0.15 && v.grounded && apart(v.rot * Vec3::Y, up) < 0.1, "{size}: {:?} from {was} to {}", v.kind, v.pos);
                }
            }
        }
    }


    #[test]
    fn a_skateboard_is_pushed_along_and_kickflips() {
        // Pushed: up to its top speed, no faster; let roll, it rolls on,
        // slowing only a little.
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Skateboard, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, AHEAD, 1.0);
        let early = v.speed();
        run(&mut v, &mut world, AHEAD, 5.0);
        let top = v.speed();
        assert!(early > 1.5 && early < 5.0 && top > 0.85 * SKATEBOARD.top && top < 1.05 * SKATEBOARD.top, "{early} m/s after a second, {top} after six");
        run(&mut v, &mut world, NOTHING, 2.0);
        assert!(v.speed() > top - 1.0 && v.grounded, "rolled on at {} m/s from {top}", v.speed());
        // Let roll up a bank, it comes back down it (nothing holds it where
        // it stops, as a parked car's brakes hold it); held, it stays.
        for held in [false, true] {
            let mut world = floor(slope(20.0));
            let mut bank = Vehicle::new(Kind::Skateboard, Vec3::new(0.0, 0.0, -1.0), Quat::IDENTITY);
            bank.vel = Vec3::NEG_Z * 6.0;
            run(&mut bank, &mut world, Controls { handbrake: held, ..NOTHING }, 4.0);
            let back = bank.pos.z > -5.0 && bank.vel.z > 2.0;
            assert!(back != held, "held {held}: at {} going {}", bank.pos, bank.vel);
        }
        // Space: popped up off the ground, the board spinning round under the
        // rider's feet (their seat not), back on its wheels once it's round,
        // going as fast as it was.
        let (going, y0) = (v.speed(), v.pos.y);
        world.frame(&mut v, Controls { flip: true, ..NOTHING }, true);
        let (mut high, mut spun, mut asked) = (0.0f32, 0.0f32, false);
        for k in 0..(FLIP.1 * 60.0) as usize + 30 {
            // (Asked again in the air: nothing.)
            let again = k == 5;
            world.frame(&mut v, Controls { flip: again, ..NOTHING }, true);
            asked |= again && v.flip > 0.0 && v.flip < 0.2;
            high = high.max(v.pos.y - y0);
            if v.flip > 0.4 && v.flip < 0.6 {
                let (_, drawn) = v.drawn();
                spun = spun.max(drawn.angle_between(v.shown()));
                assert!(v.seat().rot.angle_between(v.shown()) < 1e-4 && v.seat().hips.y > v.pos.y + SKATEBOARD.hips.y + 0.05);
            }
        }
        assert!(!asked && high > 0.4 && high < 1.2 && spun > 2.5, "up {high} m, spun {spun} rad");
        assert!(v.flip == 0.0 && v.grounded && v.drawn().1.angle_between(v.shown()) < 1e-4 && (v.speed() - going).abs() < 0.05 * going, "{} m/s from {going}", v.speed());
        // Off the ground, no kickflip; nor in any other vehicle.
        v.pos.y += 2.0;
        world.put(&mut v);
        world.frame(&mut v, Controls { flip: true, ..NOTHING }, true);
        assert!(v.flip == 0.0 && v.vel.y < 0.5);
        let mut car = Vehicle::new(Kind::Sedan, Vec3::new(10.0, 0.0, 0.0), Quat::IDENTITY);
        run(&mut car, &mut world, NOTHING, 0.5);
        world.frame(&mut car, Controls { flip: true, ..NOTHING }, true);
        assert!(car.flip == 0.0 && car.vel.y < 0.5);
    }

    #[test]
    fn parked_vehicles_are_kept_apart_as_seen_from_above_but_not_round_a_ball() {
        // A skateboard under a motorcycle (their boxes apart): crowded; a
        // metre off to its side, not.
        let bike = Vehicle::new(Kind::Motorcycle, Vec3::ZERO, Quat::IDENTITY);
        let board = |at: Vec3| Vehicle::new(Kind::Skateboard, at, Quat::IDENTITY);
        assert!(crowded(&board(Vec3::ZERO), &bike, PARK_GAP) && crowded(&bike, &board(Vec3::ZERO), PARK_GAP));
        assert!(!crowded(&board(Vec3::X * 1.0), &bike, PARK_GAP));
        // Round a ball 10 m across from each other, each upright on it: not.
        let mut far = Vehicle::new(Kind::Sedan, Vec3::NEG_Y * 10.0, Quat::from_rotation_x(PI));
        far.frame = Frame::upright(Vec3::NEG_Y);
        let mut near = Vehicle::new(Kind::Sedan, Vec3::Y * 10.0, Quat::IDENTITY);
        near.frame = Frame::upright(Vec3::Y);
        assert!(!crowded(&near, &far, PARK_GAP) && !crowded(&far, &near, PARK_GAP));
    }

    #[test]
    fn a_skateboard_dropped_lands_on_its_wheels_and_rolls_on() {
        // Off a ledge as high as a man, or further: down on its wheels, not
        // thrown back up off them (its deck and its springs both stopping
        // it), nor over; going on as it went.
        for high in [0.5, 1.0, 2.0, 3.0] {
            let mut world = floor(Vec::new());
            let mut v = Vehicle::new(Kind::Skateboard, Vec3::new(0.0, high, 0.0), Quat::IDENTITY);
            v.vel = Vec3::NEG_Z * 5.0;
            let (mut down, mut back) = (false, 0.0f32);
            for _ in 0..120 {
                world.frame(&mut v, NOTHING, true);
                down |= v.pos.y < 0.02;
                if down {
                    back = back.max(v.pos.y);
                }
            }
            let rolling = -v.vel.z;
            assert!(back < 0.1 && (v.rot * Vec3::Y).y > 0.97 && rolling > 4.0, "from {high} m: back up {back} m, up {}, going {rolling}", v.rot * Vec3::Y);
        }
    }

    #[test]
    fn a_skateboard_lying_wheels_up_is_overturned_and_turned_back_over() {
        // (Thin as it is, the ground's where its wheels start feeling from:
        // they don't feel it from underneath.) Turned back over: on its
        // wheels again.
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Skateboard, Vec3::new(0.0, 1.0, 0.0), Quat::from_rotation_z(PI));
        run(&mut v, &mut world, NOTHING, 2.0);
        assert!(v.overturned() && !v.grounded && v.pos.y < 0.2, "at {} grounded {} travel {:?}", v.pos, v.grounded, v.travel);
        // (In a small hop, as with a foot: not lifted up past a knee.)
        v.flip();
        let mut high = 0.0f32;
        for _ in 0..180 {
            world.frame(&mut v, NOTHING, true);
            high = high.max(v.pos.y);
        }
        assert!(high < 0.5, "lifted {high} m");
        assert!(!v.overturned() && !v.flipping() && v.grounded && (v.rot * Vec3::Y).y > 0.97, "at {} up {}", v.pos, v.rot * Vec3::Y);
        // Left be on its wheels, it stays put.
        let at = v.pos;
        run(&mut v, &mut world, NOTHING, 10.0);
        assert!(v.pos.distance(at) < 0.02, "crept from {at} to {}", v.pos);
    }

    #[test]
    fn a_skateboard_is_parked_at_the_start_of_a_skate_park_and_nowhere_else() {
        use crate::procedural::Kind as World;
        assert_eq!(Kind::parked_in(World::Skate).first(), Some(&Kind::Skateboard));
        for world in World::ALL.into_iter().filter(|w| *w != World::Skate) {
            assert_eq!(Kind::parked_in(world), Kind::PARKED.to_vec(), "{world:?}");
        }
    }

    #[test]
    fn a_skateboards_rider_bails_when_their_body_runs_into_something() {
        // A bar across the way, as high as their knees to their chest: the
        // board rolls under it, its rider doesn't. Nothing in the way, no
        // bail, kickflips and all; nor in any other vehicle.
        let ride = |extra: Vec<[Vec3; 3]>, c: Controls| {
            let mut world = floor(extra);
            let mut v = Vehicle::new(Kind::Skateboard, Vec3::new(0.0, 0.0, 6.0), Quat::IDENTITY);
            v.vel = Vec3::NEG_Z * 5.0;
            for k in 0..150 {
                world.frame(&mut v, Controls { flip: c.flip && k % 40 == 0, ..c }, true);
                if let Some(clear) = v.bails(&mut world.world) {
                    return Some((v.pos, clear));
                }
            }
            None
        };
        assert_eq!(ride(Vec::new(), Controls { flip: true, ..AHEAD }), None);
        let bar = block(Vec3::new(-2.0, 0.45, -0.1), Vec3::new(2.0, 0.6, 0.1));
        let (at, clear) = ride(bar.clone(), NOTHING).expect("never ran into the bar");
        assert!(at.z > 0.0 && at.z < 0.6 && clear.length() < 0.3, "off at {at}, moved {clear}");
        // Into a wall: the board stops dead, and they're thrown off it.
        let wall = block(Vec3::new(-2.0, 0.0, -0.3), Vec3::new(2.0, 2.0, 0.0));
        let (at, _) = ride(wall, AHEAD).expect("never ran into the wall");
        assert!(at.z > 0.0 && at.z < 1.0, "off at {at}");
        let mut world = floor(bar);
        let mut bike = Vehicle::new(Kind::Motorcycle, Vec3::new(0.0, 0.0, 0.2), Quat::IDENTITY);
        world.frame(&mut bike, NOTHING, true);
        assert_eq!(bike.bails(&mut world.world), None);
        // Stopped dead, whoever's on it goes on as it went; landing hard
        // (straight down onto its wheels), they stay on.
        let mut v = Vehicle::new(Kind::Skateboard, Vec3::ZERO, Quat::IDENTITY);
        v.vel = Vec3::Z * 0.5;
        v.crashed(Vec3::Z * 6.0);
        assert_eq!(v.thrown_off(Vec3::NEG_Z * 5.5), Vec3::NEG_Z * 5.5);
        let mut world = floor(Vec::new());
        assert_eq!(v.bails(&mut world.world), Some(Vec3::ZERO));
        let mut v = Vehicle::new(Kind::Skateboard, Vec3::ZERO, Quat::IDENTITY);
        v.crashed(Vec3::Y * 6.0);
        assert_eq!(v.bails(&mut world.world), None);
        // Into water over their shins, they're off it; a puddle, not.
        let into = |deep: f32| {
            let mut v = Vehicle::new(Kind::Skateboard, Vec3::new(0.0, 0.0, 6.0), Quat::IDENTITY);
            let mut world = floor(Vec::new());
            world.world.water = deep;
            v.vel = Vec3::NEG_Z * 4.0;
            world.frame(&mut v, NOTHING, true);
            v.bails(&mut world.world)
        };
        assert!(into(0.5).is_some() && into(0.1).is_none());
    }

    #[test]
    fn no_getting_onto_a_skateboard_where_its_rider_wouldnt_fit() {
        // Against a wall, or under a slab lower than their head: not on it
        // (it'd throw them off at once), and they're told why; in the open,
        // on it, and still on it after.
        let wall = block(Vec3::new(-0.6, 0.0, -1.0), Vec3::new(-0.12, 2.0, 1.0));
        let slab = block(Vec3::new(-1.0, 1.55, -1.0), Vec3::new(0.45, 1.7, 1.0));
        for (extra, room) in [(wall, false), (slab, false), (Vec::new(), true)] {
            let (mut w, e) = by_a(Kind::Skateboard, 0.8, 0.0, extra);
            frame(&mut w, &[KeyCode::KeyE]);
            let told = w.resource::<Driving>().note.as_ref().map(|n| n.0.clone());
            until_done(&mut w, &[]);
            frame(&mut w, &[]);
            let on = w.resource::<Driving>().vehicle == Some(e) && w.resource::<Player>().seat.is_some();
            assert!(on == room && (room || told.as_deref() == Some("No room to stand on it")), "room {room}: {told:?}");
        }
    }

    #[test]
    fn thrown_off_a_skateboard_whoever_rode_it_goes_limp_and_it_rolls_on() {
        // On it, standing sideways (turned to the right, the head turned
        // back round to look ahead); then a bar through their middle.
        let (mut w, e) = by_a(Kind::Skateboard, 0.8, 0.0, Vec::new());
        frame(&mut w, &[KeyCode::KeyE]);
        until_done(&mut w, &[]);
        let seat = w.resource::<Player>().seat.expect("on it");
        assert!(seat.turned == SIDEWAYS && seat.look > 1.0 && seat.sitting == 1.0 && w.resource::<Driving>().vehicle == Some(e));
        // Halfway through a kickflip, the board's drawn spun round under
        // them, upside down; they aren't.
        w.get_mut::<Ride>(e).unwrap().v.flip = 0.5;
        frame(&mut w, &[]);
        let shown = w.get::<Ride>(e).unwrap().v.shown();
        let (drawn, sat) = (w.get::<Transform>(e).unwrap().rotation, w.resource::<Player>().seat.unwrap().rot);
        assert!(drawn.angle_between(shown) > 3.0 && sat.angle_between(shown) < 1e-4, "{} {}", drawn.angle_between(shown), sat.angle_between(shown));
        w.get_mut::<Ride>(e).unwrap().v.flip = 0.0;
        frame(&mut w, &[]);
        let seat = w.resource::<Player>().seat.expect("on it");
        let middle = seat.hips + Vec3::Y * 0.3;
        let bar = block(middle - Vec3::new(1.0, 0.1, 0.1), middle + Vec3::new(1.0, 0.1, 0.1));
        w.resource_mut::<CollisionWorld>().add_triangles(&bar, 0);
        w.get_mut::<Ride>(e).unwrap().v.vel = Vec3::NEG_Z * 4.0;
        frame(&mut w, &[]);
        let p = w.resource::<Player>();
        assert!(p.seat.is_none() && p.knocked && p.vel.z < -3.5 && p.pos.distance(seat.eye - Vec3::Y * EYE) < 0.4, "{} {}", p.pos, p.vel);
        // (Its seat let go of at the next frame's start, as ever.)
        frame(&mut w, &[]);
        assert!(w.resource::<Driving>().vehicle.is_none() && w.get::<Ride>(e).unwrap().player.is_none());
        // A walker riding it, likewise.
        let (mut w, e) = by_a(Kind::Skateboard, 6.0, 6.0, Vec::new());
        let who = walker_by(&mut w, (0.8, 0.0), e, true);
        frame(&mut w, &[]);
        while w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_some()) {
            frame(&mut w, &[]);
        }
        assert!(brain(&mut w, who).vehicle == Some(e));
        // (Stood sideways, its head turned to look ahead along it: it sees
        // what's ahead of it, not only what's off to its side.)
        let v = w.get::<Ride>(e).unwrap().v.clone();
        let ahead = v.pos + v.rot * Vec3::new(0.0, 1.5, -12.0);
        assert!(w.resource_scope(|w, mut world: Mut<CollisionWorld>| brain(w, who).can_see(&mut world, ahead, 30.0)));
        w.resource_mut::<CollisionWorld>().add_triangles(&bar, 0);
        frame(&mut w, &[]);
        let b = brain(&mut w, who);
        assert!(b.vehicle.is_none() && b.body.seat.is_none() && b.knocked, "{:?}", b.vehicle);
        assert!(w.get::<Ride>(e).unwrap().crew.is_empty());
    }

    #[test]
    fn a_car_driven_through_a_doorway_of_warps_drives_on_from_the_other_end() {
        // Driven at a pair of warps' ends 4 m wide stood on the floor, the
        // first across its way 40 m ahead, the other 100 m east facing
        // east: out of that one going east as fast, no crash, its wheels
        // still turning, on its wheels, and driving on that way.
        use crate::procedural::warp::{Gate, Warps, facing};
        let mut world = floor(Vec::new());
        let half = Vec2::new(2.0, 1.5);
        let door = |at: Vec3, front: Vec3| Gate::new(at, facing(front, Vec3::Y, Vec3::NEG_Z), half);
        world.physics.set_warps(&Warps::with_pairs(&[(door(Vec3::new(0.0, 1.5, -40.0), Vec3::Z), door(Vec3::new(100.0, 1.5, 0.0), Vec3::X))]));
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, NOTHING, 0.5);
        let mut through = None;
        for frame in 0..600 {
            let (speed, spins) = (v.speed(), v.spins);
            world.frame(&mut v, AHEAD, true);
            if !world.physics.warped.is_empty() {
                through = Some((frame, speed, spins));
                break;
            }
        }
        let (_, speed, spins) = through.expect("went through");
        assert!(speed > 8.0 && v.pos.x > 99.0 && v.pos.z.abs() < 1.0, "{speed} {}", v.pos);
        assert!((v.speed() - speed).abs() < 1.0 && v.ahead().distance(Vec3::X) < 0.02, "going {} ({}) after {speed}", v.speed(), v.ahead());
        assert!(v.crash < CRASH_SAFE * 0.3 && v.spins.iter().zip(spins).all(|(s, was)| (s - was).abs() < 3.0 && s.abs() > 5.0), "crash {} spins {:?} from {spins:?}", v.crash, v.spins);
        run(&mut v, &mut world, AHEAD, 2.0);
        assert!(v.grounded && v.pos.x > 120.0 && v.pos.z.abs() < 1.0 && v.ahead().distance(Vec3::X) < 0.05, "{} heading {}", v.pos, v.ahead());
        assert!(v.frame == Frame::LEVEL && v.pos.y.abs() < 0.1, "{:?} at {}", v.frame, v.pos);
    }

    #[test]
    fn a_car_driven_onto_a_big_warp_in_the_floor_drops_in() {
        // A warp's end 6 m by 8 m lying on the floor ahead, its twin up on
        // its own facing east: driven onto it, the car's wheels find no
        // floor there and it falls in, and out of the other end.
        use crate::procedural::warp::{Gate, Warps, facing};
        let mut world = floor(Vec::new());
        let half = Vec2::new(3.0, 4.0);
        let hole = Gate::new(Vec3::new(0.0, 0.0, -30.0), facing(Vec3::Y, Vec3::Y, Vec3::NEG_Z), half);
        let out = Gate::new(Vec3::new(80.0, 6.0, 0.0), facing(Vec3::X, Vec3::Y, Vec3::NEG_Z), half);
        world.physics.set_warps(&Warps::with_pairs(&[(hole, out)]));
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, NOTHING, 0.5);
        let mut went = false;
        for _ in 0..600 {
            world.frame(&mut v, Controls { throttle: 0.5, ..AHEAD }, true);
            went |= !world.physics.warped.is_empty();
            if went {
                break;
            }
            // (Not driving on over it.)
            assert!(v.pos.z > -34.5, "drove over it to {}", v.pos);
        }
        assert!(went && v.pos.x > 79.0, "at {}", v.pos);
    }

    #[test]
    fn a_car_towing_a_crate_on_a_rope_through_a_doorway_of_warps_takes_it_along() {
        // A crate roped behind a car driven through a doorway of warps: the
        // two go through together, in the same step and the same way (once
        // the middle of them both has), the crate coming out behind the
        // far end as far as it was short of the near one, and is towed on
        // after the car.
        use crate::physics::{End, JointSettings};
        use crate::procedural::warp::{Gate, Warps, facing};
        let mut world = floor(Vec::new());
        let half = Vec2::new(2.0, 1.5);
        let door = |at: Vec3, front: Vec3| Gate::new(at, facing(front, Vec3::Y, Vec3::NEG_Z), half);
        world.physics.set_warps(&Warps::with_pairs(&[(door(Vec3::new(0.0, 1.5, -40.0), Vec3::Z), door(Vec3::new(100.0, 1.5, 0.0), Vec3::X))]));
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, NOTHING, 0.5);
        let car = v.body.unwrap();
        let towed = world.physics.add_built(crate::physics::Shape::Box(Vec3::splat(0.5)), crate::physics::Stuff::Crate, Vec3::new(0.0, 0.25, 6.0), Quat::IDENTITY, false);
        let rope = (End { body: car, point: Vec3::new(0.0, 0.5, 2.3), normal: Vec3::Z }, End { body: towed, point: Vec3::new(0.0, 0.25, 5.75), normal: Vec3::NEG_Z });
        world.physics.join(crate::physics::Joint::Rope, rope.0, rope.1, &JointSettings::default()).expect("roped");
        let mut went = None;
        for _ in 0..900 {
            world.frame(&mut v, Controls { throttle: 0.6, ..AHEAD }, true);
            if !world.physics.warped.is_empty() {
                went = Some(world.physics.warped.clone());
                break;
            }
        }
        let went = went.expect("went through");
        assert!(went.len() == 2 && went.iter().any(|w| w.0 == car) && went.iter().any(|w| w.0 == towed) && went[0].1 == went[1].1, "{went:?}");
        // (Behind the far end, as it was in front of the near one.)
        let behind = world.physics.pose(towed).unwrap().0;
        assert!(behind.x < 100.0 && behind.z.abs() < 1.0, "{behind}");
        run(&mut v, &mut world, Controls { throttle: 0.6, ..AHEAD }, 3.0);
        let (at, car_at) = (world.physics.pose(towed).unwrap().0, v.pos);
        assert!(at.x > 105.0 && at.distance(car_at) < 6.5 && at.z.abs() < 1.5, "the crate's at {at}, the car at {car_at}");
    }
}
