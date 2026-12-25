//! The menu's Controls page: what every action is on, to be changed. The
//! actions are listed by category, each with what's bound to it as buttons:
//! one clicked waits for what's to go in its place ([`Listening`]), `+`
//! for one more. They can be searched by name or by what they're on
//! (typed, or pressed: "Find by pressing"), and narrowed to the keyboard
//! and mouse's or the controller's, to those changed, or to those that
//! clash (two actions listened for at the same time on the same key).
//! Each action, each category and the lot can be put back as the game has
//! them; the last change can be undone.

use bevy_egui::egui;

use super::{Action, Bind, Bindings, Category, Controls, Device, Devices, Listening, Options, TouchMode};

/// Which bindings the page shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shown {
    #[default]
    All,
    Keys,
    Pad,
}

/// The page's own state.
#[derive(Default)]
pub struct Editor {
    /// What's typed in the search box.
    pub search: String,
    /// What was pressed to be looked up.
    pub find: Option<Bind>,
    pub shown: Shown,
    pub only_changed: bool,
    pub only_clashing: bool,
    /// The last change: the action, what went on it, and what it had
    /// before (to undo it).
    pub last: Option<(Action, Bind, Vec<Bind>)>,
    /// "Reset everything" was clicked once: the next click does it.
    sure: bool,
}

const GOLD: egui::Color32 = egui::Color32::from_rgb(255, 215, 119);
const RED: egui::Color32 = egui::Color32::from_rgb(255, 120, 100);

/// The names' column, and a binding's button at least (px).
const NAMES: f32 = 250.0;
const CHIP: f32 = 34.0;

fn fits(shown: Shown, bind: Bind) -> bool {
    match shown {
        Shown::All => true,
        Shown::Keys => !bind.pad(),
        Shown::Pad => bind.pad(),
    }
}

/// Whether `action` is one the search (and the rest) asks for.
fn wanted(e: &Editor, binds: &Bindings, action: Action) -> bool {
    let of = binds.of(action);
    if e.only_changed && !binds.changed(action) {
        return false;
    }
    if e.only_clashing && !of.iter().any(|b| !binds.clashes(action, *b).is_empty()) {
        return false;
    }
    if let Some(find) = e.find
        && !of.contains(&find)
    {
        return false;
    }
    // (Every word typed is somewhere in its name, its category or what
    // it's on.)
    let about = format!("{} {} {} {}", action.name(), action.short(), action.category().name(), of.iter().map(|b| b.label()).collect::<Vec<_>>().join(" ")).to_lowercase();
    e.search.to_lowercase().split_whitespace().all(|word| about.contains(word))
}

/// The page.
pub fn page(ui: &mut egui::Ui, c: &mut Controls, devices: &Devices) {
    let Controls { binds, options, listening, editor: e, dirty, .. } = c;
    ui.horizontal(|ui| {
        ui.label("Search");
        ui.add(egui::TextEdit::singleline(&mut e.search).hint_text("an action, or a key").desired_width(170.0));
        if !e.search.is_empty() && ui.small_button("✖").on_hover_text("Clear the search").clicked() {
            e.search.clear();
        }
        match e.find {
            Some(bind) => {
                if ui.add(egui::Button::new(egui::RichText::new(format!("on {} ✖", bind.label())).color(GOLD))).on_hover_text("Showing what's on it. Click to show everything again").clicked() {
                    e.find = None;
                }
            }
            None => {
                if ui.button("Find by pressing…").on_hover_text("Press a key or a button to see what's on it").clicked() {
                    *listening = Some(Listening { action: None, slot: None, waited: 0, over: false });
                }
            }
        }
    });
    ui.horizontal(|ui| {
        ui.label("Show");
        for (shown, name) in [(Shown::All, "Everything"), (Shown::Keys, "Keyboard and mouse"), (Shown::Pad, "Controller")] {
            ui.selectable_value(&mut e.shown, shown, name);
        }
        ui.separator();
        ui.checkbox(&mut e.only_changed, "Changed");
        ui.checkbox(&mut e.only_clashing, "Clashing");
    });
    ui.horizontal(|ui| {
        let clashing = binds.clashing();
        if clashing > 0 {
            ui.label(egui::RichText::new(format!("⚠ {clashing} actions share a key with another")).color(RED)).on_hover_text("Both happen when it's pressed. Tick \"Clashing\" to see them");
        }
        let changed = Action::all().filter(|a| binds.changed(*a)).count();
        if changed > 0 {
            ui.label(egui::RichText::new(format!("{changed} changed")).weak());
            let text = if e.sure { "Sure? Click again" } else { "Reset everything" };
            let asked = ui.button(text).on_hover_text("Every action back on what the game comes with");
            if asked.clicked() {
                if e.sure {
                    *binds = Bindings::default();
                    (*dirty, e.last) = (true, None);
                }
                e.sure = !e.sure;
            } else if e.sure && !asked.hovered() {
                e.sure = false;
            }
        } else {
            e.sure = false;
        }
        if let Some((action, bind, before)) = e.last.clone() {
            ui.separator();
            if ui.button("Undo").on_hover_text(format!("{} back off \"{}\"", bind.label(), action.name())).clicked() {
                binds.0.insert(action, before);
                (*dirty, e.last) = (true, None);
            }
            // (What it's now on as well: one click takes it off the other.)
            for other in binds.clashes(action, bind) {
                if ui.button(format!("Take {} off \"{}\"", bind.label(), other.short())).clicked() && binds.drop(other, bind) {
                    *dirty = true;
                }
            }
        }
    });
    ui.add_space(2.0);
    let narrowed = !e.search.trim().is_empty() || e.find.is_some() || e.only_changed || e.only_clashing;
    let mut none = true;
    for category in Category::ALL {
        let actions: Vec<Action> = Action::all().filter(|a| a.category() == category && wanted(e, binds, *a)).collect();
        if actions.is_empty() {
            continue;
        }
        none = false;
        let changed = actions.iter().filter(|a| binds.changed(**a)).count();
        let title = if changed > 0 { format!("{}  ({changed} changed)", category.name()) } else { category.name().to_string() };
        // (Narrowed down, what's found is shown, whatever was folded away.)
        let header = egui::CollapsingHeader::new(egui::RichText::new(title).strong()).id_salt(category.name()).default_open(true);
        let header = if narrowed { header.open(Some(true)) } else { header };
        header.show(ui, |ui| {
            for action in &actions {
                row(ui, binds, listening, e, dirty, *action);
            }
            if changed > 0 && ui.small_button(format!("Reset \"{}\"", category.name())).clicked() {
                for action in Action::all().filter(|a| a.category() == category) {
                    binds.reset(action);
                }
                (*dirty, e.last) = (true, None);
            }
        });
    }
    if none {
        ui.label(egui::RichText::new("Nothing like that.").weak());
    }
    ui.add_space(6.0);
    ui.label(egui::RichText::new("Click what an action's on to change it, + to put it on one thing more; right click takes one off.").small().weak());
    ui.add_space(6.0);
    feel(ui, options, dirty, devices);
    waiting(ui.ctx(), binds, listening, dirty, e);
}

