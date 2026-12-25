//! A touchscreen's controls, and a controller's pointer in the menus.
//!
//! While the game's played on a touchscreen ([`shown`]), a finger down on
//! the left of the screen is a stick to walk with (pushed out past its
//! ring: sprinting), buttons down the right are the actions most used, a
//! drawer ("more") has the rest, and a finger dragged anywhere else turns
//! the view (on the fire, alt and aim buttons too: firing while turning).
//! The menus are egui's, which takes touches itself.
//!
//! A controller in a menu moves a pointer of its own with the left stick
//! or the D-pad ([`point`]): A clicks, the right stick scrolls, B is back.

use bevy::input::gamepad::{Gamepad, GamepadButton};
use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
use bevy_egui::input::EguiInputEvent;
use bevy_egui::{EguiContexts, PrimaryEguiContext, egui};

use super::{Action, Controls, Device, Devices, TouchMode, live};
use crate::GameState;
use crate::player::{MoveMode, Player};

/// A button's radius at size 1, the stick's ring, and how far past the
/// ring is sprinting (px).
pub const UNIT: f32 = 30.0;
const RING: f32 = 62.0;
const SPRINT: f32 = 1.35;

/// How far the view turns for a finger's drag: as the mouse moving this
/// many times as far.
const DRAG: f32 = 2.6;

/// What a button on the screen does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum What {
    Act(Action),
    /// Opens and shuts the drawer.
    More,
}

/// A button, as it's laid out this frame.
#[derive(Clone, Debug)]
pub struct Button {
    pub what: What,
    pub at: Vec2,
    pub radius: f32,
    pub label: String,
    /// Held down, or latched on.
    pub on: bool,
}

/// What a finger that's down is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Finger {
    /// The stick, from where it came down.
    Stick(Vec2),
    Look,
    Button(What),
    /// On one of egui's windows: egui's.
    Window,
}

/// The touchscreen's controls: the fingers down, the buttons as laid out.
#[derive(Resource, Default)]
pub struct Touching {
    /// Each finger down: what it's doing, and where it was last frame (a
    /// finger held still is heard nothing of).
    fingers: HashMap<u64, (Finger, Vec2)>,
    /// Buttons that stay on until they're touched again (crouch, aim).
    latched: HashSet<Action>,
    drawer: bool,
    pub buttons: Vec<Button>,
    /// The stick, while a finger's on it: where it came down, where it is.
    pub stick: Option<(Vec2, Vec2)>,
    /// How big the stick's ring is (px), as the buttons are sized.
    pub ring: f32,
    /// A scripted run's own fingers aside (`touch=1` shows the buttons).
    pub forced: bool,
}

/// What the buttons are laid out for.
#[derive(Clone, Copy, Debug, Default)]
pub struct Scene {
    /// The view's the player's to turn (no menu has the screen).
    pub aiming: bool,
    pub seated: bool,
    /// The gravity gun's in hand.
    pub gravity: bool,
    /// A building tool's in the spawn tool's.
    pub building: bool,
    pub drawer: bool,
}

impl Touching {
    /// The drawer of buttons not always shown is open.
    pub fn drawer(&self) -> bool {
        self.drawer
    }
}

/// Whether the touchscreen's controls are up.
pub fn shown(controls: &Controls, devices: &Devices, touching: &Touching) -> bool {
    match controls.options.touch {
        TouchMode::On => true,
        TouchMode::Off => touching.forced,
        TouchMode::Auto => touching.forced || devices.last == Device::Touch,
    }
}

/// Buttons that stay on once touched, until touched again. (Crouch only on
/// foot: flying or in a helicopter it's the way down, held.)
fn latches(action: Action, walking: bool) -> bool {
    matches!(action, Action::Aim | Action::Walk | Action::Turn | Action::Sprint) || (action == Action::Crouch && walking)
}

