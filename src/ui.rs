//! Settings menu, spawn menu, HUD and win dialog (egui).

use std::sync::Arc;

use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

use crate::geometry::{Dim, Honeycomb, Orientation, Tiling};
use crate::maze::Algorithm;
use crate::player::{BodyShape, DashMode, MoveMode, Player, Shoulder};
use crate::sky::{SkyPreset, SkySettings};
use crate::procedural::{Barrier, BlockShape, CityLayout, Group, IslandLayout, IslandShape, Kind, PathStyle, Preset, ProcSettings, StairPattern, Surface, TerrainStyle};
use crate::procedural::Biome;
use crate::combat::{Arsenal, Combat, Weapon};
use crate::demolition::Design;
use crate::props::DENSITY;
use crate::enemies::{self, EnemySettings, Side, Species};
use crate::energy::PlayerEnergy;
use crate::gravity::Grip;
use crate::hands::Hands;
use crate::input::{Action, Controls, Device, Devices, worded};
use crate::minigames::{self, Board, Chopsticks, Play, Records};
use crate::modes::{self, Match, Mode, ModeSettings};
use crate::possess::Possession;
use crate::preview::MapPreview;
use crate::physics::{Joint, PhysicsSettings, Stuff};
use crate::props::PhysicsReadout;
use crate::spawn::{Look, RECENT, SpawnPage, SpawnSettings, Spawnable};
use crate::thumbs::{Picture, Thumbs};
use crate::vehicles::{self, Driving};
use crate::{Category, CellTracker, CurrentWorld, GameState, Level, MazeSettings, MenuTab, PlayerSettings, Underwater, random_seed};

mod picker;

fn fmt_time(t: f32) -> String {
    let t = t.max(0.0);
    format!("{:02}:{:04.1}", (t / 60.0) as u32, t % 60.0)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn ui(
    mut contexts: EguiContexts,
    mut settings: ResMut<MazeSettings>,
    mut player_settings: ResMut<PlayerSettings>,
    mut enemy_settings: ResMut<EnemySettings>,
    mut game: ResMut<GameState>,
    current: Option<Res<CurrentWorld>>,
    mut player: ResMut<Player>,
    tracker: Res<CellTracker>,
    (combat, arsenal, grip, chain, charges): (Res<Combat>, Res<Arsenal>, Res<Grip>, Res<crate::chain::Chain>, Res<crate::charges::Charges>),
    energy: Res<PlayerEnergy>,
    mut spawn: ResMut<SpawnSettings>,
    diagnostics: Res<DiagnosticsStore>,
    underwater: Res<Underwater>,
    (driving, hands, possession, rules, mut mode_settings, play, records): (Res<Driving>, Res<Hands>, Res<Possession>, Res<Match>, ResMut<ModeSettings>, Res<Play>, Res<Records>),
    (mut exit, mut preview, mut views): (MessageWriter<AppExit>, ResMut<MapPreview>, ResMut<crate::warp_view::ViewSettings>),
    (mut physics, mut readout, thumbs, mut pictures, mut controls, devices): (ResMut<PhysicsSettings>, ResMut<PhysicsReadout>, Res<Thumbs>, Local<Pictures>, ResMut<Controls>, Res<Devices>),
) -> Result {
    pictures.update(&thumbs, &mut contexts);
    let ctx = contexts.ctx_mut()?;
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|d| d.smoothed())
        .unwrap_or(0.0);
    let creatures = Spawnable::ALL.iter().filter(|k| k.species().is_some()).map(|k| spawn.counts[k.index()]).sum::<usize>();
    let fighting = enemy_settings.fighters() > 0 || creatures > 0 || rules.mode.teams() || rules.mode.minigame();
    let armed = fighting.then_some(&*combat);
    // (What each action's on, as what was last used has it: the help
    // names a controller's buttons to whoever has one in hand.)
    let named = Named(&controls, devices.last);
    hud(ctx, &game, current.as_deref(), &player, &tracker, armed, player_settings.health, fps, &rules, &named);
    if current.is_some() {
        mode_hud(ctx, &rules);
        minigame_hud(ctx, &play, &game, &combat);
    }
    // (Driving a creature, or flying the free camera, or in a vehicle with
    // guns of its own, the player's weapons are put away.)
    if current.is_some() && possession.creature.is_none() && player.free.is_none() && !player.seat.is_some_and(|s| s.armed) {
        let balls = (energy.reserve.balls, energy.reserve.out);
        weapon_bar(ctx, &player_settings, &combat, &arsenal, balls, (&chain, charges.out), &named);
    }
    if game.playing() && player_settings.weapon == Weapon::Gravity && driving.kind.is_none() {
        gravity_hud(ctx, grip.holding(), &named);
    }
    if game.playing() && driving.kind.is_none() && possession.creature.is_none() {
        hands_hud(ctx, &hands, &named);
    }
    if game.aiming() && spawn.picker.wielded && player.free.is_none() {
        picker::in_hand(ctx, &spawn, &pictures, &named);
    }
    if game.playing() {
        possess_hud(ctx, &possession, &named);
        modes_hud(ctx, &game, &player);
    }
    if game.playing() && physics.readout {
        physics_hud(ctx, &readout);
    }
    if underwater.0 {
        // Behind everything else egui draws: over the world, under the HUD.
        let painter = ctx.layer_painter(egui::LayerId::background());
        painter.rect_filled(ctx.content_rect(), 0.0, egui::Color32::from_rgba_unmultiplied(20, 90, 130, 90));
    }
    if game.playing() {
        vehicle_hud(ctx, &driving, player_settings.manual_gears, player_settings.steer_by_camera, player_settings.seat_pick == vehicles::SeatPick::Aimed, &named);
    }
    pain(ctx, &combat);
    if game.menu_open {
        let third_person = &mut player.third_person;
        let (physics, readout) = (&mut *physics, &mut *readout);
        let s = Settings { maze: &mut settings, player: &mut player_settings, enemies: &mut enemy_settings, mode: &mut mode_settings, records: &records, third_person, physics, readout, views: &mut views };
        if menu(ctx, s, &mut game, current.as_deref(), &mut preview, (&mut controls, &devices)) {
            exit.write(AppExit::Success);
        }
    }
    if game.win_dialog {
        // (Again: the minigame it was, whatever the menu's been turned to
        // since; a new world after anything else: no minigame.)
        let asked = game.regenerate;
        match play.over {
            Some(outcome) => {
                minigame_dialog(ctx, &mut settings, &mut game, &play, outcome, &records);
                if game.regenerate && !asked && mode_settings.mode != play.mode {
                    mode_settings.mode = play.mode;
                }
            }
            None => {
                win_dialog(ctx, &mut settings, &mut game, current.as_deref(), &combat, &rules);
                if game.regenerate && !asked {
                    mode_settings.real();
                }
            }
        }
    }
    if game.spawn_menu && game.playing() {
        // (With the spawn tool in hand: as its menu's set to look.)
        if spawn.picker.wielded && player_settings.spawn_look != Look::Grid {
            picker::show(ctx, &mut spawn, &mut game, &pictures, player_settings.spawn_look);
        } else {
            spawn_menu(ctx, &mut spawn, &mut game, &pictures);
        }
    }
    let note = spawn.note.as_ref().filter(|_| !game.spawn_menu).map(|(note, left)| (note, *left));
    if game.aiming()
        && let Some((note, left)) = spawn.readout.as_ref().map(|size| (size, 1.0)).or(note)
    {
        // (The mouse aiming, with the menu shut or aside: how big what's
        // being dragged out is; or, with it shut, what spawning or Z just
        // did (the menu shows that). Under the crosshair.)
        egui::Area::new(egui::Id::new("spawn_note"))
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 60.0])
            .interactable(false)
            .order(egui::Order::Background)
            .show(ctx, |ui| {
                ui.set_opacity((left / 0.4).min(1.0));
                panel_frame().show(ui, |ui| ui.label(egui::RichText::new(note).color(egui::Color32::from_gray(225))));
            });
    }
    if game.playing() {
        crosshair(ctx);
    }
    Ok(())
}

/// Everything the menu edits (and what the Physics page shows).
struct Settings<'a> {
    maze: &'a mut MazeSettings,
    player: &'a mut PlayerSettings,
    enemies: &'a mut EnemySettings,
    mode: &'a mut ModeSettings,
    records: &'a Records,
    third_person: &'a mut bool,
    physics: &'a mut PhysicsSettings,
    readout: &'a mut PhysicsReadout,
    views: &'a mut crate::warp_view::ViewSettings,
}

/// Red flash when hurt, and word of dying.
fn pain(ctx: &egui::Context, combat: &Combat) {
    let screen = ctx.content_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("pain")));
    if combat.flash > 0.0 {
        let alpha = (combat.flash / 0.5).clamp(0.0, 1.0) * 110.0;
        painter.rect_filled(screen, 0.0, egui::Color32::from_rgba_unmultiplied(200, 20, 20, alpha as u8));
    }
    if combat.died > 0.0 {
        let alpha = ((combat.died / 0.6).min(1.0) * 255.0) as u8;
        let text = "You were killed. Back to the start.";
        let font = egui::FontId::proportional(34.0);
        let at = screen.center() - egui::vec2(0.0, screen.height() * 0.15);
        painter.text(at + egui::vec2(2.0, 2.0), egui::Align2::CENTER_CENTER, text, font.clone(), egui::Color32::from_black_alpha(alpha));
        painter.text(at, egui::Align2::CENTER_CENTER, text, font, egui::Color32::from_rgba_unmultiplied(255, 90, 80, alpha));
    }
}

fn panel_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(egui::Color32::from_black_alpha(150))
        .corner_radius(6)
        .inner_margin(egui::Margin::same(8))
}

/// Near a vehicle, how to get in (and into which seat, if not the
/// driver's); in one, how fast it's going (and how high, flying) and how
/// it's driven, or riding along, how to get out.
fn vehicle_hud(ctx: &egui::Context, d: &Driving, manual: bool, by_camera: bool, aimed: bool, named: &Named) {
    let k = |action: Action| named.key(action);
    let (ahead, back, sides) = (k(Action::Forward), k(Action::Back), format!("{}/{}", k(Action::Left), k(Action::Right)));
    let (up, down, fast, out) = (k(Action::Jump), format!("{} or {}", k(Action::Walk), k(Action::Crouch)), k(Action::Sprint), k(Action::Use));
    let lights = format!("{} lights", k(Action::Lights));
    let steer = if by_camera { "look to steer".to_string() } else { format!("{sides} steer") };
    // (Which seat, if it isn't the driver's.)
    let seat = |driver: bool| match d.place.filter(|_| !driver) {
        Some(place) => format!("  · {place}"),
        None => String::new(),
    };
    let (title, help) = match (d.kind, d.near) {
        (Some(kind), _) if d.overturned => (format!("{}  upside down", kind.name()), format!("{out} turn it back over")),
        // Riding along: how fast, and whether anyone's driving.
        (Some(kind), _) if d.seat > 0 => {
            let driven = if d.running { "" } else { "  · no one's driving" };
            (format!("{}  {:>3.0} km/h{}{driven}", kind.name(), d.speed.abs() * 3.6, seat(false)), format!("{out} {}", kind.get().1))
        }
        (Some(kind), _) => {
            let speed = format!("{}  {:>3.0} km/h", kind.name(), d.speed.abs() * 3.6);
            match kind {
                vehicles::Kind::Arthropod => {
                    let help = format!("{ahead}/{back} walk · {sides} sideways · look to turn and aim · {} fire · {up} up · {down} down · {fast} faster · {lights} · {out} get out", k(Action::Fire));
                    let kneeling = if d.kneeling { "  · letting itself down" } else { "" };
                    (format!("{speed}  {:>4.1} m up{kneeling}", d.height), help)
                }
                vehicles::Kind::Tank => {
                    let gun = if d.loading > 0.0 { "loading" } else { "loaded" };
                    let help = format!("{ahead}/{back} ahead / back · {sides} turn, standing too · look to aim · {} cannon · {up} machine gun · {fast} faster · {} horn · {lights} · {out} get out", k(Action::Fire), k(Action::Horn));
                    (format!("{speed}  · {gun}"), help)
                }
                vehicles::Kind::Skateboard => (speed, format!("{ahead} push · {back} brake · {steer} · {up} kickflip · {fast} push harder · {out} get off")),
                vehicles::Kind::Helicopter => {
                    let rotor = if d.rotor < 0.6 { "  · rotor spinning up" } else { "" };
                    let turn = if by_camera { "look to turn".to_string() } else { format!("{sides} turn") };
                    (format!("{speed}  {:>4.0} m up{rotor}", d.height), format!("{ahead}/{back} ahead / back · {turn} · {up} up · {down} down · {fast} faster · {lights} · {out} get out"))
                }
                _ => {
                    // The gear, and the revs as a bar up to the red line.
                    let gear = if d.gear < 0 { "R".to_string() } else { d.gear.to_string() };
                    let bar: String = (0..10).map(|k| if (k as f32 + 0.5) / 10.0 < d.rev { '■' } else { '·' }).collect();
                    let gears = if manual { format!(" · {}/{} gear down / up", k(Action::GearDown), k(Action::GearUp)) } else { String::new() };
                    let brake = if kind == vehicles::Kind::Motorcycle { "back brake" } else { "handbrake" };
                    let help = format!("{ahead}/{back} throttle / brake, reverse · {steer}{gears} · {up} {brake} · {fast} faster · {} horn · {lights} · {out} {}", k(Action::Horn), kind.get().1);
                    (format!("{speed}   {gear}  {bar}"), help)
                }
            }
        }
        (None, Some(kind)) if d.overturned => (format!("{out}  turn the {} back over", kind.name().to_lowercase()), String::new()),
        (None, Some(kind)) if d.door && d.place.is_none() => (format!("No seat free in the {}", kind.name().to_lowercase()), String::new()),
        (None, Some(kind)) if d.door => {
            let driver = kind.seats().first().is_some_and(|s| Some(s.name) == d.place);
            let others = if d.taking {
                "Your ally there makes way"
            } else if aimed && driver && d.others {
                "Look at another seat to get in there"
            } else {
                ""
            };
            (format!("{out}  {} the {}{}", kind.get().0, kind.name().to_lowercase(), seat(driver && !d.taking)), others.to_string())
        }
        // (Not over its nose or its tail: there, its bonnet or its boot.)
        (None, Some(kind)) => match d.lid {
            Some((lid, open)) => (format!("{out}  {} the {lid}", if open { "shut" } else { "open" }), format!("Get in the {} by its side", kind.name().to_lowercase())),
            None => (format!("Get in the {} by its side", kind.name().to_lowercase()), String::new()),
        },
        (None, None) => return,
    };
    // (In one with somewhere else to sit.)
    let help = if d.kind.is_some() && d.change && !d.overturned { format!("{help} · {} change seats", k(Action::Seat)) } else { help };
    // How much more it can take, as a bar going from green to red; on
    // fire, a warning.
    let worn = (d.health < 0.995 || d.burning).then(|| {
        let share = d.health.clamp(0.0, 1.0);
        let bar: String = (0..20).map(|k| if (k as f32 + 0.5) / 20.0 < share { '█' } else { '░' }).collect();
        let color = egui::Color32::from_rgb((255.0 * (1.0 - share).min(0.5) * 2.0) as u8, (220.0 * share.min(0.5) * 2.0) as u8, 70);
        let text = if d.burning { format!("{bar}  ON FIRE · get out") } else { format!("{bar}  {:.0}%", share * 100.0) };
        egui::RichText::new(text).monospace().small().color(if d.burning { egui::Color32::from_rgb(255, 120, 40) } else { color })
    });
    egui::Area::new(egui::Id::new("vehicle"))
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -54.0])
        .interactable(false)
        .order(egui::Order::Background)
        .show(ctx, |ui| {
            panel_frame().show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    let gold = egui::Color32::from_rgb(255, 215, 119);
                    ui.label(egui::RichText::new(title).monospace().strong().color(gold));
                    if let Some(worn) = worn {
                        ui.label(worn);
                    }
                    if !help.is_empty() {
                        let help = egui::RichText::new(help).small().color(egui::Color32::from_gray(200));
                        ui.add(egui::Label::new(help).extend());
                    }
                    if let Some((note, _)) = &d.note {
                        ui.colored_label(egui::Color32::from_rgb(255, 130, 110), note);
                    }
                });
            });
        });
}

/// The gravity gun in hand: what its buttons do, with something held and
/// without.
fn gravity_hud(ctx: &egui::Context, holding: bool, named: &Named) {
    let k = |action: Action| named.key(action);
    let (fire, alt, freeze) = (k(Action::Fire), k(Action::Alt), k(Action::Freeze));
    let help = match holding {
        true => format!(
            "{fire} throw · {alt} put down · {}/{} nearer / further · {} + look about to turn · {} square up · {freeze} freeze in place",
            k(Action::Nearer),
            k(Action::Further),
            k(Action::Turn),
            k(Action::Square)
        ),
        false => format!("{alt} pick up a crate, a creature or a vehicle · {fire} shove what's ahead · {freeze} freeze or free what's under the crosshair"),
    };
    egui::Area::new(egui::Id::new("gravity"))
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -54.0])
        .interactable(false)
        .order(egui::Order::Background)
        .show(ctx, |ui| {
            panel_frame().show(ui, |ui| {
                let help = egui::RichText::new(help).small().color(egui::Color32::from_gray(200));
                ui.add(egui::Label::new(help).extend());
            });
        });
}

/// Beside the menu: a map of the world it would generate.
fn map_preview(ui: &mut egui::Ui, preview: &mut MapPreview) {
    if let Some(image) = preview.fresh.take() {
        preview.texture = Some(ui.ctx().load_texture("map preview", image, egui::TextureOptions::NEAREST));
    }
    ui.label(egui::RichText::new("Preview").strong());
    match &preview.texture {
        Some(texture) => {
            ui.add(egui::Image::new((texture.id(), egui::vec2(240.0, 240.0))));
        }
        None => {
            ui.allocate_space(egui::vec2(240.0, 240.0));
        }
    }
    let busy = if preview.busy { "drawing… " } else { "" };
    ui.label(egui::RichText::new(format!("{busy}{}", preview.caption)).small());
    ui.label(egui::RichText::new("From above: green the start, gold the goal").small().weak());
}

/// Driving a creature: which, and how; or why taking one over didn't work.
fn possess_hud(ctx: &egui::Context, p: &Possession, named: &Named) {
    let k = |action: Action| named.key(action);
    let (title, help) = match (p.species, &p.note) {
        (Some(species), _) => (
            format!("Driving a {}", species.name().to_lowercase()),
            format!(
                "{} go (it turns that way) · look round · {} faster · {} jump (up, flying) · {} down · {} attack where you look{} · {} come back",
                named.moving(),
                k(Action::Sprint),
                k(Action::Jump),
                k(Action::Walk),
                k(Action::Fire),
                species.special().map_or(String::new(), |s| format!(" · {} {s}", k(Action::Alt))),
                k(Action::Possess)
            ),
        ),
        (None, Some((note, _))) => (note.clone(), String::new()),
        (None, None) => return,
    };
    egui::Area::new(egui::Id::new("possess"))
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -54.0])
        .interactable(false)
        .order(egui::Order::Background)
        .show(ctx, |ui| {
            panel_frame().show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new(title).monospace().strong().color(egui::Color32::from_rgb(200, 150, 255)));
                    if !help.is_empty() {
                        ui.add(egui::Label::new(egui::RichText::new(help).small().color(egui::Color32::from_gray(200))).extend());
                    }
                });
            });
        });
}

/// The simulation paused, the free camera out: say so, and how to get
/// back.
fn modes_hud(ctx: &egui::Context, game: &GameState, player: &Player) {
    let mut lines = Vec::new();
    if game.frozen {
        lines.push(("Simulation paused", worded("{pause} to go on")));
    }
    if player.free.is_some() {
        lines.push(("Free camera", worded("{forward}/{left}/{back}/{right} fly · {jump} up · {walk} down · {sprint} faster · {free_cam} back to your body")));
    }
    if lines.is_empty() {
        return;
    }
    egui::Area::new(egui::Id::new("modes"))
        .anchor(egui::Align2::CENTER_TOP, [0.0, 12.0])
        .interactable(false)
        .order(egui::Order::Background)
        .show(ctx, |ui| {
            panel_frame().show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    for (title, help) in lines {
                        ui.label(egui::RichText::new(title).monospace().strong().color(egui::Color32::from_rgb(140, 210, 255)));
                        ui.label(egui::RichText::new(help).small().color(egui::Color32::from_gray(200)));
                    }
                });
            });
        });
}

/// Carrying something: how to put it down or throw it; within reach of
/// something to pick up, that it can be (or that it's too heavy).
fn hands_hud(ctx: &egui::Context, hands: &Hands, named: &Named) {
    let take = named.key(Action::Use);
    let text = match (hands.full(), hands.offer) {
        (true, _) => format!("{take} put it down · {} throw it", named.key(Action::Fire)),
        (false, Some((name, mass, false))) => format!("{take} pick up the {name} ({mass:.0} kg)"),
        (false, Some((name, mass, true))) if mass.is_finite() => format!("The {name} is too heavy to lift ({mass:.0} kg)"),
        (false, Some((name, _, true))) => format!("The {name} is fixed in place"),
        (false, None) => return,
    };
    egui::Area::new(egui::Id::new("hands"))
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -100.0])
        .interactable(false)
        .order(egui::Order::Background)
        .show(ctx, |ui| {
            panel_frame().show(ui, |ui| {
                ui.add(egui::Label::new(egui::RichText::new(text).monospace().color(egui::Color32::from_rgb(255, 215, 119))).extend());
            });
        });
}

/// What's in hand, bottom right, with the key for each and how many rounds
/// are left for those that use them: bright for a moment after a change,
/// then faint. Energy balls in hand, how many are going round (and how many
/// are out); the ball and chain cannon's ball, out, how much chain's out
/// (and whether it's being wound in); how many charges are out. Above it,
/// for a moment, what was just picked up or has run out.
fn weapon_bar(
    ctx: &egui::Context,
    settings: &crate::PlayerSettings,
    combat: &Combat,
    arsenal: &Arsenal,
    (balls, out): (u32, u32),
    (chain, charges): (&crate::chain::Chain, usize),
    named: &Named,
) {
    let weapon = settings.weapon;
    // (Bright while the ball's out on its chain, or charges are.)
    let fade = 1.0 - 0.6 * ((combat.since_switch.min(combat.since_shot) - 1.5) / 0.6).clamp(0.0, 1.0);
    let fade = if (chain.out() && weapon == Weapon::Chain) || (charges > 0 && weapon == Weapon::Charges) { 1.0 } else { fade };
    let gold = egui::Color32::from_rgb(255, 215, 119);
    // (On a touchscreen the bottom right is the buttons': it's on the left.)
    let corner = if named.1 == Device::Touch { (egui::Align2::LEFT_BOTTOM, [10.0, -10.0]) } else { (egui::Align2::RIGHT_BOTTOM, [-10.0, -10.0]) };
    egui::Area::new(egui::Id::new("weapons"))
        .anchor(corner.0, corner.1)
        .interactable(false)
        .order(egui::Order::Background)
        .show(ctx, |ui| {
            ui.set_opacity(fade);
            panel_frame().show(ui, |ui| {
                ui.set_max_width((ctx.content_rect().width() - 40.0).max(200.0));
                ui.horizontal_wrapped(|ui| {
                    // Empty hands, then those carried, as the keys go.
                    for (k, w) in settings.slots().enumerate() {
                        let key = named.key(Action::Slot(k.min(crate::input::SLOTS - 1) as u8));
                        let key = if named.1 == Device::Touch { String::new() } else { key };
                        let left = arsenal.left(w).filter(|_| !settings.unlimited_ammo);
                        // With clips: what's loaded / what's carried (∞ if
                        // it never runs out), and whether it's reloading.
                        let loaded = arsenal.loaded(w).filter(|_| settings.reloading);
                        let reserve = left.map_or("∞".to_string(), |n| n.to_string());
                        let reloading = if w == weapon && arsenal.reloading.is_some() { " reloading" } else { "" };
                        let name = match (w, left, loaded) {
                            (Weapon::Energy, _, _) if w == weapon && out > 0 => format!("{key} {}  {balls} (+{out} out)", w.short()),
                            (Weapon::Energy, _, _) if w == weapon => format!("{key} {}  {balls}", w.short()),
                            (Weapon::Chain, _, _) if w == weapon && chain.out() => {
                                format!("{key} {} out {:.0} m{}", w.short(), chain.out, if chain.winding { " winding" } else { "" })
                            }
                            (Weapon::Charges, _, _) if charges > 0 => format!("{key} {} {reserve} (+{charges} out)", w.short()),
                            (_, _, Some(clip)) => format!("{key} {} {clip}/{reserve}{reloading}", w.short()),
                            (_, Some(left), None) => format!("{key} {} {left}", w.short()),
                            _ => format!("{key} {}", w.short()),
                        };
                        // Red only with nothing at all left to fire.
                        let empty = left == Some(0) && loaded.is_none_or(|n| n == 0);
                        let text = egui::RichText::new(name).monospace();
                        let text = match (w == weapon, empty) {
                            (true, true) => text.color(egui::Color32::from_rgb(255, 110, 90)).strong(),
                            (true, false) => text.color(gold).strong(),
                            (false, true) => text.color(egui::Color32::from_rgb(150, 80, 70)),
                            (false, false) => text.color(egui::Color32::from_gray(130)),
                        };
                        ui.label(text);
                    }
                });
            });
        });
    // What was just picked up, or has run out, over it.
    let Some((note, left)) = &arsenal.note else { return };
    egui::Area::new(egui::Id::new("ammo_note"))
        .anchor(corner.0, [corner.1[0], -48.0])
        .interactable(false)
        .order(egui::Order::Background)
        .show(ctx, |ui| {
            ui.set_opacity((left / 0.4).min(1.0));
            panel_frame().show(ui, |ui| ui.label(egui::RichText::new(note).monospace().strong().color(gold)));
        });
}

#[allow(clippy::too_many_arguments)]
fn hud(
    ctx: &egui::Context,
    game: &GameState,
    current: Option<&CurrentWorld>,
    player: &Player,
    tracker: &CellTracker,
    combat: Option<&Combat>,
    max_health: f32,
    fps: f64,
    rules: &Match,
    named: &Named,
) {
    let Some(current) = current else { return };
    egui::Area::new(egui::Id::new("hud"))
        .anchor(egui::Align2::LEFT_TOP, [10.0, 10.0])
        .interactable(false)
        .order(egui::Order::Background)
        .show(ctx, |ui| {
            panel_frame().show(ui, |ui| {
                let white = egui::Color32::from_gray(235);
                let s = &current.settings;
                let size = match &current.level {
                    Level::Maze { maze, .. } => format!("{} cells", maze.geo.cells.len()),
                    Level::Procedural(w) => w.summary.clone(),
                };
                ui.label(egui::RichText::new(format!("{} · {size}", s.shape_name())).color(white).strong());
                let time = game.won.unwrap_or(game.elapsed);
                let mode_color = match player.mode {
                    MoveMode::Walk => white,
                    MoveMode::Fly => egui::Color32::from_rgb(140, 200, 255),
                    MoveMode::Noclip => egui::Color32::from_rgb(255, 140, 120),
                };
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("Time {}", fmt_time(time))).color(white).monospace());
                    ui.label(egui::RichText::new(player.mode.name()).color(mode_color).strong());
                    ui.label(egui::RichText::new(format!("{fps:.0} fps")).color(egui::Color32::GRAY).small());
                });
                if let Some(combat) = combat {
                    // Green when healthy, through yellow to red.
                    let f = (combat.health / max_health.max(1.0)).clamp(0.0, 1.0);
                    let health = egui::Color32::from_rgb((255.0 * (1.0 - f).min(0.5) * 2.0) as u8, (230.0 * f.min(0.5) * 2.0) as u8, 70);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(format!("Health {:.0}", combat.health.max(0.0))).color(health).strong().monospace());
                        ui.label(egui::RichText::new(format!("Kills {}", combat.kills)).color(white).monospace());
                        if combat.deaths > 0 {
                            ui.label(egui::RichText::new(format!("Deaths {}", combat.deaths)).color(egui::Color32::GRAY).monospace());
                        }
                    });
                }
                // (Between two teams, who won is at the top of the screen.)
                if game.won.is_some() && rules.mode.goal() {
                    ui.label(egui::RichText::new("Goal reached!").color(egui::Color32::GOLD).strong());
                } else if game.show_path && !tracker.path.is_empty() {
                    let left = match current.level {
                        Level::Maze { .. } => format!("{} cells", tracker.path.len() - 1),
                        Level::Procedural(_) => {
                            let pts = current.route_points(&tracker.path);
                            let mut metres = pts.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
                            if let Some(first) = pts.first() {
                                metres += first.distance(player.pos);
                            }
                            format!("{metres:.0} m")
                        }
                    };
                    let to = if rules.mode.teams() { "red base" } else { "goal" };
                    ui.label(egui::RichText::new(format!("{left} to the {to}")).color(egui::Color32::from_rgb(255, 120, 220)));
                }
                // 2D mazes have nothing you can't walk up.
                let climbs = current.maze().is_none_or(|m| m.geo.dim == Dim::Three);
                if climbs && player.mode == MoveMode::Walk && player.stuck_time > 1.5 {
                    ui.label(
                        egui::RichText::new(format!("Stuck? {} to fly, {} for noclip", named.key(Action::Fly), named.key(Action::Noclip))).color(egui::Color32::from_rgb(140, 200, 255)),
                    );
                }
                // (On a touchscreen the buttons say what they are.)
                if game.show_help && named.1 != Device::Touch {
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(crate::input::editor::help(named.0, named.1)).color(egui::Color32::from_gray(200)).small());
                }
            });
        });
}

