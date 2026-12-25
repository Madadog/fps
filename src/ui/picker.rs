//! The spawn tool's menu in the looks of its own ([`Look`]; the grid is the
//! spawn menu's window), and what's said at the foot of the screen while the
//! tool's in hand. Either is in the middle of the screen, where the
//! crosshair is (and the pointer's put, as it opens).
//!
//! The wheel: the pages in a ring, each with a picture of something on it;
//! the things on the page the pointer's on (or went out through) in a ring
//! round that, set out to either side of the page; in the middle, what's
//! picked, or what the pointer's on; above it, the last few picked, a
//! picture each. The pointer on a thing as the button that opened the wheel
//! is let go (having been held), or a click on it, picks it and shuts the
//! wheel; let go on nothing, or a click in the middle, just shuts it. Under
//! it, what's picked and its options ([`foot`]). On a screen without the
//! room for those under it, the wheel's smaller ([`scale`]).
//!
//! The list: a box to type a name into (anything on any page with that in
//! its name; up and down go through what's found, Enter takes it), the last
//! few picked, the pages down the side, and the things on the page the
//! pointer's on in a list, each with its picture and what it is; under
//! those, what's picked and its options.

use super::*;

/// The wheel, from its middle out (px, on a screen with room for it whole):
/// where the pages' ring begins and ends, how far out the things' middles
/// are, how big each is (and its picture), and where the wheel ends.
pub(super) const HUB: f32 = 62.0;
const RING: f32 = 166.0;
pub(super) const OUT: f32 = 232.0;
const SLOT: f32 = 62.0;
const FACE: f32 = 38.0;
pub(super) const EDGE: f32 = OUT + SLOT * 0.5 + 10.0;
/// How big each of the last few picked is, above the wheel, and how high
/// their row; in the list, how big.
pub(super) const LAST: f32 = 44.0;
pub(super) const ROW: f32 = LAST + 12.0;
const LAST_LISTED: f32 = 34.0;
/// How much of the screen under the wheel what's picked and its options
/// want.
const UNDER: f32 = 250.0;
/// The list: how wide and how high (at most) its things' part is, how wide
/// its pages', and how high each thing's row.
const LIST: egui::Vec2 = egui::vec2(SPAWN_WIDTH - PAGES - 24.0, 300.0);
const PAGES: f32 = 96.0;
const LINE: f32 = 30.0;
/// The window what's picked and its options are in, under the wheel (its
/// id).
pub(super) const OPTIONS: &str = "spawn tool options";

/// The spawn tool's menu, as a wheel or a list (`look`). Picked from, or
/// shut, the mouse goes back to aiming.
pub(super) fn show(ctx: &egui::Context, s: &mut SpawnSettings, game: &mut GameState, pictures: &Pictures, look: Look) {
    let screen = ctx.content_rect();
    let pointer = ctx.pointer_latest_pos();
    if std::mem::take(&mut s.picker.fresh) {
        s.picker.from = pointer.map(|p| Vec2::new(p.x, p.y));
    }
    // (Where the pointer was as it opened isn't on anything it's over,
    // until it's moved.)
    let still = pointer.zip(s.picker.from).is_some_and(|(p, from)| (p - egui::pos2(from.x, from.y)).length() < 4.0);
    let pointer = pointer.filter(|_| !still);
    let take = s.picker.take.take();
    let done = match look {
        Look::List => list(ctx, s, pictures, screen, pointer, take),
        _ => wheel(ctx, s, pictures, screen, pointer, take),
    };
    if let Some(picked) = done {
        if let Some(kind) = picked {
            s.pick(kind);
        }
        (game.spawn_menu, game.spawn_aside) = (false, false);
    }
}

/// How big the wheel is on `screen`, of its full size: smaller where what's
/// under it wouldn't have room otherwise (not below six tenths: on a
/// screen lower still, that's over the wheel's lower edge).
pub(super) fn scale(screen: egui::Rect) -> f32 {
    ((screen.height() * 0.5 - UNDER) / EDGE).clamp(0.6, 1.0)
}

