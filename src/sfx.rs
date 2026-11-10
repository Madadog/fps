//! Sounds. Anything that wants one heard asks for it ([`Sfx::play`] at the
//! listener, [`Sfx::at`] somewhere in the world), and they're all started
//! together at the end of the frame. The files are in `assets/sfx`, one for
//! each [`Sound`]. (Creatures' cries are their own: see
//! [`crate::enemies::CreatureAssets`].)
//!
//! A few sounds go on and on, louder and higher as what makes them does: the
//! engine of whatever's being driven (by its revs), its tyres sliding, the
//! helicopter's rotor, the surfboard's hum and the gravity gun's. Those play
//! all the time, silent (and paused) while there's nothing to hear.

use bevy::audio::{AudioSink, AudioSinkPlayback, Volume};
use bevy::prelude::*;

use crate::combat::WeaponSet;
use crate::gravity::Grip;
use crate::player::{MoveMode, Player};
use crate::vehicles::{Driving, Kind};
use crate::{GameState, PlayerSettings};

macro_rules! sounds {
    ($($name:ident = $file:literal @ $volume:literal,)*) => {
        /// A sound, by what makes it.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Sound {
            $($name,)*
        }

        impl Sound {
            pub const ALL: &'static [Sound] = &[$(Sound::$name,)*];

            /// Its file in `assets/sfx`, without the `.ogg`.
            pub fn file(self) -> &'static str {
                match self {
                    $(Sound::$name => $file,)*
                }
            }

            /// How loud it's played, unless asked for otherwise.
            pub fn volume(self) -> f32 {
                match self {
                    $(Sound::$name => $volume,)*
                }
            }
        }
    };
}

sounds! {
    // Weapons.
    GunFire = "gun_fire" @ 0.6,
    ShotgunFire = "shotgun_fire" @ 0.8,
    SmgFire = "smg_fire" @ 0.5,
    RailFire = "rail_fire" @ 0.8,
    RocketFire = "rocket_fire" @ 0.75,
    GrenadeFire = "grenade_fire" @ 0.7,
    GrenadeBounce = "grenade_bounce" @ 0.5,
    Explosion = "explosion" @ 1.0,
    DryFire = "dry_fire" @ 0.5,
    Switch = "weapon_switch" @ 0.35,
    JavelinThrow = "javelin_throw" @ 0.55,
    JavelinStick = "javelin_stick" @ 0.6,
    EnergyThrow = "energy_throw" @ 0.45,
    EnergyHit = "energy_hit" @ 0.5,
    EnergyRecall = "energy_recall" @ 0.5,
    GravityGrab = "gravity_grab" @ 0.55,
    GravityDrop = "gravity_drop" @ 0.45,
    GravityPunt = "gravity_punt" @ 0.75,
    GravityFreeze = "gravity_freeze" @ 0.5,
    Ricochet = "ricochet" @ 0.3,
    // Creatures (their cries apart).
    Punch = "punch" @ 0.6,
    Stomp = "stomp" @ 0.8,
    Fuse = "bomber_fuse" @ 0.7,
    Spit = "spitter_spit" @ 0.7,
    Splat = "glob_splat" @ 0.6,
    Leap = "hopper_leap" @ 0.6,
    Scrape = "statue_scrape" @ 0.7,
    Shell = "turtle_hide" @ 0.5,
    Flap = "pigeon_flap" @ 0.5,
    Coo = "pigeon_coo" @ 0.35,
    Baa = "sheep_baa" @ 0.5,
    // The player.
    Hurt = "player_hurt" @ 0.8,
    Death = "player_death" @ 0.8,
    Jump = "jump" @ 0.3,
    Land = "land" @ 0.5,
    Step = "step" @ 0.22,
    Dash = "dash" @ 0.5,
    Splash = "splash" @ 0.6,
    PickupAmmo = "pickup_ammo" @ 0.5,
    PickupHealth = "pickup_health" @ 0.5,
    Win = "win" @ 0.6,
    // Things.
    Thud = "crate_thud" @ 0.6,
    Crash = "crash" @ 0.8,
    GearChange = "gear_change" @ 0.35,
    Door = "door" @ 0.5,
    // Going on and on.
    Engine = "engine" @ 0.5,
    Skid = "skid" @ 0.4,
    Rotor = "rotor" @ 0.7,
    BoardHum = "board_hum" @ 0.3,
    GravityHum = "gravity_hum" @ 0.3,
}

/// A sound asked for: where (none: at the listener), how loud and how fast
/// (so how high).
struct Cue {
    sound: Sound,
    at: Option<Vec3>,
    volume: f32,
    speed: f32,
}

/// The sounds asked for this frame.
#[derive(Resource, Default)]
pub struct Sfx {
    cues: Vec<Cue>,
}

