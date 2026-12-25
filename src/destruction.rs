//! The world breaking: what blasts do to the ground, the walls, the pieces
//! put up and the buildings ([`crate::edit::bites`] does the taking out).
//!
//! Every blast near enough to a surface takes a bite out of it: in the
//! ground a crater, shallow enough to be walked out of; in a wall a hole,
//! through it if it's no thicker than the bite is deep. How big goes by how
//! far the blast reaches ([`SHARE`]) and the settings. What's left hanging
//! by it (the top of a pillar shot through, a corner of a floor) falls, as
//! lumps of what it was that lie about for a while and can be thrown,
//! shoved and broken like any prop's.
//!
//! What stays whatever's done to it: the last metre or so of a level
//! world's ground (there's nothing under that to stand on), a floor that
//! moves, water. The trees have their own harm ([`crate::trees`]), but one
//! whose ground goes comes down with it.
//!
//! All of it can be turned off ([`PlayerSettings::destruction`]), or the
//! world's own ground and walls or what's built kept whole on their own.
//! It's off in the minigames, whose courses are to be the same for
//! everyone (but for the one that's all about it: [`crate::demolition`]),
//! and in the tutorial.
//!
//! It's kept cheap by doing little at once: [`EACH`] bites a frame, the
//! rest a frame or two later (nobody can tell, in the smoke), and none for
//! a blast where one's just been.

use std::collections::VecDeque;
use std::sync::Arc;

use bevy::prelude::*;

use crate::collision::CollisionWorld;
use crate::edit::bites::{self, Loose, Soft};
use crate::edit::{Edits, Surfaces};
use crate::effects::{Burst, Debris, Effects, Gibs};
use crate::models::Shape;
use crate::procedural::Mat;
use crate::procedural::carve::Bite;
use crate::props::{PropAssets, Props, Splinter};
use crate::sfx::{Sfx, Sound};
use crate::spawn::SpawnSettings;
use crate::{CurrentWorld, MazeAssets, MazeEntity, PlayerSettings};

/// A bite's this much of how far its blast reaches, across from its middle
/// (a rocket's: 1.6 m), with the size as it is to begin with.
const SHARE: f32 = 0.36;
/// How many times as big as it comes a crater can be set to be.
pub const SIZES: std::ops::RangeInclusive<f32> = 0.4..=3.0;
/// How deep a bite goes for how wide it is from its middle: in the ground,
/// in a wall, in a ceiling.
const DEEP: (f32, f32, f32) = (0.5, 0.95, 0.6);
/// So many bites are taken a frame at most; and so many wait their turn.
const EACH: usize = 2;
const WAITING: usize = 32;
/// The ground at the bottom of a level world is left this thick (m).
const BED: f32 = 1.2;
/// What falls lies about this long (s), and what a crater throws up.
const LIE: (f32, f32) = (24.0, 7.0);

/// Blasts that are to take a bite out of the world, oldest first; and how
/// many bites have been taken since the world was made.
#[derive(Resource, Default)]
pub struct Wounds {
    queue: VecDeque<(Vec3, f32)>,
    pub taken: u32,
}

impl Wounds {
    /// A blast at `at` reaching `radius`.
    pub fn blast(&mut self, at: Vec3, radius: f32) {
        // (None where another's waiting to do as much.)
        let had = self.queue.iter().any(|(p, r)| p.distance(at) < 0.25 * radius * SHARE && *r >= radius);
        if !had && self.queue.len() < WAITING {
            self.queue.push_back((at, radius));
        }
    }

    /// Whether there are bites still to be taken.
    pub fn waiting(&self) -> bool {
        !self.queue.is_empty()
    }
}

pub struct DestructionPlugin;

impl Plugin for DestructionPlugin {
    fn build(&self, app: &mut App) {
        // (After the menu's tools, which have the world as it was when the
        // blast went off; and before the simulation's told what's changed.)
        app.init_resource::<Wounds>().add_systems(Update, work.after(crate::edit::work).before(crate::edit::solidify));
    }
}

/// What may be broken, by the settings, in the world as it is. None, if
/// nothing may.
pub fn soft(settings: &PlayerSettings, current: &CurrentWorld) -> Option<Soft> {
    let soft = Soft { ground: settings.break_ground, built: settings.break_built };
    (settings.destruction && (soft.ground || soft.built) && current.tutorial().is_none()).then_some(soft)
}

