//! Sounds. Anything that wants one heard asks for it ([`Sfx::play`] at the
//! listener, [`Sfx::at`] somewhere in the world, [`Sfx::cry`] for a
//! creature crying out), and they're all started together at the end of the
//! frame. The files are in `assets/sfx`, one for each [`Sound`] and two for
//! each [`Species`] (spotting someone, hurt).
//!
//! Each file is decoded once, as it loads ([`Pcm`]), rather than every time
//! it plays: one channel at the rate the speakers mostly run at, so playing
//! one is just reading it out. Sounds too far off to hear aren't started, and
//! no more than a few of one sound (and [`VOICES`] in all) play at once: the
//! oldest gives way.
//!
//! A few sounds go on and on, louder and higher as what makes them does: the
//! engine of whatever's being driven (each kind's its own, by its revs), its
//! tyres sliding, the
//! helicopter's rotor, the surfboard's hum and the gravity gun's, the
//! skateboard's wheels rolling (and scraping, slid sideways or braked with a
//! foot). Those play all the time, silent (and paused) while there's nothing
//! to hear. The vehicles creatures drive are heard from where they are
//! ([`engines`]), while they're in earshot.
//!
//! Those, and the few one-off sounds that are heard over and over from one
//! place (a machine gun's shots: [`Sound::struck_up`]), are steered as they
//! play ([`Control`]): how loud and how high they are is come round to
//! smoothly by what plays them, sample by sample, not stepped once a
//! frame; and such a one-off sound asked for again where it's still
//! playing is that one struck up again from its start, not another on top.
//!
//! Most of the files are made by `tools/sfx.py`.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext};
use bevy::audio::{
    AddAudioSource, AudioSink, AudioSinkPlayback, ChannelCount, Decodable, Sample, SampleRate, Source, Volume,
};
use bevy::prelude::*;

use crate::combat::WeaponSet;
use crate::enemies::Species;
use crate::gravity::Grip;
use crate::player::{MoveMode, Player};
use crate::vehicles::{Driving, Kind, Ride, Vehicle};
use crate::physics::Stuff;
use crate::{GameState, PlayerSettings};

/// How much the mixer shrinks the world: sounds are as loud as they are
/// within 1 / this (about 8 m) and fade with the square of distance beyond,
/// to a tenth by 26 m.
pub const SPATIAL_SCALE: f32 = 0.12;

/// Quieter than this (of full) and a sound isn't worth starting: about
/// 50 dB down, which a loud sound reaches at about 150 m.
const QUIET: f32 = 0.003;

/// How many one-off sounds play at once at most, and how many of any one.
const VOICES: usize = 32;
const PER_SOUND: usize = 6;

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
    Reload = "reload" @ 0.6,
    ShellIn = "shell_in" @ 0.55,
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
    Headshot = "headshot" @ 0.45,
    SwordSwing = "sword_swing" @ 0.5,
    SwordHit = "sword_hit" @ 0.55,
    SwordClang = "sword_clang" @ 0.5,
    HammerHit = "hammer_hit" @ 0.7,
    BowDraw = "bow_draw" @ 0.4,
    BowLoose = "bow_loose" @ 0.6,
    // The tools.
    GrappleFire = "grapple_fire" @ 0.5,
    GrappleHook = "grapple_hook" @ 0.55,
    Blink = "blink" @ 0.5,
    GliderOpen = "glider_open" @ 0.5,
    Flashlight = "flashlight" @ 0.4,
    // Creatures (their cries apart).
    Punch = "punch" @ 0.6,
    WindUp = "wind_up" @ 0.45,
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
    // Things: knocked, each as what it's made of sounds, and broken.
    Thud = "crate_thud" @ 0.6,
    ThudWood = "thud_wood" @ 0.6,
    ThudStone = "thud_stone" @ 0.65,
    ThudSteel = "thud_steel" @ 0.6,
    ThudRubber = "thud_rubber" @ 0.55,
    ThudIce = "thud_ice" @ 0.5,
    ThudFoam = "thud_foam" @ 0.5,
    CrateBreak = "crate_break" @ 0.7,
    WoodBreak = "wood_break" @ 0.7,
    IceBreak = "ice_break" @ 0.7,
    FoamBreak = "foam_break" @ 0.6,
    GlassBreak = "glass_break" @ 0.6,
    Crash = "crash" @ 0.8,
    Wreck = "wreck" @ 0.9,
    GearChange = "gear_change" @ 0.35,
    Door = "door" @ 0.5,
    Horn = "horn" @ 0.7,
    Indicator = "indicator" @ 0.3,
    // The skateboard.
    BoardPop = "board_pop" @ 0.6,
    BoardLand = "board_land" @ 0.6,
    BoardPush = "board_push" @ 0.4,
    // Going on and on.
    EngineSedan = "engine_sedan" @ 0.5,
    EngineJeep = "engine_jeep" @ 0.55,
    EngineMotorcycle = "engine_motorcycle" @ 0.5,
    EngineArthropod = "engine_arthropod" @ 0.4,
    Skid = "skid" @ 0.4,
    Rotor = "rotor" @ 0.7,
    BoardHum = "board_hum" @ 0.3,
    GravityHum = "gravity_hum" @ 0.3,
    Wind = "wind" @ 0.5,
    BoardRoll = "board_roll" @ 0.3,
    BoardScrape = "board_scrape" @ 0.4,
}

impl Sound {
    /// Whether, asked for again from where it's still playing, it's struck
    /// up again from its start (the one source, its last playing cut short)
    /// rather than played afresh over itself: what's heard over and over
    /// from one place, faster than it dies away (a machine gun's shots).
    pub fn struck_up(self) -> bool {
        matches!(self, Sound::SmgFire | Sound::GunFire | Sound::DryFire | Sound::Indicator)
    }

    /// Something made of `stuff` knocked.
    pub fn thud(stuff: Stuff) -> Sound {
        match stuff {
            Stuff::Crate => Sound::Thud,
            Stuff::Wood => Sound::ThudWood,
            Stuff::Stone => Sound::ThudStone,
            Stuff::Steel => Sound::ThudSteel,
            Stuff::Rubber => Sound::ThudRubber,
            Stuff::Ice => Sound::ThudIce,
            Stuff::Foam => Sound::ThudFoam,
        }
    }

    /// Something made of `stuff` broken. (Stone, steel and rubber don't
    /// break: as a block of wood, were they to.)
    pub fn broken(stuff: Stuff) -> Sound {
        match stuff {
            Stuff::Crate => Sound::CrateBreak,
            Stuff::Ice => Sound::IceBreak,
            Stuff::Foam => Sound::FoamBreak,
            Stuff::Wood | Stuff::Stone | Stuff::Steel | Stuff::Rubber => Sound::WoodBreak,
        }
    }

    /// The engine of a `kind` of vehicle, going round, and how fast it's
    /// played: ticking over, and how much faster at its red line. (None: it
    /// has no engine; the helicopter's is its rotor's sound.)
    fn engine(kind: Kind) -> Option<(Sound, f32, f32)> {
        match kind {
            Kind::Sedan => Some((Sound::EngineSedan, 0.5, 1.3)),
            Kind::Jeep => Some((Sound::EngineJeep, 0.5, 1.3)),
            Kind::Motorcycle => Some((Sound::EngineMotorcycle, 0.55, 1.3)),
            Kind::Arthropod => Some((Sound::EngineArthropod, 0.7, 0.9)),
            // (The jeep's, much bigger and slower.)
            Kind::Tank => Some((Sound::EngineJeep, 0.3, 0.6)),
            Kind::Helicopter | Kind::Skateboard => None,
        }
    }
}

