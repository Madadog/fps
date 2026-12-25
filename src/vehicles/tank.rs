//! The tank: what it looks like (built as the other vehicles are: see
//! [`super::shapes`]), where its turret, its gun and its hatch turn, how its
//! tracks are laid round its wheels, and how its gun's laid on what it's
//! aimed at. (How it drives is in [`Vehicle`], with the rest; how its guns
//! are worked, in [`gunnery`].)

use super::*;

/// What the turret turns about: the middle of its ring, on the deck of the
/// hull; and where its gun's hinged in its front.
pub(super) const RING: Vec3 = Vec3::new(0.0, 1.42, 0.15);
pub(super) const TRUNNION: Vec3 = Vec3::new(0.0, 1.64, -0.62);
/// The muzzles of the machine gun beside its gun, and of the gun.
pub(super) const MUZZLES: [Vec3; 2] = [Vec3::new(0.2, 1.64, -1.22), Vec3::new(0.0, 1.64, -3.36)];
/// How far past its muzzle what a gun fires starts (m): clear of its own
/// barrel, which it'd otherwise go off on (that's met where it was a step
/// ago, and as if it lay level: [`Ride::shell`]). And nearer than how far
/// off its muzzle (m) the machine gun's only fired straight along the
/// cannon, not at what's aimed at: from beside it, that'd be into it.
pub(super) const PAST_MUZZLE: f32 = 0.3;
pub(super) const BESIDE: f32 = 5.0;
/// How its turret's turned: how far down and up its gun goes (rad), how
/// fast it comes round, and how fast the gun's raised or lowered (rad/s).
pub(super) const LAYING: (f32, f32, f32, f32) = (-0.15, 0.45, 1.2, 0.7);
/// The hatch in the turret's roof: its hinge, behind it, how far back it
/// goes (rad), and how long that takes (s).
pub(super) const LID: Vec3 = Vec3::new(0.0, 2.2, 0.53);
pub(super) const LID_BACK: f32 = 1.9;
pub(super) const HATCH_TIME: f32 = 0.3;
/// Where the tillers stand on the floor (left, right).
pub(super) const TILLERS: [Vec3; 2] = [Vec3::new(-0.2, 0.84, -0.24), Vec3::new(0.2, 0.84, -0.24)];
/// The headlights' bulbs, and the exhausts, either side of the tail (where
/// each pipe comes out and where it ends).
pub(super) const TANK_LAMPS: [Vec3; 2] = [Vec3::new(-1.08, 1.3, -2.2), Vec3::new(1.08, 1.3, -2.2)];
pub(super) const TANK_PIPES: [(Vec3, Vec3); 2] =
    [(Vec3::new(-0.72, 1.28, 2.48), Vec3::new(-0.72, 1.58, 2.54)), (Vec3::new(0.72, 1.28, 2.48), Vec3::new(0.72, 1.58, 2.54))];
/// How much bigger its gun's flash is than the machine gun's.
pub(super) const CANNON_FLASH: f32 = 4.0;

/// The wheel at either end of a track, off the ground, that it turns back
/// round: how high, how far ahead or behind, and how big (to the inside of
/// the track).
pub(super) const SPROCKET: (f32, f32, f32) = (0.78, 2.2, 0.25);
/// The first of the pair of road wheels in the middle (the left one): each
/// turns as its track runs, all its side's do.
pub(super) const MIDDLE: usize = 4;
/// A track: how thick it is, how many links go round, and how far it hangs
/// down between the wheels at its ends (m).
const THICK: f32 = 0.05;
const LINKS: usize = 48;
const SAG: f32 = 0.05;
/// How far apart its links are as it stands (m).
const PITCH: f32 = 0.2275;

/// The middle of the wheel at an end of a track: `k` 0 the left's in
/// front, 1 the right's, 2 and 3 those behind.
pub(super) fn sprocket(k: usize) -> Vec3 {
    let (y, z, _) = SPROCKET;
    Vec3::new(TANK.wheels[k % 2].0, y, if k < 2 { -z } else { z })
}