/// How high the ground's to be left, under a bite about `at` and `wide`
/// round, in a level world whose bottom is at `bottom`: that of the last of
/// the ground, where the bottom of the world is right under it. None where
/// it isn't: over a drop, say, with the island it's in the bottom of
/// nothing.
fn bedrock(world: &mut CollisionWorld, bottom: f32, at: Vec3, wide: f32) -> Option<f32> {
    let mut bed: Option<f32> = None;
    // (All round it, not just under it: what's stood on a floor, a wall,
    // isn't to be taken for the ground there. The least of them has it.)
    let wide = wide.max(1.2);
    for off in std::iter::once(Vec2::ZERO).chain((0..8).map(|k| Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4 + 0.2))) {
        // (Looked for from under the world, up: the first surface is the
        // bottom of the lowest thing there, the next the top of it.)
        let across = Vec3::new(at.x + off.x * wide * 0.7 + 0.0013, 0.0, at.z + off.y * wide * 0.7 + 0.0007);
        let (from, to) = (across + Vec3::Y * (bottom - 1.0), across + Vec3::Y * (at.y + wide + 1.0));
        if to.y <= from.y {
            continue;
        }
        let hit = |world: &mut CollisionWorld, y: f32| {
            let from = Vec3::new(across.x, y, across.z);
            world.raycast_static(from, to).map(|(t, _)| y + (to.y - y) * t)
        };
        let Some(under) = hit(world, from.y).filter(|y| *y < bottom + 1.0) else { continue };
        let top = hit(world, under + 0.004).unwrap_or(under);
        let thick = (top - under).max(0.0);
        let keep = if thick < 0.02 { under + 0.015 } else { under + BED.min(thick - 0.02) };
        bed = Some(bed.map_or(keep, |b| b.min(keep)));
    }
    bed
}

/// The bite a blast at `at` reaching `radius` takes out of the world, and
/// a point of it in the open: about the nearest surface, if that's near
/// enough. None if there's none, or no more to be had there.
pub(crate) fn bite_of(world: &mut CollisionWorld, soft: Soft, bottom: Option<f32>, (at, radius): (Vec3, f32), size: f32, seed: u64) -> Option<(Bite, Vec3, Vec3)> {
    let wide = (radius * SHARE * size).clamp(0.25, 7.0);
    let (on, facing) = bites::nearest(world, soft, at, wide * 0.9)?;
    let up = world.pull.up(on);
    let lie = facing.dot(up);
    let deep = if lie > 0.55 { DEEP.0 } else if lie < -0.5 { DEEP.2 } else { DEEP.1 };
    // (On a slope, half upright: more of a bowl than a niche.)
    let way = if lie > 0.55 { (facing + up).normalize() } else { facing };
    let bite = Bite::blast(on, way, wide, deep, seed)?;
    let bite = match bottom.and_then(|bottom| bedrock(world, bottom, on, wide)) {
        // (Not quite the same each time: no two bites have a side in
        // common.)
        Some(bed) => bite.kept_to(on.with_y(bed + (seed % 97) as f32 * 0.0004), Vec3::Y)?,
        None => bite,
    };
    // (Between the blast and the surface nearest it: there's nothing there.)
    let open = [on + (at - on).clamp_length_max(0.5 * wide), on + facing * 0.03, on + way * 0.03].into_iter().find(|p| p.distance_squared(on) > 1e-8 && bite.holds(*p))?;
    Some((bite, open, facing))
}

