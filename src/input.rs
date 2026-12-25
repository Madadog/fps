//! What the player asks for, whatever it's asked with. The game's systems
//! ask after an [`Action`] ("is jump held?") through [`Keys`], which looks
//! at what's bound to it ([`Bindings`]: keys, mouse buttons, the wheel, a
//! controller's buttons and sticks) and at the buttons on a touchscreen
//! ([`touch`]). What's bound to what is the player's to change (the menu's
//! Controls page: [`editor`]) and is kept from one run to the next, beside
//! the leaderboards.
//!
//! Keys and mouse buttons are looked at as they're asked after, so a test
//! that presses `KeyCode::Space` has pressed jump with nothing else set up.
//! A controller's state is gathered once a frame ([`gather`]) into
//! [`Devices`], where the touchscreen's buttons are too.

use std::path::PathBuf;
use std::sync::LazyLock;

use bevy::ecs::system::SystemParam;
use bevy::input::gamepad::{Gamepad, GamepadAxis, GamepadButton};
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

pub mod editor;
pub mod touch;

#[cfg(test)]
mod tests;

/// How many weapons have a key of their own ([`Action::Slot`]).
pub const SLOTS: usize = 16;

/// Something the player can ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Forward,
    Back,
    Left,
    Right,
    /// Up, flying; a vehicle's handbrake; a skateboard's kickflip; a tank's
    /// machine gun.
    Jump,
    /// The surfboard, if it's on; down, flying.
    Crouch,
    /// Walking pace; down, flying.
    Walk,
    /// A vehicle's boost.
    Sprint,
    LookUp,
    LookDown,
    LookLeft,
    LookRight,
    Fire,
    /// What right click does: the weapon's other use, else spawning or the
    /// tool picked.
    Alt,
    Aim,
    Reload,
    Next,
    Previous,
    Drop,
    /// The k-th of the weapons carried (0: empty hands); in the spawn
    /// menu, the k-th thing shown.
    Slot(u8),
    /// The gravity gun: what's held stays where it is.
    Freeze,
    /// The gravity gun: looking about turns what's held.
    Turn,
    /// The gravity gun: what's held squared up.
    Square,
    Further,
    Nearer,
    /// With a building tool in the spawn tool's hand
    /// ([`crate::edit::hand`]): what's to be put up turned, raised and
    /// lowered (or a brush made wider and narrower), what the crosshair's on
    /// copied, and the magnet and the grid turned on and off.
    BuildTurn,
    BuildHigher,
    BuildLower,
    BuildCopy,
    BuildGrid,
    Use,
    SpawnMenu,
    Undo,
    Possess,
    Glider,
    Flashlight,
    GearUp,
    GearDown,
    Horn,
    Lights,
    Seat,
    Fly,
    Noclip,
    View,
    FreeCam,
    Menu,
    Help,
    NewWorld,
    Path,
    Trail,
    Models,
    Pause,
}

/// The pages the actions are sorted into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Category {
    Movement,
    Looking,
    Weapons,
    Gravity,
    Building,
    Things,
    Vehicles,
    Ways,
    Game,
}

impl Category {
    pub const ALL: [Category; 9] = [Category::Movement, Category::Looking, Category::Weapons, Category::Gravity, Category::Building, Category::Things, Category::Vehicles, Category::Ways, Category::Game];

    pub fn name(self) -> &'static str {
        match self {
            Category::Movement => "Moving",
            Category::Looking => "Looking about",
            Category::Weapons => "Weapons",
            Category::Gravity => "Gravity gun, holding something",
            Category::Building => "Spawn tool, building",
            Category::Things => "Things",
            Category::Vehicles => "Vehicles",
            Category::Ways => "Ways of going about",
            Category::Game => "The game",
        }
    }
}

/// When an action's listened for: two bound to the same key clash only if
/// there's a time both are ([`Action::when`]).
const FOOT: u8 = 1;
/// (Holding something with the gravity gun.)
const HELD: u8 = 2;
const SEAT: u8 = 4;
/// (A building tool in the spawn tool's hand.)
const BUILD: u8 = 8;
const ALWAYS: u8 = FOOT | HELD | SEAT | BUILD;

impl Action {
    /// Every one but the slots, in the order they're listed.
    const PLAIN: [Action; 51] = [
        Action::Forward,
        Action::Back,
        Action::Left,
        Action::Right,
        Action::Jump,
        Action::Crouch,
        Action::Walk,
        Action::Sprint,
        Action::LookUp,
        Action::LookDown,
        Action::LookLeft,
        Action::LookRight,
        Action::Fire,
        Action::Alt,
        Action::Aim,
        Action::Reload,
        Action::Next,
        Action::Previous,
        Action::Drop,
        Action::Freeze,
        Action::Turn,
        Action::Square,
        Action::Further,
        Action::Nearer,
        Action::BuildTurn,
        Action::BuildHigher,
        Action::BuildLower,
        Action::BuildCopy,
        Action::BuildGrid,
        Action::Use,
        Action::SpawnMenu,
        Action::Undo,
        Action::Possess,
        Action::Glider,
        Action::Flashlight,
        Action::GearUp,
        Action::GearDown,
        Action::Horn,
        Action::Lights,
        Action::Seat,
        Action::Fly,
        Action::Noclip,
        Action::View,
        Action::FreeCam,
        Action::Menu,
        Action::Help,
        Action::NewWorld,
        Action::Path,
        Action::Trail,
        Action::Models,
        Action::Pause,
    ];

    /// All of them: a category's together, the slots after the weapons'
    /// other keys.
    pub fn all() -> impl Iterator<Item = Action> {
        let slots = (0..SLOTS as u8).map(Action::Slot);
        let at = Action::PLAIN.iter().position(|a| *a == Action::Freeze).unwrap_or(0);
        Action::PLAIN[..at].iter().copied().chain(slots).chain(Action::PLAIN[at..].iter().copied())
    }

    /// What it's saved as.
    pub fn id(self) -> String {
        match self {
            Action::Slot(k) => format!("slot{}", k + 1),
            other => {
                // (`SpawnMenu` as `spawn_menu`.)
                let mut id = String::new();
                for c in format!("{other:?}").chars() {
                    if c.is_uppercase() && !id.is_empty() {
                        id.push('_');
                    }
                    id.push(c.to_ascii_lowercase());
                }
                id
            }
        }
    }

    pub fn named(id: &str) -> Option<Action> {
        Action::all().find(|a| a.id() == id)
    }