/// The way round a track (z, y), the left one (`side` 0) or the right: over
/// the top from the back to the front, round the wheel there, under the
/// road wheels as they're sprung now, and up round the wheel at the back.
fn way_round(v: &Vehicle, side: usize) -> Vec<Vec2> {
    let flat = |p: Vec3| Vec2::new(p.z, p.y);
    let end = |k: usize| (flat(sprocket(k + side)), SPROCKET.2 + THICK * 0.5);
    let mut round = vec![end(2), end(0)];
    round.extend((side..TANK.wheels.len()).step_by(2).map(|k| (flat(v.hub(k)), TANK.wheel.0 - THICK * 0.5)));
    // Which way out from each to where it leaves it for the next: the
    // straights touch both.
    let n = round.len();
    let leave: Vec<Vec2> = (0..n)
        .map(|k| {
            let ((a, ra), (b, rb)) = (round[k], round[(k + 1) % n]);
            let along = (b - a).normalize_or(Vec2::NEG_X);
            let lean = ((ra - rb) / a.distance(b).max(1e-3)).clamp(-1.0, 1.0);
            along * lean + Vec2::new(along.y, -along.x) * (1.0 - lean * lean).sqrt()
        })
        .collect();
    let mut way = Vec::with_capacity(48);
    for k in 0..n {
        let ((at, r), from, to) = (round[k], leave[(k + n - 1) % n], leave[k]);
        let turn = from.angle_to(to);
        // (Under a wheel pushed up over those either side of it, straight
        // on past.)
        let steps = (turn.max(0.0) / 0.3).ceil().max(1.0) as usize;
        way.extend((0..=steps).map(|j| at + Vec2::from_angle(turn * j as f32 / steps as f32).rotate(from) * r));
        if k == 0 {
            let (a, b) = (at + to * r, round[1].0 + to * round[1].1);
            way.extend((1..8).map(|j| {
                let t = j as f32 / 8.0;
                a.lerp(b, t) - Vec2::Y * (SAG * 4.0 * t * (1.0 - t))
            }));
        }
    }
    way
}

/// Where each link of `v`'s tracks is (in its frame), the left one's and
/// then the right's, as far round as its wheels have turned: none for what
/// has no tracks.
pub(super) fn belts(v: &Vehicle) -> Vec<Transform> {
    if !v.kind.tracked() {
        return Vec::new();
    }
    let mut links = Vec::with_capacity(2 * LINKS);
    for side in 0..2 {
        let way = way_round(v, side);
        // How far along each corner of it is, and all the way round.
        let mut far = Vec::with_capacity(way.len() + 1);
        far.push(0.0);
        for k in 0..way.len() {
            far.push(far[k] + way[k].distance(way[(k + 1) % way.len()]));
        }
        let whole = far[way.len()];
        let at = |s: f32| {
            let s = s.rem_euclid(whole);
            let k = far.partition_point(|&f| f <= s).clamp(1, way.len()) - 1;
            way[k].lerp(way[(k + 1) % way.len()], (s - far[k]) / (far[k + 1] - far[k]).max(1e-6))
        };
        let pitch = whole / LINKS as f32;
        // (A link further on's the same as this one: how far between them.)
        let on = (v.rolled[MIDDLE + side] * TANK.wheel.0 / PITCH).rem_euclid(1.0);
        let x = TANK.wheels[side].0;
        links.extend((0..LINKS).map(|k| {
            let s = (k as f32 + on) * pitch;
            let (a, b) = (at(s - pitch * 0.5), at(s + pitch * 0.5));
            let (mid, along) = ((a + b) * 0.5, b - a);
            Transform::from_xyz(x, mid.y, mid.x).with_rotation(Quat::from_rotation_x(along.y.atan2(-along.x)))
        }));
    }
    links
}

/// How `v`'s guns have to be turned ([`Vehicle::aim`]) for what's thrown
/// from them at `want` (which way, in the world), as far as they go.
pub(super) fn lay(v: &Vehicle, want: Vec3) -> Vec2 {
    let d = v.shown().inverse() * want;
    let yaw = (-d.x).atan2(-d.z);
    // (Not so far down over the engine, behind.)
    let low = LAYING.0 * (0.65 + 0.35 * yaw.cos());
    Vec2::new(yaw, d.y.atan2(d.xz().length()).clamp(low, LAYING.1))
}

/// Which way to fire a shell from `from`, falling as `fall` pulls it
/// (m/s²), for it to come down on `at`: a little over it, the more the
/// further off.
pub(super) fn over(from: Vec3, at: Vec3, fall: Vec3) -> Vec3 {
    let speed = crate::explosives::CANNON.0;
    let mut way = at - from;
    for _ in 0..3 {
        let time = way.length() / speed;
        way = at - from - fall * (0.5 * time * time);
    }
    way.normalize_or_zero()
}

