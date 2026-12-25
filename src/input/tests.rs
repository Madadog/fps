use bevy::ecs::system::RunSystemOnce;
use bevy::input::gamepad::{Gamepad, GamepadAxis, GamepadButton};
use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::input::touch::{TouchInput, TouchPhase};
use super::touch::{self, Scene, Touching, What};
use super::*;
use crate::GameState;

/// What `ask` makes of the world's keys, mouse, controllers and touchscreen.
fn asked<T: 'static>(w: &mut World, ask: impl Fn(&Keys) -> T + Send + Sync + 'static) -> T {
    w.run_system_once(move |keys: Keys| ask(&keys)).unwrap()
}

#[test]
fn the_games_own_bindings_dont_clash_and_every_action_can_be_saved() {
    let binds = Bindings::default();
    for action in Action::all() {
        for bind in binds.of(action) {
            let others = binds.clashes(action, *bind);
            assert!(others.is_empty(), "{action:?} and {others:?} are both on {}", bind.label());
            assert_eq!(Bind::read(&bind.text()), Some(*bind), "{} read back", bind.text());
        }
        assert_eq!(Action::named(&action.id()), Some(action));
        assert!(!action.name().is_empty() && !action.short().is_empty());
    }
    assert_eq!(binds.clashing(), 0);
    // (Every one once, and a key for every weapon carried.)
    let all: Vec<Action> = Action::all().collect();
    assert_eq!(all.len(), Action::PLAIN.len() + SLOTS);
    assert!(all.iter().enumerate().all(|(k, a)| !all[..k].contains(a)));
    assert!((0..SLOTS as u8).all(|k| binds.of(Action::Slot(k)).len() == 1));
    // Every key that can be told from its name has one of its own, and one
    // to show.
    for (k, key) in KEYS.iter().enumerate() {
        let bind = Bind::Key(*key);
        assert_eq!(Bind::read(&bind.text()), Some(bind));
        assert!(!bind.label().is_empty() && !bind.short().is_empty());
        assert!(KEYS[..k].iter().all(|other| Bind::Key(*other).label() != bind.label()), "two keys called {}", bind.label());
    }
    assert_eq!(Bind::Key(KeyCode::ShiftLeft).label(), "Left Shift");
    assert_eq!(Bind::Key(KeyCode::ControlRight).label(), "Right Ctrl");
    assert_eq!(Bind::Key(KeyCode::KeyW).label(), "W");
    assert_eq!(Bind::Key(KeyCode::PageDown).label(), "Page Down");
    assert_eq!(Bind::Key(KeyCode::Numpad7).label(), "Num 7");
    assert_eq!(Bind::Key(KeyCode::F11).label(), "F11");
    for odd in [Bind::Mouse(MouseButton::Other(7)), Bind::Pad(GamepadButton::Other(21)), Bind::Stick(GamepadAxis::Other(3), false), Bind::Wheel(true)] {
        assert_eq!(Bind::read(&odd.text()), Some(odd));
    }
    assert_eq!(Bind::read("Nonsense"), None);
}

#[test]
fn bindings_come_back_as_they_were_saved_and_whats_not_mentioned_is_the_games_own() {
    let mut c = Controls::default();
    c.binds.put(Action::Jump, Some(0), Bind::Key(KeyCode::KeyJ));
    c.binds.put(Action::Jump, None, Bind::Mouse(MouseButton::Back));
    assert!(c.binds.take(Action::Fly, 0) && c.binds.take(Action::Fly, 0));
    c.options = Options { pad_look: 2.5, deadzone: 0.3, invert_y: true, touch: TouchMode::On, touch_size: 1.5, touch_opacity: 0.8, touch_look: 0.4 };
    let text = c.written();
    assert_eq!(Bindings::read(&text), c.binds);
    assert_eq!(Options::read(&text), c.options);
    assert_eq!(c.binds.of(Action::Jump), [Bind::Key(KeyCode::KeyJ), Bind::Pad(GamepadButton::South), Bind::Mouse(MouseButton::Back)]);
    assert!(c.binds.of(Action::Fly).is_empty() && c.binds.changed(Action::Fly) && !c.binds.changed(Action::Use));
    // A file from before an action was there, with a line of nonsense and
    // one that would leave no way to the menu.
    let old = Bindings::read("bind jump = KeyJ, Nonsense, Pad:North\nbind dance = KeyD\nbind menu = \nrubbish\noption deadzone = 7\n");
    assert_eq!(old.of(Action::Jump), [Bind::Key(KeyCode::KeyJ), Bind::Pad(GamepadButton::North)]);
    assert_eq!(old.of(Action::Menu), Action::Menu.defaults());
    assert_eq!(old.of(Action::Forward), Action::Forward.defaults());
    assert_eq!(Options::read("option deadzone = 7\noption pad_look = x\n"), Options { deadzone: 0.9, ..default() });
    // Never twice on one action; the menu keeps its last.
    let mut b = Bindings::default();
    b.put(Action::Jump, None, Bind::Key(KeyCode::Space));
    assert_eq!(b.of(Action::Jump), Action::Jump.defaults());
    assert!(b.take(Action::Menu, 0) && !b.take(Action::Menu, 0) && b.of(Action::Menu).len() == 1);
    b.reset(Action::Menu);
    assert!(!b.changed(Action::Menu));
}