    /// What it does, as the Controls page and the help have it.
    pub fn name(self) -> String {
        let name = match self {
            Action::Forward => "Forwards",
            Action::Back => "Backwards",
            Action::Left => "Left",
            Action::Right => "Right",
            Action::Jump => "Jump · up, flying · handbrake · kickflip",
            Action::Crouch => "Crouch · surfboard · down, flying",
            Action::Walk => "Walk slowly · down, flying",
            Action::Sprint => "Sprint · go faster",
            Action::LookUp => "Look up",
            Action::LookDown => "Look down",
            Action::LookLeft => "Look left",
            Action::LookRight => "Look right",
            Action::Fire => "Shoot · throw · swing · draw",
            Action::Alt => "The weapon's other use · spawn · use the tool",
            Action::Aim => "Aim (hold)",
            Action::Reload => "Reload",
            Action::Next => "Next weapon",
            Action::Previous => "Weapon before",
            Action::Drop => "Drop the weapon in hand",
            Action::Slot(0) => "Empty hands",
            Action::Slot(k) => return format!("Weapon {k} of those carried"),
            Action::Freeze => "Leave it where it is",
            Action::Turn => "Turn it (hold, and look about)",
            Action::Square => "Square it up",
            Action::Further => "Further off",
            Action::Nearer => "Nearer",
            Action::BuildTurn => "Turn it (back, sprinting)",
            Action::BuildHigher => "Higher · bigger (taller, sprinting)",
            Action::BuildLower => "Lower · smaller (shorter, sprinting)",
            Action::BuildCopy => "Copy the piece aimed at (all joined to it, sprinting)",
            Action::BuildGrid => "Magnet, grid or free (straight again, sprinting)",
            Action::Use => "Pick up · put down · get in · get out",
            Action::SpawnMenu => "Spawn menu",
            Action::Undo => "Undo a spawn, a joint, a change to the world",
            Action::Possess => "Drive a creature",
            Action::Glider => "Hang glider",
            Action::Flashlight => "Flashlight",
            Action::GearUp => "Gear up",
            Action::GearDown => "Gear down",
            Action::Horn => "Horn",
            Action::Lights => "Lights",
            Action::Seat => "Change seats",
            Action::Fly => "Fly",
            Action::Noclip => "Noclip",
            Action::View => "Third person",
            Action::FreeCam => "Free camera",
            Action::Menu => "Menu",
            Action::Help => "Show or hide the help",
            Action::NewWorld => "New world",
            Action::Path => "Path to the goal",
            Action::Trail => "Breadcrumbs",
            Action::Models => "3D models",
            Action::Pause => "Pause the simulation",
        };
        name.to_string()
    }

    /// A word or two for it: on a touchscreen's button, and in the help.
    pub fn short(self) -> String {
        let short = match self {
            Action::Forward => "forwards",
            Action::Back => "back",
            Action::Left => "left",
            Action::Right => "right",
            Action::Jump => "jump",
            Action::Crouch => "crouch",
            Action::Walk => "walk",
            Action::Sprint => "sprint",
            Action::LookUp => "look up",
            Action::LookDown => "look down",
            Action::LookLeft => "look left",
            Action::LookRight => "look right",
            Action::Fire => "fire",
            Action::Alt => "alt",
            Action::Aim => "aim",
            Action::Reload => "reload",
            Action::Next => "next",
            Action::Previous => "prev",
            Action::Drop => "drop",
            Action::Slot(0) => "hands",
            Action::Slot(k) => return format!("weapon {k}"),
            Action::Freeze => "freeze",
            Action::Turn => "turn",
            Action::Square => "square",
            Action::Further => "further",
            Action::Nearer => "nearer",
            Action::BuildTurn => "rotate",
            Action::BuildHigher => "higher",
            Action::BuildLower => "lower",
            Action::BuildCopy => "copy",
            Action::BuildGrid => "magnet",
            Action::Use => "use",
            Action::SpawnMenu => "spawn",
            Action::Undo => "undo",
            Action::Possess => "drive",
            Action::Glider => "glider",
            Action::Flashlight => "light",
            Action::GearUp => "gear +",
            Action::GearDown => "gear -",
            Action::Horn => "horn",
            Action::Lights => "lights",
            Action::Seat => "seat",
            Action::Fly => "fly",
            Action::Noclip => "noclip",
            Action::View => "view",
            Action::FreeCam => "camera",
            Action::Menu => "menu",
            Action::Help => "help",
            Action::NewWorld => "new",
            Action::Path => "path",
            Action::Trail => "trail",
            Action::Models => "models",
            Action::Pause => "pause",
        };
        short.to_string()
    }

    pub fn category(self) -> Category {
        match self {
            Action::Forward | Action::Back | Action::Left | Action::Right | Action::Jump | Action::Crouch | Action::Walk | Action::Sprint => Category::Movement,
            Action::LookUp | Action::LookDown | Action::LookLeft | Action::LookRight => Category::Looking,
            Action::Fire | Action::Alt | Action::Aim | Action::Reload | Action::Next | Action::Previous | Action::Drop | Action::Slot(_) => Category::Weapons,
            Action::Freeze | Action::Turn | Action::Square | Action::Further | Action::Nearer => Category::Gravity,
            Action::BuildTurn | Action::BuildHigher | Action::BuildLower | Action::BuildCopy | Action::BuildGrid => Category::Building,
            Action::Use | Action::SpawnMenu | Action::Undo | Action::Possess | Action::Glider | Action::Flashlight => Category::Things,
            Action::GearUp | Action::GearDown | Action::Horn | Action::Lights | Action::Seat => Category::Vehicles,
            Action::Fly | Action::Noclip | Action::View | Action::FreeCam => Category::Ways,
            Action::Menu | Action::Help | Action::NewWorld | Action::Path | Action::Trail | Action::Models | Action::Pause => Category::Game,
        }
    }

    /// When it's listened for ([`FOOT`], [`HELD`], [`SEAT`], [`BUILD`]).
    fn when(self) -> u8 {
        match self {
            // (The wheel's the weapons', but for what the gravity gun holds
            // and what's being built.)
            Action::Next | Action::Previous => FOOT | SEAT,
            Action::Reload => FOOT | HELD | SEAT,
            Action::BuildTurn | Action::BuildHigher | Action::BuildLower | Action::BuildCopy | Action::BuildGrid => BUILD,
            Action::Freeze | Action::Turn | Action::Square | Action::Further | Action::Nearer => HELD,
            Action::Glider => FOOT | BUILD,
            // (Driving, the same key's a gear.)
            Action::Undo | Action::Fly | Action::Noclip => FOOT | HELD | BUILD,
            Action::GearUp | Action::GearDown | Action::Horn | Action::Lights | Action::Seat => SEAT,
            _ => ALWAYS,
        }
    }

    /// Whether there's a time both this and `other` are listened for.
    pub fn meets(self, other: Action) -> bool {
        self.when() & other.when() != 0
    }

