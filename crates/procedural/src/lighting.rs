//! Light inside buildings. The interior builders hang lamps up, each in a
//! space (a room, a corridor, a stairwell: an upright box in a building's
//! frame), and the light they cast is baked into a lightmap as the world is
//! made ([`bake`]): every face in a lit space gets a patch of its own in one
//! atlas, [`Baked::texel`] a texel (gutters round each so they don't bleed
//! into each other; the smallest faces share one of their space's), and
//! every other face looks at one black texel. Per texel, the lamps of the
//! space it's in light it directly (cosine over distance squared, each
//! lamp's light going down, as a ceiling lamp's does; nothing's in the way
//! in a box; the hot spot by a lamp held down), and the light bounced about
//! the space adds one flat term (its lamps' output × ρ/(1−ρ) over its
//! surface). In a hall (a space with more than [`HALL`] lamps) a texel is
//! lit by the lamps near it, not by every one.
//!
//! The game shows the atlas through Bevy's lightmaps: added as indirect
//! light, so the sun, the ambient light and the flashlight act on these
//! faces as on any; a few real lights kept on the lamps nearest the camera
//! light what moves, and not these faces (they're baked already).

use bevy_math::{Vec2, Vec3};

use super::mesh::{Builder, MAT_COUNT, Mat};

/// A ceiling lamp: where it hangs (its light going down from there), its
/// colour, how strong (the light straight below it 1 m down, in the
/// lightmap's units: those of the ambient light), and the space it's in.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub at: Vec3,
    pub color: [f32; 3],
    pub power: f32,
    pub space: u32,
}

/// A space lit by its own lamps: a room, out to the middle of its walls.
/// Its outline across (convex) and from what height to what; and the way
/// its building's front runs (its floor's patch is laid along it).
#[derive(Clone, Debug)]
pub struct Space {
    pub outline: Vec<Vec2>,
    pub y: (f32, f32),
    pub d: Vec2,
}

impl Space {
    /// An upright box: from `lo` to `hi` across, `y.0` to `y.1` up.
    pub fn boxed(lo: Vec2, hi: Vec2, y: (f32, f32)) -> Space {
        Space { outline: vec![lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)], y, d: Vec2::X }
    }

    pub fn contains(&self, p: Vec3) -> bool {
        let (q, n) = (Vec2::new(p.x, p.z), self.outline.len());
        // (On one side of every edge, whichever way round it goes.)
        let (mut left, mut right) = (true, true);
        for k in 0..n {
            let (a, b) = (self.outline[k], self.outline[(k + 1) % n]);
            let side = (b - a).perp_dot(q - a);
            (left, right) = (left && side >= -1e-4, right && side <= 1e-4);
        }
        n >= 3 && (left || right) && (self.y.0..=self.y.1).contains(&p.y)
    }

    /// From where to where it reaches across.
    fn bounds(&self) -> (Vec2, Vec2) {
        self.outline.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(a, b), c| (a.min(*c), b.max(*c)))
    }

    /// Its middle, across.
    fn middle(&self) -> Vec2 {
        self.outline.iter().sum::<Vec2>() / self.outline.len().max(1) as f32
    }

    /// Its walls', floor's and ceiling's area.
    fn surface(&self) -> f32 {
        let n = self.outline.len();
        let round: f32 = (0..n).map(|k| self.outline[k].distance(self.outline[(k + 1) % n])).sum();
        let floor = (0..n).map(|k| self.outline[k].perp_dot(self.outline[(k + 1) % n])).sum::<f32>().abs() * 0.5;
        round * (self.y.1 - self.y.0) + 2.0 * floor
    }
}

/// The lamps and spaces put up so far, and every face drawn (by material:
/// its first vertex, how many, and whether it's part of a lamp's fitting,
/// too small to have a patch of its own), to be baked; whether what's being
/// drawn is a fitting.
#[derive(Default)]
pub struct Lights {
    pub lamps: Vec<Lamp>,
    pub spaces: Vec<Space>,
    pub polys: [Vec<(u32, u32, bool)>; MAT_COUNT],
    pub fitting: bool,
}

impl Lights {
    pub fn space(&mut self, s: Space) -> u32 {
        self.spaces.push(s);
        (self.spaces.len() - 1) as u32
    }

    pub fn lamp(&mut self, lamp: Lamp) {
        self.lamps.push(lamp);
    }
}