/// The blasts' bites taken out of the world, and what comes of that: what
/// it's made of thrown up, what's cut loose falling, the trees whose ground
/// has gone; and those taken out of a building that's been built again
/// taken again.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn work(
    mut commands: Commands,
    (settings, mut spawn): (Res<PlayerSettings>, ResMut<SpawnSettings>),
    mut wounds: ResMut<Wounds>,
    mut edits: ResMut<Edits>,
    mut world: ResMut<CollisionWorld>,
    (current, assets, prop_assets): (Option<ResMut<CurrentWorld>>, Option<Res<MazeAssets>>, Option<Res<PropAssets>>),
    (mut meshes, mut decals): (ResMut<Assets<Mesh>>, ResMut<crate::effects::Decals>),
    surfaces: Surfaces,
    (mut standing, parts): (Option<ResMut<crate::rooms::Standing>>, Query<&'static Mesh3d, With<crate::rooms::Part>>),
    (mut props, mut gibs, mut effects, mut sfx): (ResMut<Props>, ResMut<Gibs>, ResMut<Effects>, ResMut<Sfx>),
    trees: Option<Res<crate::trees::Trees>>,
    holes: Query<(Entity, &Transform), (With<crate::effects::Hole>, With<MazeEntity>)>,
) {
    let (Some(mut current), Some(assets)) = (current, assets) else { return };
    if current.is_changed() {
        *wounds = Wounds::default();
        return;
    }
    let pending = standing.as_ref().is_some_and(|s| s.0.iter().any(|b| !b.bitten));
    if wounds.queue.is_empty() && !pending {
        return;
    }
    let current = current.bypass_change_detection();
    let mut tools = bites::Tools { commands: &mut commands, meshes: &mut meshes, surfaces: &surfaces, decals: &mut decals.0, standing: standing.as_deref_mut(), parts: &parts, assets: &assets };
    if pending {
        bites::again(&mut edits, &mut world, &mut tools);
    }
    let Some(soft) = soft(&settings, current) else {
        wounds.queue.clear();
        bites::shown(&mut edits, &world, &mut tools);
        return;
    };
    let mut fallen: Vec<Loose> = Vec::new();
    let mut taken = 0;
    while taken < EACH {
        let Some(blast) = wounds.queue.pop_front() else { break };
        let bottom = edits.bottom();
        let Some((bite, open, facing)) = bite_of(&mut world, soft, bottom, blast, settings.crater, wounds.taken as u64 + 1) else { continue };
        let Some(bitten) = bites::blasted(&mut edits, &bite, open, soft, settings.collapse, &mut world, current, &mut tools, &mut spawn.history) else { continue };
        wounds.taken += 1;
        taken += 1;
        // The holes and marks on what's gone go with it.
        for (hole, at) in &holes {
            if bite.near(at.translation - 0.02, at.translation + 0.02) && (bite.holds(at.translation) || bite.holds(at.translation - at.rotation * Vec3::Z * 0.03)) {
                tools.commands.entity(hole).try_despawn();
            }
        }
        // A tree with nothing under it any more comes down.
        if let Some(trees) = &trees {
            for tree in trees.all.iter().filter(|t| t.down.is_none() && (bite.holds(t.base - t.up * 0.05) || bite.holds(t.base - t.up * 0.3))) {
                props.harm_world(tree.solid(), tree.base + tree.up * 0.4, facing * 3.0, f32::MAX);
            }
        }
        // What it threw up.
        let [r, g, b, _] = bitten.inner.to_srgba().to_u8_array();
        effects.burst(Burst::Chips([r, g, b]), bite.at + facing * 0.2, facing);
        let n = gibs.budget((bitten.area * 1.2) as usize + 3).min(9);
        spatter(tools.commands, tools.meshes, &assets, &mut gibs, &bite, (facing, bitten.inner), n, wounds.taken as u64);
        fallen.extend(bitten.loose);
    }
    bites::shown(&mut edits, &world, &mut tools);
    for (k, loose) in fallen.into_iter().enumerate() {
        let seed = (wounds.taken as u64) << 8 | k as u64;
        let middle = fall(&mut commands, &mut meshes, prop_assets.as_deref(), (&mut props, &mut gibs), loose, seed);
        effects.burst(Burst::Dust, middle, Vec3::Y);
        sfx.cue(Sound::ThudStone, Some(middle), 1.0, 0.6);
    }
}

/// Numbers from -1 to 1, the same ones for the same `seed`.
fn numbers(seed: u64) -> impl FnMut() -> f32 {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
    }
}

