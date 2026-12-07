//! The tutorial, as it's played: the world is the rooms
//! ([`crate::procedural::tutorial`]: the game starts in it, and it's among
//! the presets after), and this puts in them what the world only says
//! where to put ([`Layout`]). What's written on the signs, in letters of
//! little squares ([`lettering`]), each key named as it is just now and
//! written again when that changes ([`crate::input::worded`]); the
//! creatures in their cases, which stay as they're put
//! ([`Brain::with_show`]); the vehicles; and the target, going back and
//! forth, which counts the shots that hit it. And the rooms' own rules
//! ([`Lessons`]): the surfboard is switched on for whoever's in its room,
//! the hang glider in its room (each as the player had it, once they're
//! out again, or the world's left); and whoever's killed comes back at
//! the way into the room they'd got to, not at the start.

use bevy::prelude::*;

use crate::build::MeshBuf;
use crate::combat::{Combat, WeaponSet};
use crate::enemies::{self, Brain, CreatureAssets, CreatureRng, CreatureSet, EnemySettings, Species};
use crate::input::worded;
use crate::player::{EYE, HALF, Player, RADIUS};
use crate::physics::{Shape, Stuff};
use crate::procedural::tutorial::{CRATE, Lesson, Ride, Sign};
use crate::props::{PhysicsSet, Prop, PropAssets, Props};
use crate::sfx::{Sfx, Sound};
use crate::vehicles::{self, Kind, Vehicle, VehicleAssets};
use crate::{CollisionWorld, CurrentWorld, GameState, Level, MazeEntity, PlayerSettings};

/// The letters: each is 5 squares across and 7 down, a column to a byte
/// (the top square its lowest bit), from the space on (the 5 × 7 letters of
/// old displays).
const FONT: [[u8; 5]; 95] = [
    [0x00, 0x00, 0x00, 0x00, 0x00], [0x00, 0x00, 0x5F, 0x00, 0x00], [0x00, 0x07, 0x00, 0x07, 0x00], [0x14, 0x7F, 0x14, 0x7F, 0x14], [0x24, 0x2A, 0x7F, 0x2A, 0x12],
    [0x23, 0x13, 0x08, 0x64, 0x62], [0x36, 0x49, 0x55, 0x22, 0x50], [0x00, 0x05, 0x03, 0x00, 0x00], [0x00, 0x1C, 0x22, 0x41, 0x00], [0x00, 0x41, 0x22, 0x1C, 0x00],
    [0x14, 0x08, 0x3E, 0x08, 0x14], [0x08, 0x08, 0x3E, 0x08, 0x08], [0x00, 0x50, 0x30, 0x00, 0x00], [0x08, 0x08, 0x08, 0x08, 0x08], [0x00, 0x60, 0x60, 0x00, 0x00],
    [0x20, 0x10, 0x08, 0x04, 0x02], [0x3E, 0x51, 0x49, 0x45, 0x3E], [0x00, 0x42, 0x7F, 0x40, 0x00], [0x42, 0x61, 0x51, 0x49, 0x46], [0x21, 0x41, 0x45, 0x4B, 0x31],
    [0x18, 0x14, 0x12, 0x7F, 0x10], [0x27, 0x45, 0x45, 0x45, 0x39], [0x3C, 0x4A, 0x49, 0x49, 0x30], [0x01, 0x71, 0x09, 0x05, 0x03], [0x36, 0x49, 0x49, 0x49, 0x36],
    [0x06, 0x49, 0x49, 0x29, 0x1E], [0x00, 0x36, 0x36, 0x00, 0x00], [0x00, 0x56, 0x36, 0x00, 0x00], [0x08, 0x14, 0x22, 0x41, 0x00], [0x14, 0x14, 0x14, 0x14, 0x14],
    [0x00, 0x41, 0x22, 0x14, 0x08], [0x02, 0x01, 0x51, 0x09, 0x06], [0x32, 0x49, 0x79, 0x41, 0x3E], [0x7E, 0x11, 0x11, 0x11, 0x7E], [0x7F, 0x49, 0x49, 0x49, 0x36],
    [0x3E, 0x41, 0x41, 0x41, 0x22], [0x7F, 0x41, 0x41, 0x22, 0x1C], [0x7F, 0x49, 0x49, 0x49, 0x41], [0x7F, 0x09, 0x09, 0x09, 0x01], [0x3E, 0x41, 0x49, 0x49, 0x7A],
    [0x7F, 0x08, 0x08, 0x08, 0x7F], [0x00, 0x41, 0x7F, 0x41, 0x00], [0x20, 0x40, 0x41, 0x3F, 0x01], [0x7F, 0x08, 0x14, 0x22, 0x41], [0x7F, 0x40, 0x40, 0x40, 0x40],
    [0x7F, 0x02, 0x0C, 0x02, 0x7F], [0x7F, 0x04, 0x08, 0x10, 0x7F], [0x3E, 0x41, 0x41, 0x41, 0x3E], [0x7F, 0x09, 0x09, 0x09, 0x06], [0x3E, 0x41, 0x51, 0x21, 0x5E],
    [0x7F, 0x09, 0x19, 0x29, 0x46], [0x46, 0x49, 0x49, 0x49, 0x31], [0x01, 0x01, 0x7F, 0x01, 0x01], [0x3F, 0x40, 0x40, 0x40, 0x3F], [0x1F, 0x20, 0x40, 0x20, 0x1F],
    [0x3F, 0x40, 0x38, 0x40, 0x3F], [0x63, 0x14, 0x08, 0x14, 0x63], [0x07, 0x08, 0x70, 0x08, 0x07], [0x61, 0x51, 0x49, 0x45, 0x43], [0x00, 0x7F, 0x41, 0x41, 0x00],
    [0x02, 0x04, 0x08, 0x10, 0x20], [0x00, 0x41, 0x41, 0x7F, 0x00], [0x04, 0x02, 0x01, 0x02, 0x04], [0x40, 0x40, 0x40, 0x40, 0x40], [0x00, 0x01, 0x02, 0x04, 0x00],
    [0x20, 0x54, 0x54, 0x54, 0x78], [0x7F, 0x48, 0x44, 0x44, 0x38], [0x38, 0x44, 0x44, 0x44, 0x20], [0x38, 0x44, 0x44, 0x48, 0x7F], [0x38, 0x54, 0x54, 0x54, 0x18],
    [0x08, 0x7E, 0x09, 0x01, 0x02], [0x0C, 0x52, 0x52, 0x52, 0x3E], [0x7F, 0x08, 0x04, 0x04, 0x78], [0x00, 0x44, 0x7D, 0x40, 0x00], [0x20, 0x40, 0x44, 0x3D, 0x00],
    [0x7F, 0x10, 0x28, 0x44, 0x00], [0x00, 0x41, 0x7F, 0x40, 0x00], [0x7C, 0x04, 0x18, 0x04, 0x78], [0x7C, 0x08, 0x04, 0x04, 0x78], [0x38, 0x44, 0x44, 0x44, 0x38],
    [0x7C, 0x14, 0x14, 0x14, 0x08], [0x08, 0x14, 0x14, 0x18, 0x7C], [0x7C, 0x08, 0x04, 0x04, 0x08], [0x48, 0x54, 0x54, 0x54, 0x20], [0x04, 0x3F, 0x44, 0x40, 0x20],
    [0x3C, 0x40, 0x40, 0x20, 0x7C], [0x1C, 0x20, 0x40, 0x20, 0x1C], [0x3C, 0x40, 0x30, 0x40, 0x3C], [0x44, 0x28, 0x10, 0x28, 0x44], [0x0C, 0x50, 0x50, 0x50, 0x3C],
    [0x44, 0x64, 0x54, 0x4C, 0x44], [0x00, 0x08, 0x36, 0x41, 0x00], [0x00, 0x00, 0x7F, 0x00, 0x00], [0x00, 0x41, 0x36, 0x08, 0x00], [0x08, 0x04, 0x08, 0x10, 0x08],
];
/// A letter and the gap after it, and a line and the gap under it
/// (squares); how far in from a board's edge its writing keeps (m); and
/// the gap between its heading and what's under it (the heading's
/// squares).
const PITCH: (f32, f32) = (6.0, 10.0);
const MARGIN: f32 = 0.14;
const UNDER: f32 = 5.0;
/// The target: how long it takes to go there and back (s), and how long it
/// spins when it's hit (s).
const SWEEP: f32 = 5.0;
const SPIN: f32 = 0.5;
/// How many segments long the centipede in its case is.
const COILED: usize = 5;
/// How long a room's been without the crates it was made with before
/// they're put back (s), and how far from the player one's put (m).
const BARE: f32 = 1.5;
const CLEAR: f32 = 1.5;
/// How long one of its vehicles has been wrecked, or gone, before another's
/// parked where it was made (s).
const WRECKED: f32 = 3.0;

