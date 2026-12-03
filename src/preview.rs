//! A map of the world the menu would generate, drawn from above beside it
//! while its settings change: the world is built (on a thread of its own, a
//! moment after the last change) just as "Generate" would build it, then
//! drawn as a relief of what faces up (so a maze's ceiling doesn't hide
//! it), lighter the higher, shaded by the slope, water blue; a 3D maze as
//! its passages from above, coloured by level. The start is marked green,
//! the goal gold.

use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use bevy_egui::egui;

use crate::build;
use crate::geometry::{self, Dim};
use crate::maze::Maze;
use crate::procedural;
use crate::{Category, GameState, MazeSettings, MenuTab};

/// The picture's size (pixels).
const SIZE: usize = 240;
/// How long the settings must stay as they are before the map is redrawn (s).
const SETTLE: f32 = 0.35;

/// A finished map: the picture, and a line about it.
pub struct Picture {
    pub image: egui::ColorImage,
    pub caption: String,
}

/// Where a thread leaves the map it drew: for which request, and the map
/// (or why there's none).
type Slot = Arc<Mutex<Option<(u64, Result<Picture, String>)>>>;

/// The map being drawn, or drawn, and its settings.
#[derive(Resource, Default)]
pub struct MapPreview {
    /// What it's (being) drawn for, and how long ago that last changed.
    settings: Option<MazeSettings>,
    since: f32,
    /// Where the thread drawing it leaves it.
    slot: Slot,
    asked: u64,
    pub busy: bool,
    /// A picture ready to be shown (taken by the menu), what's shown, and
    /// what it says.
    pub fresh: Option<egui::ColorImage>,
    pub texture: Option<egui::TextureHandle>,
    pub caption: String,
}

pub struct PreviewPlugin;

impl Plugin for PreviewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MapPreview>().add_systems(Update, redraw);
    }
}

/// While the menu's generation page is open: a new map once the settings
/// settle after a change; the finished one picked up.
fn redraw(time: Res<Time>, game: Res<GameState>, settings: Res<MazeSettings>, mut preview: ResMut<MapPreview>) {
    let done = preview.slot.lock().ok().and_then(|mut s| s.take());
    if let Some((asked, picture)) = done
        && asked == preview.asked
    {
        preview.busy = false;
        match picture {
            Ok(p) => {
                preview.fresh = Some(p.image);
                preview.caption = p.caption;
            }
            Err(e) => {
                preview.caption = e;
                preview.texture = None;
            }
        }
    }
    if !game.menu_open || game.menu_tab != MenuTab::World {
        return;
    }
    if preview.settings.as_ref() != Some(&*settings) {
        preview.settings = Some(settings.clone());
        preview.since = 0.0;
        preview.asked += 1;
        preview.busy = true;
        return;
    }
    preview.since += time.delta_secs();
    if preview.busy && preview.since >= SETTLE && preview.since - time.delta_secs() < SETTLE {
        let (slot, asked, settings) = (preview.slot.clone(), preview.asked, settings.clone());
        procedural::threads::spawn(move || {
            let picture = draw(&settings);
            if let Ok(mut s) = slot.lock() {
                *s = Some((asked, picture));
            }
        });
    }
}

/// The map of the world `settings` would make.
pub fn draw(settings: &MazeSettings) -> Result<Picture, String> {
    match settings.category {
        Category::Maze => {
            let geo = geometry::generate(&settings.gen_params());
            if geo.cells.len() < 2 {
                return Err("Too small for a maze".to_string());
            }
            let maze = Maze::generate(geo, settings.algorithm, settings.braid, settings.seed);
            let (start, goal) = (maze.geo.cells[maze.start as usize].center, maze.geo.cells[maze.goal as usize].center);
            let caption = format!("{} cells · solution {} cells", maze.geo.cells.len(), maze.solution.len().saturating_sub(1));
            let image = match maze.geo.dim {
                Dim::Two => relief(&build::build(&maze, &settings.build_params()).collision, None, start, goal),
                Dim::Three => passages(&maze, start, goal),
            };
            Ok(Picture { image, caption })
        }
        Category::Procedural | Category::Preset => {
            let w = match settings.category {
                Category::Preset => crate::load_preset(settings.preset)?,
                _ => procedural::generate(&settings.procedural, settings.seed)?,
            };
            let (start, goal) = (w.nav.nodes[w.start as usize], w.nav.nodes[w.goal as usize]);
            // (With the tops of what's built of props on it.)
            let mut tris = w.collision.clone();
            tris.extend(w.build.pieces.iter().flat_map(|p| {
                let e = p.extent();
                let c = |x: f32, z: f32| p.pos + Vec3::new(x * e.x, e.y, z * e.z);
                [[c(-1.0, -1.0), c(-1.0, 1.0), c(1.0, 1.0)], [c(-1.0, -1.0), c(1.0, 1.0), c(1.0, -1.0)]]
            }));
            let image = relief(&tris, w.water, start, goal);
            Ok(Picture { image, caption: format!("{} · route {:.0} m", w.summary, w.route) })
        }
    }
}