/// `n` lumps of `inner` thrown up out of a bite, the way it `facing`s.
#[allow(clippy::too_many_arguments)]
fn spatter(commands: &mut Commands, meshes: &mut Assets<Mesh>, assets: &MazeAssets, gibs: &mut Gibs, bite: &Bite, (facing, inner): (Vec3, Color), n: usize, seed: u64) {
    if n == 0 {
        return;
    }
    let mut rand = numbers(seed);
    // (Two shapes of lump between them, each one flat-sided and out of
    // true.)
    let lumps: Vec<Handle<Mesh>> = (0..2)
        .map(|_| {
            let mut lump = Shape::default();
            lump.ball(Vec3::ZERO, Vec3::new(1.0, 0.75 + 0.2 * rand(), 0.85 + 0.15 * rand()), 0, inner);
            meshes.add(lump.mesh())
        })
        .collect();
    let wide = (bite.hi - bite.lo).max_element() * 0.5;
    for k in 0..n {
        let size = wide * (0.055 + 0.045 * rand().abs());
        let off = Vec3::new(rand(), rand(), rand());
        let off = off - facing * off.dot(facing);
        let way = (facing + off * 0.9).normalize_or(facing);
        let vel = way * (4.0 + 5.0 * rand().abs());
        let look = (Mesh3d(lumps[k % 2].clone()), MeshMaterial3d(assets.procedural[Mat::Plain as usize].clone()));
        let debris = Debris::new(vel, Vec3::new(rand(), rand(), rand()) * 8.0, size * 0.7, LIE.1 * (0.7 + 0.3 * rand()), false);
        let at = bite.at + facing * (0.15 + size) + off * wide * 0.4;
        crate::effects::tear_off(commands, gibs, look, Transform::from_scale(Vec3::splat(size)), (at, Quat::IDENTITY), debris);
    }
}