/// A letter's squares, for one this game's font has (others: a question
/// mark; the marks a key's name may have that it hasn't, as the nearest it
/// has).
fn glyph(c: char) -> [u8; 5] {
    let c = match c {
        '·' | '•' => '.',
        '’' | '‘' => '\'',
        '–' | '—' => '-',
        '←' => '<',
        '→' => '>',
        '↑' => '^',
        '↓' => 'v',
        other => other,
    };
    FONT[if (' '..='~').contains(&c) { c as usize - 32 } else { '?' as usize - 32 }]
}

/// `text` in lines of no more than `most` letters, broken between words
/// (a word longer than a line, wherever it has to be); its own line breaks
/// kept.
fn wrapped(text: &str, most: usize) -> Vec<String> {
    let most = most.max(1);
    let mut lines = Vec::new();
    for para in text.split('\n') {
        let mut line = String::new();
        for word in para.split_whitespace() {
            let mut word: Vec<char> = word.chars().collect();
            let len = line.chars().count();
            if len > 0 && len + 1 + word.len() > most {
                lines.push(std::mem::take(&mut line));
            } else if len > 0 {
                line.push(' ');
            }
            while word.len() > most {
                lines.push(word.drain(..most).collect());
            }
            line.extend(word);
        }
        lines.push(line);
    }
    lines
}

/// How a sign's writing is laid out: its heading's lines and the rest's,
/// and how big a square of each is (m); smaller than asked, if it takes
/// that to get it all on the board.
struct Laid {
    title: Vec<String>,
    body: Vec<String>,
    squares: (f32, f32),
}

impl Laid {
    fn new(sign: &Sign, title: &str, body: &str) -> Laid {
        let room = sign.size - Vec2::splat(2.0 * MARGIN);
        let mut shrink = 1.0;
        loop {
            let squares = (sign.letters.0 / 7.0 * shrink, sign.letters.1 / 7.0 * shrink);
            let lines = |text: &str, square: f32| if text.is_empty() { Vec::new() } else { wrapped(text, (room.x / (PITCH.0 * square)) as usize) };
            let laid = Laid { title: lines(title, squares.0), body: lines(body, squares.1), squares };
            if laid.height() <= room.y || shrink < 0.3 {
                return laid;
            }
            shrink *= 0.93;
        }
    }

    /// How high it all is (m).
    fn height(&self) -> f32 {
        let lines = |n: usize, square: f32| if n == 0 { 0.0 } else { (n as f32 * PITCH.1 - (PITCH.1 - 7.0)) * square };
        let gap = if self.title.is_empty() || self.body.is_empty() { 0.0 } else { UNDER * self.squares.0 };
        lines(self.title.len(), self.squares.0) + gap + lines(self.body.len(), self.squares.1)
    }
}