    /// What it's on until the player says otherwise.
    pub fn defaults(self) -> Vec<Bind> {
        use Bind::{Key, Mouse, Pad, Stick, Wheel};
        use GamepadButton as B;
        match self {
            Action::Forward => vec![Key(KeyCode::KeyW), Key(KeyCode::ArrowUp), Stick(GamepadAxis::LeftStickY, true)],
            Action::Back => vec![Key(KeyCode::KeyS), Key(KeyCode::ArrowDown), Stick(GamepadAxis::LeftStickY, false)],
            Action::Left => vec![Key(KeyCode::KeyA), Key(KeyCode::ArrowLeft), Stick(GamepadAxis::LeftStickX, false)],
            Action::Right => vec![Key(KeyCode::KeyD), Key(KeyCode::ArrowRight), Stick(GamepadAxis::LeftStickX, true)],
            Action::Jump => vec![Key(KeyCode::Space), Pad(B::South)],
            Action::Crouch => vec![Key(KeyCode::ControlLeft), Key(KeyCode::ControlRight), Pad(B::East)],
            Action::Walk => vec![Key(KeyCode::KeyC)],
            Action::Sprint => vec![Key(KeyCode::ShiftLeft), Key(KeyCode::ShiftRight), Pad(B::LeftThumb)],
            Action::LookUp => vec![Stick(GamepadAxis::RightStickY, true)],
            Action::LookDown => vec![Stick(GamepadAxis::RightStickY, false)],
            Action::LookLeft => vec![Stick(GamepadAxis::RightStickX, false)],
            Action::LookRight => vec![Stick(GamepadAxis::RightStickX, true)],
            Action::Fire => vec![Mouse(MouseButton::Left), Pad(B::RightTrigger2)],
            Action::Alt => vec![Mouse(MouseButton::Right), Pad(B::RightTrigger)],
            Action::Aim => vec![Mouse(MouseButton::Middle), Pad(B::LeftTrigger2)],
            Action::Reload => vec![Key(KeyCode::KeyR), Pad(B::North)],
            Action::Next => vec![Wheel(false), Pad(B::DPadRight)],
            Action::Previous => vec![Wheel(true), Pad(B::DPadLeft)],
            Action::Drop => vec![Key(KeyCode::KeyY)],
            Action::Slot(k) => SLOT_KEYS.get(k as usize).map(|k| Key(*k)).into_iter().collect(),
            Action::Freeze => vec![Key(KeyCode::KeyX), Pad(B::LeftTrigger)],
            Action::Turn => vec![Key(KeyCode::KeyT)],
            Action::Square => vec![Key(KeyCode::KeyG)],
            Action::Further => vec![Wheel(true), Pad(B::DPadRight)],
            Action::Nearer => vec![Wheel(false), Pad(B::DPadLeft)],
            Action::BuildTurn => vec![Key(KeyCode::KeyR), Pad(B::North)],
            Action::BuildHigher => vec![Wheel(true)],
            Action::BuildLower => vec![Wheel(false)],
            Action::BuildCopy => vec![Key(KeyCode::KeyT), Pad(B::LeftTrigger)],
            Action::BuildGrid => vec![Key(KeyCode::KeyX)],
            Action::Use => vec![Key(KeyCode::KeyE), Pad(B::West)],
            Action::SpawnMenu => vec![Key(KeyCode::KeyQ), Pad(B::Select)],
            Action::Undo => vec![Key(KeyCode::KeyZ)],
            Action::Possess => vec![Key(KeyCode::KeyP)],
            Action::Glider => vec![Key(KeyCode::KeyG)],
            Action::Flashlight => vec![Key(KeyCode::KeyI), Pad(B::DPadUp)],
            Action::GearUp => vec![Key(KeyCode::KeyX)],
            Action::GearDown => vec![Key(KeyCode::KeyZ), Pad(B::LeftTrigger)],
            Action::Horn => vec![Key(KeyCode::KeyJ), Pad(B::DPadDown)],
            Action::Lights => vec![Key(KeyCode::KeyO)],
            Action::Seat => vec![Key(KeyCode::KeyU)],
            Action::Fly => vec![Key(KeyCode::KeyF), Pad(B::DPadDown)],
            Action::Noclip => vec![Key(KeyCode::KeyN)],
            Action::View => vec![Key(KeyCode::KeyV), Pad(B::RightThumb)],
            Action::FreeCam => vec![Key(KeyCode::KeyL)],
            Action::Menu => vec![Key(KeyCode::Escape), Pad(B::Start)],
            Action::Help => vec![Key(KeyCode::F1)],
            Action::NewWorld => vec![Key(KeyCode::F5)],
            Action::Path => vec![Key(KeyCode::KeyH)],
            Action::Trail => vec![Key(KeyCode::KeyB)],
            Action::Models => vec![Key(KeyCode::KeyM)],
            Action::Pause => vec![Key(KeyCode::KeyK)],
        }
    }
}

/// The slots' keys, until they're changed.
const SLOT_KEYS: [KeyCode; SLOTS] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
    KeyCode::Digit0,
    KeyCode::Minus,
    KeyCode::Equal,
    KeyCode::Backspace,
    KeyCode::Backslash,
    KeyCode::BracketRight,
    KeyCode::BracketLeft,
];

/// Something an action can be on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bind {
    Key(KeyCode),
    Mouse(MouseButton),
    /// The wheel, turned up (true) or down.
    Wheel(bool),
    Pad(GamepadButton),
    /// A stick pushed one way along one of its axes (true: right, or up).
    Stick(GamepadAxis, bool),
}

/// The keys that can be told from their saved names ([`Bind::text`]).
const KEYS: [KeyCode; 132] = {
    use KeyCode::*;
    [
        Backquote, Backslash, BracketLeft, BracketRight, Comma, Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9, Equal,
        IntlBackslash, IntlRo, IntlYen, KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT,
        KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ, Minus, Period, Quote, Semicolon, Slash, AltLeft, AltRight, Backspace, CapsLock, ContextMenu, ControlLeft,
        ControlRight, Enter, SuperLeft, SuperRight, ShiftLeft, ShiftRight, Space, Tab, Delete, End, Help, Home, Insert, PageDown, PageUp, ArrowDown,
        ArrowLeft, ArrowRight, ArrowUp, NumLock, Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7, Numpad8, Numpad9, NumpadAdd,
        NumpadBackspace, NumpadClear, NumpadComma, NumpadDecimal, NumpadDivide, NumpadEnter, NumpadEqual, NumpadMultiply, NumpadSubtract, Escape,
        PrintScreen, ScrollLock, Pause, F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, F15, F16, F17, F18, F19, F20, F21, F22, F23, F24,
        BrowserBack, BrowserForward, MediaPlayPause, MediaStop, MediaTrackNext, MediaTrackPrevious, AudioVolumeDown, AudioVolumeUp,
    ]
};