/// The drawer's buttons: what's of use here first.
fn drawer(scene: &Scene) -> Vec<Action> {
    let mut all = Vec::new();
    if scene.seated {
        all.extend([Action::Horn, Action::Lights, Action::Seat, Action::GearDown, Action::GearUp]);
    }
    if scene.gravity {
        all.extend([Action::Freeze, Action::Turn, Action::Square, Action::Nearer, Action::Further]);
    }
    if scene.building {
        all.extend([Action::BuildTurn, Action::BuildHigher, Action::BuildLower, Action::BuildCopy, Action::BuildGrid, Action::Sprint, Action::Undo]);
        all.extend([Action::Fly, Action::View, Action::Flashlight, Action::Glider, Action::Walk, Action::Drop, Action::Possess]);
        return all;
    }
    all.extend([Action::Fly, Action::View, Action::Flashlight, Action::Glider, Action::Walk, Action::Drop, Action::Undo, Action::Possess]);
    all.extend([Action::FreeCam, Action::Noclip, Action::Path, Action::Trail, Action::Pause, Action::Models, Action::NewWorld, Action::Help]);
    all
}

/// The buttons for a screen of `size` (px), `unit` their radius: the ones
/// most used in reach of the right thumb, the menus' and the weapons'
/// along the top, and the drawer's (if it's open) under those.
pub fn layout(size: Vec2, unit: f32, scene: &Scene) -> Vec<Button> {
    let mut buttons = Vec::new();
    let mut add = |what: What, at: Vec2, radius: f32| {
        let label = match what {
            What::Act(a) => a.short(),
            What::More => if scene.drawer { "less" } else { "more" }.to_string(),
        };
        buttons.push(Button { what, at, radius: radius * unit, label, on: false });
    };
    // (From the top right corner, in buttons: across, down.)
    let top = |across: f32, down: f32| Vec2::new(size.x - across * unit, down * unit);
    add(What::Act(Action::Menu), top(1.3, 1.2), 0.8);
    if !scene.aiming {
        return buttons;
    }
    add(What::Act(Action::SpawnMenu), top(3.2, 1.2), 0.8);
    add(What::More, top(5.1, 1.2), 0.8);
    add(What::Act(Action::Next), top(7.4, 1.2), 0.8);
    add(What::Act(Action::Previous), top(9.3, 1.2), 0.8);
    // (From the bottom right corner: across, up.)
    let corner = |across: f32, up: f32| Vec2::new(size.x - across * unit, size.y - up * unit);
    add(What::Act(Action::Fire), corner(4.1, 3.5), 1.3);
    add(What::Act(Action::Jump), corner(1.5, 2.6), 1.05);
    add(What::Act(Action::Alt), corner(1.6, 5.2), 0.95);
    add(What::Act(Action::Crouch), corner(6.6, 1.5), 0.9);
    add(What::Act(Action::Use), corner(6.9, 4.1), 0.9);
    add(What::Act(Action::Reload), corner(4.2, 6.3), 0.85);
    add(What::Act(Action::Aim), corner(1.5, 7.5), 0.85);
    if scene.drawer {
        // (As many across as fit beside the stick's side of the screen.)
        let across = ((size.x * 0.55 / (1.9 * unit)) as usize).clamp(3, 8);
        for (k, action) in drawer(scene).into_iter().enumerate() {
            add(What::Act(action), top(1.3 + 1.9 * (k % across) as f32, 3.2 + 1.9 * (k / across) as f32), 0.8);
        }
    }
    buttons
}

/// Whether a finger down at `at` (on a screen of `size`) is on the stick's
/// part of it: the left, below the top.
fn stick_zone(at: Vec2, size: Vec2) -> bool {
    at.x < size.x * 0.4 && at.y > size.y * 0.25
}