/// How much of the light falling on a face it gives back, about (for the
/// light bounced about a space).
const RHO: f32 = 0.45;
/// Nearer to a lamp than this (m), it's no brighter.
const NEAREST: f32 = 0.6;
/// How far out from a face to look for its space (m); a face (or the faces
/// of a plane in a space) this few texels or fewer either way shares its
/// space's texel rather than having a patch.
const OFF: f32 = 0.08;
const TINY: usize = 2;
/// Gutter round each patch (texels).
const GUTTER: usize = 1;
/// The most texels across the atlas, what it aims to fill (as a share),
/// and the smallest a texel is (m).
const MOST: usize = 4096;
const FILL: f32 = 0.85;
const FINEST: f32 = 0.5;
/// A space with more lamps than this is a hall: a face in it is lit by the
/// lamps within [`FAR`] times the space's height of it across (fading out
/// over the last quarter of that), not by every one. (Each one further off
/// adds next to nothing: between them all a few hundredths on a floor, up
/// to a fifth low on a wall, which they light at a slant; and all of them
/// at every texel of a great floor would take minutes.)
const HALL: usize = 128;
const FAR: f32 = 5.0;

/// The baked light: the atlas (`width` × `height`, row by row, each texel
/// linear RGB packed as a shared-exponent float: see [`rgb9e5`]) and how big
/// a texel is (m). The meshes' second UVs point into it.
pub struct Baked {
    pub width: u32,
    pub height: u32,
    pub texels: Vec<u32>,
    pub texel: f32,
    /// How many patches there are, and how long it took (ms).
    pub patches: usize,
    pub ms: f32,
}

/// Linear RGB (not negative) packed as RGB9E5: nine bits of each colour
/// and a shared five-bit exponent.
pub fn rgb9e5(c: [f32; 3]) -> u32 {
    const MAX: f32 = 65408.0;
    let [r, g, b] = c.map(|x| if x.is_finite() { x.clamp(0.0, MAX) } else { 0.0 });
    let most = r.max(g).max(b);
    if most < 1.0e-9 {
        return 0;
    }
    let mut exp = (most.log2().floor() as i32).max(-16) + 1 + 15;
    if (most / 2f32.powi(exp - 15 - 9) + 0.5).floor() >= 512.0 {
        exp += 1;
    }
    let scale = 2f32.powi(exp - 15 - 9);
    let m = |x: f32| ((x / scale + 0.5).floor() as u32).min(511);
    m(r) | m(g) << 9 | m(b) << 18 | (exp as u32) << 27
}

/// The colour [`rgb9e5`] packed.
#[cfg(test)]
pub fn from_rgb9e5(t: u32) -> [f32; 3] {
    let scale = 2f32.powi((t >> 27) as i32 - 15 - 9);
    [t & 511, (t >> 9) & 511, (t >> 18) & 511].map(|m| m as f32 * scale)
}

/// The spaces in each cell of a grid (6 m across, 3 m high), to find which
/// one a point's in quickly.
struct Index {
    min: Vec3,
    cell: Vec3,
    dims: (usize, usize, usize),
    cells: Vec<Vec<u32>>,
}

impl Index {
    fn new(spaces: &[Space]) -> Index {
        let bounds = |s: &Space| {
            let (a, b) = s.bounds();
            (Vec3::new(a.x, s.y.0, a.y), Vec3::new(b.x, s.y.1, b.y))
        };
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for s in spaces {
            let (a, b) = bounds(s);
            (lo, hi) = (lo.min(a), hi.max(b));
        }
        let cell = Vec3::new(6.0, 3.0, 6.0);
        let n = ((hi - lo) / cell).max(Vec3::ZERO);
        let dims = (n.x as usize + 1, n.y as usize + 1, n.z as usize + 1);
        let mut cells = vec![Vec::new(); dims.0 * dims.1 * dims.2];
        for (k, s) in spaces.iter().enumerate() {
            let (a, b) = bounds(s);
            let (a, b) = (((a - lo) / cell).max(Vec3::ZERO), ((b - lo) / cell).max(Vec3::ZERO));
            for z in a.z as usize..=(b.z as usize).min(dims.2 - 1) {
                for y in a.y as usize..=(b.y as usize).min(dims.1 - 1) {
                    for x in a.x as usize..=(b.x as usize).min(dims.0 - 1) {
                        cells[(z * dims.1 + y) * dims.0 + x].push(k as u32);
                    }
                }
            }
        }
        Index { min: lo, cell, dims, cells }
    }

    /// The space `p` is in, if any (the smallest, if more than one).
    fn find(&self, spaces: &[Space], p: Vec3) -> Option<u32> {
        let q = (p - self.min) / self.cell;
        if q.min_element() < 0.0 || q.x as usize >= self.dims.0 || q.y as usize >= self.dims.1 || q.z as usize >= self.dims.2 {
            return None;
        }
        let here = &self.cells[(q.z as usize * self.dims.1 + q.y as usize) * self.dims.0 + q.x as usize];
        here.iter().copied().filter(|k| spaces[*k as usize].contains(p)).min_by(|a, b| {
            let size = |k: u32| spaces[k as usize].surface();
            size(*a).total_cmp(&size(*b))
        })
    }
}

