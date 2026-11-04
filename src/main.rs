//! Maze generator on tilings of regular polygons (2D) and honeycombs of
//! polyhedra (3D), explored in first person.

mod build;
mod collision;
mod debug;
mod geometry;
mod maze;
mod mesher;
mod player;
mod textures;
mod ui;

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, WindowFocused};
use bevy_egui::{EguiPlugin, EguiPrimaryContextPass};

use build::BuildParams;
use collision::CollisionWorld;
use geometry::{Dim, GenParams, Honeycomb, Orientation, Tiling};
use maze::{Algorithm, Maze};
use player::{EYE, HALF, MoveMode, Player, PlayerPlugin, PlayerSet, RADIUS};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window { title: "Polyhedral maze".into(), ..default() }),
            ..default()
        }))
        .add_plugins((EguiPlugin::default(), FrameTimeDiagnosticsPlugin::default(), PlayerPlugin))
        .insert_resource(MazeSettings::default())
        .insert_resource(PlayerSettings::default())
        .insert_resource(GameState::default())
        .init_resource::<CollisionWorld>()
        .init_resource::<CellTracker>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                regenerate.before(PlayerSet),
                global_keys,
                (track_cell, game_clock).chain().after(PlayerSet),
                animate_goal,
                draw_paths,
                sync_cursor,
                pause_on_focus_loss,
                apply_fov,
                update_fog.after(PlayerSet),
                textures::add_mipmaps,
            ),
        )
        .add_systems(EguiPrimaryContextPass, ui::ui)
        .add_plugins(debug::DebugPlugin)
        .run();
}

// ---------------------------------------------------------------------------
// Resources

#[derive(Resource, Clone, PartialEq, Debug)]
pub struct MazeSettings {
    pub dim: Dim,
    pub tiling: Tiling,
    pub honeycomb: Honeycomb,
    pub orientation: Orientation,
    /// Width and depth in cells (2D).
    pub size_2d: [u32; 2],
    /// Width, levels and depth in cells (3D).
    pub size_3d: [u32; 3],
    pub cell_size_2d: f32,
    pub cell_size_3d: f32,
    /// Fraction of each cell taken up by walls.
    pub wall_fraction: f32,
    pub wall_height: f32,
    pub ceiling: bool,
    pub algorithm: Algorithm,
    /// Probability of removing each dead end (adds loops).
    pub braid: f32,
    pub seed: u64,
}

impl Default for MazeSettings {
    fn default() -> Self {
        Self {
            dim: Dim::Two,
            tiling: Tiling::Hexagonal,
            honeycomb: Honeycomb::default(),
            orientation: Orientation::Upright,
            size_2d: [14, 14],
            size_3d: [5, 4, 5],
            cell_size_2d: 4.0,
            cell_size_3d: 6.0,
            wall_fraction: 0.18,
            wall_height: 3.0,
            ceiling: false,
            algorithm: Algorithm::Backtracker,
            braid: 0.0,
            seed: random_seed(),
        }
    }
}

impl MazeSettings {
    pub fn gen_params(&self) -> GenParams {
        GenParams {
            dim: self.dim,
            tiling: self.tiling,
            honeycomb: self.honeycomb,
            orientation: self.orientation,
            size: match self.dim {
                Dim::Two => [self.size_2d[0], 1, self.size_2d[1]],
                Dim::Three => self.size_3d,
            },
            cell_size: self.cell_size(),
        }
    }

    pub fn cell_size(&self) -> f32 {
        match self.dim {
            Dim::Two => self.cell_size_2d,
            Dim::Three => self.cell_size_3d,
        }
    }

    pub fn build_params(&self) -> BuildParams {
        BuildParams {
            shrink: 1.0 - self.wall_fraction,
            wall_height: self.wall_height,
            ceiling: self.ceiling,
            texture_size: 1.6,
            edge_width: 0.1 * self.cell_size(),
        }
    }

    pub fn shape_name(&self) -> &'static str {
        match self.dim {
            Dim::Two => self.tiling.name(),
            Dim::Three => self.honeycomb.name(),
        }
    }

    /// Enclosed mazes get a dark, foggy look; open ones a sky.
    pub fn enclosed(&self) -> bool {
        self.dim == Dim::Three || self.ceiling
    }
}