/// What's written on `sign` (`title` over `body`, as they're to be read:
/// the keys named), as a mesh of its letters' squares just off the board:
/// the heading in the middle, the rest from the left, all of it in the
/// middle of the board up and down. Each run of squares along a row is one
/// rectangle.
pub fn lettering(sign: &Sign, title: &str, body: &str) -> MeshBuf {
    let laid = Laid::new(sign, title, body);
    let mut buf = MeshBuf::default();
    let normal = sign.normal();
    let mut bar = |x: f32, y: f32, long: f32, square: f32, ink: [f32; 4]| {
        let at = |x: f32, y: f32| (sign.at + sign.right * x + sign.up * y).to_array();
        let first = buf.positions.len() as u32;
        buf.positions.extend([at(x, y - square), at(x + long, y - square), at(x + long, y), at(x, y)]);
        buf.normals.extend([normal.to_array(); 4]);
        buf.uvs.extend([[0.0, 0.0]; 4]);
        buf.colors.extend([ink; 4]);
        buf.indices.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
    };
    let mut line = |text: &str, left: f32, top: f32, square: f32, ink: [f32; 4]| {
        for (k, c) in text.chars().enumerate() {
            let columns = glyph(c);
            let x = left + k as f32 * PITCH.0 * square;
            for row in 0..7 {
                let mut col = 0;
                while col < 5 {
                    let from = col;
                    while col < 5 && columns[col] >> row & 1 == 1 {
                        col += 1;
                    }
                    if col > from {
                        bar(x + from as f32 * square, top - row as f32 * square, (col - from) as f32 * square, square, ink);
                    }
                    col += 1;
                }
            }
        }
    };
    let mut top = laid.height() * 0.5;
    let (heading, plain) = ([0.02, 0.05, 0.16, 1.0], [0.02, 0.02, 0.025, 1.0]);
    for text in &laid.title {
        let wide = (text.chars().count() as f32 * PITCH.0 - 1.0) * laid.squares.0;
        line(text, -wide * 0.5, top, laid.squares.0, heading);
        top -= PITCH.1 * laid.squares.0;
    }
    if !laid.title.is_empty() {
        top += (PITCH.1 - 7.0 - UNDER) * laid.squares.0;
    }
    for text in &laid.body {
        line(text, MARGIN - sign.size.x * 0.5, top, laid.squares.1, plain);
        top -= PITCH.1 * laid.squares.1;
    }
    buf
}

/// What a sign says, drawn: the sign, and what it read as when it was last
/// written (the keys named).
#[derive(Component)]
struct Written {
    sign: Sign,
    read: Option<(String, String)>,
}

/// The sign that counts the target's hits.
#[derive(Component)]
struct Tally;

/// The target.
#[derive(Component)]
struct Bullseye;

/// What the tutorial's rooms keep track of.
#[derive(Resource, Default)]
pub struct Lessons {
    /// Which room the player's got to (the last one they were in).
    pub room: Option<usize>,
    /// The surfboard and the hang glider as the player had them set, while
    /// a room has them switched on.
    surfboard: Option<bool>,
    glider: Option<bool>,
    /// The player was dead, last frame; and how many times they'd been
    /// killed, by then.
    dead: bool,
    deaths: u32,
    /// The target: how long it's been going (s), how many shots have hit
    /// it, and how long it's still to spin for the last (s).
    going: f32,
    pub hits: u32,
    spin: f32,
    /// How long a room made with crates to stand on has had none (s).
    bare: f32,
    /// The vehicles, in the order the rooms have them ([`Layout::rides`]):
    /// the one from each place just now, and how long it's been wrecked or
    /// gone (s).
    parked: Vec<(Entity, f32)>,
    ink: Option<Handle<StandardMaterial>>,
}

impl Lessons {
    /// The settings a room lent put back as they were.
    fn put_back(&mut self, settings: &mut ResMut<PlayerSettings>) {
        if let Some(own) = self.surfboard.take() {
            settings.surfboard = own;
        }
        if let Some(own) = self.glider.take() {
            settings.glider = own;
        }
    }

    /// How it stands, in a line (the scripted runs' log).
    pub fn standing(&self) -> String {
        let lent = [(self.surfboard.is_some(), " surfboard on"), (self.glider.is_some(), " glider on")].into_iter().filter(|(on, _)| *on).map(|(_, what)| what).collect::<String>();
        format!("room {:?} hits {}{lent}", self.room, self.hits)
    }

    /// Where the target's middle is now, between `from` and `to`.
    fn target(&self, from: Vec3, to: Vec3) -> Vec3 {
        from.lerp(to, 0.5 - 0.5 * (self.going * std::f32::consts::TAU / SWEEP).cos())
    }
}

pub struct TutorialPlugin;

impl Plugin for TutorialPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Lessons>()
            .add_systems(Update, begin.run_if(resource_exists_and_changed::<CurrentWorld>).after(crate::regenerate).before(WeaponSet))
            .add_systems(Update, (run.after(begin).after(WeaponSet).after(CreatureSet).after(PhysicsSet), write.after(begin), restock.after(begin).after(PhysicsSet), repark.after(begin).after(PhysicsSet)));
    }
}

/// The target's mesh: rings, red and white, about its middle, facing +z;
/// and the rod it hangs by.
fn bullseye(across: f32) -> MeshBuf {
    let mut buf = MeshBuf::default();
    let (red, white, steel) = ([0.75, 0.05, 0.04, 1.0], [0.9, 0.9, 0.86, 1.0], [0.1, 0.1, 0.12, 1.0]);
    const ROUND: usize = 40;
    for side in [1.0, -1.0f32] {
        for (k, share) in [1.0, 0.72, 0.44, 0.18].into_iter().enumerate() {
            let (r, z) = (across * 0.5 * share, side * (0.012 + 0.002 * k as f32));
            let first = buf.positions.len() as u32;
            buf.positions.push([0.0, 0.0, z]);
            for i in 0..ROUND {
                let turn = std::f32::consts::TAU * i as f32 / ROUND as f32;
                buf.positions.push([r * turn.cos(), r * turn.sin(), z]);
            }
            for i in 0..ROUND as u32 {
                let (a, c) = (first + 1 + i, first + 1 + (i + 1) % ROUND as u32);
                buf.indices.extend(if side > 0.0 { [first, a, c] } else { [first, c, a] });
            }
            buf.normals.extend([[0.0, 0.0, side]; ROUND + 1]);
            buf.colors.extend([if side < 0.0 { steel } else if k % 2 == 0 { red } else { white }; ROUND + 1]);
        }
    }
    // (The rod, seen from both sides.)
    let (half, top) = (0.02, across * 0.5 + 0.35);
    for side in [1.0, -1.0f32] {
        let first = buf.positions.len() as u32;
        buf.positions.extend([[-half, across * 0.45, 0.0], [half, across * 0.45, 0.0], [half, top, 0.0], [-half, top, 0.0]]);
        buf.normals.extend([[0.0, 0.0, side]; 4]);
        buf.colors.extend([steel; 4]);
        buf.indices.extend(if side > 0.0 { [first, first + 1, first + 2, first, first + 2, first + 3] } else { [first, first + 2, first + 1, first, first + 3, first + 2] });
    }
    buf.uvs = vec![[0.0, 0.0]; buf.positions.len()];
    buf
}