/// A quick hash for small keys of whole numbers (as a multiply-rotate
/// hash does it), where the standard one's guard against crafted keys
/// isn't needed.
#[derive(Default)]
struct Quick(u64);

impl std::hash::Hasher for Quick {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.write_u32(*b as u32);
        }
    }

    fn write_u32(&mut self, i: u32) {
        self.0 = (self.0.rotate_left(5) ^ i as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    fn write_i32(&mut self, i: i32) {
        self.write_u32(i as u32);
    }
}

/// A patch of the atlas, for the faces of one plane in one space (all
/// drawn in it as one): its frame (a corner, across and up it, which way it
/// faces), its size (m, then texels), its space and where it went in the
/// atlas.
struct Patch {
    origin: Vec3,
    across: Vec3,
    up: Vec3,
    normal: Vec3,
    extent: Vec2,
    size: (usize, usize),
    space: u32,
    at: (usize, usize),
}

/// The light at `p` on a face facing `n` in a space with the lamps `of`:
/// their light straight down to it, and what's bounced about.
fn light(lamps: &[Lamp], of: &[u32], bounce: [f32; 3], p: Vec3, n: Vec3) -> [f32; 3] {
    let mut sum = bounce;
    shine(&mut sum, lamps, of, p, n, f32::INFINITY);
    sum
}

/// The lamps `of` those in `lamps` lighting `p` on a face facing `n`
/// straight down to it, added to `sum`: those nearer than `far` across
/// (all, if that's no distance at all), less and less over the last
/// quarter of it.
fn shine(sum: &mut [f32; 3], lamps: &[Lamp], of: &[u32], p: Vec3, n: Vec3, far: f32) {
    for &k in of {
        let lamp = &lamps[k as usize];
        let to = lamp.at - p;
        let across = to.x * to.x + to.z * to.z;
        if across >= far * far {
            continue;
        }
        let d2 = to.length_squared().max(NEAREST * NEAREST);
        let dir = to.normalize_or_zero();
        // (Lit from in front, by light going down from the lamp.)
        let mut f = lamp.power * n.dot(dir).max(0.0) * dir.y.max(0.0) / d2;
        if far.is_finite() {
            let left = ((1.0 - across.sqrt() / far) * 4.0).clamp(0.0, 1.0);
            f *= left * left * (3.0 - 2.0 * left);
        }
        for c in 0..3 {
            sum[c] += f * lamp.color[c];
        }
    }
}

/// A hall's lamps in squares as wide as they light across ([`FAR`] times
/// its height), to find those near a point by.
struct Reach {
    min: Vec2,
    far: f32,
    dims: (usize, usize),
    cells: Vec<Vec<u32>>,
}

impl Reach {
    fn new(lamps: &[Lamp], of: &[u32], far: f32) -> Reach {
        let across = |k: &u32| Vec2::new(lamps[*k as usize].at.x, lamps[*k as usize].at.z);
        let (lo, hi) = of.iter().map(across).fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(a, b), c| (a.min(c), b.max(c)));
        let n = ((hi - lo) / far).max(Vec2::ZERO);
        let dims = (n.x as usize + 1, n.y as usize + 1);
        let mut cells = vec![Vec::new(); dims.0 * dims.1];
        for k in of {
            let at = (across(k) - lo) / far;
            cells[(at.y as usize).min(dims.1 - 1) * dims.0 + (at.x as usize).min(dims.0 - 1)].push(*k);
        }
        Reach { min: lo, far, dims, cells }
    }

    /// The lamps lighting `p` on a face facing `n`, added to `sum`: those
    /// in the squares about it.
    fn shine(&self, sum: &mut [f32; 3], lamps: &[Lamp], p: Vec3, n: Vec3) {
        let at = ((Vec2::new(p.x, p.z) - self.min) / self.far).floor();
        for z in (at.y as isize - 1).max(0)..=(at.y as isize + 1).min(self.dims.1 as isize - 1) {
            for x in (at.x as isize - 1).max(0)..=(at.x as isize + 1).min(self.dims.0 as isize - 1) {
                shine(sum, lamps, &self.cells[z as usize * self.dims.0 + x as usize], p, n, self.far);
            }
        }
    }
}

/// Bake the lamps' light into an atlas, and give every vertex in `b` its
/// place in it (its second UVs). None if there are no lamps.
pub fn bake(b: &mut Builder) -> Option<Baked> {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 16);
    bake_within(b, (MOST * MOST) as f32 * FILL, threads)
}

