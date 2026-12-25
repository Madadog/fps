//! 3D models standing in for the sprites: the creatures and the weapons,
//! switched on and off with M or the switch in the menu (on to start with).
//! They're built in code from a few flat-shaded primitives in the sprites'
//! colours (red for enemies, blue for allies) and animated by moving their
//! parts. Walkers walk, reach out when they give chase and swing when they
//! hit; flies spin their rings and keep an eye on what they're after;
//! centipedes' segments follow the head, their legs rippling down the body,
//! their fangs spreading as a bite winds up and snapping shut as it falls;
//! ghosts float, grey whichever side they're on, their tails swaying; the
//! gun bobs, kicks and flashes; the javelin is held up at the side, and out
//! ahead while riding one; the other guns and launchers likewise, each with
//! a part that moves as it fires; the sword swings across, the bow's string
//! draws back with the arrow on it (arrows are always models); all are held
//! in a grey fist, its forearm reaching in from the bottom right, as in the
//! sprites (a sword's and a hammer's handle across it, as a hand with a
//! thumb holds one; the bow in the left fist, the right drawing it). Those
//! with a clip are reloaded in front of the eye, the left hand at work
//! ([`reload_pose`]: a magazine out and a new one in, shells fed in, a cell
//! changed, a rocket slid in, a grenade loaded); in third person the body's
//! left hand goes to the weapon, tipped over to it. Brutes plod, stamp and put their heads down to charge; bombers
//! scurry and swell as their fuses burn; spitters' necks stretch as they
//! spit; hoppers fold their great legs and trail them in the air; statues
//! only ever change how they stand when no one's looking; turtles pull in
//! their heads and legs, sheep put their heads down to graze, pigeons step
//! along bobbing their heads, bend right down to peck at the ground, and
//! flap. A stalker's parts are as many as it has pieces of leg
//! ([`stalker_joints`], the meshes one for each length a piece comes in):
//! its feet stay where they're put on what it's on (a wall as well) and
//! step, a few at a time, once it's gone far enough from them, each leg
//! bent to reach its foot ([`bend_leg`]), and its upper body, a walker's
//! (or a spider's: other meshes on the same parts, [`ARACHNID_JOINTS`]),
//! turns on the legs to what it's after; a leg striking is drawn back and
//! driven at who it's for; onto another surface, it's turned to stand out
//! of it over a moment, not at once; its fangs (its side's colour, dark)
//! spread as it winds up a bite. Winding up a blow, they draw back (arms over the head,
//! fists raised, rearing up). Hit, they flash and flinch from where it
//! landed: the part it landed on turns away from it about its joint, those
//! it hangs from less and less (a walker shot in the head throws its head
//! back, the body after it a little; hit in the shoulder, the body twists
//! that side away; in the shin, that leg's kicked back), the whole body
//! rocks on its feet (one that floats is knocked along), all sprung back
//! over about a third of a second; a centipede's segment hit is knocked
//! aside, those next to it less. Killed by a blow that
//! doesn't tear them apart ([`crate::enemies::GIBS`]), they fall limp, a
//! ragdoll ([`crate::ragdoll`]); else they fly apart:
//! each part a piece flung off, bouncing off what it hits
//! ([`crate::effects::Debris`]); a bomber's ball, a turtle's shell and a
//! centipede's segments broken into chunks ([`Shape::shatter`]). Javelins
//! in flight or stuck in things are always models, and so are the weapons
//! creatures carry: in a walker's hand (raised at what it shoots at; a bow
//! held up in its left, drawn with its right; a sword or a hammer up ahead,
//! drawn back over its shoulder and brought down), under a fly, beside a
//! ghost. (Energy balls are always their sprites: a ball
//! looks the same from anywhere.)
//!
//! A creature's model is posed only while it's in the main camera's view
//! (a padded sphere round it tested against the view's frustum), and, far
//! off, only on the frames it thinks; each pose catches up the time since
//! the last. Killing one, and its hurt flash coming or going, are seen to
//! whatever.
//!
//! In third person the player is a walker too, in the grey of the gun
//! sprite's hand and holding the weapon. It stands about, walks and runs,
//! blending between them with its speed; leans into turns, speeding up and
//! braking; jumps, falls, dashes and hovers; raises the gun to shoot, the
//! bow to draw it and the sword across the swing, follows through throwing
//! the javelin and lunges along it riding it. On
//! the surfboard (seen in first person too, looking down) it rides side-on,
//! crouching as the hover pushes, leaning into its turns. Under the hang
//! glider (seen in first person too) it lies along it.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::camera::primitives::Aabb;
use bevy::prelude::*;

use crate::build::MeshBuf;
use crate::collision::CollisionWorld;
use crate::combat::{Combat, Weapon, WeaponSet};
use crate::effects::Gibs;
use crate::physics::Physics;
use crate::enemies::{Act, Brain, COLORS, Creature, CreatureSprite, FUSE, Flinch, Plan, SEGMENT, Species};
use crate::energy::PlayerEnergy;
use crate::gravity::Grip;
use crate::bow::Bow;
use crate::javelin::{LEAD, Quiver};
use crate::sword::{self, Swing};
use crate::player::{EYE, gee, HALF, MoveMode, Player, RADIUS};
use crate::{GameState, MainCamera, PlayerSettings};

pub struct ModelPlugin;

/// The models posed (the player's body among them).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct AvatarSet;

/// Where the body's left hand is this frame in third person (none: not
/// shown), for the grappling hook's rope to start from.
#[derive(Resource, Default)]
pub struct AvatarHand(pub Option<Vec3>);

/// Cameras besides the main one looking on (a scripted run's: see
/// [`crate::debug`]; and, with `warps`, those looking through warps: see
/// [`crate::warp_view`]). With any, the player's body is posed and shown for
/// them even when the main view is first person: its parts are on
/// [`BODY_LAYER`], which the main camera takes in only while the body's to
/// be seen from it (`main_sees`, kept as the body's posed).
#[derive(Resource, Default)]
pub struct Onlookers {
    pub any: bool,
    pub main_sees: bool,
    pub warps: bool,
}

/// The render layers of the player's body and of what's hung in front of
/// the main camera's eye, while there are [`Onlookers`].
pub const BODY_LAYER: usize = 2;
pub const FIRST_LAYER: usize = 3;

impl Plugin for ModelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FirstPersonHand>()
            .init_resource::<AvatarHand>()
            .init_resource::<Onlookers>()
            .add_systems(Startup, load)
            .add_systems(PostStartup, (spawn_gun, spawn_javelin, spawn_arm, spawn_avatar))
            .add_systems(
                Update,
                (
                    (rig_new_creatures, switch, animate_creatures, hold_weapons).chain(),
                    (sway, animate_gun, animate_javelin, animate_arm, animate_avatar).chain(),
                )
                    .chain()
                    .in_set(AvatarSet)
                    .after(crate::props::PhysicsSet)
                    .after(WeaponSet),
            );
    }
}

// ---------------------------------------------------------------------------
// Meshes

/// A flat-shaded, vertex-coloured mesh in the making.
#[derive(Default, Clone)]
pub(crate) struct Shape(MeshBuf);

impl Shape {
    /// What `buf` draws, as a shape.
    pub(crate) fn of(buf: MeshBuf) -> Shape {
        Shape(buf)
    }

    /// A triangle facing away from `inside`.
    pub(crate) fn tri(&mut self, a: Vec3, mut b: Vec3, mut c: Vec3, inside: Vec3, color: Color) {
        let mut n = (b - a).cross(c - a);
        if n.dot(a - inside) < 0.0 {
            std::mem::swap(&mut b, &mut c);
            n = -n;
        }
        let n = n.normalize_or_zero().to_array();
        let rgba = color.to_linear().to_f32_array();
        let base = self.0.positions.len() as u32;
        for p in [a, b, c] {
            self.0.positions.push(p.to_array());
            self.0.normals.push(n);
            self.0.uvs.push([0.0, 0.0]);
            self.0.colors.push(rgba);
        }
        self.0.indices.extend([base, base + 1, base + 2]);
    }

    pub(crate) fn quad(&mut self, q: [Vec3; 4], inside: Vec3, color: Color) {
        self.tri(q[0], q[1], q[2], inside, color);
        self.tri(q[0], q[2], q[3], inside, color);
    }

    /// A box around `c` with half extents `h`, turned by `rot`.
    pub(crate) fn cuboid(&mut self, c: Vec3, h: Vec3, rot: Quat, color: Color) {
        let p = |x: f32, y: f32, z: f32| c + rot * (h * Vec3::new(x, y, z));
        for (a, b) in [(Vec3::X, Vec3::Y), (Vec3::Y, Vec3::Z), (Vec3::Z, Vec3::X)] {
            let n = a.cross(b);
            for s in [-1.0, 1.0] {
                let f = |u: f32, v: f32| {
                    let q = n * s + a * u + b * v;
                    p(q.x, q.y, q.z)
                };
                self.quad([f(-1.0, -1.0), f(1.0, -1.0), f(1.0, 1.0), f(-1.0, 1.0)], c, color);
            }
        }
    }

    /// A prism from `a` to `b`, `sides` sided, its radius going from `ra`
    /// to `rb`.
    pub(crate) fn tube(&mut self, a: Vec3, b: Vec3, (ra, rb): (f32, f32), sides: usize, color: Color) {
        let Some(d) = (b - a).try_normalize() else { return };
        let side = (if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).cross(d).normalize();
        let up = d.cross(side);
        let ring = |c: Vec3, r: f32| -> Vec<Vec3> {
            (0..sides)
                .map(|k| {
                    let t = TAU * (k as f32 + 0.5) / sides as f32;
                    c + (side * t.cos() + up * t.sin()) * r
                })
                .collect()
        };
        let (ea, eb) = (ring(a, ra), ring(b, rb));
        let mid = (a + b) * 0.5;
        for k in 0..sides {
            let j = (k + 1) % sides;
            self.quad([ea[k], ea[j], eb[j], eb[k]], mid, color);
        }
        for k in 1..sides - 1 {
            self.tri(ea[0], ea[k], ea[k + 1], mid, color);
            self.tri(eb[0], eb[k], eb[k + 1], mid, color);
        }
    }

    /// A faceted ball (an icosahedron split `detail` times) with radii `r`.
    pub(crate) fn ball(&mut self, c: Vec3, r: Vec3, detail: u32, color: Color) {
        let t = (1.0 + 5f32.sqrt()) / 2.0;
        let mut verts: Vec<Vec3> = [
            (-1.0, t, 0.0),
            (1.0, t, 0.0),
            (-1.0, -t, 0.0),
            (1.0, -t, 0.0),
            (0.0, -1.0, t),
            (0.0, 1.0, t),
            (0.0, -1.0, -t),
            (0.0, 1.0, -t),
            (t, 0.0, -1.0),
            (t, 0.0, 1.0),
            (-t, 0.0, -1.0),
            (-t, 0.0, 1.0),
        ]
        .into_iter()
        .map(|(x, y, z)| Vec3::new(x, y, z).normalize())
        .collect();
        let mut faces: Vec<[usize; 3]> = vec![
            [0, 11, 5],
            [0, 5, 1],
            [0, 1, 7],
            [0, 7, 10],
            [0, 10, 11],
            [1, 5, 9],
            [5, 11, 4],
            [11, 10, 2],
            [10, 7, 6],
            [7, 1, 8],
            [3, 9, 4],
            [3, 4, 2],
            [3, 2, 6],
            [3, 6, 8],
            [3, 8, 9],
            [4, 9, 5],
            [2, 4, 11],
            [6, 2, 10],
            [8, 6, 7],
            [9, 8, 1],
        ];
        for _ in 0..detail {
            let mut split = Vec::with_capacity(faces.len() * 4);
            let mut mid = std::collections::HashMap::new();
            let mut middle = |a: usize, b: usize, verts: &mut Vec<Vec3>| {
                *mid.entry((a.min(b), a.max(b))).or_insert_with(|| {
                    verts.push((verts[a] + verts[b]).normalize());
                    verts.len() - 1
                })
            };
            for [a, b, c] in faces {
                let (ab, bc, ca) = (middle(a, b, &mut verts), middle(b, c, &mut verts), middle(c, a, &mut verts));
                split.extend([[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]);
            }
            faces = split;
        }
        for [a, b, d] in faces {
            self.tri(c + verts[a] * r, c + verts[b] * r, c + verts[d] * r, c, color);
        }
    }

    /// A ring round the axis `rot·Y` through `c`.
    pub(crate) fn ring(&mut self, c: Vec3, rot: Quat, (major, minor): (f32, f32), (segments, sides): (usize, usize), color: Color) {
        let at = |i: usize, j: usize| {
            let (u, v) = (TAU * i as f32 / segments as f32, TAU * j as f32 / sides as f32);
            let out = Vec3::new(u.cos(), 0.0, u.sin());
            c + rot * (out * (major + minor * v.cos()) + Vec3::Y * (minor * v.sin()))
        };
        for i in 0..segments {
            let u = TAU * (i as f32 + 0.5) / segments as f32;
            let inside = c + rot * (Vec3::new(u.cos(), 0.0, u.sin()) * major);
            for j in 0..sides {
                self.quad([at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], inside, color);
            }
        }
    }

    /// A flat star facing +z: `points` points from radius `inner` to `outer`.
    fn star(&mut self, points: usize, inner: f32, outer: f32, color: Color) {
        let at = |k: usize| {
            let t = PI * k as f32 / points as f32;
            let r = if k.is_multiple_of(2) { outer } else { inner };
            Vec3::new(t.cos() * r, t.sin() * r, 0.0)
        };
        for k in 0..2 * points {
            self.tri(Vec3::ZERO, at(k), at(k + 1), Vec3::NEG_Z, color);
        }
    }

    pub(crate) fn mesh(self) -> Mesh {
        into_mesh(self.0)
    }

    /// The same, turned inside out: seen from inside (a cabin's lining).
    pub(crate) fn inside_out(mut self) -> Shape {
        for t in self.0.indices.chunks_mut(3) {
            t.swap(1, 2);
        }
        for n in &mut self.0.normals {
            *n = (-Vec3::from_array(*n)).to_array();
        }
        self
    }

    /// Only what's on the side of the plane through `at` that `n` points
    /// away from: triangles across it are cut along it. (Those lying in it
    /// are kept if they face the way `n` points: so of two clips either side
    /// of a plane, one keeps each.)
    pub(crate) fn clip(self, at: Vec3, n: Vec3) -> Shape {
        let m = self.0;
        let mut out = Shape::default();
        for t in m.indices.chunks(3) {
            let pts = [0, 1, 2].map(|k| Vec3::from_array(m.positions[t[k] as usize]));
            let d = pts.map(|p| (p - at).dot(n));
            if d == [0.0; 3] && Vec3::from_array(m.normals[t[0] as usize]).dot(n) <= 0.0 {
                continue;
            }
            let mut poly = Vec::new();
            for k in 0..3 {
                let j = (k + 1) % 3;
                if d[k] <= 0.0 {
                    poly.push(pts[k]);
                }
                if (d[k] <= 0.0) != (d[j] <= 0.0) {
                    poly.push(pts[k].lerp(pts[j], d[k] / (d[k] - d[j])));
                }
            }
            let (normal, color) = (m.normals[t[0] as usize], m.colors[t[0] as usize]);
            for k in 1..poly.len().saturating_sub(1) {
                // (Not the slivers left where a corner lay all but on the
                // plane: facing any way, they'd lie over what's beside them.)
                if (poly[k] - poly[0]).cross(poly[k + 1] - poly[0]).length_squared() < 1e-12 {
                    continue;
                }
                let base = out.0.positions.len() as u32;
                for p in [poly[0], poly[k], poly[k + 1]] {
                    out.0.positions.push(p.to_array());
                    out.0.normals.push(normal);
                    out.0.uvs.push([0.0, 0.0]);
                    out.0.colors.push(color);
                }
                out.0.indices.extend([base, base + 1, base + 2]);
            }
        }
        out
    }

    /// As [`Shape::clip`], closed over where it's cut: the cut's outline
    /// (round all that was cut there) filled in, in `color`, so what's left
    /// looks solid.
    pub(crate) fn clip_closed(self, at: Vec3, n: Vec3, color: Color) -> Shape {
        let mut out = self.clone().clip(at, n);
        // Where the triangles crossed the plane.
        let m = &self.0;
        let mut cut: Vec<Vec3> = Vec::new();
        for t in m.indices.chunks(3) {
            let pts = [0, 1, 2].map(|k| Vec3::from_array(m.positions[t[k] as usize]));
            let d = pts.map(|p| (p - at).dot(n));
            for k in 0..3 {
                let j = (k + 1) % 3;
                if (d[k] <= 0.0) != (d[j] <= 0.0) {
                    cut.push(pts[k].lerp(pts[j], d[k] / (d[k] - d[j])));
                }
            }
        }
        if cut.len() < 3 {
            return out;
        }
        // Round their outline (a convex hull, in the plane), fanned from
        // the middle.
        let u = n.any_orthonormal_vector();
        let v = n.cross(u);
        let mut flat: Vec<(Vec2, Vec3)> = cut.iter().map(|p| (Vec2::new((*p - at).dot(u), (*p - at).dot(v)), *p)).collect();
        flat.sort_by(|a, b| a.0.x.total_cmp(&b.0.x).then(a.0.y.total_cmp(&b.0.y)));
        let turn = |o: Vec2, a: Vec2, b: Vec2| (a - o).perp_dot(b - o);
        let mut hull: Vec<(Vec2, Vec3)> = Vec::new();
        for pass in 0..2 {
            let start = hull.len();
            let order: Vec<&(Vec2, Vec3)> = if pass == 0 { flat.iter().collect() } else { flat.iter().rev().collect() };
            for p in order {
                while hull.len() >= start + 2 && turn(hull[hull.len() - 2].0, hull[hull.len() - 1].0, p.0) <= 1e-7 {
                    hull.pop();
                }
                hull.push(*p);
            }
            hull.pop();
        }
        if hull.len() < 3 {
            return out;
        }
        let middle = hull.iter().map(|h| h.1).sum::<Vec3>() / hull.len() as f32;
        for k in 0..hull.len() {
            out.tri(middle, hull[k].1, hull[(k + 1) % hull.len()].1, middle - n, color);
        }
        out
    }

    /// Broken into `pieces` chunks, each closed over where it was broken
    /// (in `inner`): the parts of it nearest each of so many points
    /// scattered through it (`seed` says where). Each with its middle and
    /// how far it reaches from there along each axis.
    pub(crate) fn shatter(&self, pieces: usize, seed: u64, inner: Color) -> Vec<(Shape, Vec3, Vec3)> {
        let points: Vec<Vec3> = self.0.positions.iter().map(|p| Vec3::from_array(*p)).collect();
        let (lo, hi) = points.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        let (middle, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
        let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut rand = || {
            state ^= state >> 29;
            state = state.wrapping_mul(0xBF58_476D_1CE4_E5B9);
            state ^= state >> 32;
            (state >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
        };
        // Spread through the shape (within the ball in its bounds).
        let mut seeds = Vec::with_capacity(pieces);
        while seeds.len() < pieces {
            let p = Vec3::new(rand(), rand(), rand());
            if p.length_squared() <= 0.8 {
                seeds.push(middle + p * half * 0.85);
            }
        }
        let mut out = Vec::new();
        for (i, s) in seeds.iter().enumerate() {
            let mut piece = self.clone();
            for (j, o) in seeds.iter().enumerate() {
                if i != j {
                    piece = piece.clip_closed((*s + *o) * 0.5, (*o - *s).normalize_or(Vec3::X), inner);
                }
            }
            if piece.0.positions.is_empty() {
                continue;
            }
            let ps = piece.0.positions.iter().map(|p| Vec3::from_array(*p));
            let (lo, hi) = ps.fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), p| (lo.min(p), hi.max(p)));
            out.push((piece, (lo + hi) * 0.5, (hi - lo) * 0.5));
        }
        out
    }

    /// The same, textured as the world's own surfaces are where it is (it's
    /// in the world's frame): each corner by where it is and which way its
    /// face looks ([`crate::procedural::mesh::world_uv`]). A piece cut from
    /// something of the world's then looks as that did, its cuts too.
    pub(crate) fn textured_as_the_world(mut self) -> Shape {
        for (uv, (p, n)) in self.0.uvs.iter_mut().zip(self.0.positions.iter().zip(&self.0.normals)) {
            *uv = crate::procedural::mesh::world_uv(Vec3::from_array(*p), Vec3::from_array(*n).normalize_or(Vec3::Y));
        }
        self
    }

    /// The same, moved by `by`.
    pub(crate) fn moved(mut self, by: Vec3) -> Shape {
        for p in &mut self.0.positions {
            *p = (Vec3::from_array(*p) + by).to_array();
        }
        self
    }

    /// The same, turned by `rot` about the origin.
    pub(crate) fn turned(mut self, rot: Quat) -> Shape {
        for p in self.0.positions.iter_mut().chain(&mut self.0.normals) {
            *p = (rot * Vec3::from_array(*p)).to_array();
        }
        self
    }

    /// The same, all in `color`.
    pub(crate) fn coloured(mut self, color: Color) -> Shape {
        let rgba = color.to_linear().to_f32_array();
        self.0.colors.fill(rgba);
        self
    }

    /// Nothing to it.
    pub(crate) fn is_empty(&self) -> bool {
        self.0.indices.is_empty()
    }

    /// Its middle and how far it reaches from there along each axis (none:
    /// it's empty).
    pub(crate) fn bounds(&self) -> Option<(Vec3, Vec3)> {
        let mut ps = self.0.positions.iter().map(|p| Vec3::from_array(*p));
        let first = ps.next()?;
        let (lo, hi) = ps.fold((first, first), |(lo, hi), p| (lo.min(p), hi.max(p)));
        Some(((lo + hi) * 0.5, (hi - lo) * 0.5))
    }

    /// Add `other`'s triangles to these.
    pub(crate) fn append(&mut self, other: Shape) {
        let base = self.0.positions.len() as u32;
        let o = other.0;
        self.0.positions.extend(o.positions);
        self.0.normals.extend(o.normals);
        self.0.uvs.extend(o.uvs);
        self.0.colors.extend(o.colors);
        self.0.indices.extend(o.indices.into_iter().map(|i| i + base));
    }

    /// Its triangles.
    pub(crate) fn triangles(&self) -> Vec<[Vec3; 3]> {
        self.0.indices.chunks(3).map(|t| [0, 1, 2].map(|k| Vec3::from_array(self.0.positions[t[k] as usize]))).collect()
    }
}

/// A mesh as it's drawn, from one built by the worlds' crate's builders
/// (or by [`Shape`]'s).
pub(crate) fn into_mesh(buf: MeshBuf) -> Mesh {
    let lightmapped = buf.lightmapped();
    let mesh = Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, buf.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, buf.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, buf.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, buf.colors)
        .with_inserted_indices(bevy::mesh::Indices::U32(buf.indices));
    if lightmapped { mesh.with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, buf.uv1) } else { mesh }
}

/// A mesh of two things side by side (a pair of eyes), as two: what's left
/// of its middle (x = 0) and what's right of it, each with where its middle
/// is and how far it reaches from there. None if it isn't made that way, or
/// is all on one side.
fn halves(mesh: &Mesh) -> Option<[(Mesh, Vec3, Vec3); 2]> {
    use bevy::mesh::{Indices, VertexAttributeValues as Values};
    let Some(Values::Float32x3(positions)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { return None };
    let Some(Values::Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else { return None };
    let Some(Values::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else { return None };
    let Some(Values::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) else { return None };
    let Some(Indices::U32(indices)) = mesh.indices() else { return None };
    let mut sides = [MeshBuf::default(), MeshBuf::default()];
    let mut moved = [std::collections::HashMap::new(), std::collections::HashMap::new()];
    for t in indices.chunks(3) {
        let side = (t.iter().map(|i| positions[*i as usize][0]).sum::<f32>() > 0.0) as usize;
        let buf = &mut sides[side];
        for i in t {
            let k = *moved[side].entry(*i).or_insert_with(|| {
                let i = *i as usize;
                buf.positions.push(positions[i]);
                buf.normals.push(normals[i]);
                buf.uvs.push(uvs[i]);
                buf.colors.push(colors[i]);
                buf.positions.len() as u32 - 1
            });
            buf.indices.push(k);
        }
    }
    if sides.iter().any(|s| s.indices.is_empty()) {
        return None;
    }
    Some(sides.map(|buf| {
        let (lo, hi) = buf.positions.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), p| (lo.min(Vec3::from_array(*p)), hi.max(Vec3::from_array(*p))));
        (into_mesh(buf), (lo + hi) * 0.5, (hi - lo) * 0.5)
    }))
}

pub(crate) fn srgb(r: u8, g: u8, b: u8) -> Color {
    Color::srgb_u8(r, g, b)
}

/// One of the creatures' colours (of [`COLORS`]), as their sprites'.
fn side_color(colour: usize) -> Color {
    let [r, g, b] = COLORS[colour];
    srgb(r, g, b)
}

/// The grey of the hand holding the gun sprite: the player's colour.
fn grey() -> Color {
    srgb(95, 95, 95)
}

// ---------------------------------------------------------------------------
// Assets

/// Walker parts, in the order of [`ModelAssets::walker`].
mod walker {
    pub const PELVIS: usize = 0;
    pub const TORSO: usize = 1;
    pub const HEAD: usize = 2;
    pub const EYES: usize = 3;
    pub const ARMS: [usize; 2] = [4, 5];
    pub const FOREARMS: [usize; 2] = [6, 7];
    pub const THIGHS: [usize; 2] = [8, 9];
    pub const SHINS: [usize; 2] = [10, 11];
    pub const COUNT: usize = 12;
}

/// Fly parts, in the order of [`ModelAssets::fly`].
mod fly {
    pub const CORE: usize = 0;
    pub const PUPIL: usize = 1;
    pub const RINGS: [usize; 2] = [2, 3];
    pub const COUNT: usize = 4;
}

/// Where each part hangs off its parent, and which parent (index, or None
/// for the model's root).
type Joints = [(Option<usize>, Vec3)];

/// How far below the middle of a walker's body (the player's too) its hips
/// are, standing (m).
pub const HIPS: f32 = 0.18;

const WALKER_JOINTS: [(Option<usize>, Vec3); walker::COUNT] = [
    (None, Vec3::new(0.0, -HIPS, 0.0)),
    (Some(walker::PELVIS), Vec3::ZERO),
    (Some(walker::TORSO), Vec3::new(0.0, 0.44, 0.0)),
    (Some(walker::HEAD), Vec3::ZERO),
    (Some(walker::TORSO), Vec3::new(-0.09, 0.38, 0.0)),
    (Some(walker::TORSO), Vec3::new(0.09, 0.38, 0.0)),
    (Some(walker::ARMS[0]), Vec3::new(0.0, -0.3, 0.0)),
    (Some(walker::ARMS[1]), Vec3::new(0.0, -0.3, 0.0)),
    (Some(walker::PELVIS), Vec3::new(-0.1, 0.0, 0.0)),
    (Some(walker::PELVIS), Vec3::new(0.1, 0.0, 0.0)),
    (Some(walker::THIGHS[0]), Vec3::new(0.0, -0.34, 0.0)),
    (Some(walker::THIGHS[1]), Vec3::new(0.0, -0.34, 0.0)),
];

const FLY_JOINTS: [(Option<usize>, Vec3); fly::COUNT] =
    [(None, Vec3::ZERO), (Some(fly::CORE), Vec3::new(0.0, 0.0, -0.15)), (None, Vec3::ZERO), (None, Vec3::ZERO)];

/// Ghost parts, in the order of [`ModelAssets::ghost`].
mod ghost {
    pub const BODY: usize = 0;
    pub const TAIL: usize = 1;
    pub const COUNT: usize = 2;
}

const GHOST_JOINTS: [(Option<usize>, Vec3); ghost::COUNT] =
    [(None, Vec3::new(0.0, 0.2, 0.0)), (Some(ghost::BODY), Vec3::new(0.0, -0.62, 0.0))];

/// Centipede parts, in the order of [`ModelAssets::centipede`]: each segment
/// has a body (the first a head, with eyes) and a leg each side.
mod centipede {
    pub const HEAD: usize = 0;
    pub const EYES: usize = 1;
    pub const BODY: usize = 2;
    pub const LEG: usize = 3;
    /// Its fangs (left, right), each turning about where it meets the head
    /// ([`FANG_ROOT`], the right one's; the left's mirrored).
    pub const FANGS: [usize; 2] = [4, 5];
    pub const COUNT: usize = 6;
    pub const FANG_ROOT: bevy::math::Vec3 = bevy::math::Vec3::new(0.11, -0.07, -0.2);
    /// How far the fangs spread winding up a bite, and past shut they clamp
    /// as it falls (rad); how long the clamp takes to ease off (s).
    pub const FANG_OPEN: f32 = 0.75;
    pub const FANG_CLAMP: f32 = 0.32;
    pub const FANG_HOLD: f32 = 0.25;
    /// How long the head takes to settle back down after a bite (s), and
    /// how quickly what's drawn catches up going from one face to another
    /// (1/s).
    pub const SETTLE: f32 = 0.35;
    pub const SMOOTH: f32 = 12.0;
    /// A segment gone further than this at once (m) has gone through a
    /// warp, and is drawn where it is at once: more than any jump round an
    /// edge, or a frame's fall.
    pub const LEAP: f32 = 1.0;
    /// Lying limp, its legs wriggle on as it crawls, quicker (rad/s through
    /// the ripple) and further (rad each way).
    pub const WRIGGLE: (f32, f32) = (24.0, 0.6);
}

#[derive(Resource)]
pub(crate) struct ModelAssets {
    /// A ball 1 m round, for the blink's glow in the body's hand.
    orb: Handle<Mesh>,
    /// Per colour (of [`COLORS`]).
    walker: Vec<Vec<Handle<Mesh>>>,
    fly: Vec<Vec<Handle<Mesh>>>,
    centipede: Vec<Vec<Handle<Mesh>>>,
    /// Stalkers: the parts every one has and a leg's pieces by length
    /// ([`stalker_meshes`]), in white; and per colour, what they're made
    /// of.
    stalker: [Vec<Handle<Mesh>>; 3],
    stalker_legs: Vec<[Handle<Mesh>; 2]>,
    stalker_skin: Vec<Handle<StandardMaterial>>,
    /// Ghosts look the same on either side.
    ghost: Vec<Handle<Mesh>>,
    ghost_skin: Handle<StandardMaterial>,
    /// The rest (see [`kind_meshes`]): per species, then per colour (one
    /// only, for those that look the same on every side), their parts.
    kinds: Vec<Vec<Vec<Handle<Mesh>>>>,
    /// What the wildlife and the statues are made of: their own colours.
    wild: Handle<StandardMaterial>,
    /// The player's body: a walker in grey.
    player: Vec<Handle<Mesh>>,
    skin: Handle<StandardMaterial>,
    /// The muzzle flash of the gun in hand, which shows from any side.
    burst: Handle<Mesh>,
    /// Per side: lit, coloured by the meshes (they don't glow: their eyes
    /// do).
    body: Vec<Handle<StandardMaterial>>,
    /// Eyes: always bright; shut, on a corpse.
    glow: Handle<StandardMaterial>,
    pub(crate) shut: Handle<StandardMaterial>,
    /// Flashing after being shot.
    pub(crate) hurt: Handle<StandardMaterial>,
    /// The weapons held in a fist, in the order of [`ARMS`]: frame, moving
    /// part, glow; and the flash at a muzzle.
    arms: Vec<[Handle<Mesh>; 3]>,
    /// What's loaded into each (of [`ARMS`]) as it's reloaded, if anything
    /// (see [`loose_mesh`]).
    loose: Vec<Option<Handle<Mesh>>>,
    star: Handle<Mesh>,
    metal: Handle<StandardMaterial>,
    /// The railgun's and the gravity gun's glow.
    cold: Handle<StandardMaterial>,
    flash: Handle<StandardMaterial>,
    /// The surfboard, and what glows on it; the hang glider.
    board: [Handle<Mesh>; 2],
    glider: Handle<Mesh>,
    javelin: JavelinLook,
    /// The first-person fist and forearm (see [`arm_meshes`]).
    arm: [Handle<Mesh>; 2],
    /// What breaks into pieces (see [`shard_meshes`]).
    shards: std::collections::HashMap<(Species, usize, usize), Shards>,
    /// Each pair of eyes' mesh as two, an eye each ([`halves`]): what a pair
    /// is flung off as when its creature's torn apart.
    halves: std::collections::HashMap<AssetId<Mesh>, Shards>,
}

/// An arrow in flight, or stuck in something (always a model).
#[derive(Resource, Clone)]
pub struct ArrowLook {
    pub mesh: Handle<Mesh>,
    pub material: Handle<StandardMaterial>,
}

/// An arrow, its point at the origin and its shaft back along +z: a steel
/// head, a wooden shaft, red flights at the nock.
fn arrow_mesh() -> Mesh {
    let (steel, wood, red) = (srgb(200, 200, 205), srgb(172, 124, 72), srgb(226, 64, 70));
    let at = |z: f32| Vec3::new(0.0, 0.0, z);
    let mut a = Shape::default();
    a.tube(at(0.0), at(0.07), (0.001, 0.016), 5, steel);
    a.tube(at(0.065), at(0.75), (0.0065, 0.0065), 5, wood);
    for k in 0..3 {
        let turn = TAU * (k as f32 / 3.0 + 0.25);
        let out = Vec3::new(turn.cos(), turn.sin(), 0.0) * 0.03;
        a.quad([at(0.6), at(0.73), at(0.73) + out, at(0.64) + out], at(0.67) - out, red);
    }
    a.mesh()
}

/// The javelin: its grip at the origin, its tip [`LEAD`] along -z.
#[derive(Resource, Clone)]
pub struct JavelinLook {
    pub mesh: Handle<Mesh>,
    pub material: Handle<StandardMaterial>,
}

fn walker_meshes(skin: Color) -> Vec<Mesh> {
    let joint = skin.darker(0.08);
    let mut parts: Vec<Shape> = (0..walker::COUNT).map(|_| Shape::default()).collect();
    parts[walker::PELVIS].ball(Vec3::ZERO, Vec3::new(0.12, 0.07, 0.07), 1, joint);
    parts[walker::TORSO].tube(Vec3::ZERO, Vec3::new(0.0, 0.44, 0.0), (0.06, 0.055), 6, skin);
    parts[walker::TORSO].tube(Vec3::new(-0.1, 0.38, 0.0), Vec3::new(0.1, 0.38, 0.0), (0.045, 0.045), 6, skin);
    let head = &mut parts[walker::HEAD];
    head.tube(Vec3::ZERO, Vec3::new(0.0, 0.08, 0.0), (0.04, 0.04), 6, skin);
    head.ball(HEAD_AT, Vec3::splat(HEAD_ROUND), 1, skin);
    head.tube(Vec3::new(0.0, 0.5, 0.0), Vec3::new(0.0, 0.62, 0.0), (0.018, 0.014), 5, skin);
    head.ball(Vec3::new(0.0, 0.64, 0.0), Vec3::splat(0.035), 0, skin);
    for x in [-0.085, 0.085] {
        parts[walker::EYES].ball(Vec3::new(x, 0.3, -0.215), Vec3::new(0.045, 0.05, 0.03), 1, Color::WHITE);
    }
    for k in 0..2 {
        parts[walker::ARMS[k]].tube(Vec3::ZERO, Vec3::new(0.0, -0.3, 0.0), (0.05, 0.045), 6, skin);
        parts[walker::ARMS[k]].ball(Vec3::new(0.0, -0.3, 0.0), Vec3::splat(0.05), 0, joint);
        parts[walker::FOREARMS[k]].tube(Vec3::ZERO, Vec3::new(0.0, -0.26, 0.0), (0.045, 0.04), 6, skin);
        parts[walker::FOREARMS[k]].ball(Vec3::new(0.0, -0.3, 0.0), Vec3::splat(0.065), 1, skin);
        parts[walker::THIGHS[k]].tube(Vec3::ZERO, Vec3::new(0.0, -0.34, 0.0), (0.06, 0.05), 6, skin);
        parts[walker::THIGHS[k]].ball(Vec3::new(0.0, -0.34, 0.0), Vec3::splat(0.055), 0, joint);
        parts[walker::SHINS[k]].tube(Vec3::ZERO, Vec3::new(0.0, -0.3, 0.0), (0.05, 0.045), 6, skin);
        parts[walker::SHINS[k]].ball(FOOT, FOOT_SIZE, 1, joint);
    }
    parts.into_iter().map(Shape::mesh).collect()
}

fn fly_meshes(skin: Color) -> Vec<Mesh> {
    let mut parts: Vec<Shape> = (0..fly::COUNT).map(|_| Shape::default()).collect();
    let core = &mut parts[fly::CORE];
    core.ball(Vec3::ZERO, Vec3::splat(0.17), 1, skin);
    core.tube(Vec3::new(0.0, 0.15, 0.0), Vec3::new(0.0, 0.3, 0.02), (0.02, 0.014), 5, skin);
    core.ball(Vec3::new(0.0, 0.32, 0.025), Vec3::splat(0.035), 0, skin);
    parts[fly::PUPIL].ball(Vec3::ZERO, Vec3::new(0.075, 0.075, 0.035), 1, Color::WHITE);
    parts[fly::RINGS[0]].ring(Vec3::ZERO, Quat::IDENTITY, (0.36, 0.028), (24, 5), skin);
    parts[fly::RINGS[1]].ring(Vec3::ZERO, Quat::IDENTITY, (0.26, 0.022), (20, 5), skin);
    parts.into_iter().map(Shape::mesh).collect()
}

/// A ghost, as drawn: a round head on a body tapering down into a tail
/// that curls up to the side, light grey, with hollow black eyes and a
/// little mouth; the tail apart, to sway.
fn ghost_meshes() -> Vec<Mesh> {
    let (pale, black) = (srgb(231, 231, 231), srgb(10, 10, 12));
    let mut parts: Vec<Shape> = (0..ghost::COUNT).map(|_| Shape::default()).collect();
    let body = &mut parts[ghost::BODY];
    body.ball(Vec3::new(0.0, 0.12, 0.0), Vec3::new(0.32, 0.34, 0.29), 1, pale);
    body.tube(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, -0.62, 0.02), (0.3, 0.17), 8, pale);
    for x in [-0.12, 0.12] {
        body.ball(Vec3::new(x, 0.16, -0.255), Vec3::new(0.075, 0.065, 0.03), 1, black);
        body.ball(Vec3::new(x, 0.16, -0.275), Vec3::new(0.035, 0.03, 0.02), 0, pale);
    }
    body.ball(Vec3::new(0.0, -0.01, -0.27), Vec3::new(0.035, 0.03, 0.02), 0, black);
    let tail = &mut parts[ghost::TAIL];
    let (a, b, c, d) = (Vec3::ZERO, Vec3::new(0.06, -0.2, 0.0), Vec3::new(0.2, -0.33, 0.0), Vec3::new(0.33, -0.25, 0.0));
    tail.tube(a, b, (0.17, 0.12), 8, pale);
    tail.ball(b, Vec3::splat(0.12), 1, pale);
    tail.tube(b, c, (0.12, 0.07), 7, pale);
    tail.ball(c, Vec3::splat(0.07), 0, pale);
    tail.tube(c, d, (0.07, 0.02), 6, pale);
    parts.into_iter().map(Shape::mesh).collect()
}

/// A centipede's parts, facing -z, the middle of a segment at the origin
/// ([`SEGMENT`] off the floor): a head with jaws and feelers, its eyes, a
/// segment with a ridge along its back, and a leg reaching out to +x and
/// down to the floor (turned about for the other side).
fn centipede_meshes(skin: Color) -> Vec<Mesh> {
    centipede_shapes(skin).into_iter().map(Shape::mesh).collect()
}

fn centipede_shapes(skin: Color) -> Vec<Shape> {
    let dark = skin.darker(0.12);
    let mut parts: Vec<Shape> = (0..centipede::COUNT).map(|_| Shape::default()).collect();
    parts[centipede::HEAD].ball(Vec3::new(0.0, 0.0, -0.02), Vec3::new(0.25, 0.19, 0.27), 1, skin);
    for (k, x) in [-1.0f32, 1.0].into_iter().enumerate() {
        // Each fang from its root: out and forward, then hooking in to a
        // point (shut, the points just cross), a barb on its inside.
        let fang = &mut parts[centipede::FANGS[k]];
        let (bend, tip) = (Vec3::new(0.015 * x, -0.02, -0.13), Vec3::new(-0.075 * x, -0.03, -0.23));
        fang.ball(Vec3::ZERO, Vec3::splat(0.034), 0, dark);
        fang.tube(Vec3::ZERO, bend, (0.032, 0.026), 5, dark);
        fang.ball(bend, Vec3::splat(0.026), 0, dark);
        fang.tube(bend, tip, (0.026, 0.004), 5, dark.darker(0.08));
        fang.tube(bend * 0.6, bend * 0.6 + Vec3::new(-0.035 * x, -0.005, -0.02), (0.012, 0.003), 4, dark);
        let head = &mut parts[centipede::HEAD];
        head.tube(Vec3::new(0.08 * x, 0.14, -0.16), Vec3::new(0.2 * x, 0.42, -0.42), (0.015, 0.008), 4, skin);
        parts[centipede::EYES].ball(Vec3::new(0.11 * x, 0.07, -0.22), Vec3::new(0.05, 0.05, 0.035), 1, Color::WHITE);
    }
    let body = &mut parts[centipede::BODY];
    body.ball(Vec3::ZERO, Vec3::new(0.27, 0.2, 0.3), 1, skin);
    body.ball(Vec3::new(0.0, 0.12, 0.0), Vec3::new(0.13, 0.1, 0.24), 1, dark);
    let leg = &mut parts[centipede::LEG];
    let knee = Vec3::new(0.38, 0.08, 0.0);
    leg.tube(Vec3::new(0.18, 0.0, 0.0), knee, (0.035, 0.03), 5, dark);
    leg.ball(knee, Vec3::splat(0.035), 0, dark);
    leg.tube(knee, Vec3::new(0.46, -SEGMENT + 0.01, 0.0), (0.03, 0.015), 5, dark);
    parts
}

/// Brute parts.
mod brute {
    pub const BODY: usize = 0;
    pub const HEAD: usize = 1;
    pub const EYES: usize = 2;
    pub const ARMS: [usize; 2] = [3, 4];
    pub const LEGS: [usize; 2] = [5, 6];
}

const BRUTE_JOINTS: [(Option<usize>, Vec3); 7] = [
    (None, Vec3::new(0.0, 0.35, 0.0)),
    (Some(brute::BODY), Vec3::new(0.0, 0.72, -0.12)),
    (Some(brute::HEAD), Vec3::ZERO),
    (Some(brute::BODY), Vec3::new(-0.62, 0.42, 0.0)),
    (Some(brute::BODY), Vec3::new(0.62, 0.42, 0.0)),
    (None, Vec3::new(-0.26, -0.35, 0.0)),
    (None, Vec3::new(0.26, -0.35, 0.0)),
];

/// A brute: a great barrel of a body, a small horned head sunk between its
/// shoulders, arms down to fists by its knees, short thick legs.
fn brute_meshes(skin: Color) -> Vec<Mesh> {
    let dark = skin.darker(0.1);
    let mut p: Vec<Shape> = (0..7).map(|_| Shape::default()).collect();
    p[brute::BODY].ball(Vec3::new(0.0, 0.25, 0.0), Vec3::new(0.62, 0.5, 0.46), 1, skin);
    p[brute::BODY].ball(Vec3::new(0.0, -0.15, 0.03), Vec3::new(0.5, 0.45, 0.42), 1, skin);
    p[brute::HEAD].ball(Vec3::new(0.0, 0.18, 0.0), Vec3::splat(0.24), 1, skin);
    for x in [-1.0, 1.0] {
        let head = &mut p[brute::HEAD];
        head.tube(Vec3::new(0.16 * x, 0.3, 0.0), Vec3::new(0.34 * x, 0.42, -0.04), (0.06, 0.045), 5, dark);
        head.tube(Vec3::new(0.34 * x, 0.42, -0.04), Vec3::new(0.38 * x, 0.62, -0.1), (0.045, 0.01), 5, dark);
        p[brute::EYES].ball(Vec3::new(0.09 * x, 0.2, -0.215), Vec3::new(0.045, 0.035, 0.03), 1, Color::WHITE);
    }
    for k in 0..2 {
        p[brute::ARMS[k]].tube(Vec3::ZERO, Vec3::new(0.0, -0.8, 0.0), (0.17, 0.14), 6, skin);
        p[brute::ARMS[k]].ball(Vec3::new(0.0, -0.92, 0.0), Vec3::splat(0.23), 1, dark);
        p[brute::LEGS[k]].tube(Vec3::ZERO, Vec3::new(0.0, -0.42, 0.0), (0.18, 0.15), 6, skin);
        p[brute::LEGS[k]].ball(Vec3::new(0.0, -0.42, -0.06), Vec3::new(0.2, 0.08, 0.27), 1, dark);
    }
    p.into_iter().map(Shape::mesh).collect()
}

/// Bomber parts.
mod bomber {
    pub const BODY: usize = 0;
    pub const SPARK: usize = 1;
    pub const LEGS: [usize; 2] = [2, 3];
}

const BOMBER_JOINTS: [(Option<usize>, Vec3); 4] = [
    (None, Vec3::new(0.0, -0.4, 0.0)),
    (Some(bomber::BODY), Vec3::new(0.09, 0.5, 0.0)),
    (None, Vec3::new(-0.14, -0.68, 0.0)),
    (None, Vec3::new(0.14, -0.68, 0.0)),
];

/// A bomber: a ball with a scowl, a fuse out of the top with a spark on
/// it, and two little legs.
fn bomber_meshes(skin: Color) -> Vec<Mesh> {
    bomber_shapes(skin).into_iter().map(Shape::mesh).collect()
}

fn bomber_shapes(skin: Color) -> Vec<Shape> {
    let (dark, black) = (skin.darker(0.12), srgb(10, 10, 12));
    let mut p: Vec<Shape> = (0..4).map(|_| Shape::default()).collect();
    let body = &mut p[bomber::BODY];
    body.ball(Vec3::ZERO, Vec3::splat(0.38), 1, skin);
    body.tube(Vec3::new(0.0, 0.34, 0.0), Vec3::new(0.09, 0.5, 0.0), (0.03, 0.02), 5, dark);
    for x in [-1.0, 1.0] {
        body.ball(Vec3::new(0.14 * x, 0.06, -0.33), Vec3::new(0.08, 0.05, 0.04), 1, black);
        body.cuboid(Vec3::new(0.13 * x, 0.14, -0.34), Vec3::new(0.1, 0.02, 0.02), Quat::from_rotation_z(-0.5 * x), dark);
    }
    p[bomber::SPARK].ball(Vec3::ZERO, Vec3::splat(0.06), 1, Color::WHITE);
    for k in 0..2 {
        p[bomber::LEGS[k]].tube(Vec3::ZERO, Vec3::new(0.0, -0.13, 0.0), (0.05, 0.045), 5, dark);
        p[bomber::LEGS[k]].ball(Vec3::new(0.0, -0.14, -0.04), Vec3::new(0.07, 0.03, 0.1), 0, dark);
    }
    p
}

/// Spitter parts.
mod spitter {
    pub const BASE: usize = 0;
    pub const NECK: usize = 1;
    pub const EYES: usize = 2;
}

const SPITTER_JOINTS: [(Option<usize>, Vec3); 3] = [
    (None, Vec3::new(0.0, -0.85, 0.0)),
    (Some(spitter::BASE), Vec3::new(0.0, 0.42, 0.0)),
    (Some(spitter::BASE), Vec3::ZERO),
];

/// A spitter: a mound, a neck up out of it with an open mouth at the top,
/// and two eyes low on its front.
fn spitter_meshes(skin: Color) -> Vec<Mesh> {
    let (dark, black) = (skin.darker(0.12), srgb(10, 10, 12));
    let mut p: Vec<Shape> = (0..3).map(|_| Shape::default()).collect();
    let base = &mut p[spitter::BASE];
    base.ball(Vec3::ZERO, Vec3::new(0.62, 0.52, 0.62), 1, skin);
    for (x, z) in [(0.3, 0.35), (-0.38, 0.2), (0.05, -0.5), (-0.2, -0.3), (0.42, -0.1)] {
        let at = Vec3::new(x, 0.52 * (1.0 - (x * x + z * z) / 0.385f32).max(0.0).sqrt(), z);
        base.ball(at, Vec3::new(0.07, 0.03, 0.07), 0, dark);
    }
    let neck = &mut p[spitter::NECK];
    neck.tube(Vec3::ZERO, Vec3::new(0.0, 0.5, 0.0), (0.26, 0.21), 8, skin);
    neck.ring(Vec3::new(0.0, 0.5, 0.0), Quat::IDENTITY, (0.24, 0.06), (12, 5), dark);
    neck.ball(Vec3::new(0.0, 0.48, 0.0), Vec3::new(0.2, 0.04, 0.2), 1, black);
    for x in [-0.26, 0.26] {
        p[spitter::EYES].ball(Vec3::new(x, 0.3, -0.44), Vec3::splat(0.07), 1, Color::WHITE);
    }
    p.into_iter().map(Shape::mesh).collect()
}

/// Hopper parts.
mod hopper {
    pub const BODY: usize = 0;
    pub const EYES: usize = 1;
    pub const THIGHS: [usize; 2] = [2, 3];
    pub const SHINS: [usize; 2] = [4, 5];
    /// How long a thigh is, and a shin.
    pub const THIGH: f32 = 0.42;
    pub const SHIN: f32 = 0.75;
}

const HOPPER_JOINTS: [(Option<usize>, Vec3); 6] = [
    (None, Vec3::new(0.0, -0.45, 0.0)),
    (Some(hopper::BODY), Vec3::ZERO),
    (Some(hopper::BODY), Vec3::new(-0.3, 0.0, 0.1)),
    (Some(hopper::BODY), Vec3::new(0.3, 0.0, 0.1)),
    (Some(hopper::THIGHS[0]), Vec3::new(0.0, hopper::THIGH, 0.0)),
    (Some(hopper::THIGHS[1]), Vec3::new(0.0, hopper::THIGH, 0.0)),
];

/// A hopper: a squat body with two big eyes on top, and two great legs:
/// thighs up from its hips to the knees, shins down from there to its feet.
fn hopper_meshes(skin: Color) -> Vec<Mesh> {
    let (dark, black) = (skin.darker(0.12), srgb(10, 10, 12));
    let mut p: Vec<Shape> = (0..6).map(|_| Shape::default()).collect();
    p[hopper::BODY].ball(Vec3::ZERO, Vec3::new(0.34, 0.25, 0.4), 1, skin);
    p[hopper::BODY].cuboid(Vec3::new(0.0, -0.05, -0.37), Vec3::new(0.2, 0.012, 0.03), Quat::IDENTITY, dark);
    for x in [-0.17, 0.17] {
        p[hopper::EYES].ball(Vec3::new(x, 0.24, -0.2), Vec3::splat(0.11), 1, Color::WHITE);
        p[hopper::EYES].ball(Vec3::new(x, 0.25, -0.3), Vec3::new(0.045, 0.045, 0.02), 0, black);
    }
    for k in 0..2 {
        let thigh = &mut p[hopper::THIGHS[k]];
        thigh.tube(Vec3::ZERO, Vec3::new(0.0, hopper::THIGH, 0.0), (0.075, 0.055), 6, skin);
        thigh.ball(Vec3::new(0.0, hopper::THIGH, 0.0), Vec3::splat(0.06), 0, dark);
        let shin = &mut p[hopper::SHINS[k]];
        shin.tube(Vec3::ZERO, Vec3::new(0.0, -hopper::SHIN, 0.0), (0.05, 0.035), 6, dark);
        shin.ball(Vec3::new(0.0, -hopper::SHIN + 0.03, -0.07), Vec3::new(0.08, 0.035, 0.15), 0, dark);
    }
    p.into_iter().map(Shape::mesh).collect()
}

/// Statue parts.
mod statue {
    pub const PLINTH: usize = 0;
    pub const BODY: usize = 1;
    pub const HEAD: usize = 2;
    pub const ARMS: [usize; 2] = [3, 4];
    pub const WINGS: [usize; 2] = [5, 6];
}

const STATUE_JOINTS: [(Option<usize>, Vec3); 7] = [
    (None, Vec3::new(0.0, -0.85, 0.0)),
    (None, Vec3::new(0.0, -0.63, 0.0)),
    (Some(statue::BODY), Vec3::new(0.0, 1.25, 0.0)),
    (Some(statue::BODY), Vec3::new(-0.26, 1.1, 0.0)),
    (Some(statue::BODY), Vec3::new(0.26, 1.1, 0.0)),
    (Some(statue::BODY), Vec3::new(-0.12, 1.0, 0.16)),
    (Some(statue::BODY), Vec3::new(0.12, 1.0, 0.16)),
];

/// A statue: stone, robed, winged, on a plinth; its eyes and the mark on
/// the plinth in its side's colour (`mark`). Its arms hang with the forearm
/// bent forward, to be raised over its face or out to grab.
fn statue_meshes(mark: Color) -> Vec<Mesh> {
    statue_shapes(mark).into_iter().map(Shape::mesh).collect()
}

fn statue_shapes(mark: Color) -> Vec<Shape> {
    let (stone, shade, deep) = (srgb(190, 190, 190), srgb(151, 151, 151), srgb(95, 95, 95));
    let mut p: Vec<Shape> = (0..7).map(|_| Shape::default()).collect();
    let plinth = &mut p[statue::PLINTH];
    plinth.cuboid(Vec3::new(0.0, 0.1, 0.0), Vec3::new(0.46, 0.1, 0.46), Quat::IDENTITY, shade);
    plinth.cuboid(Vec3::new(0.0, 0.205, 0.0), Vec3::new(0.4, 0.015, 0.4), Quat::IDENTITY, stone);
    plinth.ball(Vec3::new(0.0, 0.1, -0.462), Vec3::new(0.07, 0.07, 0.02), 1, mark);
    let body = &mut p[statue::BODY];
    body.tube(Vec3::ZERO, Vec3::new(0.0, 1.25, 0.0), (0.42, 0.2), 8, stone);
    body.ball(Vec3::new(0.0, 1.1, 0.0), Vec3::new(0.31, 0.14, 0.2), 1, stone);
    let head = &mut p[statue::HEAD];
    head.ball(Vec3::new(0.0, 0.2, 0.0), Vec3::splat(0.2), 1, stone);
    head.ball(Vec3::new(0.0, 0.1, -0.175), Vec3::new(0.05, 0.03, 0.02), 0, deep);
    for x in [-0.07, 0.07] {
        head.ball(Vec3::new(x, 0.23, -0.18), Vec3::new(0.035, 0.03, 0.02), 0, mark);
    }
    for k in 0..2 {
        let out = if k == 0 { -1.0 } else { 1.0 };
        let arm = &mut p[statue::ARMS[k]];
        arm.tube(Vec3::ZERO, Vec3::new(0.0, -0.4, 0.0), (0.07, 0.06), 6, stone);
        arm.tube(Vec3::new(0.0, -0.4, 0.0), Vec3::new(0.0, -0.4, -0.36), (0.06, 0.05), 6, stone);
        arm.ball(Vec3::new(0.0, -0.4, -0.4), Vec3::splat(0.075), 0, shade);
        let wing = &mut p[statue::WINGS[k]];
        wing.cuboid(Vec3::new(0.34 * out, -0.08, 0.04), Vec3::new(0.3, 0.46, 0.025), Quat::from_rotation_z(-0.22 * out), shade);
        wing.cuboid(Vec3::new(0.6 * out, 0.0, 0.045), Vec3::new(0.05, 0.5, 0.02), Quat::from_rotation_z(-0.22 * out), deep);
    }
    p
}

/// Turtle parts.
mod turtle {
    pub const SHELL: usize = 0;
    pub const HEAD: usize = 1;
    pub const LEGS: [usize; 4] = [2, 3, 4, 5];
}

const TURTLE_JOINTS: [(Option<usize>, Vec3); 6] = [
    (None, Vec3::new(0.0, -0.6, 0.0)),
    (Some(turtle::SHELL), Vec3::new(0.0, -0.04, -0.34)),
    (Some(turtle::SHELL), Vec3::new(-0.22, -0.1, -0.2)),
    (Some(turtle::SHELL), Vec3::new(0.22, -0.1, -0.2)),
    (Some(turtle::SHELL), Vec3::new(-0.22, -0.1, 0.2)),
    (Some(turtle::SHELL), Vec3::new(0.22, -0.1, 0.2)),
];

/// A turtle: a domed shell with its plates, a head out in front, a stubby
/// leg at each corner.
fn turtle_meshes() -> Vec<Mesh> {
    turtle_shapes().into_iter().map(Shape::mesh).collect()
}

fn turtle_shapes() -> Vec<Shape> {
    let (shell, plate, skin, belly) = (srgb(86, 152, 84), srgb(58, 110, 62), srgb(150, 190, 110), srgb(214, 190, 130));
    let mut p: Vec<Shape> = (0..6).map(|_| Shape::default()).collect();
    let dome = &mut p[turtle::SHELL];
    dome.ball(Vec3::ZERO, Vec3::new(0.3, 0.24, 0.36), 1, shell);
    dome.cuboid(Vec3::new(0.0, -0.09, 0.0), Vec3::new(0.27, 0.03, 0.33), Quat::IDENTITY, belly);
    for (x, z) in [(0.0, 0.0), (0.15, 0.16), (-0.15, 0.16), (0.15, -0.16), (-0.15, -0.16)] {
        let y = 0.24 * (1.0 - (x * x) / 0.09 - (z * z) / 0.13f32).max(0.0).sqrt();
        dome.ball(Vec3::new(x, y, z), Vec3::new(0.08, 0.02, 0.09), 0, plate);
    }
    let head = &mut p[turtle::HEAD];
    head.ball(Vec3::new(0.0, 0.02, -0.1), Vec3::new(0.085, 0.075, 0.11), 1, skin);
    for x in [-0.06, 0.06] {
        head.ball(Vec3::new(x, 0.05, -0.16), Vec3::splat(0.018), 0, srgb(10, 10, 12));
    }
    for leg in turtle::LEGS {
        p[leg].tube(Vec3::ZERO, Vec3::new(0.0, -0.15, 0.0), (0.06, 0.055), 5, skin);
    }
    p
}

/// The pieces a creature's body breaks into, killed: each one's mesh (in
/// the part's own frame), its middle and how far it reaches.
type Shards = Vec<(Handle<Mesh>, Vec3, Vec3)>;

/// Which parts of `species` break into pieces when it's killed, rather
/// than flying off whole, and into how many: the largest (a bomber's ball,
/// a turtle's shell), or all of it (a statue, being stone).
fn shattering(species: Species) -> &'static [(usize, usize)] {
    use statue::*;
    match species {
        Species::Bomber => &[(bomber::BODY, 9)],
        Species::Turtle => &[(turtle::SHELL, 7)],
        Species::Statue => &[(PLINTH, 6), (BODY, 9), (HEAD, 4), (ARMS[0], 3), (ARMS[1], 3), (WINGS[0], 4), (WINGS[1], 4)],
        _ => &[],
    }
}

/// The pieces of the bodies that break: a bomber's ball, a centipede's
/// segment and head and a statue's every part (per colour), a turtle's
/// shell; by species, colour and part.
fn shard_meshes(add: &mut impl FnMut(Mesh) -> Handle<Mesh>) -> std::collections::HashMap<(Species, usize, usize), Shards> {
    let mut all = std::collections::HashMap::new();
    let mut keep = |key: (Species, usize, usize), shape: &Shape, pieces: usize, inner: Color| {
        let seed = key.0 as u64 * 131 + key.1 as u64 * 17 + key.2 as u64;
        let shards = shape.shatter(pieces, seed, inner).into_iter().map(|(piece, middle, half)| (add(piece.mesh()), middle, half)).collect();
        all.insert(key, shards);
    };
    for c in 0..COLORS.len() {
        let skin = side_color(c);
        let inner = skin.darker(0.35);
        let [(ball, n)] = shattering(Species::Bomber) else { unreachable!() };
        keep((Species::Bomber, c, *ball), &bomber_shapes(skin)[*ball], *n, srgb(40, 34, 34));
        let parts = centipede_shapes(skin);
        keep((Species::Centipede, c, centipede::BODY), &parts[centipede::BODY], 4, inner);
        keep((Species::Centipede, c, centipede::HEAD), &parts[centipede::HEAD], 4, inner);
        // Stone right through.
        let parts = statue_shapes(skin);
        for &(k, n) in shattering(Species::Statue) {
            keep((Species::Statue, c, k), &parts[k], n, srgb(128, 126, 122));
        }
    }
    let [(shell, n)] = shattering(Species::Turtle) else { unreachable!() };
    keep((Species::Turtle, 0, *shell), &turtle_shapes()[*shell], *n, srgb(150, 128, 92));
    all
}

/// Sheep parts.
mod sheep {
    pub const BODY: usize = 0;
    pub const HEAD: usize = 1;
    pub const LEGS: [usize; 4] = [2, 3, 4, 5];
}

const SHEEP_JOINTS: [(Option<usize>, Vec3); 6] = [
    (None, Vec3::new(0.0, -0.23, 0.0)),
    (Some(sheep::BODY), Vec3::new(0.0, 0.1, -0.48)),
    (Some(sheep::BODY), Vec3::new(-0.17, -0.22, -0.28)),
    (Some(sheep::BODY), Vec3::new(0.17, -0.22, -0.28)),
    (Some(sheep::BODY), Vec3::new(-0.17, -0.22, 0.28)),
    (Some(sheep::BODY), Vec3::new(0.17, -0.22, 0.28)),
];

/// A sheep: a body of wool, a dark face with ears and a tuft, four thin
/// dark legs.
fn sheep_meshes() -> Vec<Mesh> {
    let (wool, face) = (srgb(238, 236, 226), srgb(58, 54, 58));
    let mut p: Vec<Shape> = (0..6).map(|_| Shape::default()).collect();
    let body = &mut p[sheep::BODY];
    body.ball(Vec3::ZERO, Vec3::new(0.34, 0.32, 0.5), 1, wool);
    body.ball(Vec3::new(0.0, 0.1, -0.25), Vec3::new(0.3, 0.28, 0.3), 1, wool);
    body.ball(Vec3::new(0.0, 0.08, 0.28), Vec3::new(0.3, 0.27, 0.28), 1, wool);
    body.ball(Vec3::new(0.0, 0.05, 0.52), Vec3::splat(0.09), 0, wool);
    let head = &mut p[sheep::HEAD];
    head.ball(Vec3::new(0.0, 0.02, -0.14), Vec3::new(0.12, 0.14, 0.17), 1, face);
    head.ball(Vec3::new(0.0, 0.14, -0.06), Vec3::splat(0.1), 0, wool);
    for x in [-1.0, 1.0] {
        head.cuboid(Vec3::new(0.14 * x, 0.08, -0.06), Vec3::new(0.06, 0.02, 0.035), Quat::from_rotation_z(-0.3 * x), face);
        head.ball(Vec3::new(0.07 * x, 0.06, -0.26), Vec3::splat(0.018), 0, wool);
    }
    for leg in sheep::LEGS {
        p[leg].tube(Vec3::ZERO, Vec3::new(0.0, -0.4, 0.0), (0.045, 0.04), 5, face);
    }
    p.into_iter().map(Shape::mesh).collect()
}

/// Pigeon parts.
mod pigeon {
    pub const BODY: usize = 0;
    pub const HEAD: usize = 1;
    pub const WINGS: [usize; 2] = [2, 3];
    pub const LEGS: [usize; 2] = [4, 5];
    /// How far below its body's middle (as tall as the player's) a pigeon
    /// on the ground is; how long its legs are (from the hips, under the
    /// body's middle, to the soles).
    pub const LOW: f32 = 0.68;
    pub const LEG: f32 = 0.11;
    pub const HIPS: f32 = 0.06;
    /// Where its beak's tip is, from its neck.
    pub const BEAK: bevy::math::Vec3 = bevy::math::Vec3::new(0.0, 0.045, -0.115);
    /// Pecking: how far it bends over (rad), and how far down its head jabs
    /// on top of that, so the beak's tip reaches the ground.
    pub const LEAN: f32 = 0.8;
    pub const JAB: f32 = 1.04;
    /// How far it walks a step (m).
    pub const STEP: f32 = 0.1;
}

const PIGEON_JOINTS: [(Option<usize>, Vec3); 6] = [
    (None, Vec3::new(0.0, -pigeon::LOW, 0.0)),
    (Some(pigeon::BODY), Vec3::new(0.0, 0.06, -0.11)),
    (Some(pigeon::BODY), Vec3::new(-0.07, 0.04, 0.0)),
    (Some(pigeon::BODY), Vec3::new(0.07, 0.04, 0.0)),
    // (The legs off the root, so they stay planted as the body tips over.)
    (None, Vec3::new(-0.03, -pigeon::LOW - pigeon::HIPS, 0.0)),
    (None, Vec3::new(0.03, -pigeon::LOW - pigeon::HIPS, 0.0)),
];

/// A pigeon: a plump body with a tail, a head on a shimmering neck with a
/// beak, two wings, and two thin legs with three toes ahead and one behind.
fn pigeon_meshes() -> Vec<Mesh> {
    let (grey, wing, bar) = (srgb(136, 146, 166), srgb(100, 110, 132), srgb(58, 62, 76));
    let (neck, beak, leg) = (srgb(104, 150, 126), srgb(236, 170, 70), srgb(214, 112, 112));
    let mut p: Vec<Shape> = (0..6).map(|_| Shape::default()).collect();
    let body = &mut p[pigeon::BODY];
    body.ball(Vec3::ZERO, Vec3::new(0.085, 0.08, 0.15), 1, grey);
    body.cuboid(Vec3::new(0.0, 0.0, 0.18), Vec3::new(0.05, 0.012, 0.07), Quat::from_rotation_x(0.15), bar);
    for k in pigeon::LEGS {
        let foot = Vec3::new(0.0, -pigeon::LEG, 0.0);
        p[k].tube(Vec3::ZERO, foot + Vec3::Y * 0.004, (0.008, 0.007), 4, leg);
        for (turned, long) in [(-0.45f32, 0.03f32), (0.0, 0.036), (0.45, 0.03), (PI, 0.018)] {
            let rot = Quat::from_rotation_y(turned);
            p[k].cuboid(foot + rot * Vec3::new(0.0, 0.003, -long * 0.5), Vec3::new(0.0035, 0.003, long * 0.5), rot, leg);
        }
    }
    let head = &mut p[pigeon::HEAD];
    head.ball(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.045, 0.05, 0.045), 0, neck);
    head.ball(Vec3::new(0.0, 0.055, -0.02), Vec3::splat(0.052), 1, grey);
    head.tube(Vec3::new(0.0, 0.05, -0.065), pigeon::BEAK, (0.012, 0.003), 4, beak);
    for x in [-0.04, 0.04] {
        head.ball(Vec3::new(x, 0.065, -0.045), Vec3::splat(0.012), 0, srgb(10, 10, 12));
    }
    for k in 0..2 {
        let out = if k == 0 { -1.0 } else { 1.0 };
        p[pigeon::WINGS[k]].cuboid(Vec3::new(0.11 * out, 0.0, 0.03), Vec3::new(0.11, 0.008, 0.085), Quat::IDENTITY, wing);
        p[pigeon::WINGS[k]].cuboid(Vec3::new(0.2 * out, 0.001, 0.05), Vec3::new(0.03, 0.009, 0.075), Quat::IDENTITY, bar);
    }
    p.into_iter().map(Shape::mesh).collect()
}

/// Stalker parts: a walker's from the hips up (the same places among them:
/// [`walker::PELVIS`] to [`walker::FOREARMS`]), then its abdomen, then its
/// legs' pieces, leg after leg from the hip out, as many as it's built
/// with ([`crate::enemies::Build`]).
mod stalker {
    pub const ABDOMEN: usize = 8;
    pub const FANGS: usize = 9;
    pub const LEGS: usize = 10;
    /// How far out from the pelvis, and how far below it, the hips are (m;
    /// [`crate::enemies::HIP`] has them from the ground).
    pub const HIP: (f32, f32) = (0.15, 0.07);
    /// How quickly it turns to stand out of a surface it's just got onto,
    /// and makes up the way its middle went at once (1/s).
    pub const RIGHT: f32 = 9.0;
    /// A leg's step: how far its foot is left behind where it would stand
    /// before it's lifted (a share of how far out it stands), how long the
    /// step takes (s), how high it's lifted (m), and how far ahead of where
    /// it would stand it's put down, going (s of the way it's going).
    pub const STEP: (f32, f32, f32, f32) = (0.42, 0.16, 0.16, 0.11);
    /// How far a foot may be from where it would stand before it's simply
    /// put there (m): the creature was moved, not walking.
    pub const LOST: f32 = 2.2;
    /// How quickly its body turns on its legs to face what it's after
    /// (1/s), and its legs draw up under it off the ground (1/s).
    pub const TURN: f32 = 9.0;
    pub const DANGLE: f32 = 10.0;
}

/// Which way out from a stalker's middle a leg jointed on at `angle` goes
/// (in its legs' frame: ahead is -z, its left -x).
fn leg_way(angle: f32) -> Vec3 {
    Vec3::new(-angle.sin(), 0.0, -angle.cos())
}

/// Where each of a stalker's parts hangs, built as `build` has it: a leg's
/// first piece from the pelvis at its hip, each next from the end of the
/// one before.
fn stalker_joints(build: &crate::enemies::Build) -> Vec<(Option<usize>, Vec3)> {
    let mut joints = match build.plan {
        Plan::Upright => STALKER_JOINTS.to_vec(),
        Plan::Arachnid => ARACHNID_JOINTS.to_vec(),
        Plan::Halfway => HALFWAY_JOINTS.to_vec(),
    };
    for leg in &build.legs {
        for k in 0..leg.pieces.len() {
            let from = match k {
                0 => (Some(walker::PELVIS), leg_way(leg.angle) * stalker::HIP.0 - Vec3::Y * stalker::HIP.1),
                _ => (Some(joints.len() - 1), Vec3::NEG_Y * leg.pieces[k - 1]),
            };
            joints.push(from);
        }
    }
    joints
}

/// The parts every stalker has ([`stalker_joints`] adds its legs).
const STALKER_JOINTS: [(Option<usize>, Vec3); stalker::LEGS] = [
    WALKER_JOINTS[0],
    WALKER_JOINTS[1],
    WALKER_JOINTS[2],
    WALKER_JOINTS[3],
    WALKER_JOINTS[4],
    WALKER_JOINTS[5],
    WALKER_JOINTS[6],
    WALKER_JOINTS[7],
    (Some(walker::PELVIS), Vec3::new(0.0, -0.06, 0.1)),
    (Some(walker::HEAD), Vec3::new(0.0, 0.1, -0.17)),
];

/// Those of one built as a spider: its body level between its legs, the
/// head in front of it, the arms (a walker's) either side of the head, the
/// abdomen behind (turning with the body).
const ARACHNID_JOINTS: [(Option<usize>, Vec3); stalker::LEGS] = [
    WALKER_JOINTS[0],
    WALKER_JOINTS[1],
    (Some(walker::TORSO), Vec3::new(0.0, 0.07, -0.34)),
    (Some(walker::HEAD), Vec3::ZERO),
    (Some(walker::TORSO), Vec3::new(-0.13, 0.04, -0.3)),
    (Some(walker::TORSO), Vec3::new(0.13, 0.04, -0.3)),
    WALKER_JOINTS[6],
    WALKER_JOINTS[7],
    (Some(walker::TORSO), Vec3::new(0.0, 0.08, 0.14)),
    (Some(walker::HEAD), Vec3::new(0.0, -0.05, -0.1)),
];

/// Those of one built halfway: one thin body (its torso part) leaning up
/// and forward from between its legs to [`Plan::NECK`], the abdomen
/// behind; a walker's head on the front of it (the middle of it at
/// [`Plan::FACE`]: where a spider's head is), its arms from across the
/// body just behind that.
const HALFWAY_JOINTS: [(Option<usize>, Vec3); stalker::LEGS] = [
    WALKER_JOINTS[0],
    WALKER_JOINTS[1],
    (Some(walker::TORSO), Vec3::new(Plan::FACE.x - HEAD_AT.x, Plan::FACE.y - HEAD_AT.y, Plan::FACE.z - HEAD_AT.z)),
    WALKER_JOINTS[3],
    (Some(walker::TORSO), Vec3::new(-0.09, Plan::SHOULDERS.y, Plan::SHOULDERS.z)),
    (Some(walker::TORSO), Vec3::new(0.09, Plan::SHOULDERS.y, Plan::SHOULDERS.z)),
    WALKER_JOINTS[6],
    WALKER_JOINTS[7],
    (Some(walker::TORSO), Vec3::new(0.0, 0.04, 0.18)),
    (Some(walker::HEAD), Vec3::new(0.0, 0.1, -0.17)),
];

/// How far a stalker's shoulders are from where a walker's would be, by
/// how it's built (in the frame it faces in): for where its hands are.
pub fn stalker_arms(plan: Plan) -> Vec3 {
    match plan {
        Plan::Upright => Vec3::ZERO,
        Plan::Arachnid => ARACHNID_JOINTS[walker::ARMS[1]].1 - WALKER_JOINTS[walker::ARMS[1]].1,
        Plan::Halfway => HALFWAY_JOINTS[walker::ARMS[1]].1 - WALKER_JOINTS[walker::ARMS[1]].1,
    }
}

/// How many lengths a piece of a stalker's leg comes in, and which of
/// them one `long` is.
fn leg_sizes() -> usize {
    use crate::enemies::{LEG_PIECE, LEG_STEP};
    ((LEG_PIECE.1 - LEG_PIECE.0) / LEG_STEP).round() as usize + 1
}

fn leg_size(long: f32) -> usize {
    use crate::enemies::{LEG_PIECE, LEG_STEP};
    (((long - LEG_PIECE.0) / LEG_STEP).round().max(0.0) as usize).min(leg_sizes() - 1)
}

/// A stalker's parts, in white (what it's made of gives its side's
/// colour, so one set does for all): those every one has, and a piece of
/// leg of each length there is, hanging down from its joint (one that
/// goes on to another, and one that ends in a toe).
fn stalker_meshes() -> ([Vec<Mesh>; 3], Vec<[Mesh; 2]>) {
    use crate::enemies::{LEG_PIECE, LEG_STEP};
    let (skin, dark) = (Color::WHITE, Color::WHITE.darker(0.3));
    // (Its fangs: its side's colour, dark, darker yet at their points.)
    let (bone, point) = (dark.darker(0.15), dark.darker(0.27));
    // A fang: stout where it's jointed on, curving in to a point.
    let fang = |shape: &mut Shape, x: f32, long: f32| {
        let (root, bend, tip) = (Vec3::new(x, 0.0, 0.0), Vec3::new(0.85 * x, -0.6 * long, -0.02), Vec3::new(0.45 * x, -long, 0.03));
        shape.tube(root, bend, (0.024, 0.016), 5, bone);
        shape.tube(bend, tip, (0.016, 0.002), 5, point);
    };
    let mut upright = walker_meshes(skin);
    upright.truncate(stalker::ABDOMEN);
    let mut abdomen = Shape::default();
    abdomen.ball(Vec3::new(0.0, 0.0, 0.03), Vec3::new(0.19, 0.14, 0.25), 1, dark);
    upright.push(abdomen.mesh());
    let mut fangs = Shape::default();
    for x in [-0.07, 0.07] {
        fang(&mut fangs, x, 0.15);
    }
    upright.push(fangs.mesh());
    // The spider's: the arms a walker's, the rest its own.
    let mut arachnid = walker_meshes(skin);
    arachnid.truncate(stalker::ABDOMEN);
    let mut pelvis = Shape::default();
    pelvis.ball(Vec3::ZERO, Vec3::new(0.13, 0.06, 0.13), 1, dark);
    let mut body = Shape::default();
    body.ball(Vec3::new(0.0, 0.05, -0.1), Vec3::new(0.21, 0.12, 0.28), 1, skin);
    let mut head = Shape::default();
    head.ball(Vec3::ZERO, Vec3::new(0.15, 0.12, 0.13), 1, skin);
    // (The jaws the fangs hang from.)
    for x in [-0.055, 0.055] {
        head.ball(Vec3::new(x, -0.05, -0.1), Vec3::new(0.045, 0.055, 0.05), 0, dark);
    }
    // Eight eyes: two great ones in front, the rest above and to the sides.
    let mut eyes = Shape::default();
    for sign in [-1.0, 1.0] {
        for (at, r) in [(Vec3::new(0.05, 0.035, -0.115), 0.036), (Vec3::new(0.105, 0.05, -0.075), 0.022), (Vec3::new(0.035, 0.095, -0.07), 0.018), (Vec3::new(0.09, 0.09, -0.03), 0.016)] {
            eyes.ball(Vec3::new(sign * at.x, at.y, at.z), Vec3::new(r, r, 0.7 * r), 1, Color::WHITE);
        }
    }
    let mut abdomen = Shape::default();
    abdomen.ball(Vec3::new(0.0, 0.03, 0.3), Vec3::new(0.27, 0.22, 0.36), 1, dark);
    let mut fangs = Shape::default();
    for x in [-0.055, 0.055] {
        fang(&mut fangs, x, 0.17);
    }
    // Halfway: the spider's body and the walker's torso as one, between
    // the two: leaning up and forward as far as a spider's body is long,
    // and as thin as the walker's (thinner yet towards the neck); the
    // spider's abdomen behind it; a walker's head (no neck: the body ends
    // in it) on the front; the arms and fangs an upright one's.
    let mut halfway = walker_meshes(skin);
    halfway.truncate(stalker::ABDOMEN);
    let mut thin = Shape::default();
    let (tail, neck, shoulders) = (Vec3::new(0.0, 0.0, 0.06), Plan::NECK, Plan::SHOULDERS);
    thin.ball(tail, Vec3::new(0.08, 0.07, 0.08), 0, dark);
    thin.tube(tail, neck, (0.065, 0.045), 6, skin);
    thin.tube(shoulders - Vec3::X * 0.1, shoulders + Vec3::X * 0.1, (0.04, 0.04), 6, skin);
    let mut face = Shape::default();
    face.ball(HEAD_AT, Vec3::splat(HEAD_ROUND), 1, skin);
    face.tube(Vec3::new(0.0, 0.5, 0.0), Vec3::new(0.0, 0.62, 0.0), (0.018, 0.014), 5, skin);
    face.ball(Vec3::new(0.0, 0.64, 0.0), Vec3::splat(0.035), 0, skin);
    (halfway[walker::PELVIS], halfway[walker::TORSO], halfway[walker::HEAD]) = (pelvis.clone().mesh(), thin.mesh(), face.mesh());
    halfway.extend([abdomen.clone().mesh(), upright[stalker::FANGS].clone()]);
    (arachnid[walker::PELVIS], arachnid[walker::TORSO], arachnid[walker::HEAD], arachnid[walker::EYES]) = (pelvis.mesh(), body.mesh(), head.mesh(), eyes.mesh());
    arachnid.extend([abdomen.mesh(), fangs.mesh()]);
    let legs = (0..leg_sizes())
        .map(|k| {
            let end = Vec3::NEG_Y * (LEG_PIECE.0 + k as f32 * LEG_STEP);
            [(0.034, 0.028), (0.03, 0.007)].map(|radii| {
                let mut piece = Shape::default();
                piece.ball(Vec3::ZERO, Vec3::splat(0.045), 0, dark);
                piece.tube(Vec3::ZERO, end, radii, 5, dark.lighter(0.12));
                piece.mesh()
            })
        })
        .collect();
    ([upright, arachnid, halfway], legs)
}

/// The mesh of each of a stalker's parts, built as `build` has it, in the
/// order of [`stalker_joints`].
fn stalker_looks(assets: &ModelAssets, build: &crate::enemies::Build) -> Vec<Handle<Mesh>> {
    let pieces = build.legs.iter().flat_map(|leg| {
        let last = leg.pieces.len() - 1;
        leg.pieces.iter().enumerate().map(move |(k, long)| assets.stalker_legs[leg_size(*long)][(k == last) as usize].clone())
    });
    assets.stalker[build.plan as usize].iter().cloned().chain(pieces).collect()
}

/// How near its hip a leg's toe comes, folded as far as its joints go.
fn leg_folded(pieces: &[f32]) -> f32 {
    let most = (0.95 * TAU / pieces.len() as f32).min(2.6);
    pieces.iter().enumerate().fold(Vec2::ZERO, |at, (k, l)| at + Vec2::from_angle(-(k as f32) * most) * *l).length()
}

/// A leg's pieces (each so long, from the hip out) bent to reach from
/// `hip` to `foot`, or as near as it gets: in one plane, turning as much at
/// every joint, bowed towards `pole` (its knees up and out). Where each
/// joint is, the hip first and the toe last, and which way the plane
/// faces (the axis the joints turn about).
fn bend_leg(pieces: &[f32], hip: Vec3, foot: Vec3, pole: Vec3) -> (Vec<Vec3>, Vec3) {
    let n = pieces.len();
    let along = (foot - hip).try_normalize().unwrap_or(Vec3::NEG_Y);
    let bow = (pole - along * pole.dot(along)).try_normalize().unwrap_or_else(|| along.any_orthonormal_vector());
    // (Each piece turned `turn` from the one before: where that leaves the
    // toe, from the hip.)
    let end = |turn: f32| pieces.iter().enumerate().fold(Vec2::ZERO, |at, (k, l)| at + Vec2::from_angle(-(k as f32) * turn) * *l);
    let most = (0.95 * TAU / n as f32).min(2.6);
    let far = (foot - hip).length().clamp(leg_folded(pieces), 0.995 * pieces.iter().sum::<f32>());
    let (mut lo, mut hi) = (0.0, most);
    for _ in 0..18 {
        let mid = 0.5 * (lo + hi);
        if end(mid).length() > far { lo = mid } else { hi = mid }
    }
    let turn = 0.5 * (lo + hi);
    let first = -end(turn).to_angle();
    let mut at = vec![hip];
    for (k, l) in pieces.iter().enumerate() {
        let way = Vec2::from_angle(first - k as f32 * turn);
        at.push(at[k] + (along * way.x + bow * way.y) * *l);
    }
    (at, bow.cross(along))
}

/// Where each of a stalker's parts is from the one it hangs from, its
/// pelvis as `pose` has it already and its feet at `feet` (each leg's, in
/// its legs' frame: the model's root's): the legs' pieces turned to reach
/// them ([`bend_leg`]).
fn bend_legs(build: &crate::enemies::Build, feet: &[Vec3], pose: &mut [Transform]) {
    let pelvis = pose[walker::PELVIS];
    let mut k = stalker::LEGS;
    for (leg, foot) in build.legs.iter().zip(feet) {
        let way = leg_way(leg.angle);
        let hip = pelvis.transform_point(way * stalker::HIP.0 - Vec3::Y * stalker::HIP.1);
        let (at, axis) = bend_leg(&leg.pieces, hip, *foot, Vec3::Y + way * 0.45);
        let mut above = pelvis.rotation;
        for j in 0..leg.pieces.len() {
            // (A piece hangs down its own -y.)
            let down = (at[j + 1] - at[j]).normalize_or(Vec3::NEG_Y);
            let turn = Quat::from_mat3(&Mat3::from_cols(axis, -down, axis.cross(-down)));
            let Some(p) = pose.get_mut(k + j) else { return };
            p.rotation = above.inverse() * turn;
            if j == 0 {
                p.translation = pelvis.rotation.inverse() * (hip - pelvis.translation);
            }
            above = turn;
        }
        k += leg.pieces.len();
    }
}

/// Where a stalker's foot stands at rest, in its legs' frame: so far out
/// the way its leg goes, on what it's on.
fn foot_rest(leg: &crate::enemies::Leg) -> Vec3 {
    leg_way(leg.angle) * leg.stance() - Vec3::Y * FLOOR
}

/// The parts of the kinds with a model all in one piece of code: none for
/// walkers, flies, ghosts and centipedes, which have their own.
fn kind_meshes(species: Species, skin: Color) -> Vec<Mesh> {
    match species {
        Species::Brute => brute_meshes(skin),
        Species::Bomber => bomber_meshes(skin),
        Species::Spitter => spitter_meshes(skin),
        Species::Hopper => hopper_meshes(skin),
        Species::Statue => statue_meshes(skin),
        Species::Turtle => turtle_meshes(),
        Species::Sheep => sheep_meshes(),
        Species::Pigeon => pigeon_meshes(),
        _ => Vec::new(),
    }
}

/// Where each of a species' parts hangs (a centipede has none: its
/// segments are their own).
fn joints_of(species: Species) -> &'static Joints {
    match species {
        Species::Walker => &WALKER_JOINTS,
        Species::Fly => &FLY_JOINTS,
        Species::Ghost => &GHOST_JOINTS,
        Species::Brute => &BRUTE_JOINTS,
        Species::Bomber => &BOMBER_JOINTS,
        Species::Spitter => &SPITTER_JOINTS,
        Species::Hopper => &HOPPER_JOINTS,
        Species::Statue => &STATUE_JOINTS,
        Species::Turtle => &TURTLE_JOINTS,
        Species::Sheep => &SHEEP_JOINTS,
        Species::Pigeon => &PIGEON_JOINTS,
        // (And its legs, as it's built: [`stalker_joints`].)
        Species::Stalker => &STALKER_JOINTS,
        Species::Centipede => &[],
    }
}

/// Where each of a creature's parts hangs: its kind's ([`joints_of`]), a
/// stalker's with the legs it's built with.
fn joints_for(b: &Brain) -> Vec<(Option<usize>, Vec3)> {
    match b.species {
        Species::Stalker => stalker_joints(&b.build),
        species => joints_of(species).to_vec(),
    }
}

/// The weapons held in a fist and pointed, in the order of
/// [`ModelAssets::arms`]: each is a frame, a part that moves as it fires and
/// something that glows.
pub const ARMS: [Weapon; 13] = [
    Weapon::Gun,
    Weapon::Shotgun,
    Weapon::Smg,
    Weapon::Rail,
    Weapon::Rocket,
    Weapon::Grenade,
    Weapon::Gravity,
    Weapon::Sword,
    Weapon::Bow,
    Weapon::Hammer,
    Weapon::Chain,
    Weapon::Charges,
    Weapon::Spawner,
];

/// Where `weapon` is in [`ARMS`], if it's one of them.
fn arm(weapon: Weapon) -> Option<usize> {
    ARMS.iter().position(|w| *w == weapon)
}

/// The end of each one's barrel, in its own frame (the grip at the origin,
/// the barrel along -z), in the order of [`ARMS`]: the sword's point, the
/// arrow's on the bow, the hammer's head, the ball and chain cannon's mouth,
/// the charge to be thrown, the spawn tool's dish.
const MUZZLES: [Vec3; 13] = [
    Vec3::new(0.0, 0.032, -0.185),
    Vec3::new(0.0, 0.024, -0.375),
    Vec3::new(0.0, 0.014, -0.215),
    Vec3::new(0.0, 0.016, -0.43),
    Vec3::new(0.0, 0.004, -0.36),
    Vec3::new(0.0, 0.006, -0.245),
    Vec3::new(0.0, 0.014, -0.25),
    Vec3::new(0.0, 0.0, -0.7),
    Vec3::new(0.0, 0.0, BOW_STRING - ARROW_LONG),
    Vec3::new(0.0, 0.0, -0.58),
    Vec3::new(0.0, CHAIN_BALL.y, -0.275),
    Vec3::new(0.0, 0.03, -0.13),
    Vec3::new(0.0, 0.016, -0.24),
];

/// The ball in the ball and chain cannon's mouth: its middle, in the
/// cannon's own frame, and its radius there (as it's drawn at the
/// default size).
const CHAIN_BALL: Vec3 = Vec3::new(0.0, 0.032, -0.26);
const CHAIN_BORE: f32 = 0.037;

/// The ball in the ball and chain cannon's mouth (its moving part), as big
/// as `across` (m) has it within what the mouth takes; none while it's
/// `out`.
fn loaded_ball(out: bool, across: f32) -> Transform {
    if out {
        return Transform::from_scale(Vec3::splat(1e-4));
    }
    let k = (across / 0.2).clamp(0.75, 1.12);
    Transform::from_translation(CHAIN_BALL).with_scale(Vec3::splat(k)).mul_transform(Transform::from_translation(-CHAIN_BALL))
}

/// The bow, in its own frame: how high its tips are above and below the
/// grip, how far back towards the archer (+z) they and the string are, and
/// how long the arrow on it is (all in the pistol's measure).
const BOW_TIP: f32 = 0.44;
const BOW_STRING: f32 = 0.1;
const ARROW_LONG: f32 = 0.62;
/// How far the string's drawn back, at full draw.
const BOW_PULL: f32 = 0.42;
/// How far above the middle of the grip the arrow lies, and the string's
/// held: over the top of the fist round the grip, not through it.
const BOW_REST: f32 = 0.062;

/// Where the string's held (and the arrow's tail is) in the bow's frame,
/// drawn `draw` of the way.
fn bow_nock(draw: f32) -> Vec3 {
    Vec3::new(0.0, BOW_REST * (1.0 - BOW_FLEX.1 * draw), BOW_STRING + BOW_PULL * draw)
}

/// The end of `weapon`'s barrel (the pistol's, for anything else).
fn muzzle_of(weapon: Weapon) -> Vec3 {
    MUZZLES[arm(weapon).unwrap_or(0)]
}

/// How big `weapon` is drawn in first person, as against the pistol: the
/// long ones a little smaller, to leave the view clear.
fn first_person_size(weapon: Weapon) -> f32 {
    match weapon {
        Weapon::Shotgun | Weapon::Rail | Weapon::Rocket => 0.72,
        Weapon::Smg | Weapon::Grenade | Weapon::Gravity | Weapon::Sword | Weapon::Hammer | Weapon::Charges | Weapon::Spawner => 0.85,
        Weapon::Chain => 0.62,
        Weapon::Bow => 1.0,
        _ => 1.0,
    }
}

/// Those whose glow is the cold blue of the railgun's, not the pistol's
/// yellow.
fn cold(weapon: Weapon) -> bool {
    matches!(weapon, Weapon::Rail | Weapon::Gravity | Weapon::Spawner)
}

/// The pistol's grip, shared by the others.
fn grip(frame: &mut Shape, color: Color) {
    frame.cuboid(Vec3::new(0.0, -0.05, 0.008), Vec3::new(0.015, 0.055, 0.022), Quat::from_rotation_x(-0.28), color);
}

/// What the third part of `weapon` (as [`arm_meshes`] makes it) is made
/// of: a glow, the railgun's and the gravity gun's cold, the sword's gleam
/// along its blade; plain, the arrow on the bow and the hammer's faces.
fn third_material(assets: &ModelAssets, weapon: Weapon) -> &Handle<StandardMaterial> {
    match weapon {
        Weapon::Bow | Weapon::Hammer => &assets.metal,
        w if cold(w) || w == Weapon::Sword => &assets.cold,
        _ => &assets.glow,
    }
}

/// A weapon in hand (one of [`ARMS`]): its frame and grip, the part that
/// moves when it fires, and what glows on it. (The sword's blade is what
/// moves, and the gleam along it glows; the bow's string moves, drawn, and
/// the arrow on it is the third part.) The barrel points along -z;
/// the grip is at the origin; all in the pistol's measure.
fn arm_meshes(weapon: Weapon) -> [Mesh; 3] {
    let (light, mid, dark) = (srgb(190, 190, 190), srgb(151, 151, 151), srgb(95, 95, 95));
    let (deep, wood, red) = (srgb(60, 60, 64), srgb(172, 124, 72), srgb(226, 64, 70));
    let at = |y: f32, z: f32| Vec3::new(0.0, y, z);
    let [mut frame, mut moving, mut glow] = [(); 3].map(|_| Shape::default());
    match weapon {
        Weapon::Shotgun => {
            // A wooden stock and grip, two barrels side by side; the pump
            // under them slides.
            frame.cuboid(at(0.014, -0.03), Vec3::new(0.017, 0.021, 0.06), Quat::IDENTITY, mid);
            frame.cuboid(at(-0.012, 0.09), Vec3::new(0.013, 0.022, 0.07), Quat::from_rotation_x(0.2), wood);
            grip(&mut frame, wood);
            for x in [-0.0115, 0.0115] {
                frame.tube(Vec3::new(x, 0.024, -0.09), Vec3::new(x, 0.024, -0.375), (0.011, 0.011), 7, light);
            }
            frame.cuboid(at(0.03, -0.2), Vec3::new(0.004, 0.004, 0.17), Quat::IDENTITY, mid);
            moving.cuboid(at(0.002, -0.2), Vec3::new(0.021, 0.013, 0.05), Quat::IDENTITY, wood);
            glow.cuboid(at(0.039, -0.36), Vec3::new(0.003, 0.004, 0.004), Quat::IDENTITY, Color::WHITE);
        }
        Weapon::Smg => {
            // A boxy body, a short barrel, a magazine ahead of the grip and
            // a stub of a stock; its bolt flicks back.
            frame.cuboid(at(0.014, -0.05), Vec3::new(0.016, 0.024, 0.085), Quat::IDENTITY, mid);
            frame.tube(at(0.014, -0.135), at(0.014, -0.215), (0.008, 0.008), 6, dark);
            frame.cuboid(at(0.016, 0.07), Vec3::new(0.006, 0.006, 0.036), Quat::IDENTITY, dark);
            frame.cuboid(at(0.043, -0.1), Vec3::new(0.003, 0.006, 0.004), Quat::IDENTITY, dark);
            grip(&mut frame, dark);
            moving.cuboid(Vec3::new(0.019, 0.022, -0.04), Vec3::new(0.004, 0.006, 0.016), Quat::IDENTITY, light);
            for x in [-0.0168, 0.0168] {
                glow.cuboid(Vec3::new(x, 0.018, -0.07), Vec3::new(0.0015, 0.004, 0.05), Quat::IDENTITY, Color::WHITE);
            }
        }
        Weapon::Rail => {
            // Two long rails, banded together, with what it shoots running
            // between them; a coil that runs up them as it fires.
            frame.cuboid(at(0.012, -0.02), Vec3::new(0.018, 0.026, 0.06), Quat::IDENTITY, dark);
            grip(&mut frame, deep);
            for y in [-0.006, 0.038] {
                frame.cuboid(at(y, -0.255), Vec3::new(0.012, 0.005, 0.175), Quat::IDENTITY, light);
            }
            for z in [-0.14, -0.26, -0.38] {
                frame.cuboid(at(0.016, z), Vec3::new(0.015, 0.026, 0.006), Quat::IDENTITY, mid);
            }
            moving.cuboid(at(0.016, -0.1), Vec3::new(0.02, 0.031, 0.012), Quat::IDENTITY, mid);
            glow.cuboid(at(0.016, -0.255), Vec3::new(0.004, 0.012, 0.17), Quat::IDENTITY, Color::WHITE);
        }
        Weapon::Rocket => {
            // A tube, flared at both ends, with a sight; the rocket's nose
            // shows in its mouth until it's fired.
            frame.tube(at(0.004, 0.15), at(0.004, -0.31), (0.034, 0.034), 8, mid);
            frame.tube(at(0.004, -0.31), at(0.004, -0.345), (0.035, 0.044), 8, dark);
            frame.tube(at(0.004, 0.15), at(0.004, 0.185), (0.035, 0.044), 8, dark);
            frame.cuboid(at(0.05, -0.1), Vec3::new(0.004, 0.014, 0.01), Quat::IDENTITY, dark);
            frame.cuboid(at(-0.04, -0.12), Vec3::new(0.012, 0.012, 0.03), Quat::IDENTITY, dark);
            grip(&mut frame, dark);
            moving.tube(at(0.004, -0.3), at(0.004, -0.375), (0.026, 0.003), 8, red);
            glow.cuboid(at(0.066, -0.1), Vec3::new(0.003, 0.003, 0.003), Quat::IDENTITY, Color::WHITE);
        }
        Weapon::Grenade => {
            // A short fat barrel, a stock; the drum behind it turns.
            frame.tube(at(0.006, -0.07), at(0.006, -0.245), (0.03, 0.03), 8, mid);
            frame.tube(at(0.006, -0.225), at(0.006, -0.25), (0.031, 0.034), 8, dark);
            frame.cuboid(at(0.012, 0.03), Vec3::new(0.016, 0.02, 0.04), Quat::IDENTITY, dark);
            frame.cuboid(at(-0.008, 0.105), Vec3::new(0.012, 0.02, 0.05), Quat::from_rotation_x(0.2), deep);
            grip(&mut frame, deep);
            moving.tube(at(0.006, -0.068), at(0.006, -0.008), (0.04, 0.04), 6, deep);
            for k in 0..6 {
                let a = TAU * k as f32 / 6.0;
                let p = Vec3::new(a.cos() * 0.026, 0.006 + a.sin() * 0.026, -0.07);
                moving.ball(p, Vec3::splat(0.006), 0, light);
            }
            glow.cuboid(at(0.042, -0.2), Vec3::new(0.003, 0.004, 0.004), Quat::IDENTITY, Color::WHITE);
        }
        Weapon::Gravity => {
            // A stubby body; three prongs out ahead, that spread as it takes
            // hold; a ball of light between them.
            frame.cuboid(at(0.014, -0.04), Vec3::new(0.02, 0.022, 0.07), Quat::IDENTITY, mid);
            frame.ball(at(0.014, 0.035), Vec3::new(0.02, 0.022, 0.02), 1, dark);
            frame.tube(at(0.014, -0.11), at(0.014, -0.135), (0.016, 0.022), 6, dark);
            grip(&mut frame, dark);
            for k in 0..3 {
                let a = TAU * (k as f32 / 3.0 + 0.25);
                let out = Vec3::new(a.cos(), a.sin(), 0.0);
                moving.tube(at(0.014, -0.125) + out * 0.014, at(0.014, -0.25) + out * 0.045, (0.006, 0.004), 5, light);
            }
            glow.ball(at(0.014, -0.2), Vec3::splat(0.02), 1, Color::WHITE);
        }
        Weapon::Spawner => {
            // A boxy body with a little screen propped up on its back, lit;
            // a short barrel ending in a dish, a light in the middle of it;
            // a collar on the barrel that slides back as it's worked.
            frame.cuboid(at(0.016, -0.035), Vec3::new(0.021, 0.024, 0.075), Quat::IDENTITY, mid);
            frame.cuboid(at(0.016, 0.045), Vec3::new(0.017, 0.019, 0.012), Quat::IDENTITY, dark);
            grip(&mut frame, dark);
            frame.cuboid(at(0.052, 0.012), Vec3::new(0.024, 0.004, 0.03), Quat::from_rotation_x(0.45), deep);
            frame.tube(at(0.016, -0.11), at(0.016, -0.205), (0.011, 0.011), 7, light);
            frame.tube(at(0.016, -0.2), at(0.016, -0.24), (0.013, 0.036), 9, dark);
            for x in [-0.024f32, 0.024] {
                frame.cuboid(Vec3::new(x, 0.016, -0.06), Vec3::new(0.003, 0.008, 0.035), Quat::IDENTITY, red);
            }
            moving.tube(at(0.016, -0.135), at(0.016, -0.16), (0.019, 0.019), 8, light);
            glow.ball(at(0.016, -0.228), Vec3::splat(0.013), 1, Color::WHITE);
            let (screen, tilt) = (at(0.0575, 0.0145), Quat::from_rotation_x(0.45));
            let corner = |x: f32, z: f32| screen + tilt * Vec3::new(x, 0.0, z);
            glow.quad([corner(-0.02, 0.025), corner(0.02, 0.025), corner(0.02, -0.025), corner(-0.02, -0.025)], at(0.0, 0.0), Color::WHITE);
        }
        Weapon::Sword => {
            // A gold pommel and guard, a bound grip; the blade, flat and
            // diamond in section, coming to a point; down its middle, the
            // fuller.
            let gold = srgb(230, 186, 92);
            frame.tube(at(0.0, 0.075), at(0.0, -0.045), (0.016, 0.014), 6, srgb(80, 52, 36));
            frame.ball(at(0.0, 0.09), Vec3::splat(0.024), 1, gold);
            frame.cuboid(at(0.0, -0.055), Vec3::new(0.085, 0.014, 0.013), Quat::IDENTITY, gold);
            let (w, t) = (0.03, 0.006);
            let ring = |z: f32, k: f32| [Vec3::new(-w * k, 0.0, z), Vec3::new(0.0, t * k, z), Vec3::new(w * k, 0.0, z), Vec3::new(0.0, -t * k, z)];
            let (a, b) = (ring(-0.065, 1.0), ring(-0.6, 0.85));
            let inside = at(0.0, -0.3);
            for k in 0..4 {
                let j = (k + 1) % 4;
                let shade = if k % 2 == 0 { light } else { mid };
                moving.quad([a[k], a[j], b[j], b[k]], inside, shade);
                moving.tri(b[k], b[j], at(0.0, -0.7), at(0.0, -0.62), shade);
            }
            for y in [t + 0.0005, -t - 0.0005] {
                glow.quad([Vec3::new(-0.004, y, -0.08), Vec3::new(0.004, y, -0.08), Vec3::new(0.003, y, -0.5), Vec3::new(-0.003, y, -0.5)], Vec3::ZERO, Color::WHITE);
            }
        }
        Weapon::Hammer => {
            // A long wooden haft, bound where it's held, an iron collar up
            // by the head; the head across it, its two faces out to the
            // sides (the way it swings), banded, the faces bright.
            let (iron, binding) = (srgb(92, 94, 100), srgb(64, 40, 30));
            frame.tube(at(0.0, 0.1), at(0.0, -0.52), (0.017, 0.015), 7, wood);
            frame.tube(at(0.0, 0.085), at(0.0, -0.05), (0.02, 0.02), 7, binding);
            frame.ball(at(0.0, 0.1), Vec3::new(0.022, 0.022, 0.014), 1, iron);
            frame.tube(at(0.0, -0.46), at(0.0, -0.53), (0.021, 0.021), 7, iron);
            moving.cuboid(at(0.0, -0.58), Vec3::new(0.105, 0.052, 0.058), Quat::IDENTITY, iron);
            for x in [-0.07f32, 0.07] {
                moving.cuboid(Vec3::new(x, 0.0, -0.58), Vec3::new(0.008, 0.058, 0.064), Quat::IDENTITY, dark);
            }
            for x in [-1.0f32, 1.0] {
                let face = Vec3::new(x * 0.106, 0.0, -0.58);
                glow.quad(
                    [face + Vec3::new(0.0, -0.046, 0.052), face + Vec3::new(0.0, 0.046, 0.052), face + Vec3::new(0.0, 0.046, -0.052), face + Vec3::new(0.0, -0.046, -0.052)],
                    Vec3::new(0.0, 0.0, -0.58),
                    light,
                );
            }
        }
        Weapon::Chain => {
            // A short, fat iron barrel, banded, its mouth flared, on a
            // wooden grip; at its left a drum of chain with a crank; the
            // ball in its mouth (what moves: gone while it's out); a bead
            // to aim by.
            let (iron, band, y) = (srgb(128, 130, 136), srgb(98, 100, 106), CHAIN_BALL.y);
            frame.tube(at(y, 0.02), at(y, -0.245), (0.042, 0.04), 10, iron);
            frame.tube(at(y, -0.24), at(y, -0.275), (0.046, 0.05), 10, band);
            frame.ball(at(y, 0.02), Vec3::new(0.042, 0.042, 0.028), 1, band);
            for z in [-0.07, -0.16] {
                frame.tube(at(y, z + 0.01), at(y, z - 0.01), (0.046, 0.046), 10, band);
            }
            grip(&mut frame, wood);
            let drum = Vec3::new(-0.07, 0.0, -0.11);
            frame.tube(drum + Vec3::X * 0.022, drum - Vec3::X * 0.022, (0.027, 0.027), 10, dark);
            for x in [0.023, -0.023] {
                frame.tube(drum + Vec3::X * (x + 0.003), drum + Vec3::X * (x - 0.003), (0.038, 0.038), 10, band);
            }
            frame.cuboid(drum + Vec3::new(0.03, 0.01, 0.0), Vec3::new(0.007, 0.009, 0.026), Quat::IDENTITY, band);
            frame.cuboid(drum + Vec3::new(-0.029, -0.012, 0.0), Vec3::new(0.004, 0.017, 0.005), Quat::IDENTITY, dark);
            frame.tube(drum + Vec3::new(-0.029, -0.028, 0.0), drum + Vec3::new(-0.052, -0.028, 0.0), (0.006, 0.006), 6, wood);
            moving.ball(CHAIN_BALL, Vec3::splat(CHAIN_BORE), 1, iron);
            glow.cuboid(at(y + 0.048, -0.23), Vec3::new(0.004, 0.005, 0.006), Quat::IDENTITY, Color::WHITE);
        }
        Weapon::Charges => {
            // What sets them off, held by its grip: a box with a button lit
            // on its back and an aerial up out of its side. On its front the
            // next charge, its top this way (what moves: gone, thrown,
            // until there's another).
            frame.cuboid(at(0.012, -0.016), Vec3::new(0.02, 0.022, 0.036), Quat::IDENTITY, dark);
            frame.cuboid(at(0.012, -0.056), Vec3::new(0.03, 0.028, 0.005), Quat::IDENTITY, mid);
            grip(&mut frame, deep);
            frame.tube(Vec3::new(0.017, 0.03, 0.006), Vec3::new(0.026, 0.135, 0.014), (0.0032, 0.002), 5, light);
            frame.ball(Vec3::new(0.026, 0.137, 0.014), Vec3::splat(0.0055), 0, red);
            // (Its top to whoever holds it, tipped up a little to be seen
            // over the box.)
            let pose = Transform::from_translation(at(0.03, -0.148)).with_rotation(Quat::from_rotation_x(FRAC_PI_2 - 0.55)).with_scale(Vec3::splat(0.52));
            crate::charges::pack(&mut moving, pose);
            moving.ball(pose.transform_point(crate::charges::LAMP), Vec3::splat(0.012), 1, red);
            glow.cuboid(at(0.018, 0.021), Vec3::new(0.008, 0.006, 0.002), Quat::IDENTITY, Color::WHITE);
        }
        Weapon::Bow => {
            // Its limbs curving back from the grip to the tips; the string
            // between the tips, made to be drawn back by stretching it
            // along z about them (its middle a whole unit back, to be
            // squeezed: see `bow_parts`); the arrow on the string.
            // (The limbs flat, wide across and thin front to back, as
            // they are: from behind the string, it's their width that
            // shows.)
            let limb = |s: f32| Vec3::new(0.0, BOW_TIP * s, (BOW_STRING + 0.01) * s * s - 0.01);
            frame.cuboid(at(0.0, -0.01), Vec3::new(0.02, 0.085, 0.022), Quat::IDENTITY, srgb(96, 60, 38));
            frame.cuboid(at(0.0, -0.01), Vec3::new(0.022, 0.035, 0.024), Quat::IDENTITY, srgb(60, 40, 30));
            for k in 0..12 {
                let (s0, s1) = (k as f32 / 12.0, (k + 1) as f32 / 12.0);
                for side in [-1.0f32, 1.0] {
                    let (a, b) = (limb(s0 * side), limb(s1 * side));
                    let width = 0.032 - 0.02 * (s0 + s1) * 0.5;
                    let rot = Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y));
                    frame.cuboid((a + b) * 0.5, Vec3::new(width * 0.5, a.distance(b) * 0.5 + 0.003, 0.006), rot, wood);
                }
            }
            for side in [-1.0f32, 1.0] {
                frame.ball(limb(side), Vec3::new(0.012, 0.012, 0.012), 0, srgb(60, 40, 30));
            }
            let (top, bottom, nock) = (at(BOW_TIP, BOW_STRING), at(-BOW_TIP, BOW_STRING), at(BOW_REST, BOW_STRING + 1.0));
            moving.tube(top, nock, (0.003, 0.003), 4, srgb(236, 230, 214));
            moving.tube(nock, bottom, (0.003, 0.003), 4, srgb(236, 230, 214));
            let (tail, tip) = (BOW_STRING, BOW_STRING - ARROW_LONG);
            glow.tube(at(0.0, tail), at(0.0, tip + 0.05), (0.0055, 0.0055), 5, wood);
            glow.tube(at(0.0, tip + 0.055), at(0.0, tip), (0.013, 0.001), 5, light);
            for k in 0..3 {
                let a = TAU * (k as f32 / 3.0 + 0.25);
                let out = Vec3::new(a.cos(), a.sin(), 0.0) * 0.022;
                glow.quad([at(0.0, tail - 0.01), at(0.0, tail - 0.1), at(0.0, tail - 0.1) + out, at(0.0, tail - 0.03) + out], at(0.0, tail - 0.05) - out, red);
            }
        }
        // The pistol: frame and grip, slide, an energy strip.
        _ => {
            frame.cuboid(Vec3::new(0.0, 0.008, -0.06), Vec3::new(0.014, 0.011, 0.085), Quat::IDENTITY, mid);
            grip(&mut frame, dark);
            frame.cuboid(Vec3::new(0.0, -0.022, -0.05), Vec3::new(0.004, 0.003, 0.026), Quat::IDENTITY, dark);
            frame.cuboid(Vec3::new(0.0, -0.011, -0.074), Vec3::new(0.004, 0.012, 0.003), Quat::IDENTITY, dark);
            frame.cuboid(Vec3::new(0.0, -0.01, -0.043), Vec3::new(0.003, 0.009, 0.003), Quat::from_rotation_x(0.3), dark);
            moving.cuboid(Vec3::new(0.0, 0.035, -0.07), Vec3::new(0.016, 0.017, 0.095), Quat::IDENTITY, light);
            moving.cuboid(Vec3::new(0.0, 0.056, 0.012), Vec3::new(0.012, 0.005, 0.006), Quat::IDENTITY, dark);
            moving.cuboid(Vec3::new(0.0, 0.055, -0.155), Vec3::new(0.003, 0.005, 0.004), Quat::IDENTITY, dark);
            moving.tube(Vec3::new(0.0, 0.032, -0.16), Vec3::new(0.0, 0.032, -0.178), (0.01, 0.01), 8, dark);
            for x in [-0.0165, 0.0165] {
                glow.cuboid(Vec3::new(x, 0.03, -0.075), Vec3::new(0.0015, 0.004, 0.065), Quat::IDENTITY, Color::WHITE);
            }
        }
    }
    [frame.mesh(), moving.mesh(), glow.mesh()]
}

/// What's loaded into `weapon` as it's reloaded, in the frame of its other
/// parts ([`arm_meshes`]), about its middle: a magazine (the pistol's, the
/// machine gun's, which shows ahead of its grip when it's in), a shell, a
/// cell, a rocket, a grenade. None for those without a clip.
fn loose_mesh(weapon: Weapon) -> Option<Mesh> {
    let (light, dark, deep) = (srgb(190, 190, 190), srgb(95, 95, 95), srgb(60, 60, 64));
    let (brass, red, olive) = (srgb(214, 172, 80), srgb(200, 52, 48), srgb(92, 108, 60));
    let z = |a: f32, b: f32| (Vec3::new(0.0, 0.0, a), Vec3::new(0.0, 0.0, b));
    let mut loose = Shape::default();
    match weapon {
        Weapon::Gun => {
            loose.cuboid(Vec3::ZERO, Vec3::new(0.011, 0.04, 0.016), Quat::IDENTITY, deep);
            loose.cuboid(Vec3::new(0.0, 0.041, 0.0), Vec3::new(0.008, 0.003, 0.012), Quat::IDENTITY, brass);
        }
        Weapon::Smg => {
            loose.cuboid(Vec3::ZERO, Vec3::new(0.01, 0.05, 0.016), Quat::from_rotation_x(0.12), deep);
            loose.cuboid(Vec3::new(0.0, 0.05, 0.006), Vec3::new(0.007, 0.003, 0.01), Quat::from_rotation_x(0.12), brass);
        }
        Weapon::Shotgun => {
            let (a, b) = z(-0.028, 0.02);
            loose.tube(a, b, (0.0095, 0.0095), 8, red);
            let (a, b) = z(0.02, 0.03);
            loose.tube(a, b, (0.01, 0.01), 8, brass);
        }
        Weapon::Rail => {
            let (a, b) = z(-0.03, 0.03);
            loose.tube(a, b, (0.011, 0.011), 8, light);
            for at in [-0.03, 0.03] {
                loose.tube(Vec3::new(0.0, 0.0, at - 0.004), Vec3::new(0.0, 0.0, at + 0.004), (0.012, 0.012), 8, dark);
            }
        }
        Weapon::Rocket => {
            let (a, b) = z(-0.21, 0.21);
            loose.tube(a, b, (0.024, 0.024), 8, olive);
            let (a, b) = z(-0.29, -0.21);
            loose.tube(a, b, (0.003, 0.024), 8, red);
            for k in 0..4 {
                let side = Quat::from_rotation_z(TAU * k as f32 / 4.0) * Vec3::X;
                loose.cuboid(Vec3::new(0.0, 0.0, 0.18) + side * 0.03, Vec3::new(0.012, 0.002, 0.03).abs(), Quat::from_rotation_z(TAU * k as f32 / 4.0), deep);
            }
        }
        Weapon::Grenade => {
            loose.ball(Vec3::new(0.0, 0.0, -0.01), Vec3::new(0.018, 0.018, 0.024), 1, olive);
            let (a, b) = z(0.006, 0.022);
            loose.tube(a, b, (0.019, 0.019), 8, brass);
        }
        _ => return None,
    }
    Some(loose.mesh())
}

/// Reloading as it looks in first person (see [`reload_pose`]): the
/// weapon turned (about its grip) and moved, in its own frame; its moving
/// part as the reload moves it (none: as firing has it); what's loaded
/// (none: out of sight), and whether that's the spent one (a cell, still
/// glowing); its own glow out (open); the left hand, in its frame (none:
/// out of sight).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Reloading {
    pub turn: Quat,
    pub shift: Vec3,
    pub moving: Option<Transform>,
    pub loose: Option<Vec3>,
    pub spent: bool,
    pub dark: bool,
    pub hand: Option<Vec3>,
}

impl Reloading {
    /// Nothing going on: as it's held to fire.
    pub(crate) const REST: Reloading =
        Reloading { turn: Quat::IDENTITY, shift: Vec3::ZERO, moving: None, loose: None, spent: false, dark: false, hand: None };
}

/// How far a reload is, for [`reload_pose`]: the whole clip's, from 0 to 1;
/// the shotgun's shell going in (each one's, 0 to 1), and its pump after
/// the last.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Stage {
    Whole(f32),
    Shell(f32),
    Pump(f32),
}

/// `x` from `a` to `b` (0 before, 1 after), eased in and out.
fn span(x: f32, a: f32, b: f32) -> f32 {
    smoothstep(a, b, x)
}

/// Where what's loaded into `weapon` sits when it's in: the machine gun's
/// magazine ahead of its grip (the only one that shows), the rest inside it.
fn loaded_at(weapon: Weapon) -> Vec3 {
    match weapon {
        Weapon::Gun => Vec3::new(0.0, -0.064, 0.012),
        Weapon::Smg => Vec3::new(0.0, -0.062, -0.078),
        Weapon::Shotgun => Vec3::new(0.0, 0.004, -0.07),
        Weapon::Rail => Vec3::new(0.0, 0.016, -0.075),
        Weapon::Rocket => Vec3::new(0.0, 0.004, -0.02),
        Weapon::Grenade => Vec3::new(-0.05, 0.006, -0.038),
        _ => Vec3::ZERO,
    }
}

/// What reloading `weapon` looks like at `stage` (in first person): the
/// pistol tips up, the magazine drops from its grip, the left hand brings
/// a new one and pushes it home, the slide racks; the machine gun tips
/// over, its magazine out, a new one in, the bolt pulled; the shotgun rolls
/// on its side and the left hand feeds a shell in for each one loaded, then
/// pumps it; the railgun's breech opens, the spent cell comes out glowing,
/// a new one goes in, it shuts and its glow comes back; the rocket launcher
/// comes down, a rocket's slid into the back of its tube, it goes back up;
/// the grenade launcher's drum swings out, the spent case drops out, a new
/// grenade goes in, it snaps shut. (The moment it's home is as the reload's
/// sound has it: in its last third of a second, or so.)
pub(crate) fn reload_pose(weapon: Weapon, stage: Stage) -> Reloading {
    let mut out = Reloading::REST;
    let home = loaded_at(weapon);
    // The left hand under what it holds.
    let under = |at: Vec3| at + Vec3::new(0.0, -0.035, 0.008);
    // Brought from out of sight (`from`), to `near`, then pushed `home`.
    let bring = |p: f32, (a, b, c): (f32, f32, f32), from: Vec3, near: Vec3| {
        if p < b { from.lerp(near, span(p, a, b)) } else { near.lerp(home, span(p, b, c)) }
    };
    match (weapon, stage) {
        (Weapon::Gun, Stage::Whole(p)) => {
            let tip = span(p, 0.0, 0.15) * (1.0 - span(p, 0.86, 1.0));
            out.turn = Quat::from_rotation_x(0.5 * tip) * Quat::from_rotation_z(-0.2 * tip);
            if (0.06..0.34).contains(&p) {
                let fall = span(p, 0.08, 0.32);
                out.loose = Some(home + Vec3::new(0.0, -0.3 * fall * fall, 0.02 * fall));
            } else if (0.36..0.8).contains(&p) {
                let at = bring(p, (0.36, 0.66, 0.8), Vec3::new(-0.12, -0.3, 0.06), home + Vec3::new(0.0, -0.08, 0.0));
                (out.loose, out.hand) = (Some(at), Some(under(at)));
            }
            // The slide racked, the hand on it.
            if (0.8..0.97).contains(&p) {
                let back = 0.045 * (span(p, 0.84, 0.9) - span(p, 0.9, 0.96));
                out.moving = Some(Transform::from_xyz(0.0, 0.0, back));
                out.hand = Some(Vec3::new(-0.02, 0.06, 0.03 + back).lerp(Vec3::new(-0.04, 0.0, 0.0), 1.0 - span(p, 0.8, 0.84)));
            }
        }
        (Weapon::Smg, Stage::Whole(p)) => {
            let tip = span(p, 0.0, 0.15) * (1.0 - span(p, 0.88, 1.0));
            out.turn = Quat::from_rotation_z(0.55 * tip) * Quat::from_rotation_x(0.2 * tip);
            out.loose = Some(home);
            if (0.06..0.34).contains(&p) {
                let fall = span(p, 0.08, 0.32);
                out.loose = Some(home + Vec3::new(0.0, -0.32 * fall * fall, 0.02 * fall));
            } else if (0.34..0.36).contains(&p) {
                out.loose = None;
            } else if (0.36..0.86).contains(&p) {
                let at = bring(p, (0.36, 0.76, 0.86), Vec3::new(-0.13, -0.32, -0.02), home + Vec3::new(0.0, -0.08, 0.0));
                (out.loose, out.hand) = (Some(at), Some(under(at)));
            }
            if (0.86..0.98).contains(&p) {
                let back = 0.04 * (span(p, 0.89, 0.93) - span(p, 0.93, 0.97));
                out.moving = Some(Transform::from_xyz(0.0, 0.0, back));
                out.hand = Some(Vec3::new(0.045, 0.03, -0.03 + back));
            }
        }
        // On its side; a shell from the hand into the port under it.
        (Weapon::Shotgun, Stage::Shell(p)) => {
            out.turn = Quat::from_rotation_z(-1.15) * Quat::from_rotation_x(0.15);
            if p < 0.92 {
                let at = bring(p, (0.0, 0.55, 0.9), Vec3::new(-0.06, -0.22, 0.04), home + Vec3::new(0.0, -0.05, 0.03));
                (out.loose, out.hand) = (Some(at), Some(under(at)));
            }
        }
        (Weapon::Shotgun, Stage::Pump(p)) => {
            out.turn = Quat::from_rotation_z(-1.15 * (1.0 - span(p, 0.6, 1.0)));
            let back = 0.07 * (span(p, 0.0, 0.45) - span(p, 0.45, 0.9));
            out.moving = Some(Transform::from_xyz(0.0, 0.0, back));
            out.hand = (p < 0.95).then_some(Vec3::new(0.0, -0.03, -0.2 + back));
        }
        // The breech up and back; the spent cell out of it, glowing.
        (Weapon::Rail, Stage::Whole(p)) => {
            let tip = span(p, 0.0, 0.12) * (1.0 - span(p, 0.9, 1.0));
            out.turn = Quat::from_rotation_z(0.3 * tip) * Quat::from_rotation_x(0.15 * tip);
            let open = span(p, 0.05, 0.18) * (1.0 - span(p, 0.84, 0.9));
            out.moving = Some(Transform::from_xyz(0.0, 0.035 * open, 0.03 * open));
            out.dark = (0.1..0.9).contains(&p);
            if (0.14..0.42).contains(&p) {
                // (Flicked up out of the breech and off to the side, falling
                // out of sight.)
                let u = ((p - 0.15) / 0.25).clamp(0.0, 1.0);
                (out.loose, out.spent) = (Some(home + Vec3::new(0.26 * u, 0.5 * u - 1.1 * u * u, 0.05 * u)), true);
            } else if (0.44..0.86).contains(&p) {
                let at = bring(p, (0.44, 0.72, 0.84), Vec3::new(-0.12, -0.2, 0.06), home + Vec3::new(0.0, 0.07, 0.0));
                (out.loose, out.hand) = (Some(at), Some(under(at) + Vec3::Y * 0.01));
            }
        }
        // Down, a rocket slid into the back of the tube, back up.
        (Weapon::Rocket, Stage::Whole(p)) => {
            let low = span(p, 0.0, 0.12) * (1.0 - span(p, 0.88, 1.0));
            out.turn = Quat::from_rotation_x(-0.25 * low) * Quat::from_rotation_z(0.15 * low);
            out.shift = Vec3::new(0.0, -0.06, 0.02) * low;
            if (0.1..0.86).contains(&p) {
                let at = bring(p, (0.1, 0.45, 0.85), Vec3::new(-0.12, -0.26, 0.4), home + Vec3::new(0.0, 0.0, 0.42));
                (out.loose, out.hand) = (Some(at), Some(at + Vec3::new(0.0, -0.03, 0.2)));
            }
        }
        // The drum out to the side; the case out, a grenade in, shut.
        (Weapon::Grenade, Stage::Whole(p)) => {
            let tip = span(p, 0.0, 0.12) * (1.0 - span(p, 0.88, 1.0));
            out.turn = Quat::from_rotation_z(0.45 * tip);
            let open = span(p, 0.05, 0.16) * (1.0 - span(p, 0.85, 0.9));
            let swung = Transform::from_xyz(-0.05 * open, 0.0, 0.0).with_rotation(Quat::from_rotation_z(0.6 * open));
            out.moving = Some(swung);
            if (0.14..0.4).contains(&p) {
                let fall = span(p, 0.15, 0.38);
                out.loose = Some(home + Vec3::new(-0.04 * fall, -0.24 * fall * fall, 0.12 * fall));
            } else if (0.44..0.86).contains(&p) {
                let at = bring(p, (0.44, 0.74, 0.85), Vec3::new(-0.15, -0.26, 0.02), home + Vec3::new(-0.03, 0.0, 0.07));
                (out.loose, out.hand) = (Some(at), Some(under(at)));
            }
        }
        _ => {}
    }
    out
}

/// How far the body's left hand has gone to the weapon in the other,
/// reloading it at `stage` (third person: 0 to 1, there and back over the
/// reload; the shotgun's there all through, feeding it shells).
pub(crate) fn reaching(stage: Stage) -> f32 {
    match stage {
        Stage::Whole(p) => span(p, 0.08, 0.3) * (1.0 - span(p, 0.82, 0.98)),
        Stage::Shell(_) => 1.0,
        Stage::Pump(p) => 1.0 - span(p, 0.6, 1.0),
    }
}

/// Where the reload's got to, for [`reload_pose`] (none: it isn't going
/// on): `left` of it to go (the arsenal's), or the shotgun's pump `pump`
/// seconds in after the last shell.
fn stage_of(weapon: Weapon, left: Option<f32>, pump: Option<f32>) -> Option<Stage> {
    match (left.zip(weapon.clip()), pump) {
        (Some((left, clip)), _) if clip.one_by_one => Some(Stage::Shell(1.0 - left / clip.time)),
        (Some((left, clip)), _) => Some(Stage::Whole(1.0 - left / clip.time)),
        (None, Some(t)) if weapon == Weapon::Shotgun => Some(Stage::Pump(t / PUMP)),
        _ => None,
    }
}

/// What's loaded showing when it isn't being reloaded: the machine gun's
/// magazine, ahead of its grip.
fn loose_at_rest(weapon: Weapon) -> Option<Vec3> {
    (weapon == Weapon::Smg).then(|| loaded_at(weapon))
}

/// How the moving part of `weapon` sits `t` seconds after a shot: the
/// pistol's slide and the shotgun's pump back and home again, the railgun's
/// coil up the rails, the rocket's nose gone until the next is in, the
/// drum turning on, the gravity gun's prongs spread while it `holds`, the
/// charge gone till the next is brought up (if it `holds` another).
fn moving_part(weapon: Weapon, t: f32, holds: bool) -> Transform {
    let k = kick(t);
    match weapon {
        Weapon::Shotgun => Transform::from_xyz(0.0, 0.0, 0.07 * (1.0 - ((t - 0.3) / 0.25).abs()).clamp(0.0, 1.0)),
        Weapon::Smg => Transform::from_xyz(0.0, 0.0, 0.03 * k),
        Weapon::Rail => Transform::from_xyz(0.0, 0.0, -0.26 * (1.0 - t / 0.5).max(0.0)),
        Weapon::Rocket => Transform::from_xyz(0.0, 0.0, 0.12 * (1.0 - ((t - 0.35) / 0.4).clamp(0.0, 1.0))),
        Weapon::Grenade => {
            let turned = ((t / 0.3).min(1.0) - 1.0) * TAU / 6.0;
            Transform::from_translation(Vec3::new(0.0, 0.006, 0.0))
                .with_rotation(Quat::from_rotation_z(turned))
                .mul_transform(Transform::from_xyz(0.0, -0.006, 0.0))
        }
        Weapon::Gravity => {
            let spread = if holds { 1.35 } else { 1.0 + 0.5 * k };
            Transform::from_xyz(0.0, 0.014 * (1.0 - spread), 0.0).with_scale(Vec3::new(spread, spread, 1.0))
        }
        Weapon::Hammer => Transform::IDENTITY,
        Weapon::Charges => {
            let come = smoothstep(0.16, 0.4, t);
            if holds && come > 0.0 { Transform::from_xyz(0.0, -0.16 * (1.0 - come), 0.05 * (1.0 - come)) } else { Transform::from_scale(Vec3::splat(1e-4)) }
        }
        _ => Transform::from_xyz(0.0, 0.0, 0.035 * k),
    }
}

/// The flash at the muzzle: a star.
fn flash_mesh() -> Mesh {
    let mut flash = Shape::default();
    flash.star(5, 0.022, 0.075, Color::WHITE);
    flash.mesh()
}

/// The first-person arm, the same as the body's in third person: its round
/// hand (in the gun's frame, as big against the gun as the body's is, round
/// the grip) and its forearm, one unit long along +z and a unit across at
/// the wrist, to stretch out to the elbow.
fn fist_meshes() -> [Mesh; 2] {
    let mut fist = Shape::default();
    fist.ball(Vec3::ZERO, Vec3::splat(0.065 / HAND_GUN), 1, grey());
    let mut forearm = Shape::default();
    forearm.tube(Vec3::ZERO, Vec3::Z, (1.0, 0.045 / 0.04), 6, grey());
    [fist.mesh(), forearm.mesh()]
}

/// The surfboard: how long it is, where its nose is and half its width.
const BOARD_LENGTH: f32 = 1.35;
const BOARD_NOSE: f32 = -0.7;
const BOARD_WIDTH: f32 = 0.23;

/// The surfboard, its nose along -z and the top of its deck at y = 0 in the
/// middle: pointed at the nose, squared off at the tail, the ends turned up
/// a little. And what glows: strips along the deck's edges and two hover
/// pads underneath.
fn board_meshes() -> [Mesh; 2] {
    let (deck, rail, bottom) = (srgb(64, 64, 70), srgb(190, 190, 190), srgb(151, 151, 151));
    // Across the board at `u` (0 at the nose, 1 at the tail): how far
    // along, half the width, the top's height and the thickness.
    let section = |u: f32| {
        let w = if u < 0.45 {
            BOARD_WIDTH * (1.0 - ((0.45 - u) / 0.45).powi(2)).max(0.0).powf(0.7)
        } else {
            BOARD_WIDTH * (1.0 - 0.45 * ((u - 0.45) / 0.55).powi(2))
        };
        let y = 0.07 * ((0.3 - u) / 0.3).max(0.0).powi(2) + 0.025 * ((u - 0.85) / 0.15).max(0.0).powi(2);
        (BOARD_NOSE + BOARD_LENGTH * u, w, y, 0.018 + 0.032 * (PI * u).sin().max(0.0).sqrt())
    };
    // Round each section: the edges of the top, a rail, the edges of the
    // bottom, the other rail. Faces take the colour of the corner they
    // start from.
    let ring = |(z, w, y, t): (f32, f32, f32, f32)| {
        [(-0.8 * w, y), (0.8 * w, y), (w, y - 0.45 * t), (0.75 * w, y - t), (-0.75 * w, y - t), (-w, y - 0.45 * t)]
            .map(|(x, y)| Vec3::new(x, y, z))
    };
    let colors = [deck, rail, rail, bottom, rail, rail];
    let (mut body, mut glow) = (Shape::default(), Shape::default());
    // Closer together towards the nose, where it curves most.
    let us: Vec<f32> = (0..=24).map(|i| (i as f32 / 24.0).powf(1.4)).collect();
    for u in us.windows(2) {
        let (sa, sb) = (section(u[0]), section(u[1]));
        let (a, b) = (ring(sa), ring(sb));
        let inside = Vec3::new(0.0, (sa.2 - 0.5 * sa.3 + sb.2 - 0.5 * sb.3) * 0.5, (sa.0 + sb.0) * 0.5);
        for k in 0..6 {
            let j = (k + 1) % 6;
            body.quad([a[k], a[j], b[j], b[k]], inside, colors[k]);
        }
        if u[0] >= 0.1 && u[1] <= 0.93 {
            for side in [-1.0, 1.0] {
                let at = |(z, w, y, _): (f32, f32, f32, f32), off: f32| Vec3::new(side * (0.8 * w - off), y + 0.003, z);
                glow.quad([at(sa, 0.012), at(sb, 0.012), at(sb, 0.035), at(sa, 0.035)], inside, Color::WHITE);
            }
        }
    }
    let end = section(1.0);
    let middle = Vec3::new(0.0, end.2 - 0.5 * end.3, end.0);
    let tail = ring(end);
    for k in 0..6 {
        body.tri(middle, tail[k], tail[(k + 1) % 6], middle - Vec3::Z * 0.1, rail);
    }
    for u in [0.3, 0.72] {
        let (z, _, y, t) = section(u);
        glow.ball(Vec3::new(0.0, y - t - 0.004, z), Vec3::new(0.085, 0.012, 0.11), 1, Color::WHITE);
    }
    [body.mesh(), glow.mesh()]
}

/// The hang glider, its hang point (on the keel, over the pilot) at the
/// origin, its nose along -z: a striped sail (seen from above and below)
/// billowing between its leading edges and the keel, the frame of tubes,
/// the A-frame down to the control bar in front of the pilot, and the strap
/// the pilot hangs from. About 9 m across, 14 m² of sail.
fn glider_mesh() -> Mesh {
    let (orange, white, blue, tube) = (srgb(240, 124, 44), srgb(238, 236, 228), srgb(58, 108, 196), srgb(70, 72, 78));
    let mut g = Shape::default();
    let nose = Vec3::new(0.0, 0.25, -1.7);
    let keel = Vec3::new(0.0, 0.2, 1.4);
    let tip = |s: f32| (Vec3::new(4.6 * s, 0.05, 0.6), Vec3::new(4.5 * s, 0.05, 1.0));
    // Across (u, out to a tip) and back (v, from the leading edge).
    let at = |u: f32, v: f32| {
        let (front, back) = tip(u.signum());
        let lead = nose.lerp(front, u.abs());
        let trail = keel.lerp(back, u.abs());
        lead.lerp(trail, v) + Vec3::Y * (0.2 * (PI * v).sin() * (1.0 - u.abs()))
    };
    let (across, back) = (12, 4);
    for i in 0..across {
        for j in 0..back {
            for side in [-1.0f32, 1.0] {
                let (u0, u1) = (side * i as f32 / across as f32, side * (i + 1) as f32 / across as f32);
                let (v0, v1) = (j as f32 / back as f32, (j + 1) as f32 / back as f32);
                let q = [at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1)];
                let color = match i {
                    0 | 1 => blue,
                    k if k % 3 == 2 => white,
                    _ => orange,
                };
                let middle = (q[0] + q[2]) * 0.5;
                // Both faces: one seen from above, one from below.
                g.quad(q, middle - Vec3::Y, color);
                g.quad(q, middle + Vec3::Y, color.darker(0.15));
            }
        }
    }
    let r = 0.03;
    g.tube(nose, keel, (r, r), 5, tube);
    for side in [-1.0, 1.0] {
        g.tube(nose, tip(side).0, (r, r * 0.7), 5, tube);
        g.tube(Vec3::new(0.0, 0.12, 0.15), Vec3::new(2.4 * side, 0.08, 0.35), (r, r), 5, tube);
        g.tube(Vec3::new(0.0, 0.15, -0.35), Vec3::new(0.65 * side, -1.3, -0.75), (0.02, 0.02), 5, tube);
    }
    g.tube(Vec3::new(-0.68, -1.3, -0.75), Vec3::new(0.68, -1.3, -0.75), (0.022, 0.022), 5, tube);
    // (Back to the harness at the hips, behind the eye.)
    g.tube(Vec3::new(0.0, 0.15, 0.3), Vec3::new(0.0, -1.1, 0.45), (0.012, 0.012), 4, srgb(30, 30, 34));
    g.mesh()
}

/// Where the glider's hang point is above the pilot's middle (m).
const HANG: f32 = 1.4;

/// The javelin, in the sprite's gold: a shaft tapering to a pale point at
/// the tip ([`LEAD`] along -z from the grip, at the origin, which is bound
/// in a darker band) and a little at the tail.
fn javelin_mesh() -> Mesh {
    let (gold, band, point) = (srgb(255, 215, 119), srgb(196, 150, 70), srgb(255, 238, 190));
    let at = |z: f32| Vec3::new(0.0, 0.0, z);
    let mut j = Shape::default();
    j.tube(at(0.3), at(0.2), (0.012, 0.02), 6, gold);
    j.tube(at(0.2), at(0.08), (0.02, 0.02), 6, gold);
    j.tube(at(0.08), at(-0.08), (0.023, 0.023), 6, band);
    j.tube(at(-0.08), at(-LEAD + 0.32), (0.02, 0.018), 6, gold);
    j.tube(at(-LEAD + 0.32), at(-LEAD), (0.018, 0.002), 6, point);
    j.mesh()
}

/// The muzzle flash seen from outside: the star, and crossed spikes along the
/// barrel so it shows from the side too.
fn burst_mesh() -> Mesh {
    let mut burst = Shape::default();
    burst.star(5, 0.022, 0.075, Color::WHITE);
    for rot in [Quat::IDENTITY, Quat::from_rotation_z(FRAC_PI_2)] {
        let at = |x: f32, z: f32| rot * Vec3::new(x, 0.0, z);
        burst.quad([at(0.0, 0.01), at(0.035, -0.05), at(0.0, -0.17), at(-0.035, -0.05)], rot * Vec3::Y, Color::WHITE);
    }
    burst.mesh()
}

pub(crate) fn load(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let mut add = |m: Mesh| meshes.add(m);
    let builds: [fn(Color) -> Vec<Mesh>; 3] = [walker_meshes, fly_meshes, centipede_meshes];
    let [walker, fly, centipede] =
        builds.map(|build| (0..COLORS.len()).map(|c| build(side_color(c)).into_iter().map(&mut add).collect()).collect::<Vec<_>>());
    let player: Vec<Handle<Mesh>> = walker_meshes(grey()).into_iter().map(&mut add).collect();
    let ghost = ghost_meshes().into_iter().map(&mut add).collect();
    let (stalker, stalker_legs) = stalker_meshes();
    let stalker: [Vec<Handle<Mesh>>; 3] = stalker.map(|parts| parts.into_iter().map(&mut add).collect());
    let stalker_legs = stalker_legs.into_iter().map(|pair| pair.map(&mut add)).collect();
    let kinds: Vec<Vec<Vec<Handle<Mesh>>>> = Species::ALL
        .iter()
        .map(|s| {
            let colours = if s.tinted() { COLORS.len() } else { 1 };
            (0..colours).map(|c| kind_meshes(*s, side_color(c)).into_iter().map(&mut add).collect()).collect()
        })
        .collect();
    let arms = ARMS.iter().map(|w| arm_meshes(*w).map(&mut add)).collect();
    let loose = ARMS.iter().map(|w| loose_mesh(*w).map(&mut add)).collect();
    let shards = shard_meshes(&mut add);
    // Each pair of eyes, an eye at a time.
    let of = |species: Species, part: usize| kinds[species as usize].iter().map(move |parts: &Vec<Handle<Mesh>>| parts[part].clone());
    let pairs: Vec<Handle<Mesh>> = (walker.iter().map(|parts: &Vec<Handle<Mesh>>| parts[walker::EYES].clone()))
        .chain(centipede.iter().map(|parts: &Vec<Handle<Mesh>>| parts[centipede::EYES].clone()))
        .chain([player[walker::EYES].clone(), stalker[0][walker::EYES].clone(), stalker[1][walker::EYES].clone()])
        .chain(of(Species::Brute, brute::EYES))
        .chain(of(Species::Spitter, spitter::EYES))
        .chain(of(Species::Hopper, hopper::EYES))
        .collect();
    let mut eyes = std::collections::HashMap::new();
    for pair in pairs {
        if let Some(each) = meshes.get(&pair).and_then(halves) {
            eyes.insert(pair.id(), each.into_iter().map(|(mesh, middle, half)| (meshes.add(mesh), middle, half)).collect());
        }
    }
    let mut add = |m: Mesh| meshes.add(m);
    let star = add(flash_mesh());
    let burst = add(burst_mesh());
    let board = board_meshes().map(&mut add);
    let glider = add(glider_mesh());
    let fist = fist_meshes().map(&mut add);
    let orb = add(Sphere::new(1.0).mesh().ico(2).expect("valid icosphere"));
    let javelin = JavelinLook {
        mesh: add(javelin_mesh()),
        material: materials.add(StandardMaterial { perceptual_roughness: 0.55, reflectance: 0.3, ..default() }),
    };
    commands.insert_resource(javelin.clone());
    commands.insert_resource(ArrowLook {
        mesh: add(arrow_mesh()),
        material: materials.add(StandardMaterial { perceptual_roughness: 0.6, reflectance: 0.3, ..default() }),
    });
    commands.insert_resource(ModelAssets {
        walker,
        fly,
        centipede,
        stalker,
        stalker_legs,
        stalker_skin: (0..COLORS.len())
            .map(|c| materials.add(StandardMaterial { base_color: side_color(c), perceptual_roughness: 0.85, reflectance: 0.15, ..default() }))
            .collect(),
        ghost,
        ghost_skin: materials.add(StandardMaterial { perceptual_roughness: 0.7, reflectance: 0.2, ..default() }),
        kinds,
        wild: materials.add(StandardMaterial { perceptual_roughness: 0.85, reflectance: 0.15, ..default() }),
        player,
        skin: materials.add(StandardMaterial { perceptual_roughness: 0.85, reflectance: 0.15, ..default() }),
        burst,
        // (Lit as anything else is: only the eyes glow.)
        body: (0..COLORS.len()).map(|_| materials.add(StandardMaterial { perceptual_roughness: 0.85, reflectance: 0.15, ..default() })).collect(),
        glow: materials.add(StandardMaterial { base_color: srgb(255, 214, 96), unlit: true, ..default() }),
        shut: materials.add(StandardMaterial { base_color: srgb(40, 34, 30), perceptual_roughness: 0.9, ..default() }),
        hurt: materials.add(StandardMaterial { emissive: LinearRgba::rgb(6.0, 2.4, 2.2), ..default() }),
        arms,
        loose,
        star,
        metal: materials.add(StandardMaterial { perceptual_roughness: 0.45, metallic: 0.2, reflectance: 0.5, ..default() }),
        cold: materials.add(StandardMaterial { base_color: srgb(120, 220, 255), unlit: true, ..default() }),
        flash: materials.add(StandardMaterial {
            base_color: srgb(255, 225, 158),
            unlit: true,
            alpha_mode: AlphaMode::Add,
            cull_mode: None,
            fog_enabled: false,
            ..default()
        }),
        board,
        glider,
        javelin,
        arm: fist,
        shards,
        halves: eyes,
        orb,
    });
}

// ---------------------------------------------------------------------------
// Creatures

/// The model of a [`Creature`] (on the creature's entity).
#[derive(Component)]
pub struct Rig {
    root: Entity,
    parts: Vec<Entity>,
    /// Through the walk cycle (a centipede's legs).
    phase: f32,
    /// How much it's chasing (eased).
    hunt: f32,
    /// How far into what it's up to (its head down, its legs in, a
    /// centipede's head reared, eased).
    ease: f32,
    time: f32,
    flashing: bool,
    /// Which way each part flies when it dies, and how it tumbles; and
    /// whether it has.
    scatter: Vec<(Vec3, Vec3)>,
    torn: bool,
    /// Where the fly's eye looks.
    gaze: Quat,
    /// What an armed one holds.
    held: Option<Held>,
    /// A centipede's segments.
    segments: Vec<SegmentRig>,
    /// Time since it was last posed (s), and whether it ever has been.
    idle: f32,
    posed: bool,
    /// Flinching from hits.
    flinch: Flinching,
    /// Where each part hangs, and from which ([`joints_for`]).
    joints: Vec<(Option<usize>, Vec3)>,
    /// A stalker's feet, one a leg, and how far its body's turned on its
    /// legs (rad, eased).
    feet: Vec<Foot>,
    twist: f32,
    /// How a stalker's drawn standing, and how far from where its middle
    /// is: easing after it to the surface it's on (none yet: as it is).
    righting: Option<(Quat, Vec3)>,
    /// Where its middle was and which way it stood, the frame before.
    was: (Vec3, Vec3),
}

/// One of a stalker's feet: where it is in the world; taking a step, where
/// from and where to, and how far through it is (1: it's down).
#[derive(Clone, Copy, Debug)]
struct Foot {
    at: Vec3,
    from: Vec3,
    to: Vec3,
    step: f32,
}

#[cfg(test)]
impl Rig {
    /// Its parts, in the order of its kind's joints.
    pub(crate) fn parts(&self) -> &[Entity] {
        &self.parts
    }
}

impl Rig {
    /// Whichever of its parts (a centipede's segments) is nearest `at`, by
    /// where it's jointed on, and where that is: for what sticks in it.
    pub(crate) fn part_near(&self, at: Vec3, places: &Query<&GlobalTransform>) -> Option<(Entity, GlobalTransform)> {
        let all = self.parts.iter().copied().chain(self.segments.iter().map(|s| s.root));
        all.filter_map(|e| Some((e, *places.get(e).ok()?))).min_by(|a, b| a.1.translation().distance(at).total_cmp(&b.1.translation().distance(at)))
    }

    /// A centipede's segments' own roots (each with its body, legs and the
    /// rest under it), head first, as [`Brain::segments`] has them.
    pub(crate) fn segment_roots(&self) -> impl Iterator<Item = Entity> + '_ {
        self.segments.iter().map(|s| s.root)
    }
}

#[derive(Component)]
pub(crate) struct RigRoot;

/// A part of a model that moves (a centipede's segment has no mesh of its
/// own, just its parts).
#[derive(Component)]
pub(crate) struct Part;

/// What an armed creature holds and how far it's raised (eased): the
/// weapon in a walker model's hand, and one beside the sprite in its place.
/// A fly's hangs under it and a ghost's floats beside it, with either.
/// (Energy balls go round them instead.)
struct Held {
    model: Option<Entity>,
    sprite: Entity,
    raise: f32,
    /// A bow's limbs, string and arrow, drawn back as it draws.
    bow: Option<[Entity; 3]>,
    /// A sword or a hammer: how it sits in the fist as it's swung, when
    /// the model was last posed ([`swing_arm`]).
    swung: Option<Transform>,
}

/// For the sprites, what a walker holds beside them.
#[derive(Component)]
struct SpriteWeapon;

/// One of a centipede's segments: where it is, its body (or head, and
/// eyes), its legs (right and left) and whether it's flashing.
struct SegmentRig {
    root: Entity,
    body: Entity,
    eyes: Option<Entity>,
    /// The head's fangs (left, right).
    fangs: Option<[Entity; 2]>,
    legs: [Entity; 2],
    flashing: bool,
    /// Drawn a little behind where it is going from one face to another
    /// (round an edge, onto a wall): how far off it's drawn, where it was
    /// last frame and which way up it's drawn (none: not drawn yet).
    shown: Option<(Vec3, Vec3, Vec3)>,
}

/// Parts that always glow.
fn glows(species: Species, k: usize) -> bool {
    matches!(
        (species, k),
        (Species::Walker, walker::EYES)
            | (Species::Fly, fly::PUPIL)
            | (Species::Brute, brute::EYES)
            | (Species::Bomber, bomber::SPARK)
            | (Species::Spitter, spitter::EYES)
            | (Species::Hopper, hopper::EYES)
            | (Species::Stalker, walker::EYES)
    )
}

/// What a creature's model is made of: its side's colours; a ghost's own;
/// the wildlife's and the statues' as they're painted.
fn skin(assets: &ModelAssets, b: &Brain) -> Handle<StandardMaterial> {
    skin_of(assets, b.species, b.colour)
}

/// [`skin`] for `species` in colour `colour`.
fn skin_of(assets: &ModelAssets, species: Species, colour: usize) -> Handle<StandardMaterial> {
    match species {
        Species::Ghost => assets.ghost_skin.clone(),
        Species::Statue => assets.wild.clone(),
        Species::Stalker => assets.stalker_skin[colour].clone(),
        species if !species.fights() => assets.wild.clone(),
        _ => assets.body[colour].clone(),
    }
}

/// A creature's model standing still, in the pose its parts are built in
/// (from the same meshes and joints as in play), in colour `colour` (of
/// [`COLORS`]), facing -z, every part of it on `layers` (they aren't
/// passed down): for a picture of it. A centipede's a head and a few
/// segments. Its root.
pub(crate) fn still_model(commands: &mut Commands, assets: &ModelAssets, species: Species, colour: usize, layers: &bevy::camera::visibility::RenderLayers) -> Entity {
    let root = commands.spawn((Transform::default(), Visibility::default(), layers.clone())).id();
    let colour = if species.tinted() { colour } else { 0 };
    let mut spawned = Vec::new();
    match species {
        Species::Centipede => {
            for k in 0..4 {
                let s = centipede_segment(commands, assets, colour, k == 0, root);
                commands.entity(s.root).insert(Transform::from_xyz(0.0, 0.0, k as f32 * crate::enemies::SPACING));
                commands.entity(s.legs[1]).insert(Transform::from_rotation(Quat::from_rotation_y(PI)));
                spawned.extend([s.root, s.body].into_iter().chain(s.eyes).chain(s.fangs.into_iter().flatten()).chain(s.legs));
            }
        }
        species => {
            // (A stalker as one's typically built, standing on its legs.)
            let build = crate::enemies::Build::typical();
            let (joints, stood) = match species {
                Species::Stalker => {
                    let joints = stalker_joints(&build);
                    let mut pose: Vec<Transform> = joints.iter().map(|(_, at)| Transform::from_translation(*at)).collect();
                    pose[walker::PELVIS].translation.y -= build.drop();
                    let feet: Vec<Vec3> = build.legs.iter().map(foot_rest).collect();
                    bend_legs(&build, &feet, &mut pose);
                    (joints, pose)
                }
                _ => (joints_of(species).to_vec(), joints_of(species).iter().map(|(_, at)| Transform::from_translation(*at)).collect()),
            };
            let meshes: Vec<Handle<Mesh>> = match species {
                Species::Walker => assets.walker[colour].clone(),
                Species::Ghost => assets.ghost.clone(),
                Species::Fly => assets.fly[colour].clone(),
                Species::Stalker => stalker_looks(assets, &build),
                _ => assets.kinds[species as usize][colour].clone(),
            };
            let mut parts: Vec<Entity> = Vec::new();
            for (k, ((parent, _), at)) in joints.iter().zip(stood).enumerate() {
                let material = if glows(species, k) { assets.glow.clone() } else { skin_of(assets, species, colour) };
                let parent = parent.map_or(root, |p| parts[p]);
                let look = (Mesh3d(meshes[k].clone()), MeshMaterial3d(material));
                parts.push(commands.spawn((look, at, ChildOf(parent))).id());
            }
            spawned = parts;
        }
    }
    for e in spawned {
        commands.entity(e).insert(layers.clone());
    }
    root
}

/// A weapon to hold as a child of `parent`: a gun or a launcher (its grip
/// at the origin, the barrel along -z) or a javelin (likewise).
/// And for a bow, its string and its arrow (to draw them back), as at rest;
/// for the ball and chain cannon, the ball in its mouth and its bead.
fn weapon_model(commands: &mut Commands, assets: &ModelAssets, weapon: Weapon, parent: Entity) -> (Entity, Option<[Entity; 3]>) {
    let root = commands.spawn((Transform::default(), Visibility::Inherited, ChildOf(parent))).id();
    let parts: Vec<(&Handle<Mesh>, &Handle<StandardMaterial>)> = match (weapon, arm(weapon)) {
        (_, Some(k)) => {
            let glow = third_material(assets, weapon);
            vec![(&assets.arms[k][0], &assets.metal), (&assets.arms[k][1], &assets.metal), (&assets.arms[k][2], glow)]
        }
        (Weapon::Javelin, _) => vec![(&assets.javelin.mesh, &assets.javelin.material)],
        _ => Vec::new(),
    };
    let [_, string, arrow] = bow_parts(0.0, 1.0, 10.0);
    let spawned: Vec<Entity> = parts
        .into_iter()
        .enumerate()
        .map(|(k, (mesh, material))| {
            let tf = match (weapon, k) {
                (Weapon::Bow, 1) => string,
                (Weapon::Bow, 2) => arrow,
                _ => Transform::default(),
            };
            commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), tf, ChildOf(root))).id()
        })
        .collect();
    (root, matches!(weapon, Weapon::Bow | Weapon::Chain).then(|| [spawned[0], spawned[1], spawned[2]]))
}

/// A centipede's segment (the head, if `head`) as a child of `parent`.
fn centipede_segment(commands: &mut Commands, assets: &ModelAssets, colour: usize, head: bool, parent: Entity) -> SegmentRig {
    use centipede::*;
    let (meshes, skin) = (&assets.centipede[colour], &assets.body[colour]);
    let root = commands.spawn((Part, Transform::default(), Visibility::Inherited, ChildOf(parent))).id();
    let mut part = |mesh: usize, material: &Handle<StandardMaterial>| {
        let look = (Mesh3d(meshes[mesh].clone()), MeshMaterial3d(material.clone()));
        commands.spawn((Part, look, Transform::default(), ChildOf(root))).id()
    };
    let body = part(if head { HEAD } else { BODY }, skin);
    let eyes = head.then(|| part(EYES, &assets.glow));
    let fangs = head.then(|| FANGS.map(|k| part(k, skin)));
    let legs = [part(LEG, skin), part(LEG, skin)];
    SegmentRig { root, body, eyes, fangs, legs, flashing: false, shown: None }
}

/// Give every new creature its model, hidden or shown as the switch says,
/// and an armed one its weapon.
pub(crate) fn rig_new_creatures(
    mut commands: Commands,
    assets: Option<Res<ModelAssets>>,
    game: Res<GameState>,
    creatures: Query<(Entity, &Creature), Added<Creature>>,
) {
    let Some(assets) = assets else { return };
    for (entity, c) in &creatures {
        let b = &c.brain;
        let side = b.colour;
        let (sprite, model) = looks(game.models);
        for &s in &c.sprites {
            commands.entity(s).insert(sprite);
        }
        let root = commands.spawn((RigRoot, Transform::default(), model, ChildOf(entity))).id();
        let mut parts: Vec<Entity> = Vec::new();
        let mut segments = Vec::new();
        match b.species {
            Species::Centipede => {
                let mut segment = |k: usize| centipede_segment(&mut commands, &assets, b.colour, k == 0, root);
                segments = (0..b.segments.len()).map(&mut segment).collect();
            }
            species => {
                let meshes: Vec<Handle<Mesh>> = match species {
                    Species::Walker => assets.walker[side].clone(),
                    Species::Ghost => assets.ghost.clone(),
                    Species::Fly => assets.fly[side].clone(),
                    Species::Stalker => stalker_looks(&assets, &b.build),
                    _ => assets.kinds[species as usize][if species.tinted() { side } else { 0 }].clone(),
                };
                for (k, (parent, at)) in joints_for(b).iter().enumerate() {
                    let material = if glows(species, k) { assets.glow.clone() } else { skin(&assets, b) };
                    let parent = parent.map_or(root, |p| parts[p]);
                    let look = (Mesh3d(meshes[k].clone()), MeshMaterial3d(material));
                    parts.push(commands.spawn((Part, look, Transform::from_translation(*at), ChildOf(parent))).id());
                }
            }
        }
        let held = (b.weapon == Weapon::Javelin || arm(b.weapon).is_some()).then(|| {
            let (beside, _) = weapon_model(&mut commands, &assets, b.weapon, entity);
            // (Those with hands: a walker, and a stalker, which has a
            // walker's.)
            let walker = matches!(b.species, Species::Walker | Species::Stalker);
            if walker {
                commands.entity(beside).insert((SpriteWeapon, sprite));
            }
            // (In the left hand, a bow.)
            let hand = parts.get(walker::FOREARMS[holding_hand(b.weapon)]).copied();
            let (model, bow) = match hand.filter(|_| walker) {
                Some(hand) => {
                    let (model, bow) = weapon_model(&mut commands, &assets, b.weapon, hand);
                    (Some(model), bow.filter(|_| b.weapon == Weapon::Bow))
                }
                None => (None, None),
            };
            Held { model, sprite: beside, raise: 0.0, bow, swung: None }
        });
        // Scattering when killed: outwards and up, tumbling, from a hash
        // of the entity so each one comes apart its own way.
        let mut seed = entity.to_bits().wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut rand = || {
            seed ^= seed >> 29;
            seed = seed.wrapping_mul(0xBF58_476D_1CE4_E5B9);
            (seed >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
        };
        let scatter = (0..parts.len())
            .map(|_| (Vec3::new(rand(), 0.6 + 0.5 * rand().abs(), rand()) * 2.2, Vec3::new(rand(), rand(), rand()) * 9.0))
            .collect();
        let time = rand().abs() * 10.0;
        let (phase, hunt, gaze) = (0.0, 0.0, Quat::IDENTITY);
        let flinch = Flinching::default();
        let (joints, feet) = (joints_for(b), Vec::new());
        let rig = Rig { root, parts, phase, hunt, ease: 0.0, time, flashing: false, scatter, torn: false, gaze, held, segments, idle: 0.0, posed: false, flinch, joints, feet, twist: 0.0, righting: None, was: (Vec3::ZERO, Vec3::Y) };
        commands.entity(entity).insert(rig);
    }
}

/// Whether sprites and models show: (sprite, model).
fn looks(models: bool) -> (Visibility, Visibility) {
    if models { (Visibility::Hidden, Visibility::Inherited) } else { (Visibility::Inherited, Visibility::Hidden) }
}

/// Sprites or models, as the switch says.
#[allow(clippy::type_complexity)]
fn switch(
    game: Res<GameState>,
    mut was: Local<Option<bool>>,
    mut sprites: Query<&mut Visibility, (Or<(With<CreatureSprite>, With<SpriteWeapon>)>, Without<RigRoot>)>,
    mut roots: Query<&mut Visibility, (With<RigRoot>, Without<CreatureSprite>, Without<SpriteWeapon>)>,
) {
    if *was == Some(game.models) {
        return;
    }
    *was = Some(game.models);
    let (sprite, model) = looks(game.models);
    for mut v in &mut sprites {
        v.set_if_neq(sprite);
    }
    for mut v in &mut roots {
        v.set_if_neq(model);
    }
}

/// Rotation about x, then y and z.
fn turn(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(EulerRot::ZYX, z, y, x)
}

/// Turned to look along `dir`, level (no roll).
fn facing(dir: Vec3) -> Quat {
    let dir = dir.normalize_or(Vec3::NEG_Z);
    Quat::from_rotation_y((-dir.x).atan2(-dir.z)) * Quat::from_rotation_x(dir.y.clamp(-1.0, 1.0).asin())
}

/// A shot's kick, `t` seconds after it: sharp, then easing back (1 to 0).
fn kick(t: f32) -> f32 {
    if t < 0.03 { t / 0.03 } else { (-(t - 0.03) / 0.08).exp() }
}

/// Where a weapon sits on a walker's forearm (raised by `raise`): the gun's
/// grip in the fist, its barrel along the arm; the javelin held up past the
/// arm, coming round to point along it as it's raised. Tiny unless `shown`.
fn hand_grip(weapon: Weapon, raise: f32, shown: bool) -> Transform {
    let grip = weapon_grip(weapon, raise);
    if shown { grip } else { grip.with_scale(Vec3::splat(1e-4)) }
}

/// Swords and hammers are held across the fist, the handle through it
/// from the thumb to the little finger as a hand with a thumb would hold
/// one: the blade (or the head) out of the thumb's side, along the
/// forearm's -z. Here, in the weapon's own frame, is where the hand closes
/// round the handle.
const SWUNG_GRIP: Vec3 = Vec3::new(0.0, 0.0, 0.012);

/// How `weapon` sits in the fist, in the forearm's frame, held up
/// (`raise` 1) or down: a gun by its grip, along the forearm; a sword or a
/// hammer across it; a bow by its middle, tipped forward down by the side
/// and lying along the arm (its string to the body) held up; a javelin drawn
/// back over the shoulder, then along the arm.
fn weapon_grip(weapon: Weapon, raise: f32) -> Transform {
    let along = Quat::from_rotation_x(-FRAC_PI_2);
    let (translation, rotation, scale) = match weapon {
        Weapon::Javelin => (HAND_GRIP, Quat::from_rotation_x(SPEAR_UP).slerp(along, raise), 1.0),
        Weapon::Sword | Weapon::Hammer => (HAND - SWUNG_GRIP * HAND_GUN, Quat::IDENTITY, HAND_GUN),
        Weapon::Bow => (HAND, Quat::from_rotation_x(-BOW_CARRIED).slerp(along, raise), HAND_GUN),
        _ => (HAND_GRIP, along, HAND_GUN),
    };
    Transform { translation, rotation, scale: Vec3::splat(scale) }
}

/// How far a bow carried down by the side is tipped forward from upright
/// (rad): its top out ahead, clear of the arm that holds it.
const BOW_CARRIED: f32 = 0.9;

/// Which hand holds `weapon`: the bow the left (0), the right drawing the
/// string; everything else the right (1).
fn holding_hand(weapon: Weapon) -> usize {
    if weapon == Weapon::Bow { 0 } else { 1 }
}

/// Where the right forearm is of a walker standing at `centre` (the middle
/// of its capsule) facing `yaw`, raising its weapon by `raise` towards
/// `target`.
fn walker_forearm(centre: Vec3, yaw: f32, target: Vec3, raise: f32) -> Transform {
    walker_forearm_turned(centre, Quat::from_rotation_y(yaw), target, raise)
}

/// [`walker_forearm`] for a walker turned `turn` (standing along whatever
/// way up that has it).
fn walker_forearm_turned(centre: Vec3, turn: Quat, target: Vec3, raise: f32) -> Transform {
    let root = Transform::from_translation(centre).with_rotation(turn);
    let standing = Motion { phase: 0.0, pace: 0.0, air: 0.0, rising: 0.5, flying: false, time: 0.0 };
    let mut local = part_transforms(&body_pose(&standing));
    if raise > 0.0 {
        let shoulder = root.transform_point(globals(&local)[walker::ARMS[1]].translation);
        let aim = root.rotation.inverse() * (target - shoulder).normalize_or(root.rotation * Vec3::NEG_Z);
        aim_arm(&mut local, aim, raise);
    }
    root.mul_transform(globals(&local)[walker::FOREARMS[1]])
}

/// Where the muzzle is of the `weapon` a walker standing at `centre`,
/// turned `turn` (its frame turned to its heading: `Frame::turned`), holds
/// up at `target`: posed standing, which is near enough while it moves too.
/// For the line along a shot.
pub fn walker_muzzle(centre: Vec3, turn: Quat, target: Vec3, weapon: Weapon) -> Vec3 {
    walker_forearm_turned(centre, turn, target, 1.0).mul_transform(hand_grip(weapon, 1.0, true)).transform_point(muzzle_of(weapon))
}

/// Where the hand is of a walker standing at `centre`, turned `turn`, with
/// its arm out at `target`: where it throws from.
pub fn walker_hand(centre: Vec3, turn: Quat, target: Vec3) -> Vec3 {
    walker_forearm_turned(centre, turn, target, 1.0).transform_point(HAND_GRIP)
}

/// Where a creature without hands (a fly, a ghost) carries its weapon,
/// from its middle, facing `yaw`: under a fly, beside a ghost.
pub fn float_hold(species: Species, yaw: f32) -> Vec3 {
    match species {
        Species::Ghost => Quat::from_rotation_y(yaw) * Vec3::new(0.42, -0.12, -0.12),
        _ => Vec3::new(0.0, -0.26, 0.0),
    }
}

/// A weapon floating at `hold` (from the creature), pointing at `at`: the
/// gun by its grip, a javelin by its middle. Tiny unless `shown`.
fn float_grip(hold: Vec3, weapon: Weapon, at: Vec3, shown: bool) -> Transform {
    let rotation = facing(at - hold);
    let (offset, scale) = match weapon {
        Weapon::Javelin => (rotation * Vec3::Z * (LEAD * 0.5), 1.0),
        _ => (Vec3::ZERO, HAND_GUN),
    };
    Transform { translation: hold + offset, rotation, scale: Vec3::splat(if shown { scale } else { 1e-4 }) }
}

/// Where the muzzle is of a `weapon` floating at `hold` from `pos` (in the
/// frame `frame` its creature stands in, as it lies in the world), pointed
/// at `target`.
pub fn float_muzzle(pos: Vec3, frame: Quat, hold: Vec3, target: Vec3, weapon: Weapon) -> Vec3 {
    if frame == Quat::IDENTITY {
        let grip = float_grip(hold, weapon, target - pos, true);
        return Transform::from_translation(pos).mul_transform(grip).transform_point(muzzle_of(weapon));
    }
    let grip = float_grip(hold, weapon, frame.inverse() * (target - pos), true);
    Transform::from_translation(pos).with_rotation(frame).mul_transform(grip).transform_point(muzzle_of(weapon))
}

/// What armed creatures hold: raised at what they're aiming at, kicking
/// with each shot; a javelin gone from the hand for a moment after each
/// throw. In a walker model's hand; beside the sprite, where the model's
/// hand would be standing still; under a fly. With either looks, so the
/// weapons are always about.
fn hold_weapons(
    time: Res<Time>,
    game: Res<GameState>,
    mut creatures: Query<(&Creature, &mut Rig)>,
    mut transforms: Query<&mut Transform>,
) {
    // Frozen with the game while paused.
    let dt = if game.simulating() { time.delta_secs() } else { 0.0 };
    for (c, mut rig) in &mut creatures {
        let b = &c.brain;
        let Some(held) = &mut rig.held else { continue };
        let aiming = b.aim.is_some() || (b.weapon == Weapon::Javelin && b.since_attack < 0.4);
        let rate = if aiming { 20.0 } else { 5.0 };
        held.raise += ((aiming as u8 as f32) - held.raise) * (1.0 - (-rate * dt).exp());
        let shown = b.alive() && b.holding();
        // (In its frame, which it stands in.)
        let ahead = Quat::from_rotation_y(b.body.yaw) * Vec3::new(0.0, -0.2, -10.0);
        let target = match b.body.frame.level() {
            true => b.aim.unwrap_or(b.body.pos + ahead) - b.body.pos,
            false => b.aim.map_or(ahead, |at| b.body.frame.local(at - b.body.pos)),
        };
        if let Some(model) = held.model
            && let Ok(mut tf) = transforms.get_mut(model)
        {
            let grip = hand_grip(b.weapon, held.raise, shown);
            *tf = match held.swung.filter(|_| b.swings()) {
                Some(swung) => swung.with_scale(grip.scale),
                None => grip,
            };
        }
        if let Some(parts) = held.bow {
            let nock = smoothstep(0.3, 0.5, b.since_attack);
            for (e, tf) in parts.into_iter().zip(bow_parts(b.drawn() * BODY_DRAW, nock, b.since_attack)) {
                if let Ok(mut t) = transforms.get_mut(e) {
                    *t = tf;
                }
            }
        }
        if let Ok(mut tf) = transforms.get_mut(held.sprite) {
            *tf = match b.species {
                Species::Walker => {
                    let forearm = walker_forearm(Vec3::ZERO, b.body.yaw, target, held.raise);
                    forearm.mul_transform(hand_grip(b.weapon, held.raise, shown))
                }
                // (Turned as it stands on what it's on, in its body's frame,
                // which its entity's in.)
                Species::Stalker => {
                    let (f, turn) = (b.body.frame, b.turned());
                    let at = b.aim.map_or(turn * Vec3::new(0.0, -0.2, -10.0), |at| at - b.body.pos);
                    let forearm = walker_forearm_turned(f.local(b.middle() - b.body.pos + turn * stalker_arms(b.build.plan)), f.0.inverse() * turn, f.local(at), held.raise);
                    forearm.mul_transform(hand_grip(b.weapon, held.raise, shown))
                }
                // (A sword or a hammer floating beside it goes through the
                // swing as a hand would take it.)
                species if b.swings() => {
                    let (h, turn) = (sword::held(&b.arm.swing), Quat::from_rotation_y(b.body.yaw) * Quat::from_rotation_x(b.arm.pitch));
                    let hold = float_hold(species, b.body.yaw) + turn * (h.hand - sword::Held::REST.hand);
                    float_grip(hold, b.weapon, hold + turn * h.blade, shown)
                }
                species => float_grip(float_hold(species, b.body.yaw), b.weapon, target, shown),
            };
        }
    }
}

/// Whether a creature's model needs posing this frame: out of the main
/// camera's view (`seen` says whether its padded bounds are in it) it
/// waits, unless something can't: it's never been posed, it's just been
/// killed (tearing apart takes the pose), or its hurt flash comes or goes.
/// (In view it's posed every frame, however seldom it thinks, far off:
/// its legs go on between its thoughts as its body's drawn going on. A
/// thousand of them far off and in view are half a millisecond a frame.)
fn needs_pose(b: &Brain, rig: &Rig, seen: bool) -> bool {
    let flash = match b.species {
        Species::Centipede => rig.segments.iter().zip(&b.segments).any(|(s, seg)| (seg.hurt > 0.0) != s.flashing),
        _ => (b.hurt > 0.0 && b.alive()) != rig.flashing,
    };
    let dying = !b.alive() && !rig.torn && b.species != Species::Centipede;
    // (Getting up from lying limp, it's eased into from the ragdoll.)
    !rig.posed || dying || flash || b.rising > 0.0 || seen
}

/// Whether any of a creature's model may be in `frustum`, wherever it's
/// posed: a sphere round it, padded (a weapon held out, a pose a step
/// behind), a centipede's covering its whole length from the head; and,
/// part of it through a warp (its tail further from its head than it's
/// long), as much round its tail, where the rest of it is.
fn in_view(frustum: &bevy::camera::primitives::Frustum, b: &Brain) -> bool {
    let within = |centre: Vec3, radius: f32| frustum.intersects_sphere(&bevy::camera::primitives::Sphere { center: centre.into(), radius }, true);
    match b.species {
        Species::Centipede => {
            let reach = b.segments.len() as f32 * crate::enemies::SPACING + 1.0;
            let tail = b.segments.last().map(|s| s.pos).filter(|p| p.distance(b.body.pos) > reach);
            within(b.body.pos, reach) || tail.is_some_and(|p| within(p, reach))
        }
        species => within(b.body.pos + b.body.up() * species.lift(), species.size() * 0.75 + 1.0),
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn animate_creatures(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    camera: Query<(&Transform, &Projection), (With<MainCamera>, Without<RigRoot>, Without<Part>)>,
    assets: Option<Res<ModelAssets>>,
    mut creatures: Query<(Entity, &mut Creature, &mut Rig)>,
    mut roots: Query<&mut Transform, (With<RigRoot>, Without<Part>)>,
    mut parts: Query<(&mut Transform, Option<&mut MeshMaterial3d<StandardMaterial>>), (With<Part>, Without<RigRoot>)>,
    looks: Query<(&GlobalTransform, &Mesh3d, Option<&Aabb>), With<Part>>,
    bodies: Query<(&Transform, &GlobalTransform), (With<Creature>, Without<RigRoot>, Without<Part>)>,
    mut gibs: ResMut<Gibs>,
    (mut props, mut ragdolls, settings, eyes): (ResMut<crate::props::Props>, ResMut<crate::ragdoll::Ragdolls>, Res<PlayerSettings>, Option<Res<crate::warp_view::Eyes>>),
    mut world: ResMut<CollisionWorld>,
) {
    let Some(assets) = assets else { return };
    // Where a part's drawn, posed as it is.
    let posed = |part: Entity| looks.get(part).ok().map(|(global, ..)| *global);
    // A part flung off, from where it's drawn (`global`), as fast as `vel`
    // and tumbling.
    let fling = |commands: &mut Commands, physics: &mut Physics, gibs: &mut Gibs, part: Entity, global: GlobalTransform, material: Handle<StandardMaterial>, vel: Vec3, spin: Vec3| {
        let Ok((_, mesh, bounds)) = looks.get(part) else { return };
        let (scale, rot, at) = global.to_scale_rotation_translation();
        // (A pair of eyes: each its own piece, the two going apart.)
        if let Some(each) = assets.halves.get(&mesh.id()) {
            let whole = each.iter().map(|e| e.1).sum::<Vec3>() / each.len() as f32;
            for (k, (mesh, centre, half)) in each.iter().enumerate() {
                let middle = at + rot * (*centre * scale);
                let size = (*half * scale.abs()).clamp(Vec3::splat(0.02), Vec3::splat(0.35));
                let aside = (rot * (*centre - whole)).normalize_or_zero() * 1.2;
                let life = 6.0 + 3.0 * ((spin.x.abs() + k as f32 * 3.7) / 9.0).fract();
                let looks = (Some((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()))), None::<()>);
                let offset = Transform { translation: -*centre * scale, rotation: Quat::IDENTITY, scale };
                crate::ragdoll::fling(commands, physics, gibs, looks, offset, (middle, rot), size, (vel + aside, spin * (1.0 + 0.3 * k as f32)), life);
            }
            return;
        }
        let (centre, half) = bounds.map_or((Vec3::ZERO, Vec3::splat(0.05)), |b| (Vec3::from(b.center), Vec3::from(b.half_extents)));
        let middle = at + rot * (centre * scale);
        let size = (half * scale.abs()).clamp(Vec3::splat(0.02), Vec3::splat(0.35));
        let life = 6.0 + 3.0 * (spin.x.abs() / 9.0).fract();
        let looks = (Some((mesh.clone(), MeshMaterial3d(material))), None::<()>);
        let offset = Transform { translation: -centre * scale, rotation: Quat::IDENTITY, scale };
        crate::ragdoll::fling(commands, physics, gibs, looks, offset, (middle, rot), size, (vel, spin), life);
    };
    // A part broken into `shards` instead, each flung out from its middle
    // (as hard as `hard`) and up (`up`, as its creature stands), on as fast
    // as `vel`, tumbling.
    let shatter = |commands: &mut Commands, physics: &mut Physics, gibs: &mut Gibs, part: Entity, global: GlobalTransform, shards: &Shards, material: Handle<StandardMaterial>, (vel, up): (Vec3, Vec3), hard: f32| {
        let (scale, rot, at) = global.to_scale_rotation_translation();
        let mut seed = part.to_bits().wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut rand = || {
            seed ^= seed >> 29;
            seed = seed.wrapping_mul(0xBF58_476D_1CE4_E5B9);
            (seed >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
        };
        let whole = shards.iter().map(|s| s.1).sum::<Vec3>() / shards.len().max(1) as f32;
        for (mesh, centre, half) in shards {
            let middle = at + rot * (*centre * scale);
            let out = (rot * (*centre - whole)).normalize_or(up);
            let vel = vel + (out * (2.2 + rand().abs() * 1.5) + up * (1.5 + rand().abs() * 1.5)) * hard;
            let spin = Vec3::new(rand(), rand(), rand()) * 12.0;
            let size = (*half * scale.abs()).clamp(Vec3::splat(0.02), Vec3::splat(0.3));
            let life = 5.0 + 3.0 * rand().abs();
            let looks = (Some((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()))), None::<()>);
            let offset = Transform { translation: -*centre * scale, rotation: Quat::IDENTITY, scale };
            crate::ragdoll::fling(commands, physics, gibs, looks, offset, (middle, rot), size, (vel, spin), life);
        }
    };
    // A creature torn apart: each part flung off from where it's drawn
    // (`at`: posed, or lying limp where its ragdoll's piece lies), out from
    // `centre` and up, tumbling, on with how it was going (a bomber's in its
    // own blast, harder), in its material as it is; for some, its largest
    // part in pieces (a statue's every part; as many as the pieces kept
    // allow, the rest whole).
    let come_apart = |commands: &mut Commands, physics: &mut Physics, gibs: &mut Gibs, (rig, b): (&Rig, &Brain), at: &dyn Fn(Entity) -> Option<GlobalTransform>, centre: Vec3, material: &dyn Fn(Entity) -> Option<Handle<StandardMaterial>>| {
        let hard = if b.species == Species::Bomber { 2.0 } else { 1.0 };
        let colour = if b.species.tinted() { b.colour } else { 0 };
        let mut left = gibs.budget(shattering(b.species).iter().map(|(_, n)| n).sum());
        // (Out and up as it stands.)
        let f = b.body.frame;
        for (k, (&part, &(out, spin))) in rig.parts.iter().zip(&rig.scatter).enumerate() {
            let Some(global) = at(part) else { continue };
            // (The light on a bomber's fuse is no piece of it: it goes
            // with the model.)
            if (b.species, k) == (Species::Bomber, bomber::SPARK) {
                continue;
            }
            let material = material(part).unwrap_or_else(|| skin(&assets, b));
            let breaks = shattering(b.species).iter().any(|(at, _)| *at == k);
            if let Some(shards) = assets.shards.get(&(b.species, colour, k)).filter(|s| breaks && s.len() <= left) {
                left -= shards.len();
                shatter(commands, physics, gibs, part, global, shards, material, (b.body.vel * 0.5, f.up()), hard);
                continue;
            }
            let from = (global.translation() - centre).normalize_or_zero();
            let vel = b.body.vel * 0.5 + (f.out(out) * 1.4 + from * 1.5) * hard;
            fling(commands, physics, gibs, part, global, material, vel, spin);
        }
    };
    // A centipede that came apart loses the segments it lost: those killed
    // are flung off in pieces (with the models shown), the rest go on as
    // centipedes of their own (with models of their own).
    for (_, c, mut rig) in &mut creatures {
        let keep = c.brain.segments.len();
        if rig.segments.len() > keep {
            for (k, segment) in rig.segments.drain(keep..).enumerate().map(|(j, s)| (keep + j, s)) {
                if game.models && c.lost.contains(&k) {
                    let mut seed = (k as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ c.brain.body.pos.x.to_bits() as u64;
                    let mut rand = || {
                        seed ^= seed >> 29;
                        seed = seed.wrapping_mul(0xBF58_476D_1CE4_E5B9);
                        (seed >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
                    };
                    let skin = assets.body[c.brain.colour].clone();
                    // Its body (or head) in pieces, the rest whole (up as
                    // its body stands).
                    let f = c.brain.body.frame;
                    let kind = if segment.eyes.is_some() { centipede::HEAD } else { centipede::BODY };
                    let mut pieces = vec![(segment.legs[0], skin.clone()), (segment.legs[1], skin.clone())];
                    match assets.shards.get(&(Species::Centipede, c.brain.colour, kind)).zip(posed(segment.body)) {
                        Some((shards, at)) => shatter(&mut commands, &mut props.physics, &mut gibs, segment.body, at, shards, skin.clone(), (f.up() * 0.5, f.up()), 1.0),
                        None => pieces.push((segment.body, skin.clone())),
                    }
                    pieces.extend(segment.eyes.map(|e| (e, assets.glow.clone())));
                    pieces.extend(segment.fangs.into_iter().flatten().map(|e| (e, skin.clone())));
                    for (part, material) in pieces {
                        let vel = f.out(Vec3::new(rand() * 2.5, 2.0 + rand().abs() * 2.5, rand() * 2.5));
                        let spin = Vec3::new(rand(), rand(), rand()) * 10.0;
                        if let Some(at) = posed(part) {
                            fling(&mut commands, &mut props.physics, &mut gibs, part, at, material, vel, spin);
                        }
                    }
                }
                commands.entity(segment.root).despawn();
            }
        }
    }
    // (With pictures, no ragdolls: a knock's forgotten; nor flinching, nor
    // getting up, which lasts as long as the model's posed at it below.)
    if !game.models {
        for (_, mut c, _) in &mut creatures {
            c.brain.knocked = false;
            c.brain.flinches.clear();
            c.brain.rising = 0.0;
        }
        return;
    }
    // Frozen with the game while paused.
    let dt = if game.simulating() { time.delta_secs() } else { 0.0 };
    // What the main camera sees now (its frustum as it is after this
    // frame's moves, not last frame's).
    let frustum = camera.iter().next().map(|(tf, projection)| projection.compute_frustum(&GlobalTransform::from(*tf)));
    for (entity, mut c, mut rig) in &mut creatures {
        let rig = &mut *rig;
        // Knocked hard: limp, a ragdoll, if it may be (and there's room): a
        // statue as one stone box, a fly and a bomber as one ball, a
        // centipede as a chain of its segments, the rest joint by joint.
        let b = &mut c.brain;
        b.rising = (b.rising - dt).max(0.0);
        // How the last blow landed, if lately: a ragdoll it makes starts
        // going as it was before it, and takes it where it landed.
        let landed = b.landed.filter(|l| l.age < LANDED);
        if let Some(l) = &mut b.landed {
            l.age += dt;
        }
        let before = b.body.vel - landed.map_or(Vec3::ZERO, |l| l.added);
        // (Not in a vehicle: there's no lying limp in a seat.)
        // How far it's gone since it was last drawn (where its parts are
        // as the frame's transforms have them): a ragdoll's laid that much
        // further on.
        let since = bodies.get(entity).map_or(Vec3::ZERO, |(tf, global)| tf.translation - global.translation());
        // (A turtle pulled right into its shell lies as one, to be knocked
        // about, until it comes out.)
        b.knocked |= b.in_shell() && rig.ease > 0.95 && b.carried.is_none() && !b.held && !b.limp;
        if std::mem::take(&mut b.knocked) && settings.ragdolls && !b.limp && b.alive() && rig.posed && b.body.seat.is_none()
            && let Some(mut limbs) = limbs_of(rig, b, &assets, &looks, &parts, false)
        {
            crate::ragdoll::moved(&mut limbs, since);
            use crate::ragdoll::{Build, Lay, Owner};
            let build = match b.species {
                Species::Statue | Species::Turtle => Build::Box,
                Species::Fly | Species::Bomber => Build::Ball,
                _ => Build::Jointed,
            };
            let (mass, chain) = (crate::gravity::weight(b.species), b.species == Species::Centipede);
            let (push, thrown) = (landed.map(|l| l.push), landed.map_or(Vec3::ZERO, |l| l.added));
            let lay = Lay { limbs, mass, vel: before, push, thrown, build, owner: Some(Owner::Creature(entity)), rig: Some(rig.root), chain, full: b.full };
            b.limp = crate::ragdoll::lay(&mut commands, &mut props.physics, &mut ragdolls, &mut gibs, lay);
            if b.limp {
                // (The blow's taken; the model, hidden, back in its own
                // colours, the hit's flash over; a bomber in its hands
                // dropped.)
                b.stop_bombing();
                b.landed = None;
                b.hurt = 0.0;
                rig.flinch = Flinching::default();
                flash_model(rig, b, &assets, &mut parts, false);
            }
        }
        // Limp: the ragdoll's drawn instead (killed so, it's the corpse). A
        // blow landing on it pushes it; hurt, it flashes.
        if b.limp {
            use crate::ragdoll::Owner;
            // (Its ragdoll's pushed by what hits it instead.)
            b.flinches.clear();
            if let Some(l) = b.landed.filter(|l| l.age <= dt) {
                ragdolls.shove(Owner::Creature(entity), l.push, &mut props.physics);
                b.landed = None;
            }
            let flash = b.hurt > 0.0 && b.alive();
            if flash != rig.flashing {
                rig.flashing = flash;
                for (piece, part) in ragdolls.pieces_of(Owner::Creature(entity)) {
                    if !part.is_some_and(|p| glowing(rig, b.species, p)) {
                        commands.entity(piece).try_insert(MeshMaterial3d(if flash { assets.hurt.clone() } else { skin(&assets, b) }));
                    }
                }
            }
            // A centipede's legs wriggle on, rippling from the head down:
            // each leg's piece turned from as its part was when it was laid
            // (the model's not posed meanwhile).
            if b.species == Species::Centipede && b.alive() {
                rig.phase = (rig.phase + centipede::WRIGGLE.0 * dt) % (TAU * 100.0);
                let mut turns = Vec::with_capacity(rig.segments.len() * 2);
                for (k, s) in rig.segments.iter().enumerate() {
                    let wave = rig.phase - k as f32 * 1.1;
                    for (side, &leg) in s.legs.iter().enumerate() {
                        let Ok((was, _)) = parts.get(leg) else { continue };
                        let now = Quat::from_rotation_y(PI * side as f32 + centipede::WRIGGLE.1 * wave.sin());
                        turns.push((leg, was.rotation.inverse() * now));
                    }
                }
                ragdolls.twist(Owner::Creature(entity), &turns);
            }
            // Killed by a blow that tears it apart: it comes apart as it
            // would standing, from where its ragdoll's pieces lie (the
            // ragdoll gone).
            if !b.alive() && b.gibbed && !rig.torn {
                let drawn = ragdolls.tear_out(&mut commands, &mut props.physics, Owner::Creature(entity));
                let centre = drawn.iter().map(|(_, g)| g.translation()).sum::<Vec3>() / drawn.len().max(1) as f32;
                let at = |part: Entity| drawn.iter().find(|(p, _)| *p == part).map(|(_, g)| *g);
                let material = |part: Entity| parts.get(part).ok().and_then(|(_, m)| m.map(|m| m.0.clone()));
                come_apart(&mut commands, &mut props.physics, &mut gibs, (&*rig, &*b), &at, centre, &material);
            }
            rig.torn |= !b.alive();
            continue;
        }
        let b = &c.brain;
        // Out of sight: left as it is, the time kept for when it's next
        // posed. (Seen through a warp is
        // in sight.)
        let seen = frustum.as_ref().is_none_or(|f| in_view(f, b)) || eyes.as_ref().is_some_and(|e| e.0.iter().any(|e| in_view(&e.frustum, b)));
        rig.idle += dt;
        if !needs_pose(b, rig, seen) {
            // (Out of sight, a hit's not flinched from.)
            c.brain.flinches.clear();
            continue;
        }
        let hits = std::mem::take(&mut c.brain.flinches);
        let b = &c.brain;
        let dt = std::mem::take(&mut rig.idle);
        rig.posed = true;
        rig.time += dt;
        rig.hunt += ((b.hunting() as u8 as f32) - rig.hunt) * (1.0 - (-5.0 * dt).exp());
        if b.species == Species::Centipede {
            take_centipede_hits(&mut rig.flinch, b, &hits);
            rig.flinch.step(dt);
            centipede_pose(rig, b, dt, &assets, &mut parts);
            continue;
        }
        let hurt = (b.hurt / 0.18).clamp(0.0, 1.0);
        let flash = b.hurt > 0.0 && b.alive();
        if flash != rig.flashing {
            flash_model(rig, b, &assets, &mut parts, flash);
        }
        let joints = std::mem::take(&mut rig.joints);
        let mut pose: Vec<Transform> = joints.iter().map(|(_, at)| Transform::from_translation(*at)).collect();
        let mut root = Transform::default();
        match b.species {
            Species::Walker => walker_pose(rig, &c, dt, &mut root, &mut pose),
            Species::Stalker => stalker_pose(rig, &c, dt, &mut world, &mut root, &mut pose),
            Species::Ghost => ghost_pose(rig, b, hurt, &mut root, &mut pose),
            Species::Fly => fly_pose(rig, b, dt, hurt, &mut root, &mut pose),
            Species::Brute => brute_pose(rig, &c, dt, &mut root, &mut pose),
            Species::Bomber => bomber_pose(rig, b, dt, hurt, &mut root, &mut pose),
            Species::Spitter => spitter_pose(rig, b, hurt, &mut root, &mut pose),
            Species::Hopper => hopper_pose(rig, b, dt, hurt, &mut root, &mut pose),
            Species::Statue => statue_pose(b, &mut root, &mut pose),
            Species::Turtle => turtle_pose(rig, b, dt, &mut root, &mut pose),
            Species::Sheep => sheep_pose(rig, b, dt, &mut root, &mut pose),
            Species::Pigeon => pigeon_pose(rig, b, dt, &mut root, &mut pose),
            Species::Centipede => {}
        }
        // Flinching from hits: those just taken by the parts they landed
        // on, as it's posed now.
        // (About its feet, or its middle if it floats.)
        let pivot = if b.species == Species::Ghost || b.body.mode == MoveMode::Fly { Vec3::ZERO } else { Vec3::NEG_Y * FLOOR };
        if b.alive() {
            if !hits.is_empty() {
                let middle = |part: &Entity| looks.get(*part).ok().and_then(|(_, _, bounds)| bounds).map_or(Vec3::ZERO, |a| a.center.into());
                let middles: Vec<Vec3> = rig.parts.iter().map(middle).collect();
                // (The model's in its body's frame, which it stands in: the
                // hits as they come at it in that.)
                let f = b.body.frame;
                let hits: Vec<Flinch> = match f.level() {
                    true => hits,
                    false => hits.iter().map(|h| Flinch { at: b.body.pos + f.local(h.at - b.body.pos), dir: f.local(h.dir), share: h.share }).collect(),
                };
                take_hits(&mut rig.flinch, b.species, &hits, (b.body.pos, &root), (&joints, &pose, &middles), pivot);
            }
            rig.flinch.step(dt);
            flinched(&rig.flinch, &joints, pivot, &mut root, &mut pose);
        }
        rig.joints = joints;
        if !b.alive() {
            // Killed: torn apart from where it's posed, the model gone.
            // (Not torn apart by what killed it: limp, as a corpse, if
            // there's room for one; not killed in a vehicle, where there's
            // none.)
            let limp = !rig.torn && !b.gibbed && b.body.seat.is_none() && {
                let (mass, push, full) = (crate::gravity::weight(b.species), landed.map(|l| l.push), b.full);
                let thrown = landed.map_or(Vec3::ZERO, |l| l.added);
                limbs_of(rig, b, &assets, &looks, &parts, true).is_some_and(|mut limbs| {
                    crate::ragdoll::moved(&mut limbs, since);
                    let build = crate::ragdoll::Build::Jointed;
                    let lay = crate::ragdoll::Lay { limbs, mass, vel: before, push, thrown, build, owner: None, rig: Some(rig.root), chain: false, full };
                    crate::ragdoll::lay(&mut commands, &mut props.physics, &mut ragdolls, &mut gibs, lay)
                })
            };
            if limp {
                rig.torn = true;
            }
            if !rig.torn {
                rig.torn = true;
                ragdolls.torn(&mut commands, rig.root);
                let centre = b.body.pos + b.body.up() * (b.species.size() * 0.4 + b.species.lift());
                let material = |part: Entity| parts.get(part).ok().and_then(|(_, m)| m.map(|m| m.0.clone()));
                come_apart(&mut commands, &mut props.physics, &mut gibs, (&*rig, b), &posed, centre, &material);
            }
            root.scale = Vec3::splat(1e-4);
        }
        if let Ok(mut tf) = roots.get_mut(rig.root) {
            *tf = root;
        }
        for (&part, p) in rig.parts.iter().zip(pose) {
            if let Ok((mut tf, _)) = parts.get_mut(part) {
                *tf = p;
            }
        }
    }
}

/// How far a centipede's segments may bend from each other lying limp
/// (radians, about each axis): as far as they do crawling round an edge.
const CHAIN_BEND: f32 = 1.4;

/// How long a blow's landing is remembered for a ragdoll it makes (s).
const LANDED: f32 = 0.3;

/// A corpse's eyes, shut: as tall as this share of open.
const SHUT: f32 = 0.2;

/// A creature's model's parts flashing from a hit (`flash`), or back in
/// their own colours (all but those that glow).
#[allow(clippy::type_complexity)]
fn flash_model(
    rig: &mut Rig,
    b: &Brain,
    assets: &ModelAssets,
    parts: &mut Query<(&mut Transform, Option<&mut MeshMaterial3d<StandardMaterial>>), (With<Part>, Without<RigRoot>)>,
    flash: bool,
) {
    rig.flashing = flash;
    for (k, &part) in rig.parts.iter().enumerate() {
        if let Ok((_, Some(mut material))) = parts.get_mut(part)
            && !glows(b.species, k)
        {
            material.0 = if flash { assets.hurt.clone() } else { skin(assets, b) };
        }
    }
}

/// Whether `part` of a creature's model glows (its eyes and the like).
fn glowing(rig: &Rig, species: Species, part: Entity) -> bool {
    match species {
        Species::Centipede => rig.segments.iter().any(|s| s.eyes == Some(part)),
        _ => rig.parts.iter().position(|p| *p == part).is_some_and(|k| glows(species, k)),
    }
}

/// How a model's part `k` of `species` hangs from its parent, limp: a
/// walker's elbows and knees and a hopper's knees on hinges, bending only
/// the way they do; a walker's shoulders swinging further and its neck
/// less; anything else a ball joint swinging so far.
pub(crate) fn hang_of(species: Species, k: usize) -> crate::ragdoll::Hang {
    use crate::ragdoll::{Hang, SWING};
    match species {
        // (A stalker's arms and head are a walker's, in the same places.)
        Species::Walker | Species::Stalker if walker::FOREARMS.contains(&k) => Hang::Hinge { axis: Vec3::X, limits: (-0.2, 2.6), rest: true },
        Species::Walker if walker::SHINS.contains(&k) => Hang::Hinge { axis: Vec3::X, limits: (-2.6, 0.2), rest: true },
        Species::Walker | Species::Stalker if walker::ARMS.contains(&k) => Hang::Ball(1.4),
        Species::Walker | Species::Stalker if k == walker::HEAD => Hang::Ball(0.6),
        // (A hopper's knees fold sideways sitting and back flying: about
        // the way they're folded now.)
        Species::Hopper if hopper::SHINS.contains(&k) => Hang::Hinge { axis: Vec3::Z, limits: (-1.2, 1.2), rest: false },
        _ => Hang::Ball(SWING),
    }
}

/// A creature's model's parts as a ragdoll takes them ([`crate::ragdoll`]):
/// how each looks, where it's drawn, its mesh's bounds, what it hangs
/// from and how; a centipede's segments one after another, each with its
/// legs, fangs and eyes fixed on it. A `dead` one's eyes are shut. None if
/// any part's missing.
#[allow(clippy::type_complexity)]
fn limbs_of(
    rig: &Rig,
    b: &Brain,
    assets: &ModelAssets,
    looks: &Query<(&GlobalTransform, &Mesh3d, Option<&Aabb>), With<Part>>,
    parts: &Query<(&mut Transform, Option<&mut MeshMaterial3d<StandardMaterial>>), (With<Part>, Without<RigRoot>)>,
    dead: bool,
) -> Option<Vec<crate::ragdoll::Limb>> {
    use crate::ragdoll::{Hang, Limb};
    let limb = |part: Entity, parent: Option<usize>, fixed: bool, hang: Hang, at: Option<Vec3>| -> Option<Limb> {
        let (global, mesh, bounds) = looks.get(part).ok()?;
        // (In its own colours, not flashing from a hit.)
        let material = parts.get(part).ok().and_then(|(_, m)| m.map(|m| m.0.clone())).filter(|m| *m != assets.hurt).unwrap_or_else(|| skin(assets, b));
        let (centre, half) = bounds.map_or((Vec3::ZERO, Vec3::splat(0.05)), |a| (Vec3::from(a.center), Vec3::from(a.half_extents)));
        let at = at.unwrap_or(global.translation());
        let apart = assets.halves.get(&mesh.id()).map(|each| each.iter().map(|e| (e.0.clone(), e.1)).collect()).unwrap_or_default();
        Some(Limb { look: (mesh.clone(), MeshMaterial3d(material)), global: *global, centre, half, parent, fixed, hang, at, part: Some(part), dead: None, apart })
    };
    if b.species == Species::Centipede {
        let mut limbs = Vec::new();
        let mut last: Option<(usize, Vec3)> = None;
        for s in &rig.segments {
            let middle = looks.get(s.body).ok()?.0.translation();
            // Hung from the one before halfway between them.
            let at = last.map(|(_, p)| (p + middle) * 0.5);
            let body = limbs.len();
            limbs.push(limb(s.body, last.map(|l| l.0), false, Hang::Ball(CHAIN_BEND), at)?);
            for bit in s.legs.into_iter().chain(s.fangs.into_iter().flatten()).chain(s.eyes) {
                limbs.push(limb(bit, Some(body), true, Hang::Ball(0.0), None)?);
            }
            last = Some((body, middle));
        }
        return (!limbs.is_empty()).then_some(limbs);
    }
    let joints = &rig.joints;
    rig.parts
        .iter()
        .enumerate()
        .map(|(k, &part)| {
            let mut limb = limb(part, joints.get(k).and_then(|j| j.0), glows(b.species, k), hang_of(b.species, k), None)?;
            // Dead, its eyes shut: dull, and flattened to slits (lying limp,
            // once it's killed so).
            if glows(b.species, k) {
                let (at, flat) = (Transform::from_translation(limb.centre), Transform::from_scale(Vec3::new(1.0, SHUT, 1.0)));
                let shape = at * flat * Transform::from_translation(-limb.centre);
                match dead {
                    true => (limb.look.1, limb.global) = (MeshMaterial3d(assets.shut.clone()), limb.global.mul_transform(shape)),
                    false => limb.dead = Some((assets.shut.clone(), shape)),
                }
            }
            Some(limb)
        })
        .collect()
}

/// Walking, reaching out when hunting, swinging after a hit; armed,
/// raising the weapon at what it's aiming at. In a vehicle (getting in or
/// out), as the player's body is in one.
fn walker_pose(rig: &mut Rig, c: &Creature, dt: f32, root: &mut Transform, pose: &mut [Transform]) {
    use walker::*;
    let b = &c.brain;
    if let Some(seat) = b.body.seat {
        let standing = Motion { phase: 0.0, pace: 0.0, air: 0.0, rising: 0.5, flying: false, time: rig.time };
        // (As it sits in the world: in its body's frame, which the model's
        // in.)
        let (at, f) = (seat_root(&seat), b.body.frame);
        *root = match f.level() {
            true => Transform::from_translation(at.translation - b.body.pos).with_rotation(at.rotation),
            false => Transform::from_translation(f.local(at.translation - b.body.pos)).with_rotation(f.0.inverse() * at.rotation),
        };
        for (p, local) in pose.iter_mut().zip(part_transforms(&in_seat(body_pose(&standing), &seat))) {
            *p = local;
        }
        return;
    }
    let speed = pace(b);
    // A full stride (two steps) every 1.7 m.
    rig.phase = (rig.phase + speed * dt * TAU / 1.7) % TAU;
    let stride = (speed / 2.8).min(1.0);
    let (s, co) = rig.phase.sin_cos();
    let hunt = rig.hunt;
    let swing = (c.swing / 0.35).clamp(0.0, 1.0);
    // Winding up a blow: arms up over its head, leaning back; then down
    // they come. Lifting a bomber, the same: up, holding it overhead;
    // throwing it, forward and down.
    let (lift, throw) = b.bombing_pose();
    let wind = ease_in_out(b.winding()).max(ease_in_out(lift) * (1.0 - throw));
    let swing = swing.max(ease_in_out(throw));
    // (A sword or a hammer in hand is swung as the player swings one: its
    // arm does that, and the rest of the body isn't thrown into a blow of
    // the fists.)
    let (wind, swing) = if b.swings() { (0.0, 0.0) } else { (wind, swing) };
    let t = rig.time;
    root.rotation = Quat::from_rotation_y(b.body.yaw);
    pose[PELVIS].translation.y += 0.035 * stride * co.abs() - 0.02 * stride;
    pose[PELVIS].rotation = turn(0.0, 0.12 * stride * s, 0.04 * stride * s);
    let lean = 0.35 * wind - 0.3 * swing;
    pose[TORSO].rotation = turn(-0.12 - 0.22 * hunt - 0.05 * stride + lean, -0.2 * stride * s, 0.0) * turn(0.02 * (1.6 * t).sin(), 0.0, 0.0);
    pose[HEAD].rotation = turn(0.18 * hunt + 0.05 * (1.1 * t).sin(), 0.0, 0.07 * (0.8 * t).sin());
    for side in 0..2 {
        let sign = if side == 0 { 1.0 } else { -1.0 };
        let leg = sign * s;
        let forward = sign * co;
        pose[THIGHS[side]].rotation = turn(0.55 * stride * leg, 0.0, 0.0);
        pose[SHINS[side]].rotation = turn(-stride * (0.15 + 0.85 * forward.max(0.0)), 0.0, 0.0);
        // Arms swing against the legs; chasing, they reach out in front; a
        // hit throws them forward.
        let idle = (1.0 - stride) * 0.15 * (2.3 * t + side as f32 * 1.7).sin();
        let reach = 1.25 + 0.12 * (5.0 * t + side as f32).sin();
        let pitch = (0.15 - 0.45 * stride * leg + idle) * (1.0 - hunt) + reach * hunt;
        let pitch = pitch + (2.8 - pitch) * wind;
        let pitch = pitch + (0.9 - pitch) * swing;
        let spread = 0.32 * (1.0 - hunt) + 0.1;
        pose[ARMS[side]].rotation = turn(0.0, 0.0, -sign * spread) * turn(pitch, 0.0, 0.0);
        pose[FOREARMS[side]].rotation = turn(0.35 + 0.25 * stride + 0.3 * hunt + 0.5 * wind - 0.3 * swing, 0.0, 0.0);
    }
    let Ok(local) = <&mut [Transform; COUNT]>::try_from(pose) else { return };
    // A sword or a hammer always in hand, held and swung as the player's
    // body does it: the hand where the swing has it, the blade as near as
    // the wrist turns (aimed up or down as the blow is).
    if b.swings() {
        let (held, tip) = (sword::held(&b.arm.swing), Quat::from_rotation_x(b.arm.pitch));
        let grip = swing_arm(local, b.weapon, tip * held.blade, tip * held.hand, 1.0);
        if let Some(h) = &mut rig.held {
            h.swung = Some(grip);
        }
        return;
    }
    // The weapon up at the target: the gun kicking with each shot, the
    // javelin drawn back over the shoulder, then following through; the
    // bow drawn.
    let Some(raise) = rig.held.as_ref().map(|h| h.raise).filter(|r| *r > 0.01) else { return };
    let ahead = Quat::from_rotation_y(b.body.yaw) * Vec3::NEG_Z * 10.0;
    let shoulder = root.transform_point(globals(local)[ARMS[1]].translation);
    // (Where it aims, in its body's frame, which the model's in.)
    let f = b.body.frame;
    let aim = match f.level() {
        true => {
            let shoulder = b.body.pos + shoulder;
            root.rotation.inverse() * (b.aim.unwrap_or(b.body.pos + ahead) - shoulder).normalize_or(Vec3::NEG_Z)
        }
        false => root.rotation.inverse() * (b.aim.map_or(ahead, |at| f.local(at - b.body.pos)) - shoulder).normalize_or(Vec3::NEG_Z),
    };
    let t = b.since_attack;
    let swing = match b.weapon {
        Weapon::Javelin if t < 0.4 => 0.5 - 0.9 * smoothstep(0.0, 0.3, t),
        Weapon::Javelin => 0.5,
        Weapon::Bow => 0.0,
        _ => 0.35 * kick(t),
    };
    let aim = Quat::from_axis_angle(aim.cross(Vec3::Y).normalize_or(Vec3::X), swing) * aim;
    match b.weapon {
        Weapon::Bow => draw_bow(local, aim, b.drawn().max(crate::bow::released(1.0, b.since_attack)), raise),
        _ => aim_arm(local, aim, raise),
    }
}

/// A stalker: standing out of whatever it's on, its legs' feet planted in
/// the world and stepped on one after another as its body leaves them
/// behind (each put down on what's really there: up a wall it's coming to,
/// over an edge), drawn up under it off the ground; its body turned on its
/// legs to face what it's after, its arms a walker's (reaching out, winding
/// up a blow, the weapon raised at what it aims at).
fn stalker_pose(rig: &mut Rig, c: &Creature, dt: f32, world: &mut CollisionWorld, root: &mut Transform, pose: &mut [Transform]) {
    use crate::enemies::JAB;
    use walker::*;
    let b = &c.brain;
    let (f, drop) = (b.body.frame, b.build.drop());
    // Standing out of what it's on: turning to that over a moment when
    // it's just got onto it (round an edge, onto a wall, landing), its
    // middle making up the way it went at once likewise.
    let (mut stance, mut lag) = rig.righting.unwrap_or((b.stance(), Vec3::ZERO));
    if rig.righting.is_some() && b.up.dot(rig.was.1) < 0.999 {
        lag += rig.was.0 + b.body.vel * dt - b.body.pos;
    }
    let ease = 1.0 - (-stalker::RIGHT * dt).exp();
    stance = stance.slerp(b.stance(), ease);
    lag = if lag.length() < 3.0 { lag * (1.0 - ease) } else { Vec3::ZERO };
    (rig.righting, rig.was) = (Some((stance, lag)), (b.body.pos, b.up));
    let middle = b.body.pos + lag;
    // (The model's in its body's frame, which its entity's in.)
    root.rotation = f.0.inverse() * stance;
    root.translation = f.0.inverse() * lag;
    let off_ground = b.falling || b.borne();
    let speed = if off_ground { 0.0 } else { b.body.vel.length() };
    let t = rig.time;
    // Its feet.
    if rig.feet.len() != b.build.legs.len() {
        rig.feet = vec![Foot { at: Vec3::INFINITY, from: Vec3::ZERO, to: Vec3::ZERO, step: 1.0 }; b.build.legs.len()];
    }
    let n = rig.feet.len();
    let pace = (speed / 3.0).clamp(0.0, 2.0);
    let true_stance = b.stance();
    for k in 0..n {
        let leg = &b.build.legs[k];
        let rest = b.body.pos + true_stance * foot_rest(leg);
        if off_ground {
            // Drawn up under it, wriggling a little.
            let in_air = middle + stance * (leg_way(leg.angle) * (0.75 * leg.stance()) - Vec3::Y * (0.45 * FLOOR) + Vec3::Y * 0.08 * (7.0 * t + k as f32 * 2.1).sin());
            let foot = &mut rig.feet[k];
            foot.at = if foot.at.is_finite() && foot.at.distance(in_air) < stalker::LOST { foot.at.lerp(in_air, 1.0 - (-stalker::DANGLE * dt).exp()) } else { in_air };
            foot.step = 1.0;
            continue;
        }
        // Where it'd be put down now: on whatever's between its body and
        // there (a wall it's come to), else on what's under there, else
        // (nothing: over an edge) there.
        let put = |world: &mut CollisionWorld, at: Vec3| {
            let (up, body) = (b.up, b.body.pos);
            let reach = at + (at - body).normalize_or_zero() * 0.25;
            if let Some(hit) = world.ray(body, reach) {
                return body.lerp(reach, hit.t);
            }
            let (above, below) = (at + up * 0.5, at - up * 0.7);
            world.ray(above, below).map_or(at, |hit| above.lerp(below, hit.t))
        };
        let foot = rig.feet[k];
        if !foot.at.is_finite() || foot.at.distance(rest) > stalker::LOST.max(1.6 * leg.long()) {
            let at = put(world, rest);
            rig.feet[k] = Foot { at, from: at, to: at, step: 1.0 };
            continue;
        }
        // Striking with it ([`JAB`]): drawn back and up, driven at them,
        // held there a moment, and brought back to stand (`step` under 0
        // marks it, `from` where it stood).
        if let Some(jab) = b.jab.filter(|jab| jab.leg == k) {
            let from = if foot.step < 0.0 { foot.from } else { foot.at };
            let hip = middle + stance * (leg_way(leg.angle) * stalker::HIP.0 - Vec3::Y * (HIPS + stalker::HIP.1 + drop));
            let to = jab.at - hip;
            let tip = hip + to.normalize_or_zero() * (to.length() - 0.3).clamp(0.3, 0.97 * leg.long());
            let back = hip + (to.normalize_or_zero() * 0.3 + b.up * 0.55) * leg.long();
            let (raise, hold) = (0.65 * JAB.0, JAB.0 + 0.07);
            let at = match jab.t {
                t if t < raise => from.lerp(back, ease_in_out(t / raise)),
                t if t < JAB.0 => back.lerp(tip, ((t - raise) / (JAB.0 - raise)).powi(2)),
                t if t < hold => tip,
                t => tip.lerp(put(world, rest) + b.up * 0.1, ease_in_out(((t - hold) / (JAB.1 - hold)).min(1.0))),
            };
            rig.feet[k] = Foot { at, from, to: from, step: -1.0 };
            continue;
        }
        if foot.step < 0.0 {
            // (Done striking, or stopped short: put down as a step.)
            rig.feet[k] = Foot { at: foot.at, from: foot.at, to: put(world, rest), step: 0.0 };
            continue;
        }
        if foot.step >= 1.0 {
            // Left behind, with those next to it down: a step.
            let beside = [(k + 1) % n, (k + n - 1) % n].into_iter().all(|j| rig.feet[j].step >= 1.0);
            let behind = foot.at.distance(rest) > stalker::STEP.0 * leg.stance() * (1.0 - 0.25 * (pace - 1.0).max(0.0));
            if behind && (beside || foot.at.distance(rest) > 2.0 * stalker::STEP.0 * leg.stance()) {
                let to = put(world, rest + b.body.vel * stalker::STEP.3 * if speed > 0.3 { 1.0 } else { 0.0 });
                rig.feet[k] = Foot { at: foot.at, from: foot.at, to, step: 0.0 };
            }
            continue;
        }
        let step = (foot.step + dt / (stalker::STEP.1 / (1.0 + 0.5 * pace))).min(1.0);
        let lift = b.up * (stalker::STEP.2 * (PI * step).sin());
        rig.feet[k] = Foot { at: foot.from.lerp(foot.to, ease_in_out(step)) + lift, step, ..foot };
    }
    // Its body: bobbing on its legs, sinking a little as it winds up.
    let swing = (c.swing / 0.35).clamp(0.0, 1.0);
    let wind = ease_in_out(b.winding());
    let (wind, swing) = if b.swings() { (0.0, 0.0) } else { (wind, swing) };
    let hunt = rig.hunt;
    let (spider, low) = (b.build.plan == Plan::Arachnid, b.build.plan.low());
    pose[PELVIS].translation.y += 0.02 * (1.7 * t).sin() + 0.015 * pace * (11.0 * t).sin() - 0.06 * wind - drop;
    pose[PELVIS].rotation = turn(0.03 * (1.3 * t).sin() + 0.05 * pace, 0.0, 0.02 * pace * (5.5 * t).sin());
    let feet: Vec<Vec3> = rig.feet.iter().map(|foot| stance.inverse() * (foot.at - middle)).collect();
    bend_legs(&b.build, &feet, pose);
    // Turned on its legs to what it's after (the shorter way round).
    let want = b.aim.or(b.focus).map_or(0.0, |at| b.twist(at));
    let off = (want - rig.twist + PI).rem_euclid(TAU) - PI;
    rig.twist = (rig.twist + off * (1.0 - (-stalker::TURN * dt).exp()) + PI).rem_euclid(TAU) - PI;
    let twist = Quat::from_rotation_y(rig.twist);
    // From the hips up, a walker (built as a spider, its parts elsewhere):
    // posed as one facing that way, then turned.
    let mut local: [Transform; COUNT] = std::array::from_fn(|k| Transform::from_translation(rig.joints.get(k).filter(|_| k < stalker::ABDOMEN).map_or(WALKER_JOINTS[k].1, |j| j.1)));
    let lean = 0.35 * wind - 0.3 * swing;
    local[TORSO].rotation = match low {
        // (Rearing a little to strike, its head going in for the bite.)
        true => turn(0.25 * wind - 0.2 * swing + 0.02 * (1.6 * t).sin(), 0.0, 0.0),
        false => turn(-0.1 - 0.2 * hunt + lean, 0.0, 0.0) * turn(0.02 * (1.6 * t).sin(), 0.0, 0.0),
    };
    local[HEAD].rotation = turn(if spider { -0.3 * swing } else { 0.16 * hunt } + 0.05 * (1.1 * t).sin(), 0.0, 0.07 * (0.8 * t).sin());
    for side in 0..2 {
        let sign = if side == 0 { 1.0 } else { -1.0 };
        let idle = 0.15 * (2.3 * t + side as f32 * 1.7).sin();
        let reach = 1.25 + 0.12 * (5.0 * t + side as f32).sin();
        // (A spider's are held out in front of it, feeling about.)
        let hang = if spider { 0.95 } else { 0.15 };
        let pitch = (hang + idle) * (1.0 - hunt) + reach * hunt;
        let pitch = pitch + (2.8 - pitch) * wind * if spider { 0.4 } else { 1.0 };
        let pitch = pitch + (0.9 - pitch) * swing;
        let spread = 0.32 * (1.0 - hunt) + 0.1;
        local[ARMS[side]].rotation = turn(0.0, 0.0, -sign * spread) * turn(pitch, 0.0, 0.0);
        local[FOREARMS[side]].rotation = turn(0.35 + 0.3 * hunt + 0.5 * wind - 0.3 * swing, 0.0, 0.0);
    }
    // (Where it aims, in the frame its body faces in.)
    let facing = stance * twist;
    if b.swings() {
        let (held, tip) = (sword::held(&b.arm.swing), Quat::from_rotation_x(b.arm.pitch));
        let grip = swing_arm(&mut local, b.weapon, tip * held.blade, tip * held.hand, 1.0);
        if let Some(h) = &mut rig.held {
            h.swung = Some(grip);
        }
    } else if let Some(raise) = rig.held.as_ref().map(|h| h.raise).filter(|r| *r > 0.01) {
        let shoulder = middle - b.up * drop + facing * globals(&local)[ARMS[1]].translation;
        let aim = facing.inverse() * (b.aim.unwrap_or(shoulder + facing * Vec3::NEG_Z * 10.0) - shoulder).normalize_or(Vec3::NEG_Z);
        let since = b.since_attack;
        let kicked = match b.weapon {
            Weapon::Javelin if since < 0.4 => 0.5 - 0.9 * smoothstep(0.0, 0.3, since),
            Weapon::Javelin => 0.5,
            Weapon::Bow => 0.0,
            _ => 0.35 * kick(since),
        };
        let aim = Quat::from_axis_angle(aim.cross(Vec3::Y).normalize_or(Vec3::X), kicked) * aim;
        match b.weapon {
            Weapon::Bow => draw_bow(&mut local, aim, b.drawn().max(crate::bow::released(1.0, b.since_attack)), raise),
            _ => aim_arm(&mut local, aim, raise),
        }
    }
    for k in TORSO..stalker::ABDOMEN {
        pose[k].rotation = local[k].rotation;
    }
    pose[TORSO].rotation = pose[PELVIS].rotation.inverse() * twist * pose[TORSO].rotation;
    // Its fangs: working a little, spread wide as it winds up to bite, shut on the blow.
    pose[stalker::FANGS].rotation = turn(0.06 * (3.1 * t).sin() - 0.7 * wind + 0.25 * swing, 0.0, 0.0);
}

/// Bobbing, rings spinning and pulsing, the eye on what it's after,
/// swelling when shot.
fn fly_pose(rig: &mut Rig, b: &Brain, dt: f32, hurt: f32, root: &mut Transform, pose: &mut [Transform]) {
    use fly::*;
    let t = rig.time;
    let hunt = rig.hunt;
    // Winding up: drawing back, swelling, its rings spinning up.
    let wind = ease_in_out(b.winding());
    let ahead = Quat::from_rotation_y(b.body.yaw) * Vec3::NEG_Z;
    root.translation = Vec3::Y * 0.05 * (2.3 * t).sin() - ahead * (0.3 * wind);
    // The eye follows what it's after, else looks where it goes.
    let target = match b.focus {
        Some(at) => facing(b.body.frame.local(at - b.body.pos)),
        None => Quat::from_rotation_y(b.body.yaw) * Quat::from_rotation_x(b.body.pitch),
    };
    rig.gaze = rig.gaze.slerp(target, 1.0 - (-8.0 * dt).exp());
    pose[CORE].rotation = rig.gaze;
    pose[CORE].scale = Vec3::splat(1.0 + 0.3 * hurt + 0.15 * wind);
    let spin = (3.0 + 6.0 * hunt) * (1.0 + 2.0 * wind);
    let pulse = 1.0 + 0.07 * (14.0 * t).sin();
    pose[RINGS[0]].rotation = Quat::from_rotation_y(spin * t) * Quat::from_rotation_x(1.15);
    pose[RINGS[1]].rotation = Quat::from_rotation_x(1.3 * spin * t) * Quat::from_rotation_z(0.5);
    pose[RINGS[0]].scale = Vec3::splat(pulse * (1.0 + 0.2 * hurt));
    pose[RINGS[1]].scale = Vec3::splat((2.0 - pulse) * (1.0 + 0.2 * hurt));
}

/// Floating, bobbing, leaning the way it goes (backing off, back), the tail
/// swaying; swelling when shot.
fn ghost_pose(rig: &mut Rig, b: &Brain, hurt: f32, root: &mut Transform, pose: &mut [Transform]) {
    use ghost::*;
    let t = rig.time;
    let ahead = Quat::from_rotation_y(b.body.yaw) * Vec3::NEG_Z;
    let going = (b.body.frame.local(b.body.vel).dot(ahead) / 4.0).clamp(-1.0, 1.0);
    root.translation.y = 0.06 * (2.2 * t).sin();
    // Winding up: rearing back, swelling.
    let wind = ease_in_out(b.winding());
    root.rotation = Quat::from_rotation_y(b.body.yaw) * turn(-0.22 * going + 0.4 * wind, 0.0, 0.05 * (1.3 * t).sin());
    pose[BODY].scale = Vec3::splat(1.0 + 0.2 * hurt + 0.12 * wind);
    // Trailing behind, the faster it goes.
    pose[TAIL].rotation = turn(-0.25 - 0.35 * going + 0.15 * (3.1 * t).sin(), 0.6 * (2.3 * t).sin(), 0.2 * (2.7 * t).cos());
}

/// Eased in and out: slow to start, slow to finish.
fn ease_in_out(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// How fast it's going over the ground (across its own: in its frame); as
/// its legs have it, so not at all while it's held or carried, moved about
/// by whoever holds it.
fn pace(b: &Brain) -> f32 {
    if b.borne() {
        0.0
    } else if b.body.frame.level() { Vec2::new(b.body.vel.x, b.body.vel.z).length() } else { b.body.ground_speed() }
}

/// A brute plodding, its fists swinging; stamping and beating the air
/// before a charge; head down and arms back in one; reeling after a wall.
fn brute_pose(rig: &mut Rig, c: &Creature, dt: f32, root: &mut Transform, pose: &mut [Transform]) {
    use brute::*;
    let b = &c.brain;
    let speed = pace(b);
    rig.phase = (rig.phase + speed * dt * TAU / 2.6) % TAU;
    let stride = (speed / 2.4).min(1.0);
    let s = rig.phase.sin();
    let t = rig.time;
    let swing = (c.swing / 0.35).clamp(0.0, 1.0);
    let wind = ease_in_out(b.winding());
    let (lean, back, stamp, reel) = match b.act {
        Act::Charge(..) => (0.7, 1.0, 0.0, 0.0),
        Act::WindUp(_) => (-0.12, 0.0, 1.0, 0.0),
        Act::Stunned(_) => (0.25, 0.0, 0.0, 1.0),
        _ => (0.08, 0.0, 0.0, 0.0),
    };
    rig.ease += (lean - rig.ease) * (1.0 - (-10.0 * dt).exp());
    root.rotation = Quat::from_rotation_y(b.body.yaw);
    pose[BODY].translation.y += 0.04 * stride * (2.0 * rig.phase).cos() - 0.12 * rig.ease.max(0.0);
    pose[BODY].rotation = turn(-rig.ease + 0.25 * wind - 0.2 * swing, 0.12 * stride * s, 0.05 * stride * s + 0.14 * reel * (5.0 * t).sin());
    pose[HEAD].rotation = turn(0.35 * rig.ease.max(0.0) + 0.3 * reel * (7.0 * t).sin(), 0.25 * reel * (4.0 * t).cos(), 0.0);
    for side in 0..2 {
        let sign = if side == 0 { 1.0 } else { -1.0 };
        let leg = sign * s;
        // Stamping one foot, then the other.
        let stamping = stamp * (0.5 + 0.5 * (16.0 * t + side as f32 * PI).sin()).powi(2);
        pose[LEGS[side]].rotation = turn(0.5 * stride * leg - 0.5 * stamping, 0.0, 0.0);
        pose[LEGS[side]].translation.y += 0.1 * stamping;
        // Arms swing against the legs; back in a charge; up, beating, before one.
        let pitch = -0.35 * stride * leg + 0.9 * back - 2.3 * stamp * (0.5 + 0.5 * (16.0 * t + side as f32 * PI).cos());
        // Both fists raised to bring down in a blow.
        let pitch = pitch + (2.7 - pitch) * wind;
        let pitch = pitch + (1.2 - pitch) * swing;
        pose[ARMS[side]].rotation = turn(pitch, 0.0, -sign * (0.12 + 0.2 * back));
    }
}

/// A bomber scurrying; its fuse lit, swelling and trembling, the spark
/// growing.
fn bomber_pose(rig: &mut Rig, b: &Brain, dt: f32, hurt: f32, root: &mut Transform, pose: &mut [Transform]) {
    use bomber::*;
    let speed = pace(b);
    rig.phase = (rig.phase + speed * dt * TAU / 0.7) % TAU;
    let stride = (speed / 3.0).min(1.0);
    let s = rig.phase.sin();
    let t = rig.time;
    let lit = match b.act {
        Act::Fuse(left) => 1.0 - (left / FUSE.1).clamp(0.0, 1.0),
        _ => 0.0,
    };
    let burning = matches!(b.act, Act::Fuse(_)) as u8 as f32;
    root.rotation = Quat::from_rotation_y(b.body.yaw);
    pose[BODY].translation.y += 0.03 * stride * (2.0 * rig.phase).cos().abs();
    pose[BODY].rotation = turn(-0.12 * stride, 0.0, 0.1 * stride * s);
    pose[BODY].scale = Vec3::splat(1.0 + 0.35 * lit + 0.05 * burning * (45.0 * t).sin() + 0.2 * hurt);
    pose[SPARK].scale = Vec3::splat(1.0 + 0.35 * (31.0 * t).sin() + 3.0 * lit);
    for side in 0..2 {
        let sign = if side == 0 { 1.0 } else { -1.0 };
        pose[LEGS[side]].rotation = turn(0.9 * stride * sign * s, 0.0, 0.0);
    }
}

/// A spitter breathing; its neck leaning at what it aims at, and stretching
/// up as it spits.
fn spitter_pose(rig: &mut Rig, b: &Brain, hurt: f32, root: &mut Transform, pose: &mut [Transform]) {
    use spitter::*;
    let t = rig.time;
    root.rotation = Quat::from_rotation_y(b.body.yaw);
    let breath = 0.04 * (1.6 * t).sin();
    let spit = b.pose.clamp(0.0, 1.0);
    let aiming = b.aim.is_some() as u8 as f32;
    pose[BASE].scale = Vec3::new(1.0 - breath, 1.0 + breath + 0.2 * hurt, 1.0 - breath);
    pose[NECK].rotation = turn(-0.22 * aiming, 0.0, 0.05 * (0.9 * t).sin());
    pose[NECK].scale = Vec3::new(1.0 - 0.15 * spit, 1.0 + 0.5 * spit + 2.0 * breath, 1.0 - 0.15 * spit);
}

/// A hopper sitting on its folded legs; lower, knees up, before a leap;
/// stretched out, legs trailing, in one.
fn hopper_pose(rig: &mut Rig, b: &Brain, dt: f32, hurt: f32, root: &mut Transform, pose: &mut [Transform]) {
    use hopper::*;
    let t = rig.time;
    // Crouching (1), sitting (0), in the air (-1).
    let want = match b.act {
        Act::Crouch(_) => 1.0,
        Act::Leap => -1.0,
        _ => 0.0,
    };
    rig.ease += (want - rig.ease) * (1.0 - (-18.0 * dt).exp());
    let (crouch, air) = (rig.ease.max(0.0), (-rig.ease).max(0.0));
    root.rotation = Quat::from_rotation_y(b.body.yaw) * Quat::from_rotation_x(0.3 * air);
    let low = 0.14 * crouch;
    pose[BODY].translation.y -= low;
    pose[BODY].scale = Vec3::new(1.0, 1.0 + 0.04 * (2.0 * t).sin() + 0.2 * hurt, 1.0);
    // The thighs out and up from the hips, less far out the lower it sits;
    // the shins down to the floor from the knees, splayed as far as it
    // takes to reach it.
    let tilt = 0.6 - 0.25 * crouch;
    let knee = THIGH * tilt.cos();
    let down = (-HOPPER_JOINTS[BODY].1.y + FLOOR - low + knee) / SHIN;
    let splay = if down < 1.0 { down.clamp(0.0, 1.0).acos() } else { 0.0 };
    for side in 0..2 {
        let out = if side == 0 { 1.0 } else { -1.0 };
        let sat = (turn(0.0, 0.0, out * tilt), turn(0.0, 0.0, -out * (tilt + splay)));
        // In the air: back and down, out straight.
        let flying = (turn(2.3, 0.0, out * 0.25), turn(PI - 0.3, 0.0, 0.0));
        pose[THIGHS[side]].rotation = sat.0.slerp(flying.0, air);
        pose[SHINS[side]].rotation = sat.1.slerp(flying.1, air);
    }
}

/// A statue: its hands over its face, or its arms up and out to grab, as
/// its brain last left it (which is never while it's looked at).
fn statue_pose(b: &Brain, root: &mut Transform, pose: &mut [Transform]) {
    use statue::*;
    root.rotation = Quat::from_rotation_y(b.body.yaw);
    let reach = b.pose.clamp(0.0, 1.0);
    // Winding up a blow: its arms drawn up high.
    let wind = ease_in_out(b.winding());
    for side in 0..2 {
        let out = if side == 0 { 1.0 } else { -1.0 };
        let hidden = turn(1.45, 0.0, -out * 0.32);
        let grabbing = turn(2.5, 0.0, out * 0.55);
        let raised = turn(3.0, 0.0, out * 0.3);
        pose[ARMS[side]].rotation = hidden.slerp(grabbing, reach).slerp(raised, wind);
        pose[WINGS[side]].rotation = turn(0.0, out * 0.35 * reach, 0.0);
    }
    pose[HEAD].rotation = turn(0.25 * (1.0 - reach), 0.0, 0.0);
}

/// A turtle plodding, its head nodding; pulled in, its head and legs gone
/// and its shell down on the ground.
fn turtle_pose(rig: &mut Rig, b: &Brain, dt: f32, root: &mut Transform, pose: &mut [Transform]) {
    use turtle::*;
    let speed = pace(b);
    rig.phase = (rig.phase + speed * dt * TAU / 0.35) % TAU;
    let stride = (speed / 0.5).min(1.0);
    let hidden = matches!(b.act, Act::Shell(_)) as u8 as f32;
    rig.ease += (hidden - rig.ease) * (1.0 - (-14.0 * dt).exp());
    let out = (1.0 - rig.ease).max(0.02);
    root.rotation = Quat::from_rotation_y(b.body.yaw);
    pose[SHELL].translation.y -= 0.1 * rig.ease;
    pose[SHELL].rotation = turn(0.0, 0.0, 0.04 * stride * rig.phase.sin());
    pose[HEAD].scale = Vec3::splat(out);
    pose[HEAD].translation.z += 0.12 * rig.ease;
    pose[HEAD].rotation = turn(0.12 * stride * (2.0 * rig.phase).sin(), 0.0, 0.0);
    for (k, leg) in LEGS.into_iter().enumerate() {
        // Opposite corners together.
        let sign = if k == 0 || k == 3 { 1.0 } else { -1.0 };
        pose[leg].rotation = turn(0.55 * stride * sign * rig.phase.sin(), 0.0, 0.0);
        pose[leg].scale = Vec3::splat(out);
    }
}

/// A sheep walking (or running); stood still, its head down to graze.
fn sheep_pose(rig: &mut Rig, b: &Brain, dt: f32, root: &mut Transform, pose: &mut [Transform]) {
    use sheep::*;
    let speed = pace(b);
    rig.phase = (rig.phase + speed * dt * TAU / 0.9) % TAU;
    let stride = (speed / 1.3).min(1.6);
    let t = rig.time;
    let grazing = (b.pose > 0.5 && speed < 0.2) as u8 as f32;
    rig.ease += (grazing - rig.ease) * (1.0 - (-5.0 * dt).exp());
    root.rotation = Quat::from_rotation_y(b.body.yaw);
    pose[BODY].translation.y += 0.02 * stride * (2.0 * rig.phase).cos();
    pose[HEAD].rotation = turn(-1.05 * rig.ease + 0.06 * rig.ease * (9.0 * t).sin() + 0.08 * stride * rig.phase.sin(), 0.0, 0.0);
    pose[HEAD].translation.y -= 0.08 * rig.ease;
    for (k, leg) in LEGS.into_iter().enumerate() {
        let sign = if k == 0 || k == 3 { 1.0 } else { -1.0 };
        pose[leg].rotation = turn(0.45 * stride.min(1.3) * sign * rig.phase.sin(), 0.0, 0.0);
    }
}

/// A pigeon on the ground, its wings folded, head bobbing as it walks and
/// down to peck; in the air, up where its body is, wings beating.
fn pigeon_pose(rig: &mut Rig, b: &Brain, dt: f32, root: &mut Transform, pose: &mut [Transform]) {
    use pigeon::*;
    let speed = pace(b);
    let t = rig.time;
    // (A whole stride, both feet, every two steps.)
    rig.phase = (rig.phase + speed * dt * TAU / (2.0 * STEP)) % TAU;
    let flying = (b.body.mode == MoveMode::Fly) as u8 as f32;
    rig.ease += (flying - rig.ease) * (1.0 - (-12.0 * dt).exp());
    let air = rig.ease;
    root.rotation = Quat::from_rotation_y(b.body.yaw);
    // Pecking, it bends right over (eased: `hunt`, which pigeons don't),
    // its head jabbing down to the ground and back up.
    let bending = (b.pose > 0.5 && speed < 0.2) as u8 as f32 * (1.0 - air);
    rig.hunt += (bending - rig.hunt) * (1.0 - (-8.0 * dt).exp());
    let (bent, stride) = (rig.hunt, (speed / 0.4).min(1.0) * (1.0 - air));
    let jab = bent * (2.5 * TAU * t).sin().max(0.0).powf(0.6);
    let lift = LOW * air + 0.02 * air * (9.0 * t).sin();
    pose[BODY].translation.y += lift;
    pose[BODY].rotation = turn(0.25 * air - 0.1 - LEAN * bent, 0.0, 0.07 * stride * rig.phase.sin());
    // Walking, its head thrusts forward at each step and holds still while
    // the body catches up.
    let bob = (2.0 * rig.phase).rem_euclid(TAU) / TAU;
    pose[HEAD].translation.z -= 0.03 * stride * (bob - 0.5);
    pose[HEAD].rotation = turn(-JAB * jab, 0.0, 0.0);
    // The legs stepping (each foot off the ground as it swings forward),
    // tucked back under the tail in the air.
    for side in 0..2 {
        let swing = rig.phase + side as f32 * PI;
        let walking = turn(0.45 * stride * swing.sin(), 0.0, 0.0);
        pose[LEGS[side]].translation.y += lift + 0.015 * stride * swing.cos().max(0.0);
        pose[LEGS[side]].rotation = walking.slerp(turn(-1.3, 0.0, 0.0), air);
    }
    for side in 0..2 {
        let out = if side == 0 { 1.0 } else { -1.0 };
        // Folded back along the body to the tail, drooping a little;
        // beating.
        let folded = Quat::from_rotation_y(1.4 * out) * Quat::from_rotation_z(0.25 * out);
        let beating = turn(0.0, 0.0, out * 0.95 * (28.0 * t).sin());
        pose[WINGS[side]].rotation = folded.slerp(beating, air);
    }
}

/// How far from where it is a centipede's segment is drawn, having been
/// drawn `off` from where it was and gone `step` since: its ordinary going
/// (as far as `usual`, m) kept up with, what's more than that (a jump round
/// an edge onto another face) left behind and caught up, a share `keep_up`
/// of it now. Gone further than [`centipede::LEAP`] at once, it's gone
/// through a warp: none, and it's drawn where it is at once (nothing of it
/// slides over the ground between the two ends).
fn lag(off: Vec3, step: Vec3, usual: f32, keep_up: f32) -> Option<Vec3> {
    (step.length() <= centipede::LEAP).then(|| (off - (step - step.clamp_length_max(usual))) * (1.0 - keep_up))
}

/// A centipede: each segment where it is, turned along the body, bobbing
/// as it goes, its legs rippling from the head down; segments flash and
/// swell when hit, and flinch.
#[allow(clippy::type_complexity)]
fn centipede_pose(
    rig: &mut Rig,
    b: &Brain,
    dt: f32,
    assets: &ModelAssets,
    parts: &mut Query<(&mut Transform, Option<&mut MeshMaterial3d<StandardMaterial>>), (With<Part>, Without<RigRoot>)>,
) {
    let speed = if b.borne() { 0.0 } else { b.body.vel.length() };
    rig.phase = (rig.phase + (1.5 + speed) * 6.0 * dt) % (TAU * 100.0);
    let stride = 0.15 + 0.35 * (speed / 3.0).min(1.0);
    // (Each segment worked out where it is in the world, then put in its
    // body's frame, which the model's in.)
    let f = b.body.frame;
    let ahead = f.turned(b.body.yaw) * Vec3::NEG_Z;
    let skin = &assets.body[b.colour];
    let winding = b.winding();
    // Rearing up with the wind-up, then (the bite done) settling back down
    // over a moment rather than at once.
    rig.ease = if winding >= rig.ease { winding } else { (rig.ease - dt / centipede::SETTLE).max(winding) };
    let (rearing, settled) = (ease_in_out(winding), ease_in_out(rig.ease));
    let keep_up = 1.0 - (-centipede::SMOOTH * dt).exp();
    for (k, (s, seg)) in rig.segments.iter_mut().zip(&b.segments).enumerate() {
        // Along the body: from the segment behind to the one in front.
        let front = k.checked_sub(1).map_or(Vec3::ZERO, |j| (b.segments[j].pos - seg.pos).normalize_or_zero());
        let back = b.segments.get(k + 1).map_or(Vec3::ZERO, |n| (seg.pos - n.pos).normalize_or_zero());
        let along = (front + back).normalize_or(ahead);
        let wave = rig.phase - k as f32 * 1.1;
        let hurt = (seg.hurt / 0.18).clamp(0.0, 1.0);
        // Going from one face to another it jumps (round an edge) and turns
        // at once: drawn, it eases over. Its ordinary going is kept up with;
        // only what's more than that is left behind and caught up.
        let (off, up) = match s.shown {
            Some((off, last, up)) if dt > 0.0 => match lag(off, seg.pos - last, speed * dt * 1.5 + 0.01, keep_up) {
                Some(off) => (off, (up + (seg.up - up) * keep_up).normalize_or(seg.up)),
                None => (Vec3::ZERO, seg.up),
            },
            Some((off, _, up)) => (off, up),
            None => (Vec3::ZERO, seg.up),
        };
        s.shown = Some((off, seg.pos, up));
        if let Ok((mut tf, _)) = parts.get_mut(s.root) {
            // Lying on what it crawls on, whichever way up that is; the head
            // (and the next) reared up, winding up a bite.
            let rear = settled * [0.3, 0.12].get(k).copied().unwrap_or(0.0);
            tf.translation = seg.pos + off - b.body.pos + up * (0.015 * (2.0 * wave).sin() + rear);
            let along = along - up * along.dot(up);
            tf.rotation = match along.try_normalize() {
                Some(along) => Transform::IDENTITY.looking_to(along, up).rotation,
                None => facing(ahead),
            };
            tf.scale = Vec3::splat(1.0 + 0.25 * hurt);
            // Flinching from a hit: shoved aside, turned away.
            if let (Some(shove), Some(turn)) = (rig.flinch.shoves.get(k), rig.flinch.turns.get(k)) {
                tf.translation += shove.off.clamp_length_max(FLINCH_MOST.3);
                tf.rotation = Quat::from_scaled_axis(turn.off.clamp_length_max(FLINCH_MOST.2)) * tf.rotation;
            }
            if !f.level() {
                (tf.translation, tf.rotation) = (f.local(tf.translation), f.0.inverse() * tf.rotation);
            }
        }
        for (side, &leg) in s.legs.iter().enumerate() {
            if let Ok((mut tf, _)) = parts.get_mut(leg) {
                tf.rotation = Quat::from_rotation_y(PI * side as f32 + stride * wave.sin());
            }
        }
        // The fangs: twitching; spreading wide as a bite winds up, then
        // snapping shut past each other as it falls, and easing off.
        if let Some(fangs) = s.fangs {
            let clamp = (1.0 - b.since_attack / centipede::FANG_HOLD).clamp(0.0, 1.0);
            let open = centipede::FANG_OPEN * rearing - centipede::FANG_CLAMP * clamp * clamp + 0.06 * (rig.time * 7.0).sin();
            for (side, &fang) in fangs.iter().enumerate() {
                if let Ok((mut tf, _)) = parts.get_mut(fang) {
                    let x = if side == 0 { -1.0 } else { 1.0 };
                    tf.translation = centipede::FANG_ROOT * Vec3::new(x, 1.0, 1.0);
                    tf.rotation = Quat::from_rotation_y(-x * open);
                }
            }
        }
        let flash = seg.hurt > 0.0;
        if flash != s.flashing {
            s.flashing = flash;
            for part in [s.body, s.legs[0], s.legs[1]].into_iter().chain(s.fangs.into_iter().flatten()) {
                if let Ok((_, Some(mut material))) = parts.get_mut(part) {
                    material.0 = if flash { assets.hurt.clone() } else { skin.clone() };
                }
            }
        }
        let _ = s.eyes;
    }
}

// ---------------------------------------------------------------------------
// Flinching

/// Something sprung back to rest: a turn (as a scaled axis) or a shove,
/// how far off rest it is and how fast it's going.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Spring {
    off: Vec3,
    vel: Vec3,
}

impl Spring {
    /// On by `dt`, pulled back at `rate` (rad/s, undamped) and damped by
    /// `damping` (1: critically): exactly, however long `dt` is. Within a
    /// millimetre (or milliradian) of rest and all but still, at rest.
    fn step(&mut self, (rate, damping): (f32, f32), dt: f32) {
        if *self == Spring::default() || dt <= 0.0 {
            return;
        }
        let (decay, ringing) = (rate * damping, rate * (1.0 - damping * damping).sqrt());
        let (a, b) = (self.off, (self.vel + self.off * decay) / ringing);
        let ((s, c), fade) = ((ringing * dt).sin_cos(), (-decay * dt).exp());
        self.off = (a * c + b * s) * fade;
        self.vel = ((b * ringing - a * decay) * c - (a * ringing + b * decay) * s) * fade;
        if self.off.length_squared() < 1e-6 && self.vel.length_squared() < 1e-4 {
            *self = Spring::default();
        }
    }
}

/// How quickly a flinch springs back (rad/s, undamped) and how damped (1:
/// critically): a part's (over in about a third of a second, a little past
/// rest and back), and the whole body's, heavier.
const PART_SPRING: (f32, f32) = (16.0, 0.55);
const BODY_SPRING: (f32, f32) = (11.0, 0.6);
/// A hit taking this share of a creature's health flinches it fully; less,
/// less (as the square root), and more, more, up to the second times.
const FLINCH_HARD: (f32, f32) = (0.25, 1.5);
/// A full flinch: how fast it sets turning a part that gives to it fully
/// (rad/s), and shoving one that floats (m/s; a centipede's segment, the
/// second).
const FLINCH_TURN: f32 = 11.0;
const FLINCH_SHOVE: (f32, f32) = (1.3, 1.5);
/// How much less each part turns than the one below it that was hit (the
/// body, hit in the head).
const FLINCH_UP: f32 = 0.5;
/// The most a flinch turns (rad/s) and shoves (m/s) anything, however
/// many hits come at once; and how far (rad, m).
const FLINCH_MOST: (f32, f32, f32, f32) = (24.0, 2.5, 0.8, 0.25);

/// How a creature's model flinches from hits ([`Flinch`]): each part
/// turned about its joint (each of a centipede's segments about its
/// middle), the whole body rocked about its feet (one that floats, about
/// its middle), all in the model's frame; and one that floats shoved off
/// where it is (each of a centipede's segments).
#[derive(Clone, Debug, Default)]
struct Flinching {
    turns: Vec<Spring>,
    rock: Spring,
    shoves: Vec<Spring>,
}

impl Flinching {
    /// Still flinching from something.
    #[cfg(test)]
    fn on(&self) -> bool {
        self.rock != Spring::default() || self.turns.iter().chain(&self.shoves).any(|s| *s != Spring::default())
    }

    /// On by `dt`.
    fn step(&mut self, dt: f32) {
        for s in &mut self.turns {
            s.step(PART_SPRING, dt);
        }
        for s in self.shoves.iter_mut().chain([&mut self.rock]) {
            s.step(BODY_SPRING, dt);
        }
    }

    /// No faster than [`FLINCH_MOST`], after hits at once.
    fn hold(&mut self) {
        for s in self.turns.iter_mut().chain([&mut self.rock]) {
            s.vel = s.vel.clamp_length_max(FLINCH_MOST.0);
        }
        for s in &mut self.shoves {
            s.vel = s.vel.clamp_length_max(FLINCH_MOST.1);
        }
    }
}

/// How hard a hit taking `share` of a creature's full health makes it
/// flinch (see [`FLINCH_HARD`]).
fn hardness(share: f32) -> f32 {
    (share.max(0.0) / FLINCH_HARD.0).sqrt().min(FLINCH_HARD.1)
}

/// How far each part of `species` gives to a hit (in the order of its
/// joints; 0: not of its own, the part it hangs from does), and how far
/// the whole body does: a walker's head and arms most, its legs less, a
/// brute hardly, the light ones more, a statue (stone) not at all. A
/// centipede's are its segments' own.
fn gives(species: Species) -> (&'static [f32], f32) {
    match species {
        Species::Walker => (&[0.0, 1.0, 1.2, 0.0, 1.0, 1.0, 0.7, 0.7, 0.45, 0.45, 0.6, 0.6], 0.12),
        Species::Fly => (&[0.6, 0.0, 0.9, 0.9], 0.9),
        Species::Ghost => (&[0.5, 1.0], 0.7),
        Species::Brute => (&[0.35, 0.9, 0.0, 0.7, 0.7, 0.35, 0.35], 0.15),
        Species::Bomber => (&[0.6, 1.2, 0.6, 0.6], 0.5),
        Species::Spitter => (&[0.35, 1.0, 0.0], 0.3),
        Species::Hopper => (&[0.5, 0.0, 0.4, 0.4, 0.35, 0.35], 0.4),
        Species::Statue => (&[0.0; 7], 0.0),
        Species::Turtle => (&[0.3, 1.0, 0.6, 0.6, 0.6, 0.6], 0.25),
        Species::Sheep => (&[0.35, 1.0, 0.5, 0.5, 0.5, 0.5], 0.35),
        Species::Pigeon => (&[0.6, 1.0, 0.9, 0.9, 0.4, 0.4], 0.8),
        // (Its legs don't: they stand where they stand.)
        Species::Stalker => (&[0.0, 1.0, 1.2, 0.0, 1.0, 1.0, 0.7, 0.7, 0.3, 0.0], 0.1),
        Species::Centipede => (&[], 0.0),
    }
}

/// Hits (`hits`, in the world) on a model of `species` posed as `pose`
/// (each part hanging from the one `joints` says, `middles` the middle of
/// each one's mesh in its own frame) under `root`, its body's middle at
/// `centre` and its feet at `pivot` (in the model's frame): the part
/// nearest the line each came along set turning away from it about its
/// joint, those it hangs from less and less; the whole body set rocking on
/// `pivot` (the further from it the hit, the more); one that floats
/// (`pivot` its middle) shoved along the line besides.
fn take_hits(f: &mut Flinching, species: Species, hits: &[Flinch], (centre, root): (Vec3, &Transform), (joints, pose, middles): (&Joints, &[Transform], &[Vec3]), pivot: Vec3) {
    let (part_gives, rocks) = gives(species);
    let floats = pivot == Vec3::ZERO;
    f.turns.resize(pose.len(), Spring::default());
    f.shoves.resize(1, Spring::default());
    let at = globals_by(joints, pose);
    let mids: Vec<Vec3> = at.iter().zip(middles).map(|(g, m)| g.transform_point(*m)).collect();
    let back = root.rotation.inverse();
    for hit in hits {
        let p = back * (hit.at - centre - root.translation);
        let Some(d) = (back * hit.dir).try_normalize() else { continue };
        let hard = hardness(hit.share);
        // Turned about `joint` (as far as `give`, less if it lands nearer
        // it than `reach`) the way the hit pushes what's out along the line
        // from it.
        let spin = |joint: Vec3, give: f32, reach: f32| {
            let lever = p - joint;
            lever.cross(d) / lever.length().max(reach) * (give * hard * FLINCH_TURN)
        };
        let off = |m: Vec3| (m - p).reject_from_normalized(d).length_squared();
        let Some(mut k) = (0..mids.len()).min_by(|&i, &j| off(mids[i]).total_cmp(&off(mids[j]))) else { continue };
        let mut share = 1.0;
        loop {
            let give = part_gives.get(k).copied().unwrap_or(0.0);
            if give > 0.0 {
                f.turns[k].vel += spin(at[k].translation, give * share, 0.15);
                share *= FLINCH_UP;
            }
            match joints.get(k).and_then(|j| j.0) {
                Some(up) => k = up,
                None => break,
            }
        }
        f.rock.vel += spin(pivot, rocks, species.size() * 0.6);
        if floats {
            f.shoves[0].vel += d * (rocks * hard * FLINCH_SHOVE.0);
        }
    }
    f.hold();
}

/// Hits on a centipede (`hits`, in the world): the segment nearest the
/// line each came along turned away from it about its middle and shoved
/// along it, the next ones each way shoved less.
fn take_centipede_hits(f: &mut Flinching, b: &Brain, hits: &[Flinch]) {
    let n = b.segments.len();
    f.turns.resize(n, Spring::default());
    f.shoves.resize(n, Spring::default());
    for hit in hits {
        let Some(d) = hit.dir.try_normalize() else { continue };
        let off = |k: usize| (b.segments[k].pos - hit.at).reject_from_normalized(d).length_squared();
        let Some(k) = (0..n).min_by(|&i, &j| off(i).total_cmp(&off(j))) else { continue };
        let hard = hardness(hit.share);
        let lever = hit.at - b.segments[k].pos;
        f.turns[k].vel += lever.cross(d) / lever.length().max(0.15) * (hard * FLINCH_TURN);
        for (j, s) in f.shoves.iter_mut().enumerate() {
            let near = [1.0, 0.45, 0.15].get(j.abs_diff(k)).copied().unwrap_or(0.0);
            s.vel += d * (near * hard * FLINCH_SHOVE.1);
        }
    }
    f.hold();
}

/// A model posed as `pose` under `root` (each part hanging from the one
/// `joints` says, its feet at `pivot`) turned and shoved as it's flinching
/// (`f`): each part about its joint, the whole body about its feet.
fn flinched(f: &Flinching, joints: &Joints, pivot: Vec3, root: &mut Transform, pose: &mut [Transform]) {
    if f.turns.iter().any(|s| s.off != Vec3::ZERO) {
        // (Each turn's in the model's frame: in the frame of the part it
        // hangs from, as that's posed.)
        let at = globals_by(joints, pose);
        for (k, s) in f.turns.iter().enumerate().filter(|(_, s)| s.off != Vec3::ZERO) {
            let up = joints.get(k).and_then(|j| j.0).map_or(Quat::IDENTITY, |j| at[j].rotation);
            if let Some(p) = pose.get_mut(k) {
                p.rotation = Quat::from_scaled_axis(up.inverse() * s.off.clamp_length_max(FLINCH_MOST.2)) * p.rotation;
            }
        }
    }
    let rock = Quat::from_scaled_axis(f.rock.off.clamp_length_max(FLINCH_MOST.2));
    let shove = f.shoves.first().map_or(Vec3::ZERO, |s| s.off.clamp_length_max(FLINCH_MOST.3));
    root.translation += root.rotation * (root.scale * (pivot - rock * pivot + shove));
    root.rotation *= rock;
}

// ---------------------------------------------------------------------------
// The gun

/// One of the weapons held in a fist ([`ARMS`]), in first person: all are
/// there, only the one in hand showing.
#[derive(Component)]
struct GunModel {
    weapon: Weapon,
    /// Its frame, the part that moves as it fires, and the third (see
    /// [`arm_meshes`]); what's loaded into it as it's reloaded, if anything.
    frame: Entity,
    moving: Entity,
    third: Entity,
    loose: Option<Entity>,
    /// Whether it was being reloaded last time, and how far through the
    /// shotgun's pump after it is (s; none: not pumping).
    was_reloading: bool,
    pump: Option<f32>,
    /// How the shotgun's turned to be loaded just now (eased: onto its
    /// side, and back upright).
    turn: Quat,
    bob: f32,
    sway: f32,
    /// Lagging behind the view when turning.
    lag: Vec2,
    last_look: Quat,
    /// The bow: how far it was drawn when last it was, how far up to the
    /// string the hand that drew it had come by then (0 to 1), and how long
    /// ago that was (s).
    drawn: f32,
    reached: f32,
    since_draw: f32,
}

impl GunModel {
    fn new(weapon: Weapon, [frame, moving, third]: [Entity; 3], loose: Option<Entity>) -> GunModel {
        let (turn, lag) = (Quat::IDENTITY, Vec2::ZERO);
        GunModel { weapon, frame, moving, third, loose, was_reloading: false, pump: None, turn, bob: 0.0, sway: 0.0, lag, last_look: Quat::IDENTITY, drawn: 0.0, reached: 0.0, since_draw: 10.0 }
    }
}

/// How far a view that looked `last` has turned to look `now`, as it saw
/// it: to the left, and up (radians; a roll about its line of sight is
/// neither).
fn turned(last: Quat, now: Quat) -> Vec2 {
    let sight = last.inverse() * now * Vec3::NEG_Z;
    Vec2::new((-sight.x).atan2(-sight.z), sight.y.clamp(-1.0, 1.0).asin())
}

/// The shotgun's pump after a reload, as `gun` (`shown`, and `reloading`
/// now) follows it `dt` on: begun as a reload ends, on for [`PUMP`] s. Out
/// of view (put away, or the view behind) it's forgotten, so a reload
/// broken off by switching away isn't pumped for on coming back. Nor is
/// one cut short by a shot (`fired`, just now), or a pump a shot comes in
/// the middle of: the shot's own pump follows it.
fn pump(gun: &mut GunModel, shown: bool, reloading: bool, fired: bool, dt: f32) {
    if !shown {
        (gun.was_reloading, gun.pump) = (false, None);
        return;
    }
    gun.pump = match (gun.was_reloading && !reloading && gun.weapon == Weapon::Shotgun, gun.pump) {
        _ if fired => None,
        (true, _) => Some(0.0),
        (false, Some(t)) if t + dt < PUMP => Some(t + dt),
        _ => None,
    };
    gun.was_reloading = reloading;
}

/// The flash at the muzzle of whichever is in hand, and its light.
#[derive(Resource)]
struct GunFlash {
    flash: Entity,
    light: Entity,
    /// The last shot seen, to roll the flash afresh for each.
    since_shot: f32,
    roll: f32,
}

/// Where the gun sits in front of the eye (at the default 85° field of
/// view), and how big it is: small and close, so it never reaches into
/// walls.
const GUN_AT: Vec3 = Vec3::new(0.075, -0.085, -0.17);
/// Where the bow's held, by the left hand: out ahead on the right, where
/// the other weapons are, so it's seen a little from the side (from right
/// behind the string, as an archer sees it, it'd be only a line), its
/// arrow along the view (so pointing, on the screen, at the crosshair);
/// how far its top leans out (rad); and where the right elbow is, drawing
/// it, out to the right below the view.
const BOW_HELD: Vec3 = Vec3::new(0.17, -0.085, -0.42);
const BOW_CANT: f32 = 0.38;
const DRAW_ELBOW: Vec3 = Vec3::new(0.3, -0.3, 0.02);
const GUN_SCALE: f32 = 0.5;
/// Where the hand is round the grip, in the gun's own frame: where the
/// body's is, holding it in third person.
const GRIP: Vec3 = Vec3::new(0.0, -0.065 / HAND_GUN, 0.01 / HAND_GUN);

fn spawn_gun(mut commands: Commands, assets: Res<ModelAssets>, camera: Single<Entity, With<MainCamera>>) {
    for (k, &weapon) in ARMS.iter().enumerate() {
        let root = commands.spawn((Transform::from_translation(GUN_AT), Visibility::Hidden, ChildOf(*camera))).id();
        let mut part = |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>| {
            commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), ChildOf(root))).id()
        };
        let [frame, moving, glow] = &assets.arms[k];
        let frame = part(frame, &assets.metal);
        let moving = part(moving, &assets.metal);
        let third = part(glow, third_material(&assets, weapon));
        // (What's loaded: tiny while it's out of sight.)
        let loose = assets.loose[k].as_ref().map(|mesh| part(mesh, &assets.metal));
        if let Some(loose) = loose {
            commands.entity(loose).insert(Transform::from_scale(Vec3::splat(1e-4)));
        }
        commands.entity(root).insert(GunModel::new(weapon, [frame, moving, third], loose));
    }
    // The flash hangs off the camera rather than the gun: see `animate_gun`.
    let flash = (Mesh3d(assets.star.clone()), MeshMaterial3d(assets.flash.clone()), Visibility::Hidden, ChildOf(*camera));
    let flash = commands.spawn(flash).id();
    let lamp = PointLight { color: srgb(255, 214, 140), intensity: 0.0, range: 12.0, shadow_maps_enabled: false, ..default() };
    let light = commands.spawn((lamp, Transform::default(), ChildOf(*camera))).id();
    commands.insert_resource(GunFlash { flash, light, since_shot: 10.0, roll: 0.0 });
}

/// How far from the grip the tip of the sword's blade is, or the far side
/// of the hammer's head (in the pistol's measure, as [`arm_meshes`] makes
/// them).
fn swung_tip(weapon: Weapon) -> f32 {
    if weapon == Weapon::Hammer { 0.64 } else { 0.7 }
}

/// Whether `weapon` flashes at the muzzle as it fires (the railgun's shot
/// is its own light, and the gravity gun's no shot at all; nor's a charge
/// thrown).
fn flashes(weapon: Weapon) -> bool {
    !matches!(weapon, Weapon::Rail | Weapon::Gravity | Weapon::Sword | Weapon::Bow | Weapon::Hammer | Weapon::Charges)
}

/// How far back the bow's tips come at full draw, as against where they
/// are unstrung-straight (their z so many times as far back), and how much
/// nearer each other; and how the string and limbs ring after an arrow's
/// loosed: how far (of a full draw's bend), how quickly it dies away (1/s)
/// and how fast it goes (rad/s).
const BOW_FLEX: (f32, f32) = (1.1, 0.1);
const BOW_TWANG: (f32, f32, f32) = (0.22, 11.0, 58.0);

/// The bow's limbs, string and arrow (its frame, moving and third parts)
/// drawn back `draw` of the way: the limbs bent, their tips back and
/// nearer each other; the string from tip to tip by way of the hand, the
/// arrow with it. The next arrow comes up onto the string from below as
/// `nock` goes from 0 (none on it) to 1; and for a moment after one's
/// loosed (`since_loose` s ago) the limbs spring past where they rest and
/// the string rings.
fn bow_parts(draw: f32, nock: f32, since_loose: f32) -> [Transform; 3] {
    let ring = if since_loose < 0.6 { (-BOW_TWANG.1 * since_loose).exp() * (BOW_TWANG.2 * since_loose).cos() } else { 0.0 };
    let bend = draw - BOW_TWANG.0 * ring * (1.0 - draw);
    let (deep, tall) = (1.0 + BOW_FLEX.0 * bend, 1.0 - BOW_FLEX.1 * bend);
    let limbs = Transform::from_scale(Vec3::new(1.0, tall, deep));
    // (The string: its tips on the limbs', its middle a unit behind them
    // as it's made, brought to where the hand has it.)
    let pull = BOW_STRING + BOW_PULL * draw - BOW_STRING * deep + 0.03 * ring * (1.0 - draw);
    let pull = if pull.abs() < 1e-3 { 1e-3 } else { pull };
    let string = Transform::from_translation(Vec3::Z * BOW_STRING * deep)
        .with_scale(Vec3::new(1.0, tall, pull))
        .mul_transform(Transform::from_translation(-Vec3::Z * BOW_STRING));
    let coming = 1.0 - nock.clamp(0.0, 1.0);
    let arrow = Transform::from_translation(Vec3::new(0.06, -0.32, 0.08) * coming + bow_nock(draw) - Vec3::Z * BOW_STRING)
        .with_rotation(Quat::from_rotation_x(-0.5 * coming))
        .with_scale(Vec3::splat(if nock > 0.0 { 1.0 } else { 1e-4 }));
    [limbs, string, arrow]
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_gun(
    time: Res<Time>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    player: Res<Player>,
    combat: Res<Combat>,
    grip: Res<Grip>,
    (swing, bow, chain, mut edge): (Res<Swing>, Res<Bow>, Res<crate::chain::Chain>, ResMut<sword::Edge>),
    shared: Option<ResMut<GunFlash>>,
    mut guns: Query<(&mut GunModel, &mut Transform, &mut Visibility)>,
    mut parts: Query<&mut Transform, Without<GunModel>>,
    mut shown_parts: Query<&mut Visibility, Without<GunModel>>,
    mut lights: Query<&mut PointLight>,
    mut hand: ResMut<FirstPersonHand>,
    (arsenal, assets, mut looks): (Res<crate::combat::Arsenal>, Res<ModelAssets>, Query<&mut MeshMaterial3d<StandardMaterial>>),
) {
    let Some(mut shared) = shared else { return };
    let weapon = settings.weapon;
    // Reloading: dipped down a little, and the weapon's own sequence (see
    // `reload_pose`).
    let dip = arsenal.dip * arsenal.dip * (3.0 - 2.0 * arsenal.dip);
    let first_person = game.models && !player.behind();
    let t = combat.since_shot;
    let firing = first_person && arm(weapon).is_some() && flashes(weapon) && t < 0.06;
    // The flash stays visible (just tiny between shots): something only
    // shown for a few frames can be gone before it's ready to draw.
    if let Ok(mut flash) = shown_parts.get_mut(shared.flash) {
        let on = first_person && arm(weapon).is_some();
        flash.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    }
    if let Ok(mut light) = lights.get_mut(shared.light) {
        light.color = if cold(weapon) { srgb(150, 225, 255) } else { srgb(255, 214, 140) };
        light.intensity = if firing { 60_000.0 * (1.0 - t / 0.06) } else { 0.0 };
    }
    // (Still while the game's paused, as the body is.)
    let dt = if game.playing() { time.delta_secs() } else { 0.0 };
    // (A shot this frame: the time since is still nothing.)
    let fired = t < 1e-6;
    // (Where the view looks in the world, not its yaw and pitch: those are
    // worked out afresh, with a jump, when a warp turns the body.)
    let look = player.frame.look(player.yaw, player.pitch);
    let mut muzzle = None;
    for (mut gun, mut tf, mut visibility) in &mut guns {
        let shown = first_person && weapon == gun.weapon;
        visibility.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
        if !shown {
            // (Put away: at rest, for when it's next out; the view's turns
            // meanwhile aren't its to lag behind.)
            pump(&mut gun, false, false, false, dt);
            (gun.last_look, gun.lag, gun.turn, gun.since_draw) = (look, Vec2::ZERO, Quat::IDENTITY, 10.0);
            continue;
        }
        // Bob while walking, like the sprite.
        let speed = player.ground_speed();
        gun.bob += dt * speed * 1.3;
        gun.sway += ((player.striding() as u8 as f32) - gun.sway) * (1.0 - (-8.0 * dt).exp());
        // Lag behind turns a little.
        // (Through a warp the view was turned with the world, not by the
        // hand: that's nothing to lag behind.)
        let last = player.warped.map_or(gun.last_look, |m| m.rot(gun.last_look));
        let turned = turned(last, look).clamp(Vec2::splat(-0.2), Vec2::splat(0.2));
        gun.last_look = look;
        gun.lag = (gun.lag + turned) * (-12.0 * dt).exp();
        // A sharp kick when it fires, easing back: harder for the bigger ones.
        let (pace, hard) = crate::combat::recoil(weapon);
        let slow = pace.sqrt();
        let kick = (hard / 1.5).min(2.2) * if t < 0.025 { t / 0.025 } else { (-(t - 0.025) / (0.07 * slow)).exp() };
        let kick = if weapon.swung() { 0.0 } else { kick };
        // Same size on screen at any field of view (aiming's narrower too).
        let fov = (player.fov(settings.fov).to_radians() * 0.5).tan() / 42.5f32.to_radians().tan();
        // Aimed: steadier, and a gun down its sights in the middle of the
        // view (but for a reload, which takes it down out of the aim), its
        // kick tipping it up less.
        let steady = 1.0 - 0.75 * player.aimed();
        let sighted = if sights(weapon).is_some() { player.aimed() * (1.0 - dip) } else { 0.0 };
        let bob = Vec3::new(gun.bob.sin() * 0.006, -(gun.bob * 2.0).cos().abs() * 0.005, 0.0) * gun.sway * steady;
        // Held: the gravity gun trembles with what it's holding.
        let strain = if weapon == Weapon::Gravity && grip.holding() { 0.0015 + 0.004 * grip.strain() } else { 0.0 };
        let shake = Vec3::new((time.elapsed_secs() * 71.0).sin(), (time.elapsed_secs() * 53.0).cos(), 0.0) * strain;
        let (rest, turn) = held(weapon, sighted);
        let at = rest + bob + shake + Vec3::new(-gun.lag.x * 0.04, -gun.lag.y * 0.04, 0.0) * steady + Vec3::new(0.0, 0.004, 0.028) * kick;
        // (Coming up after a change; dipped by a landing: see `sway`.)
        let mut at = at - Vec3::Y * (RAISE_DROP * raising(combat.since_switch) + hand.dip);
        let lag = Quat::from_rotation_y(gun.lag.x * 0.5 * steady) * Quat::from_rotation_x(gun.lag.y * 0.4 * steady);
        tf.rotation = turn * Quat::from_rotation_x(0.32 * kick * (1.0 - 0.6 * sighted)) * lag;
        match weapon {
            // The sword (or the hammer): its blade where the swing has it,
            // the fist going across with it.
            Weapon::Sword | Weapon::Hammer => {
                let h = sword::held(&swing);
                at += h.fist;
                // (Tipped up a little from where it cuts, the more the
                // flatter it lies: seen along its length, not end on.)
                // (And not so far back, held back over the shoulder, that
                // it's out of the view.)
                let blade = h.blade.slerp(sword::POISED, h.poise);
                let seen = blade + Vec3::Y * (0.45 * (1.0 - blade.y.abs())) - Vec3::Z * (0.5 * blade.z.max(0.0));
                let seen = seen.normalize_or(blade);
                tf.rotation = lag * Quat::from_rotation_arc(Vec3::NEG_Z, seen);
            }
            // The bow, in the left hand out ahead, right of the middle:
            // canted, its top leaning out; coming up a little as it's drawn.
            Weapon::Bow => {
                // (Held all the way back, it trembles; let go, it jumps
                // forward in the hand, and tips.)
                let strain = Vec3::new((time.elapsed_secs() * 47.0).sin(), (time.elapsed_secs() * 61.0).cos(), 0.0) * 0.0012 * smoothstep(0.9, 1.0, bow.draw);
                let jump = if bow.since_loose < 0.5 { (-13.0 * bow.since_loose).exp() } else { 0.0 };
                at += BOW_HELD - GUN_AT + Vec3::new(0.0, 0.012, 0.0) * bow.draw + strain + Vec3::new(0.0, -0.004, -0.03) * jump;
                tf.rotation = lag * Quat::from_rotation_z(-BOW_CANT) * Quat::from_rotation_x(-0.12 * jump);
            }
            _ => {}
        }
        // (Brought up and in, towards the middle of the view, where what's
        // done to it shows: a weapon with a clip, reloaded.)
        if weapon.clip().is_some() {
            at += RELOAD_AT * dip;
        }
        tf.translation = Vec3::new(at.x * fov, at.y * fov, at.z);
        // The fist stays its own size, whatever it holds.
        tf.scale = Vec3::splat(GUN_SCALE * fov);
        // Where the reload's got to: the whole clip's, or the shotgun's
        // shell, or its pump once the last's in.
        let reloading = arsenal.reloading.zip(weapon.clip());
        pump(&mut gun, true, reloading.is_some(), fired, dt);
        let stage = stage_of(weapon, arsenal.reloading, gun.pump);
        let pose = stage.map_or(Reloading::REST, |s| reload_pose(weapon, s));
        // (The shotgun's rolled onto its side for as long as shells go in,
        // and back as it's pumped: eased, so a reload cut short by a shot,
        // or the pump after one shell, brings it round rather than snapping.)
        let turned = if weapon == Weapon::Shotgun {
            gun.turn = gun.turn.slerp(pose.turn, 1.0 - (-SIDE_RATE * dt).exp());
            gun.turn
        } else {
            Quat::IDENTITY.slerp(pose.turn, dip)
        };
        // (Turned about the grip, so the fist stays round it.)
        let pivot = GRIP;
        let about = Transform::from_translation(pivot + pose.shift * first_person_size(weapon)).with_rotation(turned) * Transform::from_translation(-pivot);
        *tf = tf.mul_transform(about);
        let fist = *tf;
        hand.right = Some(tf.mul_transform(Transform::from_translation(GRIP)));
        tf.scale *= first_person_size(weapon);
        // What's loaded, where it is (the spent cell glowing); the glow out
        // while the breech is open; the left hand at work.
        if let Some(loose) = gun.loose {
            let at = if stage.is_some() { pose.loose } else { loose_at_rest(weapon) };
            if let Ok(mut part) = parts.get_mut(loose) {
                *part = at.map_or(Transform::from_scale(Vec3::splat(1e-4)), Transform::from_translation);
            }
            if let Ok(mut look) = looks.get_mut(loose) {
                let wanted = if pose.spent { &assets.cold } else { &assets.metal };
                if look.0 != *wanted {
                    look.0 = wanted.clone();
                }
            }
        }
        if weapon != Weapon::Bow
            && let Ok(mut third) = parts.get_mut(gun.third)
        {
            third.scale = Vec3::splat(if pose.dark { 1e-4 } else { 1.0 });
        }
        if let Some(at) = pose.hand {
            hand.left = Some(Transform::from_translation(tf.transform_point(at)).with_scale(Vec3::splat(GUN_SCALE * fov)));
        }
        match weapon {
            // A sword's handle across the fist: the forearm off at an angle
            // to the blade, as near the elbow's way as that lets it.
            Weapon::Sword | Weapon::Hammer => {
                let grip = tf.transform_point(SWUNG_GRIP);
                hand.right = Some(fist.with_translation(grip));
                let blade = tf.rotation * Vec3::NEG_Z;
                let elbow = (Vec3::new(ELBOW.x * fov, ELBOW.y * fov, ELBOW.z) - grip).normalize_or(Vec3::NEG_Y);
                let side = (elbow - blade * blade.dot(elbow)).normalize_or(Vec3::NEG_Y);
                let cross = blade.angle_between(elbow).clamp(CROSS.0, CROSS.1);
                hand.toward = Some(blade * cross.cos() + side * cross.sin());
                edge.seen = Some((tf.transform_point(Vec3::NEG_Z * 0.3), tf.transform_point(Vec3::NEG_Z * swung_tip(weapon)), true));
            }
            // The bow in the left fist by its middle; the right comes up
            // to the string as the draw begins and back with it; let go,
            // it stays where it loosed a moment, then drops away.
            Weapon::Bow => {
                hand.left = Some(fist);
                if bow.draw > 0.0 {
                    (gun.drawn, gun.reached, gun.since_draw) = (bow.draw, smoothstep(0.0, 0.12, bow.draw), 0.0);
                } else {
                    gun.since_draw += dt;
                }
                // (From as far up as it had come: a tap that barely draws
                // doesn't bring it all the way up to let go.)
                let reach = gun.reached * (1.0 - smoothstep(0.04, 0.2, gun.since_draw));
                // (And up again with the next arrow, by its tail, till
                // it's on the string.)
                let [_, _, arrow] = bow_parts(bow.draw, bow.nock(), bow.since_loose);
                let (reach, back) = if bow.draw <= 0.0 && bow.nocking() > reach { (bow.nocking(), arrow.transform_point(Vec3::Z * BOW_STRING)) } else { (reach, bow_nock(gun.drawn)) };
                let nock = tf.transform_point(back);
                let elbow = Vec3::new(DRAW_ELBOW.x * fov, DRAW_ELBOW.y * fov, DRAW_ELBOW.z);
                // (From just under the view, on the way to the elbow.)
                let at = nock.lerp(elbow, 0.55).lerp(nock, reach);
                hand.right = (reach > 0.01).then(|| fist.with_translation(at));
                hand.toward = Some((elbow - at).normalize_or(Vec3::NEG_Y));
            }
            _ => {}
        }
        if weapon == Weapon::Bow {
            for (e, tf) in [gun.frame, gun.moving, gun.third].into_iter().zip(bow_parts(bow.draw, bow.nock(), bow.since_loose)) {
                if let Ok(mut part) = parts.get_mut(e) {
                    *part = tf;
                }
            }
        } else if let Ok(mut moving) = parts.get_mut(gun.moving) {
            *moving = match weapon {
                Weapon::Chain => loaded_ball(chain.out(), settings.chain_ball),
                // (None in hand, with none left.)
                Weapon::Charges => moving_part(weapon, t, settings.unlimited_ammo || arsenal.left(weapon) != Some(0)),
                _ => pose.moving.unwrap_or_else(|| moving_part(weapon, t, grip.holding())),
            };
        }
        muzzle = Some((tf.transform_point(muzzle_of(weapon)), GUN_SCALE * fov));
    }
    // A fresh flash for each shot. The barrel points away, so at the muzzle
    // the gun would hide it: it goes nearer the eye on the way there, and
    // smaller to match, which looks the same but is in front of the gun.
    if t < shared.since_shot {
        shared.roll = (shared.roll + 2.4) % TAU;
    }
    shared.since_shot = t;
    let Some((muzzle, scale)) = muzzle else { return };
    if let Ok(mut light) = parts.get_mut(shared.light) {
        light.translation = muzzle + Vec3::new(0.0, 0.03, -0.05);
    }
    if let Ok(mut flash) = parts.get_mut(shared.flash) {
        let big = (crate::combat::recoil(weapon).1 / 1.5).clamp(0.8, 1.8);
        let size = big * (0.8 + 0.5 * (1.0 - t / 0.06).max(0.0) + 0.15 * (shared.roll * 3.0).sin());
        flash.translation = muzzle * 0.5;
        flash.rotation = Quat::from_rotation_z(shared.roll);
        flash.scale = Vec3::splat(if firing && flashes(weapon) { scale * 0.5 * size } else { 1e-4 });
    }
}

/// How long the shotgun's pump after a reload takes (s), and how quickly
/// it rolls onto its side to be loaded and back (1/s).
const PUMP: f32 = 0.35;
const SIDE_RATE: f32 = 14.0;
/// How far a weapon's brought up and in, from where it's held (at the
/// default field of view), to be reloaded.
const RELOAD_AT: Vec3 = Vec3::new(-0.045, 0.05, 0.015);

/// How far (from the eye) a weapon in first person sits below its place
/// when it has just come out, as it comes up.
const RAISE_DROP: f32 = 0.12;

/// How much of the way up a weapon still has to come, `t` seconds after it
/// came out (1 to 0).
fn raising(t: f32) -> f32 {
    (1.0 - t / 0.18).max(0.0).powi(2)
}

/// Where the end of the barrel of `weapon` in hand in first person is,
/// from the eye, at rest, `aimed` of the way into aiming (for the line
/// along a shot); `fov` is the field of view just now.
pub fn gun_muzzle(weapon: Weapon, fov: f32, aimed: f32) -> Vec3 {
    let fov = (fov.to_radians() * 0.5).tan() / 42.5f32.to_radians().tan();
    let (at, rotation) = held(weapon, if sights(weapon).is_some() { aimed } else { 0.0 });
    let translation = Vec3::new(at.x * fov, at.y * fov, at.z);
    let scale = Vec3::splat(GUN_SCALE * fov * first_person_size(weapon));
    Transform { translation, rotation, scale }.transform_point(muzzle_of(weapon))
}

/// How high over its grip the top of each gun's sights is, in its own
/// frame (as [`arm_meshes`] makes it): aimed down them, it's just under the
/// line of sight. None for what isn't aimed down sights: the bow's aimed
/// along its arrow as it's held, and the blades and the gravity gun aren't
/// aimed at all.
fn sights(weapon: Weapon) -> Option<f32> {
    match weapon {
        Weapon::Gun => Some(0.061),
        Weapon::Shotgun => Some(0.043),
        Weapon::Smg => Some(0.049),
        Weapon::Rail => Some(0.047),
        Weapon::Rocket => Some(0.069),
        Weapon::Grenade => Some(0.046),
        _ => None,
    }
}

/// Where a gun aimed down its sights sits in front of the eye (at the
/// default field of view, as [`GUN_AT`]): in the middle, a little further;
/// the top of its sights this far under the line of sight.
const SIGHTED_Z: f32 = -0.19;
const UNDER_SIGHT: f32 = 0.0025;

/// Where `weapon` is held in first person (at the default field of view,
/// as [`GUN_AT`] is) and how it's turned, `sighted` of the way to being
/// aimed down its sights: from out to the right, its barrel turned a little
/// in and up, to the middle, its sights just under the line of sight and
/// along it.
fn held(weapon: Weapon, sighted: f32) -> (Vec3, Quat) {
    let size = GUN_SCALE * first_person_size(weapon);
    let sighted_at = Vec3::new(0.0, -sights(weapon).unwrap_or(0.0) * size - UNDER_SIGHT, SIGHTED_Z);
    let rest = 1.0 - sighted;
    (GUN_AT.lerp(sighted_at, sighted), Quat::from_rotation_y(0.07 * rest) * Quat::from_rotation_x(0.04 * rest))
}

// ---------------------------------------------------------------------------
// The javelin in first person

#[derive(Component)]
struct JavelinModel {
    bob: f32,
    sway: f32,
    time: f32,
}

/// Where the javelin's grip sits in front of the eye (at the default field
/// of view) held up at the side, and riding one; and how big it is. Small
/// and close, like the gun, so it never reaches into walls.
const JAVELIN_AT: Vec3 = Vec3::new(0.1, -0.13, -0.19);
const JAVELIN_RIDE: Vec3 = Vec3::new(0.085, -0.1, -0.15);
const JAVELIN_SCALE: f32 = 0.17;

/// Always there, tiny while it isn't in hand: which also gets thrown ones
/// ready to draw at once (see `animate_gun`).
fn spawn_javelin(mut commands: Commands, assets: Res<ModelAssets>, camera: Single<Entity, With<MainCamera>>) {
    let look = &assets.javelin;
    let tiny = Transform::from_xyz(0.0, 0.0, -0.5).with_scale(Vec3::splat(1e-4));
    let model = (Mesh3d(look.mesh.clone()), MeshMaterial3d(look.material.clone()));
    commands.spawn((JavelinModel { bob: 0.0, sway: 0.0, time: 0.0 }, model, tiny, ChildOf(*camera)));
}

/// The javelin in first person: held up at the side, bobbing while walking;
/// riding one, pointing ahead and juddering; gone from the hand when thrown
/// until the next one comes up.
#[allow(clippy::too_many_arguments)]
fn animate_javelin(
    time: Res<Time>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    player: Res<Player>,
    combat: Res<Combat>,
    quiver: Res<Quiver>,
    mut models: Query<(&mut JavelinModel, &mut Transform)>,
    mut hand: ResMut<FirstPersonHand>,
) {
    let Ok((mut j, mut tf)) = models.single_mut() else { return };
    let shown = game.models && settings.weapon == Weapon::Javelin && !player.behind();
    let held = quiver.in_hand() || quiver.ride.is_some();
    if !shown {
        tf.scale = Vec3::splat(1e-4);
        return;
    }
    // (Still while the game's paused.)
    let dt = if game.playing() { time.delta_secs() } else { 0.0 };
    j.time += dt;
    let speed = player.ground_speed();
    j.bob += dt * speed * 1.3;
    j.sway += ((player.striding() as u8 as f32) - j.sway) * (1.0 - (-8.0 * dt).exp());
    let (at, dir) = match quiver.ride {
        Some(_) => {
            let judder = Vec3::new((j.time * 71.0).sin(), (j.time * 53.0).cos(), 0.0) * 0.003;
            (JAVELIN_RIDE + judder, Vec3::new(-0.22, 0.17, -1.0))
        }
        None => {
            let bob = Vec3::new(j.bob.sin() * 0.006, -(j.bob * 2.0).cos().abs() * 0.005, 0.0) * j.sway;
            (JAVELIN_AT + bob, Vec3::new(-0.12, 1.0, -0.35))
        }
    };
    // Coming up: a new one after a throw, or the javelin after a change.
    // Empty-handed after a throw, the hand follows through, out ahead and
    // then down out of sight, till the next one comes up.
    let up = if held {
        raising(combat.since_switch).max((1.0 - quiver.since_ready / 0.15).clamp(0.0, 1.0).powi(2))
    } else {
        ((quiver.since_throw - 0.12) / 0.2).clamp(0.0, 1.0).powi(2) * 1.6
    };
    let follow = if held { 0.0 } else { (quiver.since_throw / 0.05).min(1.0) };
    let at = at + Vec3::new(-0.05, 0.03, -0.05) * follow - Vec3::Y * (RAISE_DROP * up + hand.dip);
    // Same size on screen at any field of view.
    let fov = (player.fov(settings.fov).to_radians() * 0.5).tan() / 42.5f32.to_radians().tan();
    tf.translation = Vec3::new(at.x * fov, at.y * fov, at.z);
    tf.rotation = Quat::from_rotation_arc(Vec3::NEG_Z, dir.normalize());
    // Round the shaft, the fist the same size as on the gun's grip.
    let rotation = tf.rotation * Quat::from_rotation_x(FRAC_PI_2);
    hand.right = Some(Transform { rotation, scale: Vec3::splat(GUN_SCALE * fov), ..*tf });
    tf.scale = Vec3::splat(if held { JAVELIN_SCALE * fov } else { 1e-4 });
}

// ---------------------------------------------------------------------------
// The arm in first person

/// Where the fists are in first person, from the eye, this frame (in the
/// gun's frame and scale): the right one, holding the weapon (or the bow's
/// string), and which way its forearm goes from it if not to the elbow
/// below the bottom right of the view (a sword's, across its handle); the
/// left one, holding the bow. Set by the weapons' animations, then taken by
/// [`animate_arm`].
#[derive(Resource, Default)]
pub(crate) struct FirstPersonHand {
    right: Option<Transform>,
    toward: Option<Vec3>,
    left: Option<Transform>,
    /// What's in hand has some weight to it ([`sway`]): how far it's
    /// dipped just now (m, at the default field of view; above where it's
    /// held, below 0), and how fast that's changing.
    dip: f32,
    dip_vel: f32,
    /// Where the left fist was drawn last frame (none: out of sight): at
    /// its own work, or on the way there or back.
    left_drawn: Option<Vec3>,
}

impl FirstPersonHand {
    /// The left fist at `at` from the eye this frame (already placed for a
    /// field of view `fov` times the default's): it's drawn as the right is.
    pub(crate) fn left_at(&mut self, at: Vec3, fov: f32) {
        self.left = Some(Transform::from_translation(at).with_scale(Vec3::splat(GUN_SCALE * fov)));
    }

    /// How far what's held is dipped just now (see [`sway`]).
    pub(crate) fn dip(&self) -> f32 {
        self.dip
    }

    /// Whether the left fist was drawn at `at` (or as good as) last frame:
    /// what it holds there is in it, not left behind while it's off at
    /// other work (reloading) or on its way.
    pub(crate) fn left_is_at(&self, at: Vec3) -> bool {
        self.left_drawn.is_some_and(|drawn| drawn.distance(at) < 0.03)
    }

    /// As [`animate_arm`] leaves it with the left fist already where it's
    /// wanted: drawn there (or nowhere). Whether it was wanted.
    #[cfg(test)]
    pub(crate) fn settle_left(&mut self) -> bool {
        self.left_drawn = self.left.take().map(|t| t.translation);
        self.left_drawn.is_some()
    }
}

/// What's held in first person on its spring: how fast it bounces (rad/s)
/// and how much of that's damped (1: none of it's left); how far a landing
/// dips it, for each m/s it lands at, up to so fast a landing; and, in the
/// air, how far it floats against the way the body's going for each m/s
/// (up as it falls, down as it rises), up to so far either way (m).
const HELD_SPRING: (f32, f32) = (17.0, 0.5);
const HELD_LANDING: (f32, f32) = (0.055, 14.0);
const HELD_FLOAT: (f32, f32) = (0.0011, 0.012);

/// What's held in first person has some weight to it: landing dips it (the
/// harder, the further) and it comes back up on a spring; off the ground it
/// floats up a little as the body falls, and lags below as it goes up. On
/// foot only (not in a seat, flying or in the water).
fn sway(time: Res<Time>, game: Res<GameState>, player: Res<Player>, mut hand: ResMut<FirstPersonHand>) {
    let dt = if game.playing() { time.delta_secs().min(0.05) } else { 0.0 };
    if dt <= 0.0 {
        return;
    }
    let afoot = player.mode == MoveMode::Walk && player.seat.is_none() && !player.swimming && !player.limp && !player.dead;
    let aloft = afoot && !player.grounded && player.hover.is_none() && player.sling.is_none();
    let rest = if aloft { (player.frame.rise(player.vel) * HELD_FLOAT.0).clamp(-HELD_FLOAT.1, HELD_FLOAT.1) } else { 0.0 };
    if afoot {
        hand.dip_vel += HELD_LANDING.0 * player.landed.min(HELD_LANDING.1);
    }
    let (rate, damping) = HELD_SPRING;
    let pull = -rate * rate * (hand.dip - rest) - 2.0 * damping * rate * hand.dip_vel;
    hand.dip_vel += pull * dt;
    hand.dip += hand.dip_vel * dt;
}

/// How big a fist is drawn in first person (m across, at the default field
/// of view).
pub(crate) const FIST: f32 = 2.0 * 0.065 / HAND_GUN * GUN_SCALE;

/// The fist (on its entity), and the forearm; the left hand's likewise,
/// and where that was drawn last (none: out of sight).
#[derive(Component)]
struct Arm {
    forearm: Entity,
    left: [Entity; 2],
    left_last: Option<Transform>,
}

/// How fast the left hand goes from one job to the next (m/s, as seen at
/// the default field of view), and how fast it drops out of sight when it
/// has none.
const LEFT_SPEED: (f32, f32) = (2.5, 1.2);

/// Where the left fist is drawn this frame, having been at `last` (none:
/// out of sight) and wanted at `want` now (none: nowhere), moving no more
/// than the steps `reach` (to a job, and dropping away) allow: it turns up
/// where it's first wanted (its jobs bring it in from out of sight
/// themselves), goes from one place to another no faster than a hand does,
/// and with nothing to do drops away towards `elbow` (out of sight) rather
/// than vanishing where it was.
fn left_fist(last: Option<Transform>, want: Option<Transform>, elbow: Vec3, reach: (f32, f32)) -> Option<Transform> {
    match (last, want) {
        (None, want) => want,
        (Some(last), Some(want)) => {
            let to = want.translation - last.translation;
            Some(want.with_translation(last.translation + to.clamp_length_max(reach.0)))
        }
        (Some(last), None) => {
            let to = elbow - last.translation;
            (to.length() > reach.1 + 0.03).then(|| last.with_translation(last.translation + to.normalize_or_zero() * reach.1))
        }
    }
}

/// Where the forearm comes from, below the bottom right of the view (at the
/// default field of view), and how thick it is at the wrist; the left
/// one's, below the bottom left.
const ELBOW: Vec3 = Vec3::new(0.2, -0.3, -0.05);
const LEFT_ELBOW: Vec3 = Vec3::new(-0.22, -0.32, -0.12);
const WRIST: f32 = 0.04 / HAND_GUN * GUN_SCALE;
/// A sword's handle crosses the fist at an angle to the forearm between
/// these (rad): a right angle would point the blade out to the side; the
/// wrist cocks it up and forward, and lets it nearly into line with the
/// arm, raised across the body.
const CROSS: (f32, f32) = (1.7, 2.75);

/// Always there, tiny while no weapon's in hand (see `animate_gun`).
fn spawn_arm(mut commands: Commands, assets: Res<ModelAssets>, camera: Single<Entity, With<MainCamera>>) {
    let tiny = Transform::from_xyz(0.0, 0.0, -0.5).with_scale(Vec3::splat(1e-4));
    let part = |commands: &mut Commands, mesh: &Handle<Mesh>| {
        commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(assets.skin.clone()), tiny, ChildOf(*camera))).id()
    };
    let forearm = part(&mut commands, &assets.arm[1]);
    let fist = part(&mut commands, &assets.arm[0]);
    let left = [part(&mut commands, &assets.arm[0]), part(&mut commands, &assets.arm[1])];
    commands.entity(fist).insert(Arm { forearm, left, left_last: None });
}

/// The fist where the weapon's held, and the forearm from the wrist to the
/// elbow out of sight; the left one where its work is, getting there and
/// away again as a hand does ([`left_fist`]).
#[allow(clippy::too_many_arguments)]
fn animate_arm(
    time: Res<Time>,
    game: Res<GameState>,
    player: Res<Player>,
    settings: Res<PlayerSettings>,
    mut hand: ResMut<FirstPersonHand>,
    mut arms: Query<(Entity, &mut Arm)>,
    mut parts: Query<&mut Transform, Without<Arm>>,
    mut fists: Query<&mut Transform, With<Arm>>,
) {
    let Ok((fist, mut arm)) = arms.single_mut() else { return };
    let fov = (player.fov(settings.fov).to_radians() * 0.5).tan() / 42.5f32.to_radians().tan();
    let toward = hand.toward.take();
    // (With the view behind the body, or sprites for hands, there's none
    // to see: gone at once, not dropping away over a view it isn't in.)
    let dt = if game.playing() { time.delta_secs() } else { 0.0 };
    let elbow = Vec3::new(LEFT_ELBOW.x * fov, LEFT_ELBOW.y * fov, LEFT_ELBOW.z);
    let first_person = game.models && !player.behind() && player.free.is_none();
    let left = left_fist(arm.left_last.filter(|_| first_person), hand.left.take().filter(|_| first_person), elbow, (LEFT_SPEED.0 * fov * dt, LEFT_SPEED.1 * fov * dt));
    if arm.left_last != left {
        arm.left_last = left;
    }
    hand.left_drawn = left.map(|t| t.translation);
    let hands = [(hand.right.take(), [fist, arm.forearm], ELBOW, toward), (left, arm.left, LEFT_ELBOW, None)];
    for (at, [fist, forearm], elbow, toward) in hands {
        // (The right fist carries the arm; the rest are plain parts.)
        let mut place = |e: Entity, to: &dyn Fn(&mut Transform)| {
            if let Ok(mut tf) = parts.get_mut(e) {
                to(&mut tf);
            } else if let Ok(mut tf) = fists.get_mut(e) {
                to(&mut tf);
            }
        };
        let Some(at) = at else {
            for e in [fist, forearm] {
                place(e, &|tf| tf.scale = Vec3::splat(1e-4));
            }
            continue;
        };
        // To the elbow out of sight, or (a sword's) on along its own way,
        // far enough to be out of sight too.
        let elbow = match toward {
            Some(way) => at.translation + way * 0.7,
            None => Vec3::new(elbow.x * fov, elbow.y * fov, elbow.z),
        };
        // From inside the fist, so the end of the wrist doesn't show.
        let wrist = at.translation + (elbow - at.translation).normalize_or_zero() * (0.03 * at.scale.x);
        place(fist, &|tf| *tf = at);
        let along = elbow - wrist;
        place(forearm, &|tf| {
            tf.translation = wrist;
            tf.rotation = Quat::from_rotation_arc(Vec3::Z, along.normalize_or(Vec3::Z));
            tf.scale = Vec3::new(WRIST * fov, WRIST * fov, along.length());
        });
    }
}

// ---------------------------------------------------------------------------
// The player's body (third person)

/// What's in hand (`weapon`) put away while the player lies limp or dead,
/// and until they're up again (the view back where it was): nothing's
/// taken up meanwhile, and what's given back meanwhile (the hands letting
/// go of what they carried hand back the weapon they'd put away) is put
/// away instead; then it's back in hand. The weapon in hand from now, if
/// that's a change (so the settings are only touched when it is).
fn stow(p: &mut Player, weapon: Weapon) -> Option<Weapon> {
    if p.limp || p.dead || p.rising > 0.0 {
        if p.stowed.is_none() || weapon != Weapon::Empty {
            p.stowed = Some(weapon);
        }
        (weapon != Weapon::Empty).then_some(Weapon::Empty)
    } else {
        p.stowed.take().filter(|w| *w != weapon)
    }
}

/// The player's walker (on the root of the model).
#[derive(Component)]
pub(crate) struct Avatar {
    parts: Vec<Entity>,
    /// The weapons it can hold in its fist, in the order of [`ARMS`] (the
    /// one in hand showing; the bow in the left), the bow's string and
    /// arrow, the ball in the ball and chain cannon's mouth, and the flash
    /// and the light at the muzzle.
    arms: Vec<Entity>,
    bow: Option<[Entity; 3]>,
    loaded: Option<Entity>,
    flash: Entity,
    light: Entity,
    /// The javelin in hand (tiny while it isn't).
    spear: Entity,
    /// The surfboard (its own entity, shown in first person too), and the
    /// light under it.
    board: Entity,
    board_light: Entity,
    /// The hang glider (its own entity, shown in first person too), and
    /// how far the body's lying under it (eased).
    glider: Entity,
    prone: f32,
    /// Through the stride: 0..1 is a step with each foot.
    phase: f32,
    /// Eased: pace over the ground, how far into the air, the whole body's
    /// lean (forwards, to the left), how far the weapon is raised, how much
    /// it's on the board, crouching on it, dashing and riding a javelin.
    pace: f32,
    air: f32,
    lean: Vec2,
    aim: f32,
    surf: f32,
    crouch: f32,
    dash: f32,
    sling: f32,
    time: f32,
    /// Last frame's velocity, to lean into speeding up, braking and turning
    /// (and crouch as the hover pushes); time off the ground.
    last_vel: Vec3,
    /// Posed last frame (where the body is), so it can go limp as it was;
    /// and where the body was then ([`Player::pos`]), so the ragdoll's laid
    /// as far on from there as the body's gone since.
    posed: bool,
    drawn: Vec3,
    falling: f32,
    /// The last shot seen, to roll the flash afresh for each.
    since_shot: f32,
    roll: f32,
    /// The left arm working a tool (the grappling hook, blink): how far
    /// it's raised (eased), the way it points, and the blink's glow in its
    /// hand (and how bright, eased).
    left: f32,
    left_aim: Vec3,
    orb: Entity,
    glow: f32,
    /// How far the left hand's gone to the weapon to reload it (see
    /// [`reaching`]), eased.
    reload: f32,
    /// How hard it last landed (0 to 1), wearing off, and how far the
    /// knees have given under it (following that, over a few frames).
    landing: f32,
    give: f32,
    /// Where the hips were last frame, getting into a seat or sat in it
    /// (none: on foot).
    hips: Option<Vec3>,
    /// Swimming: how much (eased), through the stroke (0..1 each arm's),
    /// and how far over it lies along its way (rad from upright, eased).
    swim: f32,
    stroke: f32,
    lie: f32,
}

impl Avatar {
    /// What goes with the body but isn't hung from it: the surfboard and
    /// the hang glider.
    pub(crate) fn carried(&self) -> [Entity; 2] {
        [self.board, self.glider]
    }
}

#[cfg(test)]
impl Avatar {
    /// A body of `parts`, carrying the board and the glider it's given, not
    /// posed yet, holding nothing.
    pub(crate) fn bare(parts: Vec<Entity>, [board, glider]: [Entity; 2]) -> Avatar {
        let none = Entity::PLACEHOLDER;
        Avatar {
            parts, arms: Vec::new(), bow: None, loaded: None, flash: none, light: none, spear: none, board, board_light: none, glider,
            prone: 0.0, phase: 0.0, pace: 0.0, air: 0.0, lean: Vec2::ZERO, aim: 0.0, surf: 0.0, crouch: 0.0, dash: 0.0, sling: 0.0,
            time: 0.0, last_vel: Vec3::ZERO, posed: false, drawn: Vec3::ZERO, falling: 0.0, since_shot: 10.0, roll: 0.0, left: 0.0,
            left_aim: Vec3::NEG_Z, orb: none, glow: 0.0, reload: 0.0, landing: 0.0, give: 0.0, hips: None, swim: 0.0, stroke: 0.0,
            lie: 0.0,
        }
    }
}

/// Landing: how fast (m/s) bends the knees all they bend for one, how
/// quickly that wears off (1/s), and how far down a squat that is.
const LANDING: (f32, f32, f32) = (16.0, 7.0, 0.55);

/// Walker feet: middle and radii, on the shin.
const FOOT: Vec3 = Vec3::new(0.0, -0.33, -0.05);
const FOOT_SIZE: Vec3 = Vec3::new(0.06, 0.04, 0.1);
/// From the middle of the walking capsule down to the floor.
const FLOOR: f32 = HALF + RADIUS;
/// The gun in hand: how big, and where it sits on the right forearm so the
/// grip is in the fist and the barrel runs along the arm.
const HAND_GUN: f32 = 1.3;
const HAND_GRIP: Vec3 = Vec3::new(0.0, -0.31, -0.065);
/// The javelin in hand, gripped in the fist: held up past the arm (leaning
/// forwards a little to clear it), or along the arm when raised.
const SPEAR_UP: f32 = FRAC_PI_2 - 0.25;

/// How bright the glow under the surfboard is.
const BOARD_GLOW: f32 = 20_000.0;

/// A walker's pose: each part's turn (about x, then y, then z) from where it
/// hangs, and how far the pelvis is raised and moved back.
#[derive(Clone, Copy, Default)]
struct Pose {
    turns: [Vec3; walker::COUNT],
    rise: f32,
    back: f32,
}

impl Pose {
    /// Part of the way (`t`) to `other`.
    fn mix(mut self, other: &Pose, t: f32) -> Pose {
        for (a, b) in self.turns.iter_mut().zip(&other.turns) {
            *a = a.lerp(*b, t);
        }
        self.rise += (other.rise - self.rise) * t;
        self.back += (other.back - self.back) * t;
        self
    }

    /// Add `w` of `other` (for weighted sums).
    fn add(&mut self, other: &Pose, w: f32) {
        for (a, b) in self.turns.iter_mut().zip(&other.turns) {
            *a += *b * w;
        }
        self.rise += other.rise * w;
        self.back += other.back * w;
    }
}

/// Which way is outwards (x) for the leg or arm on `side` (0 left, 1 right).
fn outwards(side: usize) -> f32 {
    if side == 0 { -1.0 } else { 1.0 }
}

/// Standing about: breathing, shifting its weight, looking around a little.
fn idle_pose(t: f32) -> Pose {
    use walker::*;
    let mut p = Pose::default();
    let breath = (1.5 * t).sin();
    for side in 0..2 {
        let out = outwards(side);
        p.turns[THIGHS[side]] = Vec3::new(0.02, 0.0, out * 0.05);
        p.turns[SHINS[side]] = Vec3::new(-0.06, 0.0, -out * 0.05);
        p.turns[ARMS[side]] = Vec3::new(0.05 + 0.02 * breath, 0.0, out * (0.14 + 0.02 * breath));
        p.turns[FOREARMS[side]] = Vec3::new(0.25, 0.0, 0.0);
    }
    p.turns[PELVIS] = Vec3::new(0.0, 0.0, 0.025 * (0.55 * t).sin());
    p.turns[TORSO] = Vec3::new(-0.02 + 0.015 * breath, 0.0, -0.02 * (0.55 * t).sin());
    p.turns[HEAD] = Vec3::new(0.03 + 0.03 * (0.31 * t).sin(), 0.3 * (0.23 * t).sin() * (0.41 * t).sin(), 0.0);
    p
}

/// Walking: `phase` through the stride, `amp` how long the steps are (1 at
/// a brisk walk).
fn walk_pose(phase: f32, amp: f32) -> Pose {
    use walker::*;
    let mut p = Pose::default();
    let s = (TAU * phase).sin();
    for side in 0..2 {
        let out = outwards(side);
        let u = phase + 0.5 * side as f32;
        let su = (TAU * u).sin();
        // Forward and back, the knee bending as the foot swings through.
        p.turns[THIGHS[side]] = Vec3::new(0.42 * amp * su, 0.0, out * 0.03);
        let lift = (TAU * (u + 0.02)).cos().max(0.0).powf(1.5);
        p.turns[SHINS[side]] = Vec3::new(-0.06 - 0.95 * amp * lift, 0.0, -out * 0.03);
        // Arms swing against the legs.
        let swing = -0.38 * amp * su;
        p.turns[ARMS[side]] = Vec3::new(swing, 0.0, out * 0.12);
        p.turns[FOREARMS[side]] = Vec3::new(0.25 + 0.3 * swing.max(0.0), 0.0, 0.0);
    }
    // Hips turn with the leg going forward, shoulders against them.
    p.turns[PELVIS] = Vec3::new(0.0, -0.1 * amp * s, 0.0);
    p.turns[TORSO] = Vec3::new(-0.05, 0.15 * amp * s, 0.0);
    p.turns[HEAD] = Vec3::new(0.05, -0.05 * amp * s, 0.0);
    p
}

/// Running: `phase` through the stride, `r` how hard (1 at about 6 m/s).
fn run_pose(phase: f32, r: f32) -> Pose {
    use walker::*;
    let mut p = Pose::default();
    let s = (TAU * phase).sin();
    for side in 0..2 {
        let out = outwards(side);
        let u = phase + 0.5 * side as f32;
        let (su, cu) = (TAU * u).sin_cos();
        p.turns[THIGHS[side]] = Vec3::new(0.15 + 0.72 * r * su, 0.0, out * 0.02);
        // The heel kicks up behind as the leg swings through; the knee gives
        // under the weight in the middle of the stance.
        let kick = (TAU * (u + 0.06)).cos().max(0.0).powi(2);
        let stance = (-cu).max(0.0).powi(2);
        p.turns[SHINS[side]] = Vec3::new(-0.3 - 1.45 * r * kick - 0.4 * stance, 0.0, -out * 0.02);
        // Arms bent, pumping against the legs.
        let swing = 0.1 - 0.62 * r * su;
        p.turns[ARMS[side]] = Vec3::new(swing, 0.0, out * 0.16);
        p.turns[FOREARMS[side]] = Vec3::new(1.3 + 0.35 * (swing - 0.1).max(0.0), 0.0, 0.0);
    }
    p.turns[PELVIS] = Vec3::new(0.0, -0.13 * r * s, 0.0);
    p.turns[TORSO] = Vec3::new(-0.16 - 0.12 * (r - 0.8).max(0.0), 0.26 * r * s, 0.0);
    p.turns[HEAD] = Vec3::new(0.12, -0.12 * r * s, 0.0);
    p
}

/// In the air: a knee up on the way up (`rising` 1), legs and arms out on
/// the way down (0).
fn air_pose(rising: f32) -> Pose {
    use walker::*;
    let (mut up, mut down) = (Pose::default(), Pose::default());
    for side in 0..2 {
        let out = outwards(side);
        let lead = side == 0;
        up.turns[THIGHS[side]] = Vec3::new(if lead { 1.0 } else { 0.3 }, 0.0, out * 0.05);
        up.turns[SHINS[side]] = Vec3::new(if lead { -1.4 } else { -0.7 }, 0.0, 0.0);
        up.turns[ARMS[side]] = Vec3::new(if lead { -0.3 } else { 0.9 }, 0.0, out * 0.35);
        up.turns[FOREARMS[side]] = Vec3::new(0.8, 0.0, 0.0);
        down.turns[THIGHS[side]] = Vec3::new(0.35, 0.0, out * 0.12);
        down.turns[SHINS[side]] = Vec3::new(-0.55, 0.0, 0.0);
        down.turns[ARMS[side]] = Vec3::new(0.25, 0.0, out * 1.0);
        down.turns[FOREARMS[side]] = Vec3::new(0.35, 0.0, 0.0);
    }
    up.turns[TORSO] = Vec3::new(-0.12, 0.0, 0.0);
    up.turns[HEAD] = Vec3::new(0.1, 0.0, 0.0);
    down.turns[TORSO] = Vec3::new(0.04, 0.0, 0.0);
    (up.rise, down.rise) = (0.04, 0.04);
    down.mix(&up, rising)
}

/// Flying: hanging in the air, legs dangling, arms out for balance.
fn hover_pose(t: f32) -> Pose {
    use walker::*;
    let mut p = Pose::default();
    for side in 0..2 {
        let out = outwards(side);
        let wave = (1.7 * t + 1.3 * side as f32).sin();
        p.turns[THIGHS[side]] = Vec3::new(0.3 + 0.08 * wave, 0.0, out * 0.06);
        p.turns[SHINS[side]] = Vec3::new(-0.5 - 0.12 * wave, 0.0, 0.0);
        p.turns[ARMS[side]] = Vec3::new(0.15, 0.0, out * (0.6 + 0.06 * wave));
        p.turns[FOREARMS[side]] = Vec3::new(0.45, 0.0, 0.0);
    }
    p.turns[TORSO] = Vec3::new(-0.06, 0.0, 0.0);
    p.turns[HEAD] = Vec3::new(0.06, 0.0, 0.0);
    p.rise = 0.04;
    p
}

/// Swimming, `phase` through a stroke of each arm. Treading water (`going`
/// 0), upright: the legs kicking under it in turn, the arms out to the
/// sides, sculling. Going along (`going` 1), lying along its way (the body
/// laid down by whoever poses it): a crawl, each arm in turn stretched out
/// ahead past the head and pulled back down under the body to the hip,
/// the shoulders rolling with it, the legs fluttering twice to a stroke,
/// the head held up to see ahead.
fn swim_pose(phase: f32, going: f32) -> Pose {
    use walker::*;
    let (mut tread, mut crawl) = (Pose::default(), Pose::default());
    let (scull, sweep) = (TAU * phase).sin_cos();
    for side in 0..2 {
        let out = outwards(side);
        let (su, cu) = (TAU * (phase + 0.5 * side as f32)).sin_cos();
        tread.turns[THIGHS[side]] = Vec3::new(0.45 + 0.3 * su, 0.0, out * 0.22);
        tread.turns[SHINS[side]] = Vec3::new(-0.8 + 0.35 * cu, 0.0, 0.0);
        tread.turns[ARMS[side]] = Vec3::new(0.25 + 0.3 * scull, 0.0, out * (1.05 + 0.12 * sweep));
        tread.turns[FOREARMS[side]] = Vec3::new(0.55 + 0.25 * sweep, 0.0, 0.0);
        // (Forwards and up from hanging: past the head is ahead, lying
        // down. Bent at the elbow on the way out, straight pulling back.)
        let reach = 0.5 + 0.5 * su;
        crawl.turns[ARMS[side]] = Vec3::new(0.5 + 2.3 * reach, 0.0, out * 0.12);
        crawl.turns[FOREARMS[side]] = Vec3::new(0.15 + 0.9 * cu.max(0.0), 0.0, 0.0);
        // (Twice to a stroke, the one leg up as the other's down: half a
        // kick apart, which is a quarter of a stroke.)
        let (kick, bend) = (2.0 * TAU * (phase + 0.25 * side as f32)).sin_cos();
        crawl.turns[THIGHS[side]] = Vec3::new(0.05 + 0.28 * kick, 0.0, out * 0.04);
        crawl.turns[SHINS[side]] = Vec3::new(-0.25 + 0.2 * bend, 0.0, 0.0);
    }
    tread.turns[TORSO] = Vec3::new(-0.08, 0.0, 0.0);
    tread.turns[HEAD] = Vec3::new(0.1, 0.0, 0.0);
    crawl.turns[PELVIS] = Vec3::new(0.0, 0.1 * scull, 0.0);
    crawl.turns[TORSO] = Vec3::new(0.12, -0.3 * scull, 0.0);
    crawl.turns[HEAD] = Vec3::new(0.75, 0.2 * scull, 0.0);
    tread.mix(&crawl, going.clamp(0.0, 1.0))
}

/// Swimming: how far over the body lies going flat out along the level
/// (rad from upright), the most at the surface (the head kept out) and
/// under it (head first, diving), and how far it's lifted lying at the
/// surface (m).
const SWIM_LIE: (f32, f32, f32) = (1.05, 2.4, 0.1);

/// How far over a swimmer lies (rad from upright, forwards), going at
/// `vel` and facing along `forward` (level): upright treading water, going
/// straight up or down, or backwards; the faster forwards the further
/// over, along the way it goes (diving, head first), but no further than
/// `most`.
fn swim_lie(vel: Vec3, forward: Vec3, most: f32) -> f32 {
    let ahead = vel.dot(forward);
    let climb = vel.y.atan2(ahead.abs().max(1e-3));
    smoothstep(0.4, 2.2, ahead) * (FRAC_PI_2 - climb).clamp(0.3, most)
}

/// Riding the board side-on, right foot forward (+x, which goes towards the
/// nose) and facing the board's left: knees bent by `crouch` (0 to 1), hips
/// back to keep the feet in the middle of the board, arms out for balance,
/// looking `ahead` (0 to 1) towards the nose; in the air (`air`), arms up.
fn ride_pose(t: f32, crouch: f32, air: f32, ahead: f32) -> Pose {
    use walker::*;
    let mut p = Pose::default();
    let bend = 0.3 + 0.55 * crouch;
    let sway = (1.3 * t).sin();
    for side in 0..2 {
        let out = outwards(side);
        p.turns[THIGHS[side]] = Vec3::new(bend, 0.0, out * 0.5);
        // The shin straight down, the foot flat.
        let (z, y, x) = turn(bend, 0.0, out * 0.5).inverse().to_euler(EulerRot::ZYX);
        p.turns[SHINS[side]] = Vec3::new(x, y, z);
        p.turns[ARMS[side]] = Vec3::new(0.2 + 0.08 * out * sway, 0.0, out * (0.9 + 0.5 * air + 0.05 * sway));
        p.turns[FOREARMS[side]] = Vec3::new(0.4, 0.0, 0.0);
    }
    p.turns[PELVIS] = Vec3::new(0.0, -0.15 * ahead, 0.0);
    p.turns[TORSO] = Vec3::new(-0.15 - 0.35 * crouch, -0.3 * ahead, 0.03 * sway);
    p.turns[HEAD] = Vec3::new(0.1 + 0.3 * crouch, -0.8 * ahead, 0.0);
    let g = globals(&part_transforms(&p));
    p.back = -0.5 * SHINS.iter().map(|&k| g[k].transform_point(FOOT).z).sum::<f32>();
    p.rise = plant(&p);
    p
}

/// Crouched right down, a squat: the knees up in front, the heels under
/// the hips, leaning forward over them, the head up. (Mixed in by
/// [`SQUAT`] at the most, it's as tall as the body is crouched: see
/// [`crouched`].)
fn crouch_pose() -> Pose {
    use walker::*;
    let mut p = Pose::default();
    for side in 0..2 {
        let out = outwards(side);
        p.turns[THIGHS[side]] = Vec3::new(2.4, 0.0, out * 0.16);
        p.turns[SHINS[side]] = Vec3::new(-3.3, 0.0, 0.0);
        p.turns[ARMS[side]] = Vec3::new(0.6, 0.0, out * 0.25);
        p.turns[FOREARMS[side]] = Vec3::new(0.8, 0.0, 0.0);
    }
    p.turns[TORSO] = Vec3::new(-0.6, 0.0, 0.0);
    p.turns[HEAD] = Vec3::new(0.51, 0.0, 0.0);
    // (Sat back, so the head isn't far out in front of where the body is.)
    p.back = 0.2;
    p.rise = plant(&p);
    p
}

/// How much of [`crouch_pose`] a body crouched right down takes on (the
/// rest is still whatever it was up to: its steps, shuffling along).
const SQUAT: f32 = 0.85;

/// `pose` crouched down by `c` (0 to 1): the squat mixed in, standing on
/// its feet however far down it is (a mix of two poses that stand on the
/// floor doesn't by itself: it sank into it part-way down), whatever
/// height `pose` had over the floor (a running step's) going as it does.
/// Right down, the eyes are where the view is from, crouched
/// ([`crate::player::CROUCH`]), and the head under what the body fits under.
fn crouched(pose: Pose, c: f32) -> Pose {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0 {
        return pose;
    }
    let over = pose.rise - plant(&pose);
    let mut out = pose.mix(&crouch_pose(), c * SQUAT);
    out.rise = plant(&out) + over * (1.0 - c);
    out
}

/// The walker's limbs: upper arm and thigh lengths (to the next joint), and
/// where the hand's and foot's middles are on the forearm and shin.
const ARM: f32 = 0.3;
const HAND: Vec3 = Vec3::new(0.0, -0.3, 0.0);
const THIGH: f32 = 0.34;

/// Turns for a limb hanging from its joint (down along -y): the upper part
/// `upper` long, then the lower to its end at `end` (in its own frame), so
/// that the end comes to `t` (from the joint, in the parent's frame), or as
/// near as it reaches. It swings out sideways (about y) to face the target,
/// then bends in that plane, the middle joint `bend` way: 1 with the lower
/// part forward of the upper (an elbow), -1 behind it (a knee).
fn limb(t: Vec3, upper: f32, end: Vec3, bend: f32) -> (Vec3, Vec3) {
    let lower = end.length();
    let lead = (-end.z).atan2(-end.y);
    let yaw = (-t.x).atan2(-t.z).clamp(-1.2, 1.2);
    let p = Quat::from_rotation_y(-yaw) * t;
    let d = Vec2::new(p.y, p.z).length().clamp((upper - lower).abs() + 1e-3, upper + lower - 1e-3);
    let b = bend * ((d * d - upper * upper - lower * lower) / (2.0 * upper * lower)).clamp(-1.0, 1.0).acos();
    let aim = (-p.z).atan2(-p.y);
    let a = aim - (lower * b.sin()).atan2(upper + lower * b.cos());
    (Vec3::new(a, yaw, 0.0), Vec3::new(b - lead, 0.0, 0.0))
}

/// Sitting in a vehicle (or astride a motorcycle), leaning as its seat
/// has it and thrown over as its going has it, hands reaching for the
/// wheel (handlebars, controls) and feet for the pedals (footpegs), where
/// the seat says.
fn seat_pose(seat: &crate::player::Seat) -> Pose {
    use walker::*;
    let mut p = Pose::default();
    let (back, head) = sat(seat.lean, seat.sway);
    // (Turned in it, the head turned back round to look ahead.)
    (p.turns[TORSO], p.turns[HEAD]) = (back, head + Vec3::Y * seat.look);
    let torso = turn(back.x, back.y, back.z);
    for side in 0..2 {
        // From the hips to the feet; from the shoulders (on the leaning
        // torso) to the hands.
        let hip = WALKER_JOINTS[THIGHS[side]].1;
        (p.turns[THIGHS[side]], p.turns[SHINS[side]]) = limb(seat.reach[2 + side] - hip, THIGH, FOOT, -1.0);
        let shoulder = WALKER_JOINTS[ARMS[side]].1;
        (p.turns[ARMS[side]], p.turns[FOREARMS[side]]) = limb(torso.inverse() * seat.reach[side] - shoulder, ARM, HAND, 1.0);
    }
    p
}

/// How much of how far the body's thrown over in a seat its head holds
/// itself back from (keeping its eyes nearer level).
const HEAD_HOLD: f32 = 0.5;

/// Sat leaning back `lean` and thrown over as far as `sway`
/// ([`crate::player::Seat::sway`]): how the back's turned about the hips,
/// and the head on it (held up nearly level: turned forward on it most of
/// the way the seat leans it back, and against the way it's thrown, half
/// as far).
fn sat(lean: f32, sway: Vec2) -> (Vec3, Vec3) {
    let back = Vec3::new(lean + sway.x, 0.0, sway.y);
    (back, Vec3::new(-0.8 * lean - HEAD_HOLD * sway.x, 0.0, -HEAD_HOLD * sway.y))
}

/// How far the eyes of someone sat leaning back `lean` go, in the body's
/// frame (the seat's, unless it's turned in it), thrown over as far as
/// `sway` in it (the view goes with them), their head turned round `look`
/// on their neck.
pub(crate) fn thrown(lean: f32, sway: Vec2, look: f32) -> Vec3 {
    let eyes = |sway: Vec2| {
        let (back, head) = sat(lean, sway);
        turn(back.x, back.y, back.z) * (WALKER_JOINTS[walker::HEAD].1 + turn(head.x, head.y + look, head.z) * EYES_AT)
    };
    eyes(sway) - eyes(Vec2::ZERO)
}

/// Bent to get in at a doorway, under what's over it: leaning well
/// forward from the hips, the head down with it, the arms out ahead, a leg
/// (`lead`: 0 the left, 1 the right) lifted to step in.
fn stoop_pose(lead: usize) -> Pose {
    use walker::*;
    let mut p = Pose::default();
    for side in 0..2 {
        let (out, up) = (outwards(side), side == lead);
        p.turns[THIGHS[side]] = Vec3::new(if up { 0.95 } else { 0.1 }, 0.0, out * 0.06);
        p.turns[SHINS[side]] = Vec3::new(if up { -1.05 } else { -0.2 }, 0.0, 0.0);
        p.turns[ARMS[side]] = Vec3::new(0.95, 0.0, out * 0.2);
        p.turns[FOREARMS[side]] = Vec3::new(0.4, 0.0, 0.0);
    }
    p.turns[TORSO] = Vec3::new(-0.6, 0.0, 0.0);
    p.turns[HEAD] = Vec3::new(0.1, 0.0, 0.0);
    p.rise = 0.04;
    p
}

/// `pose` (the body as it'd stand) getting into `seat`, or sat in it:
/// stooped as far as it's stooped there (the leg it turns towards the
/// vehicle with stepping in), then as the seat has it as far as it's sat,
/// its back and head still bent as far as it's stooped.
fn in_seat(pose: Pose, seat: &crate::player::Seat) -> Pose {
    let lead = if seat.turned < 0.0 { 1 } else { 0 };
    let (stoop, sitting) = (seat.stoop.clamp(0.0, 1.0), seat.sitting.clamp(0.0, 1.0));
    let bent = stoop_pose(lead);
    let mut out = pose.mix(&bent, stoop).mix(&seat_pose(seat), sitting);
    // (Sat or not, it's bent over as far as it's stooped: sitting down
    // doesn't straighten it up while its head's still under the doorway.)
    for part in [walker::TORSO, walker::HEAD] {
        out.turns[part] = out.turns[part].lerp(bent.turns[part], stoop);
    }
    out
}

/// Where the model's root is for a body getting into `seat` or sat in it,
/// and how it's turned: its hips where the seat has them.
fn seat_root(seat: &crate::player::Seat) -> Transform {
    let rot = seat.rot * Quat::from_rotation_y(seat.turned);
    Transform::from_translation(seat.hips - rot * WALKER_JOINTS[walker::PELVIS].1).with_rotation(rot)
}

/// A walker's head: how far up its middle is from its neck, and how big
/// round it is (m).
pub(crate) const HEAD_AT: Vec3 = Vec3::new(0.0, 0.27, 0.0);
pub(crate) const HEAD_ROUND: f32 = 0.25;
/// Where its eyes are, from its neck (between the two).
const EYES_AT: Vec3 = Vec3::new(0.0, 0.3, -0.215);

/// Where a body getting into `seat` (or sat in it) has its head's middle
/// and its hips, in the world (standing still, but for what the seat has
/// of it): for checking the way in against what it's getting into.
#[cfg(test)]
pub(crate) fn body_in(seat: &crate::player::Seat) -> [Vec3; 2] {
    let standing = Motion { phase: 0.0, pace: 0.0, air: 0.0, rising: 0.5, flying: false, time: 0.0 };
    let g = globals(&part_transforms(&in_seat(body_pose(&standing), seat)));
    let root = seat_root(seat);
    let at = |part: usize, p: Vec3| root.transform_point(g[part].transform_point(p));
    [at(walker::HEAD, HEAD_AT), at(walker::PELVIS, Vec3::ZERO)]
}

/// Landing from a blink: knees bent, leaning into it, arms out.
fn brace_pose() -> Pose {
    use walker::*;
    let mut p = Pose::default();
    for side in 0..2 {
        let out = outwards(side);
        p.turns[THIGHS[side]] = Vec3::new(0.8, 0.0, out * 0.2);
        p.turns[SHINS[side]] = Vec3::new(-1.3, 0.0, 0.0);
        p.turns[ARMS[side]] = Vec3::new(0.35, 0.0, out * 0.75);
        p.turns[FOREARMS[side]] = Vec3::new(0.5, 0.0, 0.0);
    }
    p.turns[TORSO] = Vec3::new(-0.3, 0.0, 0.0);
    p.turns[HEAD] = Vec3::new(0.25, 0.0, 0.0);
    p.rise = plant(&p);
    p
}

/// How big the blink's glow in the left hand is, at its brightest (m).
const ORB: f32 = 0.11;

/// Dashing: on foot, a lunge with the arms swept back and a leg trailing;
/// on the board (`board` 1), a low tuck.
fn dash_pose(board: f32) -> Pose {
    use walker::*;
    let mut lunge = Pose::default();
    let mut tuck = ride_pose(0.0, 1.0, 0.0, 1.0);
    for side in 0..2 {
        let (out, lead) = (outwards(side), side == 1);
        lunge.turns[THIGHS[side]] = Vec3::new(if lead { 0.7 } else { -0.35 }, 0.0, out * 0.06);
        lunge.turns[SHINS[side]] = Vec3::new(if lead { -1.1 } else { -0.5 }, 0.0, 0.0);
        lunge.turns[ARMS[side]] = Vec3::new(-0.8, 0.0, out * 0.4);
        lunge.turns[FOREARMS[side]] = Vec3::new(0.25, 0.0, 0.0);
        tuck.turns[ARMS[side]] = Vec3::new(0.7, 0.0, out * 0.25);
        tuck.turns[FOREARMS[side]] = Vec3::new(1.1, 0.0, 0.0);
    }
    lunge.turns[TORSO] = Vec3::new(-0.35, 0.0, 0.0);
    lunge.turns[HEAD] = Vec3::new(0.3, 0.0, 0.0);
    lunge.rise = 0.04;
    lunge.mix(&tuck, board)
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How much it's running rather than walking at `pace` (m/s): these legs
/// can't walk much faster than 2 m/s.
fn running(pace: f32) -> f32 {
    smoothstep(2.0, 3.2, pace)
}

/// How much of standing, walking and running to mix at `pace` (m/s). They
/// add up to one.
fn gait_weights(pace: f32) -> [f32; 3] {
    let (moving, running) = (smoothstep(0.05, 0.8, pace), running(pace));
    [1.0 - moving, moving * (1.0 - running), moving * running]
}

/// How far a stride (a step with each foot) goes at `pace`: longer as it
/// speeds up, and longer running (with a leap between steps) than walking.
fn stride(pace: f32) -> f32 {
    let (walk, run) = (0.55 + 0.4 * pace, 1.0 + 0.27 * pace);
    walk + (run - walk) * running(pace)
}

/// How high each foot's lowest point is above the floor, standing in
/// `pose` (without leaning).
fn soles(pose: &Pose) -> [f32; 2] {
    let g = globals(&part_transforms(pose));
    walker::SHINS.map(|shin| {
        let t = g[shin];
        let middle = t.transform_point(FOOT);
        let depth = (0..3).map(|i| (FOOT_SIZE[i] * (t.rotation * Vec3::AXES[i]).y).powi(2)).sum::<f32>().sqrt();
        middle.y - depth + FLOOR
    })
}

/// How far to raise the pelvis for the lower foot to just touch the floor.
fn plant(pose: &Pose) -> f32 {
    let [left, right] = soles(&Pose { rise: 0.0, ..*pose });
    -left.min(right)
}

/// What the body is up to, for [`body_pose`].
struct Motion {
    phase: f32,
    pace: f32,
    /// How far into the air (eased), and going up (1) or down (0).
    air: f32,
    rising: f32,
    flying: bool,
    time: f32,
}

/// Standing, walking and running mixed by pace, feet on the floor (both off
/// it between running steps), and the jumping pose mixed in by `air`.
fn body_pose(m: &Motion) -> Pose {
    if m.flying {
        return hover_pose(m.time);
    }
    let [idle, walk, run] = gait_weights(m.pace);
    let mut pose = Pose::default();
    pose.add(&idle_pose(m.time), idle);
    pose.add(&walk_pose(m.phase, (0.3 + 0.45 * m.pace).min(1.1)), walk);
    pose.add(&run_pose(m.phase, (m.pace / 6.0).clamp(0.55, 1.3)), run);
    pose.rise = plant(&pose) + run * 0.1 * (0.5 - 0.5 * (2.0 * TAU * m.phase).cos());
    pose.mix(&air_pose(m.rising), m.air)
}

/// Each part's transform from its parent, for `pose`.
fn part_transforms(pose: &Pose) -> [Transform; walker::COUNT] {
    std::array::from_fn(|k| {
        let a = pose.turns[k];
        let mut t = Transform::from_translation(WALKER_JOINTS[k].1).with_rotation(turn(a.x, a.y, a.z));
        if k == walker::PELVIS {
            t.translation += Vec3::new(0.0, pose.rise, pose.back);
        }
        t
    })
}

/// Where each of a walker's parts is relative to the model's root.
fn globals(local: &[Transform]) -> Vec<Transform> {
    globals_by(&WALKER_JOINTS, local)
}

/// Where each part of a model is relative to its root, each hanging from
/// the one `joints` says.
fn globals_by(joints: &Joints, local: &[Transform]) -> Vec<Transform> {
    let mut out: Vec<Transform> = Vec::with_capacity(local.len());
    for (k, (parent, _)) in joints.iter().enumerate().take(local.len()) {
        out.push(parent.map_or(local[k], |p| out[p].mul_transform(local[k])));
    }
    out
}

/// Raise the right arm by `w` to point the gun along `aim` (a direction in
/// the model's frame), turning the body and head towards it. The elbow goes
/// out to the side, so that from behind the gun shows beside the head; the
/// forearm points the gun, the right way up.
fn aim_arm(local: &mut [Transform; walker::COUNT], aim: Vec3, w: f32) {
    aim_limb(local, 1, aim, None, w);
}

/// Point the `side` arm (0 left, 1 right) along `aim` (in the model's
/// frame) by `w`, turning the body and head towards it: the upper arm out
/// to its side, the forearm along the aim with its -z towards `top` (the
/// top of a gun, a sword's blade; none: up).
fn aim_limb(local: &mut [Transform; walker::COUNT], side: usize, aim: Vec3, top: Option<Vec3>, w: f32) {
    use walker::*;
    let out = if side == 1 { 1.0 } else { -1.0 };
    let yaw = (-aim.x).atan2(-aim.z).clamp(-1.6, 1.6);
    local[TORSO].rotation = Quat::from_rotation_y(0.5 * yaw * w) * local[TORSO].rotation;
    local[HEAD].rotation = Quat::from_rotation_y(0.3 * yaw * w) * local[HEAD].rotation;
    let torso = globals(local)[TORSO].rotation;
    let upper = (torso.inverse() * aim + Vec3::X * (1.2 * out)).normalize_or(Vec3::X * out);
    local[ARMS[side]].rotation = local[ARMS[side]].rotation.slerp(Quat::from_rotation_arc(Vec3::NEG_Y, upper), w);
    let arm = globals(local)[ARMS[side]].rotation;
    let along = -aim.normalize_or(Vec3::NEG_Z);
    let up = (Vec3::Y - along * along.y).normalize_or(Vec3::NEG_Z);
    let top = top.and_then(|t| (t - along * along.dot(t)).try_normalize()).unwrap_or(up);
    let want = arm.inverse() * Quat::from_mat3(&Mat3::from_cols(along.cross(-top), along, -top));
    local[FOREARMS[side]].rotation = local[FOREARMS[side]].rotation.slerp(want, w);
}

/// Bend the `side` arm by `w` so its hand is at `at` (in the model's
/// frame), or as near as it reaches: the elbow out towards `pole`.
fn reach_arm(local: &mut [Transform; walker::COUNT], side: usize, at: Vec3, pole: Vec3, w: f32) {
    use walker::*;
    let g = globals(local);
    let shoulder = g[ARMS[side]].translation;
    let (upper_len, fore_len) = (WALKER_JOINTS[FOREARMS[side]].1.length(), HAND.length());
    let to = at - shoulder;
    let far = to.length().clamp(0.05, upper_len + fore_len - 1e-3);
    let dir = to.normalize_or(Vec3::NEG_Y);
    let pole = pole.normalize_or(Vec3::NEG_Y);
    let bend = (pole - dir * dir.dot(pole)).normalize_or(Vec3::NEG_Y);
    let cos = ((upper_len * upper_len + far * far - fore_len * fore_len) / (2.0 * upper_len * far)).clamp(-1.0, 1.0);
    let upper = dir * cos + bend * (1.0 - cos * cos).max(0.0).sqrt();
    let elbow = shoulder + upper * upper_len;
    let fore = (shoulder + dir * far - elbow).normalize_or(dir);
    let want = g[TORSO].rotation.inverse() * Quat::from_rotation_arc(Vec3::NEG_Y, upper);
    local[ARMS[side]].rotation = local[ARMS[side]].rotation.slerp(want, w);
    let arm = globals(local)[ARMS[side]].rotation;
    let want = arm.inverse() * Quat::from_rotation_arc(Vec3::NEG_Y, fore);
    local[FOREARMS[side]].rotation = local[FOREARMS[side]].rotation.slerp(want, w);
}

/// A bow held up along `aim` (in the model's frame) in the left hand, by
/// `w`, the right hand on the string drawn back `draw` of the way (or
/// still that far back, having let go of it).
/// It stands part side on to the shot, the shoulder of the bow's arm
/// leading, the head turned to look along the arrow.
fn draw_bow(local: &mut [Transform; walker::COUNT], aim: Vec3, draw: f32, w: f32) {
    use walker::*;
    let before = local[ARMS[0]].rotation;
    local[TORSO].rotation = Quat::from_rotation_y(-BOW_STANCE * w) * local[TORSO].rotation;
    local[HEAD].rotation = Quat::from_rotation_y(BOW_STANCE * w) * local[HEAD].rotation;
    aim_limb(local, 0, aim, None, w);
    let g = globals(local);
    let (torso, fore) = (g[TORSO].rotation, g[FOREARMS[0]].rotation);
    // (The bow's arm in across the chest, its forearm along the shot: the
    // arrow's line over the other shoulder, where the hand that draws it
    // comes straight back to, its elbow out on its own side all the way.)
    let back = -aim.normalize_or(Vec3::NEG_Z);
    let out = Vec3::Y.cross(back).normalize_or(Vec3::X);
    let upper = (-back + out * BOW_ACROSS - Vec3::Y * 0.25).normalize_or(Vec3::NEG_Z);
    local[ARMS[0]].rotation = before.slerp(torso.inverse() * Quat::from_rotation_arc(Vec3::NEG_Y, upper), w);
    local[FOREARMS[0]].rotation = globals(local)[ARMS[0]].rotation.inverse() * fore;
    let bow = globals(local)[FOREARMS[0]].mul_transform(weapon_grip(Weapon::Bow, w));
    let nock = bow.transform_point(bow_nock(draw * BODY_DRAW));
    // (That elbow as an elbow bends: out to its side and down, all the
    // way back.)
    reach_arm(local, 1, nock, out * 0.6 - Vec3::Y * 0.3, w);
}

/// How far an archer's shoulders are turned from square to the shot (rad);
/// how far in across the chest the upper arm of the bow's arm goes (for
/// each metre along the shot); and how much of the bow's full draw a
/// body's arms draw it (to just ahead of the shoulder: with the hand any
/// nearer it, there's no telling which way the elbow would go).
const BOW_STANCE: f32 = 0.5;
const BOW_ACROSS: f32 = 0.55;
const BODY_DRAW: f32 = 0.78;

/// How far from the line of the forearm (on past the hand) the wrist lets
/// a blade in the fist point, at most (rad).
const WRIST_BEND: f32 = 2.0;

/// The body's own sword (or hammer) held by `w` with its hand at `hand`
/// from the middle of the shoulders and its blade along `blade` (both in
/// the model's frame): the shoulders turned towards the hand, the arm
/// bent to reach it as an arm bends (the elbow out to the side, down and
/// back), and the wrist turning the blade the rest of the way, as far as
/// a wrist goes. How `weapon` sits in the fist for that, in the forearm's
/// frame.
fn swing_arm(local: &mut [Transform; walker::COUNT], weapon: Weapon, blade: Vec3, hand: Vec3, w: f32) -> Transform {
    use walker::*;
    let yaw = (-hand.x).atan2(-hand.z).clamp(-1.3, 1.3);
    local[TORSO].rotation = Quat::from_rotation_y(0.45 * yaw * w) * local[TORSO].rotation;
    local[HEAD].rotation = Quat::from_rotation_y(-0.3 * yaw * w) * local[HEAD].rotation;
    let g = globals(local);
    let middle = (g[ARMS[0]].translation + g[ARMS[1]].translation) * 0.5;
    reach_arm(local, 1, middle + hand, Vec3::new(0.8, -1.0, 0.7), w);
    let fore = globals(local)[FOREARMS[1]].rotation;
    let (along, blade) = (fore * Vec3::NEG_Y, blade.normalize_or(Vec3::NEG_Z));
    let bend = along.angle_between(blade);
    let blade = if bend > WRIST_BEND { blade.slerp(along, 1.0 - WRIST_BEND / bend) } else { blade };
    // (Its flat as near level as its blade lets it: the edge leads a cut
    // across, the hammer's faces to the sides.)
    let level = Vec3::new(-0.3, 1.0, -0.9);
    let up = (level - blade * blade.dot(level)).normalize_or(Vec3::Y);
    let turned = fore.inverse() * Quat::from_mat3(&Mat3::from_cols(up.cross(-blade), up, -blade));
    let rest = weapon_grip(weapon, 0.0);
    let rotation = rest.rotation.slerp(turned, w);
    Transform { translation: HAND - rotation * (SWUNG_GRIP * HAND_GUN), rotation, scale: rest.scale }
}

/// Where the muzzle of the `weapon` the body holds up at `target` is (third
/// person): posed standing, which is near enough while it moves too
/// (crouched, as much lower as its eyes are). For the line along a shot.
pub fn avatar_muzzle(player: &Player, target: Vec3, weapon: Weapon) -> Vec3 {
    // (Standing along its own up.)
    let up = player.up();
    let feet = player.pos - up * if player.mode == MoveMode::Walk { FLOOR - player.crouch } else { EYE + FLOOR };
    let forearm = walker_forearm_turned(feet + up * (FLOOR - 2.0 * player.crouch), player.frame.turned(player.heading), target, 1.0);
    forearm.mul_transform(hand_grip(weapon, 1.0, true)).transform_point(muzzle_of(weapon))
}

fn spawn_avatar(mut commands: Commands, assets: Res<ModelAssets>) {
    let root = commands.spawn((Transform::default(), Visibility::Hidden)).id();
    let mut parts: Vec<Entity> = Vec::with_capacity(walker::COUNT);
    for (k, (parent, at)) in WALKER_JOINTS.iter().enumerate() {
        let material = if k == walker::EYES { &assets.glow } else { &assets.skin };
        let parent = parent.map_or(root, |p| parts[p]);
        let mesh = Mesh3d(assets.player[k].clone());
        parts.push(commands.spawn((mesh, MeshMaterial3d(material.clone()), Transform::from_translation(*at), ChildOf(parent))).id());
    }
    let forearm = parts[walker::FOREARMS[1]];
    let (mut bow, mut loaded) = (None, None);
    let arms = ARMS
        .iter()
        .map(|&weapon| {
            let (root, strings) = weapon_model(&mut commands, &assets, weapon, parts[walker::FOREARMS[holding_hand(weapon)]]);
            commands.entity(root).insert((weapon_grip(weapon, 0.0), Visibility::Hidden));
            match weapon {
                Weapon::Bow => bow = strings,
                Weapon::Chain => loaded = strings.map(|s| s[1]),
                _ => {}
            }
            root
        })
        .collect();
    // Always there, just tiny between shots: see `animate_gun`.
    let tiny = Transform::from_translation(HAND_GRIP).with_scale(Vec3::splat(1e-4));
    let flash = commands.spawn((Mesh3d(assets.burst.clone()), MeshMaterial3d(assets.flash.clone()), tiny, ChildOf(forearm))).id();
    let lamp = PointLight { color: srgb(255, 214, 140), intensity: 0.0, range: 10.0, shadow_maps_enabled: false, ..default() };
    let light = commands.spawn((lamp, Transform::from_translation(HAND_GRIP), ChildOf(forearm))).id();
    let look = &assets.javelin;
    let held = Transform::from_translation(HAND_GRIP).with_scale(Vec3::splat(1e-4));
    let spear = (Mesh3d(look.mesh.clone()), MeshMaterial3d(look.material.clone()), held);
    let spear = commands.spawn((spear, ChildOf(parts[walker::FOREARMS[1]]))).id();
    // The board, tiny while it isn't out (likewise), lighting the ground
    // under it.
    let board = commands.spawn((Transform::from_scale(Vec3::splat(1e-4)), Visibility::Inherited)).id();
    for (mesh, material) in [(&assets.board[0], &assets.metal), (&assets.board[1], &assets.glow)] {
        commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), ChildOf(board)));
    }
    let board_light = commands
        .spawn((
            PointLight { color: srgb(255, 214, 96), intensity: 0.0, range: 4.0, shadow_maps_enabled: false, ..default() },
            Transform::from_xyz(0.0, -0.2, 0.0),
            ChildOf(board),
        ))
        .id();
    let tiny = Transform::from_scale(Vec3::splat(1e-4));
    let glider = commands.spawn((Mesh3d(assets.glider.clone()), MeshMaterial3d(assets.metal.clone()), tiny, Visibility::Inherited)).id();
    // The blink's glow, in the left hand (tiny while it isn't there).
    let held = Transform::from_translation(HAND).with_scale(Vec3::splat(1e-4));
    let orb = commands.spawn((Mesh3d(assets.orb.clone()), MeshMaterial3d(assets.cold.clone()), held, ChildOf(parts[walker::FOREARMS[0]]))).id();
    commands.entity(root).insert(Avatar {
        parts,
        arms,
        bow,
        loaded,
        flash,
        light,
        spear,
        board,
        board_light,
        glider,
        prone: 0.0,
        phase: 0.0,
        pace: 0.0,
        air: 0.0,
        lean: Vec2::ZERO,
        aim: 0.0,
        surf: 0.0,
        crouch: 0.0,
        dash: 0.0,
        sling: 0.0,
        time: 0.0,
        last_vel: Vec3::ZERO,
        posed: false,
        falling: 0.0,
        since_shot: 10.0,
        roll: 0.0,
        left: 0.0,
        left_aim: Vec3::NEG_Z,
        orb,
        glow: 0.0,
        reload: 0.0,
        landing: 0.0,
        give: 0.0,
        hips: None,
        swim: 0.0,
        stroke: 0.0,
        lie: 0.0,
        drawn: Vec3::ZERO,
    });
}

/// The least gravity (m/s²) the body's lean and crouch are reckoned against: the Physics page's goes down to
/// none, and standing still with none they'd be nought over nought, which isn't a number.
const WEIGHTLESS: f32 = 1e-3;

/// `accel` (m/s²) as so many times gravity `g`, which may be none.
fn in_gees(accel: f32, g: f32) -> f32 {
    accel / g.max(WEIGHTLESS)
}

/// The player's body, seen in third person (unless the camera is pressed
/// up against it), and the surfboard under it, seen from either.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_avatar(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    mut settings: ResMut<PlayerSettings>,
    mut player: ResMut<Player>,
    combat: Res<Combat>,
    quiver: Res<Quiver>,
    (energy, grip, swing, bow, chain, mut edge): (Res<PlayerEnergy>, Res<Grip>, Res<Swing>, Res<Bow>, Res<crate::chain::Chain>, ResMut<sword::Edge>),
    (tools, mut left_hand, arsenal, mut onlookers): (Res<crate::tools::Tools>, ResMut<AvatarHand>, Res<crate::combat::Arsenal>, ResMut<Onlookers>),
    mut world: ResMut<CollisionWorld>,
    mut avatars: Query<(Entity, &mut Avatar, &mut Transform, &mut Visibility)>,
    mut parts: Query<&mut Transform, Without<Avatar>>,
    mut shown: Query<&mut Visibility, Without<Avatar>>,
    mut lights: Query<&mut PointLight>,
    looks: Query<(&GlobalTransform, &Mesh3d, &MeshMaterial3d<StandardMaterial>, Option<&Aabb>), Without<Avatar>>,
    (mut props, mut ragdolls, mut gibs, assets): (ResMut<crate::props::Props>, ResMut<crate::ragdoll::Ragdolls>, ResMut<Gibs>, Option<Res<ModelAssets>>),
) {
    let Ok((body, mut avatar, mut root, mut visibility)) = avatars.single_mut() else { return };
    // Frozen with the game while paused.
    let dt = if game.playing() { time.delta_secs() } else { 0.0 };
    // Knocked hard (on foot, as the settings let it), or dead: the body
    // goes limp, a ragdoll, as it was posed last; while it lies, and as it
    // gets up again, the ragdoll's drawn instead, and the weapon's away.
    let p = &mut *player;
    let may = game.models && p.seat.is_none() && p.free.is_none() && !p.puppet && p.mode != MoveMode::Noclip;
    p.knocked &= may && settings.ragdolls && !p.dead;
    // How the last blow landed, if lately: a ragdoll laid down starts going
    // as the body was before it, and takes it where it landed (as a
    // creature's does).
    let landed = p.blow.filter(|l| l.age < LANDED);
    if let Some(l) = &mut p.blow {
        l.age += dt;
    }
    if (p.knocked || (p.dead && may)) && !p.limp && avatar.posed {
        use crate::ragdoll::{Build, Hang, Lay, Limb, Owner};
        let limbs: Option<Vec<Limb>> = avatar
            .parts
            .iter()
            .enumerate()
            .map(|(k, &part)| {
                let (global, mesh, material, bounds) = looks.get(part).ok()?;
                let (centre, half) = bounds.map_or((Vec3::ZERO, Vec3::splat(0.05)), |a| (Vec3::from(a.center), Vec3::from(a.half_extents)));
                let hang = if k == walker::EYES { Hang::Ball(0.0) } else { hang_of(Species::Walker, k) };
                let parent = WALKER_JOINTS[k].0;
                let look = (mesh.clone(), material.clone());
                let apart = assets.as_ref().and_then(|a| a.halves.get(&mesh.id())).map(|each| each.iter().map(|e| (e.0.clone(), e.1)).collect()).unwrap_or_default();
                Some(Limb { look, global: *global, centre, half, parent, fixed: k == walker::EYES, hang, at: global.translation(), part: Some(part), dead: None, apart })
            })
            .collect();
        // (Where the body is now, not where it was drawn last frame.)
        let limbs = limbs.map(|mut limbs| {
            crate::ragdoll::moved(&mut limbs, p.pos - avatar.drawn);
            limbs
        });
        // (Laid down by a hard landing: going into the ground as fast as
        // it landed, so it slams down and crumples.)
        let before = p.vel - landed.map_or(Vec3::ZERO, |l| l.added);
        let vel = before - p.up() * p.landed.min(crate::ragdoll::SLAM);
        let (push, thrown) = (landed.map(|l| l.push), landed.map_or(Vec3::ZERO, |l| l.added));
        let lay = limbs.map(|limbs| Lay { limbs, mass: 80.0, vel, push, thrown, build: Build::Jointed, owner: Some(Owner::Player), rig: Some(body), chain: false, full: settings.health });
        p.limp = lay.is_some_and(|lay| crate::ragdoll::lay(&mut commands, &mut props.physics, &mut ragdolls, &mut gibs, lay));
        p.knocked = false;
        // (Whatever it was riding, or flying under, is let go of; the blow's
        // taken.)
        if p.limp {
            p.collapse();
            p.blow = None;
        }
    }
    // Lying limp (or dead): a blow landing on the body pushes the ragdoll,
    // once.
    if p.limp
        && let Some(l) = p.blow.filter(|l| l.age <= dt)
    {
        ragdolls.shove(crate::ragdoll::Owner::Player, l.push, &mut props.physics);
        p.blow = None;
    }
    // (The settings touched only for a change: whatever goes by their
    // being changed would otherwise run every frame.)
    if let Some(weapon) = stow(p, settings.weapon) {
        settings.weapon = weapon;
    }
    let player = &*player;
    // (With sprites for the creatures, the player's one too: see
    // `crate::player_sprite`. But for sitting in a vehicle. Lying limp,
    // or getting up, it's posed but the ragdoll's seen instead.)
    // (Posed and shown for onlookers too, the main camera seeing it or
    // not.)
    let drawn = game.models || player.seat.is_some();
    let seen = (player.body_seen() || onlookers.any || onlookers.warps) && drawn;
    if onlookers.main_sees != (player.body_seen() && drawn) {
        onlookers.main_sees = player.body_seen() && drawn;
    }
    avatar.posed = seen;
    let hidden = player.knocked || player.limp || player.dead || player.rising > 0.0;
    visibility.set_if_neq(if seen && !hidden { Visibility::Inherited } else { Visibility::Hidden });
    left_hand.0 = None;
    let tool = tools.shown();
    let t = combat.since_shot;
    let weapon = settings.weapon;
    let firing = seen && arm(weapon).is_some() && flashes(weapon) && t < 0.06;
    if let Ok(mut light) = lights.get_mut(avatar.light) {
        light.color = if cold(weapon) { srgb(150, 225, 255) } else { srgb(255, 214, 140) };
        light.intensity = if firing { 40_000.0 * (1.0 - t / 0.06) } else { 0.0 };
    }
    let ease = |rate: f32| 1.0 - (-rate * dt).exp();
    let a = &mut *avatar;
    a.time += dt;
    // (How it goes, in its own frame: across its ground, and up.)
    let (f, up) = (player.frame, player.up());
    let own = |v: Vec3| if f.level() { v } else { f.local(v) };
    let vel = own(player.vel);
    let flying = player.mode != MoveMode::Walk;
    let riding = player.riding && !flying;
    let dashing = player.dash > 0.0;
    let slinging = player.sling.is_some();
    a.surf += ((riding as u8 as f32) - a.surf) * ease(10.0);
    a.dash += ((dashing as u8 as f32) - a.dash) * ease(if dashing { 25.0 } else { 6.0 });
    a.sling += ((slinging as u8 as f32) - a.sling) * ease(if slinging { 25.0 } else { 6.0 });
    let speed = Vec2::new(vel.x, vel.z).length();
    let last_vel = own(a.last_vel);
    let (accel, speeding) = match dt > 0.0 {
        true => ((vel - last_vel) / dt, (speed - Vec2::new(last_vel.x, last_vel.z).length()) / dt),
        false => (Vec3::ZERO, 0.0),
    };
    a.last_vel = player.vel;
    // Turning on the spot shuffles the feet. (In a seat, it's the vehicle
    // that's going: the legs are at rest, but for walking to its door, or
    // away from it, still standing: as fast as the hips go by it.)
    let seated = player.seat.is_some();
    let walked = match (player.seat, a.hips.filter(|_| dt > 0.0)) {
        (Some(seat), Some(last)) => {
            let by = own((seat.hips - last) / dt - player.vel);
            Vec2::new(by.x, by.z).length().min(4.0) * (1.0 - seat.sitting) * (1.0 - seat.stoop)
        }
        _ => 0.0,
    };
    a.hips = player.seat.map(|seat| seat.hips);
    let pace = if flying || riding { 0.0 } else if seated { walked } else { speed.max(player.turn.abs() * 0.35) };
    a.pace += (pace - a.pace) * ease(10.0);
    a.phase = (a.phase + a.pace / stride(a.pace) * dt).fract();
    // (A landing's felt in the knees for a moment: seen or not, it wears
    // off. They give over a few frames, not all at once.)
    a.landing = (a.landing * (-LANDING.1 * dt).exp()).max((player.landed / LANDING.0).min(1.0));
    a.give += (a.landing - a.give) * ease(25.0);
    // In the water (on foot: not in a seat sunk in it): swimming.
    let swimming = player.swimming && !seated && !flying;
    a.swim += ((swimming as u8 as f32) - a.swim) * ease(6.0);
    a.stroke = (a.stroke + (0.55 + 0.3 * player.vel.length()) * dt).fract();
    // Jumping shows at once; walking off a ledge after a moment, so as not
    // to on every bump. The board's hover holds it up like the ground, and
    // the water does.
    let held = player.grounded || player.hover.is_some() || seated || swimming;
    a.falling = if held || flying { 0.0 } else { a.falling + dt };
    let airborne = a.falling > 0.12 || (a.falling > 0.0 && vel.y > 1.0);
    a.air += ((airborne as u8 as f32) - a.air) * ease(12.0);
    let rising = (0.5 + vel.y / 8.0).clamp(0.0, 1.0);
    // Lean into turns and into speeding up and braking: on foot as hard as
    // the grip pulls sideways, on the board as it's pushed about; flying,
    // into where it's going; dashing on foot or riding a javelin, into it.
    let forward = Vec3::new(-player.heading.sin(), 0.0, -player.heading.cos());
    let left = Vec3::new(forward.z, 0.0, -forward.x);
    let ahead = if flying { -0.03 * speed } else { -0.012 * speeding }.clamp(-0.4, 0.2);
    let side = in_gees(0.8 * speed * player.turn, gee()).clamp(-0.35, 0.35);
    let on_foot = Vec2::new(ahead - 0.3 * a.dash.max(a.sling), side) * (1.0 - 0.7 * a.air) * (1.0 - a.swim);
    // Swimming: lying along the way it goes, the faster the further over.
    let surface = player.pos.y > world.water - 0.7;
    let lie = if swimming { swim_lie(vel, forward, if surface { SWIM_LIE.0 } else { SWIM_LIE.1 }) } else { 0.0 };
    a.lie += (lie - a.lie) * ease(5.0);
    // On the grappling hook's rope, pulled tight: leaning with the pull.
    let hooked = tool.hook.filter(|(_, bit)| *bit && player.rope.is_some_and(|r| r.taut)).map(|(at, _)| at);
    let pull = hooked.map_or(Vec2::ZERO, |at| {
        let d = own(at - player.pos);
        let d = Vec3::new(d.x, 0.0, d.z).normalize_or_zero();
        Vec2::new(-0.35 * d.dot(forward), 0.35 * d.dot(left))
    });
    let on_foot = on_foot + pull;
    let on_board = Vec2::new(
        (-0.015 * accel.dot(forward)).clamp(-0.3, 0.2),
        in_gees(0.8 * accel.dot(left), gee()).clamp(-0.45, 0.45),
    );
    let lean = on_foot.lerp(on_board, a.surf);
    a.lean += (lean - a.lean) * ease(8.0);

    // Lean about the feet; flying, hang where the eye is, as when walking.
    // (Standing along its own up, its heading about that.)
    let tilt = f.turned(player.heading) * turn(a.lean.x, 0.0, a.lean.y);
    let feet = player.pos - up * if flying { EYE + FLOOR - 0.05 * (2.1 * a.time).sin() } else { FLOOR - player.crouch };
    // The board under the feet, tilting with the body; tiny while it's away.
    let out = smoothstep(0.0, 1.0, a.surf);
    if let Ok(mut board) = parts.get_mut(a.board) {
        *board = Transform { translation: feet, rotation: tilt, scale: Vec3::splat(out.max(1e-4)) };
    }
    if let Ok(mut light) = lights.get_mut(a.board_light) {
        light.intensity = BOARD_GLOW * out;
    }
    // The hang glider over the head: flying, as its bank, the way it goes
    // and its angle of attack have it; on the ground, held up level.
    let gliding = player.gliding();
    a.prone += ((gliding as u8 as f32) - a.prone) * ease(4.0);
    let wing = match player.glider {
        Some(g) => {
            let speed = vel.length();
            let path = if gliding && speed > 0.5 { (vel.y / speed).clamp(-1.0, 1.0).asin() } else { 0.0 };
            let pitch = if gliding { path + g.attack } else { 0.12 };
            let rot = f.turned(g.heading) * Quat::from_rotation_x(pitch) * Quat::from_rotation_z(if gliding { g.bank } else { 0.0 });
            let hang = if gliding { rot * Vec3::Y * HANG } else { up * (HANG - 0.2) };
            Transform { translation: player.pos + hang, rotation: rot, scale: Vec3::ONE }
        }
        None => Transform::from_scale(Vec3::splat(1e-4)),
    };
    if let Ok(mut tf) = parts.get_mut(a.glider) {
        *tf = wing;
    }
    if !seen {
        return;
    }
    a.drawn = player.pos;
    // On the board, side-on to it.
    let rot = tilt * Quat::from_rotation_y(FRAC_PI_2 * a.surf);
    *root = Transform::from_translation(feet + rot * Vec3::Y * FLOOR).with_rotation(rot);
    let motion = Motion { phase: a.phase, pace: a.pace, air: a.air, rising, flying, time: a.time };
    let mut pose = body_pose(&motion);
    // Swimming: treading water upright, bobbing; going along, laid over
    // about its middle along its way (lifted a little at the surface, to
    // keep the head out), in a crawl.
    if a.swim > 1e-3 {
        let along = (a.lie / SWIM_LIE.0).min(1.0);
        let lying = f.turned(player.heading) * Quat::from_rotation_x(-a.lie);
        let lift = if surface { SWIM_LIE.2 * along } else { 0.0 } + 0.025 * (TAU * a.stroke).sin() * (1.0 - along);
        root.rotation = root.rotation.slerp(lying, a.swim);
        root.translation = root.translation.lerp(player.pos + up * lift, a.swim);
        pose = pose.mix(&swim_pose(a.stroke, along), a.swim);
    }
    // Crouching on the board as the hover pushes up, and in the air.
    let crouch = (0.35 + 0.35 * in_gees(accel.y, gee()) + 0.5 * a.air).clamp(0.0, 1.0);
    a.crouch += (crouch - a.crouch) * ease(10.0);
    if a.surf > 1e-3 {
        pose = pose.mix(&ride_pose(a.time, a.crouch, a.air, 1.0 - a.aim), a.surf);
    }
    // Crouching: right down in a squat, as far as the body is; and for a
    // moment as it lands, the knees giving under it, the harder the more.
    let down = (player.crouch / crate::player::CROUCH).max(LANDING.2 * a.give * (1.0 - a.surf));
    if down > 1e-3 {
        pose = crouched(pose, down);
    }
    if a.dash > 1e-3 {
        pose = pose.mix(&dash_pose(a.surf), a.dash);
    }
    // Riding a javelin: lunging after it.
    if a.sling > 1e-3 {
        pose = pose.mix(&dash_pose(0.0), a.sling);
    }
    // In a vehicle: sat in it (or astride it), going where it goes.
    // Under the glider: lying along it, hanging from it.
    if a.prone > 1e-3
        && let Some(g) = player.glider
    {
        let lying = f.turned(g.heading) * Quat::from_rotation_z(g.bank) * Quat::from_rotation_x(-1.3);
        root.rotation = root.rotation.slerp(lying, a.prone);
        root.translation = root.translation.lerp(player.pos, a.prone);
        pose = pose.mix(&body_pose(&Motion { flying: true, ..motion }), a.prone);
    }
    // Just blinked: braced as it lands, easing out.
    if tool.arrived > 1e-3 && player.seat.is_none() {
        pose = pose.mix(&brace_pose(), ease_in_out(tool.arrived));
    }
    // (Getting in or out: between standing and sitting, still turned
    // part of the way it stood beside it.)
    let rot = match player.seat {
        Some(seat) => {
            *root = seat_root(&seat);
            pose = in_seat(pose, &seat);
            root.rotation
        }
        None => root.rotation,
    };
    let mut local = part_transforms(&pose);

    // Raise the weapon: the gun at whatever the crosshair is on; the javelin
    // to throw it there, following through after; or out ahead along the
    // arc while riding one. Aimed (middle click), any that's aimed.
    let along = player.sling.as_ref().map(|s| s.flight.direction(s.s));
    let thrown = quiver.since_throw;
    let aiming = player.aiming
        || match settings.weapon {
            Weapon::Javelin => along.is_some() || thrown < 0.4,
            // Each ball sent off with a push of the hand.
            Weapon::Energy => energy.since_throw < 0.35,
            Weapon::Empty => false,
            // Holding something up with the gravity gun; else for a moment
            // after each shot.
            Weapon::Gravity if grip.holding() => true,
            Weapon::Sword | Weapon::Hammer => swing.out(),
            Weapon::Bow => bow.draw > 0.0 || bow.since_loose < 0.4,
            // Held up at the crosshair while the ball's out on its chain.
            Weapon::Chain => t < 0.5 || chain.out(),
            _ => t < 0.5,
        };
    let rate = if aiming { 25.0 } else { 5.0 };
    a.aim += ((aiming as u8 as f32) - a.aim) * ease(rate);
    let mut swung_grip = None;
    if a.aim > 0.01 {
        let shoulder = root.transform_point(globals(&local)[walker::ARMS[1]].translation);
        let swung = sword::held(&swing);
        let (aim, swing) = match along {
            Some(along) => (along, 0.0),
            // The sword: the arm along the blade, across the swing.
            None if weapon.swung() => (player.look_rotation() * swung.blade, 0.0),
            None => {
                let (from, dir) = player.sight();
                let target = from + dir * world.ray(from, from + dir * 80.0).map_or(80.0, |h| 80.0 * h.t);
                let swing = match settings.weapon {
                    Weapon::Energy => 0.0,
                    // From over the shoulder down through the throw (aiming,
                    // back up over it for the next).
                    Weapon::Javelin if player.aiming => 0.5 - 0.9 * smoothstep(0.0, 0.3, thrown) * (1.0 - smoothstep(0.4, 0.7, thrown)),
                    Weapon::Javelin => 0.5 - 0.9 * smoothstep(0.0, 0.3, thrown),
                    Weapon::Bow => 0.0,
                    // Each shot kicks the gun up.
                    _ => 0.35 * kick(t),
                };
                ((target - shoulder).normalize_or(dir), swing)
            }
        };
        let aim = rot.inverse() * aim;
        let aim = Quat::from_axis_angle(aim.cross(Vec3::Y).normalize_or(Vec3::X), swing) * aim;
        match weapon {
            // The sword across the fist, the hand where the swing has it, the
            // blade too, as near as the wrist turns.
            _ if weapon.swung() && along.is_none() => {
                let hand = rot.inverse() * (player.look_rotation() * swung.hand);
                swung_grip = Some(swing_arm(&mut local, weapon, aim, hand, a.aim));
            }
            Weapon::Bow if along.is_none() => draw_bow(&mut local, aim, bow.hand(), a.aim),
            _ => aim_arm(&mut local, aim, a.aim),
        }
    }
    // The left arm and the tools: thrown out after the hook as it flies,
    // then along the rope to it; raised with the blink's glow in its hand
    // while one's aimed. (Not with the bow in it.)
    let (eye_at, look) = player.sight();
    let reach = match (tool.hook, tool.aiming) {
        (Some((at, _)), _) => Some(at),
        (None, Some(_)) => Some(eye_at + (look * 0.6 + up * 0.7).normalize() * 2.0),
        _ => None,
    };
    let working = reach.is_some() && player.seat.is_none() && weapon != Weapon::Bow;
    a.left += ((working as u8 as f32) - a.left) * ease(if working { 22.0 } else { 6.0 });
    if let Some(at) = reach.filter(|_| working) {
        let shoulder = root.transform_point(globals(&local)[walker::ARMS[0]].translation);
        a.left_aim = (at - shoulder).normalize_or(look);
    }
    if a.left > 0.01 {
        aim_limb(&mut local, 0, rot.inverse() * a.left_aim, None, a.left);
    }
    // Reloading: the left hand to the weapon in the other and back, the
    // weapon tipped over to it.
    let reach = stage_of(weapon, arsenal.reloading, None).map_or(0.0, reaching);
    a.reload += (reach - a.reload) * ease(12.0);
    if a.reload > 0.01 {
        let near = globals(&local);
        let to = near[walker::FOREARMS[1]].transform_point(HAND) - near[walker::ARMS[0]].translation;
        aim_limb(&mut local, 0, to.normalize_or(Vec3::NEG_Z), None, a.reload);
    }
    if let Some(k) = arm(weapon).filter(|_| weapon != Weapon::Bow)
        && let Some(&held) = a.arms.get(k)
        && let Ok(mut tf) = parts.get_mut(held)
    {
        let rest = swung_grip.unwrap_or(weapon_grip(weapon, 0.0));
        *tf = rest.with_rotation(rest.rotation * Quat::from_rotation_z(0.7 * a.reload) * Quat::from_rotation_x(0.35 * a.reload));
    }
    let glowing = tool.aiming.is_some() && working;
    a.glow += ((glowing as u8 as f32) - a.glow) * ease(10.0);
    if let Ok(mut orb) = parts.get_mut(a.orb) {
        let pulse = 1.0 + 0.15 * (a.time * 9.0).sin();
        orb.scale = Vec3::splat((ORB * a.glow * pulse).max(1e-4));
    }
    let hand = globals(&local)[walker::FOREARMS[0]].transform_point(HAND);
    left_hand.0 = Some(root.transform_point(hand));
    // (Where the blade is, for its streak: seen from behind only; in first
    // person the one in the view says.)
    if weapon.swung() && player.behind() {
        let blade = root.mul_transform(globals(&local)[walker::FOREARMS[1]]).mul_transform(swung_grip.unwrap_or(weapon_grip(weapon, 0.0)));
        edge.seen = Some((blade.transform_point(Vec3::NEG_Z * 0.3), blade.transform_point(Vec3::NEG_Z * swung_tip(weapon)), false));
    }
    // The bow up along the arm as it's raised; its string drawn back.
    if let Some(k) = arm(Weapon::Bow)
        && let Some(&held) = a.arms.get(k)
        && let Ok(mut tf) = parts.get_mut(held)
    {
        *tf = weapon_grip(Weapon::Bow, a.aim);
    }
    if let Some(bow_parts_of) = a.bow {
        for (e, tf) in bow_parts_of.into_iter().zip(bow_parts(bow.draw * BODY_DRAW, bow.nock(), bow.since_loose)) {
            if let Ok(mut t) = parts.get_mut(e) {
                *t = tf;
            }
        }
    }
    if let Some(ball) = a.loaded
        && let Ok(mut tf) = parts.get_mut(ball)
    {
        *tf = loaded_ball(chain.out(), settings.chain_ball);
    }
    for (&part, pose) in a.parts.iter().zip(local) {
        if let Ok(mut tf) = parts.get_mut(part) {
            *tf = pose;
        }
    }
    for (&held, &kind) in a.arms.iter().zip(&ARMS) {
        if let Ok(mut held) = shown.get_mut(held) {
            held.set_if_neq(if kind == weapon { Visibility::Inherited } else { Visibility::Hidden });
        }
    }
    // The flash and its light at the end of whichever barrel it is.
    let grip_at = Transform { translation: HAND_GRIP, rotation: Quat::from_rotation_x(-FRAC_PI_2), scale: Vec3::splat(HAND_GUN) };
    let muzzle = grip_at.transform_point(muzzle_of(weapon));
    if let Ok(mut light) = parts.get_mut(a.light) {
        light.translation = muzzle;
    }
    // The javelin: held up past the arm while it hangs, turning to point
    // along it as it comes up; tiny while it isn't in hand.
    if let Ok(mut spear) = parts.get_mut(a.spear) {
        let held = settings.weapon == Weapon::Javelin && (quiver.in_hand() || quiver.ride.is_some());
        let rotation = Quat::from_rotation_x(SPEAR_UP).slerp(Quat::from_rotation_x(-FRAC_PI_2), a.aim);
        *spear = Transform { translation: HAND_GRIP, rotation, scale: Vec3::splat(if held { 1.0 } else { 1e-4 }) };
    }
    if t < a.since_shot {
        a.roll = (a.roll + 2.4) % TAU;
    }
    a.since_shot = t;
    if let Ok(mut flash) = parts.get_mut(a.flash) {
        flash.translation = muzzle;
        flash.rotation = grip_at.rotation * Quat::from_rotation_z(a.roll);
        let size = HAND_GUN * (0.9 + 0.5 * (1.0 - t / 0.06));
        flash.scale = Vec3::splat(if firing && flashes(weapon) { size } else { 1e-4 });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_held_lags_behind_the_views_own_turns_not_a_warps() {
        let look = |yaw: f32, pitch: f32| Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
        let t = turned(look(0.3, 0.1), look(0.35, 0.08));
        assert!((t - Vec2::new(0.05, -0.02)).length() < 2e-3, "{t}");
        // (Across the wrap of the yaw there's no jump.)
        let t = turned(look(3.13, 0.0), look(-3.13, 0.0));
        assert!((t.x - (std::f32::consts::TAU - 6.26)).abs() < 1e-3 && t.y.abs() < 1e-3, "{t}");
        // Through a warp that turns things a quarter round, the view taken
        // through with it hasn't turned at all; nor has one that only rolled.
        let m = crate::procedural::warp::Map { turn: Quat::from_rotation_y(1.57), shift: Vec3::ZERO };
        let (was, now) = (look(0.3, 0.1), look(0.3 + 1.57, 0.1));
        assert!(turned(was, now).x > 1.5 && turned(m.rot(was), now).length() < 1e-3);
        assert!(turned(was, was * Quat::from_rotation_z(0.4)).length() < 1e-3);
    }

    #[test]
    fn a_pair_of_eyes_comes_apart_as_two_one_each_side() {
        let pairs = [
            ("walker", walker_meshes(grey()).swap_remove(walker::EYES)),
            ("centipede", centipede_meshes(grey()).swap_remove(centipede::EYES)),
            ("brute", brute_meshes(grey()).swap_remove(brute::EYES)),
            ("spitter", spitter_meshes(grey()).swap_remove(spitter::EYES)),
            ("hopper", hopper_meshes(grey()).swap_remove(hopper::EYES)),
        ];
        for (whose, pair) in pairs {
            let [left, right] = halves(&pair).unwrap_or_else(|| panic!("the {whose}'s eyes aren't two"));
            // Each on its own side of the middle, as far out as the other,
            // not reaching across; between them, all of the pair.
            assert!(left.1.x < -0.02 && (left.1.x + right.1.x).abs() < 1e-4 && (left.1.y - right.1.y).abs() < 1e-4, "{whose}: at {} and {}", left.1, right.1);
            assert!(left.2.x < -left.1.x + 1e-4 && right.2.x < right.1.x + 1e-4, "{whose}: {} wide at {}", left.2.x, left.1);
            assert_eq!(left.0.count_vertices() + right.0.count_vertices(), pair.count_vertices(), "{whose}");
            assert_eq!(left.0.indices().map(|i| i.len()).unwrap_or(0) + right.0.indices().map(|i| i.len()).unwrap_or(0), pair.indices().map(|i| i.len()).unwrap_or(0), "{whose}");
        }
    }

    #[test]
    fn the_bow_bends_as_it_is_drawn_its_string_from_tip_to_tip_by_way_of_the_hand() {
        let (top, bottom, middle) = (Vec3::new(0.0, BOW_TIP, BOW_STRING), Vec3::new(0.0, -BOW_TIP, BOW_STRING), Vec3::new(0.0, BOW_REST, BOW_STRING + 1.0));
        let mut tips = Vec::new();
        for draw in [0.0, 0.3, 1.0] {
            let [limbs, string, arrow] = bow_parts(draw, 1.0, 10.0);
            // The string's ends are on the limbs' tips, and its middle where
            // the hand has it; the arrow's tail there too.
            for tip in [top, bottom] {
                assert!(limbs.transform_point(tip).distance(string.transform_point(tip)) < 1e-5, "drawn {draw}");
            }
            let hand = bow_nock(draw);
            assert!(string.transform_point(middle).distance(hand) < 2e-3, "drawn {draw}: {}", string.transform_point(middle));
            assert!(arrow.transform_point(Vec3::Z * BOW_STRING).distance(hand) < 1e-5 && arrow.scale == Vec3::ONE);
            tips.push(limbs.transform_point(top));
        }
        // Drawn, the tips come back and in.
        assert!(tips.windows(2).all(|t| t[1].z > t[0].z + 0.01 && t[1].y < t[0].y), "{tips:?}");
        // Just loosed, the limbs spring past where they rest, and settle;
        // no arrow, till the next comes up from below.
        let rest = bow_parts(0.0, 1.0, 10.0);
        let [sprung, _, none] = bow_parts(0.0, 0.0, 0.0);
        assert!(sprung.transform_point(top).z < tips[0].z - 0.005 && none.scale.x < 1e-3);
        assert_eq!(bow_parts(0.0, 1.0, 0.7), rest);
        let [_, _, coming] = bow_parts(0.0, 0.5, 0.25);
        assert!(coming.scale == Vec3::ONE && coming.translation.y < -0.05);
    }

    #[test]
    fn an_archer_draws_to_the_shoulder_the_elbow_out_on_its_own_side() {
        use walker::*;
        let aim = Vec3::NEG_Z;
        let mut local = part_transforms(&idle_pose(0.0));
        draw_bow(&mut local, aim, 1.0, 1.0);
        let g = globals(&local);
        let [left, right] = ARMS.map(|k| g[k].translation);
        // The bow's shoulder leads; its hand's out ahead of the other
        // shoulder, the forearm along the shot.
        assert!(left.z < right.z - 0.06, "shoulders {left} {right}");
        let (bow_elbow, bow_hand) = (g[FOREARMS[0]].translation, g[FOREARMS[0]].transform_point(HAND));
        assert!((bow_hand - bow_elbow).normalize().dot(aim) > 0.999 && (bow_hand.x - right.x).abs() < 0.04 && bow_hand.z < left.z - 0.5, "bow hand {bow_hand} elbow {bow_elbow}");
        // The other hand is on the string, drawn right back to its
        // shoulder; its elbow out on its own side, no higher, nor out ahead
        // of the hand.
        let nock = g[FOREARMS[0]].mul_transform(weapon_grip(Weapon::Bow, 1.0)).transform_point(bow_nock(BODY_DRAW));
        let (hand, elbow) = (g[FOREARMS[1]].transform_point(HAND), g[FOREARMS[1]].translation);
        assert!(hand.distance(nock) < 0.03 && hand.distance(right) < 0.12, "hand {hand} nock {nock} shoulder {right}");
        assert!(elbow.z > hand.z - 0.06 && elbow.x > right.x + 0.1 && elbow.y < right.y + 0.02, "elbow {elbow} shoulder {right} hand {hand}");
        // Reaching forward to the string, not yet drawn, the elbow's below
        // the line from the shoulder to the hand, not bent up over it.
        let mut reaching = part_transforms(&idle_pose(0.0));
        draw_bow(&mut reaching, aim, 0.0, 1.0);
        let r = globals(&reaching);
        let (shoulder, bent, at) = (r[ARMS[1]].translation, r[FOREARMS[1]].translation, r[FOREARMS[1]].transform_point(HAND));
        assert!(bent.y < (shoulder.y + at.y) * 0.5 + 0.005, "shoulder {shoulder} elbow {bent} hand {at}");
        // However far it's drawn, shooting level, up or down: the elbow's
        // out on its own side of the hand and the shoulder, never across
        // towards the bow's, nor up over the shoulder.
        for (draw, pitch) in [0.0, 0.25, 0.5, 0.75, 1.0].into_iter().flat_map(|d| [-0.5, 0.0, 0.5].map(|p| (d, p))) {
            let mut local = part_transforms(&idle_pose(0.0));
            draw_bow(&mut local, Quat::from_rotation_x(pitch) * Vec3::NEG_Z, draw, 1.0);
            let g = globals(&local);
            let (shoulder, elbow, hand) = (g[ARMS[1]].translation, g[FOREARMS[1]].translation, g[FOREARMS[1]].transform_point(HAND));
            assert!(elbow.x > hand.x.max(shoulder.x) && elbow.y < shoulder.y.max(hand.y) + 0.03, "drawn {draw} pitched {pitch}: shoulder {shoulder} elbow {elbow} hand {hand}");
        }
        // The arrow lies over the fist round the grip, clear of it.
        let fist = 0.065 / HAND_GUN;
        assert!(bow_nock(0.0).y > fist && bow_nock(1.0).y > fist, "{} {}", bow_nock(0.0), bow_nock(1.0));
        // The head still looks along the shot.
        assert!((g[HEAD].rotation * Vec3::NEG_Z).dot(aim) > 0.97);

    }

    #[test]
    fn a_swing_takes_the_hand_across_the_body_the_elbow_bent_as_an_elbow_bends() {
        use walker::*;
        // From the right, and at rest, poised: the hand's where the swing
        // has it (as near as the arm reaches); the elbow's never above the
        // shoulder nor out in front of the hand, and it's on the outside of
        // the line from shoulder to hand, below it; the blade's where the
        // swing points it, but for what a wrist can't do.
        let at = |h: sword::Held| {
            let mut local = part_transforms(&idle_pose(0.0));
            let grip = swing_arm(&mut local, Weapon::Sword, h.blade, h.hand, 1.0);
            let g = globals(&local);
            let (shoulder, elbow, hand) = (g[ARMS[1]].translation, g[FOREARMS[1]].translation, g[FOREARMS[1]].transform_point(HAND));
            let middle = (g[ARMS[0]].translation + shoulder) * 0.5;
            assert!(hand.distance(middle + h.hand) < 0.02 || hand.distance(shoulder) > 0.59, "{h:?}: hand {hand} for {}", middle + h.hand);
            assert!(elbow.y < shoulder.y + 0.02 && elbow.z > hand.z - 0.02, "{h:?}: shoulder {shoulder} elbow {elbow} hand {hand}");
            let off = elbow - (shoulder + hand) * 0.5;
            assert!(off.y < 0.01 && off.x > -0.05, "{h:?}: the elbow's {off} off the line from the shoulder to the hand");
            let blade = g[FOREARMS[1]].mul_transform(grip).rotation * Vec3::NEG_Z;
            let (bend, wanted) = ((g[FOREARMS[1]].rotation * Vec3::NEG_Y).angle_between(blade), (g[FOREARMS[1]].rotation * Vec3::NEG_Y).angle_between(h.blade));
            assert!(bend < WRIST_BEND + 1e-3 && (wanted > WRIST_BEND || blade.distance(h.blade) < 1e-3), "{h:?}: blade {blade}, bent {bend}");
            // (The handle's still in the fist.)
            assert!(g[FOREARMS[1]].mul_transform(grip).transform_point(SWUNG_GRIP).distance(hand) < 1e-4);
            hand - middle
        };
        let (start, middle, end) = (at(sword::Held::cut(1.0, 0.0, 1.25)), at(sword::Held::cut(1.0, 0.5, 1.25)), at(sword::Held::cut(1.0, 1.0, 1.25)));
        assert!(start.x > 0.2 && end.x < -0.1 && end.y < start.y - 0.08, "{start} to {end}");
        assert!(middle.z < start.z.min(end.z) && middle.x < start.x && middle.x > end.x, "{middle}");
        for u in [0.25, 0.75] {
            at(sword::Held::cut(1.0, u, 1.25));
            at(sword::Held::cut(-1.0, u, 1.25));
        }
        // From overhead, and stabbed.
        for u in [0.0, 0.3, 0.6, 1.0] {
            at(sword::Held::chop(u));
            at(sword::Held::thrust(u));
        }
        assert!(at(sword::Held::thrust(1.0)).z < at(sword::Held::thrust(0.0)).z - 0.3 && at(sword::Held::chop(0.0)).y > at(sword::Held::chop(1.0)).y + 0.3);
        // At rest in the view the blade's up and back, about half way to
        // lying flat.
        at(sword::Held::REST);
        let back = sword::POISED;
        assert!(back.is_normalized() && back.z > 0.5 && (back.y.asin().to_degrees() - 45.0).abs() < 6.0, "{back}");
    }

    #[test]
    fn aimed_down_its_sights_a_gun_is_in_the_middle_just_under_the_line_of_sight() {
        use bevy::mesh::VertexAttributeValues;
        for weapon in ARMS {
            // (The guns with sights, and only those, are brought to the
            // middle as they're aimed.)
            assert_eq!(weapon.sighted(), sights(weapon).is_some(), "{weapon:?}");
            // At rest, held as ever.
            assert_eq!(held(weapon, 0.0), (GUN_AT, Quat::from_rotation_y(0.07) * Quat::from_rotation_x(0.04)), "{weapon:?}");
            let Some(top) = sights(weapon) else { continue };
            // Aimed (at any field of view, as `animate_gun` places it): no
            // part of it over the line of sight, its top a hair under it,
            // its barrel along it in the middle; the muzzle a shot's line
            // starts from with it.
            for fov in [60.0f32, 85.0, 110.0] {
                let k = (fov.to_radians() * 0.5).tan() / 42.5f32.to_radians().tan();
                let (at, rotation) = held(weapon, 1.0);
                let tf = Transform { translation: Vec3::new(at.x * k, at.y * k, at.z), rotation, scale: Vec3::splat(GUN_SCALE * k * first_person_size(weapon)) };
                let highest = arm_meshes(weapon)
                    .iter()
                    .flat_map(|mesh| match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
                        Some(VertexAttributeValues::Float32x3(v)) => v.iter().map(|p| tf.transform_point(Vec3::from_array(*p))).collect(),
                        _ => Vec::new(),
                    })
                    .map(|p| p.y)
                    .fold(f32::MIN, f32::max);
                assert!(highest < 0.0 && highest > -1.2 * UNDER_SIGHT * k, "{weapon:?} at {fov}°: its top {highest} from the line of sight");
                assert!((tf.transform_point(Vec3::new(0.0, top, 0.0)).y + UNDER_SIGHT * k).abs() < 1e-5, "{weapon:?}: sights");
                let muzzle = gun_muzzle(weapon, fov, 1.0);
                assert!(muzzle.x.abs() < 1e-6 && muzzle.y < 0.0 && muzzle.distance(tf.transform_point(muzzle_of(weapon))) < 1e-5, "{weapon:?}: muzzle {muzzle}");
            }
        }
    }

    #[test]
    fn reloading_goes_from_how_its_held_and_back_the_new_one_home_with_the_sound() {
        use crate::combat::RELOAD_SOUND;
        let near = |a: Vec3, b: Vec3| a.distance(b) < 0.006;
        for weapon in [Weapon::Gun, Weapon::Smg, Weapon::Rail, Weapon::Rocket, Weapon::Grenade] {
            let clip = weapon.clip().expect("a clip");
            let pose = |p: f32| reload_pose(weapon, Stage::Whole(p));
            // Held as it is to fire at either end: no hand, nothing loose
            // but the machine gun's magazine, in place.
            for p in [0.0, 1.0] {
                let r = pose(p);
                assert!(r.turn.angle_between(Quat::IDENTITY) < 0.02 && r.shift.length() < 1e-3 && r.hand.is_none(), "{weapon:?} at {p}: {r:?}");
                assert!(r.moving.is_none_or(|m| m.translation.length() < 1e-3 && m.rotation.angle_between(Quat::IDENTITY) < 1e-3), "{weapon:?} at {p}: {r:?}");
                assert!(r.loose.is_none_or(|l| near(l, loaded_at(weapon))) && !r.dark, "{weapon:?} at {p}: {r:?}");
            }
            let steps: Vec<(f32, Reloading)> = (0..=400).map(|k| k as f32 / 400.0).map(|p| (p, pose(p))).collect();
            // The spent one goes (a good way off where it was: a rocket's
            // gone, fired), then the new one comes in the left hand (a
            // rocket by its tail)...
            let out = steps.iter().find(|(_, r)| r.hand.is_none() && r.loose.is_some_and(|l| l.distance(loaded_at(weapon)) > 0.1)).map(|s| s.0);
            let grasp = if weapon == Weapon::Rocket { 0.22 } else { 0.06 };
            let held = steps.iter().find(|(_, r)| r.hand.zip(r.loose).is_some_and(|(h, l)| h.distance(l) < grasp)).map(|s| s.0);
            let spent = weapon != Weapon::Rocket;
            assert!(held.is_some_and(|h| !spent || out.is_some_and(|o| o < h)), "{weapon:?}: out at {out:?}, in hand at {held:?}");
            // ...and is home as the sound plays (it starts a third of a
            // second before the reload's done), not before.
            let home = steps.iter().filter(|(p, _)| Some(*p) > held).find(|(_, r)| r.loose.is_none_or(|l| near(l, loaded_at(weapon)))).map(|s| s.0);
            let sound = 1.0 - RELOAD_SOUND / clip.time;
            assert!(home.is_some_and(|h| h >= sound - 0.12 / clip.time), "{weapon:?}: home at {home:?}, the sound at {sound}");
        }
        // The railgun's spent cell comes out glowing, its own glow out
        // while it's open.
        assert!((15..40).map(|k| reload_pose(Weapon::Rail, Stage::Whole(k as f32 / 100.0))).any(|r| r.spent && r.dark));
        // The shotgun: on its side, a shell from the hand into it each time;
        // then the pump back and home again.
        let shell = reload_pose(Weapon::Shotgun, Stage::Shell(0.4));
        assert!(shell.turn.angle_between(Quat::IDENTITY) > 0.8 && shell.loose.zip(shell.hand).is_some_and(|(l, h)| l.distance(h) < 0.06));
        assert!(reload_pose(Weapon::Shotgun, Stage::Shell(0.95)).loose.is_none());
        let pumped = |p: f32| reload_pose(Weapon::Shotgun, Stage::Pump(p)).moving.map_or(0.0, |m| m.translation.z);
        assert!(pumped(0.45) > 0.05 && pumped(1.0).abs() < 1e-3);
        // What has no clip isn't reloaded.
        for weapon in [Weapon::Sword, Weapon::Bow, Weapon::Javelin, Weapon::Gravity, Weapon::Empty] {
            assert_eq!(stage_of(weapon, Some(0.5), None), None);
            assert_eq!(reload_pose(weapon, Stage::Whole(0.5)), Reloading::REST);
        }
        // In third person the left hand goes there and back.
        assert!(reaching(Stage::Whole(0.0)) < 1e-3 && reaching(Stage::Whole(0.55)) > 0.99 && reaching(Stage::Whole(1.0)) < 1e-3);
    }

    #[test]
    fn the_weapon_stays_away_until_the_view_is_back_in_first_person() {
        let mut p = Player::default();
        let mut weapon = Weapon::Gun;
        let put = |p: &mut Player, weapon: &mut Weapon| {
            if let Some(w) = stow(p, *weapon) {
                *weapon = w;
            }
        };
        // Limp: put away; up again (easing back), still away, the view
        // still behind; up, back in hand, the view in first person.
        p.limp = true;
        put(&mut p, &mut weapon);
        assert_eq!(weapon, Weapon::Empty);
        p.get_up(Vec3::ZERO, 0.0, Vec3::ZERO);
        put(&mut p, &mut weapon);
        assert!(weapon == Weapon::Empty && p.behind());
        p.rising = 0.0;
        put(&mut p, &mut weapon);
        assert!(weapon == Weapon::Gun && !p.behind());
        // Dead: away until back.
        p.dead = true;
        put(&mut p, &mut weapon);
        assert_eq!(weapon, Weapon::Empty);
        p.dead = false;
        put(&mut p, &mut weapon);
        assert_eq!(weapon, Weapon::Gun);
        // Nothing to change, nothing changed (the settings left alone).
        assert_eq!(stow(&mut p, weapon), None);
        p.limp = true;
        assert_eq!(stow(&mut p, Weapon::Gun), Some(Weapon::Empty));
        assert_eq!(stow(&mut p, Weapon::Empty), None);
        p.limp = false;
        assert_eq!(stow(&mut p, Weapon::Empty), Some(Weapon::Gun));
    }

    #[test]
    fn a_shotgun_reload_broken_off_isnt_pumped_for_later() {
        let e = Entity::PLACEHOLDER;
        let fresh = || GunModel::new(Weapon::Shotgun, [e; 3], None);
        let dt = 1.0 / 60.0;
        // Reloaded through: pumped as it ends, for a while.
        let mut gun = fresh();
        pump(&mut gun, true, true, false, dt);
        pump(&mut gun, true, false, false, dt);
        assert_eq!(gun.pump, Some(0.0));
        for _ in 0..(PUMP / dt) as usize + 2 {
            pump(&mut gun, true, false, false, dt);
        }
        assert_eq!(gun.pump, None);
        // Switched away mid-reload (it's broken off), and back later: no
        // pump.
        let mut gun = fresh();
        pump(&mut gun, true, true, false, dt);
        pump(&mut gun, false, false, false, dt);
        pump(&mut gun, true, false, false, dt);
        assert_eq!(gun.pump, None);
        // Cut short by a shot: no pump by hand (the shot's own follows);
        // nor is one gone on with when a shot comes in the middle of it.
        let mut gun = fresh();
        pump(&mut gun, true, true, false, dt);
        pump(&mut gun, true, false, true, dt);
        assert_eq!(gun.pump, None);
        pump(&mut gun, true, false, false, dt);
        assert_eq!(gun.pump, None);
        let mut gun = fresh();
        pump(&mut gun, true, true, false, dt);
        pump(&mut gun, true, false, false, dt);
        pump(&mut gun, true, false, false, dt);
        assert!(gun.pump.is_some());
        pump(&mut gun, true, false, true, dt);
        assert_eq!(gun.pump, None);
    }

    #[test]
    fn the_left_hand_goes_to_its_work_and_away_without_vanishing() {
        let at = |x: f32, y: f32| Some(Transform::from_xyz(x, y, -0.2).with_scale(Vec3::splat(0.5)));
        let elbow = Vec3::new(-0.22, -0.32, -0.12);
        let reach = (2.5 / 60.0, 1.2 / 60.0);
        // Out of sight, it turns up where it's first wanted; wanted nearby
        // next, it's there; with nothing wanted from nowhere, nowhere.
        assert_eq!(left_fist(None, at(0.0, 0.0), elbow, reach), at(0.0, 0.0));
        assert_eq!(left_fist(at(0.0, 0.0), at(0.01, 0.0), elbow, reach), at(0.01, 0.0));
        assert_eq!(left_fist(None, None, elbow, reach), None);
        // Wanted somewhere else all at once (from a tool's rest to a
        // magazine, say): it goes there over a few frames, no further than
        // a hand's reach in each.
        let (mut fist, mut frames) = (at(0.0, 0.0), 0);
        while fist != at(0.1, -0.1) {
            let next = left_fist(fist, at(0.1, -0.1), elbow, reach);
            let moved = next.unwrap().translation.distance(fist.unwrap().translation);
            assert!(moved <= reach.0 + 1e-5 && moved > 0.0, "moved {moved}");
            (fist, frames) = (next, frames + 1);
            assert!(frames < 10);
        }
        assert!(frames >= 3);
        // No longer wanted: it drops away towards the elbow, a little a
        // frame, and is gone only once it's there (out of sight).
        let (mut fist, mut frames) = (at(0.0, 0.0), 0);
        let mut last = fist.unwrap().translation;
        while let Some(f) = left_fist(fist, None, elbow, reach) {
            assert!(f.translation.distance(last) <= reach.1 + 1e-5 && f.translation.distance(elbow) < last.distance(elbow) && f.scale == Vec3::splat(0.5));
            (fist, last, frames) = (Some(f), f.translation, frames + 1);
            assert!(frames < 60);
        }
        assert!(frames > 8 && last.distance(elbow) < 0.06, "gone after {frames} frames, {} m from the elbow", last.distance(elbow));
        // Paused (no time's gone by), it stays where it is.
        assert_eq!(left_fist(at(0.0, 0.0), None, elbow, (0.0, 0.0)), at(0.0, 0.0));
    }

    #[test]
    fn what_is_held_dips_as_the_body_lands_and_comes_back() {
        use bevy::ecs::system::RunSystemOnce;
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(FirstPersonHand::default());
        let mut player = Player::default();
        player.grounded = true;
        w.insert_resource(player);
        // At rest: still.
        w.run_system_once(sway).unwrap();
        assert_eq!(w.resource::<FirstPersonHand>().dip(), 0.0);
        // Falling: floats up a little, no further than its most.
        {
            let mut p = w.resource_mut::<Player>();
            (p.grounded, p.vel) = (false, Vec3::NEG_Y * 30.0);
        }
        for _ in 0..60 {
            w.run_system_once(sway).unwrap();
        }
        let up = w.resource::<FirstPersonHand>().dip();
        assert!(up < -0.005 && up >= -HELD_FLOAT.1 - 1e-4, "{up}");
        // Landing (off a jump, and hard): dips, the harder the further (but
        // not out of the view), and is back at rest within the second.
        let mut deepest = [0.0f32; 2];
        for (k, landed) in [7.3, 40.0].into_iter().enumerate() {
            {
                let mut p = w.resource_mut::<Player>();
                (p.grounded, p.vel, p.landed) = (true, Vec3::ZERO, landed);
            }
            for frame in 0..60 {
                w.run_system_once(sway).unwrap();
                w.resource_mut::<Player>().landed = 0.0;
                let dip = w.resource::<FirstPersonHand>().dip();
                deepest[k] = deepest[k].max(dip);
                assert!(frame < 40 || dip.abs() < 0.002, "landing at {landed}: still {dip} out after {frame} frames");
            }
        }
        assert!(deepest[0] > 0.006 && deepest[0] < 0.02 && deepest[1] > deepest[0] * 1.5 && deepest[1] < 0.04, "{deepest:?}");
        // Not in a seat (the vehicle's bumps aren't landings), nor paused.
        w.resource_mut::<Player>().seat = Some(crate::vehicles::Vehicle::new(crate::vehicles::Kind::Sedan, Vec3::ZERO, Quat::IDENTITY).seat());
        w.resource_mut::<Player>().landed = 12.0;
        let before = w.resource::<FirstPersonHand>().dip();
        w.run_system_once(sway).unwrap();
        assert!((w.resource::<FirstPersonHand>().dip() - before).abs() < 1e-3);
        w.resource_mut::<Player>().seat = None;
        w.resource_mut::<GameState>().menu_open = true;
        let before = w.resource::<FirstPersonHand>().dip();
        w.run_system_once(sway).unwrap();
        assert_eq!(w.resource::<FirstPersonHand>().dip(), before);
    }

    #[test]
    fn knocked_limp_carrying_a_crate_the_player_gets_up_with_the_gun() {
        // Carrying (the gun put away by the hands, nothing in hand), knocked
        // limp: the crate drifts off and the hands give the gun back, which
        // is put away with the rest; up again, it's in hand.
        let mut p = Player::default();
        let mut weapon = Weapon::Empty;
        let put = |p: &mut Player, weapon: &mut Weapon| {
            if let Some(w) = stow(p, *weapon) {
                *weapon = w;
            }
        };
        p.limp = true;
        put(&mut p, &mut weapon);
        assert_eq!(weapon, Weapon::Empty);
        weapon = Weapon::Gun;
        put(&mut p, &mut weapon);
        assert_eq!(weapon, Weapon::Empty);
        put(&mut p, &mut weapon);
        p.limp = false;
        put(&mut p, &mut weapon);
        assert_eq!(weapon, Weapon::Gun);
    }

    #[test]
    fn a_quiet_frame_leaves_the_settings_unchanged() {
        // Posing the player's body frame after frame, nothing happening:
        // the settings aren't touched (lights, the view and the world's
        // materials are only redone when they change).
        use bevy::ecs::system::RunSystemOnce;
        let mut w = World::new();
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(Assets::<StandardMaterial>::default());
        w.run_system_once(load).unwrap();
        w.run_system_once(spawn_avatar).unwrap();
        w.insert_resource(Time::<()>::default());
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings { weapon: Weapon::Gun, ..default() });
        w.insert_resource(Player::default());
        w.insert_resource(Combat::default());
        w.insert_resource(Quiver::default());
        w.insert_resource(PlayerEnergy::default());
        w.insert_resource(Grip::default());
        w.insert_resource(Swing::default());
        w.insert_resource(sword::Edge::default());
        w.insert_resource(Bow::default());
        w.insert_resource(crate::chain::Chain::default());
        w.insert_resource(crate::tools::Tools::default());
        w.insert_resource(AvatarHand::default());
        w.insert_resource(Onlookers::default());
        w.insert_resource(crate::combat::Arsenal::default());
        w.insert_resource(CollisionWorld::new(Vec::new(), 2.0));
        w.insert_resource(crate::props::Props::default());
        w.insert_resource(crate::ragdoll::Ragdolls::default());
        w.insert_resource(Gibs::default());
        for frame in 0..3 {
            w.clear_trackers();
            w.run_system_once(animate_avatar).expect("animate_avatar runs");
            assert!(!w.is_resource_changed::<PlayerSettings>(), "frame {frame}: the settings changed");
        }
        // Limp, the weapon's put away (a change), and then left so.
        w.resource_mut::<Player>().limp = true;
        w.clear_trackers();
        w.run_system_once(animate_avatar).unwrap();
        assert!(w.is_resource_changed::<PlayerSettings>() && w.resource::<PlayerSettings>().weapon == Weapon::Empty);
        w.clear_trackers();
        w.run_system_once(animate_avatar).unwrap();
        assert!(!w.is_resource_changed::<PlayerSettings>());
    }

    /// An app for the player's body: the player at `pos` (on the ground, or
    /// not), seen from behind, the avatar posed there (as it is after three
    /// frames), a frame of 1/60 s, and the ragdolls' physics with nothing in
    /// it.
    fn avatar_app(pos: Vec3, grounded: bool) -> App {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(1.0 / 60.0)));
        let w = app.world_mut();
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(Assets::<StandardMaterial>::default());
        w.run_system_once(load).unwrap();
        w.run_system_once(spawn_avatar).unwrap();
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings { weapon: Weapon::Empty, ..default() });
        let mut player = Player::default();
        (player.pos, player.grounded, player.third_person, player.boom) = (pos, grounded, true, 3.0);
        w.insert_resource(player);
        w.insert_resource(Combat::default());
        w.insert_resource(Quiver::default());
        w.insert_resource(PlayerEnergy::default());
        w.insert_resource(Grip::default());
        w.insert_resource(Swing::default());
        w.insert_resource(sword::Edge::default());
        w.insert_resource(Bow::default());
        w.insert_resource(crate::chain::Chain::default());
        w.insert_resource(crate::tools::Tools::default());
        w.insert_resource(AvatarHand::default());
        w.insert_resource(Onlookers::default());
        w.insert_resource(crate::combat::Arsenal::default());
        w.insert_resource(CollisionWorld::new(Vec::new(), 2.0));
        w.insert_resource(crate::props::Props::default());
        w.insert_resource(crate::ragdoll::Ragdolls::default());
        w.insert_resource(Gibs::new(400));
        // (Posed, and where it's posed, for the ragdoll to be laid from.)
        for _ in 0..3 {
            app.update();
            app.world_mut().run_system_once(animate_avatar).unwrap();
        }
        app.update();
        app
    }

    #[test]
    fn knocked_down_the_players_ragdoll_takes_the_blow_where_it_landed() {
        // Standing, struck at the head from the side (thrown 6 m/s by it)
        // and knocked down: the ragdoll's part nearest the blow takes it,
        // the rest going as the body was before it (still), so the body
        // turns and folds round it, not every part going off at once to
        // fall over only once it meets something. Lying there, a blow
        // landing on it pushes the ragdoll, once.
        use bevy::ecs::system::RunSystemOnce;
        let mut app = avatar_app(Vec3::new(0.0, FLOOR, 0.0), true);
        let head = app.world().resource::<Player>().eye();
        {
            let mut p = app.world_mut().resource_mut::<Player>();
            let kick = Vec3::X * 6.0;
            p.launch(kick);
            p.struck(head, kick, kick);
            p.knocked = true;
        }
        app.world_mut().run_system_once(animate_avatar).unwrap();
        assert!(app.world().resource::<Player>().limp);
        let going = |app: &App| -> Vec<(Vec3, Vec3)> {
            let (r, props) = (app.world().resource::<crate::ragdoll::Ragdolls>(), app.world().resource::<crate::props::Props>());
            let pose = |b: &rapier3d::prelude::RigidBodyHandle| {
                let at = props.physics.pose(*b).unwrap().0;
                (at, props.physics.velocity_at(*b, at))
            };
            r.bodies()[0].iter().map(pose).collect()
        };
        let parts = going(&app);
        let by = |a: &&(Vec3, Vec3), b: &&(Vec3, Vec3)| a.0.distance(head).total_cmp(&b.0.distance(head));
        let (near, far) = (parts.iter().min_by(by).unwrap(), parts.iter().max_by(by).unwrap());
        assert!(near.0.distance(head) < 0.5 && far.0.y < FLOOR - 0.4, "laid from {} to {}, the head at {head}", near.0, far.0);
        assert!(near.1.x > 6.0 && far.1.length() < 0.5, "the part nearest the blow going {}, the farthest {}", near.1, far.1);
        // Lying there, a blast beside it: its parts thrown by what it did to
        // the body, once.
        {
            let mut p = app.world_mut().resource_mut::<Player>();
            let at = p.pos - Vec3::X * 2.0;
            p.blasted(at, 5.0, 10.0, Vec3::ZERO);
        }
        let most = |a: &[(Vec3, Vec3)], b: &[(Vec3, Vec3)]| a.iter().zip(b).map(|(a, b)| a.1.distance(b.1)).fold(0.0, f32::max);
        let before = going(&app);
        app.world_mut().run_system_once(animate_avatar).unwrap();
        let after = going(&app);
        assert!(most(&before, &after) > 1.0, "not thrown by the blast");
        app.world_mut().run_system_once(animate_avatar).unwrap();
        assert!(most(&after, &going(&app)) < 1e-4, "thrown again");
        // Killed lying there: the same ragdoll lies on (dead), and the blow
        // that killed them lands on it.
        let bodies = app.world().resource::<crate::ragdoll::Ragdolls>().bodies();
        {
            let mut p = app.world_mut().resource_mut::<Player>();
            let at = p.pos;
            p.dead = true;
            p.struck(at, Vec3::Z * 8.0, Vec3::ZERO);
        }
        let before = going(&app);
        app.world_mut().run_system_once(animate_avatar).unwrap();
        assert_eq!(app.world().resource::<crate::ragdoll::Ragdolls>().bodies(), bodies, "a new ragdoll");
        assert!(most(&before, &going(&app)) > 1.0, "the killing blow didn't land");
    }

    #[test]
    fn the_players_ragdoll_is_laid_where_the_body_is_not_where_it_was_drawn() {
        // Knocked down falling fast (36 m/s), the body's gone 0.6 m on
        // since it was last drawn: its ragdoll's laid that far on, as it
        // would be had it been drawn there, not where it was drawn.
        use bevy::ecs::system::RunSystemOnce;
        let root = |moved: Vec3| {
            let mut app = avatar_app(Vec3::new(0.0, 20.0, 0.0), false);
            {
                let mut p = app.world_mut().resource_mut::<Player>();
                (p.pos, p.vel, p.knocked) = (p.pos + moved, moved * 60.0, true);
            }
            app.world_mut().run_system_once(animate_avatar).unwrap();
            let (r, props) = (app.world().resource::<crate::ragdoll::Ragdolls>(), app.world().resource::<crate::props::Props>());
            props.physics.pose(r.bodies()[0][0]).unwrap().0
        };
        let (still, fell) = (root(Vec3::ZERO), root(Vec3::Y * -0.6));
        assert!((fell - still - Vec3::Y * -0.6).length() < 0.02, "laid at {fell}, {still} standing still");
    }

    #[test]
    fn a_stalkers_legs_reach_their_feet_whatever_theyre_made_of() {
        use crate::enemies::Build;
        let mut rng = crate::maze::Rng::new(11);
        for _ in 0..60 {
            let build = Build::random(&mut rng);
            let build = Build { plan: Plan::ALL[rng.below(3)], ..build.spanned([0.6, 1.0, 2.0][rng.below(3)]) };
            // A mesh for every part, a length for every piece.
            assert_eq!(stalker_meshes().0[build.plan as usize].len(), stalker::LEGS);
            assert!(build.legs.iter().flat_map(|l| &l.pieces).all(|p| (crate::enemies::LEG_PIECE.0 + leg_size(*p) as f32 * crate::enemies::LEG_STEP - p).abs() < 1e-3));
            // As many parts as there are joints, each leg's pieces in a row.
            let joints = stalker_joints(&build);
            assert_eq!(joints.len(), stalker::LEGS + build.legs.iter().map(|l| l.pieces.len()).sum::<usize>());
            for (k, (parent, _)) in joints.iter().enumerate().skip(1) {
                assert!(parent.is_some_and(|p| p < k), "part {k} hangs from {parent:?}");
            }
            for leg in &build.legs {
                let hip = Vec3::new(0.0, 0.2, 0.0) + leg_way(leg.angle) * stalker::HIP.0;
                let rest = foot_rest(leg);
                // At rest, stepped out, pulled in under it, and up a wall beside it.
                for foot in [rest, rest + leg_way(leg.angle) * 0.25, rest * 0.4 - Vec3::Y * 0.3, rest + Vec3::Y * 0.9] {
                    let pole = Vec3::Y + leg_way(leg.angle) * 0.5;
                    let (at, axis) = bend_leg(&leg.pieces, hip, foot, pole);
                    assert_eq!(at.len(), leg.pieces.len() + 1);
                    assert!(at[0].distance(hip) < 1e-4 && axis.is_normalized());
                    for (pair, long) in at.windows(2).zip(&leg.pieces) {
                        assert!((pair[0].distance(pair[1]) - long).abs() < 1e-3, "a piece {long} long from {} to {}", pair[0], pair[1]);
                    }
                    // (Within its reach: not past its length, nor nearer than it folds.)
                    let within = hip.distance(foot) < leg.long() - 0.01 && hip.distance(foot) > leg_folded(&leg.pieces) + 0.01;
                    let off = at[at.len() - 1].distance(foot);
                    assert!(!within || off < 0.02, "{off} m short of {foot} with {:?}", leg.pieces);
                    // Bowed the way asked: no joint on the other side of the line from hip to foot.
                    let along = (foot - hip).normalize();
                    let bow = (pole - along * pole.dot(along)).normalize();
                    assert!(at.iter().all(|p| (*p - hip).dot(bow) > -1e-3), "bent away from {bow}: {at:?}");
                }
            }
        }
    }

    /// A stalker's rig with no entities behind it, for posing by hand.
    fn stalker_rig(b: &Brain) -> Rig {
        Rig {
            root: Entity::PLACEHOLDER,
            parts: Vec::new(),
            phase: 0.0,
            hunt: 0.0,
            ease: 0.0,
            time: 0.0,
            flashing: false,
            scatter: Vec::new(),
            torn: false,
            gaze: Quat::IDENTITY,
            held: None,
            segments: Vec::new(),
            idle: 0.0,
            posed: false,
            flinch: Flinching::default(),
            joints: joints_for(b),
            feet: Vec::new(),
            twist: 0.0,
            righting: None,
            was: (Vec3::ZERO, Vec3::Y),
        }
    }

    #[test]
    fn a_stalker_built_halfway_has_one_thin_body_with_its_head_on_the_front() {
        // Its head's middle is ahead of its legs' middle, further than a
        // spider's is, and no higher than halfway up to an upright one's;
        // the body leans up and forward to it, and ends inside it.
        let at = |joints: &[(Option<usize>, Vec3)]| joints[walker::HEAD].1;
        let (face, spider, upright) = (at(&HALFWAY_JOINTS) + HEAD_AT, at(&ARACHNID_JOINTS), at(&STALKER_JOINTS) + HEAD_AT);
        assert!(face.z < spider.z - 0.2 && face.x == 0.0, "{face} for a spider's {spider}");
        assert!(face.y > spider.y && face.y < 0.6 * upright.y, "{face} between {spider} and {upright}");
        assert_eq!(face, Plan::FACE);
        let neck = Plan::NECK;
        assert!(neck.y > 0.2 && neck.z < -0.3 && neck.y < -neck.z && neck.distance(face) < 0.8 * HEAD_ROUND);
        // (Its shoulders are on the body, clear of the head.)
        let on = Plan::SHOULDERS.cross(neck).length() / neck.length();
        assert!(on < 0.03 && Plan::SHOULDERS.distance(face) > HEAD_ROUND + 0.09, "{on} off it");
        // And where it's hit and looks from is there too.
        let (head, _) = Plan::Halfway.head();
        assert!(head.z < -0.5 && Plan::Halfway.eye() < 0.5 * Plan::Upright.eye());
    }

    #[test]
    fn a_stalker_turns_onto_a_new_surface_over_a_moment_and_strikes_with_one_leg() {
        use crate::enemies::{Creature, JAB, Jab, Who};
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let (a, b, c, d) = (at(-50.0, -50.0), at(50.0, -50.0), at(50.0, 50.0), at(-50.0, 50.0));
        let mut world = CollisionWorld::new(vec![[a, c, b], [a, d, c]], 2.0);
        let dt = 1.0 / 60.0;
        for plan in Plan::ALL {
            let mut rng = crate::maze::Rng::new(7);
            let brain = Brain::new(Species::Stalker, Vec3::new(0.0, FLOOR, 0.0), 1.0, &mut rng).with_build(plan, 1.0);
            let mut c = Creature::bare(brain);
            let mut rig = stalker_rig(&c.brain);
            let fresh = |rig: &Rig| rig.joints.iter().map(|(_, at)| Transform::from_translation(*at)).collect::<Vec<Transform>>();
            let mut root = Transform::default();
            let mut pose = fresh(&rig);
            for _ in 0..30 {
                pose = fresh(&rig);
                stalker_pose(&mut rig, &c, dt, &mut world, &mut root, &mut pose);
            }
            // Standing: upright, every foot on the floor out where it stands, its
            // body as low as it's built.
            let stance = c.brain.stance();
            assert!(root.rotation.angle_between(stance) < 1e-3 && root.translation.length() < 1e-3);
            for (foot, leg) in rig.feet.iter().zip(&c.brain.build.legs) {
                let out = Vec2::new(foot.at.x, foot.at.z).length();
                assert!(foot.at.y.abs() < 0.02 && (out - leg.stance()).abs() < 0.1, "{plan:?}: a foot at {} for a stance of {}", foot.at, leg.stance());
            }
            let low = WALKER_JOINTS[walker::PELVIS].1.y - pose[walker::PELVIS].translation.y;
            assert!((low - c.brain.build.drop()).abs() < 0.12, "{plan:?}: {low} lower");
            assert_eq!(plan.low(), low > 0.15);
            // A leg striking at someone 1.4 m off the way it points: up off the
            // floor, out to them as it lands, the other feet where they were;
            // then down again.
            let stood: Vec<Vec3> = rig.feet.iter().map(|f| f.at).collect();
            let target = c.brain.body.pos + stance * leg_way(c.brain.build.legs[0].angle) * 1.4;
            let (mut high, mut near) = (0.0f32, f32::MAX);
            for k in 0..(JAB.1 / dt) as usize {
                c.brain.jab = Some(Jab { leg: 0, who: Who::Player, at: target, t: k as f32 * dt, landed: false });
                pose = fresh(&rig);
                stalker_pose(&mut rig, &c, dt, &mut world, &mut root, &mut pose);
                high = high.max(rig.feet[0].at.y);
                if k as f32 * dt >= JAB.0 {
                    near = near.min(rig.feet[0].at.distance(target));
                }
                assert!(rig.feet.iter().zip(&stood).skip(1).all(|(f, s)| f.at.distance(*s) < 1e-3), "{plan:?}: another foot moved");
            }
            assert!(high > 0.4 && near < 0.45, "{plan:?}: {high} up, {near} off them");
            c.brain.jab = None;
            for _ in 0..30 {
                pose = fresh(&rig);
                stalker_pose(&mut rig, &c, dt, &mut world, &mut root, &mut pose);
            }
            assert!(rig.feet[0].at.y.abs() < 0.02 && rig.feet[0].step >= 1.0, "{plan:?}: left at {}", rig.feet[0].at);
            // Onto a wall all at once (as its body goes): drawn part of the way
            // round, about where it was, then all the way.
            let before = c.brain.body.pos;
            (c.brain.up, c.brain.ahead) = (Vec3::NEG_Z, Vec3::Y);
            c.brain.body.pos += Vec3::new(0.0, 0.3, 0.5);
            pose = fresh(&rig);
            stalker_pose(&mut rig, &c, dt, &mut world, &mut root, &mut pose);
            let (turned, all) = (root.rotation.angle_between(stance), c.brain.stance().angle_between(stance));
            assert!(turned > 0.05 && turned < 0.4 * all, "{plan:?}: turned {turned} of {all} in a frame");
            assert!((c.brain.body.pos + root.translation).distance(before) < 0.15, "{plan:?}: drawn {} from where it was", (c.brain.body.pos + root.translation).distance(before));
            for _ in 0..90 {
                pose = fresh(&rig);
                stalker_pose(&mut rig, &c, dt, &mut world, &mut root, &mut pose);
            }
            assert!(root.rotation.angle_between(c.brain.stance()) < 0.01 && root.translation.length() < 0.01);
            assert!(pose.iter().all(|p| p.translation.is_finite() && p.rotation.is_finite()));
        }
    }

    #[test]
    fn posing_creatures_runs() {
        // (Its queries mustn't clash, which only shows when it's run.)
        use bevy::ecs::system::RunSystemOnce;
        let mut w = World::new();
        w.insert_resource(Time::<()>::default());
        w.insert_resource(GameState::default());
        w.insert_resource(Gibs::default());
        w.insert_resource(crate::props::Props::default());
        w.insert_resource(crate::ragdoll::Ragdolls::default());
        w.insert_resource(PlayerSettings::default());
        w.insert_resource(CollisionWorld::default());
        w.run_system_once(animate_creatures).expect("animate_creatures runs");
    }

    #[test]
    fn models_are_posed_in_view_and_far_ones_when_they_think() {
        // A camera 1.5 m up looking along -z.
        let projection = Projection::Perspective(PerspectiveProjection { fov: 85f32.to_radians(), aspect_ratio: 16.0 / 9.0, ..default() });
        let camera = Transform::from_xyz(0.0, 1.5, 0.0).looking_to(Vec3::NEG_Z, Vec3::Y);
        let frustum = projection.compute_frustum(&GlobalTransform::from(camera));
        let mut rng = crate::maze::Rng::new(5);
        let mut brain = |species: Species, x: f32, z: f32| Brain::new(species, Vec3::new(x, 0.0, z), 1.0, &mut rng);
        // Ahead, in view; behind, or well off to the side, not; just off the
        // edge of the view, padded in.
        assert!(in_view(&frustum, &brain(Species::Walker, 0.0, -10.0)));
        assert!(!in_view(&frustum, &brain(Species::Walker, 0.0, 10.0)));
        assert!(!in_view(&frustum, &brain(Species::Walker, -40.0, -10.0)));
        assert!(in_view(&frustum, &brain(Species::Walker, -10.5, -10.0)));
        // A long centipede with its head behind the camera may reach into
        // view; a short one there doesn't.
        assert!(in_view(&frustum, &brain(Species::Centipede, 0.0, 3.0).with_length(20)));
        assert!(!in_view(&frustum, &brain(Species::Centipede, 0.0, 6.0).with_length(2)));
        // One whose head's gone through a warp to somewhere out of view,
        // the rest of it still to go in ahead of the camera: in view, by
        // its tail; not with all of it there.
        let mut through = brain(Species::Centipede, 0.0, 60.0).with_length(6);
        assert!(!in_view(&frustum, &through));
        for s in through.segments.iter_mut().skip(2) {
            s.pos = Vec3::new(0.0, 0.3, -10.0);
        }
        assert!(in_view(&frustum, &through));
        // Posed: in view; never out of view, unless it's never been posed,
        // its hurt flash changes or it's just been killed.
        let rig = |posed: bool, flashing: bool, torn: bool| Rig {
            root: Entity::PLACEHOLDER,
            parts: Vec::new(),
            phase: 0.0,
            hunt: 0.0,
            ease: 0.0,
            time: 0.0,
            flashing,
            scatter: Vec::new(),
            torn,
            gaze: Quat::IDENTITY,
            held: None,
            segments: Vec::new(),
            idle: 0.0,
            posed,
            flinch: Flinching::default(),
            joints: Vec::new(),
            feet: Vec::new(),
            twist: 0.0,
            righting: None,
            was: (Vec3::ZERO, Vec3::Y),
        };
        let b = brain(Species::Walker, 0.0, -10.0);
        for seen in [true, false] {
            assert_eq!(needs_pose(&b, &rig(true, false, false), seen), seen, "seen {seen}");
        }
        assert!(needs_pose(&b, &rig(false, false, false), false));
        let mut hurt = brain(Species::Walker, 0.0, 10.0);
        hurt.wound(0, 1.0, crate::enemies::Who::Player);
        assert!(needs_pose(&hurt, &rig(true, false, false), false), "the flash coming");
        assert!(!needs_pose(&hurt, &rig(true, true, false), false));
        let mut killed = brain(Species::Walker, 0.0, 10.0);
        killed.wound(0, 1000.0, crate::enemies::Who::Player);
        killed.hurt = 0.0;
        assert!(needs_pose(&killed, &rig(true, false, false), false), "the death frame");
        assert!(!needs_pose(&killed, &rig(true, false, true), false));
    }

    #[test]
    fn a_flinch_springs_back_the_same_however_it_is_stepped() {
        let kicked = Spring { off: Vec3::ZERO, vel: Vec3::new(10.0, -4.0, 2.0) };
        let (mut once, mut often) = (kicked, kicked);
        once.step(PART_SPRING, 0.2);
        for _ in 0..12 {
            often.step(PART_SPRING, 0.2 / 12.0);
        }
        assert!(once.off.distance(often.off) < 1e-4 && once.vel.distance(often.vel) < 1e-3, "{once:?} {often:?}");
        // Out furthest within a tenth of a second, back (a little past and
        // back again) by a third, and still well within a second.
        let (mut s, mut furthest, mut when) = (kicked, 0.0, 0.0);
        for frame in 1..=60 {
            s.step(PART_SPRING, 1.0 / 60.0);
            if s.off.length() > furthest {
                (furthest, when) = (s.off.length(), frame as f32 / 60.0);
            }
            if frame == 20 {
                assert!(s.off.length() < 0.15 * furthest, "{} of {furthest} at a third of a second", s.off.length());
            }
        }
        assert!(when < 0.1 && furthest > 0.2, "{furthest} at {when} s");
        assert_eq!(s, Spring::default());
        // Paused, it stays as it is.
        let mut paused = kicked;
        paused.step(PART_SPRING, 0.0);
        assert_eq!(paused, kicked);
    }

    #[test]
    fn every_part_of_every_kind_gives_to_a_hit_its_own_way() {
        for species in Species::ALL.into_iter().filter(|s| *s != Species::Centipede) {
            assert_eq!(gives(species).0.len(), joints_of(species).len(), "{species:?}");
        }
    }

    /// A walker standing straight up facing -z, its arms down: each part
    /// placed by the one it hangs from, and the middle of its mesh.
    fn standing_walker() -> (Vec<Transform>, Vec<Vec3>) {
        let pose = WALKER_JOINTS.iter().map(|(_, at)| Transform::from_translation(*at)).collect();
        use bevy::camera::primitives::MeshAabb;
        let middles = walker_meshes(Color::WHITE).iter().map(|m| m.get_aabb().map_or(Vec3::ZERO, |a| a.center.into())).collect();
        (pose, middles)
    }

    /// A standing walker `after` seconds after a hit through `part`'s middle
    /// going `dir`, taking `share` of its health: where its parts are, and
    /// how it's flinching.
    fn flinching_walker(part: usize, dir: Vec3, share: f32, after: f32) -> (Vec<Transform>, Flinching) {
        let (rest, middles) = standing_walker();
        let at = globals(&rest)[part].transform_point(middles[part]);
        let (mut f, pivot) = (Flinching::default(), Vec3::NEG_Y * FLOOR);
        take_hits(&mut f, Species::Walker, &[Flinch { at, dir, share }], (Vec3::ZERO, &Transform::IDENTITY), (&WALKER_JOINTS, &rest, &middles), pivot);
        f.step(after);
        let (mut root, mut pose) = (Transform::IDENTITY, rest);
        flinched(&f, &WALKER_JOINTS, pivot, &mut root, &mut pose);
        (globals(&pose).into_iter().map(|g| root * g).collect(), f)
    }

    #[test]
    fn a_walker_flinches_from_where_it_is_hit() {
        use walker::*;
        let rest = globals(&standing_walker().0);
        // How far a point fixed to `part` (in its frame) has gone from where
        // it is standing.
        let moved = |pose: &[Transform], part: usize, at: Vec3| pose[part].transform_point(at) - rest[part].transform_point(at);
        let (crown, neck) = ((HEAD, Vec3::Y * 0.3), (TORSO, Vec3::Y * 0.44));
        let shoulders = [(TORSO, Vec3::new(-0.09, 0.38, 0.0)), (TORSO, Vec3::new(0.09, 0.38, 0.0))];
        let elbows = ARMS.map(|a| (a, Vec3::Y * -0.3));
        let feet = SHINS.map(|s| (s, Vec3::Y * -0.34));
        let soon = 0.07;
        // Shot in the head from in front (it faces -z: the shot goes +z):
        // its head goes back, its body after it, less; its feet stay. From
        // behind, forward.
        let (pose, _) = flinching_walker(HEAD, Vec3::Z, 0.25, soon);
        let at = |(part, p): (usize, Vec3)| moved(&pose, part, p);
        assert!(at(crown).z > 0.06 && at(neck).z > 0.01 && at(neck).z < 0.6 * at(crown).z, "crown {} neck {}", at(crown), at(neck));
        assert!(feet.iter().all(|f| at(*f).length() < 0.01), "feet {} {}", at(feet[0]), at(feet[1]));
        let (pose, _) = flinching_walker(HEAD, Vec3::NEG_Z, 0.25, soon);
        assert!(moved(&pose, crown.0, crown.1).z < -0.06);
        // Harder, further (a harder hit than that, no further still).
        let (harder, _) = flinching_walker(HEAD, Vec3::Z, 0.6, soon);
        let (hardest, _) = flinching_walker(HEAD, Vec3::Z, 5.0, soon);
        let far = |pose: &[Transform]| moved(pose, crown.0, crown.1).z;
        assert!(far(&harder) > far(&pose).abs() * 1.3 && far(&hardest) < 1.0, "{} {} {}", far(&pose), far(&harder), far(&hardest));
        // Shot in the left arm from in front: that arm's swung back, and
        // the body turns that shoulder away; the other arm hardly moves.
        let (pose, _) = flinching_walker(ARMS[0], Vec3::Z, 0.25, soon);
        let at = |(part, p): (usize, Vec3)| moved(&pose, part, p);
        assert!(at(elbows[0]).z > 0.05 && at(elbows[1]).z.abs() < 0.5 * at(elbows[0]).z, "elbows {} {}", at(elbows[0]), at(elbows[1]));
        assert!(at(shoulders[0]).z > at(shoulders[1]).z + 0.005, "shoulders {} {}", at(shoulders[0]), at(shoulders[1]));
        // From the left (going +x): that arm's swung out to the right,
        // into the body.
        let (pose, _) = flinching_walker(ARMS[0], Vec3::X, 0.25, soon);
        assert!(moved(&pose, elbows[0].0, elbows[0].1).x > 0.03);
        // Shot in the right shin from in front: that foot's kicked back;
        // the other stays put and the head barely moves.
        let (pose, _) = flinching_walker(SHINS[1], Vec3::Z, 0.25, soon);
        let at = |(part, p): (usize, Vec3)| moved(&pose, part, p);
        assert!(at(feet[1]).z > 0.04 && at(feet[0]).length() < 0.01, "feet {} {}", at(feet[0]), at(feet[1]));
        assert!(at(crown).length() < 0.03, "crown {}", at(crown));
        // A second on, it stands as it did, done flinching.
        for (part, dir) in [(HEAD, Vec3::Z), (ARMS[0], Vec3::Z), (SHINS[1], Vec3::Z), (TORSO, Vec3::NEG_X)] {
            let (pose, f) = flinching_walker(part, dir, 1.0, 1.0);
            assert!(!f.on() && pose.iter().zip(&rest).all(|(a, b)| a.translation.distance(b.translation) < 1e-4 && a.rotation.angle_between(b.rotation) < 1e-3), "{part}");
        }
    }

    #[test]
    fn a_centipedes_segment_is_eased_round_an_edge_but_drawn_through_a_warp_at_once() {
        let (usual, keep_up) = (0.06, 0.18);
        // Going as it usually goes: drawn where it is.
        assert_eq!(lag(Vec3::ZERO, Vec3::X * 0.05, usual, keep_up), Some(Vec3::ZERO));
        // A jump of half a metre round an edge: most of it still to catch
        // up, behind it; less the frame after.
        let behind = lag(Vec3::ZERO, Vec3::X * 0.5, usual, keep_up).unwrap();
        assert!(behind.x < -0.3 && behind.x > -0.44, "{behind}");
        let then = lag(behind, Vec3::X * 0.05, usual, keep_up).unwrap();
        assert!(then.x < 0.0 && then.x > behind.x, "{then}");
        // Through a warp to an end 25 m off: there at once, with nothing
        // left over from before either.
        assert_eq!(lag(behind, Vec3::new(20.0, 0.0, 15.0), usual, keep_up), None);
        assert!(lag(Vec3::ZERO, Vec3::X * centipede::LEAP * 0.99, usual, keep_up).is_some());
    }

    #[test]
    fn a_centipede_flinches_at_the_segment_hit() {
        let mut rng = crate::maze::Rng::new(4);
        let mut b = Brain::new(Species::Centipede, Vec3::new(0.0, 0.85, 0.0), 1.0, &mut rng).with_length(9);
        // Laid out along +z.
        for (k, s) in b.segments.iter_mut().enumerate() {
            s.pos = Vec3::new(0.0, SEGMENT, k as f32 * crate::enemies::SPACING);
        }
        // Shot from its left through segment 4 (going +x).
        let at = b.segments[4].pos + Vec3::Y * 0.05;
        let mut f = Flinching::default();
        take_centipede_hits(&mut f, &b, &[Flinch { at, dir: Vec3::X, share: 0.3 }]);
        f.step(0.07);
        let shoved: Vec<f32> = f.shoves.iter().map(|s| s.off.x).collect();
        // That segment knocked aside most, those next to it less, those
        // further not at all; nothing knocked back or forward along it.
        assert!(shoved[4] > 0.04 && shoved[3] < shoved[4] && shoved[5] < shoved[4] && shoved[3] > 0.01, "{shoved:?}");
        assert!(shoved[..2].iter().chain(&shoved[7..]).all(|x| *x == 0.0), "{shoved:?}");
        assert!(f.shoves.iter().all(|s| s.off.z.abs() < 1e-6));
        // Hit above its middle: rolled away from it (about the way along).
        assert!(f.turns[4].off.z < -0.02 && f.turns.iter().enumerate().all(|(k, t)| k == 4 || t.off == Vec3::ZERO), "{:?}", f.turns[4]);
    }

    fn moving(pace: f32, phase: f32) -> Motion {
        Motion { phase, pace, air: 0.0, rising: 0.5, flying: false, time: 3.0 }
    }

    /// How much a closed mesh holds (m³).
    fn volume(shape: &Shape) -> f32 {
        shape.triangles().iter().map(|[a, b, c]| a.dot(b.cross(*c)) / 6.0).sum()
    }

    #[test]
    fn bodies_break_into_closed_pieces_that_make_up_the_whole() {
        let mut ball = Shape::default();
        ball.ball(Vec3::new(0.1, 0.2, 0.0), Vec3::new(0.4, 0.3, 0.35), 2, Color::WHITE);
        let whole = volume(&ball);
        let pieces = ball.shatter(7, 3, Color::BLACK);
        assert_eq!(pieces.len(), 7);
        let parts: Vec<f32> = pieces.iter().map(|(p, ..)| volume(p)).collect();
        // Each one closed (so it holds something) and the lot adding up.
        assert!(parts.iter().all(|v| *v > whole * 0.01), "{parts:?} of {whole}");
        let sum: f32 = parts.iter().sum();
        assert!((sum / whole - 1.0).abs() < 0.02, "{sum} of {whole}");
        // Each where it was in the whole, within its bounds.
        for (piece, middle, half) in &pieces {
            for [a, b, c] in piece.triangles() {
                for p in [a, b, c] {
                    assert!(((p - *middle).abs() - *half).max_element() < 1e-4);
                }
            }
        }
    }

    #[test]
    fn thrown_about_in_a_seat_hands_and_feet_stay_and_the_eyes_go_with_the_head() {
        use crate::vehicles::{Kind, Vehicle};
        let mut wrong = Vec::new();
        for kind in Kind::ALL {
            for (k, place) in kind.seats().iter().enumerate() {
                let seat = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY).seat_at(k);
                let root = place.hips - WALKER_JOINTS[walker::PELVIS].1;
                let parts = |seat: &crate::player::Seat| globals(&part_transforms(&seat_pose(seat)));
                let eyes = |seat: &crate::player::Seat| root + parts(seat)[walker::HEAD].transform_point(EYES_AT);
                // As far over as it goes each way (forward, back, either side).
                let (ahead, back, side) = kind.sways(k);
                for sway in [(-ahead, side), (-ahead, -side), (back, side), (back, -side)].map(|(x, y)| Vec2::new(x, y)) {
                    let label = format!("{kind:?} {} thrown {sway}", place.name);
                    let thrown_seat = crate::player::Seat { sway, ..seat };
                    let g = parts(&thrown_seat);
                    for side in 0..2 {
                        let (hand, foot) = (root + g[walker::FOREARMS[side]].transform_point(HAND), root + g[walker::SHINS[side]].transform_point(FOOT));
                        let (grip, pedal) = (place.hips + seat.reach[side], place.hips + seat.reach[2 + side]);
                        if hand.distance(grip) > 0.03 || foot.distance(pedal) > 0.03 {
                            wrong.push(format!("{label}: hand {side} at {hand}, not {grip}; foot at {foot}, not {pedal}"));
                        }
                    }
                    // (The eyes as the view has them; forward thrown forward,
                    // over to the side thrown over.)
                    let moved = eyes(&thrown_seat) - eyes(&seat);
                    let view = thrown(seat.lean, sway, seat.look);
                    if moved.distance(view) > 1e-4 || moved.z * sway.x < 0.0 || moved.x * sway.y > 0.0 {
                        wrong.push(format!("{label}: eyes moved {moved}, the view {view}"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn seated_hands_and_feet_reach_the_controls() {
        use crate::vehicles::{Kind, Vehicle};
        let mut wrong = Vec::new();
        for kind in Kind::ALL {
            // Every seat of it: the driver's hands on its controls, the
            // others' at rest.
            for (k, place) in kind.seats().iter().enumerate() {
                let label = format!("{kind:?} {}", place.name);
                let seat = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY).seat_at(k);
                let g = globals(&part_transforms(&seat_pose(&seat)));
                // The model's root, the pelvis at the hips: in the body's own
                // frame, which is the vehicle's but for a body turned round in
                // it (the seat's reach is in the body's).
                let root = place.hips - WALKER_JOINTS[walker::PELVIS].1;
                let at = |part: usize, p: Vec3| root + g[part].transform_point(p);
                // (Where the seat puts them: on the grips, the pedals or beside them.)
                for side in 0..2 {
                    let hand = at(walker::FOREARMS[side], HAND);
                    let foot = at(walker::SHINS[side], FOOT);
                    let (grip, pedal) = (place.hips + seat.reach[side], place.hips + seat.reach[2 + side]);
                    if hand.distance(grip) > 0.03 || foot.distance(pedal) > 0.03 {
                        wrong.push(format!("{label}: hand {side} at {hand}, not {grip}; foot at {foot}, not {pedal}"));
                    }
                    // Knees forward of the hips; elbows down, below the shoulders.
                    let (knee, elbow) = (at(walker::SHINS[side], Vec3::ZERO), at(walker::FOREARMS[side], Vec3::ZERO));
                    let shoulder = at(walker::ARMS[side], Vec3::ZERO);
                    if knee.z > place.hips.z || elbow.y > shoulder.y - 0.05 {
                        wrong.push(format!("{label}: knee {knee}, elbow {elbow} (shoulder {shoulder})"));
                    }
                }
                // (Here in the body's own frame, from its hips: the seat's
                // eye in the vehicle's, the body turned round in it.)
                let eye = at(walker::HEAD, EYES_AT);
                let seen = place.hips + Quat::from_rotation_y(-place.turned) * (place.eye - place.hips);
                let top = at(walker::HEAD, Vec3::new(0.0, 0.27, 0.0)).y + 0.25;
                eprintln!("{label}: eye {eye} (seat's {seen}), head top {top}");
                // The head (and its antenna, 0.16 above) under a roof.
                if kind == Kind::Sedan && place.row == 0 {
                    assert!(top + 0.16 < 1.78, "{label}: head through the roof: {top}");
                }
                if eye.distance(seen) > 0.06 {
                    wrong.push(format!("{label}: eye at {eye}, the camera at {seen}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn a_pecking_pigeon_reaches_the_ground_and_stands_on_its_feet() {
        use pigeon::*;
        // Bent right over, the head jabbed down: the beak's tip at the
        // ground the feet stand on (the root's the middle of its body as
        // tall as the player's, so the ground's that far under it).
        let ground = -(crate::player::HALF + crate::player::RADIUS);
        let mut local: Vec<Transform> = PIGEON_JOINTS.iter().map(|(_, at)| Transform::from_translation(*at)).collect();
        local[BODY].rotation = turn(-0.1 - LEAN, 0.0, 0.0);
        local[HEAD].rotation = turn(-JAB, 0.0, 0.0);
        let mut world: Vec<Transform> = Vec::new();
        for (k, (parent, _)) in PIGEON_JOINTS.iter().enumerate() {
            world.push(parent.map_or(local[k], |p| world[p].mul_transform(local[k])));
        }
        let tip = world[HEAD].transform_point(BEAK);
        assert!(tip.y > ground - 0.01 && tip.y < ground + 0.025, "the beak's tip {} m over the ground", tip.y - ground);
        for leg in LEGS {
            let sole = world[leg].transform_point(Vec3::new(0.0, -LEG, 0.0));
            assert!((sole.y - ground).abs() < 0.005, "a foot {} m off the ground", sole.y - ground);
        }
    }

    #[test]
    fn swimming_it_treads_water_upright_and_crawls_along_its_way() {
        use walker::*;
        // Treading: the arms out to the sides, the legs kicking in turn.
        let tread = swim_pose(0.25, 0.0);
        assert!(tread.turns[ARMS[0]].z < -0.8 && tread.turns[ARMS[1]].z > 0.8);
        assert!((tread.turns[THIGHS[0]].x - tread.turns[THIGHS[1]].x).abs() > 0.4);
        // The crawl: one arm stretched out ahead (past the head, as the
        // body lies) while the other's back at the hip; half a stroke on,
        // the other way round.
        for (phase, ahead) in [(0.25, 0), (0.75, 1)] {
            let g = globals(&part_transforms(&swim_pose(phase, 1.0)));
            let hand = |side: usize| g[FOREARMS[side]].transform_point(HAND);
            let head = g[HEAD].transform_point(Vec3::new(0.0, 0.27, 0.0));
            assert!(hand(ahead).y > head.y + 0.1 && hand(1 - ahead).y < g[TORSO].translation.y + 0.2, "phase {phase}: hands at {} and {}, the head at {head}", hand(0), hand(1));
        }
        // The legs kick in turn, treading and in the crawl: one's forward
        // of where it kicks about while the other's behind it, all the way
        // through the stroke (but as they pass).
        for going in [0.0, 1.0] {
            let thighs = |phase: f32| THIGHS.map(|k| swim_pose(phase, going).turns[k].x);
            let middle = (0..100).map(|k| thighs(k as f32 / 100.0)[0]).sum::<f32>() / 100.0;
            let (mut apart, mut opposed) = (0.0f32, 0);
            for k in 0..100 {
                let [l, r] = thighs(k as f32 / 100.0);
                apart = apart.max((l - r).abs());
                opposed += ((l - middle) * (r - middle) <= 1e-4) as usize;
            }
            assert!(apart > 0.4 && opposed == 100, "going {going}: the thighs {apart} rad apart at the most, opposed {opposed}% of the stroke");
        }
        // Nothing jumps as the stroke comes round, or goes on, however far
        // between treading and the crawl.
        for going in [0.0, 0.4, 1.0] {
            for k in 0..100 {
                let (a, b) = (swim_pose(k as f32 / 100.0, going), swim_pose(((k + 1) % 100) as f32 / 100.0, going));
                let step = a.turns.iter().zip(&b.turns).map(|(a, b)| (*a - *b).abs().max_element()).fold(0.0, f32::max);
                assert!(step < 0.12 && a.turns.iter().all(|t| t.is_finite()), "going {going}, {k}%: a joint turned {step} in a hundredth of a stroke");
            }
        }
        // How it lies: upright still, or going straight up or down, or
        // backwards; over along the level going ahead (no further than the
        // surface lets it); head first going down ahead; less going up.
        let ahead = Vec3::NEG_Z;
        let lie = |x: f32, y: f32, most: f32| swim_lie(Vec3::new(0.0, y, -x), ahead, most);
        assert_eq!((lie(0.0, 0.0, 2.4), lie(0.0, 3.0, 2.4), lie(0.0, -3.0, 2.4), lie(-3.0, 0.0, 2.4)), (0.0, 0.0, 0.0, 0.0));
        assert!((lie(3.5, 0.0, 2.4) - FRAC_PI_2).abs() < 1e-3 && (lie(3.5, 0.0, SWIM_LIE.0) - SWIM_LIE.0).abs() < 1e-3);
        assert!(lie(2.5, -2.5, 2.4) > 2.2 && lie(2.5, 2.5, 2.4) < 0.9 && lie(1.0, 0.0, 2.4) < lie(2.0, 0.0, 2.4));
    }

    #[test]
    fn the_body_is_laid_along_its_way_in_the_water() {
        // Swimming ahead under the surface, the player's body (seen from
        // outside) comes to lie along its way, about its middle; back on
        // its feet, it stands up again.
        use bevy::ecs::system::RunSystemOnce;
        let mut w = World::new();
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(Assets::<StandardMaterial>::default());
        w.run_system_once(load).unwrap();
        w.run_system_once(spawn_avatar).unwrap();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings { weapon: Weapon::Empty, ..default() });
        let mut player = Player::default();
        (player.pos, player.vel, player.swimming, player.third_person, player.boom) = (Vec3::new(0.0, -3.0, 0.0), Vec3::NEG_Z * 3.5, true, true, 3.0);
        w.insert_resource(player);
        w.insert_resource(Combat::default());
        w.insert_resource(Quiver::default());
        w.insert_resource(PlayerEnergy::default());
        w.insert_resource(Grip::default());
        w.insert_resource(Swing::default());
        w.insert_resource(sword::Edge::default());
        w.insert_resource(Bow::default());
        w.insert_resource(crate::chain::Chain::default());
        w.insert_resource(crate::tools::Tools::default());
        w.insert_resource(AvatarHand::default());
        w.insert_resource(Onlookers::default());
        w.insert_resource(crate::combat::Arsenal::default());
        let mut world = CollisionWorld::new(Vec::new(), 2.0);
        world.water = 0.0;
        w.insert_resource(world);
        w.insert_resource(crate::props::Props::default());
        w.insert_resource(crate::ragdoll::Ragdolls::default());
        w.insert_resource(Gibs::default());
        let root = |w: &mut World| {
            let mut q = w.query_filtered::<&Transform, With<Avatar>>();
            *q.single(w).unwrap()
        };
        for _ in 0..90 {
            w.run_system_once(animate_avatar).unwrap();
        }
        let lying = root(&mut w);
        let head = lying.rotation * Vec3::Y;
        assert!(head.z < -0.95 && head.y.abs() < 0.2 && lying.translation.distance(Vec3::new(0.0, -3.0, 0.0)) < 0.05, "head towards {head}, at {}", lying.translation);
        {
            let mut p = w.resource_mut::<Player>();
            (p.pos, p.vel, p.swimming, p.grounded) = (Vec3::new(0.0, FLOOR, 0.0), Vec3::ZERO, false, true);
        }
        for _ in 0..90 {
            w.run_system_once(animate_avatar).unwrap();
        }
        let standing = root(&mut w);
        assert!((standing.rotation * Vec3::Y).y > 0.999 && standing.translation.distance(Vec3::new(0.0, FLOOR, 0.0)) < 0.01, "{standing:?}");
    }

    #[test]
    fn crouched_it_stands_on_its_feet_as_tall_as_the_body_is() {
        use crate::player::CROUCH;
        // However far down, standing still or shuffling along: its feet on
        // the floor (the lower one just touching it), nothing under it.
        for k in 0..=10 {
            let c = k as f32 / 10.0;
            for pace in [0.0, 0.8, 1.5] {
                for phase in 0..8 {
                    let pose = crouched(body_pose(&moving(pace, phase as f32 / 8.0)), c);
                    let feet = soles(&pose);
                    let low = feet[0].min(feet[1]);
                    assert!(low.abs() < 2e-3 && pose.rise.is_finite(), "crouched {c} at pace {pace}, phase {phase}/8: the lower foot {low:.3} m off the floor");
                }
            }
        }
        // Not crouched, it's as it was; a running step keeps its height over
        // the floor as it starts to crouch.
        let running = body_pose(&moving(6.0, 0.25));
        assert!(soles(&running)[0].min(soles(&running)[1]) > 0.05);
        assert_eq!(crouched(running, 0.0).rise, running.rise);
        assert!((crouched(running, 0.02).rise - running.rise).abs() < 0.02);
        // Right down: the eyes where the view's from, crouched (the body
        // twice [`CROUCH`] shorter), and the head under what the body fits
        // under; halfway, halfway (near enough).
        for (c, slack) in [(1.0, 0.04), (0.5, 0.12), (0.0, 0.04)] {
            let g = globals(&part_transforms(&crouched(body_pose(&moving(0.0, 0.0)), c)));
            let eye = g[walker::HEAD].transform_point(Vec3::new(0.0, 0.3, -0.215));
            let top = g[walker::HEAD].transform_point(Vec3::new(0.0, 0.27, 0.0)).y + 0.25 + FLOOR;
            let (view, tall) = (EYE + FLOOR - 2.0 * CROUCH * c, 2.0 * FLOOR - 2.0 * CROUCH * c);
            assert!((eye.y + FLOOR - view).abs() < slack, "crouched {c}: the eyes {:.3} m up, the view {view:.3}", eye.y + FLOOR);
            assert!(top < tall + slack, "crouched {c}: the head's top {top:.3} m up, the body {tall:.3} tall");
            // (And not far out in front of where the body is.)
            assert!(eye.z > -0.3, "crouched {c}: the eyes {:.2} m out in front", -eye.z);
        }
    }

    #[test]
    fn gaits_blend_with_pace() {
        let mut last = [1.0, 0.0, 0.0];
        for k in 0..=120 {
            let pace = k as f32 * 0.1;
            let w = gait_weights(pace);
            assert!(w.iter().all(|w| (0.0..=1.0).contains(w)) && (w.iter().sum::<f32>() - 1.0).abs() < 1e-5, "{pace}: {w:?}");
            // Less standing and more running the faster it goes.
            assert!(w[0] <= last[0] && w[2] >= last[2], "{pace}: {w:?} after {last:?}");
            last = w;
            // Steps come quicker as it speeds up, but not madly so.
            let cadence = pace / stride(pace);
            assert!((0.0..3.0).contains(&cadence), "{pace}: {cadence} strides a second");
        }
        assert_eq!(gait_weights(0.0), [1.0, 0.0, 0.0]);
        assert_eq!(gait_weights(1.5)[2], 0.0);
        assert_eq!(gait_weights(5.0), [0.0, 0.0, 1.0]);
    }

    #[test]
    fn feet_stay_on_the_floor() {
        // Standing and walking, there's always a foot on the floor and none
        // in it. Running, it leaves the floor between steps and lands on it.
        for pace in [0.0, 0.4, 1.0, 1.6, 2.4, 3.0, 5.0, 9.0] {
            let mut lowest = (f32::INFINITY, f32::NEG_INFINITY);
            for k in 0..100 {
                let feet = soles(&body_pose(&moving(pace, k as f32 / 100.0)));
                let low = feet[0].min(feet[1]);
                lowest = (lowest.0.min(low), lowest.1.max(low));
                assert!(low > -0.04, "pace {pace} phase {k}%: a foot {:.3} m into the floor", -low);
            }
            let flight = if pace >= 3.0 { 0.15 } else { 0.04 };
            assert!(lowest.0 < 0.03, "pace {pace}: never touches the floor ({:.3} m above)", lowest.0);
            assert!(lowest.1 < flight, "pace {pace}: both feet {:.3} m up", lowest.1);
        }
    }

    #[test]
    fn poses_hold_together() {
        for flying in [false, true] {
            for k in 0..200 {
                let x = k as f32 * 0.37;
                let (air, rising) = ((x * 0.3).fract(), (x * 0.7).fract());
                let m = Motion { phase: x.fract(), pace: x % 11.0, air, rising, flying, time: x };
                let pose = body_pose(&m).mix(&ride_pose(x, rising, air, 1.0 - air), (x * 0.9).fract());
                let pose = pose.mix(&dash_pose((x * 1.3).fract()), (x * 0.1).fract());
                assert!(pose.turns.iter().all(|t| t.is_finite()) && pose.rise.is_finite() && pose.back.is_finite());
                // The body stays roughly where the capsule is.
                assert!((-0.2..0.15).contains(&pose.rise), "{:?}: rise {}", (m.pace, m.air), pose.rise);
                assert!((0.0..0.35).contains(&pose.back), "{:?}: back {}", (m.pace, m.air), pose.back);
            }
        }
    }

    #[test]
    fn riding_stands_on_the_board() {
        // Both feet flat on the deck (side-on, so one each side of the
        // middle along the board, and in the middle across it), however it
        // crouches and wherever it looks.
        for k in 0..=20 {
            let crouch = k as f32 / 20.0;
            for (air, ahead) in [(0.0, 1.0), (1.0, 1.0), (0.0, 0.0), (0.5, 0.3)] {
                let pose = ride_pose(k as f32 * 0.3, crouch, air, ahead);
                let label = format!("crouch {crouch:.2} air {air} ahead {ahead}");
                let [l, r] = soles(&pose);
                assert!(l.abs() < 0.015 && r.abs() < 0.015, "{label}: feet {l:.3} and {r:.3} off the deck");
                let g = globals(&part_transforms(&pose));
                let [l, r] = walker::SHINS.map(|k| g[k].transform_point(FOOT));
                assert!((0.15..0.5).contains(&r.x) && (-0.5..-0.15).contains(&l.x), "{label}: feet at {l} and {r}");
                assert!(l.z.abs() < 0.05 && r.z.abs() < 0.05, "{label}: feet at {l} and {r}, off the middle");
                for k in walker::SHINS {
                    let tilt = (g[k].rotation * Vec3::Y).angle_between(Vec3::Y).to_degrees();
                    assert!(tilt < 1.0, "{label}: a foot tilted {tilt:.1}°");
                }
            }
        }
    }

    #[test]
    fn the_body_holds_its_gun_out_at_the_target() {
        // In third person a shot's line starts at the muzzle of the gun the
        // body holds up: at arm's length out from the shoulder, towards the
        // target, wherever that is.
        let mut player = Player::default();
        (player.pos, player.heading, player.third_person) = (Vec3::new(1.0, FLOOR, 2.0), 0.4, true);
        // (Standing, then crouched right down: as much lower as its eyes.)
        for crouch in [0.0, crate::player::CROUCH] {
            (player.crouch, player.pos.y) = (crouch, FLOOR - crouch);
            let shoulder = player.eye() + Quat::from_rotation_y(0.4) * Vec3::new(0.09, -0.4, 0.0);
            for target in [Vec3::new(-3.0, 1.5, -8.0), Vec3::new(5.0, 6.0, -4.0), Vec3::new(0.0, 0.0, -3.0)] {
                let muzzle = avatar_muzzle(&player, target, Weapon::Gun);
                let reach = muzzle - shoulder;
                assert!((0.6..1.0).contains(&reach.length()), "{target}: muzzle {:.2} m from the shoulder", reach.length());
                let towards = reach.normalize().dot((target - shoulder).normalize());
                assert!(towards > 0.85, "{target}: muzzle at {muzzle}, not out towards it ({towards:.2})");
            }
        }
    }

    #[test]
    fn the_gun_arm_points_where_it_aims() {
        for aim in [Vec3::NEG_Z, Vec3::new(0.6, 0.3, -1.0), Vec3::new(-0.8, -0.4, -0.5), Vec3::new(1.0, 0.0, 0.2)] {
            let aim = aim.normalize();
            for pace in [0.0, 1.5, 6.0] {
                let mut local = part_transforms(&body_pose(&moving(pace, 0.3)));
                aim_arm(&mut local, aim, 1.0);
                let forearm = globals(&local)[walker::FOREARMS[1]].rotation;
                let off = (forearm * Vec3::NEG_Y).angle_between(aim).to_degrees();
                assert!(off < 1.0, "aiming {aim} at pace {pace}: the forearm is {off:.1}° off");
                // The top of the gun is up, as far as it can be.
                let top = forearm * Vec3::NEG_Z;
                assert!(top.y > 0.99 * (1.0 - aim.y * aim.y).sqrt(), "aiming {aim} at pace {pace}: gun top {top}");
            }
        }
    }

    #[test]
    fn with_no_gravity_the_bodys_lean_is_still_a_number() {
        // The body leans by how hard it turns and crouches by how hard it's pushed up, each over gravity: with
        // gravity set to none and the body standing still that was nought over nought. The lean it eases to
        // stayed not a number from then on (gravity put back or not), and with it every part of the body, so
        // that whoever was knocked off their feet lay down as a ragdoll that was nowhere, and was nowhere too.
        assert_eq!(in_gees(0.0, 0.0), 0.0);
        assert!(in_gees(3.0, 0.0) > 1.0 && in_gees(-3.0, 0.0) < -1.0);
        // With any gravity there is, it's as it was.
        for g in [0.5, 9.8, 22.0, 60.0] {
            assert_eq!(in_gees(3.0, g), 3.0 / g);
        }
    }
}
