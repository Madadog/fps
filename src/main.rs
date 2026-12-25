//! Maze generator on tilings of regular polygons (2D) and honeycombs of
//! polyhedra (3D), plus procedural worlds (floating islands, terrain,
//! cities, a megastructure, a floating course, surf maps, a staircase of
//! blocks, pillars in the air, a mountain, a floor of rolling waves, and
//! towers and a proving ground to test the physics on) and two hand-made
//! ones (a valley with two bases, a city), explored in first or third
//! person. The worlds and how they're made are a crate of their own
//! (`crates/procedural`), and the hand-made ones are made with it as the
//! game's built, for the game to read rather than make (`crates/presets`).

// (On Windows a release has no console window behind the game's.)
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod bow;
mod chain;
mod charges;
mod combat;
mod debug;
mod detour;
mod edged;
mod demolition;
mod destruction;
mod edit;
mod effects;
mod enemies;
mod energy;
mod explosives;
mod facing;
mod flashlight;
mod gravity;
mod hands;
mod input;
mod javelin;
mod lamps;
mod models;
mod minigames;
mod modes;
mod overlay;
mod physics;
mod pickups;
mod player;
mod player_sprite;
mod possess;
mod preview;
mod probe;
mod prop_looks;
mod props;
mod ragdoll;
mod rooms;
mod trees;
mod tutorial;
mod sfx;
mod shards;
mod shadows;
mod sky;
mod spawn;
mod swell;
mod sword;
mod textures;
mod thumbs;
mod tools;
mod ui;
mod vehicles;
mod warp_copies;
mod warp_light;
mod warp_view;
mod warps;
#[cfg(target_arch = "wasm32")]
mod web;
mod windows;
#[cfg(test)]
mod world_tests;

use std::sync::atomic::{AtomicU64, Ordering};
use bevy::platform::time::Instant;

use bevy::audio::{AudioPlugin, SpatialScale};
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, WindowFocused};
use bevy_egui::{EguiPlugin, EguiPrimaryContextPass};
// (The worlds' crate's, here as they were before it was one.)
use procedural::{self, build, collision, geometry, maze, structures};

use build::BuildParams;
use collision::CollisionWorld;
use combat::Weapon;
use input::Action;
use geometry::{Dim, GenParams, Honeycomb, Orientation, Tiling};
use maze::{Algorithm, Maze};
use player::{DashMode, EYE, HALF, MoveMode, Player, PlayerPlugin, PlayerSet, RADIUS};
use procedural::{MAT_COUNT, Mat, ProcSettings};

fn main() {
    // (A scripted run, if the environment asks for one, has no window of
    // its own unless it asks for that, and is silent: see `debug`.)
    let run = debug::Run::from_env();
    let silent = run.as_ref().is_some_and(|r| !r.sound());
    let plugins = DefaultPlugins
        .set(WindowPlugin { primary_window: Some(window()), ..default() })
        // Sounds fade with the square of distance; shrinking the world for
        // the mixer lets them carry about 20 m.
        .set(AudioPlugin {
            default_spatial_scale: SpatialScale::new(sfx::SPATIAL_SCALE),
            global_volume: if silent { bevy::audio::GlobalVolume::new(bevy::audio::Volume::SILENT) } else { default() },
        });
    // (In a browser what's in `assets` is fetched, each thing once: nothing
    // there has a `.meta` beside it to be asked for and not found.)
    #[cfg(target_arch = "wasm32")]
    let plugins = plugins.set(AssetPlugin { meta_check: bevy::asset::AssetMetaCheck::Never, ..default() });
    let plugins = match &run {
        Some(run) => run.plugins(plugins),
        None => plugins,
    };
    let mut app = App::new();
    app.add_plugins(plugins)
        .add_plugins(bevy::pbr::wireframe::WireframePlugin::default())
        .add_plugins((
            EguiPlugin::default(),
            input::InputPlugin,
            FrameTimeDiagnosticsPlugin::default(),
            PlayerPlugin,
            enemies::CreaturePlugin,
            combat::CombatPlugin,
            props::PropPlugin,
            spawn::SpawnPlugin,
            models::ModelPlugin,
            javelin::JavelinPlugin,
            energy::EnergyPlugin,
            effects::EffectsPlugin,
            vehicles::VehiclePlugin,
        ))
        .add_plugins((explosives::ExplosivesPlugin, gravity::GravityPlugin, pickups::PickupPlugin, sfx::SfxPlugin))
        .add_plugins((player_sprite::PlayerSpritePlugin, hands::HandsPlugin, possess::PossessPlugin, preview::PreviewPlugin, tools::ToolsPlugin))
        .add_plugins((sky::SkyPlugin, flashlight::FlashlightPlugin, shadows::ShadowsPlugin, windows::WindowsPlugin, ragdoll::RagdollPlugin))
        .add_plugins((overlay::OverlayPlugin, lamps::LampsPlugin, thumbs::ThumbsPlugin, swell::SwellPlugin, chain::ChainPlugin, charges::ChargesPlugin))
        .add_plugins((warps::WarpPlugin, warp_view::WarpViewPlugin, warp_light::WarpLightPlugin))
        .add_plugins(warp_copies::WarpCopiesPlugin)
        .add_plugins((facing::FacingPlugin, modes::ModePlugin, minigames::MinigamePlugin, edged::EdgedPlugin, tutorial::TutorialPlugin, destruction::DestructionPlugin))
        .insert_resource(MazeSettings::default())
        .insert_resource(PlayerSettings::default())
        .insert_resource(if run.is_some() { GameState::default() } else { GameState::starting() })
        .init_resource::<CollisionWorld>()
        .init_resource::<CellTracker>()
        .init_resource::<Underwater>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                regenerate.before(PlayerSet),
                global_keys,
                (track_cell, game_clock).chain().after(PlayerSet),
                animate_goal.after(PlayerSet),
                draw_paths,
                sync_cursor,
                pause_on_focus_loss,
                apply_fov.after(PlayerSet),
                update_fog.after(PlayerSet),
                textures::add_mipmaps,
                rooms::detail.after(PlayerSet),
                trees::grow.after(PlayerSet).run_if(resource_exists::<trees::Trees>),
            ),
        )
        .add_systems(PreUpdate, (click_aside, click_off).after(bevy::input::InputSystems))
        .add_systems(EguiPrimaryContextPass, ui::ui)
        .add_plugins(debug::DebugPlugin);
    // (In a browser the game goes on after `run` is back, the page's to
    // end.)
    #[cfg(target_arch = "wasm32")]
    app.add_plugins(web::WebPlugin).run();
    #[cfg(not(target_arch = "wasm32"))]
    {
        let exit = app.run();
        leave(app, exit);
    }
}

/// The game's window; in a browser, the page's canvas (`#game`), as big as
/// what it's in.
fn window() -> Window {
    let window = Window { title: "Polyhedral maze".into(), ..default() };
    #[cfg(target_arch = "wasm32")]
    let window = Window { canvas: Some("#game".into()), fit_canvas_to_parent: true, ..window };
    window
}

/// The game's over: the app's dropped (what it holds open is written out),
/// then the process ends there and then. Left to end as a program usually
/// does, the graphics driver's own tidying up runs while pipelines are still
/// being compiled on other threads (there are some for a good while after a
/// world's made), and it falls over: a segfault as the game shuts, and a
/// core dump of all it had in memory.
#[cfg(not(target_arch = "wasm32"))]
fn leave(app: App, exit: AppExit) -> ! {
    drop(app);
    let code = match exit {
        AppExit::Success => 0,
        AppExit::Error(code) => code.get() as i32,
    };
    #[cfg(unix)]
    {
        use std::io::Write;
        unsafe extern "C" {
            safe fn _exit(code: i32) -> !;
        }
        let _ = std::io::stdout().flush();
        _exit(code)
    }
    #[cfg(not(unix))]
    std::process::exit(code)
}

// ---------------------------------------------------------------------------
// Resources

/// Top-level kind of generator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Category {
    #[default]
    Maze,
    Procedural,
    /// Hand-made worlds ([`procedural::Preset`]).
    Preset,
}

#[derive(Resource, Clone, PartialEq, Debug)]
pub struct MazeSettings {
    pub category: Category,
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
    pub procedural: ProcSettings,
    pub preset: procedural::Preset,
}

impl Default for MazeSettings {
    fn default() -> Self {
        Self {
            category: Category::Maze,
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
            procedural: ProcSettings::default(),
            preset: procedural::Preset::default(),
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

    pub fn shape_name(&self) -> String {
        match (self.category, self.dim) {
            (Category::Procedural, _) => self.procedural.name(),
            (Category::Preset, _) => self.preset.name().to_string(),
            (Category::Maze, Dim::Two) => self.tiling.name().to_string(),
            (Category::Maze, Dim::Three) => self.honeycomb.name().to_string(),
        }
    }

    /// Enclosed mazes (and caves) get a dark, foggy look; open worlds a sky.
    pub fn enclosed(&self) -> bool {
        match self.category {
            Category::Maze => self.dim == Dim::Three || self.ceiling,
            Category::Procedural => self.procedural.roofed(),
            Category::Preset => self.preset.roofed(),
        }
    }
}

/// What falling off the bottom of the world (below
/// [`CurrentWorld::fall_limit`]) does to whoever and whatever falls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum OutOfBounds {
    /// Back onto it: the player where they last stood (in a maze, at the
    /// start), a creature where it appeared (an ally by the player). Props
    /// and vehicles, with nowhere to be put back, are gone.
    #[default]
    Warp,
    /// Dead: the player (back at the start, as after any death), creatures;
    /// props and vehicles gone.
    Kill,
    /// Nothing: they fall on, all of them.
    Nothing,
}

impl OutOfBounds {
    pub const ALL: [OutOfBounds; 3] = [OutOfBounds::Warp, OutOfBounds::Kill, OutOfBounds::Nothing];

    pub fn name(self) -> &'static str {
        match self {
            OutOfBounds::Warp => "Back on it",
            OutOfBounds::Kill => "Dies",
            OutOfBounds::Nothing => "Falls on",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            OutOfBounds::Warp => "You're put back where you last stood, creatures where they appeared (allies by you); props and vehicles are gone",
            OutOfBounds::Kill => "You die (and come back at the start), creatures die; props and vehicles are gone",
            OutOfBounds::Nothing => "Everything falls on, for good",
        }
    }