/// A team's colour, as its units' and its base's (lightened, to read as
/// text).
fn team_colour(team: usize) -> egui::Color32 {
    let light = |c: u8| c + (255 - c) / 3;
    let [r, g, b] = crate::enemies::COLORS[if team == modes::BLUE { 1 } else { 0 }];
    egui::Color32::from_rgb(light(r), light(g), light(b))
}

/// How a game between two teams stands, at the top of the screen: in a
/// skirmish, how many of each are alive and how many more are to come; in
/// capture the flag, the points and where each flag is; and the last thing
/// that happened, for a while.
fn mode_hud(ctx: &egui::Context, m: &Match) {
    let t_held = |m: &Match, team: usize| m.hill.held[team].min(m.hold);
    if !m.mode.teams() {
        return;
    }
    egui::Area::new(egui::Id::new("mode_hud")).anchor(egui::Align2::CENTER_TOP, [0.0, 10.0]).interactable(false).order(egui::Order::Background).show(ctx, |ui| {
        panel_frame().show(ui, |ui| {
            let white = egui::Color32::from_gray(235);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(m.mode.name()).color(white).strong());
                for team in [modes::BLUE, modes::RED] {
                    let t = &m.teams[team];
                    let text = match m.mode {
                        Mode::Flags => format!("{} {}", modes::NAMES[team], t.points),
                        Mode::Hill => format!("{} {:.0} s", modes::NAMES[team], t_held(m, team)),
                        // (Units coming back: how many more it can lose.)
                        _ if m.respawn.is_some() => format!("{} {} ({} to lose)", modes::NAMES[team], t.alive, m.lives(team)),
                        _ if t.coming.is_empty() => format!("{} {}", modes::NAMES[team], t.alive),
                        _ => format!("{} {} (+{})", modes::NAMES[team], t.alive, t.coming.len()),
                    };
                    ui.label(egui::RichText::new(text).color(team_colour(team)).strong().monospace());
                }
                if m.mode == Mode::Flags {
                    ui.label(egui::RichText::new(format!("first to {}", m.goal)).color(egui::Color32::GRAY).small());
                }
                if m.mode == Mode::Hill {
                    ui.label(egui::RichText::new(format!("first to {:.0} s", m.hold)).color(egui::Color32::GRAY).small());
                }
            });
            if m.mode == Mode::Hill {
                let (text, colour) = match (m.hill.holder, m.hill.contested) {
                    (Some(team), _) => (format!("The hill: {}", if team == modes::BLUE { "yours" } else { "red's" }), team_colour(team)),
                    (None, true) => ("The hill: contested".to_string(), white),
                    (None, false) => ("The hill: no one's".to_string(), egui::Color32::GRAY),
                };
                ui.label(egui::RichText::new(text).color(colour));
            }
            if m.mode == Mode::Flags {
                ui.horizontal(|ui| {
                    for team in [modes::BLUE, modes::RED] {
                        let whose = if team == modes::BLUE { "Your flag" } else { "Red flag" };
                        let at = match m.flags[team].held {
                            modes::Held::Home => "at base".to_string(),
                            modes::Held::Carried(crate::enemies::Who::Player) => "with you".to_string(),
                            modes::Held::Carried(_) => "taken".to_string(),
                            modes::Held::Dropped(left) => format!("dropped ({:.0} s)", left.max(0.0)),
                        };
                        ui.label(egui::RichText::new(format!("{whose}: {at}")).color(team_colour(team)));
                    }
                });
            }
            if let Some(team) = m.winner {
                ui.label(egui::RichText::new(format!("{} wins", modes::NAMES[team])).color(egui::Color32::GOLD).strong());
            } else if let Some((news, _)) = &m.news {
                ui.label(egui::RichText::new(news).color(egui::Color32::GOLD));
            }
        });
    });
}

/// What the physics is doing, in the top right corner while playing (if
/// the Physics page says so).
fn physics_hud(ctx: &egui::Context, r: &PhysicsReadout) {
    egui::Area::new(egui::Id::new("physics_hud"))
        .anchor(egui::Align2::RIGHT_TOP, [-10.0, 10.0])
        .interactable(false)
        .order(egui::Order::Background)
        .show(ctx, |ui| {
            panel_frame().show(ui, |ui| {
                let text = |t: String| egui::RichText::new(t).color(egui::Color32::from_gray(225)).monospace().small();
                let t = &r.average;
                ui.label(text(format!("physics {:.2} ms ({:.1} steps) · slowest {:.2}", t.total, t.steps, r.slowest)));
                ui.label(text(format!("{} awake · {} asleep · {} touching", r.awake, r.asleep, r.touching)));
            });
        });
}

/// An on/off switch.
fn switch(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let size = ui.spacing().interact_size.y * egui::vec2(2.0, 1.0);
    let (rect, mut response) = ui.allocate_exact_size(size, egui::Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let t = ui.ctx().animate_bool_responsive(response.id, *on);
        let visuals = ui.style().interact_selectable(&response, *on);
        let rect = rect.expand(visuals.expansion);
        let radius = 0.5 * rect.height();
        ui.painter().rect(rect, radius, visuals.bg_fill, visuals.bg_stroke, egui::StrokeKind::Inside);
        let x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), t);
        ui.painter().circle(egui::pos2(x, rect.center().y), 0.75 * radius, visuals.bg_fill, visuals.fg_stroke);
    }
    response
}

/// The spawn menu's pictures ([`crate::thumbs`]): each one's texture and
/// the part of it that's that picture; and what they were made from (how
/// many picture files, and whether the atlas was ready).
#[derive(Default)]
pub struct Pictures(std::collections::HashMap<Picture, (egui::TextureId, egui::Rect)>, Option<(usize, bool)>);

impl Pictures {
    /// Those there are to show, made again only when that changes: the
    /// files' (once they're known), the atlas's (once it's been drawn and
    /// found whole).
    fn update(&mut self, thumbs: &Thumbs, contexts: &mut EguiContexts) {
        use bevy_egui::EguiTextureHandle;
        let made_of = Some((thumbs.files.len(), thumbs.ready && thumbs.atlas.is_some()));
        if self.1 == made_of {
            return;
        }
        let whole = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        let mut all = std::collections::HashMap::new();
        for (picture, image) in &thumbs.files {
            all.insert(*picture, (contexts.add_image(EguiTextureHandle::Strong(image.clone())), whole));
        }
        if let (Some(atlas), true) = (&thumbs.atlas, thumbs.ready) {
            let id = contexts.add_image(EguiTextureHandle::Strong(atlas.clone()));
            for (k, model) in crate::thumbs::models().into_iter().enumerate() {
                let r = Thumbs::cell_at(k);
                all.insert(Picture::Model(model), (id, egui::Rect::from_min_max(egui::pos2(r.min.x, r.min.y), egui::pos2(r.max.x, r.max.y))));
            }
        }
        *self = Pictures(all, made_of);
    }
}

/// A button `size` big with `kind`'s picture (if there is one: else the
/// room for it) over its name, picked if `picked`.
fn picture_button(ui: &mut egui::Ui, size: egui::Vec2, picture: Option<&(egui::TextureId, egui::Rect)>, name: &str, picked: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, ui.is_enabled(), picked, name));
    if ui.is_rect_visible(rect) {
        let look = ui.style().interact_selectable(&response, picked);
        ui.painter().rect(rect, look.corner_radius, look.weak_bg_fill, look.bg_stroke, egui::StrokeKind::Inside);
        let room = egui::Rect::from_center_size(egui::pos2(rect.center().x, rect.top() + 4.0 + PICTURE * 0.5), egui::vec2(PICTURE, PICTURE));
        if let Some((texture, uv)) = picture {
            ui.painter().image(*texture, room, *uv, egui::Color32::WHITE);
        }
        let font = egui::TextStyle::Small.resolve(ui.style());
        let text = ui.painter().layout(name.to_string(), font, look.text_color(), rect.width() - 6.0);
        let at = egui::pos2(rect.center().x - text.size().x * 0.5, rect.bottom() - 3.0 - text.size().y);
        ui.painter().galley(at, text, look.text_color());
    }
    response
}

/// Pick something to put where the crosshair points: a page of it at a
/// time (or whatever's named like what's typed in the box, from every
/// page), the last few picked to hand; and below, what's picked: what it
/// is, the Spawn button, and only the options that go with it. A click
/// picks; a double click (or a number key) picks and spawns at once.
fn spawn_menu(ctx: &egui::Context, s: &mut SpawnSettings, game: &mut GameState, pictures: &Pictures) {
    // Always as wide: everything in it fits (wrapped, or cut short), and
    // it's kept from growing for good should anything run over. Shut by
    // the cross in its corner (or its Close button, or Q); left open beside
    // the world, nothing in it takes the clicks (the mouse is aiming).
    let frame = egui::Frame::window(&ctx.global_style()).total_margin().sum().x;
    let mut open = true;
    let aside = game.spawn_aside;
    egui::Window::new("Spawn")
        .id(egui::Id::new(SPAWN_MENU))
        .anchor(egui::Align2::RIGHT_CENTER, [-16.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .open(&mut open)
        .interactable(!aside)
        .max_width(SPAWN_WIDTH + frame)
        .show(ctx, |ui| {
            ui.set_width(SPAWN_WIDTH);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for page in SpawnPage::ALL {
                    let on = s.page == page && s.filter.trim().is_empty();
                    if ui.add(egui::Button::new(page.name()).selected(on).min_size([0.0, 24.0].into())).clicked() {
                        (s.page, s.filter) = (page, String::new());
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let find = egui::TextEdit::singleline(&mut s.filter).hint_text("Find by name").desired_width(110.0);
                ui.add(find);
                if !s.recent.is_empty() {
                    ui.label(egui::RichText::new("Recent").small().weak());
                    // A place each, as wide as the row has room for (a name
                    // too long for it cut short): the row's as wide whatever's
                    // in it.
                    let gap = ui.spacing().item_spacing.x;
                    let each = ((ui.available_width() - gap * (RECENT - 1) as f32) / RECENT as f32).floor();
                    for kind in s.recent.clone() {
                        let name = egui::Button::new(egui::RichText::new(kind.name()).small()).selected(s.chosen == kind).truncate();
                        let button = ui.add_sized([each, 18.0], name);
                        let button = button.on_hover_text(format!("{}: {}", kind.name(), told(kind.about(), s.picker.wielded)));
                        // (Picked where it is: moved to the front, a double
                        // click's second click would land on another.)
                        if button.clicked() {
                            s.chosen = kind;
                        }
                        if button.double_clicked() {
                            s.spawn_chosen();
                        }
                    }
                }
            });
            ui.add_space(4.0);
            // Four to a row, each its picture over its name (a creature as
            // it looks on the side picked); the first nine have keys. A
            // click picks, a double click spawns too. (Tools are only
            // picked: right click uses them.)
            let shown = s.shown();
            let rows = shown.len().div_ceil(4).max(SPAWN_ROWS);
            let height = rows as f32 * (TILE + 4.0);
            ui.allocate_ui(egui::vec2(SPAWN_WIDTH, height), |ui| {
                ui.set_min_height(height);
                egui::Grid::new("spawn_grid").num_columns(4).spacing([4.0, 4.0]).show(ui, |ui| {
                    for (n, kind) in shown.iter().enumerate() {
                        let name = if n < 9 { format!("{} {}", n + 1, kind.name()) } else { kind.name().to_string() };
                        let picture = pictures.0.get(&crate::thumbs::picture(*kind, s.side));
                        let size = egui::vec2((SPAWN_WIDTH - 12.0) / 4.0, TILE);
                        let button = picture_button(ui, size, picture, &name, s.chosen == *kind);
                        let button = button.on_hover_text(told(kind.about(), s.picker.wielded));
                        if button.clicked() {
                            s.pick(*kind);
                        }
                        if button.double_clicked() {
                            s.spawn_chosen();
                        }
                        if n % 4 == 3 {
                            ui.end_row();
                        }
                    }
                    if shown.is_empty() {
                        ui.label(egui::RichText::new("Nothing by that name").weak());
                    }
                });
            });
            let hint = if aside {
                "The mouse is looking round: {alt} spawns one where the crosshair points (hold it to keep on), or uses \
                 the tool. {spawn_menu} brings the mouse back to the menu."
            } else {
                "Click one to pick it and set it up; Spawn (or a double click, or 1-9) puts it where the crosshair points. \
                 Click the world to look round with the menu left open, or shut it: {alt} then spawns another (hold \
                 it to keep on), or uses the tool."
            };
            spawn_foot(ui, s, game, hint);
        });
    // (The spawn tool's button pressed again shuts it, as it opened it.)
    if !open || s.picker.wielded && s.picker.take.take() == Some(false) {
        (game.spawn_menu, game.spawn_aside) = (false, false);
    }
}

/// The foot of the spawn menu, whatever it looks like: what's picked (what
/// it is, the Spawn button, and only the options that go with it), why the
/// last spawn didn't happen, the buttons that remove what's been spawned,
/// take the last thing back and shut the menu, and `hint`, how it's used.
fn spawn_foot(ui: &mut egui::Ui, s: &mut SpawnSettings, game: &mut GameState, hint: &str) {
    // What's picked (the pointer over another shows what that one is,
    // beside it): room for two lines, however many this one takes, so the window
    // keeps its height as the pick changes.
    let chosen = s.chosen;
    let room = egui::vec2(ui.available_width(), 2.0 * ui.text_style_height(&egui::TextStyle::Small));
    ui.allocate_ui_with_layout(room, egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.set_min_height(room.y);
        ui.label(egui::RichText::new(format!("{}: {}", chosen.name(), told(chosen.about(), s.picker.wielded))).small());
    });
    ui.separator();
    let room = egui::vec2(ui.available_width(), SPAWN_OPTIONS);
    ui.allocate_ui_with_layout(room, egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.set_min_height(room.y);
        spawn_options(ui, s, chosen);
    });
    if let Some((note, _)) = &s.note {
        ui.colored_label(egui::Color32::from_rgb(255, 130, 110), note);
    }
    ui.separator();
    ui.horizontal(|ui| {
        let total: usize = s.counts.iter().sum();
        if ui.add_enabled(total > 0, egui::Button::new(format!("Remove spawned ({total})"))).clicked() {
            s.clear = true;
        }
        if ui.add_enabled(!s.history.is_empty(), egui::Button::new(worded("Undo ({undo})"))).clicked() {
            s.undo = true;
        }
        if ui.button(worded(if s.picker.wielded { "Close ({alt})" } else { "Close ({spawn_menu})" })).clicked() {
            (game.spawn_menu, game.spawn_aside) = (false, false);
        }
    });
    // (As high whatever it says: the window stays put as it's left aside.)
    let room = egui::vec2(ui.available_width(), 3.0 * ui.text_style_height(&egui::TextStyle::Small));
    ui.allocate_ui_with_layout(room, egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.set_min_height(room.y);
        ui.label(egui::RichText::new(told(hint, s.picker.wielded)).small().weak());
    });
}

/// `text` with its keys named ([`worded`]): with the spawn tool in hand
/// (`wielded`), what's said of right click is said of the tool's trigger,
/// which does it then.
fn told(text: &str, wielded: bool) -> String {
    if wielded { worded(&text.replace("{alt}", "{fire}").replace("{Alt}", "{Fire}")) } else { worded(text) }
}

/// Whether the pointer's over one of egui's windows (or anything else of
/// its that takes clicks: not the HUD, nor the background egui paints the
/// whole screen in), or busy with one (dragging a slider out past its
/// edge): a click there isn't on the world.
pub fn over_a_window(ctx: &egui::Context) -> bool {
    let over = ctx.pointer_interact_pos().and_then(|at| ctx.layer_id_at(at)).is_some_and(|layer| layer.order != egui::Order::Background);
    over || ctx.egui_is_using_pointer()
}

/// The spawn menu's window (its id), its width, the rows of buttons it
/// always has room for, how high each is and its picture, and how high its
/// options are at least.
pub const SPAWN_MENU: &str = "spawn menu";
const SPAWN_WIDTH: f32 = 520.0;
const SPAWN_ROWS: usize = 4;
const TILE: f32 = 70.0;
const PICTURE: f32 = 48.0;
const SPAWN_OPTIONS: f32 = 150.0;
/// What "drag to size" does, for the tools that have it.
const DRAG_TO_SIZE: &str = "Hold {alt} and drag over the ground (or a roof): it goes from where the button went down to where it's let go, across \
                            for how wide (w) and away for how long (l); as high as the slider has it. A room against a wall: along the wall and out \
                            from it. A doorway or a window: along its wall and up it. A click without dragging is as the sliders have it";

/// The stuffs to pick from, for a shape or something built of them.
fn made_of(ui: &mut egui::Ui, s: &mut SpawnSettings) {
    row(ui, "Made of", |ui| {
        ui.horizontal_wrapped(|ui| {
            for stuff in Stuff::ALL {
                let tip = format!("{:.0} kg/m³, grip {:.2}, bounce {:.2}", stuff.density(), stuff.friction(), stuff.bounce());
                ui.selectable_value(&mut s.stuff, stuff, stuff.name()).on_hover_text(tip);
            }
        });
    });
}

/// What the pieces' options say of working them in hand.
const WORKED: &str = "With the spawn tool in hand: {build_higher} and {build_lower} raise and lower it, {build_turn} turns it, {build_grid} is for the magnet and the grid, {build_copy} copies what's there.";

/// What it's made of.
fn walls_of(ui: &mut egui::Ui, s: &mut SpawnSettings) {
    use crate::procedural::additions::{MATS, mat_name};
    row(ui, "Made of", |ui| {
        ui.horizontal_wrapped(|ui| {
            for mat in MATS {
                ui.selectable_value(&mut s.mat, mat, mat_name(mat));
            }
        });
    });
}

/// How what's put up is put: how high, how far round, and what it's lined
/// up with.
fn put_options(ui: &mut egui::Ui, s: &mut SpawnSettings, drags: bool) {
    row(ui, "Placed", |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().slider_width = 70.0;
            ui.add(egui::Slider::new(&mut s.lift, -4.0..=30.0).text("lift").fixed_decimals(2)).on_hover_text("How far above where the crosshair points (below, under zero)");
            let mut round = s.turn.to_degrees();
            if ui.add(egui::Slider::new(&mut round, 0.0..=345.0).step_by(15.0).text("turned").suffix("°").fixed_decimals(0)).on_hover_text("How far round from square to the view").changed() {
                s.turn = round.to_radians();
            }
        });
    });
    row(ui, "", |ui| {
        ui.horizontal(|ui| {
            ui.checkbox(&mut s.magnet, "magnet").on_hover_text("Drawn to the pieces already up: square to them, flush with their edges, up against them");
            ui.checkbox(&mut s.snap, "grid align").on_hover_text("Turned to the nearest eighth of a turn, on a grid of half metres: so pieces line up");
            if drags {
                ui.checkbox(&mut s.drag, "drag to size").on_hover_text(told(DRAG_TO_SIZE, s.picker.wielded));
            }
        });
    });
}

/// The player's own blueprints: the one copied, to be kept by a name; and
/// those kept, to be taken out again or thrown away.
fn blueprint_options(ui: &mut egui::Ui, s: &mut SpawnSettings) {
    row(ui, "Copied", |ui| {
        ui.horizontal(|ui| {
            let n = s.blueprint.len();
            ui.label(egui::RichText::new(match n { 0 => "nothing yet".to_string(), 1 => "1 piece".to_string(), n => format!("{n} pieces") }).weak());
            let named = ui.add_enabled(n > 0, egui::TextEdit::singleline(&mut s.naming).hint_text("name").desired_width(130.0).char_limit(crate::edit::hand::Library::NAME));
            let entered = named.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if ui.add_enabled(n > 0 && !s.naming.trim().is_empty(), egui::Button::new("Keep")).on_hover_text("Kept by that name from one time you play to the next").clicked() || entered && n > 0 {
                let said = s.library.keep(&s.naming, s.blueprint.clone());
                s.note = Some((said, 2.0));
            }
        });
    });
    if s.library.kept.is_empty() {
        return;
    }
    row(ui, "Kept", |ui| {
        ui.horizontal_wrapped(|ui| {
            let (mut taken, mut thrown) = (None, None);
            for (k, (name, plans)) in s.library.kept.iter().enumerate() {
                ui.spacing_mut().item_spacing.x = 2.0;
                let one = ui.selectable_label(Arc::ptr_eq(plans, &s.blueprint), name).on_hover_text(format!("{} pieces: take it out, to put up", plans.len()));
                if one.clicked() {
                    taken = Some(k);
                }
                if ui.small_button("×").on_hover_text(format!("Throw “{name}” away")).clicked() {
                    thrown = Some(k);
                }
                ui.add_space(6.0);
            }
            if let Some(k) = taken {
                (s.naming, s.blueprint) = s.library.kept[k].clone();
                s.copied = s.copied.wrapping_add(1);
            }
            if let Some(k) = thrown {
                s.library.drop(k);
            }
        });
    });
}