#[derive(Resource, Clone, Debug)]
pub struct PlayerSettings {
    pub sensitivity: f32,
    pub fov: f32,
    pub walk_speed: f32,
    pub jump_height: f32,
    pub fly_speed: f32,
}

impl Default for PlayerSettings {
    fn default() -> Self {
        Self { sensitivity: 1.0, fov: 85.0, walk_speed: 5.0, jump_height: 1.2, fly_speed: 7.0 }
    }
}

#[derive(Resource)]
pub struct GameState {
    pub menu_open: bool,
    pub win_dialog: bool,
    pub regenerate: bool,
    pub show_path: bool,
    pub show_trail: bool,
    pub show_help: bool,
    pub elapsed: f32,
    pub won: Option<f32>,
    pub used_noclip: bool,
    pub used_hints: bool,
    /// Why the last "Generate" was refused, shown in the menu.
    pub error: Option<String>,
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            menu_open: true,
            win_dialog: false,
            regenerate: true,
            show_path: false,
            show_trail: false,
            show_help: true,
            elapsed: 0.0,
            won: None,
            used_noclip: false,
            used_hints: false,
            error: None,
        }
    }
}

impl GameState {
    /// The player has control (no menu or dialog in the way).
    pub fn playing(&self) -> bool {
        !self.menu_open && !self.win_dialog
    }
}

/// The maze currently in the world.
#[derive(Resource)]
pub struct CurrentMaze {
    pub maze: Maze,
    pub build: BuildParams,
    pub settings: MazeSettings,
    pub generation_ms: f32,
    /// Rendered triangles and vertices.
    pub triangles: usize,
    pub vertices: usize,
    /// Convex polygons before and after merging coplanar neighbours.
    pub polygons: (usize, usize),
}

impl CurrentMaze {
    /// Where to put the player's eye when spawning in a cell.
    pub fn cell_eye(&self, cell: u32) -> Vec3 {
        let c = self.maze.geo.cells[cell as usize].center;
        match self.maze.geo.dim {
            Dim::Two => Vec3::new(c.x, HALF + RADIUS + EYE + 0.02, c.z),
            Dim::Three => c,
        }
    }

    /// Horizontal direction of the first passage out of the start cell.
    pub fn start_facing(&self) -> Vec3 {
        let s = self.maze.start as usize;
        let cells = &self.maze.geo.cells;
        self.maze.adj[s]
            .iter()
            .filter(|(l, _)| self.maze.open[*l as usize])
            .map(|(_, nb)| cells[*nb as usize].center - cells[s].center)
            .max_by(|a, b| {
                let h = |v: &Vec3| Vec2::new(v.x, v.z).length() - v.y.abs();
                h(a).total_cmp(&h(b))
            })
            .unwrap_or(Vec3::NEG_Z)
    }

    pub fn goal_position(&self) -> Vec3 {
        let c = self.maze.geo.cells[self.maze.goal as usize].center;
        match self.maze.geo.dim {
            Dim::Two => Vec3::new(c.x, 1.3, c.z),
            Dim::Three => c,
        }
    }
}

/// Which cell the player is in, and the way from there to the goal.
#[derive(Resource, Default)]
pub struct CellTracker {
    pub cell: Option<u32>,
    pub path: Vec<u32>,
}

#[derive(Resource)]
pub struct MazeAssets {
    /// Indexed by [`build::Surface`].
    pub surfaces: [Handle<StandardMaterial>; 3],
    pub goal_mesh: Handle<Mesh>,
    pub goal_material: Handle<StandardMaterial>,
    pub beacon_mesh: Handle<Mesh>,
    pub beacon_material: Handle<StandardMaterial>,
}

#[derive(Component)]
pub struct MainCamera;

#[derive(Component)]
struct Sun;

#[derive(Component)]
struct PlayerLight;

/// Everything that belongs to the current maze (despawned on regeneration).
#[derive(Component)]
struct MazeEntity;

#[derive(Component)]
struct Goal {
    base: Vec3,
}

pub fn random_seed() -> u64 {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0);
    let mut rng = maze::Rng::new(nanos ^ COUNTER.fetch_add(0x9E37_79B9, Ordering::Relaxed));
    rng.next_u64() % 1_000_000_000
}

