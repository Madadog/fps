//! Pictures for the spawn menu ([`crate::ui`]). The creatures (each tinted
//! kind in each side's look, the rest once), the cube, the physics shapes,
//! the vehicles, the structures (a small one of each) and the pieces of
//! the world are drawn from their models once at startup into one
//! atlas, by a camera of their own on a layer of their own, with a light of
//! its own and nothing behind them: each model turned to be seen from in
//! front, to one side and above, and fitted to its square. Once what's been
//! drawn is read back and has every one of them in it, the camera and the
//! models go, and nothing's drawn into it again. It's read back a moment
//! after it's set up, then again after longer and longer waits (the first
//! drawing can wait on shaders being made); after a minute it's taken as it
//! is and the studio put away all the same. The rest have pictures of
//! their own: the pickups' for the weapons, ammunition and health, icons
//! for the tools.

use std::collections::HashMap;

use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{ClearColorConfig, RenderTarget, ScalingMode};
use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::window::screenshot::{Screenshot, ScreenshotCaptured};

use crate::enemies::{Side, Species};
use crate::models::ModelAssets;
use crate::physics::{Joint, Shape, Stuff};
use crate::procedural::Mat;
use crate::procedural::additions::{Addition, Plan};
use crate::procedural::kits::Kit;
use crate::props::PropAssets;
use crate::rooms::Fit;
use crate::spawn::{Brush, PropKind, SpawnSettings, Spawnable, Structure};
use crate::structures::{self, Build, Piece};
use crate::vehicles::{Kind, VehicleAssets};
use crate::MazeAssets;

pub struct ThumbsPlugin;

impl Plugin for ThumbsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Thumbs>().add_systems(Update, studio);
    }
}

/// The studio's render layer; how big a picture is in the atlas (px), and
/// how many to a row; how big a square is in the studio (m), what share of
/// it a model fills, and where the studio is.
const LAYER: usize = 9;
const CELL: u32 = 128;
const COLUMNS: u32 = 8;
const SQUARE: f32 = 2.0;
const FILL: f32 = 0.86;
const AT: Vec3 = Vec3::new(0.0, -5000.0, 0.0);
/// How a model's turned to be seen: its front to the camera and round to
/// one side, tipped back to show its top.
const YAW: f32 = std::f32::consts::PI - 0.62;
const PITCH: f32 = 0.42;
/// Frames to wait for what's been spawned to have its bounds; then (in
/// seconds, as the clock on the wall goes) how long until it's first read
/// back, the longest wait between reads, and when to stop trying.
const SETTLE: u32 = 3;
const FIRST: f32 = 0.2;
const LONGEST: f32 = 4.0;
const GIVE_UP: f32 = 60.0;

/// The colours the creatures that take sides are drawn in: an enemy's, an
/// ally's, and (for those on no side, each in a colour of its own) one of
/// theirs.
pub const LOOKS: [usize; 3] = [0, 1, 4];

/// What a picture in the atlas is of: a creature (in a colour of
/// [`crate::enemies::COLORS`]), the cube, a physics shape, a vehicle,
/// something built of props, a piece of the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Model {
    Creature(Species, usize),
    Cube,
    Prop(PropKind),
    Vehicle(Kind),
    Structure(Structure),
    Addition(Addition),
    Kit(Kit),
}

