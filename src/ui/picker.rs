//! The spawn tool's menu in the looks of its own ([`Look`]; the grid is the
//! spawn menu's window), and what's said at the foot of the screen while the
//! tool's in hand.
//!
//! The wheel: the pages in a ring round where the pointer was as it opened,
//! each with a picture of something on it; the things on the page the
//! pointer's on (or went out through) in a ring round that, set out to
//! either side of the page; in the middle, what's picked, or what the
//! pointer's on. The pointer on a thing as the button that opened the wheel
//! is let go (having been held), or a click on it, picks it and shuts the
//! wheel; let go on nothing, or a click in the middle, just shuts it.
//!
//! The list: a box to type a name into (anything on any page with that in
//! its name; up and down go through what's found, Enter takes it), the pages
//! down the side, and the things on the page the pointer's on in a list,
//! each with its picture and what it is.
//!
//! Beside either, once the button's let go: the foot of the spawn menu
//! (what's picked and its options), and the looks to switch between.

use super::*;

/// The wheel, from its middle out (px): where the pages' ring begins and
/// ends, how far out the things' middles are, how big each is (and its
/// picture), and where the wheel ends; below it, room for what the
/// pointer's on to be said.
pub(super) const HUB: f32 = 62.0;
const RING: f32 = 166.0;
pub(super) const OUT: f32 = 232.0;
const SLOT: f32 = 62.0;
const FACE: f32 = 38.0;
const EDGE: f32 = OUT + SLOT * 0.5 + 10.0;
const CAPTION: f32 = 56.0;
/// The list: how wide and how high its things' part is, how wide its pages',
/// and how high each thing's row.
const LIST: egui::Vec2 = egui::vec2(380.0, 396.0);
const PAGES: f32 = 96.0;
const LINE: f32 = 30.0;

/// The spawn tool's menu, as a wheel or a list. Picked from, or shut, the
/// mouse goes back to aiming.
pub(super) fn show(ctx: &egui::Context, s: &mut SpawnSettings, game: &mut GameState, pictures: &Pictures) {
    let screen = ctx.content_rect();
    let pointer = ctx.pointer_latest_pos();
    // (Just opened: round where the pointer is, if that's known; else in
    // the middle of the screen.)
    if std::mem::take(&mut s.picker.fresh) {
        s.picker.from = pointer.map(|p| Vec2::new(p.x, p.y));
        s.picker.at = s.picker.from;
    }
    // (Where the pointer was as it opened isn't on anything it's over,
    // until it's moved.)
    let still = pointer.zip(s.picker.from).is_some_and(|(p, from)| (p - egui::pos2(from.x, from.y)).length() < 4.0);
    let pointer = pointer.filter(|_| !still);
    let take = s.picker.take.take();
    let room = room(screen);
    let at = s.picker.at.map_or(screen.center(), |at| egui::pos2(at.x, at.y));
    let done = match s.picker.look {
        Look::List => list(ctx, s, pictures, (room, at), take),
        _ => wheel(ctx, s, pictures, (room, at), pointer, take),
    };
    // (Not while the button that opened it is still held: a thing picked
    // by a flick of the mouse has nothing else come and go beside it.)
    if !s.picker.held {
        let frame = egui::Frame::window(&ctx.global_style()).total_margin().sum().x;
        egui::Window::new("Spawn tool")
            .id(egui::Id::new("spawn_side"))
            .anchor(egui::Align2::RIGHT_CENTER, [-16.0, 0.0])
            .title_bar(false)
            .resizable(false)
            .max_width(SPAWN_WIDTH + frame)
            .show(ctx, |ui| {
                ui.set_width(SPAWN_WIDTH);
                looks(ui, s);
                let hint = match s.picker.look {
                    Look::List => "Click one to pick it and shut the menu (or type a name: up and down go through what's found, Enter takes it). {alt} then puts it where the crosshair points (hold it to keep on), or uses the tool.",
                    _ => "Click one to pick it and shut the menu; or hold the button that opens it, move out over one and let go. {alt} then puts it where the crosshair points (hold it to keep on), or uses the tool.",
                };
                spawn_foot(ui, s, game, hint);
            });
    }
    if let Some(picked) = done {
        if let Some(kind) = picked {
            s.pick(kind);
        }
        (game.spawn_menu, game.spawn_aside) = (false, false);
    }
}