/// `CapsLock` as `Caps Lock`.
fn spaced(name: &str) -> String {
    let mut out = String::new();
    let mut last = ' ';
    for c in name.chars() {
        if !out.is_empty() && (c.is_uppercase() && !last.is_uppercase() || c.is_ascii_digit() && last.is_lowercase()) {
            out.push(' ');
        }
        out.push(c);
        last = c;
    }
    out
}

impl Bind {
    /// On a controller (not the keyboard or the mouse).
    pub fn pad(self) -> bool {
        matches!(self, Bind::Pad(_) | Bind::Stick(..))
    }

    /// What it's called, on the Controls page.
    pub fn label(self) -> String {
        match self {
            Bind::Key(key) => {
                let name = format!("{key:?}");
                let plain = match key {
                    KeyCode::Backquote => "`",
                    KeyCode::Backslash => "\\",
                    KeyCode::BracketLeft => "[",
                    KeyCode::BracketRight => "]",
                    KeyCode::Comma => ",",
                    KeyCode::Equal => "=",
                    KeyCode::Minus => "-",
                    KeyCode::Period => ".",
                    KeyCode::Quote => "'",
                    KeyCode::Semicolon => ";",
                    KeyCode::Slash => "/",
                    KeyCode::Escape => "Esc",
                    KeyCode::ArrowUp => "Up",
                    KeyCode::ArrowDown => "Down",
                    KeyCode::ArrowLeft => "Left",
                    KeyCode::ArrowRight => "Right",
                    KeyCode::NumpadAdd => "Num +",
                    KeyCode::NumpadSubtract => "Num -",
                    KeyCode::NumpadMultiply => "Num *",
                    KeyCode::NumpadDivide => "Num /",
                    KeyCode::NumpadDecimal => "Num .",
                    _ => "",
                };
                if !plain.is_empty() {
                    return plain.to_string();
                }
                if let Some(letter) = name.strip_prefix("Key").or(name.strip_prefix("Digit")) {
                    return letter.to_string();
                }
                if let Some(rest) = name.strip_prefix("Numpad") {
                    return format!("Num {}", spaced(rest));
                }
                // (`ShiftLeft` as `Left Shift`.)
                for (side, said) in [("Left", "Left"), ("Right", "Right")] {
                    if let Some(which) = name.strip_suffix(side) {
                        let which = if which == "Control" { "Ctrl" } else { which };
                        return format!("{said} {which}");
                    }
                }
                spaced(&name)
            }
            Bind::Mouse(MouseButton::Left) => "Left click".to_string(),
            Bind::Mouse(MouseButton::Right) => "Right click".to_string(),
            Bind::Mouse(MouseButton::Middle) => "Middle click".to_string(),
            Bind::Mouse(MouseButton::Back) => "Mouse back".to_string(),
            Bind::Mouse(MouseButton::Forward) => "Mouse forward".to_string(),
            Bind::Mouse(MouseButton::Other(k)) => format!("Mouse {k}"),
            Bind::Wheel(true) => "Wheel up".to_string(),
            Bind::Wheel(false) => "Wheel down".to_string(),
            Bind::Pad(button) => match button {
                GamepadButton::South => "Pad A".to_string(),
                GamepadButton::East => "Pad B".to_string(),
                GamepadButton::West => "Pad X".to_string(),
                GamepadButton::North => "Pad Y".to_string(),
                GamepadButton::LeftTrigger => "LB".to_string(),
                GamepadButton::RightTrigger => "RB".to_string(),
                GamepadButton::LeftTrigger2 => "LT".to_string(),
                GamepadButton::RightTrigger2 => "RT".to_string(),
                GamepadButton::LeftThumb => "Left stick click".to_string(),
                GamepadButton::RightThumb => "Right stick click".to_string(),
                GamepadButton::DPadUp => "D-pad up".to_string(),
                GamepadButton::DPadDown => "D-pad down".to_string(),
                GamepadButton::DPadLeft => "D-pad left".to_string(),
                GamepadButton::DPadRight => "D-pad right".to_string(),
                GamepadButton::Other(k) => format!("Pad button {k}"),
                other => format!("Pad {other:?}"),
            },
            Bind::Stick(axis, positive) => {
                let (stick, across) = match axis {
                    GamepadAxis::LeftStickX => ("Left stick", true),
                    GamepadAxis::LeftStickY => ("Left stick", false),
                    GamepadAxis::RightStickX => ("Right stick", true),
                    GamepadAxis::RightStickY => ("Right stick", false),
                    GamepadAxis::LeftZ => return format!("Left Z {}", if positive { "+" } else { "-" }),
                    GamepadAxis::RightZ => return format!("Right Z {}", if positive { "+" } else { "-" }),
                    GamepadAxis::Other(k) => return format!("Pad axis {k} {}", if positive { "+" } else { "-" }),
                };
                let way = match (across, positive) {
                    (true, true) => "right",
                    (true, false) => "left",
                    (false, true) => "up",
                    (false, false) => "down",
                };
                format!("{stick} {way}")
            }
        }
    }

    /// What it's called in a line of help, where there's little room.
    pub fn short(self) -> String {
        match self {
            Bind::Key(KeyCode::Backspace) => "←".to_string(),
            Bind::Key(KeyCode::ShiftLeft | KeyCode::ShiftRight) => "Shift".to_string(),
            Bind::Key(KeyCode::ControlLeft | KeyCode::ControlRight) => "Ctrl".to_string(),
            Bind::Key(KeyCode::AltLeft | KeyCode::AltRight) => "Alt".to_string(),
            Bind::Pad(GamepadButton::South) => "A".to_string(),
            Bind::Pad(GamepadButton::East) => "B".to_string(),
            Bind::Pad(GamepadButton::West) => "X".to_string(),
            Bind::Pad(GamepadButton::North) => "Y".to_string(),
            Bind::Pad(GamepadButton::LeftThumb) => "L3".to_string(),
            Bind::Pad(GamepadButton::RightThumb) => "R3".to_string(),
            Bind::Pad(GamepadButton::Start) => "Start".to_string(),
            Bind::Pad(GamepadButton::Select) => "Select".to_string(),
            Bind::Mouse(_) | Bind::Wheel(_) => self.label().to_lowercase(),
            other => other.label(),
        }
    }

    /// What it's saved as.
    pub fn text(self) -> String {
        match self {
            Bind::Key(key) => format!("{key:?}"),
            Bind::Mouse(MouseButton::Other(k)) => format!("Mouse:Other{k}"),
            Bind::Mouse(button) => format!("Mouse:{button:?}"),
            Bind::Wheel(up) => format!("Wheel:{}", if up { "Up" } else { "Down" }),
            Bind::Pad(GamepadButton::Other(k)) => format!("Pad:Other{k}"),
            Bind::Pad(button) => format!("Pad:{button:?}"),
            Bind::Stick(axis, positive) => {
                let axis = match axis {
                    GamepadAxis::Other(k) => format!("Other{k}"),
                    axis => format!("{axis:?}"),
                };
                format!("Stick:{axis}{}", if positive { "+" } else { "-" })
            }
        }
    }

