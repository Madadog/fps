//! Vehicles: a motorcycle, a sedan, a jeep, a helicopter, the arthropod (a
//! walker on six legs), a skateboard and a tank. Some are parked near the
//! start of open-air worlds (not the arthropod or the tank; the skateboard
//! only in a skate park), and the spawn menu puts down more.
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
//! after). The tank's climbed onto by either side and got into through the
//! hatch in the top of its turret, which opens for them and shuts after.
//!
//! Some have seats besides the driver's ([`Kind::seats`]):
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
//! The tank goes on tracks ([`Kind::tracked`]): five wheels a side, held up
//! and pushed along as any others are, but going round together, a side at a
//! time, and gripping harder than tyres do. None of them steers: A and D run
//! one track against the other, so that all of them mean to go round with it
//! as well as on ([`Vehicle::drive`]), and it turns where it stands as it
//! does going, the same way round ahead or back. It pulls away heavily and
//! goes no faster than a run, but on a slope its low gear has all it takes
//! to haul it up, out of the craters it makes too; it weighs nine times
//! what the sedan does, and shoves cars out of its way. Its driver sits up in its
//! turret, looking round as they like (the view doesn't turn with the
//! hull), the turret coming round after them ([`gunnery`]): left click fires
//! its cannon, space the machine gun beside it. It takes several times the
//! beating a car does. Its tracks are drawn link by link, laid round its
//! wheels as those rise and fall and turn ([`tank::belts`]), only as they do.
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
//! it's after with its guns at them ([`gunnery`]), as the tank does. Its engine's heard from
//! where it is ([`crate::sfx::engines`]). To get out, it stops (the
//! helicopter lands, the arthropod lets itself down) and goes out by the
//! door; a wreck throws everyone out. Whoever it runs into, it hurts; into
//! a wall, it hurts all in it. The player can't get into one those not on
//! their side are in.
//!
//! Characters don't meet them in the simulation: a vehicle's boxes join the
//! world's moving boxes, to stand on, walk into and shoot at, and they
//! shove creatures out of their way (driven or not: rays go through the
//! one being driven, though, as the driver sees out from inside it). What's
//! shot, thrown or swung meets a vehicle's shell instead, part by part as
//! it's drawn ([`Ride::shell`], [`crate::collision::Shell`]): out of one
//! (or into one) only where there's a way, an open side, a door gone, a
//! window broken; a pane hit is broken by it, and the rest takes it.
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
//! its rims off), throwing its driver out, and most times is in pieces
//! there and then, flung by the blast ([`WRECK_APART`]); else it leaves a
//! burnt wreck no one can drive, which in time falls apart: its shell in
//! pieces, what's still on it thrown whole. In a game between two teams,
//! each vehicle parked by a base is parked there afresh a while after it's
//! wrecked ([`restock`]). The HUD shows what's left; so does the jeep's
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
//! anything on wheels (or tracks): wildlife in earshot takes fright. The exhausts (the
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
//! lavender inside, pink legs and brass turrets). The tank's turret, with
//! its gun and its hatch on it, turns on its ring, and is thrown off it whole
//! as it blows up ([`mod@tank`]).

use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_6, PI, TAU};
use std::sync::{Arc, OnceLock};

use bevy::prelude::*;

use crate::input::{Action, Keys};
use rapier3d::prelude::RigidBodyHandle;

use crate::collision::{CollisionWorld, Form, Obb, closest_segment_box, depenetrate_along, ray_box};
use crate::combat::{self, Combat, Weapon, WeaponSet};
use crate::gravity::{CRUSH, Grip, blow};
use crate::spawn::{LIFT, LIFT_STEP};
use crate::props::{PhysicsSet, Props, Splinter};
use crate::effects::{Burst, Debris, Effects, Gibs, Struck};
use crate::enemies::{Creature, Hitbox, Side, Who};
use crate::explosives::ShellKind;
use crate::maze::Rng;
use crate::models::{HIPS, Shape, srgb};
use crate::physics::{self, Physics};
use crate::player::{self, EYE, HALF, MoveMode, PIVOT, Player, PlayerSet, RADIUS, Seat, wrap};
use crate::procedural::pull::{Field, Frame, Pull};
use crate::procedural::warp::Passage;
use crate::sfx::{Cry, Sfx, Sound};
use crate::{CurrentWorld, GameState, Level, MainCamera, MazeEntity, PlayerSettings};

mod shapes;
mod tank;
use self::shapes::*;
use self::tank::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Motorcycle,
    Sedan,
    Jeep,
    Helicopter,
    Arthropod,
    Skateboard,
    Tank,
}

/// How many kinds there are.
const KINDS: usize = Kind::ALL.len();