/// A link of its tracks, its outside up, running along z: a shoe with a
/// pair of bars across it to bite, a horn on its inside that runs between
/// the wheels' halves, a pin at its end.
pub(super) fn track_link() -> Shape {
    let mut s = Shape::default();
    let steel = srgb(58, 56, 54);
    let (w, h) = (TANK.wheel.1 * 0.5, THICK * 0.5);
    s.cuboid(Vec3::ZERO, Vec3::new(w, h * 0.6, PITCH * 0.44), Quat::IDENTITY, steel);
    for z in [-0.25f32, 0.25] {
        s.cuboid(Vec3::new(0.0, h * 0.8, z * PITCH), Vec3::new(w * 0.97, h * 0.35, 0.018), Quat::IDENTITY, srgb(82, 78, 72));
    }
    s.cuboid(Vec3::new(0.0, -h - 0.02, 0.0), Vec3::new(0.018, 0.03, 0.04), Quat::IDENTITY, steel);
    let pin = Vec3::new(w + 0.008, 0.0, PITCH * 0.5);
    s.tube(Vec3::new(-pin.x, 0.0, pin.z), pin, (h * 0.5, h * 0.5), 5, c(TRIM));
    s
}

/// A road wheel (its axle along x) and its hub: two rubber-tyred discs
/// with a gap between them for the tracks' horns; what comes off is the
/// dished steel plate over the outer one's middle, bolted round its boss.
pub(super) fn road_wheel() -> (Shape, Shape) {
    let (mut tyre, mut rim) = (Shape::default(), Shape::default());
    let r = TANK.wheel.0 - THICK;
    let (h, bore) = (0.17, r * 0.8);
    let rubber = c((30, 30, 32));
    let steel = srgb(84, 88, 70);
    let outline = [
        (-h, 0.0), (-h, bore), (-h, r - 0.012), (-h + 0.012, r), (-0.047, r), (-0.035, r - 0.012), (-0.035, 0.1),
        (0.035, 0.1), (0.035, r - 0.012), (0.047, r), (h - 0.012, r), (h, r - 0.012), (h, bore), (h - 0.03, bore), (h - 0.03, 0.0),
    ];
    lathe(&mut tyre, Vec3::ZERO, &outline, 18, |k| if matches!(k, 1..=4 | 8..=12) { rubber } else { steel });
    let face = [(h - 0.028, 0.0), (h - 0.028, bore - 0.002), (h + 0.004, bore - 0.002), (h + 0.004, bore - 0.02), (h - 0.022, bore - 0.05), (h - 0.022, 0.1), (h + 0.02, 0.085), (h + 0.02, 0.0)];
    lathe(&mut rim, Vec3::ZERO, &face, 18, |_| steel);
    for k in 0..8 {
        let a = TAU * k as f32 / 8.0;
        let at = |x: f32, r: f32| Vec3::new(x, r * a.cos(), r * a.sin());
        rim.tube(at(h - 0.022, 0.14), at(h - 0.01, 0.14), (0.012, 0.012), 6, c(DARK));
        if k % 2 == 0 {
            rim.tube(at(h + 0.02, 0.05), at(h + 0.026, 0.05), (0.01, 0.01), 5, c(METAL));
        }
    }
    (tyre, rim)
}

/// The wheel at an end of a track (about its pivot at `at`, on `side`): two
/// discs, holes through them so it's seen to turn; the one that drives it,
/// behind, toothed.
fn end_wheel(s: &mut Shape, at: Vec3, side: f32, toothed: bool) {
    let r = SPROCKET.2;
    let steel = srgb(84, 88, 70);
    for x in [-0.12f32, 0.12] {
        let rim = if toothed { r - 0.03 } else { r - 0.004 };
        s.tube(at + Vec3::X * (x - 0.03), at + Vec3::X * (x + 0.03), (rim, rim), 16, steel);
        for k in (0..12).filter(|_| toothed) {
            let turn = Quat::from_rotation_x(TAU * k as f32 / 12.0);
            s.cuboid(at + turn * Vec3::new(x, r - 0.01, 0.0), Vec3::new(0.02, 0.035, 0.022), turn, c(TRIM));
        }
    }
    s.tube(at - Vec3::X * 0.09, at + Vec3::X * 0.09, (0.1, 0.1), 10, c(DARK));
    let face = at + Vec3::X * (0.15 * side);
    s.tube(face, face + Vec3::X * (0.03 * side), (0.08, 0.06), 10, c(TRIM));
    for k in 0..6 {
        let turn = Quat::from_rotation_x(TAU * k as f32 / 6.0);
        let hole = face + turn * Vec3::Y * 0.145;
        s.tube(hole, hole + Vec3::X * (0.002 * side), (0.032, 0.032), 8, c((18, 18, 20)));
    }
}