/// The page whose part of the wheel's ring `angle` (radians, clockwise
/// from the right) is in: the first at the top, the rest clockwise.
fn page_at(angle: f32) -> SpawnPage {
    let n = SpawnPage::ALL.len();
    let turn = (angle + std::f32::consts::FRAC_PI_2) / std::f32::consts::TAU;
    SpawnPage::ALL[((turn * n as f32).round() as i64).rem_euclid(n as i64) as usize]
}

/// Where the middle of `page`'s part of the ring is (radians).
pub(super) fn angle_of(page: SpawnPage) -> f32 {
    let k = SpawnPage::ALL.iter().position(|p| *p == page).unwrap_or(0);
    std::f32::consts::TAU * k as f32 / SpawnPage::ALL.len() as f32 - std::f32::consts::FRAC_PI_2
}

/// How the `n` things of the page at `middle` are set out round the wheel:
/// the first one's angle and how far apart they are (side by side, to
/// either side of the page; closer, if they'd not fit all the way round).
pub(super) fn spread(middle: f32, n: usize) -> (f32, f32) {
    let step = ((SLOT + 5.0) / OUT).min(std::f32::consts::TAU / n.max(1) as f32);
    (middle - step * (n.max(1) - 1) as f32 * 0.5, step)
}

/// Which of the wheel's things a pointer `by` from its middle is on, if any
/// (however far out: a flick of the mouse needn't stop on it).
fn thing_at(by: egui::Vec2, page: SpawnPage) -> Option<Spawnable> {
    if by.length() < RING {
        return None;
    }
    let items = page.items();
    let (first, step) = spread(angle_of(page), items.len());
    let along = (by.angle() - (first - step * 0.5)).rem_euclid(std::f32::consts::TAU);
    items.get((along / step) as usize).copied()
}

/// Where the wheel's middle goes in `room`: at `at`, or as near as the
/// whole of it (and what's said under it) fits.
pub(super) fn middle(room: egui::Rect, at: egui::Pos2) -> egui::Pos2 {
    let fits = |lo: f32, hi: f32, v: f32| if hi > lo { v.clamp(lo, hi) } else { (lo + hi) * 0.5 };
    egui::pos2(fits(room.left() + EDGE, room.right() - EDGE, at.x), fits(room.top() + EDGE, room.bottom() - EDGE - CAPTION, at.y))
}

/// The part of `screen` the wheel or the list has: clear of the options
/// beside it, where there's room for both.
pub(super) fn room(screen: egui::Rect) -> egui::Rect {
    let beside = SPAWN_WIDTH + 48.0;
    if screen.width() > beside + 2.0 * EDGE { egui::Rect::from_min_max(screen.min, egui::pos2(screen.max.x - beside, screen.max.y)) } else { screen }
}

/// A part of a ring round `c`, from `r.0` out to `r.1` and from angle `a.0`
/// round to `a.1`, filled.
fn sector(painter: &egui::Painter, c: egui::Pos2, r: (f32, f32), a: (f32, f32), fill: egui::Color32) {
    let n = (((a.1 - a.0) / 0.06).ceil() as usize).max(1);
    let mut mesh = egui::Mesh::default();
    let (mut inner, mut outer) = (Vec::new(), Vec::new());
    for k in 0..=n {
        let angle = a.0 + (a.1 - a.0) * k as f32 / n as f32;
        let out = egui::vec2(angle.cos(), angle.sin());
        mesh.colored_vertex(c + out * r.0, fill);
        mesh.colored_vertex(c + out * r.1, fill);
        inner.push(c + out * r.0);
        outer.push(c + out * r.1);
    }
    for k in 0..n as u32 {
        mesh.add_triangle(2 * k, 2 * k + 1, 2 * k + 3);
        mesh.add_triangle(2 * k, 2 * k + 3, 2 * k + 2);
    }
    painter.add(egui::Shape::mesh(mesh));
    // (Its edge drawn over, smooth.)
    outer.extend(inner.into_iter().rev());
    painter.add(egui::Shape::closed_line(outer, egui::Stroke::new(1.0, fill)));
}

/// `text` in `font`, cut short (with a mark that it is) if it's wider than
/// `room`.
fn fitted(painter: &egui::Painter, text: &str, font: egui::FontId, colour: egui::Color32, room: f32) -> std::sync::Arc<egui::Galley> {
    let whole = painter.layout_no_wrap(text.to_string(), font.clone(), colour);
    if whole.size().x <= room {
        return whole;
    }
    let mut kept: String = text.to_string();
    while kept.pop().is_some() {
        let cut = painter.layout_no_wrap(format!("{}…", kept.trim_end()), font.clone(), colour);
        if cut.size().x <= room {
            return cut;
        }
    }
    whole
}