impl Sfx {
    /// Heard wherever the listener is.
    pub fn play(&mut self, sound: Sound) {
        self.cue(sound, None, 1.0, 1.0);
    }

    /// Heard from `pos`.
    pub fn at(&mut self, sound: Sound, pos: Vec3) {
        self.cue(sound, Some(pos), 1.0, 1.0);
    }

    /// At `at` (none: at the listener), `volume` times as loud as it is by
    /// itself, `speed` times as fast.
    pub fn cue(&mut self, sound: Sound, at: Option<Vec3>, volume: f32, speed: f32) {
        // Not twice at once from one place (two pellets, two blasts): louder
        // rather than doubled.
        if let Some(c) = self.cues.iter_mut().find(|c| c.sound == sound && c.at.zip(at).is_none_or(|(a, b)| a.distance(b) < 2.0)) {
            c.volume = c.volume.max(volume);
            return;
        }
        self.cues.push(Cue { sound, at, volume, speed });
    }

    #[cfg(test)]
    pub fn asked(&self, sound: Sound) -> bool {
        self.cues.iter().any(|c| c.sound == sound)
    }
}

#[derive(Resource)]
struct SfxAssets(Vec<Handle<AudioSource>>);

/// One of the sounds that go on and on.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Loop {
    Engine,
    Skid,
    Rotor,
    Board,
    Gravity,
}

/// Footsteps: how far the player has walked since the last one.
#[derive(Resource, Default)]
struct Steps {
    walked: f32,
    left: bool,
    /// Last frame: in the air, in the water, dashing, in what gear.
    air: bool,
    wet: bool,
    dashing: bool,
    gear: i8,
    seated: bool,
}

pub struct SfxPlugin;

impl Plugin for SfxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Sfx>()
            .init_resource::<Steps>()
            .add_systems(Startup, load)
            .add_systems(Update, ((footsteps, loops), start).chain().after(WeaponSet).after(crate::cubes::PhysicsSet));
    }
}

fn load(mut commands: Commands, server: Res<AssetServer>) {
    let handles: Vec<Handle<AudioSource>> = Sound::ALL.iter().map(|s| server.load(format!("sfx/{}.ogg", s.file()))).collect();
    for (kind, sound) in [
        (Loop::Engine, Sound::Engine),
        (Loop::Skid, Sound::Skid),
        (Loop::Rotor, Sound::Rotor),
        (Loop::Board, Sound::BoardHum),
        (Loop::Gravity, Sound::GravityHum),
    ] {
        let settings = PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)).paused();
        commands.spawn((kind, AudioPlayer::new(handles[sound as usize].clone()), settings));
    }
    commands.insert_resource(SfxAssets(handles));
}

/// Start the sounds asked for this frame.
fn start(mut commands: Commands, mut sfx: ResMut<Sfx>, assets: Option<Res<SfxAssets>>) {
    let Some(assets) = assets else { return };
    for cue in sfx.cues.drain(..) {
        let volume = Volume::Linear((cue.sound.volume() * cue.volume).clamp(0.0, 2.0));
        let settings = PlaybackSettings::DESPAWN.with_volume(volume).with_speed(cue.speed.clamp(0.25, 4.0));
        let player = AudioPlayer::new(assets.0[cue.sound as usize].clone());
        match cue.at {
            Some(pos) => commands.spawn((player, settings.with_spatial(true), Transform::from_translation(pos))),
            None => commands.spawn((player, settings)),
        };
    }
}

/// The player's own noises, from how they move: footsteps (quicker running),
/// jumping and landing (harder from higher), dashing, splashing into water;
/// and in a vehicle, its door and its gears.
fn footsteps(
    time: Res<Time>,
    game: Res<GameState>,
    player: Res<Player>,
    driving: Res<Driving>,
    mut steps: ResMut<Steps>,
    mut sfx: ResMut<Sfx>,
) {
    if !game.playing() {
        return;
    }
    let p = &*player;
    let seated = p.seat.is_some();
    if seated != steps.seated {
        steps.seated = seated;
        sfx.play(Sound::Door);
    }
    if seated {
        if driving.gear != steps.gear && driving.gear != 0 {
            sfx.cue(Sound::GearChange, None, 1.0, if driving.gear > steps.gear { 1.0 } else { 0.85 });
        }
        steps.gear = driving.gear;
        (steps.air, steps.walked) = (false, 0.0);
        return;
    }
    steps.gear = 1;
    let walking = p.mode == MoveMode::Walk;
    let held = p.grounded || p.hover.is_some();
    let air = walking && !held && !p.swimming && p.sling.is_none();
    if walking && p.landed > 3.0 {
        sfx.cue(Sound::Land, None, (p.landed / 14.0).clamp(0.3, 1.5), 1.0);
    } else if air && !steps.air && p.vel.y > 3.0 {
        sfx.play(Sound::Jump);
    }
    steps.air = air;
    if p.swimming != steps.wet {
        steps.wet = p.swimming;
        sfx.cue(Sound::Splash, None, if p.swimming { (p.vel.length() / 8.0).clamp(0.4, 1.3) } else { 0.4 }, 1.0);
    }
    let dashing = p.dash > 0.0;
    if dashing && !steps.dashing {
        sfx.play(Sound::Dash);
    }
    steps.dashing = dashing;
    // A step every stride's half, on foot on the ground.
    let speed = Vec2::new(p.vel.x, p.vel.z).length();
    if walking && p.grounded && !p.riding && speed > 0.8 {
        steps.walked += speed * time.delta_secs();
        let stride = 0.75 + 0.09 * speed.min(10.0);
        if steps.walked > stride {
            steps.walked = 0.0;
            steps.left = !steps.left;
            sfx.cue(Sound::Step, None, (0.5 + speed / 10.0).min(1.3), if steps.left { 1.0 } else { 1.12 });
        }
    } else if !p.grounded {
        // The first step after landing comes at once.
        steps.walked = 0.6;
    }
}