/// The fingers on the screen, as buttons held, the stick pushed and the
/// view turned ([`Devices`]).
#[allow(clippy::type_complexity)]
pub(crate) fn fingers(
    touches: Option<Res<Touches>>,
    mut contexts: EguiContexts,
    controls: Res<Controls>,
    mut devices: ResMut<Devices>,
    mut touching: ResMut<Touching>,
    mut game: ResMut<GameState>,
    (player, settings, spawn): (Option<Res<Player>>, Option<Res<crate::PlayerSettings>>, Option<Res<crate::spawn::SpawnSettings>>),
) {
    // (As big as egui has the screen: there's no window in a scripted run.
    // On one of egui's windows: as the last frame laid them out.)
    let ctx = contexts.ctx_mut().ok();
    let size = ctx.as_ref().map_or(Vec2::ZERO, |c| Vec2::new(c.content_rect().width(), c.content_rect().height()));
    let window = |at: Vec2| ctx.as_ref().is_some_and(|c| c.layer_id_at(egui::pos2(at.x, at.y)).is_some_and(|l| l.order != egui::Order::Background));
    let (seated, walking) = player.as_ref().map_or((false, true), |p| (p.seat.is_some(), p.seat.is_none() && p.mode == MoveMode::Walk));
    let gravity = settings.is_some_and(|s| s.weapon == crate::combat::Weapon::Gravity);
    let building = spawn.is_some_and(|s| s.steered);
    let scene = Scene { aiming: game.aiming(), seated, gravity, building, drawer: touching.drawer() };
    touching.read(touches.as_deref(), size, (scene, walking), &controls, &mut devices, &mut game, window);
}

impl Touching {
    /// The fingers down on a screen `size` big, in a `scene` (and whether
    /// the player's on foot, walking), `window` saying whether a place on
    /// the screen is on one of egui's windows.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn read(
        &mut self,
        touches: Option<&Touches>,
        size: Vec2,
        (scene, walking): (Scene, bool),
        controls: &Controls,
        d: &mut Devices,
        game: &mut GameState,
        window: impl Fn(Vec2) -> bool,
    ) {
        let t = self;
        d.touch.clear();
        d.slide.clear();
        (d.look, d.tapped, t.stick) = (Vec2::ZERO, false, None);
        let playing = game.playing();
        if !shown(controls, d, t) || !playing || size == Vec2::ZERO {
            d.touch.release_all();
            t.fingers.clear();
            t.buttons.clear();
            // (The drawer's shut by a menu; what's latched isn't.)
            t.drawer &= playing;
            return;
        }
        // (On a big screen, bigger: as a phone's are to its screen, up to
        // twice the size.)
        let unit = UNIT * controls.options.touch_size * (size.min_element() / 420.0).clamp(1.0, 2.0);
        t.buttons = layout(size, unit, &scene);
        let ring = RING * unit / UNIT;
        t.ring = ring;
        t.latched.retain(|a| latches(*a, walking) && (*a != Action::Sprint || scene.building));
        let mut want: HashSet<Action> = HashSet::default();
        if let Some(touches) = touches {
            for touch in touches.iter_just_pressed() {
                let at = touch.position();
                let window = window(at);
                let button = t.buttons.iter().filter(|b| b.at.distance(at) < b.radius * 1.15).min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at))).map(|b| b.what);
                let finger = if window {
                    Finger::Window
                } else if let Some(what) = button {
                    match what {
                        What::More => t.drawer = !t.drawer,
                        What::Act(a) if latches(a, walking) => {
                            if !t.latched.remove(&a) {
                                t.latched.insert(a);
                            }
                        }
                        What::Act(_) => {}
                    }
                    Finger::Button(what)
                } else if game.in_spawn_menu() {
                    // (On the world while the spawn menu has the screen: the
                    // menu's left open beside it, as at a click there.)
                    game.spawn_aside = true;
                    Finger::Window
                } else {
                    d.tapped = true;
                    if t.drawer {
                        t.drawer = false;
                        Finger::Look
                    } else if stick_zone(at, size) && !t.fingers.values().any(|(f, _)| matches!(f, Finger::Stick(_))) {
                        Finger::Stick(at)
                    } else {
                        Finger::Look
                    }
                };
                t.fingers.insert(touch.id(), (finger, at));
            }
            t.fingers.retain(|id, _| touches.get_pressed(*id).is_some());
            for touch in touches.iter() {
                let Some((finger, last)) = t.fingers.get_mut(&touch.id()) else { continue };
                let turn = (touch.position() - *last) * DRAG * controls.options.touch_look;
                *last = touch.position();
                match finger {
                    Finger::Stick(from) => {
                        let pushed = (touch.position() - *from) / ring;
                        t.stick = Some((*from, *from + (pushed * ring).clamp_length_max(ring * SPRINT)));
                        let v = pushed.clamp_length_max(1.0);
                        for (action, by) in [(Action::Right, v.x), (Action::Left, -v.x), (Action::Back, v.y), (Action::Forward, -v.y)] {
                            if by > 0.0 {
                                d.slide.insert(action, live(by, 0.12));
                            }
                        }
                        if pushed.length() > SPRINT {
                            want.insert(Action::Sprint);
                        }
                    }
                    Finger::Look => d.look += turn,
                    Finger::Button(What::Act(a)) => {
                        if !latches(*a, walking) {
                            want.insert(*a);
                        }
                        // (Firing, the same thumb turns the view.)
                        if matches!(a, Action::Fire | Action::Alt | Action::Aim) {
                            d.look += turn;
                        }
                    }
                    _ => {}
                }
            }
        }
        want.extend(t.latched.iter().copied());
        for held in d.touch.get_pressed().copied().collect::<Vec<_>>() {
            if !want.contains(&held) {
                d.touch.release(held);
            }
        }
        for action in &want {
            d.touch.press(*action);
        }
        for b in &mut t.buttons {
            b.on = match b.what {
                What::Act(a) => want.contains(&a),
                What::More => t.drawer,
            };
        }
    }
}