/// The wheel in `room`, as near to `at` as it fits. Some: it's to be shut,
/// with what was picked (if anything was).
fn wheel(
    ctx: &egui::Context,
    s: &mut SpawnSettings,
    pictures: &Pictures,
    (room, at): (egui::Rect, egui::Pos2),
    pointer: Option<egui::Pos2>,
    take: Option<bool>,
) -> Option<Option<Spawnable>> {
    let c = middle(room, at);
    let by = pointer.map(|p| p - c);
    // The page the pointer's on is the one whose things show (and stays so
    // as it goes on out to them).
    if let Some(by) = by.filter(|by| (HUB..RING).contains(&by.length())) {
        (s.page, s.filter) = (page_at(by.angle()), String::new());
    }
    let page = s.page;
    let over = by.and_then(|by| thing_at(by, page));
    let style = ctx.global_style();
    let (dark, lit, accent) = (egui::Color32::from_rgba_unmultiplied(24, 26, 32, 235), egui::Color32::from_rgb(66, 72, 86), style.visuals.selection.bg_fill);
    let (white, faint, gold) = (egui::Color32::from_gray(235), egui::Color32::from_gray(160), egui::Color32::from_rgb(255, 215, 119));
    let small = egui::TextStyle::Small.resolve(&style);
    let mut clicked = false;
    egui::Area::new(egui::Id::new("spawn_wheel")).order(egui::Order::Middle).fixed_pos(c - egui::vec2(EDGE, EDGE)).constrain(false).show(ctx, |ui| {
        let (_, response) = ui.allocate_exact_size(egui::vec2(2.0 * EDGE, 2.0 * EDGE + CAPTION), egui::Sense::click());
        clicked = response.clicked();
        let painter = ui.painter();
        painter.circle_filled(c, EDGE, egui::Color32::from_black_alpha(120));
        // The pages: a picture of the first thing on each, over its name.
        let half = std::f32::consts::PI / SpawnPage::ALL.len() as f32;
        for each in SpawnPage::ALL {
            let (middle, on) = (angle_of(each), each == page);
            sector(painter, c, (HUB + 2.0, RING - 2.0), (middle - half + 0.012, middle + half - 0.012), if on { accent } else { dark });
            let out = egui::vec2(middle.cos(), middle.sin());
            let first = each.items().first().and_then(|k| pictures.0.get(&crate::thumbs::picture(*k, s.side)));
            if let Some((texture, uv)) = first {
                let tint = if on { egui::Color32::WHITE } else { egui::Color32::from_gray(190) };
                painter.image(*texture, egui::Rect::from_center_size(c + out * (RING - 34.0), egui::vec2(30.0, 30.0)), *uv, tint);
            }
            let name = fitted(painter, each.name(), small.clone(), if on { white } else { faint }, 2.0 * half * (HUB + 30.0) + 8.0);
            painter.galley(c + out * (HUB + 30.0) - name.size() * 0.5, name, white);
        }
        // The things on the page.
        let items = page.items();
        let (first, step) = spread(angle_of(page), items.len());
        for (k, kind) in items.iter().enumerate() {
            let angle = first + step * k as f32;
            let (on, picked) = (over == Some(*kind), s.chosen == *kind);
            let rect = egui::Rect::from_center_size(c + egui::vec2(angle.cos(), angle.sin()) * OUT, egui::Vec2::splat(if on { SLOT + 8.0 } else { SLOT }));
            painter.rect(rect, 6.0, if on { lit } else { dark }, egui::Stroke::new(if on || picked { 2.0 } else { 1.0 }, if on { white } else if picked { gold } else { lit }), egui::StrokeKind::Inside);
            if let Some((texture, uv)) = pictures.0.get(&crate::thumbs::picture(*kind, s.side)) {
                painter.image(*texture, egui::Rect::from_center_size(egui::pos2(rect.center().x, rect.top() + 4.0 + FACE * 0.5), egui::vec2(FACE, FACE)), *uv, egui::Color32::WHITE);
            }
            let name = fitted(painter, kind.name(), small.clone(), if on { white } else { faint }, rect.width() - 6.0);
            painter.galley(egui::pos2(rect.center().x - name.size().x * 0.5, rect.bottom() - 3.0 - name.size().y), name, white);
        }
        // In the middle: what the pointer's on, else what's picked.
        let shown = over.unwrap_or(s.chosen);
        painter.circle(c, HUB - 2.0, dark, egui::Stroke::new(1.0, lit));
        if let Some((texture, uv)) = pictures.0.get(&crate::thumbs::picture(shown, s.side)) {
            painter.image(*texture, egui::Rect::from_center_size(c - egui::vec2(0.0, 10.0), egui::vec2(48.0, 48.0)), *uv, egui::Color32::WHITE);
        }
        let name = fitted(painter, shown.name(), small.clone(), if over.is_some() { white } else { gold }, 2.0 * HUB - 22.0);
        painter.galley(egui::pos2(c.x - name.size().x * 0.5, c.y + 20.0), name, white);
        // Under it: what that is.
        let said = match over {
            Some(kind) => format!("{}: {}", kind.name(), told(kind.about(), true)),
            None => "Move out over one and let go, or click it. A click in the middle shuts the wheel.".to_string(),
        };
        let said = painter.layout(said, small.clone(), white, 2.0 * EDGE - 40.0);
        let place = egui::Rect::from_center_size(egui::pos2(c.x, c.y + EDGE + CAPTION * 0.5), said.size() + egui::vec2(16.0, 10.0));
        painter.rect_filled(place, 6.0, egui::Color32::from_black_alpha(190));
        painter.galley(place.center() - said.size() * 0.5, said, white);
    });
    match (clicked, take) {
        (true, _) if over.is_some() => Some(over),
        (true, _) if by.is_some_and(|by| by.length() < HUB) => Some(None),
        (_, Some(_)) => Some(over),
        _ => None,
    }
}