// ---------------------------------------------------------------------------
// Systems

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut gizmo_store: ResMut<GizmoConfigStore>,
    player_settings: Res<PlayerSettings>,
) {
    let tex = textures::load(&asset_server);
    let mut surface = |t: &Handle<Image>| {
        materials.add(StandardMaterial {
            base_color_texture: Some(t.clone()),
            perceptual_roughness: 0.9,
            reflectance: 0.2,
            ..default()
        })
    };
    let surfaces = [surface(&tex.floor), surface(&tex.wall), surface(&tex.ceiling)];
    let assets = MazeAssets {
        surfaces,
        goal_mesh: meshes.add(Sphere::new(0.45).mesh().ico(3).expect("valid icosphere")),
        goal_material: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.8, 0.25),
            emissive: LinearRgba::rgb(8.0, 5.0, 1.0),
            ..default()
        }),
        beacon_mesh: meshes.add(Cylinder::new(0.12, 1.0)),
        beacon_material: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.8, 0.3, 0.3),
            alpha_mode: AlphaMode::Add,
            unlit: true,
            fog_enabled: false,
            ..default()
        }),
    };
    commands.insert_resource(tex);
    commands.insert_resource(assets);

    commands
        .spawn((
            MainCamera,
            Camera3d::default(),
            Projection::Perspective(PerspectiveProjection {
                fov: player_settings.fov.to_radians(),
                near: 0.03,
                ..default()
            }),
            DistanceFog::default(),
            Transform::from_xyz(0.0, 2.0, 0.0),
        ))
        .with_child((
            PlayerLight,
            // Behind and above the eye, so walls right in front of the player
            // don't get blown out.
            PointLight { intensity: 150_000.0, range: 26.0, shadow_maps_enabled: false, ..default() },
            Transform::from_xyz(0.0, 0.3, 1.5),
        ));
    commands.spawn((
        Sun,
        DirectionalLight { illuminance: 6000.0, shadow_maps_enabled: false, ..default() },
        Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0.7, -0.95, 0.0)),
    ));

    let (config, _) = gizmo_store.config_mut::<DefaultGizmoConfigGroup>();
    config.line.width = 4.0;
}