/// How loud (of full, as by itself) and how fast an engine at `rev` (a share
/// of its red line) is played: louder and higher pulling.
fn revving(kind: Kind, rev: f32) -> Option<(Sound, f32, f32)> {
    Sound::engine(kind).map(|(sound, idle, more)| (sound, 0.35 + 0.65 * rev, idle + more * rev))
}

/// A creature's cry: as it spots someone, or as it's hurt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cry {
    Spot,
    Hurt,
}

/// One of the files: its place among [`SfxAssets`]' handles, [`Sound`]s
/// first, then two cries per species.
fn clip_of_cry(species: Species, cry: Cry) -> usize {
    Sound::ALL.len() + 2 * species as usize + (cry == Cry::Hurt) as usize
}

/// A sound asked for: which file, where (none: at the listener), how loud
/// and how fast (so how high).
struct Cue {
    clip: usize,
    at: Option<Vec3>,
    volume: f32,
    speed: f32,
}

/// The sounds asked for this frame.
#[derive(Resource, Default)]
pub struct Sfx {
    cues: Vec<Cue>,
    /// Where it's heard from (as of the last frame).
    listener: Vec3,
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
        self.ask(Cue { clip: sound as usize, at, volume: volume * sound.volume(), speed });
    }

    /// A creature of `species` crying out at `pos`, `volume` times as loud
    /// as it is by itself.
    pub fn cry(&mut self, species: Species, cry: Cry, pos: Vec3, volume: f32) {
        self.ask(Cue { clip: clip_of_cry(species, cry), at: Some(pos), volume, speed: 1.0 });
    }

    fn ask(&mut self, cue: Cue) {
        // Not twice at once from one place (two pellets, two blasts): louder
        // rather than doubled.
        let near = |c: &Cue| c.at.zip(cue.at).is_none_or(|(a, b)| a.distance_squared(b) < 4.0);
        if let Some(c) = self.cues.iter_mut().find(|c| c.clip == cue.clip && near(c)) {
            c.volume = c.volume.max(cue.volume);
            return;
        }
        self.cues.push(cue);
    }

    /// Whether something `volume` loud (of full) at `pos` would be heard.
    pub fn audible(&self, volume: f32, pos: Vec3) -> bool {
        heard(volume, self.listener.distance(pos)) >= QUIET
    }

    #[cfg(test)]
    pub fn asked(&self, sound: Sound) -> bool {
        self.cues.iter().any(|c| c.clip == sound as usize)
    }
}

/// How loud something `volume` loud sounds from `distance` away: as the
/// mixer has it (see [`SPATIAL_SCALE`]).
fn heard(volume: f32, distance: f32) -> f32 {
    volume * (1.0 / (SPATIAL_SCALE * distance).powi(2)).min(1.0)
}

/// The rate every sound is decoded to: what speakers mostly run at, so most
/// need no converting as they play.
const RATE: u32 = 48_000;

/// How many samples a [`Playing`] sound goes before the mixer looks again at
/// how fast it's asked to play (about 10 ms), so a change (an engine's
/// revs) is heard at once.
const SPAN: usize = 512;

/// A sound decoded once, as it's loaded: one channel at [`RATE`] (every file
/// is the same on both sides; the mixer places it anyway). With a
/// [`Control`], one playing of it that the game goes on steering as it
/// plays ([`Pcm::steered`]): each such is an asset of its own (the samples
/// shared), since a sound's only handed to the mixer by its asset.
#[derive(Asset, TypePath, Clone, Debug)]
pub struct Pcm(Arc<[f32]>, Option<Arc<Control>>);

impl Pcm {
    /// This sound, to be played steered by `control`.
    fn steered(&self, control: &Arc<Control>) -> Pcm {
        Pcm(self.0.clone(), Some(control.clone()))
    }

    /// How long it lasts (s).
    fn seconds(&self) -> f32 {
        self.0.len() as f32 / RATE as f32
    }
}

/// How a sound that's playing is steered from the game, a frame at a time:
/// how loud and how fast (so how high) it's to be, and how many times it's
/// been struck up (begun again from its start). What plays it
/// ([`Playing`]) comes round to the loudness and the speed asked for
/// smoothly, in a few hundredths of a second, sample by sample: so an
/// engine's note rises as evenly whatever the frame rate is, and not in a
/// step each frame. `looped`, it goes round and round; else it's over when
/// it's played through, a little after ([`LINGER`]), unless it's struck up
/// again first.
#[derive(Debug)]
pub struct Control {
    volume: AtomicU32,
    speed: AtomicU32,
    strikes: AtomicU32,
    /// Asked to be at what's asked for at once, not by and by (starting up
    /// again after a silence).
    snap: AtomicBool,
    looped: bool,
}

impl Control {
    pub fn new(looped: bool, volume: f32, speed: f32) -> Arc<Control> {
        let (volume, speed) = (AtomicU32::new(volume.to_bits()), AtomicU32::new(speed.to_bits()));
        Arc::new(Control { volume, speed, strikes: AtomicU32::new(0), snap: AtomicBool::new(true), looped })
    }

    /// To be so loud and so fast from now on.
    pub fn set(&self, volume: f32, speed: f32) {
        self.volume.store(volume.to_bits(), Ordering::Relaxed);
        self.speed.store(speed.to_bits(), Ordering::Relaxed);
    }

    /// At what's asked for at once.
    pub fn snap(&self) {
        self.snap.store(true, Ordering::Relaxed);
    }

    /// Struck up again: from its start, so loud and so fast.
    pub fn strike(&self, volume: f32, speed: f32) {
        self.set(volume, speed);
        self.strikes.fetch_add(1, Ordering::Relaxed);
    }

    fn wanted(&self) -> (f32, f32) {
        (f32::from_bits(self.volume.load(Ordering::Relaxed)), f32::from_bits(self.speed.load(Ordering::Relaxed)))
    }
}

/// A steered sound looks at what's asked of it every so many samples
/// (under a millisecond), and comes this share of the rest of the way to
/// it each time (two thirds of the way in about 20 ms). Struck up again,
/// what was playing fades out over so many samples (5 ms) rather than
/// stopping with a click; played through, it's kept so many samples longer
/// (0.3 s), silent, in case it's struck up again.
const BLOCK: u32 = 32;
const GLIDE: f32 = 0.033;
const FADE: u32 = 240;
const LINGER: u32 = 14_400;

impl Decodable for Pcm {
    type Decoder = Playing;

    fn decoder(&self) -> Playing {
        let steered = self.1.as_ref().map(|control| {
            let (gain, speed) = control.wanted();
            Steered { control: control.clone(), pos: 0.0, gain, speed, want: (gain, speed), strikes: control.strikes.load(Ordering::Relaxed), wait: 0, old: None, linger: LINGER }
        });
        Playing { samples: self.0.clone(), at: 0, steered }
    }
}

/// A [`Pcm`] being played: read out as it goes; or, steered
/// ([`Control`]), read out as fast as it's asked to be just now.
pub struct Playing {
    samples: Arc<[f32]>,
    at: usize,
    steered: Option<Steered>,
}

/// A steered sound as it plays: where it's got to (in samples, and a part
/// of one), how loud and fast it is just now and is asked to be, how many
/// times it had been struck up when last it looked, how many samples till
/// it looks again; what was playing before it was last struck up (where,
/// how fast, how many samples of fading out are left); and how much longer
/// it's kept once it's played through.
struct Steered {
    control: Arc<Control>,
    pos: f64,
    gain: f32,
    speed: f32,
    want: (f32, f32),
    strikes: u32,
    wait: u32,
    old: Option<(f64, f32, u32)>,
    linger: u32,
}