    /// The one saved as `text` ([`Bind::text`]).
    pub fn read(text: &str) -> Option<Bind> {
        let other = |name: &str| name.strip_prefix("Other").and_then(|k| k.parse::<u32>().ok());
        if let Some(name) = text.strip_prefix("Mouse:") {
            let button = [MouseButton::Left, MouseButton::Right, MouseButton::Middle, MouseButton::Back, MouseButton::Forward].into_iter().find(|b| format!("{b:?}") == name);
            return button.or(other(name).map(|k| MouseButton::Other(k as u16))).map(Bind::Mouse);
        }
        if let Some(way) = text.strip_prefix("Wheel:") {
            return matches!(way, "Up" | "Down").then_some(Bind::Wheel(way == "Up"));
        }
        if let Some(name) = text.strip_prefix("Pad:") {
            let button = GamepadButton::all().into_iter().find(|b| format!("{b:?}") == name);
            return button.or(other(name).map(GamepadButton::Other)).map(Bind::Pad);
        }
        if let Some(name) = text.strip_prefix("Stick:") {
            let positive = name.ends_with('+');
            let name = name.strip_suffix(['+', '-'])?;
            let axis = GamepadAxis::all().into_iter().find(|a| format!("{a:?}") == name);
            return axis.or(other(name).map(GamepadAxis::Other)).map(|a| Bind::Stick(a, positive));
        }
        KEYS.into_iter().find(|k| format!("{k:?}") == text).map(Bind::Key)
    }
}

/// What every action is on.
#[derive(Clone, Debug, PartialEq)]
pub struct Bindings(HashMap<Action, Vec<Bind>>);

impl Default for Bindings {
    fn default() -> Self {
        Bindings(Action::all().map(|a| (a, a.defaults())).collect())
    }
}

/// The game's own bindings: what's asked after where there's no
/// [`Controls`] (a test's world).
static DEFAULT: LazyLock<Bindings> = LazyLock::new(Bindings::default);

impl Bindings {
    pub fn of(&self, action: Action) -> &[Bind] {
        self.0.get(&action).map_or(&[], |b| b.as_slice())
    }

    /// `bind` put on `action`: in place of the one at `slot`, or as one
    /// more. (Never there twice.)
    pub fn put(&mut self, action: Action, slot: Option<usize>, bind: Bind) {
        let binds = self.0.entry(action).or_default();
        match slot.filter(|k| *k < binds.len()) {
            Some(k) => binds[k] = bind,
            None => binds.push(bind),
        }
        let mut seen = Vec::new();
        binds.retain(|b| {
            let new = !seen.contains(b);
            seen.push(*b);
            new
        });
    }

    /// The one at `slot` taken off `action`. (The menu keeps its last: with
    /// none there'd be no way back to this page.)
    pub fn take(&mut self, action: Action, slot: usize) -> bool {
        let binds = self.0.entry(action).or_default();
        if slot >= binds.len() || (action == Action::Menu && binds.len() == 1) {
            return false;
        }
        binds.remove(slot);
        true
    }

    /// `bind` taken off `action`, wherever it is there.
    pub fn drop(&mut self, action: Action, bind: Bind) -> bool {
        self.of(action).iter().position(|b| *b == bind).is_some_and(|k| self.take(action, k))
    }

    pub fn reset(&mut self, action: Action) {
        self.0.insert(action, action.defaults());
    }

    pub fn changed(&self, action: Action) -> bool {
        self.of(action) != action.defaults()
    }

    /// The other actions `bind` is on that are listened for when `action`
    /// is.
    pub fn clashes(&self, action: Action, bind: Bind) -> Vec<Action> {
        Action::all().filter(|other| *other != action && other.meets(action) && self.of(*other).contains(&bind)).collect()
    }

    /// How many actions have something on them that's on another too.
    pub fn clashing(&self) -> usize {
        Action::all().filter(|a| self.of(*a).iter().any(|b| !self.clashes(*a, *b).is_empty())).count()
    }

    /// As text, to be saved: a line for each action.
    pub fn written(&self) -> String {
        let mut text = String::new();
        for action in Action::all() {
            let binds: Vec<String> = self.of(action).iter().map(|b| b.text()).collect();
            text.push_str(&format!("bind {} = {}\n", action.id(), binds.join(", ")));
        }
        text
    }

    /// Those `text` holds ([`Bindings::written`]). What it doesn't mention
    /// is left as the game has it (an action added since it was saved), and
    /// what can't be made out is left out.
    pub fn read(text: &str) -> Bindings {
        let mut read = Bindings::default();
        for line in text.lines() {
            let Some((action, binds)) = line.strip_prefix("bind ").and_then(|l| l.split_once('=')) else { continue };
            let Some(action) = Action::named(action.trim()) else { continue };
            let binds: Vec<Bind> = binds.split(',').filter_map(|b| Bind::read(b.trim())).collect();
            // (A menu with nothing on it would be no way out.)
            if action == Action::Menu && binds.is_empty() {
                continue;
            }
            read.0.insert(action, Vec::new());
            for bind in binds {
                read.put(action, None, bind);
            }
        }
        read
    }
}

/// When the touchscreen's buttons are shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchMode {
    /// Once the screen's touched, until a key or the mouse or a controller
    /// is used.
    Auto,
    On,
    Off,
}

impl TouchMode {
    pub const ALL: [TouchMode; 3] = [TouchMode::Auto, TouchMode::On, TouchMode::Off];

    pub fn name(self) -> &'static str {
        match self {
            TouchMode::Auto => "When the screen's touched",
            TouchMode::On => "Always",
            TouchMode::Off => "Never",
        }
    }
}

/// How the controller and the touchscreen feel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    /// How fast a stick pushed all the way turns the view (1: [`PAD_LOOK`]).
    pub pad_look: f32,
    /// How far a stick's pushed before it counts (0 to 1).
    pub deadzone: f32,
    /// Looking up and down the other way round (the mouse too).
    pub invert_y: bool,
    pub touch: TouchMode,
    /// The touchscreen's buttons: how big (1: [`touch::UNIT`]), how solid
    /// (0 to 1), and how fast a finger dragged turns the view.
    pub touch_size: f32,
    pub touch_opacity: f32,
    pub touch_look: f32,
}

impl Default for Options {
    fn default() -> Self {
        Options { pad_look: 1.0, deadzone: 0.15, invert_y: false, touch: TouchMode::Auto, touch_size: 1.0, touch_opacity: 0.5, touch_look: 1.0 }
    }
}