#[allow(clippy::too_many_arguments)]
fn regenerate(
    mut commands: Commands,
    mut game: ResMut<GameState>,
    settings: Res<MazeSettings>,
    assets: Res<MazeAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    old: Query<Entity, With<MazeEntity>>,
    mut player: ResMut<Player>,
    mut tracker: ResMut<CellTracker>,
    mut clear: ResMut<ClearColor>,
    mut fog: Query<&mut DistanceFog>,
    mut sun: Query<&mut DirectionalLight, With<Sun>>,
    mut lamp: Query<&mut PointLight, With<PlayerLight>>,
) {
    if !game.regenerate {
        return;
    }
    game.regenerate = false;
    let t0 = Instant::now();
    let geo = geometry::generate(&settings.gen_params());
    // Tiny boxes can catch no cell centres at all, or only cells that don't
    // touch (e.g. one level of tetrahedra + octahedra keeps just octahedra).
    if geo.cells.len() < 2 {
        game.error = Some(format!(
            "Only {} connected cell{} fit in that box. Make the maze bigger \
             (some 3D shapes need at least two levels).",
            geo.cells.len(),
            if geo.cells.len() == 1 { "" } else { "s" },
        ));
        game.menu_open = true;
        return;
    }
    game.error = None;
    let maze = Maze::generate(geo, settings.algorithm, settings.braid, settings.seed);
    let bp = settings.build_params();
    let built = build::build(&maze, &bp);
    let triangles = built.surfaces.iter().map(|b| b.indices.len() / 3).sum();
    let vertices = built.surfaces.iter().map(|b| b.positions.len()).sum();
    let polygons = built.polygons;
    debug!(
        "maze mesh: {} -> {} polygons ({} without a shading band), {triangles} triangles, {vertices} vertices",
        polygons.0, polygons.1, built.unbanded
    );

    for e in &old {
        commands.entity(e).despawn();
    }
    for (i, buf) in built.surfaces.into_iter().enumerate() {
        if !buf.indices.is_empty() {
            commands.spawn((MazeEntity, Mesh3d(meshes.add(buf.into_mesh())), MeshMaterial3d(assets.surfaces[i].clone())));
        }
    }
    commands.insert_resource(CollisionWorld::new(built.collision, (settings.cell_size() * 0.5).max(1.0)));

    let current = CurrentMaze {
        maze,
        build: bp,
        settings: settings.clone(),
        generation_ms: t0.elapsed().as_secs_f32() * 1000.0,
        triangles,
        vertices,
        polygons,
    };
    let goal = current.goal_position();
    commands.spawn((
        MazeEntity,
        Goal { base: goal },
        Mesh3d(assets.goal_mesh.clone()),
        MeshMaterial3d(assets.goal_material.clone()),
        Transform::from_translation(goal),
        children![(
            PointLight {
                color: Color::srgb(1.0, 0.8, 0.4),
                intensity: 150_000.0,
                range: 14.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::default(),
        )],
    ));
    if !settings.enclosed() {
        // A beam of light marking the goal from anywhere in an open maze.
        let height = 120.0;
        commands.spawn((
            MazeEntity,
            Mesh3d(assets.beacon_mesh.clone()),
            MeshMaterial3d(assets.beacon_material.clone()),
            Transform::from_translation(Vec3::new(goal.x, height / 2.0, goal.z)).with_scale(Vec3::new(1.0, height, 1.0)),
        ));
    }

    player.place(current.cell_eye(current.maze.start), current.start_facing());
    tracker.cell = None;
    tracker.path.clear();
    game.won = None;
    game.win_dialog = false;
    game.elapsed = 0.0;
    game.used_noclip = player.mode == MoveMode::Noclip;
    game.used_hints = game.show_path;

    // Atmosphere: open sky or dark dungeon.
    let (sky, sun_lux, lamp_lm) = if settings.enclosed() {
        (Color::srgb(0.02, 0.02, 0.035), 2500.0, 150_000.0)
    } else {
        (Color::srgb(0.58, 0.72, 0.9), 9000.0, 0.0)
    };
    clear.0 = sky;
    for mut f in &mut fog {
        f.color = sky;
    }
    for mut s in &mut sun {
        s.illuminance = sun_lux;
    }
    for mut l in &mut lamp {
        l.intensity = lamp_lm;
    }
    commands.insert_resource(GlobalAmbientLight {
        color: Color::WHITE,
        brightness: if settings.enclosed() { 250.0 } else { 600.0 },
        ..default()
    });
    commands.insert_resource(current);
}

fn global_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<GameState>,
    mut settings: ResMut<MazeSettings>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        if game.win_dialog {
            game.win_dialog = false;
        } else {
            game.menu_open = !game.menu_open;
        }
    }
    if !game.playing() {
        return;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        settings.seed = random_seed();
        game.regenerate = true;
    }
    if keys.just_pressed(KeyCode::KeyH) {
        game.show_path = !game.show_path;
    }
    if keys.just_pressed(KeyCode::KeyB) {
        game.show_trail = !game.show_trail;
    }
    if keys.just_pressed(KeyCode::F1) {
        game.show_help = !game.show_help;
    }
}

fn track_cell(player: Res<Player>, current: Option<Res<CurrentMaze>>, mut tracker: ResMut<CellTracker>) {
    let Some(current) = current else { return };
    let maze = &current.maze;
    let geo = &maze.geo;
    let pos = player.pos;
    let inside = |c: u32| (c as usize) < geo.cells.len() && geo.cell_contains(c as usize, pos, 1e-3);
    let mut cell = tracker.cell.filter(|c| inside(*c));
    if cell.is_none()
        && let Some(prev) = tracker.cell
        && (prev as usize) < geo.cells.len()
    {
        cell = maze.adj[prev as usize].iter().map(|(_, nb)| *nb).find(|nb| inside(*nb));
    }
    let (mut lo, mut hi) = (geo.min - Vec3::splat(geo.cell_size), geo.max + Vec3::splat(geo.cell_size));
    if geo.dim == Dim::Two {
        // 2D cells are infinitely tall prisms.
        lo.y = f32::NEG_INFINITY;
        hi.y = f32::INFINITY;
    }
    if cell.is_none() && pos.cmpge(lo).all() && pos.cmple(hi).all() {
        cell = build::locate(geo, pos).map(|c| c as u32);
    }
    if cell != tracker.cell || (tracker.path.is_empty() && cell.is_some()) {
        tracker.cell = cell;
        tracker.path = cell.map(|c| maze.path(c, maze.goal)).unwrap_or_default();
    }
}