/// One action: its name, what it's on, and its way back.
fn row(ui: &mut egui::Ui, binds: &mut Bindings, listening: &mut Option<Listening>, e: &mut Editor, dirty: &mut bool, action: Action) {
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(egui::vec2(NAMES, 20.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.set_width(NAMES);
            let name = egui::RichText::new(action.name());
            ui.add(egui::Label::new(if binds.changed(action) { name.color(GOLD) } else { name }).wrap());
        });
        ui.horizontal_wrapped(|ui| {
            let mut off = None;
            for (k, bind) in binds.of(action).to_vec().into_iter().enumerate() {
                if !fits(e.shown, bind) {
                    continue;
                }
                let clashes = binds.clashes(action, bind);
                let text = egui::RichText::new(bind.label()).monospace();
                let text = if clashes.is_empty() { text } else { text.color(RED) };
                let chip = ui.add(egui::Button::new(text).min_size(egui::vec2(CHIP, 0.0)));
                let chip = match clashes.is_empty() {
                    true => chip.on_hover_text("Click to change it · right click to take it off"),
                    false => chip.on_hover_text(format!("Also on: {}", clashes.iter().map(|a| a.name()).collect::<Vec<_>>().join("; "))),
                };
                if chip.clicked() {
                    *listening = Some(Listening { action: Some(action), slot: Some(k), waited: 0, over: false });
                }
                if chip.secondary_clicked() {
                    off = Some(k);
                }
            }
            if ui.small_button("+").on_hover_text("One thing more for this").clicked() {
                *listening = Some(Listening { action: Some(action), slot: None, waited: 0, over: false });
            }
            if binds.changed(action) {
                let was = action.defaults().iter().map(|b| b.label()).collect::<Vec<_>>().join(", ");
                if ui.small_button("⟲").on_hover_text(format!("Back as the game has it: {}", if was.is_empty() { "nothing" } else { &was })).clicked() {
                    binds.reset(action);
                    (*dirty, e.last) = (true, None);
                }
            }
            if let Some(k) = off
                && binds.take(action, k)
            {
                (*dirty, e.last) = (true, None);
            }
        });
    });
}