#[test]
fn two_actions_on_one_key_clash_only_if_theres_a_time_for_both() {
    let mut b = Bindings::default();
    // G is the glider's and squares up what the gravity gun holds; Z undoes
    // on foot and changes down, driving.
    assert!(b.clashes(Action::Glider, Bind::Key(KeyCode::KeyG)).is_empty());
    assert!(b.clashes(Action::Undo, Bind::Key(KeyCode::KeyZ)).is_empty());
    b.put(Action::Reload, Some(0), Bind::Key(KeyCode::KeyG));
    assert_eq!(b.clashes(Action::Reload, Bind::Key(KeyCode::KeyG)), [Action::Square, Action::Glider]);
    assert_eq!(b.clashes(Action::Glider, Bind::Key(KeyCode::KeyG)), [Action::Reload]);
    assert_eq!(b.clashing(), 3);
    assert!(b.drop(Action::Reload, Bind::Key(KeyCode::KeyG)) && b.clashing() == 0);
}

#[test]
fn an_action_is_pressed_by_whatever_its_on() {
    let mut w = World::new();
    w.init_resource::<ButtonInput<KeyCode>>();
    w.init_resource::<ButtonInput<MouseButton>>();
    // With nothing else there: the game's own bindings.
    w.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Space);
    w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Right);
    assert!(asked(&mut w, |k| k.pressed(Action::Jump) && k.just_pressed(Action::Jump) && k.pressed(Action::Alt) && !k.pressed(Action::Fire)));
    assert_eq!(asked(&mut w, |k| (k.axis(Action::Forward, Action::Back), k.value(Action::Jump))), (0.0, 1.0));
    w.resource_mut::<ButtonInput<KeyCode>>().clear();
    w.resource_mut::<ButtonInput<KeyCode>>().release(KeyCode::Space);
    assert!(asked(&mut w, |k| !k.pressed(Action::Jump) && k.just_released(Action::Jump)));
    // Rebound: the old key's nothing, the new one jumps.
    let mut controls = Controls::default();
    controls.binds.put(Action::Jump, Some(0), Bind::Key(KeyCode::KeyJ));
    w.insert_resource(controls);
    w.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Space);
    assert!(asked(&mut w, |k| !k.pressed(Action::Jump)));
    w.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyJ);
    assert!(asked(&mut w, |k| k.pressed(Action::Jump)));
    // The wheel: a step each way it's on, parts of one too; an action put
    // on it is pressed as it turns.
    w.insert_resource(AccumulatedMouseScroll { delta: Vec2::new(0.0, -2.0), ..default() });
    assert_eq!(asked(&mut w, |k| (k.steps(Action::Next, Action::Previous), k.steps(Action::Further, Action::Nearer))), (2.0, -2.0));
    w.resource_mut::<Controls>().binds.put(Action::Reload, None, Bind::Wheel(false));
    assert!(asked(&mut w, |k| k.just_pressed(Action::Reload) && !k.just_released(Action::Reload)));
    w.insert_resource(AccumulatedMouseScroll::default());
    assert!(asked(&mut w, |k| !k.pressed(Action::Reload) && k.steps(Action::Next, Action::Previous) == 0.0));
    // (A key counts a step as it goes down.)
    w.resource_mut::<Controls>().binds.put(Action::Next, None, Bind::Key(KeyCode::KeyE));
    w.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyE);
    assert_eq!(asked(&mut w, |k| k.steps(Action::Next, Action::Previous)), 1.0);
}

/// A world with a controller in it, its sticks and buttons as `set` has
/// them, gathered.
fn pad(w: &mut World, set: impl FnOnce(&mut Gamepad)) {
    let had = w.query_filtered::<Entity, With<Gamepad>>().iter(w).next();
    let e = had.unwrap_or_else(|| w.spawn(Gamepad::default()).id());
    let mut pad = w.get_mut::<Gamepad>(e).unwrap();
    pad.digital_mut().clear();
    set(&mut pad);
    w.run_system_once(gather).unwrap();
}