/// One of the tutorial's vehicles as it's made: stood at `at`, its front
/// the way `facing`.
fn parked(ride: Ride, at: Vec3, facing: Vec3, pull: &crate::procedural::pull::Field) -> Vehicle {
    let kind = match ride {
        Ride::Sedan => Kind::Sedan,
        Ride::Jeep => Kind::Jeep,
        Ride::Motorcycle => Kind::Motorcycle,
        Ride::Helicopter => Kind::Helicopter,
    };
    let rot = Quat::from_rotation_y((-facing.x).atan2(-facing.z));
    Vehicle::stood(kind, at + Vec3::Y * 0.03, rot, pull)
}

/// A new world: what a room had lent is put back; and if it's the
/// tutorial, what goes in its rooms is put there.
#[allow(clippy::too_many_arguments)]
fn begin(
    mut commands: Commands,
    current: Res<CurrentWorld>,
    mut lessons: ResMut<Lessons>,
    mut settings: ResMut<PlayerSettings>,
    world: Res<CollisionWorld>,
    (creatures, mut rng, cfg): (Option<Res<CreatureAssets>>, ResMut<CreatureRng>, Res<EnemySettings>),
    rides: Option<Res<VehicleAssets>>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
) {
    lessons.put_back(&mut settings);
    let ink = lessons.ink.take();
    *lessons = Lessons::default();
    let Some(layout) = current.tutorial() else {
        lessons.ink = ink;
        return;
    };
    let ink = ink.unwrap_or_else(|| materials.add(StandardMaterial { unlit: true, ..default() }));
    lessons.ink = Some(ink.clone());
    let written = |sign: &Sign| (MazeEntity, Written { sign: sign.clone(), read: None }, MeshMaterial3d(ink.clone()), bevy::light::NotShadowCaster, Transform::default(), Visibility::default());
    for sign in &layout.signs {
        commands.spawn(written(sign));
    }
    commands.spawn((written(&layout.target.tally), Tally));
    // The creatures, each in its case under what's said of it.
    for case in &layout.cases {
        let Some(species) = Species::named(case.name) else { continue };
        commands.spawn(written(&Sign { body: sentence(species.about()), ..case.sign.clone() }));
        let Some(assets) = &creatures else { continue };
        let over = if species == Species::Fly { 1.0 } else { 0.0 };
        let brain = Brain::new(species, case.at + Vec3::Y * (HALF + RADIUS + 0.02 + over), cfg.toughness, &mut rng.0);
        let brain = brain.with_length(COILED).with_build(cfg.stalker_plan, cfg.stalker_span).with_show(case.facing);
        enemies::spawn(&mut commands, assets, brain, &mut rng.0);
    }
    // The vehicles (each kept track of, to be parked again once it's
    // wrecked: [`repark`]).
    if let Some(assets) = &rides {
        for &(ride, at, facing) in &layout.rides {
            let e = vehicles::spawn(&mut commands, assets, parked(ride, at, facing, &world.pull), &mut rng.0);
            lessons.parked.push((e, 0.0));
        }
    }
    // The target.
    let target = &layout.target;
    let mesh = meshes.add(crate::models::into_mesh(bullseye(target.across)));
    commands.spawn((MazeEntity, Bullseye, Mesh3d(mesh), MeshMaterial3d(ink), bevy::light::NotShadowCaster, Transform::from_translation(target.from)));
}

/// `about` as a sentence: begun with a capital, ended with a full stop.
fn sentence(about: &str) -> String {
    let mut letters = about.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).chain(['.']).collect(),
        None => String::new(),
    }
}

/// Each sign written, the first time and whenever what it says reads
/// otherwise (a key's changed, or what's played with has).
fn write(
    mut commands: Commands,
    lessons: Res<Lessons>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut signs: Query<(Entity, &mut Written, Has<Tally>)>,
    mut last: Local<Option<(u32, u32)>>,
) {
    // (With the keys called what they were and the hits as many as the last
    // time, every sign that's been written reads as it did: only one that
    // hasn't been is.)
    let now = Some((crate::input::called_anew(), lessons.hits));
    let same = std::mem::replace(&mut *last, now) == now;
    for (entity, mut written, tally) in &mut signs {
        if same && written.read.is_some() {
            continue;
        }
        let title = if tally { format!("Hits: {}", lessons.hits) } else { worded(&written.sign.title) };
        let read = (title, worded(&written.sign.body));
        if written.read.as_ref() == Some(&read) {
            continue;
        }
        let mesh = meshes.add(crate::models::into_mesh(lettering(&written.sign, &read.0, &read.1)));
        commands.entity(entity).insert(Mesh3d(mesh));
        written.read = Some(read);
    }
}

/// The rooms' rules, and the target.
#[allow(clippy::too_many_arguments)]
fn run(
    time: Res<Time>,
    game: Res<GameState>,
    current: Option<Res<CurrentWorld>>,
    mut lessons: ResMut<Lessons>,
    mut settings: ResMut<PlayerSettings>,
    mut player: ResMut<Player>,
    combat: Res<Combat>,
    mut world: ResMut<CollisionWorld>,
    mut sfx: ResMut<Sfx>,
    mut target: Query<&mut Transform, With<Bullseye>>,
) {
    let Some(layout) = current.as_ref().and_then(|c| c.tutorial()) else { return };
    // Which room they're in; and back from the dead, to the way into the
    // one they'd got to: having lain there a while, or at once (killed in
    // a seat, or with no body to lie there: the game's put them back at
    // the start, just now).
    let killed = combat.deaths > std::mem::replace(&mut lessons.deaths, combat.deaths);
    let risen = (std::mem::replace(&mut lessons.dead, player.dead) || killed) && !player.dead;
    if let (true, Some(room)) = (risen, lessons.room) {
        player.place(layout.areas[room].entry + Vec3::Y * (HALF + RADIUS + EYE + 0.02), Vec3::NEG_Z);
    }
    let inside = layout.areas.iter().position(|a| a.contains(player.pos));
    if !player.dead && inside.is_some() && inside != lessons.room {
        lessons.room = inside;
    }
    // What the room they're in switches on (theirs to have as it was, out
    // of it).
    let lesson = inside.map_or(Lesson::Plain, |k| layout.areas[k].lesson);
    match (lesson == Lesson::Surfboard, lessons.surfboard) {
        (true, None) => {
            lessons.surfboard = Some(settings.surfboard);
            settings.surfboard = true;
        }
        (false, Some(own)) => {
            lessons.surfboard = None;
            settings.surfboard = own;
        }
        _ => {}
    }
    match (lesson == Lesson::Glider, lessons.glider) {
        (true, None) => {
            lessons.glider = Some(settings.glider);
            settings.glider = true;
        }
        (false, Some(own)) => {
            lessons.glider = None;
            settings.glider = own;
        }
        _ => {}
    }
    if !game.simulating() {
        return;
    }
    // The target, back and forth; a shot that goes through it (with
    // nothing in its way) counts, and spins it: the shot as it really goes,
    // on through the warps it goes into, each stretch of it where it is.
    let dt = time.delta_secs();
    lessons.going += dt;
    lessons.spin = (lessons.spin - dt).max(0.0);
    let (at, facing) = (lessons.target(layout.target.from, layout.target.to), layout.target.facing);
    if combat.since_shot == 0.0 && settings.weapon.hitscan() {
        let (eye, aim) = player.sight();
        let legs = world.warps.legs(eye, eye + aim * crate::combat::RANGE);
        let hit = legs.iter().any(|leg| {
            let aim = leg.dir();
            let along = (at - leg.from).dot(facing) / aim.dot(facing);
            let through = leg.from + aim * along;
            let on = aim.dot(facing) < -1e-3 && along > 0.0 && along <= leg.length() && through.distance(at) <= layout.target.across * 0.5;
            on && world.ray(leg.from, through).is_none()
        });
        if hit {
            lessons.hits += 1;
            lessons.spin = SPIN;
            sfx.at(Sound::Headshot, at);
        }
    }
    let turn = std::f32::consts::TAU * (1.0 - lessons.spin / SPIN);
    for mut tf in &mut target {
        (tf.translation, tf.rotation) = (at, Quat::from_rotation_arc(Vec3::Z, facing) * Quat::from_rotation_y(turn));
    }
}