fn game_clock(
    time: Res<Time>,
    mut game: ResMut<GameState>,
    tracker: Res<CellTracker>,
    player: Res<Player>,
    current: Option<Res<CurrentMaze>>,
) {
    let Some(current) = current else { return };
    if !game.playing() || game.won.is_some() {
        return;
    }
    game.elapsed += time.delta_secs();
    if player.mode == MoveMode::Noclip {
        game.used_noclip = true;
    }
    if game.show_path {
        game.used_hints = true;
    }
    if tracker.cell == Some(current.maze.goal) {
        game.won = Some(game.elapsed);
        game.win_dialog = true;
    }
}

fn animate_goal(time: Res<Time>, mut goals: Query<(&Goal, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (goal, mut tf) in &mut goals {
        tf.translation = goal.base + Vec3::Y * (t * 2.0).sin() * 0.15;
        tf.rotation = Quat::from_euler(EulerRot::YXZ, t * 0.9, t * 0.6, 0.0);
    }
}

fn draw_paths(
    mut gizmos: Gizmos,
    game: Res<GameState>,
    tracker: Res<CellTracker>,
    player: Res<Player>,
    current: Option<Res<CurrentMaze>>,
) {
    let Some(current) = current else { return };
    let maze = &current.maze;
    let lift = if maze.geo.dim == Dim::Two { Vec3::Y * 0.12 } else { Vec3::ZERO };
    if game.show_path && tracker.path.len() > 1 {
        let cells = &maze.geo.cells;
        let mut pts = Vec::with_capacity(tracker.path.len() * 2);
        for w in tracker.path.windows(2) {
            pts.push(cells[w[0] as usize].center + lift);
            if let Some(l) = maze.link_between(w[0], w[1]) {
                pts.push(maze.geo.links[l as usize].point + lift);
            }
        }
        pts.push(cells[*tracker.path.last().unwrap() as usize].center + lift);
        gizmos.linestrip(pts, Color::srgb(1.0, 0.25, 0.85));
    }
    if game.show_trail && !player.trail.is_empty() {
        gizmos.linestrip(player.trail.iter().copied(), Color::srgb(1.0, 0.85, 0.2));
    }
}

fn sync_cursor(
    game: Res<GameState>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut cursor: Single<&mut CursorOptions>,
) {
    let grabbed = cursor.grab_mode != CursorGrabMode::None;
    if game.playing() {
        if !grabbed || mouse.just_pressed(MouseButton::Left) {
            cursor.grab_mode = CursorGrabMode::Locked;
            cursor.visible = false;
        }
    } else if grabbed {
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
    }
}

fn pause_on_focus_loss(mut focus: MessageReader<WindowFocused>, mut game: ResMut<GameState>) {
    for event in focus.read() {
        if !event.focused && game.playing() {
            game.menu_open = true;
        }
    }
}

fn apply_fov(settings: Res<PlayerSettings>, mut cameras: Query<&mut Projection, With<MainCamera>>) {
    if !settings.is_changed() {
        return;
    }
    for mut projection in &mut cameras {
        if let Projection::Perspective(p) = projection.as_mut() {
            p.fov = settings.fov.to_radians();
        }
    }
}

/// Dungeon fog inside enclosed mazes, light haze over open ones; either way
/// it thins out as you noclip away from the maze so you can see its shape.
fn update_fog(player: Res<Player>, current: Option<Res<CurrentMaze>>, mut fog: Query<&mut DistanceFog>) {
    let Some(current) = current else { return };
    let geo = &current.maze.geo;
    let mut hi = geo.max;
    if geo.dim == Dim::Two {
        hi.y = current.build.wall_height;
    }
    let eye = player.eye();
    let outside = (geo.min - eye).max(eye - hi).max(Vec3::ZERO).length();
    let (start, end) = if current.settings.enclosed() {
        (10.0, 60.0)
    } else {
        (50.0, ((hi - geo.min).length() * 1.5).max(220.0))
    };
    for mut f in &mut fog {
        f.falloff = FogFalloff::Linear { start: start + outside, end: end + outside * 2.5 };
    }
}