#[test]
fn a_controllers_sticks_walk_and_look_by_how_far_theyre_pushed() {
    let mut w = World::new();
    w.init_resource::<Controls>();
    w.init_resource::<Devices>();
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_secs_f32(0.1));
    w.insert_resource(time);
    // Inside the dead zone: nothing.
    pad(&mut w, |p| { p.analog_mut().set(GamepadAxis::LeftStickY, 0.1); });
    assert_eq!(asked(&mut w, |k| (k.axis(Action::Forward, Action::Back), k.pressed(Action::Forward))), (0.0, false));
    assert_eq!(w.resource::<Devices>().last, Device::Keys);
    // Part of the way: part, and not yet "pressed"; all the way, all.
    pad(&mut w, |p| { p.analog_mut().set(GamepadAxis::LeftStickY, 0.4); });
    let (by, pressed) = asked(&mut w, |k| (k.axis(Action::Forward, Action::Back), k.pressed(Action::Forward)));
    assert!((by - 0.25 / 0.85).abs() < 1e-5 && !pressed, "{by}");
    pad(&mut w, |p| {
        p.analog_mut().set(GamepadAxis::LeftStickY, -1.0);
        p.analog_mut().set(GamepadAxis::LeftStickX, 1.0);
    });
    assert_eq!(asked(&mut w, |k| (k.axis(Action::Forward, Action::Back), k.axis(Action::Right, Action::Left))), (-1.0, 1.0));
    assert!(asked(&mut w, |k| k.just_pressed(Action::Back) && k.pressed(Action::Right) && !k.pressed(Action::Forward)));
    assert_eq!(w.resource::<Devices>().last, Device::Pad);
    // Held, it's no longer just pressed; let go, it's just released.
    pad(&mut w, |_| {});
    assert!(asked(&mut w, |k| k.pressed(Action::Back) && !k.just_pressed(Action::Back)));
    pad(&mut w, |p| { p.analog_mut().set(GamepadAxis::LeftStickY, 0.0); });
    assert!(asked(&mut w, |k| !k.pressed(Action::Back) && k.just_released(Action::Back)));
    // The other stick turns the view: right and up, faster than in
    // proportion the further it's pushed, the other way up if asked.
    pad(&mut w, |p| {
        p.analog_mut().set(GamepadAxis::RightStickX, 1.0);
        p.analog_mut().set(GamepadAxis::RightStickY, 0.0);
    });
    let full = asked(&mut w, |k| k.look());
    assert!((full.x - PAD_LOOK * 0.1).abs() < 1e-2 && full.y == 0.0, "{full}");
    pad(&mut w, |p| {
        p.analog_mut().set(GamepadAxis::RightStickX, 0.0);
        p.analog_mut().set(GamepadAxis::RightStickY, 0.575);
    });
    let half = asked(&mut w, |k| k.look());
    assert!((half.y + PAD_LOOK * 0.1 * 0.25).abs() < 1e-2 && half.x == 0.0, "{half}");
    w.resource_mut::<Controls>().options.invert_y = true;
    assert!((asked(&mut w, |k| k.look()).y + half.y).abs() < 1e-4);
    // Its buttons; the keyboard, used, is what's in hand again.
    pad(&mut w, |p| { p.digital_mut().press(GamepadButton::South); });
    assert!(asked(&mut w, |k| k.just_pressed(Action::Jump) && !k.pressed(Action::Crouch)));
    w.init_resource::<ButtonInput<KeyCode>>();
    w.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyW);
    pad(&mut w, |p| {
        p.analog_mut().set(GamepadAxis::RightStickY, 0.0);
        p.analog_mut().set(GamepadAxis::LeftStickX, 0.0);
    });
    assert_eq!(w.resource::<Devices>().last, Device::Keys);
    assert_eq!(w.resource::<Controls>().key(Action::Jump, Device::Pad), "A");
    assert_eq!(w.resource::<Controls>().key(Action::Jump, Device::Keys), "Space");
    assert_eq!(w.resource::<Controls>().key(Action::Jump, Device::Touch), "[jump]");
    assert_eq!(w.resource::<Controls>().key(Action::Sprint, Device::Keys), "Shift");
}