/// Where a kind's picture is: in the atlas, or a pickup's picture or an
/// icon (by file name, in `pickups` and `icons`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Picture {
    Model(Model),
    Pickup(&'static str),
    Icon(&'static str),
}

/// The colour (of [`LOOKS`]) a creature on `side` is drawn in.
pub fn look_of(side: Side) -> usize {
    match side {
        Side::Enemy => LOOKS[0],
        Side::Ally => LOOKS[1],
        Side::None | Side::Neutral => LOOKS[2],
    }
}

/// The picture of `kind` (a creature as it looks on `side`).
pub fn picture(kind: Spawnable, side: Side) -> Picture {
    match kind {
        Spawnable::Cube => Picture::Model(Model::Cube),
        Spawnable::Creature(s) => Picture::Model(Model::Creature(s, if s.tinted() { look_of(side) } else { 0 })),
        Spawnable::Vehicle(k) => Picture::Model(Model::Vehicle(k)),
        Spawnable::Prop(p) => Picture::Model(Model::Prop(p)),
        Spawnable::Loot(loot) => Picture::Pickup(loot.file()),
        Spawnable::Joint(joint) => Picture::Icon(match joint {
            Joint::Weld => "weld",
            Joint::Hinge => "hinge",
            Joint::Motor => "motor",
            Joint::Ball => "ball_joint",
            Joint::Slider => "slider",
            Joint::Rope => "rope",
            Joint::Spring => "spring",
        }),
        Spawnable::Unjoin => Picture::Icon("unjoin"),
        Spawnable::Possess => Picture::Icon("possess"),
        Spawnable::Grapple => Picture::Icon("grapple"),
        Spawnable::Blink => Picture::Icon("blink"),
        Spawnable::Structure(structure) => Picture::Model(Model::Structure(structure)),
        Spawnable::Addition(piece) => Picture::Model(Model::Addition(piece)),
        Spawnable::Erase => Picture::Icon("erase"),
        Spawnable::Move => Picture::Icon("move"),
        Spawnable::Paint => Picture::Icon("paint"),
        Spawnable::Mend => Picture::Icon("mend"),
        Spawnable::Kit(kit) => Picture::Model(Model::Kit(kit)),
        Spawnable::Blueprint => Picture::Icon("blueprint"),
        Spawnable::Brush(brush) => Picture::Icon(match brush {
            Brush::Raise => "raise",
            Brush::Lower => "lower",
            Brush::Flatten => "flatten",
            Brush::Smooth => "smooth",
        }),
        Spawnable::Cut => Picture::Icon("cut"),
        Spawnable::Fit(tool) => Picture::Icon(match tool {
            Fit::Room => "room",
            Fit::Wall => "room_wall",
            Fit::Stairs => "room_stairs",
            Fit::Doorway => "doorway",
            Fit::Window => "window",
            Fit::Remove => "knock_out",
        }),
        Spawnable::Warp => Picture::Icon("warp"),
        Spawnable::Remove => Picture::Icon("remove"),
    }
}

/// A small one of `structure`, to draw a picture of: for the pendulums,
/// with their ropes and something to hang from as well (pieces only for
/// the picture).
fn small(structure: Structure) -> Build {
    let s = SpawnSettings { wide: 3, high: 5, block: 0.5, many: 7, long: 1.1, ..default() };
    let stuff = s.stuff;
    match structure {
        Structure::Bridge => structures::bridge(Vec3::new(-1.8, 0.0, 0.0), Vec3::new(1.8, 0.0, 0.0), 8, 1.3, 0.08, stuff),
        Structure::Pendulums => {
            let top = Vec3::Y * 2.0;
            let mut built = structure.build(&s, top, 0.0, &mut crate::maze::Rng::new(1));
            let piece = |shape: Shape, stuff: Stuff, pos: Vec3| Piece { shape, stuff, pos, rot: Quat::IDENTITY, asleep: true };
            let ropes: Vec<Piece> = built.links.iter().map(|l| piece(Shape::Cylinder(0.02, l.a.point.distance(l.b.point)), Stuff::Steel, (l.a.point + l.b.point) * 0.5)).collect();
            built.pieces.extend(ropes);
            built.pieces.push(piece(Shape::Box(Vec3::new(2.2, 0.12, 0.3)), stuff, top + Vec3::Y * 0.06));
            built
        }
        Structure::Heap => structures::heap(Vec3::ZERO, s.many, s.block, 0.0, stuff, &mut crate::maze::Rng::new(3)),
        Structure::Tower => structures::stack(Vec3::ZERO, 2, 6, s.block, Stuff::Crate, 0.0),
        _ => structure.build(&s, Vec3::ZERO, 0.0, &mut crate::maze::Rng::new(1)),
    }
}

/// A piece of the world as its picture shows it: how big, and of what;
/// its low end (a slope's, the stairs') to the front.
fn sample(kind: Addition) -> Plan {
    let (size, mat) = match kind {
        Addition::Block => (Vec3::new(2.0, 2.0, 2.0), Mat::Stone),
        Addition::Wall => (Vec3::new(3.6, 2.4, 1.0), Mat::Brick),
        Addition::Doorway => (Vec3::new(3.6, 3.0, 1.0), Mat::Brick),
        Addition::Window => (Vec3::new(3.6, 2.8, 1.0), Mat::Brick),
        Addition::Battlement => (Vec3::new(4.0, 2.4, 1.0), Mat::Stone),
        Addition::Floor => (Vec3::new(3.0, 1.0, 3.0), Mat::Planks),
        Addition::Roof => (Vec3::new(3.2, 1.6, 3.2), Mat::Ceramic),
        Addition::Slope => (Vec3::new(2.2, 1.6, 3.2), Mat::Concrete),
        Addition::Stairs => (Vec3::new(2.2, 2.0, 3.0), Mat::Stone),
        Addition::Pillar => (Vec3::new(0.9, 3.0, 0.9), Mat::Stone),
        Addition::Arch => (Vec3::new(3.6, 3.0, 1.0), Mat::Brick),
        Addition::Fence => (Vec3::new(4.0, 1.2, 1.0), Mat::Planks),
    };
    Plan { kind, mat, size, thick: 0.35, base: Vec3::ZERO, yaw: std::f32::consts::PI, tilt: Quat::IDENTITY }
}

/// Every model in the atlas, in order (row by row).
pub fn models() -> Vec<Model> {
    let mut all = vec![Model::Cube];
    for s in Species::ALL {
        match s.tinted() {
            true => all.extend(LOOKS.map(|c| Model::Creature(s, c))),
            false => all.push(Model::Creature(s, 0)),
        }
    }
    all.extend(PropKind::ALL.map(Model::Prop));
    all.extend(Kind::ALL.map(Model::Vehicle));
    all.extend(Structure::ALL.map(Model::Structure));
    all.extend(Addition::ALL.map(Model::Addition));
    all.extend(Kit::ALL.map(Model::Kit));
    all
}

/// How many rows the atlas has.
fn rows() -> u32 {
    (models().len() as u32).div_ceil(COLUMNS)
}

/// The spawn menu's pictures: the atlas (once it's been drawn and found
/// whole), and the pictures of the pickups and the tools' icons.
#[derive(Resource, Default)]
pub struct Thumbs {
    pub atlas: Option<Handle<Image>>,
    pub ready: bool,
    pub files: HashMap<Picture, Handle<Image>>,
    studio: Option<Studio>,
    /// What reading the atlas back found: whether every square has
    /// something in it.
    checked: Option<bool>,
}

impl Thumbs {
    /// Where `model` is in the atlas (from and to, 0 to 1 across and down).
    #[cfg(test)]
    pub fn cell(model: Model) -> Option<Rect> {
        models().iter().position(|m| *m == model).map(Thumbs::cell_at)
    }

    /// Where the `k`th of [`models`] is in the atlas (from and to, 0 to 1
    /// across and down).
    pub fn cell_at(k: usize) -> Rect {
        let (c, r) = (k as u32 % COLUMNS, k as u32 / COLUMNS);
        let (w, h) = (COLUMNS as f32, rows() as f32);
        Rect::new(c as f32 / w, r as f32 / h, (c + 1) as f32 / w, (r + 1) as f32 / h)
    }
}

/// The models being drawn: the camera, its light, each model's root; how
/// many frames it's been up, and (once they're fitted) how long since and
/// when to read the atlas back.
struct Studio {
    camera: Entity,
    light: Entity,
    models: Vec<(Entity, Model)>,
    frames: u32,
    fitted: Option<Retry>,
}

/// When to read the atlas back, counted in seconds since the models were
/// fitted: [`FIRST`], then after waits twice as long each time, up to
/// [`LONGEST`]; until [`GIVE_UP`].
#[derive(Clone, Copy, Debug, PartialEq)]
struct Retry {
    since: f32,
    next: f32,
    wait: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Wait,
    Read,
    GiveUp,
}

impl Retry {
    fn new() -> Retry {
        Retry { since: 0.0, next: FIRST, wait: FIRST }
    }

    /// `dt` seconds on: whether to read it back now, wait, or give up.
    fn tick(&mut self, dt: f32) -> Step {
        self.since += dt;
        if self.since >= GIVE_UP {
            Step::GiveUp
        } else if self.since >= self.next {
            self.wait = (self.wait * 2.0).min(LONGEST);
            self.next = self.since + self.wait;
            Step::Read
        } else {
            Step::Wait
        }
    }
}

/// Where square `k`'s middle is in the studio.
fn square(k: usize) -> Vec3 {
    let (c, r) = ((k as u32 % COLUMNS) as f32, (k as u32 / COLUMNS) as f32);
    let (w, h) = (COLUMNS as f32 * SQUARE, rows() as f32 * SQUARE);
    AT + Vec3::new((c + 0.5) * SQUARE - w * 0.5, h * 0.5 - (r + 0.5) * SQUARE, -40.0)
}

/// What the models are made of, once it's loaded.
type Makings<'w> = (Option<Res<'w, ModelAssets>>, Option<Res<'w, VehicleAssets>>, Option<Res<'w, PropAssets>>, Option<Res<'w, MazeAssets>>);

/// Set up the studio once the models' makings are loaded; fit each model to
/// its square once it has its bounds; read the atlas back once it's had
/// time to be drawn, and once it's whole, put the studio away.
#[allow(clippy::too_many_arguments)]
fn studio(
    mut commands: Commands,
    mut thumbs: ResMut<Thumbs>,
    clock: Res<Time<Real>>,
    server: Res<AssetServer>,
    (creatures, vehicles, props, world): Makings,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    children: Query<&Children>,
    bounds: Query<(&GlobalTransform, &Aabb)>,
    mut places: Query<&mut Transform>,
) {
    if thumbs.ready {
        return;
    }
    let thumbs = &mut *thumbs;
    if thumbs.files.is_empty() {
        // The pickups' pictures and the icons, crisp.
        let nearest = |s: &mut ImageLoaderSettings| s.sampler = ImageSampler::nearest();
        for kind in Spawnable::ALL {
            let path = match picture(kind, Side::Enemy) {
                Picture::Pickup(name) => format!("pickups/{name}.png"),
                Picture::Icon(name) => format!("icons/{name}.png"),
                Picture::Model(_) => continue,
            };
            thumbs.files.insert(picture(kind, Side::Enemy), server.load_builder().with_settings(nearest).load(path));
        }
    }
    let Some(studio) = &mut thumbs.studio else {
        let (Some(creatures), Some(vehicles), Some(props), Some(world)) = (creatures, vehicles, props, world) else { return };
        let mut image = Image::new_target_texture(COLUMNS * CELL, rows() * CELL, TextureFormat::Rgba8UnormSrgb, None);
        image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        let atlas = images.add(image);
        let layers = RenderLayers::layer(LAYER);
        let projection = Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed { width: COLUMNS as f32 * SQUARE, height: rows() as f32 * SQUARE },
            near: 0.0,
            far: 100.0,
            ..OrthographicProjection::default_3d()
        });
        let camera = commands
            .spawn((
                Camera3d::default(),
                Camera { order: -10, clear_color: ClearColorConfig::Custom(Color::NONE), ..default() },
                RenderTarget::Image(atlas.clone().into()),
                projection,
                Msaa::Off,
                Transform::from_translation(AT),
                layers.clone(),
            ))
            .id();
        let light = commands
            .spawn((
                DirectionalLight { illuminance: 9000.0, shadow_maps_enabled: false, ..default() },
                Transform::from_translation(AT).looking_to(Vec3::new(0.5, -0.7, -0.6), Vec3::Y),
                layers.clone(),
            ))
            .id();
        let settings = SpawnSettings::default();
        let turn = Quat::from_rotation_x(PITCH) * Quat::from_rotation_y(YAW);
        let models = models()
            .into_iter()
            .enumerate()
            .map(|(k, model)| {
                let root = match model {
                    Model::Creature(species, colour) => crate::models::still_model(&mut commands, &creatures, species, colour, &layers),
                    Model::Vehicle(kind) => crate::vehicles::still_model(&mut commands, &vehicles, kind, &layers),
                    Model::Structure(structure) => {
                        // (A mesh for each size and stuff of piece, shared.)
                        let mut known: Vec<(Shape, Stuff, Handle<Mesh>)> = Vec::new();
                        let root = commands.spawn((Transform::default(), Visibility::default(), layers.clone())).id();
                        for p in small(structure).pieces {
                            let mesh = match known.iter().find(|(shape, stuff, _)| *shape == p.shape && *stuff == p.stuff) {
                                Some((.., mesh)) => mesh.clone(),
                                None => {
                                    let mesh = meshes.add(crate::prop_looks::mesh(p.shape, p.stuff));
                                    known.push((p.shape, p.stuff, mesh.clone()));
                                    mesh
                                }
                            };
                            let look = (Mesh3d(mesh), MeshMaterial3d(props.look(p.stuff, false)));
                            commands.spawn((look, Transform::from_translation(p.pos).with_rotation(p.rot), ChildOf(root), layers.clone()));
                        }
                        root
                    }
                    Model::Addition(_) | Model::Kit(_) => {
                        let root = commands.spawn((Transform::default(), Visibility::default(), layers.clone())).id();
                        // (A blueprint's: its front, towards +z, seen.)
                        let plans = match model {
                            Model::Addition(kind) => vec![sample(kind)],
                            Model::Kit(kit) => kit.plans(kit.mat()),
                            _ => Vec::new(),
                        };
                        for (mat, buf) in crate::edit::hand::drawn(plans.iter().map(|p| p.build().meshes)) {
                            let look = (Mesh3d(meshes.add(crate::models::into_mesh(buf))), MeshMaterial3d(world.procedural[mat as usize].clone()));
                            commands.spawn((look, Transform::default(), ChildOf(root), layers.clone()));
                        }
                        root
                    }
                    Model::Cube | Model::Prop(_) => {
                        let kind = match model {
                            Model::Prop(p) => Spawnable::Prop(p),
                            _ => Spawnable::Cube,
                        };
                        let shape: Shape = settings.shape(kind);
                        // (A wheel stands on its edge, as it's put down.)
                        let stand = if kind == Spawnable::Prop(PropKind::Wheel) { Quat::from_rotation_z(std::f32::consts::FRAC_PI_2) } else { Quat::IDENTITY };
                        let stuff = settings.stuff(kind);
                        let look = (Mesh3d(meshes.add(crate::prop_looks::mesh(shape, stuff))), MeshMaterial3d(props.look(stuff, false)));
                        let root = commands.spawn((Transform::default(), Visibility::default(), layers.clone())).id();
                        commands.spawn((look, Transform::from_rotation(stand), ChildOf(root), layers.clone()));
                        root
                    }
                };
                commands.entity(root).insert(Transform::from_translation(square(k)).with_rotation(turn));
                (root, model)
            })
            .collect();
        thumbs.atlas = Some(atlas);
        thumbs.studio = Some(Studio { camera, light, models, frames: 0, fitted: None });
        return;
    };
    studio.frames += 1;
    // Fitted: each model's bounds (as seen, across and up) made to fill its
    // square, about its middle.
    let Some(retry) = &mut studio.fitted else {
        if studio.frames < SETTLE {
            return;
        }
        for (k, &(root, _)) in studio.models.iter().enumerate() {
            let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
            for part in std::iter::once(root).chain(children.iter_descendants(root)) {
                let Ok((tf, aabb)) = bounds.get(part) else { continue };
                let (c, h) = (Vec3::from(aabb.center), Vec3::from(aabb.half_extents));
                for corner in 0..8 {
                    let s = Vec3::new([-1.0, 1.0][corner & 1], [-1.0, 1.0][(corner >> 1) & 1], [-1.0, 1.0][corner >> 2]);
                    let p = tf.transform_point(c + h * s);
                    (lo, hi) = (lo.min(p.xy()), hi.max(p.xy()));
                }
            }
            let Ok(mut tf) = places.get_mut(root) else { continue };
            if lo.x > hi.x {
                continue;
            }
            let k_scale = SQUARE * FILL / (hi - lo).max_element().max(1e-3);
            let middle = (lo + hi) * 0.5;
            let at = tf.translation;
            tf.scale = Vec3::splat(k_scale);
            tf.translation = square(k) + (at.xy() - middle).extend(0.0) * k_scale;
        }
        studio.fitted = Some(Retry::new());
        return;
    };
    // Read back (again, after a while, as long as it isn't whole); found
    // whole, or tried long enough, put away (as it is).
    let step = retry.tick(clock.delta_secs());
    let whole = thumbs.checked.take() == Some(true);
    if whole || step == Step::GiveUp {
        if !whole {
            warn!("The spawn menu's pictures weren't all drawn after {GIVE_UP} s: taken as they are");
        }
        let studio = thumbs.studio.take().expect("a studio");
        commands.entity(studio.camera).despawn();
        commands.entity(studio.light).despawn();
        for (root, _) in studio.models {
            commands.entity(root).despawn();
        }
        thumbs.ready = true;
    } else if step == Step::Read {
        let atlas = thumbs.atlas.clone().expect("an atlas");
        commands.spawn(Screenshot::image(atlas)).observe(check);
    }
}