/// The turret's outline round its ring (x, z), going round it: where it
/// sits on the hull and at its roof, and how high each is. Broad in front,
/// its sides cut back.
const TURRET: ([Vec2; 8], [Vec2; 8], (f32, f32)) = (
    [
        Vec2::new(0.46, -0.96), Vec2::new(0.8, -0.44), Vec2::new(0.82, 0.38), Vec2::new(0.58, 0.92),
        Vec2::new(-0.58, 0.92), Vec2::new(-0.82, 0.38), Vec2::new(-0.8, -0.44), Vec2::new(-0.46, -0.96),
    ],
    [
        Vec2::new(0.38, -0.66), Vec2::new(0.58, -0.34), Vec2::new(0.6, 0.34), Vec2::new(0.44, 0.7),
        Vec2::new(-0.44, 0.7), Vec2::new(-0.6, 0.34), Vec2::new(-0.58, -0.34), Vec2::new(-0.38, -0.66),
    ],
    (1.46, 2.06),
);
/// How wide the ring is that it stands in, open into the hull; and the
/// hatch, inside its rim, and how high that stands.
const WELL: f32 = 0.7;
const HATCHWAY: (f32, f32, f32) = (0.33, 0.39, 2.17);
/// How high its walls are lined inside: over that, whoever's in it sees
/// out.
const LINED: f32 = 1.7;

/// A level plate, `outline` (x, z) round `at`, with a round hole `r` in
/// radius through it at `at`, facing up (`up` 1) or down (-1).
fn collar(s: &mut Shape, outline: &[Vec2], at: Vec3, r: f32, up: f32, color: Color) {
    // Round it by the corners, and by enough between for the hole.
    let mut round: Vec<f32> = outline.iter().map(|p| p.to_angle()).collect();
    for k in 0..20 {
        let a = -PI + TAU * (k as f32 + 0.5) / 20.0;
        if round.iter().all(|b| (a - b).abs() > 0.06) {
            round.push(a);
        }
    }
    round.sort_by(f32::total_cmp);
    let edge = |a: f32| {
        let d = Vec2::from_angle(a);
        let reach = (0..outline.len()).filter_map(|k| {
            let (p, q) = (outline[k], outline[(k + 1) % outline.len()]);
            let out = (q - p).perp().normalize_or_zero();
            let (off, along) = (out.dot(p), out.dot(d));
            (off * along > 1e-6).then_some(off / along)
        });
        d * reach.fold(f32::INFINITY, f32::min)
    };
    let place = |p: Vec2| at + Vec3::new(p.x, 0.0, p.y);
    for k in 0..round.len() {
        let (a, b) = (round[k], round[(k + 1) % round.len()]);
        let q = [Vec2::from_angle(a) * r, edge(a), edge(b), Vec2::from_angle(b) * r].map(place);
        s.quad(q, at - Vec3::Y * up, color);
    }
}

/// [`lathe`], stood up: turned about the upright line through `at`,
/// `profile` as (how high, how far out), the outside on its left going up.
fn turned_up(s: &mut Shape, at: Vec3, profile: &[(f32, f32)], sides: usize, color: Color) {
    let mut shape = Shape::default();
    lathe(&mut shape, Vec3::ZERO, profile, sides, |_| color);
    s.append(shape.turned(Quat::from_rotation_z(FRAC_PI_2)).moved(at));
}

