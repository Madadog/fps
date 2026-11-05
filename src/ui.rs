//! Settings menu, HUD and win dialog (egui).

use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

use crate::geometry::{Dim, Honeycomb, Orientation, Tiling};
use crate::maze::Algorithm;
use crate::player::{MoveMode, Player};
use crate::procedural::{CityLayout, IslandShape, Kind, PathStyle, ProcSettings, TerrainStyle};
use crate::{Category, CellTracker, CurrentWorld, GameState, Level, MazeSettings, PlayerSettings, random_seed};

fn fmt_time(t: f32) -> String {
    let t = t.max(0.0);
    format!("{:02}:{:04.1}", (t / 60.0) as u32, t % 60.0)
}

#[allow(clippy::too_many_arguments)]
pub fn ui(
    mut contexts: EguiContexts,
    mut settings: ResMut<MazeSettings>,
    mut player_settings: ResMut<PlayerSettings>,
    mut game: ResMut<GameState>,
    current: Option<Res<CurrentWorld>>,
    player: Res<Player>,
    tracker: Res<CellTracker>,
    diagnostics: Res<DiagnosticsStore>,
    mut exit: MessageWriter<AppExit>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|d| d.smoothed())
        .unwrap_or(0.0);
    hud(ctx, &game, current.as_deref(), &player, &tracker, fps);
    if game.menu_open {
        menu(ctx, &mut settings, &mut player_settings, &mut game, current.as_deref(), &mut exit);
    }
    if game.win_dialog {
        win_dialog(ctx, &mut settings, &mut game, current.as_deref());
    }
    if game.playing() {
        crosshair(ctx);
    }
    Ok(())
}

fn panel_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(egui::Color32::from_black_alpha(150))
        .corner_radius(6)
        .inner_margin(egui::Margin::same(8))
}

fn hud(
    ctx: &egui::Context,
    game: &GameState,
    current: Option<&CurrentWorld>,
    player: &Player,
    tracker: &CellTracker,
    fps: f64,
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
                if game.won.is_some() {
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
                    ui.label(egui::RichText::new(format!("{left} to the goal")).color(egui::Color32::from_rgb(255, 120, 220)));
                }
                // 2D mazes have nothing you can't walk up.
                let climbs = current.maze().is_none_or(|m| m.geo.dim == Dim::Three);
                if climbs && player.mode == MoveMode::Walk && player.stuck_time > 1.5 {
                    ui.label(
                        egui::RichText::new("Stuck? F to fly, N for noclip").color(egui::Color32::from_rgb(140, 200, 255)),
                    );
                }
                if game.show_help {
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(
                            "WASD move · mouse look · Shift sprint\n\
                             Space jump / up · Ctrl or C down (fly)\n\
                             F fly · N noclip · H path to goal · B breadcrumbs\n\
                             R new world · Esc menu · F1 hide help",
                        )
                        .color(egui::Color32::from_gray(200))
                        .small(),
                    );
                }
            });
        });
}

fn crosshair(ctx: &egui::Context) {
    let c = ctx.content_rect().center();
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("crosshair")));
    painter.circle_filled(c, 3.0, egui::Color32::from_black_alpha(140));
    painter.circle_filled(c, 1.8, egui::Color32::from_white_alpha(220));
}

fn menu(
    ctx: &egui::Context,
    s: &mut MazeSettings,
    p: &mut PlayerSettings,
    game: &mut GameState,
    current: Option<&CurrentWorld>,
    exit: &mut MessageWriter<AppExit>,
) {
    egui::Window::new("Polyhedral maze")
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.set_width(430.0);
            egui::Grid::new("maze_settings").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                ui.label("Generator");
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut s.category, Category::Maze, "Maze");
                    ui.selectable_value(&mut s.category, Category::Procedural, "Procedural");
                });
                ui.end_row();

                if s.category == Category::Procedural {
                    procedural_settings(ui, &mut s.procedural);
                } else {
                    maze_settings(ui, s);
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
            menu_footer(ui, p, game, current, exit);
        });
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

fn menu_footer(
    ui: &mut egui::Ui,
    p: &mut PlayerSettings,
    game: &mut GameState,
    current: Option<&CurrentWorld>,
    exit: &mut MessageWriter<AppExit>,
) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let generate = ui.add(egui::Button::new(egui::RichText::new("Generate").strong()).min_size([110.0, 28.0].into()));
        if generate.clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            game.regenerate = true;
            game.menu_open = false;
        }
        if current.is_some() && ui.add(egui::Button::new("Resume").min_size([90.0, 28.0].into())).clicked() {
            game.menu_open = false;
        }
        if ui.add(egui::Button::new("Quit").min_size([70.0, 28.0].into())).clicked() {
            exit.write(AppExit::Success);
        }
    });
    if let Some(error) = &game.error {
        ui.colored_label(egui::Color32::from_rgb(255, 130, 110), error);
    }

    ui.add_space(4.0);
    egui::CollapsingHeader::new("Player").default_open(false).show(ui, |ui| {
        egui::Grid::new("player_settings").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label("Mouse sensitivity");
            ui.add(egui::Slider::new(&mut p.sensitivity, 0.1..=5.0).logarithmic(true));
            ui.end_row();
            ui.label("Field of view");
            ui.add(egui::Slider::new(&mut p.fov, 50.0..=120.0).suffix("°"));
            ui.end_row();
            ui.label("Walk speed");
            ui.add(egui::Slider::new(&mut p.walk_speed, 2.0..=15.0).suffix(" m/s"));
            ui.end_row();
            ui.label("Jump height");
            ui.add(egui::Slider::new(&mut p.jump_height, 0.3..=6.0).suffix(" m"));
            ui.end_row();
            ui.label("Fly speed");
            ui.add(egui::Slider::new(&mut p.fly_speed, 2.0..=30.0).suffix(" m/s"));
            ui.end_row();
        });
    });

    if let Some(c) = current {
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
    ui.label(
        egui::RichText::new("Esc toggles this menu. F (fly) helps with floors and cliffs you can't climb.")
            .small()
            .weak(),
    );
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

fn procedural_settings(ui: &mut egui::Ui, s: &mut ProcSettings) {
    row(ui, "World", |ui| {
        ui.horizontal(|ui| {
            for k in Kind::ALL {
                ui.selectable_value(&mut s.kind, k, k.name());
            }
        });
    });
    match s.kind {
        Kind::Islands => {
            let i = &mut s.islands;
            row(ui, "Islands", |ui| {
                ui.add(egui::Slider::new(&mut i.count, 4..=80));
            });
            row(ui, "Shapes", |ui| combo(ui, "island_shape", &mut i.shape, &IslandShape::ALL, IslandShape::name));
            row(ui, "Island size", |ui| {
                ui.add(egui::Slider::new(&mut i.size, 3.0..=20.0).suffix(" m"));
            });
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
        }
    }
}

fn win_dialog(ctx: &egui::Context, s: &mut MazeSettings, game: &mut GameState, current: Option<&CurrentWorld>) {
    egui::Window::new("Solved!")
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.heading(format!("Goal reached in {}", fmt_time(game.won.unwrap_or(game.elapsed))));
            let mut notes = Vec::new();
            if game.used_noclip {
                notes.push("noclip");
            }
            if game.used_hints {
                notes.push("path hints");
            }
            if !notes.is_empty() {
                ui.label(egui::RichText::new(format!("(with {})", notes.join(" and "))).weak());
            }
            if let Some(c) = current {
                ui.label(format!("Shortest route: {}", c.route_text()));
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