/// The sounds that go on and on: how loud and how high each is now.
#[allow(clippy::too_many_arguments)]
fn loops(
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    player: Res<Player>,
    driving: Res<Driving>,
    grip: Res<Grip>,
    mut sinks: Query<(&Loop, &mut AudioSink)>,
) {
    let playing = game.playing();
    for (kind, mut sink) in &mut sinks {
        let wheels = driving.kind.filter(|k| *k != Kind::Helicopter);
        // (How loud, how fast.)
        let (volume, speed) = match kind {
            Loop::Engine => match wheels {
                // Higher on the motorcycle; louder pulling.
                Some(kind) => {
                    let pitch = if kind == Kind::Motorcycle { 1.5 } else if kind == Kind::Jeep { 0.85 } else { 1.0 };
                    (0.35 + 0.65 * driving.rev, (0.45 + 1.5 * driving.rev) * pitch)
                }
                None => (0.0, 1.0),
            },
            Loop::Skid => match wheels {
                Some(_) => (((driving.slide - 2.5) / 6.0).clamp(0.0, 1.0), 0.9 + 0.02 * driving.slide.min(15.0)),
                None => (0.0, 1.0),
            },
            Loop::Rotor => match driving.kind {
                Some(Kind::Helicopter) => (driving.rotor.min(1.0), 0.4 + 0.6 * driving.rotor),
                _ => (0.0, 1.0),
            },
            Loop::Board => {
                let on = player.riding && player.hover.is_some() && player.seat.is_none();
                let speed = Vec2::new(player.vel.x, player.vel.z).length();
                (if on { 0.5 + 0.5 * (speed / settings.board_speed.max(1.0)).min(1.5) } else { 0.0 }, 0.8 + 0.035 * speed.min(25.0))
            }
            Loop::Gravity => (if grip.holding() { 1.0 } else { 0.0 }, 1.0 + 0.3 * grip.strain()),
        };
        let volume = if playing { volume } else { 0.0 };
        if volume <= 0.001 {
            if !sink.is_paused() {
                sink.pause();
            }
            continue;
        }
        let sound = match kind {
            Loop::Engine => Sound::Engine,
            Loop::Skid => Sound::Skid,
            Loop::Rotor => Sound::Rotor,
            Loop::Board => Sound::BoardHum,
            Loop::Gravity => Sound::GravityHum,
        };
        sink.set_volume(Volume::Linear(volume * sound.volume()));
        sink.set_speed(speed.clamp(0.3, 3.0));
        if sink.is_paused() {
            sink.play();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_has_its_file() {
        // No two share one; each is there to be loaded.
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/sfx");
        let mut seen = std::collections::HashSet::new();
        for (k, sound) in Sound::ALL.iter().enumerate() {
            assert_eq!(*sound as usize, k);
            assert!(seen.insert(sound.file()), "{} twice", sound.file());
            assert!(dir.join(format!("{}.ogg", sound.file())).is_file(), "no assets/sfx/{}.ogg", sound.file());
            assert!((0.05..=1.0).contains(&sound.volume()));
        }
    }

    #[test]
    fn one_sound_in_one_place_is_asked_for_once() {
        let mut sfx = Sfx::default();
        let at = Vec3::new(3.0, 1.0, 0.0);
        sfx.at(Sound::Explosion, at);
        sfx.cue(Sound::Explosion, Some(at + Vec3::X), 1.4, 1.0);
        sfx.at(Sound::Explosion, at + Vec3::X * 30.0);
        sfx.play(Sound::GunFire);
        sfx.play(Sound::GunFire);
        assert_eq!(sfx.cues.len(), 3);
        assert!((sfx.cues[0].volume - 1.4).abs() < 1e-6 && sfx.asked(Sound::GunFire) && !sfx.asked(Sound::Win));
    }
}