/// The options that go with `kind`: the Spawn button and how many, for all
/// but the tools (one at a time, for what's built and put up); a crate's
/// size; a centipede's segments; a creature's side, and what it carries if
/// it carries anything; a shape's stuff and the sizes it uses; a joint's
/// own; a structure's stuff and how much of it; a piece of the world's
/// look, size and place; a brush's reach and strength.
fn spawn_options(ui: &mut egui::Ui, s: &mut SpawnSettings, kind: Spawnable) {
    let mut note = None;
    if !kind.tool() {
        ui.horizontal(|ui| {
            let spawn = egui::Button::new(egui::RichText::new("Spawn").strong()).min_size([96.0, 26.0].into());
            if ui.add(spawn).on_hover_text("Put it where the crosshair points (a double click on it does too)").clicked() {
                s.spawn_chosen();
            }
            if !kind.single() {
                ui.add(egui::Slider::new(&mut s.count, 1..=crate::spawn::MOST).text("at a time").logarithmic(true));
            }
        });
        ui.add_space(2.0);
    }
    egui::Grid::new("spawn_options").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
        match kind {
            Spawnable::Cube => {
                row(ui, "Size", |ui| {
                    ui.horizontal(|ui| {
                        ui.add(egui::Slider::new(&mut s.cube_size, 0.25..=3.0).suffix(" m").fixed_decimals(2));
                        ui.label(egui::RichText::new(format!("{:.0} kg", DENSITY * s.cube_size.powi(3))).weak());
                    });
                });
            }
            Spawnable::Creature(species) => {
                if species == Species::Centipede {
                    row(ui, "Segments", |ui| {
                        ui.add(egui::Slider::new(&mut s.length, 1..=30).text("long"));
                    });
                }
                if species == Species::Stalker {
                    row(ui, "Body", |ui| {
                        ui.horizontal(|ui| {
                            for plan in enemies::Plan::ALL {
                                let tip = match plan {
                                    enemies::Plan::Upright => "A walker's body, upright on its legs",
                                    enemies::Plan::Arachnid => "A spider's: low and level between its legs, its head in front",
                                    enemies::Plan::Halfway => "One thin body between a spider's and a walker's torso, leaning up and forward, with a walker's head on the front of it",
                                };
                                ui.selectable_value(&mut s.body, plan, plan.name()).on_hover_text(tip);
                            }
                        });
                    });
                    row(ui, "Leg span", |ui| {
                        let (least, most) = enemies::LEG_SPAN;
                        ui.add(egui::Slider::new(&mut s.leg_span, least..=most).prefix("×").custom_formatter(|v, _| format!("{v:.2}")))
                            .on_hover_text("How long its legs are, against how long each would have been (they're never two alike): short ones let its body down, long ones stand wide and reach far");
                    });
                }
                if species.fights() {
                    row(ui, "Side", |ui| {
                        ui.horizontal(|ui| {
                            for side in Side::ALL {
                                let tip = match side {
                                    Side::Enemy => "Goes after you and your allies",
                                    Side::Ally => "Goes after the enemies, and keeps near you when there are none about",
                                    _ => "In a colour of its own: goes after anyone, you, enemies, allies and the rest",
                                };
                                ui.selectable_value(&mut s.side, side, side.name()).on_hover_text(tip);
                            }
                        });
                    });
                } else {
                    note = Some("Wildlife is on nobody's side.");
                }
                if species.can_carry() {
                    row(ui, "Carrying", |ui| {
                        let shown = if s.weapon == Weapon::Empty { "Nothing" } else { s.weapon.name() };
                        egui::ComboBox::from_id_salt("carrying").selected_text(shown).show_ui(ui, |ui| {
                            for w in Weapon::ALL.into_iter().filter(|w| !matches!(w, Weapon::Gravity | Weapon::Chain | Weapon::Charges | Weapon::Spawner)) {
                                ui.selectable_value(&mut s.weapon, w, if w == Weapon::Empty { "Nothing" } else { w.name() });
                            }
                        });
                    });
                    note = Some("They keep their distance to shoot or throw what they carry, or swing a sword or a hammer up close (ghosts carry energy balls if nothing's picked).");
                }
            }
            Spawnable::Prop(shape) => {
                made_of(ui, s);
                use crate::spawn::PropKind;
                if matches!(shape, PropKind::Box | PropKind::Ramp) {
                    row(ui, "Size", |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().slider_width = 70.0;
                            for (k, axis) in ["w", "h", "l"].iter().enumerate() {
                                ui.add(egui::Slider::new(&mut s.size[k], 0.05..=8.0).prefix(*axis).fixed_decimals(2).logarithmic(true));
                            }
                        });
                    });
                }
                if matches!(shape, PropKind::Ball | PropKind::Capsule | PropKind::Cylinder | PropKind::Cone | PropKind::Wheel) {
                    row(ui, "Radius", |ui| {
                        ui.add(egui::Slider::new(&mut s.radius, 0.05..=4.0).suffix(" m").logarithmic(true));
                    });
                }
                if matches!(shape, PropKind::Capsule | PropKind::Cylinder | PropKind::Cone | PropKind::Plank) {
                    row(ui, "Length", |ui| {
                        ui.add(egui::Slider::new(&mut s.long, 0.1..=12.0).suffix(" m").logarithmic(true));
                    });
                }
                let weight = s.shape(kind).volume() * s.stuff(kind).density();
                row(ui, "", |ui| {
                    ui.label(egui::RichText::new(format!("{:.1} kg", weight)).weak());
                });
            }
            Spawnable::Joint(joint) => {
                let j = &mut s.joints;
                match joint {
                    Joint::Motor => {
                        row(ui, "Speed", |ui| {
                            ui.add(egui::Slider::new(&mut j.motor_speed, -30.0..=30.0).suffix(" rad/s"));
                        });
                        row(ui, "Force", |ui| {
                            ui.add(egui::Slider::new(&mut j.motor_force, 10.0..=100_000.0).suffix(" N·m").logarithmic(true));
                        });
                    }
                    Joint::Spring => {
                        row(ui, "Stiffness", |ui| {
                            ui.add(egui::Slider::new(&mut j.stiffness, 1.0..=50_000.0).suffix(" N/m").logarithmic(true));
                        });
                        row(ui, "Damping", |ui| {
                            ui.add(egui::Slider::new(&mut j.damping, 0.0..=2000.0).suffix(" N·s/m"));
                        });
                    }
                    Joint::Slider => {
                        row(ui, "Travel", |ui| {
                            ui.add(egui::Slider::new(&mut j.slide, 0.05..=20.0).suffix(" m").text("either way").logarithmic(true));
                        });
                    }
                    _ => {}
                }
                note = Some(
                    "Pick it, close the menu, {alt} the first thing, then the second (or a wall or the floor, to hold \
                     it to the world). Hinges, motors and ball joints put the first against the second, face to face.",
                );
            }
            Spawnable::Unjoin => note = Some("{Alt} a thing to take off every joint holding it."),
            Spawnable::Remove => note = Some("{Alt} a thing to take it out of the world: a prop, a creature, a vehicle, a pickup, a warp (its pair goes with it)."),
            Spawnable::Structure(structure) => {
                use crate::spawn::Structure;
                made_of(ui, s);
                // How much of it, then how big each piece is.
                let (counted, each) = match structure {
                    Structure::Tower => (Some(("across", 1..=6)), "Blocks"),
                    Structure::PlankTower => (None, "Planks"),
                    Structure::BrickTower => (Some(("a side", 2..=8)), "Bricks"),
                    Structure::BrickWall => (Some(("long", 2..=20)), "Bricks"),
                    Structure::Pyramid | Structure::Triangle => (Some(("rows", 1..=12)), "Blocks"),
                    Structure::Pendulums => (Some(("balls", 1..=12)), "Balls"),
                    Structure::Dominoes => (None, "Each"),
                    Structure::Heap => (None, "Crates"),
                    Structure::Bridge => (None, ""),
                };
                let stands = matches!(structure, Structure::Tower | Structure::PlankTower | Structure::BrickTower | Structure::BrickWall);
                row(ui, "Size", |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().slider_width = 80.0;
                        if let Some((what, range)) = counted {
                            ui.add(egui::Slider::new(&mut s.wide, range).text(what));
                        }
                        if stands {
                            ui.add(egui::Slider::new(&mut s.high, 1..=40).text(if structure == Structure::PlankTower { "layers" } else { "high" }));
                        }
                        match structure {
                            Structure::Dominoes => ui.add(egui::Slider::new(&mut s.many, 2..=200).text("dominoes").logarithmic(true)),
                            Structure::Heap => ui.add(egui::Slider::new(&mut s.many, 2..=200).text("crates").logarithmic(true)),
                            Structure::Bridge => ui.add(egui::Slider::new(&mut s.deck, 0.4..=6.0).suffix(" m").text("wide").fixed_decimals(1)),
                            _ => ui.label(""),
                        };
                    });
                });
                if structure != Structure::Bridge {
                    row(ui, each, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().slider_width = 80.0;
                            let what = match structure {
                                Structure::PlankTower => "wide",
                                Structure::BrickTower | Structure::BrickWall => "long",
                                Structure::Dominoes => "high",
                                _ => "across",
                            };
                            ui.add(egui::Slider::new(&mut s.block, 0.2..=2.0).suffix(" m").text(what).fixed_decimals(2).logarithmic(true));
                            if structure == Structure::Pendulums {
                                ui.add(egui::Slider::new(&mut s.long, 0.3..=12.0).suffix(" m").text("ropes").logarithmic(true));
                            }
                        });
                    });
                }
                if structure == Structure::Bridge {
                    note = Some("Pick it, close the menu, {alt} where it starts (the edge of a gap), then where it's to reach.");
                } else {
                    let built = structure.build(s, Vec3::ZERO, 0.0, &mut crate::maze::Rng::new(1));
                    let weight: f32 = built.pieces.iter().map(|p| p.shape.volume() * p.stuff.density()).sum();
                    row(ui, "", |ui| {
                        ui.label(egui::RichText::new(format!("{} pieces, {:.0} kg", built.pieces.len(), weight)).weak());
                    });
                }
            }
            Spawnable::Addition(piece) => {
                walls_of(ui, s);
                row(ui, "Size", |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().slider_width = 70.0;
                        let has = [true, piece.has_height(), piece.has_length()];
                        for (k, axis) in ["w", "h", "l"].iter().enumerate().filter(|(k, _)| has[*k]) {
                            ui.add(egui::Slider::new(&mut s.span[k], 0.25..=40.0).prefix(*axis).fixed_decimals(2).logarithmic(true));
                        }
                        if piece.has_thickness() {
                            ui.add(egui::Slider::new(&mut s.thick, 0.05..=3.0).text("thick").fixed_decimals(2).logarithmic(true));
                        }
                    });
                });
                put_options(ui, s, true);
                note = Some(WORKED);
            }
            Spawnable::Kit(_) => {
                walls_of(ui, s);
                put_options(ui, s, false);
                note = Some(WORKED);
            }
            Spawnable::Blueprint => {
                blueprint_options(ui, s);
                put_options(ui, s, false);
                note = Some("With a building tool in hand, {sprint} and {build_copy} at anything you've built copies all of it that's joined, to put up again here.");
            }
            Spawnable::Paint => {
                walls_of(ui, s);
                note = Some("{Alt} a piece you've put up to make it of this ({sprint}: everything joined to it). In hand, {build_higher} and {build_lower} go through them, and {build_copy} takes a piece's.");
            }
            Spawnable::Move => {
                put_options(ui, s, false);
                note = Some("{Alt} a piece you've put up to pick it up ({sprint}: with everything joined to it), then where it's to go. {undo} puts it back.");
            }
            Spawnable::Mend => note = Some("{Alt} a piece or a building with holes in it to make it whole again ({sprint}: everything joined to it)."),
            Spawnable::Erase => note = Some("{Alt} a piece you've put up to take it down ({sprint}: everything joined to it). {undo} puts it back."),
            Spawnable::Fit(tool) => {
                if tool != crate::rooms::Fit::Remove {
                    row(ui, "Placed", |ui| {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut s.snap, "grid align").on_hover_text(
                                "On a grid of half metres, in the building's own frame (a new building is square to the world's): rooms' corners and \
                                 heights, walls across them; doorways' and windows' edges, to the quarter metre",
                            );
                            if kind.drags() {
                                ui.checkbox(&mut s.drag, "drag to size").on_hover_text(told(DRAG_TO_SIZE, s.picker.wielded));
                            }
                        });
                    });
                }
                if tool == crate::rooms::Fit::Room {
                    use crate::procedural::additions::{MATS, mat_name};
                    row(ui, "Size", |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().slider_width = 70.0;
                            for (k, axis) in ["w", "h", "l"].iter().enumerate() {
                                ui.add(egui::Slider::new(&mut s.span[k], 1.5..=40.0).prefix(*axis).fixed_decimals(2).logarithmic(true));
                            }
                        });
                    });
                    row(ui, "Walls of", |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for mat in MATS.into_iter().filter(|m| *m != crate::procedural::Mat::Glass) {
                                ui.selectable_value(&mut s.mat, mat, mat_name(mat));
                            }
                        });
                    });
                    note = Some(
                        "Pick it, close the menu, and {alt}: an outside wall, for a room against it (as high as the one it's built \
                         onto); a roof, for a room on top; open ground, for a room on its own, of the walls picked. Or hold the button and \
                         drag over the ground: across for how wide (w), away for how long (l). Z takes it back.",
                    );
                } else {
                    note = Some("Pick it, close the menu, and {alt} where the crosshair shows what it would do. {undo} takes it back.");
                }
            }
            Spawnable::Brush(_) | Spawnable::Cut => {
                use crate::spawn::Hole;
                let cut = kind == Spawnable::Cut;
                if cut {
                    row(ui, "Shape", |ui| {
                        ui.horizontal(|ui| {
                            for hole in Hole::ALL {
                                ui.selectable_value(&mut s.hole, hole, hole.name());
                            }
                            // (Those most wanted, a click away.)
                            ui.separator();
                            for (name, size) in [("Doorway", Vec3::new(1.2, 2.1, 1.0)), ("Window", Vec3::new(1.2, 1.0, 1.0)), ("Gateway", Vec3::new(4.0, 3.5, 1.0))] {
                                if ui.small_button(name).clicked() {
                                    (s.hole, s.opening, s.through) = (Hole::Block, size, true);
                                }
                            }
                        });
                    });
                }
                if cut && s.hole != Hole::Ball {
                    row(ui, "Size", |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().slider_width = 80.0;
                            for (k, what) in ["w", "h"].iter().enumerate() {
                                ui.add(egui::Slider::new(&mut s.opening[k], 0.2..=20.0).suffix(" m").text(*what).logarithmic(true));
                            }
                        });
                    });
                    row(ui, "Depth", |ui| {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut s.through, "Right through");
                            ui.add_enabled(!s.through, egui::Slider::new(&mut s.opening.z, 0.1..=20.0).suffix(" m").logarithmic(true));
                        });
                    });
                    row(ui, "", |ui| {
                        ui.checkbox(&mut s.snap, "Grid align");
                    });
                } else {
                    row(ui, if cut { "Size" } else { "Brush" }, |ui| {
                        ui.add(egui::Slider::new(&mut s.brush, 0.5..=30.0).suffix(" m").text("reach").logarithmic(true));
                    });
                }
                if kind != Spawnable::Cut {
                    row(ui, "Strength", |ui| {
                        ui.add(egui::Slider::new(&mut s.strength, 0.5..=20.0).suffix(" m/s").logarithmic(true));
                    });
                    note = Some(
                        "Pick it, close the menu, and hold {alt} on the ground: the ring shows the brush. What stands in it \
                         moves with the ground, but for buildings with rooms, which stay as they are. Z takes back a stroke.",
                    );
                } else {
                    note = Some("Pick it, close the menu, and {alt}: what's drawn red is cut out of whatever's there. A block near the foot of a wall goes down to the floor: a doorway. {undo} puts it back.");
                }
            }
            Spawnable::Warp => {
                use crate::warps::Pair;
                // (Shown as they are, not rounded into them: a pair picked
                // that's changed whenever they do.)
                let metres = |m: f64, _| format!("{m:.2}");
                row(ui, "Size", |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().slider_width = 90.0;
                        for (k, what) in ["wide", "long"].iter().enumerate() {
                            let slider = egui::Slider::new(&mut s.pair.size[k], Pair::LEAST..=Pair::MOST).suffix(" m").text(*what).logarithmic(true);
                            ui.add(slider.custom_formatter(metres));
                        }
                    });
                });
                row(ui, "Ends", |ui| {
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut s.pair.two_way, "Two-way").on_hover_text("Off: only the first end put down can be gone into; the other only lets out");
                        ui.checkbox(&mut s.pair.frame, "Frame").on_hover_text("A small steel frame round each end: solid, and something to join things to");
                        let falls = egui::Checkbox::new(&mut s.pair.falls, "Falls like a prop");
                        ui.add_enabled(s.pair.frame, falls).on_hover_text("Framed ends fall and are knocked about as props are; else they stay where they're put (the gravity gun moves them)");
                    });
                });
                s.pair.falls &= s.pair.frame;
                row(ui, "Placed", |ui| {
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut s.lay_flat, "Lay flat").on_hover_text("On a floor or a ceiling, lying flat on it, its length away from you; else stood on it like a door");
                        ui.checkbox(&mut s.snap, "grid align").on_hover_text("Turned to the nearest eighth of a turn");
                    });
                });
                row(ui, "", |ui| {
                    ui.horizontal(|ui| {
                        if s.selected.is_some() {
                            ui.label("Changing the selected pair");
                            if ui.button("New pair").on_hover_text("Let go of it: these are for the next pair again").clicked() {
                                s.selected = None;
                            }
                        } else {
                            ui.label(told(if s.lone.is_some() { "{Alt} places the second end" } else { "{Alt} places the first end" }, s.picker.wielded));
                        }
                    });
                });
                note = Some(
                    "Pick it, close the menu, and {alt} where each end goes: on a wall, flat against it; on the ground, stood on it \
                     (or laid flat). {Alt} a warp to change its pair. {undo} takes back the last end.",
                );
            }
            _ => {}
        }
    });
    if let Some(note) = note {
        ui.label(egui::RichText::new(told(note, s.picker.wielded)).small().weak());
    }
}

fn crosshair(ctx: &egui::Context) {
    let c = ctx.content_rect().center();
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("crosshair")));
    painter.circle_filled(c, 3.0, egui::Color32::from_black_alpha(140));
    painter.circle_filled(c, 1.8, egui::Color32::from_white_alpha(220));
}

/// What each action's on, to say in a line of help: as what was last used
/// (the keyboard, a controller, a touchscreen) has it.
struct Named<'a>(&'a Controls, Device);

impl Named<'_> {
    fn key(&self, action: Action) -> String {
        self.0.key(action, self.1)
    }

    fn moving(&self) -> String {
        self.0.moving(self.1)
    }
}

/// The menu. True if "Quit" was clicked.
fn menu(ctx: &egui::Context, settings: Settings, game: &mut GameState, current: Option<&CurrentWorld>, preview: &mut MapPreview, (controls, devices): (&mut Controls, &Devices)) -> bool {
    let Settings { maze: s, player: p, enemies: e, mode, records, third_person, physics, readout, views } = settings;
    // As big as fits: pages down the side, the page beside them (scrolling
    // if it's long), the buttons always at the foot.
    // (Sized afresh every frame: egui would keep the size it first had,
    // before the window's scale was known.)
    let screen = ctx.content_rect();
    let width = (screen.width() - 40.0).clamp(420.0, MENU_WIDTH);
    let height = (screen.height() - 70.0).clamp(300.0, MENU_HEIGHT);
    let page_height = height - 112.0;
    let page_width = width - SIDEBAR - 24.0;
    // (Its frame round that, the title bar as wide.)
    let frame = egui::Frame::window(&ctx.global_style()).total_margin().sum();
    let named = Named(controls, devices.last);
    let foot = format!("{} toggles this menu. {} (fly) helps with floors and cliffs you can't climb.", named.key(Action::Menu), named.key(Action::Fly));
    egui::Window::new("Polyhedral maze")
        .id(egui::Id::new(MENU))
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .fixed_size([width + frame.x, height + frame.y])
        .show(ctx, |ui| {
            ui.set_width(width);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(SIDEBAR);
                    for tab in MenuTab::ALL {
                        if tab == MenuTab::Player || tab == MenuTab::Controls {
                            ui.add_space(6.0);
                        }
                        let name = egui::RichText::new(tab.name()).strong();
                        if ui.add(egui::Button::new(name).selected(game.menu_tab == tab).min_size([SIDEBAR, 26.0].into())).clicked() {
                            game.menu_tab = tab;
                        }
                    }
                });
                ui.separator();
                ui.vertical(|ui| {
                    ui.set_width(page_width);
                    ui.label(egui::RichText::new(game.menu_tab.name()).heading());
                    ui.add_space(2.0);
                    egui::ScrollArea::vertical().id_salt(game.menu_tab.name()).max_height(page_height).auto_shrink([false, false]).show(ui, |ui| {
                        ui.set_max_width(page_width - 14.0);
                        match game.menu_tab {
                            MenuTab::World => {
                                generation_tab(ui, s, current);
                                ui.add_space(6.0);
                                map_preview(ui, preview);
                            }
                            MenuTab::Mode => mode_page(ui, mode, records),
                            MenuTab::Player => player_page(ui, p),
                            MenuTab::Mobility => mobility_page(ui, p),
                            MenuTab::Weapons => weapons_page(ui, p),
                            MenuTab::Creatures => creatures_page(ui, e),
                            MenuTab::Vehicles => vehicles_page(ui, p),
                            MenuTab::Physics => physics_page(ui, physics, readout, s, game, mode),
                            MenuTab::Destruction => destruction_page(ui, p, (s, game, mode), current),
                            MenuTab::Camera => camera_page(ui, p, third_person),
                            MenuTab::Sky => sky_page(ui, p, current),
                            MenuTab::Effects => effects_page(ui, p, &mut game.models, views),
                            MenuTab::Controls => crate::input::editor::page(ui, controls, devices),
                        }
                    });
                });
            });
            ui.separator();
            menu_buttons(ui, game, current, (p, e, physics), mode, &foot)
        })
        .and_then(|r| r.inner)
        .unwrap_or(false)
}

/// The menu's window (its id); how wide it is at most, and its list of
/// pages.
pub const MENU: &str = "menu";
const MENU_WIDTH: f32 = 760.0;
const MENU_HEIGHT: f32 = 900.0;
const SIDEBAR: f32 = 124.0;

/// The world to make next, and what the current one is.
fn generation_tab(ui: &mut egui::Ui, s: &mut MazeSettings, current: Option<&CurrentWorld>) {
    egui::Grid::new("maze_settings").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        ui.label("Generator");
        ui.horizontal(|ui| {
            ui.selectable_value(&mut s.category, Category::Maze, "Maze");
            ui.selectable_value(&mut s.category, Category::Procedural, "Procedural");
            ui.selectable_value(&mut s.category, Category::Preset, "Preset");
        });
        ui.end_row();

        match s.category {
            Category::Procedural => procedural_settings(ui, &mut s.procedural),
            Category::Preset => {
                row(ui, "Map", |ui| {
                    ui.horizontal(|ui| {
                        for p in Preset::ALL {
                            ui.selectable_value(&mut s.preset, p, p.name());
                        }
                    });
                });
                row(ui, "Vehicles", |ui| {
                    ui.checkbox(&mut s.procedural.vehicles, "A motorcycle, a sedan, a jeep and a helicopter parked near the start");
                });
                ui.label("");
                note(ui, s.preset.about());
                ui.end_row();
                return;
            }
            Category::Maze => maze_settings(ui, s),
        }
        ui.label("Seed");
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut s.seed).speed(1.0));
            if ui.button("Random").clicked() {
                s.seed = random_seed();
            }
        });
        ui.end_row();
    });
    let Some(c) = current else { return };
    ui.separator();
    let text = match &c.level {
        Level::Maze { maze: m, polygons, .. } => format!(
            "Current: {} · {} cells · {} passages · {} dead ends\n\
             shortest solution {} cells · built in {:.0} ms\n\
             {} polygons merged into {} · {} triangles · {} vertices",
            c.settings.shape_name(),
            m.geo.cells.len(),
            m.passage_count(),
            m.dead_ends(),
            m.solution.len().saturating_sub(1),
            c.generation_ms,
            polygons.0,
            polygons.1,
            c.triangles,
            c.vertices,
        ),
        Level::Procedural(w) => format!(
            "Current: {} · {}\nshortest route {} · built in {:.0} ms · {} triangles · {} vertices",
            c.settings.shape_name(),
            w.details,
            c.route_text(),
            c.generation_ms,
            c.triangles,
            c.vertices,
        ),
    };
    ui.label(egui::RichText::new(text).small());
}

/// Generate, resume or quit (true), on any page; on the settings' pages,
/// put them all back as they were at the start (but for the weapons
/// carried). (A minigame's played from the Game mode page with it picked
/// there, where the button says so: from any other page a world's made
/// for the game mode last picked.)
fn menu_buttons(
    ui: &mut egui::Ui,
    game: &mut GameState,
    current: Option<&CurrentWorld>,
    (p, e, physics): (&mut PlayerSettings, &mut EnemySettings, &mut PhysicsSettings),
    mode: &mut ModeSettings,
    foot: &str,
) -> bool {
    let mut quit = false;
    ui.horizontal(|ui| {
        let minigame = game.menu_tab == MenuTab::Mode && mode.mode.minigame();
        let label = if minigame { format!("Play {}", mode.mode.name()) } else { "Generate".to_string() };
        let generate = ui.add(egui::Button::new(egui::RichText::new(label).strong()).min_size([110.0, 28.0].into()));
        // Enter generates from the world page (on the others it only
        // finishes typing a number).
        let enter = game.menu_tab == MenuTab::World && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if generate.clicked() || enter {
            if !minigame {
                mode.real();
            }
            game.regenerate = true;
            game.menu_open = false;
        }
        if current.is_some() && ui.add(egui::Button::new("Resume").min_size([90.0, 28.0].into())).clicked() {
            game.menu_open = false;
        }
        // (Not in a browser: the page is shut instead.)
        quit = !cfg!(target_arch = "wasm32") && ui.add(egui::Button::new("Quit").min_size([70.0, 28.0].into())).clicked();
        if game.menu_tab.settings() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let reset = ui.add(egui::Button::new("Reset settings to defaults").min_size([0.0, 28.0].into()));
                if reset.on_hover_text("Every page's settings as they were at the start (the weapons carried stay)").clicked() {
                    let (carried, weapon) = (std::mem::take(&mut p.carried), p.weapon);
                    *p = PlayerSettings { carried, weapon, ..default() };
                    *e = EnemySettings::default();
                    *physics = PhysicsSettings::default();
                }
            });
        }
    });
    if let Some(error) = &game.error {
        ui.colored_label(egui::Color32::from_rgb(255, 130, 110), error);
    }
    ui.label(egui::RichText::new(foot).small().weak());
    quit
}

fn maze_settings(ui: &mut egui::Ui, s: &mut MazeSettings) {
    ui.label("Maze");
    ui.horizontal(|ui| {
        ui.selectable_value(&mut s.dim, Dim::Two, "2D · one floor");
        ui.selectable_value(&mut s.dim, Dim::Three, "3D · many levels");
    });
    ui.end_row();

    match s.dim {
        Dim::Two => {
            ui.label("Tiling");
            egui::ComboBox::from_id_salt("tiling")
                .selected_text(s.tiling.name())
                .width(300.0)
                .show_ui(ui, |ui| {
                    for t in Tiling::ALL {
                        ui.selectable_value(&mut s.tiling, t, t.name());
                    }
                });
            ui.end_row();
            ui.label("Width");
            ui.add(egui::Slider::new(&mut s.size_2d[0], 2..=80).suffix(" cells"));
            ui.end_row();
            ui.label("Depth");
            ui.add(egui::Slider::new(&mut s.size_2d[1], 2..=80).suffix(" cells"));
            ui.end_row();
            ui.label("Cell size");
            ui.add(egui::Slider::new(&mut s.cell_size_2d, 2.0..=10.0).suffix(" m"));
            ui.end_row();
            ui.label("Wall height");
            ui.add(egui::Slider::new(&mut s.wall_height, 1.0..=10.0).suffix(" m"));
            ui.end_row();
            ui.label("");
            ui.checkbox(&mut s.ceiling, "Ceiling (dark dungeon instead of open sky)");
            ui.end_row();
        }
        Dim::Three => {
            ui.label("Cells");
            egui::ComboBox::from_id_salt("honeycomb")
                .selected_text(s.honeycomb.name())
                .width(300.0)
                .show_ui(ui, |ui| {
                    for h in Honeycomb::all() {
                        ui.selectable_value(&mut s.honeycomb, h, h.name());
                    }
                });
            ui.end_row();
            ui.label("Orientation");
            egui::ComboBox::from_id_salt("orientation")
                .selected_text(s.orientation.name())
                .width(300.0)
                .show_ui(ui, |ui| {
                    for o in Orientation::ALL {
                        ui.selectable_value(&mut s.orientation, o, o.name());
                    }
                });
            ui.end_row();
            ui.label("Width");
            ui.add(egui::Slider::new(&mut s.size_3d[0], 1..=24).suffix(" cells"));
            ui.end_row();
            ui.label("Levels");
            ui.add(egui::Slider::new(&mut s.size_3d[1], 1..=24).suffix(" cells"));
            ui.end_row();
            ui.label("Depth");
            ui.add(egui::Slider::new(&mut s.size_3d[2], 1..=24).suffix(" cells"));
            ui.end_row();
            ui.label("Cell size");
            ui.add(egui::Slider::new(&mut s.cell_size_3d, 3.0..=14.0).suffix(" m"));
            ui.end_row();
        }
    }
    ui.label("Wall thickness");
    ui.add(egui::Slider::new(&mut s.wall_fraction, 0.05..=0.45).fixed_decimals(2));
    ui.end_row();

    ui.label("Algorithm");
    egui::ComboBox::from_id_salt("algorithm")
        .selected_text(s.algorithm.name())
        .width(300.0)
        .show_ui(ui, |ui| {
            for a in Algorithm::ALL {
                ui.selectable_value(&mut s.algorithm, a, a.name());
            }
        });
    ui.end_row();
    ui.label("Loops");
    ui.add(egui::Slider::new(&mut s.braid, 0.0..=1.0).text("of dead ends removed").fixed_decimals(2));
    ui.end_row();
}

/// How the game plays: the player, the weapons, the third-person body,
/// getting about (the surfboard, the hang glider, the tools) and the
/// creatures.
/// Walking, jumping, swimming, falling, flying; health.
fn player_page(ui: &mut egui::Ui, p: &mut PlayerSettings) {
    egui::Grid::new("player_settings").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        ui.label("Walk speed");
        ui.add(egui::Slider::new(&mut p.walk_speed, 2.0..=15.0).suffix(" m/s"));
        ui.end_row();
        ui.label("Jump height");
        ui.add(egui::Slider::new(&mut p.jump_height, 0.3..=6.0).suffix(" m"));
        ui.end_row();
        ui.label("Swim speed");
        ui.add(egui::Slider::new(&mut p.swim_speed, 1.0..=10.0).suffix(" m/s"));
        ui.end_row();
        ui.label("Body shape");
        ui.horizontal(|ui| {
            for shape in BodyShape::ALL {
                ui.selectable_value(&mut p.body, shape, shape.name()).on_hover_text(shape.about());
            }
        });
        ui.end_row();
        ui.label("Step height").on_hover_text("A cylinder is lifted onto edges it walks into up to this high; a capsule rides over what its round foot will");
        let step = egui::Slider::new(&mut p.step_height, 0.0..=1.0).suffix(" m").text("a cylinder steps up onto this");
        ui.add_enabled(p.body == BodyShape::Cylinder, step);
        ui.end_row();
        ui.label("Steepest slope").on_hover_text("Slopes up to this steep are ground: walked up and stood on. Steeper, they're slid down, and not climbed");
        ui.add(egui::Slider::new(&mut p.max_slope, 5.0..=85.0).suffix("°").text("walked up"));
        ui.end_row();
        ui.label("Fall damage");
        ui.add(egui::Slider::new(&mut p.fall_damage, 0.0..=20.0).text("per metre (0: none)"));
        ui.end_row();
        ui.label("Safe fall");
        let safe = egui::Slider::new(&mut p.safe_fall, 0.0..=40.0).suffix(" m").text("falls up to this don't hurt");
        ui.add_enabled(p.fall_damage > 0.0, safe);
        ui.end_row();
        ui.label("Off the world").on_hover_text("Falling off the bottom of the world: you, creatures, props and vehicles");
        ui.horizontal(|ui| {
            for oob in crate::OutOfBounds::ALL {
                ui.selectable_value(&mut p.out_of_bounds, oob, oob.name()).on_hover_text(oob.about());
            }
        });
        ui.end_row();
        ui.label("Fly speed");
        ui.add(egui::Slider::new(&mut p.fly_speed, 2.0..=30.0).suffix(" m/s"));
        ui.end_row();
        ui.label("Health");
        ui.add(egui::Slider::new(&mut p.health, 10.0..=500.0));
        ui.end_row();
    });
}

/// The surfboard, the dash, the hang glider, the grappling hook and blink.
fn mobility_page(ui: &mut egui::Ui, p: &mut PlayerSettings) {
    ui.horizontal(|ui| {
        switch(ui, &mut p.surfboard);
        ui.label(worded("Surfboard: hold {crouch} to ride it"));
    });
    ui.horizontal(|ui| {
        switch(ui, &mut p.dash);
        ui.label("Dash: jump again in mid-air");
    });
    ui.horizontal(|ui| {
        switch(ui, &mut p.glider);
        ui.label(worded("Hang glider: {glider} opens it (and folds it); off the ground, it flies"));
    });
    ui.add_space(4.0);
    ui.label(egui::RichText::new("Surfboard").strong());
    egui::Grid::new("surfboard").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        row(ui, "Hover height", |ui| {
            ui.add(egui::Slider::new(&mut p.hover_height, 0.1..=2.0).suffix(" m"));
        });
        row(ui, "Hover spring", |ui| {
            ui.add(egui::Slider::new(&mut p.hover_bounce, 0.4..=4.0).suffix(" bounces/s").logarithmic(true));
        });
        row(ui, "Lift", |ui| {
            ui.add(egui::Slider::new(&mut p.board_lift, 0.0..=0.95).text("× gravity").fixed_decimals(2));
        });
        row(ui, "Top speed", |ui| {
            ui.add(egui::Slider::new(&mut p.board_speed, 4.0..=40.0).suffix(" m/s"));
        });
        row(ui, "Thrust", |ui| {
            ui.add(egui::Slider::new(&mut p.board_thrust, 2.0..=100.0).suffix(" m/s²").logarithmic(true));
        });
        row(ui, "Friction", |ui| {
            ui.add(egui::Slider::new(&mut p.board_friction, 0.0..=20.0).suffix(" m/s²"));
        });
    });
    ui.label(
        egui::RichText::new(worded(
            "{Sprint} boosts. Looking up or down while going forwards lifts or lowers the board, never by as much as \
             gravity.",
        ))
        .small()
        .weak(),
    );
    ui.add_space(4.0);
    ui.label(egui::RichText::new("Dash").strong());
    egui::Grid::new("dash").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        row(ui, "Which way", |ui| {
            ui.horizontal(|ui| {
                for d in DashMode::ALL {
                    ui.selectable_value(&mut p.dash_mode, d, d.name()).on_hover_text(worded(d.about()));
                }
            });
        });
        row(ui, "Speed", |ui| {
            ui.add(egui::Slider::new(&mut p.dash_speed, 4.0..=60.0).suffix(" m/s"));
        });
        row(ui, "Time", |ui| {
            ui.add(egui::Slider::new(&mut p.dash_time, 0.05..=1.0).suffix(" s"));
        });
        row(ui, "Cooldown", |ui| {
            ui.add(egui::Slider::new(&mut p.dash_cooldown, 0.0..=3.0).suffix(" s").text("from one dash's start to the next"));
        });
    });
    ui.label(egui::RichText::new(format!("With the dash on, a jump in mid-air dashes, on the board or not: {}.", worded(&p.dash_mode.about().to_lowercase()))).small().weak());
    ui.add_space(4.0);
    ui.label(egui::RichText::new("Hang glider").strong());
    egui::Grid::new("glider").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        row(ui, "Glide ratio", |ui| {
            ui.add(egui::Slider::new(&mut p.glide_ratio, 5.0..=20.0).suffix(" : 1").text("metres on for each one down, at best"));
        });
        row(ui, "Wing", |ui| {
            ui.add(egui::Slider::new(&mut p.wing_area, 6.0..=30.0).suffix(" m²").text("bigger flies slower").logarithmic(true));
        });
        row(ui, "Bank", |ui| {
            ui.add(egui::Slider::new(&mut p.bank, 10.0..=70.0).suffix("°").text("at most, turning"));
        });
    });
    ui.label(
        egui::RichText::new(
            "It flies where you look: it banks to turn that way (A and D bank it further), and looking at the \
             horizon is its best glide. Look down to dive and pick up speed, up to climb on what speed you \
             have: too slow, or the nose too high, and it stalls. W noses it down, S up. Run off a drop with it \
             open to take off; it can't lift you off the flat.",
        )
        .small()
        .weak(),
    );
    ui.add_space(4.0);
    ui.label(egui::RichText::new("Grappling hook and blink (spawn menu tools)").strong());
    egui::Grid::new("tools").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        row(ui, "Hook reach", |ui| {
            ui.add(egui::Slider::new(&mut p.grapple_reach, 10.0..=200.0).suffix(" m").logarithmic(true));
        });
        row(ui, "Throw speed", |ui| {
            ui.add(egui::Slider::new(&mut p.grapple_speed, 10.0..=400.0).suffix(" m/s").text("of the hook, flying out").logarithmic(true));
        });
        row(ui, "Reel speed", |ui| {
            ui.add(egui::Slider::new(&mut p.reel_speed, 0.0..=40.0).suffix(" m/s").text("0: just hang on, and swing"));
        });
        row(ui, "Shortest rope", |ui| {
            ui.add(egui::Slider::new(&mut p.grapple_min, 0.5..=30.0).suffix(" m").text("reeled in no shorter").logarithmic(true));
        });
        row(ui, "Blink reach", |ui| {
            ui.add(egui::Slider::new(&mut p.blink_reach, 5.0..=100.0).suffix(" m").logarithmic(true));
        });
    });
    ui.label(egui::RichText::new("Thrown from a vehicle's seat, the hook reels the vehicle in.").small().weak());
}