/// Where the last few picked are above a wheel at `c`, `k` of full size:
/// the `i`th of `n`, side by side, in the middle.
pub(super) fn last_at(c: egui::Pos2, k: f32, i: usize, n: usize) -> egui::Rect {
    let step = LAST + 6.0;
    egui::Rect::from_center_size(egui::pos2(c.x + (i as f32 - (n as f32 - 1.0) * 0.5) * step, c.y - EDGE * k - ROW * 0.5), egui::Vec2::splat(LAST))
}

/// What's picked, under the wheel or the list: what it is (or what `over`,
/// the one the pointer's on, is), the Spawn button, how many, and only the
/// options that go with it (in no more than `room` of height: scrolled
/// through, should they not fit); why the last spawn didn't happen; and the
/// buttons that remove what's been spawned and take the last thing back.
fn foot(ui: &mut egui::Ui, s: &mut SpawnSettings, over: Option<Spawnable>, room: f32) {
    let chosen = s.chosen;
    let said = over.unwrap_or(chosen);
    // (Room for two lines, however many it takes: nothing under it moves
    // as the pointer goes from one to the next.)
    let lines = egui::vec2(ui.available_width(), 2.0 * ui.text_style_height(&egui::TextStyle::Small));
    ui.allocate_ui_with_layout(lines, egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.set_min_height(lines.y);
        ui.label(egui::RichText::new(format!("{}: {}", said.name(), told(said.about(), true))).small());
    });
    ui.separator();
    egui::ScrollArea::vertical().id_salt("spawn_tool_options").max_height(room.max(60.0)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        spawn_options(ui, s, chosen);
    });
    if let Some((note, _)) = &s.note {
        ui.colored_label(egui::Color32::from_rgb(255, 130, 110), note);
    }
    ui.separator();
    ui.horizontal(|ui| {
        let total: usize = s.counts.iter().sum();
        if ui.add_enabled(total > 0, egui::Button::new(egui::RichText::new(format!("Remove spawned ({total})")).small())).clicked() {
            s.clear = true;
        }
        if ui.add_enabled(!s.history.is_empty(), egui::Button::new(egui::RichText::new(worded("Undo ({undo})")).small())).clicked() {
            s.undo = true;
        }
        ui.label(egui::RichText::new(worded("{Alt} shuts the menu")).small().weak());
    });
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