/// The touchscreen's buttons and stick drawn (behind the HUD), and the
/// controller's pointer (over everything).
pub(crate) fn draw(mut contexts: EguiContexts, controls: Res<Controls>, devices: Res<Devices>, touching: Res<Touching>) -> Result {
    let ctx = contexts.ctx_mut()?;
    let alpha = |share: f32| (255.0 * (controls.options.touch_opacity * share).clamp(0.0, 1.0)) as u8;
    if !touching.buttons.is_empty() {
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Background, egui::Id::new("touch")));
        for b in &touching.buttons {
            let at = egui::pos2(b.at.x, b.at.y);
            let fill = if b.on { egui::Color32::from_rgba_unmultiplied(255, 215, 119, alpha(0.75)) } else { egui::Color32::from_rgba_unmultiplied(20, 20, 28, alpha(0.7)) };
            painter.circle(at, b.radius, fill, egui::Stroke::new(1.5, egui::Color32::from_rgba_unmultiplied(235, 235, 245, alpha(1.0))));
            let ink = if b.on { egui::Color32::from_rgba_unmultiplied(20, 20, 28, alpha(1.6)) } else { egui::Color32::from_rgba_unmultiplied(245, 245, 250, alpha(1.6)) };
            // (As big as its word fits.)
            let font = egui::FontId::proportional((b.radius * 3.0 / (b.label.chars().count().max(4) as f32)).clamp(9.0, b.radius * 0.6));
            painter.text(at, egui::Align2::CENTER_CENTER, &b.label, font, ink);
        }
        if let Some((from, now)) = touching.stick {
            let stroke = egui::Stroke::new(2.0, egui::Color32::from_rgba_unmultiplied(235, 235, 245, alpha(0.9)));
            let ring = touching.ring;
            painter.circle_stroke(egui::pos2(from.x, from.y), ring, stroke);
            painter.circle_stroke(egui::pos2(from.x, from.y), ring * SPRINT, egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(235, 235, 245, alpha(0.4))));
            painter.circle(egui::pos2(now.x, now.y), ring * 0.42, egui::Color32::from_rgba_unmultiplied(235, 235, 245, alpha(0.6)), stroke);
        }
    }
    if let Some(at) = devices.cursor {
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Debug, egui::Id::new("pad pointer")));
        let at = egui::pos2(at.x, at.y);
        let shape = vec![at, at + egui::vec2(0.0, 19.0), at + egui::vec2(5.0, 14.5), at + egui::vec2(13.5, 13.5)];
        painter.add(egui::Shape::convex_polygon(shape, egui::Color32::from_rgb(255, 215, 119), egui::Stroke::new(1.5, egui::Color32::BLACK)));
    }
    Ok(())
}

/// How fast the controller's pointer goes with the stick pushed all the
/// way, and how fast the other stick scrolls (px/s).
const POINTER: f32 = 900.0;
const SCROLL: f32 = 1100.0;