/// The list in `room`, its box under where the pointer was (`at`), as near
/// as it fits. Some: it's to be shut, with what was picked (if anything
/// was).
fn list(ctx: &egui::Context, s: &mut SpawnSettings, pictures: &Pictures, (room, at): (egui::Rect, egui::Pos2), take: Option<bool>) -> Option<Option<Spawnable>> {
    let size = egui::vec2(PAGES + LIST.x + 40.0, LIST.y + 60.0);
    let fits = |lo: f32, hi: f32, v: f32| if hi > lo { v.clamp(lo, hi) } else { lo };
    let corner = egui::pos2(fits(room.left() + 8.0, room.right() - size.x - 8.0, at.x - PAGES - 60.0), fits(room.top() + 8.0, room.bottom() - size.y - 8.0, at.y - 18.0));
    let style = ctx.global_style();
    let (white, faint, gold) = (egui::Color32::from_gray(235), egui::Color32::from_gray(150), egui::Color32::from_rgb(255, 215, 119));
    let small = egui::TextStyle::Small.resolve(&style);
    let body = egui::TextStyle::Body.resolve(&style);
    // (Which of those found the arrow keys have got to.)
    let marked = egui::Id::new("spawn_list_marked");
    let mut mark = ctx.data(|d| d.get_temp::<usize>(marked)).unwrap_or(0);
    let (mut done, mut over) = (None, None);
    egui::Window::new("Spawn list").id(egui::Id::new("spawn_list")).title_bar(false).resizable(false).fixed_pos(corner).show(ctx, |ui| {
        ui.set_width(size.x - 16.0);
        let find = ui.add(egui::TextEdit::singleline(&mut s.filter).hint_text("Type a name to find it on any page").desired_width(f32::INFINITY));
        if std::mem::take(&mut s.picker.focus) {
            find.request_focus();
        }
        let typed = !s.filter.trim().is_empty();
        let mut moved = find.changed();
        if find.changed() {
            mark = 0;
        }
        let shown = s.shown();
        for (key, by) in [(egui::Key::ArrowDown, 1), (egui::Key::ArrowUp, -1)] {
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key)) {
                mark = (mark as i64 + by).clamp(0, shown.len().max(1) as i64 - 1) as usize;
                moved = true;
            }
        }
        if find.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            done = Some(shown.get(mark).copied());
        }
        ui.add_space(2.0);
        ui.horizontal_top(|ui| {
            // The pages: the pointer on one (not just crossing it on its
            // way to the things) turns to it.
            ui.vertical(|ui| {
                ui.set_width(PAGES);
                let crossing = ui.input(|i| i.pointer.velocity()).x.abs() > 250.0;
                for page in SpawnPage::ALL {
                    let on = !typed && s.page == page;
                    let label = ui.add_sized([PAGES, 26.0], egui::Button::new(page.name()).selected(on).frame_when_inactive(false));
                    ui.painter().text(label.rect.right_center() - egui::vec2(7.0, 1.0), egui::Align2::RIGHT_CENTER, "›", body.clone(), if on { white } else { faint });
                    if (label.clicked() || label.hovered() && !crossing && !typed) && s.page != page {
                        (s.page, s.filter, mark, moved) = (page, String::new(), 0, true);
                    } else if label.clicked() {
                        (s.filter, mark) = (String::new(), 0);
                    }
                }
            });
            ui.separator();
            let shown = s.shown();
            egui::ScrollArea::vertical().max_height(LIST.y).min_scrolled_height(LIST.y).auto_shrink(false).show(ui, |ui| {
              ui.vertical(|ui| {
                ui.set_width(LIST.x);
                ui.spacing_mut().item_spacing.y = 2.0;
                for (k, kind) in shown.iter().enumerate() {
                    let (rect, row) = ui.allocate_exact_size(egui::vec2(LIST.x, LINE), egui::Sense::click());
                    row.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, s.chosen == *kind, kind.name()));
                    let (on, picked) = (row.hovered() || (typed && k == mark), s.chosen == *kind);
                    if row.hovered() {
                        over = Some(*kind);
                    }
                    if row.clicked() {
                        done = Some(Some(*kind));
                    }
                    if moved && k == mark {
                        ui.scroll_to_rect(rect, None);
                    }
                    if !ui.is_rect_visible(rect) {
                        continue;
                    }
                    let painter = ui.painter();
                    if on {
                        painter.rect_filled(rect, 4.0, style.visuals.widgets.hovered.weak_bg_fill);
                    }
                    if let Some((texture, uv)) = pictures.0.get(&crate::thumbs::picture(*kind, s.side)) {
                        painter.image(*texture, egui::Rect::from_center_size(egui::pos2(rect.left() + 4.0 + LINE * 0.5, rect.center().y), egui::Vec2::splat(LINE - 4.0)), *uv, egui::Color32::WHITE);
                    }
                    let name = painter.layout_no_wrap(kind.name().to_string(), body.clone(), if picked { gold } else { white });
                    let left = rect.left() + LINE + 12.0;
                    let about = fitted(painter, &told(kind.about(), true), small.clone(), faint, (rect.right() - left - name.size().x - 14.0).max(0.0));
                    painter.galley(egui::pos2(left + name.size().x + 10.0, rect.center().y - about.size().y * 0.5 + 1.0), about, faint);
                    painter.galley(egui::pos2(left, rect.center().y - name.size().y * 0.5), name, white);
                }
                if shown.is_empty() {
                    ui.label(egui::RichText::new("Nothing by that name").weak());
                }
              });
            });
        });
    });
    ctx.data_mut(|d| d.insert_temp(marked, mark));
    // (The button that opened it let go on a thing, as on a menu's line;
    // pressed again, it shuts it.)
    done.or(take.map(|_| over))
}