#[test]
fn the_controls_page_takes_the_next_thing_pressed_for_what_its_waiting_on() {
    let mut w = World::new();
    w.init_resource::<Controls>();
    w.init_resource::<Devices>();
    w.init_resource::<ButtonInput<KeyCode>>();
    w.init_resource::<ButtonInput<MouseButton>>();
    w.init_resource::<AccumulatedMouseScroll>();
    let listen_for = |w: &mut World, action: Option<Action>, slot: Option<usize>, over: bool| {
        w.resource_mut::<Controls>().listening = Some(Listening { action, slot, waited: 0, over });
        // (The click that asked is over before anything's listened for.)
        w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        w.run_system_once(listen).unwrap();
        assert!(w.resource::<Controls>().listening.is_some());
        w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
        w.resource_mut::<ButtonInput<MouseButton>>().clear();
        w.run_system_once(listen).unwrap();
    };
    // In the first one's place; and it goes no further.
    listen_for(&mut w, Some(Action::Jump), Some(0), false);
    w.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyJ);
    w.run_system_once(listen).unwrap();
    let c = w.resource::<Controls>();
    assert!(c.listening.is_none() && c.dirty && c.binds.of(Action::Jump)[0] == Bind::Key(KeyCode::KeyJ) && c.binds.of(Action::Jump).len() == 2);
    assert_eq!(c.editor.last, Some((Action::Jump, Bind::Key(KeyCode::KeyJ), Action::Jump.defaults())));
    assert!(!w.resource::<ButtonInput<KeyCode>>().just_pressed(KeyCode::KeyJ));
    w.resource_mut::<ButtonInput<KeyCode>>().reset_all();
    // One more: a mouse button, unless the pointer's on the page's own.
    listen_for(&mut w, Some(Action::Jump), None, true);
    w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Back);
    w.run_system_once(listen).unwrap();
    assert!(w.resource::<Controls>().listening.is_some());
    w.resource_mut::<ButtonInput<MouseButton>>().reset_all();
    listen_for(&mut w, Some(Action::Jump), None, false);
    w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Back);
    w.run_system_once(listen).unwrap();
    assert_eq!(w.resource::<Controls>().binds.of(Action::Jump).last(), Some(&Bind::Mouse(MouseButton::Back)));
    w.resource_mut::<ButtonInput<MouseButton>>().reset_all();
    // A controller's button; the wheel.
    listen_for(&mut w, Some(Action::Reload), Some(0), false);
    pad(&mut w, |p| { p.digital_mut().press(GamepadButton::West); });
    w.run_system_once(listen).unwrap();
    assert_eq!(w.resource::<Controls>().binds.of(Action::Reload)[0], Bind::Pad(GamepadButton::West));
    assert!(!w.resource::<Devices>().pad.just_pressed(Bind::Pad(GamepadButton::West)));
    pad(&mut w, |_| {});
    listen_for(&mut w, Some(Action::Fly), Some(0), false);
    w.insert_resource(AccumulatedMouseScroll { delta: Vec2::new(0.0, 1.0), ..default() });
    w.run_system_once(listen).unwrap();
    assert_eq!(w.resource::<Controls>().binds.of(Action::Fly)[0], Bind::Wheel(true));
    w.init_resource::<AccumulatedMouseScroll>();
    // Escape: never mind, and it doesn't shut the menu.
    let before = w.resource::<Controls>().binds.clone();
    listen_for(&mut w, Some(Action::Use), Some(0), false);
    w.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Escape);
    w.run_system_once(listen).unwrap();
    assert!(w.resource::<Controls>().listening.is_none() && w.resource::<Controls>().binds == before);
    assert!(!w.resource::<ButtonInput<KeyCode>>().just_pressed(KeyCode::Escape));
    w.resource_mut::<ButtonInput<KeyCode>>().reset_all();
    // Looking a key up changes nothing.
    listen_for(&mut w, None, None, false);
    w.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyJ);
    w.run_system_once(listen).unwrap();
    assert!(w.resource::<Controls>().editor.find == Some(Bind::Key(KeyCode::KeyJ)) && w.resource::<Controls>().binds == before);
}

/// A world with a touchscreen 1000 by 600, the game being played.
fn screen() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::input::InputPlugin));
    app.insert_resource(GameState { menu_open: false, ..default() });
    let mut controls = Controls::default();
    controls.options.touch = TouchMode::On;
    app.insert_resource(controls);
    app.init_resource::<Devices>();
    app.init_resource::<Touching>();
    let read = |touches: Res<Touches>, controls: Res<Controls>, mut devices: ResMut<Devices>, mut touching: ResMut<Touching>, mut game: ResMut<GameState>, scene: Res<Seen>| {
        let scene = Scene { aiming: game.aiming(), drawer: touching.drawer(), ..scene.0 };
        // (A window of egui's over the middle of the top.)
        let window = |at: Vec2| at.y < 100.0 && (at.x - 500.0).abs() < 100.0;
        touching.read(Some(&touches), SCREEN, (scene, !scene.seated), &controls, &mut devices, &mut game, window);
    };
    app.init_resource::<Seen>();
    app.add_systems(PreUpdate, (gather, read).chain().after(bevy::input::InputSystems));
    app
}

const SCREEN: Vec2 = Vec2::new(1000.0, 600.0);

/// What the test's screen is laid out for.
#[derive(Resource, Default)]
struct Seen(Scene);

/// Where `what`'s button is, as the screen was last laid out.
fn button(app: &App, what: What) -> Vec2 {
    app.world().resource::<Touching>().buttons.iter().find(|b| b.what == what).map(|b| b.at).unwrap_or_else(|| panic!("no button for {what:?}"))
}