/// What's carried and in hand, ammunition, each weapon.
fn weapons_page(ui: &mut egui::Ui, p: &mut PlayerSettings) {
    ui.horizontal_wrapped(|ui| {
        ui.label("Carried");
        for w in Weapon::ALL.into_iter().skip(1) {
            let mut on = p.carries(w);
            if ui.checkbox(&mut on, w.short()).on_hover_text(format!("{}: {}", w.name(), worded(w.about()))).changed() {
                if on {
                    p.give(w);
                } else {
                    p.drop_weapon(w);
                }
            }
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("In hand");
        let carried: Vec<Weapon> = p.slots().collect();
        for w in carried {
            ui.selectable_value(&mut p.weapon, w, w.short()).on_hover_text(format!("{}: {}", w.name(), worded(w.about())));
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("The spawn tool's menu is a");
        for look in Look::ALL {
            ui.selectable_value(&mut p.spawn_look, look, look.name()).on_hover_text(worded(look.about()));
        }
    });
    ui.label(
        egui::RichText::new(format!(
            "(the scroll wheel and the number keys change it, among those carried, in the order they were picked up; \
             walking over one spawned from the menu picks it up, at most {}; Y drops the one in hand)",
            crate::CARRY
        ))
            .small()
            .weak(),
    );
    ui.add_space(4.0);
    egui::Grid::new("weapon_settings").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        ui.label(egui::RichText::new("Ammunition").strong());
        ui.end_row();
        row(ui, "", |ui| {
            ui.checkbox(&mut p.unlimited_ammo, "Never runs out");
        });
        row(ui, "Reloading", |ui| {
            ui.horizontal(|ui| {
                switch(ui, &mut p.reloading);
                ui.label("guns and launchers fire from a clip; R reloads")
                    .on_hover_text("Pistol 12, machine gun 40, shotgun 6 (a shell at a time), railgun 4, rockets 4, grenades 6");
            });
        });
        row(ui, "Headshots", |ui| {
            ui.add(egui::Slider::new(&mut p.headshot, 1.0..=5.0).suffix("×").text("the damage, through a creature's head"));
        });
        row(ui, "Friendly fire", |ui| {
            ui.horizontal(|ui| {
                switch(ui, &mut p.friendly_fire);
                ui.label("shots, blasts and blades hurt their own side too").on_hover_text(
                    "Yours and your allies' hurt each other, enemies' hurt other enemies. Off, they hurt only the other sides \
                     (and the wildlife). Those hurt by their own side don't turn on them",
                );
            });
        });
        row(ui, "Boxes", |ui| {
            ui.add(egui::Slider::new(&mut p.pickups, 0..=100).text("of it and of health, in the next world"));
        });
        ui.label(egui::RichText::new("Pistol").strong());
        ui.end_row();
        row(ui, "Damage", |ui| {
            ui.add(egui::Slider::new(&mut p.gun_damage, 5.0..=100.0).text("per shot"));
        });
        row(ui, "Fire rate", |ui| {
            ui.add(egui::Slider::new(&mut p.fire_rate, 0.5..=15.0).suffix(" shots/s"));
        });
        ui.label(egui::RichText::new("Javelin").strong());
        ui.end_row();
        row(ui, "Throw speed", |ui| {
            ui.add(egui::Slider::new(&mut p.javelin_speed, 5.0..=80.0).suffix(" m/s"));
        });
        row(ui, "Fall", |ui| {
            ui.add(egui::Slider::new(&mut p.javelin_gravity, 0.0..=40.0).suffix(" m/s²").text("gravity on it"));
        });
        row(ui, "Damage", |ui| {
            ui.add(egui::Slider::new(&mut p.javelin_damage, 5.0..=300.0).text("per hit"));
        });
        row(ui, "Reload", |ui| {
            ui.add(egui::Slider::new(&mut p.javelin_reload, 0.1..=3.0).suffix(" s"));
        });
        row(ui, "Ride acceleration", |ui| {
            ui.add(egui::Slider::new(&mut p.ride_accel, -40.0..=40.0).suffix(" m/s²").text("below 0 slows"));
        });
        row(ui, "", |ui| {
            ui.checkbox(&mut p.javelin_guide, "Show where it (or a drawn arrow) will fly");
        });
        ui.label(egui::RichText::new("Energy balls").strong());
        ui.end_row();
        row(ui, "One every", |ui| {
            ui.add(egui::Slider::new(&mut p.energy_interval, 0.1..=5.0).suffix(" s").text("while in hand"));
        });
        row(ui, "Most", |ui| {
            ui.add(egui::Slider::new(&mut p.energy_max, 1..=30).text("balls, out ones counted"));
        });
        row(ui, "Speed", |ui| {
            ui.add(egui::Slider::new(&mut p.energy_speed, 5.0..=80.0).suffix(" m/s"));
        });
        row(ui, "Damage", |ui| {
            ui.add(egui::Slider::new(&mut p.energy_damage, 5.0..=200.0).text("per ball"));
        });
        ui.label(egui::RichText::new("Shotgun, machine gun, railgun").strong());
        ui.end_row();
        row(ui, "Shotgun", |ui| {
            let pellets = format!("for each of its {} pellets", crate::combat::PELLETS);
            ui.add(egui::Slider::new(&mut p.shotgun_damage, 1.0..=40.0).text(pellets));
        });
        row(ui, "Machine gun", |ui| {
            ui.add(egui::Slider::new(&mut p.smg_damage, 1.0..=40.0).text("per bullet"));
        });
        row(ui, "Railgun", |ui| {
            ui.add(egui::Slider::new(&mut p.rail_damage, 20.0..=500.0).text("for each one in line"));
        });
        row(ui, "Railgun kick", |ui| {
            ui.add(egui::Slider::new(&mut p.rail_kick, 0.0..=30.0).suffix(" m/s").text("shoves you back (0: none)"));
        });
        ui.label(egui::RichText::new("Rockets, grenades and charges").strong());
        ui.end_row();
        row(ui, "Rocket", |ui| {
            ui.add(egui::Slider::new(&mut p.rocket_damage, 10.0..=400.0).text("at the middle of its blast"));
        });
        row(ui, "Grenade", |ui| {
            ui.add(egui::Slider::new(&mut p.grenade_damage, 10.0..=400.0).text("at the middle of its blast"));
        });
        row(ui, "Demolition charge", |ui| {
            ui.add(egui::Slider::new(&mut p.charge_damage, 10.0..=400.0).text("at the middle of its blast"));
        });
        row(ui, "Blast", |ui| {
            ui.add(egui::Slider::new(&mut p.blast_push, 0.0..=40.0).suffix(" m/s").text("throws what's by it"));
        });
        row(ui, "Your own", |ui| {
            ui.add(egui::Slider::new(&mut p.self_damage, 0.0..=1.0).text("of the hurt, to you").fixed_decimals(2));
        });
        ui.label(egui::RichText::new("Sword and hammer").strong());
        ui.end_row();
        row(ui, "Damage", |ui| {
            ui.add(egui::Slider::new(&mut p.sword_damage, 5.0..=300.0).text("for each one cut"))
                .on_hover_text(format!("The hammer's slower, and hurts {}× as much.", crate::sword::HAMMER_HURTS));
        });
        row(ui, "Swing radius", |ui| {
            ui.add(egui::Slider::new(&mut p.sword_reach, 1.2..=5.0).suffix(" m").text("how far it reaches"));
        });
        row(ui, "Swing width", |ui| {
            ui.add(egui::Slider::new(&mut p.sword_arc, 20.0..=170.0).suffix("°").text("to either side").fixed_decimals(0));
        });
        row(ui, "Hammer knockback", |ui| {
            ui.add(egui::Slider::new(&mut p.hammer_knock, 1.0..=50.0).suffix("×").text("the sword's").logarithmic(true));
        });
        ui.label(egui::RichText::new("Bow").strong());
        ui.end_row();
        row(ui, "Arrow speed", |ui| {
            ui.add(egui::Slider::new(&mut p.bow_speed, 15.0..=150.0).suffix(" m/s").text("drawn all the way"));
        });
        row(ui, "Damage", |ui| {
            ui.add(egui::Slider::new(&mut p.bow_damage, 5.0..=400.0).text("drawn all the way"));
        });
        row(ui, "Draw time", |ui| {
            ui.add(egui::Slider::new(&mut p.bow_draw, 0.1..=3.0).suffix(" s").text("to draw it all the way"));
        });
        ui.label(egui::RichText::new("Gravity gun").strong());
        ui.end_row();
        row(ui, "Reach", |ui| {
            ui.horizontal(|ui| {
                let reach = egui::Slider::new(&mut p.gravity_reach, 5.0..=200.0).suffix(" m").logarithmic(true);
                ui.add_enabled(!p.gravity_unlimited_reach, reach);
                ui.checkbox(&mut p.gravity_unlimited_reach, "Unlimited");
            });
        });
        row(ui, "Strength", |ui| {
            ui.horizontal(|ui| {
                let strength = egui::Slider::new(&mut p.gravity_strength, 30.0..=5000.0).suffix(" kg").text("at full speed").logarithmic(true);
                ui.add_enabled(!p.gravity_unlimited_strength, strength);
                ui.checkbox(&mut p.gravity_unlimited_strength, "Unlimited");
            });
        });
        ui.label(egui::RichText::new("Ball and chain cannon").strong());
        ui.end_row();
        row(ui, "Ball size", |ui| {
            let heft = crate::chain::heft(p.chain_ball);
            let (least, most) = crate::chain::SIZES;
            ui.add(egui::Slider::new(&mut p.chain_ball, least..=most).suffix(" m").text(format!("across: iron, {heft:.0} kg")).logarithmic(true));
        });
        row(ui, "Chain length", |ui| {
            ui.add(egui::Slider::new(&mut p.chain_length, 2.0..=100.0).suffix(" m").logarithmic(true));
        });
        row(ui, "Retraction speed", |ui| {
            ui.add(egui::Slider::new(&mut p.chain_reel, 1.0..=60.0).suffix(" m/s").text(worded("{alt} winds it in")).logarithmic(true));
        });
        row(ui, "Retraction", |ui| {
            ui.horizontal(|ui| {
                use crate::chain::Retract;
                for way in Retract::ALL {
                    ui.radio_value(&mut p.chain_retract, way, way.name()).on_hover_text(way.about());
                }
            });
        });
    });
    ui.label(
        egui::RichText::new(worded(
            "{Fire} throws it: it runs through enemies and sticks where it lands. Holding {alt} \
             rides one along that same arc, starting at its throw speed and speeding up by the ride \
             acceleration (or slowing down, below zero). Let go and you fly on, and so does the javelin.\n\
             Energy balls gather round you while they're in hand. Left click throws the one in front (hold \
             it to keep throwing): it stops at the first one it hits, and is spent on them; at a wall or the \
             end of its flight it waits. {Alt} calls back all that are out, through walls, and they \
             hit whoever is in their way home.\n\
             A rocket at your own feet throws you into the air (a jump as it goes off, higher): that's the \
             blast's throw; it hurts by the share above. The gravity gun picks up crates ({alt}), \
             throws them ({fire}) and freezes them in mid-air ({freeze}): its keys show while it's in hand. Heavier \
             than its strength, they go slower; held things go up to six tenths of its reach away ({further}, {nearer}). Unlimited strength never lets go of what it holds.\n\
             The ball and chain cannon fires its ball out on the chain, which brings it up short at its \
             length, each end tugged by the other as heavy as it is; walk away and you drag the ball. Hold \
             {alt} to wind the chain in: you're drawn to the ball (over what's in the way), or it to \
             you, or both, as Retraction says, and it's caught back in the cannon once it's in reach. Putting \
             the cannon away brings the ball back at once.\n\
             Demolition charges stick to what they land on (thrown at the crosshair, if it's in reach), and go \
             about with it if it moves. {Alt} with them in hand sets off all that are out, wherever they are, \
             the first thrown first; nothing else does. One whose hold is blown away drops, and sticks again.",
        ))
        .small()
        .weak(),
    );
}

/// How many of each creature, and how they go, see and fight.
/// How the next world is played, and the two teams' units.
fn mode_page(ui: &mut egui::Ui, m: &mut ModeSettings, records: &Records) {
    egui::Grid::new("mode_kinds").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        for (label, modes, tip) in [
            ("Game modes", &Mode::GAMES[..], "Played in whatever world the World page makes"),
            ("Minigames", &Mode::MINIGAMES[..], "Each in a world of its own, with what it gives you to play it with: played from here, with the button below"),
        ] {
            ui.label(egui::RichText::new(label).strong()).on_hover_text(tip);
            ui.horizontal(|ui| {
                for mode in modes {
                    ui.selectable_value(&mut m.mode, *mode, mode.name());
                }
            });
            ui.end_row();
        }
    });
    ui.add_space(2.0);
    ui.label(m.mode.about());
    ui.add_space(4.0);
    if m.mode.minigame() {
        minigame_settings(ui, m, records);
        return;
    }
    // (The game mode last picked: what Generate makes a world for.)
    if m.game != m.mode {
        m.game = m.mode;
    }
    let (teams, flags) = (m.mode.teams(), m.mode == Mode::Flags);
    ui.add_enabled_ui(teams, |ui| {
        egui::Grid::new("mode_settings").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
            for (team, text) in [(modes::BLUE, "your team's units, in all"), (modes::RED, "the red team's")] {
                row(ui, &format!("{} units", modes::NAMES[team]), |ui| {
                    ui.add(egui::Slider::new(&mut m.units[team], 0..=500).text(text));
                });
            }
            row(ui, "At the start", |ui| {
                let share = egui::Slider::new(&mut m.initial, 0.0..=1.0).custom_formatter(|v, _| format!("{:.0}%", v * 100.0)).text("of each team");
                ui.add(share).on_hover_text("The rest arrive at their base one at a time, evenly, over the time below");
            });
            row(ui, "The rest over", |ui| {
                ui.add(egui::Slider::new(&mut m.over, 0.0..=600.0).custom_formatter(|v, _| format!("{v:.0} s")).text("the last one in by then"));
            });
            row(ui, "Armed", |ui| {
                ui.add(egui::Slider::new(&mut m.armed, 0.0..=1.0).custom_formatter(|v, _| format!("{:.0}%", v * 100.0)).text("of walkers and flies"));
            });
            row(ui, "Points to win", |ui| {
                ui.add_enabled(flags, egui::Slider::new(&mut m.points, 1..=20).text("flags captured"));
            });
            row(ui, "Hold the hill", |ui| {
                let hold = egui::Slider::new(&mut m.hold, 10.0..=600.0).custom_formatter(|v, _| format!("{v:.0} s")).text("in all, to win");
                ui.add_enabled(m.mode == Mode::Hill, hold);
            });
            row(ui, "Reverse", |ui| {
                ui.horizontal(|ui| {
                    switch(ui, &mut m.reverse);
                    ui.label("the teams' places swapped: yours where the goal would be, red at the start");
                });
            });
            row(ui, "Units respawn", |ui| {
                ui.horizontal(|ui| {
                    switch(ui, &mut m.respawn)
                        .on_hover_text("Each unit killed is back at its base a while after. A skirmish is then lost by the team that has had as many killed as it has units");
                    ui.add_enabled(m.respawn, egui::Slider::new(&mut m.respawn_after, 0.0..=60.0).custom_formatter(|v, _| format!("{v:.0} s")).text("after being killed"));
                });
            });
            row(ui, "Vehicles come back", |ui| {
                let after = egui::Slider::new(&mut m.vehicles_after, 0.0..=600.0).step_by(5.0).custom_formatter(|v, _| if v <= 0.0 { "never".to_string() } else { format!("{v:.0} s") });
                ui.add(after.text("after being wrecked"))
                    .on_hover_text("Each vehicle parked by a base is parked there afresh so long after it's wrecked, once there's room. 0: they don't come back");
            });
            row(ui, "Weapons", |ui| {
                ui.vertical(|ui| {
                    for (row, arms) in m.weapons.chunks_mut(5).zip(crate::enemies::ARMS.chunks(5)) {
                        ui.horizontal(|ui| {
                            for (on, (weapon, _)) in row.iter_mut().zip(arms) {
                                ui.checkbox(on, weapon.name());
                            }
                        });
                    }
                })
                .response
                .on_hover_text("What the armed among the units may carry (ghosts always have their energy balls). With none ticked, no one's armed");
            });
            // What a team's made of: each kind's share, as a weight.
            for species in Species::ALL.into_iter().filter(|s| s.fights()) {
                row(ui, species.plural(), |ui| {
                    ui.add(egui::Slider::new(&mut m.mix[species as usize], 0..=10).text("parts of a team")).on_hover_text(species.about());
                });
            }
        });
        // (What that comes to, for the bigger team.)
        let n = m.units[0].max(m.units[1]);
        let units = modes::roster(n, &m.mix, &mut crate::maze::Rng::new(0));
        let kinds: Vec<String> = Species::ALL.into_iter().map(|s| (s, units.iter().filter(|u| **u == s).count())).filter(|k| k.1 > 0).map(|(s, k)| format!("{k} {}", if k == 1 { s.name() } else { s.plural() }.to_lowercase())).collect();
        ui.label(egui::RichText::new(format!("A team of {n}: {}.", if kinds.is_empty() { "no one".to_string() } else { kinds.join(", ") })).small());
    });
    ui.label(
        egui::RichText::new(
            "Applies to the next world generated. With two teams there's no goal: where it would be is the red team's base, and \
             no other enemies are scattered about (the wildlife is, as the Creatures page says). Both teams get the same units, \
             as far as their numbers allow, and the vehicles parked near the start are parked by both bases. Units go about it \
             in different ways: straight there, round by another way, in a group from a rally point, or (in a skirmish) hunting \
             or keeping to their base; walkers drive when it's far. Speeds, sight, toughness and the rest are the Creatures page's; anything you put \
             down on a side from the spawn menu fights for it.",
        )
        .small()
        .weak(),
    );
}

/// A result of Demolition's: how much came down, with how many charges, in
/// how long.
fn brought_down(e: &minigames::Entry) -> String {
    format!("{}% with {} charge{} in {}", e.down, e.rockets, if e.rockets == 1 { "" } else { "s" }, fmt_time(e.time))
}

/// A board's results, the best first (as many as there's room for).
fn leaderboard(ui: &mut egui::Ui, records: &Records, board: Board, title: &str) {
    ui.add_space(4.0);
    ui.label(egui::RichText::new(format!("Leaderboard: {title}")).strong());
    let results = records.board(board);
    if results.is_empty() {
        ui.label(egui::RichText::new("No results yet.").small());
    }
    for (k, e) in results.iter().enumerate() {
        let result = match board {
            Board::Golf => format!("{} rocket{} in {}", e.rockets, if e.rockets == 1 { "" } else { "s" }, fmt_time(e.time)),
            Board::Tower | Board::Chimney | Board::CarPark | Board::Keep => brought_down(e),
            _ => fmt_time(e.time),
        };
        ui.label(egui::RichText::new(format!("{:>2}.  {result}", k + 1)).monospace().small());
    }
}

/// A minigame's own settings, and the best anyone's done at it.
fn minigame_settings(ui: &mut egui::Ui, m: &mut ModeSettings, records: &Records) {
    // (A time limit, or none: it goes on until you're killed.)
    let limit = |ui: &mut egui::Ui, timed: &mut bool, time: &mut f32| {
        ui.horizontal(|ui| {
            ui.checkbox(timed, "").on_hover_text("Unticked, it's survival: it goes on until you're killed, and how long you lasted goes on the leaderboard");
            let slider = egui::Slider::new(time, 10.0..=600.0).step_by(5.0).custom_formatter(|v, _| format!("{v:.0} s"));
            ui.add_enabled(*timed, slider.text(if *timed { "last this long to win" } else { "survival: until you're killed" }));
        });
    };
    let metres = |v: f64, _: std::ops::RangeInclusive<usize>| format!("{v:.1} m");
    match m.mode {
        Mode::Chopsticks => {
            type C = Chopsticks;
            let c = &mut m.mini.chopsticks;
            egui::Grid::new("chopsticks_settings").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                row(ui, "Survival", |ui| {
                    ui.horizontal(|ui| {
                        for preset in minigames::Preset::ALL {
                            let best = records.best(Board::chopsticks(&preset.settings()).unwrap_or(Board::Chopsticks));
                            let tip = format!("{}; no time limit. {}", preset.about(), best.map_or("No results yet.".to_string(), |e| format!("Best: {}.", fmt_time(e.time))));
                            if ui.selectable_label(minigames::Preset::of(c) == Some(preset), preset.name()).on_hover_text(tip).clicked() {
                                *c = Chopsticks { time: c.time, ..preset.settings() };
                            }
                        }
                    });
                });
                row(ui, "Box width", |ui| {
                    ui.add(egui::Slider::new(&mut c.width, C::WIDTH.0..=C::WIDTH.1).custom_formatter(metres).text("to step left and right in"));
                });
                row(ui, "Box height", |ui| {
                    ui.add(egui::Slider::new(&mut c.height, C::HEIGHT.0..=C::HEIGHT.1).custom_formatter(metres).text("to jump in"));
                });
                row(ui, "Time limit", |ui| limit(ui, &mut c.timed, &mut c.time));
                row(ui, "Walkers", |ui| {
                    ui.add(egui::Slider::new(&mut c.walkers, C::WALKERS.0..=C::WALKERS.1).text("throwing javelins"));
                });
                row(ui, "Distance", |ui| {
                    ui.add(egui::Slider::new(&mut c.distance, C::DISTANCE.0..=C::DISTANCE.1).custom_formatter(|v, _| format!("{v:.0} m")).text("from the box to the walkers"));
                });
            });
            match (Board::chopsticks(c), minigames::Preset::of(c)) {
                (Some(board), Some(preset)) => leaderboard(ui, records, board, preset.name()),
                (Some(board), None) => leaderboard(ui, records, board, "any other settings with no time limit"),
                _ => {
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new("Played to a time limit, there's no leaderboard: pick one of the survival games, or untick the limit.").small());
                }
            }
        }
        Mode::Golf => {
            ui.horizontal(|ui| {
                switch(ui, &mut m.mini.intro);
                ui.label(worded("Open with a look at the goal ({fire} or {jump} skips it)"));
            });
            leaderboard(ui, records, Board::Golf, "fewest rockets, then least time");
        }
        Mode::Marbles => {
            type M = minigames::Marbles;
            let c = &mut m.mini.marbles;
            egui::Grid::new("marbles_settings").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                row(ui, "Time limit", |ui| limit(ui, &mut c.timed, &mut c.time));
                row(ui, "Played in", |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut c.lane, false, "A hall").on_hover_text("Tubes out of every wall, the balls shot all about it, some of them at you");
                        ui.selectable_value(&mut c.lane, true, "An alley").on_hover_text(
                            "Long and narrow, the tubes side by side along the wall at its far end with no room between them: the balls roll straight down it and off its near end, where there's nothing (nor for you)",
                        );
                    });
                });
                if c.lane {
                    row(ui, "Alley", |ui| {
                        ui.add(egui::Slider::new(&mut c.arena, M::ARENA.0..=M::ARENA.1).custom_formatter(|v, _| format!("{v:.0} m")).text("long (as wide as its tubes come to)"));
                    });
                    row(ui, "Sides", |ui| {
                        ui.horizontal(|ui| {
                            switch(ui, &mut c.sided);
                            ui.label(if c.sided { "walled, with a ceiling" } else { "open: a drop either side, and the sky" });
                        });
                    });
                } else {
                    row(ui, "Hall", |ui| {
                        ui.add(egui::Slider::new(&mut c.arena, M::ARENA.0..=M::ARENA.1).custom_formatter(|v, _| format!("{v:.0} × {v:.0} m")).text("of floor"));
                    });
                }
                if c.roofed() {
                    row(ui, "Ceiling", |ui| {
                        ui.add(egui::Slider::new(&mut c.height, M::HEIGHT.0..=M::HEIGHT.1).custom_formatter(|v, _| format!("{v:.0} m")).text("up"))
                            .on_hover_text("Higher than set, if the tubes need the room over the slope, or the turrets' balls over you");
                    });
                }
                if !c.lane {
                    row(ui, "Slope", |ui| {
                        ui.horizontal(|ui| {
                            switch(ui, &mut c.ramped).on_hover_text("Off, the walls come straight down to the floor");
                            let slider = egui::Slider::new(&mut c.ramp, M::RAMP.0..=M::RAMP.1).custom_formatter(metres);
                            ui.add_enabled(c.ramped, slider.text(if c.ramped { "high along the walls' feet" } else { "none" }));
                        });
                    });
                }
                row(ui, "Tubes", |ui| {
                    let (text, tip) = if c.lane { ("side by side", "More than set, if the alley would be too narrow to stand in") } else { ("along each wall", "Fewer than set, if there isn't room for so many") };
                    ui.add(egui::Slider::new(&mut c.tubes, M::TUBES.0..=M::TUBES.1).text(text)).on_hover_text(tip);
                });
                row(ui, "Ball size", |ui| {
                    ui.add(egui::Slider::new(&mut c.size, M::SIZE.0..=M::SIZE.1).custom_formatter(metres).text("across"));
                });
                row(ui, "Speed", |ui| {
                    ui.add(egui::Slider::new(&mut c.speed, M::SPEED.0..=M::SPEED.1).custom_formatter(|v, _| format!("{v:.0} m/s")).text("out of the tubes"));
                });
                row(ui, "Balls", |ui| {
                    ui.add(egui::Slider::new(&mut c.rate, M::RATE.0..=M::RATE.1).logarithmic(true).custom_formatter(|v, _| format!("{v:.1}")).text("a second"));
                });
                if !c.lane {
                    row(ui, "Aimed", |ui| {
                        ui.add(egui::Slider::new(&mut c.aimed, 0.0..=1.0).custom_formatter(|v, _| format!("{:.0}%", v * 100.0)).text("of them shot at you"));
                    });
                }
                row(ui, "Bounce", |ui| {
                    ui.add(egui::Slider::new(&mut c.bounce, M::BOUNCE.0..=M::BOUNCE.1).custom_formatter(|v, _| format!("{:.0}%", v * 100.0)).text("of their speed kept, off what they meet"));
                });
                row(ui, "Balls go", |ui| {
                    ui.horizontal(|ui| {
                        switch(ui, &mut c.vanish).on_hover_text("Off, they stay where they come to rest, in the way");
                        let slider = egui::Slider::new(&mut c.persist, M::PERSIST.0..=M::PERSIST.1).custom_formatter(|v, _| format!("{v:.0} s"));
                        ui.add_enabled(c.vanish, slider.text(if c.vanish { "after they're shot out" } else { "never: they stay" }));
                    });
                });
                row(ui, "At most", |ui| {
                    ui.add(egui::Slider::new(&mut c.most, M::MOST.0..=M::MOST.1).text("balls at once (then the oldest goes)"));
                });
                if c.roofed() {
                    row(ui, "Turrets", |ui| {
                        ui.horizontal(|ui| {
                            switch(ui, &mut c.turrets).on_hover_text("Under the ceiling, each turning to follow you: their balls are all shot at you");
                            ui.add_enabled(c.turrets, egui::Slider::new(&mut c.turret_count, M::TURRETS.0..=M::TURRETS.1).text(if c.turrets { "under the ceiling" } else { "none" }));
                        });
                    });
                    if c.turrets {
                        row(ui, "Their balls", |ui| {
                            ui.add(egui::Slider::new(&mut c.turret_size, M::TURRET_SIZE.0..=M::TURRET_SIZE.1).custom_formatter(metres).text("across"));
                        });
                        row(ui, "Their speed", |ui| {
                            ui.add(egui::Slider::new(&mut c.turret_speed, M::SPEED.0..=M::SPEED.1).custom_formatter(|v, _| format!("{v:.0} m/s")).text("out of the turrets"));
                        });
                        row(ui, "Their rate", |ui| {
                            ui.add(egui::Slider::new(&mut c.turret_rate, M::TURRET_RATE.0..=M::TURRET_RATE.1).logarithmic(true).custom_formatter(|v, _| format!("{v:.1}")).text("a second, between them"));
                        });
                    }
                }
            });
            if c.timed {
                ui.add_space(4.0);
                ui.label(egui::RichText::new("Played to a time limit, there's no leaderboard: untick the limit.").small());
            } else if c.lane {
                leaderboard(ui, records, Board::Alley, "in the alley, with no time limit");
            } else {
                leaderboard(ui, records, Board::Marbles, "in the hall, with no time limit");
            }
        }
        Mode::Demolition => {
            let picked = &mut m.mini.demolition;
            egui::Grid::new("demolition_settings").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                row(ui, "Bring down", |ui| {
                    ui.horizontal(|ui| {
                        for design in Design::ALL {
                            let best = records.best(design.board()).map_or("No results yet.".to_string(), |e| format!("Best: {}.", brought_down(&e)));
                            ui.selectable_value(picked, design, design.name()).on_hover_text(format!("{}. {} charges. {best}", design.about(), design.charges()));
                        }
                    });
                });
            });
            ui.label(egui::RichText::new(format!("{}. You have {} charges.", picked.about(), picked.charges())).small());
            ui.label(
                egui::RichText::new(worded(&format!(
                    "{{Fire}} throws a charge, {{alt}} sets off all that are out. It's won with {}% down when the last has gone off; {{reload}} calls it done before that. Blasts hurt you too, and killed, you've lost.",
                    minigames::DOWN
                )))
                .small(),
            );
            leaderboard(ui, records, picked.board(), picked.name());
        }
        _ => {
            let c = &mut m.mini.crates;
            egui::Grid::new("crates_settings").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                row(ui, "Time limit", |ui| limit(ui, &mut c.timed, &mut c.time));
                row(ui, "Platform", |ui| {
                    ui.add(egui::Slider::new(&mut c.platform, 5.0..=20.0).custom_formatter(|v, _| format!("{v:.0} × {v:.0} m")).text("of ground"));
                });
                row(ui, "Crate size", |ui| {
                    ui.add(egui::Slider::new(&mut c.size, 0.3..=3.0).custom_formatter(metres).text("on a side"));
                });
                row(ui, "Density", |ui| {
                    ui.add(egui::Slider::new(&mut c.density, 0.1..=8.0).custom_formatter(|v, _| format!("{v:.1}")).text("crates a second over every 10 × 10 m"))
                        .on_hover_text(format!("{:.1} a second on this platform", c.density * c.platform * c.platform / 100.0));
                });
                row(ui, "Fragments", |ui| {
                    ui.horizontal(|ui| {
                        switch(ui, &mut c.fragments).on_hover_text("Off, a crate's gone as it touches the ground, its pieces only seen");
                        ui.label("crates break as crates do: the pieces lie about a while");
                    });
                });
            });
            if c.timed {
                ui.add_space(4.0);
                ui.label(egui::RichText::new("Played to a time limit, there's no leaderboard: untick the limit.").small());
            } else {
                leaderboard(ui, records, Board::Crates, "with no time limit");
            }
        }
    }
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(
            "Played with the button below, from this page: Generate on any other makes a world for the game mode last picked. A \
             minigame makes its own world, whatever the World page says (that's left as it is), puts no creatures, vehicles or \
             pickups in it but its own, and is played by everyone with the same: on foot, with the settings the game comes with \
             (but for how things look) and what it lends you. Your own weapons and settings are back with the next world. The \
             leaderboards are saved, and there the next time you play; a game in which you flew (through walls or not), spawned \
             anything or used a tool of the spawn menu's (driving a creature too), changed a setting that makes it easier or \
             harder, or got health back, doesn't go on them.",
        )
        .small()
        .weak(),
    );
}