    /// The one named `name` by the start of its name in the code (warp,
    /// kill, nothing), any case.
    pub fn named(name: &str) -> Option<OutOfBounds> {
        let name = name.to_lowercase();
        OutOfBounds::ALL.into_iter().find(|o| !name.is_empty() && format!("{o:?}").to_lowercase().starts_with(&name))
    }
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct PlayerSettings {
    pub sensitivity: f32,
    pub fov: f32,
    pub walk_speed: f32,
    pub jump_height: f32,
    pub fly_speed: f32,
    /// Swimming speed (m/s).
    pub swim_speed: f32,
    /// Landing from higher than `safe_fall` (m) hurts, by `fall_damage`
    /// for each metre more (none: no fall damage).
    pub safe_fall: f32,
    pub fall_damage: f32,
    /// What falling off the bottom of the world does (to the player,
    /// creatures, props and vehicles alike).
    pub out_of_bounds: OutOfBounds,
    /// What the body is to the world: a capsule or a cylinder.
    pub body: player::BodyShape,
    /// A cylinder's lifted onto edges it walks into up to this high (m).
    pub step_height: f32,
    /// The steepest slope that's ground to the player (degrees from level):
    /// walked up and stood on; steeper, it's slid down and not climbed.
    pub max_slope: f32,
    /// Full health.
    pub health: f32,
    /// What's in hand (the scroll wheel picks).
    pub weapon: Weapon,
    /// The weapons the player has, in the order they were picked up (empty
    /// hands always, not among them), at most [`CARRY`]: the wheel goes
    /// through them in this order after empty hands, and the number keys
    /// after 1 (empty hands) pick them in turn.
    pub carried: Vec<Weapon>,
    /// Damage per shot.
    pub gun_damage: f32,
    /// Shots per second while the button is held.
    pub fire_rate: f32,
    /// The javelin: how fast it's thrown (m/s), how hard it falls (m/s²),
    /// how much it hurts and how long the next one takes to come to hand (s).
    pub javelin_speed: f32,
    pub javelin_gravity: f32,
    pub javelin_damage: f32,
    pub javelin_reload: f32,
    /// Riding a javelin (holding right click) along its arc: how quickly it
    /// speeds up (m/s², below zero slowing down).
    pub ride_accel: f32,
    /// Show where a javelin in hand would fly.
    pub javelin_guide: bool,
    /// Energy balls: one more every so often (s) while they're in hand, up
    /// to how many; how fast they fly (m/s) and how much each hurts.
    pub energy_interval: f32,
    pub energy_max: u32,
    pub energy_speed: f32,
    pub energy_damage: f32,
    /// The shotgun's damage for each of its pellets, the machine gun's for
    /// each bullet, and the railgun's for each one it goes through.
    pub shotgun_damage: f32,
    pub smg_damage: f32,
    pub rail_damage: f32,
    /// Rockets and grenades: how much a blast hurts at its middle; how fast
    /// any blast throws what's right by it (m/s); and how much of the
    /// player's own they feel (a share: the throw is all there).
    pub rocket_damage: f32,
    pub grenade_damage: f32,
    /// A demolition charge's, likewise ([`charges`]).
    pub charge_damage: f32,
    pub blast_push: f32,
    pub self_damage: f32,
    /// How many times as much a shot (or a cut) through a creature's head
    /// hurts.
    pub headshot: f32,
    /// Friendly fire: shots, blasts, thrown things and blades hurt those on
    /// their own side too (the player and allies each other, enemies each
    /// other), not only the other sides and the wildlife. (Never whoever
    /// fired them, but the player by their own blast: see `self_damage`.)
    pub friendly_fire: bool,
    /// The railgun's kick: how fast each shot shoves the player back (m/s).
    pub rail_kick: f32,
    /// The sword: how much a swing hurts each one it cuts, and how far it
    /// reaches from the eye (m: the radius of the swing).
    pub sword_damage: f32,
    pub sword_reach: f32,
    /// How far either side of the crosshair a swing sweeps (degrees).
    pub sword_arc: f32,
    /// The hammer (swung as the sword is and as far, but slower, hurting
    /// more: see [`sword`]): how many times as hard it knocks whoever it
    /// hits.
    pub hammer_knock: f32,
    /// The bow: how fast an arrow flies at full draw (m/s), how much it
    /// hurts then, and how long drawing it all the way takes (s).
    pub bow_speed: f32,
    pub bow_damage: f32,
    pub bow_draw: f32,
    /// The ball and chain cannon ([`chain`]): how big its ball is (m
    /// across: it's iron, so as heavy as that makes it), how long its chain
    /// is (m), how fast right click winds it in (m/s), and which end
    /// winding draws in: the player to the ball, the ball to the player, or
    /// both together, as heavy as each is against the other.
    pub chain_ball: f32,
    pub chain_length: f32,
    pub chain_reel: f32,
    pub chain_retract: chain::Retract,
    /// Ammunition never runs out (clips still empty and reload); and how
    /// many boxes of it (and of health) lie about a new world.
    pub unlimited_ammo: bool,
    /// The guns and launchers fire from a clip, reloaded (R, or by itself
    /// when it's empty) from what's carried ([`combat::Weapon::clip`]).
    pub reloading: bool,
    pub pickups: u32,
    /// Third person: seconds to turn about on the spot.
    pub turn_time: f32,
    /// Third person: the tightest circle the body can run round at the
    /// walking speed (m); it grows with the square of the speed.
    pub turn_radius: f32,
    /// Third person: how quickly the body speeds up and brakes (m/s²).
    pub acceleration: f32,
    pub braking: f32,
    /// Third person: how far behind the camera follows.
    pub camera_distance: f32,
    /// Third person on foot: where the camera's kept, behind the head or
    /// over a shoulder; how far to the side over a shoulder (m: aiming
    /// too); and aiming, how far behind it comes in to (m).
    pub shoulder: player::Shoulder,
    pub shoulder_offset: f32,
    pub aim_distance: f32,
    /// Aiming (middle click): how many times as big what's ahead looks
    /// down a weapon's sights, and through the railgun's scope.
    pub aim_zoom: f32,
    pub scope_zoom: f32,
    /// Flying (or in noclip) where down turns as the body goes (a world of
    /// planetoids): the view keeps looking the same way, only rolling about
    /// its line of sight to stand upright for the pull, so the body flies
    /// on straight the way it's pointed ([`player::hold_look`]); off, the
    /// view's carried round with the way up, following the ground below.
    /// With `hold_look_on_foot` too, on foot as well: walking (so round a
    /// small ball the ground ahead tips away under a view that doesn't
    /// follow it), falling, jumping, gliding and on the board.
    pub hold_look: bool,
    pub hold_look_on_foot: bool,
    /// Where down turns, how long (s) the view takes to come round after it
    /// (most of the way: it eases in, trailing behind as down goes on
    /// turning; a twentieth of a second at first); none, it keeps up at once
    /// on the ground ([`player::keep_upright`]).
    pub turn_ease: f32,
    /// Come out of a warp turned, how long (s) the view takes to come
    /// upright (most of the way: each moment a share of what's left, so
    /// quickly at first and slowing right down as it gets there); none, at
    /// a steady rate, stopping dead.
    pub warp_ease: f32,
    /// The surfboard: hold Ctrl to ride it.
    pub surfboard: bool,
    /// Surfboard: how high it floats (the gap under the feet, m), and how
    /// stiff its hover is, as how often it bounces (Hz).
    pub hover_height: f32,
    pub hover_bounce: f32,
    /// Surfboard: how hard looking up or down while going forwards lifts or
    /// lowers it, as a share of gravity (under 1, so it can't fly off).
    pub board_lift: f32,
    /// Surfboard: top speed (m/s), how hard it speeds up and steers (m/s²),
    /// and the friction slowing its glide (m/s²).
    pub board_speed: f32,
    pub board_thrust: f32,
    pub board_friction: f32,
    /// The dash (jumping again in mid-air): on or off, which way it goes,
    /// how fast (m/s), for how long (s), and how long after one starts the
    /// next can (s).
    pub dash: bool,
    pub dash_mode: DashMode,
    pub dash_speed: f32,
    pub dash_time: f32,
    pub dash_cooldown: f32,
    /// The hang glider: G opens it (and folds it). Its best glide ratio
    /// (metres on for each metre down), its wing's area (m²: bigger floats
    /// more slowly) and how far it banks into a turn at most (degrees).
    pub glider: bool,
    pub glide_ratio: f32,
    pub wing_area: f32,
    pub bank: f32,
    /// The grappling hook ([`tools`]): how far it reaches (m), how fast
    /// it's thrown out (m/s), how fast it reels in (m/s; none: it only
    /// holds, to swing on) and how short it reels in to at the least (m).
    /// Blink: how far it goes (m).
    pub grapple_reach: f32,
    pub grapple_speed: f32,
    pub reel_speed: f32,
    pub grapple_min: f32,
    pub blink_reach: f32,
    /// The flashlight ([`flashlight`]; I turns it on and off): how bright
    /// (lumens), how far it lights (m), how wide its beam is (degrees
    /// across), and whether what it lights casts shadows.
    pub flashlight_power: f32,
    pub flashlight_range: f32,
    pub flashlight_beam: f32,
    pub flashlight_shadows: bool,
    /// How many pieces of what's been torn apart (gibs) are kept at once:
    /// more, and the oldest go (none: none are made).
    pub gibs: u32,
    /// How near the camera a building's drawn in full, its insides and
    /// its panes of glass (m); further off, its outside alone, its windows
    /// drawn on it ([`rooms::detail`]). 0: every one as from afar.
    pub building_detail: f32,
    /// And how much further off than that one drawn in full stays so (m),
    /// so that it doesn't change back and forth about that far off.
    pub building_slack: f32,
    /// Creatures go limp (ragdolls) when knocked hard, then get up
    /// ([`ragdoll`]); off, they don't (corpses still fall limp).
    pub ragdolls: bool,
    /// Drawn over the world: hitboxes, and the nav ([`overlay`]).
    pub show_hitboxes: bool,
    /// The world's own meshes drawn as wireframes over themselves too
    /// ([`overlay::LevelMesh`]).
    pub show_wireframe: bool,
    pub show_nav: bool,
    /// How bright the lamps in buildings are (1 as they're made; 0 off):
    /// their baked light, their glow, the lights they shine on what moves
    /// ([`lamps`]).
    pub interior_lights: f32,
    /// Props break under shots, blasts, blows and hard knocks (crates,
    /// wood, ice and foam: [`physics::Stuff::strength`]).
    pub prop_damage: bool,
    /// Vehicles: change gear by hand (Z down, X up) rather than leave it
    /// to the gearbox.
    pub manual_gears: bool,
    /// Vehicles: how they turn, and whether they steer themselves the way
    /// the camera looks (A and D do nothing then, and the view doesn't
    /// turn with them).
    pub handling: vehicles::Handling,
    pub steer_by_camera: bool,
    /// Vehicles: their indicators flash by themselves while the steering's
    /// held well over at low speed (off: they don't flash at all).
    pub auto_indicators: bool,
    /// Vehicles: in first person, the view goes with the head as it's
    /// thrown about in the seat ([`vehicles::Sway`]; off: it's held where
    /// the seat has it, the body swaying all the same).
    pub view_sway: bool,
    /// Vehicles: which seat E gets into, of those free: the nearest, or the
    /// driver's unless the crosshair's on another ([`vehicles::SeatPick`]).
    pub seat_pick: vehicles::SeatPick,
    /// How the spawn tool's menu looks.
    pub spawn_look: spawn::Look,
    /// Vehicles: their wheels pull towards whatever surface they're over,
    /// as well as push off it (hard enough to drive up walls), so many
    /// times as hard as usual.
    pub sticky_wheels: bool,
    pub sticky_strength: f32,
    /// Vehicles: wear out under shots, blasts, blows and crashes (smoking,
    /// then burning, then blowing up into a wreck), and how much they take
    /// (so many times as much as usual).
    pub vehicle_damage: bool,
    pub vehicle_toughness: f32,
    /// The time of day (hours, 0 to 24) and whether it goes round by
    /// itself, a whole day taking `day_length` minutes ([`sky`]).
    pub time_of_day: f32,
    pub day_cycle: bool,
    pub day_length: f32,
    /// What the sky's like over open worlds: the sun's path and how bright
    /// it is, the sky's colours, clouds ([`sky::SkySettings`]).
    pub sky: sky::SkySettings,
    /// Where there's no sun (a maze with a ceiling, caves): no light of
    /// the world's own at all, only what's carried (the lamp, the
    /// flashlight) and what shines there ([`sky`]).
    pub pitch_dark: bool,
    /// The fog: as the map has it ([`CurrentWorld::fog`]), or as set here:
    /// from how far off it starts to where it hides everything (m from the
    /// eye).
    pub fog_override: bool,
    pub fog_start: f32,
    pub fog_end: f32,
    /// Shadows ([`shadows`]): the sun's and the moon's (in open worlds),
    /// out to how far from the eye (m), in how many cascades, on how big a
    /// map (an index into [`shadows::MAP_SIZES`]), softened or not; and
    /// whether lamps cast them too.
    pub shadows: bool,
    pub shadow_distance: f32,
    pub shadow_cascades: u32,
    pub shadow_quality: usize,
    pub soft_shadows: bool,
    pub lamp_shadows: bool,
    /// Whether blasts break the world ([`destruction`]): its own ground and
    /// walls, what's built on it (pieces put up, buildings of rooms), and
    /// whether what's cut loose falls. And how big a bite one takes, next
    /// to how big they come.
    pub destruction: bool,
    pub break_ground: bool,
    pub break_built: bool,
    pub collapse: bool,
    pub crater: f32,
    /// The gravity gun: how far off it picks things up, holds and shoves
    /// them (m), and the heaviest it moves at full speed (kg: heavier ones
    /// go slower), or without limit.
    pub gravity_reach: f32,
    pub gravity_strength: f32,
    pub gravity_unlimited_reach: bool,
    pub gravity_unlimited_strength: bool,
}

impl PlayerSettings {
    /// What's a matter of taste, or of what the machine can draw, taken
    /// from `other`: how things look and how the view's held, none of
    /// which makes a game easier. (And how many pickups a world's made
    /// with: that's the world's.)
    pub fn looks_from(&mut self, other: &PlayerSettings) {
        let o = other.clone();
        (self.sensitivity, self.fov, self.camera_distance, self.shoulder, self.shoulder_offset) = (o.sensitivity, o.fov, o.camera_distance, o.shoulder, o.shoulder_offset);
        (self.aim_distance, self.aim_zoom, self.scope_zoom, self.hold_look, self.hold_look_on_foot) = (o.aim_distance, o.aim_zoom, o.scope_zoom, o.hold_look, o.hold_look_on_foot);
        (self.turn_ease, self.warp_ease, self.view_sway, self.seat_pick, self.spawn_look) = (o.turn_ease, o.warp_ease, o.view_sway, o.seat_pick, o.spawn_look);
        (self.flashlight_power, self.flashlight_range, self.flashlight_beam, self.flashlight_shadows) = (o.flashlight_power, o.flashlight_range, o.flashlight_beam, o.flashlight_shadows);
        (self.gibs, self.ragdolls, self.show_hitboxes, self.show_wireframe, self.show_nav, self.interior_lights) = (o.gibs, o.ragdolls, o.show_hitboxes, o.show_wireframe, o.show_nav, o.interior_lights);
        (self.building_detail, self.building_slack) = (o.building_detail, o.building_slack);
        (self.manual_gears, self.steer_by_camera, self.auto_indicators, self.pickups) = (o.manual_gears, o.steer_by_camera, o.auto_indicators, o.pickups);
        (self.sky, self.pitch_dark, self.fog_override, self.fog_start, self.fog_end) = (o.sky, o.pitch_dark, o.fog_override, o.fog_start, o.fog_end);
        (self.shadows, self.shadow_distance, self.shadow_cascades, self.shadow_quality, self.soft_shadows, self.lamp_shadows) = (o.shadows, o.shadow_distance, o.shadow_cascades, o.shadow_quality, o.soft_shadows, o.lamp_shadows);
    }