/// The tank: a low hull between its tracks, sloped in front, broadening out
/// over them; guards along over those; its engine behind under grilles. On
/// the hull a turret with sloped sides, turning on its ring, a long gun in
/// its front with a machine gun beside it, and a hatch in its roof, by
/// which its driver gets in and sits up under it: lined inside as high as
/// their shoulders, clear to see out of over that (it's only from outside
/// that its armour's in the way). Its road wheels and tracks are made
/// apart ([`road_wheel`], [`track_link`]).
pub(super) fn tank() -> Vec<Part> {
    let mut m = Model::default();
    let [mut body, mut paint, glass, lamps] = [(); 4].map(|_| Shape::default());
    let w = Color::WHITE;
    let v = Vec3::new;
    // The hull between its tracks: its outline from the side (z, y), the
    // belly first, then up the nose and back along the deck.
    let tub = [(-1.75, 0.44), (-2.36, 0.86), (-2.32, 1.0), (-1.42, 1.42), (2.42, 1.14), (2.3, 0.7), (1.9, 0.44)];
    let middle = v(0.0, 0.9, 0.0);
    for k in (0..tub.len()).filter(|k| *k != 3) {
        let ((z0, y0), (z1, y1)) = (tub[k], tub[(k + 1) % tub.len()]);
        paint.quad([v(-0.84, y0, z0), v(0.84, y0, z0), v(0.84, y1, z1), v(-0.84, y1, z1)], middle, w);
    }
    for x in [-0.84f32, 0.84] {
        let at = |k: usize| v(x, tub[k].1, tub[k].0);
        for k in 1..tub.len() - 1 {
            paint.tri(at(0), at(k), at(k + 1), middle, w);
        }
    }
    // Over its tracks: its sides leaning in to the deck, the turret's well
    // through that; the guards, bent down at either end.
    let deck = [Vec2::new(1.2, -1.57), Vec2::new(1.2, 2.17), Vec2::new(-1.2, 2.17), Vec2::new(-1.2, -1.57)];
    collar(&mut paint, &deck, RING, WELL, 1.0, w);
    paint.quad([v(-1.3, 1.14, 2.42), v(1.3, 1.14, 2.42), v(1.2, 1.42, 2.32), v(-1.2, 1.42, 2.32)], middle, w);
    for side in [-1.0f32, 1.0] {
        let x = |x: f32| x * side;
        paint.quad([v(x(1.3), 1.14, -1.6), v(x(1.3), 1.14, 2.42), v(x(1.2), 1.42, 2.32), v(x(1.2), 1.42, -1.42)], middle, w);
        paint.quad([v(x(0.84), 1.14, -1.6), v(x(1.3), 1.14, -1.6), v(x(1.2), 1.42, -1.42), v(x(0.84), 1.42, -1.42)], middle, w);
        slab(&mut paint, span(x(0.84), x(1.32)), (1.1, 1.14), (-2.36, 2.42), w);
        for (from, to) in [(-2.36, -2.6), (2.42, 2.62)] {
            let flap = [(from, 1.14), (to, 1.0), (to, 0.96), (from, 1.1)].map(|(z, y)| v(x(0.84), y, z));
            prism(&mut paint, &flap, Vec3::X * x(0.48), w);
        }
    }
    hull_fittings(&mut m, &mut body, &mut paint);
    // Inside: the floor under the turret, a wall round it up to the ring,
    // the seat, and a tiller for each track.
    let steel = c((64, 62, 62));
    turned_up(&mut body, v(RING.x, 0.0, RING.z), &[(1.44, WELL - 0.01), (TANK.floor, WELL - 0.01), (TANK.floor, 0.0)], 16, steel);
    let hips = TANK.hips;
    slab(&mut body, (-0.18, 0.18), (hips.y - 0.2, hips.y - 0.12), (hips.z - 0.16, hips.z + 0.2), c(SEAT));
    slab(&mut body, (-0.05, 0.05), (TANK.floor + 0.002, hips.y - 0.2), (hips.z - 0.03, hips.z + 0.07), c(DARK));
    for (k, foot) in TILLERS.into_iter().enumerate() {
        let tiller = &mut m.part(Role::Stick(k), foot)[BODY];
        tiller.tube(foot - Vec3::Y * 0.06, TANK.grips[k] - Vec3::Y * 0.05, (0.018, 0.014), 6, c(TRIM));
        tiller.tube(TANK.grips[k] - Vec3::Y * 0.05, TANK.grips[k] + Vec3::Y * 0.06, (0.022, 0.022), 7, c((24, 24, 26)));
    }
    for k in 0..4 {
        end_wheel(&mut m.part(Role::Sprocket(k), sprocket(k))[BODY], sprocket(k), if k % 2 == 0 { -1.0 } else { 1.0 }, k >= 2);
    }
    m.shell([body, paint, glass, lamps], (-0.95, 1.2));
    turret(&mut m);
    gun(&mut m);
    m.done()
}