fn finger(app: &mut App, id: u64, phase: TouchPhase, at: Vec2) {
    app.world_mut().write_message(TouchInput { phase, position: at, window: Entity::PLACEHOLDER, force: None, id });
}

#[test]
fn the_touchscreens_buttons_are_all_on_the_screen_and_apart() {
    for size in [Vec2::new(1920.0, 1080.0), Vec2::new(844.0, 390.0), Vec2::new(667.0, 375.0)] {
        for scene in [Scene { aiming: true, ..default() }, Scene { aiming: true, seated: true, gravity: true, building: false, drawer: true }, Scene { aiming: true, building: true, drawer: true, ..default() }, Scene::default()] {
            let buttons = touch::layout(size, touch::UNIT, &scene);
            assert_eq!(buttons.len() > 1, scene.aiming);
            for (k, b) in buttons.iter().enumerate() {
                let inside = b.at.x - b.radius >= 0.0 && b.at.y - b.radius >= 0.0 && b.at.x + b.radius <= size.x && b.at.y + b.radius <= size.y;
                assert!(inside, "{:?} off a screen {size} at {}", b.what, b.at);
                // (The drawer, open, is over the others: they're under it.)
                for other in &buttons[..k] {
                    let drawn_over = scene.drawer && k >= 12;
                    assert!(drawn_over || other.at.distance(b.at) >= other.radius + b.radius, "{:?} on {:?} on a screen {size}", b.what, other.what);
                }
            }
            if scene.drawer {
                let acts: Vec<What> = buttons.iter().map(|b| b.what).collect();
                // (Those for what's being done there.)
                assert_eq!([Action::Horn, Action::Freeze, Action::BuildTurn, Action::Fly].map(|a| acts.contains(&What::Act(a))), [scene.seated, scene.gravity, scene.building, true]);
            }
        }
    }
}

#[test]
fn fingers_on_the_screen_walk_look_and_press_buttons() {
    let mut app = screen();
    app.update();
    let held = |app: &mut App, action: Action| asked(app.world_mut(), move |k| (k.pressed(action), k.just_pressed(action)));
    // A finger down on the left is the stick: pushed up a little, walking
    // slowly; out past its ring, sprinting. Another, on the right, turns
    // the view as it's dragged.
    let from = Vec2::new(200.0, 400.0);
    finger(&mut app, 1, TouchPhase::Started, from);
    app.update();
    assert!(app.world().resource::<Devices>().tapped && app.world().resource::<Devices>().last == Device::Touch);
    assert_eq!(asked(app.world_mut(), |k| (k.axis(Action::Forward, Action::Back), k.look(), k.tapped())), (0.0, Vec2::ZERO, true));
    finger(&mut app, 1, TouchPhase::Moved, from + Vec2::new(0.0, -44.0));
    finger(&mut app, 2, TouchPhase::Started, Vec2::new(600.0, 300.0));
    app.update();
    let ahead = asked(app.world_mut(), |k| k.axis(Action::Forward, Action::Back));
    assert!(ahead > 0.3 && ahead < 0.6 && held(&mut app, Action::Sprint) == (false, false), "{ahead}");
    finger(&mut app, 1, TouchPhase::Moved, from + Vec2::new(-100.0, -100.0));
    finger(&mut app, 2, TouchPhase::Moved, Vec2::new(610.0, 295.0));
    app.update();
    let (ahead, across, look) = asked(app.world_mut(), |k| (k.axis(Action::Forward, Action::Back), k.axis(Action::Right, Action::Left), k.look()));
    assert!((ahead - -across).abs() < 1e-5 && ahead > 0.6 && held(&mut app, Action::Sprint) == (true, true), "{ahead} {across}");
    assert!(look.x > 10.0 && look.y < -5.0 && (look.x + 2.0 * look.y).abs() < 1e-3, "{look}");
    // Held still (nothing's heard of a finger that doesn't move): the view's
    // still, the stick as it was.
    app.update();
    assert_eq!(asked(app.world_mut(), |k| (k.look(), k.axis(Action::Forward, Action::Back))), (Vec2::ZERO, ahead));
    // Lifted: nothing more of either.
    finger(&mut app, 1, TouchPhase::Ended, from);
    finger(&mut app, 2, TouchPhase::Ended, Vec2::new(610.0, 295.0));
    app.update();
    assert_eq!(asked(app.world_mut(), |k| (k.axis(Action::Forward, Action::Back), k.look(), k.pressed(Action::Sprint))), (0.0, Vec2::ZERO, false));
    // A button's held while the finger's on it; dragged, on fire, it turns
    // the view too.
    let fire = button(&app, What::Act(Action::Fire));
    finger(&mut app, 3, TouchPhase::Started, fire + Vec2::new(5.0, 5.0));
    app.update();
    assert_eq!(held(&mut app, Action::Fire), (true, true));
    assert!(!app.world().resource::<Devices>().tapped);
    finger(&mut app, 3, TouchPhase::Moved, fire + Vec2::new(25.0, 5.0));
    app.update();
    assert_eq!(held(&mut app, Action::Fire), (true, false));
    assert!(asked(app.world_mut(), |k| k.look()).x > 10.0);
    finger(&mut app, 3, TouchPhase::Ended, fire);
    app.update();
    assert!(asked(app.world_mut(), |k| !k.pressed(Action::Fire) && k.just_released(Action::Fire)));
    // Crouch stays on until it's touched again (on foot: in a seat, where
    // it's the way down, only while it's held).
    let crouch = button(&app, What::Act(Action::Crouch));
    let tap = |app: &mut App, at: Vec2| {
        finger(app, 4, TouchPhase::Started, at);
        app.update();
        finger(app, 4, TouchPhase::Ended, at);
        app.update();
    };
    tap(&mut app, crouch);
    assert_eq!(held(&mut app, Action::Crouch), (true, false));
    tap(&mut app, crouch);
    assert_eq!(held(&mut app, Action::Crouch), (false, false));
    tap(&mut app, crouch);
    app.world_mut().resource_mut::<Seen>().0.seated = true;
    app.update();
    assert_eq!(held(&mut app, Action::Crouch), (false, false));
    finger(&mut app, 4, TouchPhase::Started, crouch);
    app.update();
    assert_eq!(held(&mut app, Action::Crouch), (true, true));
    finger(&mut app, 4, TouchPhase::Ended, crouch);
    app.update();
    assert_eq!(held(&mut app, Action::Crouch), (false, false));
    // "more" opens the drawer, where the horn is (in a seat); a finger
    // down on the world shuts it.
    assert!(!app.world().resource::<Touching>().buttons.iter().any(|b| b.what == What::Act(Action::Horn)));
    let more = button(&app, What::More);
    tap(&mut app, more);
    let horn = button(&app, What::Act(Action::Horn));
    finger(&mut app, 5, TouchPhase::Started, horn);
    app.update();
    assert_eq!(held(&mut app, Action::Horn), (true, true));
    finger(&mut app, 5, TouchPhase::Ended, horn);
    app.update();
    tap(&mut app, Vec2::new(300.0, 500.0));
    assert!(!app.world().resource::<Touching>().drawer());
    assert_eq!(asked(app.world_mut(), |k| k.axis(Action::Forward, Action::Back)), 0.0);
}