/// A canvas `SIZE` square, and how the world's ground plan fits in it.
struct Canvas {
    px: Vec<[u8; 4]>,
    lo: Vec2,
    scale: f32,
}

impl Canvas {
    /// Fitting the ground plan from `lo` to `hi` (x and z), with a margin.
    fn new(lo: Vec2, hi: Vec2) -> Canvas {
        let span = (hi - lo).max_element().max(1.0) * 1.06;
        let lo = (lo + hi) * 0.5 - Vec2::splat(span * 0.5);
        Canvas { px: vec![[22, 26, 34, 255]; SIZE * SIZE], lo, scale: SIZE as f32 / span }
    }

    /// Where a point in the world is in the picture (pixels, from its top
    /// left; -z up).
    fn at(&self, p: Vec3) -> Vec2 {
        (Vec2::new(p.x, p.z) - self.lo) * self.scale
    }

    fn set(&mut self, x: i32, y: i32, c: [u8; 3]) {
        if (0..SIZE as i32).contains(&x) && (0..SIZE as i32).contains(&y) {
            self.px[y as usize * SIZE + x as usize] = [c[0], c[1], c[2], 255];
        }
    }

    fn disc(&mut self, c: Vec2, r: f32, color: [u8; 3]) {
        let (x0, x1, y0, y1) = ((c.x - r).floor() as i32, (c.x + r).ceil() as i32, (c.y - r).floor() as i32, (c.y + r).ceil() as i32);
        for y in y0..=y1 {
            for x in x0..=x1 {
                if Vec2::new(x as f32 + 0.5, y as f32 + 0.5).distance(c) <= r {
                    self.set(x, y, color);
                }
            }
        }
    }

    fn line(&mut self, a: Vec2, b: Vec2, r: f32, color: [u8; 3]) {
        let n = (a.distance(b) / 0.5).ceil().max(1.0) as usize;
        for k in 0..=n {
            self.disc(a.lerp(b, k as f32 / n as f32), r, color);
        }
    }

    /// The start and the goal, ringed in black.
    fn ends(&mut self, start: Vec3, goal: Vec3) {
        for (p, color) in [(start, [80, 220, 100]), (goal, [255, 205, 70])] {
            let c = self.at(p);
            self.disc(c, 5.5, [10, 10, 12]);
            self.disc(c, 4.0, color);
        }
    }

    fn image(self) -> egui::ColorImage {
        let bytes: Vec<u8> = self.px.into_iter().flatten().collect();
        egui::ColorImage::from_rgba_unmultiplied([SIZE, SIZE], &bytes)
    }
}

/// From low (dark) to high (light), by `t` from 0 to 1.
fn ramp(t: f32) -> Vec3 {
    let stops = [Vec3::new(46.0, 62.0, 58.0), Vec3::new(104.0, 134.0, 82.0), Vec3::new(168.0, 150.0, 112.0), Vec3::new(232.0, 230.0, 222.0)];
    let t = t.clamp(0.0, 1.0) * (stops.len() - 1) as f32;
    let k = (t.floor() as usize).min(stops.len() - 2);
    stops[k].lerp(stops[k + 1], t - k as f32)
}