/// What's on the tank's hull: the headlamps on its guards, each with a
/// hoop over it; the hatch and the periscopes of a crewman's place in
/// front that no one has, spare links across the slope before it, a hook
/// either side of the nose; down one side a tow rope, a shovel on the
/// other; behind the turret the engine's grilles, its exhausts out of the
/// tail and up, the lamps there, an aerial.
fn hull_fittings(m: &mut Model, body: &mut Shape, paint: &mut Shape) {
    let v = Vec3::new;
    let (black, w) = (c((18, 18, 20)), Color::WHITE);
    for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let at = TANK_LAMPS[k] + Vec3::Z * 0.06;
        slab(body, (at.x - 0.02, at.x + 0.02), (1.14, at.y - 0.05), (at.z + 0.02, at.z + 0.06), c(DARK));
        body.tube(at + Vec3::Z * 0.09, at, (0.05, 0.1), 12, c(DARK));
        let head = &mut m.part(Role::Lamp(Lamp::Head(k)), at)[LAMPS];
        head.tube(at + Vec3::Z * 0.01, at - Vec3::Z * 0.014, (0.086, 0.086), 12, w);
        head.ball(at - Vec3::Z * 0.014, v(0.082, 0.082, 0.02), 1, w);
        let hoop = [v(-0.14, 1.14 - at.y, -0.06), v(-0.14, 0.11, -0.06), v(0.14, 0.11, -0.06), v(0.14, 1.14 - at.y, -0.06)];
        for (pair, r) in hoop.windows(2).zip([0.011, 0.014, 0.011]) {
            body.tube(at + pair[0], at + pair[1], (r, r), 5, c(TRIM));
        }
        // The lamps at the tail, in a box on its corner.
        let x = |a: f32, b: f32| span(a * side, b * side);
        slab(body, x(0.9, 1.2), (1.2, 1.33), (2.3, 2.43), c(DARK));
        for (lamp, from, to, color) in [(Lamp::Tail, 1.12, 1.19, c(TAIL_RED)), (Lamp::Brake, 1.02, 1.11, c(BRAKE_RED)), (Lamp::Reverse, 0.91, 1.01, srgb(236, 238, 240))] {
            slab(&mut m.part(Role::Lamp(lamp), v((from + to) * 0.5 * side, 1.265, 2.43))[LAMPS], x(from, to), (1.215, 1.315), (2.43, 2.438), color);
        }
        body.ring(v(0.55 * side, 0.93, -2.37), Quat::from_rotation_z(FRAC_PI_2), (0.055, 0.017), (10, 5), c(METAL));
        body.ring(v(0.55 * side, 0.93, 2.39), Quat::from_rotation_z(FRAC_PI_2), (0.055, 0.017), (10, 5), c(METAL));
        // The exhaust, along under the deck to its pipe.
        let (from, to) = TANK_PIPES[k];
        body.tube(from - Vec3::X * (0.42 * side), from + Vec3::X * (0.1 * side), (0.075, 0.075), 10, c(TRIM));
        body.tube(from, to, (0.05, 0.05), 8, c(TRIM));
        let out = (to - from).normalize();
        body.tube(to - out * 0.02, to + out * 0.004, (0.04, 0.04), 8, black);
        // The engine's grilles, between the turret and the tail.
        let (near, far) = (0.1, 0.92);
        slab(body, x(near, far), (1.41, 1.424), (1.28, 2.14), black);
        for k in 0..8 {
            let z = 1.31 + k as f32 * 0.108;
            slab(paint, x(near, far), (1.424, 1.45), (z, z + 0.05), w);
        }
    }
    // (The slope of the nose, up along it and out from it.)
    let slope = 0.42f32.atan2(0.9);
    let lie = Quat::from_rotation_x(-slope);
    for x in [-0.44f32, 0.0, 0.44] {
        let at = v(x, 1.21, -1.87) + lie * Vec3::Y * 0.03;
        body.append(track_link().turned(lie).moved(at));
    }
    turned_up(paint, v(-0.5, 0.0, -1.14), &[(1.42, 0.22), (1.46, 0.21), (1.46, 0.0)], 14, w);
    slab(body, (-0.56, -0.44), (1.46, 1.475), (-1.0, -0.97), c(DARK));
    for x in [-0.66f32, -0.5, -0.34] {
        slab(body, (x - 0.05, x + 0.05), (1.41, 1.49), (-1.405, -1.37), c(DARK));
    }
    // (On its sides, which lean in.)
    let on = |side: f32, y: f32| (1.3 - (y - 1.14) * 0.357 + 0.014) * side;
    let rope = [v(on(1.0, 1.32), 1.32, -1.1), v(on(1.0, 1.26), 1.26, -0.4), v(on(1.0, 1.26), 1.26, 1.1), v(on(1.0, 1.32), 1.32, 1.8)];
    for pair in rope.windows(2) {
        body.tube(pair[0], pair[1], (0.02, 0.02), 6, c(TRIM));
    }
    for end in [rope[0], rope[3]] {
        body.ball(end, Vec3::splat(0.036), 1, c(METAL));
    }
    let (from, to) = (v(on(-1.0, 1.28), 1.28, -0.9), v(on(-1.0, 1.28), 1.28, 0.3));
    body.tube(from, to, (0.017, 0.017), 6, srgb(150, 112, 70));
    body.cuboid(to + v(0.0, 0.0, 0.14), v(0.008, 0.09, 0.15), Quat::from_rotation_z(-0.34), c(METAL));
    slab(body, (-1.16, -1.06), (1.41, 1.45), (2.02, 2.12), c(DARK));
    let foot = v(-1.11, 1.45, 2.07);
    let aerial = &mut m.part(Role::Aerial, foot)[BODY];
    aerial.tube(foot, foot + Vec3::Y * 0.12, (0.02, 0.014), 6, c(DARK));
    aerial.tube(foot + Vec3::Y * 0.12, foot + v(0.0, 1.7, 0.12), (0.007, 0.003), 4, c(DARK));
}