/// How the controller and the touchscreen feel.
fn feel(ui: &mut egui::Ui, o: &mut Options, dirty: &mut bool, devices: &Devices) {
    let was = *o;
    egui::CollapsingHeader::new(egui::RichText::new("Controller").strong()).default_open(true).show(ui, |ui| {
        let found = match devices.pads {
            0 => "None found: plug one in, or press a button on it.".to_string(),
            1 => "One found.".to_string(),
            n => format!("{n} found: they're played as one."),
        };
        ui.label(egui::RichText::new(found).weak());
        egui::Grid::new("pad feel").num_columns(2).show(ui, |ui| {
            ui.label("Turning speed");
            ui.add(egui::Slider::new(&mut o.pad_look, 0.1..=5.0).logarithmic(true));
            ui.end_row();
            ui.label("Sticks' dead zone");
            ui.add(egui::Slider::new(&mut o.deadzone, 0.0..=0.6));
            ui.end_row();
        });
        ui.label(egui::RichText::new("In the menus the left stick or the D-pad moves a pointer, A clicks, the right stick scrolls and B goes back.").small().weak());
    });
    egui::CollapsingHeader::new(egui::RichText::new("Touchscreen").strong()).default_open(true).show(ui, |ui| {
        egui::Grid::new("touch feel").num_columns(2).show(ui, |ui| {
            ui.label("Buttons on the screen");
            egui::ComboBox::from_id_salt("touch mode").selected_text(o.touch.name()).show_ui(ui, |ui| {
                for mode in TouchMode::ALL {
                    ui.selectable_value(&mut o.touch, mode, mode.name());
                }
            });
            ui.end_row();
            ui.label("Their size");
            ui.add(egui::Slider::new(&mut o.touch_size, 0.5..=2.0));
            ui.end_row();
            ui.label("How solid");
            ui.add(egui::Slider::new(&mut o.touch_opacity, 0.1..=1.0));
            ui.end_row();
            ui.label("Turning speed");
            ui.add(egui::Slider::new(&mut o.touch_look, 0.1..=5.0).logarithmic(true));
            ui.end_row();
        });
        ui.label(
            egui::RichText::new("A finger down on the left is a stick to walk with (out past its ring: sprinting); dragged anywhere else, it turns the view. \"more\" has the buttons not always shown.")
                .small()
                .weak(),
        );
    });
    ui.checkbox(&mut o.invert_y, "Look up and down the other way round");
    if *o != was {
        *dirty = true;
    }
}

/// While the page waits for something to be pressed: what for, over
/// everything, with the ways out of it.
fn waiting(ctx: &egui::Context, binds: &mut Bindings, listening: &mut Option<Listening>, dirty: &mut bool, e: &mut Editor) {
    let Some(mut l) = *listening else { return };
    let mut done = false;
    egui::Modal::new(egui::Id::new("listening")).show(ctx, |ui| {
        ui.set_width(380.0);
        match l.action {
            Some(action) => {
                ui.heading(action.name());
                let old = l.slot.and_then(|k| binds.of(action).get(k).copied());
                let what = match old {
                    Some(old) => format!("Press what's to take the place of {}:", old.label()),
                    None => "Press what it's to be on as well:".to_string(),
                };
                ui.label(what);
            }
            None => {
                ui.heading("Find by pressing");
                ui.label("Press what's to be looked up:");
            }
        }
        ui.label(egui::RichText::new("a key, a mouse button, the wheel, a controller's button or stick").color(GOLD));
        ui.add_space(8.0);
        let buttons = ui.horizontal(|ui| {
            if ui.button("Never mind (Esc)").clicked() {
                done = true;
            }
            if let (Some(action), Some(slot)) = (l.action, l.slot) {
                let last = action == Action::Menu && binds.of(action).len() == 1;
                if ui.add_enabled(!last, egui::Button::new("Take it off")).on_disabled_hover_text("The menu keeps one: it's the way back here").clicked() {
                    if binds.take(action, slot) {
                        (*dirty, e.last) = (true, None);
                    }
                    done = true;
                }
            }
        });
        // (A click on these is theirs, not the answer.)
        l.over = ui.rect_contains_pointer(buttons.response.rect.expand(6.0));
    });
    *listening = if done { None } else { Some(l) };
}

/// The help on the screen: a line for each category, each action with the
/// first thing it's on (on `device`), the slots as one.
pub fn help(c: &Controls, device: Device) -> String {
    let mut lines = Vec::new();
    for category in Category::ALL {
        // (Looking about is the mouse's, or the stick's; what works a
        // building tool's said with it in hand.)
        if category == Category::Looking || category == Category::Building || category == Category::Gravity || category == Category::Vehicles {
            continue;
        }
        let mut parts = Vec::new();
        for action in Action::all().filter(|a| a.category() == category) {
            match action {
                Action::Slot(0) => parts.push(format!("{}-{} weapons carried", c.key(Action::Slot(0), device), c.key(Action::Slot(super::SLOTS as u8 - 1), device))),
                Action::Slot(_) => {}
                Action::Forward => parts.push(format!("{} move", c.moving(device))),
                Action::Back | Action::Left | Action::Right => {}
                Action::Alt => parts.push(format!("{} the weapon's other use, else spawn (hold it) or use the tool", c.key(action, device))),
                Action::Use => parts.push(format!("{} pick up / put down, get in / out", c.key(action, device))),
                _ => parts.push(format!("{} {}", c.key(action, device), action.short())),
            }
        }
        lines.push(parts.join(" · "));
    }
    lines.join("\n")
}