/// Whether the atlas read back has something in every square.
fn check(captured: On<ScreenshotCaptured>, mut thumbs: ResMut<Thumbs>) {
    thumbs.checked = Some(whole(&captured.image));
}

/// Whether every square of the atlas `image` (as read back) has something
/// drawn in it: a few dozen pixels at least that aren't see-through.
fn whole(image: &Image) -> bool {
    let (Some(data), w) = (image.data.as_ref(), image.width() as usize) else { return false };
    let drawn = |k: usize| {
        let (c, r) = ((k as u32 % COLUMNS) as usize, (k as u32 / COLUMNS) as usize);
        let side = CELL as usize;
        (0..side).flat_map(|y| (0..side).map(move |x| ((r * side + y) * w + c * side + x) * 4 + 3)).filter(|&i| data.get(i).is_some_and(|a| *a > 0)).count()
    };
    (0..models().len()).all(|k| drawn(k) > 40)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_spawnable_has_a_picture_on_every_side() {
        // A model in the atlas (each creature that takes sides in each
        // side's look), or a picture file that's there.
        let models = models();
        for kind in Spawnable::ALL {
            for side in [Side::Enemy, Side::Ally, Side::None] {
                match picture(kind, side) {
                    Picture::Model(m) => assert!(models.contains(&m) && Thumbs::cell(m).is_some(), "{kind:?} on {side:?}: {m:?}"),
                    Picture::Pickup(name) => assert!(std::path::Path::new(&format!("assets/pickups/{name}.png")).exists(), "{kind:?}: {name}"),
                    Picture::Icon(name) => assert!(std::path::Path::new(&format!("assets/icons/{name}.png")).exists(), "{kind:?}: {name}"),
                }
            }
        }
        // The creatures that take sides look different on each.
        let walker = |side| picture(Spawnable::Creature(Species::Walker), side);
        assert!(walker(Side::Enemy) != walker(Side::Ally) && walker(Side::Ally) != walker(Side::None));
        assert_eq!(picture(Spawnable::Creature(Species::Sheep), Side::Enemy), picture(Spawnable::Creature(Species::Sheep), Side::Ally));
    }

    #[test]
    fn the_atlas_squares_dont_overlap_and_a_blank_one_is_found() {
        let cells: Vec<Rect> = models().into_iter().map(|m| Thumbs::cell(m).unwrap()).collect();
        for (k, a) in cells.iter().enumerate() {
            assert!(a.min.cmpge(Vec2::ZERO).all() && a.max.cmple(Vec2::ONE).all());
            for b in &cells[k + 1..] {
                assert!(a.intersect(*b).is_empty() || a.intersect(*b).width() * a.intersect(*b).height() < 1e-9, "{a:?} {b:?}");
            }
        }
        // An atlas with something in every square is whole; one without
        // anything in the last square isn't.
        let (w, h) = (COLUMNS * CELL, rows() * CELL);
        let mut image = Image::new_target_texture(w, h, TextureFormat::Rgba8UnormSrgb, None);
        for k in 0..models().len() {
            let (c, r) = (k as u32 % COLUMNS, k as u32 / COLUMNS);
            for y in 50..60 {
                for x in 50..60 {
                    data_mut(&mut image)[(((r * CELL + y) * w + c * CELL + x) * 4 + 3) as usize] = 255;
                }
            }
        }
        assert!(whole(&image));
        let k = models().len() as u32 - 1;
        let (c, r) = (k % COLUMNS, k / COLUMNS);
        for y in 0..CELL {
            for x in 0..CELL {
                data_mut(&mut image)[(((r * CELL + y) * w + c * CELL + x) * 4 + 3) as usize] = 0;
            }
        }
        assert!(!whole(&image));
    }

    #[test]
    fn the_atlas_is_read_back_less_and_less_often_until_it_gives_up() {
        // At any frame rate: first read back a moment after it's set up, and
        // on and on (not just a few times) after longer waits, no more than
        // a few dozen times in all; then put away.
        for fps in [30.0, 60.0, 1000.0] {
            let mut retry = Retry::new();
            let (mut reads, mut t, mut gave_up) = (Vec::new(), 0.0, None);
            while gave_up.is_none() && t < 2.0 * GIVE_UP {
                t += 1.0 / fps;
                match retry.tick(1.0 / fps) {
                    Step::Read => reads.push(t),
                    Step::GiveUp => gave_up = Some(t),
                    Step::Wait => {}
                }
            }
            assert!(reads[0] < FIRST + 0.05 && reads.len() > 10 && reads.len() < 30, "{fps} fps: read at {reads:?}");
            assert!(reads.windows(2).all(|w| w[1] - w[0] <= LONGEST + 0.05) && reads.last().is_some_and(|t| *t > GIVE_UP - LONGEST - 0.1));
            assert!(gave_up.is_some_and(|t| (t - GIVE_UP).abs() < 0.05), "{fps} fps: gave up at {gave_up:?}");
        }
    }

    fn data_mut(image: &mut Image) -> &mut Vec<u8> {
        image.data.as_mut().unwrap()
    }
}