/// The tank's turret (turning about [`RING`]): its sloped walls, open into
/// the hull under it, its roof with the hatchway through it, lined inside
/// up to [`LINED`]; a bin on its back, tubes for smoke on its cheeks, a
/// sight on its roof; the rim of the hatchway, slits to look out by round
/// it; and its lid ([`LID`]). (Their insides are apart, there only
/// while it's open: [`hatchway`].)
fn turret(m: &mut Model) {
    let v = Vec3::new;
    let w = Color::WHITE;
    let (foot, roof, (low, high)) = TURRET;
    let up = |y: f32| v(RING.x, y, RING.z);
    let round = |p: Vec2, y: f32| v(RING.x + p.x, y, RING.z + p.y);
    let tower = m.part(Role::Tower, RING);
    let n = foot.len();
    for k in 0..n {
        let j = (k + 1) % n;
        tower[PAINT].quad([round(foot[k], low), round(foot[j], low), round(roof[j], high), round(roof[k], high)], up(1.7), w);
    }
    collar(&mut tower[PAINT], &roof, up(high), HATCHWAY.0, 1.0, w);
    collar(&mut tower[PAINT], &foot, up(low), WELL, -1.0, w);
    // Inside: a wall from down in the well up, closing in to a lip at its
    // top, out from which it's level to the armour.
    let grey = srgb(72, 74, 70);
    turned_up(&mut tower[BODY], v(RING.x, 0.0, RING.z), &[(LINED + 0.01, 0.58), (LINED + 0.01, 0.545), (1.41, WELL - 0.045)], 16, grey);
    let t = (LINED - low) / (high - low);
    let edge: Vec<Vec2> = (0..n).map(|k| foot[k].lerp(roof[k], t) * 0.985).collect();
    collar(&mut tower[BODY], &edge, up(LINED), 0.56, 1.0, c(DARK));
    // The race it turns in.
    turned_up(&mut tower[BODY], v(RING.x, 0.0, RING.z), &[(1.42, 0.76), (low, 0.76)], 20, c(DARK));
    // The hatchway's rim, and what's to look out by round it.
    let (inner, outer, top) = HATCHWAY;
    turned_up(&mut tower[PAINT], v(RING.x, 0.0, RING.z), &[(high, outer + 0.03), (top, outer), (top, inner)], 16, w);
    for k in 0..7 {
        let turn = Quat::from_rotation_y(TAU * (k as f32 + 1.0) / 8.0 + PI);
        let at = up(high + 0.05) + turn * v(0.0, 0.0, outer + 0.02);
        // (Only their outsides, narrowing out from the rim: from inside
        // they'd hang in the air.)
        let ring = |x: f32, y: f32, z: f32| [(-x, -y), (x, -y), (x, y), (-x, y)].map(|(x, y)| at + turn * v(x, y, z));
        let (near, far) = (ring(0.065, 0.028, -0.03), ring(0.046, 0.02, 0.03));
        tower[BODY].quad(far, at, c(DARK));
        for (i, j) in [(1, 2), (2, 3), (3, 0)] {
            tower[BODY].quad([near[i], near[j], far[j], far[i]], at, c(DARK));
        }
        tower[BODY].quad(ring(0.038, 0.013, 0.032), at, srgb(96, 130, 150));
    }
    // The bin across its back, strapped shut; the sight; the smoke tubes.
    let bin = [(1.56, 0.86), (1.92, 0.7), (1.92, 1.12), (1.56, 1.16)].map(|(y, z)| v(-0.5, y, RING.z + z));
    prism(&mut tower[PAINT], &bin, Vec3::X, srgb(222, 222, 222));
    for x in [-0.28f32, 0.28] {
        slab(&mut tower[BODY], (x - 0.025, x + 0.025), (1.55, 1.93), (RING.z + 1.1, RING.z + 1.17), c(DARK));
    }
    slab(&mut tower[PAINT], (0.3, 0.48), (high - 0.01, high + 0.13), (RING.z + 0.3, RING.z + 0.46), w);
    slab(&mut tower[BODY], (0.325, 0.455), (high + 0.03, high + 0.11), (RING.z + 0.294, RING.z + 0.3), srgb(60, 84, 104));
    for side in [-1.0f32, 1.0] {
        for k in 0..3 {
            let from = v((0.72 + 0.05 * k as f32) * side, 1.7, RING.z - 0.5 + 0.13 * k as f32);
            let way = v((0.35 + 0.12 * k as f32) * side, 0.55, -0.8).normalize();
            tower[BODY].tube(from - way * 0.05, from + way * 0.14, (0.036, 0.036), 8, c(DARK));
            tower[BODY].tube(from + way * 0.139, from + way * 0.144, (0.027, 0.027), 8, c((12, 12, 14)));
        }
    }
    // The lid, dished a little.
    let lid = m.part(Role::Hatch, LID);
    let at = v(RING.x, top + 0.004, RING.z);
    turned_up(&mut lid[PAINT], at, &[(0.0, outer - 0.01), (0.03, outer - 0.015), (0.055, 0.2), (0.06, 0.0)], 16, w);
    lid[BODY].tube(LID - Vec3::X * 0.12, LID + Vec3::X * 0.12, (0.022, 0.022), 8, c(METAL));
    slab(&mut lid[BODY], (-0.05, 0.05), (top + 0.015, top + 0.045), (RING.z + outer - 0.04, LID.z), c(DARK));
}

