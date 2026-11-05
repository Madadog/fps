//! First-person controller: walking with gravity, flying with collisions,
//! and noclip.

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;

use crate::collision::{CollisionWorld, Contact, depenetrate};
use crate::{CellTracker, CurrentWorld, GameState, MainCamera, PlayerSettings};

/// Collision radius of the player (capsule when walking, sphere otherwise).
pub const RADIUS: f32 = 0.35;
/// Half the length of the walking capsule's core segment (total height 1.7 m).
pub const HALF: f32 = 0.5;
/// Eye height above the capsule centre when walking.
pub const EYE: f32 = 0.6;
pub const GRAVITY: f32 = 22.0;
/// Contacts whose normal points at least this much upwards count as ground
/// (0.5 = slopes up to 60°, steep enough for octahedron and tetrahedron floors).
pub const GROUND_Y: f32 = 0.5;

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
}

#[derive(Resource, Default)]
pub struct Player {
    /// Centre of the collision shape.
    pub pos: Vec3,
    pub vel: Vec3,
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
    scratch: Vec<u32>,
    contacts: Vec<Contact>,
}

impl Player {
    pub fn eye(&self) -> Vec3 {
        match self.mode {
            MoveMode::Walk => self.pos + Vec3::Y * EYE,
            _ => self.pos,
        }
    }

    pub fn look_rotation(&self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0)
    }

    /// Point used for breadcrumbs: the feet when walking, the body otherwise.
    fn marker(&self) -> Vec3 {
        match self.mode {
            MoveMode::Walk => self.pos - Vec3::Y * (HALF + RADIUS - 0.08),
            _ => self.pos,
        }
    }

    /// Switch mode keeping the eye where it is.
    pub fn set_mode(&mut self, mode: MoveMode) {
        if mode == self.mode {
            return;
        }
        let eye = self.eye();
        if self.mode != MoveMode::Noclip {
            self.prev_mode = self.mode;
        }
        self.mode = mode;
        self.pos = if mode == MoveMode::Walk { eye - Vec3::Y * EYE } else { eye };
        self.grounded = false;
        self.ground_body = None;
    }

    /// Put the player at `eye`, looking horizontally along `facing`.
    pub fn place(&mut self, eye: Vec3, facing: Vec3) {
        self.pos = if self.mode == MoveMode::Walk { eye - Vec3::Y * EYE } else { eye };
        self.vel = Vec3::ZERO;
        self.grounded = false;
        self.ground_body = None;
        let f = Vec3::new(facing.x, 0.0, facing.z).normalize_or(Vec3::NEG_Z);
        self.yaw = (-f.x).atan2(-f.z);
        self.pitch = 0.0;
        self.trail.clear();
    }
}

/// All player input / movement systems.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct PlayerSet;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Player>()
            .add_systems(Update, (mouse_look, mode_keys, movement, update_camera).chain().in_set(PlayerSet));
    }
}

fn mouse_look(
    motion: Res<AccumulatedMouseMotion>,
    mut player: ResMut<Player>,
    settings: Res<PlayerSettings>,
    game: Res<GameState>,
) {
    if !game.aiming() || motion.delta == Vec2::ZERO {
        return;
    }
    let s = settings.sensitivity * 0.002;
    player.yaw -= motion.delta.x * s;
    player.pitch = (player.pitch - motion.delta.y * s).clamp(-1.55, 1.55);
}