/// The spawn tool in hand: what it's set to (a creature as it looks on the
/// side picked, and how many at a time), and its buttons, at the foot of
/// the screen.
pub(super) fn in_hand(ctx: &egui::Context, s: &SpawnSettings, pictures: &Pictures, named: &Named) {
    let kind = s.chosen;
    let (fire, alt, undo) = (named.key(Action::Fire), named.key(Action::Alt), named.key(Action::Undo));
    let does = if kind.own_clicks() || kind.drags() && s.drag {
        format!("hold {fire}")
    } else if kind.tool() || kind.single() {
        fire
    } else {
        format!("{fire} (hold for more)")
    };
    let what = match kind {
        Spawnable::Creature(species) if species.fights() => format!("{} · {}", kind.name(), s.side.name()),
        _ => kind.name().to_string(),
    };
    let what = if s.count > 1 && !kind.tool() && !kind.single() { format!("{what} ×{}", s.count) } else { what };
    egui::Area::new(egui::Id::new("spawn_tool")).anchor(egui::Align2::CENTER_BOTTOM, [0.0, -14.0]).interactable(false).order(egui::Order::Background).show(ctx, |ui| {
        panel_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(40.0, 40.0), egui::Sense::hover());
                if let Some((texture, uv)) = pictures.0.get(&crate::thumbs::picture(kind, s.side)) {
                    ui.painter().image(*texture, rect, *uv, egui::Color32::WHITE);
                }
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(egui::RichText::new(what).strong().color(egui::Color32::from_rgb(255, 215, 119))).extend());
                    let keys = format!("{does} · {alt} menu · {undo} undo");
                    ui.add(egui::Label::new(egui::RichText::new(keys).small().color(egui::Color32::from_gray(200))).extend());
                });
            });
        });
    });
}