/// A minigame's own line at the top of the screen: how long is left (or
/// how long it's gone on), and what it counts.
fn minigame_hud(ctx: &egui::Context, play: &Play, game: &GameState, combat: &Combat) {
    if !play.mode.minigame() || play.intro.is_some() {
        return;
    }
    let time = play.over.map_or(game.elapsed, |o| o.time);
    egui::Area::new(egui::Id::new("minigame_hud")).anchor(egui::Align2::CENTER_TOP, [0.0, 10.0]).interactable(false).order(egui::Order::Background).show(ctx, |ui| {
        panel_frame().show(ui, |ui| {
            let white = egui::Color32::from_gray(235);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(play.mode.name()).color(white).strong());
                let clock = match play.left(time) {
                    Some(left) => format!("{} left", fmt_time(left)),
                    None => fmt_time(time),
                };
                ui.label(egui::RichText::new(clock).color(white).monospace());
                if play.mode == Mode::Golf {
                    ui.label(egui::RichText::new(format!("{} rocket{}", combat.rockets, if combat.rockets == 1 { "" } else { "s" })).color(white));
                }
                if let Some(d) = play.demolition {
                    ui.label(egui::RichText::new(format!("{} {}% down", d.design.name(), d.down())).color(if d.down() >= minigames::DOWN { egui::Color32::GOLD } else { white }));
                    if d.idle && play.over.is_none() {
                        ui.label(egui::RichText::new(worded("{reload}: that'll do")).color(egui::Color32::from_gray(170)));
                    }
                }
            });
        });
    });
}

/// How a minigame came out, and what next.
fn minigame_dialog(ctx: &egui::Context, s: &mut MazeSettings, game: &mut GameState, play: &Play, outcome: crate::minigames::Outcome, records: &Records) {
    let time = fmt_time(outcome.time);
    let rockets = |n: u32| format!("{n} rocket{}", if n == 1 { "" } else { "s" });
    let charges = |n: u32| format!("{n} charge{}", if n == 1 { "" } else { "s" });
    let (title, heading) = match (play.mode, outcome.won) {
        (Mode::Golf, _) => ("In the hole!", format!("Goal reached with {} in {time}", rockets(outcome.rockets))),
        (Mode::Demolition, true) => (if outcome.down >= 100 { "Flattened!" } else { "Brought down!" }, format!("{}% of it down with {} in {time}", outcome.down, charges(outcome.rockets))),
        (Mode::Demolition, false) if outcome.cursed => ("Too close", format!("Killed with {}% of it down", outcome.down)),
        (Mode::Demolition, false) => ("Still standing", format!("Only {}% of it down with {}: it takes {}%", outcome.down, charges(outcome.rockets), minigames::DOWN)),
        (_, true) => ("Survived!", format!("You lasted the whole {time}")),
        (_, false) if outcome.cursed => ("Out of bounds", format!("You lasted {time}, then left")),
        (Mode::Chopsticks, false) => ("Skewered", format!("You lasted {time}")),
        (_, false) if outcome.fell => ("Overboard", format!("You lasted {time}, then fell off")),
        (Mode::Marbles, false) => ("Bowled over", format!("You lasted {time}")),
        (_, false) => ("Flattened", format!("You lasted {time}")),
    };
    // (The best on its board, if it has one.)
    let record = play.board.and_then(|b| records.best(b)).map(|e| match play.mode {
        Mode::Golf => format!("{} in {}", rockets(e.rockets), fmt_time(e.time)),
        Mode::Demolition => brought_down(&e),
        _ => fmt_time(e.time),
    });
    let preset = play.board.and_then(|b| minigames::Preset::ALL.into_iter().find(|p| Board::chopsticks(&p.settings()) == Some(b)));
    egui::Window::new(title).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).collapsible(false).resizable(false).show(ctx, |ui| {
        ui.heading(heading);
        if let (Some(limit), false) = (play.limit, outcome.won) {
            ui.label(format!("of the {} to last", fmt_time(limit)));
        }
        if let Some(preset) = preset {
            ui.label(format!("Survival: {}", preset.name()));
        }
        if let Some(d) = play.demolition {
            ui.label(d.design.name());
        }
        if let Some(helped) = game.helped() {
            ui.label(egui::RichText::new(if play.board.is_some() { format!("({helped}: not on the leaderboard)") } else { format!("({helped})") }).weak());
        }
        match (outcome.place, record) {
            (Some(0), _) => drop(ui.label(egui::RichText::new("A new record!").color(egui::Color32::GOLD).strong())),
            (Some(place), Some(record)) => drop(ui.label(format!("No. {} on the leaderboard. The record: {record}", place + 1))),
            (_, Some(record)) => drop(ui.label(format!("The record: {record}"))),
            _ => {}
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button("Play again").clicked() {
                s.seed = random_seed();
                game.regenerate = true;
                game.win_dialog = false;
            }
            if ui.button("Menu").clicked() {
                game.win_dialog = false;
                game.menu_open = true;
            }
        });
    });
}

fn creatures_page(ui: &mut egui::Ui, e: &mut EnemySettings) {
    ui.horizontal(|ui| {
        switch(ui, &mut e.generate_enemies);
        ui.label("Generate enemies: a new world has the fighting kinds in it");
    });
    ui.horizontal(|ui| {
        switch(ui, &mut e.generate_neutrals);
        ui.label("Generate neutrals: a new world has the wildlife (turtles, sheep, pigeons)");
    });
    ui.horizontal(|ui| {
        switch(ui, &mut e.fall_damage);
        ui.label("Fall damage: hard landings hurt them as they hurt you")
            .on_hover_text("By the Player page's fall damage and safe fall; a hard enough one knocks them down");
    });
    ui.horizontal(|ui| {
        switch(ui, &mut e.drive);
        ui.label("Drive vehicles: walkers take one near them after someone far off").on_hover_text(
            "Enemies drive after whoever they're hunting, allies after you once you've gone well off or driven away; \
             they get out near them",
        );
    });
    ui.add_space(4.0);
    egui::Grid::new("enemy_settings").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        // How many of each, and how fast it goes.
        for species in Species::ALL {
            let k = species as usize;
            row(ui, species.plural(), |ui| {
                ui.horizontal(|ui| {
                    let most = if matches!(species, Species::Walker | Species::Fly | Species::Pigeon | Species::Sheep) { 100 } else { 30 };
                    ui.spacing_mut().slider_width = 110.0;
                    ui.add(egui::Slider::new(&mut e.count[k], 0..=most)).on_hover_text(species.about());
                    let speed = match species {
                        Species::Hopper => egui::Slider::new(&mut e.speed[k], 0.4..=2.0).text("× leap"),
                        _ => egui::Slider::new(&mut e.speed[k], 0.2..=12.0).suffix(" m/s"),
                    };
                    ui.add(speed);
                });
            });
        }
        row(ui, "Centipede length", |ui| {
            ui.add(egui::Slider::new(&mut e.centipede_length, 1..=30).text("segments"));
        });
        row(ui, "Stalkers", |ui| {
            ui.horizontal(|ui| {
                for plan in enemies::Plan::ALL {
                    ui.selectable_value(&mut e.stalker_plan, plan, plan.name());
                }
                let (least, most) = enemies::LEG_SPAN;
                ui.add(egui::Slider::new(&mut e.stalker_span, least..=most).prefix("×").text("leg span").custom_formatter(|v, _| format!("{v:.2}")));
            });
        });
        row(ui, "Armed", |ui| {
            ui.add(egui::Slider::new(&mut e.armed, 0.0..=1.0).text("share of walkers and flies").fixed_decimals(2));
        });
        row(ui, "Sight", |ui| {
            ui.add(egui::Slider::new(&mut e.sight, 3.0..=100.0).suffix(" m").text("all but flies"));
        });
        row(ui, "Hearing", |ui| {
            ui.add(egui::Slider::new(&mut e.hearing, 2.0..=50.0).suffix(" m").text("flies, spitters"));
        });
        row(ui, "Alert", |ui| {
            let alert = egui::Slider::new(&mut e.alert, 0.0..=100.0).suffix(" m").text("those of its side told (0: no one)");
            ui.add(alert).on_hover_text("One that notices someone to go after lets those of its side this near know, walls or no walls, and they go after them too");
        });
        row(ui, "Toughness", |ui| {
            ui.add(egui::Slider::new(&mut e.toughness, 0.25..=5.0).text("× health").logarithmic(true));
        });
        row(ui, "Strength", |ui| {
            ui.add(egui::Slider::new(&mut e.strength, 0.0..=5.0).text("× damage"));
        });
        row(ui, "Far ones think", |ui| {
            let every = egui::Slider::new(&mut e.far_think, 1..=16).prefix("every ").suffix(" frames").text("beyond 70 m (1: every frame)");
            ui.add(every).on_hover_text("Creatures far from you think, and their models move, only so often: fewer is smoother, more is quicker");
        });
    });
    ui.label(
        egui::RichText::new(
            "Numbers, length, armed and toughness apply to the next world generated. Armed ones carry a pistol, \
             javelins, a bow or a sword or, now and then, something worse; ghosts always carry energy balls. Speeds, sight and \
             hearing go for allies (from the spawn menu) too; toughness and strength only for enemies. Turtles, \
             sheep and pigeons are wildlife: after no one.",
        )
        .small()
        .weak(),
    );
}

/// Gears, steering, sticky wheels, wear.
fn vehicles_page(ui: &mut egui::Ui, p: &mut PlayerSettings) {
    ui.horizontal(|ui| {
        switch(ui, &mut p.manual_gears);
        ui.label("Change gear by hand (Z down, X up)");
    });
    ui.horizontal(|ui| {
        switch(ui, &mut p.steer_by_camera);
        ui.label("Steer themselves the way the camera looks (no A/D)");
    });
    ui.horizontal(|ui| {
        switch(ui, &mut p.auto_indicators);
        ui.label("Indicators flash by themselves while turning slowly");
    });
    ui.horizontal(|ui| {
        switch(ui, &mut p.view_sway);
        ui.label("In first person, the view sways with the head as you're thrown about in your seat");
    });
    ui.horizontal(|ui| {
        ui.label(worded("{use} gets into"));
        ui.selectable_value(&mut p.seat_pick, vehicles::SeatPick::Aimed, "the driver's seat, or the one aimed at");
        ui.selectable_value(&mut p.seat_pick, vehicles::SeatPick::Nearest, "the nearest free seat");
    });
    ui.horizontal(|ui| {
        switch(ui, &mut p.sticky_wheels);
        ui.label("Wheels pull towards the surface they're on (up walls)");
    });
    ui.horizontal(|ui| {
        switch(ui, &mut p.vehicle_damage);
        ui.label("Wear out under shots, blasts, blows and crashes, and blow up");
    });
    ui.add_space(4.0);
    egui::Grid::new("vehicles").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        row(ui, "Toughness", |ui| {
            let tough = egui::Slider::new(&mut p.vehicle_toughness, 0.1..=10.0).suffix("×").text("how much they take").logarithmic(true);
            ui.add_enabled(p.vehicle_damage, tough);
        });
        row(ui, "Sticky wheels", |ui| {
            let strength = egui::Slider::new(&mut p.sticky_strength, 0.25..=4.0).suffix("×").text("how hard they pull").logarithmic(true);
            ui.add_enabled(p.sticky_wheels, strength);
        });
        let h = &mut p.handling;
        row(ui, "Cornering grip", |ui| {
            ui.add(egui::Slider::new(&mut h.grip, 5.0..=80.0).suffix(" m/s²").text("how fast it turns at speed").logarithmic(true));
        });
        row(ui, "Steering fade", |ui| {
            ui.add(egui::Slider::new(&mut h.fade, 5.0..=200.0).suffix(" m/s").text("half the lock at this speed").logarithmic(true));
        });
        row(ui, "Steering speed", |ui| {
            ui.add(egui::Slider::new(&mut h.rate, 1.0..=30.0).suffix(" /s").text("straight to full lock").logarithmic(true));
        });
        row(ui, "", |ui| {
            if ui.button("Defaults").clicked() {
                *h = crate::vehicles::Handling::DEFAULT;
            }
        });
    });
    ui.label(
        egui::RichText::new(
            "Turning at speed is held back by the grip (how hard the tyres can pull it round, about 20 m/s² \
             for a sporty car) and by the steering turning the wheels less the faster it goes (the fade). \
             Raise both to turn faster at speed. Steering by the camera, the vehicle brings its nose round \
             to where you look, going forwards or back. Upside down or on its side, E turns it back over.",
        )
        .small()
        .weak(),
    );
}

/// What the physics is doing (as it was going just before the menu paused
/// it), and how Rapier does it: sleeping, the solver, sweeping, slowing.
/// Each setting says what it trades. Below them, the worlds made for
/// testing them, at a click.
fn physics_page(ui: &mut egui::Ui, s: &mut PhysicsSettings, r: &mut PhysicsReadout, maze: &mut MazeSettings, game: &mut GameState, mode: &mut ModeSettings) {
    let t = r.average;
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        egui::Grid::new("physics_readout").num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
            row(ui, "Bodies", |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("{} awake · {} asleep", r.awake, r.asleep));
                    if ui.small_button("Wake all").clicked() {
                        r.rouse = Some(true);
                    }
                    if ui.small_button("Put all to sleep").clicked() {
                        r.rouse = Some(false);
                    }
                });
            });
            row(ui, "Also", |ui| {
                note(ui, &format!("{} colliders · {} pairs touching · {} joints", r.colliders, r.touching, r.joints));
            });
            row(ui, "A frame", |ui| {
                note(ui, &format!("{:.2} ms in {:.1} steps · slowest {:.2} ms", t.total, t.steps, r.slowest));
            });
            row(ui, "Rapier", |ui| {
                let stages = format!(
                    "{:.2} ms: finding pairs {:.2} · contacts {:.2} · solver {:.2} · sweeping {:.2} · sleeping {:.2}",
                    t.rapier, t.broad, t.narrow, t.solver, t.ccd, t.islands
                );
                note(ui, &stages);
            });
        });
        note(
            ui,
            "Times are averaged over the last 60 frames of play (the menu pauses it). Bodies are the props and vehicles; \
             colliders count the world's mesh and its panes of glass too.",
        );
    });
    ui.horizontal(|ui| {
        switch(ui, &mut s.readout);
        ui.label("Show this in a corner while playing");
    });
    ui.add_space(6.0);
    // A slider with a note under it saying what it trades.
    let tuned = |ui: &mut egui::Ui, label: &str, slider: egui::Slider, trade: &str| {
        ui.label(label);
        ui.vertical(|ui| {
            ui.add(slider);
            note(ui, trade);
        });
        ui.end_row();
    };
    egui::Grid::new("physics_gravity").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        let gravity = egui::Slider::new(&mut s.gravity, 0.0..=60.0).suffix(" m/s²");
        tuned(ui, "Gravity", gravity, "how hard everything falls: you, creatures, vehicles, props and what's thrown (22 as it comes)");
    });
    ui.add_space(6.0);
    ui.label(egui::RichText::new("Sleeping (props)").strong());
    ui.horizontal(|ui| {
        switch(ui, &mut s.sleep);
        ui.label("Props still for a while sleep until something touches them");
    });
    egui::Grid::new("physics_sleep").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        ui.add_enabled_ui(s.sleep, |ui| ui.label("Slower than"));
        ui.add_enabled_ui(s.sleep, |ui| {
            ui.vertical(|ui| {
                ui.add(egui::Slider::new(&mut s.sleep_speed, 0.001..=1.0).suffix(" m/s").logarithmic(true));
                note(ui, "faster: heaps go to sleep sooner, but slow slides and tilts stop where they are");
            });
        });
        ui.end_row();
        ui.add_enabled_ui(s.sleep, |ui| ui.label("For"));
        ui.add_enabled_ui(s.sleep, |ui| {
            ui.vertical(|ui| {
                ui.add(egui::Slider::new(&mut s.sleep_time, 0.05..=5.0).suffix(" s").logarithmic(true));
                note(ui, "longer: nothing nods off mid-wobble, but heaps stay awake (and cost) longer");
            });
        });
        ui.end_row();
    });
    note(ui, "A heap sleeps only once every piece of it is still: one crate jiggling keeps it all awake.");
    ui.add_space(6.0);
    ui.label(egui::RichText::new("Solver (everything)").strong());
    egui::Grid::new("physics_solver").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        tuned(ui, "Iterations", egui::Slider::new(&mut s.iterations, 1..=16).text("a step"), "more: steadier stacks and stiffer joints, less sinking; each about as slow as the first");
        tuned(ui, "Passes", egui::Slider::new(&mut s.passes, 1..=8).text("in each"), "more: contacts and joints worked out more exactly in each iteration, at a cost");
        tuned(ui, "Settling", egui::Slider::new(&mut s.settle, 0..=8).text("passes"), "takes out the speed pushing apart gave; 0: quicker, but things jump apart");
        row(ui, "Friction", |ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut s.coulomb, false, "Each patch");
                    ui.selectable_value(&mut s.coulomb, true, "Each point");
                });
                note(ui, "each point: truer sliding and turning on what they rest on, slower");
            });
        });
        tuned(ui, "Stiffness", egui::Slider::new(&mut s.stiffness, 1.0..=240.0).suffix(" Hz").text("between bodies").logarithmic(true), "stiffer: less sinking into each other under weight, more jitter");
        tuned(ui, "", egui::Slider::new(&mut s.world_stiffness, 1.0..=480.0).suffix(" Hz").text("against the world").logarithmic(true), "the same for the ground and walls");
        tuned(ui, "Damping", egui::Slider::new(&mut s.damping, 0.1..=50.0).logarithmic(true), "more: contacts soak up bounces and settle; less: they spring back");
        tuned(ui, "Push-out", egui::Slider::new(&mut s.push_out, 0.1..=50.0).suffix(" m/s").text("at most").logarithmic(true), "faster: what's sunk in comes straight out (and may jump); slower: gently");
        tuned(ui, "Reach", egui::Slider::new(&mut s.reach, 0.001..=0.2).suffix(" m").text("contacts made").logarithmic(true), "further: contacts ready sooner, fewer pass through; more pairs to work out");
        row(ui, "Reuse", |ui| {
            ui.horizontal(|ui| {
                switch(ui, &mut s.reuse);
                note(ui, "pairs that hardly moved keep last step's contacts: quicker at rest, a little stale");
            });
        });
    });
    ui.add_space(6.0);
    ui.label(egui::RichText::new("Sweeping fast things (continuous collision)").strong());
    ui.horizontal(|ui| {
        switch(ui, &mut s.swept);
        ui.label("Props swept against props and vehicles too, not only the world");
    });
    egui::Grid::new("physics_ccd").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        tuned(ui, "Sweeps", egui::Slider::new(&mut s.ccd_steps, 0..=8).text("a step at most"), "more: fast things hitting one thing after another are caught each time; 0: none, even into walls");
    });
    ui.add_space(6.0);
    ui.label(egui::RichText::new("Slowing down (props)").strong());
    egui::Grid::new("physics_damping").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        tuned(ui, "Going", egui::Slider::new(&mut s.linear_damping, 0.0..=5.0).suffix(" /s"), "more: they drift less and settle sooner, but fall as if through syrup (at 1, a third of their speed's left after a second)");
        tuned(ui, "Turning", egui::Slider::new(&mut s.angular_damping, 0.0..=5.0).suffix(" /s"), "more: rolling and spinning die away sooner");
        row(ui, "", |ui| {
            if ui.button("Defaults").clicked() {
                *s = PhysicsSettings { readout: s.readout, ..default() };
            }
        });
    });
    note(
        ui,
        "Vehicles sleep and slow down as Rapier would, their wheels waking them; the solver is theirs too. The step stays \
         1/60 s: the vehicles are tuned to it.",
    );
    ui.add_space(6.0);
    ui.label(egui::RichText::new("Test worlds").strong());
    ui.horizontal_wrapped(|ui| {
        for &kind in Group::Tests.kinds() {
            if ui.button(kind.name()).on_hover_text("Made now, with the World page's settings for it").clicked() {
                maze.category = Category::Procedural;
                maze.procedural.kind = kind;
                mode.real();
                game.regenerate = true;
                game.menu_open = false;
            }
        }
    });
    note(ui, "Flat ground with things of props standing ready to knock down; F5 makes it afresh (with a new seed).");
}

/// First or third person, field of view, the mouse; how the body's steered from behind.
fn camera_page(ui: &mut egui::Ui, p: &mut PlayerSettings, third_person: &mut bool) {
    ui.horizontal(|ui| {
        switch(ui, third_person);
        ui.label(worded("Third person: steer your body from behind ({view})"));
    });
    ui.add_space(4.0);
    egui::Grid::new("camera").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        ui.label("Mouse sensitivity");
        ui.add(egui::Slider::new(&mut p.sensitivity, 0.1..=5.0).logarithmic(true));
        ui.end_row();
        ui.label("Field of view");
        ui.add(egui::Slider::new(&mut p.fov, 50.0..=120.0).suffix("°"));
        ui.end_row();
    });
    ui.horizontal(|ui| {
        switch(ui, &mut p.hold_look);
        ui.label("Flying where down turns, keep looking the same way");
    });
    ui.add_enabled_ui(p.hold_look, |ui| {
        ui.horizontal(|ui| {
            switch(ui, &mut p.hold_look_on_foot);
            ui.label("On foot too: walking, falling, gliding");
        });
    });
    ui.horizontal(|ui| {
        ui.add(egui::Slider::new(&mut p.turn_ease, 0.0..=1.0).suffix(" s"));
        ui.label("Where down turns, the view eases round after it");
    });
    ui.horizontal(|ui| {
        ui.add(egui::Slider::new(&mut p.warp_ease, 0.0..=1.0).suffix(" s"));
        ui.label("Out of a warp turned, the view eases upright (0: at a steady rate)");
    });
    ui.label(
        egui::RichText::new(
            "Over planetoids: on, the view only rolls to stay upright and flying goes straight on where it's \
             pointed; off, it comes round with the ground below, so flying ahead bends round over it. On foot, \
             walking round a small one tips the ground ahead away under the view. Easing, the view comes most \
             of the way round in that long, trailing behind as down turns (none: at once on the ground).",
        )
        .small()
        .weak(),
    );
    ui.add_space(4.0);
    ui.label(egui::RichText::new("Aiming").strong());
    egui::Grid::new("aiming").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        row(ui, "Zoom", |ui| {
            ui.add(egui::Slider::new(&mut p.aim_zoom, 1.0..=4.0).suffix("×").text("down the sights"));
        });
        row(ui, "Railgun scope", |ui| {
            ui.add(egui::Slider::new(&mut p.scope_zoom, 1.0..=12.0).suffix("×").logarithmic(true));
        });
    });
    ui.label(
        egui::RichText::new(
            "Hold middle click to aim the guns, the launchers, the bow, the javelin and energy balls (the gravity gun's \
             middle click freezes): in first person a gun comes to the middle, down its sights; in third person the \
             camera comes in over a shoulder and you face where it looks, stepping sideways and back.",
        )
        .small()
        .weak(),
    );
    ui.add_space(4.0);
    ui.label(egui::RichText::new("Third person").strong());
    egui::Grid::new("third_person").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        row(ui, "Turn time", |ui| {
            ui.add(egui::Slider::new(&mut p.turn_time, 0.05..=1.5).suffix(" s").text("to turn about"));
        });
        row(ui, "Turn radius", |ui| {
            ui.add(egui::Slider::new(&mut p.turn_radius, 0.1..=8.0).suffix(" m").text("at walk speed").logarithmic(true));
        });
        row(ui, "Acceleration", |ui| {
            ui.add(egui::Slider::new(&mut p.acceleration, 2.0..=100.0).suffix(" m/s²").logarithmic(true));
        });
        row(ui, "Braking", |ui| {
            ui.add(egui::Slider::new(&mut p.braking, 2.0..=100.0).suffix(" m/s²").logarithmic(true));
        });
        row(ui, "Camera distance", |ui| {
            ui.add(egui::Slider::new(&mut p.camera_distance, 1.0..=10.0).suffix(" m"));
        });
        row(ui, "Camera", |ui| {
            ui.horizontal(|ui| {
                for shoulder in Shoulder::ALL {
                    ui.selectable_value(&mut p.shoulder, shoulder, shoulder.name()).on_hover_text(shoulder.about());
                }
            });
        });
        row(ui, "Over a shoulder", |ui| {
            ui.add(egui::Slider::new(&mut p.shoulder_offset, 0.0..=1.5).suffix(" m").text("to the side (aiming too)"));
        });
        row(ui, "Aiming distance", |ui| {
            ui.add(egui::Slider::new(&mut p.aim_distance, 0.8..=6.0).suffix(" m").text("behind, aiming"));
        });
    });
    ui.label(
        egui::RichText::new(
            "The turn radius grows with the square of the speed: sprinting (Shift) turns about three \
             times as wide, walking slowly (C) on the spot.",
        )
        .small()
        .weak(),
    );
}