#[test]
fn fingers_on_a_menu_are_the_menus() {
    let mut app = screen();
    app.update();
    // On one of egui's windows: nothing of the game's.
    finger(&mut app, 1, TouchPhase::Started, Vec2::new(500.0, 50.0));
    app.update();
    finger(&mut app, 1, TouchPhase::Moved, Vec2::new(520.0, 80.0));
    app.update();
    assert!(!app.world().resource::<Devices>().tapped && asked(app.world_mut(), |k| k.look()) == Vec2::ZERO);
    finger(&mut app, 1, TouchPhase::Ended, Vec2::new(520.0, 80.0));
    // With the spawn menu up, only the menu's button's there; a finger on
    // the world leaves the menu open beside it, and does nothing else.
    app.world_mut().resource_mut::<GameState>().spawn_menu = true;
    app.update();
    assert_eq!(app.world().resource::<Touching>().buttons.len(), 1);
    finger(&mut app, 2, TouchPhase::Started, Vec2::new(200.0, 400.0));
    app.update();
    assert!(app.world().resource::<GameState>().aiming() && !app.world().resource::<Devices>().tapped);
    assert!(app.world().resource::<Touching>().stick.is_none());
    finger(&mut app, 2, TouchPhase::Ended, Vec2::new(200.0, 400.0));
    app.update();
    assert!(app.world().resource::<Touching>().buttons.len() > 5);
    // The menu's button opens the menu (as Escape would: it's the action);
    // with it open there are no buttons, and nothing's held.
    let menu = button(&app, What::Act(Action::Menu));
    finger(&mut app, 3, TouchPhase::Started, menu);
    app.update();
    assert!(asked(app.world_mut(), |k| k.just_pressed(Action::Menu)));
    app.world_mut().resource_mut::<GameState>().menu_open = true;
    app.update();
    assert!(app.world().resource::<Touching>().buttons.is_empty() && asked(app.world_mut(), |k| !k.pressed(Action::Menu)));
    // Off: never there, whatever's touched.
    app.world_mut().resource_mut::<GameState>().menu_open = false;
    app.world_mut().resource_mut::<Controls>().options.touch = TouchMode::Off;
    app.update();
    assert!(app.world().resource::<Touching>().buttons.is_empty());
}