impl Options {
    fn written(&self) -> String {
        let touch = match self.touch {
            TouchMode::Auto => "auto",
            TouchMode::On => "on",
            TouchMode::Off => "off",
        };
        format!(
            "option pad_look = {}\noption deadzone = {}\noption invert_y = {}\noption touch = {touch}\noption touch_size = {}\noption touch_opacity = {}\noption touch_look = {}\n",
            self.pad_look, self.deadzone, self.invert_y, self.touch_size, self.touch_opacity, self.touch_look
        )
    }

    fn read(text: &str) -> Options {
        let mut o = Options::default();
        for line in text.lines() {
            let Some((name, value)) = line.strip_prefix("option ").and_then(|l| l.split_once('=')) else { continue };
            let value = value.trim();
            let number = |within: std::ops::RangeInclusive<f32>, or: f32| value.parse::<f32>().ok().filter(|v| v.is_finite()).map_or(or, |v| v.clamp(*within.start(), *within.end()));
            match name.trim() {
                "pad_look" => o.pad_look = number(0.1..=5.0, o.pad_look),
                "deadzone" => o.deadzone = number(0.0..=0.9, o.deadzone),
                "invert_y" => o.invert_y = value == "true",
                "touch" => {
                    o.touch = match value {
                        "on" => TouchMode::On,
                        "off" => TouchMode::Off,
                        _ => TouchMode::Auto,
                    }
                }
                "touch_size" => o.touch_size = number(0.5..=2.0, o.touch_size),
                "touch_opacity" => o.touch_opacity = number(0.1..=1.0, o.touch_opacity),
                "touch_look" => o.touch_look = number(0.1..=5.0, o.touch_look),
                _ => {}
            }
        }
        o
    }
}

/// The Controls page waiting for something to be pressed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listening {
    /// What it's to go on (none: it's only being looked up, to show what's
    /// on it).
    pub action: Option<Action>,
    /// In place of which of the action's (none: as one more).
    pub slot: Option<usize>,
    /// Frames it's waited: the click that asked isn't the answer.
    pub waited: u32,
    /// The pointer's on the page's own buttons (cancel, unbind): a click
    /// there is for them.
    pub over: bool,
}

/// What was last used: the help names its keys or buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Device {
    #[default]
    Keys,
    Pad,
    Touch,
}

/// The bindings and the options, as they are and as they're saved.
#[derive(Resource, Default)]
pub struct Controls {
    pub binds: Bindings,
    pub options: Options,
    pub listening: Option<Listening>,
    /// The Controls page's own state.
    pub editor: editor::Editor,
    /// Changed since they were saved.
    pub dirty: bool,
    file: Option<PathBuf>,
}

impl Controls {
    /// Where they're saved: beside the leaderboards.
    pub fn home() -> Option<PathBuf> {
        crate::minigames::Records::home().map(|f| f.with_file_name("controls.txt"))
    }

    /// Those saved in `file` (the game's own, if it's not there), and saved
    /// there from now on.
    pub fn kept_in(file: PathBuf) -> Controls {
        let text = crate::minigames::saved(&file).unwrap_or_default();
        Controls { binds: Bindings::read(&text), options: Options::read(&text), file: Some(file), ..default() }
    }

    pub fn written(&self) -> String {
        format!("# Polyhedral maze: what's bound to what (the menu's Controls page writes this).\n{}{}", self.options.written(), self.binds.written())
    }

    /// What `action` is on, for a line of help: the first of its keys, or
    /// of its controller buttons if that's what was last used; on a
    /// touchscreen, its button's name.
    pub fn key(&self, action: Action, device: Device) -> String {
        let binds = self.binds.of(action);
        let first = match device {
            Device::Touch => return format!("[{}]", action.short()),
            Device::Pad => binds.iter().find(|b| b.pad()),
            Device::Keys => binds.iter().find(|b| !b.pad()),
        };
        first.or(binds.first()).map_or("(nothing)".to_string(), |b| b.short())
    }

    /// The four ways to go, as one: `WASD` if that's what they're on, `Left
    /// stick` if they're all that stick's.
    pub fn moving(&self, device: Device) -> String {
        let keys = [Action::Forward, Action::Left, Action::Back, Action::Right].map(|a| self.key(a, device));
        let stick = keys[0].strip_suffix(" up").filter(|stick| keys.iter().all(|k| k.starts_with(stick)));
        match stick {
            Some(stick) => stick.to_string(),
            None if keys.iter().all(|k| k.chars().count() == 1) => keys.concat(),
            None => keys.join("/"),
        }
    }
}

/// What every action's called just now ([`Controls::key`], for what was
/// last used), for [`worded`]: kept where text is made that has no way to
/// the resources (a tool's one-line description, a note from deep in a
/// system). None: the game's own bindings, on the keyboard (a test's).
static CALLED: std::sync::RwLock<Option<HashMap<Action, String>>> = std::sync::RwLock::new(None);

/// How many times what the actions are called has been put anew ([`call`]):
/// while it's the same, [`worded`] makes of a text what it made before.
static CALLED_ANEW: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// How many times what the actions are called has changed: for what's
/// made of [`worded`] text, to be made again only when this has gone up.
pub fn called_anew() -> u32 {
    CALLED_ANEW.load(std::sync::atomic::Ordering::Relaxed)
}

/// `text` with every `{action}` in it (an action as it's saved: `{alt}`,
/// `{free_cam}`) put as what that action's on just now, for what was last
/// used; `{Action}`, with a capital, begins with one ("Right click a
/// thing"). Anything else in braces is left as it is.
pub fn worded(text: &str) -> String {
    let called = CALLED.read().ok();
    let called = called.as_ref().and_then(|c| c.as_ref());
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let Some(len) = rest[open..].find('}') else { break };
        let name = &rest[open + 1..open + len];
        let capital = name.starts_with(|c: char| c.is_uppercase());
        match Action::named(&name.to_lowercase()) {
            Some(action) => {
                let key = called.and_then(|c| c.get(&action).cloned()).unwrap_or_else(|| DEFAULT.of(action).iter().find(|b| !b.pad()).map_or("(nothing)".to_string(), |b| b.short()));
                out.push_str(&rest[..open]);
                let mut letters = key.chars();
                match letters.next().filter(|_| capital) {
                    Some(first) => out.extend(first.to_uppercase().chain(letters)),
                    None => out.push_str(&key),
                }
            }
            None => out.push_str(&rest[..open + len + 1]),
        }
        rest = &rest[open + len + 1..];
    }
    out.push_str(rest);
    out
}