/// The time of day, the dark, the fog, shadows, the flashlight.
fn sky_page(ui: &mut egui::Ui, p: &mut PlayerSettings, current: Option<&CurrentWorld>) {
    ui.label(egui::RichText::new("Time of day").strong());
    egui::Grid::new("time_of_day").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        row(ui, "Time", |ui| {
            let clock = |hours: f64, _| format!("{:02}:{:02}", hours as u32 % 24, (hours.fract() * 60.0) as u32);
            ui.add(egui::Slider::new(&mut p.time_of_day, 0.0..=23.99).custom_formatter(clock).text("noon 12:00, midnight 0:00"));
        });
        row(ui, "Day and night", |ui| {
            ui.horizontal(|ui| {
                switch(ui, &mut p.day_cycle);
                ui.label("the time goes round by itself");
            });
        });
        row(ui, "A day takes", |ui| {
            let length = egui::Slider::new(&mut p.day_length, 1.0..=120.0).suffix(" min").logarithmic(true);
            ui.add_enabled(p.day_cycle, length);
        });
    });
    ui.label(
        egui::RichText::new(
            "The sun rises at 6:00 and sets at 18:00; by night the moon and the stars are out, and vehicles' \
             headlights show the way. (Mazes with ceilings and caves are dark whatever the time.)",
        )
        .small()
        .weak(),
    );
    ui.add_space(6.0);
    sky_settings(ui, &mut p.sky);
    ui.add_space(6.0);
    ui.label(egui::RichText::new("Where there's no sun").strong());
    ui.horizontal(|ui| {
        switch(ui, &mut p.pitch_dark);
        ui.label("Pitch dark: no light but the lamp you carry, the flashlight and what shines there");
    });
    note(ui, "In mazes with ceilings and in caves. Off, they're dimly lit all over, as well as by those.");
    ui.add_space(6.0);
    ui.label(egui::RichText::new("Fog").strong());
    ui.checkbox(&mut p.fog_override, "Set here, rather than by the map");
    // (Unticked, they show what the map has, and can't be moved.)
    let map = current.map(|c| c.fog());
    let (mut start, mut end) = if p.fog_override { p.fog() } else { map.unwrap_or(p.fog()) };
    egui::Grid::new("fog").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        row(ui, "Starts", |ui| {
            let from = egui::Slider::new(&mut start, 0.0..=2000.0).suffix(" m").text("from the eye").logarithmic(true).smallest_positive(0.5);
            ui.add_enabled(p.fog_override, from);
        });
        row(ui, "Hides all by", |ui| {
            ui.add_enabled(p.fog_override, egui::Slider::new(&mut end, 1.0..=20_000.0).suffix(" m").logarithmic(true).custom_formatter(|metres, _| format!("{metres:.0}")));
        });
        row(ui, "", |ui| {
            let reset = ui.add_enabled(p.fog_override && map.is_some(), egui::Button::new("As this map has it"));
            if let (true, Some(map)) = (reset.clicked(), map) {
                (start, end) = map;
            }
        });
    });
    if p.fog_override {
        (p.fog_start, p.fog_end) = (start, end.max(start + 0.5));
    }
    note(
        ui,
        "Each map has its own: thick in the dark of mazes with ceilings and caves, thin haze out to the horizon over \
         open worlds (thinner still from outside the world, to see its shape). Set here, it's the same wherever \
         you are. It takes the sky's colour; under water, the water's.",
    );
    ui.add_space(6.0);
    egui::Grid::new("interior_lights").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        row(ui, "Interior lights", |ui| {
            ui.add(egui::Slider::new(&mut p.interior_lights, 0.0..=2.0).text("the lamps in buildings (0: off)"));
        });
    });
    ui.add_space(6.0);
    ui.label(egui::RichText::new("Shadows").strong());
    ui.horizontal(|ui| {
        switch(ui, &mut p.shadows);
        ui.label("The sun and the moon cast shadows (open worlds)");
    });
    ui.horizontal(|ui| {
        switch(ui, &mut p.lamp_shadows);
        ui.label("Lamps do too: yours, the goal's, creatures', headlights, blasts (slow in big worlds)");
    });
    ui.add_space(4.0);
    egui::Grid::new("shadows").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        row(ui, "Out to", |ui| {
            let far = egui::Slider::new(&mut p.shadow_distance, 20.0..=1000.0).suffix(" m").text("from the eye").logarithmic(true);
            ui.add_enabled(p.shadows, far);
        });
        row(ui, "Cascades", |ui| {
            let cascades = egui::Slider::new(&mut p.shadow_cascades, 1..=4).text("more: sharper near, slower");
            ui.add_enabled(p.shadows, cascades);
        });
        row(ui, "Detail", |ui| {
            ui.add_enabled_ui(p.shadows || p.lamp_shadows, |ui| {
                ui.horizontal(|ui| {
                    for (k, size) in crate::shadows::MAP_SIZES.iter().enumerate() {
                        ui.selectable_value(&mut p.shadow_quality, k, format!("{size}"));
                    }
                    ui.label("texels across");
                });
            });
        });
        row(ui, "Edges", |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut p.soft_shadows, true, "Soft");
                ui.selectable_value(&mut p.soft_shadows, false, "Sharp");
            });
        });
    });
    ui.label(
        egui::RichText::new(
            "Indoors (in a building, under a roof) the sun's shadow keeps it dimmer. Mazes with ceilings and caves have a \
             fixed light that casts none. The flashlight's shadows are its own setting (below).",
        )
        .small()
        .weak(),
    );
    ui.add_space(6.0);
    ui.label(egui::RichText::new(worded("Flashlight ({flashlight})")).strong());
    egui::Grid::new("flashlight").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        row(ui, "Brightness", |ui| {
            ui.add(egui::Slider::new(&mut p.flashlight_power, 1.0e5..=4.0e7).suffix(" lm").logarithmic(true));
        });
        row(ui, "Range", |ui| {
            ui.add(egui::Slider::new(&mut p.flashlight_range, 5.0..=300.0).suffix(" m").logarithmic(true));
        });
        row(ui, "Beam", |ui| {
            ui.add(egui::Slider::new(&mut p.flashlight_beam, 5.0..=150.0).suffix("°").text("across"));
        });
        row(ui, "Shadows", |ui| {
            ui.checkbox(&mut p.flashlight_shadows, "what it lights casts shadows");
        });
    });
}

/// What the sky's like: skies made up ready, then each thing about it.
fn sky_settings(ui: &mut egui::Ui, s: &mut SkySettings) {
    ui.label(egui::RichText::new("Sky").strong());
    ui.horizontal_wrapped(|ui| {
        for preset in SkyPreset::ALL {
            if ui.selectable_label(*s == preset.settings(), preset.name()).on_hover_text(preset.about()).clicked() {
                *s = preset.settings();
            }
        }
    });
    // A colour of the sky's, to pick (kept just as it was unless it's changed).
    let colour = |ui: &mut egui::Ui, rgb: &mut [f32; 3], what: &str| {
        let mut bytes = rgb.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8);
        if ui.color_edit_button_srgb(&mut bytes).on_hover_text(what).changed() {
            *rgb = bytes.map(|c| c as f32 / 255.0);
        }
        ui.label(what);
    };
    egui::Grid::new("sky").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        row(ui, "Clouds", |ui| {
            ui.add(egui::Slider::new(&mut s.clouds, 0.0..=1.0).text("of the sky (none … covered over)").fixed_decimals(2));
        });
        row(ui, "Wind", |ui| {
            ui.add_enabled(s.clouds > 0.0, egui::Slider::new(&mut s.wind, 0.0..=40.0).suffix(" m/s").text("they drift"));
        });
        row(ui, "Cloud height", |ui| {
            let height = egui::Slider::new(&mut s.cloud_height, 100.0..=4000.0).suffix(" m").text("over the highest ground").logarithmic(true);
            ui.add_enabled(s.clouds > 0.0, height);
        });
        row(ui, "Cloud colour", |ui| {
            ui.horizontal(|ui| colour(ui, &mut s.cloud_color, "by day (greyer closed in, dark by night)"));
        });
        row(ui, "Deeper overhead", |ui| {
            ui.add(egui::Slider::new(&mut s.depth, 0.0..=1.0).text("all one colour … much deeper").fixed_decimals(2));
        });
        row(ui, "Colours", |ui| {
            ui.horizontal(|ui| {
                colour(ui, &mut s.day, "by day");
                colour(ui, &mut s.dusk, "at sunset");
                colour(ui, &mut s.night, "by night");
            });
        });
        row(ui, "Sun at noon", |ui| {
            // (Shown to the degree, kept as it is: a slider with so many
            // decimals rounds what it's given to them.)
            ui.add(egui::Slider::new(&mut s.noon, 5.0..=90.0).suffix("°").text("above the horizon").custom_formatter(|degrees, _| format!("{degrees:.0}")));
        });
        row(ui, "Sunrise", |ui| {
            ui.add(egui::Slider::new(&mut s.sunrise, -180.0..=180.0).suffix("°").text("round from the east").fixed_decimals(0));
        });
        row(ui, "Sunlight", |ui| {
            ui.add(egui::Slider::new(&mut s.sunlight, 0.0..=3.0).prefix("×").fixed_decimals(2));
        });
        row(ui, "Moonlight", |ui| {
            ui.add(egui::Slider::new(&mut s.moonlight, 0.0..=10.0).prefix("×").fixed_decimals(2));
        });
        row(ui, "Light all round", |ui| {
            ui.add(egui::Slider::new(&mut s.skylight, 0.0..=3.0).prefix("×").text("in the shade, and by night").fixed_decimals(2));
        });
        row(ui, "Light's colour", |ui| {
            ui.horizontal(|ui| {
                colour(ui, &mut s.sun_color, "the sun's");
                colour(ui, &mut s.moon_color, "the moon's");
            });
        });
        row(ui, "All round", |ui| {
            ui.horizontal(|ui| {
                colour(ui, &mut s.skylight_day, "by day");
                colour(ui, &mut s.skylight_night, "by night");
            });
        });
        row(ui, "Sun", |ui| {
            ui.add(egui::Slider::new(&mut s.sun_size, 0.3..=6.0).prefix("×").text("as big").logarithmic(true).fixed_decimals(2));
        });
        row(ui, "Moon", |ui| {
            ui.add(egui::Slider::new(&mut s.moon_size, 0.3..=8.0).prefix("×").text("as big").logarithmic(true).fixed_decimals(2));
        });
        row(ui, "Stars", |ui| {
            ui.add(egui::Slider::new(&mut s.stars, 0..=5000));
        });
        row(ui, "Star shape", |ui| {
            ui.horizontal(|ui| {
                for shape in crate::sky::StarShape::ALL {
                    ui.selectable_value(&mut s.star_shape, shape, shape.name());
                }
            });
        });
        row(ui, "Star size", |ui| {
            ui.add(egui::Slider::new(&mut s.star_size, 0.3..=8.0).prefix("×").text("as big").logarithmic(true).fixed_decimals(2));
        });
    });
    note(
        ui,
        "Over open worlds. Clouds covering most of the sky dim the sun and grey the sky. The sky made up ready that's \
         lit is the one these match; picking one sets all of them (not the time of day).",
    );
}

/// Whether blasts break the world, what of it, and how much of it at once;
/// and the world as it was made, made again.
fn destruction_page(ui: &mut egui::Ui, p: &mut PlayerSettings, (maze, game, mode): (&mut MazeSettings, &mut GameState, &mut ModeSettings), current: Option<&CurrentWorld>) {
    ui.horizontal(|ui| {
        switch(ui, &mut p.destruction);
        ui.label(egui::RichText::new("Blasts break the world").strong());
    });
    ui.add_space(4.0);
    ui.add_enabled_ui(p.destruction, |ui| {
        ui.horizontal(|ui| {
            switch(ui, &mut p.break_ground);
            ui.label("Terrain: the ground, rock, and a maze's or a dungeon's own walls");
        });
        ui.horizontal(|ui| {
            switch(ui, &mut p.break_built);
            ui.label("Structures: buildings, and the pieces you've put up");
        });
        ui.horizontal(|ui| {
            switch(ui, &mut p.collapse);
            ui.label("What's left with nothing holding it up falls");
        });
        ui.add_space(4.0);
        egui::Grid::new("destruction").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
            row(ui, "Craters", |ui| {
                ui.add(egui::Slider::new(&mut p.crater, crate::destruction::SIZES).prefix("×").text("as big").logarithmic(true).fixed_decimals(2));
            });
            row(ui, "Rubble", |ui| {
                ui.add(egui::Slider::new(&mut p.gibs, 0..=1500).text("pieces kept at once (0: none)"));
            });
        });
    });
    ui.add_space(6.0);
    if let Some(c) = current {
        let whole = ui.add_enabled(!game.regenerate, egui::Button::new("Make this world whole again").min_size([0.0, 26.0].into()));
        if whole.on_hover_text("The same world made afresh, everything put up or spawned in it gone").clicked() {
            *maze = c.settings.clone();
            if !mode.mode.minigame() {
                mode.real();
            }
            (game.regenerate, game.menu_open) = (true, false);
        }
    }
    note(
        ui,
        "Rockets, grenades, charges, bombers and vehicles blowing up take bites out of whatever's near: craters you can shelter in, holes to \
         shoot and climb through. The bottom of the world stays, so nobody's dropped out of it. Creatures find their way through what's \
         left. The spawn menu's Cut tool cuts neater holes, and can put them back. The minigames keep their worlds whole, but for \
         Demolition.",
    );
}

/// Models or pictures; what's torn apart and what breaks; the warps'
/// pictures.
fn effects_page(ui: &mut egui::Ui, p: &mut PlayerSettings, models: &mut bool, views: &mut crate::warp_view::ViewSettings) {
    ui.horizontal(|ui| {
        switch(ui, models);
        ui.label(worded("3D models for the creatures and the weapons ({models}); off, pictures"));
    });
    ui.horizontal(|ui| {
        switch(ui, &mut p.ragdolls);
        ui.label("Ragdoll living creatures: knocked hard, they go limp, then get up");
    });
    ui.horizontal(|ui| {
        switch(ui, &mut p.show_hitboxes);
        ui.label("Show hitboxes: creatures, the player, vehicles, props and ragdolls (nearby)");
    });
    ui.horizontal(|ui| {
        switch(ui, &mut p.show_wireframe);
        ui.label("Show the world's wireframe: every triangle of the level's own meshes, outlined");
    });
    ui.horizontal(|ui| {
        switch(ui, &mut p.show_nav);
        ui.label("Show the nav: the ways creatures find (jumps orange, drops purple) and their routes");
    });
    ui.add_space(4.0);
    egui::Grid::new("gibs").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        row(ui, "Pieces kept", |ui| {
            ui.add(egui::Slider::new(&mut p.gibs, 0..=1500).text("of what's torn apart (0: none)"));
        });
        row(ui, "Breakable", |ui| {
            ui.horizontal(|ui| {
                switch(ui, &mut p.prop_damage);
                ui.label("crates, wood, ice and foam break under shots, blasts, blows and hard knocks");
            });
        });
        row(ui, "Buildings in full", |ui| {
            ui.add(egui::Slider::new(&mut p.building_detail, 0.0..=600.0).step_by(5.0).suffix(" m").text("from the camera (0: none)"));
        });
        row(ui, "And until", |ui| {
            ui.add(egui::Slider::new(&mut p.building_slack, 0.0..=100.0).step_by(1.0).suffix(" m").text("further off than that"));
        });
    });
    note(ui, "A building near the camera is drawn in full: its rooms, its stairs, its panes of glass. Further off it's drawn as its outside alone, its windows painted on, which is much less to draw. One that's come near stays in full until it's that much further off again, so it doesn't change back and forth at the edge. Aiming, both are as many times further as the view's magnified.");
    ui.add_space(4.0);
    warp_pictures(ui, views);
}

/// The pictures through the warps: how many at once, how sharp, how deep.
fn warp_pictures(ui: &mut egui::Ui, views: &mut crate::warp_view::ViewSettings) {
    egui::Grid::new("warp_pictures").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        row(ui, "Through warps", |ui| {
            ui.add(egui::Slider::new(&mut views.views, 0..=crate::warp_view::MOST).text("live pictures at once (0: none)"));
        });
        row(ui, "How deep", |ui| {
            ui.add(egui::Slider::new(&mut views.depth, 1..=crate::warp_view::DEEPEST).text("warps, one seen through the next"));
        });
        row(ui, "Their detail", |ui| {
            let (least, most) = crate::warp_view::ViewSettings::DETAIL;
            ui.add(egui::Slider::new(&mut views.detail, least..=most).custom_formatter(|v, _| format!("{:.0}%", v * 100.0)).text("of the view's size"));
        });
        row(ui, "Without end", |ui| {
            ui.horizontal(|ui| {
                switch(ui, &mut views.endless);
                ui.label("past the last of them, what was drawn the frame before");
            });
        });
    });
    note(ui, "Each end in sight shows what's beyond its twin, and the ends seen in that picture what's beyond theirs, as deep as it says (two facing each other: a corridor), those biggest on the screen first; each picture is the world drawn again, so more, or sharper, is slower. The rest show what was drawn the frame before, so a corridor goes on without end, each doorway a frame behind the last (off: their pair's colour).");
}

fn combo<T: PartialEq + Copy>(ui: &mut egui::Ui, id: &str, value: &mut T, all: &[T], name: fn(T) -> &'static str) {
    egui::ComboBox::from_id_salt(id).selected_text(name(*value)).width(300.0).show_ui(ui, |ui| {
        for v in all {
            ui.selectable_value(value, *v, name(*v));
        }
    });
}

fn row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.label(label);
    add(ui);
    ui.end_row();
}

/// A note in small, faint writing, wrapped to the room there is (in a
/// grid's cell too, where a plain label would run on to the right).
fn note(ui: &mut egui::Ui, text: &str) {
    ui.add(egui::Label::new(egui::RichText::new(text).small().weak()).wrap());
}

/// The kinds of world, picked by category: the categories, then the
/// worlds of the one the kind picked is in. Each category remembers which
/// of its worlds was picked last, to go back to.
fn world_picker(ui: &mut egui::Ui, kind: &mut Kind) {
    let id = egui::Id::new("worlds_picked_last");
    let mut last: [Kind; Group::ALL.len()] = ui.data(|d| d.get_temp(id)).unwrap_or(Group::ALL.map(|g| g.kinds()[0]));
    let group = kind.group();
    row(ui, "Category", |ui| {
        ui.horizontal_wrapped(|ui| {
            for (g, picked) in Group::ALL.into_iter().zip(last) {
                if ui.selectable_label(group == g, g.name()).on_hover_text(g.about()).clicked() && g != group {
                    *kind = picked;
                }
            }
        });
    });
    row(ui, "World", |ui| {
        ui.horizontal_wrapped(|ui| {
            for &k in kind.group().kinds() {
                ui.selectable_value(kind, k, k.name());
            }
        });
    });
    last[Group::ALL.iter().position(|g| *g == kind.group()).unwrap_or(0)] = *kind;
    ui.data_mut(|d| d.insert_temp(id, last));
}