#[test]
fn prose_names_what_an_action_is_on() {
    // (With nothing kept: the game's own keys.)
    assert_eq!(worded("{Alt} a thing ({undo} puts it back), {free_cam} or {spawn_menu}"), "Right click a thing (Z puts it back), L or Q");
    assert_eq!(worded("{fire} throws; {sprint} faster; {} and {nonsense} and {kind:?} left be, and an open { too"), "left click throws; Shift faster; {} and {nonsense} and {kind:?} left be, and an open { too");
    // Every action named in the game's prose is one.
    for file in ["ui.rs", "spawn.rs", "rooms.rs", "combat.rs", "edit.rs", "chain.rs", "possess.rs", "player.rs"] {
        let text = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(file)).unwrap();
        for (k, _) in text.match_indices("worded(") {
            let said = &text[k..text[k..].find(";\n").map_or(text.len(), |end| k + end)];
            for name in said.split('{').skip(1).filter_map(|rest| rest.split_once('}')).map(|(name, _)| name) {
                let plain = !name.is_empty() && name.chars().all(|c| c.is_alphabetic() || c == '_');
                assert!(!plain || Action::named(&name.to_lowercase()).is_some() || said.contains("format!"), "{file}: no action {name}");
            }
        }
    }
}

#[test]
fn keys_typed_into_a_box_are_not_the_games_but_escape() {
    let mut w = World::new();
    w.init_resource::<ButtonInput<KeyCode>>();
    w.init_resource::<ButtonInput<MouseButton>>();
    w.init_resource::<Devices>();
    for key in [KeyCode::KeyW, KeyCode::KeyQ, KeyCode::Escape] {
        w.resource_mut::<ButtonInput<KeyCode>>().press(key);
    }
    w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
    let heard = |w: &mut World| asked(w, |k| (k.pressed(Action::Forward), k.just_pressed(Action::SpawnMenu), k.just_pressed(Action::Menu), k.pressed(Action::Fire)));
    assert_eq!(heard(&mut w), (true, true, true, true));
    // (A name with a W and a Q in it typed into the spawn menu's box
    // neither walks nor shuts the menu.)
    w.resource_mut::<Devices>().typing = true;
    assert_eq!(heard(&mut w), (false, false, true, true));
}

#[test]
fn a_button_held_as_the_controllers_pointer_comes_isnt_its_click_or_back_until_let_go() {
    // A (or B) put on an action with the controller: the Controls page took
    // the press as its answer and, the page no longer waiting by the time
    // the pointer looked at the controller in that same frame, the pointer
    // took it too: a click at the middle of the screen with A, the menu shut
    // with B. Likewise A held (a jump) as the menu or the news of a win came
    // up was a click in the middle of that.
    use bevy_egui::input::EguiInputEvent;
    use bevy_egui::{EguiContext, EguiUserTextures, PrimaryEguiContext, egui};
    let mut w = World::new();
    w.init_resource::<Controls>();
    w.init_resource::<Devices>();
    w.init_resource::<ButtonInput<KeyCode>>();
    w.init_resource::<ButtonInput<MouseButton>>();
    w.init_resource::<AccumulatedMouseScroll>();
    w.init_resource::<Time<Real>>();
    w.init_resource::<EguiUserTextures>();
    w.init_resource::<Messages<EguiInputEvent>>();
    w.init_resource::<Messages<CursorMoved>>();
    w.insert_resource(GameState { menu_open: true, ..default() });
    w.spawn((EguiContext::default(), PrimaryEguiContext));
    let point = w.register_system(touch::point);
    // What the pointer did in a frame: (clicked down, let up), and whether it
    // said back.
    let frame = |w: &mut World| {
        w.run_system(point).unwrap();
        let events: Vec<_> = w.resource_mut::<Messages<EguiInputEvent>>().drain().collect();
        let count = |down: bool| events.iter().filter(|e| matches!(e.event, egui::Event::PointerButton { pressed, .. } if pressed == down)).count();
        ((count(true), count(false)), w.resource::<Devices>().back)
    };
    let hold = |w: &mut World, button: GamepadButton| pad(w, |p| p.digital_mut().press(button));
    let keep = |w: &mut World| pad(w, |_| {});
    let let_go = |w: &mut World, button: GamepadButton| pad(w, |p| p.digital_mut().release(button));
    let wait_for = |w: &mut World, action: Action| w.resource_mut::<Controls>().listening = Some(Listening { action: Some(action), slot: Some(0), waited: 3, over: false });
    // The page waits (no pointer meanwhile); A is its answer, and no click,
    // that frame or while it's held; let go and pressed again, it clicks.
    keep(&mut w);
    wait_for(&mut w, Action::Jump);
    assert_eq!(frame(&mut w), ((0, 0), false));
    hold(&mut w, GamepadButton::South);
    w.run_system_once(listen).unwrap();
    let c = w.resource::<Controls>();
    assert!(c.listening.is_none() && c.binds.of(Action::Jump)[0] == Bind::Pad(GamepadButton::South));
    assert_eq!(frame(&mut w), ((0, 0), false), "A, the page's answer");
    assert!(w.resource::<Devices>().cursor.is_none());
    keep(&mut w);
    assert_eq!(frame(&mut w), ((0, 0), false), "A, still held");
    let_go(&mut w, GamepadButton::South);
    assert_eq!(frame(&mut w), ((0, 0), false), "A, let go");
    hold(&mut w, GamepadButton::South);
    assert_eq!(frame(&mut w), ((1, 0), false), "A, pressed again");
    assert!(w.resource::<Devices>().cursor.is_some());
    let_go(&mut w, GamepadButton::South);
    assert_eq!(frame(&mut w), ((0, 1), false));
    // B as its answer isn't back as well; pressed again, it is.
    wait_for(&mut w, Action::Crouch);
    assert_eq!(frame(&mut w), ((0, 0), false));
    hold(&mut w, GamepadButton::East);
    w.run_system_once(listen).unwrap();
    assert!(w.resource::<Controls>().listening.is_none());
    assert_eq!(frame(&mut w), ((0, 0), false), "B, the page's answer");
    let_go(&mut w, GamepadButton::East);
    assert_eq!(frame(&mut w), ((0, 0), false));
    hold(&mut w, GamepadButton::East);
    assert_eq!(frame(&mut w), ((0, 0), true), "B, pressed again");
    let_go(&mut w, GamepadButton::East);
    assert_eq!(frame(&mut w), ((0, 0), false));
    // Played with A held (no pointer); the menu comes up: no click until
    // it's let go and pressed again.
    w.resource_mut::<GameState>().menu_open = false;
    hold(&mut w, GamepadButton::South);
    assert_eq!(frame(&mut w), ((0, 0), false));
    w.resource_mut::<GameState>().menu_open = true;
    keep(&mut w);
    assert_eq!(frame(&mut w), ((0, 0), false), "A, held as the menu came up");
    let_go(&mut w, GamepadButton::South);
    assert_eq!(frame(&mut w), ((0, 0), false));
    hold(&mut w, GamepadButton::South);
    assert_eq!(frame(&mut w), ((1, 0), false));
}