    /// As the game comes, but for how it looks ([`Self::looks_from`]): what
    /// a minigame's played with, the same for everyone. (Its world too: that
    /// isn't to be broken, unless the minigame's about breaking it.)
    pub fn fair(&self) -> PlayerSettings {
        let mut fair = PlayerSettings::default();
        fair.looks_from(self);
        fair.destruction = false;
        fair
    }

    /// What of these makes a game what it is: all but how it looks, what's
    /// in hand and the time of day (which change by themselves). Two that
    /// differ in this aren't the same game.
    pub fn rules(&self) -> PlayerSettings {
        let usual = PlayerSettings::default();
        let mut rules = self.clone();
        rules.looks_from(&usual);
        (rules.weapon, rules.time_of_day, rules.day_cycle, rules.day_length) = (usual.weapon, usual.time_of_day, usual.day_cycle, usual.day_length);
        rules
    }

    /// The fog as set here (for when it overrides the map's): how far off
    /// it starts and where it hides everything (m), the one always beyond
    /// the other.
    pub fn fog(&self) -> (f32, f32) {
        let start = self.fog_start.max(0.0);
        (start, self.fog_end.max(start + 0.5))
    }
}

impl Default for PlayerSettings {
    fn default() -> Self {
        Self {
            sensitivity: 1.0,
            fov: 85.0,
            walk_speed: 5.0,
            jump_height: 1.2,
            fly_speed: 12.0,
            swim_speed: 3.5,
            safe_fall: 10.0,
            fall_damage: 3.0,
            out_of_bounds: OutOfBounds::Warp,
            body: player::BodyShape::Capsule,
            step_height: 0.3,
            max_slope: 60.0,
            health: 100.0,
            weapon: Weapon::Gun,
            carried: vec![Weapon::Gun, Weapon::Gravity, Weapon::Spawner],
            gun_damage: 25.0,
            fire_rate: 4.0,
            javelin_speed: 30.0,
            javelin_gravity: 12.0,
            javelin_damage: 60.0,
            javelin_reload: 0.6,
            ride_accel: 5.0,
            javelin_guide: true,
            energy_interval: 0.4,
            energy_max: 8,
            energy_speed: 30.0,
            energy_damage: 25.0,
            shotgun_damage: 9.0,
            smg_damage: 9.0,
            rail_damage: 130.0,
            rocket_damage: 90.0,
            grenade_damage: 100.0,
            charge_damage: 140.0,
            blast_push: 15.0,
            self_damage: 0.3,
            headshot: 1.5,
            friendly_fire: false,
            rail_kick: 9.0,
            sword_damage: 55.0,
            sword_reach: 2.4,
            sword_arc: 72.0,
            hammer_knock: 10.0,
            bow_speed: 60.0,
            bow_damage: 90.0,
            bow_draw: 0.7,
            chain_ball: 0.2,
            chain_length: 20.0,
            chain_reel: 12.0,
            chain_retract: chain::Retract::ToBall,
            unlimited_ammo: false,
            reloading: true,
            pickups: 14,
            turn_time: 0.3,
            turn_radius: 1.0,
            acceleration: 20.0,
            braking: 30.0,
            camera_distance: 3.5,
            shoulder: player::Shoulder::Behind,
            shoulder_offset: 0.75,
            aim_distance: 2.4,
            aim_zoom: 1.5,
            scope_zoom: 4.0,
            hold_look: false,
            hold_look_on_foot: false,
            turn_ease: 0.05,
            warp_ease: 0.08,
            surfboard: false,
            hover_height: 0.45,
            hover_bounce: 1.1,
            board_lift: 0.6,
            board_speed: 14.0,
            board_thrust: 20.0,
            board_friction: 2.0,
            dash: false,
            dash_mode: DashMode::LookKeys,
            dash_speed: 18.0,
            dash_time: 0.25,
            dash_cooldown: 0.5,
            glider: false,
            glide_ratio: 8.0,
            wing_area: 14.0,
            bank: 40.0,
            grapple_reach: 60.0,
            grapple_speed: 90.0,
            grapple_min: player::SHORTEST,
            reel_speed: 14.0,
            blink_reach: 25.0,
            flashlight_power: 4.0e6,
            flashlight_range: 60.0,
            flashlight_beam: 45.0,
            flashlight_shadows: true,
            gibs: 400,
            building_detail: rooms::NEAR,
            building_slack: rooms::SLACK,
            ragdolls: true,
            show_hitboxes: false,
            show_wireframe: false,
            show_nav: false,
            interior_lights: 1.0,
            prop_damage: true,
            destruction: true,
            break_ground: true,
            break_built: true,
            collapse: true,
            crater: 1.0,
            manual_gears: false,
            handling: vehicles::Handling::DEFAULT,
            steer_by_camera: false,
            auto_indicators: false,
            view_sway: false,
            seat_pick: vehicles::SeatPick::Aimed,
            spawn_look: spawn::Look::Wheel,
            sticky_wheels: false,
            sticky_strength: 1.0,
            vehicle_damage: true,
            vehicle_toughness: 1.0,
            time_of_day: 13.0,
            day_cycle: false,
            day_length: 20.0,
            sky: sky::SkySettings::default(),
            pitch_dark: false,
            fog_override: false,
            fog_start: 20.0,
            fog_end: 200.0,
            shadows: true,
            shadow_distance: 150.0,
            shadow_cascades: 3,
            shadow_quality: 1,
            soft_shadows: true,
            lamp_shadows: false,
            gravity_reach: 20.0,
            gravity_strength: 150.0,
            gravity_unlimited_reach: false,
            gravity_unlimited_strength: false,
        }
    }
}

/// How many weapons can be carried at once (besides empty hands).
pub const CARRY: usize = 15;

impl PlayerSettings {
    /// The player has `weapon` (empty hands always).
    pub fn carries(&self, weapon: Weapon) -> bool {
        weapon == Weapon::Empty || self.carried.contains(&weapon)
    }

    /// `weapon` carried from now on, after the others, if there's room for
    /// it (no more than `most`): false if there isn't. (Already carried:
    /// true, where it was.)
    pub fn give_up_to(&mut self, weapon: Weapon, most: usize) -> bool {
        if self.carries(weapon) {
            return true;
        }
        if self.carried.len() >= most {
            return false;
        }
        self.carried.push(weapon);
        true
    }

    /// `weapon` carried from now on, if there's room ([`CARRY`]).
    pub fn give(&mut self, weapon: Weapon) -> bool {
        self.give_up_to(weapon, CARRY)
    }

    /// `weapon` no longer carried; if it was in hand, the one before it in
    /// the list is (or empty hands). False if it wasn't carried.
    pub fn drop_weapon(&mut self, weapon: Weapon) -> bool {
        let Some(k) = self.carried.iter().position(|w| *w == weapon) else { return false };
        self.carried.remove(k);
        if self.weapon == weapon {
            self.weapon = k.checked_sub(1).map_or(Weapon::Empty, |j| self.carried[j]);
        }
        true
    }

    /// What the wheel goes through, in order: empty hands, then those
    /// carried.
    pub fn slots(&self) -> impl Iterator<Item = Weapon> + '_ {
        std::iter::once(Weapon::Empty).chain(self.carried.iter().copied())
    }

    /// `steps` further along [`PlayerSettings::slots`] from what's in hand
    /// (back if negative), round and round.
    pub fn cycle(&self, steps: i32) -> Weapon {
        let slots: Vec<Weapon> = self.slots().collect();
        let at = slots.iter().position(|w| *w == self.weapon).unwrap_or(0) as i32;
        slots[(at + steps).rem_euclid(slots.len() as i32) as usize]
    }
}

/// The pages of the menu: what world to make next, then how the game plays
/// (in parts), and the keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MenuTab {
    #[default]
    World,
    Mode,
    Player,
    Mobility,
    Weapons,
    Creatures,
    Vehicles,
    Physics,
    Destruction,
    Camera,
    Sky,
    Effects,
    Controls,
}

impl MenuTab {
    pub const ALL: [MenuTab; 13] = [
        MenuTab::World,
        MenuTab::Mode,
        MenuTab::Player,
        MenuTab::Mobility,
        MenuTab::Weapons,
        MenuTab::Creatures,
        MenuTab::Vehicles,
        MenuTab::Physics,
        MenuTab::Destruction,
        MenuTab::Camera,
        MenuTab::Sky,
        MenuTab::Effects,
        MenuTab::Controls,
    ];

    pub fn name(self) -> &'static str {
        match self {
            MenuTab::World => "World",
            MenuTab::Mode => "Game mode",
            MenuTab::Player => "Player",
            MenuTab::Mobility => "Mobility",
            MenuTab::Weapons => "Weapons",
            MenuTab::Creatures => "Creatures",
            MenuTab::Vehicles => "Vehicles",
            MenuTab::Physics => "Physics",
            MenuTab::Destruction => "Destruction",
            MenuTab::Camera => "Camera",
            MenuTab::Sky => "Sky and light",
            MenuTab::Effects => "Effects",
            MenuTab::Controls => "Controls",
        }
    }

    /// The page named `name` (by its start; any case, spaces or not);
    /// "settings" is the first of the settings, "generation" the world.
    pub fn named(name: &str) -> Option<MenuTab> {
        let plain = |n: &str| n.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
        let name = plain(name);
        match name.as_str() {
            "" => None,
            "settings" => Some(MenuTab::Player),
            "generation" => Some(MenuTab::World),
            _ => MenuTab::ALL.into_iter().find(|t| plain(t.name()).starts_with(&name)),
        }
    }

    /// One of the pages of settings (which can be put back to how they
    /// were at the start).
    pub fn settings(self) -> bool {
        !matches!(self, MenuTab::World | MenuTab::Mode | MenuTab::Controls)
    }
}

#[derive(Resource)]
pub struct GameState {
    pub menu_open: bool,
    pub menu_tab: MenuTab,
    pub win_dialog: bool,
    pub regenerate: bool,
    pub show_path: bool,
    pub show_trail: bool,
    pub show_help: bool,
    /// The spawn menu is open: the game goes on, but the mouse is for the
    /// menu; or, once the world's clicked on, left open beside it, what it
    /// spawns still shown where it would go (`spawn_aside`), while the mouse
    /// looks round and aims (Q brings it back to the menu).
    pub spawn_menu: bool,
    pub spawn_aside: bool,
    /// 3D models instead of sprites for the enemies and the gun.
    pub models: bool,
    /// The simulation's paused (K): everything but the player stands still
    /// (props, vehicles, creatures, shots in flight, the time of day),
    /// while the player goes about (and can spawn and join things).
    pub frozen: bool,
    pub elapsed: f32,
    pub won: Option<f32>,
    pub used_noclip: bool,
    /// Flown (F), at any time since the world was made.
    pub used_fly: bool,
    pub used_hints: bool,
    /// Something's been spawned, or a tool of the spawn menu's used (a
    /// creature driven, however that was begun), since the world was made.
    pub used_spawn: bool,
    /// A minigame: a setting that makes it what it is was changed while it
    /// was played; the player's health went up.
    pub used_settings: bool,
    pub used_heal: bool,
    /// A minigame: the simulation was paused (K) while it was played, and
    /// whoever played it went about among what was stopped.
    pub used_pause: bool,
    /// Why the last "Generate" was refused, shown in the menu.
    pub error: Option<String>,
    /// The next world made is the tutorial, whatever the World page says
    /// (as the game starts: [`GameState::starting`]).
    pub tutorial: bool,
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            menu_open: true,
            menu_tab: MenuTab::World,
            win_dialog: false,
            regenerate: true,
            show_path: false,
            show_trail: false,
            show_help: true,
            spawn_menu: false,
            spawn_aside: false,
            models: true,
            frozen: false,
            elapsed: 0.0,
            won: None,
            used_noclip: false,
            used_fly: false,
            used_hints: false,
            used_spawn: false,
            used_settings: false,
            used_heal: false,
            used_pause: false,
            error: None,
            tutorial: false,
        }
    }
}