fn procedural_settings(ui: &mut egui::Ui, s: &mut ProcSettings) {
    world_picker(ui, &mut s.kind);
    row(ui, "Vehicles", |ui| {
        ui.checkbox(&mut s.vehicles, "A motorcycle, a sedan, a jeep and a helicopter parked near the start");
    });
    match s.kind {
        Kind::Islands => {
            let i = &mut s.islands;
            row(ui, "Layout", |ui| {
                ui.horizontal(|ui| {
                    for l in IslandLayout::ALL {
                        ui.selectable_value(&mut i.layout, l, l.name());
                    }
                });
            });
            let label = if i.layout == IslandLayout::Descent { "Side islands" } else { "Islands" };
            row(ui, label, |ui| {
                ui.add(egui::Slider::new(&mut i.count, 4..=80));
            });
            row(ui, "Shapes", |ui| combo(ui, "island_shape", &mut i.shape, &IslandShape::ALL, IslandShape::name));
            row(ui, "Island size", |ui| {
                ui.add(egui::Slider::new(&mut i.size, 3.0..=20.0).suffix(" m"));
            });
            if i.layout == IslandLayout::Descent {
                row(ui, "Height", |ui| {
                    ui.add(egui::Slider::new(&mut i.height, 50.0..=1000.0).suffix(" m").text("top to bottom"));
                });
                row(ui, "Trees", |ui| {
                    ui.add(egui::Slider::new(&mut i.trees, 0.0..=1.0).fixed_decimals(2));
                });
                ui.label("");
                note(
                    ui,
                    "No paths: drop from island to island (about 9 m each), from the top down to the goal at the \
                     bottom. Side islands branch off the way down.",
                );
                ui.end_row();
                return;
            }
            row(ui, "Gaps", |ui| {
                ui.add(egui::Slider::new(&mut i.gap, 4.0..=40.0).suffix(" m"));
            });
            row(ui, "Height steps", |ui| {
                ui.add(egui::Slider::new(&mut i.rise, 0.0..=20.0).suffix(" m").text("per path at most"));
            });
            row(ui, "Paths", |ui| combo(ui, "path_style", &mut i.path, &PathStyle::ALL, PathStyle::name));
            row(ui, "Path width", |ui| {
                ui.add(egui::Slider::new(&mut i.width, 1.0..=5.0).suffix(" m"));
            });
            row(ui, "Route", |ui| combo(ui, "island_algorithm", &mut i.algorithm, &Algorithm::ALL, Algorithm::name));
            row(ui, "Loops", |ui| {
                ui.add(egui::Slider::new(&mut i.loops, 0.0..=1.0).text("of dead ends joined").fixed_decimals(2));
            });
            row(ui, "Trees", |ui| {
                ui.add(egui::Slider::new(&mut i.trees, 0.0..=1.0).fixed_decimals(2));
            });
        }
        Kind::Terrain => {
            let t = &mut s.terrain;
            row(ui, "Style", |ui| combo(ui, "terrain_style", &mut t.style, &TerrainStyle::ALL, TerrainStyle::name));
            row(ui, "Biome", |ui| {
                egui::ComboBox::from_id_salt("terrain_biome").selected_text(t.biome.name()).width(300.0).show_ui(ui, |ui| {
                    for biome in Biome::ALL {
                        ui.selectable_value(&mut t.biome, biome, biome.name()).on_hover_text(biome.about());
                    }
                });
            });
            row(ui, "Size", |ui| {
                ui.add(egui::Slider::new(&mut t.size, 128.0..=1024.0).suffix(" m"));
            });
            row(ui, "Height", |ui| {
                ui.add(egui::Slider::new(&mut t.height, 5.0..=200.0).suffix(" m"));
            });
            row(ui, "Hill size", |ui| {
                ui.add(egui::Slider::new(&mut t.feature, 30.0..=400.0).suffix(" m"));
            });
            row(ui, "Roughness", |ui| {
                ui.add(egui::Slider::new(&mut t.roughness, 0.3..=0.7).fixed_decimals(2));
            });
            row(ui, "Sea level", |ui| {
                ui.add(egui::Slider::new(&mut t.water, 0.0..=0.7).text("of the height").fixed_decimals(2));
            });
            row(ui, "Trees", |ui| {
                ui.add(egui::Slider::new(&mut t.trees, 0.0..=1.0).fixed_decimals(2));
            });
        }
        Kind::City => {
            let c = &mut s.city;
            row(ui, "Layout", |ui| {
                ui.horizontal(|ui| {
                    for l in CityLayout::ALL {
                        ui.selectable_value(&mut c.layout, l, l.name());
                    }
                });
            });
            row(ui, "Size", |ui| {
                ui.add(egui::Slider::new(&mut c.size, 200.0..=1200.0).suffix(" m"));
            });
            let block = if c.layout == CityLayout::Grid { "Block size" } else { "Junction spacing" };
            row(ui, block, |ui| {
                ui.add(egui::Slider::new(&mut c.block, 40.0..=160.0).suffix(" m"));
            });
            row(ui, "Street width", |ui| {
                ui.add(egui::Slider::new(&mut c.road, 6.0..=16.0).suffix(" m"));
            });
            row(ui, "Overpasses", |ui| {
                ui.add(egui::Slider::new(&mut c.overpasses, 0..=3).text("elevated roads"));
            });
            row(ui, "Underpasses", |ui| {
                ui.add(egui::Slider::new(&mut c.underpasses, 0..=3).text("sunken roads"));
            });
            row(ui, "Tallest towers", |ui| {
                ui.add(egui::Slider::new(&mut c.height, 20.0..=300.0).suffix(" m"));
            });
            row(ui, "Density", |ui| {
                ui.add(egui::Slider::new(&mut c.density, 0.2..=1.0).fixed_decimals(2));
            });
            row(ui, "Parks", |ui| {
                ui.add(egui::Slider::new(&mut c.parks, 0.0..=0.5).fixed_decimals(2));
            });
            row(ui, "Interiors", |ui| {
                ui.checkbox(&mut c.interiors, "Buildings to go into: doors, rooms, stairs up every storey (and onto flat roofs)");
            });
        }
        Kind::Castle => {
            let c = &mut s.castle;
            row(ui, "Size", |ui| {
                ui.add(egui::Slider::new(&mut c.size, 60.0..=220.0).suffix(" m").text("across the ward"));
            });
            row(ui, "Sides", |ui| {
                ui.add(egui::Slider::new(&mut c.sides, 4..=8).text("a tower at each corner")).on_hover_text("As many as are long enough at that size: fewer, in a small castle");
            });
            row(ui, "Walls", |ui| {
                ui.add(egui::Slider::new(&mut c.walls, 5.0..=18.0).suffix(" m").text("high"));
            });
            row(ui, "Towers", |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut c.round, true, "Round");
                    ui.selectable_value(&mut c.round, false, "Square");
                });
            });
            row(ui, "Keep", |ui| {
                ui.add(egui::Slider::new(&mut c.keep, 1..=8).text("storeys"));
            });
            row(ui, "Moat", |ui| {
                ui.checkbox(&mut c.moat, "Round the walls, a bridge over it before the gate");
            });
            row(ui, "Ward", |ui| {
                ui.add(egui::Slider::new(&mut c.ward, 0.0..=1.0).text("a hall, a store, a well, crates").fixed_decimals(2));
            });
            row(ui, "Trees", |ui| {
                ui.add(egui::Slider::new(&mut c.trees, 0.0..=1.0).text("in the meadow").fixed_decimals(2));
            });
            ui.label("");
            note(
                ui,
                "A ward within curtain walls. The start's down the road from the gate; the goal's on the keep's roof: \
                 over the bridge, in at the gate, into the keep and up its stairs. Flights either side of the gate go up \
                 to the walk along the walls, and steps from that onto each tower.",
            );
            ui.end_row();
        }
        Kind::Megastructure => {
            let m = &mut s.mega;
            row(ui, "Floors", |ui| {
                ui.add(egui::Slider::new(&mut m.floors, 2..=60).text("each half a storey up"));
            });
            row(ui, "Wing width", |ui| {
                ui.add(egui::Slider::new(&mut m.across, 2..=6).text("rooms across (×4 m)"));
            });
            row(ui, "Depth", |ui| {
                ui.add(egui::Slider::new(&mut m.deep, 3..=10).text("rooms (×4 m)"));
            });
            row(ui, "Climbs outside", |ui| {
                ui.add(egui::Slider::new(&mut m.parkour, 0.0..=1.0).text("of the ways up").fixed_decimals(2));
            });
            row(ui, "Loops", |ui| {
                ui.add(egui::Slider::new(&mut m.loops, 0.0..=1.0).text("of dead ends joined").fixed_decimals(2));
            });
            ui.label("");
            note(
                ui,
                "A tower in two wings with floors staggered by half a storey. Each floor's stairs lead up to the \
                 other wing's next; some ways up go outside, jumping along the walls. The goal's on the roof.",
            );
            ui.end_row();
        }
        Kind::Course => {
            let c = &mut s.course;
            row(ui, "Length", |ui| {
                ui.add(egui::Slider::new(&mut c.length, 200.0..=10000.0).suffix(" m").logarithmic(true));
            });
            row(ui, "Width", |ui| {
                ui.add(egui::Slider::new(&mut c.width, 4.0..=40.0).suffix(" m"));
            });
            row(ui, "Narrowing", |ui| {
                ui.add(egui::Slider::new(&mut c.narrowing, 0.0..=0.8).text("of the width, in places").fixed_decimals(2));
            });
            row(ui, "Turns", |ui| {
                ui.add(egui::Slider::new(&mut c.curves, 0.0..=1.0).text("of the pieces").fixed_decimals(2));
            });
            row(ui, "Sharpness", |ui| {
                ui.add(egui::Slider::new(&mut c.sharpness, 0.0..=1.0).text("sweeping … hairpins").fixed_decimals(2));
            });
            row(ui, "Banking", |ui| {
                ui.add(egui::Slider::new(&mut c.banking, 0.0..=45.0).suffix("°").text("into the tightest turns"));
            });
            row(ui, "Hills", |ui| {
                ui.add(egui::Slider::new(&mut c.hills, 0.0..=40.0).suffix("°").text("steepest slope"));
            });
            row(ui, "Descent", |ui| {
                ui.add(egui::Slider::new(&mut c.descent, 0.0..=150.0).suffix(" m per km").text("down overall"));
            });
            row(ui, "Built for", |ui| {
                ui.add(egui::Slider::new(&mut c.speed, 10.0..=80.0).suffix(" m/s").text("gentler crests and longer bends the faster"))
                    .on_hover_text("Crests no sharper than a car this fast keeps its wheels on over; turns and slopes come in and go out over about a second at this speed");
            });
            row(ui, "Jumps", |ui| {
                ui.add(egui::Slider::new(&mut c.jumps, 0..=20));
            });
            row(ui, "Jump speed", |ui| {
                ui.add(egui::Slider::new(&mut c.jump_speed, 10.0..=50.0).suffix(" m/s").text("to clear the gap"));
            });
            row(ui, "Kicker", |ui| {
                ui.add(egui::Slider::new(&mut c.kick, 3.0..=35.0).suffix("°"));
            });
            row(ui, "Gap", |ui| {
                ui.add(egui::Slider::new(&mut c.gap, 4.0..=80.0).suffix(" m"));
            });
            row(ui, "Loops", |ui| {
                ui.add(egui::Slider::new(&mut c.loops, 0..=10));
            });
            row(ui, "Loop size", |ui| {
                ui.add(egui::Slider::new(&mut c.loop_radius, 4.0..=30.0).suffix(" m").text("radius"));
            });
            row(ui, "Barriers", |ui| {
                ui.horizontal(|ui| {
                    for k in Barrier::ALL {
                        ui.selectable_value(&mut c.barrier, k, k.name());
                    }
                });
            });
            row(ui, "Road depth", |ui| {
                ui.add(egui::Slider::new(&mut c.thickness, 0.2..=6.0).suffix(" m"));
            });
            row(ui, "Blocks", |ui| {
                ui.add(egui::Slider::new(&mut c.obstacles, 0.0..=1.0).text("lying in the road").fixed_decimals(2));
            });
            row(ui, "Decoration", |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut c.arches, "Arches over the road");
                    ui.checkbox(&mut c.sea, "A sea far below");
                });
            });
            ui.label("");
            note(
                ui,
                "A road through the sky from the start pad (with the vehicles) to the finish. A car leaving a \
                 kicker at the jump speed clears its gap (faster lands further down the landing). Loops need \
                 speed, or sticky wheels (Settings › Vehicles).",
            );
            ui.end_row();
        }
        Kind::Flat => {
            let f = &mut s.flat;
            row(ui, "Size", |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::Slider::new(&mut f.width, 20.0..=2000.0).logarithmic(true).suffix(" m").fixed_decimals(0)).on_hover_text("Across");
                    ui.label("by");
                    ui.add(egui::Slider::new(&mut f.length, 20.0..=2000.0).logarithmic(true).suffix(" m").fixed_decimals(0)).on_hover_text("Along, from the start to the goal");
                });
            });
            row(ui, "Made of", |ui| {
                ui.horizontal_wrapped(|ui| {
                    for surface in Surface::ALL {
                        ui.selectable_value(&mut f.surface, surface, surface.name());
                    }
                });
            });
            row(ui, "Round it", |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut f.walls, "Walls");
                    ui.checkbox(&mut f.ceiling, "A ceiling");
                    ui.add_enabled(f.walls || f.ceiling, egui::Slider::new(&mut f.height, 2.5..=30.0).suffix(" m").text("high").fixed_decimals(1));
                });
            });
            row(ui, "Lamps", |ui| {
                ui.horizontal(|ui| {
                    ui.add_enabled(f.ceiling, egui::Checkbox::new(&mut f.lamps, "Along the ceiling"));
                    ui.add_enabled(f.ceiling && f.lamps, egui::Slider::new(&mut f.spacing, 3.0..=40.0).suffix(" m").text("apart").fixed_decimals(0));
                });
            });
            ui.label("");
            note(
                ui,
                "Flat ground and nothing else, to build on and try things out on. With walls and a ceiling it's a hall: \
                 no sky, and no light but its lamps' (and yours), as bright whatever the time of day; their brightness is \
                 \"Interior lights\" on the Sky and light page. With a ceiling alone it's a roof on posts. Lamps are no \
                 nearer each other than three quarters of the ceiling's height, and there are at most 2500 of them.",
            );
            ui.end_row();
        }
        Kind::Towers => {
            let t = &mut s.towers;
            row(ui, "How many", |ui| {
                ui.add(egui::Slider::new(&mut t.count, 1..=40));
            });
            row(ui, "Tallest", |ui| {
                ui.add(egui::Slider::new(&mut t.height, 2.0..=24.0).suffix(" m").text("the rest down to half that"));
            });
            row(ui, "Bricks", |ui| {
                ui.add(egui::Slider::new(&mut t.brick, 0.4..=2.0).suffix(" m").text("long; blocks and planks to match"));
            });
            row(ui, "Made of", |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut t.stuff, None, "A mix");
                    for stuff in Stuff::ALL {
                        ui.selectable_value(&mut t.stuff, Some(stuff), stuff.name());
                    }
                });
            });
            row(ui, "Also", |ui| {
                ui.checkbox(&mut t.walls, "Walls laid like brickwork, and pyramids");
            });
            ui.label("");
            note(
                ui,
                "Towers of blocks, of planks laid across each other and of bricks laid like brickwork, asleep until \
                 something touches them. At most 3000 pieces in all: past that, fewer are built. The Physics page's \
                 \"Wake all\" tests whether they stand by themselves.",
            );
            ui.end_row();
        }
        Kind::Proving => {
            let p = &mut s.proving;
            row(ui, "Heap", |ui| {
                ui.add(egui::Slider::new(&mut p.heap, 0..=300).text("crates"));
            });
            row(ui, "Dropped from", |ui| {
                ui.add(egui::Slider::new(&mut p.drop, 0.0..=20.0).suffix(" m"));
            });
            row(ui, "Pyramid", |ui| {
                ui.add(egui::Slider::new(&mut p.rows, 2..=14).text("crates along the bottom"));
            });
            row(ui, "Dominoes", |ui| {
                ui.add(egui::Slider::new(&mut p.dominoes, 0..=150));
            });
            ui.label("");
            note(
                ui,
                "A station for each test: a pyramid of crates; a heap dropped as the world's made (does it settle and \
                 sleep?); dominoes to knock over; a slope with a block of each stuff and balls to roll; a bridge of \
                 planks on hinges; balls hanging on ropes. All but the heap stand asleep: \"Wake all\" on the \
                 Physics page sets them going.",
            );
            ui.end_row();
        }
        Kind::Staircase => {
            let t = &mut s.stairs;
            row(ui, "Pattern", |ui| combo(ui, "stair_pattern", &mut t.pattern, &StairPattern::ALL, StairPattern::name));
            row(ui, "Blocks", |ui| {
                ui.horizontal(|ui| {
                    // (Square ones staggered as well, where the pattern can be.)
                    let staggers = t.pattern.staggers();
                    for k in BlockShape::ALL {
                        let square = k == BlockShape::Square && staggers;
                        if ui.selectable_label(t.shape == k && !(square && t.staggered), k.name()).clicked() {
                            (t.shape, t.staggered) = (k, false);
                        }
                        if square && ui.selectable_label(t.shape == k && t.staggered, "Square (staggered)").clicked() {
                            (t.shape, t.staggered) = (k, true);
                        }
                    }
                })
                .response
                .on_hover_text("Staggered: each block a step from each beside it, in rings diagonally round the middle, as the corner stack's are");
            });
            row(ui, "Block width", |ui| {
                ui.add(egui::Slider::new(&mut t.width, 0.1..=100.0).suffix(" m").logarithmic(true));
            });
            row(ui, "Step height", |ui| {
                ui.add(egui::Slider::new(&mut t.step, 0.05..=100.0).suffix(" m").logarithmic(true).text("1 m: each step a hop"));
            });
            let across = if t.pattern == StairPattern::Zigzag { "blocks to a run" } else { "blocks across" };
            row(ui, "Pattern width", |ui| {
                ui.add(egui::Slider::new(&mut t.across, 2..=2000).text(across).logarithmic(true));
            });
            if t.pattern.sets_length() {
                row(ui, "Pattern length", |ui| {
                    ui.add(egui::Slider::new(&mut t.long, 2..=2000).text("blocks along").logarithmic(true)).on_hover_text(
                        "Longer than it's wide: a pyramid has a ridge, a bowl a trough, the spiral's a racetrack, the \
                         stairwell oblong, and the corner stack's cut short",
                    );
                });
            }
            if t.pattern.sets_height() {
                let up = if t.pattern == StairPattern::Terraces { "steps up at most" } else { "steps up" };
                row(ui, "Pattern height", |ui| {
                    ui.add(egui::Slider::new(&mut t.high, 1..=10_000).text(up).logarithmic(true));
                });
            }
            row(ui, "Reverse", |ui| {
                ui.checkbox(&mut t.reverse, "Start on the highest block, the goal on the lowest");
            });
            ui.label("");
            note(
                ui,
                "Blocks in the sky, from the lowest (the start) to the highest (the goal), or reversed, from the highest \
                 down. Steps up to 0.3 m are walked up, higher ones jumped, up to 1.1 m; higher than that, it's a climb \
                 for the grapple, a blink or a rocket. Off the edge is a fall back to the last block stood on. Smaller, \
                 if it's too many triangles. A new seed, a new colour.",
            );
            ui.end_row();
        }
        Kind::Columns => {
            let c = &mut s.columns;
            row(ui, "Pillars", |ui| {
                ui.add(egui::Slider::new(&mut c.count, 10..=2000).logarithmic(true));
            });
            row(ui, "Narrowest", |ui| {
                ui.add(egui::Slider::new(&mut c.narrowest, 0.5..=30.0).suffix(" m").logarithmic(true));
            });
            row(ui, "Widest", |ui| {
                ui.add(egui::Slider::new(&mut c.widest, 0.5..=30.0).suffix(" m").logarithmic(true));
            });
            c.widest = c.widest.max(c.narrowest);
            row(ui, "Gaps", |ui| {
                ui.add(egui::Slider::new(&mut c.gap, 0.2..=30.0).suffix(" m").logarithmic(true).text("a step … the rope only"))
                    .on_hover_text("The least gap between pillars off the way across (a running jump carries about 3 m); the way across is always in hops");
            });
            row(ui, "Tops vary", |ui| {
                ui.add(egui::Slider::new(&mut c.vary, 0.0..=60.0).suffix(" m").text("in height"));
            });
            row(ui, "Depth", |ui| {
                ui.add(egui::Slider::new(&mut c.depth, 1.0..=400.0).suffix(" m").logarithmic(true).text("each goes down, about"));
            });
            row(ui, "Shape", |ui| {
                ui.horizontal(|ui| {
                    for k in BlockShape::ALL {
                        ui.selectable_value(&mut c.shape, k, k.name());
                    }
                });
            });
            row(ui, "Ground", |ui| {
                ui.add(egui::Slider::new(&mut c.ground, 10.0..=5000.0).suffix(" m").logarithmic(true).text("below the lowest top"));
            });
            ui.label("");
            note(
                ui,
                "Pillars hanging in the air, a way across them in running jumps from the start to the goal. \
                 The ground can't be reached: fall, and you're back on the last pillar you stood on.",
            );
            ui.end_row();
        }
        Kind::Mountain => {
            let m = &mut s.mountain;
            row(ui, "Height", |ui| {
                ui.add(egui::Slider::new(&mut m.height, 10.0..=10_000.0).suffix(" m").logarithmic(true));
            });
            row(ui, "Steepness", |ui| {
                ui.add(egui::Slider::new(&mut m.steepness, 0.25..=2.5).text("up for each across (the foot widens as it's gentler)").fixed_decimals(2));
            });
            row(ui, "Path", |ui| {
                ui.add(egui::Slider::new(&mut m.friendliness, 0.0..=1.0).text("rough … friendly").fixed_decimals(2))
                    .on_hover_text("1: a road 6 m wide climbing 8%, railed, with lay-bys; 0: a metre-wide track of rough steps as steep as can be walked, broken by gaps to jump");
            });
            row(ui, "Trees", |ui| {
                ui.add(egui::Slider::new(&mut m.trees, 0.0..=1.0).text("low down").fixed_decimals(2));
            });
            ui.label("");
            note(
                ui,
                "One mountain, its path spiralling from the foot (the start) to the top (the goal). At 10 km it's tens \
                 of kilometres across and the road about 100 km long. Vehicles are parked at the foot when the path's \
                 wide enough to drive.",
            );
            ui.end_row();
        }
        Kind::Canyon => {
            let c = &mut s.canyon;
            row(ui, "Size", |ui| {
                ui.add(egui::Slider::new(&mut c.size, 256.0..=1024.0).suffix(" m"));
            });
            row(ui, "Depth", |ui| {
                ui.add(egui::Slider::new(&mut c.depth, 10.0..=160.0).suffix(" m").text("rim to floor"));
            });
            row(ui, "Floor", |ui| {
                ui.add(egui::Slider::new(&mut c.width, 16.0..=120.0).suffix(" m").text("wide"));
            });
            row(ui, "Winding", |ui| {
                ui.add(egui::Slider::new(&mut c.winding, 0.0..=1.0).fixed_decimals(2));
            });
            row(ui, "Side canyons", |ui| {
                ui.add(egui::Slider::new(&mut c.branches, 0..=8).text("climbing to the rim"));
            });
            row(ui, "Bridges", |ui| {
                ui.add(egui::Slider::new(&mut c.bridges, 0..=6).text("of rope, rim to rim"));
            });
            row(ui, "Stream", |ui| {
                ui.checkbox(&mut c.stream, "Along the floor, from a pool at its head to one at its foot");
            });
            row(ui, "Trees", |ui| {
                ui.add(egui::Slider::new(&mut c.trees, 0.0..=1.0).fixed_decimals(2));
            });
            ui.label("");
            note(
                ui,
                "A gorge winding across a plateau of red rock, its walls in risers and benches. The start's on its floor, \
                 at the head; the side canyons are the ways up to the rim, on foot or on wheels. It's cut no deeper than \
                 a sixth of the size, its floor no wider than a fifth.",
            );
            ui.end_row();
        }
        Kind::Caves => {
            let c = &mut s.caves;
            row(ui, "Chambers", |ui| {
                ui.add(egui::Slider::new(&mut c.chambers, 2..=40));
            });
            row(ui, "Chamber size", |ui| {
                ui.add(egui::Slider::new(&mut c.size, 8.0..=60.0).suffix(" m").text("across, about"));
            });
            row(ui, "Tunnels", |ui| {
                ui.add(egui::Slider::new(&mut c.tunnels, 4.0..=14.0).suffix(" m").text("wide"));
            });
            row(ui, "Descent", |ui| {
                ui.add(egui::Slider::new(&mut c.descent, 0.0..=200.0).suffix(" m").text("down to the deepest"))
                    .on_hover_text("As far as the tunnels can take it: none slopes more than can be walked");
            });
            row(ui, "Loops", |ui| {
                ui.add(egui::Slider::new(&mut c.loops, 0.0..=1.0).text("of the other ways round").fixed_decimals(2));
            });
            row(ui, "Water", |ui| {
                ui.add(egui::Slider::new(&mut c.water, 0.0..=6.0).suffix(" m").text("deep at the bottom (0: dry)"));
            });
            row(ui, "Formations", |ui| {
                ui.add(egui::Slider::new(&mut c.formations, 0.0..=1.0).text("stalagmites, stalactites, columns").fixed_decimals(2));
            });
            row(ui, "Crystals", |ui| {
                ui.add(egui::Slider::new(&mut c.crystals, 0.0..=1.0).text("of the chambers glow with them").fixed_decimals(2));
            });
            ui.label("");
            note(
                ui,
                "Chambers in the rock and the tunnels between them, winding down from the first (the start, by the \
                 lantern) to the deepest (the goal, on an island if there's water). Dark, as a maze with a ceiling is: \
                 there's the lamp you carry, the flashlight (I), and the crystals.",
            );
            ui.end_row();
        }
        Kind::Waves => {
            let w = &mut s.waves;
            row(ui, "Moving", |ui| {
                ui.checkbox(&mut w.dynamic, "The waves run (off: the floor holds still as they are at the start)");
            });
            row(ui, "Height", |ui| {
                ui.add(egui::Slider::new(&mut w.amplitude, 0.0..=10.0).suffix(" m").text("the biggest, middle to crest"));
            });
            row(ui, "Length", |ui| {
                ui.add(egui::Slider::new(&mut w.wavelength, 5.0..=200.0).suffix(" m").logarithmic(true).text("crest to crest"));
            });
            row(ui, "Speed", |ui| {
                ui.add(egui::Slider::new(&mut w.speed, 0.0..=20.0).suffix(" m/s"));
            });
            row(ui, "Trains", |ui| {
                ui.add(egui::Slider::new(&mut w.trains, 1..=6).text("of waves, each its own way"));
            });
            row(ui, "Size", |ui| {
                ui.add(egui::Slider::new(&mut w.extent, 20.0..=2000.0).suffix(" m").logarithmic(true));
            });
            row(ui, "Grid", |ui| {
                ui.add(egui::Slider::new(&mut w.cell, 1.0..=8.0).suffix(" m").text("between points (coarser on a big floor)"));
            });
            ui.label("");
            note(
                ui,
                "A floor of solid ground rolling with waves: walk, drive and spawn props on it and ride them. Pausing (K) \
                 holds them still. Off the edge is a fall.",
            );
            ui.end_row();
        }
        Kind::Skate => {
            let k = &mut s.skate;
            row(ui, "Size", |ui| {
                ui.add(egui::Slider::new(&mut k.size, 36.0..=160.0).suffix(" m").text("long, three fifths as wide"));
            });
            row(ui, "Ramps", |ui| {
                ui.add(egui::Slider::new(&mut k.height, 0.8..=3.6).suffix(" m").text("high; the bowls as deep").fixed_decimals(1));
            });
            row(ui, "Bowls", |ui| {
                ui.add(egui::Slider::new(&mut k.bowls, 0..=3));
            });
            row(ui, "Obstacles", |ui| {
                ui.add(egui::Slider::new(&mut k.obstacles, 0.0..=1.0).text("a mini ramp, funboxes, spines, rollers").fixed_decimals(2));
            });
            row(ui, "Rails", |ui| {
                ui.add(egui::Slider::new(&mut k.rails, 0.0..=1.0).text("and ledges, and pads").fixed_decimals(2));
            });
            row(ui, "Lamps", |ui| {
                ui.checkbox(&mut k.lamps, "On posts round it (try it at night)");
            });
            ui.label("");
            note(
                ui,
                "A slab of concrete with ramps round it, bowls sunk into it and things to ride over on its floor: for the \
                 surfboard (Settings › Mobility; Ctrl rides it), a motorcycle, or feet. The start's by the car park; the \
                 goal's in the bottom of the first bowl, down the channel into it.",
            );
            ui.end_row();
        }
        Kind::Planetoids => {
            let k = &mut s.planetoids;
            row(ui, "Planetoids", |ui| {
                ui.add(egui::Slider::new(&mut k.count, 1..=40).text("fewer, if no more fit in the shell"));
            });
            row(ui, "Size", |ui| {
                ui.add(egui::Slider::new(&mut k.size, 6.0..=45.0).suffix(" m").text("a round one's radius"));
            });
            row(ui, "Variety", |ui| {
                ui.add(egui::Slider::new(&mut k.variety, 0.0..=1.0).text("in their sizes").fixed_decimals(2));
            });
            row(ui, "Shapes", |ui| {
                ui.add(egui::Slider::new(&mut k.shapes, 0.0..=1.0).text("blocks, pills, drums and rings among the round ones").fixed_decimals(2));
            });
            row(ui, "Gap", |ui| {
                ui.add(egui::Slider::new(&mut k.gap, 2.0..=40.0).suffix(" m").text("between their surfaces (near enough is a jump)"));
            });
            row(ui, "Beams", |ui| {
                ui.checkbox(&mut k.bridges, "Between them, to walk along (and pillars from the shell)");
            });
            row(ui, "Bumps", |ui| {
                ui.add(egui::Slider::new(&mut k.bumps, 0.0..=1.0).text("hills on the round ones").fixed_decimals(2));
            });
            row(ui, "Trees", |ui| {
                ui.add(egui::Slider::new(&mut k.trees, 0.0..=1.0).fixed_decimals(2));
            });
            row(ui, "Shell", |ui| {
                egui::ComboBox::from_id_salt("planetoid_shell").selected_text(k.shell.name()).show_ui(ui, |ui| {
                    for shell in procedural::Shell::ALL {
                        ui.selectable_value(&mut k.shell, shell, shell.name());
                    }
                });
            });
            if k.shell != procedural::Shell::None {
                row(ui, "Shell radius", |ui| {
                    ui.add(egui::Slider::new(&mut k.shell_radius, 40.0..=300.0).suffix(" m"));
                });
                if k.shell.long() {
                    row(ui, "Shell length", |ui| {
                        ui.add(egui::Slider::new(&mut k.shell_length, 60.0..=600.0).suffix(" m"));
                    });
                }
                if k.shell == procedural::Shell::Bowl {
                    row(ui, "Bowl depth", |ui| {
                        ui.add(egui::Slider::new(&mut k.shell_depth, 0.15..=1.5).text("of its radius (1: half a ball)").fixed_decimals(2));
                    });
                }
                row(ui, "Shell bumps", |ui| {
                    ui.add(egui::Slider::new(&mut k.shell_bumps, 0.0..=1.0).text("hilly ground mixed in over its inside").fixed_decimals(2));
                });
                ui.label("");
                note(ui, k.shell.about());
                ui.end_row();
            }
            ui.label("");
            note(
                ui,
                "Little planets and geometric shapes hanging in space, each pulling towards its own surface: whatever's \
                 nearest is down. Walk all the way round one, along a beam on any side of it, or jump under another near \
                 enough and fall up onto it. The start's on top of the first; the goal's as far off as can be walked.",
            );
            ui.end_row();
        }
        Kind::Surf => {
            let f = &mut s.surf;
            row(ui, "Stages", |ui| {
                ui.add(egui::Slider::new(&mut f.stages, 1..=20));
            });
            row(ui, "Ramps", |ui| {
                ui.add(egui::Slider::new(&mut f.ramps, 1..=10).text("a stage"));
            });
            row(ui, "Ramp length", |ui| {
                ui.add(egui::Slider::new(&mut f.length, 20.0..=300.0).suffix(" m").logarithmic(true));
            });
            row(ui, "Face angle", |ui| {
                ui.add(egui::Slider::new(&mut f.angle, 46.0..=75.0).suffix("°").text("steeper is harder to hold"));
            });
            row(ui, "Ramp width", |ui| {
                ui.add(egui::Slider::new(&mut f.width, 6.0..=50.0).suffix(" m").text("across the foot"));
            });
            row(ui, "Fall", |ui| {
                ui.add(egui::Slider::new(&mut f.grade, 0.0..=0.5).text("of each ramp's length, down along it").fixed_decimals(2));
            });
            row(ui, "Gaps", |ui| {
                ui.add(egui::Slider::new(&mut f.gap, 0.0..=40.0).suffix(" m"));
            });
            row(ui, "Bends", |ui| {
                ui.add(egui::Slider::new(&mut f.bend, 0.0..=45.0).suffix("°").text("between ramps, at most"));
            });
            row(ui, "One-sided", |ui| {
                ui.checkbox(&mut f.one_sided, "Ramps with one face, against a wall");
            });
            ui.label("");
            note(
                ui,
                "Walk off the platform onto the ramp's face, look along it and hold the strafe key towards the \
                 ramp (A on its right face, D on its left) to stay up on it; turn by turning the view with the \
                 strafe key held. Falling off brings you back to the last platform.",
            );
            ui.end_row();
        }
    }
}

fn win_dialog(ctx: &egui::Context, s: &mut MazeSettings, game: &mut GameState, current: Option<&CurrentWorld>, combat: &Combat, rules: &Match) {
    // (Between two teams: who won, and how.)
    let time = fmt_time(game.won.unwrap_or(game.elapsed));
    let team = rules.winner.filter(|_| rules.mode.teams());
    let (title, heading) = match (team, rules.mode) {
        (None, _) => ("Solved!", format!("Goal reached in {time}")),
        (Some(modes::BLUE), Mode::Flags) => ("Victory!", format!("Your team captured {} flags to {} in {time}", rules.teams[modes::BLUE].points, rules.teams[modes::RED].points)),
        (Some(_), Mode::Flags) => ("Defeat", format!("The red team captured {} flags to {} in {time}", rules.teams[modes::RED].points, rules.teams[modes::BLUE].points)),
        (Some(modes::BLUE), Mode::Hill) => ("Victory!", format!("Your team held the hill for {:.0} s to {:.0} in {time}", rules.hill.held[modes::BLUE], rules.hill.held[modes::RED])),
        (Some(_), Mode::Hill) => ("Defeat", format!("The red team held the hill for {:.0} s to {:.0} in {time}", rules.hill.held[modes::RED], rules.hill.held[modes::BLUE])),
        (Some(modes::BLUE), _) if rules.respawn.is_some() => ("Victory!", format!("The red team lost its {} units in {time}", rules.teams[modes::RED].size)),
        (Some(modes::BLUE), _) => ("Victory!", format!("The red team was wiped out in {time}")),
        (Some(_), _) => ("Defeat", format!("Your team was wiped out in {time}")),
    };
    egui::Window::new(title)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.heading(heading);
            let mut notes = Vec::new();
            if game.used_noclip {
                notes.push("noclip".to_string());
            }
            if game.used_hints && team.is_none() {
                notes.push("path hints".to_string());
            }
            if combat.deaths > 0 {
                notes.push(format!("{} death{}", combat.deaths, if combat.deaths == 1 { "" } else { "s" }));
            }
            if !notes.is_empty() {
                ui.label(egui::RichText::new(format!("(with {})", notes.join(" and "))).weak());
            }
            if let Some(c) = current.filter(|_| team.is_none()) {
                ui.label(format!("Shortest route: {}", c.route_text()));
            }
            if team.is_some() && rules.mode == Mode::Skirmish {
                ui.label(format!("Left standing: {} of yours, {} of theirs", rules.left(modes::BLUE), rules.left(modes::RED)));
            }
            if combat.kills > 0 {
                ui.label(format!("Enemies killed: {}", combat.kills));
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("New world").clicked() {
                    s.seed = random_seed();
                    game.regenerate = true;
                    game.win_dialog = false;
                }
                if ui.button("Keep exploring").clicked() {
                    game.win_dialog = false;
                }
                if ui.button("Menu").clicked() {
                    game.win_dialog = false;
                    game.menu_open = true;
                }
            });
        });
}