/// The wheel in the middle of `screen`, the last few picked above it and
/// what's picked under it. Some: it's to be shut, with what was picked (if
/// anything was).
fn wheel(ctx: &egui::Context, s: &mut SpawnSettings, pictures: &Pictures, screen: egui::Rect, pointer: Option<egui::Pos2>, take: Option<bool>) -> Option<Option<Spawnable>> {
    let (c, k) = (screen.center(), scale(screen));
    // (Not on anything of the wheel's while it's on what's under it.)
    let options = egui::Id::new(OPTIONS);
    let under = ctx.memory(|m| m.area_rect(options));
    let pointer = pointer.filter(|p| !under.is_some_and(|under| under.contains(*p)));
    let by = pointer.map(|p| (p - c) / k);
    // The page the pointer's on is the one whose things show (and stays so
    // as it goes on out to them).
    if let Some(by) = by.filter(|by| (HUB..RING).contains(&by.length())) {
        (s.page, s.filter) = (page_at(by.angle()), String::new());
    }
    let page = s.page;
    let recent = s.recent.clone();
    let last = pointer.and_then(|p| (0..recent.len()).find(|i| last_at(c, k, *i, recent.len()).expand(3.0).contains(p)).map(|i| recent[i]));
    let over = last.or_else(|| by.and_then(|by| thing_at(by, page)));
    let style = ctx.global_style();
    let (dark, lit, accent) = (egui::Color32::from_rgba_unmultiplied(24, 26, 32, 235), egui::Color32::from_rgb(66, 72, 86), style.visuals.selection.bg_fill);
    let (white, faint, gold) = (egui::Color32::from_gray(235), egui::Color32::from_gray(160), egui::Color32::from_rgb(255, 215, 119));
    let small = egui::TextStyle::Small.resolve(&style);
    let edge = EDGE * k;
    let mut clicked = false;
    egui::Area::new(egui::Id::new("spawn_wheel")).order(egui::Order::Middle).fixed_pos(c - egui::vec2(edge, edge + ROW)).constrain(false).show(ctx, |ui| {
        let (_, response) = ui.allocate_exact_size(egui::vec2(2.0 * edge, 2.0 * edge + ROW), egui::Sense::click());
        clicked = response.clicked();
        let painter = ui.painter();
        painter.circle_filled(c, edge, egui::Color32::from_black_alpha(120));
        // The last few picked: a picture each.
        if !recent.is_empty() {
            let first = last_at(c, k, 0, recent.len());
            painter.text(first.left_center() - egui::vec2(8.0, 0.0), egui::Align2::RIGHT_CENTER, "Recent", small.clone(), faint);
        }
        for (i, kind) in recent.iter().enumerate() {
            let (on, picked) = (last == Some(*kind), s.chosen == *kind);
            let rect = last_at(c, k, i, recent.len()).expand(if on { 3.0 } else { 0.0 });
            painter.rect(rect, 6.0, if on { lit } else { dark }, egui::Stroke::new(if on || picked { 2.0 } else { 1.0 }, if on { white } else if picked { gold } else { lit }), egui::StrokeKind::Inside);
            if let Some((texture, uv)) = pictures.0.get(&crate::thumbs::picture(*kind, s.side)) {
                painter.image(*texture, rect.shrink(4.0), *uv, egui::Color32::WHITE);
            }
        }
        // The pages: a picture of the first thing on each, over its name.
        let half = std::f32::consts::PI / SpawnPage::ALL.len() as f32;
        for each in SpawnPage::ALL {
            let (middle, on) = (angle_of(each), each == page);
            sector(painter, c, ((HUB + 2.0) * k, (RING - 2.0) * k), (middle - half + 0.012, middle + half - 0.012), if on { accent } else { dark });
            let out = egui::vec2(middle.cos(), middle.sin());
            let first = each.items().first().and_then(|k| pictures.0.get(&crate::thumbs::picture(*k, s.side)));
            if let Some((texture, uv)) = first {
                let tint = if on { egui::Color32::WHITE } else { egui::Color32::from_gray(190) };
                painter.image(*texture, egui::Rect::from_center_size(c + out * (RING - 34.0) * k, egui::Vec2::splat(30.0 * k)), *uv, tint);
            }
            let name = fitted(painter, each.name(), small.clone(), if on { white } else { faint }, (2.0 * half * (HUB + 30.0) + 8.0) * k);
            painter.galley(c + out * (HUB + 30.0) * k - name.size() * 0.5, name, white);
        }
        // The things on the page.
        let items = page.items();
        let (first, step) = spread(angle_of(page), items.len());
        for (n, kind) in items.iter().enumerate() {
            let angle = first + step * n as f32;
            let (on, picked) = (last.is_none() && over == Some(*kind), s.chosen == *kind);
            let rect = egui::Rect::from_center_size(c + egui::vec2(angle.cos(), angle.sin()) * OUT * k, egui::Vec2::splat(if on { SLOT + 8.0 } else { SLOT } * k));
            painter.rect(rect, 6.0, if on { lit } else { dark }, egui::Stroke::new(if on || picked { 2.0 } else { 1.0 }, if on { white } else if picked { gold } else { lit }), egui::StrokeKind::Inside);
            if let Some((texture, uv)) = pictures.0.get(&crate::thumbs::picture(*kind, s.side)) {
                painter.image(*texture, egui::Rect::from_center_size(egui::pos2(rect.center().x, rect.top() + (4.0 + FACE * 0.5) * k), egui::Vec2::splat(FACE * k)), *uv, egui::Color32::WHITE);
            }
            let name = fitted(painter, kind.name(), small.clone(), if on { white } else { faint }, rect.width() - 6.0);
            painter.galley(egui::pos2(rect.center().x - name.size().x * 0.5, rect.bottom() - 3.0 * k - name.size().y), name, white);
        }
        // In the middle: what the pointer's on, else what's picked.
        let shown = over.unwrap_or(s.chosen);
        painter.circle(c, (HUB - 2.0) * k, dark, egui::Stroke::new(1.0, lit));
        if let Some((texture, uv)) = pictures.0.get(&crate::thumbs::picture(shown, s.side)) {
            painter.image(*texture, egui::Rect::from_center_size(c - egui::vec2(0.0, 10.0 * k), egui::Vec2::splat(48.0 * k)), *uv, egui::Color32::WHITE);
        }
        let name = fitted(painter, shown.name(), small.clone(), if over.is_some() { white } else { gold }, (2.0 * HUB - 22.0) * k);
        painter.galley(egui::pos2(c.x - name.size().x * 0.5, c.y + 20.0 * k), name, white);
    });
    // Under it (over its lower edge, on a screen too low for both): what's
    // picked and its options.
    let frame = egui::Frame::window(&style).total_margin().sum();
    let high = under.map_or(UNDER, |r| r.height());
    let top = (c.y + edge + 6.0).min(screen.bottom() - high - 6.0).max(screen.top());
    let room = screen.bottom() - 6.0 - top - frame.y - 96.0;
    egui::Window::new("Spawn tool")
        .id(options)
        .fixed_pos(egui::pos2(c.x - (SPAWN_WIDTH + frame.x) * 0.5, top))
        .title_bar(false)
        .resizable(false)
        .max_width(SPAWN_WIDTH + frame.x)
        .show(ctx, |ui| {
            ui.set_width(SPAWN_WIDTH);
            foot(ui, s, over, room);
        });
    ctx.move_to_top(egui::LayerId::new(egui::Order::Middle, options));
    match (clicked, take) {
        (true, _) if over.is_some() => Some(over),
        (true, _) if by.is_some_and(|by| by.length() < HUB) => Some(None),
        (_, Some(_)) => Some(over),
        _ => None,
    }
}