/// What every action's called, kept up for [`worded`]: as the bindings
/// change, or what's in hand does.
fn call(controls: Res<Controls>, devices: Res<Devices>, mut was: Local<Option<(Bindings, Device)>>) {
    if was.as_ref().is_some_and(|(binds, device)| *device == devices.last && *binds == controls.binds) {
        return;
    }
    *was = Some((controls.binds.clone(), devices.last));
    if let Ok(mut called) = CALLED.write() {
        *called = Some(Action::all().map(|a| (a, controls.key(a, devices.last))).collect());
        CALLED_ANEW.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

/// How far the wheel turns for a step, where it's told in pixels.
const SCROLL_STEP: f32 = 40.0;

/// How fast a stick pushed all the way turns the view, in what the mouse
/// would have had to move a second (so it's as the mouse's sensitivity
/// has it too): about 200° a second.
const PAD_LOOK: f32 = 1750.0;

/// How far a stick's pushed (of all the way) to count as pressed.
const PUSHED: f32 = 0.5;

/// What's gathered each frame from the controllers and the touchscreen.
#[derive(Resource, Default)]
pub struct Devices {
    /// The controllers' buttons, and their sticks pushed over halfway.
    pub(crate) pad: ButtonInput<Bind>,
    /// How far each stick's pushed along each axis (-1 to 1, 0 inside the
    /// dead zone).
    pub(crate) sticks: HashMap<GamepadAxis, f32>,
    /// The touchscreen's buttons.
    pub touch: ButtonInput<Action>,
    /// How far the touchscreen's stick is pushed towards each of the ways
    /// to go (0 to 1).
    pub slide: HashMap<Action, f32>,
    /// How far fingers dragged over the screen turn the view this frame
    /// (as the mouse moving so far would).
    pub look: Vec2,
    /// A finger came down on the world this frame.
    pub tapped: bool,
    pub last: Device,
    /// How many controllers there are.
    pub pads: usize,
    /// Where the controller's pointer is, while it has one (in a menu).
    pub cursor: Option<Vec2>,
    /// The controller's "back" was pressed in a menu this frame.
    pub back: bool,
    /// A box of egui's is being typed into: the keys are its own, and no
    /// action's (but Escape's).
    pub typing: bool,
}

/// What's asked for: every system's way of hearing the keys, the mouse, the
/// controllers and the touchscreen.
#[derive(SystemParam)]
pub struct Keys<'w> {
    keys: Option<Res<'w, ButtonInput<KeyCode>>>,
    mouse: Option<Res<'w, ButtonInput<MouseButton>>>,
    motion: Option<Res<'w, AccumulatedMouseMotion>>,
    scroll: Option<Res<'w, AccumulatedMouseScroll>>,
    controls: Option<Res<'w, Controls>>,
    devices: Option<Res<'w, Devices>>,
    time: Option<Res<'w, Time>>,
}

impl Keys<'_> {
    fn binds(&self, action: Action) -> &[Bind] {
        self.controls.as_ref().map_or(&*DEFAULT, |c| &c.binds).of(action)
    }

    /// How many steps the wheel's turned this frame, up (or down).
    fn wheel(&self, up: bool) -> f32 {
        let Some(scroll) = &self.scroll else { return 0.0 };
        let steps = match scroll.unit {
            MouseScrollUnit::Line => scroll.delta.y,
            MouseScrollUnit::Pixel => scroll.delta.y / SCROLL_STEP,
        };
        if up { steps.max(0.0) } else { (-steps).max(0.0) }
    }

    /// The keyboard's the game's to hear `key` from: nothing's being typed
    /// (Escape always is).
    fn heard(&self, key: KeyCode) -> bool {
        key == KeyCode::Escape || !self.devices.as_ref().is_some_and(|d| d.typing)
    }

    fn down(&self, bind: Bind) -> bool {
        match bind {
            Bind::Key(key) => self.heard(key) && self.keys.as_ref().is_some_and(|k| k.pressed(key)),
            Bind::Mouse(button) => self.mouse.as_ref().is_some_and(|m| m.pressed(button)),
            Bind::Wheel(up) => self.wheel(up) > 0.0,
            _ => self.devices.as_ref().is_some_and(|d| d.pad.pressed(bind)),
        }
    }

    fn went_down(&self, bind: Bind) -> bool {
        match bind {
            Bind::Key(key) => self.heard(key) && self.keys.as_ref().is_some_and(|k| k.just_pressed(key)),
            Bind::Mouse(button) => self.mouse.as_ref().is_some_and(|m| m.just_pressed(button)),
            Bind::Wheel(up) => self.wheel(up) > 0.0,
            _ => self.devices.as_ref().is_some_and(|d| d.pad.just_pressed(bind)),
        }
    }

    fn went_up(&self, bind: Bind) -> bool {
        match bind {
            Bind::Key(key) => self.keys.as_ref().is_some_and(|k| k.just_released(key)),
            Bind::Mouse(button) => self.mouse.as_ref().is_some_and(|m| m.just_released(button)),
            Bind::Wheel(_) => false,
            _ => self.devices.as_ref().is_some_and(|d| d.pad.just_released(bind)),
        }
    }

    pub fn pressed(&self, action: Action) -> bool {
        self.binds(action).iter().any(|b| self.down(*b)) || self.devices.as_ref().is_some_and(|d| d.touch.pressed(action))
    }

    pub fn just_pressed(&self, action: Action) -> bool {
        self.binds(action).iter().any(|b| self.went_down(*b)) || self.devices.as_ref().is_some_and(|d| d.touch.just_pressed(action))
    }

    pub fn just_released(&self, action: Action) -> bool {
        self.binds(action).iter().any(|b| self.went_up(*b)) || self.devices.as_ref().is_some_and(|d| d.touch.just_released(action))
    }

    /// How hard it's asked for, 0 to 1: a stick part of the way is part.
    pub fn value(&self, action: Action) -> f32 {
        let devices = self.devices.as_deref();
        let mut most: f32 = 0.0;
        for bind in self.binds(action) {
            most = most.max(match *bind {
                Bind::Stick(axis, positive) => {
                    let pushed = devices.and_then(|d| d.sticks.get(&axis)).copied().unwrap_or(0.0);
                    if positive { pushed.max(0.0) } else { (-pushed).max(0.0) }
                }
                other => self.down(other) as u8 as f32,
            });
        }
        let touched = devices.map_or(0.0, |d| d.slide.get(&action).copied().unwrap_or(0.0).max(d.touch.pressed(action) as u8 as f32));
        most.max(touched).min(1.0)
    }

    /// One way less the other, -1 to 1.
    pub fn axis(&self, plus: Action, minus: Action) -> f32 {
        self.value(plus) - self.value(minus)
    }

    /// How many steps it's asked for this frame, one way less the other:
    /// a step each time either's pressed, and as many as the wheel's turned
    /// where it's on the wheel (parts of a step too).
    pub fn steps(&self, plus: Action, minus: Action) -> f32 {
        self.steps_but(plus, minus, &[])
    }

    /// [`Keys::steps`], but not by anything one of `others` is on too.
    pub fn steps_but(&self, plus: Action, minus: Action, others: &[Action]) -> f32 {
        let theirs = |b: &Bind| others.iter().any(|o| self.binds(*o).contains(b));
        let count = |action: Action| {
            let bound: f32 = self.binds(action).iter().filter(|b| !theirs(b)).map(|b| match *b {
                Bind::Wheel(up) => self.wheel(up),
                other => self.went_down(other) as u8 as f32,
            })
            .sum();
            bound + self.devices.as_ref().is_some_and(|d| d.touch.just_pressed(action)) as u8 as f32
        };
        count(plus) - count(minus)
    }

    /// How far the view's asked to turn this frame, as the mouse moving so
    /// far (x: right, y: down): the mouse, the sticks (or keys) that look
    /// about, fingers dragged over a touchscreen.
    pub fn look(&self) -> Vec2 {
        let options = self.controls.as_ref().map_or_else(Options::default, |c| c.options);
        let mouse = self.motion.as_ref().map_or(Vec2::ZERO, |m| m.delta);
        let dt = self.time.as_ref().map_or(0.0, |t| t.delta_secs());
        // (Pushed a little, slowly: as the square of how far.)
        let stick = Vec2::new(self.axis(Action::LookRight, Action::LookLeft), self.axis(Action::LookDown, Action::LookUp)).clamp_length_max(1.0);
        let stick = stick * stick.length() * PAD_LOOK * options.pad_look * dt;
        let by = mouse + stick + self.devices.as_ref().map_or(Vec2::ZERO, |d| d.look);
        if options.invert_y { Vec2::new(by.x, -by.y) } else { by }
    }

    /// A finger came down on the world this frame (not on a button).
    pub fn tapped(&self) -> bool {
        self.devices.as_ref().is_some_and(|d| d.tapped)
    }
}