// (Not in a release build: finding a widget by its text needs egui to keep
// what its widgets are, which it only does with debug assertions on.)
#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;

    /// A screen this big (points), as the game's window often is; drawn at
    /// these pixels to the point.
    const SCREEN: egui::Vec2 = egui::vec2(1600.0, 900.0);
    const SCALES: [f32; 2] = [1.0, 1.5];

    /// One pass of `show` in an egui of its own, `wait` seconds after the
    /// last, with `events` (the pointer moving, buttons going down and up).
    fn pass_after(ctx: &egui::Context, wait: f64, events: Vec<egui::Event>, show: &mut dyn FnMut(&egui::Context)) {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN);
        let time = Some(ctx.input(|i| i.time) + wait);
        ctx.begin_pass(egui::RawInput { screen_rect: Some(screen), time, events, ..default() });
        show(ctx);
        ctx.end_pass().drop_without_applying_deltas();
    }

    /// The next pass, a frame later.
    fn pass(ctx: &egui::Context, events: Vec<egui::Event>, show: &mut dyn FnMut(&egui::Context)) {
        pass_after(ctx, 1.0 / 60.0, events, show);
    }

    /// A context that keeps what its widgets are (to find them by their
    /// text).
    fn context() -> egui::Context {
        let ctx = egui::Context::default();
        ctx.all_styles_mut(|s| s.debug.show_interactive_widgets = true);
        ctx
    }

    /// The same, drawn at `scale` pixels to the point (text comes out a
    /// little wider or narrower).
    fn context_at(scale: f32) -> egui::Context {
        let ctx = context();
        ctx.set_zoom_factor(scale);
        ctx
    }

    /// The middle of the widget with this text (a button, a slider...), as
    /// last shown.
    fn find(ctx: &egui::Context, text: &str) -> Option<egui::Pos2> {
        ctx.viewport(|v| {
            let widgets = &v.prev_pass.widgets;
            let all = widgets.layers().flat_map(|(_, rects)| rects.iter());
            // (Not a label, nor the window: its title is that.)
            let kind = |t: egui::WidgetType| !matches!(t, egui::WidgetType::Label | egui::WidgetType::Window);
            let named = |w: &&egui::WidgetRect| widgets.info(w.id).is_some_and(|i| kind(i.typ) && i.label.as_deref() == Some(text));
            all.filter(named).map(|w| w.rect.center()).next()
        })
    }

    /// Clicks at `at` (twice: a double click), a while after the last: a
    /// pass each for the pointer going there, and each button going down
    /// and up.
    fn click(ctx: &egui::Context, at: egui::Pos2, times: usize, show: &mut dyn FnMut(&egui::Context)) {
        let button = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: default() };
        pass_after(ctx, 1.0, vec![egui::Event::PointerMoved(at)], show);
        for _ in 0..times {
            pass(ctx, vec![button(true)], show);
            pass(ctx, vec![button(false)], show);
        }
    }

    #[test]
    fn the_spawn_menu_picks_with_a_click_and_spawns_with_spawn_or_a_double_click() {
        let ctx = context();
        let mut s = SpawnSettings { page: SpawnPage::Creatures, ..default() };
        let mut game = GameState { menu_open: false, spawn_menu: true, ..default() };
        let mut show = |ctx: &egui::Context| spawn_menu(ctx, &mut s, &mut game, &Pictures::default());
        pass(&ctx, Vec::new(), &mut show);
        pass(&ctx, Vec::new(), &mut show);
        // A click picks the walker: its options show (Spawn, which side),
        // nothing's spawned.
        let walker = find(&ctx, "1 Walker").expect("no walker button");
        click(&ctx, walker, 1, &mut show);
        assert!(find(&ctx, "Ally").is_some() && find(&ctx, "Spawn").is_some(), "no walker options");
        drop(show);
        assert!(s.chosen == Spawnable::Creature(Species::Walker) && s.request.is_none() && s.recent[0] == s.chosen);
        // Spawn spawns it.
        let mut show = |ctx: &egui::Context| spawn_menu(ctx, &mut s, &mut game, &Pictures::default());
        let spawn = find(&ctx, "Spawn").expect("no Spawn button");
        click(&ctx, spawn, 1, &mut show);
        drop(show);
        assert_eq!(s.request.take(), Some(Spawnable::Creature(Species::Walker)));
        // A double click on the fly picks it and spawns it.
        let mut show = |ctx: &egui::Context| spawn_menu(ctx, &mut s, &mut game, &Pictures::default());
        let fly = find(&ctx, "2 Fly").expect("no fly button");
        click(&ctx, fly, 2, &mut show);
        drop(show);
        assert!(s.chosen == Spawnable::Creature(Species::Fly) && s.request.take() == Some(s.chosen), "{:?} {:?}", s.chosen, s.request);
        // A tool is only picked, and has no Spawn button.
        s.page = SpawnPage::Tools;
        let mut show = |ctx: &egui::Context| spawn_menu(ctx, &mut s, &mut game, &Pictures::default());
        pass(&ctx, Vec::new(), &mut show);
        let possess = find(&ctx, "1 Possess").expect("no possess button");
        click(&ctx, possess, 2, &mut show);
        assert!(find(&ctx, "Spawn").is_none(), "a tool with a Spawn button");
        drop(show);
        assert!(s.chosen == Spawnable::Possess && s.request.is_none());
        // Picked from the recent row, it stays where it is there (so a
        // double click's second click lands on it too).
        let mut show = |ctx: &egui::Context| spawn_menu(ctx, &mut s, &mut game, &Pictures::default());
        let walker = find(&ctx, "Walker").expect("no recent walker");
        click(&ctx, walker, 2, &mut show);
        drop(show);
        assert_eq!(s.recent[..3], [Spawnable::Possess, Spawnable::Creature(Species::Fly), Spawnable::Creature(Species::Walker)]);
        assert!(s.chosen == Spawnable::Creature(Species::Walker) && s.request == Some(s.chosen));
    }

    #[test]
    fn a_category_shows_its_worlds_and_goes_back_to_the_one_picked_in_it_last() {
        let ctx = context();
        let mut kind = Kind::default();
        let picker = |ctx: &egui::Context, kind: &mut Kind| {
            egui::Window::new("worlds").show(ctx, |ui| egui::Grid::new("worlds").num_columns(2).show(ui, |ui| world_picker(ui, kind)));
        };
        // A click on what's called `text`, and the kind picked after it.
        let press = |text: &str, kind: &mut Kind| {
            let mut show = |ctx: &egui::Context| picker(ctx, kind);
            pass(&ctx, Vec::new(), &mut show);
            pass(&ctx, Vec::new(), &mut show);
            let at = find(&ctx, text).unwrap_or_else(|| panic!("no {text} to click"));
            click(&ctx, at, 1, &mut show);
            pass(&ctx, Vec::new(), &mut show);
        };
        // The floating islands are in the sky: its worlds show, not the others'.
        press("Sky", &mut kind);
        assert!(kind == Kind::Islands && find(&ctx, "Columns").is_some() && find(&ctx, "Terrain").is_none() && find(&ctx, "City").is_none());
        press("Columns", &mut kind);
        assert_eq!(kind, Kind::Columns);
        // Another category: the first of its worlds, the first time.
        press("Built", &mut kind);
        assert!(kind == Kind::City && find(&ctx, "Megastructure").is_some() && find(&ctx, "Columns").is_none());
        press("Castle", &mut kind);
        assert_eq!(kind, Kind::Castle);
        // And back: each goes to the one picked in it last.
        press("Sky", &mut kind);
        assert_eq!(kind, Kind::Columns);
        press("Built", &mut kind);
        assert_eq!(kind, Kind::Castle);
        // Every kind's to be had, under its category.
        for group in Group::ALL {
            press(group.name(), &mut kind);
            assert_eq!(kind.group(), group);
            for world in group.kinds() {
                press(world.name(), &mut kind);
                assert_eq!(kind, *world);
            }
        }
    }

    #[test]
    fn the_sky_page_leaves_the_sky_as_it_is_and_a_click_picks_one_made_up_ready() {
        // Shown, each sky made up ready stays just as it is (no slider
        // rounds what it shows into it), and is the one lit.
        let ctx = context();
        for preset in SkyPreset::ALL {
            let mut sky = preset.settings();
            let mut show = |ctx: &egui::Context| {
                egui::Window::new("sky").show(ctx, |ui| sky_settings(ui, &mut sky));
            };
            for _ in 0..3 {
                pass(&ctx, Vec::new(), &mut show);
            }
            drop(show);
            assert_eq!(sky, preset.settings(), "{preset:?}");
        }
        // A click on another sets all of it.
        let mut sky = SkySettings::default();
        let mut show = |ctx: &egui::Context| {
            egui::Window::new("sky").show(ctx, |ui| sky_settings(ui, &mut sky));
        };
        pass(&ctx, Vec::new(), &mut show);
        pass(&ctx, Vec::new(), &mut show);
        let overcast = find(&ctx, "Overcast").expect("no Overcast to click");
        click(&ctx, overcast, 1, &mut show);
        drop(show);
        assert_eq!(sky, SkyPreset::Overcast.settings());
    }

    /// The spawn tool's menu, open with the tool in hand.
    fn tool_menu() -> (SpawnSettings, GameState) {
        let picker = crate::spawn::Picker { wielded: true, ..default() };
        (SpawnSettings { page: SpawnPage::Creatures, picker, ..default() }, GameState { menu_open: false, spawn_menu: true, ..default() })
    }

    /// Where on the wheel (its middle at `c`, `size` of its full size) the
    /// `k`th thing of `page` is.
    fn on_wheel(c: egui::Pos2, size: f32, page: SpawnPage, k: usize) -> egui::Pos2 {
        let (first, step) = picker::spread(picker::angle_of(page), page.items().len());
        let angle = first + step * k as f32;
        c + egui::vec2(angle.cos(), angle.sin()) * picker::OUT * size
    }

    #[test]
    fn the_wheel_turns_to_the_page_the_pointer_is_on_and_picks_by_a_click_or_the_button_let_go() {
        let ctx = context();
        let (mut s, mut game) = tool_menu();
        let look = Look::Wheel;
        // (In the middle of the screen, where the crosshair is; smaller on
        // this one, for what's under it to have room.)
        let (c, size) = (SCREEN.to_pos2() * 0.5, picker::scale(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)));
        assert!(size < 1.0 && picker::scale(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1920.0, 1080.0))) == 1.0, "{size}");
        let (jeep, sedan) = (Spawnable::Vehicle(vehicles::Kind::Jeep), Spawnable::Vehicle(vehicles::Kind::Sedan));
        let place = |kind: Spawnable| on_wheel(c, size, SpawnPage::Vehicles, SpawnPage::Vehicles.items().iter().position(|k| *k == kind).unwrap());
        let mut show = |ctx: &egui::Context| picker::show(ctx, &mut s, &mut game, &Pictures::default(), look);
        pass(&ctx, Vec::new(), &mut show);
        pass(&ctx, Vec::new(), &mut show);
        // Every page has its part of the ring; the pointer on the vehicles'
        // turns the wheel to them, and going on out to one of them (across
        // where other pages' parts would be, were the ring wider) keeps it.
        let out = picker::angle_of(SpawnPage::Vehicles);
        pass(&ctx, vec![egui::Event::PointerMoved(c + egui::vec2(out.cos(), out.sin()) * (picker::HUB + 40.0) * size)], &mut show);
        pass(&ctx, vec![egui::Event::PointerMoved(place(jeep))], &mut show);
        drop(show);
        assert!(s.page == SpawnPage::Vehicles && s.chosen == Spawnable::Cube && game.spawn_menu, "{:?} {:?}", s.page, s.chosen);
        // A click on it picks it and shuts the wheel: nothing's spawned.
        let mut show = |ctx: &egui::Context| picker::show(ctx, &mut s, &mut game, &Pictures::default(), look);
        click(&ctx, place(jeep), 1, &mut show);
        drop(show);
        assert!(s.chosen == jeep && s.recent[0] == jeep && s.request.is_none() && !game.spawn_menu, "{:?}", s.chosen);
        // Open again, the button held: let go on another (however far out),
        // that's picked.
        (game.spawn_menu, s.picker.held) = (true, true);
        let mut show = |ctx: &egui::Context| picker::show(ctx, &mut s, &mut game, &Pictures::default(), look);
        let far = c + (place(sedan) - c) * 1.6;
        pass(&ctx, vec![egui::Event::PointerMoved(far)], &mut show);
        pass(&ctx, Vec::new(), &mut show);
        drop(show);
        s.picker.take = Some(true);
        let mut show = |ctx: &egui::Context| picker::show(ctx, &mut s, &mut game, &Pictures::default(), look);
        pass(&ctx, Vec::new(), &mut show);
        drop(show);
        assert!(s.chosen == sedan && !game.spawn_menu && s.picker.take.is_none(), "{:?}", s.chosen);
        // Let go in the middle, or a click there: shut, what was picked kept.
        for by_click in [false, true] {
            (game.spawn_menu, s.picker.held) = (true, false);
            let mut show = |ctx: &egui::Context| picker::show(ctx, &mut s, &mut game, &Pictures::default(), look);
            pass(&ctx, vec![egui::Event::PointerMoved(c + egui::vec2(5.0, 3.0))], &mut show);
            if by_click {
                click(&ctx, c + egui::vec2(5.0, 3.0), 1, &mut show);
            } else {
                drop(show);
                s.picker.take = Some(true);
                let mut show = |ctx: &egui::Context| picker::show(ctx, &mut s, &mut game, &Pictures::default(), look);
                pass(&ctx, Vec::new(), &mut show);
            }
            assert!(s.chosen == sedan && !game.spawn_menu, "{by_click}: {:?}", s.chosen);
        }
        // Where the pointer was as it opened isn't on anything till it moves.
        (game.spawn_menu, s.picker.fresh, s.picker.take) = (true, true, None);
        let mut show = |ctx: &egui::Context| picker::show(ctx, &mut s, &mut game, &Pictures::default(), look);
        pass(&ctx, Vec::new(), &mut show);
        drop(show);
        s.picker.take = Some(true);
        let mut show = |ctx: &egui::Context| picker::show(ctx, &mut s, &mut game, &Pictures::default(), look);
        pass(&ctx, Vec::new(), &mut show);
        drop(show);
        assert!(s.chosen == sedan && !game.spawn_menu, "{:?}", s.chosen);
        // The last few picked are above the wheel, the last first: a click
        // on one picks it.
        assert_eq!(s.recent[..2], [sedan, jeep]);
        game.spawn_menu = true;
        let mut show = |ctx: &egui::Context| picker::show(ctx, &mut s, &mut game, &Pictures::default(), look);
        let second = picker::last_at(c, size, 1, 2).center();
        assert!(second.y < c.y - picker::EDGE * size && second.y > 0.0, "{second:?}");
        click(&ctx, second, 1, &mut show);
        drop(show);
        assert!(s.chosen == jeep && !game.spawn_menu, "{:?}", s.chosen);
        // Under it, what's picked and its options (nothing beside it): on
        // the screen, clear of the wheel, and what's done there is done.
        // With the pointer there, the button pressed again shuts the wheel
        // and picks nothing (however far out the pointer is).
        game.spawn_menu = true;
        let mut show = |ctx: &egui::Context| picker::show(ctx, &mut s, &mut game, &Pictures::default(), look);
        pass(&ctx, Vec::new(), &mut show);
        pass(&ctx, Vec::new(), &mut show);
        let under = window(&ctx, picker::OPTIONS);
        assert!(under.top() >= c.y + picker::EDGE * size && under.bottom() <= SCREEN.y && (under.center().x - c.x).abs() < 1.0, "{under:?}");
        let spawn = find(&ctx, "Spawn").expect("no Spawn button under the wheel");
        assert!(under.contains(spawn));
        click(&ctx, spawn, 1, &mut show);
        drop(show);
        assert!(s.request == Some(jeep) && game.spawn_menu, "{:?}", s.request);
        s.picker.take = Some(false);
        let mut show = |ctx: &egui::Context| picker::show(ctx, &mut s, &mut game, &Pictures::default(), look);
        pass(&ctx, Vec::new(), &mut show);
        drop(show);
        assert!(s.chosen == jeep && !game.spawn_menu, "{:?}", s.chosen);
    }

    #[test]
    fn every_thing_has_its_own_place_on_the_wheel_clear_of_the_next() {
        for page in SpawnPage::ALL {
            let items = page.items();
            assert!(!items.is_empty(), "{page:?}");
            let places: Vec<egui::Pos2> = (0..items.len()).map(|k| on_wheel(egui::Pos2::ZERO, 1.0, page, k)).collect();
            for (k, at) in places.iter().enumerate() {
                // (Each no nearer the next than it's wide, less a little.)
                let nearest = places.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, p)| p.distance(*at)).fold(f32::MAX, f32::min);
                assert!(nearest > 56.0, "{page:?} {k}: {nearest}");
            }
        }
    }

    #[test]
    fn the_list_finds_by_name_takes_with_enter_or_a_click_and_the_looks_are_a_setting() {
        let ctx = context();
        let (mut s, mut game) = tool_menu();
        let look = Look::List;
        s.picker.focus = true;
        let mut show = |ctx: &egui::Context| picker::show(ctx, &mut s, &mut game, &Pictures::default(), look);
        pass(&ctx, Vec::new(), &mut show);
        pass(&ctx, Vec::new(), &mut show);
        // Typed into at once: what's found is from every page; down goes to
        // the next found, and Enter takes that.
        assert!(ctx.text_edit_focused(), "the box isn't typed into as the list opens");
        pass(&ctx, vec![egui::Event::Text("tower".to_string())], &mut show);
        pass(&ctx, Vec::new(), &mut show);
        assert!(find(&ctx, "Plank tower").is_some() && find(&ctx, "Walker").is_none());
        let key = |key| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: default() };
        pass(&ctx, vec![key(egui::Key::ArrowDown)], &mut show);
        pass(&ctx, vec![key(egui::Key::Enter)], &mut show);
        drop(show);
        assert!(s.chosen == Spawnable::Structure(crate::spawn::Structure::PlankTower) && !game.spawn_menu && s.request.is_none(), "{:?}", s.chosen);
        // A page clicked shows its things (what was typed is gone); a
        // click on one takes it.
        game.spawn_menu = true;
        let mut show = |ctx: &egui::Context| picker::show(ctx, &mut s, &mut game, &Pictures::default(), look);
        pass(&ctx, Vec::new(), &mut show);
        pass(&ctx, Vec::new(), &mut show);
        let vehicles = find(&ctx, "Vehicles").expect("no page of vehicles");
        click(&ctx, vehicles, 1, &mut show);
        pass(&ctx, Vec::new(), &mut show);
        let jeep = find(&ctx, "Jeep").expect("no jeep in the list");
        click(&ctx, jeep, 1, &mut show);
        drop(show);
        assert!(s.chosen == Spawnable::Vehicle(vehicles::Kind::Jeep) && s.filter.is_empty() && !game.spawn_menu, "{:?} {:?}", s.chosen, s.filter);
        // The last few picked, a picture each over the list: a click takes
        // one. Under the list, what's picked and its options, in the one
        // window (nothing beside it), all of it on the screen.
        game.spawn_menu = true;
        let mut show = |ctx: &egui::Context| picker::show(ctx, &mut s, &mut game, &Pictures::default(), look);
        pass(&ctx, Vec::new(), &mut show);
        pass(&ctx, Vec::new(), &mut show);
        let menu = window(&ctx, "spawn_list");
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN);
        assert!(screen.contains_rect(menu) && menu.contains(screen.center()) && (menu.center().x - screen.center().x).abs() < 2.0, "{menu:?}");
        assert!(find(&ctx, "Spawn").is_some_and(|at| menu.contains(at)), "no Spawn button under the list");
        let tower = find(&ctx, "Recent Plank tower").expect("no recent tower");
        click(&ctx, tower, 1, &mut show);
        drop(show);
        assert!(s.chosen == Spawnable::Structure(crate::spawn::Structure::PlankTower) && !game.spawn_menu, "{:?}", s.chosen);
        // Which look is a setting, on the Weapons page; the grid (the spawn
        // menu's own window) is shut by the tool's button pressed again.
        let ctx = context();
        let mut p = PlayerSettings::default();
        let mut show = |ctx: &egui::Context| {
            egui::Window::new("weapons").show(ctx, |ui| weapons_page(ui, &mut p));
        };
        for _ in 0..3 {
            pass(&ctx, Vec::new(), &mut show);
        }
        let list = find(&ctx, "List").expect("no looks among the settings");
        click(&ctx, list, 1, &mut show);
        drop(show);
        assert!(p.spawn_look == Look::List);
        (game.spawn_menu, s.picker.take) = (true, Some(false));
        let mut show = |ctx: &egui::Context| spawn_menu(ctx, &mut s, &mut game, &Pictures::default());
        pass(&ctx, Vec::new(), &mut show);
        assert!(find(&ctx, "Wheel").is_none());
        drop(show);
        assert!(!game.spawn_menu);
        // What's said of right click is said of the trigger with the tool
        // in hand.
        assert_eq!(told("{Alt} a thing ({alt} again)", true), "Left click a thing (left click again)");
        assert_eq!(told("{Alt} a thing", false), "Right click a thing");
    }

    #[test]
    fn the_spawn_menu_shuts_by_its_cross_and_is_left_aside_by_a_click_on_the_world() {
        let ctx = context();
        let mut s = SpawnSettings { page: SpawnPage::Creatures, ..default() };
        let mut game = GameState { menu_open: false, spawn_menu: true, ..default() };
        let mut show = |ctx: &egui::Context| spawn_menu(ctx, &mut s, &mut game, &Pictures::default());
        pass(&ctx, Vec::new(), &mut show);
        pass(&ctx, Vec::new(), &mut show);
        // The pointer over the menu is on a window; away from it, on the
        // world (where a click leaves the menu aside: `click_aside`).
        let menu = window(&ctx, SPAWN_MENU);
        pass(&ctx, vec![egui::Event::PointerMoved(menu.center())], &mut show);
        assert!(over_a_window(&ctx));
        pass(&ctx, vec![egui::Event::PointerMoved(egui::pos2(200.0, 450.0))], &mut show);
        assert!(!over_a_window(&ctx));
        drop(show);
        // Aside, it's still shown, but nothing in it takes a click (the
        // mouse is aiming, and shooting).
        game.spawn_aside = true;
        assert!(game.aiming() && !game.in_spawn_menu());
        let mut show = |ctx: &egui::Context| spawn_menu(ctx, &mut s, &mut game, &Pictures::default());
        pass(&ctx, Vec::new(), &mut show);
        let walker = find(&ctx, "1 Walker").expect("no walker button");
        click(&ctx, walker, 2, &mut show);
        assert!(!over_a_window(&ctx) && window(&ctx, SPAWN_MENU) == menu, "{:?} was {menu:?}", window(&ctx, SPAWN_MENU));
        drop(show);
        assert!(s.chosen != Spawnable::Creature(Species::Walker) && s.request.is_none(), "{:?}", s.chosen);
        // The mouse back to it (Q), the cross in its corner shuts it.
        game.spawn_aside = false;
        let mut show = |ctx: &egui::Context| spawn_menu(ctx, &mut s, &mut game, &Pictures::default());
        pass(&ctx, Vec::new(), &mut show);
        let cross = find(&ctx, "Close window").expect("no cross");
        assert!(menu.contains(cross) && cross.x > menu.center().x && cross.y < menu.top() + 40.0, "{cross:?} in {menu:?}");
        click(&ctx, cross, 1, &mut show);
        drop(show);
        assert!(!game.spawn_menu && !game.spawn_aside);
    }

    /// The window `id`, as last shown.
    fn window(ctx: &egui::Context, id: &str) -> egui::Rect {
        ctx.memory(|m| m.area_rect(egui::Id::new(id))).expect("no such window")
    }

    /// A spawn menu as wide as it gets: what's picked and the page showing
    /// as given, every setting at its widest, `typed` in the box, the recent
    /// row full of the longest names (or empty), a note (or not).
    fn wide_spawn(kind: Spawnable, page: SpawnPage, typed: &str, recent: bool, note: bool) -> SpawnSettings {
        use crate::physics::JointSettings;
        let mut longest = Spawnable::ALL.to_vec();
        longest.sort_by_key(|k| std::cmp::Reverse(k.name().len()));
        let joints = JointSettings { motor_speed: -30.0, motor_force: 100_000.0, stiffness: 50_000.0, damping: 2000.0, slide: 20.0 };
        SpawnSettings {
            chosen: kind,
            page,
            filter: typed.to_string(),
            recent: if recent { longest[..crate::spawn::RECENT].to_vec() } else { Vec::new() },
            note: note.then(|| ("Room for only 12 there".to_string(), 2.0)),
            count: crate::spawn::MOST,
            cube_size: 3.0,
            length: 30,
            weapon: Weapon::Grenade,
            side: Side::None,
            size: Vec3::splat(8.0),
            radius: 4.0,
            long: 12.0,
            joints,
            wide: 20,
            high: 40,
            block: 2.0,
            many: 200,
            deck: 6.0,
            span: Vec3::splat(40.0),
            thick: 3.0,
            lift: 30.0,
            snap: true,
            brush: 30.0,
            strength: 20.0,
            pair: crate::warps::Pair { size: Vec2::splat(crate::warps::Pair::MOST), two_way: true, frame: true, falls: true },
            lay_flat: true,
            selected: Some(Entity::PLACEHOLDER),
            ..default()
        }
    }

    /// How far right anything in the window `id` reaches past its left
    /// edge, as last shown, and what that is.
    fn reach(ctx: &egui::Context, id: &str) -> (f32, String) {
        let left = window(ctx, id).left();
        ctx.viewport(|v| {
            let widgets = &v.prev_pass.widgets;
            let all = widgets.layers().flat_map(|(_, rects)| rects.iter());
            // (Not the window itself, nor its scroll bar.)
            let inside = |i: &egui::WidgetInfo| !matches!(i.typ, egui::WidgetType::Window | egui::WidgetType::ScrollBar);
            let what = |i: &egui::WidgetInfo| format!("{:?} {:?}", i.typ, i.label);
            let named = all.filter_map(|w| widgets.info(w.id).filter(|i| inside(i)).map(|i| (w.rect.right() - left, what(i))));
            named.max_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or_default()
        })
    }

    #[test]
    fn menus_keep_one_width_whatever_they_show() {
        let frame = egui::Frame::window(&egui::Style::default()).total_margin().sum().x;
        // The spawn menu: each thing picked (on its page), with every
        // setting at its widest, and nothing typed, or what finds many or
        // nothing; the recent row empty or full of the longest names; a
        // note or not.
        let mut heights: Vec<((&str, bool, bool), f32, f32)> = Vec::new();
        for (kind, scale) in Spawnable::ALL.into_iter().flat_map(|k| SCALES.map(|s| (k, s))) {
            for shows in [("", false, false), ("", true, true), ("e", true, false), ("zzz", false, true)] {
                let (typed, recent, note) = shows;
                let ctx = context_at(scale);
                let mut s = wide_spawn(kind, SpawnPage::of(kind), typed, recent, note);
                let mut game = GameState { menu_open: false, spawn_menu: true, ..default() };
                for _ in 0..3 {
                    pass(&ctx, Vec::new(), &mut |ctx| spawn_menu(ctx, &mut s, &mut game, &Pictures::default()));
                }
                let (size, (reach, what)) = (window(&ctx, SPAWN_MENU).size(), reach(&ctx, SPAWN_MENU));
                assert!((size.x - (SPAWN_WIDTH + frame)).abs() < 0.01, "{kind:?} {shows:?} at {scale}: {size:?}");
                assert!(reach <= size.x - frame / 2.0 + 0.01, "{kind:?} {shows:?} at {scale}: {what} reaches {reach}");
                heights.push((shows, scale, size.y));
            }
        }
        // (As high whatever's picked, given what's typed, the recent row and
        // the note.)
        for (shows, scale, height) in &heights {
            let first = heights.iter().find(|(s, k, _)| s == shows && k == scale).map_or(0.0, |(.., h)| *h);
            assert!((height - first).abs() < 0.01, "{shows:?} at {scale}: {height} high, and {first}");
        }
        // The menu: each page, the world's each way it can be (with the
        // current one's details, and a refusal to generate showing).
        let current = test_world();
        let width = (SCREEN.x - 40.0).min(MENU_WIDTH) + frame;
        for (tab, scale) in MenuTab::ALL.into_iter().flat_map(|t| SCALES.map(|s| (t, s))) {
            // (And the game mode page for each mode and minigame.)
            for (k, maze) in menu_worlds().into_iter().enumerate().filter(|(k, _)| *k == 0 || tab == MenuTab::World || (tab == MenuTab::Mode && *k < Mode::ALL.len())) {
                let ctx = context_at(scale);
                let (mut maze, mut p, mut e, mut third) = (maze, PlayerSettings::default(), EnemySettings::default(), false);
                let mut physics = PhysicsSettings::default();
                let mut readout = PhysicsReadout::default();
                (readout.awake, readout.asleep, readout.colliders, readout.touching, readout.joints) = (123_456, 123_456, 1_234_567, 123_456, 12_345);
                readout.average = crate::physics::Timings { total: 123.45, rapier: 123.45, broad: 12.34, narrow: 12.34, solver: 123.45, ccd: 12.34, islands: 12.34, steps: 4.0 };
                readout.slowest = 1234.5;
                let error = "Too big: 3,200,000 cells is more than the 2,000,000 a maze can have, so it wasn't generated".to_string();
                let mut game = GameState { menu_tab: tab, error: Some(error), ..default() };
                let mut preview = MapPreview::default();
                let mut controls = Controls::default();
                for _ in 0..3 {
                    pass(&ctx, Vec::new(), &mut |ctx| {
                        let (physics, readout) = (&mut physics, &mut readout);
                        let mut views = crate::warp_view::ViewSettings::default();
                        let mut mode = ModeSettings { mode: if tab == MenuTab::Mode { Mode::ALL[k] } else { Mode::Goal }, ..default() };
                        let records = Records::full();
                        let s = Settings { maze: &mut maze, player: &mut p, enemies: &mut e, mode: &mut mode, records: &records, third_person: &mut third, physics, readout, views: &mut views };
                        menu(ctx, s, &mut game, Some(&current), &mut preview, (&mut controls, &Devices::default()));
                    });
                }
                let (size, (reach, what)) = (window(&ctx, MENU).size(), reach(&ctx, MENU));
                assert!((size.x - width).abs() < 0.01, "{tab:?} {k} at {scale}: {size:?}");
                assert!(reach <= size.x - frame / 2.0 + 0.01, "{tab:?} {k} at {scale}: {what} reaches {reach}");
            }
        }
    }

    /// A little maze world, as the current one.
    fn test_world() -> CurrentWorld {
        use crate::build::BuildParams;
        use crate::geometry::{self, Tiling};
        use crate::maze::Maze;
        let s = MazeSettings { tiling: Tiling::Square, size_2d: [4, 4], ..default() };
        let maze = Maze::generate(geometry::generate(&s.gen_params()), s.algorithm, s.braid, s.seed);
        let bp: BuildParams = s.build_params();
        CurrentWorld { level: Level::Maze { maze, build: bp, polygons: (12345, 1234) }, settings: s, generation_ms: 1234.0, triangles: 1_234_567, vertices: 2_345_678 }
    }

    /// The world page's settings, each way it can look: a 2D maze, a 3D
    /// one, each kind of procedural world (islands both ways), a preset.
    fn menu_worlds() -> Vec<MazeSettings> {
        let mut all = vec![MazeSettings::default(), MazeSettings { dim: Dim::Three, ..default() }];
        for kind in Kind::ALL {
            let mut s = MazeSettings { category: Category::Procedural, ..default() };
            s.procedural.kind = kind;
            all.push(s);
        }
        let mut descent = MazeSettings { category: Category::Procedural, ..default() };
        descent.procedural.islands.layout = IslandLayout::Descent;
        all.push(descent);
        all.push(MazeSettings { category: Category::Preset, ..default() });
        all
    }
}