/// [`bake`], into an atlas of no more than `most` texels (its texels as
/// big as that takes), worked out over `threads` threads (one: on this
/// one).
pub fn bake_within(b: &mut Builder, most: f32, threads: usize) -> Option<Baked> {
    let clock = bevy_platform::time::Instant::now();
    let lights = std::mem::take(&mut b.lights);
    if lights.lamps.is_empty() {
        return None;
    }
    let (spaces, lamps) = (&lights.spaces, &lights.lamps);
    let index = Index::new(spaces);
    // Each space's lamps, and the light bounced about it.
    let mut lamps_of: Vec<Vec<u32>> = vec![Vec::new(); spaces.len()];
    for (k, lamp) in lamps.iter().enumerate() {
        lamps_of[lamp.space as usize].push(k as u32);
    }
    let lit = |s: &u32| !lamps_of[*s as usize].is_empty();
    let bounce: Vec<[f32; 3]> = (0..spaces.len())
        .map(|s| {
            // (A lamp's light going down, cosine-weighted: π times as much
            // as straight below it.)
            let mut out = [0.0; 3];
            for &k in &lamps_of[s] {
                let lamp = &lamps[k as usize];
                for c in 0..3 {
                    out[c] += std::f32::consts::PI * lamp.power * lamp.color[c] * RHO / (1.0 - RHO) / spaces[s].surface().max(1.0);
                }
            }
            out
        })
        .collect();
    // (The halls' lamps, to be found by where they are.)
    let halls: Vec<Option<Reach>> = (0..spaces.len()).map(|s| (lamps_of[s].len() > HALL).then(|| Reach::new(lamps, &lamps_of[s], FAR * (spaces[s].y.1 - spaces[s].y.0).max(1.0)))).collect();
    let light_in = |s: u32, p: Vec3, n: Vec3| match &halls[s as usize] {
        Some(reach) => {
            let mut sum = bounce[s as usize];
            reach.shine(&mut sum, lamps, p, n);
            sum
        }
        None => light(lamps, &lamps_of[s as usize], bounce[s as usize], p, n),
    };
    // The faces in lit spaces (each one's space looked for over the
    // threads), by plane and space: a patch for each.
    let faces: Vec<(usize, u32, u32, bool)> = Mat::ALL
        .into_iter()
        .filter(|m| !matches!(m, Mat::Water | Mat::Glass | Mat::Lamp))
        .flat_map(|m| lights.polys[m as usize].iter().map(move |&(first, count, fitting)| (m as usize, first, count, fitting)))
        .collect();
    let bufs = &b.bufs;
    let spaces_of = |chunk: &[(usize, u32, u32, bool)]| -> Vec<Option<(Vec3, Vec3, u32)>> {
        chunk
            .iter()
            .map(|&(mat, first, count, _)| {
                let buf = &bufs[mat];
                let normal = Vec3::from_array(buf.normals[first as usize]);
                let centre = (first..first + count).map(|i| Vec3::from_array(buf.positions[i as usize])).sum::<Vec3>() / count as f32;
                index.find(spaces, centre + normal * OFF).filter(lit).map(|space| (centre, normal, space))
            })
            .collect()
    };
    let found: Vec<Option<(Vec3, Vec3, u32)>> = match threads {
        0 | 1 => spaces_of(&faces),
        _ => crate::threads::scope(|scope| {
            let handles: Vec<_> = faces.chunks(faces.len().div_ceil(threads).max(1)).map(|chunk| scope.spawn(|| spaces_of(chunk))).collect();
            handles.into_iter().flat_map(|h| h.join().expect("a baking thread")).collect()
        }),
    };
    let mut patches: Vec<Patch> = Vec::new();
    let mut fittings: Vec<(usize, u32, u32, u32)> = Vec::new();
    // (Each face with its patch.)
    let mut patched: Vec<(usize, u32, u32, u32)> = Vec::new();
    let mut by_plane: std::collections::HashMap<(i32, i32, i32, i32, u32), usize, std::hash::BuildHasherDefault<Quick>> =
        std::collections::HashMap::with_capacity_and_hasher(faces.len() / 2, Default::default());
    for (&(mat, first, count, fitting), at) in faces.iter().zip(&found) {
        let Some((centre, normal, space)) = *at else { continue };
        if fitting {
            fittings.push((mat, first, count, space));
            continue;
        }
        let q = |x: f32, k: f32| (x * k).round() as i32;
        let key = (q(normal.x, 500.0), q(normal.y, 500.0), q(normal.z, 500.0), q(normal.dot(centre), 50.0), space);
        let k = *by_plane.entry(key).or_insert_with(|| {
            // (Across a wall level, down a floor along its building.)
            let s = &spaces[space as usize];
            let level = Vec3::Y.cross(normal);
            let across = match level.try_normalize() {
                Some(a) if normal.y.abs() < 0.999 => a,
                _ => Vec3::new(s.d.x, 0.0, s.d.y).normalize_or(Vec3::X),
            };
            let up = normal.cross(across);
            patches.push(Patch { origin: centre, across, up, normal, extent: Vec2::ZERO, size: (0, 0), space, at: (0, 0) });
            patches.len() - 1
        });
        patched.push((mat, first, count, k as u32));
    }
    // Each patch's bounds in its plane.
    let mut bounds = vec![(Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)); patches.len()];
    for &(mat, first, count, k) in &patched {
        let p = &patches[k as usize];
        let (lo, hi) = &mut bounds[k as usize];
        for v in first..first + count {
            let d = Vec3::from_array(b.bufs[mat].positions[v as usize]) - p.origin;
            let at = Vec2::new(d.dot(p.across), d.dot(p.up));
            (*lo, *hi) = (lo.min(at), hi.max(at));
        }
    }
    for (p, (lo, hi)) in patches.iter_mut().zip(bounds) {
        p.origin += p.across * lo.x + p.up * lo.y;
        p.extent = hi - lo;
    }
    // How big a texel can be for it all to fit.
    let side = |extent: f32, texel: f32| (extent / texel).ceil() as usize + 1;
    let tiny = |size: (usize, usize)| size.0 <= TINY || size.1 <= TINY;
    let need = |texel: f32| -> usize {
        let sizes = patches.iter().map(|p| (side(p.extent.x, texel), side(p.extent.y, texel)));
        sizes.filter(|s| !tiny(*s)).map(|(w, h)| (w + 2 * GUTTER) * (h + 2 * GUTTER)).sum::<usize>() + (spaces.len() + 1) * 9
    };
    // (And for the widest of them to fit across it.)
    let widest = |texel: f32| patches.iter().map(|p| (side(p.extent.x, texel), side(p.extent.y, texel))).filter(|s| !tiny(*s)).map(|(w, _)| w + 2 * GUTTER).max().unwrap_or(0);
    let mut texel = FINEST;
    while (need(texel) as f32 > most.min((MOST * MOST) as f32 * FILL) || widest(texel) > MOST) && texel < 16.0 {
        texel *= 1.1;
    }
    let (needed, widest) = (need(texel), widest(texel));
    for p in &mut patches {
        p.size = (side(p.extent.x, texel), side(p.extent.y, texel));
    }
    // Packed tallest first along shelves, as wide as needs be; the black
    // texel and each space's own (for its smallest faces) first, 3 × 3 each.
    let mut order: Vec<usize> = (0..patches.len()).filter(|k| !tiny(patches[*k].size)).collect();
    order.sort_by(|a, b| patches[*b].size.1.cmp(&patches[*a].size.1));
    let width = ((needed as f32 / FILL).sqrt().ceil() as usize).max(widest).next_power_of_two().clamp(64, MOST);
    let (mut x, mut y, mut shelf) = (0usize, 0usize, 0usize);
    let mut place = |w: usize, h: usize| {
        if x + w > width {
            (x, y, shelf) = (0, y + shelf, 0);
        }
        let at = (x, y);
        x += w;
        shelf = shelf.max(h);
        at
    };
    let black = place(3, 3);
    let own: Vec<(usize, usize)> = (0..spaces.len()).map(|_| place(3, 3)).collect();
    for &k in &order {
        let (w, h) = patches[k].size;
        patches[k].at = place(w + 2 * GUTTER, h + 2 * GUTTER);
    }
    let height = (y + shelf).next_multiple_of(4).max(4);
    // Fill it: each patch texel by texel (spread over the threads), the
    // gutters copied out from the edges; each space's own texels.
    let mut texels = vec![0u32; width * height];
    let fill = |p: &Patch| -> Vec<u32> {
        let (w, h) = p.size;
        let mut out = Vec::with_capacity(w * h);
        // (All in its own space, if its corners are: a space is a box.)
        let corner = |i: f32, j: f32| p.origin + p.across * (p.extent.x * i) + p.up * (p.extent.y * j) + p.normal * OFF;
        let whole = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].iter().all(|&(i, j)| spaces[p.space as usize].contains(corner(i, j)));
        for j in 0..h {
            for i in 0..w {
                let at = p.origin + p.across * (i as f32 * texel).min(p.extent.x) + p.up * (j as f32 * texel).min(p.extent.y);
                let s = if whole { p.space } else { index.find(spaces, at + p.normal * OFF).filter(lit).unwrap_or(p.space) };
                out.push(rgb9e5(light_in(s, at, p.normal)));
            }
        }
        out
    };
    // (Every so many to each thread: they're biggest first.)
    let filled: Vec<Vec<(usize, Vec<u32>)>> = match threads {
        0 | 1 => vec![order.iter().map(|&k| (k, fill(&patches[k]))).collect()],
        _ => crate::threads::scope(|scope| {
            let (order, fill, patches) = (&order, &fill, &patches);
            let handles: Vec<_> = (0..threads).map(|t| scope.spawn(move || order.iter().skip(t).step_by(threads).map(|&k| (k, fill(&patches[k]))).collect::<Vec<_>>())).collect();
            handles.into_iter().map(|h| h.join().expect("a baking thread")).collect()
        }),
    };
    for (k, values) in filled.into_iter().flatten() {
        let p = &patches[k];
        let (w, h) = p.size;
        for j in 0..h + 2 * GUTTER {
            for i in 0..w + 2 * GUTTER {
                let (si, sj) = (i.clamp(GUTTER, w + GUTTER - 1) - GUTTER, j.clamp(GUTTER, h + GUTTER - 1) - GUTTER);
                texels[(p.at.1 + j) * width + p.at.0 + i] = values[sj * w + si];
            }
        }
    }
    // (A space's own: its light about the middle of it, at head height,
    // facing its nearest lamp.)
    for (s, &(x, y)) in own.iter().enumerate() {
        let sp = &spaces[s];
        let c = sp.middle();
        let mid = Vec3::new(c.x, sp.y.0 + 1.5, c.y);
        let towards = lamps_of[s].iter().map(|&k| lamps[k as usize].at).min_by(|a, b| a.distance(mid).total_cmp(&b.distance(mid)));
        let value = rgb9e5(light_in(s as u32, mid, towards.map_or(Vec3::Y, |l| (l - mid).normalize_or(Vec3::Y))));
        for j in 0..3 {
            for i in 0..3 {
                texels[(y + j) * width + x + i] = value;
            }
        }
    }
    // The second UVs: each vertex where it falls in its patch (at texel
    // middles), the smallest at their space's texel, all else at the black
    // one.
    let (wf, hf) = (width as f32, height as f32);
    let middle = |(x, y): (usize, usize)| [(x as f32 + 1.5) / wf, (y as f32 + 1.5) / hf];
    for buf in b.bufs.iter_mut() {
        buf.uv1 = vec![middle(black); buf.positions.len()];
    }
    for &(mat, first, count, k) in &patched {
        let (p, buf) = (&patches[k as usize], &mut b.bufs[mat]);
        for v in first..first + count {
            let d = Vec3::from_array(buf.positions[v as usize]) - p.origin;
            buf.uv1[v as usize] = if tiny(p.size) {
                middle(own[p.space as usize])
            } else {
                let (u, w) = (d.dot(p.across) / texel, d.dot(p.up) / texel);
                [(p.at.0 as f32 + GUTTER as f32 + 0.5 + u) / wf, (p.at.1 as f32 + GUTTER as f32 + 0.5 + w) / hf]
            };
        }
    }
    for &(mat, first, count, space) in &fittings {
        b.bufs[mat].uv1[first as usize..(first + count) as usize].fill(middle(own[space as usize]));
    }
    b.lights = Lights { lamps: lights.lamps, spaces: lights.spaces, ..Default::default() };
    Some(Baked { width: width as u32, height: height as u32, texels, texel, patches: order.len(), ms: clock.elapsed().as_secs_f32() * 1000.0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{Uv, srgb};

    /// A room 6 by 4, 3 high, its floor, walls and ceiling drawn, a lamp
    /// in the middle of its ceiling; and a floor outside it, unlit.
    fn room() -> Builder {
        let mut b = Builder::default();
        let s = b.lights.space(Space::boxed(Vec2::ZERO, Vec2::new(6.0, 4.0), (0.0, 3.0)));
        b.lights.lamp(Lamp { at: Vec3::new(3.0, 2.9, 2.0), color: [1.0, 1.0, 1.0], power: 1000.0, space: s });
        let at = Vec3::new;
        let grey = srgb(0.8, 0.8, 0.8);
        b.poly(Mat::Plaster, &[at(0.0, 0.0, 0.0), at(6.0, 0.0, 0.0), at(6.0, 0.0, 4.0), at(0.0, 0.0, 4.0)], Vec3::Y, grey, Uv::World, true);
        b.poly(Mat::Plaster, &[at(0.0, 3.0, 0.0), at(6.0, 3.0, 0.0), at(6.0, 3.0, 4.0), at(0.0, 3.0, 4.0)], Vec3::NEG_Y, grey, Uv::World, true);
        b.poly(Mat::Plaster, &[at(0.0, 0.0, 0.0), at(0.0, 3.0, 0.0), at(0.0, 3.0, 4.0), at(0.0, 0.0, 4.0)], Vec3::X, grey, Uv::World, true);
        b.poly(Mat::Plain, &[at(10.0, 0.0, 0.0), at(16.0, 0.0, 0.0), at(16.0, 0.0, 4.0), at(10.0, 0.0, 4.0)], Vec3::Y, grey, Uv::World, true);
        b
    }

    /// The light the atlas has for vertex `v` of `mat`'s buffer.
    fn at_vertex(b: &Builder, baked: &Baked, mat: Mat, v: usize) -> [f32; 3] {
        let uv = b.bufs[mat as usize].uv1[v];
        let (x, y) = ((uv[0] * baked.width as f32) as usize, (uv[1] * baked.height as f32) as usize);
        from_rgb9e5(baked.texels[y * baked.width as usize + x])
    }

    #[test]
    fn a_lamp_lights_its_room_and_nothing_else() {
        let mut b = room();
        let baked = bake(&mut b).expect("baked");
        assert!(baked.patches == 3, "{} patches", baked.patches);
        assert_eq!(baked.texel, FINEST);
        // Every vertex has its place in the atlas.
        for buf in &b.bufs {
            assert_eq!(buf.uv1.len(), buf.positions.len());
        }
        // The floor right under the lamp brighter than its corners, which
        // are lit; the ceiling (the lamp shines down) only by what's
        // bounced; outside, nothing.
        let floor: Vec<f32> = (0..4).map(|v| at_vertex(&b, &baked, Mat::Plaster, v)[0]).collect();
        let middle = light(&b.lights.lamps, &[0], [0.0; 3], Vec3::new(3.0, 0.0, 2.0), Vec3::Y)[0];
        assert!(floor.iter().all(|c| *c > 0.0 && *c < middle), "floor corners {floor:?}, under the lamp {middle}");
        let ceiling = at_vertex(&b, &baked, Mat::Plaster, 4)[0];
        assert!(ceiling > 0.0 && ceiling < floor[0], "ceiling {ceiling}");
        assert_eq!(at_vertex(&b, &baked, Mat::Plain, 0), [0.0; 3]);
    }

    #[test]
    fn colours_pack_into_nine_bits_each_and_a_shared_exponent() {
        for c in [[0.0, 0.0, 0.0], [1.0, 0.5, 0.25], [300.0, 280.0, 250.0], [1.0e-3, 2.0e-3, 0.0], [5000.0, 1.0, 0.1]] {
            let back = from_rgb9e5(rgb9e5(c));
            let most = c[0].max(c[1]).max(c[2]);
            for k in 0..3 {
                assert!((back[k] - c[k]).abs() <= most / 256.0 + 1e-9, "{c:?} came back {back:?}");
            }
        }
    }

    #[test]
    fn a_city_is_baked_and_open_country_isnt() {
        use crate::{Kind, ProcSettings, generate};
        // A city: lamps, an atlas for each building that has them, no
        // bigger than it may be, every vertex of every mesh of the
        // building's placed in it. (The rest of the world isn't lit.)
        let w = generate(&ProcSettings { kind: Kind::City, ..Default::default() }, 4).unwrap();
        assert!(!w.lamps.is_empty() && w.lightmap.is_none() && w.built.len() > 100);
        for built in &w.built {
            let baked = built.lightmap.as_ref().expect("a lightmap");
            assert!(baked.width as usize <= MOST && baked.height as usize <= MOST && baked.texel >= FINEST);
            assert!(built.meshes.iter().all(|(_, buf)| buf.lightmapped()) && built.far.iter().all(|(_, buf)| !buf.lightmapped()));
            assert!(!built.lamps.is_empty() && built.lamps.end as usize <= w.lamps.len());
        }
        // (A house's texels are as fine as any; a tower's coarser, to fit.)
        let texels: Vec<f32> = w.built.iter().filter_map(|b| b.lightmap.as_ref()).map(|l| l.texel).collect();
        assert!(texels.contains(&FINEST) && texels.iter().any(|t| *t > FINEST), "all {} m", texels[0]);
        // Terrain: no buildings to go into, no lamps, nothing baked.
        let w = generate(&ProcSettings { kind: Kind::Terrain, ..Default::default() }, 4).unwrap();
        assert!(w.lightmap.is_none() && w.lamps.is_empty() && w.meshes.iter().all(|b| b.uv1.is_empty()));
    }

    #[test]
    fn no_lamps_no_lightmap() {
        let mut b = room();
        b.lights.lamps.clear();
        assert!(bake(&mut b).is_none());
    }

    #[test]
    fn a_long_thin_rooms_floor_fits_across_the_atlas() {
        // A corridor 300 m long and 2 wide: its floor's patch is far
        // wider than an atlas as big as its faces need all told would be.
        let mut b = Builder::default();
        let s = b.lights.space(Space::boxed(Vec2::ZERO, Vec2::new(300.0, 2.0), (0.0, 3.0)));
        b.lights.lamp(Lamp { at: Vec3::new(10.0, 2.9, 1.0), color: [1.0; 3], power: 1000.0, space: s });
        let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        b.poly(Mat::Plain, &[p(0.0, 0.0, 0.0), p(0.0, 0.0, 2.0), p(300.0, 0.0, 2.0), p(300.0, 0.0, 0.0)], Vec3::Y, srgb(1.0, 1.0, 1.0), Uv::World, true);
        b.poly(Mat::Plaster, &[p(0.0, 0.0, 0.0), p(300.0, 0.0, 0.0), p(300.0, 3.0, 0.0), p(0.0, 3.0, 0.0)], Vec3::Z, srgb(1.0, 1.0, 1.0), Uv::World, true);
        let baked = bake_within(&mut b, 1.0e7, 1).expect("baked");
        assert!(baked.texel == FINEST && baked.width >= 604 && baked.patches == 2, "{} wide, texels of {}", baked.width, baked.texel);
        // From one end of the floor to the other is as far in the atlas,
        // all of it within; and it's lit as it should be at each place:
        // by the lamp, and far from it by what's bounced about alone.
        let floor = &b.bufs[Mat::Plain as usize];
        let (lo, hi) = floor.uv1.iter().fold((f32::MAX, f32::MIN), |(lo, hi), uv| (lo.min(uv[0]), hi.max(uv[0])));
        assert!(lo > 0.0 && hi < 1.0 && ((hi - lo) * baked.width as f32 - 600.0).abs() < 0.01, "{lo} to {hi}");
        let texel = |x: usize, y: usize| from_rgb9e5(baked.texels[y * baked.width as usize + x])[0];
        let corner = |x: f32, z: f32| Vec2::from_array(floor.uv1[(0..4).find(|&k| floor.positions[k] == [x, 0.0, z]).expect("its corner")]);
        let on = |x: f32, z: f32| {
            let uv = corner(0.0, 0.0) + (corner(300.0, 0.0) - corner(0.0, 0.0)) * (x / 300.0) + (corner(0.0, 2.0) - corner(0.0, 0.0)) * (z / 2.0);
            texel((uv.x * baked.width as f32) as usize, (uv.y * baked.height as f32) as usize)
        };
        let (near, far) = (on(10.0, 1.0), on(295.0, 1.0));
        let want = light(&b.lights.lamps, &[0], [0.0; 3], p(10.0, 0.0, 1.0), Vec3::Y)[0];
        assert!(near > want && near < want * 1.3 && far > 0.0 && far < near * 0.2, "{near} under the lamp (its own light {want}), {far} at the far end");
    }

    #[test]
    fn a_halls_faces_are_lit_by_the_lamps_near_them_much_as_by_them_all() {
        // Lamps 9 m apart each way over a floor 6 m below, 20 by 20 of
        // them: found by where they are, those near a place light it
        // within a few hundredths of what all of them would (most short
        // at the hall's edge, where the far ones are more of them), never
        // more; evenly from place to place (no step where one's left out).
        let lamps: Vec<Lamp> = (0..400).map(|k| Lamp { at: Vec3::new((k % 20) as f32 * 9.0 + 4.5, 5.9, (k / 20) as f32 * 9.0 + 4.5), color: [1.0, 0.9, 0.8], power: 8100.0, space: 0 }).collect();
        let of: Vec<u32> = (0..400).collect();
        assert!(of.len() > HALL);
        let reach = Reach::new(&lamps, &of, FAR * 6.0);
        let near = |p: Vec3, n: Vec3| {
            let mut sum = [0.0; 3];
            reach.shine(&mut sum, &lamps, p, n);
            sum
        };
        let mut last: Option<f32> = None;
        for k in 0..=1800 {
            let p = Vec3::new(k as f32 * 0.1, 0.0, 61.3 + k as f32 * 0.03);
            let (some, all) = (near(p, Vec3::Y), light(&lamps, &of, [0.0; 3], p, Vec3::Y));
            assert!(some[0] <= all[0] * 1.0001 && some[0] > all[0] * 0.93 && (some[2] / some[0] - 0.8).abs() < 1e-3, "at {p}: {some:?} of {all:?}");
            // (What's left out changes little by little.)
            let short = all[0] - some[0];
            assert!(last.is_none_or(|l| (short - l).abs() < all[0] * 0.002), "at {p}: a step from {last:?} short to {short}");
            last = Some(short);
        }
        // Up the walls at its edges, too, where more's left out (the far
        // ones light a wall at a slant, and so more of it than of a floor).
        for (p, n) in [(Vec3::new(0.0, 3.0, 40.0), Vec3::X), (Vec3::new(180.0, 1.0, 90.0), Vec3::NEG_X), (Vec3::new(0.0, 5.0, 0.0), Vec3::Z)] {
            let (some, all) = (near(p, n), light(&lamps, &of, [0.0; 3], p, n));
            assert!(some[0] <= all[0] * 1.0001 && some[0] >= all[0] * 0.75, "at {p}: {some:?} of {all:?}");
        }
    }
}