/// The list in the middle of `screen`. Some: it's to be shut, with what was
/// picked (if anything was).
fn list(ctx: &egui::Context, s: &mut SpawnSettings, pictures: &Pictures, screen: egui::Rect, pointer: Option<egui::Pos2>, take: Option<bool>) -> Option<Option<Spawnable>> {
    let style = ctx.global_style();
    let (white, faint, gold) = (egui::Color32::from_gray(235), egui::Color32::from_gray(150), egui::Color32::from_rgb(255, 215, 119));
    let small = egui::TextStyle::Small.resolve(&style);
    let body = egui::TextStyle::Body.resolve(&style);
    let frame = egui::Frame::window(&style).total_margin().sum();
    // (As many of its things at once as the screen has room for, over
    // what's picked and its options.)
    let high = (screen.height() - 2.0 * UNDER - 110.0).clamp(4.0 * (LINE + 2.0), LIST.y);
    // (About the middle of the screen; its top where it is whatever's
    // picked, however much there is to set of that: nothing in it moves.)
    let c = screen.center();
    let top = (c.y - (high + UNDER + 70.0) * 0.5).max(screen.top() + 6.0);
    // (Which of those found the arrow keys have got to.)
    let marked = egui::Id::new("spawn_list_marked");
    let mut mark = ctx.data(|d| d.get_temp::<usize>(marked)).unwrap_or(0);
    let (mut done, mut over) = (None, None);
    egui::Window::new("Spawn list")
        .id(egui::Id::new("spawn_list"))
        .title_bar(false)
        .resizable(false)
        .fixed_pos(egui::pos2(c.x - (SPAWN_WIDTH + frame.x) * 0.5, top))
        .max_width(SPAWN_WIDTH + frame.x)
        .show(ctx, |ui| {
        ui.set_width(SPAWN_WIDTH);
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
        // The last few picked: a picture each (always the row's height,
        // with none yet).
        ui.horizontal(|ui| {
            ui.set_min_height(LAST_LISTED);
            ui.spacing_mut().item_spacing.x = 5.0;
            ui.label(egui::RichText::new(if s.recent.is_empty() { "Recent: none yet" } else { "Recent" }).small().weak());
            for kind in s.recent.clone() {
                let (rect, one) = ui.allocate_exact_size(egui::Vec2::splat(LAST_LISTED), egui::Sense::click());
                one.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, s.chosen == kind, format!("Recent {}", kind.name())));
                let (on, picked) = (one.hovered(), s.chosen == kind);
                let edge = if on { white } else if picked { gold } else { style.visuals.widgets.inactive.bg_fill };
                ui.painter().rect(rect, 5.0, style.visuals.extreme_bg_color, egui::Stroke::new(if on || picked { 2.0 } else { 1.0 }, edge), egui::StrokeKind::Inside);
                if let Some((texture, uv)) = pictures.0.get(&crate::thumbs::picture(kind, s.side)) {
                    ui.painter().image(*texture, rect.shrink(3.0), *uv, egui::Color32::WHITE);
                }
                if on {
                    over = Some(kind);
                }
                if one.clicked() {
                    done = Some(Some(kind));
                }
                one.on_hover_text(kind.name());
            }
        });
        ui.add_space(2.0);
        ui.allocate_ui_with_layout(egui::vec2(SPAWN_WIDTH, high), egui::Layout::left_to_right(egui::Align::Min), |ui| {
            // The pages: the pointer on one (not just crossing it on its
            // way to the things) turns to it.
            ui.vertical(|ui| {
                ui.set_width(PAGES);
                ui.spacing_mut().item_spacing.y = 1.0;
                let each = ((high - 1.0 * (SpawnPage::ALL.len() - 1) as f32) / SpawnPage::ALL.len() as f32).clamp(15.0, 26.0);
                let crossing = ui.input(|i| i.pointer.velocity()).x.abs() > 250.0;
                for page in SpawnPage::ALL {
                    let on = !typed && s.page == page;
                    let label = ui.add_sized([PAGES, each], egui::Button::new(page.name()).selected(on).frame_when_inactive(false));
                    ui.painter().text(label.rect.right_center() - egui::vec2(7.0, 1.0), egui::Align2::RIGHT_CENTER, "›", body.clone(), if on { white } else { faint });
                    if (label.clicked() || label.hovered() && !crossing && !typed && pointer.is_some()) && s.page != page {
                        (s.page, s.filter, mark, moved) = (page, String::new(), 0, true);
                    } else if label.clicked() {
                        (s.filter, mark) = (String::new(), 0);
                    }
                }
            });
            ui.separator();
            let shown = s.shown();
            egui::ScrollArea::vertical().max_height(high).min_scrolled_height(high).auto_shrink(false).show(ui, |ui| {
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
        ui.separator();
        // (Where the pointer was as it opened isn't on anything.)
        let over = over.filter(|_| pointer.is_some());
        foot(ui, s, over, UNDER - 96.0);
    });
    ctx.data_mut(|d| d.insert_temp(marked, mark));
    // (The button that opened it let go on a thing, as on a menu's line;
    // pressed again, it shuts it.)
    done.or(take.map(|_| over.filter(|_| pointer.is_some())))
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
    // (A building tool: how big what it's to put up is, how high and how
    // far round; and what turns and raises it.)
    use crate::edit::hand;
    let state = if s.steered { hand::state(kind, s) } else { None };
    let what = if let Some(state) = state { format!("{what} · {state}") } else { what };
    let mut worked: Vec<String> = Vec::new();
    if s.steered {
        let (fast, turn, grid, copy) = (named.key(Action::Sprint), named.key(Action::BuildTurn), named.key(Action::BuildGrid), named.key(Action::BuildCopy));
        if let Some((plain, with)) = hand::wheel_does(kind, s) {
            let (up, down) = (named.key(Action::BuildHigher), named.key(Action::BuildLower));
            // (On the wheel, both ways: just that.)
            let on = if (up.as_str(), down.as_str()) == ("wheel up", "wheel down") { "wheel".to_string() } else { format!("{up} / {down}") };
            worked.push(format!("{on} {plain}"));
            worked.extend(with.map(|with| format!("{fast}: {with}")));
        }
        if hand::puts_up(kind, s) {
            worked.push(format!("{turn} turn"));
            worked.push(format!("{grid} magnet / grid"));
        } else if matches!(kind, Spawnable::Erase | Spawnable::Move | Spawnable::Paint | Spawnable::Mend) {
            worked.push(format!("{fast}: all that's joined"));
        }
        if matches!(crate::spawn::SpawnPage::of(kind), crate::spawn::SpawnPage::Building | crate::spawn::SpawnPage::Blueprints) {
            worked.push(format!("{copy} copy ({fast}: all)"));
        }
    }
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
                    if !worked.is_empty() {
                        ui.add(egui::Label::new(egui::RichText::new(worked.join(" · ")).small().color(egui::Color32::from_gray(200))).extend());
                    }
                });
            });
        });
    });
}