impl Kind {
    pub const ALL: [Kind; 7] = [Kind::Motorcycle, Kind::Sedan, Kind::Jeep, Kind::Helicopter, Kind::Arthropod, Kind::Skateboard, Kind::Tank];
    /// Those parked near the start of a new open-air world (not the
    /// arthropod or the tank: they're only had from the spawn menu; nor the
    /// skateboard, but in a skate park).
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
            Kind::Tank => "Tank",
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
            Kind::Tank => 2000.0,
        }
    }

    /// How high its horn sounds (the sedan's as it's recorded).
    fn horn(self) -> f32 {
        match self {
            Kind::Motorcycle => 1.4,
            Kind::Jeep => 0.8,
            Kind::Tank => 0.6,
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
            Kind::Tank => 0.9,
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
            Kind::Tank => Vec3::new(0.0, 1.5, 1.6),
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
            Kind::Tank => Some(TANK_PIPES[1].1),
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
            Kind::Tank => &TANK,
        }
    }

    /// Whether it walks (the arthropod) rather than rolls or flies.
    pub fn walks(self) -> bool {
        self == Kind::Arthropod
    }

    /// Whether it goes on tracks (the tank): its wheels run in them, a side
    /// at a time, and it's turned by driving one against the other.
    pub fn tracked(self) -> bool {
        self == Kind::Tank
    }

    /// Whether it has guns of its own, worked from the driver's seat
    /// ([`gunnery`]): the arthropod's and the tank's.
    pub fn armed(self) -> bool {
        self.walks() || self.tracked()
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
            (Kind::Tank, _) => (0.25, 0.04, 0.15),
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
            Kind::Tank => &TANK_SEATS,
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

/// The most wheels any kind has: the tank's road wheels, five a side.
pub const WHEELS: usize = 10;

const TANK: Spec = Spec {
    // The hull over its tracks, from guard to guard; its belly, between
    // them and short of either end, so that the wheels under its nose get to
    // a bank before it does; and the turret (as it is facing ahead).
    boxes: &[
        Solid::level(Vec3::new(0.0, 1.1, 0.0), Vec3::new(1.3, 0.3, 2.45)),
        Solid::level(Vec3::new(0.0, 0.8, 0.0), Vec3::new(1.25, 0.25, 1.75)),
        Solid::level(Vec3::new(0.0, 1.73, 0.15), Vec3::new(0.74, 0.33, 0.9)),
    ],
    under: &[],
    com: Vec3::new(0.0, 0.75, 0.0),
    wheels: &[
        (-1.08, -1.8), (1.08, -1.8), (-1.08, -0.9), (1.08, -0.9), (-1.08, 0.0), (1.08, 0.0), (-1.08, 0.9), (1.08, 0.9), (-1.08, 1.8), (1.08, 1.8),
    ],
    wheel: (0.36, 0.4),
    driven: &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    top: 10.5,
    reverse: 4.5,
    // (First gear's for hauling it up out of a crater: on the level it
    // pulls away no harder than [`TRACKS`] says.)
    accel: 21.0,
    brake: 9.0,
    gears: &[2.6, 4.6, 7.4, 11.5],
    shift: 0.0,
    steer: 0.0,
    // (Sat in the middle of the turret, up behind the gun, the eyes just
    // under the hatch: high enough over the gun's mount to see what it's
    // pointed at, as far down as it goes.)
    hips: Vec3::new(0.0, 1.18, 0.12),
    eye: Vec3::new(0.0, 1.92, -0.02),
    grips: [Vec3::new(-0.2, 1.38, -0.2), Vec3::new(0.2, 1.38, -0.2)],
    feet: [Vec3::new(-0.14, 0.86, -0.3), Vec3::new(0.14, 0.86, -0.3)],
    lean: 0.15,
    floor: 0.78,
    stick: (Vec3::ZERO, Vec3::ZERO),
    lever: Vec3::ZERO,
    camera: (3.1, 9.0),
    leans: false,
    weight: 9.0,
    reach: (0.85, 0.4, 0.75),
    pushed: false,
};

const TANK_SEATS: [Place; 1] = [Place::driver(&TANK, "seat")];

/// The tank's tracks: how fast they turn it on the spot (rad/s), and at
/// what speed (m/s) half as fast; how quickly that comes on (1/s, of the
/// whole); how hard they pull it away, besides what a slope takes (m/s²);
/// how they hold, along them and across, as a share of the weight on them
/// ([`HOLD`]: links dig in where a tyre slips); and how fast they bring it
/// to a stand once they're not driven (m/s²).
const TRACKS: (f32, f32, f32, f32, f32, f32) = (1.0, 9.0, 2.5, 5.0, 1.3, 3.5);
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
/// How long a vehicle being turned back over ([`Vehicle::flip`]) is given to
/// come upright (s; with room overhead it takes 1.4 at the most). Under a
/// roof too low to turn over under, lifted against it, or held down, it's let
/// go of then, to lie as it falls and be tried again.
const RIGHTED: f32 = 4.0;
/// How often a vehicle asleep in the simulation looks at what's under its
/// wheels (s), and how much nearer or further off that may be than the last
/// time for it to sleep on (m).
const DOZE: (f32, f32) = (0.5, 2e-3);
/// What's reckoned for each m/s² things fall at ([`gee`]: how hard a tyre
/// grips for the weight on it, how far whoever's in a seat is thrown for
/// each g) is reckoned with no less than this: the Physics page's gravity
/// goes down to none, where a tyre presses on nothing (and so holds
/// nothing) and the least push throws a rider as far as they go.
const WEIGHTLESS: f32 = 1e-3;

/// How hard everything falls (m/s²): the Physics page's gravity
/// ([`player::gee`]). (A test that's set its own has that, on its own
/// thread: the game's is the one for the whole process, every test's at
/// once.)
fn gee() -> f32 {
    #[cfg(test)]
    if let Some(g) = tests::GEE.get() {
        return g;
    }
    player::gee()
}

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
    /// Being turned back over (after lying the wrong way up), and for how
    /// long (s).
    flipping: bool,
    righting: f32,
    /// Asleep in the simulation: how far under each wheel's mount what it
    /// stood on was when that was last looked at (m; with nothing in reach,
    /// no end), and how long since (s).
    rested: Option<([f32; WHEELS], f32)>,
    /// At least half its wheels on something, or the helicopter on its skids.
    pub grounded: bool,
    /// Steering, eased (-1 to 1); how far each wheel has turned (rad) and
    /// how fast it's turning (rad/s: rolling over the ground, spinning as
    /// it pulls away, locked under the handbrake or hard braking, turning
    /// on freely in the air); how far each is pushed up from resting (m).
    pub steer: f32,
    pub rolled: [f32; WHEELS],
    pub spins: [f32; WHEELS],
    pub travel: [f32; WHEELS],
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
    /// where a yaw about the world's up means nothing); how its turrets (or
    /// the tank's turret and gun) are turned (yaw, left positive, and pitch,
    /// up positive, in its frame).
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
    /// The tank: how far back its gun's still run from its last shot (m),
    /// and how far open its hatch is (0 to 1: while someone's getting in or
    /// out).
    pub recoil: f32,
    pub hatch: f32,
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
    pub skids: [f32; WHEELS],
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
    /// the right with how it's turning and asked up or down. The tank's
    /// tillers, each ahead or back with the track on its side.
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
/// How far the tank's gun runs back as it fires (m), and how fast it runs
/// out again (m/s).
const RECOIL: (f32, f32) = (0.26, 0.4);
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
    /// How fast it'd be going with nothing left for it to hold against: as
    /// the surface goes; in a track that's turning it, round with that.
    still: Vec3,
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
            gravity: Vec3::NEG_Y * gee(),
            flipping: false,
            righting: 0.0,
            rested: None,
            grounded: false,
            steer: 0.0,
            rolled: [0.0; WHEELS],
            spins: [0.0; WHEELS],
            travel: [0.0; WHEELS],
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
            recoil: 0.0,
            hatch: 0.0,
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
            skids: [0.0; WHEELS],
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

    /// How far it must be lifted (along `up`) for its skids to be clear of
    /// the ground it's put on: they aren't among its boxes, and on a slope
    /// one put with its middle on the ground has an end of a skid well
    /// under it, where it's held fast. Nothing for those without skids
    /// (wheels have their springs), or on ground level enough.
    pub fn sunk(&self, world: &mut CollisionWorld, up: Vec3) -> f32 {
        const OVER: f32 = 2.0;
        let mut deepest = 0.0f32;
        for &(at, half) in self.spec().under {
            for z in [-half.z, 0.0, half.z] {
                let foot = self.pos + self.rot * Vec3::new(at.x, at.y - half.y, at.z + z);
                if let Some((t, _)) = world.raycast_static(foot + up * OVER, foot) {
                    deepest = deepest.max(OVER * (1.0 - t));
                }
            }
        }
        if deepest < 0.01 { 0.0 } else { deepest + 0.02 }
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
        (self.flipping, self.righting) = (true, 0.0);
    }

    pub fn flipping(&self) -> bool {
        self.flipping
    }

    /// The steering that brings it round to face `yaw` (where the camera
    /// looks, a yaw in its frame): its nose towards it, whichever way it's
    /// going, easing off as it comes round.
    pub fn steer_toward(&self, yaw: f32) -> f32 {
        let off = wrap(yaw - self.yaw());
        // (On tracks, left's left whichever way it's going.)
        let way = if self.kind != Kind::Helicopter && !self.kind.tracked() && self.speed() < -0.5 { -1.0 } else { 1.0 };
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
            // (A tiller for each track, over as far as that track's asked to
            // run ahead or back.)
            Kind::Tank => {
                for (k, side) in [1.0, -1.0].into_iter().enumerate() {
                    let want = if driven { (c.throttle + side * c.steer).clamp(-1.0, 1.0) } else { 0.0 };
                    cab.sticks[k] += (Vec2::Y * want - cab.sticks[k]) * ease(10.0);
                }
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
    /// with how it tilts, and collective; the tank's turret on its ring, its
    /// gun and its hatch on that, the wheels either end of its tracks.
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
                let foot = if self.kind.tracked() { TILLERS[k] } else { STICKS[k].0 };
                Some((foot, Quat::from_rotation_x(-lean.y) * Quat::from_rotation_z(-lean.x)))
            }
            Role::Turret(k) => Some((TURRETS[k], self.laid())),
            Role::Tower => Some((RING, Quat::from_rotation_y(self.aim.x))),
            Role::Gun | Role::Barrel => Some((TRUNNION, self.laid())),
            Role::Hatch => Some((LID, Quat::from_rotation_y(self.aim.x) * Quat::from_rotation_x(self.hatch * LID_BACK))),
            Role::Sprocket(k) => Some((sprocket(k), Quat::from_rotation_x(-self.rolled[MIDDLE + k % 2] * s.wheel.0 / SPROCKET.2))),
            _ => None,
        }
    }

    /// How its guns are turned, in its frame ([`Vehicle::aim`]).
    fn laid(&self) -> Quat {
        Quat::from_rotation_y(self.aim.x) * Quat::from_rotation_x(self.aim.y)
    }

    /// Where the muzzle of its gun `k` is as it's turned now, and which way
    /// it points: the arthropod's (0 the left turret's, 1 the right's); the
    /// tank's machine gun (0) and its cannon (1), just out in front of them
    /// ([`PAST_MUZZLE`]).
    fn muzzle(&self, k: usize) -> (Vec3, Vec3) {
        let (role, at) = match self.kind.tracked() {
            true => (Role::Gun, MUZZLES[k] + Vec3::NEG_Z * PAST_MUZZLE),
            false => (Role::Turret(k), TURRETS[k] + Vec3::NEG_Z * BARREL),
        };
        let rot = self.shown();
        (self.pos + rot * self.on(role, at), rot * self.laid() * Vec3::NEG_Z)
    }

    /// How far a control's hinge is carried from where it's built (in its
    /// frame): the motorcycle's levers round with its bars, its fork's
    /// sliders up and down with its front wheel; the tank's gun and hatch
    /// round with its turret, and its gun back along itself as it recoils.
    fn carried(&self, role: Role) -> Vec3 {
        match role {
            Role::Lever(k) => self.on(Role::Bars, LEVERS[k]) - LEVERS[k],
            Role::Fork => self.hub(0) - AXLE,
            Role::Gun => self.on(Role::Tower, TRUNNION) - TRUNNION,
            Role::Barrel => self.carried(Role::Gun) + self.laid() * Vec3::Z * self.recoil,
            Role::Hatch => self.on(Role::Tower, LID) - LID,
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
            Kind::Tank => ([0, 1].map(|k| self.on(Role::Stick(k), s.grips[k])), s.feet),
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
            armed: self.kind.armed(),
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
    /// (asleep in the simulation), it's left be, but for a look under its
    /// wheels now and then ([`Vehicle::unsettled`]).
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
            // (What it's doing after the step, if that's not lying there
            // still, is all something else's doing: something ran into it.)
            self.expect = Some(b.linvel());
            let (pos, rot) = (b.translation(), *b.rotation());
            if self.unsettled(physics, me, pos, rot, h)
                && let Some(b) = physics.world.bodies.get_mut(me)
            {
                b.wake_up(true);
            }
            return;
        }
        // (Awake, what was under its wheels as it last slept is nothing to go by.)
        self.rested = None;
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
            // (With something doing, or standing on something that moves,
            // these keep it awake; let be, the simulation lets it sleep once
            // it's at rest.)
            let awake = busy || !others.is_empty();
            b.add_force((f.vel - vel) * (s.mass() / h), awake);
            b.add_torque(turn / h, awake);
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

    /// Asleep in the simulation, `h` on: whether what's under its wheels
    /// isn't as it was, looked at every so often ([`DOZE`]). (Its wheels
    /// aren't the simulation's to know of: what they stand on gone, or moved,
    /// wakes what lies on it, not what stands over it on its springs.)
    fn unsettled(&mut self, physics: &Physics, me: RigidBodyHandle, pos: Vec3, rot: Quat, h: f32) -> bool {
        let s = self.spec();
        if s.wheels.is_empty() {
            return false;
        }
        if let Some((_, since)) = &mut self.rested {
            *since += h;
            if *since < DOZE.0 {
                return false;
            }
        }
        let (above, below, _) = s.reach;
        let mut under = [f32::INFINITY; WHEELS];
        for (far, &(x, z)) in under.iter_mut().zip(s.wheels) {
            let found = physics.cast(pos + rot * Vec3::new(x, above, z), rot * Vec3::NEG_Y, above + below, me);
            *far = found.map_or(f32::INFINITY, |(far, ..)| far);
        }
        // (Nothing in reach then and none now is no change: no end less no
        // end isn't a number, and no more than anything.)
        let moved = self.rested.is_some_and(|(was, _)| under.iter().zip(was).any(|(now, was)| (now - was).abs() >= DOZE.1));
        self.rested = Some((under, 0.0));
        moved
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
    /// reverse to back up, first again to pull away. Not up into one that
    /// won't pull it up a slope as `steep` as it's on (m/s²: 0, for all it
    /// knows of that).
    fn change_gear(&mut self, c: Controls, vf: f32, steep: f32, h: f32) {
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
        if gear < s.gears.len() && c.throttle > 0.0 && speed > up * s.gears[gear - 1] && (steep <= 0.0 || 0.85 * s.pull(gear + 1) > steep) {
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
        let tracked = self.kind.tracked();
        // Steering turns the front wheels, less the faster it goes.
        let rate = if tracked { TRACKS.2 } else { handling.rate };
        self.steer = toward(self.steer, c.steer.clamp(-1.0, 1.0), rate * h);
        let vf = f.vel.dot(fwd);
        // (No sharper than the tyres can take it round, about a grip's
        // worth sideways.)
        let base = (s.wheels[0].1 - s.wheels[n_wheels - 1].1).abs().max(0.5);
        let most = (handling.grip * base / (vf * vf).max(1e-3)).atan();
        let angle = (self.steer * s.steer / (1.0 + vf.abs() / handling.fade.max(1.0))).clamp(-most, most);
        let power = if driven { 1.0 - ((self.wet - FORD.0) / FORD.1).clamp(0.0, 1.0) } else { 0.0 };
        // On tracks, one's run against the other to turn it: each wheel then
        // means to go over the ground as it would with the whole of it
        // turning so about its middle (standing or going, whichever way).
        let veer = if tracked { -self.steer * power * TRACKS.0 / (1.0 + vf.abs() / TRACKS.1) } else { 0.0 };
        let com = f.com;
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
            let stiff = share * gee() / SAG;
            let damp = 2.0 * DAMPING * share * (gee() / SAG).sqrt();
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
            let push = if out.is_some() { push.min(share * (closing.max(0.0) / h + gee() * SPRING_LIFT)) } else { push };
            // Sticking, it's pulled to the surface besides: as much more as
            // gravity doesn't press it there.
            let weighed = normal.dot(f.pull.up) * f.pull.strength;
            let pull = if c.stick > 0.0 { share * gee() * (STICK * c.stick - weighed).max(0.0) } else { 0.0 };
            let j = normal * ((push - pull) * h);
            f.push(j, at);
            if let Some(o) = other {
                others.push((o, -j, at));
            }
            let front = k < n_wheels / 2 || tracked;
            let heading = if front { Quat::from_axis_angle(up, -angle) * fwd } else { fwd };
            let along = (heading - normal * heading.dot(normal)).normalize_or(fwd);
            let driven = s.driven.contains(&k);
            let still = ground + (up * veer).cross(at - com);
            let wheel = Wheel { at, normal, load: push, along, across: along.cross(normal), ground, still, other, index: k, front, driven };
            touching.push(wheel);
        }
        self.grounded = touching.len() * 2 >= n_wheels;
        self.skids = [0.0; WHEELS];
        // A kickflip, on the ground: popped up off it (along its own up),
        // the board to spin under its rider's feet while it's in the air.
        if std::mem::take(&mut self.kick) && self.grounded && self.flip == 0.0 {
            f.vel += up * (FLIP.0 - f.vel.dot(up)).max(0.0);
            self.flip = 1e-4;
            return;
        }
        let limit = if c.boost { BOOST.1 } else { 1.0 };
        self.turning = f.ang.dot(up);
        if touching.is_empty() {
            // In the air: the wheels spin free.
            self.slide = 0.0;
            self.rev_to(if c.throttle != 0.0 { 0.9 * limit } else { IDLE }, power > 0.0, h);
            self.roll_wheels(&[], c, power, h);
            return;
        }

        // The engine, through the gear it's in. (How hard the slope it's on
        // pulls it ahead, and holds it back the way it's asked to go, m/s²:
        // on tracks it stays in a gear that'll pull it up that.)
        let throttle = c.throttle.clamp(-1.0, 1.0);
        let down = if tracked { fall.dot(fwd) / h } else { 0.0 };
        let steep = (-down * throttle.signum()).max(0.0);
        self.change_gear(c, vf, steep, h);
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
                let most = if self.gear < 0 { s.accel * if tracked { 1.0 } else { 0.6 } } else { s.pull(self.gear as usize) };
                let most = if tracked { most.min(TRACKS.3 + steep) } else { most };
                let engaged = if self.shifting > 0.0 { 0.0 } else { power * if c.boost { BOOST.0 } else { 1.0 } };
                engine = most * torque(rev, limit) * throttle * engaged * h;
            } else if throttle != 0.0 {
                brakes = (s.brake + down.abs()) * h;
            } else if tracked {
                // (Tracks run on only while they're driven: it comes to a
                // stand where it's let go, on a slope too.)
                brakes = (TRACKS.5 + down.abs()) * h;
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
        let lift = |at: Vec3| at + up * ((com - at).dot(up) * (1.0 - ROLL));
        let total: f32 = touching.iter().map(|w| w.load).sum::<f32>().max(1.0);
        let pulled: f32 = touching.iter().filter(|w| w.driven).map(|w| w.load).sum();
        let (mut spin, mut asked) = (0.0, 0.0);
        // Each tyre's spinning (as [`Self::slide`] has it), and whether it's
        // locked, sliding along.
        let mut spun = [0.0f32; WHEELS];
        let mut locked = [false; WHEELS];
        let mut push = |f: &mut Motion, w: &Wheel, dir: Vec3, j: f32| {
            let (p, j) = (lift(w.at), dir * j);
            f.push(j, p);
            if let Some(o) = w.other {
                others.push((o, -j, p));
            }
        };
        let hold = if tracked { TRACKS.4 } else { HOLD };
        for w in &touching {
            let hold = hold * w.load * h;
            let p = lift(w.at);
            let slip = (f.point_vel(w.at) + fall - w.still).dot(w.along);
            let handbrake = c.handbrake && (!w.front || tracked);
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
        let grip = if tracked { TRACKS.4 } else { handling.grip * 1.1 / gee().max(WEIGHTLESS) };
        let mut held = vec![0.0f32; touching.len()];
        let mut slide: f32 = 0.0;
        for round in 0..2 {
            for (k, w) in touching.iter().enumerate() {
                let p = lift(w.at);
                let slip = (f.point_vel(w.at) + fall - w.still).dot(w.across);
                let m = f.mass_at(w.at, p, w.across);
                let most = grip * w.load * h * if c.handbrake && !w.front { HANDBRAKE_GRIP } else { 1.0 };
                let total = (held[k] - slip * m).clamp(-most, most);
                let j = total - held[k];
                held[k] = total;
                push(f, w, w.across, j);
                if round == 1 {
                    let left = (f.point_vel(w.at) + fall - w.still).dot(w.across);
                    slide = slide.max(left.abs());
                    let along = if locked[w.index] { (f.point_vel(w.at) + fall - w.still).dot(w.along).abs() } else { 0.0 };
                    self.skids[w.index] = left.abs().max(along).max(spun[w.index]);
                }
            }
        }
        // Wheels spinning: how much faster they turn than it goes (m/s).
        let spin = if asked > 0.0 { spin / mass / h } else { 0.0 };
        self.slide = slide.max(spin * 0.4).max(self.skids.iter().copied().fold(0.0, f32::max));
        // Each wheel on the ground turns as fast as it rolls over it (the
        // ones the engine's spinning, faster; locked ones not at all).
        let mut rolling: Vec<(usize, f32)> = touching
            .iter()
            .map(|w| {
                let over = (f.point_vel(w.at) - w.ground).dot(w.along);
                let spun = if w.driven && spun[w.index] > 0.0 { spin.min(15.0) * throttle.signum() } else { 0.0 };
                (w.index, if locked[w.index] { 0.0 } else { (over + spun) / s.wheel.0 })
            })
            .collect();
        // (Those in a track go round together, as it runs.)
        if tracked {
            let run = [0, 1].map(|side| {
                let (sum, n) = rolling.iter().filter(|(k, _)| k % 2 == side).fold((0.0, 0), |(sum, n), (_, rate)| (sum + rate, n + 1));
                (n > 0).then(|| sum / n as f32)
            });
            rolling = (0..n_wheels).filter_map(|k| run[k % 2].map(|rate| (k, rate))).collect();
        }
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
            let want = ((vf * self.turning / gee().max(WEIGHTLESS)).atan() * 0.5).clamp(-most, most);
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
            let level = (fall - normal * fall.dot(normal)).length() < STILL.2 * gee() * h;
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
        for k in 0..n {
            if let Some(&(_, rate)) = rolling.iter().find(|(on, _)| *on == k) {
                self.spins[k] = rate;
            } else {
                let braking = throttle != 0.0 && (throttle < 0.0) != reversing;
                let (to, rate) = if braking || (c.handbrake && (k >= n / 2 || self.kind.tracked())) {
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
    /// then drops onto them. Not upright in the time it's given ([`RIGHTED`]),
    /// it's let go of as it is.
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
        self.righting += h;
        if self.righting > RIGHTED {
            self.flipping = false;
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
        f.vel = stood.out(Vec3::new(v.x * 0.9, v.y.max(lift + gee() * h), v.z * 0.9));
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
            // (On wheels, its nose goes the other way backing up.)
            let back = if s.steer > 0.0 { 1.0 } else { -1.0 };
            c.steer = if a.round != 0.0 { a.round * back } else { self.steer_toward(want) };
            return;
        }
        let main = s.boxes[0];
        let heading = self.heading();
        let (fwd, up) = (heading * Vec3::NEG_Z, f.up());
        // Feeling from its nose for walls (not the ground rising): ahead, a
        // little either way, and towards where it's going; and under where
        // it'll be for the ground (over ground that curves, round its curve).
        // (As far as it takes to stop from the speed it's going.)
        let feel = FEEL.0 + FEEL.1 * speed.max(0.0) + speed.max(0.0).powi(2) / (2.0 * ARRIVE.2);
        // (The skateboard's lower and higher besides: [`Kind::feelers`].)
        let nose_at = |high: f32| self.pos + heading * Vec3::new(0.0, high, main.at.z - main.half.z - 0.15);
        let nose = nose_at(0.8);
        // A lane along `dir` as wide as it is, `far` long: how far along it's
        // clear of walls (a tree's trunk, a vehicle standing there, a prop),
        // felt for from its nose's middle and corners, and of water too deep
        // to drive through ([`WADE`]: the ground under it, here and there
        // along it).
        // (A trunk's thinner than the feelers are apart: they're moved across
        // a little each time, and what the last two times found is kept.)
        a.phase = (a.phase + 1) % 3;
        let shift = (a.phase as f32 - 1.0) / 6.0;
        let lanes = [-1.0, -0.5, 0.0, 0.5, 1.0].map(|side| side + shift);
        let wide = main.half.x + LANE;
        let (level, water) = (world.pull.level(), world.water);
        let lane = |world: &mut CollisionWorld, dir: Vec3, far: f32| {
            let across = dir.cross(up);
            let mut clear = far;
            for side in lanes {
                for &high in self.kind.feelers() {
                    let from = nose_at(high) + across * (side * wide);
                    if let Some(h) = world.ray(from, from + dir * clear).filter(|h| f.rise(h.normal).abs() < 0.6) {
                        clear = clear.min(h.t * clear);
                    }
                }
            }
            if level && water > -1.0e9 {
                let n = (clear / WADE.1).ceil().clamp(2.0, 8.0);
                for k in 1..=n as usize {
                    let along = clear * k as f32 / n;
                    let over = nose + dir * along + up * 6.0;
                    if world.raycast_static(over, over - up * 16.0).is_some_and(|(t, _)| over.y - t * 16.0 < water - WADE.0) {
                        clear = (along - clear / n).max(0.0);
                        break;
                    }
                }
            }
            clear
        };
        let turned = |dir: Vec3, turn: f32| Quat::from_axis_angle(up, turn) * dir;
        let there = f.flat(d).normalize_or(fwd);
        // The way there, if a lane that way's clear (of walls, water and
        // those it keeps clear of) as far as it looks; else whichever way
        // either side of it gets it furthest on: between the trees, past
        // whoever stands there.
        let need = feel.min((dist - 1.0).max(1.0));
        let beside = |world: &CollisionWorld, dir: Vec3| Self::in_the_way(&world.pull, clear, (nose, dir, up), main.half.x, need).0;
        let first = if a.round < 0.0 { -1.0 } else { 1.0 };
        let moved = speed.max(0.0) * dt;
        let kept = |was: &mut [f32; 2], now: f32| {
            let least = now.min(was[0] - moved).min(was[1] - 2.0 * moved);
            *was = [now, was[0]];
            least
        };
        // (Only while it's headed the same way: what was found is along that.)
        if (wrap(want - a.toward)).abs() > 0.05 {
            a.straight = [f32::INFINITY; 2];
        }
        a.toward = want;
        let straight = kept(&mut a.straight, lane(world, there, need)).min(beside(world, there));
        let mut best = (0.0, straight);
        if straight < need - 0.05 {
            // (The nearest to the way there that's clear as far as it
            // looks, the side it's going round by already first; with
            // none, the one that takes it furthest on.)
            let worth = |turn: f32, open: f32| open * (0.3 + 0.7 * turn.cos()) * if turn * a.round > 0.0 { 1.2 } else { 1.0 };
            'ways: for turn in WAYS {
                for side in [first, -first] {
                    let dir = turned(there, turn * side);
                    let open = lane(world, dir, need).min(beside(world, dir));
                    if open >= need - 0.05 {
                        best = (turn * side, open);
                        break 'ways;
                    }
                    if worth(turn * side, open) > worth(best.0, best.1) + 0.5 {
                        best = (turn * side, open);
                    }
                }
            }
        }
        a.round = if best.0 == 0.0 { 0.0 } else { f32::signum(best.0) };
        let ahead = kept(&mut a.ahead, lane(world, fwd, feel)).max(0.0);
        let (over, above) = along_ground(&world.pull, nose + up * 0.5, nose + fwd * (2.0 + 0.5 * speed.max(0.0)) + up * 0.5);
        let ground = world.raycast_static(over, over - above * (1.3 + DROP)).is_some();
        // Those it keeps clear of, in its way.
        let (them, dodge) = Self::in_the_way(&world.pull, clear, (nose, fwd, up), main.half.x, feel);
        // How fast: as fast as it goes, but no faster than lets it stop
        // short of where it's going (if it stops there), round the turn
        // it's taking, and short of a wall or those in its way (nothing
        // there as far as it'd take to stop: no slower for that); not over
        // a drop.
        let want = want + best.0;
        let off = wrap(want - self.yaw());
        let top = s.top;
        let arrive = if matches!(goal.how, Approach::Stop(_)) { (2.0 * ARRIVE.1 * (dist - short).max(0.0)).sqrt() } else { top };
        // (On tracks it turns where it stands.)
        let least = if self.kind.tracked() { 0.8 } else { VEER.1 };
        let round = (top * (1.0 - off.abs() / VEER.0).max(0.0).powi(2)).max(least);
        let room = |open: f32| if open >= feel - 0.05 { f32::INFINITY } else { (2.0 * ARRIVE.2 * (open - 2.0).max(0.0)).sqrt() };
        let go = if ground { top.min(arrive).min(round).min(room(them)).min(room(ahead).max(1.5)) } else { 0.0 };
        // Steering towards it (or round what's in the way), away from a wall
        // ahead (the way it's going round, or to the clearer side), and round
        // those in its way.
        let mut steer = self.steer_toward(want);
        if ahead < feel {
            let away = if a.round != 0.0 {
                -a.round
            } else if lane(world, turned(fwd, 0.4), feel) > lane(world, turned(fwd, -0.4), feel) {
                -1.0
            } else {
                1.0
            };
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
pub(crate) const PARK_GAP: f32 = 0.3;

/// Whether `a` and `b` come within `gap` of each other as seen from above
/// (along the way up between them): their boxes' footprints, however high
/// each is. (Not if they're further apart than they reach: one round the
/// far side of a ball from the other.)
pub(crate) fn crowded(a: &Vehicle, b: &Vehicle, gap: f32) -> bool {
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
                        // (Skids clear of a slope: let down onto it.)
                        v.pos += up * v.sunk(world, up);
                        let at = v.pos;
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
    /// Whether, blown up, it's in pieces at once (leaving no wreck) or not;
    /// none: left to chance ([`WRECK_APART`]).
    pub apart: Option<bool>,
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
    /// (The tank's, at its machine gun's and its cannon's: and how big
    /// each is.)
    legs: Vec<Leg>,
    flashes: Vec<(Entity, f32, f32)>,
    gun: usize,
    reload: f32,
    /// The tank: how long until its cannon's loaded again (s); its tracks'
    /// links, and how its wheels were when they were last laid round them
    /// (left alone while they don't change); the insides of its hatchway and
    /// its lid ([`hatchway`]).
    loading: f32,
    links: Vec<Entity>,
    laid: Option<([f32; 2], [f32; WHEELS])>,
    insides: Vec<Entity>,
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
        let g = gee().max(WEIGHTLESS);
        let pressed = -felt.y / g - 1.0;
        let bike = v.kind == Kind::Motorcycle;
        let side = if bike { (felt.x / (-felt.y).max(0.5 * g)).atan() } else { -SWAY.0 * felt.x / g };
        let want = Vec2::new(SWAY.0 * felt.z / g - SWAY.1 * pressed.max(0.0), side);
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
#[derive(Clone, Copy, Debug)]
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
    /// Which way across its feelers are moved this time; how far ahead of
    /// it was clear the last two times, and along the way it's going (the
    /// yaw `toward`).
    phase: u8,
    ahead: [f32; 2],
    straight: [f32; 2],
    toward: f32,
}

impl Default for Autopilot {
    fn default() -> Self {
        Autopilot {
            stuck: 0.0,
            backing: 0.0,
            round: 0.0,
            tries: 0,
            nearest: None,
            since: 0.0,
            close: false,
            passes: 0,
            beaten: false,
            phase: 0,
            ahead: [f32::INFINITY; 2],
            straight: [f32::INFINITY; 2],
            toward: 0.0,
        }
    }
}

/// Running someone down (as fast as it goes): within the first of them
/// (m) it's on them, and once it's further than the second again it's gone
/// by; so many goes and it gives up (gets out to fight on foot).
const RAM_BY: (f32, f32) = (3.5, 14.0);
const RAM_GOES: u32 = 3;

/// How creatures drive ([`Vehicle::autopilot`]): they stop this far short of
/// where they're going (m), slowing for it no harder than this (m/s²), and
/// short of a wall ahead as hard as this (m/s²); they go as fast as it does
/// with the way clear, and look ahead for walls this far, and so much
/// further for each m/s (m); a drop deeper than this ahead is no way to go
/// (m).
const ARRIVE: (f32, f32, f32) = (6.0, 4.0, 6.0);
/// A creature driving waits for those on their way to ride along with it
/// while they're within this of it (m), for at most this long (s).
const WAIT: (f32, f32) = (14.0, 6.0);
const FEEL: (f32, f32) = (5.0, 0.8);
/// A lane it looks along for a way through is this much wider than it is,
/// each side (m). The ways it tries either side of the way there (radians).
const LANE: f32 = 0.3;
const WAYS: [f32; 7] = [0.12, 0.25, 0.4, 0.6, 0.85, 1.15, 1.45];
/// It doesn't drive into water deeper than this (m), looked for along a
/// lane no further apart than this (m).
const WADE: (f32, f32) = (0.35, 6.0);
/// Turning this far (radians) or further from the way it's going, it goes
/// no faster than this (m/s); less far, faster, up to as fast as it goes.
const VEER: (f32, f32) = (1.3, 5.0);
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

/// How a rim sits on a wheel `x` to the side of its vehicle's middle: made
/// for a wheel on the right (its face towards +x), turned about for one on
/// the left.
fn rim_turn(x: f32) -> Transform {
    Transform::from_rotation(if x < 0.0 { Quat::from_rotation_y(PI) } else { Quat::IDENTITY })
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
const UPLIFT: f32 = player::GRAVITY / 400.0;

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
/// Blown up, a vehicle is in pieces at once this often (so many times in
/// so many); the rest of the time it leaves a wreck.
const WRECK_APART: (usize, usize) = (4, 5);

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

    /// The seats the player may take over from whoever's in them: those of
    /// creatures on the player's side (`sides`: who's on which), sat there
    /// (not getting in or out).
    fn allied_seats(&self, sides: &[(Entity, Side)]) -> Vec<usize> {
        let settled = |c: &&Crew| c.boarding.is_none() && !c.kneeling && c.out.is_none();
        let ally = |c: &&Crew| sides.iter().any(|(e, s)| *e == c.who && *s == Side::Ally);
        self.crew.iter().filter(settled).filter(ally).map(|c| c.seat).collect()
    }

    /// Whoever's in seat `from` (a creature) moved to seat `to`, at once:
    /// in the driver's seat it drives from now on, in another it rides
    /// along. Who it was.
    fn reseat(&mut self, from: usize, to: usize) -> Option<Entity> {
        let crew = self.crew.iter_mut().find(|c| c.seat == from)?;
        (crew.seat, crew.pilot, crew.waited) = (to, Autopilot::default(), 0.0);
        Some(crew.who)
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
const DIALS: [&[(Vec3, f32, Dial)]; KINDS] = [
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
    // skateboard, or the tank.)
    &[],
    &[],
    &[],
];

/// How far each kind's dials lean back from facing straight back at the
/// driver (rad): the motorcycle's look up at its rider from its bars, the
/// helicopter's panel leans back a little.
const DIAL_TILT: [f32; KINDS] = [0.75, 0.0, 0.0, 0.3, 0.0, 0.0, 0.0];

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
    /// Near one: the seat E would get into is one of the player's own
    /// side's, who'd make way. In one: there's a seat to change to with U.
    pub taking: bool,
    pub change: bool,
    pub running: bool,
    pub speed: f32,
    pub height: f32,
    pub rotor: f32,
    /// How long until the tank's cannon's loaded again (s).
    pub loading: f32,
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
    /// What was in hand before getting into the arthropod or the tank (their
    /// guns are worked from the seat), to be taken up again getting out.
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
    /// How it's going.
    pub vel: Vec3,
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
            Car { entity: e, kind: v.kind, pos: v.pos, rot: v.rot, up: v.up(), fit, free, claimed: claimed_by, driver, aboard, room, riders, boxes, vel: v.vel }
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
            // (In by the hatch on top, from either side: up onto the guard
            // over its track, over the turret and down through the hatch.)
            (Kind::Tank, _) => Doorway {
                door: None,
                by: (1.9, 0.5, 1.2),
                square: (1.9, 0.5),
                way: (v(0.0, 2.45, 0.3), 0.6, 0.1, 0.1),
                inside: (Vec3::ZERO, 0.0, 0.0, 0.0),
                climb: Some((v(1.12, 1.92, 0.45), 1.3, 0.3, 0.1)),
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
/// And no less than this for each metre of the way (s): the tank's high.
const BOARD_CLIMB: f32 = 0.21;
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
                        // (Further, up and down the tank, longer.)
                        let far = |a: &Key, b: &Key, time: f32| time.max(a.hips.distance(b.hips) * BOARD_CLIMB);
                        keys.extend(climb.map(|c| at(c, far(&by, &c, BOARD_OVER.0))));
                        keys.extend([at(way, far(climb.as_ref().unwrap_or(&way), &way, BOARD_OVER.0)), at(sat, far(&way, &sat, BOARD_OVER.1))]);
                    }
                    (false, true) => {
                        let far = |a: &Key, b: &Key, time: f32| time.max(a.hips.distance(b.hips) * BOARD_CLIMB);
                        keys.extend([sat, at(way, far(&sat, &way, BOARD_OVER.1))]);
                        keys.extend(climb.map(|c| at(c, far(&way, &c, BOARD_OVER.0))));
                        keys.push(at(feet, far(climb.as_ref().unwrap_or(&feet), &feet, BOARD_OVER.0)));
                    }
                }
            }
            // No side to go by (out, with no room by either; onto the
            // motorcycle from over it): straight there.
            None if out => keys.extend([sat, Key { time: BOARD_STRAIGHT, ..feet }]),
            // (Stood on the tank: over its hatch, then down it.)
            None if v.kind.tracked() => {
                let hips = v.kind.doorway(s.row).way.0;
                let above = Key { time: BOARD_STRAIGHT.max(feet.hips.distance(hips) * BOARD_CLIMB), through: true, ..Key::standing(hips, hips + Vec3::Y * STAND_EYE, 0.0) };
                keys.extend([feet, above, Key { time: hips.distance(sat.hips) * BOARD_CLIMB, ..sat }]);
            }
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
    wheels: [[Handle<Mesh>; 2]; KINDS],
    rims: [Handle<Mesh>; KINDS],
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
    wreck: [Vec<(WreckPiece, Vec<WreckPiece>)>; KINDS],
    /// Per model ([`BUILDS`]), for each of its parts in turn: the fragments
    /// it breaks into, thrown whole off a wreck and then hurt (none: it
    /// doesn't break).
    parts: [Vec<Vec<WreckPiece>>; KINDS + 1],
    /// What comes off whole and breaks, hurt, that's no part of a model:
    /// the fragments of each kind's tyres (a front one's and a back one's)
    /// and rim, of the arthropod's legs (as [`VehicleAssets::legs`]), and
    /// of the helicopter's tail rotor; each in the frame its mesh is in.
    tyres: [[Vec<WreckPiece>; 2]; KINDS],
    rim_bits: [Vec<WreckPiece>; KINDS],
    leg_bits: [[Vec<WreckPiece>; 2]; 2],
    tail_bits: Vec<WreckPiece>,
    /// The arthropod's legs (as it usually is, and as first drawn): a
    /// thigh, from its hip along z to its knee, and a shin, from its knee
    /// along z to the tip of its foot (each hinged about its x); the flash
    /// at a turret's muzzle.
    legs: [[Handle<Mesh>; 2]; 2],
    flash: Handle<Mesh>,
    /// One link of the tank's tracks ([`tank::belts`]), and the insides of
    /// its hatchway ([`tank::hatchway`]).
    link: Handle<Mesh>,
    hatchway: [Handle<Mesh>; 2],
}

impl VehicleAssets {
    /// The models with none of them made into meshes, for tests that make
    /// vehicles.
    #[cfg(test)]
    pub(crate) fn blank() -> VehicleAssets {
        assets(&mut |_| Handle::default(), &mut |_| Handle::default())
    }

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
    /// Its triangles as built (in the vehicle's frame), what's solid of it
    /// and its glass: what a shot meets of it
    /// ([`crate::collision::Shell`]).
    solid: [Arc<Vec<[Vec3; 3]>>; 2],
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
const SUITS: [&[usize]; KINDS] =
    [&[0, 1, 4, 8], &[0, 1, 2, 3, 4, 9], &[5, 6, 4, 0], &[7, 0, 1, 3], &[0, 1, 2, 3, 4, 7, 8, 9], &[0, 1, 4, 7, 8, 9, 10], &[5, 6, 2]];

pub struct VehiclePlugin;

impl Plugin for VehiclePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Driving>()
            .init_resource::<Lot>()
            .add_systems(Startup, load)
            .add_systems(
                Update,
                (park.run_if(resource_exists_and_changed::<CurrentWorld>), drive).chain().after(crate::hands::GrabSet).before(PlayerSet),
            )
            .add_systems(Update, (register, jostle, ride_along, carry, gunnery, animate, stride).chain().after(PhysicsSet).before(WeaponSet))
            .add_systems(Update, (wrecks.run_if(resource_exists::<Wrecks>), wear, restock).chain().after(WeaponSet));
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
pub(crate) fn register(
    driving: Res<Driving>,
    assets: Option<Res<VehicleAssets>>,
    mut cubes: ResMut<Props>,
    mut world: ResMut<CollisionWorld>,
    rides: Query<(Entity, &Ride)>,
) {
    put_back(&mut world, &mut cubes, driving.vehicle, rides.iter().map(|(e, r)| (e, r.v.clone())));
    let Some(assets) = assets else { return };
    let first = cubes.count();
    world.shells = rides
        .iter()
        .filter_map(|(e, r)| {
            let from = first + cubes.riders.iter().position(|o| *o == e)?;
            let boxes = from..from + r.v.boxes().count();
            Some(r.shell(&assets, e, boxes))
        })
        .collect();
}

/// A wheel as a shot meets it: a block about as big, where it's built (its
/// axle `x` to the side and `z` along, `r` up; `r` its radius, `w` its
/// width).
fn wheel_block(x: f32, z: f32, r: f32, w: f32) -> (Vec<[Vec3; 3]>, Vec3, Vec3) {
    let (c, h) = (Vec3::new(x, r, z), Vec3::new(w * 0.5, r, r * 0.92));
    let corner = |k: usize| c + h * Vec3::new(if k & 1 == 0 { -1.0 } else { 1.0 }, if k & 2 == 0 { -1.0 } else { 1.0 }, if k & 4 == 0 { -1.0 } else { 1.0 });
    let faces = [[0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]];
    let tris = faces.iter().flat_map(|f| [[corner(f[0]), corner(f[1]), corner(f[2])], [corner(f[0]), corner(f[2]), corner(f[3])]]).collect();
    (tris, c - h, c + h)
}

impl Ride {
    /// `who` (whose `brain` it is) sat in it there and then, with no
    /// getting in: in seat `seat` if that's free, else the first that is
    /// (the driver's first); `me` is this vehicle. Whether there was a seat.
    /// (For putting someone in a vehicle from the start: the scripted
    /// screenshots' `in=`.)
    pub fn seated(&mut self, me: Entity, who: Entity, brain: &mut crate::enemies::Brain, seat: Option<usize>) -> bool {
        let open: Vec<usize> = self.open_seats().collect();
        let Some(seat) = seat.filter(|k| open.contains(k)).or(open.first().copied()) else { return false };
        take_frame(&mut brain.body, self.v.frame);
        brain.got_in(me, self.v.seat_at(seat), seat > 0);
        self.crew.push(Crew::new(who, seat, None));
        true
    }

    /// The tank's cannon fired, its muzzle at `at`, along `way`: a flash
    /// there, the gun thrown back in its mount, and the whole of it on its
    /// tracks.
    fn thrown_back(&mut self, at: Vec3, way: Vec3) {
        self.v.recoil = RECOIL.0;
        self.v.knock(at, -way * CANNON.1);
        if let Some(flash) = self.flashes.get_mut(1) {
            flash.1 = MUZZLE_FLASH * 2.0;
        }
    }

    /// Its shell as it is now, for what's shot or swung to meet
    /// ([`crate::collision::Shell`]): each part that's still on it, as far
    /// open as it is, its glass unless that's shattered; and its wheels.
    /// The tank's turret and what's on it are turned as far round as they
    /// are (its gun as if it lay level). (What turns or slides otherwise,
    /// its controls and the like, as built.)
    fn shell(&self, assets: &VehicleAssets, entity: Entity, boxes: std::ops::Range<usize>) -> crate::collision::Shell {
        use crate::collision::{Shell, ShellPart};
        let (pos, rot) = self.v.drawn();
        let mut parts = Vec::with_capacity(self.pieces.len() + 4);
        for (n, (p, look)) in self.pieces.iter().zip(&assets.looks[self.look]).enumerate() {
            if p.gone {
                continue;
            }
            let (pivot, turn) = match p.role {
                Role::Tower | Role::Gun | Role::Barrel | Role::Hatch => (RING, Quat::from_rotation_y(self.v.aim.x)),
                _ => (p.pivot, p.turned()),
            };
            for (glass, tris) in look.solid.iter().enumerate() {
                if tris.is_empty() || (glass == 1 && p.shattered) {
                    continue;
                }
                let (lo, hi) = (p.middle - p.half, p.middle + p.half);
                parts.push(ShellPart { piece: n as u32, glass: glass == 1, tris: tris.clone(), lo, hi, pivot, turn });
            }
        }
        let s = self.v.spec();
        for &(x, z) in s.wheels {
            let (tris, lo, hi) = wheel_block(x, z, s.wheel.0, s.wheel.1);
            parts.push(ShellPart { piece: u32::MAX, glass: false, tris: Arc::new(tris), lo, hi, pivot: Vec3::ZERO, turn: Quat::IDENTITY });
        }
        Shell { tag: entity.to_bits(), boxes, pos, rot, parts }
    }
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
/// (clear of what the world's built of, as well as of the world). Played
/// between two teams ([`crate::modes`]), as many again by the other team's
/// base, where the goal would be (clear of the first lot, should the two
/// be that near).
fn park(
    mut commands: Commands,
    current: Option<Res<CurrentWorld>>,
    mut world: ResMut<CollisionWorld>,
    assets: Option<Res<VehicleAssets>>,
    mut rng: ResMut<crate::enemies::CreatureRng>,
    rules: Option<Res<crate::modes::Match>>,
    mut lot: ResMut<Lot>,
) {
    lot.bays.clear();
    let (Some(current), Some(assets)) = (current, assets) else { return };
    let Level::Procedural(w) = &current.level else { return };
    if !current.settings.procedural.vehicles || !w.park {
        return;
    }
    let teams = rules.is_some_and(|m| m.mode.teams());
    let before = world.boxes().len();
    world.boxes_mut().extend(w.build.pieces.iter().map(|p| p.obb()));
    let kinds = Kind::parked_in(current.settings.procedural.kind);
    let mut parked = Vec::new();
    for (cell, facing) in [(w.start, w.facing), (w.goal, -w.facing)].into_iter().take(if teams { 2 } else { 1 }) {
        let spots = parking(&mut world, w.nav.nodes[cell as usize], facing, &kinds, &assets.swings());
        for (kind, pos, rot) in spots {
            let v = Vehicle::stood(kind, pos, rot, &world.pull);
            world.boxes_mut().extend(v.boxes());
            parked.push(v);
        }
    }
    world.boxes_mut().truncate(before);
    for v in parked {
        let bay = (v.kind, v.pos, v.rot);
        let e = spawn(&mut commands, &assets, v, &mut rng.0);
        // (Between two teams, each is kept track of, to be parked again
        // once it's wrecked: [`restock`].)
        if teams {
            lot.bays.push(Bay { kind: bay.0, pos: bay.1, rot: bay.2, held: Some(e), left: 0.0 });
        }
    }
}

/// Where a team game's vehicles were parked by the bases ([`park`]), for
/// each to be parked there again after it's wrecked ([`restock`]).
#[derive(Resource, Default)]
pub struct Lot {
    bays: Vec<Bay>,
}

/// A place a vehicle of `kind` was parked: the one from there now (none:
/// wrecked, or gone), and how long till another's parked there (s).
struct Bay {
    kind: Kind,
    pos: Vec3,
    rot: Quat,
    held: Option<Entity>,
    left: f32,
}

impl Lot {
    /// How many vehicles are due back, and how long till the next (s).
    #[cfg(test)]
    pub fn due(&self) -> (usize, f32) {
        let due = self.bays.iter().filter(|b| b.held.is_none());
        (due.clone().count(), due.map(|b| b.left).fold(f32::INFINITY, f32::min))
    }
}

/// No vehicle's parked afresh with anyone this near where it goes (m).
const BAY_CLEAR: f32 = 3.0;

/// In a game between two teams, each vehicle parked by a base that's been
/// wrecked (blown up, fallen apart, or gone some other way) is parked
/// there afresh so long after ([`crate::modes::ModeSettings::vehicles_after`]:
/// not at all, at 0), once there's room: no other vehicle (nor its own
/// wreck) on the spot, and no one standing there.
#[allow(clippy::too_many_arguments)]
fn restock(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    settings: Option<Res<crate::modes::ModeSettings>>,
    mut lot: ResMut<Lot>,
    world: Res<CollisionWorld>,
    assets: Option<Res<VehicleAssets>>,
    mut rng: ResMut<crate::enemies::CreatureRng>,
    player: Res<Player>,
    rides: Query<(Entity, &Ride)>,
    creatures: Query<&Creature>,
) {
    let (Some(settings), Some(assets)) = (settings, assets) else { return };
    if lot.bays.is_empty() || !game.simulating() {
        return;
    }
    let (after, dt) = (settings.vehicles_after, time.delta_secs().min(0.1));
    let mut parked: Vec<Vehicle> = Vec::new();
    for bay in &mut lot.bays {
        if let Some(e) = bay.held {
            if rides.get(e).is_ok_and(|(_, r)| r.wrecked.is_none()) {
                continue;
            }
            (bay.held, bay.left) = (None, after);
        }
        if after <= 0.0 {
            continue;
        }
        // (However the wait's been changed since.)
        bay.left = (bay.left - dt).min(after);
        if bay.left > 0.0 {
            continue;
        }
        let v = Vehicle::stood(bay.kind, bay.pos, bay.rot, &world.pull);
        let taken = rides.iter().any(|(_, r)| crowded(&v, &r.v, PARK_GAP)) || parked.iter().any(|o| crowded(&v, o, PARK_GAP));
        let near = |at: Vec3| at.distance(bay.pos) < BAY_CLEAR;
        if taken || near(player.pos) || creatures.iter().any(|c| c.brain.alive() && near(c.brain.body.pos)) {
            continue;
        }
        parked.push(v.clone());
        bay.held = Some(spawn(&mut commands, &assets, v, &mut rng.0));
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
        part(&assets.rims[k], &assets.base, rim_turn(x), wheel);
    }
    if kind == Kind::Helicopter {
        let main = part(&assets.rotor, &assets.base, Transform::from_translation(HUB), root);
        for k in 0..BLADES {
            part(&assets.blade, &assets.base, v.blade(k), main);
        }
        part(&assets.tail, &assets.base, Transform::from_translation(TAIL_HUB), root);
    }
    for tf in belts(&v) {
        part(&assets.link, &assets.base, tf, root);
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
            let entity = part(&assets.rims[k], &assets.base, rim_turn(x), wheel);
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
    // (The tank's, at its machine gun's and its cannon's: a bigger one.)
    let guns = (0..2).filter_map(|k| {
        let gun = |role: Role| pieces.iter().find(|p| p.role == role).map(|p| p.entity);
        let turret = gun(Role::Turret(k)).map(|e| (e, Vec3::NEG_Z * BARREL, 1.0));
        turret.or_else(|| gun(Role::Gun).map(|e| (e, MUZZLES[k] - TRUNNION, [1.0, CANNON_FLASH][k])))
    });
    let flashes: Vec<(Entity, f32, f32)> = guns
        .map(|(on, at, size)| (part(&assets.flash, &assets.lamps, Transform::from_translation(at).with_scale(Vec3::splat(1e-4)), on), 0.0, size))
        .collect();
    let links = belts(&v).into_iter().map(|tf| part(&assets.link, &assets.base, tf, root)).collect();
    let insides = [Role::Tower, Role::Hatch]
        .into_iter()
        .zip(&assets.hatchway)
        .filter_map(|(role, mesh)| pieces.iter().find(|p| p.role == role).map(|p| (p.entity, mesh)))
        .map(|(on, mesh)| part(mesh, &assets.base, Transform::from_scale(Vec3::splat(1e-4)), on))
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
        Kind::Tank => (&TANK_LAMPS, 0.12),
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
        apart: None,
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
        loading: 0.0,
        links,
        laid: None,
        insides,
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
/// skateboard's kickflip, as it's pressed (the tank's machine gun:
/// [`gunnery`]).
fn controls(keys: &Keys, kind: Kind, settings: &PlayerSettings) -> Controls {
    let up = keys.pressed(Action::Jump);
    let board = kind == Kind::Skateboard;
    Controls {
        throttle: keys.axis(Action::Forward, Action::Back),
        steer: keys.axis(Action::Right, Action::Left),
        lift: up as u8 as f32 - (keys.pressed(Action::Walk) || keys.pressed(Action::Crouch)) as u8 as f32,
        handbrake: up && !matches!(kind, Kind::Helicopter | Kind::Arthropod | Kind::Skateboard | Kind::Tank),
        flip: board && keys.just_pressed(Action::Jump),
        boost: keys.pressed(Action::Sprint),
        shift: keys.just_pressed(Action::GearUp) as i8 - keys.just_pressed(Action::GearDown) as i8,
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
    keys: Keys,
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
    // Looked straight at, a seat one of the player's own side is in: that
    // one, taken over from them (they move to one that's free, the nearest
    // to theirs, or with none free get out).
    let held: Vec<usize> = near_ride.map_or(Vec::new(), |(_, r)| r.allied_seats(&sides));
    let take = near_ride.filter(|_| settings.seat_pick == SeatPick::Aimed && !held.is_empty()).and_then(|(_, r)| {
        let all: Vec<usize> = open.iter().chain(&held).copied().collect();
        aimed_seat(&r.v, &all, player.sight()).filter(|k| held.contains(k))
    });
    let pick = take.or(pick);
    driving.taking = take.is_some();
    // In one: the seats there are to change to with U, free ones and
    // those of the player's own side (who change places). (Not onto the
    // motorcycle's pillion leaving no one to ride behind.)
    let change: Vec<usize> = driving.vehicle.and_then(|e| rides.get(e).ok()).map_or(Vec::new(), |(_, r)| {
        let allies = r.allied_seats(&sides);
        let free = (0..r.v.kind.seats().len()).filter(|k| !r.occupied(*k) && (r.v.kind != Kind::Motorcycle || *k == 0));
        free.chain(allies).filter(|k| *k != driving.seat).collect()
    });
    driving.change = !change.is_empty();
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
    // U, in one: to another seat. The one looked straight at, if one is;
    // else, riding along, the driver's; else the next one along. Whoever's
    // in it (one of the player's own side) takes the seat left.
    if keys.just_pressed(Action::Seat) && player.free.is_none() && !busy
        && let Some(e) = driving.vehicle
        && let Ok((_, mut ride)) = rides.get_mut(e)
    {
        let from = driving.seat;
        let next = || change.iter().copied().filter(|k| *k > from).min().or(change.iter().copied().min());
        let to = aimed_seat(&ride.v, &change, player.sight()).or(change.contains(&0).then_some(0)).or_else(next);
        match to {
            Some(to) => {
                if let Some(who) = ride.reseat(to, from)
                    && let Ok((_, mut c)) = creatures.get_mut(who)
                {
                    c.brain.changed_seat(from > 0);
                }
                (driving.seat, ride.player) = (to, Some(to));
                player.seat = Some(ride.v.seat_at(to));
                sfx.cue(Sound::Door, Some(ride.v.pos + ride.v.up()), 0.5, 1.2);
            }
            None => driving.note = Some(("No seat to change to".to_string(), 2.0)),
        }
    }
    if keys.just_pressed(Action::Use) && !hands.took_e && player.free.is_none() && !busy {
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
                        // (Whoever's in it moves over, or gets out.)
                        if take == Some(seat)
                            && let Ok((_, mut ride)) = rides.get_mut(e)
                        {
                            let v = &ride.v;
                            let to = open.iter().copied().min_by(|a, b| {
                                let d = |k: usize| v.seat_at(k).hips.distance(v.seat_at(seat).hips);
                                d(*a).total_cmp(&d(*b))
                            });
                            let out = v.way_out(&mut world, seat).unwrap_or(v.pos + v.up() * 2.5);
                            match to {
                                Some(to) => {
                                    if let Some(who) = ride.reseat(seat, to)
                                        && let Ok((_, mut c)) = creatures.get_mut(who)
                                    {
                                        c.brain.changed_seat(to > 0);
                                    }
                                }
                                None => {
                                    if let Some(crew) = ride.crew.iter_mut().find(|c| c.seat == seat) {
                                        // (Out at once: put out as the crews
                                        // are next seated.)
                                        crew.out = Some(out);
                                    }
                                }
                            }
                        }
                        let Ok((_, ride)) = rides.get(e) else { return };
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
        if held && keys.just_pressed(Action::Horn) && !matches!(ride.v.kind, Kind::Helicopter | Kind::Arthropod | Kind::Skateboard) {
            let at = ride.v.pos + ride.v.rot * Vec3::new(0.0, 0.8, -1.5);
            sfx.cue(Sound::Horn, Some(at), 1.0, ride.v.kind.horn());
            for (_, mut c) in creatures.iter_mut().filter(|(_, c)| c.brain.alive() && c.brain.body.pos.distance(at) < HORN) {
                c.brain.startle(at);
            }
        }
        if held && keys.just_pressed(Action::Lights) {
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
        // (Tracks throw it up behind them, going at any speed.)
        if v.kind.tracked() && v.grounded && v.vel.length() > 3.0 && v.wet <= 0.0 && ride.dust <= 0.0 {
            ride.dust = 0.12;
            let end = if v.speed() < 0.0 { -1.0 } else { 1.0 };
            for x in [-1.08, 1.08] {
                effects.burst(Burst::Dust, v.pos + v.rot * Vec3::new(x, 0.1, 2.2 * end), v.up() * 0.6 - v.vel.normalize_or_zero());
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
    // (Nor in the tank: its turret comes round to where they look, and
    // stays on that as its hull turns under it.)
    if !(settings.steer_by_camera && k == 0) && !v.kind.armed() {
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
    driving.loading = ride.loading;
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
    (assets, looks): (Option<Res<VehicleAssets>>, Option<Res<crate::props::PropAssets>>),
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
    // (A pane a shot or a blade hit: broken, whatever else it took.)
    for (tag, piece) in std::mem::take(&mut world.shattered) {
        if let Some((_, mut ride)) = Entity::try_from_bits(tag).and_then(|e| rides.get_mut(e).ok())
            && let Some(p) = ride.pieces.get_mut(piece as usize)
        {
            p.harm = p.harm.max(SHATTER);
        }
    }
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
            let mut b = Breaking { commands: &mut commands, assets: &assets, props: &mut props, looks: looks.as_deref(), effects: &mut effects, gibs: &mut gibs, sfx: &mut sfx, rng };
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
            let apart = ride.apart.unwrap_or_else(|| rng.below(WRECK_APART.1) < WRECK_APART.0);
            let mut b = Breaking { commands: &mut commands, assets: &assets, props: &mut props, looks: looks.as_deref(), effects: &mut effects, gibs: &mut gibs, sfx: &mut sfx, rng };
            ride.break_parts(&mut b, true);
            // (Most of the time the blast leaves no wreck: it's in pieces
            // there and then, flung from where it was hit.)
            if apart {
                ride.health = 0.0;
                // (Flung by its own blast, if nothing else's.)
                ride.blow.get_or_insert((at - ride.v.up() * 0.6, damage));
                fall_apart(&mut b, e, ride);
                continue;
            }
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
            let mut b = Breaking { commands: &mut commands, assets: &assets, props: &mut props, looks: looks.as_deref(), effects: &mut effects, gibs: &mut gibs, sfx: &mut sfx, rng };
            fall_apart(&mut b, e, ride);
            continue;
        }
        // Its parts, worn where it's been hit.
        if ride.wrecked.is_none() {
            let mut b = Breaking { commands: &mut commands, assets: &assets, props: &mut props, looks: looks.as_deref(), effects: &mut effects, gibs: &mut gibs, sfx: &mut sfx, rng };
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
    /// The props, and their looks (if they're made yet): a wreck's pieces
    /// are scraps among them ([`fall_apart`]).
    props: &'a mut Props,
    looks: Option<&'a crate::props::PropAssets>,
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

    /// Something off a vehicle as a scrap ([`Props::scrap`]: steel, as
    /// light as a panel is), if one may be made: `shape` at `at`, going
    /// at `vel` and turning at `spin`, lasting `life` seconds, breaking
    /// into `splinters` hurt. What it looks like is the caller's to hang
    /// on it.
    fn scrap(&mut self, shape: physics::Shape, at: (Vec3, Quat), going: (Vec3, Vec3), life: f32, splinters: Arc<Vec<Splinter>>) -> Option<Entity> {
        let looks = self.looks?;
        self.props.scrap(self.commands, looks, self.gibs, (shape, physics::Stuff::Steel, SCRAP.1), at, going, life, splinters)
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
        let assets = b.assets;
        for (n, (p, look)) in self.pieces.iter_mut().zip(looks).enumerate() {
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
                let (going, spin) = (vel + out * 1.5 + self.v.up(), b.any() * 2.0);
                // Something in the world from then on, in the way while
                // it lasts (a little out from where it hung, clear of
                // what it came off), that breaks in its turn, hurt: in
                // fragments of itself, painted as it is. Only seen, if no
                // more may lie about.
                let turned = p.turned();
                let frame = Transform::from_translation(p.pivot - turned * p.pivot).with_rotation(turned);
                let paint = &assets.paints[self.paint][(p.worn as usize).min(2)];
                let splinters = splinters_of(assets.parts[self.look].get(n).map_or(&[][..], |f| &f[..]), paint, frame, middle, Quat::IDENTITY);
                let from = pos + rot * middle + out * CLEAR;
                let scrap = (p.half.max_element() >= SCRAP.0).then_some(()).and_then(|_| b.scrap(physics::Shape::Box(p.half * 2.0), (from, rot), (going, spin), SHED, splinters));
                match scrap {
                    Some(root) => drop(b.commands.entity(p.entity).insert((ChildOf(root), offset))),
                    None => b.throw(p.entity, offset, (pos + rot * middle, rot), Debris::new(going, spin, p.half.min_element().max(0.05), SHED, false)),
                }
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
            // (From where it is on its wheel: its own middle, not the
            // wheel's.)
            let out = shapes::rim_out(self.v.kind);
            let at = pos + rot * r.middle + side * out;
            let roll = vel + side * (1.0 + b.unit()) + rot * Vec3::Z * (b.unit() - 0.5) * 3.0;
            // (As big as it is: a cap just inside its tyre, the motorcycle's
            // disc a good deal smaller than its wheel.)
            let radius = r.half.y * if self.v.kind == Kind::Motorcycle { 0.4 } else { 0.55 };
            let life = 6.0 + 2.0 * b.unit();
            b.commands.entity(r.entity).despawn();
            let look = (Mesh3d(assets.rims[self.v.kind as usize].clone()), MeshMaterial3d(assets.base.clone()));
            let turn = rim_turn(r.middle.x);
            let offset = turn.with_translation(turn.rotation * Vec3::X * -out);
            // A scrap that rolls, while it lasts (clear of the wheel it
            // came off), and breaks in its turn, hurt; only seen, if no
            // more may lie about.
            let frame = turn.with_translation(Vec3::ZERO);
            let splinters = splinters_of(&assets.rim_bits[self.v.kind as usize], &assets.base, frame, turn.rotation * Vec3::X * out, rolling());
            let shape = physics::Shape::Cylinder(radius, (r.half.x * 0.5).max(0.04));
            match b.scrap(shape, (at + side * CLEAR, rot * rolling()), (roll, side * 12.0), life, splinters) {
                Some(root) => drop(b.commands.spawn((look.0, look.1, Transform::from_rotation(rolling().inverse()) * offset, ChildOf(root)))),
                None => drop(crate::effects::tear_off(b.commands, b.gibs, look, offset, (at, rot), Debris::new(roll, side * 12.0, radius, life, false))),
            }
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
            // The tank's hatch, open while someone's on their way through it;
            // its gun running out again after a shot.
            if v.kind.tracked() {
                v.hatch = toward(v.hatch, !boardings.is_empty() as u8 as f32, dt / HATCH_TIME);
                v.recoil = (v.recoil - RECOIL.1 * dt).max(0.0);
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
                tf.set_if_neq(Transform { rotation: p.turned(), ..*tf });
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
                tf.set_if_neq(Transform { rotation: Quat::from_rotation_x(p.open), ..*tf });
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
                tf.set_if_neq(Transform { rotation: face * Quat::from_rotation_z(-*at), ..*tf });
            }
        }
        // (Each of these written only where it's not as it was: one standing
        // parked isn't taken for moved, frame after frame, with all its
        // parts' places in the world to reckon and send to be drawn again.)
        if let Ok(mut tf) = transforms.get_mut(e) {
            let (translation, rotation) = v.drawn();
            tf.set_if_neq(Transform { translation, rotation, ..*tf });
        }
        // The controls as they're worked: the steering wheel (the
        // motorcycle's bars, and what's on them) turned as it steers, the
        // pedals, levers and sticks; the motorcycle's fork and swingarm
        // with its wheels, its side stand up or down.
        for p in ride.pieces.iter().filter(|p| !p.gone) {
            if let Some((at, turn)) = v.placed(p.role, p.pivot)
                && let Ok(mut tf) = transforms.get_mut(p.entity)
            {
                tf.set_if_neq(Transform { translation: at, rotation: turn, ..*tf });
            }
        }
        let s = v.spec();
        let fronts = s.wheels.len() / 2;
        for (k, &wheel) in ride.wheels.iter().enumerate() {
            if let Ok(mut tf) = transforms.get_mut(wheel) {
                let steer = if k < fronts { -v.steer * s.steer } else { 0.0 };
                // (The motorcycle's turns with its fork, about its head.)
                let turned = match v.control(Role::Bars).filter(|_| k < fronts) {
                    Some((_, turn)) => turn,
                    None => Quat::from_rotation_y(steer),
                };
                tf.set_if_neq(Transform { translation: v.hub(k), rotation: turned * Quat::from_rotation_x(-v.rolled[k]), ..*tf });
            }
        }
        // The tank's tracks, laid afresh round its wheels as they've turned
        // or risen.
        let now = ([v.rolled[MIDDLE], v.rolled[MIDDLE + 1]], v.travel);
        if !ride.links.is_empty() && ride.laid != Some(now) {
            for (link, to) in ride.links.iter().zip(belts(v)) {
                if let Ok(mut tf) = transforms.get_mut(*link) {
                    *tf = to;
                }
            }
            ride.laid = Some(now);
        }
        for inside in &ride.insides {
            if let Ok(mut tf) = transforms.get_mut(*inside) {
                tf.set_if_neq(Transform::from_scale(Vec3::splat(if v.hatch > 0.0 { 1.0 } else { 1e-4 })));
            }
        }
        if let Some((main, tail)) = ride.rotors {
            if let Ok(mut tf) = transforms.get_mut(main) {
                tf.set_if_neq(Transform { rotation: Quat::from_rotation_y(v.spin), ..*tf });
            }
            if let Ok(mut tf) = transforms.get_mut(tail) {
                tf.set_if_neq(Transform { rotation: Quat::from_rotation_x(v.spin * TAIL), ..*tf });
            }
        }
        for (k, &blade) in ride.blades.iter().enumerate() {
            if let Ok(mut tf) = transforms.get_mut(blade) {
                tf.set_if_neq(v.blade(k));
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
/// The tank's cannon: how long it takes to load (s), and how hard a shot
/// throws the tank back (m/s). A creature at it: how long it takes over
/// that, how near and how far off it fires it at what it's after (m: nearer
/// it'd be in the blast itself, and uses the machine gun), and how widely it
/// scatters (rad). (How its shells fly, and how far they burst:
/// [`crate::explosives::CANNON`].)
const CANNON: (f32, f32) = (2.2, 0.9);
const CREW_CANNON: (f32, f32, f32, f32) = (3.6, 9.0, 70.0, 0.012);
/// How hard one of its shells hits, to one of the player's rockets.
const CREW_SHELL: f32 = 0.5;

/// The tank's cannon fired, heard at `at` (none: from inside it): a gun's
/// report, deep, on top of an explosion's.
pub(crate) fn cannon_heard(sfx: &mut Sfx, at: Option<Vec3>) {
    sfx.cue(Sound::ShotgunFire, at, 1.2, 0.42);
    sfx.cue(Sound::Explosion, at, 0.6, 1.35);
}

/// The arthropod's guns, and the tank's. While someone's in it, whatever
/// they had in hand is put away (its seat is [`player::Seat::armed`]: their
/// hands are on its sticks), to be taken up again once they're out. Its turrets swivel
/// together, as far as they turn, to aim at what's under its driver's
/// crosshair (straight ahead, with no one in it); left click, held, fires
/// them by turns, each from its muzzle at that (once they're round to it;
/// till then, where they point), a flash at it and a tracer from it. A
/// creature driving it aims them at the head of what it's after, and fires
/// them at it in bursts once they're round to it, while it's near enough
/// and in plain sight of the muzzle (glass aside): its shots fly as a
/// creature's do ([`crate::enemies::Attacks`]).
///
/// The tank's turret comes round to what its driver's looking at, all the
/// way round but no faster than it turns ([`tank::lay`]), its gun raised or
/// lowered as it does and laid over that for how far the shell drops on the
/// way; it stays as it is with no one at it. Left click fires the cannon,
/// once it's loaded, space held the machine gun beside it (right click's the
/// spawn menu's, from any seat); a creature uses the one or the other by how
/// far off what it's after is. A shell's an [`explosives::Shell`] as a
/// rocket is, its burst one of the [`crate::explosives::Blasts`]; the shot
/// throws the gun back in its mount and the tank back on its tracks.
///
/// [`explosives::Shell`]: crate::explosives::Shell
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn gunnery(
    (time, mut commands, shells): (Res<Time>, Commands, Option<Res<crate::explosives::ShellAssets>>),
    keys: Keys,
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
        if !ride.v.kind.armed() {
            continue;
        }
        let ride = &mut *ride;
        let tank = ride.v.kind.tracked();
        for (_, left, _) in &mut ride.flashes {
            *left = (*left - dt).max(0.0);
        }
        ride.reload = (ride.reload - dt).max(0.0);
        ride.loading = (ride.loading - dt).max(0.0);
        // At what's under the crosshair, from between them; a creature at
        // them, at the head of what it's after.
        let (pos, rot) = (ride.v.pos, ride.v.shown());
        let gunner = ride.driver().filter(|c| c.boarding.is_none() && !c.kneeling && ride.wrecked.is_none());
        let gunner = gunner.and_then(|c| creatures.get(c.who).ok()).filter(|(_, c)| c.brain.alive() && c.brain.hunting());
        let gunner = gunner.and_then(|(who, c)| c.brain.focus.map(|at| (who, c.brain.side, c.brain.strength(&cfg), at)));
        let mut sky = false;
        let target: Option<Vec3> = match (aiming == Some(e), gunner) {
            (true, _) => {
                let (eye, dir) = player.sight();
                let hit = world.ray(eye, eye + dir * GUNS.3);
                sky = hit.is_none();
                Some(eye + dir * hit.map_or(GUNS.3, |h| h.t * GUNS.3))
            }
            (false, Some((.., at))) => Some(at),
            (false, None) => None,
        };
        // The tank's gun, laid on that: how the shell's to go for it to come
        // down there, or straight at the sky (with nothing to come down on,
        // laid over it'd only stand up in front of what's looked at); its
        // turret turned the short way round to it.
        let mut shell = Vec3::ZERO;
        if tank {
            if let Some(t) = target {
                let hinge = pos + rot * ride.v.on(Role::Tower, TRUNNION);
                let fall = if sky { Vec3::ZERO } else { crate::effects::pulled(&world.pull, hinge, crate::explosives::CANNON.1) };
                shell = tank::over(hinge, t, fall);
                let want = tank::lay(&ride.v, shell);
                let aim = &mut ride.v.aim;
                let (turn, raise) = (LAYING.2 * dt, LAYING.3 * dt);
                *aim = Vec2::new(wrap(aim.x + wrap(want.x - aim.x).clamp(-turn, turn)), toward(aim.y, want.y, raise));
            }
        }
        let want = target.map_or(Vec2::ZERO, |t| {
            let d = rot.inverse() * (t - pos) - (TURRETS[0] + TURRETS[1]) * 0.5;
            Vec2::new((-d.x).atan2(-d.z).clamp(-TRAVERSE.0, TRAVERSE.0), d.y.atan2(d.xz().length()).clamp(TRAVERSE.1, TRAVERSE.2))
        });
        if !tank {
            let aim = &mut ride.v.aim;
            *aim = Vec2::new(toward(aim.x, want.x, SWIVEL * dt), toward(aim.y, want.y, SWIVEL * dt));
        }
        let Some(target) = target else { continue };
        // A creature at them: in bursts, once they're round to it, near
        // enough and in plain sight.
        if let Some((who, side, strength, _)) = gunner {
            let Some(crew) = ride.crew.iter_mut().find(|c| c.seat == 0) else { continue };
            crew.burst -= dt;
            if crew.burst <= -BURST.1 {
                crew.burst = BURST.0;
            }
            // (The tank's cannon, at anyone far enough off for it.)
            let (muzzle, barrel) = ride.v.muzzle(1);
            let off = target.distance(muzzle);
            if tank && off > CREW_CANNON.1 && off < CREW_CANNON.2 {
                if ride.loading > 0.0 || dt <= 0.0 || shell.angle_between(barrel) > ON_TARGET * 0.3 || !world.clear_past_glass(muzzle, target) {
                    continue;
                }
                ride.loading = CREW_CANNON.0;
                let vel = combat::scatter(shell, CREW_CANNON.3, rng) * crate::explosives::CANNON.0;
                attacks.push(who, side, crate::enemies::Attack::Shell { kind: ShellKind::Cannon, from: muzzle, vel, damage: settings.rocket_damage * CREW_SHELL * strength });
                ride.thrown_back(muzzle, barrel);
                continue;
            }
            let k = ride.gun;
            let (muzzle, barrel) = ride.v.muzzle(k);
            let at = (target - muzzle).normalize_or(barrel);
            let ready = crew.burst > 0.0 && ride.reload <= 0.0 && dt > 0.0 && at.angle_between(barrel) < ON_TARGET;
            if !ready || target.distance(muzzle) > CREW_GUNS.3 || !world.clear_past_glass(muzzle, target) {
                continue;
            }
            (ride.gun, ride.reload) = (if tank { 0 } else { 1 - k }, CREW_GUNS.0);
            let at = if tank && target.distance(muzzle) < BESIDE { barrel } else { at };
            let dir = combat::scatter(at, CREW_GUNS.2, rng);
            attacks.push(who, side, crate::enemies::Attack::Shot { from: muzzle, dir, damage: CREW_GUNS.1 * strength, weapon: Weapon::Gun });
            if let Some(flash) = ride.flashes.get_mut(k) {
                flash.1 = MUZZLE_FLASH;
            }
            ride.v.knock(muzzle, -dir * 0.02);
            continue;
        }
        if ride.wrecked.is_some() || dt <= 0.0 {
            continue;
        }
        if tank && keys.pressed(Action::Fire) && ride.loading <= 0.0 && let Some(shells) = &shells {
            use crate::explosives::{self, CANNON as SHELL};
            let (muzzle, barrel) = ride.v.muzzle(1);
            // (Its barrel through a wall: from this side of it.)
            let hinge = pos + rot * ride.v.on(Role::Tower, TRUNNION);
            let from = world.raycast_static(hinge, muzzle).map_or(muzzle, |(t, _)| hinge + barrel * (t * hinge.distance(muzzle) - 0.3).max(0.0));
            let dir = if shell.dot(barrel) > 0.9995 { shell } else { barrel };
            let owner = crate::javelin::Owner { by: Who::Player, side: Side::Ally, damage: settings.rocket_damage * SHELL.4 };
            explosives::launch(&mut commands, shells, ShellKind::Cannon, from, dir * SHELL.0, owner);
            cannon_heard(&mut sfx, None);
            effects.burst(Burst::Dust, muzzle, barrel);
            ride.loading = CANNON.0;
            ride.thrown_back(muzzle, barrel);
            combat::alert(&mut creatures, pos);
        }
        // (The tank's machine gun, on space.)
        if !keys.pressed(if tank { Action::Jump } else { Action::Fire }) || ride.reload > 0.0 {
            continue;
        }
        let k = ride.gun;
        (ride.gun, ride.reload) = (if tank { 0 } else { 1 - k }, GUNS.0);
        let (muzzle, barrel) = ride.v.muzzle(k);
        let at = (target - muzzle).normalize_or(barrel);
        let across = tank && target.distance(muzzle) < BESIDE;
        let dir = combat::scatter(if at.dot(barrel) > 0.995 && !across { at } else { barrel }, GUNS.2, rng);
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
/// And the flashes at its turrets' muzzles, and at the tank's guns', while
/// they show.
fn stride(game: Res<GameState>, mut sfx: ResMut<Sfx>, mut rides: Query<&mut Ride>, mut transforms: Query<&mut Transform>) {
    for mut ride in &mut rides {
        let ride = &mut *ride;
        if ride.flashes.is_empty() {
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
                    t.set_if_neq(tf);
                }
            }
        }
        // (A flash's turned a different way round each time it shows.)
        for (k, &(flash, left, size)) in ride.flashes.iter().enumerate() {
            if let Ok(mut t) = transforms.get_mut(flash) {
                let roll = Quat::from_rotation_z((ride.blink * 37.0 + k as f32 * 2.0) % TAU);
                let (scale, rotation) = if left > 0.0 { (Vec3::splat(size), roll) } else { (Vec3::splat(1e-4), Quat::IDENTITY) };
                t.set_if_neq(Transform { scale, rotation, ..*t });
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Models, built from boxes, tubes and balls in their own frames.

/// Each kind's model, in [`Kind::ALL`]'s order (and after them, the
/// arthropod's as it was first drawn).
const BUILDS: [fn() -> Vec<Part>; KINDS + 1] = [motorcycle, sedan, jeep, helicopter, arthropod, skateboard, tank, arthropod_drawn];

/// The wrecks' pieces being made, off to the side (they take a while: a
/// third of a second in all, which the game would otherwise spend before
/// its first frame): per kind, each piece's shape, its middle and how far
/// it reaches. There until [`wrecks`] has taken them.
#[derive(Resource)]
struct Wrecks(Arc<OnceLock<Broken>>);

/// Per kind, its wreck's shell in pieces; per model, its parts'
/// fragments; and those of what else comes off whole (as
/// [`VehicleAssets::tyres`] and the rest have them).
struct Broken {
    shells: [Pieces; KINDS],
    parts: [Vec<Fragments>; KINDS + 1],
    tyres: [[Fragments; 2]; KINDS],
    rims: [Fragments; KINDS],
    legs: [[Fragments; 2]; 2],
    tail: Fragments,
}

/// What a part that's thrown whole breaks into in its turn (as a scrap,
/// hurt): each fragment's shape (in the vehicle's frame, the part as it's
/// built), its middle and reach. None for a part of the shell, a pane, or
/// one too small to be a scrap.
type Fragments = Vec<(Shape, Vec3, Vec3)>;

/// A wreck's shell in pieces: each's shape, middle and reach, and the
/// fragments of it that it breaks into in its turn (as a scrap, hurt:
/// [`fall_apart`]), each likewise.
type Pieces = Vec<(Shape, Vec3, Vec3, Vec<(Shape, Vec3, Vec3)>)>;

fn load(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.insert_resource(assets(&mut |m| meshes.add(m), &mut |m| materials.add(m)));
    let made = Arc::new(OnceLock::new());
    let to = made.clone();
    procedural::threads::spawn(move || {
        let built: Vec<Vec<Part>> = BUILDS.iter().map(|build| build()).collect();
        let shells = std::array::from_fn(|k| {
            // (Fewer for the motorcycle and the skateboard: they're small.)
            let pieces = match Kind::ALL[k] {
                Kind::Motorcycle => 5,
                Kind::Skateboard => 3,
                _ => 10,
            };
            wreck_pieces(&built[k], pieces)
        });
        // (A wheel in three, the little things in two.)
        let inner = srgb(40, 37, 35);
        let wheels = Kind::ALL.map(|kind| [false, true].map(|back| wheel(kind, back)));
        let broken = Broken {
            shells,
            parts: std::array::from_fn(|k| part_fragments(&built[k])),
            tyres: std::array::from_fn(|k| std::array::from_fn(|back| wheels[k][back].0.shatter(3, 19 * k as u64 + back as u64 + 3, inner))),
            rims: std::array::from_fn(|k| if wheels[k][0].1.is_empty() { Vec::new() } else { wheels[k][0].1.shatter(2, 23 * k as u64 + 5, inner) }),
            legs: [&PLAIN, &DRAWN].map(|livery| arthropod_legs(livery).map(|leg| leg.shatter(2, 29, inner))),
            tail: rotors().2.shatter(3, 31, inner),
        };
        let _ = to.set(broken);
    });
    commands.insert_resource(Wrecks(made));
}

/// The wrecks' pieces, once they're made: meshes, the vehicles' from then
/// on. Waited for if there's a vehicle hurt already, or about to be (so
/// none falls apart without them, however soon).
fn wrecks(
    mut commands: Commands,
    made: Res<Wrecks>,
    mut assets: ResMut<VehicleAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    (props, combat): (Res<Props>, Res<Combat>),
    rides: Query<&Ride>,
) {
    let soon = !props.dents.is_empty() || combat.covered > 0.0 || rides.iter().any(|r| r.health < 1.0 || r.wrecked.is_some());
    let Some(Broken { shells: pieces, parts, tyres, rims, legs, tail }) = (if soon { Some(made.0.wait()) } else { made.0.get() }) else { return };
    let mut made = |(shape, c, h): &(Shape, Vec3, Vec3)| (meshes.add(shape.clone().mesh()), *c, *h);
    assets.wreck = std::array::from_fn(|k| {
        pieces[k].iter().map(|(shape, c, h, small)| (made(&(shape.clone(), *c, *h)), small.iter().map(&mut made).collect())).collect()
    });
    assets.parts = std::array::from_fn(|k| parts[k].iter().map(|small| small.iter().map(&mut made).collect()).collect());
    assets.tyres = std::array::from_fn(|k| std::array::from_fn(|back| tyres[k][back].iter().map(&mut made).collect()));
    assets.rim_bits = std::array::from_fn(|k| rims[k].iter().map(&mut made).collect());
    assets.leg_bits = std::array::from_fn(|look| std::array::from_fn(|part| legs[look][part].iter().map(&mut made).collect()));
    assets.tail_bits = tail.iter().map(&mut made).collect();
    commands.remove_resource::<Wrecks>();
}

/// The models, made into meshes by `mesh`, and their materials by
/// `material` (their wrecks' pieces come after: [`Wrecks`]).
fn assets(mesh: &mut impl FnMut(Mesh) -> Handle<Mesh>, material: &mut impl FnMut(StandardMaterial) -> Handle<StandardMaterial>) -> VehicleAssets {
    // (Each model built on a thread of its own: together they'd take a
    // tenth of a second of the game's start, most of it the arthropod's.)
    let built: Vec<Vec<Part>> = procedural::threads::scope(|s| {
        let builds: Vec<_> = BUILDS.iter().map(|&build| s.spawn(build)).collect();
        builds.into_iter().map(|b| b.join().expect("a vehicle's model")).collect()
    });
    let looks: Vec<Vec<Look>> = built.into_iter().map(|parts| {
        let look = |part: Part| {
            let bounds = part.layers.iter().filter_map(|l| l.bounds()).map(|(c, h)| (c - h, c + h));
            let (lo, hi) = bounds.fold((Vec3::MAX, Vec3::MIN), |(lo, hi), (a, b)| (lo.min(a), hi.max(b)));
            let middle = (lo + hi) * 0.5;
            let glass = on_glass(&part.layers[GLASS]);
            let hinge = hinge(part.role, middle - part.pivot);
            let opaque = [BODY, PAINT, LAMPS].iter().flat_map(|k| part.layers[*k].triangles()).collect();
            let solid = [Arc::new(opaque), Arc::new(part.layers[GLASS].triangles())];
            let meshes = part.layers.map(|l| (!l.is_empty()).then(|| mesh(l.moved(-part.pivot).mesh())));
            Look { role: part.role, pivot: part.pivot, meshes, middle, half: (hi - lo) * 0.5, hinge, glass, solid }
        };
        parts.into_iter().map(look).collect::<Vec<Look>>()
    }).collect();
    let wheels = Kind::ALL.map(|kind| [false, true].map(|back| wheel(kind, back)));
    let (rotor, blade, tail) = rotors();
    let legs = [&PLAIN, &DRAWN].map(arthropod_legs);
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
        looks,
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
        wreck: default(),
        parts: default(),
        tyres: default(),
        rim_bits: default(),
        leg_bits: default(),
        tail_bits: default(),
        legs: legs.map(|pair| pair.map(|l| mesh(l.mesh()))),
        flash: mesh(muzzle_flash().mesh()),
        link: mesh(track_link().mesh()),
        hatchway: hatchway().map(|s| mesh(s.mesh())),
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

/// A piece of a wreck's shell: its mesh (in the vehicle's frame), its
/// middle and how far it reaches.
type WreckPiece = (Handle<Mesh>, Vec3, Vec3);

/// A vehicle's shell (its body, paintwork and lamps, as its build makes
/// them: the parts that come off are thrown whole) broken into so many
/// `pieces`, as its wreck falls apart: each closed over where it broke,
/// with its middle and how far it reaches.
fn wreck_pieces(parts: &[Part], pieces: usize) -> Pieces {
    let mut shell = Shape::default();
    for part in parts.iter().filter(|p| matches!(p.role, Role::Shell(_))) {
        for k in [BODY, PAINT, LAMPS] {
            shell.append(part.layers[k].clone());
        }
    }
    let inner = srgb(40, 37, 35);
    let broken = shell.shatter(pieces, 7 * pieces as u64, inner);
    // (Each piece's own fragments: two, or three of a big one.)
    broken
        .into_iter()
        .enumerate()
        .map(|(k, (piece, middle, half))| {
            let n = if half.max_element() > 0.5 { 3 } else { 2 };
            let small = piece.shatter(n, 131 * k as u64 + 17, inner);
            (piece, middle, half, small)
        })
        .collect()
}

/// The fragments each of a model's `parts` breaks into, come off a wreck
/// whole and then hurt ([`Fragments`]): two of it, or three of a big one,
/// each closed over where it broke (its glass isn't among them: that's
/// gone by then, or goes).
fn part_fragments(parts: &[Part]) -> Vec<Fragments> {
    let inner = srgb(40, 37, 35);
    parts
        .iter()
        .enumerate()
        .map(|(k, part)| {
            let mut whole = Shape::default();
            for layer in [BODY, PAINT, LAMPS] {
                whole.append(part.layers[layer].clone());
            }
            let big = whole.bounds().map_or(0.0, |(_, half)| half.max_element());
            if matches!(part.role, Role::Shell(_) | Role::Pane) || big < SCRAP.0 {
                return Vec::new();
            }
            whole.shatter(if big > 0.5 { 3 } else { 2 }, 53 * k as u64 + 11, inner)
        })
        .collect()
}

/// What a scrap breaks into, of `made` (fragments' meshes, each with its
/// middle and reach in the mesh's own frame, which is placed `frame` in
/// the vehicle's), looking as `material` has them: the scrap's middle at
/// `centre` in the vehicle's frame, the scrap itself turned `turn` from
/// the vehicle.
fn splinters_of(made: &[WreckPiece], material: &Handle<StandardMaterial>, frame: Transform, centre: Vec3, turn: Quat) -> Arc<Vec<Splinter>> {
    let back = turn.inverse();
    let made = made.iter().map(|(mesh, at, half)| Splinter {
        mesh: mesh.clone(),
        material: material.clone(),
        middle: back * (frame.transform_point(*at) - centre),
        half: *half,
        placed: Transform::from_translation(-(back * (frame.rotation * *at))).with_rotation(back * frame.rotation),
    });
    Arc::new(made.collect())
}

/// How a scrap that rolls (a wheel, a rim: a cylinder about its own y) is
/// turned from the vehicle it's off, whose wheels turn about its x.
fn rolling() -> Quat {
    Quat::from_rotation_z(FRAC_PI_2)
}

/// A part smaller than this (its half size, m) is one of the lights on a
/// dashboard: black while it isn't lit, and not thrown as a wreck falls
/// apart.
const SPECK: f32 = 0.03;

/// What a wreck throws as it falls apart: a piece of its shell (its mesh
/// and material), or something of it whole (its entity, placed so from its
/// middle); and the fragments it breaks into, hurt (none: it doesn't).
enum Thrown {
    Piece(Handle<Mesh>, Handle<StandardMaterial>, Arc<Vec<Splinter>>),
    Whole(Entity, Transform, Arc<Vec<Splinter>>),
}

/// What a wreck throws that's at least this big (m, half its longest side)
/// is a scrap, as a broken prop's pieces are ([`Props::scrap`]): it lands
/// and lies about, in the way, to be knocked about or picked up, for as
/// long as it lasts; the rest (and all of it, with as many scraps about as
/// may be) are pieces only seen. And how heavy a scrap is, for a block of
/// steel its size: panels, hollow.
const SCRAP: (f32, f32) = (0.12, 0.06);
/// A part that comes off a vehicle still going (a door, a lid, a rim) is
/// a scrap from this far out from where it was (m), clear of what it came
/// off; a door or a lid lasts this long (s).
const CLEAR: f32 = 0.12;
const SHED: f32 = 8.0;

/// A wreck falls apart: its shell in pieces, what's still on it (doors,
/// lids, wheels, rotors) whole, each flung out (gently if it just fell
/// apart, from where it was hit if it was hit), with a puff of soot (from
/// a burnt one) and a crash; and it's gone. The pieces of any size are
/// scraps ([`SCRAP`]): things in the world as a broken prop's are, not
/// only seen, and break into fragments of their own when they're hurt (but
/// for its wheels, rotors and legs, which don't break).
fn fall_apart(b: &mut Breaking, e: Entity, ride: &Ride) {
    let v = &ride.v;
    let (pos, rot, k) = (v.pos, v.shown(), v.kind as usize);
    let s = v.spec();
    let middle = pos + rot * s.com;
    // (A burnt wreck's charred; the skateboard's just broken.)
    let charred = if v.kind.burns() { &b.assets.charred } else { &b.assets.base };
    let assets = b.assets;
    // (Each with whether it rolls: a wheel does.)
    let mut thrown: Vec<(Thrown, Vec3, Vec3, bool)> = b.assets.wreck[k]
        .iter()
        .map(|((mesh, c, h), small)| {
            let splinters = small.iter().map(|(mesh, at, half)| Splinter {
                mesh: mesh.clone(),
                material: charred.clone(),
                middle: *at - *c,
                half: *half,
                placed: Transform::from_translation(-*at),
            });
            (Thrown::Piece(mesh.clone(), charred.clone(), Arc::new(splinters.collect())), *c, *h, false)
        })
        .collect();
    // (Its own body out of the simulation now, not at the next step: the
    // scraps are made where it is.)
    if let Some(body) = v.body {
        b.props.physics.remove(body);
    }
    let wheel = Vec3::new(s.wheel.1 * 0.5, s.wheel.0, s.wheel.0);
    let none = Arc::new(Vec::new());
    // (A wheel rolls, and breaks as its tyre does: its rim, if it's still
    // on, goes with it.)
    let fronts = s.wheels.len() / 2;
    let on_side = Transform::from_rotation(rolling().inverse());
    thrown.extend(ride.wheels.iter().zip(s.wheels).enumerate().map(|(n, (&w, &(x, z)))| {
        let centre = Vec3::new(x, s.wheel.0, z);
        let splinters = splinters_of(&assets.tyres[k][(n >= fronts) as usize], &assets.base, Transform::from_translation(centre), centre, rolling());
        (Thrown::Whole(w, on_side, splinters), centre, wheel, true)
    }));
    if let Some((main, tail)) = ride.rotors {
        thrown.push((Thrown::Whole(main, Transform::IDENTITY, none.clone()), HUB, Vec3::new(1.0, 0.05, 1.0), false));
        let splinters = splinters_of(&assets.tail_bits, &assets.base, Transform::from_translation(TAIL_HUB), TAIL_HUB, Quat::IDENTITY);
        thrown.push((Thrown::Whole(tail, Transform::IDENTITY, splinters), TAIL_HUB, Vec3::new(0.05, 0.6, 0.6), false));
    }
    // (The arthropod's legs, each thigh and shin whole.)
    for (k, leg) in ride.legs.iter().enumerate() {
        let (upper, lower) = leg_pose(k, rot.inverse() * (v.feet[k].at - pos));
        for (j, (part, at, long)) in [(leg.thigh, upper, THIGH), (leg.shin, lower, SHIN)].into_iter().enumerate() {
            let centre = at.transform_point(Vec3::Z * long * 0.5);
            let offset = Transform::from_translation(at.translation - centre).with_rotation(at.rotation);
            let splinters = splinters_of(&assets.leg_bits[(ride.look == DRAWN_LOOKS) as usize][j], &assets.base, at, centre, Quat::IDENTITY);
            thrown.push((Thrown::Whole(part, offset, splinters), centre, Vec3::new(0.07, 0.07, long * 0.5), false));
        }
    }
    // (The tank's lid thrown off it, its inside's seen after all.)
    for &inside in &ride.insides {
        b.commands.entity(inside).insert(Transform::IDENTITY);
    }
    // (The doors and lids before what's inside.)
    // (Not the smallest of them, the lights on the dashboard: too small to see go.)
    let mut whole: Vec<(usize, &Piece)> =
        ride.pieces.iter().enumerate().filter(|(_, p)| !p.gone && !matches!(p.role, Role::Shell(_) | Role::Pane) && p.half.max_element() > SPECK).collect();
    whole.sort_by_key(|(_, p)| p.hinge.is_none());
    let fragments = &b.assets.parts[ride.look];
    for (n, p) in whole {
        // (Where it is as it's worked, the tank's turret as far round as it
        // is; its fragments, made as it's built, turned as it is, each from
        // its own middle.)
        let (hung, turned) = v.placed(p.role, p.pivot).unwrap_or((p.pivot, p.turned()));
        let moved = |at: Vec3| hung + turned * (at - p.pivot);
        let centre = moved(p.middle);
        let splinters = fragments.get(n).into_iter().flatten().map(|(mesh, at, half)| Splinter {
            mesh: mesh.clone(),
            material: charred.clone(),
            middle: moved(*at) - centre,
            half: *half,
            placed: Transform::from_translation(-(turned * *at)).with_rotation(turned),
        });
        let offset = Transform::from_translation(hung - centre).with_rotation(turned);
        thrown.push((Thrown::Whole(p.entity, offset, Arc::new(splinters.collect())), centre, p.half, false));
    }
    let n = b.gibs.budget(thrown.len());
    let mut seed = e.to_bits().wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut rand = || {
        seed ^= seed >> 29;
        seed = seed.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        (seed >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
    };
    let up = v.up();
    for (what, centre, half, rolls) in thrown.into_iter().take(n) {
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
        let life = 8.0 + 4.0 * rand().abs();
        // A scrap, if it's big enough and one may be made: a box about as
        // big as it is (a piece of the shell, a little inside its corners).
        let (shape, splinters) = match &what {
            Thrown::Piece(_, _, splinters) => (physics::Shape::Box(half * 1.6), splinters.clone()),
            Thrown::Whole(_, _, splinters) if rolls => (physics::Shape::Cylinder(half.y, half.x * 2.0), splinters.clone()),
            Thrown::Whole(_, _, splinters) => (physics::Shape::Box(half * 2.0), splinters.clone()),
        };
        let turned = if rolls { rot * rolling() } else { rot };
        let scrap = (half.max_element() >= SCRAP.0).then_some(()).and_then(|_| b.scrap(shape, (at, turned), (vel, spin * 0.5), life, splinters));
        match (what, scrap) {
            (Thrown::Piece(mesh, material, _), Some(root)) => {
                b.commands.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::from_translation(-centre), ChildOf(root)));
            }
            (Thrown::Whole(part, offset, _), Some(root)) => {
                b.commands.entity(part).insert((ChildOf(root), offset));
            }
            (Thrown::Piece(mesh, material, _), None) => {
                let debris = Debris::new(vel, spin, radius, life, false);
                crate::effects::tear_off(b.commands, b.gibs, (Mesh3d(mesh), MeshMaterial3d(material)), Transform::from_translation(-centre), (at, rot), debris);
            }
            // (Only seen, it's upright as it was on the vehicle.)
            (Thrown::Whole(part, offset, _), None) => b.throw(part, if rolls { Transform::IDENTITY } else { offset }, (at, rot), Debris::new(vel, spin, radius, life, false)),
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

#[cfg(test)]
mod tests;