impl Playing {
    /// The sound at `pos` samples in (between two, a share of each), going
    /// round at the end if it's `looped`; past the end, nothing.
    fn read(samples: &[f32], pos: f64, looped: bool) -> f32 {
        let (n, i) = (samples.len(), pos as usize);
        if i >= n {
            return 0.0;
        }
        let next = match i + 1 < n {
            true => samples[i + 1],
            false if looped => samples[0],
            false => 0.0,
        };
        samples[i] + (next - samples[i]) * (pos - i as f64) as f32
    }

    /// The next sample of a steered sound.
    fn steer(samples: &[f32], s: &mut Steered) -> Option<Sample> {
        let (n, looped) = (samples.len() as f64, s.control.looped);
        if n < 1.0 {
            return None;
        }
        if s.wait == 0 {
            s.wait = BLOCK;
            s.want = s.control.wanted();
            let strikes = s.control.strikes.load(Ordering::Relaxed);
            if strikes != s.strikes {
                // Struck up again: from the start, as it's asked to be, what
                // was playing fading out under it.
                s.strikes = strikes;
                s.old = (s.pos < n).then_some((s.pos, s.speed, FADE));
                (s.pos, s.gain, s.speed, s.linger) = (0.0, s.want.0, s.want.1, LINGER);
            } else if s.control.snap.swap(false, Ordering::Relaxed) {
                (s.gain, s.speed) = s.want;
            } else {
                s.gain += (s.want.0 - s.gain) * GLIDE;
                s.speed += (s.want.1 - s.speed) * GLIDE;
            }
        }
        s.wait -= 1;
        let mut out = Self::read(samples, s.pos, looped) * s.gain;
        if let Some((pos, speed, left)) = &mut s.old {
            out += Self::read(samples, *pos, false) * s.gain * (*left as f32 / FADE as f32);
            (*pos, *left) = (*pos + *speed as f64, *left - 1);
            if *left == 0 {
                s.old = None;
            }
        }
        s.pos += s.speed.max(0.0) as f64;
        if looped {
            s.pos %= n;
        } else if s.pos >= n {
            if s.linger == 0 {
                return None;
            }
            s.linger -= 1;
        }
        Some(out)
    }
}

impl Iterator for Playing {
    type Item = Sample;

    #[inline]
    fn next(&mut self) -> Option<Sample> {
        if let Some(steered) = &mut self.steered {
            return Self::steer(&self.samples, steered);
        }
        let sample = self.samples.get(self.at).copied();
        self.at += sample.is_some() as usize;
        sample
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        if self.steered.is_some() {
            return (0, None);
        }
        let left = self.samples.len() - self.at;
        (left, Some(left))
    }
}

impl Source for Playing {
    fn current_span_len(&self) -> Option<usize> {
        // (Steered, it's the one rate all through: its speed is its own
        // doing, not the mixer's.)
        if self.steered.is_some() {
            return None;
        }
        Some((SPAN - self.at % SPAN).min(self.samples.len() - self.at))
    }

    fn channels(&self) -> ChannelCount {
        ChannelCount::MIN
    }

    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(RATE).unwrap()
    }

    fn total_duration(&self) -> Option<Duration> {
        if self.steered.is_some() {
            return None;
        }
        Some(Duration::from_secs_f64(self.samples.len() as f64 / RATE as f64))
    }
}

/// Decodes a sound file into a [`Pcm`].
#[derive(Default, TypePath)]
struct PcmLoader;

impl AssetLoader for PcmLoader {
    type Asset = Pcm;
    type Settings = ();
    type Error = std::io::Error;

    async fn load(&self, reader: &mut dyn Reader, _: &(), _: &mut LoadContext<'_>) -> Result<Pcm, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        Ok(decode(bytes))
    }

    fn extensions(&self) -> &[&str] {
        &["ogg"]
    }
}

/// A sound file (Ogg Vorbis) as a [`Pcm`]: its channels mixed into one and
/// brought to [`RATE`].
fn decode(bytes: Vec<u8>) -> Pcm {
    let decoder = AudioSource { bytes: bytes.into() }.decoder();
    let channels = decoder.channels().get() as usize;
    let rate = decoder.sample_rate().get();
    let samples: Vec<f32> = decoder.collect();
    let mono: Vec<f32> = samples.chunks_exact(channels).map(|f| f.iter().sum::<f32>() / channels as f32).collect();
    Pcm(resample(&mono, rate, RATE).into(), None)
}

/// `samples` at `from` per second, at `to` per second instead (cubic
/// interpolation, which is plenty going up from 44.1 kHz).
fn resample(samples: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to || samples.is_empty() {
        return samples.to_vec();
    }
    let last = samples.len() as isize - 1;
    let at = |i: isize| samples[i.clamp(0, last) as usize];
    let step = from as f64 / to as f64;
    let n = (samples.len() as f64 / step) as usize;
    (0..n)
        .map(|k| {
            let x = k as f64 * step;
            let i = x as isize;
            let t = (x - i as f64) as f32;
            let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
            // Catmull-Rom through the four around it.
            b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
        })
        .collect()
}

/// Every file: the [`Sound`]s, then each species' cries (see
/// [`clip_of_cry`]).
#[derive(Resource)]
pub(crate) struct SfxAssets(Vec<Handle<Pcm>>);

#[cfg(test)]
impl SfxAssets {
    /// A handle for every file, none of them loaded.
    pub(crate) fn none() -> SfxAssets {
        SfxAssets(vec![Handle::default(); Sound::ALL.len() + 2 * Species::COUNT])
    }

    /// [`SfxAssets::none`] in `world`, and a second of silence for every
    /// one of them to be, as though it were loaded.
    pub(crate) fn silent(world: &mut World) {
        let mut pcms = Assets::<Pcm>::default();
        let _ = pcms.insert(&Handle::default(), Pcm(vec![0.0; RATE as usize].into(), None));
        world.insert_resource(pcms);
        world.insert_resource(SfxAssets::none());
    }
}

/// A one-off sound playing: which file, since when. One that's struck up
/// again rather than played afresh over itself ([`Sound::struck_up`]):
/// where it's heard from (none: at the listener), what steers it, and
/// until when it can still be struck up (it's kept a little after it's
/// played through).
#[derive(Component)]
struct Voice {
    clip: usize,
    since: f32,
    again: Option<(Option<Vec3>, Arc<Control>, f32)>,
}

/// One of these sounds asked for again from where it's still playing
/// (within so far, m) is that one struck up again.
const SAME_PLACE: f32 = 3.0;

/// What steers one of the sounds that go on and on ([`Loop`]), and how long
/// it's had nothing to be heard (s: it's paused a moment after, once it's
/// faded out).
#[derive(Component)]
struct Tuned {
    control: Arc<Control>,
    quiet: f32,
}

/// One of the sounds that go on and on.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Loop {
    /// The engine of the vehicle driven, if it's of this kind.
    Engine(Kind),
    Skid,
    Rotor,
    Board,
    Gravity,
    Wind,
    Roll,
    Scrape,
}

impl Loop {
    const ALL: [(Loop, Sound); 12] = [
        (Loop::Engine(Kind::Sedan), Sound::EngineSedan),
        (Loop::Engine(Kind::Jeep), Sound::EngineJeep),
        (Loop::Engine(Kind::Motorcycle), Sound::EngineMotorcycle),
        (Loop::Engine(Kind::Arthropod), Sound::EngineArthropod),
        (Loop::Engine(Kind::Tank), Sound::EngineJeep),
        (Loop::Skid, Sound::Skid),
        (Loop::Rotor, Sound::Rotor),
        (Loop::Board, Sound::BoardHum),
        (Loop::Gravity, Sound::GravityHum),
        (Loop::Wind, Sound::Wind),
        (Loop::Roll, Sound::BoardRoll),
        (Loop::Scrape, Sound::BoardScrape),
    ];
}