impl GameState {
    /// As the game starts: in the tutorial ([`tutorial`]), played at once
    /// (the menu shut).
    pub fn starting() -> Self {
        Self { menu_open: false, tutorial: true, ..default() }
    }

    /// The player has control (no menu or dialog in the way).
    pub fn playing(&self) -> bool {
        !self.menu_open && !self.win_dialog
    }

    /// The mouse looks around and shoots (not busy with the spawn menu).
    pub fn aiming(&self) -> bool {
        self.playing() && (!self.spawn_menu || self.spawn_aside)
    }

    /// The spawn menu has the mouse (it's open, and not left aside).
    pub fn in_spawn_menu(&self) -> bool {
        self.spawn_menu && !self.spawn_aside
    }

    /// The world moves on (playing, and the simulation isn't paused).
    pub fn simulating(&self) -> bool {
        self.playing() && !self.frozen
    }

    /// What the player's had since the world was made that a minigame's
    /// leaderboards don't allow: flying, through walls or not, and the
    /// spawn menu's things and tools. None: nothing, the game counts.
    pub fn helped(&self) -> Option<String> {
        let by: Vec<&str> = [(self.used_noclip, "noclip"), (self.used_fly, "flying"), (self.used_spawn, "the spawn menu"), (self.used_settings, "changed settings"), (self.used_heal, "healing"), (self.used_pause, "the simulation paused")].into_iter().filter(|(used, _)| *used).map(|(_, what)| what).collect();
        match by[..] {
            [] => None,
            [one] => Some(format!("with {one}")),
            [ref most @ .., last] => Some(format!("with {} and {last}", most.join(", "))),
        }
    }
}

/// What the current world was generated as.
pub enum Level {
    Maze {
        maze: Maze,
        build: BuildParams,
        /// Convex polygons before and after merging coplanar neighbours.
        polygons: (usize, usize),
    },
    Procedural(Box<procedural::World>),
}

/// The world currently loaded. Mazes and procedural worlds look alike from
/// outside: cells (for procedural worlds, the nodes of their navigation
/// graph) with a start, a goal and routes between them.
#[derive(Resource)]
pub struct CurrentWorld {
    pub level: Level,
    pub settings: MazeSettings,
    pub generation_ms: f32,
    /// Rendered triangles and vertices.
    pub triangles: usize,
    pub vertices: usize,
}

/// Eye height of a player standing on the ground.
const STAND: f32 = HALF + RADIUS + EYE + 0.02;

/// How far about (m) [`place`] looks for nodes on the same level, and how
/// many it looks for a clear way to.
const PLACE: (f32, usize) = (8.0, 12);

/// The node of `nav` that `pos` (the middle of a body) is at: the nearest,
/// but by buildings, where the nearest can be one through a wall or a
/// floor, the nearest on the same level (about where its feet are) that it
/// has a clear way to; else the nearest it has a clear way to; else the
/// one it was at (`prev`), if that's still near (halfway up a long flight
/// of stairs); else (none in sight: the streets' nodes are far apart) the
/// nearest out of doors. Never one the far side of an open warp's end from
/// it (straight on through one is somewhere else), if there's another about.
fn place(nav: &procedural::NavGraph, pos: Vec3, prev: Option<u32>, world: &mut CollisionWorld) -> Option<u32> {
    let lift = Vec3::Y * (HALF + RADIUS);
    let here = |world: &CollisionWorld, k: &u32| world.warps.is_empty() || world.warps.stop(pos, nav.nodes[*k as usize] + lift).is_none();
    let nearest = nav.nearest(pos)?;
    let nearest = if here(world, &nearest) { nearest } else { nav.near(pos, PLACE.0).into_iter().find(|k| here(world, k)).unwrap_or(nearest) };
    let about = nav.near(pos, PLACE.0);
    if !nav.indoor[nearest as usize] && !about.iter().any(|k| nav.indoor[*k as usize]) {
        return Some(nearest);
    }
    let feet = pos.y - (HALF + RADIUS);
    let level = |k: &u32| (nav.nodes[*k as usize].y - feet).abs() < 0.9;
    let mut sees = |k: &u32| here(world, k) && world.clear(pos, nav.nodes[*k as usize] + lift);
    let found = about.iter().filter(|k| level(k)).take(PLACE.1).find(|k| sees(k)).or_else(|| about.iter().take(PLACE.1).find(|k| sees(k)));
    let kept = prev.filter(|k| nav.nodes.get(*k as usize).is_some_and(|p| p.distance(pos) < PLACE.0 * 1.5));
    found.copied().or(kept).or_else(|| nav.nearest_outdoors(pos)).or(Some(nearest))
}

impl CurrentWorld {
    /// The tutorial's rooms and what's in them, if this is the tutorial.
    pub fn tutorial(&self) -> Option<&procedural::tutorial::Layout> {
        match &self.level {
            Level::Procedural(w) => w.tutorial.as_deref(),
            Level::Maze { .. } => None,
        }
    }

    /// How high the bottom of it is, as it was made. (None where down
    /// isn't the same way everywhere, and nothing's the bottom.)
    pub fn bottom(&self) -> Option<f32> {
        match &self.level {
            Level::Maze { .. } => Some(self.bounds().0.y),
            Level::Procedural(w) => w.pull.level().then_some(w.min.y),
        }
    }

    pub fn maze(&self) -> Option<&Maze> {
        match &self.level {
            Level::Maze { maze, .. } => Some(maze),
            Level::Procedural(_) => None,
        }
    }

    pub fn cell_count(&self) -> usize {
        match &self.level {
            Level::Maze { maze, .. } => maze.geo.cells.len(),
            Level::Procedural(w) => w.nav.nodes.len(),
        }
    }

    pub fn start(&self) -> u32 {
        match &self.level {
            Level::Maze { maze, .. } => maze.start,
            Level::Procedural(w) => w.start,
        }
    }

    pub fn goal(&self) -> u32 {
        match &self.level {
            Level::Maze { maze, .. } => maze.goal,
            Level::Procedural(w) => w.goal,
        }
    }

    /// Where to put the player's eye when spawning in a cell.
    pub fn cell_eye(&self, cell: u32) -> Vec3 {
        match &self.level {
            Level::Maze { maze, .. } => {
                let c = maze.geo.cells[cell as usize].center;
                match maze.geo.dim {
                    Dim::Two => Vec3::new(c.x, STAND, c.z),
                    Dim::Three => c,
                }
            }
            Level::Procedural(w) => w.floor_at(cell) + self.up(w.floor_at(cell)) * STAND,
        }
    }

    /// Which way up is at `p`: straight up, but in a world with masses of
    /// its own that pull ([`procedural::pull`]; the collision world has the
    /// same, for whatever moves through it: `CollisionWorld::pull`).
    pub fn up(&self, p: Vec3) -> Vec3 {
        match &self.level {
            Level::Procedural(w) => w.pull.up(p),
            Level::Maze { .. } => Vec3::Y,
        }
    }

    /// Whether down is the same everywhere in it (as in every world but
    /// those with masses of their own).
    pub fn level(&self) -> bool {
        match &self.level {
            Level::Procedural(w) => w.pull.level(),
            Level::Maze { .. } => true,
        }
    }

    /// Which way someone put down in `cell` faces: the way out of the
    /// start, there; anywhere else, towards the next cell (the nearest).
    pub fn facing_from(&self, cell: u32) -> Vec3 {
        if cell == self.start() {
            return self.start_facing();
        }
        let here = self.cell_floor(cell);
        let up = self.up(here);
        let ways = self.neighbours(cell, 0.0).into_iter().map(|c| self.cell_floor(c) - here).map(|d| d - up * d.dot(up));
        ways.filter(|d| d.length() > 0.1).min_by(|a, b| a.length().total_cmp(&b.length())).unwrap_or(self.start_facing())
    }

    /// Horizontal direction of the way out of the start cell.
    pub fn start_facing(&self) -> Vec3 {
        let maze = match &self.level {
            Level::Maze { maze, .. } => maze,
            Level::Procedural(w) => return w.facing,
        };
        let s = maze.start as usize;
        let cells = &maze.geo.cells;
        maze.adj[s]
            .iter()
            .filter(|(l, _)| maze.open[*l as usize])
            .map(|(_, nb)| cells[*nb as usize].center - cells[s].center)
            .max_by(|a, b| {
                let h = |v: &Vec3| Vec2::new(v.x, v.z).length() - v.y.abs();
                h(a).total_cmp(&h(b))
            })
            .unwrap_or(Vec3::NEG_Z)
    }

    pub fn goal_position(&self) -> Vec3 {
        match &self.level {
            Level::Maze { maze, .. } => {
                let c = maze.geo.cells[maze.goal as usize].center;
                match maze.geo.dim {
                    Dim::Two => Vec3::new(c.x, 1.3, c.z),
                    Dim::Three => c,
                }
            }
            // (Where a floor moves, on it as it is now.)
            Level::Procedural(w) => w.floor_at(w.goal) + self.up(w.floor_at(w.goal)) * 1.3,
        }
    }