/// What faces up, seen from above: lighter the higher, shaded by the
/// slope, blue under the water.
fn relief(tris: &[[Vec3; 3]], water: Option<f32>, start: Vec3, goal: Vec3) -> egui::ColorImage {
    let up: Vec<&[Vec3; 3]> = tris.iter().filter(|t| (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero().y > 0.2).collect();
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for t in &up {
        for v in t.iter() {
            (lo, hi) = (lo.min(*v), hi.max(*v));
        }
    }
    if up.is_empty() {
        let mut c = Canvas::new(Vec2::ZERO, Vec2::ONE);
        c.ends(start, goal);
        return c.image();
    }
    let mut c = Canvas::new(Vec2::new(lo.x, lo.z), Vec2::new(hi.x, hi.z));
    let mut top = vec![(f32::NEG_INFINITY, Vec3::Y); SIZE * SIZE];
    for t in &up {
        let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
        let p = t.map(|v| c.at(v));
        let (x0, x1) = (p[0].x.min(p[1].x).min(p[2].x).floor() as i32, p[0].x.max(p[1].x).max(p[2].x).ceil() as i32);
        let (y0, y1) = (p[0].y.min(p[1].y).min(p[2].y).floor() as i32, p[0].y.max(p[1].y).max(p[2].y).ceil() as i32);
        let area = (p[1] - p[0]).perp_dot(p[2] - p[0]);
        let mut put = |x: i32, y: i32, h: f32| {
            if (0..SIZE as i32).contains(&x) && (0..SIZE as i32).contains(&y) {
                let k = y as usize * SIZE + x as usize;
                if h > top[k].0 {
                    top[k] = (h, n);
                }
            }
        };
        let mut any = false;
        if area.abs() > 1e-9 {
            for y in y0.max(0)..y1.min(SIZE as i32) {
                for x in x0.max(0)..x1.min(SIZE as i32) {
                    let q = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let (w0, w1) = ((p[1] - q).perp_dot(p[2] - q) / area, (p[2] - q).perp_dot(p[0] - q) / area);
                    let w2 = 1.0 - w0 - w1;
                    if w0 >= -1e-4 && w1 >= -1e-4 && w2 >= -1e-4 {
                        put(x, y, t[0].y * w0 + t[1].y * w1 + t[2].y * w2);
                        any = true;
                    }
                }
            }
        }
        if !any {
            // Smaller than a pixel: where its middle is.
            let m = (p[0] + p[1] + p[2]) / 3.0;
            put(m.x as i32, m.y as i32, (t[0].y + t[1].y + t[2].y) / 3.0);
        }
    }
    let light = Vec3::new(-0.5, 1.0, -0.6).normalize();
    let span = (hi.y - lo.y).max(0.5);
    for (k, (h, n)) in top.iter().enumerate() {
        if !h.is_finite() {
            continue;
        }
        let shade = 0.55 + 0.45 * n.dot(light).max(0.0);
        let mut col = ramp((h - lo.y) / span) * shade;
        if water.is_some_and(|w| *h < w) {
            let deep = ((water.unwrap_or(0.0) - h) / 6.0).clamp(0.0, 1.0);
            col = col.lerp(Vec3::new(40.0, 96.0, 150.0), 0.55 + 0.35 * deep);
        }
        c.px[k] = [col.x as u8, col.y as u8, col.z as u8, 255];
    }
    c.ends(start, goal);
    c.image()
}

/// A 3D maze from above: its open passages, coloured by how high they are.
fn passages(maze: &Maze, start: Vec3, goal: Vec3) -> egui::ColorImage {
    let cells = &maze.geo.cells;
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for cell in cells {
        (lo, hi) = (lo.min(cell.center), hi.max(cell.center));
    }
    let mut c = Canvas::new(Vec2::new(lo.x, lo.z), Vec2::new(hi.x, hi.z));
    let span = (hi.y - lo.y).max(0.5);
    let color = |y: f32| {
        let v = ramp(0.15 + 0.85 * (y - lo.y) / span);
        [v.x as u8, v.y as u8, v.z as u8]
    };
    // Lowest first, so the higher passages show over them.
    let mut links: Vec<(u32, u32)> = Vec::new();
    for (a, adj) in maze.adj.iter().enumerate() {
        for &(l, b) in adj {
            if maze.open[l as usize] && (a as u32) < b {
                links.push((a as u32, b));
            }
        }
    }
    let height = |(a, b): &(u32, u32)| (cells[*a as usize].center.y + cells[*b as usize].center.y) * 0.5;
    links.sort_by(|x, y| height(x).total_cmp(&height(y)));
    let r = (c.scale * maze.geo.cell_size * 0.12).clamp(0.8, 3.0);
    for link in &links {
        let (a, b) = (cells[link.0 as usize].center, cells[link.1 as usize].center);
        let (pa, pb) = (c.at(a), c.at(b));
        if pa.distance(pb) < 0.5 {
            // Straight up or down: a ring.
            c.disc(pa, r * 2.2, color(a.y.max(b.y)));
            c.disc(pa, r * 1.2, [22, 26, 34]);
        } else {
            c.line(pa, pb, r, color(height(link)));
        }
    }
    c.ends(start, goal);
    c.image()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_world_gets_a_map() {
        let mut settings = MazeSettings { seed: 3, ..default() };
        let check = |settings: &MazeSettings, what: &str| {
            let picture = draw(settings).unwrap_or_else(|e| panic!("{what}: {e}"));
            assert_eq!(picture.image.size, [SIZE, SIZE], "{what}");
            // Much of it drawn on (a course's thin road or a surf map's
            // ramps over a great stretch of sky, less), in a few colours besides the
            // background, the start and the goal.
            let colours: std::collections::HashSet<[u8; 4]> = picture.image.pixels.iter().map(|c| c.to_array()).collect();
            let drawn = picture.image.pixels.iter().filter(|c| c.to_array() != [22, 26, 34, 255]).count();
            let thin = settings.category == Category::Procedural && matches!(settings.procedural.kind, procedural::Kind::Course | procedural::Kind::Surf);
            // (And the tutorial's rooms in a row, 600 m of them.)
            let thin = thin || (settings.category == Category::Preset && settings.preset == procedural::Preset::Tutorial);
            let least = if thin { SIZE * SIZE / 100 } else { SIZE * SIZE / 10 };
            assert!(colours.len() >= 5 && drawn > least, "{what}: {} colours, {drawn} pixels drawn", colours.len());
        };
        check(&settings, "2D maze");
        settings.ceiling = true;
        check(&settings, "2D maze with a ceiling");
        settings.dim = Dim::Three;
        check(&settings, "3D maze");
        settings.category = Category::Procedural;
        for kind in procedural::Kind::ALL {
            settings.procedural.kind = kind;
            check(&settings, kind.name());
        }
        settings.category = Category::Preset;
        for preset in procedural::Preset::ALL {
            settings.preset = preset;
            check(&settings, preset.name());
        }
    }
}