/// Footsteps: how far the player has walked since the last one.
#[derive(Resource, Default)]
struct Steps {
    walked: f32,
    left: bool,
    /// Last frame: in the air, in the water, dashing, in what gear, which
    /// way the indicators were lit (0: they weren't).
    air: bool,
    wet: bool,
    dashing: bool,
    gear: i8,
    seated: bool,
    flash: f32,
    /// What's sat in (or stood on) is the skateboard.
    board: bool,
}

pub struct SfxPlugin;

impl Plugin for SfxPlugin {
    fn build(&self, app: &mut App) {
        app.add_audio_source::<Pcm>()
            .init_asset_loader::<PcmLoader>()
            .init_resource::<Sfx>()
            .init_resource::<Steps>()
            .add_systems(Startup, load)
            .add_systems(Update, ((footsteps, loops, engines, boards), start).chain().after(WeaponSet).after(crate::props::PhysicsSet));
    }
}

fn load(mut commands: Commands, server: Res<AssetServer>) {
    let cries = Species::ALL.iter().flat_map(|s| {
        let name = s.name().to_lowercase();
        [format!("{name}_target"), format!("{name}_hurt")]
    });
    let files = Sound::ALL.iter().map(|s| s.file().to_string()).chain(cries);
    let handles: Vec<Handle<Pcm>> = files.map(|file| server.load(format!("sfx/{file}.ogg"))).collect();
    // (Each is given its sound to play once that's loaded: [`loops`].)
    for (kind, _) in Loop::ALL {
        commands.spawn((kind, Tuned { control: Control::new(true, 0.0, 1.0), quiet: 1.0 }));
    }
    commands.insert_resource(SfxAssets(handles));
}

/// One that's struck up again can be for so long after it's played through
/// (s: a little less than it's kept, [`LINGER`]).
const STRIKE_BY: f32 = 0.2;

/// Start the sounds asked for this frame: those that would be heard, the
/// oldest of one sound giving way when there'd be too many of it, the oldest
/// of all when there'd be too many in all.
fn start(
    mut commands: Commands,
    time: Res<Time>,
    mut sfx: ResMut<Sfx>,
    assets: Option<Res<SfxAssets>>,
    mut pcms: Option<ResMut<Assets<Pcm>>>,
    mut voices: Query<(Entity, &mut Voice)>,
    listener: Query<&GlobalTransform, With<SpatialListener>>,
) {
    let Some(assets) = assets else { return };
    if let Some(ear) = listener.iter().next() {
        sfx.listener = ear.translation();
    }
    if sfx.cues.is_empty() {
        return;
    }
    let now = time.elapsed_secs();
    // (Since when, which, what file.)
    let mut playing: Vec<(f32, Entity, usize)> = voices.iter().map(|(e, v)| (v.since, e, v.clip)).collect();
    playing.sort_by(|a, b| a.0.total_cmp(&b.0));
    let ear = sfx.listener;
    for cue in std::mem::take(&mut sfx.cues) {
        if cue.at.is_some_and(|pos| heard(cue.volume, ear.distance(pos)) < QUIET) {
            continue;
        }
        let volume = cue.volume.clamp(0.0, 2.0);
        let speed = cue.speed.clamp(0.25, 4.0);
        // One that's struck up again: the one still playing there, if there
        // is one, from its start.
        let struck_up = Sound::ALL.get(cue.clip).is_some_and(|s| s.struck_up());
        if struck_up {
            let there = |v: &Voice| match (&v.again, cue.at) {
                (Some((None, _, until)), None) => now < *until,
                (Some((Some(was), _, until)), Some(at)) => now < *until && was.distance(at) < SAME_PLACE,
                _ => false,
            };
            if let Some((e, mut voice)) = voices.iter_mut().find(|(_, v)| v.clip == cue.clip && there(v)) {
                let long = pcms.as_ref().and_then(|p| p.get(&assets.0[cue.clip])).map_or(0.0, Pcm::seconds) / speed;
                if let Some((was, control, until)) = &mut voice.again {
                    control.strike(volume, speed);
                    (*was, *until) = (cue.at, now + long + STRIKE_BY);
                }
                voice.since = now;
                if let Some(pos) = cue.at {
                    commands.entity(e).try_insert(Transform::from_translation(pos));
                }
                if let Some(p) = playing.iter_mut().find(|p| p.1 == e) {
                    p.0 = now;
                }
                playing.sort_by(|a, b| a.0.total_cmp(&b.0));
                continue;
            }
        }
        let same = playing.iter().filter(|p| p.2 == cue.clip).count();
        let oldest = match same >= PER_SOUND {
            true => playing.iter().position(|p| p.2 == cue.clip),
            false => (playing.len() >= VOICES).then_some(0),
        };
        if let Some(k) = oldest {
            commands.entity(playing.remove(k).1).try_despawn();
        }
        // (Steered, its loudness and speed are its own doing: one of its
        // own to play, once the file's loaded; till then, as any other.)
        // (Not in a world with no sounds loaded at all: a test's.)
        let steered = pcms.as_ref().and_then(|p| p.get(&assets.0[cue.clip])).filter(|_| struck_up).map(|pcm| {
            let control = Control::new(false, volume, speed);
            (pcm.steered(&control), control, pcm.seconds() / speed)
        });
        let (voice, settings) = match (steered, &mut pcms) {
            (Some((pcm, control, long)), Some(pcms)) => {
                let again = Some((cue.at, control, now + long + STRIKE_BY));
                ((Voice { clip: cue.clip, since: now, again }, AudioPlayer(pcms.add(pcm))), PlaybackSettings::DESPAWN)
            }
            _ => {
                let settings = PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume)).with_speed(speed);
                ((Voice { clip: cue.clip, since: now, again: None }, AudioPlayer(assets.0[cue.clip].clone())), settings)
            }
        };
        let id = match cue.at {
            Some(pos) => commands.spawn((voice, settings.with_spatial(true), Transform::from_translation(pos))).id(),
            None => commands.spawn((voice, settings)).id(),
        };
        playing.push((now, id, cue.clip));
    }
}