    /// Box around the playable part of the world.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        match &self.level {
            Level::Maze { maze, build, .. } => {
                let geo = &maze.geo;
                let mut hi = geo.max;
                if geo.dim == Dim::Two {
                    hi.y = build.wall_height;
                }
                (geo.min, hi)
            }
            Level::Procedural(w) => (w.min, w.max),
        }
    }

    /// The cell `pos` (the middle of a body standing, or flying) is in,
    /// given the one it was in before (a procedural world's node: see
    /// [`place`]; `world` to look by).
    pub fn locate(&self, pos: Vec3, prev: Option<u32>, world: &mut CollisionWorld) -> Option<u32> {
        let maze = match &self.level {
            Level::Maze { maze, .. } => maze,
            Level::Procedural(w) => return place(&w.nav, pos, prev, world),
        };
        let geo = &maze.geo;
        let inside = |c: u32| (c as usize) < geo.cells.len() && geo.cell_contains(c as usize, pos, 1e-3);
        let mut cell = prev.filter(|c| inside(*c));
        if cell.is_none()
            && let Some(prev) = prev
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
        cell
    }

    /// Cells from `from` to the goal.
    pub fn path_to_goal(&self, from: u32) -> Vec<u32> {
        self.path(from, self.goal())
    }

    /// Cells along the shortest way from `from` to `to` (empty if none).
    pub fn path(&self, from: u32, to: u32) -> Vec<u32> {
        self.path_for(from, to, 0.0)
    }

    /// [`CurrentWorld::path`] for something `wide` across (m): not through
    /// a way narrower than that (a doorway, in a building).
    pub fn path_for(&self, from: u32, to: u32, wide: f32) -> Vec<u32> {
        match &self.level {
            Level::Maze { maze, .. } => maze.path(from, to),
            Level::Procedural(w) => w.nav.path_for(from, to, wide),
        }
    }

    /// Cells one open passage away (as wide as `wide`, at least).
    pub fn neighbours(&self, cell: u32, wide: f32) -> Vec<u32> {
        match &self.level {
            Level::Maze { maze, .. } => {
                maze.adj[cell as usize].iter().filter(|(l, _)| maze.open[*l as usize]).map(|(_, nb)| *nb).collect()
            }
            // (Not along one that goes through a warp's end.)
            Level::Procedural(w) => w.nav.adj[cell as usize].iter().filter(|(e, _)| w.nav.edges[*e as usize].width >= wide && !w.nav.is_cut(*e)).map(|(_, nb)| *nb).collect(),
        }
    }

    /// Whether `cell` is in a building (or on its roof, or just outside its
    /// door), where nothing's put at the start.
    pub fn indoor(&self, cell: u32) -> bool {
        match &self.level {
            Level::Maze { .. } => false,
            Level::Procedural(w) => w.nav.indoor.get(cell as usize).copied().unwrap_or(false),
        }
    }

    /// Whether `cell` is under a roof (in a building): flies there go by
    /// the routes, as under a maze's ceiling.
    pub fn covered(&self, cell: u32) -> bool {
        match &self.level {
            Level::Maze { .. } => false,
            Level::Procedural(w) => w.nav.covered.get(cell as usize).copied().unwrap_or(false),
        }
    }

    /// The middle of a cell, on its floor where it has one.
    pub fn cell_floor(&self, cell: u32) -> Vec3 {
        match &self.level {
            Level::Maze { maze, .. } => maze.geo.cells[cell as usize].center,
            Level::Procedural(w) => w.floor_at(cell),
        }
    }

    /// Cells enemies may appear in: a few passages and at least 10 m from
    /// the start (any but the start if that leaves none), out of doors.
    pub fn spawn_cells(&self) -> Vec<u32> {
        let start = self.start();
        let here = self.cell_floor(start);
        let n = self.cell_count() as u32;
        let far: Vec<bool> = match &self.level {
            Level::Maze { maze, .. } => maze.bfs(start).0.iter().map(|d| *d != u32::MAX && *d >= 3).collect(),
            Level::Procedural(w) => w.nav.dijkstra(start).0.iter().map(|d| d.is_finite() && *d >= 25.0).collect(),
        };
        let cells: Vec<u32> = (0..n).filter(|c| far[*c as usize] && self.cell_floor(*c).distance(here) >= 10.0 && !self.indoor(*c)).collect();
        if cells.is_empty() { self.outdoor_cells().into_iter().filter(|c| *c != start).collect() } else { cells }
    }

    /// All the cells out of doors (not in buildings: see
    /// [`CurrentWorld::indoor`]).
    pub fn outdoor_cells(&self) -> Vec<u32> {
        (0..self.cell_count() as u32).filter(|c| !self.indoor(*c)).collect()
    }

    /// Cells whose middle is within `radius` of `pos`, not under a roof
    /// (for flying over everything to).
    pub fn cells_near(&self, pos: Vec3, radius: f32) -> Vec<u32> {
        let near = |c: &u32| self.cell_floor(*c).distance_squared(pos) < radius * radius && !self.covered(*c);
        match &self.level {
            // (Those the nodes' grid finds, as near as it counts: heights
            // twice over.)
            Level::Procedural(w) => w.nav.near(pos, radius * 2.0).into_iter().filter(near).collect(),
            Level::Maze { .. } => (0..self.cell_count() as u32).filter(near).collect(),
        }
    }

    /// Points to draw a path of cells through, just above the ground.
    pub fn route_points(&self, path: &[u32]) -> Vec<Vec3> {
        self.route_through(path, 0.0).0
    }

    /// [`CurrentWorld::route_points`] for something `wide` across, and where
    /// the way goes through a warp (see `procedural::NavGraph::route_through`:
    /// the place among the points of the first past it, in the space it
    /// comes out in, and the end gone into); never, in a maze.
    pub fn route_through(&self, path: &[u32], wide: f32) -> (Vec<Vec3>, Vec<(usize, u64)>) {
        let maze = match &self.level {
            Level::Maze { maze, .. } => maze,
            Level::Procedural(w) => {
                // (Where a floor moves, on it as it is now.)
                let on = |p: Vec3| match &w.floor {
                    Some(floor) => Vec3::new(p.x, floor.height_now(Vec2::new(p.x, p.z)), p.z),
                    None => p,
                };
                let (points, through) = w.nav.route_through(path, wide);
                return (points.into_iter().map(|p| on(p) + self.up(p) * 0.3).collect(), through);
            }
        };
        let lift = if maze.geo.dim == Dim::Two { Vec3::Y * 0.12 } else { Vec3::ZERO };
        let cells = &maze.geo.cells;
        let mut pts = Vec::with_capacity(path.len() * 2);
        for w in path.windows(2) {
            pts.push(cells[w[0] as usize].center + lift);
            if let Some(l) = maze.link_between(w[0], w[1]) {
                pts.push(maze.geo.links[l as usize].point + lift);
            }
        }
        if let Some(last) = path.last() {
            pts.push(cells[*last as usize].center + lift);
        }
        (pts, Vec::new())
    }

    /// Is `pos` in open space rather than inside something solid?
    pub fn is_open_space(&self, pos: Vec3, world: &mut CollisionWorld) -> bool {
        match &self.level {
            Level::Maze { maze, build, .. } => build::is_open_space(maze, build, pos),
            Level::Procedural(_) => !world.inside_solid(pos),
        }
    }

    /// Its floor that moves, if it has one.
    pub fn floor(&self) -> Option<&procedural::Floor> {
        match &self.level {
            Level::Procedural(w) => w.floor.as_ref(),
            _ => None,
        }
    }

    /// How far the world's to be seen, if it says (out to where the fog
    /// hides everything: [`update_fog`]).
    pub fn sight(&self) -> Option<f32> {
        match &self.level {
            Level::Procedural(w) => w.sight,
            _ => None,
        }
    }

    /// The map's own fog, seen from inside it: how far off it starts and
    /// where it hides everything (m). Out to as far as the world says
    /// it's to be seen; or thick in the dark of what's enclosed; or by how
    /// big it is.
    pub fn fog(&self) -> (f32, f32) {
        let (lo, hi) = self.bounds();
        match &self.level {
            Level::Procedural(w) if let Some(sight) = w.sight => (sight * 0.25, sight),
            _ if self.settings.enclosed() => (10.0, 60.0),
            _ => (50.0, ((hi - lo).length() * 1.5).max(220.0)),
        }
    }

    /// Below this height the player has fallen off the world.
    pub fn fall_limit(&self) -> f32 {
        match &self.level {
            Level::Procedural(w) if let Some(fall) = w.fall => fall,
            _ => self.bounds().0.y - 40.0,
        }
    }

    /// Whether something at `pos` is out of the world for good: fallen off
    /// the bottom of it ([`CurrentWorld::fall_limit`]), or (where the world's
    /// masses pull, and nothing falls off) got under the ground of one
    /// ([`CollisionWorld::buried`]).
    pub fn lost(&self, pos: Vec3, world: &mut CollisionWorld) -> bool {
        pos.y < self.fall_limit() || world.buried(pos)
    }

    pub fn at_goal(&self, pos: Vec3, cell: Option<u32>) -> bool {
        match &self.level {
            Level::Maze { maze, .. } => cell == Some(maze.goal),
            Level::Procedural(_) => {
                // (Within reach across the ground, and no higher or lower.)
                let g = self.goal_position();
                let (up, d) = (self.up(g), pos - g);
                (d - up * d.dot(up)).length() < 2.5 && d.dot(up).abs() < 2.5
            }
        }
    }

    /// Where to bring the player back after a fall: the start of a maze, or
    /// the last place stood on in a procedural world.
    pub fn respawn_cell(&self, tracker: &CellTracker) -> u32 {
        match &self.level {
            Level::Maze { maze, .. } => maze.start,
            Level::Procedural(w) => tracker.safe.unwrap_or(w.start),
        }
    }

    /// How long the shortest way from start to goal is.
    pub fn route_text(&self) -> String {
        match &self.level {
            Level::Maze { maze, .. } => format!("{} cells", maze.solution.len().saturating_sub(1)),
            Level::Procedural(w) => format!("{:.0} m", w.route),
        }
    }
}

/// Which cell the player is in, and the way from there to the goal (only
/// while it's shown).
#[derive(Resource, Default)]
pub struct CellTracker {
    pub cell: Option<u32>,
    pub path: Vec<u32>,
    /// Whether `path` is the way from `cell` (none if there's no way).
    routed: bool,
    /// The last cell the player stood on.
    pub safe: Option<u32>,
}

#[derive(Resource)]
pub struct MazeAssets {
    /// Indexed by [`build::Surface`].
    pub surfaces: [Handle<edged::EdgedLook>; 3],
    /// Indexed by [`procedural::Mat`].
    pub procedural: [Handle<StandardMaterial>; MAT_COUNT],
    pub goal_mesh: Handle<Mesh>,
    pub goal_material: Handle<StandardMaterial>,
    pub beacon_mesh: Handle<Mesh>,
    pub beacon_material: Handle<StandardMaterial>,
}

#[derive(Component)]
pub struct MainCamera;

/// The light from the sun (or the moon: [`sky`]).
#[derive(Component)]
pub struct Sun;

#[derive(Component)]
struct PlayerLight;

/// Everything that belongs to the current maze (despawned on regeneration).
#[derive(Component)]
pub struct MazeEntity;

#[derive(Component)]
struct Goal {
    base: Vec3,
}

/// The goal's beacon, so tall.
#[derive(Component)]
struct Beacon(f32);