/// A room whose way on takes a crate to stand on is never left without
/// one: with none whole in it (shot to bits, or thrown out of it), those
/// it was made with are put back where they stood, a moment after the
/// last went (but for one the player's stood where it goes).
#[allow(clippy::too_many_arguments)]
fn restock(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    current: Option<Res<CurrentWorld>>,
    mut lessons: ResMut<Lessons>,
    player: Res<Player>,
    crates: Query<(&Prop, &Transform)>,
    (assets, mut meshes, mut props): (Option<Res<PropAssets>>, ResMut<Assets<Mesh>>, ResMut<Props>),
) {
    let Some(Level::Procedural(w)) = current.as_ref().map(|c| &c.level) else { return };
    let (Some(layout), Some(assets)) = (w.tutorial.as_deref(), assets) else { return };
    if !game.simulating() {
        return;
    }
    // (Whole: a crate's bits may be as long as it was, one way.)
    let stood_on = |shape: Shape, stuff: Stuff| stuff == Stuff::Crate && matches!(shape, Shape::Box(b) if (b - CRATE).abs().max_element() < 1e-3);
    let mut gone: Vec<&crate::structures::Piece> = Vec::new();
    for area in &layout.areas {
        let own = || w.build.pieces.iter().filter(|p| area.contains(p.pos) && stood_on(p.shape, p.stuff));
        if own().next().is_some() && !crates.iter().any(|(c, tf)| area.contains(tf.translation) && stood_on(c.shape, c.stuff)) {
            gone.extend(own());
        }
    }
    // (A new world's are put in a frame or two after it's made: not gone.)
    lessons.bare = if gone.is_empty() { 0.0 } else { lessons.bare + time.delta_secs().min(0.1) };
    if lessons.bare < BARE {
        return;
    }
    lessons.bare = 0.0;
    for p in gone.into_iter().filter(|p| p.pos.distance(player.pos) > CLEAR) {
        crate::props::spawn_crate(&mut commands, &assets, &mut meshes, &mut props, p.pos, p.rot, CRATE);
    }
}