/// A stick's push with the dead zone taken out of it: nothing inside it,
/// and from nothing at its edge up to all the way.
fn live(pushed: f32, dead: f32) -> f32 {
    let dead = dead.clamp(0.0, 0.95);
    let over = (pushed.abs() - dead) / (1.0 - dead);
    if over <= 0.0 { 0.0 } else { over.min(1.0) * pushed.signum() }
}

/// The controllers' buttons and sticks as they are this frame (any
/// controller's: they're taken as one), and what was last used.
#[allow(clippy::too_many_arguments)]
pub(crate) fn gather(
    pads: Query<&Gamepad>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    motion: Option<Res<AccumulatedMouseMotion>>,
    touches: Option<Res<Touches>>,
    controls: Res<Controls>,
    mut devices: ResMut<Devices>,
) {
    let d = &mut *devices;
    d.pad.clear();
    d.pads = pads.iter().count();
    let mut set = |bind: Bind, on: bool| if on { d.pad.press(bind) } else { d.pad.release(bind) };
    let mut pushed = false;
    for axis in GamepadAxis::all() {
        let most = pads.iter().filter_map(|p| p.get(axis)).fold(0.0_f32, |most, v| if v.abs() > most.abs() { v } else { most });
        let v = live(most, controls.options.deadzone);
        d.sticks.insert(axis, v);
        set(Bind::Stick(axis, true), v > PUSHED);
        set(Bind::Stick(axis, false), v < -PUSHED);
        pushed |= v.abs() > PUSHED;
    }
    for button in GamepadButton::all() {
        set(Bind::Pad(button), pads.iter().any(|p| p.pressed(button)));
    }
    let keyed = keys.is_some_and(|k| k.get_just_pressed().next().is_some())
        || mouse.is_some_and(|m| m.get_just_pressed().next().is_some())
        || motion.is_some_and(|m| m.delta != Vec2::ZERO);
    if touches.is_some_and(|t| t.iter().next().is_some() || t.any_just_pressed()) {
        d.last = Device::Touch;
    } else if pushed || d.pad.get_just_pressed().next().is_some() {
        d.last = Device::Pad;
    } else if keyed {
        d.last = Device::Keys;
    }
}

/// The Controls page is waiting ([`Controls::listening`]): the first key,
/// mouse button, turn of the wheel, controller button or stick pressed is
/// its answer, and goes no further (Escape: never mind).
fn listen(
    mut controls: ResMut<Controls>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    scroll: Res<AccumulatedMouseScroll>,
    mut devices: ResMut<Devices>,
) {
    let Some(mut l) = controls.listening else { return };
    l.waited += 1;
    controls.listening = Some(l);
    if l.waited < 3 {
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        keys.clear_just_pressed(KeyCode::Escape);
        controls.listening = None;
        return;
    }
    // (Of the keys, one the saved bindings can name: any other would be
    // passed over when they're read, and the action left without it.)
    let key = keys.get_just_pressed().copied().find(|key| KEYS.contains(key));
    let button = mouse.get_just_pressed().next().copied().filter(|_| !l.over);
    let wheel = (scroll.delta.y != 0.0).then_some(Bind::Wheel(scroll.delta.y > 0.0));
    let pad = devices.pad.get_just_pressed().next().copied();
    let Some(bind) = key.map(Bind::Key).or(button.map(Bind::Mouse)).or(wheel).or(pad) else { return };
    if let Some(key) = key {
        keys.clear_just_pressed(key);
    }
    if let Some(pad) = pad {
        devices.pad.clear_just_pressed(pad);
    }
    controls.listening = None;
    match l.action {
        Some(action) => {
            let before = controls.binds.of(action).to_vec();
            controls.binds.put(action, l.slot, bind);
            if controls.binds.of(action) != before {
                controls.editor.last = Some((action, bind, before));
                controls.dirty = true;
            }
        }
        None => controls.editor.find = Some(bind),
    }
}

/// The bindings saved, once they've changed (and aren't in the middle of
/// being).
fn keep(mut controls: ResMut<Controls>) {
    if !controls.dirty || controls.listening.is_some() {
        return;
    }
    controls.dirty = false;
    if let Some(file) = &controls.file
        && let Err(why) = crate::minigames::save(file, &controls.written())
    {
        warn!("the controls can't be saved to {}: {why}", file.display());
    }
}

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        use bevy::input::InputSystems;
        use bevy_egui::{EguiInputSet, EguiPreUpdateSet, EguiPrimaryContextPass};
        // (A scripted run plays with the game's own, and saves nothing.)
        let scripted = cfg!(test) || std::env::var_os("MAZE_SCREENSHOT").is_some();
        let controls = Controls::home().filter(|_| !scripted).map_or_else(Controls::default, Controls::kept_in);
        app.insert_resource(controls)
            .init_resource::<Devices>()
            .init_resource::<touch::Touching>()
            .add_systems(PreUpdate, (gather, listen, touch::fingers, call).chain().after(InputSystems).before(EguiPreUpdateSet::ProcessInput))
            .add_systems(PreUpdate, touch::point.in_set(EguiInputSet::ReadBevyMessages))
            .add_systems(Update, keep)
            .add_systems(EguiPrimaryContextPass, touch::draw.after(crate::ui::ui));
    }
}