/// The inside of the hatchway (from [`RING`]), and of its lid with a handle
/// on it (from [`LID`]): shown only while it's open. Shut, only whoever's
/// inside would see them, right over their eyes, between them and all
/// they'd look up at (they see out through the roof as it is).
pub(super) fn hatchway() -> [Shape; 2] {
    let (inner, outer, top) = HATCHWAY;
    let (mut rim, mut lid) = (Shape::default(), Shape::default());
    turned_up(&mut rim, -Vec3::Y * RING.y, &[(top, inner), (TURRET.2.1, inner)], 16, srgb(150, 152, 146));
    let at = RING.with_y(top + 0.004) - LID;
    turned_up(&mut lid, at, &[(0.0, 0.0), (0.0, outer - 0.01)], 16, srgb(150, 152, 146));
    slab(&mut lid, (-0.08, 0.08), (at.y - 0.034, at.y), (at.z - 0.2, at.z - 0.18), c(METAL));
    [rim, lid]
}

/// The tank's gun (raised and lowered about [`TRUNNION`]): a round mantlet
/// in the turret's front with a shield on it, the machine gun beside; and
/// through that, sliding back in it as it fires, its breech inside the
/// turret and the barrel long out of it, thickest at the shield, a fume
/// chamber round its middle and a brake on its muzzle.
fn gun(m: &mut Model) {
    let w = Color::WHITE;
    let at = |x: f32, y: f32, z: f32| TRUNNION + Vec3::new(x, y, z);
    let steel = c(TRIM);
    let [body, paint, ..] = m.part(Role::Gun, TRUNNION);
    paint.tube(at(-0.34, 0.0, 0.0), at(0.34, 0.0, 0.0), (0.13, 0.13), 14, w);
    paint.cuboid(at(0.0, 0.0, -0.21), Vec3::new(0.28, 0.115, 0.09), Quat::IDENTITY, w);
    body.tube(at(0.2, 0.0, -0.29), at(0.2, 0.0, -0.44), (0.032, 0.032), 8, steel);
    body.tube(at(0.2, 0.0, -0.44), at(0.2, 0.0, -0.6), (0.016, 0.016), 7, c(DARK));
    let [body, paint, ..] = m.part(Role::Barrel, TRUNNION);
    body.cuboid(at(0.0, 0.0, 0.28), Vec3::new(0.09, 0.08, 0.14), Quat::IDENTITY, steel);
    body.cuboid(at(0.0, 0.0, 0.43), Vec3::new(0.065, 0.06, 0.012), Quat::IDENTITY, c(METAL));
    paint.tube(at(0.0, 0.0, -0.02), at(0.0, 0.0, -0.34), (0.11, 0.11), 12, w);
    paint.tube(at(0.0, 0.0, -0.34), at(0.0, 0.0, -0.62), (0.11, 0.085), 12, w);
    paint.tube(at(0.0, 0.0, -0.62), at(0.0, 0.0, -2.46), (0.07, 0.056), 12, w);
    paint.tube(at(0.0, 0.0, -1.3), at(0.0, 0.0, -1.38), (0.066, 0.092), 12, w);
    paint.tube(at(0.0, 0.0, -1.38), at(0.0, 0.0, -1.72), (0.092, 0.092), 12, w);
    paint.tube(at(0.0, 0.0, -1.72), at(0.0, 0.0, -1.8), (0.092, 0.062), 12, w);
    // The brake: two baffles with a gap between, the bore through.
    let dark = srgb(52, 52, 54);
    body.tube(at(0.0, 0.0, -2.44), at(0.0, 0.0, -2.52), (0.075, 0.095), 12, dark);
    body.tube(at(0.0, 0.0, -2.52), at(0.0, 0.0, -2.56), (0.095, 0.095), 12, dark);
    body.tube(at(0.0, 0.0, -2.56), at(0.0, 0.0, -2.63), (0.058, 0.058), 12, dark);
    body.tube(at(0.0, 0.0, -2.63), at(0.0, 0.0, -2.74), (0.095, 0.088), 12, dark);
    body.tube(at(0.0, 0.0, -2.739), at(0.0, 0.0, -2.744), (0.042, 0.042), 10, c((8, 8, 9)));
}