/// Something cut loose falling: broken into lumps, as big things break
/// into more, that fall and lie about (or are only seen to, once as many
/// lie about as may). Where its middle was.
fn fall(commands: &mut Commands, meshes: &mut Assets<Mesh>, assets: Option<&PropAssets>, (props, gibs): (&mut Props, &mut Gibs), loose: Loose, seed: u64) -> Vec3 {
    /// A lump whose biggest side is less than this (m) is only seen.
    const SCRAP: f32 = 0.22;
    let points = loose.buf.positions.iter().map(|p| Vec3::from_array(*p));
    let (lo, hi) = points.fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
    let middle = (lo + hi) * 0.5;
    let big = (hi - lo).max(Vec3::splat(0.1));
    let n = gibs.budget(((big.element_product().cbrt() + big.max_element() * 0.5) * 2.2) as usize + 1).min(12);
    if n == 0 {
        return middle;
    }
    let mut rand = numbers(seed);
    let up = props.physics.field().up(middle);
    let whole = Shape::of(loose.buf);
    let pieces = if n == 1 { vec![(whole, middle, big * 0.5)] } else { whole.shatter(n, seed, loose.inner) };
    for (piece, at, half) in pieces {
        let mesh = meshes.add(piece.textured_as_the_world().mesh());
        let vel = Vec3::new(rand(), rand() * 0.3, rand()) * 0.7 + (at - middle) * 0.25;
        let spin = Vec3::new(rand(), rand(), rand()) * 0.9;
        let life = LIE.0 * (0.8 + 0.2 * rand());
        let scrap = (half.max_element() >= SCRAP).then_some(()).and_then(|_| {
            // (A little smaller than it looks: lumps cut from one another
            // start out touching.)
            let shape = crate::physics::Shape::Box(half * 1.7);
            props.scrap(commands, assets?, gibs, (shape, crate::physics::Stuff::Stone, 0.5), (at, Quat::IDENTITY), (vel, spin), life, Arc::new(Vec::<Splinter>::new()))
        });
        match scrap {
            Some(root) => {
                commands.spawn((Mesh3d(mesh), MeshMaterial3d(loose.look.clone()), Transform::from_translation(-at), ChildOf(root)));
            }
            None => {
                let debris = Debris::new(vel + up, spin * 2.0, half.min_element().clamp(0.05, 0.5), LIE.1, false);
                crate::effects::tear_off(commands, gibs, (Mesh3d(mesh), MeshMaterial3d(loose.look.clone())), Transform::from_translation(-at), (at, Quat::IDENTITY), debris);
            }
        }
    }
    middle
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edit::tests::{Site, maze_site, site};
    use crate::procedural::additions::{Addition, Plan};
    use crate::procedural::{Kind, ProcSettings};
    use crate::spawn::{Hole, Spawnable};
    use bevy::ecs::system::SystemId;

    /// A world to blow holes in, with everything that takes.
    struct Range {
        site: Site,
        work: SystemId,
    }

    fn range(mut site: Site) -> Range {
        site.w.init_resource::<Wounds>();
        site.w.init_resource::<Gibs>();
        site.w.init_resource::<Effects>();
        site.w.init_resource::<Sfx>();
        let work = site.w.register_system(work);
        site.w.run_system(work).unwrap();
        Range { site, work }
    }

    fn terrain() -> Range {
        range(site(&ProcSettings { kind: Kind::Terrain, terrain: crate::procedural::TerrainSettings { trees: 0.0, ..default() }, ..default() }))
    }

    fn proving_ground() -> Range {
        range(site(&crate::edit::tests::grounds()[1].1))
    }

    impl Range {
        /// A blast at `at` reaching `radius`: whether it took a bite.
        fn blast(&mut self, at: Vec3, radius: f32) -> bool {
            let before = self.taken();
            self.site.w.resource_mut::<Wounds>().blast(at, radius);
            self.site.w.run_system(self.work).unwrap();
            self.taken() > before
        }

        fn taken(&self) -> u32 {
            self.site.w.resource::<Wounds>().taken
        }

        /// Whether what's drawn from above is what's solid, at points about
        /// `at` out to `reach` (give or take what a ray from so high up is
        /// out by, at a bite's edge).
        fn alike(&mut self, at: Vec3, reach: f32) {
            for (x, z) in Site::about(at, reach) {
                let (solid, drawn) = (self.site.solid(x, z), self.site.drawn(x, z));
                let same = match (solid, drawn) {
                    (Some(a), Some(b)) => (a - b).abs() < 0.04,
                    (a, b) => a.is_none() && b.is_none(),
                };
                assert!(same, "at {x}, {z}: solid {solid:?}, drawn {drawn:?}");
            }
        }

        /// How far it is from `from` to what's solid towards `to` (all the
        /// way: 1).
        fn reach(&mut self, from: Vec3, to: Vec3) -> f32 {
            self.site.w.resource_mut::<CollisionWorld>().raycast_static(from, to).map_or(1.0, |(t, _)| t)
        }

        /// Everything solid, as bits, in order: to be told the same by.
        fn solids(&self) -> Vec<[[u32; 3]; 3]> {
            let world = self.site.w.resource::<CollisionWorld>();
            let mut all: Vec<_> = (0..world.triangles().len() as u32).filter(|i| !world.removed(*i)).map(|i| world.tri(i).map(|p| p.to_array().map(f32::to_bits))).collect();
            all.sort_unstable();
            all
        }

        /// A piece put up as planned.
        fn put_up(&mut self, plan: Plan) {
            self.site.put_up(plan);
        }
    }

    #[test]
    fn a_blast_leaves_a_crater_solid_as_its_drawn_and_more_dig_down_to_the_bed_and_no_further() {
        let mut r = terrain();
        let at = r.site.aim();
        let was = r.site.solid(at.x, at.z).unwrap();
        assert!(r.blast(at + Vec3::Y * 0.05, 4.5));
        let now = r.site.solid(at.x, at.z).unwrap();
        assert!((0.3..1.6).contains(&(was - now)), "{was} to {now}");
        r.alike(at, 3.0);
        assert!(r.site.rests(at.x, now, at.z) || r.site.solid(at.x, at.z).is_some());
        // Again and again in the one place.
        let bottom = r.site.w.resource::<Edits>().bottom().unwrap();
        let mut low = now;
        for k in 0..40 {
            r.blast(Vec3::new(at.x + 0.2 * (k as f32).sin(), low + 0.05, at.z), 4.5);
            low = r.site.solid(at.x, at.z).expect("still ground");
            assert!(low > bottom, "{low}");
        }
        assert!(low < was - 3.0 && low < bottom + 2.6, "{was} to {low}, over {bottom}");
        r.alike(at, 4.0);
    }

    #[test]
    fn a_blast_by_a_wall_goes_through_it_and_leaves_the_floor() {
        let mut r = range(maze_site());
        // Every wall of the cell the player's in, knee high to over their
        // head: whichever's near (a gap in them, or one further on, isn't).
        let eye = r.site.w.resource::<crate::player::Player>().pos;
        let from = eye.with_y(1.2);
        let mut walls = 0;
        for k in 0..6 {
            let dir = Quat::from_rotation_y((k as f32 + 0.5) * std::f32::consts::FRAC_PI_3) * Vec3::X;
            let from = from.with_y(0.4 + 0.3 * k as f32);
            let wall = from + dir * 20.0 * r.reach(from, from + dir * 20.0);
            if wall.distance(from) > 8.0 {
                continue;
            }
            walls += 1;
            assert!(r.blast(wall - dir * 0.05, 4.5), "wall {k}, {} up", from.y);
            assert!(r.reach(from, wall + dir * 1.0) > 0.99, "through wall {k}, {} up", from.y);
            assert!(r.site.solid(wall.x - dir.x * 2.0, wall.z - dir.z * 2.0).is_some());
        }
        assert!(walls >= 3, "{walls}");
        // The floor, blown up, goes nowhere to fall to.
        let floor = r.site.solid(from.x, from.z);
        let ground = Vec3::new(from.x, floor.unwrap_or(0.0), from.z);
        for _ in 0..5 {
            r.blast(ground + Vec3::Y * 0.05, 4.5);
        }
        assert!(r.site.solid(from.x, from.z).is_some_and(|y| y > -0.05), "{:?}", r.site.solid(from.x, from.z));
    }

    #[test]
    fn nothing_breaks_with_it_turned_off_and_only_what_may() {
        let mut r = terrain();
        let at = r.site.aim();
        let whole = r.solids();
        r.site.w.resource_mut::<PlayerSettings>().destruction = false;
        assert!(!r.blast(at, 4.5));
        assert_eq!(r.solids(), whole);
        // The ground kept, and a wall on it not.
        let mut s = r.site.w.resource_mut::<PlayerSettings>();
        (s.destruction, s.break_ground) = (true, false);
        assert!(!r.blast(at, 4.5));
        assert_eq!(r.solids(), whole);
        let plan = Plan { kind: Addition::Wall, base: at, yaw: 0.3, tilt: Quat::IDENTITY, size: Vec3::new(4.0, 3.0, 0.3), thick: 0.3, mat: Mat::Brick };
        r.put_up(plan);
        let out = plan.rot() * Vec3::Z;
        let face = plan.middle() + out * 0.2;
        assert!(r.blast(face, 4.5));
        assert!(r.reach(plan.middle() + out, plan.middle() - out) > 0.99, "through the wall");
        // The other way about.
        let mut s = r.site.w.resource_mut::<PlayerSettings>();
        (s.break_ground, s.break_built) = (true, false);
        let was = r.solids().len();
        assert!(!r.blast(plan.middle() + plan.rot() * Vec3::X * 1.95 + out * 0.2, 1.0), "a whole wall");
        assert_eq!(r.solids().len(), was);
        // And bitten as it is, it's taken down whole: nothing of it's left.
        r.site.w.resource_mut::<PlayerSettings>().break_ground = false;
        let root = r.site.w.query_filtered::<Entity, With<crate::spawn::Spawned>>().iter(&r.site.w).next().expect("the wall");
        r.site.w.entity_mut(root).despawn();
        r.site.frames(2);
        r.site.w.run_system(r.work).unwrap();
        assert_eq!(r.solids(), whole);
        r.alike(at, 3.0);
    }

    #[test]
    fn what_is_shot_from_under_falls() {
        let mut r = proving_ground();
        let at = r.site.aim();
        let floor = r.site.solid(at.x, at.z).unwrap();
        let plan = Plan { kind: Addition::Pillar, base: at.with_y(floor), yaw: 0.0, tilt: Quat::IDENTITY, size: Vec3::new(0.8, 6.0, 0.8), thick: 0.3, mat: Mat::Stone };
        r.put_up(plan);
        assert!((r.site.solid(at.x, at.z).unwrap() - floor - 6.0).abs() < 0.05);
        let foot = at.with_y(floor + 1.0) + Vec3::Z * 0.45;
        assert!(r.blast(foot, 4.5));
        // (Its stump's left, and what it was held up by is gone.)
        let top = r.site.solid(at.x, at.z).unwrap();
        assert!(top < floor + 1.0, "{top}");
        let scraps: Vec<Entity> = r.site.w.query_filtered::<Entity, With<Debris>>().iter(&r.site.w).collect();
        assert!(scraps.len() > 3, "{} lumps", scraps.len());
        // (With those out of the way, all that's drawn is what's solid.)
        scraps.into_iter().for_each(|e| {
            r.site.w.despawn(e);
        });
        r.alike(at, 1.5);
        // Not so, with that turned off.
        let mut r = proving_ground();
        r.site.w.resource_mut::<PlayerSettings>().collapse = false;
        r.put_up(plan);
        assert!(r.blast(foot, 4.5));
        assert!(r.site.solid(at.x, at.z).unwrap() > floor + 5.9);
    }

    #[test]
    fn a_doorway_is_cut_in_a_wall_down_to_the_floor_and_put_back() {
        let mut r = proving_ground();
        let at = r.site.aim();
        let (eye, facing) = {
            let p = r.site.w.resource::<crate::player::Player>();
            (p.eye(), p.frame.facing(p.yaw))
        };
        let floor = r.site.solid(at.x, at.z).unwrap();
        // (A wall square on to the player, the crosshair about its foot.)
        let ahead = Vec3::new(eye.x, floor, eye.z) + facing * 4.0;
        let plan = Plan { kind: Addition::Wall, base: ahead, yaw: (-facing.x).atan2(-facing.z), tilt: Quat::IDENTITY, size: Vec3::new(5.0, 3.0, 0.4), thick: 0.4, mat: Mat::Brick };
        r.put_up(plan);
        let whole = r.solids();
        let mut s = r.site.w.resource_mut::<SpawnSettings>();
        (s.hole, s.opening, s.through) = (Hole::Block, Vec3::new(1.2, 2.1, 1.0), true);
        assert_eq!(r.site.ask(Spawnable::Cut), None);
        let beyond = |y: f32, off: f32| {
            let side = facing.cross(Vec3::Y) * off;
            (ahead.with_y(floor + y) + side - facing * 1.5, ahead.with_y(floor + y) + side + facing * 1.5)
        };
        for (y, off, open) in [(0.01, 0.0, true), (0.3, 0.5, true), (2.0, 0.0, true), (2.3, 0.0, false), (1.0, 0.8, false)] {
            let (a, b) = beyond(y, off);
            assert_eq!(r.reach(a, b) > 0.99, open, "{y} up, {off} across");
        }
        assert_eq!(r.site.solid(ahead.x, ahead.z).map(|y| y > floor + 2.9), Some(true), "whole over it");
        // (The floor under it isn't touched.)
        assert!(r.solids().iter().filter(|t| whole.binary_search(t).is_err()).flatten().all(|p| f32::from_bits(p[1]) > floor - 1e-3));
        r.site.take_back();
        assert_eq!(r.solids(), whole);
    }

    /// How long a crater takes (as this is built): the first about a place,
    /// and those after. `cargo test -- --ignored --nocapture how_long_a_crater`
    #[test]
    #[ignore = "a measurement"]
    fn how_long_a_crater_takes() {
        for (name, mut r) in [("terrain", terrain()), ("proving ground", proving_ground())] {
            let at = r.site.aim();
            let mut times = Vec::new();
            for k in 0..30 {
                let a = k as f32 * 2.4;
                let spot = at + Vec3::new(a.cos(), 0.0, a.sin()) * (0.25 * k as f32);
                let Some(y) = r.site.solid(spot.x, spot.z) else { continue };
                r.site.w.resource_mut::<Wounds>().blast(spot.with_y(y + 0.05), 4.5);
                let start = std::time::Instant::now();
                r.site.w.run_system(r.work).unwrap();
                times.push(start.elapsed().as_secs_f32() * 1000.0);
            }
            println!("{name}: {:?} ms", times.iter().map(|t| (t * 10.0).round() / 10.0).collect::<Vec<_>>());
        }
    }
}