pub fn random_seed() -> u64 {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    #[cfg(not(target_arch = "wasm32"))]
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0);
    // (A browser has no such clock for the game: its own, in ms.)
    #[cfg(target_arch = "wasm32")]
    let nanos = web::now().wrapping_mul(1_000_003);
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
    (mut edged_looks, mut images): (ResMut<Assets<edged::EdgedLook>>, ResMut<Assets<Image>>),
    mut gizmo_store: ResMut<GizmoConfigStore>,
    player_settings: Res<PlayerSettings>,
) {
    let tex = textures::load(&asset_server);
    let water = materials.add(StandardMaterial {
        base_color: Color::srgba(0.16, 0.42, 0.58, 0.62),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.08,
        reflectance: 0.6,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    // Facades with their windows cut out: masked, so the sun comes in
    // through them too.
    let mut cut = |t: &Handle<Image>| {
        materials.add(StandardMaterial {
            base_color_texture: Some(t.clone()),
            alpha_mode: AlphaMode::Mask(0.5),
            perceptual_roughness: 0.9,
            reflectance: 0.2,
            ..default()
        })
    };
    let (office_cut, flats_cut) = (cut(&tex.office_cut), cut(&tex.flats_cut));
    // What's lit up of a lamp: as bright as it is (dimmed with the lights:
    // see [`lights`]).
    let lamp = materials.add(StandardMaterial { base_color_texture: Some(tex.lamp.clone()), unlit: true, ..default() });
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgba(0.6, 0.72, 0.8, 0.3),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.06,
        reflectance: 0.7,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let mut surface = |t: &Handle<Image>| {
        materials.add(StandardMaterial {
            base_color_texture: Some(t.clone()),
            perceptual_roughness: 0.9,
            reflectance: 0.2,
            ..default()
        })
    };
    // (A maze's own: darkened along their creases, once there's a maze
    // to say where those are.)
    let none = images.add(edged::picture(&[]));
    let mut edged = |t: &Handle<Image>| {
        let base = StandardMaterial { base_color_texture: Some(t.clone()), perceptual_roughness: 0.9, reflectance: 0.2, ..default() };
        edged_looks.add(edged::EdgedLook { base, extension: edged::Edges { edges: none.clone() } })
    };
    let surfaces = [edged(&tex.floor), edged(&tex.wall), edged(&tex.ceiling)];
    let procedural = Mat::ALL.map(|m| match m {
        Mat::Plain => surface(&tex.ceiling),
        Mat::Stone => surface(&tex.floor),
        Mat::Brick => surface(&tex.wall),
        Mat::Office => surface(&tex.office),
        Mat::Flats => surface(&tex.flats),
        Mat::Planks => surface(&tex.planks),
        Mat::Water => water.clone(),
        Mat::OfficeCut => office_cut.clone(),
        Mat::FlatsCut => flats_cut.clone(),
        Mat::Glass => glass.clone(),
        Mat::OfficeBlank => surface(&tex.office_blank),
        Mat::FlatsBlank => surface(&tex.flats_blank),
        Mat::Plaster => surface(&tex.plaster),
        Mat::Wallpaper => surface(&tex.wallpaper),
        Mat::Carpet => surface(&tex.carpet),
        Mat::Ceramic => surface(&tex.ceramic),
        Mat::Concrete => surface(&tex.concrete),
        Mat::Panels => surface(&tex.panels),
        Mat::Parquet => surface(&tex.parquet),
        Mat::Lamp => lamp.clone(),
    });
    let assets = MazeAssets {
        surfaces,
        procedural,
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
                // Only used for culling (the projection has no far plane);
                // procedural worlds can be a few kilometres across.
                far: FAR,
                ..default()
            }),
            DistanceFog::default(),
            SpatialListener::new(1.6),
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

/// A world ready to spawn: what it is, its meshes with their materials, its
/// collision triangles, its panes of glass and the broad-phase cell size
/// for them.
type Built = (Level, Vec<(build::MeshBuf, edged::Look)>, Vec<[Vec3; 3]>, Vec<procedural::Pane>, f32, Vec<procedural::mesher::Edge>);

fn build_maze(settings: &MazeSettings, assets: &MazeAssets) -> Result<Built, String> {
    let geo = geometry::generate(&settings.gen_params());
    // Tiny boxes can catch no cell centres at all, or only cells that don't
    // touch (e.g. one level of tetrahedra + octahedra keeps just octahedra).
    if geo.cells.len() < 2 {
        return Err(format!(
            "Only {} connected cell{} fit in that box. Make the maze bigger \
             (some 3D shapes need at least two levels).",
            geo.cells.len(),
            if geo.cells.len() == 1 { "" } else { "s" },
        ));
    }
    let maze = Maze::generate(geo, settings.algorithm, settings.braid, settings.seed);
    let bp = settings.build_params();
    let built = build::build(&maze, &bp);
    let polygons = built.polygons;
    debug!("maze mesh: {} -> {} polygons", polygons.0, polygons.1);
    let surfaces = built.surfaces.into_iter().zip(assets.surfaces.iter().cloned().map(edged::Look::Edged)).collect();
    let cell = (settings.cell_size() * 0.5).max(1.0);
    Ok((Level::Maze { maze, build: bp, polygons }, surfaces, built.collision, Vec::new(), cell, built.edges))
}

/// A preset: read from its copy baked as the game was built (see the
/// `presets` crate), or else made now (if the build was told not to bake
/// it, or what was baked can't be read).
fn load_preset(preset: procedural::Preset) -> Result<procedural::World, String> {
    let clock = Instant::now();
    let Some(bytes) = presets::get(preset.key()) else { return preset.generate() };
    match procedural::baked::read(bytes) {
        Ok(w) => {
            info!("{}: read from its baked copy in {:.0} ms", preset.name(), clock.elapsed().as_secs_f32() * 1000.0);
            Ok(w)
        }
        Err(why) => {
            warn!("{}: its baked copy can't be read ({why}); making it", preset.name());
            preset.generate()
        }
    }
}

fn build_procedural(settings: &MazeSettings, assets: &MazeAssets, mode: &modes::ModeSettings) -> Result<Built, String> {
    let mut world = match settings.category {
        Category::Preset => load_preset(settings.preset)?,
        _ => procedural::generate(&settings.procedural, settings.seed)?,
    };
    // (A minigame's world, made ready for it.)
    minigames::dress(mode, &mut world, settings.seed);
    let meshes = std::mem::take(&mut world.meshes);
    let collision = std::mem::take(&mut world.collision);
    let panes = std::mem::take(&mut world.panes);
    let cell = world.cell;
    let surfaces = meshes.into_iter().zip(assets.procedural.iter().cloned().map(edged::Look::Plain)).collect();
    Ok((Level::Procedural(Box::new(world)), surfaces, collision, panes, cell, Vec::new()))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn regenerate(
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
    mut lamp: Query<&mut PointLight, With<PlayerLight>>,
    (sky, mode, mut rules): (Res<sky::Sky>, Res<modes::ModeSettings>, ResMut<modes::Match>),
    (mut images, mut edged_looks): (ResMut<Assets<Image>>, ResMut<Assets<edged::EdgedLook>>),
    last: Option<Res<CurrentWorld>>,
) {
    // (Not in the frame after one's made, asked for while that took its
    // time: what's put in a new world the frame after it's made, its props
    // and what's parked in it, would be this one's, come too late to go
    // with the last. A frame on.)
    if !game.regenerate || last.is_some_and(|c| c.is_changed()) {
        return;
    }
    game.regenerate = false;
    let t0 = Instant::now();
    // (A minigame is played in a world of its own, whatever's asked for.)
    // (Nor is the tutorial, the first time: the page is left as it is, for
    // the world that's made from it after.)
    let first = std::mem::take(&mut game.tutorial).then(|| MazeSettings { category: Category::Preset, preset: procedural::Preset::Tutorial, ..settings.clone() });
    let tailored = first.or_else(|| minigames::tailored(&mode, &settings));
    let settings: &MazeSettings = tailored.as_ref().unwrap_or(&settings);
    let built = match settings.category {
        Category::Maze => build_maze(settings, &assets),
        Category::Procedural | Category::Preset => build_procedural(settings, &assets, &mode),
    };
    let (mut level, surfaces, collision, panes, cell, creases) = match built {
        Ok(built) => built,
        Err(error) => {
            game.error = Some(error);
            game.menu_open = true;
            return;
        }
    };
    game.error = None;
    let mut triangles: usize = surfaces.iter().map(|(b, _)| b.indices.len() / 3).sum();
    let mut vertices: usize = surfaces.iter().map(|(b, _)| b.positions.len()).sum();

    for e in &old {
        commands.entity(e).despawn();
    }
    // (What's drawn of it and not solid, for who asks what's to be seen:
    // `CollisionWorld::drawn`. Not of its buildings kept as rooms, which
    // are drawn on their own, solid all over, and most of a city.)
    let unsolid = {
        let mut theirs: Vec<_> = match &level {
            Level::Procedural(w) => w.built.iter().map(|b| b.collision.start as usize..b.collision.end as usize).collect(),
            Level::Maze { .. } => Vec::new(),
        };
        theirs.sort_by_key(|r| r.start);
        let mut own = Vec::new();
        let mut from = 0;
        for r in theirs {
            own.extend_from_slice(collision.get(from..r.start).unwrap_or(&[]));
            from = from.max(r.end);
        }
        own.extend_from_slice(collision.get(from..).unwrap_or(&[]));
        collision::unsolid(surfaces.iter().map(|(buf, _)| buf), &own)
    };
    // (The lamps' light baked, if there are lamps: on every mesh made for
    // it, see `lamps`.)
    let lightmap = match &mut level {
        Level::Procedural(w) => w.lightmap.take().map(|baked| images.add(lamps::lightmap_image(&baked))),
        Level::Maze { .. } => None,
    };
    // Each thing the world's made of is drawn in parts by where they are,
    // a mesh for each, where that's not too many (all but the water, in
    // one: the rest can be reshaped, and it's those parts the reshaped
    // squares are taken out of, see `edit`). Cut up side by side.
    // (A maze's creases, for its surfaces to be darkened along.)
    if matches!(level, Level::Maze { .. }) {
        let creases = images.add(edged::picture(&creases));
        for look in &assets.surfaces {
            if let Some(mut look) = edged_looks.get_mut(look) {
                look.extension.edges = creases.clone();
            }
        }
    }
    // Its trees, drawn on their own (see `trees`).
    let mut surfaces = surfaces;
    let groves = match &level {
        Level::Procedural(w) if !w.trees.is_empty() => trees::split(&mut surfaces[Mat::Plain as usize].0, &w.trees),
        _ => Vec::new(),
    };
    let water = edged::Look::Plain(assets.procedural[Mat::Water as usize].clone());
    let parts: Vec<_> = procedural::threads::scope(|s| {
        let at_work: Vec<_> = surfaces
            .into_iter()
            .filter(|(buf, _)| !buf.indices.is_empty())
            .map(|(buf, material)| {
                let whole = material == water;
                s.spawn(move || (if whole { vec![(buf, None)] } else { edit::surfaces(buf).map(|(part, surface)| (part, Some(surface))).collect() }, material))
            })
            .collect();
        at_work.into_iter().map(|w| w.join().expect("a mesh cut up")).collect()
    });
    for (parts, material) in parts {
        for (buf, surface) in parts {
            let lit = buf.lightmapped();
            let mut drawn = commands.spawn((MazeEntity, overlay::LevelMesh, Mesh3d(meshes.add(models::into_mesh(buf)))));
            material.put_on(&mut drawn);
            let e = drawn.id();
            if let Some(surface) = surface {
                commands.entity(e).insert(surface);
            }
            if let (Some(image), true) = (&lightmap, lit) {
                let uv_rect = Rect::new(0.0, 0.0, 1.0, 1.0);
                commands.entity(e).insert(bevy::pbr::Lightmap { image: image.clone(), uv_rect, bicubic_sampling: false });
            }
        }
    }
    // A floor that moves: drawn on its own (see `swell`).
    if let Level::Procedural(w) = &level
        && let Some(floor) = &w.floor
    {
        let look = assets.procedural[procedural::Mat::Plain as usize].clone();
        let mesh = Mesh3d(meshes.add(swell::floor_mesh(floor, 0.0)));
        commands.spawn((MazeEntity, overlay::LevelMesh, swell::FloorMesh, mesh, MeshMaterial3d(look), swell::floor_bounds(floor)));
    }
    let floor = match &level {
        Level::Procedural(w) => w.floor.as_ref().map(swell::floor_tris),
        Level::Maze { .. } => None,
    };
    let mut collision = CollisionWorld::with_floor(collision, panes, cell, floor);
    if !unsolid.is_empty() {
        collision.drawn = Some(Box::new(CollisionWorld::new(unsolid, cell)));
    }
    // (Which way is down in it: [`procedural::pull`].)
    if let Level::Procedural(w) = &level {
        collision.pull = w.pull.clone();
    }
    // Its buildings that are kept as rooms, each drawn on its own (see
    // `rooms`).
    let mut standing = rooms::Standing::default();
    if let Level::Procedural(w) = &mut level {
        collision.water = w.water.unwrap_or(f32::NEG_INFINITY);
        collision.surf = w.surf;
        triangles += w.built.iter().flat_map(|b| &b.meshes).map(|(_, m)| m.indices.len() / 3).sum::<usize>();
        vertices += w.built.iter().flat_map(|b| &b.meshes).map(|(_, m)| m.positions.len()).sum::<usize>();
        standing = rooms::stand(w, &mut collision, &mut commands, &mut meshes, &mut images, &assets);
    }
    commands.insert_resource(standing);
    let stood = match &level {
        Level::Procedural(w) => trees::stand(&w.trees, groves, &mut collision, &mut commands, &mut meshes, &assets.procedural[Mat::Plain as usize], lightmap.as_ref()),
        Level::Maze { .. } => trees::Trees::default(),
    };
    commands.insert_resource(stood);
    // (What's drawn over the ground, found as its surfaces are: see
    // `effects::Decals`.)
    let decals = match &mut level {
        Level::Procedural(w) => std::mem::take(&mut w.decals),
        Level::Maze { .. } => Vec::new(),
    };
    commands.insert_resource(effects::Decals(CollisionWorld::new(decals, cell)));
    commands.insert_resource(collision);

    let current = CurrentWorld {
        level,
        settings: settings.clone(),
        generation_ms: t0.elapsed().as_secs_f32() * 1000.0,
        triangles,
        vertices,
    };
    // How it's played: to its goal, or between two teams, where the goal
    // would be the other team's base (which [`modes`] marks, with the
    // player's own).
    *rules = modes::Match::new(&mode, &current);
    let goal = current.goal_position();
    let teams = !rules.mode.goal();
    // (The tutorial ends at a sign: nothing's won there.)
    let lesson = current.tutorial().is_some();
    if !teams && !lesson {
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
    }
    if !settings.enclosed() && !teams && !lesson {
        // A beam of light marking the goal from anywhere in an open world,
        // reaching well above everything else. (Light: it casts no shadow.)
        // (Straight up from it, whichever way that is there.)
        let base = goal.y - 1.3;
        let height = (current.bounds().1.y - base + 60.0).max(120.0);
        let up = current.up(goal);
        let stood = if current.level() { Quat::IDENTITY } else { Quat::from_rotation_arc(Vec3::Y, up) };
        commands.spawn((
            MazeEntity,
            Beacon(height),
            bevy::light::NotShadowCaster,
            Mesh3d(assets.beacon_mesh.clone()),
            MeshMaterial3d(assets.beacon_material.clone()),
            Transform::from_translation(goal + up * (height / 2.0 - 1.3)).with_rotation(stood).with_scale(Vec3::new(1.0, height, 1.0)),
        ));
    }

    // (Stood the way that's up there; between two teams, at the player's
    // team's base, wherever that is.)
    let home = rules.home().unwrap_or(current.start());
    player.frame = procedural::pull::Frame::upright(current.up(current.cell_eye(home)));
    // (Whatever creature was driven went with the last world: the view's the
    // body's own again, to be put with it.)
    player.puppet = false;
    player.place(current.cell_eye(home), current.facing_from(home));
    tracker.cell = None;
    tracker.path.clear();
    tracker.routed = false;
    tracker.safe = None;
    game.won = None;
    game.win_dialog = false;
    game.elapsed = 0.0;
    game.used_noclip = player.mode == MoveMode::Noclip;
    game.used_fly = player.mode == MoveMode::Fly;
    game.used_hints = game.show_path;
    game.used_spawn = false;
    (game.used_settings, game.used_heal, game.used_pause) = (false, false, false);

    // Atmosphere: open sky (lit as the time of day says: [`sky`]) or dark
    // dungeon, lit by a lamp the player carries.
    let sky = sky_color(settings.enclosed(), &sky);
    let lamp_lm = if settings.enclosed() { 150_000.0 } else { 0.0 };
    clear.0 = sky;
    for mut f in &mut fog {
        f.color = sky;
    }
    for mut l in &mut lamp {
        l.intensity = lamp_lm;
    }
    commands.insert_resource(current);
}

fn global_keys(
    keys: input::Keys,
    devices: Option<Res<input::Devices>>,
    mut game: ResMut<GameState>,
    mut settings: ResMut<MazeSettings>,
    (mut mode, rules): (ResMut<modes::ModeSettings>, Res<modes::Match>),
) {
    // (A controller's B, in a menu, is the way back out of it.)
    if keys.just_pressed(Action::Menu) || devices.is_some_and(|d| d.back && !game.playing()) {
        if game.win_dialog {
            game.win_dialog = false;
        } else if game.spawn_menu && !game.menu_open {
            (game.spawn_menu, game.spawn_aside) = (false, false);
        } else {
            game.menu_open = !game.menu_open;
        }
    }
    if !game.playing() {
        return;
    }
    if keys.just_pressed(Action::NewWorld) {
        // (Another of what's being played: a minigame only if this is
        // one, whatever the menu's been turned to.)
        if !rules.mode.minigame() {
            mode.real();
        }
        settings.seed = random_seed();
        game.regenerate = true;
    }
    if keys.just_pressed(Action::Path) {
        game.show_path = !game.show_path;
    }
    if keys.just_pressed(Action::Trail) {
        game.show_trail = !game.show_trail;
    }
    if keys.just_pressed(Action::Help) {
        game.show_help = !game.show_help;
    }
    // (Shut, it opens; open beside the world, the mouse goes back to it;
    // with the mouse, it shuts.)
    if keys.just_pressed(Action::SpawnMenu) {
        game.spawn_menu = !game.in_spawn_menu();
        game.spawn_aside = false;
    }
    if keys.just_pressed(Action::Models) {
        game.models = !game.models;
    }
    if keys.just_pressed(Action::Pause) {
        game.frozen = !game.frozen;
    }
}

fn track_cell(
    game: Res<GameState>,
    player: Res<Player>,
    current: Option<Res<CurrentWorld>>,
    mut world: ResMut<CollisionWorld>,
    mut tracker: ResMut<CellTracker>,
    rules: Res<modes::Match>,
) {
    let Some(current) = current else { return };
    let cell = current.locate(player.pos, tracker.cell, &mut world);
    if cell != tracker.cell {
        tracker.cell = cell;
        tracker.routed = false;
    }
    // The way to the goal is only looked for while it's shown, once per cell
    // (it's a search of the whole world).
    if !game.show_path {
        tracker.path.clear();
        tracker.routed = false;
    } else if !tracker.routed {
        // (Between two teams: to the other team's base, wherever it is.)
        let to = if rules.mode.teams() { rules.teams[modes::RED].base } else { current.goal() };
        tracker.path = cell.map(|c| current.path(c, to)).unwrap_or_default();
        tracker.routed = true;
    }
    if player.grounded && cell.is_some() {
        tracker.safe = cell;
    }
}

fn game_clock(
    time: Res<Time>,
    mut game: ResMut<GameState>,
    tracker: Res<CellTracker>,
    player: Res<Player>,
    current: Option<Res<CurrentWorld>>,
    (mut sfx, rules): (ResMut<sfx::Sfx>, Res<modes::Match>),
    (mut spawn, possession, tools, edits): (ResMut<spawn::SpawnSettings>, Res<possess::Possession>, Res<tools::Tools>, Option<Res<edit::Edits>>),
) {
    // (What's been asked of the spawn menu since last time: looked at
    // once, whether or not it counts.)
    let asked = spawn.used;
    if asked {
        spawn.used = false;
    }
    let Some(current) = current else { return };
    // (Not while the view's away from the player, shown something.)
    if !game.playing() || game.won.is_some() || player.cutscene.is_some() {
        return;
    }
    // (A minigame's time is its crates', its balls' and its walkers': with
    // the simulation paused it stands still as they do, or its limit would
    // run out, and its time lasted go on, with nothing coming. Not the
    // time taken to a goal: whoever's paused it goes about, or flies on,
    // all the while.)
    if !(game.frozen && rules.mode.minigame() && !rules.mode.goal()) {
        game.elapsed += time.delta_secs();
    }
    if player.mode == MoveMode::Noclip {
        game.used_noclip = true;
    }
    if player.mode == MoveMode::Fly {
        game.used_fly = true;
    }
    if game.show_path {
        game.used_hints = true;
    }
    // (The tools that see to their own clicks, by what they're doing.)
    if asked || possession.creature.is_some() || tools.busy() || edits.is_some_and(|e| e.brushing()) {
        game.used_spawn = true;
    }
    // (Between two teams there's no goal to reach: [`modes`] says who won;
    // nor in most minigames, [`minigames`].)
    if rules.mode.goal() && current.tutorial().is_none() && current.at_goal(player.pos, tracker.cell) {
        game.won = Some(game.elapsed);
        game.win_dialog = true;
        sfx.play(sfx::Sound::Win);
    }
}

/// The goal bobbing and turning; where the ground moves under it (a floor
/// that moves, a brush at work: `edit`), the goal and its beacon riding
/// it.
#[allow(clippy::type_complexity)]
fn animate_goal(
    time: Res<Time>,
    current: Option<Res<CurrentWorld>>,
    mut goals: Query<(&mut Goal, &mut Transform), Without<Beacon>>,
    mut beacons: Query<(&Beacon, &mut Transform), Without<Goal>>,
) {
    let t = time.elapsed_secs();
    let riding = current.as_ref().filter(|c| matches!(c.level, Level::Procedural(_))).map(|c| c.goal_position());
    let up = |at: Vec3| current.as_ref().map_or(Vec3::Y, |c| c.up(at));
    for (mut goal, mut tf) in &mut goals {
        if let Some(at) = riding {
            goal.base = at;
        }
        tf.translation = goal.base + up(goal.base) * (t * 2.0).sin() * 0.15;
        tf.rotation = Quat::from_euler(EulerRot::YXZ, t * 0.9, t * 0.6, 0.0);
    }
    if let Some(at) = riding {
        for (beacon, mut tf) in &mut beacons {
            tf.translation = at + up(at) * (beacon.0 / 2.0 - 1.3);
        }
    }
}

fn draw_paths(
    mut gizmos: Gizmos,
    game: Res<GameState>,
    tracker: Res<CellTracker>,
    player: Res<Player>,
    current: Option<Res<CurrentWorld>>,
) {
    let Some(current) = current else { return };
    if game.show_path && tracker.path.len() > 1 {
        gizmos.linestrip(current.route_points(&tracker.path), Color::srgb(1.0, 0.25, 0.85));
    }
    if game.show_trail && !player.trail.is_empty() {
        gizmos.linestrip(player.trail.iter().copied(), Color::srgb(1.0, 0.85, 0.2));
    }
}

/// The window's cursor held while aiming ([`GameState::aiming`], what the
/// weapons and tools go by), let go otherwise; never in a scripted run.
fn sync_cursor(
    game: Res<GameState>,
    mouse: Res<ButtonInput<MouseButton>>,
    scripted: Option<Res<debug::Scripted>>,
    devices: Option<Res<input::Devices>>,
    mut cursor: Query<&mut CursorOptions>,
) {
    if scripted.is_some() {
        return;
    }
    let Ok(mut cursor) = cursor.single_mut() else { return };
    let grabbed = cursor.grab_mode != CursorGrabMode::None;
    // (Played by touch there's no cursor to hold: it's left be, for
    // whenever a mouse is next used.)
    let touched = devices.is_some_and(|d| d.last == input::Device::Touch);
    if game.aiming() && !touched {
        if !grabbed || mouse.just_pressed(MouseButton::Left) {
            cursor.grab_mode = CursorGrabMode::Locked;
            cursor.visible = false;
        }
    } else if grabbed {
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
    }
}

/// A click on the world (any button, on none of egui's windows) while the
/// spawn menu has the mouse leaves the menu open beside it and gives the
/// world the mouse ([`GameState::spawn_aside`]); the click itself goes no
/// further (it neither shoots nor spawns), nor does what was being typed
/// in the menu. Not in a scripted run (no pointer there to be on a window).
fn click_aside(
    mut game: ResMut<GameState>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut contexts: bevy_egui::EguiContexts,
    scripted: Option<Res<debug::Scripted>>,
) {
    if scripted.is_some() || !game.playing() || !game.in_spawn_menu() || mouse.get_just_pressed().next().is_none() {
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else { return };
    if ui::over_a_window(ctx) {
        return;
    }
    ctx.memory_mut(|m| m.stop_text_input());
    game.spawn_aside = true;
    for button in mouse.get_just_pressed().copied().collect::<Vec<_>>() {
        mouse.reset(button);
    }
}

/// A click (any button) or a tap on none of egui's windows while the menu's
/// open shuts it, as Escape does; the click itself goes no further (it
/// doesn't shoot). Not while the menu has something that must be seen to
/// first: why a world couldn't be made, or a key being waited for on the
/// Controls page. (A scripted run has no pointer to be on a window: only
/// its fingers count there.)
fn click_off(
    mut game: ResMut<GameState>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    touches: Option<Res<Touches>>,
    mut contexts: bevy_egui::EguiContexts,
    (scripted, controls): (Option<Res<debug::Scripted>>, Option<Res<input::Controls>>),
) {
    if !game.menu_open || game.win_dialog || game.error.is_some() || controls.is_some_and(|c| c.listening.is_some()) {
        return;
    }
    let clicked = scripted.is_none() && mouse.get_just_pressed().next().is_some();
    let tapped: Vec<Vec2> = touches.iter().flat_map(|t| t.iter_just_pressed()).map(|t| t.position()).collect();
    if !clicked && tapped.is_empty() {
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else { return };
    let on_a_window = |at: Vec2| ctx.layer_id_at(bevy_egui::egui::pos2(at.x, at.y)).is_some_and(|layer| layer.order != bevy_egui::egui::Order::Background);
    if (clicked && ui::over_a_window(ctx)) || tapped.iter().any(|at| on_a_window(*at)) || ctx.egui_is_using_pointer() {
        return;
    }
    ctx.memory_mut(|m| m.stop_text_input());
    game.menu_open = false;
    debug::MENU_SHUT.store(true, std::sync::atomic::Ordering::Relaxed);
    for button in mouse.get_just_pressed().copied().collect::<Vec<_>>() {
        mouse.reset(button);
    }
}

fn pause_on_focus_loss(mut focus: MessageReader<WindowFocused>, mut game: ResMut<GameState>) {
    for event in focus.read() {
        if !event.focused && game.playing() {
            game.menu_open = true;
        }
    }
}

/// How far the camera sees (m), unless a world's to be seen further.
const FAR: f32 = 6000.0;

/// The main camera's field of view: the one set, narrowed while aiming
/// ([`Player::fov`]); and how far it sees.
fn apply_fov(settings: Res<PlayerSettings>, player: Res<Player>, current: Option<Res<CurrentWorld>>, mut cameras: Query<&mut Projection, With<MainCamera>>) {
    let new_world = current.as_ref().is_some_and(|c| c.is_changed());
    let fov = player.fov(settings.fov).to_radians();
    // (Touched only for a change: a camera's projection changed is worked
    // out afresh.)
    let zooming = cameras.iter().any(|p| matches!(p, Projection::Perspective(p) if p.fov != fov));
    if !settings.is_changed() && !new_world && !zooming {
        return;
    }
    // (Out past the fog, however far the world's to be seen, or the fog's
    // set to.)
    let far = current.and_then(|c| c.sight()).map_or(FAR, |s| (s * 1.15).max(FAR));
    let far = if settings.fog_override { far.max(settings.fog().1 * 1.15) } else { far };
    for mut projection in &mut cameras {
        if let Projection::Perspective(p) = projection.as_mut() {
            p.fov = fov;
            if p.far != far {
                p.far = far;
            }
        }
    }
}

/// The sky's colour (and the fog's): dark in enclosed mazes (what's seen
/// from outside one, flown out of; red there too with the alarm up:
/// [`sky::Sky::alarm`]), over open worlds as the time of day has it.
fn sky_color(enclosed: bool, sky: &sky::Sky) -> Color {
    if enclosed { Color::srgb(0.02, 0.02, 0.035).mix(&sky::alarm(), sky.alarm.clamp(0.0, 1.0)) } else { sky.color }
}

/// The camera's under water (so the view is tinted blue).
#[derive(Resource, Default)]
pub struct Underwater(pub bool);

/// Dungeon fog inside enclosed mazes, light haze over open ones; either way
/// it thins out as you noclip away from the maze so you can see its shape.
/// Or, with the settings overriding the map's, just as they say. Under
/// water, a thick blue murk.
#[allow(clippy::too_many_arguments)]
fn update_fog(
    player: Res<Player>,
    settings: Res<PlayerSettings>,
    current: Option<Res<CurrentWorld>>,
    world: Option<Res<CollisionWorld>>,
    cameras: Query<&Transform, With<MainCamera>>,
    mut under: ResMut<Underwater>,
    mut clear: ResMut<ClearColor>,
    mut fog: Query<&mut DistanceFog>,
    sky: Res<sky::Sky>,
) {
    let Some(current) = current else { return };
    let (lo, hi) = current.bounds();
    let eye = player.eye();
    let outside = (lo - eye).max(eye - hi).max(Vec3::ZERO).length();
    let (start, end) = match settings.fog_override {
        true => settings.fog(),
        false => {
            let (start, end) = current.fog();
            (start + outside, end + outside * 2.5)
        }
    };
    let camera = cameras.iter().next().map_or(eye, |t| t.translation);
    under.0 = world.is_some_and(|w| camera.y < w.water);
    // Murk all round under water, the sky above it.
    let murk = Color::srgb(0.06, 0.24, 0.34);
    let sky = if under.0 { murk } else { sky_color(current.settings.enclosed(), &sky) };
    if clear.0 != sky {
        clear.0 = sky;
    }
    for mut f in &mut fog {
        if under.0 {
            f.color = murk;
            f.falloff = FogFalloff::Linear { start: 0.5, end: 22.0 };
        } else {
            f.color = sky;
            f.falloff = FogFalloff::Linear { start, end };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn the_fog_is_the_maps_unless_the_settings_have_their_own() {
        // A maze with a ceiling: its own fog is the dungeon's, thick. From
        // inside it that's what's seen; from outside, further (to see the
        // maze's shape).
        let s = MazeSettings { ceiling: true, size_2d: [4, 4], ..default() };
        let maze = Maze::generate(geometry::generate(&s.gen_params()), s.algorithm, s.braid, s.seed);
        let current = CurrentWorld { level: Level::Maze { maze, build: s.build_params(), polygons: (0, 0) }, settings: s, generation_ms: 0.0, triangles: 0, vertices: 0 };
        let (lo, hi) = current.bounds();
        let inside = (lo + hi) * 0.5;
        let mut w = World::new();
        w.insert_resource(current);
        w.insert_resource(Player::default());
        w.resource_mut::<Player>().pos = inside;
        w.insert_resource(PlayerSettings::default());
        w.insert_resource(ClearColor(Color::WHITE));
        w.init_resource::<Underwater>();
        w.init_resource::<sky::Sky>();
        let camera = w.spawn(DistanceFog::default()).id();
        let fog = |w: &mut World| {
            w.run_system_once(update_fog).unwrap();
            match w.get::<DistanceFog>(camera).unwrap().falloff {
                FogFalloff::Linear { start, end } => (start, end),
                _ => panic!("not fog that starts and ends"),
            }
        };
        assert_eq!(w.resource::<CurrentWorld>().fog(), (10.0, 60.0));
        assert_eq!(fog(&mut w), (10.0, 60.0));
        w.resource_mut::<Player>().pos = hi + Vec3::splat(100.0);
        let (start, end) = fog(&mut w);
        assert!(start > 150.0 && end > 400.0, "from outside: {start} to {end}");
        // Set here: just as set, wherever the eye is; and it always ends
        // somewhere beyond where it starts.
        w.resource_mut::<PlayerSettings>().fog_override = true;
        (w.resource_mut::<PlayerSettings>().fog_start, w.resource_mut::<PlayerSettings>().fog_end) = (3.0, 25.0);
        assert_eq!(fog(&mut w), (3.0, 25.0));
        w.resource_mut::<Player>().pos = inside;
        assert_eq!(fog(&mut w), (3.0, 25.0));
        w.resource_mut::<PlayerSettings>().fog_end = 1.0;
        assert_eq!(fog(&mut w), (3.0, 3.5));
        // (Dark, as the dungeon's sky is: not the white it was cleared to.)
        assert_eq!(w.resource::<ClearColor>().0, sky_color(true, &sky::Sky::default()));
        // Unticked again, the map's again.
        w.resource_mut::<PlayerSettings>().fog_override = false;
        assert_eq!(fog(&mut w), (10.0, 60.0));
    }

    #[test]
    fn a_world_asked_for_the_frame_after_one_is_made_waits_for_what_that_one_is_given() {
        // F5 again while a world was being made (a big one takes a second)
        // made another the very next frame; what's put in a world the
        // frame after it's made (its props, what's parked in it) was then
        // put in as the old world's things were looked up to go, too late
        // to be among them, and stood in the new world: its props twice
        // over, two vehicles in each place.
        let mut w = World::new();
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(MazeSettings { size_2d: [3, 3], seed: 1, ..default() });
        w.insert_resource(MazeAssets {
            surfaces: default(),
            procedural: std::array::from_fn(|_| default()),
            goal_mesh: default(),
            goal_material: default(),
            beacon_mesh: default(),
            beacon_material: default(),
        });
        w.init_resource::<Assets<Mesh>>();
        w.init_resource::<Assets<Image>>();
        w.init_resource::<Assets<edged::EdgedLook>>();
        w.init_resource::<Player>();
        w.init_resource::<CellTracker>();
        w.init_resource::<ClearColor>();
        w.init_resource::<sky::Sky>();
        w.init_resource::<modes::ModeSettings>();
        w.init_resource::<modes::Match>();
        // (One system run again and again, as in the game: it knows what's
        // changed since it last ran.)
        let regenerate = w.register_system(regenerate);
        w.run_system(regenerate).unwrap();
        assert!(w.resource::<CurrentWorld>().settings.seed == 1 && !w.resource::<GameState>().regenerate);
        // Asked for again at once. The frame after the first was made, what
        // goes in it is put there (after this frame's look at what's to go).
        (w.resource_mut::<MazeSettings>().seed, w.resource_mut::<GameState>().regenerate) = (2, true);
        w.run_system(regenerate).unwrap();
        let late = w.spawn(MazeEntity).id();
        let mut frames = 0;
        while w.resource::<GameState>().regenerate {
            w.run_system(regenerate).unwrap();
            frames += 1;
            assert!(frames < 5, "never made");
        }
        // The world asked for is made, and the first one's things went with it.
        assert_eq!(w.resource::<CurrentWorld>().settings.seed, 2);
        assert!(w.get_entity(late).is_err(), "the last world's things are in this one");
        // (One asked for any later is made there and then.)
        w.run_system(regenerate).unwrap();
        (w.resource_mut::<MazeSettings>().seed, w.resource_mut::<GameState>().regenerate) = (3, true);
        // (Asked for while driving a creature, which goes with the old
        // world: the view's put with the body, as at any start.)
        let mut p = w.resource_mut::<Player>();
        (p.puppet, p.yaw, p.pitch) = (true, p.yaw + 2.0, 0.4);
        w.run_system(regenerate).unwrap();
        assert!(w.resource::<CurrentWorld>().settings.seed == 3 && !w.resource::<GameState>().regenerate);
        let p = w.resource::<Player>();
        assert!(!p.puppet && p.yaw == p.heading && p.pitch == 0.0, "yaw {}, heading {}, pitch {}", p.yaw, p.heading, p.pitch);
    }

    #[test]
    fn how_near_buildings_are_drawn_in_full_is_a_look_not_a_rule() {
        // What the machine can draw wasn't among the looks, for these two:
        // a minigame put them back as the game comes, moving either slider
        // in one counted as a setting changed ("not on the leaderboard"),
        // and what it was moved to was gone with the next world.
        let own = PlayerSettings { building_detail: 12.0, building_slack: 3.0, ..default() };
        let fair = own.fair();
        assert_eq!((fair.building_detail, fair.building_slack), (12.0, 3.0));
        assert!(own.rules() == PlayerSettings::default().rules());
    }

    #[test]
    fn a_minigames_time_stands_still_while_the_simulation_is_paused() {
        // K stops the crates, the balls and the walkers, and the time went
        // on all the same: Raining crates to a time limit was won by
        // pressing K and waiting, with not a crate fallen, and a time
        // lasted with no limit was as long as anyone cared to wait.
        let s = MazeSettings { size_2d: [3, 3], ..default() };
        let maze = Maze::generate(geometry::generate(&s.gen_params()), s.algorithm, s.braid, s.seed);
        let mut w = World::new();
        w.insert_resource(CurrentWorld { level: Level::Maze { maze, build: s.build_params(), polygons: (0, 0) }, settings: s, generation_ms: 0.0, triangles: 0, vertices: 0 });
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(100));
        w.insert_resource(time);
        w.init_resource::<CellTracker>();
        w.init_resource::<Player>();
        w.init_resource::<sfx::Sfx>();
        w.init_resource::<spawn::SpawnSettings>();
        w.init_resource::<possess::Possession>();
        w.init_resource::<tools::Tools>();
        // (How far the clock's gone after a frame of `mode`, paused or not.)
        let mut after = |mode: modes::Mode, frozen: bool| {
            w.insert_resource(GameState { menu_open: false, frozen, ..default() });
            let mut rules = modes::Match::default();
            rules.mode = mode;
            w.insert_resource(rules);
            w.run_system_once(game_clock).unwrap();
            w.resource::<GameState>().elapsed
        };
        for mode in [modes::Mode::Chopsticks, modes::Mode::Crates, modes::Mode::Marbles, modes::Mode::Demolition] {
            assert_eq!((after(mode, false), after(mode, true)), (0.1, 0.0), "{mode:?}");
        }
        // To a goal, whoever's paused it goes about all the while: the time
        // they take is theirs. (Rocket golf's too: a rocket's blast sends
        // them flying, and they fly on with the rest stopped. With its
        // time stopped as well, a round was as short as the time spent on
        // the ground.)
        for mode in [modes::Mode::Goal, modes::Mode::Golf] {
            assert_eq!((after(mode, false), after(mode, true)), (0.1, 0.1), "{mode:?}");
        }
        assert!(modes::Mode::MINIGAMES.iter().all(|m| matches!(m, modes::Mode::Chopsticks | modes::Mode::Crates | modes::Mode::Marbles | modes::Mode::Golf | modes::Mode::Demolition)));
    }

    #[test]
    fn f5_makes_another_of_whats_being_played_a_minigame_only_if_this_is_one() {
        use modes::{Mode, ModeSettings};
        let mut w = World::new();
        w.insert_resource(MazeSettings::default());
        w.init_resource::<ButtonInput<KeyCode>>();
        // (What the next world's played as after F5, with the menu turned
        // to `picked`, the last game mode Skirmish, in a world of `now`.)
        let mut pressed = |picked: Mode, now: Mode| {
            w.insert_resource(GameState { menu_open: false, regenerate: false, ..default() });
            w.insert_resource(ModeSettings { mode: picked, game: Mode::Skirmish, ..default() });
            let mut rules = modes::Match::default();
            rules.mode = now;
            w.insert_resource(rules);
            w.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::F5);
            w.run_system_once(global_keys).unwrap();
            w.resource_mut::<ButtonInput<KeyCode>>().reset_all();
            assert!(w.resource::<GameState>().regenerate);
            w.resource::<ModeSettings>().mode
        };
        // A minigame picked in the menu and not yet played: not this way.
        assert_eq!(pressed(Mode::Chopsticks, Mode::Goal), Mode::Skirmish);
        assert_eq!(pressed(Mode::Flags, Mode::Goal), Mode::Flags);
        // In one: another round of it.
        assert_eq!(pressed(Mode::Chopsticks, Mode::Chopsticks), Mode::Chopsticks);
    }

    #[test]
    fn q_opens_the_spawn_menu_brings_the_mouse_back_to_it_and_shuts_it() {
        let mut w = World::new();
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(MazeSettings::default());
        w.init_resource::<modes::ModeSettings>();
        w.init_resource::<modes::Match>();
        w.init_resource::<ButtonInput<KeyCode>>();
        // (The spawn menu open, and whether it's aside, after `key`.)
        let press = |w: &mut World, key: KeyCode| {
            w.resource_mut::<ButtonInput<KeyCode>>().press(key);
            w.run_system_once(global_keys).unwrap();
            w.resource_mut::<ButtonInput<KeyCode>>().reset_all();
            let game = w.resource::<GameState>();
            (game.spawn_menu, game.spawn_aside)
        };
        assert_eq!(press(&mut w, KeyCode::KeyQ), (true, false));
        assert!(!w.resource::<GameState>().aiming());
        assert_eq!(press(&mut w, KeyCode::KeyQ), (false, false));
        assert_eq!(press(&mut w, KeyCode::KeyQ), (true, false));
        // Left aside (the world clicked on): the mouse aims; Q brings it
        // back to the menu, Q again shuts it; Esc shuts it from aside.
        w.resource_mut::<GameState>().spawn_aside = true;
        assert!(w.resource::<GameState>().aiming());
        assert_eq!(press(&mut w, KeyCode::KeyQ), (true, false));
        assert_eq!(press(&mut w, KeyCode::KeyQ), (false, false));
        assert_eq!(press(&mut w, KeyCode::KeyQ), (true, false));
        w.resource_mut::<GameState>().spawn_aside = true;
        assert_eq!(press(&mut w, KeyCode::Escape), (false, false));
        assert!(!w.resource::<GameState>().menu_open);
    }

    #[test]
    fn what_keeps_a_game_off_the_leaderboards_is_said_by_name() {
        let had = |noclip: bool, fly: bool, spawn: bool| GameState { used_noclip: noclip, used_fly: fly, used_spawn: spawn, ..default() }.helped();
        assert_eq!(had(false, false, false), None);
        // Flying counts, as flying through walls does.
        assert_eq!(had(false, true, false).as_deref(), Some("with flying"));
        assert_eq!(had(true, false, true).as_deref(), Some("with noclip and the spawn menu"));
        assert_eq!(had(true, true, true).as_deref(), Some("with noclip, flying and the spawn menu"));
        // A minigame's own: what it's called on the screen (K).
        assert_eq!(GameState { used_fly: true, used_pause: true, ..default() }.helped().as_deref(), Some("with flying and the simulation paused"));
    }
}