/// The ways on that take a vehicle are never left without theirs: each the
/// tutorial made that's been wrecked (blown up: a burnt wreck, or in
/// pieces), or is gone from the world some other way (fallen out of it,
/// taken out), is made again where it was a few seconds after, once
/// there's room: no vehicle or wreck standing there (its own neither),
/// and the player not in the way. One that's whole is left wherever it's
/// been driven.
#[allow(clippy::too_many_arguments)]
fn repark(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    current: Option<Res<CurrentWorld>>,
    mut lessons: ResMut<Lessons>,
    (player, world): (Res<Player>, Res<CollisionWorld>),
    (assets, mut rng): (Option<Res<VehicleAssets>>, ResMut<CreatureRng>),
    rides: Query<&vehicles::Ride>,
) {
    let (Some(layout), Some(assets)) = (current.as_ref().and_then(|c| c.tutorial()), assets) else { return };
    if !game.simulating() {
        return;
    }
    let dt = time.delta_secs().min(0.1);
    for (&(ride, at, facing), (held, gone)) in layout.rides.iter().zip(&mut lessons.parked) {
        if rides.get(*held).is_ok_and(|r| r.wrecked.is_none()) {
            *gone = 0.0;
            continue;
        }
        *gone += dt;
        if *gone < WRECKED {
            continue;
        }
        let v = parked(ride, at, facing, &world.pull);
        if rides.iter().any(|r| vehicles::crowded(&v, &r.v, vehicles::PARK_GAP)) || v.boxes().any(|b| !player.clear_of(&b)) {
            continue;
        }
        (*held, *gone) = (vehicles::spawn(&mut commands, &assets, v, &mut rng.0), 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::procedural::tutorial::{Layout, SPECIMENS};
    use bevy::ecs::system::RunSystemOnce;

    fn layout() -> Layout {
        *crate::procedural::Preset::Tutorial.generate().unwrap().tutorial.unwrap()
    }

    #[test]
    fn every_kind_of_creature_has_its_case() {
        let named: Vec<Species> = SPECIMENS.iter().map(|n| Species::named(n).unwrap_or_else(|| panic!("no {n}"))).collect();
        for species in Species::ALL {
            assert_eq!(named.iter().filter(|s| **s == species).count(), 1, "{species:?}");
        }
    }

    #[test]
    fn a_sign_is_written_once_and_the_tally_again_at_each_hit() {
        let layout = layout();
        let mut app = App::new();
        app.init_resource::<Lessons>().init_resource::<Assets<Mesh>>().add_systems(Update, write);
        let sign = app.world_mut().spawn(Written { sign: layout.signs[0].clone(), read: None }).id();
        let tally = app.world_mut().spawn((Written { sign: layout.target.tally.clone(), read: None }, Tally)).id();
        let meshes = |app: &App| [sign, tally].map(|e| app.world().get::<Mesh3d>(e).map(|m| m.0.clone()));
        app.update();
        let first = meshes(&app);
        assert!(first.iter().all(|m| m.is_some()));
        assert_eq!(app.world().get::<Written>(tally).unwrap().read.as_ref().unwrap().0, "Hits: 0");
        // Nothing's changed: neither is written again.
        app.update();
        assert_eq!(meshes(&app), first);
        // A hit: the tally says so, the other's left.
        app.world_mut().resource_mut::<Lessons>().hits = 3;
        app.update();
        let after = meshes(&app);
        assert!(after[0] == first[0] && after[1] != first[1], "{after:?} after {first:?}");
        assert_eq!(app.world().get::<Written>(tally).unwrap().read.as_ref().unwrap().0, "Hits: 3");
        // One put up later is written then.
        let late = app.world_mut().spawn(Written { sign: layout.signs[1].clone(), read: None }).id();
        app.update();
        assert!(app.world().get::<Mesh3d>(late).is_some() && meshes(&app) == after);
    }

    #[test]
    fn what_the_signs_say_fits_on_them_at_the_size_asked() {
        // With the keys as the game has them: nothing made smaller to fit,
        // every action named in braces a real one, and every line within
        // the board.
        let layout = layout();
        let cases = layout.cases.iter().map(|c| Sign { body: sentence(Species::named(c.name).unwrap().about()), ..c.sign.clone() });
        for sign in layout.signs.iter().cloned().chain(cases).chain([layout.target.tally.clone()]) {
            let (title, body) = (worded(&sign.title), worded(&sign.body));
            assert!(!title.contains('{') && !body.contains('{') && !body.contains("(nothing)"), "{title}: {body}");
            let laid = Laid::new(&sign, &title, &body);
            assert!((laid.squares.1 - sign.letters.1 / 7.0).abs() < 1e-6, "{title}: made smaller to fit");
            assert!(laid.height() <= sign.size.y - 2.0 * MARGIN + 1e-4, "{title}");
            let buf = lettering(&sign, &title, &body);
            assert!(!buf.positions.is_empty() && buf.indices.len() == buf.positions.len() / 4 * 6);
            for p in &buf.positions {
                let d = Vec3::from_array(*p) - sign.at;
                assert!(d.dot(sign.right).abs() <= sign.size.x * 0.5 - MARGIN + 1e-3 && d.dot(sign.up).abs() <= sign.size.y * 0.5 - MARGIN + 1e-3, "{title}: off the board");
                assert!(d.dot(sign.normal()).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn letters_are_squares_in_runs_and_lines_break_between_words() {
        assert_eq!(wrapped("one two three", 7), ["one two", "three"]);
        assert_eq!(wrapped("a\n\nlongerword", 6), ["a", "", "longer", "word"]);
        // An "L": its upright, 7 squares one over another (one to a row),
        // and its foot, the bottom row's run.
        let sign = Sign { at: Vec3::ZERO, right: Vec3::X, up: Vec3::Y, size: Vec2::new(2.0, 2.0), title: String::new(), body: String::new(), letters: (0.7, 0.7) };
        let buf = lettering(&sign, "L", "");
        assert_eq!(buf.positions.len() / 4, 7);
        let wide: Vec<f32> = buf.positions.chunks(4).map(|q| q[1][0] - q[0][0]).collect();
        assert!(wide[..6].iter().all(|w| (w - 0.1).abs() < 1e-5) && (wide[6] - 0.5).abs() < 1e-5, "{wide:?}");
        // (Facing the way the sign does.)
        let (a, b, c) = (Vec3::from_array(buf.positions[0]), Vec3::from_array(buf.positions[1]), Vec3::from_array(buf.positions[2]));
        assert!((b - a).cross(c - a).dot(sign.normal()) > 0.0);
        // A mark the font hasn't is a question mark.
        assert_eq!(glyph('é'), glyph('?'));
    }

    #[test]
    fn whoever_is_killed_comes_back_at_the_way_into_their_room_lain_dead_or_not() {
        // Killed in a seat, or with the models off (M), nobody lies dead:
        // the game puts the player back at the world's start at once, and
        // the tutorial, which went by the body getting up, left them there,
        // six rooms and 250 m back from the hang glider's drop.
        let world = crate::procedural::Preset::Tutorial.generate().unwrap();
        let (start, layout) = (world.nav.nodes[world.start as usize], world.tutorial.clone().unwrap());
        let room = layout.areas.iter().position(|a| a.lesson == Lesson::Glider).unwrap();
        let stood = |at: Vec3| at + Vec3::Y * (HALF + RADIUS + 0.02);
        let entry = stood(layout.areas[room].entry);
        let mut w = World::new();
        w.insert_resource(CurrentWorld { level: Level::Procedural(Box::new(world)), settings: default(), generation_ms: 0.0, triangles: 0, vertices: 0 });
        w.insert_resource(Time::<()>::default());
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.init_resource::<Lessons>();
        w.init_resource::<PlayerSettings>();
        w.init_resource::<Player>();
        w.init_resource::<Combat>();
        w.init_resource::<CollisionWorld>();
        w.init_resource::<Sfx>();
        let run = w.register_system(run);
        let frame = |w: &mut World, at: Option<Vec3>, dead: bool, deaths: u32| {
            let mut p = w.resource_mut::<Player>();
            (p.pos, p.dead) = (at.unwrap_or(p.pos), dead);
            w.resource_mut::<Combat>().deaths = deaths;
            w.run_system(run).unwrap();
            w.resource::<Player>().pos
        };
        // (A world just made, the last one's deaths not yet forgotten, nor
        // once they are: no one's sent anywhere.)
        let on = stood(start) - Vec3::Z * 5.0;
        assert!(frame(&mut w, Some(on), false, 3).distance(on) < 1e-3);
        assert_eq!(w.resource::<Lessons>().room, Some(0));
        assert!(frame(&mut w, None, false, 0).distance(on) < 1e-3);
        // In the glider's room, killed and put back at the start in the
        // same frame: back at the way into the room.
        frame(&mut w, Some(entry - Vec3::Z * 3.0), false, 0);
        assert_eq!(w.resource::<Lessons>().room, Some(room));
        assert!(frame(&mut w, Some(stood(start)), false, 1).distance(entry) < 1e-3);
        assert!(frame(&mut w, Some(entry - Vec3::Z * 3.0), false, 1).distance(entry - Vec3::Z * 3.0) < 1e-3);
        // Killed and lain dead a while: there once they're up, not before.
        let fell = entry - Vec3::Z * 8.0;
        assert!(frame(&mut w, Some(fell), true, 2).distance(fell) < 1e-3);
        assert!(frame(&mut w, None, true, 2).distance(fell) < 1e-3);
        assert!(frame(&mut w, Some(stood(start)), false, 2).distance(entry) < 1e-3);
    }

    #[test]
    fn the_crates_room_is_given_its_crates_back_once_none_is_left() {
        // Its crates could all be shot to bits (five pistol shots each), or
        // thrown out through the way on, and that was that: the way out's
        // too high to jump to, with nothing left to stand on.
        let world = crate::procedural::Preset::Tutorial.generate().unwrap();
        let room = world.tutorial.as_ref().unwrap().areas.iter().find(|a| a.name == "Crates").unwrap().clone();
        let own: Vec<Vec3> = world.build.pieces.iter().filter(|p| room.contains(p.pos) && (p.shape.size() - CRATE).abs() < 1e-3).map(|p| p.pos).collect();
        assert_eq!(own.len(), 4);
        let mut w = World::new();
        w.insert_resource(CurrentWorld { level: Level::Procedural(Box::new(world)), settings: default(), generation_ms: 0.0, triangles: 0, vertices: 0 });
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(100));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.init_resource::<Lessons>();
        w.init_resource::<Player>();
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(PropAssets::blank());
        w.init_resource::<Props>();
        let restock = w.register_system(restock);
        // (The whole crates in the room, after so many frames of a tenth of
        // a second.)
        let after = |w: &mut World, frames: usize| {
            for _ in 0..frames {
                w.run_system(restock).unwrap();
            }
            let mut crates = w.query::<(Entity, &Prop, &Transform)>();
            crates.iter(w).filter(|(_, c, tf)| room.contains(tf.translation) && c.shape == Shape::Box(Vec3::splat(CRATE))).map(|(e, ..)| e).collect::<Vec<_>>()
        };
        // None in it (as a world just made has none for a frame or two):
        // not at once, and then all of them, once.
        assert_eq!(after(&mut w, 10).len(), 0);
        assert_eq!(after(&mut w, 10).len(), 4);
        let crates = after(&mut w, 40);
        assert_eq!(crates.len(), 4);
        // With one left there's a way out: none's put back.
        for e in &crates[1..] {
            w.despawn(*e);
        }
        assert_eq!(after(&mut w, 40), crates[..1]);
        // (A bit of one, as long as a crate one way, isn't one.)
        let (bit, at) = (Shape::Box(Vec3::new(CRATE, 0.2, 0.3)), own[1]);
        w.run_system_once(move |mut c: Commands, a: Res<PropAssets>, mut m: ResMut<Assets<Mesh>>, mut p: ResMut<Props>| {
            crate::props::spawn(&mut c, &a, &mut m, &mut p, bit, Stuff::Crate, at, Quat::IDENTITY);
        })
        .unwrap();
        // That one thrown out of the room: the four again; and with the
        // player stood where one goes, the others.
        w.get_mut::<Transform>(crates[0]).unwrap().translation.z = room.lo.z - 5.0;
        let crates = after(&mut w, 20);
        assert_eq!(crates.len(), 4);
        for e in crates {
            w.despawn(e);
        }
        w.resource_mut::<Player>().pos = own[0] + Vec3::Y * 0.5;
        assert_eq!(after(&mut w, 20).len(), 3);
    }

    #[test]
    fn a_vehicle_of_the_tutorials_wrecked_or_gone_is_parked_again_where_it_was_made() {
        // The gap takes a vehicle to get over and the column a helicopter
        // to get up, and one blown up (most are in pieces at once), burnt
        // out or taken out of the world was never made again: with the
        // helicopter wrecked, or the other three, there was no way on.
        let world = crate::procedural::Preset::Tutorial.generate().unwrap();
        let mut w = World::new();
        w.insert_resource(CurrentWorld { level: Level::Procedural(Box::new(world)), settings: default(), generation_ms: 0.0, triangles: 0, vertices: 0 });
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(100));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.init_resource::<Lessons>();
        w.init_resource::<Player>();
        w.init_resource::<PlayerSettings>();
        w.init_resource::<EnemySettings>();
        w.init_resource::<CollisionWorld>();
        w.insert_resource(CreatureRng(crate::maze::Rng::new(1)));
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(Assets::<StandardMaterial>::default());
        w.insert_resource(VehicleAssets::blank());
        // (Made as the game makes them.)
        w.run_system_once(begin).unwrap();
        let repark = w.register_system(repark);
        // (Every vehicle there is after so many frames of a tenth of a
        // second, wrecks and all: which, what kind, where, and whether
        // it's whole.)
        let after = |w: &mut World, frames: usize| {
            for _ in 0..frames {
                w.run_system(repark).unwrap();
            }
            let mut rides = w.query::<(Entity, &vehicles::Ride)>();
            rides.iter(w).map(|(e, r)| (e, r.v.kind, r.v.pos, r.wrecked.is_none())).collect::<Vec<_>>()
        };
        let made = after(&mut w, 50);
        assert_eq!(made.iter().map(|m| m.1).collect::<Vec<_>>(), [Kind::Sedan, Kind::Motorcycle, Kind::Jeep, Kind::Helicopter]);
        let [sedan, motorcycle, jeep, helicopter] = made[..] else { unreachable!() };
        let of = |all: &[(Entity, Kind, Vec3, bool)], kind: Kind| all.iter().filter(|m| m.1 == kind && m.3).map(|m| (m.0, m.2)).collect::<Vec<_>>();
        let put = |w: &mut World, e: Entity, at: Vec3| w.get_mut::<vehicles::Ride>(e).unwrap().v.pos = at;
        // Driven off, whole: left where it is, and none made in its place.
        let off = sedan.2 + Vec3::new(0.0, 0.0, -30.0);
        put(&mut w, sedan.0, off);
        assert_eq!(after(&mut w, 50), [(sedan.0, Kind::Sedan, off, true), motorcycle, jeep, helicopter]);
        // Burnt out where it stood: none on top of its wreck, however long
        // that's there; another once it's out of the way (thrown, or fallen
        // apart), where the first was made.
        w.get_mut::<vehicles::Ride>(jeep.0).unwrap().wrecked = Some(1.0);
        assert_eq!(of(&after(&mut w, 50), Kind::Jeep), []);
        put(&mut w, jeep.0, jeep.2 + Vec3::new(0.0, 0.0, -30.0));
        let all = after(&mut w, 1);
        assert!(all.len() == 5 && matches!(of(&all, Kind::Jeep)[..], [(e, at)] if e != jeep.0 && at == jeep.2), "{all:?}");
        // In pieces (gone from the world): not at once, then one, once.
        // Nor on top of another vehicle that's stood there since.
        w.despawn(motorcycle.0);
        put(&mut w, sedan.0, motorcycle.2);
        assert_eq!(of(&after(&mut w, 20), Kind::Motorcycle), []);
        assert_eq!(of(&after(&mut w, 30), Kind::Motorcycle), []);
        put(&mut w, sedan.0, off);
        let all = after(&mut w, 1);
        let [(again, at)] = of(&all, Kind::Motorcycle)[..] else { panic!("{all:?}") };
        assert!(all.len() == 5 && at == motorcycle.2);
        // That one driven off in its turn is as the first was: left. Wrecked
        // in its turn, it's the one seen to.
        put(&mut w, again, off + Vec3::X * 6.0);
        assert_eq!(of(&after(&mut w, 50), Kind::Motorcycle), [(again, off + Vec3::X * 6.0)]);
        w.despawn(again);
        assert_eq!(of(&after(&mut w, 20), Kind::Motorcycle), []);
        assert!(matches!(of(&after(&mut w, 15), Kind::Motorcycle)[..], [(_, at)] if at == motorcycle.2));
        // Never on top of the player; and nothing's made while the
        // simulation's paused.
        w.despawn(helicopter.0);
        w.resource_mut::<Player>().pos = helicopter.2 + Vec3::Y * 1.0;
        assert_eq!(of(&after(&mut w, 50), Kind::Helicopter), []);
        w.resource_mut::<Player>().pos = Vec3::ZERO;
        w.resource_mut::<GameState>().frozen = true;
        assert_eq!(of(&after(&mut w, 50), Kind::Helicopter), []);
        w.resource_mut::<GameState>().frozen = false;
        assert!(matches!(of(&after(&mut w, 1), Kind::Helicopter)[..], [(_, at)] if at == helicopter.2));
        assert_eq!(of(&after(&mut w, 50), Kind::Sedan), [(sedan.0, off)]);
    }

    #[test]
    fn the_target_goes_from_end_to_end_and_back() {
        let mut lessons = Lessons::default();
        let (from, to) = (Vec3::ZERO, Vec3::X * 6.0);
        assert_eq!(lessons.target(from, to), from);
        lessons.going = SWEEP * 0.5;
        assert!(lessons.target(from, to).distance(to) < 1e-4);
        lessons.going = SWEEP;
        assert!(lessons.target(from, to).distance(from) < 1e-4);
    }

    #[test]
    fn a_shot_counts_where_it_really_goes_into_a_warp_short_of_the_target_or_out_of_one_at_it() {
        // A hit was the sight's line reaching the target with nothing solid
        // on the way, by a ray that stops at a warp's open end and sees
        // nothing there: a shot into a warp stood in front of the target,
        // which comes out wherever the other end is, counted as a hit, and
        // one that came out of a warp straight at the target didn't.
        use crate::combat::door;
        use crate::procedural::warp::Warps;
        let world = crate::procedural::Preset::Tutorial.generate().unwrap();
        let target = world.tutorial.clone().unwrap().target;
        let mut w = World::new();
        w.insert_resource(CurrentWorld { level: Level::Procedural(Box::new(world)), settings: default(), generation_ms: 0.0, triangles: 0, vertices: 0 });
        w.insert_resource(Time::<()>::default());
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.init_resource::<Lessons>();
        w.init_resource::<PlayerSettings>();
        w.init_resource::<Player>();
        w.init_resource::<Combat>();
        w.init_resource::<CollisionWorld>();
        w.init_resource::<Sfx>();
        assert!(w.resource::<PlayerSettings>().weapon.hitscan());
        let run = w.register_system(run);
        let (at, facing) = (w.resource::<Lessons>().target(target.from, target.to), target.facing);
        // (A shot from `eye` straight against the way the target faces, with
        // these warps about: how many hits it's counted as.)
        let mut shot = |eye: Vec3, warps: Warps| {
            let mut p = w.resource_mut::<Player>();
            (p.yaw, p.pitch) = (facing.x.atan2(facing.z), 0.0);
            p.pos = eye - (p.eye() - p.pos);
            let (from, aim) = p.sight();
            assert!(from.distance(eye) < 1e-4 && aim.distance(-facing) < 1e-4, "{from} {aim}");
            w.resource_mut::<CollisionWorld>().warps = warps;
            w.resource_mut::<Combat>().since_shot = 0.0;
            let before = w.resource::<Lessons>().hits;
            w.run_system(run).unwrap();
            w.resource::<Lessons>().hits - before
        };
        let (front, aloft) = (at + facing * 6.0, at + Vec3::Y * 40.0);
        assert_eq!(shot(front, Warps::default()), 1, "straight at it from in front");
        assert_eq!(shot(aloft + facing * 6.0, Warps::default()), 0, "40 m over it");
        // An end half-way to the target, the other 40 m up: the shot into it
        // goes off up there.
        let away = Warps::with_pairs(&[(door(at + facing * 3.0, facing), door(aloft, facing))]);
        assert_eq!(shot(front, away), 0, "into a warp in front of it");
        // And the other way about: shot into up there, it comes out in front
        // of the target and goes through it.
        let onto = Warps::with_pairs(&[(door(aloft + facing * 3.0, facing), door(at + facing * 3.0, -facing))]);
        assert_eq!(shot(aloft + facing * 6.0, onto), 1, "out of a warp at it");
        // (Out of a warp facing away from it, it doesn't.)
        let off = Warps::with_pairs(&[(door(aloft + facing * 3.0, facing), door(at + facing * 3.0, facing))]);
        assert_eq!(shot(aloft + facing * 6.0, off), 0, "out of a warp away from it");
    }
}