#[test]
fn a_key_that_couldnt_be_read_back_from_its_saved_name_isnt_the_controls_pages_answer() {
    // A key the saved bindings have no name for (the mute key, a Japanese
    // keyboard's Convert, one the system can't name) was taken for an
    // action, worked until the game was shut, and was passed over when the
    // bindings were read the next time: the action came back with one
    // binding fewer, or none at all.
    use bevy::input::keyboard::NativeKeyCode;
    let mut w = World::new();
    w.init_resource::<Controls>();
    w.init_resource::<Devices>();
    w.init_resource::<ButtonInput<KeyCode>>();
    w.init_resource::<ButtonInput<MouseButton>>();
    w.init_resource::<AccumulatedMouseScroll>();
    let before = w.resource::<Controls>().binds.clone();
    for key in [KeyCode::AudioVolumeMute, KeyCode::Convert, KeyCode::Lang1, KeyCode::F25, KeyCode::Unidentified(NativeKeyCode::Xkb(201))] {
        assert_eq!(Bind::read(&Bind::Key(key).text()), None, "{key:?}");
        w.resource_mut::<Controls>().listening = Some(Listening { action: Some(Action::Jump), slot: Some(0), waited: 3, over: false });
        w.resource_mut::<ButtonInput<KeyCode>>().press(key);
        w.run_system_once(listen).unwrap();
        // (Still waiting, for one that can be: nothing's changed.)
        let c = w.resource::<Controls>();
        assert!(c.listening.is_some() && !c.dirty && c.binds.of(Action::Jump) == before.of(Action::Jump), "{key:?}: {:?}", c.binds.of(Action::Jump));
        // Pressed along with one that can: that one's the answer, and it
        // comes back from what's saved.
        w.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyJ);
        w.run_system_once(listen).unwrap();
        let c = w.resource::<Controls>();
        assert!(c.listening.is_none() && c.binds.of(Action::Jump)[0] == Bind::Key(KeyCode::KeyJ), "{key:?}: {:?}", c.binds.of(Action::Jump));
        assert_eq!(Bindings::read(&c.binds.written()).of(Action::Jump), c.binds.of(Action::Jump), "{key:?}");
        let mut c = w.resource_mut::<Controls>();
        (c.binds, c.dirty) = (before.clone(), false);
        w.resource_mut::<ButtonInput<KeyCode>>().reset_all();
    }
}