/// The player's own noises, from how they move: footsteps (quicker running),
/// jumping and landing (harder from higher), dashing, splashing into water;
/// and in a vehicle, its door, its gears, and its indicators' relay ticking
/// as they flash (higher as they light, lower as they go out). (The
/// skateboard has no door: stepped onto and off, its deck knocks.)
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
        // (Off it, what it was is no longer known: as it was last frame.)
        steps.board = if seated { driving.kind == Some(Kind::Skateboard) } else { steps.board };
        match steps.board {
            true => sfx.cue(Sound::BoardLand, None, 0.45, 1.15),
            false => sfx.play(Sound::Door),
        }
    }
    if seated {
        if driving.gear != steps.gear && driving.gear != 0 {
            sfx.cue(Sound::GearChange, None, 1.0, if driving.gear > steps.gear { 1.0 } else { 0.85 });
        }
        steps.gear = driving.gear;
        let flash = driving.signals.flash;
        if flash != steps.flash {
            sfx.cue(Sound::Indicator, None, 1.0, if flash != 0.0 { 1.0 } else { 0.8 });
        }
        steps.flash = flash;
        (steps.air, steps.walked) = (false, 0.0);
        return;
    }
    (steps.gear, steps.flash) = (1, 0.0);
    let walking = p.mode == MoveMode::Walk;
    let held = p.grounded || p.hover.is_some();
    let air = walking && !held && !p.swimming && p.sling.is_none();
    if walking && p.landed > 3.0 {
        sfx.cue(Sound::Land, None, (p.landed / 14.0).clamp(0.3, 1.5), 1.0);
    } else if air && !steps.air && p.frame.rise(p.vel) > 3.0 {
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
    let speed = p.frame.flat(p.vel).length();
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
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn loops(
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    player: Res<Player>,
    driving: Res<Driving>,
    grip: Res<Grip>,
    rides: Query<&Ride>,
    time: Res<Time>,
    mut commands: Commands,
    (assets, mut pcms): (Option<Res<SfxAssets>>, ResMut<Assets<Pcm>>),
    mut sinks: Query<(Entity, &Loop, &mut Tuned, Option<&AudioSink>, Has<AudioPlayer<Pcm>>)>,
) {
    let playing = game.playing();
    let dt = time.delta_secs();
    // (The skateboard ridden, if one is.)
    let board = driving.vehicle.and_then(|e| rides.get(e).ok()).filter(|r| r.v.kind == Kind::Skateboard);
    for (e, kind, mut tuned, sink, has) in &mut sinks {
        // (Its sound to play, once that's loaded: one of its own, steered,
        // going round and round; silent till there's something to hear.)
        let sound = Loop::ALL.iter().find(|l| l.0 == *kind).unwrap().1;
        if !has {
            if let Some(pcm) = assets.as_ref().and_then(|a| pcms.get(&a.0[sound as usize])).map(|pcm| pcm.steered(&tuned.control)) {
                commands.entity(e).insert((AudioPlayer(pcms.add(pcm)), PlaybackSettings::ONCE.paused()));
            }
            continue;
        }
        let Some(sink) = sink else { continue };
        // (The skateboard's wheels scrape rather than squeal; the
        // arthropod's feet don't skid, nor the tank's tracks.)
        let skids = driving.kind.filter(|k| !matches!(k, Kind::Helicopter | Kind::Skateboard | Kind::Arthropod | Kind::Tank));
        // (How loud, how fast.)
        let (volume, speed) = match kind {
            Loop::Engine(kind) => match revving(*kind, driving.rev).filter(|_| driving.kind == Some(*kind) && driving.running) {
                Some((_, volume, speed)) => (volume, speed),
                None => (0.0, 1.0),
            },
            Loop::Skid => match skids {
                Some(_) => (((driving.slide - 2.5) / 6.0).clamp(0.0, 1.0), 0.9 + 0.02 * driving.slide.min(15.0)),
                None => (0.0, 1.0),
            },
            Loop::Rotor => match driving.kind {
                Some(Kind::Helicopter) => (driving.rotor.min(1.0), 0.4 + 0.6 * driving.rotor),
                _ => (0.0, 1.0),
            },
            Loop::Board => {
                let on = player.riding && player.hover.is_some() && player.seat.is_none();
                let speed = player.frame.flat(player.vel).length();
                (if on { 0.5 + 0.5 * (speed / settings.board_speed.max(1.0)).min(1.5) } else { 0.0 }, 0.8 + 0.035 * speed.min(25.0))
            }
            Loop::Gravity => (if grip.holding() { 1.0 } else { 0.0 }, 1.0 + 0.3 * grip.strain()),
            // The air rushing by: gliding, or going fast through the air
            // (falling, flung, swinging on a rope).
            Loop::Wind => {
                let speed = player.vel.length();
                let aloft = player.mode == MoveMode::Walk && !player.grounded && player.seat.is_none() && !player.swimming;
                let from = if player.gliding() { 4.0 } else { 12.0 };
                (if aloft { ((speed - from) / 20.0).clamp(0.0, 1.0) } else { 0.0 }, 0.7 + 0.015 * speed.min(50.0))
            }
            Loop::Roll => board.map_or((0.0, 1.0), |r| rolling(&r.v)),
            Loop::Scrape => board.map_or((0.0, 1.0), |r| scraping(&r.v, r.controls.throttle)),
        };
        let volume = if playing { volume } else { 0.0 };
        // (How loud and how high it's to be: what plays it comes round to
        // that smoothly, whatever the frame rate. With nothing to hear it
        // fades out, and is paused a moment after; stopped with the game,
        // at once.)
        if volume <= 0.001 {
            tuned.control.set(0.0, speed.clamp(0.3, 3.0));
            tuned.quiet += dt;
            if !sink.is_paused() && (tuned.quiet > QUIET_PAUSE || !playing) {
                sink.pause();
            }
            continue;
        }
        tuned.control.set(volume * sound.volume(), speed.clamp(0.3, 3.0));
        tuned.quiet = 0.0;
        if sink.is_paused() {
            // (From silence, at its note at once: not sliding up to it
            // from wherever it was when last it was heard.)
            tuned.control.set(0.0, speed.clamp(0.3, 3.0));
            tuned.control.snap();
            sink.play();
        }
    }
}

/// One of the sounds that go on and on is paused once it's had nothing to
/// be heard for this long (s): time for it to fade out.
const QUIET_PAUSE: f32 = 0.15;

/// How loud (of full, as by itself) and how fast a skateboard's wheels are
/// heard rolling: louder the faster it goes over the ground, and a little
/// higher (only a little: it's a rumble, and played much faster it's a
/// jet); not at all in the air.
fn rolling(v: &Vehicle) -> (f32, f32) {
    let speed = v.frame.flat(v.vel).length();
    (if v.grounded { (speed / 8.0).min(1.0) } else { 0.0 }, 0.9 + 0.015 * speed.min(15.0))
}

/// And scraping: its wheels slid sideways (sooner than a car's tyres
/// squeal: it's going slower), or a foot dragged to slow it (`throttle`
/// the other way from how it's going).
fn scraping(v: &Vehicle, throttle: f32) -> (f32, f32) {
    let speed = v.speed();
    let slid = ((v.slide - 1.5) / 4.0).clamp(0.0, 1.0);
    let dragged = if v.grounded && throttle * speed < 0.0 { 0.7 * (speed.abs() / 4.0).min(1.0) } else { 0.0 };
    (slid.max(dragged), 0.85 + 0.03 * speed.abs().min(10.0))
}

/// A skateboard, as it was last frame: how long it's been off the ground
/// (s) and how fast it was coming down (m/s), whether it was partway
/// through a kickflip, how long until its rider's next push is heard (s),
/// and with which foot (they're not quite alike).
#[derive(Clone, Copy, Default)]
pub(crate) struct Board {
    air: f32,
    fall: f32,
    flipping: bool,
    push: f32,
    other: bool,
}

/// How long a skateboard's off the ground before it's heard landing (s:
/// less is a wheel skipping); how often its rider's foot is heard pushing
/// it along (s).
const BOARD: (f32, f32) = (0.12, 0.85);

impl Board {
    /// A frame of `dt` on: on the ground or not, how far through a kickflip
    /// (0: none), going down at `fall` m/s, being pushed along or not. What
    /// that's heard as: each sound, how loud and how fast.
    fn frame(&mut self, grounded: bool, flip: f32, fall: f32, pushed: bool, dt: f32) -> Vec<(Sound, f32, f32)> {
        let mut heard = Vec::new();
        // The pop of its tail as a kickflip starts.
        let flipping = flip > 0.0;
        if flipping && !self.flipping {
            heard.push((Sound::BoardPop, 1.0, 1.0));
        }
        self.flipping = flipping;
        // Landing: harder from higher.
        if grounded {
            if self.air > BOARD.0 {
                heard.push((Sound::BoardLand, (self.fall / 5.0).clamp(0.35, 1.3), 1.0));
            }
            self.air = 0.0;
        } else {
            (self.air, self.fall) = (self.air + dt, fall.max(0.0));
        }
        // A foot pushing it along, every so often while it is (the first
        // time at once, unless it's only just been).
        self.push = (self.push - dt).max(0.0);
        if pushed && grounded && !flipping && self.push == 0.0 {
            self.push = BOARD.1;
            self.other = !self.other;
            heard.push((Sound::BoardPush, 1.0, if self.other { 1.0 } else { 0.92 }));
        }
        heard
    }
}

/// The skateboards' noises, each heard from where it is, the player's and
/// the creatures' alike: popped up into a kickflip, landing on its wheels,
/// its rider's foot pushing it along ([`Board::frame`]). (Its wheels
/// rolling: [`Loop::Roll`], [`engine_of`].)
pub(crate) fn boards(
    time: Res<Time>,
    game: Res<GameState>,
    mut sfx: ResMut<Sfx>,
    rides: Query<(Entity, &Ride)>,
    mut was: Local<bevy::platform::collections::HashMap<Entity, Board>>,
) {
    if !game.simulating() {
        return;
    }
    was.retain(|e, _| rides.contains(*e));
    for (e, ride) in &rides {
        let v = &ride.v;
        if v.kind != Kind::Skateboard {
            continue;
        }
        let pushed = ride.manned() && ride.wrecked.is_none() && ride.controls.throttle * v.speed() >= 0.0 && ride.controls.throttle != 0.0;
        let board = was.entry(e).or_default();
        for (sound, volume, speed) in board.frame(v.grounded, v.flip, -v.frame.rise(v.vel), pushed, time.delta_secs()) {
            sfx.cue(sound, Some(v.pos), volume, speed);
        }
    }
}

/// The engine (or rotor) of a vehicle a creature drives, heard from it:
/// which vehicle that is.
#[derive(Component)]
pub(crate) struct Engine(pub Entity, Arc<Control>);

/// How loud (of full, as by itself) and how fast the engine of `ride` runs
/// now: its kind's own, louder and higher with its revs ([`revving`]); the
/// helicopter's rotor with how fast it spins; the skateboard's wheels, as
/// they roll.
fn engine_of(ride: &Ride) -> (Sound, f32, f32) {
    let v = &ride.v;
    match v.kind {
        Kind::Helicopter => (Sound::Rotor, v.rotor.min(1.0), 0.4 + 0.6 * v.rotor),
        Kind::Skateboard => {
            let (volume, speed) = rolling(v);
            (Sound::BoardRoll, volume, speed)
        }
        kind => revving(kind, v.rev).expect("the rest have engines"),
    }
}

/// The vehicles creatures drive, heard from where they are (the one the
/// player's in is heard from the seat: [`Loop::Engine`], [`Loop::Rotor`]): their
/// engines started as they come into earshot with someone in them, louder
/// and higher with their revs ([`engine_of`]), stopped once they're out of
/// it, or empty, or wrecked; silent while the game's paused.
pub(crate) fn engines(
    mut commands: Commands,
    game: Res<GameState>,
    sfx: Res<Sfx>,
    (assets, mut pcms): (Option<Res<SfxAssets>>, ResMut<Assets<Pcm>>),
    rides: Query<(Entity, &Ride)>,
    running: Query<(Entity, &Engine)>,
) {
    let Some(assets) = assets else { return };
    let heard = |ride: &Ride| {
        let (sound, volume, _) = engine_of(ride);
        ride.driver().is_some() && ride.player.is_none() && ride.wrecked.is_none() && sfx.audible(volume * sound.volume(), ride.v.pos)
    };
    let mut have = Vec::new();
    for (e, engine) in &running {
        let Some(ride) = rides.get(engine.0).ok().filter(|(_, r)| heard(r)).map(|(_, r)| r) else {
            commands.entity(e).despawn();
            continue;
        };
        have.push(engine.0);
        // (What plays it comes round to this smoothly: [`Control`].)
        let (sound, volume, speed) = engine_of(ride);
        let volume = if game.simulating() { volume } else { 0.0 };
        engine.1.set(volume * sound.volume(), speed.clamp(0.3, 3.0));
    }
    for (e, ride) in rides.iter().filter(|(e, r)| !have.contains(e) && heard(r)) {
        // (One of its own to play, steered, going round and round, once
        // the file's loaded; fading in from silence.)
        let (sound, _, speed) = engine_of(ride);
        let control = Control::new(true, 0.0, speed.clamp(0.3, 3.0));
        let Some(pcm) = pcms.get(&assets.0[sound as usize]).map(|pcm| pcm.steered(&control)) else { continue };
        let settings = PlaybackSettings::ONCE.with_spatial(true);
        commands.spawn((Engine(e, control), AudioPlayer(pcms.add(pcm)), settings, Transform::from_xyz(0.0, 0.8, 0.0), ChildOf(e)));
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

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
            // And is a sound, once decoded.
            let pcm = decode(std::fs::read(dir.join(format!("{}.ogg", sound.file()))).unwrap());
            assert!(pcm.0.len() > RATE as usize / 100 && pcm.0.iter().any(|s| s.abs() > 0.05), "{} is silent", sound.file());
        }
        // Those that go round and round are as long as they were made (no
        // gap at the join).
        let engines = Kind::ALL.iter().filter_map(|k| Sound::engine(*k)).map(|e| (e.0, 2.0));
        for (sound, secs) in [(Sound::BoardRoll, 2.0), (Sound::BoardScrape, 1.0), (Sound::Rotor, 2.0)].into_iter().chain(engines) {
            let pcm = decode(std::fs::read(dir.join(format!("{}.ogg", sound.file()))).unwrap());
            assert_eq!(pcm.0.len(), (secs * RATE as f32) as usize, "{}", sound.file());
        }
    }

    #[test]
    fn each_stuff_and_each_engine_has_its_own_sound() {
        let mut seen = std::collections::HashSet::new();
        assert!(Stuff::ALL.iter().all(|s| seen.insert(Sound::thud(*s).file())));
        // Whatever breaks breaks with a sound of its own.
        assert!(Stuff::ALL.iter().filter(|s| s.strength().is_some()).all(|s| seen.insert(Sound::broken(*s).file())));
        // (The tank's is the jeep's, played slower.)
        let own = |k: &&Kind| **k != Kind::Tank;
        assert!(Kind::ALL.iter().filter(own).filter_map(|k| Sound::engine(*k)).all(|e| seen.insert(e.0.file())));
        assert_eq!(seen.len(), 7 + 4 + 4);
        // Each engine has its loop, heard only driving its own kind;
        // higher and louder revving.
        for kind in Kind::ALL {
            let has = Loop::ALL.iter().any(|l| l.0 == Loop::Engine(kind));
            assert_eq!(has, Sound::engine(kind).is_some(), "{kind:?}");
            if let (Some(idle), Some(red)) = (revving(kind, 0.14), revving(kind, 1.0)) {
                assert!(red.1 > idle.1 + 0.4 && red.2 > idle.2 * 1.8 && red.2 < 3.0 && Loop::ALL.contains(&(Loop::Engine(kind), idle.0)));
            }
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

    #[test]
    fn sounds_are_decoded_once_into_one_channel() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/sfx");
        let pcm = decode(std::fs::read(dir.join("fly_idle.ogg")).unwrap());
        // 1.712 s long.
        assert!((pcm.0.len() as f32 / RATE as f32 - 1.712).abs() < 0.01, "{}", pcm.0.len());
        assert!(pcm.0.iter().any(|s| s.abs() > 0.05));
        let playing = pcm.decoder();
        assert_eq!((playing.channels().get(), playing.sample_rate().get()), (1, RATE));
        assert_eq!(playing.current_span_len(), Some(SPAN));
        assert_eq!(playing.count(), pcm.0.len());
        // The last span runs to the end, then it's done.
        let mut playing = pcm.decoder();
        playing.by_ref().take(pcm.0.len() - 3).count();
        assert_eq!(playing.current_span_len(), Some(3));
        playing.by_ref().count();
        assert!(playing.is_exhausted());
    }

    #[test]
    fn a_steered_sound_comes_round_smoothly_to_the_speed_and_loudness_asked_for() {
        // A ramp, so what's heard says where in it the playing is: asked to
        // go twice as fast, it gets there by and by, in steps too small to
        // hear, however seldom it's asked (once, here: no frame rate comes
        // into it).
        let ramp: Arc<[f32]> = (0..RATE * 4).map(|k| k as f32).collect::<Vec<_>>().into();
        let control = Control::new(true, 1.0, 1.0);
        let mut playing = Pcm(ramp.clone(), Some(control.clone())).decoder();
        assert!(playing.current_span_len().is_none() && playing.total_duration().is_none());
        let first: Vec<f32> = playing.by_ref().take(480).collect();
        assert!(first.windows(2).all(|w| (w[1] - w[0] - 1.0).abs() < 1e-3), "not at its own speed");
        control.set(1.0, 2.0);
        let heard: Vec<f32> = playing.by_ref().take(RATE as usize / 5).collect();
        let steps: Vec<f32> = heard.windows(2).map(|w| w[1] - w[0]).collect();
        let jump = steps.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(jump < 0.05, "its speed jumped by {jump}");
        // (Two thirds of the way in 20 ms or so; there within a fifth of a
        // second.)
        let at = |ms: usize| steps[ms * RATE as usize / 1000];
        assert!(at(2) < 1.2 && (1.5..1.8).contains(&at(20)) && at(190) > 1.99, "{} {} {}", at(2), at(20), at(190));
        // Louder and quieter likewise; and, asked to, there at once.
        let flat: Arc<[f32]> = vec![1.0; RATE as usize].into();
        let control = Control::new(true, 0.0, 1.0);
        let mut playing = Pcm(flat, Some(control.clone())).decoder();
        assert!(playing.by_ref().take(100).all(|s| s == 0.0));
        control.set(0.8, 1.0);
        let heard: Vec<f32> = playing.by_ref().take(RATE as usize / 5).collect();
        assert!(heard.windows(2).all(|w| (w[1] - w[0]).abs() < 0.03) && heard[100] < 0.1 && (heard.last().unwrap() - 0.8).abs() < 0.01);
        control.set(0.2, 1.0);
        control.snap();
        assert!(playing.by_ref().skip(BLOCK as usize).take(100).all(|s| (s - 0.2).abs() < 1e-6));
        // Going round and round, it never ends.
        assert_eq!(playing.by_ref().take(3 * RATE as usize).count(), 3 * RATE as usize);
    }

    #[test]
    fn a_sound_struck_up_again_starts_over_and_is_kept_a_moment_once_its_played_through() {
        let ramp: Arc<[f32]> = (0..4800).map(|k| k as f32).collect::<Vec<_>>().into();
        let control = Control::new(false, 1.0, 1.0);
        let mut playing = Pcm(ramp, Some(control.clone())).decoder();
        let heard: Vec<f32> = playing.by_ref().take(2400).collect();
        assert!((heard[2399] - 2399.0).abs() < 1e-3);
        // Struck up half way: from the start again, what was playing
        // fading out under it over a few milliseconds.
        control.strike(0.5, 1.0);
        let heard: Vec<f32> = playing.by_ref().take(1200).collect();
        let k = BLOCK as usize + FADE as usize + 10;
        assert!(heard[BLOCK as usize + 2] > 1000.0 && (heard[k] - 0.5 * (k - BLOCK as usize) as f32).abs() < 20.0, "{} {}", heard[BLOCK as usize + 2], heard[k]);
        // Played through, it's silent, and still there to be struck up for
        // a while; left alone, it's over.
        let rest: Vec<f32> = playing.by_ref().take(4800).collect();
        assert!(rest.len() == 4800 && rest[4700] == 0.0);
        control.strike(1.0, 2.0);
        let heard: Vec<f32> = playing.by_ref().take(1000).collect();
        assert!((heard[999] - heard[998] - 2.0).abs() < 1e-3 && heard[999] > 1800.0, "{}", heard[999]);
        let left = playing.count();
        assert!((left as i64 - (1400 + LINGER as i64)).abs() < 40, "{left} more samples");
        // The sounds heard over and over from one place are those; most
        // aren't.
        assert!(Sound::SmgFire.struck_up() && !Sound::Explosion.struck_up() && !Sound::Step.struck_up());
    }

    #[test]
    fn resampling_keeps_the_wave() {
        let wave = |rate: f32, n: usize| (0..n).map(|i| (TAU * 440.0 * i as f32 / rate).sin()).collect::<Vec<f32>>();
        let up = resample(&wave(44_100.0, 4410), 44_100, RATE);
        let want = wave(RATE as f32, up.len());
        assert!((up.len() as i32 - 4800).abs() <= 1);
        // (Away from the very end, where there's nothing past to go by.)
        let worst = up.iter().zip(&want).rev().skip(3).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        assert!(worst < 0.001, "{worst}");
    }

    #[test]
    fn our_loader_reads_the_files_beside_bevys() {
        // Both claim `.ogg`; asking for a `Pcm` gets ours.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<AudioSource>()
            .init_asset_loader::<bevy::audio::AudioLoader>()
            .init_asset::<Pcm>()
            .init_asset_loader::<PcmLoader>();
        let handle: Handle<Pcm> = app.world().resource::<AssetServer>().load("sfx/step.ogg");
        let start = bevy::platform::time::Instant::now();
        while app.world().resource::<Assets<Pcm>>().get(&handle).is_none() {
            assert!(start.elapsed().as_secs() < 10, "not loaded");
            app.update();
            std::thread::sleep(Duration::from_millis(5));
        }
        let pcm = app.world().resource::<Assets<Pcm>>().get(&handle).unwrap();
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/sfx");
        assert_eq!(pcm.0, decode(std::fs::read(dir.join("step.ogg")).unwrap()).0);
    }

    #[test]
    fn the_indicators_relay_ticks_as_they_flash_while_driving() {
        use crate::vehicles::{Kind, Vehicle};
        use bevy::ecs::system::RunSystemOnce;
        let mut w = World::new();
        w.insert_resource(Time::<()>::default());
        w.insert_resource(GameState { menu_open: false, ..default() });
        let mut player = Player::default();
        player.seat = Some(Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY).seat());
        w.insert_resource(player);
        w.insert_resource(Driving::default());
        w.insert_resource(Steps::default());
        // A frame with the indicators lit this way (0: not): whether it
        // ticked, and how high.
        let frame = |w: &mut World, flash: f32| {
            w.insert_resource(Sfx::default());
            w.resource_mut::<Driving>().signals.flash = flash;
            w.run_system_once(footsteps).unwrap();
            w.resource::<Sfx>().cues.iter().find(|c| c.clip == Sound::Indicator as usize).map(|c| c.speed)
        };
        assert_eq!(frame(&mut w, 0.0), None);
        // Lit: a tick; still lit, nothing more; out: a lower tock.
        assert_eq!(frame(&mut w, -1.0), Some(1.0));
        assert_eq!(frame(&mut w, -1.0), None);
        assert_eq!(frame(&mut w, 0.0), Some(0.8));
        assert_eq!(frame(&mut w, 1.0), Some(1.0));
        // Not heard once out of it.
        w.resource_mut::<Player>().seat = None;
        assert_eq!(frame(&mut w, 0.0), None);
        assert_eq!(frame(&mut w, 1.0), None);
    }

    #[test]
    fn a_skateboard_is_heard_popped_landing_pushed_and_rolling() {
        let dt = 1.0 / 60.0;
        let mut board = Board::default();
        let sounds = |heard: Vec<(Sound, f32, f32)>| heard.iter().map(|h| h.0).collect::<Vec<_>>();
        // Pushed off: a scuff at once, then every so often, not every frame.
        assert_eq!(sounds(board.frame(true, 0.0, 0.0, true, dt)), [Sound::BoardPush]);
        let pushes: usize = (0..120).map(|_| board.frame(true, 0.0, 0.0, true, dt).len()).sum();
        assert_eq!(pushes, 2);
        // A kickflip: the pop as it starts, once; nothing in the air (no
        // pushing there); landing as it comes down, harder from higher.
        assert_eq!(sounds(board.frame(false, 0.01, -5.5, true, dt)), [Sound::BoardPop]);
        for k in 1..40 {
            assert!(board.frame(false, k as f32 / 40.0, -5.5 + 0.27 * k as f32, true, dt).is_empty());
        }
        let landed = board.frame(true, 0.0, 0.0, false, dt);
        assert_eq!(sounds(landed.clone()), [Sound::BoardLand]);
        assert!(landed[0].1 > 0.9 && landed[0].1 < 1.2, "{}", landed[0].1);
        assert!(board.frame(true, 0.0, 0.0, false, dt).is_empty());
        // A wheel skipping over a bump isn't a landing.
        for _ in 0..3 {
            assert!(board.frame(false, 0.0, 1.0, false, dt).is_empty());
        }
        assert!(board.frame(true, 0.0, 0.0, false, dt).is_empty());
        // Its wheels: louder and higher the faster it rolls, silent in the
        // air; scraping as a foot's dragged against the way it's going.
        let mut v = Vehicle::new(Kind::Skateboard, Vec3::ZERO, Quat::IDENTITY);
        v.grounded = true;
        v.vel = v.ahead() * 2.0;
        let (slow, low) = rolling(&v);
        v.vel = v.ahead() * 7.0;
        let (fast, high) = rolling(&v);
        assert!(slow > 0.2 && fast > slow + 0.3 && high > low && high < low + 0.15, "{slow} {fast}, {low} {high}");
        assert_eq!((scraping(&v, 1.0).0, scraping(&v, 0.0).0), (0.0, 0.0));
        assert!(scraping(&v, -1.0).0 > 0.5);
        v.grounded = false;
        assert_eq!((rolling(&v).0, scraping(&v, -1.0).0), (0.0, 0.0));
        // The systems themselves, run once (their parameters agree).
        use bevy::ecs::system::RunSystemOnce;
        let mut w = World::new();
        w.insert_resource(Time::<()>::default());
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(Sfx::default());
        w.insert_resource(Player::default());
        w.insert_resource(Driving::default());
        w.insert_resource(PlayerSettings::default());
        w.insert_resource(Grip::default());
        SfxAssets::silent(&mut w);
        w.run_system_once(boards).unwrap();
        // (Each of the sounds that go on and on is given its own to play,
        // steered, once its file's loaded.)
        for (kind, _) in Loop::ALL {
            w.spawn((kind, Tuned { control: Control::new(true, 0.0, 1.0), quiet: 1.0 }));
        }
        w.run_system_once(loops).unwrap();
        w.flush();
        assert_eq!(w.query::<(&Loop, &AudioPlayer<Pcm>)>().iter(&w).count(), Loop::ALL.len());
        assert!(w.query::<&AudioPlayer<Pcm>>().iter(&w).all(|p| w.resource::<Assets<Pcm>>().get(&p.0).is_some_and(|pcm| pcm.1.is_some())));
        w.run_system_once(loops).unwrap();
    }

    #[test]
    fn a_machine_guns_shots_are_one_sound_struck_up_again_each_time() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).init_resource::<Sfx>().add_systems(Update, start);
        SfxAssets::silent(app.world_mut());
        let voices = |app: &mut App, sound: Sound| {
            let mut q = app.world_mut().query::<&Voice>();
            let strikes = |v: &Voice| v.again.as_ref().map_or(0, |a| a.1.strikes.load(Ordering::Relaxed));
            q.iter(app.world()).filter(|v| v.clip == sound as usize).map(strikes).collect::<Vec<u32>>()
        };
        // Ten shots from one place (moving a little, as whoever shoots
        // does), a few frames apart: one sound, struck up nine times more.
        for k in 0..10 {
            app.world_mut().resource_mut::<Sfx>().cue(Sound::SmgFire, Some(Vec3::new(10.0 + 0.2 * k as f32, 1.0, 0.0)), 1.0, 1.0);
            app.update();
            app.update();
        }
        assert_eq!(voices(&mut app, Sound::SmgFire), [9]);
        let mut q = app.world_mut().query::<(&Voice, &Transform)>();
        assert!(q.iter(app.world()).all(|(_, t)| (t.translation.x - 11.8).abs() < 1e-3), "it didn't go with them");
        // Someone else's, across the way: theirs is another; and the
        // player's own (heard at the listener) another again.
        app.world_mut().resource_mut::<Sfx>().cue(Sound::SmgFire, Some(Vec3::new(-10.0, 1.0, 0.0)), 1.0, 1.0);
        app.update();
        for _ in 0..2 {
            app.world_mut().resource_mut::<Sfx>().play(Sound::SmgFire);
            app.update();
        }
        let mut all = voices(&mut app, Sound::SmgFire);
        all.sort();
        assert_eq!(all, [0, 1, 9]);
        // Other sounds are played afresh each time, over themselves.
        for _ in 0..3 {
            app.world_mut().resource_mut::<Sfx>().at(Sound::Thud, Vec3::X * 5.0);
            app.update();
        }
        assert_eq!(voices(&mut app, Sound::Thud), [0, 0, 0]);
    }

    #[test]
    fn far_sounds_are_skipped_and_too_many_give_way() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).init_resource::<Sfx>().add_systems(Update, start);
        app.insert_resource(SfxAssets(vec![Handle::default(); Sound::ALL.len() + 2 * Species::COUNT]));
        let voices = |app: &mut App, clip: usize| {
            let mut q = app.world_mut().query::<&Voice>();
            q.iter(app.world()).filter(|v| clip == usize::MAX || v.clip == clip).count()
        };
        // A shot 30 m off is heard; 300 m off it isn't; nor a pigeon's coo at 150 m.
        let mut sfx = app.world_mut().resource_mut::<Sfx>();
        sfx.at(Sound::GunFire, Vec3::X * 30.0);
        sfx.at(Sound::Explosion, Vec3::X * 300.0);
        sfx.at(Sound::Coo, Vec3::Z * 150.0);
        sfx.cry(Species::Sheep, Cry::Hurt, Vec3::Z * 20.0, 1.0);
        app.update();
        assert_eq!(voices(&mut app, usize::MAX), 2);
        assert_eq!(voices(&mut app, clip_of_cry(Species::Sheep, Cry::Hurt)), 1);
        // A heap of crates landing at once: only a few thuds.
        for k in 0..20 {
            app.world_mut().resource_mut::<Sfx>().at(Sound::Thud, Vec3::X * (3.0 * k as f32));
        }
        app.update();
        assert_eq!(voices(&mut app, Sound::Thud as usize), PER_SOUND);
        // Everything at once: no more than so many in all.
        for (k, sound) in Sound::ALL.iter().enumerate() {
            app.world_mut().resource_mut::<Sfx>().at(*sound, Vec3::Y * k as f32);
        }
        app.update();
        assert_eq!(voices(&mut app, usize::MAX), VOICES);
    }
}