/// A controller in a menu (the view isn't the player's to turn): its left
/// stick or D-pad moves a pointer over egui's windows, A is its click, the
/// right stick scrolls and B is back (as Escape is). The mouse moved takes
/// the pointer back. (A and B as pressed while there's a pointer: one held
/// from before isn't either.)
#[allow(clippy::too_many_arguments)]
pub(crate) fn point(
    time: Res<Time<Real>>,
    pads: Query<&Gamepad>,
    context: Query<Entity, With<PrimaryEguiContext>>,
    mut moved: MessageReader<CursorMoved>,
    mut events: MessageWriter<EguiInputEvent>,
    mut contexts: EguiContexts,
    (controls, mut devices, mut game): (Res<Controls>, ResMut<Devices>, ResMut<GameState>),
    (mut held, mut spent): (Local<bool>, Local<bool>),
) {
    devices.back = false;
    // (Typing into a box of egui's: the keys are the box's.)
    devices.typing = contexts.ctx_mut().is_ok_and(|c| c.text_edit_focused());
    let moused = moved.read().count() > 0;
    let (Ok(context), Ok(size)) = (context.single(), contexts.ctx_mut().map(|c| c.content_rect().size())) else { return };
    let mut send = |event: egui::Event| {
        events.write(EguiInputEvent { context, event });
    };
    let modifiers = egui::Modifiers::NONE;
    let button = |at: Vec2, pressed: bool| egui::Event::PointerButton { pos: egui::pos2(at.x, at.y), button: egui::PointerButton::Primary, pressed, modifiers };
    // (Not while the game's played, nor while the Controls page waits for
    // a button: A is its answer then.)
    if game.aiming() || controls.listening.is_some() || moused || pads.is_empty() {
        if let Some(at) = devices.cursor.take() {
            if *held {
                send(button(at, false));
            }
            if !moused {
                send(egui::Event::PointerGone);
            }
        }
        *held = false;
        // (A or B down as the pointer comes back was pressed for something
        // else, a jump, or the Controls page's answer, which is taken
        // earlier in this very frame: it's no click or back of the
        // pointer's until it's been let go.)
        *spent = true;
        return;
    }
    let dead = controls.options.deadzone;
    let dt = time.delta_secs().min(0.1);
    let mut push = Vec2::ZERO;
    let (mut click, mut scroll, mut back) = (false, 0.0_f32, false);
    for pad in &pads {
        let stick = pad.left_stick();
        let stick = Vec2::new(live(stick.x, dead), live(stick.y, dead));
        for way in [stick, pad.dpad() * 0.45] {
            if way.length() > push.length() {
                push = way;
            }
        }
        click |= pad.pressed(GamepadButton::South);
        back |= pad.just_pressed(GamepadButton::East);
        let by = live(pad.right_stick().y, dead);
        if by.abs() > scroll.abs() {
            scroll = by;
        }
    }
    if *spent {
        *spent = click;
        (click, back) = (false, false);
    }
    devices.back = back;
    let size = Vec2::new(size.x, size.y);
    if devices.cursor.is_none() && (push != Vec2::ZERO || click || scroll != 0.0) {
        devices.cursor = Some(size / 2.0);
    }
    let Some(at) = devices.cursor else { return };
    // (Pushed a little, slowly.)
    let push = push.clamp_length_max(1.0);
    let at = (at + Vec2::new(push.x, -push.y) * push.length().max(0.35) * POINTER * dt).clamp(Vec2::ZERO, size - Vec2::ONE);
    devices.cursor = Some(at);
    send(egui::Event::PointerMoved(egui::pos2(at.x, at.y)));
    if click != *held {
        *held = click;
        send(button(at, click));
        // (On the world while the spawn menu has the screen: the menu's
        // left open beside it, as at a click there.)
        if click && game.playing() && game.in_spawn_menu() && contexts.ctx_mut().is_ok_and(|c| c.layer_id_at(egui::pos2(at.x, at.y)).is_none_or(|l| l.order == egui::Order::Background)) {
            game.spawn_aside = true;
        }
    }
    if scroll != 0.0 {
        send(egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, scroll * SCROLL * dt), modifiers, phase: egui::TouchPhase::Move });
    }
}