fn mode_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut player: ResMut<Player>,
    game: Res<GameState>,
    current: Option<Res<CurrentWorld>>,
    mut world: ResMut<CollisionWorld>,
) {
    if !game.playing() {
        return;
    }
    let before = player.mode;
    if keys.just_pressed(KeyCode::KeyF) {
        let target = if player.mode == MoveMode::Fly { MoveMode::Walk } else { MoveMode::Fly };
        player.set_mode(target);
    }
    if keys.just_pressed(KeyCode::KeyN) {
        let target = if player.mode == MoveMode::Noclip { player.prev_mode } else { MoveMode::Noclip };
        player.set_mode(target);
    }
    // Leaving noclip inside a wall: pop back into the middle of that cell.
    let p = &mut *player;
    if before == MoveMode::Noclip
        && p.mode != MoveMode::Noclip
        && let Some(current) = current
        && !current.is_open_space(p.pos, &mut world)
        && let Some(cell) = current.locate(p.pos, None)
    {
        let eye = current.cell_eye(cell);
        let facing = p.look_rotation() * Vec3::NEG_Z;
        let trail = std::mem::take(&mut p.trail);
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
    pub up: bool,
    pub down: bool,
}

#[allow(clippy::too_many_arguments)]
fn movement(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut player: ResMut<Player>,
    mut world: ResMut<CollisionWorld>,
    settings: Res<PlayerSettings>,
    game: Res<GameState>,
    current: Option<Res<CurrentWorld>>,
    tracker: Res<CellTracker>,
) {
    if !game.playing() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    if dt <= 0.0 {
        return;
    }
    let pressed = |k: &[KeyCode]| keys.any_pressed(k.iter().copied());
    let mut input = Vec2::ZERO;
    if pressed(&[KeyCode::KeyW, KeyCode::ArrowUp]) {
        input.y += 1.0;
    }
    if pressed(&[KeyCode::KeyS, KeyCode::ArrowDown]) {
        input.y -= 1.0;
    }
    if pressed(&[KeyCode::KeyD, KeyCode::ArrowRight]) {
        input.x += 1.0;
    }
    if pressed(&[KeyCode::KeyA, KeyCode::ArrowLeft]) {
        input.x -= 1.0;
    }
    let input = MoveInput {
        dir: input,
        sprint: pressed(&[KeyCode::ShiftLeft, KeyCode::ShiftRight]),
        up: keys.pressed(KeyCode::Space),
        down: pressed(&[KeyCode::ControlLeft, KeyCode::ControlRight, KeyCode::KeyC]),
    };
    let p = &mut *player;
    step(p, &mut world, &settings, input, dt);

    // Fell out of the world: back to the start of a maze, or to the last
    // place stood on.
    if let Some(current) = &current
        && p.pos.y < current.fall_limit()
    {
        let cell = current.respawn_cell(&tracker);
        let facing = if cell == current.start() { current.start_facing() } else { p.look_rotation() * Vec3::NEG_Z };
        p.place(current.cell_eye(cell), facing);
    }

    let marker = p.marker();
    if p.trail.last().is_none_or(|last| last.distance_squared(marker) > 0.5 * 0.5) && p.trail.len() < 50_000 {
        p.trail.push(marker);
    }
}

/// One frame of movement in the player's current mode.
pub fn step(p: &mut Player, world: &mut CollisionWorld, settings: &PlayerSettings, input: MoveInput, dt: f32) {
    let MoveInput { dir: input, sprint, up, down } = input;
    p.touches.clear();
    match p.mode {
        MoveMode::Walk => {
            let yaw = Quat::from_rotation_y(p.yaw);
            let speed = settings.walk_speed * if sprint { 1.8 } else { 1.0 };
            let wish = (yaw * Vec3::new(input.x, 0.0, -input.y)).normalize_or_zero() * speed;
            let mut v = p.vel;
            let mut jumped = false;
            if p.grounded {
                let n = p.ground_normal;
                let horiz = Vec3::new(v.x, 0.0, v.z).lerp(wish, 1.0 - (-12.0 * dt).exp());
                if up {
                    v = horiz + Vec3::Y * (2.0 * GRAVITY * settings.jump_height).sqrt();
                    jumped = true;
                } else {
                    // Follow the slope, and lean into it to keep contact.
                    let along = horiz - n * horiz.dot(n);
                    v = along.normalize_or_zero() * horiz.length() - n * 2.0;
                }
            } else {
                let horiz = Vec3::new(v.x, 0.0, v.z).lerp(wish, 1.0 - (-2.5 * dt).exp());
                v.x = horiz.x;
                v.z = horiz.z;
                v.y = (v.y - GRAVITY * dt).max(-60.0);
            }
            // Standing on a moving box: ride along with it (sideways; up and
            // down takes care of itself).
            let feet = p.pos - Vec3::Y * (HALF + RADIUS);
            let carry = match p.ground_body.and_then(|k| world.boxes.get(k as usize)) {
                Some(b) if p.grounded => b.point_velocity(feet) * Vec3::new(1.0, 0.0, 1.0),
                _ => Vec3::ZERO,
            };
            p.contacts.clear();
            let mut moving = v + carry;
            move_body(world, p, &mut moving, dt, HALF, wish);
            v = moving - carry;
            let mut best = Vec3::ZERO;
            let mut best_body = None;
            let mut sum = Vec3::ZERO;
            for c in &p.contacts {
                sum += c.normal;
                if c.normal.y > best.y {
                    best = c.normal;
                    best_body = c.body;
                }
            }
            // A single gentle slope, or several steep ones holding us up
            // together (e.g. the V-shaped floor of a tetrahedron).
            let ground = if best.y > GROUND_Y {
                Some(best)
            } else {
                sum.try_normalize().filter(|s| s.y > GROUND_Y)
            };
            p.grounded = ground.is_some() && !jumped;
            p.ground_normal = ground.unwrap_or(Vec3::Y);
            p.ground_body = best_body.filter(|_| p.grounded);
            p.vel = v;
            let trying = input != Vec2::ZERO || up;
            if trying && Vec2::new(v.x, v.z).length() < 0.4 * settings.walk_speed {
                p.stuck_time += dt;
            } else {
                p.stuck_time = 0.0;
            }
        }
        MoveMode::Fly | MoveMode::Noclip => {
            let look = p.look_rotation();
            let mut wish = look * Vec3::new(input.x, 0.0, -input.y);
            if up {
                wish += Vec3::Y;
            }
            if down {
                wish -= Vec3::Y;
            }
            let noclip = p.mode == MoveMode::Noclip;
            let speed = settings.fly_speed * if sprint { 2.5 } else { 1.0 } * if noclip { 1.5 } else { 1.0 };
            let wish = wish.normalize_or_zero() * speed;
            let mut v = p.vel.lerp(wish, 1.0 - (-8.0 * dt).exp());
            if noclip {
                p.pos += v * dt;
            } else {
                p.contacts.clear();
                move_body(world, p, &mut v, dt, 0.0, wish);
            }
            p.vel = v;
            p.grounded = false;
            p.ground_body = None;
            p.stuck_time = 0.0;
        }
    }
}

/// Move with collisions in sub-steps no longer than half the radius, sliding
/// along whatever we hit. Moving boxes count by how they move: one going
/// away can be kept up with, one coming at us shoves us. Boxes get told how
/// hard we press on them (`wish` is where we're trying to go).
fn move_body(world: &mut CollisionWorld, p: &mut Player, vel: &mut Vec3, dt: f32, half: f32, wish: Vec3) {
    let steps = ((vel.length() * dt / (RADIUS * 0.5)).ceil() as usize).clamp(1, 32);
    let h = dt / steps as f32;
    for _ in 0..steps {
        p.pos += *vel * h;
        let first = p.contacts.len();
        depenetrate(world, &mut p.scratch, &mut p.pos, half, RADIUS, &mut p.contacts);
        for c in &p.contacts[first..] {
            let n = c.normal;
            // How fast the surface comes our way.
            let surface = c.body.and_then(|k| world.boxes.get(k as usize)).map_or(0.0, |b| b.point_velocity(c.point).dot(n));
            let vn = vel.dot(n);
            if vn < surface {
                if let Some(body) = c.body {
                    p.touches.push(Touch { body, point: c.point, normal: n, speed: (-vn).max(-wish.dot(n)) });
                }
                *vel += n * (surface - vn);
            }
        }
    }
}

fn update_camera(player: Res<Player>, mut cameras: Query<&mut Transform, With<MainCamera>>) {
    for mut t in &mut cameras {
        t.translation = player.eye();
        t.rotation = player.look_rotation();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::{BuildParams, build};
    use crate::geometry::{Dim, GenParams, Honeycomb, Orientation, Tiling, generate};
    use crate::maze::{Algorithm, Maze};
    use crate::procedural::{self, CityLayout, CitySettings, IslandSettings, Kind, PathStyle, ProcSettings};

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

    /// Steer the real walking controller along `route` (points on the
    /// ground) from `start`, failing if it falls well below the route or
    /// takes too long.
    fn follow(world: &mut CollisionWorld, start: Vec3, route: &[Vec3]) -> Result<(), String> {
        let settings = PlayerSettings::default();
        let mut p = Player { pos: start + Vec3::Y * (HALF + RADIUS + 0.02), ..default() };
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
            if let Err(why) = follow(&mut world, w.nav.nodes[e.a as usize], &route) {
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
}
