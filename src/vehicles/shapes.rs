//! What the vehicles look like: each one's model, built from boxes, tubes
//! and balls in its own frame, part by part ([`Part`]), and what of the
//! arthropod's legs goes with how they're drawn (where its joints are, how far
//! they bend).

use super::*;

/// A box from corner ranges.
pub(super) fn slab(s: &mut Shape, (x0, x1): (f32, f32), (y0, y1): (f32, f32), (z0, z1): (f32, f32), color: Color) {
    let c = Vec3::new(x0 + x1, y0 + y1, z0 + z1) * 0.5;
    s.cuboid(c, Vec3::new(x1 - x0, y1 - y0, z1 - z0) * 0.5, Quat::IDENTITY, color);
}

pub(super) const DARK: (u8, u8, u8) = (38, 38, 42);
pub(super) const TRIM: (u8, u8, u8) = (88, 88, 94);
pub(super) const METAL: (u8, u8, u8) = (170, 172, 178);
pub(super) const SEAT: (u8, u8, u8) = (70, 58, 48);

pub(super) fn c((r, g, b): (u8, u8, u8)) -> Color {
    srgb(r, g, b)
}

/// A solid turned about the x axis through `at`: `profile` its outline, as
/// (along the axis, out from it), going round it with the outside on its
/// left; `sides` sided; each stretch of the outline in the colour `color`
/// gives it.
pub(super) fn lathe(s: &mut Shape, at: Vec3, profile: &[(f32, f32)], sides: usize, color: impl Fn(usize) -> Color) {
    let ring = |x: f32, r: f32, k: usize| {
        let t = TAU * k as f32 / sides as f32;
        at + Vec3::new(x, r * t.cos(), r * t.sin())
    };
    for (n, pair) in profile.windows(2).enumerate() {
        let ((x0, r0), (x1, r1)) = (pair[0], pair[1]);
        for k in 0..sides {
            let t = TAU * (k as f32 + 0.5) / sides as f32;
            let out = Vec3::new(r0 - r1, (x1 - x0) * t.cos(), (x1 - x0) * t.sin()).normalize_or_zero();
            let q = [ring(x0, r0, k), ring(x0, r0, k + 1), ring(x1, r1, k + 1), ring(x1, r1, k)];
            let inside = (q[0] + q[1] + q[2] + q[3]) * 0.25 - out;
            // (On the axis, a ring's a point.)
            if r0 <= 0.0 {
                s.tri(q[0], q[2], q[3], inside, color(n));
            } else if r1 <= 0.0 {
                s.tri(q[0], q[1], q[2], inside, color(n));
            } else {
                s.quad(q, inside, color(n));
            }
        }
    }
}

/// A flat piece: `outline` one face of it (a convex one, its corners in
/// order round it), the other `back` from that; closed round its edge.
pub(super) fn prism(s: &mut Shape, outline: &[Vec3], back: Vec3, color: Color) {
    let n = outline.len();
    let middle = outline.iter().sum::<Vec3>() / n as f32 + back * 0.5;
    for k in 1..n - 1 {
        s.tri(outline[0], outline[k], outline[k + 1], middle, color);
        s.tri(outline[0] + back, outline[k] + back, outline[k + 1] + back, middle, color);
    }
    for k in 0..n {
        let (a, b) = (outline[k], outline[(k + 1) % n]);
        s.quad([a, b, b + back, a + back], middle, color);
    }
}

/// A wing over a wheel: a panel from `x.0` (its inside) out to `x.1`, from
/// `z.0` to `z.1` along and from `y.0` up to `y.1`, with an arch cut
/// through it round the wheel at `hub` (along, up), `r` in radius: no
/// wider than the panel, its top as high as the panel's (the panel's
/// fanned to it from its top corners: lower, and a gap's left over it).
/// (Its top and its ends, against the body, are left open.)
pub(super) fn wing(s: &mut Shape, x: (f32, f32), z: (f32, f32), y: (f32, f32), hub: (f32, f32), r: f32, color: Color) {
    const STEPS: usize = 8;
    let at = |x: f32, p: Vec2| Vec3::new(x, p.y, p.x);
    // Where the arch meets the panel's foot, as an angle up from level.
    let foot = ((y.0 - hub.1) / r).clamp(-1.0, 1.0).asin();
    let middle = (x.0 + x.1) * 0.5;
    for (end, from) in [(z.0, PI - foot), (z.1, foot)] {
        // From the foot of the arch on this side up to its top, and the
        // corner of the panel over it: the panel's a fan from there.
        let arc: Vec<Vec2> = (0..=STEPS)
            .map(|k| {
                let a = from + (PI * 0.5 - from) * k as f32 / STEPS as f32;
                Vec2::new(hub.0 + r * a.cos(), hub.1 + r * a.sin())
            })
            .collect();
        let (corner, low) = (Vec2::new(end, y.1), Vec2::new(end, y.0));
        let mut fan = vec![low];
        fan.extend(&arc);
        for pair in fan.windows(2).filter(|p| p[0].distance(p[1]) > 2e-3) {
            for (face, behind) in [(x.1, x.0), (x.0, x.1)] {
                s.tri(at(face, corner), at(face, pair[0]), at(face, pair[1]), at(behind, (corner + pair[0] + pair[1]) / 3.0), color);
            }
        }
        // The arch's lip, facing the wheel; the panel's foot, facing down.
        for pair in arc.windows(2) {
            let mid = at(middle, (pair[0] + pair[1]) * 0.5);
            let away = mid * 2.0 - at(middle, Vec2::new(hub.0, hub.1));
            s.quad([at(x.0, pair[0]), at(x.1, pair[0]), at(x.1, pair[1]), at(x.0, pair[1])], away, color);
        }
        if low.distance(arc[0]) > 2e-3 {
            let mid = at(middle, (low + arc[0]) * 0.5);
            s.quad([at(x.0, low), at(x.1, low), at(x.1, arc[0]), at(x.0, arc[0])], mid + Vec3::Y, color);
        }
    }
}

/// Where along its axle the part of a kind's wheel that comes off is (its
/// middle; m out from the wheel's own, towards +x).
pub(super) fn rim_out(kind: Kind) -> f32 {
    let h = kind.spec().wheel.1 * 0.5;
    match kind {
        Kind::Motorcycle => BIKE_DISC,
        Kind::Sedan => h - 0.008,
        Kind::Jeep => h - 0.035,
        Kind::Tank => 0.167,
        _ => 0.0,
    }
}

/// How far out along the motorcycle's axle its brake's disc is.
const BIKE_DISC: f32 = 0.074;

/// A kind's tyre and its rim (a `back` wheel's, else a front one's), the
/// axle along x. The rim's what comes off: a car's is the cap over the
/// wheel's outer face, as thin as a cap is, on the +x side (a wheel on the
/// left has its turned about); the motorcycle's the brake's disc.
pub(super) fn wheel(kind: Kind, back: bool) -> (Shape, Shape) {
    let (r, w) = kind.spec().wheel;
    let (mut tyre, mut rim) = (Shape::default(), Shape::default());
    if kind == Kind::Motorcycle {
        return bike_wheel(back);
    }
    if kind == Kind::Tank {
        return road_wheel();
    }
    if kind == Kind::Sedan {
        // The tyre, its shoulders rounded off, round a steel wheel, a plain
        // disc of it either side of the hub; over the outer one a cap (the
        // rim that comes off): dished, slotted (so it's seen to turn), a
        // boss in its middle.
        let h = w * 0.5;
        let bore = r * 0.58;
        lathe(&mut tyre, Vec3::ZERO, &[(-h, bore), (-h, r * 0.9), (-h * 0.7, r), (h * 0.7, r), (h, r * 0.9), (h, bore), (-h, bore)], 16, |_| c((28, 28, 30)));
        tyre.tube(Vec3::X * (0.03 - h), Vec3::X * (h - 0.03), (bore, bore), 16, c((52, 52, 56)));
        let face = [(h + 0.004, 0.0), (h + 0.004, 0.036), (h - 0.002, 0.046), (h - 0.005, 0.15), (h + 0.002, 0.168), (h + 0.002, bore - 0.004), (h - 0.012, bore + 0.003)];
        // (Its back, then its face from its edge in to the boss.)
        let mut outline = vec![(h - 0.022, 0.0), (h - 0.022, bore + 0.003)];
        outline.extend(face.iter().rev());
        lathe(&mut rim, Vec3::ZERO, &outline, 16, |k| c(if k == 5 { (126, 128, 134) } else { METAL }));
        for k in 0..8 {
            let a = TAU * k as f32 / 8.0;
            let at = |r: f32, da: f32| Vec3::new(h + 0.0005, r * (a + da).cos(), r * (a + da).sin());
            rim.quad([at(0.08, -0.16), at(0.08, 0.16), at(0.135, 0.13), at(0.135, -0.13)], Vec3::ZERO, c((18, 18, 20)));
        }
        return (tyre, rim);
    }
    if kind == Kind::Jeep {
        // A knobbly tyre: square-shouldered, the blocks of its tread in
        // two rows round it, each a half step on from the other's. In it a
        // steel wheel, and over its outer face what comes off, its middle
        // sunk well in: a cap over the hub, five nuts round it, a flat ring
        // with holes round it, the rim's flange.
        let h = w * 0.5;
        let bore = r * 0.56;
        let carcass = r - 0.025;
        let rubber = c((28, 28, 30));
        let outline = [(-h, bore), (-h, r * 0.8), (-h + 0.02, carcass - 0.012), (-h + 0.035, carcass), (h - 0.035, carcass), (h - 0.02, carcass - 0.012), (h, r * 0.8), (h, bore), (-h, bore)];
        lathe(&mut tyre, Vec3::ZERO, &outline, 16, |_| rubber);
        for k in 0..18 {
            for (row, x) in [(0.0f32, -0.07f32), (0.5, 0.07)] {
                let turn = Quat::from_rotation_x(TAU * (k as f32 + row) / 18.0);
                tyre.cuboid(turn * Vec3::new(x, carcass + 0.01, 0.0), Vec3::new(0.06, 0.016, 0.035), turn, rubber);
            }
        }
        tyre.tube(Vec3::X * (0.075 - h), Vec3::X * (h - 0.075), (bore, bore), 16, c((52, 52, 56)));
        let face = [(h - 0.03, 0.0), (h - 0.03, 0.045), (h - 0.055, 0.06), (h - 0.055, 0.12), (h - 0.025, 0.15), (h - 0.025, 0.2), (h + 0.004, bore - 0.012), (h + 0.004, bore - 0.002), (h - 0.012, bore + 0.003)];
        // (Its back, then its face from its edge in to the cap.)
        let mut outline = vec![(h - 0.07, 0.0), (h - 0.07, bore + 0.003)];
        outline.extend(face.iter().rev());
        let n = outline.len() - 2;
        lathe(&mut rim, Vec3::ZERO, &outline, 16, |k| c(if k == n { METAL } else { (104, 106, 108) }));
        for k in 0..5 {
            let a = TAU * k as f32 / 5.0;
            let at = |x: f32, r: f32| Vec3::new(x, r * a.cos(), r * a.sin());
            rim.tube(at(h - 0.055, 0.09), at(h - 0.04, 0.09), (0.011, 0.011), 6, c(METAL));
            // A hole, between two nuts.
            let (a, hole) = (a + TAU / 10.0, at(h - 0.022, 0.0));
            let round = |j: usize| {
                let t = TAU * j as f32 / 8.0;
                hole + Vec3::new(0.0, 0.175 * a.cos() + 0.018 * t.cos(), 0.175 * a.sin() + 0.018 * t.sin())
            };
            let middle = hole + Vec3::new(0.0, 0.175 * a.cos(), 0.175 * a.sin());
            for j in 0..8 {
                rim.tri(middle, round(j), round(j + 1), middle - Vec3::X, c((18, 18, 20)));
            }
        }
        return (tyre, rim);
    }
    if kind == Kind::Skateboard {
        // A urethane wheel, its edges rounded; the bearing in its middle
        // (what comes off), a little proud of it either side.
        let (h, bore) = (w * 0.5, 0.011);
        let outline = [(-h, bore), (-h, r * 0.8), (-h * 0.75, r * 0.96), (-h * 0.4, r), (h * 0.4, r), (h * 0.75, r * 0.96), (h, r * 0.8), (h, bore), (-h, bore)];
        lathe(&mut tyre, Vec3::ZERO, &outline, 14, |_| c((236, 228, 206)));
        rim.tube(Vec3::X * (-h - 0.002), Vec3::X * (h + 0.002), (bore - 0.0005, bore - 0.0005), 8, c(METAL));
        return (tyre, rim);
    }
    tyre.tube(Vec3::X * (-w * 0.5), Vec3::X * (w * 0.5), (r, r), 14, c((28, 28, 30)));
    rim.tube(Vec3::X * (-w * 0.5 - 0.006), Vec3::X * (w * 0.5 + 0.006), (r * 0.55, r * 0.55), 10, c(METAL));
    (tyre, rim)
}

/// The skateboard: its deck, grip tape on the wood, its underside painted,
/// flat between its trucks and kicked up at the nose and the tail, rounded
/// off at both; under it, a truck at either end: its baseplate screwed to
/// the deck, the kingpin down through the bushings to the hanger, and the
/// axle through the hanger out to the wheels (which are on their own:
/// [`wheel`]).
pub(super) fn skateboard() -> Vec<Part> {
    let mut m = Model::default();
    let [mut body, mut paint, glass, lamps] = [(); 4].map(|_| Shape::default());
    let v = Vec3::new;
    let (top, half, wide, thick) = DECK;
    // (Where the kicks begin, and how steeply they rise.)
    let flat = half - 0.1;
    let rise = KICK.atan2(half - flat);
    // Top down: the grip tape, the wood and the paint under it.
    let grip = 0.003;
    for (from, to, color) in [(0.0, grip, Some(c((26, 26, 28)))), (grip, thick - grip, Some(c((206, 170, 120)))), (thick - grip, thick, None)] {
        let (shape, color) = match color {
            Some(color) => (&mut body, color),
            None => (&mut paint, Color::WHITE),
        };
        let middle = [(-wide, -flat), (wide, -flat), (wide, flat), (-wide, flat)].map(|(x, z)| v(x, top - from, z));
        prism(shape, &middle, Vec3::NEG_Y * (to - from), color);
        for end in [-1.0f32, 1.0] {
            // Along the kick, up from where it begins, and out of it.
            let along = v(0.0, rise.sin(), end * rise.cos());
            let out = v(0.0, rise.cos(), -end * rise.sin());
            let long = (half - flat) / rise.cos();
            let start = v(0.0, top, end * flat) - out * from;
            let round = (long - wide).max(0.0);
            let at = |u: f32, w: f32| start + along * u + Vec3::X * w;
            let mut outline = vec![at(0.0, -wide)];
            outline.extend((0..=8).map(|k| {
                let a = -FRAC_PI_2 + PI * k as f32 / 8.0;
                at(round + wide * a.cos(), wide * a.sin())
            }));
            outline.push(at(0.0, wide));
            prism(shape, &outline, -out * (to - from), color);
        }
    }
    // The trucks.
    for end in [-1.0f32, 1.0] {
        let z = end * TRUCKS.0;
        let under = top - thick;
        slab(&mut body, (-0.032, 0.032), (under - 0.008, under), span(z - end * 0.055, z - end * 0.005), c(ALLOY));
        body.tube(v(0.0, under - 0.008, z - end * 0.03), v(0.0, 0.052, z), (0.016, 0.014), 10, c((214, 64, 44)));
        body.tube(v(0.0, under - 0.004, z - end * 0.03), v(0.0, 0.04, z + end * 0.004), (0.0045, 0.0045), 6, c(METAL));
        body.cuboid(v(0.0, 0.042, z), v(0.06, 0.011, 0.015), Quat::IDENTITY, c(ALLOY));
        body.tube(v(-TRUCKS.1 - 0.024, SKATEBOARD.wheel.0, z), v(TRUCKS.1 + 0.024, SKATEBOARD.wheel.0, z), (0.004, 0.004), 6, c(METAL));
    }
    m.shell([body, paint, glass, lamps], (-0.15, 0.15));
    m.done()
}

/// A steering wheel's column, from the wheel at `at` forward into the
/// dashboard at `dash` (the wheel itself turns: [`steering_wheel`]).
pub(super) fn steering_wheel_column(s: &mut Shape, at: Vec3, dash: Vec3) {
    s.tube(at, dash, (0.025, 0.025), 5, c(DARK));
}

/// How a steering wheel is tilted towards the driver, and how far it turns
/// either way at full lock (radians).
pub(super) const WHEEL_TILT: f32 = 1.15;
pub(super) const WHEEL_LOCK: f32 = 120.0 * PI / 180.0;

/// A steering wheel, centred on its hub and tilted to the driver: a rim, a
/// hub and three spokes (so it's seen to turn).
pub(super) fn steering_wheel() -> Shape {
    let mut s = Shape::default();
    let tilt = Quat::from_rotation_x(WHEEL_TILT);
    s.ring(Vec3::ZERO, tilt, (0.17, 0.022), (16, 4), c(DARK));
    s.ball(Vec3::ZERO, Vec3::splat(0.04), 0, c(DARK));
    for spoke in [Vec3::X, Vec3::NEG_X, Vec3::Z] {
        s.tube(Vec3::ZERO, tilt * (spoke * 0.16), (0.014, 0.01), 4, c(DARK));
    }
    s
}

/// How wide a seam is, either side of its line.
pub(super) const SEAM: f32 = 0.006;

/// A panel's seam: a thin dark groove from `a` to `b` along a face whose
/// outside is `out` (a unit vector), standing a hair proud of it.
pub(super) fn seam(s: &mut Shape, a: Vec3, b: Vec3, out: Vec3) {
    let along = (b - a).normalize_or(Vec3::X);
    let rot = Quat::from_mat3(&Mat3::from_cols(along, out, along.cross(out)));
    s.cuboid((a + b) * 0.5 + out * 0.002, Vec3::new(a.distance(b) * 0.5, 0.003, SEAM), rot, c(DARK));
}

/// A rectangle of seams on a face (`out` its outside), round corners
/// `a`, `b`, `c` and `d` in order: the first and third reaching over the
/// corners, the others between them (so none lies over another).
pub(super) fn panel(s: &mut Shape, corners: [Vec3; 4], out: Vec3) {
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        let along = (b - a).normalize_or(Vec3::X) * SEAM;
        if k % 2 == 0 {
            seam(s, a - along, b + along, out);
        } else {
            seam(s, a + along, b - along, out);
        }
    }
}

/// A gauge on a dashboard face looking towards +z (turned `face`: see
/// [`dial_face`]), centred `at`: a dark bezel and a lit dial, with ticks
/// round its sweep (its needle's a part of its own, turned as it reads:
/// [`DIALS`]).
pub(super) fn gauge(body: &mut Shape, lamps: &mut Shape, at: Vec3, r: f32, dial: Color, face: Quat) {
    let out = face * Vec3::Z;
    body.tube(at, at + out * 0.012, (r * 1.18, r * 1.18), 12, c(DARK));
    lamps.tube(at + out * 0.012, at + out * 0.016, (r, r), 12, dial);
    for k in 0..=8 {
        let a = -SWEEP + 2.0 * SWEEP * k as f32 / 8.0;
        let (dir, z) = (face * Vec3::new(a.sin(), a.cos(), 0.0), out * 0.0195);
        let across = face * Vec3::new(a.cos(), -a.sin(), 0.0) * (r * 0.035);
        let (a, b) = (at + z + dir * (r * 0.72), at + z + dir * (r * 0.92));
        lamps.quad([a - across, a + across, b + across, b - across], at, srgb(40, 44, 52));
    }
}

/// From the lower of `a` and `b` to the higher.
pub(super) fn span(a: f32, b: f32) -> (f32, f32) {
    (a.min(b), a.max(b))
}

/// A number plate on a face looking along `out` (z), centred `at`.
pub(super) fn plate(s: &mut Shape, at: Vec3, out: f32) {
    // (Each layer on the one under it.)
    slab(s, (at.x - 0.27, at.x + 0.27), (at.y - 0.065, at.y + 0.065), span(at.z, at.z + 0.008 * out), c(DARK));
    slab(s, (at.x - 0.255, at.x + 0.255), (at.y - 0.05, at.y + 0.05), span(at.z + 0.008 * out, at.z + 0.011 * out), srgb(236, 232, 214));
    for k in 0..6 {
        let x = at.x - 0.18 + k as f32 * 0.072;
        slab(s, (x - 0.018, x + 0.018), (at.y - 0.03, at.y + 0.03), span(at.z + 0.011 * out, at.z + 0.014 * out), c(DARK));
    }
}

/// What a part of a vehicle's model is: how it moves, and what wear does
/// to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role {
    /// The shell, fixed, in a zone (0 the front, 1 the cabin, 2 the back;
    /// the helicopter's nose, cabin and tail): wear is had zone by zone.
    Shell(usize),
    /// A door on side `.0` (-1 left, 1 right), hinged along its front edge
    /// (its pivot); its window rides on it.
    Door(f32),
    /// The bonnet, hinged at the windscreen end; the boot lid (the jeep's
    /// tailgate), hinged at its front (its foot).
    Bonnet,
    Boot,
    /// A pane of glass.
    Pane,
    /// A lamp, and what it's for (which says when it's lit).
    Lamp(Lamp),
    /// The controls: a car's steering wheel; the motorcycle's handlebar
    /// with its fork; a pedal (a car's brake 0 and throttle 1; the
    /// helicopter's left 0 and right 1); the handbrake; the gear stick; the
    /// helicopter's cyclic and collective.
    Steering,
    Bars,
    Pedal(usize),
    Handbrake,
    Gear,
    Cyclic,
    Collective,
    /// The motorcycle's: the sliders of its fork (and what's on them: the
    /// mudguard, the brake), turning with its bars and sliding up and down
    /// with its front wheel; its swingarm, rising and falling about its
    /// pivot with its back wheel; a lever on its bars (its front brake 0,
    /// on the right; its clutch 1, on the left); its side stand, hinged
    /// under the left footpeg, down while it's parked.
    Fork,
    Swingarm,
    Lever(usize),
    Stand,
    /// A radio aerial, standing on its foot (its pivot), whipping back and
    /// forth as the vehicle speeds up and slows.
    Aerial,
    /// The arthropod's: a stick in its cab (0 the left, that it walks by;
    /// 1 the right, that turns it), leaning on its foot as it's pushed; a
    /// turret (0 the left, 1 the right) on its ball, turned as it aims.
    /// (The tank's tillers are sticks too.)
    Stick(usize),
    Turret(usize),
    /// The tank's: its turret, coming round on its ring as it aims; its
    /// gun's mount, raised and lowered in that, and the gun in that, thrown
    /// back as it fires; the hatch in the turret's roof; a wheel at an end
    /// of a track (0 the left's in front, 1 the right's, 2 and 3 those
    /// behind), turned by it.
    Tower,
    Gun,
    Barrel,
    Hatch,
    Sprocket(usize),
}

/// What a lamp is for: when it's lit ([`Ride::shines`]). Unlit, its lens
/// shows; broken, it's dark for good.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lamp {
    /// A headlight (the helicopter's searchlight), casting that one of the
    /// vehicle's lights: lit with the lights.
    Head(usize),
    /// A tail lamp, or any other that's lit with the lights (the
    /// helicopter's at its sides and tail, the dashboard's tell-tale).
    Tail,
    /// Lit while it brakes; while it's backing up; flashing as it turns to
    /// side `.0` (-1 left, 1 right: outside, and the arrow on the dashboard).
    Brake,
    Reverse,
    Turn(f32),
    /// The dashboard's dials and its screen: lit while someone's in it.
    Dash,
    /// The dashboard's warnings: the handbrake's on; the engine's had a
    /// beating.
    Handbrake,
    Warning,
    /// The light in the roof: on while a door's open, and a little after.
    Cabin,
    /// The helicopter's anti-collision beacons: flashing while it's
    /// running (whether its lights are on or not).
    Beacon,
}
/// in the vehicle's frame), and its four layers (body, paintwork, glass,
/// lamps), built in the vehicle's frame.
pub(crate) struct Part {
    pub role: Role,
    pub pivot: Vec3,
    pub layers: [Shape; 4],
}

/// The layers, by index.
pub(super) const BODY: usize = 0;
pub(super) const PAINT: usize = 1;
pub(super) const GLASS: usize = 2;
pub(super) const LAMPS: usize = 3;

/// A vehicle's model in the making: its parts.
#[derive(Default)]
pub(super) struct Model(Vec<Part>);

impl Model {
    /// The layers of the part with `role` about `pivot` (made the first
    /// time it's asked for).
    pub(super) fn part(&mut self, role: Role, pivot: Vec3) -> &mut [Shape; 4] {
        let k = match self.0.iter().position(|p| p.role == role && p.pivot == pivot) {
            Some(k) => k,
            None => {
                self.0.push(Part { role, pivot, layers: Default::default() });
                self.0.len() - 1
            }
        };
        &mut self.0[k].layers
    }

    /// The shell's layers, `whole`, split into its zones at `cuts` along z
    /// (in front of the first, behind the second, between).
    pub(super) fn shell(&mut self, whole: [Shape; 4], cuts: (f32, f32)) {
        for (k, layer) in whole.into_iter().enumerate() {
            let front = layer.clone().clip(Vec3::Z * cuts.0, Vec3::Z);
            let back = layer.clone().clip(Vec3::Z * cuts.1, Vec3::NEG_Z);
            let middle = layer.clip(Vec3::Z * cuts.0, Vec3::NEG_Z).clip(Vec3::Z * cuts.1, Vec3::Z);
            for (zone, piece) in [front, middle, back].into_iter().enumerate() {
                if !piece.is_empty() {
                    self.part(Role::Shell(zone), Vec3::ZERO)[k].append(piece);
                }
            }
        }
    }

    pub(super) fn done(self) -> Vec<Part> {
        self.0.into_iter().filter(|p| p.layers.iter().any(|l| !l.is_empty())).collect()
    }
}

/// Pedals under the feet (over the cab's floor), each hinged at the top
/// of its arm (where [`Vehicle::control`] has it): a car's the brake, the
/// throttle right of it and the clutch left of it, each on a bracket
/// standing on the floor.
pub(super) fn pedals(m: &mut Model, s: &Spec) {
    let floor = s.floor;
    let car = !s.gears.is_empty();
    for k in 0..if car { 3 } else { 2 } {
        let f = s.pedal(k);
        let pivot = s.pedal_hinge(k);
        let pedal = &mut m.part(Role::Pedal(k), pivot)[BODY];
        pedal.cuboid(Vec3::new(f.x, floor + 0.05, f.z - 0.04), Vec3::new(0.045, 0.01, 0.075), Quat::from_rotation_x(-0.5), c(TRIM));
        pedal.tube(Vec3::new(f.x, floor + 0.07, f.z - 0.1), pivot, (0.01, 0.01), 4, c(DARK));
        if car {
            let bracket = &mut m.part(Role::Shell(1), Vec3::ZERO)[BODY];
            slab(bracket, (f.x - 0.016, f.x + 0.016), (floor, pivot.y + 0.012), (pivot.z - 0.03, pivot.z - 0.012), c(DARK));
            bracket.tube(pivot - Vec3::X * 0.024, pivot + Vec3::X * 0.024, (0.007, 0.007), 4, c(METAL));
        }
    }
}

/// A gear stick standing where the spec says, up to its knob.
pub(super) fn gear_stick(m: &mut Model, s: &Spec) {
    let (base, knob) = s.stick;
    let stick = &mut m.part(Role::Gear, base)[BODY];
    stick.tube(base, knob - (knob - base).normalize() * 0.02, (0.012, 0.012), 5, c(METAL));
    stick.ball(knob, Vec3::splat(0.03), 1, c(DARK));
}

/// A handbrake lever lying back from its hinge where the spec says
/// (lifted while on).
pub(super) fn handbrake(m: &mut Model, s: &Spec) {
    let at = s.lever;
    let lever = &mut m.part(Role::Handbrake, at)[BODY];
    lever.cuboid(at + Vec3::new(0.0, 0.015, 0.1), Vec3::new(0.02, 0.015, 0.12), Quat::IDENTITY, c(DARK));
    lever.cuboid(at + Vec3::new(0.0, 0.02, 0.2), Vec3::new(0.022, 0.018, 0.035), Quat::IDENTITY, c(TRIM));
    m.part(Role::Shell(1), Vec3::ZERO)[BODY].cuboid(at - Vec3::Y * 0.02, Vec3::new(0.03, 0.02, 0.05), Quat::IDENTITY, c(DARK));
}

/// A door's inside on side `side` (its inner face at `x`): a trim panel
/// from `y` low to high and `z` front to back, an armrest with the window's
/// switch on it (or, `crank`, a winder on the panel), a pull handle above
/// it and a pocket low down. (What's on the panel is sunk into it, each a
/// little deeper than the last, so none of their faces lie in one plane.)
pub(super) fn door_inside(s: &mut Shape, side: f32, x: f32, (y0, y1): (f32, f32), (z0, z1): (f32, f32), crank: bool) {
    let inward = -side;
    let x1 = x + inward * 0.02;
    let from = |deep: f32, out: f32| span(x1 - inward * deep, x1 + inward * out);
    slab(s, span(x, x1), (y0, y1), (z0 + 0.06, z1 - 0.03), c(TRIM));
    let mid = (z0 + z1) * 0.5;
    let arm = y0 + (y1 - y0) * 0.55;
    slab(s, from(0.004, 0.06), (arm - 0.03, arm + 0.02), (mid - 0.18, z1 - 0.08), c(SEAT));
    slab(s, from(0.008, 0.03), (arm + 0.06, arm + 0.09), (mid - 0.24, mid - 0.12), c(METAL));
    slab(s, from(0.012, 0.04), (y0 + 0.04, y0 + 0.16), (z0 + 0.1, z1 - 0.12), c(DARK));
    if crank {
        let at = Vec3::new(x1 - inward * 0.006, arm + 0.15, mid + 0.1);
        s.tube(at, at + Vec3::X * inward * 0.036, (0.012, 0.012), 4, c(METAL));
        s.tube(at + Vec3::X * inward * 0.036, at + Vec3::new(inward * 0.036, -0.06, 0.02), (0.008, 0.008), 4, c(METAL));
        s.ball(at + Vec3::new(inward * 0.056, -0.06, 0.02), Vec3::splat(0.014), 0, c(DARK));
    } else {
        slab(s, span(x1 + inward * 0.012, x1 + inward * 0.05), (arm + 0.019, arm + 0.03), (mid - 0.02, mid + 0.06), c(DARK));
    }
}

/// A box with no top (an engine bay, a boot): its floor at `y0`, walls up
/// to `y1`, `t` thick, from `x` side to side and `z` front to back. (The
/// floor between the walls, the ends between the sides: none of their
/// faces lie over another's.)
pub(super) fn bay(s: &mut Shape, (x0, x1): (f32, f32), (y0, y1): (f32, f32), (z0, z1): (f32, f32), t: f32, color: Color) {
    slab(s, (x0 + t, x1 - t), (y0, y0 + t), (z0 + t, z1 - t), color);
    slab(s, (x0, x0 + t), (y0, y1), (z0, z1), color);
    slab(s, (x1 - t, x1), (y0, y1), (z0, z1), color);
    slab(s, (x0 + t, x1 - t), (y0, y1), (z0, z0 + t), color);
    slab(s, (x0 + t, x1 - t), (y0, y1), (z1 - t, z1), color);
}

/// An engine block on a bay's floor at `at` (its middle), `size` its half
/// size: a cover on top, the exhaust's pipes down one side, a cap on the
/// cover (all of it under `size.y * 2 + 0.07`).
pub(super) fn engine(s: &mut Shape, at: Vec3, size: Vec3) {
    s.cuboid(at + Vec3::Y * size.y, size, Quat::IDENTITY, c((54, 54, 58)));
    s.cuboid(at + Vec3::Y * (size.y * 2.0 + 0.015), Vec3::new(size.x * 0.8, 0.015, size.z * 0.85), Quat::IDENTITY, c(METAL));
    for k in 0..4 {
        let z = at.z - size.z * 0.6 + k as f32 * size.z * 0.4;
        s.tube(Vec3::new(at.x + size.x, at.y + size.y * 1.5, z), Vec3::new(at.x + size.x + 0.08, at.y + size.y * 0.8, z), (0.025, 0.025), 5, c(TRIM));
    }
    s.cuboid(at + Vec3::new(-size.x * 0.5, size.y * 2.0 + 0.045, -size.z * 0.6), Vec3::new(0.06, 0.025, 0.06), Quat::IDENTITY, c((150, 40, 30)));
}

/// The part of `glass` (a side window) between `z0` and `z1`.
pub(super) fn window_part(glass: &Shape, (z0, z1): (f32, f32)) -> Shape {
    glass.clone().clip(Vec3::Z * z0, Vec3::NEG_Z).clip(Vec3::Z * z1, Vec3::Z)
}

/// The sedan's doors on each side, front then back: from and to along it,
/// and whether the window's wound by hand.
pub(super) const SEDAN_DOORS: [(f32, f32, bool); 2] = [(-0.93, 0.22, false), (0.25, 0.98, true)];
/// How big round the arches over its wheels are.
pub(super) const ARCH: f32 = 0.38;
/// Its lamps' colours: indicators, tail lamps, brake lamps, the dials.
pub(super) const AMBER: (u8, u8, u8) = (255, 168, 40);
pub(super) const TAIL_RED: (u8, u8, u8) = (176, 24, 24);
pub(super) const BRAKE_RED: (u8, u8, u8) = (255, 52, 40);
pub(super) const DIAL: (u8, u8, u8) = (210, 236, 255);

/// The sedan's side glass on side `side`: where its point `z` along and
/// `y` up is (it leans in as it rises), and which way it faces out.
pub(super) fn side_glass(side: f32, z: f32, y: f32) -> Vec3 {
    Vec3::new(side * (0.785 - 0.0314 * (y - 1.0) / 0.72), y, z)
}

pub(super) fn side_glass_out(side: f32) -> Vec3 {
    Vec3::new(side, 0.0314 / 0.72, 0.0).normalize()
}

/// The outline of the glass in the sedan's door `k` (0 the front), round it
/// from where it comes up out of the door at the front to where it goes
/// back in, as (along, up): the front door's leaning back along the
/// windscreen's pillar.
pub(super) fn sedan_door_glass(k: usize) -> [Vec2; 4] {
    let (z0, z1, _) = SEDAN_DOORS[k];
    let front = if k == 0 { Vec2::new(-0.58, 1.72) } else { Vec2::new(z0, 1.72) };
    [Vec2::new(z0, 1.0), front, Vec2::new(z1, 1.72), Vec2::new(z1, 1.0)]
}

/// A frame round a window, inside its edges: the band from `from` to `to`
/// in from each edge of `outline` (the window's corners, round it from
/// where it comes up out of the door to where it goes back in, as (along,
/// up)), mitred at the corners and cut off level at the door's top (`foot`),
/// `deep` thick across the glass: `on` puts a point of the outline on the
/// glass, which faces `out`. Its rubber seal, `seal` wide along the frame's
/// inner edge, lines that edge and both its faces there (3 mm proud of
/// them), in `rubber`.
#[allow(clippy::too_many_arguments)]
pub(super) fn window_frame(
    (s, rubber): (&mut [Shape; 4], Color),
    outline: &[Vec2],
    (from, to, seal): (f32, f32, f32),
    foot: f32,
    deep: f32,
    on: impl Fn(Vec2) -> Vec3,
    out: Vec3,
    color: Color,
) {
    let n = outline.len();
    let centre = outline.iter().sum::<Vec2>() / n as f32;
    let along: Vec<Vec2> = (0..n - 1).map(|k| (outline[k + 1] - outline[k]).normalize()).collect();
    let inward: Vec<Vec2> = (0..n - 1)
        .map(|k| {
            let m = along[k].perp();
            if m.dot(centre - outline[k]) < 0.0 { -m } else { m }
        })
        .collect();
    // Where the band's edge `t` in is at corner `k`: mitred between the
    // edges either side of it; at either end, where it meets the door.
    let at = |k: usize, t: f32| {
        if k == 0 || k == n - 1 {
            let e = if k == 0 { 0 } else { n - 2 };
            let p = outline[k] + inward[e] * t;
            p + along[e] * ((foot - p.y) / along[e].y)
        } else {
            let (a, b) = (inward[k - 1], inward[k]);
            outline[k] + (a + b) * (t / (1.0 + a.dot(b)))
        }
    };
    let proud = 0.003;
    for k in 0..n - 1 {
        let quad = [at(k, from), at(k + 1, from), at(k + 1, to), at(k, to)].map(|p| on(p) - out * (deep * 0.5));
        prism(&mut s[PAINT], &quad, out * deep, color);
        // The seal: on each face, and along the inner edge between them.
        let strip = [at(k, to - seal), at(k + 1, to - seal), at(k + 1, to), at(k, to)].map(&on);
        let middle = strip.iter().sum::<Vec3>() / 4.0;
        for way in [1.0f32, -1.0] {
            let lift = out * way * (deep * 0.5 + proud);
            s[BODY].quad(strip.map(|p| p + lift), middle, rubber);
        }
        let edge = [at(k, to + proud), at(k + 1, to + proud)].map(&on);
        let across = out * (deep * 0.5);
        s[BODY].quad([edge[0] - across, edge[1] - across, edge[1] + across, edge[0] + across], middle, rubber);
    }
}

/// How a door's window frame lies in from the glass's edges (m), and how
/// wide its seal is along its inner edge; how thick it is across the
/// glass; where its foot is, down in the door.
pub(super) const FRAME: (f32, f32, f32) = (-0.01, 0.04, 0.008);
pub(super) const FRAME_DEEP: f32 = 0.032;
pub(super) const FRAME_FOOT: f32 = 0.995;

/// A door of the sedan's: its part's pivot (its hinge, at its front edge).
pub(super) fn sedan_door(side: f32, z0: f32) -> (Role, Vec3) {
    (Role::Door(side), Vec3::new(0.86 * side, 0.66, z0))
}

pub(super) fn sedan() -> Vec<Part> {
    let mut m = Model::default();
    let [mut body, mut paint, glass, lamps] = [(); 4].map(|_| Shape::default());
    let w = Color::WHITE;
    let s = &SEDAN;
    // The engine bay and the boot, open on top (their lids are parts of
    // their own), down to the wheel wells and the underside; the wings
    // between, arched over the wheels; the doors parts of their own, the
    // pillars between those the shell's; the roof on its pillars, high
    // enough for a head.
    // (Their floors above the wheels, solid down to the underside beyond.)
    for z in [(-2.25, -1.76), (1.76, 2.25)] {
        slab(&mut paint, (-0.9, 0.9), (0.32, 0.72), z, w);
    }
    bay(&mut paint, (-0.9, 0.9), (0.72, 0.97), (-2.25, -0.95), 0.06, w);
    bay(&mut paint, (-0.9, 0.9), (0.72, 0.97), (1.6, 2.25), 0.06, w);
    slab(&mut paint, (-0.9, 0.9), (0.72, 1.0), (1.55, 1.6), w);
    for side in [-1.0f32, 1.0] {
        let x = if side < 0.0 { (-0.9, -0.82) } else { (0.82, 0.9) };
        for z in [(-0.95, -0.93), (0.22, 0.25), (0.98, 1.0)] {
            slab(&mut paint, x, (0.32, 1.0), z, w);
        }
        slab(&mut paint, x, (0.72, 1.0), (1.0, 1.55), w);
        // The wings, and the wells behind them lined: over the tyre, and
        // before and behind it.
        let lined = span(0.62 * side, 0.82 * side);
        for (z, hub) in [((-1.76, -0.95), s.wheels[0].1), ((1.0, 1.76), s.wheels[2].1)] {
            wing(&mut paint, (0.82 * side, 0.9 * side), z, (0.32, 0.72), (hub, s.wheel.0), ARCH, w);
            slab(&mut body, lined, (0.7, 0.72), z, c(DARK));
            slab(&mut body, lined, (0.32, 0.7), (z.0, z.0 + 0.015), c(DARK));
            slab(&mut body, lined, (0.32, 0.7), (z.1 - 0.015, z.1), c(DARK));
        }
        // The doors, hinged along their front edges.
        for (z0, z1, crank) in SEDAN_DOORS {
            let (role, pivot) = sedan_door(side, z0);
            let door = m.part(role, pivot);
            slab(&mut door[PAINT], x, (0.32, 1.0), (z0, z1), w);
            door_inside(&mut door[BODY], side, 0.82 * side, (0.42, 0.98), (z0, z1), crank);
        }
    }
    slab(&mut paint, (-0.76, 0.76), (1.72, 1.78), (-0.6, 1.1), w);
    for x in [-0.78f32, 0.78] {
        for (z0, z1) in [(-0.95, -0.62), (0.25, 0.25), (1.55, 1.12)] {
            paint.tube(Vec3::new(x, 1.0, z0), Vec3::new(x * 0.96, 1.73, z1), (0.045, 0.045), 4, w);
        }
    }
    // The lids: the bonnet hinged at the windscreen, the boot at its front.
    slab(&mut m.part(Role::Bonnet, Vec3::new(0.0, 1.0, -0.95))[PAINT], (-0.9, 0.9), (0.97, 1.0), (-2.25, -0.95), w);
    slab(&mut m.part(Role::Boot, Vec3::new(0.0, 1.0, 1.6))[PAINT], (-0.9, 0.9), (0.97, 1.0), (1.6, 2.25), w);
    let inside = Vec3::new(0.0, 1.3, 0.25);
    // Windscreen and rear window: wide at the bottom, sloping in; the side
    // windows, each door's riding on it.
    for (bottom, top) in [(-0.95, -0.6), (1.55, 1.1)] {
        let (a, b) = (Vec3::new(0.76, 1.0, bottom), Vec3::new(0.73, 1.72, top));
        let flip = Vec3::new(-1.0, 1.0, 1.0);
        m.part(Role::Pane, (a + b * flip) * 0.5)[GLASS].quad([a * flip, a, b, b * flip], inside, w);
    }
    for side in [-1.0f32, 1.0] {
        let x = 0.785 * side;
        let mut window = Shape::default();
        let glass = |z: f32, y: f32| side_glass(side, z, y);
        window.quad([glass(-0.93, 1.0), glass(1.53, 1.0), glass(1.08, 1.72), glass(-0.58, 1.72)], inside, w);
        for (z0, z1, _) in SEDAN_DOORS {
            let (role, pivot) = sedan_door(side, z0);
            m.part(role, pivot)[GLASS].append(window_part(&window, (z0, z1)));
        }
        m.part(Role::Pane, Vec3::new(x, 1.3, 1.2))[GLASS].append(window_part(&window, (0.98, 1.53)));
    }
    sedan_ends(&mut m, &mut body);
    sedan_sides(&mut m, &mut body);
    sedan_under(&mut body);
    sedan_bays(&mut body);
    sedan_cabin(&mut m, &mut body, s);
    m.shell([body, paint, glass, lamps], (-0.95, 1.55));
    m.done()
}

/// The sedan's nose and tail. Bumpers wrapped round the corners, a rubber
/// strip along each, an air dam under the front one; the grille's slats in
/// their frame, with a badge; the headlamps in their bezels, fluted, and
/// the indicators round the corners beside them; behind, the lamps in a
/// row each side (indicator, tail over brake, reversing), the boot's
/// handle and badge; number plates; the lids' seams, the washers' jets,
/// the wipers lying on the windscreen's foot.
pub(super) fn sedan_ends(m: &mut Model, body: &mut Shape) {
    let v = Vec3::new;
    for (out, z) in [(-1.0f32, -2.25f32), (1.0, 2.25)] {
        let far = z + 0.05 * out;
        slab(body, (-0.9, 0.9), (0.36, 0.56), span(z, far), c(TRIM));
        for side in [-1.0f32, 1.0] {
            slab(body, span(0.9 * side, 0.925 * side), (0.38, 0.54), span(far, z - 0.23 * out), c(TRIM));
            // (The strip stops short of the front plate, which is on it.)
            let from = if out < 0.0 { 0.3 } else { 0.0 };
            slab(body, span(from * side, 0.9 * side), (0.44, 0.48), span(far, far + 0.008 * out), c(DARK));
        }
    }
    slab(body, (-0.84, 0.84), (0.2, 0.32), (-2.24, -2.1), c(DARK));
    plate(body, v(0.0, 0.46, -2.3), -1.0);
    plate(body, v(0.0, 0.64, 2.25), 1.0);
    // The grille between the headlamps.
    slab(body, (-0.4, 0.4), (0.66, 0.88), (-2.262, -2.25), c((20, 20, 22)));
    for k in 0..4 {
        let y = 0.695 + k as f32 * 0.05;
        slab(body, (-0.39, 0.39), (y - 0.008, y + 0.008), (-2.27, -2.262), c(METAL));
    }
    for y in [(0.645, 0.66), (0.88, 0.895)] {
        slab(body, (-0.415, 0.415), y, (-2.268, -2.25), c(METAL));
    }
    body.tube(v(0.0, 0.77, -2.256), v(0.0, 0.77, -2.278), (0.05, 0.05), 10, c(METAL));
    for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        // In front: a headlamp, and the indicator round the corner.
        slab(body, span(0.42 * side, 0.8 * side), (0.68, 0.9), (-2.258, -2.25), c(DARK));
        let head = &mut m.part(Role::Lamp(Lamp::Head(k)), v(0.61 * side, 0.79, -2.26))[LAMPS];
        slab(head, span(0.44 * side, 0.78 * side), (0.7, 0.88), (-2.27, -2.258), Color::WHITE);
        for x in [0.525f32, 0.61, 0.695] {
            slab(head, span((x - 0.006) * side, (x + 0.006) * side), (0.71, 0.87), (-2.273, -2.27), srgb(196, 208, 226));
        }
        let turn = &mut m.part(Role::Lamp(Lamp::Turn(side)), v(0.86 * side, 0.79, -2.25))[LAMPS];
        slab(turn, span(0.805 * side, 0.9 * side), (0.7, 0.88), (-2.27, -2.25), c(AMBER));
        slab(turn, span(0.9 * side, 0.912 * side), (0.7, 0.88), (-2.27, -2.13), c(AMBER));
        // Behind: the lamps in their surround, from the corner in.
        slab(body, span(0.4 * side, 0.9 * side), (0.72, 0.92), (2.25, 2.256), c(DARK));
        let turn = &mut m.part(Role::Lamp(Lamp::Turn(side)), v(0.83 * side, 0.82, 2.26))[LAMPS];
        slab(turn, span(0.74 * side, 0.9 * side), (0.74, 0.9), (2.256, 2.27), c(AMBER));
        slab(turn, span(0.9 * side, 0.912 * side), (0.74, 0.9), (2.14, 2.27), c(AMBER));
        let x = span(0.58 * side, 0.74 * side);
        slab(&mut m.part(Role::Lamp(Lamp::Tail), v(0.66 * side, 0.86, 2.26))[LAMPS], x, (0.82, 0.9), (2.256, 2.268), c(TAIL_RED));
        slab(&mut m.part(Role::Lamp(Lamp::Brake), v(0.66 * side, 0.78, 2.26))[LAMPS], x, (0.74, 0.82), (2.256, 2.268), c(BRAKE_RED));
        let back = &mut m.part(Role::Lamp(Lamp::Reverse), v(0.51 * side, 0.82, 2.26))[LAMPS];
        slab(back, span(0.44 * side, 0.58 * side), (0.74, 0.9), (2.256, 2.266), srgb(236, 238, 240));
    }
    // The boot's handle over the plate, its badge and its name.
    slab(body, (-0.16, 0.16), (0.72, 0.745), (2.25, 2.262), c(METAL));
    body.tube(v(0.0, 0.84, 2.25), v(0.0, 0.84, 2.262), (0.035, 0.035), 10, c(METAL));
    slab(body, (-0.34, -0.2), (0.8, 0.826), (2.25, 2.257), c(METAL));
    // The lids, on top.
    let bonnet = &mut m.part(Role::Bonnet, v(0.0, 1.0, -0.95))[BODY];
    panel(bonnet, [v(-0.86, 1.0, -2.22), v(0.86, 1.0, -2.22), v(0.86, 1.0, -1.0), v(-0.86, 1.0, -1.0)], Vec3::Y);
    for x in [-0.32f32, 0.32] {
        bonnet.tube(v(x, 1.0, -1.1), v(x, 1.012, -1.095), (0.014, 0.01), 5, c(DARK));
    }
    panel(&mut m.part(Role::Boot, v(0.0, 1.0, 1.6))[BODY], [v(-0.86, 1.0, 1.64), v(0.86, 1.0, 1.64), v(0.86, 1.0, 2.22), v(-0.86, 1.0, 2.22)], Vec3::Y);
    // The wipers: each an arm from its spindle at the windscreen's foot, the
    // blade lying along it, a little off the glass.
    let on_glass = |x: f32, up: f32| v(x, 1.0 + up * 0.899, -0.95 + up * 0.437) + v(0.0, 0.437, -0.899) * 0.014;
    for x in [-0.5f32, 0.08] {
        body.tube(v(x, 0.995, -0.955), on_glass(x, 0.02), (0.016, 0.012), 5, c(DARK));
        body.tube(on_glass(x, 0.02), on_glass(x + 0.3, 0.055), (0.006, 0.006), 4, c(DARK));
        body.tube(on_glass(x + 0.08, 0.05), on_glass(x + 0.52, 0.06), (0.011, 0.011), 4, c((20, 20, 22)));
    }
}

/// The sedan's sides, its roof and what hangs under them. Each door's
/// outline, the frame round its window (in its paint, a rubber seal inside
/// it), its handle in a recess, a keyhole (the front ones), a rubbing strip
/// along it and on over the wings, the trim along the windows' foot;
/// a mirror on each front door, in the corner of its window; the bonnet's
/// line down the wings, a repeater on each; the filler's flap; mud flaps
/// behind the wheels; gutters along the roof, and an aerial on it.
pub(super) fn sedan_sides(m: &mut Model, body: &mut Shape) {
    let v = Vec3::new;
    for side in [-1.0f32, 1.0] {
        let x = 0.9 * side;
        let out = Vec3::X * side;
        let proud = |by: f32| span(x, x + by * side);
        for (k, (z0, z1, _)) in SEDAN_DOORS.into_iter().enumerate() {
            let (role, pivot) = sedan_door(side, z0);
            let parts = m.part(role, pivot);
            let (outline, glass) = (sedan_door_glass(k), |p: Vec2| side_glass(side, p.x, p.y));
            window_frame((parts, c(DARK)), &outline, FRAME, FRAME_FOOT, FRAME_DEEP, glass, side_glass_out(side), Color::WHITE);
            let door = &mut parts[BODY];
            panel(door, [v(x, 0.37, z0), v(x, 0.37, z1), v(x, 0.97, z1), v(x, 0.97, z0)], out);
            let handle = z1 - 0.2;
            slab(door, proud(0.004), (0.825, 0.89), (handle - 0.09, handle + 0.09), c(DARK));
            slab(door, span(x + 0.004 * side, x + 0.018 * side), (0.85, 0.875), (handle - 0.07, handle + 0.07), c(METAL));
            slab(door, proud(0.008), (0.985, 1.0), (z0, z1), c(TRIM));
            slab(door, proud(0.007), (0.6, 0.632), (z0 + 0.03, z1 - 0.03), c(DARK));
            // Inside, a capping along the window's foot (from behind the
            // dashboard), with the lock's pin.
            let from = z0 + if k == 0 { 0.2 } else { 0.06 };
            slab(door, span(0.76 * side, 0.82 * side), (0.98, 1.0), (from, z1 - 0.03), c(DARK));
            door.tube(v(0.772 * side, 1.0, z1 - 0.12), v(0.772 * side, 1.035, z1 - 0.12), (0.007, 0.007), 5, c(METAL));
            if k > 0 {
                continue;
            }
            door.tube(v(x, 0.79, handle + 0.05), v(x + 0.007 * side, 0.79, handle + 0.05), (0.012, 0.012), 6, c(METAL));
            // The mirror, on a black corner piece where the window meets
            // the pillar: its stalk, its shell, its glass looking back.
            // (The corner piece either side of the glass, not in its plane.)
            let glass = 0.779 * side;
            prism(door, &[v(glass, 1.0, -0.925), v(glass, 1.0, -0.77), v(glass - 0.005 * side, 1.13, -0.862)], out * 0.012, c(DARK));
            door.tube(v(glass + 0.01 * side, 1.045, -0.86), v(0.97 * side, 1.075, -0.82), (0.02, 0.018), 5, c(DARK));
            slab(door, span(0.96 * side, 1.09 * side), (1.02, 1.14), (-0.87, -0.77), c(DARK));
            slab(door, span(0.97 * side, 1.08 * side), (1.03, 1.13), (-0.77, -0.765), srgb(150, 168, 186));
        }
        for z in [(0.22, 0.25), (0.98, 1.53)] {
            slab(body, proud(0.008), (0.985, 1.0), z, c(TRIM));
        }
        // The strip, on over the wings (clear of the arches) to the ends.
        for z in [(-2.2, -1.66), (-1.1, -0.95), (1.0, 1.1), (1.66, 2.2)] {
            slab(body, proud(0.007), (0.6, 0.632), z, c(DARK));
        }
        seam(body, v(x, 0.962, -1.0), v(x, 0.74, -1.0), out);
        let repeater = &mut m.part(Role::Lamp(Lamp::Turn(side)), v(x, 0.84, -1.2))[LAMPS];
        slab(repeater, proud(0.01), (0.82, 0.86), (-1.25, -1.15), c(AMBER));
        for z in [(-0.965, -0.95), (1.745, 1.76)] {
            slab(body, span(0.66 * side, 0.9 * side), (0.17, 0.32), z, c((20, 20, 22)));
        }
        slab(body, span(0.76 * side, 0.778 * side), (1.742, 1.766), (-0.58, 1.08), c(DARK));
    }
    panel(body, [v(0.9, 0.8, 1.14), v(0.9, 0.8, 1.32), v(0.9, 0.93, 1.32), v(0.9, 0.93, 1.14)], Vec3::X);
    // The aerial, on its foot at the back of the roof.
    let foot = v(0.45, 1.78, 0.92);
    slab(body, (foot.x - 0.03, foot.x + 0.03), (1.78, 1.792), (foot.z - 0.04, foot.z + 0.04), c(DARK));
    m.part(Role::Aerial, foot)[BODY].tube(foot, foot + v(0.0, 0.52, 0.3), (0.006, 0.003), 4, c(DARK));
}

/// Under the sedan: the floor between the wheels, their wells (between the
/// tyres, down to the underside), the sump under the engine; the exhaust
/// from there back, by way of a box under the cabin, to the silencer
/// across the tail and out by the tailpipe; the tank beside that.
pub(super) fn sedan_under(body: &mut Shape) {
    let v = Vec3::new;
    for z in [(-2.1, -1.76), (-0.95, 1.0), (1.76, 2.1)] {
        slab(body, (-0.86, 0.86), (0.26, 0.32), z, c(DARK));
    }
    for z in [(-1.76, -0.95), (1.0, 1.76)] {
        slab(body, (-0.62, 0.62), (0.26, 0.72), z, c(DARK));
    }
    let steel = c((64, 62, 62));
    slab(body, (-0.2, 0.16), (0.19, 0.26), (-1.74, -1.36), steel);
    body.tube(v(0.3, 0.225, -1.4), v(0.3, 0.225, 1.84), (0.022, 0.022), 6, c(TRIM));
    body.tube(v(0.16, 0.225, -1.5), v(0.3, 0.225, -1.4), (0.024, 0.024), 6, c(TRIM));
    body.tube(v(0.3, 0.225, 0.1), v(0.3, 0.225, 0.62), (0.045, 0.045), 8, c(TRIM));
    slab(body, (0.08, 0.6), (0.18, 0.258), (1.84, 2.06), c(TRIM));
    body.tube(v(0.5, 0.22, 2.06), v(0.5, 0.22, 2.35), (0.03, 0.03), 8, c(METAL));
    body.tube(v(0.5, 0.22, 2.349), v(0.5, 0.22, 2.353), (0.022, 0.022), 8, c((14, 14, 15)));
    slab(body, (-0.56, -0.02), (0.2, 0.26), (1.8, 2.08), steel);
}

/// Under the sedan's lids. The engine in its bay: its block and cover, the
/// air cleaner's drum beside it, the radiator across the front with a hose
/// back to the engine, the battery, the washers' bottle, the tops of the
/// front struts. In the boot: its floor, a spare wheel sunk in it, a
/// toolbox and a can.
pub(super) fn sedan_bays(body: &mut Shape) {
    let v = Vec3::new;
    engine(body, v(0.0, 0.78, -1.65), v(0.3, 0.06, 0.36));
    body.tube(v(-0.56, 0.78, -1.64), v(-0.56, 0.87, -1.64), (0.15, 0.15), 10, c(METAL));
    body.tube(v(-0.56, 0.87, -1.64), v(-0.56, 0.885, -1.64), (0.12, 0.12), 10, c(DARK));
    body.tube(v(-0.41, 0.84, -1.64), v(-0.3, 0.86, -1.66), (0.035, 0.035), 6, c(DARK));
    slab(body, (-0.36, 0.36), (0.78, 0.94), (-2.17, -2.11), c((30, 30, 33)));
    slab(body, (-0.38, 0.38), (0.94, 0.958), (-2.18, -2.1), c(METAL));
    body.tube(v(0.2, 0.9, -2.11), v(0.16, 0.9, -1.98), (0.028, 0.028), 6, c((20, 20, 22)));
    slab(body, (0.46, 0.74), (0.78, 0.93), (-1.27, -1.05), c((30, 30, 33)));
    for (x, colour) in [(0.53f32, (190, 40, 34)), (0.67, (40, 40, 44))] {
        body.tube(v(x, 0.93, -1.16), v(x, 0.952, -1.16), (0.016, 0.016), 6, c(colour));
    }
    slab(body, (0.5, 0.76), (0.78, 0.9), (-2.1, -1.9), srgb(214, 220, 226));
    body.tube(v(0.63, 0.9, -2.0), v(0.63, 0.92, -2.0), (0.035, 0.035), 8, srgb(40, 90, 200));
    for x in [-0.7f32, 0.7] {
        body.tube(v(x, 0.78, -1.38), v(x, 0.815, -1.38), (0.085, 0.085), 8, c(TRIM));
        body.tube(v(x, 0.815, -1.38), v(x, 0.835, -1.38), (0.03, 0.03), 6, c(METAL));
    }
    // The boot.
    slab(body, (-0.84, 0.84), (0.78, 0.8), (1.66, 2.19), c(TRIM));
    let spare = v(-0.5, 0.8, 1.93);
    body.tube(spare, spare + Vec3::Y * 0.09, (0.24, 0.24), 14, c((28, 28, 30)));
    body.tube(spare + Vec3::Y * 0.09, spare + Vec3::Y * 0.098, (0.13, 0.13), 10, c(METAL));
    body.tube(spare + Vec3::Y * 0.098, spare + Vec3::Y * 0.108, (0.035, 0.035), 6, c(DARK));
    slab(body, (0.3, 0.68), (0.8, 0.91), (1.74, 1.94), srgb(176, 44, 36));
    slab(body, (0.42, 0.56), (0.91, 0.925), (1.82, 1.86), c(METAL));
    slab(body, (-0.08, 0.14), (0.8, 0.94), (1.98, 2.14), srgb(64, 96, 60));
    body.tube(v(0.08, 0.94, 2.06), v(0.08, 0.958, 2.06), (0.025, 0.025), 6, c(DARK));
}

/// The sedan's cabin. The floor (up over the rear wheels behind the bench,
/// their arches boxed in either side of it) with its mats,
/// the firewall, the lining under the roof with the sun visors, the mirror
/// and the light; the dashboard inside the glass, with the dials and
/// tell-tales in their binnacle under a hood before the driver, vents, the
/// glovebox, and the console down the middle with its screen, buttons and
/// knobs; the steering wheel on its column, shrouded, with its stalks;
/// pedals, the gear stick and the handbrake; the front seats on their
/// bases, their backs leaning, headrests on them; the bench behind, low
/// between the arches, the shelf behind that with its speakers and the
/// high brake lamp.
pub(super) fn sedan_cabin(m: &mut Model, body: &mut Shape, s: &Spec) {
    let v = Vec3::new;
    slab(body, (-0.82, 0.82), (0.32, 0.42), (-0.95, 1.0), c(DARK));
    slab(body, (-0.82, 0.82), (0.72, 0.8), (1.24, 1.55), c(DARK));
    for side in [-1.0f32, 1.0] {
        slab(body, span(0.6 * side, 0.82 * side), (0.72, 0.8), (1.004, 1.24), c(DARK));
        slab(body, span(0.58 * side, 0.6 * side), (0.42, 0.795), (1.004, 1.24), c(DARK));
    }
    slab(body, (-0.82, 0.82), (0.42, 0.99), (-0.95, -0.93), c(DARK));
    slab(body, (-0.76, 0.76), (1.0, 1.12), (-0.86, -0.62), c(DARK));
    slab(body, (-0.74, 0.74), (1.69, 1.72), (-0.58, 1.08), c(TRIM));
    let mat = c((58, 54, 52));
    for side in [-1.0f32, 1.0] {
        slab(body, span(0.14 * side, 0.78 * side), (0.423, 0.43), (-0.9, -0.18), mat);
        slab(body, span(0.14 * side, 0.78 * side), (0.423, 0.43), (0.58, 0.74), mat);
        slab(body, span(0.16 * side, 0.62 * side), (1.652, 1.684), (-0.56, -0.38), c((104, 104, 110)));
    }
    body.tube(v(0.0, 1.69, -0.545), v(0.0, 1.625, -0.532), (0.012, 0.012), 4, c(DARK));
    slab(body, (-0.11, 0.11), (1.57, 1.64), (-0.545, -0.52), c(DARK));
    slab(body, (-0.1, 0.1), (1.58, 1.63), (-0.52, -0.516), srgb(150, 168, 186));
    slab(&mut m.part(Role::Lamp(Lamp::Cabin), v(0.0, 1.68, 0.3))[LAMPS], (-0.05, 0.05), (1.674, 1.69), (0.24, 0.36), srgb(255, 244, 214));
    // The dashboard: under it a knee panel with the glovebox; vents across
    // the middle and at the ends, and slots at the windscreen's foot.
    slab(body, (-0.79, 0.79), (0.72, 1.0), (-0.93, -0.74), c(DARK));
    panel(body, [v(0.22, 0.8, -0.74), v(0.62, 0.8, -0.74), v(0.62, 0.95, -0.74), v(0.22, 0.95, -0.74)], Vec3::Z);
    slab(body, (0.38, 0.46), (0.87, 0.89), (-0.74, -0.728), c(METAL));
    for (x0, x1) in [(-0.1, 0.1), (-0.74, -0.66), (0.64, 0.74)] {
        slab(body, (x0, x1), (1.04, 1.09), (-0.62, -0.612), c((20, 20, 22)));
        for y in [1.055, 1.075] {
            slab(body, (x0, x1), (y - 0.004, y + 0.004), (-0.612, -0.608), c(TRIM));
        }
    }
    for x in [-0.4f32, 0.4] {
        slab(body, (x - 0.2, x + 0.2), (1.12, 1.124), (-0.84, -0.815), c((20, 20, 22)));
    }
    // The binnacle: the dials and the tell-tales under them, lit while
    // someone's in it; the hood over them.
    slab(body, (-0.64, -0.12), (0.935, 1.115), (-0.7, -0.6), c((28, 28, 31)));
    slab(body, (-0.66, -0.1), (1.12, 1.15), (-0.8, -0.555), c(TRIM));
    let dash = v(-0.38, 1.03, -0.6);
    for &(at, r, _) in DIALS[Kind::Sedan as usize] {
        gauge(body, &mut m.part(Role::Lamp(Lamp::Dash), dash)[LAMPS], at, r, c(DIAL), Quat::IDENTITY);
    }
    let green = srgb(70, 230, 110);
    let lit = |m: &mut Model, lamp: Lamp, x: f32, color: Color| {
        let at = v(x, 0.962, -0.6);
        let part = &mut m.part(Role::Lamp(lamp), at)[LAMPS];
        match lamp {
            // (An arrow, pointing the way it turns.)
            Lamp::Turn(side) => prism(part, &[at + v(0.014 * side, 0.0, 0.0), at + v(-0.01 * side, 0.012, 0.0), at + v(-0.01 * side, -0.012, 0.0)], Vec3::Z * 0.004, color),
            _ => slab(part, (x - 0.011, x + 0.011), (0.951, 0.973), (-0.6, -0.596), color),
        }
    };
    lit(m, Lamp::Turn(-1.0), -0.5, green);
    lit(m, Lamp::Tail, -0.44, srgb(90, 170, 255));
    lit(m, Lamp::Handbrake, -0.38, c(BRAKE_RED));
    lit(m, Lamp::Warning, -0.32, c(AMBER));
    lit(m, Lamp::Turn(1.0), -0.26, green);
    // The console: up into the dashboard with its screen, buttons and the
    // heater's knobs, and on between the seats.
    slab(body, (-0.12, 0.12), (0.42, 0.99), (-0.745, -0.56), c(TRIM));
    m.part(Role::Lamp(Lamp::Dash), dash)[LAMPS].cuboid(v(0.0, 0.9, -0.556), Vec3::new(0.09, 0.05, 0.004), Quat::from_rotation_x(-0.15), srgb(120, 190, 255));
    for k in 0..4 {
        let x = -0.075 + k as f32 * 0.05;
        slab(body, (x - 0.015, x + 0.015), (0.79, 0.81), (-0.56, -0.552), c(DARK));
    }
    for x in [-0.065f32, 0.0, 0.065] {
        body.tube(v(x, 0.71, -0.56), v(x, 0.71, -0.544), (0.02, 0.018), 8, c(DARK));
        slab(body, (x - 0.003, x + 0.003), (0.712, 0.728), (-0.544, -0.541), c(METAL));
    }
    slab(body, (-0.11, 0.11), (0.42, 0.62), (-0.56, 0.35), c(DARK));
    // The wheel on its column (along the wheel's own axis, down into the
    // knee panel), a shroud behind the wheel with a stalk either side.
    let hub = (s.grips[0] + s.grips[1]) * 0.5;
    let along = Quat::from_rotation_x(WHEEL_TILT) * Vec3::NEG_Y;
    steering_wheel_column(body, hub, hub + along * 0.61);
    body.tube(hub + along * 0.05, hub + along * 0.2, (0.045, 0.05), 6, c((28, 28, 31)));
    for side in [-1.0f32, 1.0] {
        let from = hub + along * 0.12;
        let to = from + v(0.15 * side, 0.025, -0.01);
        body.tube(from, to, (0.009, 0.007), 4, c(DARK));
        body.ball(to, Vec3::splat(0.013), 0, c(DARK));
    }
    m.part(Role::Steering, hub)[BODY].append(steering_wheel().moved(hub));
    pedals(m, s);
    gear_stick(m, s);
    m.part(Role::Gear, s.stick.0)[BODY].tube(s.stick.0.lerp(s.stick.1, -0.05), s.stick.0.lerp(s.stick.1, 0.42), (0.04, 0.016), 6, c((24, 24, 26)));
    handbrake(m, s);
    // The front seats: a base on the floor, the cushion, the back leaning
    // as whoever's in it does, a headrest on two stems.
    let lean = Quat::from_rotation_x(0.22);
    for x in [-0.38f32, 0.38] {
        slab(body, (x - 0.22, x + 0.22), (0.42, 0.5), (-0.1, 0.42), c(DARK));
        slab(body, (x - 0.25, x + 0.25), (0.5, 0.6), (-0.15, 0.45), c(SEAT));
        let back = v(x, 0.92, 0.525);
        body.cuboid(back, Vec3::new(0.24, 0.34, 0.045), lean, c(SEAT));
        let top = back + lean * Vec3::Y * 0.34;
        for post in [-0.07f32, 0.07] {
            body.tube(top + v(post, -0.01, 0.0), top + v(post, 0.0, 0.0) + lean * Vec3::Y * 0.07, (0.008, 0.008), 4, c(METAL));
        }
        body.cuboid(top + lean * Vec3::Y * 0.14, Vec3::new(0.13, 0.08, 0.04), lean, c(SEAT));
    }
    // The bench, low between the arches (its back clear of the rear
    // window sloping in over it), and the shelf from it to the window's
    // foot.
    slab(body, (-0.58, 0.58), (0.42, 0.5), (0.76, 1.24), c(DARK));
    slab(body, (-0.57, 0.57), (0.5, 0.58), (0.7, 1.21), c(SEAT));
    body.cuboid(v(0.0, 0.89, 1.2), Vec3::new(0.57, 0.31, 0.045), Quat::from_rotation_x(0.12), c(SEAT));
    slab(body, (-0.8, 0.8), (0.965, 0.995), (1.27, 1.55), c(TRIM));
    for x in [-0.5f32, 0.5] {
        body.tube(v(x, 0.995, 1.46), v(x, 0.999, 1.46), (0.07, 0.07), 10, c((20, 20, 22)));
    }
    let high = v(0.0, 1.025, 1.47);
    slab(body, (-0.13, 0.13), (0.995, 1.05), (1.44, 1.5), c(DARK));
    slab(&mut m.part(Role::Lamp(Lamp::Brake), high)[LAMPS], (-0.12, 0.12), (1.005, 1.042), (1.5, 1.504), c(BRAKE_RED));
}

/// The jeep's rear arches: how big round they are; how far out the
/// flares round them reach, and how wide they are.
pub(super) const JEEP_ARCH: f32 = 0.52;
pub(super) const FLARE: (f32, f32) = (1.06, 0.08);
/// Its windscreen: where its foot is (up, along: on the cowl), and how
/// far back it leans for each metre it rises.
pub(super) const SCREEN: (f32, f32, f32) = (1.38, -0.86, 0.2034);
/// Its tailgate's hinge, out from its left edge (it swings out round it).
pub(super) const GATE_HINGE: Vec3 = Vec3::new(-0.74, 1.04, 2.09);
/// The warm light of its dials.
pub(super) const DIAL_WARM: (u8, u8, u8) = (255, 236, 196);

/// The point `x` across and `y` up on the jeep's windscreen.
pub(super) fn screen(x: f32, y: f32) -> Vec3 {
    Vec3::new(x, y, SCREEN.1 + (y - SCREEN.0) * SCREEN.2)
}

/// Which way the jeep's windscreen faces out (ahead, a little up).
pub(super) fn screen_out() -> Vec3 {
    Vec3::new(0.0, SCREEN.2, -1.0).normalize()
}

/// A flare round a wheel's arch, out from a panel at `x.0` to `x.1`: a
/// band round the wheel at `hub` (along, up) from `r.0` out to `r.1`, from
/// where the arch meets the panel's foot at `foot` up over the wheel and
/// down again. (Its face against the panel is left open; its lip lies as
/// [`wing`]'s does, on from it.)
pub(super) fn flare(s: &mut Shape, x: (f32, f32), hub: (f32, f32), r: (f32, f32), foot: f32, color: Color) {
    const STEPS: usize = 16;
    let from = ((foot - hub.1) / r.0).clamp(-1.0, 1.0).asin();
    let angle = |k: usize| from + (PI - 2.0 * from) * k as f32 / STEPS as f32;
    let at = |x: f32, r: f32, a: f32| Vec3::new(x, hub.1 + r * a.sin(), hub.0 + r * a.cos());
    let (middle, round) = ((x.0 + x.1) * 0.5, (r.0 + r.1) * 0.5);
    let centre = Vec3::new(middle, hub.1, hub.0);
    for k in 0..STEPS {
        let (a, b) = (angle(k), angle(k + 1));
        let mid = at(middle, round, (a + b) * 0.5);
        // Its face, the lip facing the wheel, and the rim facing out.
        s.quad([at(x.1, r.0, a), at(x.1, r.1, a), at(x.1, r.1, b), at(x.1, r.0, b)], mid - Vec3::X * (x.1 - x.0), color);
        s.quad([at(x.0, r.0, a), at(x.1, r.0, a), at(x.1, r.0, b), at(x.0, r.0, b)], mid, color);
        s.quad([at(x.0, r.1, a), at(x.1, r.1, a), at(x.1, r.1, b), at(x.0, r.1, b)], centre, color);
    }
    for a in [angle(0), angle(STEPS)] {
        s.quad([at(x.0, r.0, a), at(x.1, r.0, a), at(x.1, r.1, a), at(x.0, r.1, a)], at(middle, round, PI * 0.5), color);
    }
}

pub(super) fn jeep() -> Vec<Part> {
    let mut m = Model::default();
    let [mut body, mut paint, glass, lamps] = [(); 4].map(|_| Shape::default());
    let w = Color::WHITE;
    let s = &JEEP;
    // The open tub: its sides arched over the rear wheels, a door each
    // side (hinged at the front), the tailgate between its back corners
    // over a sill (hinged at its left edge); the cowl across before the
    // doors, under the windscreen; the bonnet over its bay between the
    // front wheels, flat wings over those sloping down to the bumper.
    let hub = s.wheels[2].1;
    for side in [-1.0f32, 1.0] {
        let x = span(0.86 * side, 0.92 * side);
        slab(&mut paint, x, (0.58, 1.38), (-0.82, -0.8), w);
        slab(&mut paint, x, (0.58, 1.38), (0.52, 0.8), w);
        // (The arch's top as high as the panel it's cut through: the panel
        // is fanned to it from its corners.)
        let top = s.wheel.0 + JEEP_ARCH;
        wing(&mut paint, (0.86 * side, 0.92 * side), (0.8, 1.9), (0.58, top), (hub, s.wheel.0), JEEP_ARCH, w);
        slab(&mut paint, x, (top, 1.38), (0.8, 1.9), w);
        slab(&mut paint, x, (0.58, 1.38), (1.9, 2.05), w);
        slab(&mut paint, span(0.7 * side, 0.86 * side), (0.58, 1.38), (1.97, 2.05), w);
        let door = m.part(Role::Door(side), Vec3::new(0.89 * side, 0.98, -0.8));
        slab(&mut door[PAINT], x, (0.58, 1.38), (-0.8, 0.52), w);
        door_inside(&mut door[BODY], side, 0.86 * side, (0.68, 1.36), (-0.8, 0.52), true);
        // Before the door the cowl's side, down to the wing; the wing, its
        // nose sloping down to the bumper.
        slab(&mut paint, span(0.68 * side, 0.92 * side), (0.58, 1.22), (-0.84, -0.82), w);
        slab(&mut paint, span(0.68 * side, 1.08 * side), (0.96, 1.02), (-1.86, -0.84), w);
        let nose = [(-1.86, 1.02), (-2.04, 0.7), (-1.99, 0.7), (-1.86, 0.96)].map(|(z, y)| Vec3::new(0.68 * side, y, z));
        prism(&mut paint, &nose, Vec3::X * (0.4 * side), w);
    }
    slab(&mut paint, (-0.7, 0.7), (0.58, 0.68), (1.97, 2.05), w);
    slab(&mut m.part(Role::Boot, GATE_HINGE)[PAINT], (-0.7, 0.7), (0.68, 1.38), (1.97, 2.05), w);
    slab(&mut paint, (-0.92, 0.92), (1.22, 1.38), (-0.9, -0.82), w);
    bay(&mut paint, (-0.68, 0.68), (0.58, 1.22), (-2.05, -0.82), 0.05, w);
    slab(&mut m.part(Role::Bonnet, Vec3::new(0.0, 1.25, -0.9))[PAINT], (-0.68, 0.68), (1.22, 1.25), (-2.05, -0.9), w);
    // Inside: the floor, up over the rear wheels' housings (lined, ends
    // and all, so the arches show nothing of the tub through them).
    slab(&mut body, (-0.86, 0.86), (0.58, 0.68), (-0.82, 0.82), c(DARK));
    slab(&mut body, (-0.6, 0.6), (0.58, 0.68), (0.82, 1.88), c(DARK));
    slab(&mut body, (-0.86, 0.86), (0.58, 0.68), (1.88, 1.97), c(DARK));
    for side in [-1.0f32, 1.0] {
        let x = |a: f32, b: f32| span(a * side, b * side);
        slab(&mut body, x(0.6, 0.66), (0.58, 1.04), (0.82, 1.88), c(DARK));
        slab(&mut body, x(0.66, 0.86), (1.0, 1.04), (0.82, 1.88), c(DARK));
        for z in [(0.82, 0.84), (1.86, 1.88)] {
            slab(&mut body, x(0.66, 0.86), (0.58, 1.0), z, c(DARK));
        }
    }
    // The windscreen, leaning back, its glass held in a painted frame.
    let out = screen_out();
    let mut frame = |(x0, x1): (f32, f32), (y0, y1): (f32, f32)| {
        let face = [screen(x0, y0), screen(x1, y0), screen(x1, y1), screen(x0, y1)].map(|p| p - out * 0.02);
        prism(&mut paint, &face, out * 0.04, w);
    };
    for side in [-1.0f32, 1.0] {
        frame(span(0.82 * side, 0.9 * side), (1.38, 1.97));
    }
    frame((-0.82, 0.82), (1.38, 1.43));
    frame((-0.82, 0.82), (1.91, 1.97));
    let pane = [screen(-0.83, 1.425), screen(0.83, 1.425), screen(0.83, 1.915), screen(-0.83, 1.915)];
    m.part(Role::Pane, screen(0.0, 1.67))[GLASS].quad(pane, Vec3::new(0.0, 1.6, 0.0), w);
    jeep_ends(&mut m, &mut body);
    jeep_sides(&mut m, &mut body);
    jeep_cage(&mut body);
    jeep_under(&mut body);
    jeep_bay(&mut body);
    jeep_cabin(&mut m, &mut body, &mut paint, s);
    m.shell([body, paint, glass, lamps], (-0.84, 0.82));
    m.done()
}

/// The jeep's nose and tail. In front: slots down the grille between the
/// headlamps, each in its ring, an indicator under each; the bumper, a
/// tow hook either end of it, the plate. Behind: each back corner's lamps
/// in a column in their housing (indicator, tail, brake, reversing); the
/// bumper, the plate to the left of the hitch under it; the tailgate's
/// outline, its hinges at its left edge and its latch at its right, the
/// spare on its carrier.
pub(super) fn jeep_ends(m: &mut Model, body: &mut Shape) {
    let v = Vec3::new;
    for k in 0..9 {
        let x = -0.32 + k as f32 * 0.08;
        slab(body, (x - 0.022, x + 0.022), (0.74, 1.14), (-2.055, -2.05), c((16, 16, 18)));
    }
    for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let at = v(0.55 * side, 1.02, -2.05);
        body.tube(at, at - Vec3::Z * 0.03, (0.1, 0.1), 14, c(METAL));
        let head = &mut m.part(Role::Lamp(Lamp::Head(k)), at - Vec3::Z * 0.04)[LAMPS];
        head.tube(at - Vec3::Z * 0.026, at - Vec3::Z * 0.04, (0.084, 0.084), 14, Color::WHITE);
        head.ball(at - Vec3::Z * 0.04, v(0.08, 0.08, 0.02), 1, Color::WHITE);
        let turn = v(0.55 * side, 0.83, -2.05);
        body.tube(turn, turn - Vec3::Z * 0.012, (0.05, 0.05), 10, c(DARK));
        m.part(Role::Lamp(Lamp::Turn(side)), turn - Vec3::Z * 0.02)[LAMPS].tube(turn - Vec3::Z * 0.01, turn - Vec3::Z * 0.026, (0.04, 0.04), 10, c(AMBER));
        body.ring(v(0.62 * side, 0.59, -2.16), Quat::from_rotation_z(PI / 2.0), (0.035, 0.012), (8, 4), c(METAL));
    }
    slab(body, (-0.95, 0.95), (0.5, 0.68), (-2.15, -2.05), c(DARK));
    plate(body, v(0.0, 0.59, -2.15), -1.0);
    // Behind.
    slab(body, (-0.95, 0.95), (0.5, 0.68), (2.05, 2.12), c(DARK));
    plate(body, v(-0.5, 0.59, 2.12), 1.0);
    slab(body, (-0.04, 0.04), (0.42, 0.5), (1.95, 2.2), c(DARK));
    body.tube(v(0.0, 0.5, 2.17), v(0.0, 0.53, 2.17), (0.012, 0.012), 6, c(METAL));
    body.ball(v(0.0, 0.55, 2.17), Vec3::splat(0.025), 1, c(METAL));
    for side in [-1.0f32, 1.0] {
        slab(body, span(0.71 * side, 0.91 * side), (0.86, 1.24), (2.05, 2.058), c(DARK));
        let x = span(0.73 * side, 0.89 * side);
        for (lamp, y, color) in [(Lamp::Turn(side), 1.19, c(AMBER)), (Lamp::Tail, 1.1, c(TAIL_RED)), (Lamp::Brake, 1.0, c(BRAKE_RED)), (Lamp::Reverse, 0.91, srgb(236, 238, 240))] {
            slab(&mut m.part(Role::Lamp(lamp), v(0.81 * side, y, 2.06))[LAMPS], x, (y - 0.04, y + 0.04), (2.058, 2.068), color);
        }
    }
    // The tailgate's hinges: their knuckles on the body, the straps on it.
    // (What's on it sunk into it, through its seams' backs.)
    let gate = &mut m.part(Role::Boot, GATE_HINGE)[BODY];
    for y in [0.76f32, 1.3] {
        let knuckle = v(GATE_HINGE.x, y, GATE_HINGE.z);
        body.tube(knuckle - Vec3::Y * 0.04, knuckle + Vec3::Y * 0.04, (0.018, 0.018), 8, c(METAL));
        slab(body, (-0.79, -0.755), (y - 0.03, y + 0.03), (2.05, 2.09), c(DARK));
        slab(gate, (-0.74, -0.42), (y - 0.025, y + 0.025), (2.045, 2.058), c(DARK));
        slab(gate, (-0.74, -0.71), (y - 0.025, y + 0.025), (2.058, 2.09), c(DARK));
    }
    panel(gate, [v(-0.66, 0.72, 2.05), v(0.66, 0.72, 2.05), v(0.66, 1.34, 2.05), v(-0.66, 1.34, 2.05)], Vec3::Z);
    slab(gate, (0.56, 0.66), (1.0, 1.12), (2.045, 2.06), c(DARK));
    slab(gate, (0.58, 0.64), (1.03, 1.09), (2.06, 2.075), c(METAL));
    // The spare, on its carrier.
    slab(gate, (-0.1, 0.1), (0.93, 1.11), (2.05, 2.08), c(DARK));
    gate.tube(v(0.0, 1.02, 2.08), v(0.0, 1.02, 2.17), (0.04, 0.04), 8, c(DARK));
    let (tyre, rim) = wheel(Kind::Jeep, false);
    // (Its outer face, the one with the rim on, out behind.)
    for shape in [tyre, rim] {
        gate.append(shape.turned(Quat::from_rotation_y(-PI / 2.0)).moved(v(0.0, 1.02, 2.31)));
    }
}

/// The jeep's sides. Each door's outline, its hinges, its handle in a
/// recess, a rubber capping along its top; the capping along the tub's
/// top behind it and over the back corner; a flare round the rear arch, a
/// mud flap behind it; the bonnet's clamps and the louvres down its sides,
/// a repeater on each wing. The bonnet's seams, two ribs along it and its
/// hinges; the filler's cap; the aerial on its spring at the left back
/// corner.
pub(super) fn jeep_sides(m: &mut Model, body: &mut Shape) {
    let v = Vec3::new;
    let s = &JEEP;
    for side in [-1.0f32, 1.0] {
        let x = 0.92 * side;
        let out = Vec3::X * side;
        let door = &mut m.part(Role::Door(side), v(0.89 * side, 0.98, -0.8))[BODY];
        panel(door, [v(x, 0.62, -0.8), v(x, 0.62, 0.52), v(x, 1.37, 0.52), v(x, 1.37, -0.8)], out);
        for y in [0.8f32, 1.2] {
            slab(door, span(x, x + 0.02 * side), (y - 0.05, y + 0.05), (-0.79, -0.71), c(METAL));
        }
        slab(door, span(x, x + 0.004 * side), (1.16, 1.23), (0.28, 0.46), c(DARK));
        slab(door, span(x + 0.004 * side, x + 0.018 * side), (1.18, 1.205), (0.3, 0.44), c(METAL));
        slab(door, span(0.855 * side, 0.925 * side), (1.38, 1.392), (-0.79, 0.51), c(DARK));
        slab(body, span(0.855 * side, 0.925 * side), (1.38, 1.392), (0.53, 2.05), c(DARK));
        slab(body, span(0.7 * side, 0.855 * side), (1.38, 1.392), (1.97, 2.05), c(DARK));
        flare(body, (0.92 * side, FLARE.0 * side), (s.wheels[2].1, s.wheel.0), (JEEP_ARCH, JEEP_ARCH + FLARE.1), 0.58, c(DARK));
        slab(body, span(0.72 * side, 1.02 * side), (0.24, 0.58), (1.95, 1.965), c((20, 20, 22)));
        for z in [-1.75f32, -1.1] {
            slab(body, span(0.68 * side, 0.705 * side), (1.08, 1.24), (z - 0.03, z + 0.03), c(METAL));
        }
        for k in 0..4 {
            let z = -1.62 + k as f32 * 0.1;
            slab(body, span(0.68 * side, 0.69 * side), (1.05, 1.19), (z - 0.025, z + 0.025), c((20, 20, 22)));
        }
        let repeater = &mut m.part(Role::Lamp(Lamp::Turn(side)), v(1.085 * side, 0.99, -1.15))[LAMPS];
        slab(repeater, span(1.08 * side, 1.09 * side), (0.968, 1.012), (-1.2, -1.1), c(AMBER));
    }
    let bonnet = m.part(Role::Bonnet, v(0.0, 1.25, -0.9));
    panel(&mut bonnet[BODY], [v(-0.64, 1.25, -2.02), v(0.64, 1.25, -2.02), v(0.64, 1.25, -0.94), v(-0.64, 1.25, -0.94)], Vec3::Y);
    for x in [-0.3f32, 0.3] {
        slab(&mut bonnet[PAINT], (x - 0.025, x + 0.025), (1.25, 1.256), (-1.98, -0.98), Color::WHITE);
        body.tube(v(x - 0.05, 1.25, -0.905), v(x + 0.05, 1.25, -0.905), (0.012, 0.012), 6, c(METAL));
    }
    body.tube(v(-0.92, 1.2, 1.62), v(-0.935, 1.2, 1.62), (0.06, 0.06), 10, c(DARK));
    body.tube(v(-0.935, 1.2, 1.62), v(-0.95, 1.2, 1.62), (0.045, 0.045), 10, c(METAL));
    slab(body, (-0.97, -0.92), (1.2, 1.28), (1.95, 2.01), c(DARK));
    let foot = v(-0.945, 1.28, 1.98);
    let aerial = &mut m.part(Role::Aerial, foot)[BODY];
    aerial.tube(foot, foot + Vec3::Y * 0.08, (0.012, 0.012), 6, c(DARK));
    aerial.tube(foot + Vec3::Y * 0.08, foot + v(0.0, 1.3, 0.1), (0.006, 0.003), 4, c(DARK));
}

/// The jeep's cage: the roll bar behind the front seats (padded across its
/// top, on plates on the tub's capping), stays from it back to the tail,
/// rails from it forward to the windscreen's frame and a grid of bars
/// between them for a roof. The windscreen's hinges at its foot, a mirror
/// on its frame either side, the wipers on its top rail, parked along it.
pub(super) fn jeep_cage(body: &mut Shape) {
    let v = Vec3::new;
    let front = screen(0.0, 2.0).z;
    for x in [-0.87f32, 0.87] {
        for z in [(0.56, 0.68), (1.84, 1.96)] {
            slab(body, (x - 0.06, x + 0.06), (1.392, 1.402), z, c(DARK));
        }
        body.tube(v(x, 1.402, 0.62), v(x, 2.05, 0.62), (0.045, 0.045), 6, c(DARK));
        body.tube(v(x, 1.96, 0.66), v(x, 1.402, 1.9), (0.03, 0.03), 6, c(DARK));
        body.tube(screen(x, 2.0), v(x, 2.05, 0.62), (0.033, 0.033), 5, c(DARK));
    }
    body.tube(screen(-0.87, 2.0), screen(0.87, 2.0), (0.031, 0.031), 5, c(DARK));
    body.tube(v(-0.87, 2.05, 0.62), v(0.87, 2.05, 0.62), (0.04, 0.04), 6, c(DARK));
    body.tube(v(-0.5, 2.05, 0.62), v(0.5, 2.05, 0.62), (0.065, 0.065), 8, c((24, 24, 26)));
    for k in 1..8 {
        let t = k as f32 / 8.0;
        let (y, z) = (2.0 + 0.05 * t, front + (0.62 - front) * t);
        body.tube(v(-0.86, y, z), v(0.86, y, z), (0.014, 0.014), 4, c(DARK));
    }
    for x in [-0.43f32, 0.0, 0.43] {
        body.tube(v(x, 2.005, front), v(x, 2.055, 0.62), (0.012, 0.012), 4, c(DARK));
    }
    let out = screen_out();
    for side in [-1.0f32, 1.0] {
        let foot = screen(0.86 * side, 1.38) + out * 0.03;
        body.tube(foot - Vec3::X * 0.05, foot + Vec3::X * 0.05, (0.016, 0.016), 6, c(METAL));
        // The mirror, on an arm out from the frame, looking back.
        let arm = screen(0.9 * side, 1.66);
        let head = v(1.09 * side, 1.66, arm.z - 0.01);
        body.tube(arm, head - Vec3::X * (0.06 * side), (0.012, 0.012), 5, c(DARK));
        slab(body, span(1.03 * side, 1.15 * side), (1.61, 1.71), (head.z - 0.035, head.z + 0.005), c(DARK));
        slab(body, span(1.04 * side, 1.14 * side), (1.62, 1.7), (head.z + 0.005, head.z + 0.01), srgb(150, 168, 186));
    }
    let on = |x: f32, y: f32, off: f32| screen(x, y) + out * off;
    for x in [-0.46f32, 0.12] {
        body.tube(on(x, 1.94, 0.02), on(x, 1.94, 0.04), (0.012, 0.01), 6, c(DARK));
        // (Parked: lying along the frame's top rail, clear of the glass
        // and of the driver's eyes.)
        body.tube(on(x, 1.94, 0.035), on(x + 0.32, 1.932, 0.03), (0.006, 0.006), 4, c(DARK));
        body.tube(on(x + 0.05, 1.926, 0.024), on(x + 0.41, 1.926, 0.024), (0.009, 0.009), 4, c((20, 20, 22)));
    }
}

/// Under the jeep: its frame (a rail either side, crossmembers between),
/// an axle under each end on its springs, its differential off the middle;
/// the front wheels' knuckles and the rod between them; shock absorbers;
/// the gearbox and the transfer case behind it, under a skid plate, and
/// the shafts from that to each axle; the sump; the exhaust down the right
/// by way of the silencer, over the rear axle and out under the bumper;
/// the tank behind the rear axle.
pub(super) fn jeep_under(body: &mut Shape) {
    let v = Vec3::new;
    let steel = c((64, 62, 62));
    for side in [-1.0f32, 1.0] {
        slab(body, span(0.36 * side, 0.44 * side), (0.53, 0.58), (-2.05, 2.05), steel);
    }
    for z in [(-2.05, -1.97), (-0.1, 0.0), (1.97, 2.05)] {
        slab(body, (-0.36, 0.36), (0.53, 0.58), z, steel);
    }
    for z in [-1.35f32, 1.35] {
        body.tube(v(-0.7, 0.45, z), v(0.7, 0.45, z), (0.04, 0.04), 8, steel);
        body.ball(v(0.16, 0.45, z), v(0.13, 0.13, 0.11), 1, steel);
        for side in [-1.0f32, 1.0] {
            // (Each leaf shorter than the one over it.)
            slab(body, span(0.37 * side, 0.43 * side), (0.51, 0.53), (z - 0.42, z + 0.42), c(DARK));
            slab(body, span(0.37 * side, 0.43 * side), (0.494, 0.51), (z - 0.26, z + 0.26), c(DARK));
        }
    }
    for side in [-1.0f32, 1.0] {
        body.ball(v(0.69 * side, 0.45, -1.35), Vec3::splat(0.06), 1, steel);
        body.tube(v(0.69 * side, 0.42, -1.33), v(0.62 * side, 0.39, -1.18), (0.014, 0.014), 5, steel);
        body.tube(v(0.52 * side, 0.47, -1.25), v(0.47 * side, 0.57, -1.15), (0.022, 0.022), 6, c(DARK));
        body.tube(v(0.55 * side, 0.46, 1.48), v(0.5 * side, 0.575, 1.66), (0.022, 0.022), 6, c(DARK));
    }
    body.tube(v(-0.62, 0.39, -1.18), v(0.62, 0.39, -1.18), (0.016, 0.016), 6, steel);
    slab(body, (-0.1, 0.1), (0.47, 0.58), (-0.82, -0.42), steel);
    slab(body, (0.0, 0.26), (0.44, 0.58), (-0.42, -0.12), steel);
    slab(body, (-0.12, 0.34), (0.41, 0.43), (-0.5, -0.04), c(TRIM));
    body.tube(v(0.16, 0.48, -0.42), v(0.16, 0.45, -1.24), (0.025, 0.025), 6, c(DARK));
    body.tube(v(0.16, 0.48, -0.12), v(0.16, 0.45, 1.24), (0.025, 0.025), 6, c(DARK));
    slab(body, (-0.28, 0.02), (0.49, 0.58), (-1.25, -0.95), steel);
    let pipe = c(TRIM);
    body.tube(v(0.38, 0.79, -1.24), v(0.3, 0.505, -1.0), (0.024, 0.024), 6, pipe);
    body.tube(v(0.3, 0.505, -1.0), v(0.3, 0.505, 0.1), (0.022, 0.022), 6, pipe);
    body.tube(v(0.3, 0.505, 0.1), v(0.3, 0.505, 0.6), (0.06, 0.06), 8, pipe);
    body.tube(v(0.3, 0.505, 0.6), v(0.3, 0.52, 1.6), (0.022, 0.022), 6, pipe);
    body.tube(v(0.3, 0.52, 1.6), v(0.3, 0.43, 1.85), (0.022, 0.022), 6, pipe);
    body.tube(v(0.3, 0.43, 1.85), v(0.3, 0.43, 2.16), (0.026, 0.026), 8, c(METAL));
    body.tube(v(0.3, 0.43, 2.159), v(0.3, 0.43, 2.163), (0.019, 0.019), 8, c((14, 14, 15)));
    slab(body, (-0.34, 0.2), (0.46, 0.58), (1.6, 1.95), steel);
}

/// Under the jeep's bonnet: the engine, the exhaust's pipes gathered down
/// its right; the radiator behind the grille with its cap, the fan before
/// the engine and a hose to it; the air cleaner's drum on its stand on the
/// left, piped in; the battery on the right; the brake's master cylinder
/// on the firewall before the driver.
pub(super) fn jeep_bay(body: &mut Shape) {
    let v = Vec3::new;
    engine(body, v(0.0, 0.63, -1.5), v(0.3, 0.2, 0.4));
    body.tube(v(0.38, 0.79, -1.78), v(0.38, 0.79, -1.24), (0.03, 0.03), 6, c(TRIM));
    slab(body, (-0.42, 0.42), (0.63, 1.15), (-1.99, -1.95), c((30, 30, 33)));
    slab(body, (-0.44, 0.44), (1.15, 1.17), (-2.0, -1.94), c(METAL));
    body.tube(v(0.0, 1.17, -1.97), v(0.0, 1.19, -1.97), (0.025, 0.025), 8, c(METAL));
    body.tube(v(0.0, 0.85, -1.945), v(0.0, 0.85, -1.93), (0.17, 0.17), 10, c(DARK));
    body.tube(v(0.2, 1.08, -1.95), v(0.15, 0.98, -1.9), (0.026, 0.026), 6, c((20, 20, 22)));
    body.tube(v(-0.47, 0.63, -1.15), v(-0.47, 0.95, -1.15), (0.03, 0.03), 6, c(DARK));
    body.tube(v(-0.47, 0.95, -1.15), v(-0.47, 1.09, -1.15), (0.12, 0.12), 10, c(METAL));
    body.tube(v(-0.47, 1.09, -1.15), v(-0.47, 1.105, -1.15), (0.1, 0.1), 10, c(DARK));
    body.tube(v(-0.36, 1.0, -1.15), v(-0.24, 0.98, -1.3), (0.035, 0.035), 6, c(DARK));
    slab(body, (0.4, 0.6), (0.63, 0.8), (-1.12, -0.92), c((30, 30, 33)));
    for (x, colour) in [(0.45f32, (190, 40, 34)), (0.55, (40, 40, 44))] {
        body.tube(v(x, 0.8, -1.02), v(x, 0.82, -1.02), (0.016, 0.016), 6, c(colour));
    }
    body.tube(v(-0.42, 1.05, -0.87), v(-0.42, 1.05, -0.98), (0.035, 0.035), 8, c(METAL));
    slab(body, (-0.47, -0.37), (1.085, 1.14), (-0.97, -0.9), srgb(214, 220, 226));
}

/// The jeep's cabin. The firewall; the dashboard, painted, a padded roll
/// along its top with a grab handle on it for the passenger: its dials and
/// the tell-tales beside them (lit while someone's in it), switches under
/// them, the glovebox. The steering wheel on its column (along its own
/// axis, into the dashboard), shrouded, with its stalks; the pedals; a
/// tunnel down the middle, the gear stick and the transfer case's lever
/// through it in their boots, the handbrake beside it; mats. The front
/// seats on their bases, their backs leaning, headrests on them; the bench
/// behind, a can behind that.
pub(super) fn jeep_cabin(m: &mut Model, body: &mut Shape, paint: &mut Shape, s: &Spec) {
    let v = Vec3::new;
    slab(body, (-0.84, 0.84), (0.68, 1.08), (-0.82, -0.76), c(DARK));
    slab(paint, (-0.84, 0.84), (1.08, 1.32), (-0.82, -0.58), Color::WHITE);
    slab(body, (-0.84, 0.84), (1.32, 1.38), (-0.82, -0.57), c(DARK));
    body.tube(v(-0.835, 1.35, -0.57), v(0.835, 1.35, -0.57), (0.03, 0.03), 6, c(DARK));
    for x in [0.26f32, 0.62] {
        body.tube(v(x, 1.38, -0.7), v(x, 1.46, -0.72), (0.014, 0.014), 5, c(DARK));
    }
    body.tube(v(0.24, 1.46, -0.72), v(0.64, 1.46, -0.72), (0.016, 0.016), 6, c(DARK));
    let dash = v(-0.3, 1.23, -0.58);
    for &(at, r, _) in DIALS[Kind::Jeep as usize] {
        gauge(body, &mut m.part(Role::Lamp(Lamp::Dash), dash)[LAMPS], at, r, c(DIAL_WARM), Quat::IDENTITY);
    }
    let green = srgb(70, 230, 110);
    let lit = |m: &mut Model, lamp: Lamp, x: f32, color: Color| {
        let at = v(x, 1.23, -0.58);
        let part = &mut m.part(Role::Lamp(lamp), at)[LAMPS];
        match lamp {
            // (An arrow, pointing the way it turns.)
            Lamp::Turn(side) => prism(part, &[at + v(0.014 * side, 0.0, 0.0), at + v(-0.01 * side, 0.012, 0.0), at + v(-0.01 * side, -0.012, 0.0)], Vec3::Z * 0.004, color),
            _ => slab(part, (x - 0.011, x + 0.011), (1.219, 1.241), (-0.58, -0.576), color),
        }
    };
    lit(m, Lamp::Turn(-1.0), -0.02, green);
    lit(m, Lamp::Tail, 0.03, srgb(90, 170, 255));
    lit(m, Lamp::Handbrake, 0.08, c(BRAKE_RED));
    lit(m, Lamp::Warning, 0.13, c(AMBER));
    lit(m, Lamp::Turn(1.0), 0.18, green);
    for (x, colour) in [(-0.62f32, DARK), (-0.2, DARK), (-0.12, METAL)] {
        body.tube(v(x, 1.13, -0.58), v(x, 1.13, -0.562), (0.016, 0.014), 8, c(colour));
    }
    panel(body, [v(0.24, 1.12, -0.58), v(0.66, 1.12, -0.58), v(0.66, 1.29, -0.58), v(0.24, 1.29, -0.58)], Vec3::Z);
    body.tube(v(0.45, 1.25, -0.58), v(0.45, 1.25, -0.566), (0.014, 0.014), 6, c(METAL));
    // The wheel on its column, a shroud behind the wheel with a stalk
    // either side.
    let hub = (s.grips[0] + s.grips[1]) * 0.5;
    let along = Quat::from_rotation_x(WHEEL_TILT) * Vec3::NEG_Y;
    steering_wheel_column(body, hub, hub + along * 0.5);
    body.tube(hub + along * 0.05, hub + along * 0.2, (0.045, 0.05), 6, c((28, 28, 31)));
    for side in [-1.0f32, 1.0] {
        let from = hub + along * 0.12;
        let to = from + v(0.15 * side, 0.025, -0.01);
        body.tube(from, to, (0.009, 0.007), 4, c(DARK));
        body.ball(to, Vec3::splat(0.013), 0, c(DARK));
    }
    m.part(Role::Steering, hub)[BODY].append(steering_wheel().moved(hub));
    pedals(m, s);
    gear_stick(m, s);
    handbrake(m, s);
    let boot = c((24, 24, 26));
    slab(body, (-0.12, 0.12), (0.68, 0.8), (-0.76, 0.0), c(DARK));
    let (base, knob) = s.stick;
    m.part(Role::Gear, base)[BODY].tube(base.lerp(knob, 0.33), base.lerp(knob, 0.53), (0.04, 0.015), 6, boot);
    let lever = (v(0.08, 0.68, -0.3), v(0.08, 0.94, -0.36));
    body.tube(lever.0, lever.1, (0.013, 0.013), 5, c(METAL));
    body.ball(lever.1 + v(0.0, 0.02, -0.005), Vec3::splat(0.03), 1, c(DARK));
    body.tube(lever.0.lerp(lever.1, 0.46), lever.0.lerp(lever.1, 0.7), (0.036, 0.014), 6, boot);
    for side in [-1.0f32, 1.0] {
        slab(body, span(0.14 * side, 0.8 * side), (0.683, 0.69), (-0.74, -0.14), c((44, 44, 46)));
    }
    // The front seats: a base on the floor, the cushion, the back leaning
    // as whoever's in it does, a headrest on two stems.
    let lean = Quat::from_rotation_x(0.12);
    for x in [-0.42f32, 0.42] {
        slab(body, (x - 0.18, x + 0.18), (0.68, 0.78), (-0.06, 0.44), c(DARK));
        slab(body, (x - 0.23, x + 0.23), (0.78, 0.92), (-0.12, 0.46), c(SEAT));
        let back = v(x, 1.23, 0.515);
        body.cuboid(back, Vec3::new(0.23, 0.31, 0.045), lean, c(SEAT));
        let top = back + lean * Vec3::Y * 0.31;
        for post in [-0.07f32, 0.07] {
            body.tube(top + v(post, -0.01, 0.0), top + v(post, 0.0, 0.0) + lean * Vec3::Y * 0.07, (0.008, 0.008), 4, c(METAL));
        }
        body.cuboid(top + lean * Vec3::Y * 0.13, Vec3::new(0.12, 0.07, 0.04), lean, c(SEAT));
    }
    // The bench, and a can stood behind it.
    slab(body, (-0.56, 0.56), (0.68, 0.78), (1.1, 1.55), c(DARK));
    slab(body, (-0.58, 0.58), (0.78, 0.92), (1.05, 1.6), c(SEAT));
    body.cuboid(v(0.0, 1.17, 1.65), Vec3::new(0.57, 0.25, 0.04), Quat::from_rotation_x(0.15), c(SEAT));
    let can = srgb(64, 96, 60);
    slab(body, (0.16, 0.5), (0.68, 1.14), (1.74, 1.9), can);
    for x in [0.22f32, 0.4] {
        body.tube(v(x, 1.14, 1.82), v(x, 1.165, 1.82), (0.01, 0.01), 4, can);
    }
    body.tube(v(0.2, 1.17, 1.82), v(0.42, 1.17, 1.82), (0.012, 0.012), 5, can);
    body.tube(v(0.46, 1.14, 1.86), v(0.46, 1.175, 1.86), (0.018, 0.018), 6, c(METAL));
}

/// Where the motorcycle's steering head is (its fork turns about the line
/// through it from the front axle, raked back 18°), and the axle.
pub(super) const HEAD: Vec3 = Vec3::new(0.0, 1.08, -0.47);
pub(super) const AXLE: Vec3 = Vec3::new(0.0, 0.33, -0.72);
/// Where its swingarm pivots.
pub(super) const SWINGARM: Vec3 = Vec3::new(0.0, 0.43, 0.12);
/// How far its wheels are shown going down from where they rest, and up
/// (m): as far as its fork and its swingarm go.
pub(super) const SPRUNG: (f32, f32) = (0.1, 0.08);
/// Where its levers are hinged on its bars (the front brake's, on the
/// right; the clutch's), and how far one turns squeezed right back (rad).
pub(super) const LEVERS: [Vec3; 2] = [Vec3::new(0.205, 1.16, -0.485), Vec3::new(-0.205, 1.16, -0.485)];
pub(super) const SQUEEZE: f32 = 0.28;
/// Its side stand: where it's hinged, and where its foot is put down (on
/// the ground, as far over as it leans on it); which way it lies folded
/// up; how far over it leans on it (rad), and how long putting it down or
/// up takes (s).
pub(super) const STAND: (Vec3, Vec3) = (Vec3::new(-0.12, 0.33, 0.1), Vec3::new(-0.3, 0.039, 0.04));
pub(super) const STAND_FOLDED: Vec3 = Vec3::new(-0.05, 0.6, 1.0);
pub(super) const STAND_LEAN: f32 = 0.13;
pub(super) const STAND_TIME: f32 = 0.5;
/// Someone's over it, to get straight down onto it, with their feet no
/// further than this under its rider's hips (m).
pub(super) const OVER: f32 = 0.15;

/// Its engine's cases, its chrome, its tyres' and grips' rubber.
pub(super) const ALLOY: (u8, u8, u8) = (156, 158, 164);
pub(super) const CHROME: (u8, u8, u8) = (206, 208, 214);
pub(super) const RUBBER: (u8, u8, u8) = (24, 24, 26);

/// The point `along` (m) up the motorcycle's steering axis from its front
/// axle.
pub(super) fn steering(along: f32) -> Vec3 {
    AXLE + (HEAD - AXLE).normalize() * along
}

/// A rounded solid along z (a tank, a seat): through `sections` in order
/// (each where it is along, its middle's height, its half width and half
/// height), round each a superellipse (`square` 2 an ellipse, more for
/// squarer), `sides` sided; its ends closed. Centred on x = 0.
pub(super) fn loft(sections: &[(f32, f32, f32, f32)], square: f32, sides: usize, color: Color) -> Shape {
    let mut s = Shape::default();
    let e = 2.0 / square;
    let ring = |&(z, y, w, h): &(f32, f32, f32, f32)| -> Vec<Vec3> {
        (0..sides)
            .map(|k| {
                let (sin, cos) = (TAU * k as f32 / sides as f32).sin_cos();
                Vec3::new(w * cos.signum() * cos.abs().powf(e), y + h * sin.signum() * sin.abs().powf(e), z)
            })
            .collect()
    };
    let rings: Vec<Vec<Vec3>> = sections.iter().map(ring).collect();
    let middle = |k: usize| Vec3::new(0.0, sections[k].1, sections[k].0);
    for k in 0..rings.len() - 1 {
        let inside = (middle(k) + middle(k + 1)) * 0.5;
        for j in 0..sides {
            let i = (j + 1) % sides;
            s.quad([rings[k][j], rings[k][i], rings[k + 1][i], rings[k + 1][j]], inside, color);
        }
    }
    for (k, toward) in [(0, 1), (rings.len() - 1, rings.len() - 2)] {
        let inside = middle(k).lerp(middle(toward), 0.1);
        for j in 0..sides {
            s.tri(middle(k), rings[k][j], rings[k][(j + 1) % sides], inside, color);
        }
    }
    s
}

/// A band bent round the x axis through `centre` (a mudguard): its
/// `section` (a convex outline, as (across, out from `r`)) swept round
/// from angle `from` to `to` (from straight up, the front positive), in
/// `steps`; its ends closed.
pub(super) fn arc_band(s: &mut Shape, centre: Vec3, r: f32, section: &[(f32, f32)], (from, to): (f32, f32), steps: usize, color: Color) {
    let at = |a: f32, (x, out): (f32, f32)| centre + Vec3::new(x, (r + out) * a.cos(), -(r + out) * a.sin());
    let n = section.len();
    let mid = section.iter().fold((0.0, 0.0), |m, p| (m.0 + p.0 / n as f32, m.1 + p.1 / n as f32));
    let angle = |k: usize| from + (to - from) * k as f32 / steps as f32;
    for k in 0..steps {
        let (a, b) = (angle(k), angle(k + 1));
        let inside = at((a + b) * 0.5, mid);
        for j in 0..n {
            let (p, q) = (section[j], section[(j + 1) % n]);
            s.quad([at(a, p), at(a, q), at(b, q), at(b, p)], inside, color);
        }
    }
    for (a, toward) in [(from, to), (to, from)] {
        let inside = at(a + (toward - a) * 0.02, mid);
        for j in 1..n - 1 {
            s.tri(at(a, section[0]), at(a, section[j]), at(a, section[j + 1]), inside, color);
        }
    }
}

/// Points along a smooth curve through `points`, `n` steps from each to
/// the next: a pipe's bends.
pub(super) fn smooth(points: &[Vec3], n: usize) -> Vec<Vec3> {
    let last = points.len() - 1;
    let mut out = vec![points[0]];
    for k in 0..last {
        let (p0, p1, p2, p3) = (points[k.saturating_sub(1)], points[k], points[k + 1], points[(k + 2).min(last)]);
        for j in 1..=n {
            let t = j as f32 / n as f32;
            let (t2, t3) = (t * t, t * t * t);
            out.push(0.5 * (2.0 * p1 + (p2 - p0) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2 + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t3));
        }
    }
    out
}

/// A pipe through `points`, `r` round, a ball in each bend.
pub(super) fn pipe(s: &mut Shape, points: &[Vec3], r: f32, color: Color) {
    for pair in points.windows(2) {
        s.tube(pair[0], pair[1], (r, r), 8, color);
    }
    for &p in &points[1..points.len() - 1] {
        s.ball(p, Vec3::splat(r), 1, color);
    }
}

/// A lamp's lens, a shallow dome `r` round, its foot at `at`, bulging out
/// along `out` (z, either way).
pub(super) fn lens(s: &mut Shape, at: Vec3, r: f32, out: f32, color: Color) {
    let mut dome = Shape::default();
    lathe(&mut dome, Vec3::ZERO, &[(-0.002, r), (r * 0.35, r * 0.75), (r * 0.5, 0.0)], 12, |_| color);
    s.append(dome.turned(Quat::from_rotation_y(-out * PI / 2.0)).moved(at));
}

/// The motorcycle's wheel: a round-crowned tyre on its rim, the rim's
/// spokes laced to the hub's flanges, crossing from either side; the hub,
/// and (a `back` one) the sprocket on its left. Apart from it, as a car's
/// rim is, what comes off: the brake's disc on its right, drilled. (Not
/// the rim and its spokes, as it was: that left the tyre round nothing.)
pub(super) fn bike_wheel(back: bool) -> (Shape, Shape) {
    let (r, w) = MOTORCYCLE.wheel;
    let h = w * 0.5;
    let (mut tyre, mut rim) = (Shape::default(), Shape::default());
    let bore = 0.215;
    let crown = [(-h, bore), (-h, 0.265), (-h * 0.88, 0.296), (-h * 0.6, 0.316), (-h * 0.25, r), (h * 0.25, r), (h * 0.6, 0.316), (h * 0.88, 0.296), (h, 0.265), (h, bore), (-h, bore)];
    lathe(&mut tyre, Vec3::ZERO, &crown, 20, |_| c((28, 28, 30)));
    let hub = [(-0.062, 0.0), (-0.062, 0.028), (-0.042, 0.032), (-0.04, 0.052), (-0.032, 0.052), (-0.03, 0.036), (0.03, 0.036), (0.032, 0.052), (0.04, 0.052), (0.042, 0.032), (0.062, 0.028), (0.062, 0.0)];
    lathe(&mut tyre, Vec3::ZERO, &hub, 12, |_| c(ALLOY));
    // The disc on its carrier, bolted on, drilled in two rings.
    lathe(&mut tyre, Vec3::ZERO, &[(0.058, 0.026), (0.058, 0.078), (0.072, 0.078), (0.072, 0.026), (0.058, 0.026)], 10, |_| c(DARK));
    let (d0, d1) = (BIKE_DISC - 0.003, BIKE_DISC + 0.003);
    lathe(&mut rim, Vec3::ZERO, &[(d0, 0.074), (d0, 0.135), (d1, 0.135), (d1, 0.074), (d0, 0.074)], 24, |_| c((150, 150, 154)));
    let round = |x: f32, r: f32, a: f32| Vec3::new(x, r * a.cos(), r * a.sin());
    for k in 0..12 {
        for (out, turn) in [(0.098, 0.0), (0.12, 0.26)] {
            let a = TAU * k as f32 / 12.0 + turn;
            let at = round(0.078, out, a);
            let (up, across) = (round(0.0, 0.005, a), round(0.0, 0.005, a + PI / 2.0));
            rim.quad([at - up - across, at - up + across, at + up + across, at + up - across], at - Vec3::X, c((20, 20, 22)));
        }
    }
    for k in 0..5 {
        let a = TAU * k as f32 / 5.0;
        tyre.tube(round(0.07, 0.052, a), round(0.079, 0.052, a), (0.006, 0.006), 6, c(METAL));
    }
    if back {
        // The sprocket, its teeth round it, holes through it, on its carrier.
        lathe(&mut tyre, Vec3::ZERO, &[(-0.074, 0.026), (-0.074, 0.05), (-0.06, 0.05), (-0.06, 0.026), (-0.074, 0.026)], 10, |_| c(DARK));
        let steel = c((112, 112, 116));
        lathe(&mut tyre, Vec3::ZERO, &[(-0.079, 0.045), (-0.079, 0.094), (-0.071, 0.094), (-0.071, 0.045), (-0.079, 0.045)], 18, |_| steel);
        for k in 0..36 {
            let a = TAU * k as f32 / 36.0;
            tyre.cuboid(round(-0.075, 0.099, a), Vec3::new(0.0035, 0.0062, 0.0042), Quat::from_rotation_x(a), steel);
        }
        for k in 0..5 {
            let a = TAU * (k as f32 + 0.5) / 5.0;
            let p = |r: f32, da: f32| round(-0.0802, r, a + da);
            tyre.quad([p(0.056, -0.22), p(0.056, 0.22), p(0.082, 0.18), p(0.082, -0.18)], Vec3::ZERO, c((20, 20, 22)));
        }
    }
    // The rim, flanged either side of the tyre's bead, and the spokes from
    // the hub's flanges to its well, each leaning round the way the other
    // side's don't.
    let band = [(-0.07, 0.2), (-0.07, 0.226), (-0.064, 0.226), (-0.064, 0.214), (0.064, 0.214), (0.064, 0.226), (0.07, 0.226), (0.07, 0.2), (-0.07, 0.2)];
    lathe(&mut tyre, Vec3::ZERO, &band, 24, |_| c(CHROME));
    for k in 0..32 {
        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
        let a = TAU * k as f32 / 32.0;
        tyre.tube(round(0.036 * side, 0.05, a + 0.32 * side), round(0.012 * side, 0.205, a), (0.0026, 0.0026), 4, c(CHROME));
    }
    (tyre, rim)
}

/// The motorcycle: a roadster, its twin's cylinders upright in a cradle
/// frame, a tank over them, a bench seat behind on a painted tail; round
/// lamps; a pipe down either side; wire wheels with discs, the back one
/// driven by a chain. Its fork (sliders, mudguard and brake), swingarm,
/// levers and side stand are parts of their own, moving as they're worked
/// ([`Vehicle::control`]); its headlamp, indicators and dials ride on its
/// bars.
pub(super) fn motorcycle() -> Vec<Part> {
    let mut m = Model::default();
    let [mut body, mut paint, glass, lamps] = [(); 4].map(|_| Shape::default());
    let v = Vec3::new;
    let w = Color::WHITE;
    // The tank: its front low, under the top yoke's sweep at full lock,
    // swelling back over the engine and narrowing to the seat; its cap,
    // knee pads and badges.
    let tank = [(-0.4, 0.985, 0.07, 0.06), (-0.33, 1.0, 0.12, 0.075), (-0.24, 1.03, 0.152, 0.108), (-0.12, 1.035, 0.16, 0.11), (-0.02, 1.02, 0.142, 0.096), (0.06, 1.0, 0.1, 0.075), (0.1, 0.99, 0.06, 0.05)];
    paint.append(loft(&tank, 2.6, 16, w));
    body.tube(v(0.0, 1.128, -0.15), v(0.0, 1.151, -0.15), (0.034, 0.034), 12, c(CHROME));
    body.tube(v(0.0, 1.151, -0.15), v(0.0, 1.156, -0.15), (0.024, 0.024), 12, c(METAL));
    for side in [-1.0f32, 1.0] {
        slab(&mut body, span(0.12 * side, 0.146 * side), (0.985, 1.055), (-0.07, 0.03), c(RUBBER));
        slab(&mut body, span(0.148 * side, 0.159 * side), (1.02, 1.05), (-0.23, -0.15), c(CHROME));
    }
    // The seat; under it, the side covers over the airbox and the battery,
    // a badge on each; the tail behind them.
    let seat = [(0.04, 0.925, 0.07, 0.03), (0.1, 0.94, 0.12, 0.045), (0.3, 0.945, 0.135, 0.05), (0.5, 0.955, 0.135, 0.05), (0.72, 0.965, 0.12, 0.045), (0.8, 0.958, 0.085, 0.035)];
    body.append(loft(&seat, 3.0, 16, c((30, 30, 33))));
    slab(&mut body, (-0.1, 0.1), (0.64, 0.86), (0.06, 0.38), c(DARK));
    for side in [-1.0f32, 1.0] {
        let cover = [(0.1, 0.7), (0.17, 0.66), (0.3, 0.66), (0.36, 0.72), (0.36, 0.83), (0.3, 0.87), (0.1, 0.875)].map(|(z, y)| v(0.115 * side, y, z));
        prism(&mut paint, &cover, Vec3::X * (0.016 * side), w);
        slab(&mut body, span(0.131 * side, 0.134 * side), (0.76, 0.785), (0.18, 0.28), c(CHROME));
    }
    let tail = [(0.36, 0.86, 0.105, 0.04), (0.7, 0.875, 0.1, 0.05), (0.86, 0.885, 0.085, 0.045), (0.93, 0.89, 0.065, 0.035)];
    paint.append(loft(&tail, 3.0, 16, w));
    bike_frame(&mut body);
    bike_engine(&mut body);
    bike_exhaust(&mut body);
    bike_front(&mut m);
    bike_back(&mut m, &mut body);
    m.shell([body, paint, glass, lamps], (-0.45, 0.45));
    m.done()
}

/// The motorcycle's frame: the head tube, between the yokes; the backbone
/// from it under the tank; a down tube either side, round under the
/// engine (a cradle) and up behind it, through the plates the swingarm
/// pivots in, to the seat; the rails under the seat, stayed from the
/// plates; crossmembers. The horn under the head; the footpegs, the back
/// brake's pedal and the gear lever; the side stand's bracket.
pub(super) fn bike_frame(body: &mut Shape) {
    let v = Vec3::new;
    let frame = c(DARK);
    body.tube(steering(0.6), steering(0.775), (0.03, 0.03), 8, frame);
    body.tube(steering(0.74), v(0.0, 0.97, 0.1), (0.024, 0.024), 8, frame);
    for side in [-1.0f32, 1.0] {
        let x = |a: f32| a * side;
        let down = [steering(0.63) + v(x(0.02), 0.0, 0.01), v(x(0.065), 0.64, -0.425), v(x(0.065), 0.37, -0.335), v(x(0.065), 0.29, -0.24), v(x(0.065), 0.29, 0.02), v(x(0.08), 0.36, 0.11), v(x(0.085), 0.6, 0.14), v(x(0.08), 0.93, 0.11)];
        pipe(body, &smooth(&down, 3), 0.017, frame);
        body.tube(v(x(0.08), 0.93, 0.11), v(x(0.085), 0.915, 0.86), (0.016, 0.016), 6, frame);
        body.tube(v(x(0.085), 0.58, 0.16), v(x(0.085), 0.915, 0.55), (0.015, 0.015), 6, frame);
        slab(body, span(x(0.077), x(0.095)), (0.36, 0.56), (0.07, 0.19), frame);
        // The shock absorber's top bolt, out from the rail.
        body.tube(v(x(0.08), 0.895, 0.6), v(x(0.158), 0.895, 0.6), (0.009, 0.009), 6, c(METAL));
        // The footpeg on its hanger, rubbered.
        slab(body, span(x(0.095), x(0.106)), (0.38, 0.47), (-0.03, 0.09), frame);
        body.tube(v(x(0.1), 0.41, 0.02), v(x(0.28), 0.41, 0.02), (0.011, 0.011), 6, c(METAL));
        body.tube(v(x(0.15), 0.41, 0.02), v(x(0.274), 0.41, 0.02), (0.018, 0.018), 8, c(RUBBER));
    }
    for (y, z) in [(0.915, 0.86), (0.92, 0.5), (0.29, -0.1)] {
        body.tube(v(-0.085, y, z), v(0.085, y, z), (0.013, 0.013), 6, frame);
    }
    body.tube(SWINGARM - Vec3::X * 0.138, SWINGARM + Vec3::X * 0.138, (0.011, 0.011), 6, c(METAL));
    // The horn, under the lower yoke, on a bracket from the down tubes.
    body.tube(v(0.0, 0.82, -0.537), v(0.0, 0.82, -0.517), (0.032, 0.026), 12, c(DARK));
    body.tube(v(0.0, 0.82, -0.542), v(0.0, 0.82, -0.535), (0.022, 0.022), 12, c(METAL));
    slab(body, (-0.06, 0.06), (0.805, 0.835), (-0.512, -0.49), frame);
    // The back brake's pedal under the right foot; the gear lever under
    // the left's toe, on its shaft out of the case.
    pipe(body, &[v(0.11, 0.41, 0.0), v(0.165, 0.4, -0.1), v(0.19, 0.405, -0.135)], 0.008, c(METAL));
    body.cuboid(v(0.2, 0.408, -0.14), v(0.026, 0.007, 0.02), Quat::IDENTITY, c(METAL));
    body.tube(v(-0.125, 0.475, -0.04), v(-0.155, 0.475, -0.04), (0.01, 0.01), 6, c(METAL));
    body.tube(v(-0.15, 0.475, -0.04), v(-0.17, 0.47, -0.15), (0.007, 0.007), 5, c(METAL));
    body.tube(v(-0.165, 0.475, -0.15), v(-0.235, 0.475, -0.15), (0.009, 0.009), 6, c(RUBBER));
    // The side stand's bracket, off the cradle.
    slab(body, (-0.135, -0.07), (0.31, 0.35), (0.08, 0.12), frame);
}

/// The motorcycle's engine: an air-cooled twin, its cylinders leaning
/// forward, finned, and the head finned too under its polished rocker
/// cover; the crankcase, the alternator's cover on its left and the
/// clutch's on its right, the gearbox narrower behind (its sprocket out on
/// the left under a cover); the carburettors behind the head into the
/// airbox; the starter behind the cylinders.
pub(super) fn bike_engine(body: &mut Shape) {
    let v = Vec3::new;
    let case = c(ALLOY);
    let crank = [(-0.28, 0.42), (-0.25, 0.36), (-0.19, 0.335), (-0.02, 0.335), (-0.02, 0.56), (-0.24, 0.56), (-0.28, 0.5)].map(|(z, y)| v(-0.13, y, z));
    prism(body, &crank, Vec3::X * 0.26, case);
    let gearbox = [(-0.06, 0.345), (0.09, 0.345), (0.09, 0.53), (-0.06, 0.53)].map(|(z, y)| v(-0.065, y, z));
    prism(body, &gearbox, Vec3::X * 0.13, case);
    lathe(body, v(-0.13, 0.445, -0.17), &[(-0.036, 0.0), (-0.035, 0.04), (-0.026, 0.074), (-0.012, 0.088), (0.004, 0.09)], 14, |_| case);
    body.tube(v(-0.163, 0.445, -0.17), v(-0.168, 0.445, -0.17), (0.03, 0.03), 12, c(CHROME));
    lathe(body, v(0.13, 0.45, -0.115), &[(-0.004, 0.095), (0.012, 0.093), (0.025, 0.08), (0.034, 0.045), (0.036, 0.0)], 14, |_| case);
    body.tube(v(0.159, 0.5, -0.09), v(0.169, 0.5, -0.09), (0.014, 0.014), 8, c(DARK));
    body.tube(v(-0.086, 0.42, 0.05), v(-0.1, 0.42, 0.05), (0.068, 0.068), 12, c((58, 58, 62)));
    // The cylinders and the head, finned.
    let tilt = Quat::from_rotation_x(-0.21);
    let (up, back) = (tilt * Vec3::Y, tilt * Vec3::Z);
    let base = v(0.0, 0.55, -0.15);
    let core = c((62, 62, 66));
    body.cuboid(base + up * 0.11, v(0.112, 0.11, 0.068), tilt, core);
    for k in 0..7 {
        body.cuboid(base + up * (0.03 + k as f32 * 0.03), v(0.138, 0.0045, 0.092), tilt, case);
    }
    body.cuboid(base + up * 0.272, v(0.118, 0.052, 0.072), tilt, core);
    for k in 0..3 {
        body.cuboid(base + up * (0.246 + k as f32 * 0.026), v(0.142, 0.0045, 0.096), tilt, case);
    }
    body.cuboid(base + up * 0.338, v(0.1, 0.016, 0.06), tilt, c((196, 198, 204)));
    for x in [-0.07f32, 0.07] {
        for z in [-0.04f32, 0.04] {
            body.tube(base + up * 0.352 + back * z + Vec3::X * x, base + up * 0.36 + back * z + Vec3::X * x, (0.007, 0.007), 6, c(METAL));
        }
        // A spark plug's cap and lead, at the head's back.
        let plug = base + up * 0.3 + back * 0.07 + Vec3::X * x;
        body.tube(plug, plug + back * 0.03 + up * 0.02, (0.011, 0.011), 6, c(RUBBER));
        // The carburettor, its float bowl under it, a rubber into the airbox.
        let intake = base + up * 0.27 + back * 0.06 + Vec3::X * x;
        body.tube(intake, v(x, 0.8, -0.03), (0.026, 0.026), 8, case);
        body.cuboid(v(x, 0.765, -0.085), v(0.024, 0.02, 0.026), Quat::IDENTITY, case);
        body.tube(v(x, 0.8, -0.035), v(x, 0.78, 0.07), (0.022, 0.022), 8, c(RUBBER));
    }
    body.tube(v(-0.07, 0.59, 0.0), v(0.07, 0.59, 0.0), (0.035, 0.035), 10, c(DARK));
}

/// The motorcycle's exhaust: from each port at the head's front, a pipe
/// down before the engine (outside the down tubes, clear of the front
/// tyre), under it beside the cradle and back to a silencer, rising
/// gently along its side to its tail.
pub(super) fn bike_exhaust(body: &mut Shape) {
    let v = Vec3::new;
    let chrome = c(CHROME);
    let tilt = Quat::from_rotation_x(-0.21);
    let port = v(0.0, 0.55, -0.15) + tilt * v(0.0, 0.27, -0.06);
    for side in [-1.0f32, 1.0] {
        let x = |a: f32| a * side;
        let start = port + Vec3::X * x(0.06);
        body.tube(start, start - tilt * Vec3::Z * 0.03, (0.027, 0.027), 8, chrome);
        let path = [start, start + v(x(0.012), -0.04, -0.06), v(x(0.105), 0.62, -0.355), v(x(0.122), 0.46, -0.34), v(x(0.13), 0.34, -0.3), v(x(0.15), 0.29, -0.18), v(x(0.18), 0.29, 0.04), v(x(0.2), 0.305, 0.22), v(x(0.2), 0.312, 0.29)];
        pipe(body, &smooth(&path, 3), 0.019, chrome);
        body.tube(v(x(0.2), 0.312, 0.28), v(x(0.2), 0.322, 0.36), (0.02, 0.044), 10, chrome);
        body.tube(v(x(0.2), 0.322, 0.36), v(x(0.2), 0.39, 0.9), (0.044, 0.044), 10, chrome);
        body.tube(v(x(0.2), 0.39, 0.9), v(x(0.2), 0.394, 0.935), (0.044, 0.03), 10, chrome);
        body.tube(v(x(0.2), 0.394, 0.93), v(x(0.2), 0.395, 0.939), (0.018, 0.018), 8, c((14, 14, 15)));
    }
}

/// The motorcycle's front. On its bars (turning about its steering axis):
/// the yokes, the stanchions through them, capped; the headlamp between
/// those on its ears, an indicator out either side; the dials in their
/// pods, the tell-tales between them; the handlebar on its risers, its
/// grips, switches and throttle, the front brake's master cylinder and the
/// clutch's perch, the mirrors on their stems, the cables and the brake's
/// hose. The levers on their own, hinged on their perches; the fork's
/// sliders on their own (sliding on the stanchions): the axle through their
/// feet, the brake's caliper on the right one, the mudguard stayed between.
pub(super) fn bike_front(m: &mut Model) {
    let v = Vec3::new;
    let s = &MOTORCYCLE;
    let mut bars = Shape::default();
    let rake = Quat::from_rotation_arc(Vec3::Y, (HEAD - AXLE).normalize());
    bars.cuboid(steering(0.79), v(0.15, 0.013, 0.036), rake, c(ALLOY));
    bars.cuboid(steering(0.58), v(0.15, 0.016, 0.042), rake, c(ALLOY));
    bars.tube(steering(0.8), steering(0.82), (0.017, 0.017), 6, c(CHROME));
    for side in [-1.0f32, 1.0] {
        let x = Vec3::X * (0.115 * side);
        bars.tube(steering(0.12) + x, steering(0.806) + x, (0.019, 0.019), 8, c(CHROME));
        bars.tube(steering(0.8) + x, steering(0.824) + x, (0.021, 0.021), 8, c(DARK));
        bars.tube(steering(0.665) + x, steering(0.705) + x, (0.025, 0.025), 8, c(DARK));
        bars.tube(v(0.075 * side, 0.98, -0.6), steering(0.685) + x * 0.85, (0.01, 0.01), 6, c(DARK));
        bars.tube(steering(0.66) + x * 1.15, v(0.19 * side, 0.955, -0.585), (0.007, 0.007), 5, c(DARK));
        bars.tube(v(0.2 * side, 0.955, -0.565), v(0.2 * side, 0.955, -0.6), (0.026, 0.033), 12, c(DARK));
        lens(&mut m.part(Role::Lamp(Lamp::Turn(side)), steering(0.66))[LAMPS], v(0.2 * side, 0.955, -0.6), 0.031, -1.0, c(AMBER));
    }
    // The headlamp: its shell, the chrome rim, the lens.
    let lamp = v(0.0, 0.98, -0.66);
    let ahead = Quat::from_rotation_y(PI / 2.0);
    let mut shell = Shape::default();
    lathe(&mut shell, Vec3::ZERO, &[(-0.11, 0.0), (-0.108, 0.035), (-0.08, 0.068), (-0.035, 0.086), (0.0, 0.089)], 16, |_| c(DARK));
    lathe(&mut shell, Vec3::ZERO, &[(-0.006, 0.081), (-0.006, 0.097), (0.01, 0.097), (0.016, 0.087), (0.016, 0.081), (-0.006, 0.081)], 16, |_| c(CHROME));
    bars.append(shell.turned(ahead).moved(lamp));
    let mut glass = Shape::default();
    lathe(&mut glass, Vec3::ZERO, &[(0.004, 0.083), (0.016, 0.07), (0.024, 0.04), (0.027, 0.0)], 16, |_| Color::WHITE);
    m.part(Role::Lamp(Lamp::Head(0)), steering(0.7))[LAMPS].append(glass.turned(ahead).moved(lamp));
    // The dials, looking up at the rider, in their pods on a bracket off
    // the top yoke; between them the tell-tales: the indicators' arrows,
    // the lights' and the engine's warning.
    let face = dial_face(Kind::Motorcycle);
    let out = face * Vec3::Z;
    let mut dials = Shape::default();
    for &(at, r, _) in DIALS[Kind::Motorcycle as usize] {
        bars.tube(at - out * 0.05, at, (r * 1.12, r * 1.12), 12, c(DARK));
        gauge(&mut bars, &mut dials, at, r, srgb(236, 238, 228), face);
    }
    m.part(Role::Lamp(Lamp::Dash), steering(0.83))[LAMPS].append(dials);
    bars.cuboid(v(0.0, 1.085, -0.535), v(0.09, 0.006, 0.035), Quat::IDENTITY, c(DARK));
    let mid = v(0.0, 1.13, -0.53);
    bars.cuboid(mid + out * 0.004, v(0.016, 0.034, 0.004), face, c(DARK));
    for (lamp, x, y, color) in [(Lamp::Turn(-1.0), -0.0075, 0.016, srgb(70, 230, 110)), (Lamp::Turn(1.0), 0.0075, 0.016, srgb(70, 230, 110)), (Lamp::Tail, -0.0075, -0.012, srgb(90, 170, 255)), (Lamp::Warning, 0.0075, -0.012, c(AMBER))] {
        let at = mid + face * v(x, y, 0.0) + out * 0.008;
        let part = &mut m.part(Role::Lamp(lamp), steering(0.82))[LAMPS];
        match lamp {
            // (An arrow, pointing the way it turns.)
            Lamp::Turn(side) => prism(part, &[at + face * v(0.0065 * side, 0.0, 0.0), at + face * v(-0.005 * side, 0.0065, 0.0), at + face * v(-0.005 * side, -0.0065, 0.0)], out * 0.003, color),
            _ => part.cuboid(at + out * 0.0015, v(0.0055, 0.0055, 0.0015), face, color),
        }
    }
    // The handlebar, swept back to the grips, on its risers.
    let along = |side: f32| v(side, 0.0, 0.3).normalize();
    let [gl, gr] = s.grips;
    let bar = [gl + along(-1.0) * 0.07, gl - along(-1.0) * 0.07, v(-0.12, 1.15, -0.468), v(0.12, 1.15, -0.468), gr - along(1.0) * 0.07, gr + along(1.0) * 0.07];
    pipe(&mut bars, &smooth(&bar, 3), 0.011, c(CHROME));
    for (g, side) in [(gl, -1.0f32), (gr, 1.0)] {
        let a = along(side);
        let turn = Quat::from_rotation_arc(Vec3::X * side, a);
        bars.tube(g - a * 0.06, g + a * 0.06, (0.017, 0.017), 8, c(RUBBER));
        bars.tube(g + a * 0.059, g + a * 0.075, (0.013, 0.013), 8, c(CHROME));
        bars.cuboid(g - a * 0.093, v(0.017, 0.02, 0.022), turn, c(DARK));
        bars.cuboid(v(0.045 * side, 1.12, -0.468), v(0.016, 0.03, 0.016), Quat::IDENTITY, c(ALLOY));
        bars.cuboid(v(0.045 * side, 1.15, -0.468), v(0.019, 0.017, 0.019), Quat::IDENTITY, c(ALLOY));
        // The perch: on the right the front brake's master cylinder, its
        // reservoir on it; on the left the clutch's; the mirror's stem up
        // from it, its head looking back.
        let perch = g - a * 0.125;
        bars.tube(perch - a * 0.01, perch + a * 0.01, (0.016, 0.016), 8, c(DARK));
        if side > 0.0 {
            bars.cuboid(perch + v(0.0, 0.016, -0.028), v(0.03, 0.016, 0.02), turn, c(DARK));
            bars.cuboid(perch + v(0.0, 0.042, -0.024), v(0.018, 0.012, 0.016), turn, c(ALLOY));
        } else {
            bars.cuboid(perch + v(0.0, 0.008, -0.025), v(0.02, 0.012, 0.02), turn, c(DARK));
        }
        bars.tube(perch + v(0.0, 0.01, -0.012), v(0.3 * side, 1.29, -0.505), (0.0065, 0.0065), 5, c(CHROME));
        bars.tube(v(0.315 * side, 1.325, -0.518), v(0.315 * side, 1.325, -0.495), (0.046, 0.046), 12, c(DARK));
        bars.tube(v(0.315 * side, 1.325, -0.497), v(0.315 * side, 1.325, -0.491), (0.04, 0.04), 12, srgb(150, 168, 186));
        // The cable (the throttle's on the right, the clutch's on the left)
        // down to the head.
        let from = if side > 0.0 { g - a * 0.066 + v(0.0, -0.016, -0.01) } else { perch + v(0.0, -0.005, -0.03) };
        pipe(&mut bars, &smooth(&[from, v(0.19 * side, 1.04, -0.475), v(0.12 * side, 0.95, -0.47), v(0.05 * side, 0.93, -0.465)], 3), 0.0045, c(RUBBER));
        // The levers, out in front of the grips.
        let k = if side > 0.0 { 0 } else { 1 };
        let pivot = LEVERS[k];
        let lever = &mut m.part(Role::Lever(k), pivot)[BODY];
        let tip = v(0.335 * side, 1.155, -0.462);
        pipe(lever, &[pivot, pivot + v(0.035 * side, -0.002, -0.006), tip], 0.0065, c(METAL));
        lever.ball(tip, Vec3::splat(0.009), 1, c(METAL));
        lever.tube(pivot - Vec3::Y * 0.012, pivot + Vec3::Y * 0.012, (0.008, 0.008), 6, c(DARK));
    }
    let perch = gr - along(1.0) * 0.125;
    pipe(&mut bars, &smooth(&[perch + v(0.0, 0.012, -0.046), v(0.2, 1.08, -0.53), v(0.17, 0.95, -0.56), v(0.155, 0.76, -0.555)], 3), 0.005, c(RUBBER));
    m.part(Role::Bars, HEAD)[BODY].append(bars);
    // The fork's sliders, a dust seal at each one's top; the axle through
    // their feet; the brake's caliper on its mount behind the right one,
    // its hose; the mudguard, stayed to them.
    let [mut fork, mut guard] = [Shape::default(), Shape::default()];
    for side in [-1.0f32, 1.0] {
        let x = Vec3::X * (0.115 * side);
        fork.tube(steering(-0.035) + x, steering(0.36) + x, (0.028, 0.028), 8, c((52, 52, 56)));
        fork.tube(steering(0.355) + x, steering(0.375) + x, (0.031, 0.031), 8, c(RUBBER));
        fork.tube(AXLE + x * 1.25, AXLE + x * 1.36, (0.016, 0.016), 6, c(METAL));
        let on = |a: f32| AXLE + v(0.074 * side, 0.375 * a.cos(), -0.375 * a.sin());
        fork.tube(on(0.45), steering(0.26) + x * 0.8, (0.005, 0.005), 5, c(CHROME));
        fork.tube(on(-0.15), steering(0.355) + x * 0.8, (0.006, 0.006), 5, c(CHROME));
    }
    fork.tube(AXLE - Vec3::X * 0.15, AXLE + Vec3::X * 0.15, (0.011, 0.011), 6, c(METAL));
    let back = v(0.0, 0.45, 0.89).normalize();
    let turn = Quat::from_rotation_arc(Vec3::Y, back);
    fork.cuboid(AXLE + back * 0.112 + Vec3::X * 0.084, v(0.022, 0.02, 0.038), turn, c((64, 64, 68)));
    fork.cuboid(AXLE + back * 0.07 + Vec3::X * 0.105, v(0.008, 0.045, 0.026), turn, c(DARK));
    pipe(&mut fork, &smooth(&[AXLE + back * 0.13 + v(0.1, 0.0, 0.0), v(0.15, 0.55, -0.6), v(0.155, 0.78, -0.552)], 3), 0.005, c(RUBBER));
    let section = [(-0.075, 0.0), (-0.075, 0.01), (-0.05, 0.018), (0.05, 0.018), (0.075, 0.01), (0.075, 0.0)];
    arc_band(&mut guard, AXLE, 0.36, &section, (1.15, -0.55), 14, Color::WHITE);
    let fork_part = m.part(Role::Fork, HEAD);
    fork_part[BODY].append(fork);
    fork_part[PAINT].append(guard);
}

/// The motorcycle's back. The swingarm, on its own: its arms from the
/// pivot, the brace between them, the axle through their ends with its
/// adjusters; the chain from the gearbox's sprocket round the wheel's, a
/// guard over it; the back brake's caliper on its carrier, stayed to the
/// arm; the shock absorbers' feet. On the frame: the shock absorbers up to
/// the rails, their springs round them; the mudguard over the tyre; the
/// tail lamp over the brake lamp at the tail's end, the plate under them
/// on its bracket with its lamp, the indicators out either side; the grab
/// rail round the seat's back; the pillion's pegs, a stay from each to the
/// silencer under it. The side stand, on its own.
pub(super) fn bike_back(m: &mut Model, body: &mut Shape) {
    let v = Vec3::new;
    let s = &MOTORCYCLE;
    let frame = c(DARK);
    let mut arm = Shape::default();
    let axle = v(0.0, s.wheel.0, s.wheels[1].1);
    let dir = (axle - SWINGARM).normalize();
    let along = Quat::from_rotation_arc(Vec3::Z, dir);
    arm.tube(SWINGARM - Vec3::X * 0.13, SWINGARM + Vec3::X * 0.13, (0.022, 0.022), 8, frame);
    arm.tube(SWINGARM + dir * 0.17 - Vec3::X * 0.115, SWINGARM + dir * 0.17 + Vec3::X * 0.115, (0.016, 0.016), 6, frame);
    arm.tube(axle - Vec3::X * 0.15, axle + Vec3::X * 0.15, (0.011, 0.011), 6, c(METAL));
    for side in [-1.0f32, 1.0] {
        let x = Vec3::X * (0.115 * side);
        let (from, to) = (SWINGARM + x + dir * 0.015, axle + x - dir * 0.05);
        arm.cuboid((from + to) * 0.5, v(0.014, 0.024, from.distance(to) * 0.5), along, frame);
        arm.cuboid(axle + x - dir * 0.01, v(0.018, 0.03, 0.055), along, frame);
        arm.tube(axle + x + dir * 0.045, axle + x + dir * 0.06, (0.005, 0.005), 6, c(METAL));
        arm.tube(axle + x * 1.25, axle + x * 1.36, (0.016, 0.016), 6, c(METAL));
        // The shock absorber: its foot on a lug on the arm (its eye, the
        // damper, the spring's seat), the rest on the frame (its rod into
        // the damper, the spring, its top and eye).
        let (foot, top) = (v(0.138 * side, 0.4, 0.64), v(0.138 * side, 0.895, 0.6));
        let up = (top - foot).normalize();
        slab(&mut arm, span(0.129 * side, 0.147 * side), (0.355, 0.4), (0.625, 0.655), frame);
        arm.tube(foot - Vec3::X * (0.014 * side), foot + Vec3::X * (0.014 * side), (0.014, 0.014), 8, c(METAL));
        arm.tube(foot + up * 0.012, foot + up * 0.14, (0.02, 0.02), 8, frame);
        arm.tube(foot + up * 0.12, foot + up * 0.13, (0.036, 0.036), 10, c(METAL));
        body.tube(foot + up * 0.02, top - up * 0.06, (0.009, 0.009), 6, c(CHROME));
        let coil = Quat::from_rotation_arc(Vec3::Y, up);
        for k in 0..9 {
            body.ring(foot + up * (0.15 + k as f32 * 0.034), coil, (0.031, 0.0055), (10, 4), c(CHROME));
        }
        body.tube(top - up * 0.075, top - up * 0.012, (0.03, 0.026), 10, frame);
        body.tube(top - Vec3::X * (0.012 * side), top + Vec3::X * (0.012 * side), (0.014, 0.014), 8, frame);
    }
    // The back brake's caliper, below the axle ahead of it, its carrier off
    // the axle and its stay to the arm.
    let down = v(0.0, -0.52, -0.85).normalize();
    let turn = Quat::from_rotation_arc(Vec3::Y, down);
    let caliper = axle + down * 0.112 + Vec3::X * 0.084;
    arm.cuboid(caliper, v(0.022, 0.02, 0.036), turn, c((64, 64, 68)));
    arm.cuboid(axle + down * 0.06 + Vec3::X * 0.105, v(0.006, 0.05, 0.022), turn, frame);
    arm.tube(caliper + v(0.02, 0.0, -0.02), v(0.115, 0.36, 0.42), (0.006, 0.006), 5, frame);
    // The chain: its runs between the sprockets (their touching lines),
    // their links, and round the back of the wheel's; a guard over the top
    // run.
    let (a, ra, b, rb) = (Vec2::new(0.05, 0.42), 0.045, Vec2::new(axle.z, axle.y), 0.1);
    let x = -0.076;
    let at = |q: Vec2| v(x, q.y, q.x);
    let u = (b - a).normalize();
    let (cos, p) = ((rb - ra) / a.distance(b), Vec2::new(-u.y, u.x));
    let sin = (1.0 - cos * cos).sqrt();
    let [low, high] = [sin, -sin].map(|sn| {
        let n = u * cos + p * sn;
        (a - n * ra, b - n * rb)
    });
    let (links, plates) = (c((44, 44, 48)), c((96, 96, 102)));
    for (from, to) in [low, high] {
        let (f, t) = (at(from), at(to));
        let turn = Quat::from_rotation_arc(Vec3::Z, (t - f).normalize());
        arm.cuboid((f + t) * 0.5, v(0.005, 0.004, f.distance(t) * 0.5), turn, links);
        let n = (f.distance(t) / 0.025) as usize;
        for k in 0..n {
            arm.cuboid(f.lerp(t, (k as f32 + 0.5) / n as f32), v(0.0085, 0.0075, 0.0075), turn, plates);
        }
    }
    let angle = |q: Vec2| (q.y - b.y).atan2(q.x - b.x);
    let (first, last) = (angle(high.1), angle(low.1));
    let last = if last > first { last - TAU } else { last };
    for k in 0..14 {
        let t = first + (last - first) * (k as f32 + 0.5) / 14.0;
        let along = Vec3::new(0.0, t.cos(), -t.sin());
        arm.cuboid(at(b + Vec2::new(t.cos(), t.sin()) * (rb + 0.002)), v(0.0085, 0.0075, 0.0075), Quat::from_rotation_arc(Vec3::Z, along), plates);
    }
    let (f, t) = (at(high.0), at(high.1));
    let (turn, over) = (Quat::from_rotation_arc(Vec3::Z, (t - f).normalize()), Quat::from_rotation_arc(Vec3::Z, (t - f).normalize()) * Vec3::Y);
    let (g0, g1) = (f.lerp(t, 0.22), f.lerp(t, 0.58));
    arm.cuboid((g0 + g1) * 0.5 + over * 0.016 + Vec3::X * -0.003, v(0.011, 0.0022, g0.distance(g1) * 0.5), turn, frame);
    arm.cuboid((g0 + g1) * 0.5 + over * 0.005 + Vec3::X * -0.0168, v(0.0025, 0.01, g0.distance(g1) * 0.5 - 0.004), turn, frame);
    m.part(Role::Swingarm, SWINGARM)[BODY].append(arm);
    // The mudguard over the tyre, clear of it as high as it rises.
    arc_band(body, axle, 0.415, &[(-0.07, 0.0), (-0.07, 0.006), (0.07, 0.006), (0.07, 0.0)], (0.25, -0.68), 12, frame);
    // The lamps at the tail's end, in their housing: the tail lamp over the
    // brake lamp.
    slab(body, (-0.058, 0.058), (0.86, 0.918), (0.9, 0.948), frame);
    slab(&mut m.part(Role::Lamp(Lamp::Tail), v(0.0, 0.905, 0.95))[LAMPS], (-0.052, 0.052), (0.894, 0.913), (0.948, 0.956), c(TAIL_RED));
    slab(&mut m.part(Role::Lamp(Lamp::Brake), v(0.0, 0.877, 0.95))[LAMPS], (-0.052, 0.052), (0.865, 0.891), (0.948, 0.956), c(BRAKE_RED));
    // The plate on its bracket under them, its lamp over it.
    slab(body, (-0.025, 0.025), (0.78, 0.86), (0.93, 0.966), frame);
    slab(body, (-0.1, 0.1), (0.655, 0.795), (0.966, 0.972), frame);
    slab(body, (-0.092, 0.092), (0.663, 0.787), (0.972, 0.975), srgb(236, 232, 214));
    for k in 0..4 {
        let x = -0.06 + k as f32 * 0.04;
        slab(body, (x - 0.012, x + 0.012), (0.7, 0.75), (0.975, 0.978), frame);
    }
    slab(&mut m.part(Role::Lamp(Lamp::Tail), v(0.0, 0.8, 0.97))[LAMPS], (-0.014, 0.014), (0.795, 0.806), (0.966, 0.972), srgb(240, 240, 232));
    for side in [-1.0f32, 1.0] {
        // An indicator out on its stalk.
        body.tube(v(0.07 * side, 0.86, 0.86), v(0.16 * side, 0.855, 0.872), (0.007, 0.007), 5, frame);
        body.tube(v(0.175 * side, 0.855, 0.86), v(0.175 * side, 0.855, 0.895), (0.026, 0.033), 12, frame);
        lens(&mut m.part(Role::Lamp(Lamp::Turn(side)), v(0.175 * side, 0.855, 0.9))[LAMPS], v(0.175 * side, 0.855, 0.895), 0.031, 1.0, c(AMBER));
        // The pillion's peg on its hanger; a stay down to the silencer.
        body.tube(v(0.09 * side, 0.648, 0.24), v(0.165 * side, 0.5, 0.55), (0.011, 0.011), 6, frame);
        body.tube(v(0.16 * side, 0.5, 0.55), v(0.255 * side, 0.5, 0.55), (0.01, 0.01), 6, c(METAL));
        body.tube(v(0.18 * side, 0.5, 0.55), v(0.25 * side, 0.5, 0.55), (0.016, 0.016), 8, c(RUBBER));
        body.tube(v(0.17 * side, 0.5, 0.555), v(0.2 * side, 0.392, 0.6), (0.008, 0.008), 5, frame);
        body.tube(v(0.135 * side, 0.92, 0.52), v(0.085 * side, 0.915, 0.52), (0.008, 0.008), 5, frame);
    }
    let rail = [v(-0.135, 0.92, 0.5), v(-0.135, 0.935, 0.76), v(-0.1, 0.945, 0.84), v(0.1, 0.945, 0.84), v(0.135, 0.935, 0.76), v(0.135, 0.92, 0.5)];
    pipe(body, &smooth(&rail, 3), 0.011, c(CHROME));
    // The side stand: its leg down from its pivot, its foot flat on the
    // ground as it leans on it, the tang to kick it down by.
    let (pivot, foot) = STAND;
    let leg = (foot - pivot).normalize();
    let flat = Quat::from_rotation_z(-STAND_LEAN);
    let stand = &mut m.part(Role::Stand, pivot)[BODY];
    stand.tube(pivot, foot - leg * 0.012, (0.013, 0.011), 6, frame);
    stand.cuboid(foot + flat * Vec3::Y * 0.006, v(0.024, 0.006, 0.03), flat, frame);
    stand.tube(pivot + leg * 0.04, pivot + leg * 0.04 + v(-0.06, 0.02, 0.03), (0.006, 0.006), 5, frame);
    stand.tube(pivot - Vec3::X * 0.02, pivot + Vec3::X * 0.02, (0.016, 0.016), 8, c(METAL));
}

/// The helicopter's doors either side of the cabin: from just behind the
/// windscreen (their hinges) to the bulkhead, from the floor up into the
/// roof (as far in as `ROOF_RAIL`).
pub(super) const CABIN_DOOR: (f32, f32) = (-0.62, 0.36);
pub(super) const CABIN_SILL: f32 = 0.5;
pub(super) const ROOF_RAIL: f32 = 0.45;

/// The helicopter's canopy: the line its glass comes down to on the doors
/// (their windows' sills), sloping down from the doors' front to its chin
/// (where along, how high), and along the chin round the nose; where the
/// glass over the roof ends behind.
pub(super) const BELT: f32 = 0.98;
pub(super) const CHIN: (f32, f32) = (-1.25, 0.58);
pub(super) const ROOF_GLASS: f32 = -0.36;

/// The helicopter's pod: sections along it, nose first (each where it is
/// along, the height it's widest at, its half width there, and how far it
/// reaches down and up from there), a bubble in front, its belly flat,
/// tapering behind the cabin into the boom; how square it is round below
/// its widest and above. Lined inside this far in.
pub(super) const POD: [(f32, f32, f32, f32, f32); 15] = [
    (-1.95, 0.71, 0.015, 0.01, 0.01),
    (-1.935, 0.71, 0.16, 0.11, 0.15),
    (-1.9, 0.71, 0.29, 0.18, 0.26),
    (-1.83, 0.72, 0.43, 0.25, 0.4),
    (-1.72, 0.73, 0.55, 0.3, 0.55),
    (-1.55, 0.75, 0.655, 0.355, 0.7),
    (-1.3, 0.775, 0.735, 0.405, 0.835),
    (-0.95, 0.8, 0.785, 0.44, 0.94),
    (-0.5, 0.815, 0.81, 0.455, 0.995),
    (0.0, 0.83, 0.815, 0.46, 1.01),
    (0.4, 0.85, 0.79, 0.45, 0.96),
    (0.75, 0.93, 0.65, 0.4, 0.78),
    (1.05, 1.07, 0.45, 0.31, 0.53),
    (1.3, 1.24, 0.26, 0.24, 0.26),
    (1.5, 1.31, 0.11, 0.13, 0.11),
];
pub(super) const POD_SQUARE: (f32, f32) = (3.0, 2.2);
pub(super) const LINING: f32 = 0.025;

/// The cowling over the engine on the pod's back: along it, how high its
/// edges are (where they sink into the pod or the boom) and its top.
pub(super) const COWL: [(f32, f32, f32); 10] = [
    (-0.34, 1.81, 1.835),
    (-0.26, 1.79, 1.9),
    (-0.14, 1.77, 1.99),
    (0.05, 1.75, 2.05),
    (0.4, 1.72, 2.06),
    (0.75, 1.6, 2.02),
    (1.05, 1.45, 1.92),
    (1.3, 1.32, 1.79),
    (1.5, 1.34, 1.66),
    (1.68, 1.36, 1.5),
];

/// The tail boom: from its root in the pod to its end (its middle, how
/// big round), where it narrows to the tail light.
pub(super) const BOOM: [(Vec3, f32); 2] = [(Vec3::new(0.0, 1.3, 0.95), 0.205), (Vec3::new(0.0, 1.585, 5.05), 0.085)];

/// The darker paint under its belly: up to this high along the cabin,
/// then rising behind the bulkhead this steeply to the boom's underside.
pub(super) const BELLY: (f32, f32) = (0.49, 0.711);
pub(super) const BELLY_TINT: (u8, u8, u8) = (80, 80, 84);

/// The canopy's frame, the skids and the cross tubes they hang from.
pub(super) const CANOPY_FRAME: (u8, u8, u8) = (30, 30, 33);
pub(super) const SKID: (u8, u8, u8) = (128, 130, 136);

/// The middle of the helicopter's instrument panel's face (it leans back
/// as [`DIAL_TILT`] says).
pub(super) const PANEL: Vec3 = Vec3::new(0.0, 0.96, -1.17);

/// The main rotor: how many blades, how far out from the hub their
/// hinges are; how far they droop at rest (rad, from level) and rise
/// (coning) spun up, more as the collective lifts.
pub(super) const BLADES: usize = 3;
pub(super) const BLADE_ROOT: f32 = 0.3;
pub(super) const DROOP: f32 = -0.035;
pub(super) const CONING: (f32, f32) = (0.03, 0.012);
/// The tail rotor's hub, and the end of the exhaust (in its frame).
pub(super) const TAIL_HUB: Vec3 = Vec3::new(0.16, 1.8, 5.16);
pub(super) const HELI_EXHAUST: Vec3 = Vec3::new(0.15, 1.9, 1.34);
/// The searchlight under the nose: its middle, and how far down from
/// ahead it looks (rad).
pub(super) const SEARCHLIGHT: (Vec3, f32) = (Vec3::new(0.0, 0.27, -1.5), 0.7);

/// A rounded body along z, smooth through its sections (each where it is
/// along, the height it's widest at, its half width there, and how far it
/// reaches down and up from there): round each a superellipse, `square`
/// below its widest and above (2 an ellipse, more for squarer).
pub(super) struct Pod {
    pub(super) sections: Vec<(f32, f32, f32, f32, f32)>,
    pub(super) square: (f32, f32),
}

impl Pod {
    /// Its section at `z`, `inset` in from its skin: the height it's
    /// widest at, its half width, how far it reaches down and up. (Between
    /// its sections, a curve through them that never swells past either.)
    pub(super) fn at(&self, z: f32, inset: f32) -> (f32, f32, f32, f32) {
        let s = &self.sections;
        let n = s.len();
        let k = s.iter().rposition(|p| p.0 <= z).unwrap_or(0).min(n - 2);
        let (z0, z1) = (s[k].0, s[k + 1].0);
        let t = ((z - z0) / (z1 - z0)).clamp(0.0, 1.0);
        let get = |j: usize, f: usize| [s[j].1, s[j].2, s[j].3, s[j].4][f];
        let secant = |j: usize, f: usize| (get(j + 1, f) - get(j, f)) / (s[j + 1].0 - s[j].0);
        // How steep it is at section `j`: between the stretches either
        // side, level where it turns.
        let slope = |j: usize, f: usize| {
            let (a, b) = (secant(j.saturating_sub(1), f), secant(j.min(n - 2), f));
            let most = 3.0 * a.abs().min(b.abs());
            if a * b <= 0.0 { 0.0 } else { ((a + b) * 0.5).clamp(-most, most) }
        };
        let h = z1 - z0;
        let (t2, t3) = (t * t, t * t * t);
        let value = |f: usize| {
            (2.0 * t3 - 3.0 * t2 + 1.0) * get(k, f) + (t3 - 2.0 * t2 + t) * h * slope(k, f) + (3.0 * t2 - 2.0 * t3) * get(k + 1, f) + (t3 - t2) * h * slope(k + 1, f)
        };
        (value(0), (value(1) - inset).max(0.0), (value(2) - inset).max(0.0), (value(3) - inset).max(0.0))
    }

    /// The point on it at `z`, `t` round its section from its widest on
    /// the right (π/2 its top, -π/2 its foot), `inset` in.
    pub(super) fn point(&self, z: f32, t: f32, inset: f32) -> Vec3 {
        let (mid, w, down, up) = self.at(z, inset);
        let (s, c) = t.sin_cos();
        let (h, square) = if s >= 0.0 { (up, self.square.1) } else { (down, self.square.0) };
        let e = 2.0 / square;
        Vec3::new(w * c.signum() * c.abs().powf(e), mid + h * s.signum() * s.abs().powf(e), z)
    }

    /// Which way it faces at `z`, `t` round (out).
    pub(super) fn normal(&self, z: f32, t: f32) -> Vec3 {
        let (dt, dz) = (0.01, 0.01);
        let round = self.point(z, t + dt, 0.0) - self.point(z, t - dt, 0.0);
        let along = self.point(z + dz, t, 0.0) - self.point(z - dz, t, 0.0);
        round.cross(along).normalize_or(Vec3::X)
    }

    /// How far round its section at `z` it's as high as `y`, on the side
    /// `side` (-1 left, 1 right).
    pub(super) fn round_to_y(&self, z: f32, y: f32, side: f32, inset: f32) -> f32 {
        let (mid, _, down, up) = self.at(z, inset);
        let s = if y >= mid {
            ((y - mid) / up.max(1e-6)).clamp(0.0, 1.0).powf(self.square.1 / 2.0)
        } else {
            -((mid - y) / down.max(1e-6)).clamp(0.0, 1.0).powf(self.square.0 / 2.0)
        };
        if side > 0.0 { s.asin() } else { PI - s.asin() }
    }

    /// How far round its section at `z` it's out as far as `x` (on that
    /// side), over its top (or under its foot, if `low`).
    pub(super) fn round_to_x(&self, z: f32, x: f32, low: bool, inset: f32) -> f32 {
        let (_, w, ..) = self.at(z, inset);
        let square = if low { self.square.0 } else { self.square.1 };
        let t = (x.abs() / w.max(1e-6)).clamp(0.0, 1.0).powf(square / 2.0).acos();
        let t = if low { -t } else { t };
        if x >= 0.0 { t } else { PI - t }
    }

    /// Whether `p` is inside it (`inset` in from its skin).
    pub(super) fn inside(&self, p: Vec3, inset: f32) -> bool {
        let s = &self.sections;
        if p.z < s[0].0 || p.z > s[s.len() - 1].0 {
            return false;
        }
        let (mid, w, down, up) = self.at(p.z, inset);
        let (h, square) = if p.y >= mid { (up, self.square.1) } else { (down, self.square.0) };
        (p.x.abs() / w.max(1e-6)).powf(square) + ((p.y - mid).abs() / h.max(1e-6)).powf(square) <= 1.0
    }

    /// Where a line out from `from` (inside it) along `dir` comes out
    /// through its skin, `inset` in.
    pub(super) fn exit(&self, from: Vec3, dir: Vec3, inset: f32) -> Vec3 {
        let (mut lo, mut hi) = (0.0, 4.0);
        for _ in 0..40 {
            let t = (lo + hi) * 0.5;
            if self.inside(from + dir * t, inset) { lo = t } else { hi = t }
        }
        from + dir * lo
    }

    /// Which way it faces (out) where a line out from `from` along `dir`
    /// comes out through it.
    pub(super) fn exit_normal(&self, from: Vec3, dir: Vec3) -> Vec3 {
        let p = self.exit(from, dir, 0.0);
        let (u, v) = (dir.any_orthonormal_vector(), dir.cross(dir.any_orthonormal_vector()));
        let at = |d: Vec3| self.exit(from + d * 0.01, dir, 0.0);
        let n = (at(u) - at(-u)).cross(at(v) - at(-v)).normalize_or(dir);
        if n.dot(p - from) < 0.0 { -n } else { n }
    }

    /// Its skin, `inset` in, in rings along it a step or so apart, `sides`
    /// round; its ends closed. Only over its top (from its widest on one
    /// side to the other's), if `arch`: open below.
    pub(super) fn shape(&self, inset: f32, sides: usize, arch: bool, color: Color) -> Shape {
        let s = &self.sections;
        let mut zs = vec![s[0].0];
        for pair in s.windows(2) {
            let n = ((pair[1].0 - pair[0].0) / 0.08).ceil().max(1.0) as usize;
            zs.extend((1..=n).map(|k| pair[0].0 + (pair[1].0 - pair[0].0) * k as f32 / n as f32));
        }
        let (round, count) = if arch { (PI, sides + 1) } else { (TAU, sides) };
        let rings: Vec<Vec<Vec3>> = zs.iter().map(|&z| (0..count).map(|k| self.point(z, round * k as f32 / sides as f32, inset)).collect()).collect();
        let middle = |k: usize| Vec3::new(0.0, self.at(zs[k], inset).0, zs[k]);
        let mut out = Shape::default();
        for k in 0..rings.len() - 1 {
            let inside = (middle(k) + middle(k + 1)) * 0.5;
            for j in 0..sides {
                let i = (j + 1) % count;
                out.quad([rings[k][j], rings[k][i], rings[k + 1][i], rings[k + 1][j]], inside, color);
            }
        }
        for (k, toward) in [(0, 1), (rings.len() - 1, rings.len() - 2)] {
            let inside = middle(k).lerp(middle(toward), 0.1);
            for j in 0..sides {
                out.tri(middle(k), rings[k][j], rings[k][(j + 1) % count], inside, color);
            }
        }
        out
    }
}

/// The helicopter's pod.
pub(super) fn pod() -> Pod {
    Pod { sections: POD.to_vec(), square: POD_SQUARE }
}

/// The boom's middle and how big round it is at `z`.
pub(super) fn boom_at(z: f32) -> (Vec3, f32) {
    let [(a, ra), (b, rb)] = BOOM;
    let t = (z - a.z) / (b.z - a.z);
    (a.lerp(b, t), ra + (rb - ra) * t)
}

/// The helicopter's cowling: an arch over the pod's back, its edges just
/// inside the pod's skin (or the boom's) where they meet it.
pub(super) fn cowl(pod: &Pod) -> Pod {
    let sections = COWL
        .iter()
        .map(|&(z, edge, top)| {
            let on_pod = if z <= POD[POD.len() - 1].0 { pod.point(z, pod.round_to_y(z, edge, 1.0, 0.0), 0.0).x } else { 0.0 };
            let (middle, r) = boom_at(z);
            let on_boom = (r * r - (edge - middle.y).powi(2)).max(0.0).sqrt() * (PI / 14.0).cos();
            (z, edge, on_pod.max(on_boom) - 0.006, 0.0, top - edge)
        })
        .collect();
    Pod { sections, square: (2.0, 2.6) }
}

/// The two sides of the plane through `at` facing `n`: behind it, and
/// before it.
pub(super) fn split(shape: Shape, at: Vec3, n: Vec3) -> (Shape, Shape) {
    (shape.clone().clip(at, n), shape.clip(at, -n))
}

/// The helicopter's belt line, ahead of the doors: which way the plane of
/// it faces (up and forward).
pub(super) fn belt_normal() -> Vec3 {
    Vec3::new(0.0, CABIN_DOOR.0 - CHIN.0, -(BELT - CHIN.1)).normalize()
}

/// How high the helicopter's belt line is at `z` ahead of the doors (along
/// its chin, ahead of where that starts).
pub(super) fn belt_at(z: f32) -> f32 {
    CHIN.1 + (z - CHIN.0).max(0.0) * (BELT - CHIN.1) / (CABIN_DOOR.0 - CHIN.0)
}

/// What of `shape` is on the helicopter's door on `side`: out beyond
/// `x`, between the door's front and back, above its sill; and the rest.
pub(super) fn door_cut(shape: &Shape, side: f32, x: f32) -> (Shape, Shape) {
    let out = Vec3::X * side;
    let door = shape
        .clone()
        .clip(out * x, -out)
        .clip(Vec3::Z * CABIN_DOOR.0, Vec3::NEG_Z)
        .clip(Vec3::Z * CABIN_DOOR.1, Vec3::Z)
        .clip(Vec3::Y * CABIN_SILL, Vec3::NEG_Y);
    // What's left: inside x, or outside it but before, behind or under the
    // door.
    let beyond = shape.clone().clip(out * x, -out);
    let mut rest = shape.clone().clip(out * x, out);
    rest.append(beyond.clone().clip(Vec3::Z * CABIN_DOOR.0, Vec3::Z));
    rest.append(beyond.clone().clip(Vec3::Z * CABIN_DOOR.1, Vec3::NEG_Z));
    rest.append(beyond.clip(Vec3::Z * CABIN_DOOR.0, Vec3::NEG_Z).clip(Vec3::Z * CABIN_DOOR.1, Vec3::Z).clip(Vec3::Y * CABIN_SILL, Vec3::Y));
    (door, rest)
}

/// What of the helicopter's pod (as it's left once its doors are cut from
/// it) is glass, and the rest: ahead of the doors, down to the belt line
/// and along the chin; over the cabin between the doors' tops, back to
/// where the roof's glass ends.
pub(super) fn canopy(shape: Shape) -> (Shape, Shape) {
    let (front, back) = split(shape, Vec3::Z * CABIN_DOOR.0, Vec3::Z);
    let (low, upper) = split(front, Vec3::new(0.0, CHIN.1, CHIN.0), belt_normal());
    let (chin, mut glass) = split(upper, Vec3::Y * CHIN.1, Vec3::Y);
    let (roof, mut rest) = split(back, Vec3::Z * ROOF_GLASS, Vec3::Z);
    let (under, over) = split(roof, Vec3::Y * 1.2, Vec3::Y);
    glass.append(over);
    for piece in [low, chin, under] {
        rest.append(piece);
    }
    (glass, rest)
}

/// The helicopter's paint, darker under its belly line.
pub(super) fn two_tone(shape: Shape) -> Shape {
    let (low, high) = split(shape, Vec3::Y * BELLY.0, Vec3::Y);
    let (under, mut out) = split(high, Vec3::new(0.0, BELLY.0, BULKHEAD), Vec3::new(0.0, 1.0, -BELLY.1).normalize());
    out.append(low.coloured(c(BELLY_TINT)));
    out.append(under.coloured(c(BELLY_TINT)));
    out
}

/// A rod along `points` (a smooth enough line of them), `r` round, `sides`
/// sided, its ends closed.
pub(super) fn sweep(s: &mut Shape, points: &[Vec3], r: f32, sides: usize, color: Color) {
    let n = points.len();
    if n < 2 {
        return;
    }
    let along = |k: usize| (points[(k + 1).min(n - 1)] - points[k.saturating_sub(1)]).normalize_or(Vec3::Z);
    // Round each point, square to the line there, turning no more than it
    // does from one to the next.
    let mut across = along(0).any_orthonormal_vector();
    let mut rings = Vec::with_capacity(n);
    for (k, &p) in points.iter().enumerate() {
        let t = along(k);
        if k > 0 {
            across = Quat::from_rotation_arc(along(k - 1), t) * across;
        }
        across = (across - t * across.dot(t)).normalize_or(t.any_orthonormal_vector());
        let other = t.cross(across);
        let round = |j: usize| (TAU * j as f32 / sides as f32).sin_cos();
        rings.push((0..sides).map(|j| p + (across * round(j).1 + other * round(j).0) * r).collect::<Vec<_>>());
    }
    for k in 0..n - 1 {
        let inside = (points[k] + points[k + 1]) * 0.5;
        for j in 0..sides {
            let i = (j + 1) % sides;
            s.quad([rings[k][j], rings[k][i], rings[k + 1][i], rings[k + 1][j]], inside, color);
        }
    }
    for (k, toward) in [(0, 1), (n - 1, n - 2)] {
        let inside = points[k].lerp(points[toward], 0.1);
        for j in 1..sides - 1 {
            s.tri(rings[k][0], rings[k][j], rings[k][j + 1], inside, color);
        }
    }
}

/// From `a` to `b` in `n` steps (both ends).
pub(super) fn steps(a: f32, b: f32, n: usize) -> impl Iterator<Item = f32> {
    (0..=n).map(move |k| a + (b - a) * k as f32 / n as f32)
}

/// How far in from the pod's skin its canopy's and doors' frames run
/// (between it and its lining), and how thick they are.
pub(super) const FRAME_IN: f32 = 0.012;
pub(super) const FRAME_R: (f32, f32) = (0.022, 0.02);

/// Round the pod at `z` on the side `side`, from as high as `y` up to as
/// far in as `x` over its top: a doorway's edge.
pub(super) fn edge_up(pod: &Pod, z: f32, y: f32, x: f32, side: f32) -> Vec<Vec3> {
    let (t0, t1) = (pod.round_to_y(z, y, side, FRAME_IN), pod.round_to_x(z, x * side, false, FRAME_IN));
    steps(t0, t1, 18).map(|t| pod.point(z, t, FRAME_IN)).collect()
}

/// Along the pod from `z0` to `z1` on the side `side`, as high as `y`.
pub(super) fn edge_along_y(pod: &Pod, (z0, z1): (f32, f32), y: f32, side: f32) -> Vec<Vec3> {
    steps(z0, z1, 16).map(|z| pod.point(z, pod.round_to_y(z, y, side, FRAME_IN), FRAME_IN)).collect()
}

/// Along the pod from `z0` to `z1` over its top, as far out as `x`.
pub(super) fn edge_along_x(pod: &Pod, (z0, z1): (f32, f32), x: f32) -> Vec<Vec3> {
    steps(z0, z1, 16).map(|z| pod.point(z, pod.round_to_x(z, x, false, FRAME_IN), FRAME_IN)).collect()
}

/// The canopy's frame (the pod's own, round its glass and its doorways):
/// the post down the middle of the windscreen from the roof's glass over
/// the nose to the chin; the line along the chin and up to the doors;
/// each doorway's edge (its front the windscreen's pillar), the rail over
/// it and its sill; the bow across the roof where its glass ends.
pub(super) fn canopy_frame(s: &mut Shape, pod: &Pod) {
    let frame = c(CANOPY_FRAME);
    let r = FRAME_R.0;
    // Where the chin line meets the middle, under the nose.
    let (mut lo, mut hi) = (POD[0].0, CHIN.0);
    for _ in 0..30 {
        let z = (lo + hi) * 0.5;
        let (mid, _, down, _) = pod.at(z, FRAME_IN);
        if mid - down > CHIN.1 { lo = z } else { hi = z }
    }
    let nose = hi;
    // (Closer together towards the nose, where it rounds over fastest.)
    let mut post: Vec<Vec3> = steps(0.0, 1.0, 40).map(|u| pod.point(ROOF_GLASS + (POD[0].0 - ROOF_GLASS) * (1.0 - (1.0 - u).powi(3)), PI / 2.0, FRAME_IN)).collect();
    post.extend(steps(0.0, 1.0, 6).skip(1).map(|u| pod.point(POD[0].0 + (nose - POD[0].0) * u, -PI / 2.0, FRAME_IN)));
    post.dedup_by(|a, b| a.distance(*b) < 1e-3);
    sweep(s, &post, r, 6, frame);
    let door = (CABIN_DOOR.0 - 0.023, CABIN_DOOR.1 + 0.023);
    let mut chin: Vec<Vec3> = steps(door.0, CHIN.0, 12).map(|z| pod.point(z, pod.round_to_y(z, belt_at(z), 1.0, FRAME_IN), FRAME_IN)).collect();
    chin.extend(steps(0.0, 1.0, 14).skip(1).map(|u| {
        let z = CHIN.0 + (nose - CHIN.0) * (1.0 - (1.0 - u).powi(2));
        pod.point(z, pod.round_to_y(z, CHIN.1, 1.0, FRAME_IN), FRAME_IN)
    }));
    let mut round: Vec<Vec3> = chin.iter().rev().map(|p| Vec3::new(-p.x, p.y, p.z)).collect();
    round.extend(chin.iter().skip(1));
    round.dedup_by(|a, b| a.distance(*b) < 1e-3);
    sweep(s, &round, r, 6, frame);
    for side in [-1.0f32, 1.0] {
        let x = ROOF_RAIL - 0.022;
        for z in [door.0, door.1] {
            sweep(s, &edge_up(pod, z, CABIN_SILL - 0.015, x, side), r, 6, frame);
        }
        sweep(s, &edge_along_y(pod, door, CABIN_SILL - 0.015, side), r, 6, frame);
        sweep(s, &edge_along_x(pod, door, x * side), r, 6, frame);
        // The door's hinges, on the pillar.
        for y in [0.62f32, 0.92] {
            s.tube(Vec3::new(0.8 * side, y - 0.03, CABIN_DOOR.0), Vec3::new(0.8 * side, y + 0.03, CABIN_DOOR.0), (0.014, 0.014), 8, c(METAL));
        }
    }
    let x = ROOF_RAIL - 0.022;
    let (t0, t1) = (pod.round_to_x(ROOF_GLASS, x, false, FRAME_IN), pod.round_to_x(ROOF_GLASS, -x, false, FRAME_IN));
    sweep(s, &steps(t0, t1, 12).map(|t| pod.point(ROOF_GLASS, t, FRAME_IN)).collect::<Vec<_>>(), r, 6, frame);
}

/// The frame round the helicopter's door on `side` (as it is shut): its
/// edges, and its window's sill; its handle outside.
pub(super) fn door_frame(s: &mut Shape, pod: &Pod, side: f32) {
    let frame = c(CANOPY_FRAME);
    let r = FRAME_R.1;
    let door = (CABIN_DOOR.0 + 0.023, CABIN_DOOR.1 - 0.023);
    let x = ROOF_RAIL + 0.022;
    for z in [door.0, door.1] {
        sweep(s, &edge_up(pod, z, CABIN_SILL + 0.015, x, side), r, 6, frame);
    }
    sweep(s, &edge_along_y(pod, door, CABIN_SILL + 0.015, side), r, 6, frame);
    sweep(s, &edge_along_y(pod, door, BELT, side), r, 6, frame);
    sweep(s, &edge_along_x(pod, door, x * side), r, 6, frame);
    // The handle: a bar on two stand-offs, under the window towards the back.
    let (z, y) = (CABIN_DOOR.1 - 0.17, BELT - 0.07);
    let t = pod.round_to_y(z, y, side, 0.0);
    let (at, out) = (pod.point(z, t, 0.0), pod.normal(z, t));
    for dz in [-0.05f32, 0.05] {
        s.tube(at + Vec3::Z * dz - out * 0.005, at + Vec3::Z * dz + out * 0.025, (0.007, 0.007), 6, c(METAL));
    }
    s.tube(at + out * 0.03 - Vec3::Z * 0.065, at + out * 0.03 + Vec3::Z * 0.065, (0.011, 0.011), 8, c(METAL));
}

/// A plate lying flat from `y0` up to `y1`: along z through `zs`, as wide
/// either side as `half` says at each.
pub(super) fn deck(s: &mut Shape, zs: &[f32], half: impl Fn(f32) -> f32, (y0, y1): (f32, f32), color: Color) {
    let at = |z: f32, side: f32, y: f32| Vec3::new(half(z) * side, y, z);
    let mid = (y0 + y1) * 0.5;
    for pair in zs.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let inside = Vec3::new(0.0, mid, (a + b) * 0.5);
        for y in [y0, y1] {
            s.quad([at(a, -1.0, y), at(a, 1.0, y), at(b, 1.0, y), at(b, -1.0, y)], inside, color);
        }
        for side in [-1.0f32, 1.0] {
            s.quad([at(a, side, y0), at(b, side, y0), at(b, side, y1), at(a, side, y1)], inside, color);
        }
    }
    for (z, toward) in [(zs[0], zs[1]), (zs[zs.len() - 1], zs[zs.len() - 2])] {
        s.quad([at(z, -1.0, y0), at(z, 1.0, y0), at(z, 1.0, y1), at(z, -1.0, y1)], Vec3::new(0.0, mid, toward), color);
    }
}

/// A lamp's lens, `r` round, bulging out from `at` along `out`.
pub(super) fn dome(s: &mut Shape, at: Vec3, r: f32, out: Vec3, color: Color) {
    let mut lens = Shape::default();
    lathe(&mut lens, Vec3::ZERO, &[(-0.002, r), (r * 0.4, r * 0.8), (r * 0.7, 0.0)], 12, |_| color);
    s.append(lens.turned(Quat::from_rotation_arc(Vec3::X, out)).moved(at));
}

/// The helicopter: a light two-seater. Its pod a bubble of glass in front
/// (down to its chin, over the roof, a post down its middle), its doors
/// glazed above their sills, its paint darker under the belly line; an
/// arched cowling over the engine on its back, the mast out of it; the
/// boom tapering back to the fins, a stabiliser across it, the tail
/// rotor on the right of the fin; skids on arched cross tubes. Its
/// doors, cyclic, collective and pedals are parts of their own; its
/// rotors are made apart ([`rotors`]).
pub(super) fn helicopter() -> Vec<Part> {
    let mut m = Model::default();
    let [mut body, mut paint, glass, lamps] = [(); 4].map(|_| Shape::default());
    let v = Vec3::new;
    let w = Color::WHITE;
    let pod = pod();
    // The pod, lined inside (back to the bulkhead) where it isn't glass;
    // a door each side, hinged at its front, glazed above its sill.
    let mut skin = pod.shape(0.0, 40, false, w);
    let mut lining = pod.shape(LINING, 40, false, c(TRIM)).inside_out().clip(Vec3::Z * (BULKHEAD + 0.02), Vec3::Z);
    for side in [-1.0f32, 1.0] {
        let door = m.part(Role::Door(side), v(0.8 * side, 0.9, CABIN_DOOR.0));
        let (cut, rest) = door_cut(&skin, side, ROOF_RAIL);
        skin = rest;
        let (low, high) = split(cut, Vec3::Y * BELT, Vec3::Y);
        door[PAINT].append(two_tone(low));
        door[GLASS].append(high);
        let (cut, rest) = door_cut(&lining, side, ROOF_RAIL);
        lining = rest;
        door[BODY].append(cut.clip(Vec3::Y * BELT, Vec3::Y));
        door_frame(&mut door[BODY], &pod, side);
        door_inside(&mut door[BODY], side, 0.73 * side, (0.6, 0.9), (CABIN_DOOR.0 + 0.12, CABIN_DOOR.1 - 0.08), false);
    }
    let (screen, rest) = canopy(skin);
    m.part(Role::Pane, v(0.0, 1.3, -1.2))[GLASS].append(screen);
    paint.append(two_tone(rest));
    body.append(canopy(lining).1);
    canopy_frame(&mut body, &pod);
    heli_cabin(&mut m, &mut body, &pod);
    heli_top(&mut m, &mut body, &mut paint, &pod);
    heli_tail(&mut m, &mut body, &mut paint);
    heli_under(&mut m, &mut body, &pod);
    m.shell([body, paint, glass, lamps], (-0.95, 0.45));
    m.done()
}

/// The helicopter's cabin: the floor, mats in front of the seats; the
/// instrument panel on its pedestal between them, under a glare shield (the
/// dials, the map's screen, the radios under it, tell-tales, switches,
/// breakers and a clock); the seats, a harness on each; the cyclic between
/// the pilot's knees, the collective by their side, the pedals on a bar;
/// the bulkhead behind, a bag and an extinguisher stowed before it.
pub(super) fn heli_cabin(m: &mut Model, body: &mut Shape, pod: &Pod) {
    let v = Vec3::new;
    let s = &HELICOPTER;
    let floor = s.floor;
    let zs: Vec<f32> = steps(-1.62, BULKHEAD, 20).collect();
    let inset = LINING + 0.012;
    deck(body, &zs, |z| pod.point(z, pod.round_to_y(z, floor, 1.0, inset), inset).x, (floor - 0.03, floor), c(DARK));
    for x in [-0.25f32, 0.25] {
        slab(body, (x - 0.13, x + 0.13), (floor, floor + 0.006), (-1.14, -0.72), c((30, 30, 32)));
    }
    // The panel, leaning back, on its pedestal; the glare shield over it.
    let face = dial_face(Kind::Helicopter);
    let at = |x: f32, y: f32, out: f32| PANEL + face * v(x, y, out);
    body.cuboid(at(0.0, 0.0, -0.025), v(0.42, 0.17, 0.025), face, c(DARK));
    body.cuboid(at(0.0, 0.18, 0.012), v(0.43, 0.01, 0.05), face * Quat::from_rotation_x(0.12), c((44, 44, 48)));
    slab(body, (-0.085, 0.085), (floor - 0.02, 0.82), (-1.28, -1.1), c(DARK));
    let (dash, mut dials) = (at(0.0, 0.0, 0.0), Shape::default());
    for &(centre, r, _) in DIALS[Kind::Helicopter as usize] {
        gauge(body, &mut dials, centre, r, c(DIAL_WARM), face);
    }
    // The map's screen in its bezel: land, a lake, the track, the aircraft.
    body.cuboid(at(0.0, 0.05, 0.006), v(0.085, 0.062, 0.006), face, c((20, 20, 22)));
    let flat = |s: &mut Shape, corners: &[(f32, f32)], out: f32, color: Color| {
        let pts: Vec<Vec3> = corners.iter().map(|&(x, y)| at(x, y, out)).collect();
        for k in 1..pts.len() - 1 {
            s.tri(pts[0], pts[k], pts[k + 1], at(0.0, 0.05, out - 0.01), color);
        }
    };
    flat(&mut dials, &[(-0.07, 0.0), (0.07, 0.0), (0.07, 0.1), (-0.07, 0.1)], 0.0155, srgb(52, 104, 70));
    flat(&mut dials, &[(-0.065, 0.06), (-0.035, 0.05), (-0.01, 0.065), (-0.015, 0.09), (-0.05, 0.095), (-0.066, 0.08)], 0.0185, srgb(60, 110, 190));
    flat(&mut dials, &[(-0.004, 0.0), (0.004, 0.0), (0.05, 0.1), (0.042, 0.1)], 0.0185, srgb(220, 60, 200));
    flat(&mut dials, &[(0.019, 0.034), (0.033, 0.034), (0.026, 0.056)], 0.0215, Color::WHITE);
    // The radios in the pedestal, their windows lit with the panel.
    for y in [0.75f32, 0.67] {
        slab(body, (-0.075, 0.075), (y - 0.032, y + 0.032), (-1.1, -1.094), c((48, 48, 52)));
        slab(&mut dials, (-0.04, 0.03), (y + 0.004, y + 0.02), (-1.094, -1.091), c(AMBER));
        for x in [-0.055f32, 0.05] {
            body.tube(v(x, y - 0.012, -1.094), v(x, y - 0.012, -1.078), (0.009, 0.009), 8, c(METAL));
        }
    }
    m.part(Role::Lamp(Lamp::Dash), dash)[LAMPS].append(dials);
    // The tell-tales: the lights on, the engine's had a beating.
    for (lamp, x, color) in [(Lamp::Tail, 0.12, srgb(70, 230, 110)), (Lamp::Warning, 0.16, c(AMBER))] {
        m.part(Role::Lamp(lamp), at(x, 0.13, 0.0))[LAMPS].cuboid(at(x, 0.13, 0.004), v(0.011, 0.011, 0.004), face, color);
    }
    // Switches; breakers in rows; the clock, its hands at ten to two.
    for k in 0..6 {
        let x = 0.14 + 0.04 * k as f32;
        body.cuboid(at(x, -0.02, 0.004), v(0.009, 0.013, 0.004), face, c(METAL));
        body.tube(at(x, -0.02, 0.008), at(x, -0.01, 0.026), (0.003, 0.003), 4, c(METAL));
        for y in [-0.085f32, -0.12] {
            body.tube(at(x, y, 0.0), at(x, y, 0.009), (0.007, 0.007), 6, c((14, 14, 15)));
        }
    }
    body.tube(at(0.3, 0.08, 0.0), at(0.3, 0.08, 0.01), (0.04, 0.04), 12, c(DARK));
    body.tube(at(0.3, 0.08, 0.01), at(0.3, 0.08, 0.013), (0.033, 0.033), 12, srgb(226, 222, 206));
    for (a, long) in [(-1.05f32, 0.02), (1.05, 0.028)] {
        let tip = at(0.3 + a.sin() * long, 0.08 + a.cos() * long, 0.016);
        body.tube(at(0.3, 0.08, 0.016), tip, (0.0018, 0.0018), 4, c((14, 14, 15)));
    }
    // The seats: a box under each, the cushion, the back leaning as whoever's
    // in it does; a harness on each, its buckle on the cushion.
    let cushion = [(-0.7, 0.645, 0.17, 0.035), (-0.67, 0.655, 0.2, 0.05), (-0.4, 0.66, 0.2, 0.055), (-0.17, 0.655, 0.2, 0.05), (-0.13, 0.64, 0.18, 0.035)];
    let back = [(0.0, 0.0, 0.18, 0.03), (0.04, 0.0, 0.2, 0.045), (0.56, 0.0, 0.2, 0.045), (0.63, 0.0, 0.17, 0.03)];
    let lean = Quat::from_rotation_x(0.1) * Quat::from_rotation_x(-PI / 2.0);
    for x in [-0.25f32, 0.25] {
        slab(body, (x - 0.2, x + 0.2), (floor - 0.01, 0.62), (-0.68, -0.12), c(TRIM));
        body.append(loft(&cushion, 3.5, 16, c(SEAT)).moved(Vec3::X * x));
        let mut rest = loft(&back, 3.5, 16, c(SEAT));
        for strap in [-0.07f32, 0.07] {
            rest.cuboid(v(strap, 0.049, 0.32), v(0.022, 0.003, 0.28), Quat::IDENTITY, c((32, 32, 36)));
        }
        body.append(rest.turned(lean).moved(v(x, 0.66, -0.1)));
        body.cuboid(v(x, 0.715, -0.4), v(0.035, 0.006, 0.025), Quat::IDENTITY, c(METAL));
    }
    // The cyclic: a boot over its foot, the stick, the grip with its
    // trigger and button.
    let (foot, grip) = s.stick;
    let up = (grip - foot).normalize();
    let cyclic = &mut m.part(Role::Cyclic, foot)[BODY];
    cyclic.tube(foot - up * 0.02, foot + up * 0.12, (0.055, 0.02), 8, c((24, 24, 26)));
    cyclic.tube(foot + up * 0.1, grip - up * 0.06, (0.012, 0.012), 6, c(DARK));
    cyclic.tube(grip - up * 0.07, grip + up * 0.045, (0.019, 0.017), 8, c((24, 24, 26)));
    cyclic.ball(grip + up * 0.05, Vec3::splat(0.008), 1, srgb(190, 30, 30));
    cyclic.cuboid(grip + up * 0.01 + Vec3::NEG_Z * 0.022, v(0.006, 0.012, 0.008), Quat::IDENTITY, c(DARK));
    // The collective: hinged by the seat, its throttle a twist grip, the
    // switch box on its end.
    let (hinge, hand) = (s.lever, s.grips[0]);
    let along = (hand - hinge).normalize();
    let turn = Quat::from_rotation_arc(Vec3::Z, along);
    slab(body, (hinge.x - 0.035, hinge.x + 0.035), (floor - 0.01, hinge.y + 0.02), (hinge.z - 0.06, hinge.z + 0.04), c(DARK));
    let collective = &mut m.part(Role::Collective, hinge)[BODY];
    collective.tube(hinge - Vec3::X * 0.04, hinge + Vec3::X * 0.04, (0.012, 0.012), 6, c(METAL));
    collective.tube(hinge, hand - along * 0.06, (0.015, 0.015), 6, c(DARK));
    collective.tube(hand - along * 0.065, hand + along * 0.05, (0.022, 0.022), 8, c((24, 24, 26)));
    collective.cuboid(hand + along * 0.085, v(0.024, 0.026, 0.036), turn, c(DARK));
    collective.ball(hand + along * 0.085 + turn * v(0.0, 0.028, 0.0), Vec3::splat(0.007), 1, srgb(190, 30, 30));
    // The pedals, on a bar between brackets off the floor.
    pedals(m, s);
    let bar = s.pedal_hinge(0).y;
    let (x0, x1) = (s.pedal(0).x - 0.07, s.pedal(1).x + 0.07);
    let z = s.pedal_hinge(0).z - 0.012;
    body.tube(v(x0, bar, z), v(x1, bar, z), (0.012, 0.012), 6, c(DARK));
    for x in [x0, x1] {
        slab(body, (x - 0.012, x + 0.012), (floor - 0.015, bar + 0.01), (z - 0.03, z + 0.02), c(DARK));
    }
    // The bulkhead (where the lining ends behind), and before it a bag
    // and an extinguisher in its bracket.
    let middle = v(0.0, pod.at(BULKHEAD, LINING).0, BULKHEAD);
    let ring: Vec<Vec3> = steps(0.0, TAU, 40).map(|t| pod.point(BULKHEAD, t, LINING)).collect();
    for pair in ring.windows(2) {
        body.tri(middle, pair[0], pair[1], middle + Vec3::Z, c(TRIM));
    }
    let bag = [(0.0, 0.0, 0.16, 0.09), (0.05, 0.0, 0.2, 0.12), (0.3, 0.0, 0.2, 0.12), (0.35, 0.0, 0.16, 0.09)];
    body.append(loft(&bag, 2.4, 12, srgb(70, 80, 56)).turned(Quat::from_rotation_y(PI / 2.0)).moved(v(0.08, floor + 0.11, 0.18)));
    body.tube(v(0.0, floor + 0.235, 0.18), v(0.24, floor + 0.235, 0.18), (0.008, 0.008), 5, c(DARK));
    body.tube(v(-0.5, floor + 0.01, 0.3), v(-0.5, floor + 0.36, 0.3), (0.05, 0.05), 10, srgb(190, 30, 28));
    body.tube(v(-0.5, floor + 0.36, 0.3), v(-0.5, floor + 0.42, 0.3), (0.03, 0.022), 8, c(DARK));
    body.tube(v(-0.5, floor + 0.405, 0.3), v(-0.5, floor + 0.39, 0.24), (0.008, 0.008), 5, c(DARK));
    for y in [0.12f32, 0.28] {
        slab(body, (-0.556, -0.444), (floor + y, floor + y + 0.025), (0.245, 0.355), c(METAL));
    }
}

/// On the helicopter's back: the cowling (intakes either side, the exhaust
/// out behind, the beacon and an aerial on top); the mast up out of its
/// fairing, the swashplate's still half round it; the fuel's filler.
pub(super) fn heli_top(m: &mut Model, body: &mut Shape, paint: &mut Shape, pod: &Pod) {
    let v = Vec3::new;
    let cowl = cowl(pod);
    paint.append(cowl.shape(0.0, 24, true, Color::WHITE));
    for side in [-1.0f32, 1.0] {
        // (A plane leaning in as the cowling's side does there.)
        let (z0, z1, y0, y1) = (0.1, 0.42, 1.8, 1.93);
        let x = |y: f32| cowl.point(0.26, cowl.round_to_y(0.26, y, 1.0, 0.0), 0.0).x + 0.004;
        let corners = [v(x(y0) * side, y0, z0), v(x(y0) * side, y0, z1), v(x(y1) * side, y1, z1), v(x(y1) * side, y1, z0)];
        prism(body, &corners, Vec3::X * (-0.014 * side), c((20, 20, 22)));
        for k in 0..4 {
            let y = y0 + (y1 - y0) * (k as f32 + 0.5) / 4.0;
            let p = v(x(y) * side + 0.004 * side, y, (z0 + z1) * 0.5);
            body.cuboid(p, v(0.004, 0.006, (z1 - z0) * 0.5 - 0.01), Quat::from_rotation_z(0.3 * side), c(METAL));
        }
    }
    let soot = c((52, 50, 48));
    body.tube(v(0.1, 1.8, 0.98), HELI_EXHAUST - Vec3::Z * 0.04, (0.06, 0.062), 12, soot);
    body.tube(HELI_EXHAUST - Vec3::Z * 0.045, HELI_EXHAUST, (0.07, 0.07), 12, soot);
    body.tube(HELI_EXHAUST - Vec3::Z * 0.003, HELI_EXHAUST + Vec3::Z * 0.004, (0.056, 0.056), 12, c((14, 13, 12)));
    // The mast's fairing, the mast, the swashplate's still half.
    let mut fairing = Shape::default();
    lathe(&mut fairing, Vec3::ZERO, &[(0.0, 0.0), (0.0, 0.15), (0.06, 0.12), (0.12, 0.075), (0.125, 0.0)], 16, |_| Color::WHITE);
    paint.append(fairing.turned(Quat::from_rotation_z(PI / 2.0)).moved(v(HUB.x, 1.97, HUB.z)));
    body.tube(v(HUB.x, 2.05, HUB.z), v(HUB.x, HUB.y - 0.03, HUB.z), (0.042, 0.042), 10, c(METAL));
    let mut plate = Shape::default();
    lathe(&mut plate, Vec3::ZERO, &[(2.15, 0.05), (2.15, 0.1), (2.175, 0.1), (2.175, 0.05), (2.15, 0.05)], 14, |_| c(ALLOY));
    body.append(plate.turned(Quat::from_rotation_z(PI / 2.0)).moved(v(HUB.x, 0.0, HUB.z)));
    // The beacon on the cowling, an aerial behind it.
    let top = |z: f32| cowl.point(z, PI / 2.0, 0.0).y;
    let beacon = v(0.0, top(0.75) + 0.01, 0.75);
    body.tube(beacon - Vec3::Y * 0.03, beacon, (0.03, 0.034), 10, c(DARK));
    dome(&mut m.part(Role::Lamp(Lamp::Beacon), beacon)[LAMPS], beacon, 0.032, Vec3::Y, srgb(240, 40, 30));
    let foot = top(1.15);
    prism(body, &[v(-0.004, foot - 0.02, 1.08), v(-0.004, foot - 0.02, 1.2), v(-0.004, foot + 0.12, 1.25), v(-0.004, foot + 0.12, 1.21)], Vec3::X * 0.008, c(DARK));
    // The filler, behind the left door.
    let t = pod.round_to_y(0.58, 1.12, -1.0, 0.0);
    let (at, out) = (pod.point(0.58, t, 0.0), pod.normal(0.58, t));
    body.tube(at - out * 0.01, at + out * 0.008, (0.045, 0.045), 12, c(METAL));
    body.tube(at + out * 0.006, at + out * 0.014, (0.02, 0.02), 6, c(DARK));
}

/// The helicopter's tail: the boom, narrowing to a cone with the tail light
/// on its end; the stabiliser across it, an end plate on each tip with a
/// light on it (red on the left, green on the right); the fin over its
/// end and the one under it, the stinger off that guarding the tail
/// rotor; the tail rotor's gearbox on the right of the fin.
pub(super) fn heli_tail(m: &mut Model, body: &mut Shape, paint: &mut Shape) {
    let v = Vec3::new;
    let w = Color::WHITE;
    let [(root, r0), (end, r1)] = BOOM;
    paint.tube(root, end, (r0, r1), 14, w);
    let tip = v(0.0, 1.6, 5.45);
    paint.tube(end, tip, (r1, 0.03), 14, w);
    lens(&mut m.part(Role::Lamp(Lamp::Tail), tip)[LAMPS], tip, 0.032, 1.0, Color::WHITE);
    let (y0, y1) = (1.512, 1.54);
    prism(paint, &[v(-0.62, y1, 4.16), v(0.0, y1, 4.06), v(0.62, y1, 4.16), v(0.62, y1, 4.36), v(-0.62, y1, 4.36)], Vec3::Y * (y0 - y1), w);
    for (side, color) in [(-1.0f32, srgb(230, 30, 30)), (1.0, srgb(40, 220, 60))] {
        let x = 0.62 * side;
        prism(paint, &[v(x, 1.42, 4.12), v(x, 1.42, 4.4), v(x, 1.72, 4.43), v(x, 1.72, 4.22)], Vec3::X * (0.02 * side), w);
        let light = v(0.64 * side, 1.62, 4.3);
        dome(&mut m.part(Role::Lamp(Lamp::Tail), light)[LAMPS], light, 0.032, Vec3::X * side, color);
    }
    prism(paint, &[v(-0.016, 1.58, 4.66), v(-0.016, 2.3, 5.16), v(-0.016, 2.3, 5.4), v(-0.016, 1.58, 5.36)], Vec3::X * 0.032, w);
    prism(paint, &[v(-0.013, 1.62, 4.98), v(-0.013, 1.62, 5.36), v(-0.013, 1.16, 5.38), v(-0.013, 1.16, 5.26)], Vec3::X * 0.026, w);
    body.tube(v(0.0, 1.2, 5.3), v(0.0, 1.06, 5.6), (0.016, 0.014), 6, c(SKID));
    body.ball(v(0.0, 1.06, 5.6), Vec3::splat(0.02), 1, c(SKID));
    body.cuboid(v(0.044, TAIL_HUB.y, TAIL_HUB.z), v(0.03, 0.055, 0.075), Quat::IDENTITY, c(ALLOY));
    body.tube(v(0.07, TAIL_HUB.y, TAIL_HUB.z), v(TAIL_HUB.x - 0.015, TAIL_HUB.y, TAIL_HUB.z), (0.016, 0.016), 8, c(METAL));
}

/// Under the helicopter: the skids, turned up in front, on their shoes;
/// the cross tubes arching up into the belly, clamped to them, a step on
/// the front one by each door; the searchlight hung under the nose, the
/// pitot tube out of it; the beacon under the belly.
pub(super) fn heli_under(m: &mut Model, body: &mut Shape, pod: &Pod) {
    let v = Vec3::new;
    let skid = c(SKID);
    for side in [-1.0f32, 1.0] {
        let x = 0.85 * side;
        let line = [v(x, 0.29, -2.02), v(x, 0.2, -1.93), v(x, 0.09, -1.76), v(x, 0.045, -1.55), v(x, 0.045, 1.2), v(x, 0.062, 1.36), v(x, 0.09, 1.43)];
        sweep(body, &smooth(&line, 4), 0.038, 8, skid);
        for (z0, z1) in [(-1.4f32, -0.6f32), (0.2, 1.0)] {
            slab(body, (x - 0.018, x + 0.018), (0.004, 0.016), (z0, z1), c(METAL));
        }
    }
    for (z, middle) in [(-0.9f32, 0.42f32), (0.65, 0.48)] {
        let half = [v(0.85, 0.06, z), v(0.84, 0.2, z), v(0.77, 0.33, z), v(0.62, middle - 0.05, z), v(0.35, middle - 0.01, z), v(0.0, middle, z)];
        let mut line: Vec<Vec3> = half.iter().map(|p| v(-p.x, p.y, p.z)).collect();
        line.extend(half.iter().rev().skip(1));
        sweep(body, &smooth(&line, 4), 0.033, 8, skid);
        for x in [-0.85f32, 0.85] {
            body.tube(v(x, 0.05, z - 0.075), v(x, 0.05, z + 0.075), (0.05, 0.05), 10, c(ALLOY));
        }
    }
    for side in [-1.0f32, 1.0] {
        slab(body, span(0.69 * side, 0.83 * side), (0.3, 0.312), (-0.9, -0.74), c(METAL));
        body.tube(v(0.76 * side, 0.3, -0.76), v(0.77 * side, 0.27, -0.88), (0.008, 0.008), 5, c(METAL));
    }
    // The searchlight: in a yoke off a post under the nose, looking ahead
    // and down.
    let (light, down) = SEARCHLIGHT;
    let aim = Quat::from_rotation_x(-down) * Vec3::NEG_Z;
    let bottom = pod.point(light.z, -PI / 2.0, 0.0).y;
    body.tube(v(0.0, bottom + 0.03, light.z), v(0.0, light.y + 0.06, light.z), (0.02, 0.02), 8, c(DARK));
    body.tube(v(-0.088, light.y + 0.06, light.z), v(0.088, light.y + 0.06, light.z), (0.012, 0.012), 6, c(DARK));
    for x in [-0.088f32, 0.088] {
        body.tube(v(x, light.y + 0.066, light.z), v(x, light.y, light.z), (0.011, 0.011), 8, c(DARK));
    }
    body.tube(v(-0.092, light.y, light.z), v(0.092, light.y, light.z), (0.009, 0.009), 6, c(METAL));
    let mut lamp = Shape::default();
    lathe(&mut lamp, Vec3::ZERO, &[(-0.07, 0.0), (-0.07, 0.04), (-0.04, 0.065), (0.06, 0.068), (0.072, 0.074), (0.072, 0.06), (0.06, 0.06), (0.06, 0.0)], 16, |k| c(if k >= 3 { CHROME } else { DARK }));
    body.append(lamp.turned(Quat::from_rotation_arc(Vec3::X, aim)).moved(light));
    dome(&mut m.part(Role::Lamp(Lamp::Head(0)), light)[LAMPS], light + aim * 0.06, 0.06, aim, Color::WHITE);
    // The pitot tube, out of the chin.
    let nose = v(0.0, 0.545, -1.88);
    body.tube(nose, nose + Vec3::NEG_Z * 0.1, (0.014, 0.01), 6, c(METAL));
    body.tube(nose + Vec3::NEG_Z * 0.1, nose + Vec3::NEG_Z * 0.17, (0.006, 0.006), 6, c(METAL));
    // The beacon under the belly.
    let beacon = v(0.0, pod.point(0.15, -PI / 2.0, 0.0).y - 0.01, 0.15);
    body.tube(beacon + Vec3::Y * 0.03, beacon, (0.034, 0.03), 10, c(DARK));
    dome(&mut m.part(Role::Lamp(Lamp::Beacon), beacon)[LAMPS], beacon, 0.032, Vec3::NEG_Y, srgb(240, 40, 30));
}

/// The helicopter's rotors: the main one's hub (turning about y; its
/// grips, their hinges and pitch horns, the links down to the swashplate's
/// turning half); one of its blades (from its hinge out along x, its
/// leading edge ahead of it as it turns, -z; a doubler at its root, its
/// tip striped); and the tail rotor (turning about x: its hub, two
/// blades striped red and white at their tips).
pub(super) fn rotors() -> (Shape, Shape, Shape) {
    let v = Vec3::new;
    let mut hub = Shape::default();
    let mut boss = Shape::default();
    lathe(&mut boss, Vec3::ZERO, &[(-0.05, 0.0), (-0.05, 0.08), (-0.03, 0.11), (0.03, 0.11), (0.045, 0.08), (0.06, 0.05), (0.085, 0.0)], 14, |_| c(ALLOY));
    lathe(&mut boss, Vec3::ZERO, &[(-0.235, 0.055), (-0.235, 0.11), (-0.205, 0.11), (-0.205, 0.055), (-0.235, 0.055)], 14, |_| c(METAL));
    hub.append(boss.turned(Quat::from_rotation_z(PI / 2.0)));
    for k in 0..BLADES {
        let turn = Quat::from_rotation_y(TAU * k as f32 / BLADES as f32);
        let (out, ahead) = (turn * Vec3::X, turn * Vec3::NEG_Z);
        hub.tube(out * 0.09, out * BLADE_ROOT, (0.032, 0.028), 8, c(ALLOY));
        hub.tube(out * BLADE_ROOT + ahead * 0.035, out * BLADE_ROOT - ahead * 0.035, (0.02, 0.02), 8, c(METAL));
        let horn = out * 0.17 + ahead * 0.075 - Vec3::Y * 0.02;
        hub.tube(out * 0.17, horn, (0.012, 0.01), 6, c(ALLOY));
        hub.ball(horn, Vec3::splat(0.014), 1, c(METAL));
        let foot = turn * v(0.08, -0.215, -0.06);
        hub.tube(horn - Vec3::Y * 0.01, foot, (0.008, 0.008), 6, c(METAL));
    }
    // A blade: its section an aerofoil, its root in a cuff, a doubler over
    // that; a white stripe short of its tip.
    let long = ROTOR - BLADE_ROOT;
    let section = [(-0.06, 0.0), (-0.045, 0.009), (-0.01, 0.013), (0.06, 0.008), (0.14, 0.0), (0.06, -0.005), (-0.01, -0.008), (-0.045, -0.007)];
    let mut blade = Shape::default();
    let cut = |x: f32, scale: Vec2| section.map(|(z, y)| v(x, y * scale.y, z * scale.x)).to_vec();
    blade.tube(v(-0.035, 0.0, 0.0), v(0.2, 0.0, 0.0), (0.03, 0.026), 8, c(METAL));
    prism(&mut blade, &cut(0.12, Vec2::new(1.06, 1.6)), Vec3::X * 0.42, c((60, 60, 64)));
    for (x0, x1, color) in [(0.16, long - 0.3, DARK), (long - 0.3, long - 0.16, (228, 228, 220)), (long - 0.16, long, DARK)] {
        prism(&mut blade, &cut(x0, Vec2::ONE), Vec3::X * (x1 - x0), c(color));
    }
    // The tail rotor: its hub, a cap on it; the blades pitched a little.
    let mut tail = Shape::default();
    tail.tube(v(-0.02, 0.0, 0.0), v(0.045, 0.0, 0.0), (0.035, 0.035), 10, c(ALLOY));
    tail.tube(v(0.045, 0.0, 0.0), v(0.08, 0.0, 0.0), (0.028, 0.006), 10, c(ALLOY));
    let section = [(0.03, 0.0), (0.02, 0.006), (-0.01, 0.007), (-0.06, 0.0), (-0.01, -0.005), (0.02, -0.005)];
    let pitch = Quat::from_rotation_y(0.15);
    let mut one = Shape::default();
    for (y0, y1, color) in [(0.03, 0.42, DARK), (0.42, 0.48, (228, 228, 220)), (0.48, 0.54, (200, 30, 30)), (0.54, 0.62, (228, 228, 220))] {
        let outline: Vec<Vec3> = section.iter().map(|&(z, x)| pitch * v(x, y0, z) + v(0.01, 0.0, 0.0)).collect();
        prism(&mut one, &outline, Vec3::Y * (y1 - y0), c(color));
    }
    tail.append(one.clone());
    tail.append(one.turned(Quat::from_rotation_x(PI)));
    (hub, blade, tail)
}

/// The arthropod's shell, all but a ball (an egg on its side, a little
/// wider behind): how far it reaches along (either way from its middle),
/// out to either side, how high its middle is, and how far it reaches down
/// and up from there; how square it is round below its widest and above.
/// It's this thick (its lining this far in from its skin).
pub(super) const SHELL: (f32, f32, f32, f32, f32) = (1.1, 0.92, 0.88, 0.8, 0.84);
pub(super) const SHELL_SQUARE: (f32, f32) = (2.2, 2.1);
pub(super) const SHELL_THICK: f32 = 0.075;

/// The arthropod's shell: sections along it, closer together towards its
/// ends, where it rounds off fastest.
pub(super) fn shell() -> Pod {
    let (long, wide, mid, down, up) = SHELL;
    let n = 28;
    let sections = (0..=n)
        .map(|k| {
            let z = -long * (PI * k as f32 / n as f32).cos();
            let f = (1.0 - (z / long).powi(2)).max(0.0).sqrt().max(0.012);
            (z, mid, wide * f * (1.0 + 0.05 * z / long), down * f, up * f)
        })
        .collect();
    Pod { sections, square: SHELL_SQUARE }
}

/// The arthropod's sticks (left, right): where each stands on its console
/// (it leans about there), and its knob, where the hand grips it.
pub(super) const STICKS: [(Vec3, Vec3); 2] = [(Vec3::new(-0.37, 1.07, -0.07), Vec3::new(-0.37, 1.34, -0.1)), (Vec3::new(0.37, 1.07, -0.07), Vec3::new(0.37, 1.34, -0.1))];
/// Its turrets (left, right): each one's ball, which it turns about, set
/// a little out from the shell low on its front; how far its muzzle is
/// ahead of that, and how far either way it turns (yaw) and down and up
/// (rad); how fast (rad/s).
pub(super) const TURRETS: [Vec3; 2] = [Vec3::new(-0.2696, 0.3963, -0.877), Vec3::new(0.2696, 0.3963, -0.877)];
pub(super) const BARREL: f32 = 0.58;
pub(super) const TRAVERSE: (f32, f32, f32) = (0.7, -0.6, 0.75);
pub(super) const SWIVEL: f32 = 4.0;
/// Its spotlights (left, right): where each is on its front, and its bulb
/// (sunk in it, the glass bulging out over it).
pub(super) const SPOTS: [Vec3; 2] = [Vec3::new(-0.4, 0.88, -0.9796), Vec3::new(0.4, 0.88, -0.9796)];
pub(super) const SPOTLIGHTS: [Vec3; 2] = [Vec3::new(-0.4133, 0.88, -1.0008), Vec3::new(0.4133, 0.88, -1.0008)];
/// Its eyes, over its spotlights (left, right).
pub(super) const EYES: [Vec3; 2] = [Vec3::new(-0.16, 1.2, -0.9995), Vec3::new(0.16, 1.2, -0.9995)];
/// Its exhausts (left, right): where each pipe comes up out of its back,
/// and where it ends.
pub(super) const PIPES: [(Vec3, Vec3); 2] = [(Vec3::new(-0.24, 1.15, 0.88), Vec3::new(-0.5, 1.82, 1.3)), (Vec3::new(0.24, 1.15, 0.88), Vec3::new(0.5, 1.82, 1.3))];
/// Its legs, the right ones (the left ones mirror them), front to back:
/// where each is hinged, at the end of a stub standing out from its side
/// low down (how far out from its shell); where its foot goes as it stands,
/// and folded (out to the side, and back, from its middle). How long a
/// thigh is (hip to knee), and a shin (knee to the tip of its foot).
pub(super) const LEGS: [(Vec3, Vec2, Vec2); 3] = [
    (Vec3::new(0.6529, 0.45, -0.8214), Vec2::new(1.9, -2.0), Vec2::new(1.5, -1.42)),
    (Vec3::new(0.9846, 0.45, 0.0197), Vec2::new(2.55, 0.0), Vec2::new(1.95, -0.2)),
    (Vec3::new(0.6688, 0.45, 0.8414), Vec2::new(1.9, 2.1), Vec2::new(1.5, 1.52)),
];
pub(super) const COXA: f32 = 0.18;
pub(super) const THIGH: f32 = 1.55;
pub(super) const SHIN: f32 = 1.55;
/// How far round a thigh goes from the way the stub it's hinged on stands
/// out, at the most (rad: a cone 120° across).
pub(super) const HIP_CONE: f32 = FRAC_PI_3;
/// A knee: how far it folds at the most (rad, the least angle between its
/// thigh and shin), and how far round it bends from straight up, about the
/// line from its hip to its foot (rad: never down, nor in under).
pub(super) const KNEE: (f32, f32) = (0.6, FRAC_PI_2);
/// How far round from its stub a foot's set down with its thigh at the
/// most, where it would rest (rad: inside its cone, with room to turn).
pub(super) const SET_CONE: f32 = HIP_CONE - 0.15;

/// The rim of the arthropod's open top, along it (where, how high): its
/// shell's cut away over it. High over its front, its cowl, and dropping
/// steeply behind that; low along its doors; up again behind the seat,
/// over its back.
pub(super) const RIM: [(f32, f32); 10] = [(-1.5, 3.0), (-0.92, 3.0), (-0.84, 1.4), (-0.62, 1.27), (-0.4, 1.22), (0.5, 1.22), (0.7, 1.32), (0.85, 1.5), (0.95, 1.9), (1.5, 3.0)];
/// Its doors: from and to along it (hinged at the front), their sills, and
/// how far out from its middle they're cut from its shell.
pub(super) const HATCH: (f32, f32, f32, f32) = (-0.4, 0.5, 0.6, 0.45);
/// The line of its belly comes up to this high round it, waving up and
/// down so far, so many times round.
pub(super) const BELLY_LINE: (f32, f32, usize) = (0.5, 0.035, 14);

/// How high the rim of the arthropod's open top is at `z`.
pub(super) fn rim_at(z: f32) -> f32 {
    let k = RIM.iter().rposition(|r| r.0 <= z).unwrap_or(0).min(RIM.len() - 2);
    let ((z0, y0), (z1, y1)) = (RIM[k], RIM[k + 1]);
    y0 + (y1 - y0) * ((z - z0) / (z1 - z0)).clamp(0.0, 1.0)
}

/// Which way the face of the cut at the arthropod's rim looks at `z` (up,
/// out of the shell).
pub(super) fn rim_normal(z: f32) -> Vec3 {
    let k = RIM.iter().rposition(|r| r.0 <= z).unwrap_or(0).min(RIM.len() - 2);
    let ((z0, y0), (z1, y1)) = (RIM[k], RIM[k + 1]);
    Vec3::new(0.0, z1 - z0, -(y1 - y0)).normalize()
}

/// What of `shape` is under the rim of the arthropod's open top.
pub(super) fn under_rim(shape: Shape) -> Shape {
    let mut out = Shape::default();
    for pair in RIM.windows(2) {
        let ((z0, y0), (z1, y1)) = (pair[0], pair[1]);
        let slab = shape.clone().clip(Vec3::Z * z0, Vec3::NEG_Z).clip(Vec3::Z * z1, Vec3::Z);
        out.append(slab.clip(Vec3::new(0.0, y0, z0), Vec3::new(0.0, z1 - z0, -(y1 - y0)).normalize()));
    }
    out
}

/// Where the rim of the arthropod's open top starts (at its front) and ends
/// (at its back) on its shell `inset` in from its skin: where the rim's as
/// high as the shell's top.
pub(super) fn rim_ends(pod: &Pod, inset: f32) -> (f32, f32) {
    let over = |z: f32| {
        let (mid, _, _, up) = pod.at(z, inset);
        rim_at(z) - (mid + up)
    };
    let end = |(mut a, mut b): (f32, f32)| {
        for _ in 0..40 {
            let z = (a + b) * 0.5;
            if (over(z) > 0.0) == (over(a) > 0.0) { a = z } else { b = z }
        }
        (a + b) * 0.5
    };
    (end((RIM[1].0, RIM[3].0)), end((RIM[6].0, RIM[8].0)))
}

/// The face of the cut through the arthropod's shell at its rim, on its
/// right (or, `side` -1, its left), from `z0` to `z1` along it: across the
/// shell's thickness from its skin in to its lining (and where the lining's
/// all under the rim, near its ends, on across to its middle, closing it
/// over).
pub(super) fn rim_cap(pod: &Pod, (z0, z1): (f32, f32), side: f32, color: Color) -> Shape {
    let (skin, lining) = (rim_ends(pod, 0.0), rim_ends(pod, SHELL_THICK));
    let (z0, z1) = (z0.max(skin.0), z1.min(skin.1));
    let at = |z: f32, inset: f32| pod.point(z, pod.round_to_y(z, rim_at(z), 1.0, inset), inset);
    let across = |z: f32| {
        let inner = if z > lining.0 && z < lining.1 { at(z, SHELL_THICK) } else { Vec3::new(0.0, rim_at(z), z) };
        [at(z, 0.0), inner].map(|p| Vec3::new(p.x * side, p.y, p.z))
    };
    // (Close together, the rim's corners and the lining's ends among them.)
    let mut zs: Vec<f32> = steps(z0, z1, ((z1 - z0) / 0.003).ceil() as usize).collect();
    zs.extend(RIM.iter().map(|r| r.0).chain([lining.0, lining.1]).filter(|z| *z > z0 && *z < z1));
    zs.sort_by(f32::total_cmp);
    let mut kept: Vec<f32> = Vec::new();
    for (k, &z) in zs.iter().enumerate() {
        let corner = RIM.iter().any(|r| r.0 == z) || z == lining.0 || z == lining.1 || k + 1 == zs.len();
        if kept.last().is_none_or(|&last| corner || across(z)[0].distance(across(last)[0]) > 0.02) {
            kept.push(z);
        }
    }
    let mut out = Shape::default();
    for pair in kept.windows(2) {
        let ([a, b], [c, d]) = (across(pair[0]), across(pair[1]));
        let middle = (a + b + c + d) * 0.25 - rim_normal((pair[0] + pair[1]) * 0.5) * 0.05;
        for t in [[a, c, d], [a, d, b]] {
            if (t[1] - t[0]).cross(t[2] - t[0]).length() > 1e-7 {
                out.tri(t[0], t[1], t[2], middle, color);
            }
        }
    }
    out
}

/// What of `shape` is on the arthropod's door on `side`, and the rest.
pub(super) fn hatch_cut(shape: &Shape, side: f32) -> (Shape, Shape) {
    let out = Vec3::X * side;
    let (z0, z1, sill, x) = HATCH;
    let beyond = shape.clone().clip(out * x, -out);
    let door = beyond.clone().clip(Vec3::Z * z0, Vec3::NEG_Z).clip(Vec3::Z * z1, Vec3::Z).clip(Vec3::Y * sill, Vec3::NEG_Y);
    let mut rest = shape.clone().clip(out * x, out);
    rest.append(beyond.clone().clip(Vec3::Z * z0, Vec3::Z));
    rest.append(beyond.clone().clip(Vec3::Z * z1, Vec3::NEG_Z));
    rest.append(beyond.clip(Vec3::Z * z0, Vec3::NEG_Z).clip(Vec3::Z * z1, Vec3::Z).clip(Vec3::Y * sill, Vec3::Y));
    (door, rest)
}

/// The faces of the cuts through the arthropod's shell round its door on
/// `side` (across its thickness, from its skin in to its lining): up its
/// front and back from its sill to the rim, and along its sill. The door's
/// own (`door`: looking out of it), or the doorway's (looking into it).
pub(super) fn hatch_caps(pod: &Pod, side: f32, door: bool, color: Color) -> Shape {
    let (z0, z1, sill, _) = HATCH;
    let across = |z: f32, y: f32| [0.0, SHELL_THICK].map(|inset| pod.point(z, pod.round_to_y(z, y, side, inset), inset));
    let mut out = Shape::default();
    let strip = |out: &mut Shape, edge: &[[Vec3; 2]], looks: Vec3| {
        for pair in edge.windows(2) {
            let ([a, b], [c, d]) = (pair[0], pair[1]);
            out.quad([a, c, d, b], (a + b + c + d) * 0.25 - looks * 0.05, color);
        }
    };
    let away = if door { 1.0 } else { -1.0 };
    for (z, ahead) in [(z0, -1.0), (z1, 1.0)] {
        let edge: Vec<[Vec3; 2]> = steps(sill, rim_at(z), 14).map(|y| across(z, y)).collect();
        strip(&mut out, &edge, Vec3::Z * ahead * away);
    }
    let edge: Vec<[Vec3; 2]> = steps(z0, z1, 18).map(|z| across(z, sill)).collect();
    strip(&mut out, &edge, Vec3::NEG_Y * away);
    out
}

/// What of `shape` (the arthropod's shell) is under the line of its belly,
/// waving round it, and the rest: in narrow wedges round its middle, each
/// cut by the plane through its middle and where the line meets its skin
/// either side of the wedge.
pub(super) fn belly_cut(pod: &Pod, shape: Shape) -> (Shape, Shape) {
    let (low, mut high) = split(shape, Vec3::Y * (BELLY_LINE.0 + 0.12), Vec3::Y);
    let mut belly = Shape::default();
    let wedges = BELLY_LINE.2 * 4;
    let middle = Vec3::Y * SHELL.2;
    let round = |k: usize| TAU * k as f32 / wedges as f32;
    let way = |a: f32| Vec3::new(a.sin(), 0.0, a.cos());
    let line = |a: f32| {
        let y = BELLY_LINE.0 + BELLY_LINE.1 * (a * BELLY_LINE.2 as f32).sin();
        pod.exit(Vec3::Y * y, way(a), 0.0)
    };
    for k in 0..wedges {
        let (a, b) = (round(k), round(k + 1));
        let past = |t: f32| Vec3::new(t.cos(), 0.0, -t.sin());
        let wedge = low.clone().clip(Vec3::ZERO, -past(a)).clip(Vec3::ZERO, past(b));
        let (pa, pb) = (line(a), line(b));
        let n = (pa - middle).cross(pb - middle).normalize();
        let n = if n.y < 0.0 { -n } else { n };
        let (under, over) = split(wedge, middle, n);
        belly.append(under);
        high.append(over);
    }
    (belly, high)
}

/// What the arthropod's made of besides its paint: its belly, its lining,
/// its seat and consoles, its legs and their joints, its turrets (their
/// barrels, and the balls they're on), its pipes.
pub(super) struct Livery {
    pub(super) belly: (u8, u8, u8),
    pub(super) lining: (u8, u8, u8),
    pub(super) seat: (u8, u8, u8),
    pub(super) console: (u8, u8, u8),
    pub(super) leg: (u8, u8, u8),
    pub(super) joint: (u8, u8, u8),
    pub(super) barrel: (u8, u8, u8),
    pub(super) ball: (u8, u8, u8),
    pub(super) pipe: (u8, u8, u8),
}

/// As it usually is: dark underneath and inside, steel legs, gunmetal
/// turrets (its paint a car's).
pub(super) const PLAIN: Livery = Livery {
    belly: (50, 52, 56),
    lining: (96, 96, 102),
    seat: (58, 58, 64),
    console: (78, 78, 84),
    leg: (150, 152, 158),
    joint: (62, 62, 68),
    barrel: (100, 102, 108),
    ball: (66, 68, 74),
    pipe: (150, 152, 156),
};

/// As it was first drawn (now and then: [`DRAWN_ONE_IN`]): a lime belly,
/// lavender inside, pink legs, brass turrets (its paint teal).
pub(super) const DRAWN: Livery = Livery {
    belly: (118, 176, 64),
    lining: (178, 172, 206),
    seat: (150, 140, 184),
    console: (128, 120, 160),
    leg: (226, 176, 186),
    joint: (150, 112, 124),
    barrel: (214, 146, 64),
    ball: (120, 84, 44),
    pipe: (150, 152, 156),
};

/// One arthropod in so many is as it was first drawn ([`DRAWN`]), in its
/// own paint; where its looks are among the kinds'.
pub(super) const DRAWN_ONE_IN: usize = 100;
pub(super) const DRAWN_PAINT: usize = 10;
pub(super) const DRAWN_LOOKS: usize = Kind::ALL.len();

/// The arthropod, as it usually is.
pub(super) fn arthropod() -> Vec<Part> {
    arthropod_in(&PLAIN)
}

/// The arthropod, as it was first drawn.
pub(super) fn arthropod_drawn() -> Vec<Part> {
    arthropod_in(&DRAWN)
}

/// The arthropod (in `livery`): all but a ball of a body on six legs, open
/// on top. Its shell (thick: its cut edges closed across) painted over its
/// belly (the line between them waving round it), lined inside; a door in
/// either side under the rim's dip there; its spotlights on its front,
/// glass bulging over each sunk bulb, its eyes over them; its two turrets
/// low under them on their balls; two exhausts up out of its back. In its
/// cab: the seat in its middle, its back standing up out of the top; a
/// console either side with a stick on it (the left to walk with, the
/// right to turn), a screen ahead, a footrest. Its legs are made apart
/// ([`arthropod_legs`]), each hinged at the end of a stub out from its side.
pub(super) fn arthropod_in(livery: &Livery) -> Vec<Part> {
    let mut m = Model::default();
    let [mut body, mut paint, glass, lamps] = [(); 4].map(|_| Shape::default());
    let w = Color::WHITE;
    let pod = shell();
    let mut skin = under_rim(pod.shape(0.0, 56, false, w));
    let mut lining = under_rim(pod.shape(SHELL_THICK, 56, false, c(livery.lining)).inside_out());
    let (z0, z1, sill, _) = HATCH;
    for side in [-1.0f32, 1.0] {
        // The shell's cut at its rim, before and behind the door.
        paint.append(rim_cap(&pod, (-2.0, z0), side, w));
        paint.append(rim_cap(&pod, (z1, 2.0), side, w));
        paint.append(hatch_caps(&pod, side, false, w));
        // The door, hinged at its front edge (and the cut along its top).
        let hinge = pod.point(z0, pod.round_to_y(z0, (sill + rim_at(z0)) * 0.5, side, 0.0), 0.0);
        let door = m.part(Role::Door(side), hinge);
        let (cut, rest) = hatch_cut(&skin, side);
        skin = rest;
        door[PAINT].append(cut);
        let (cut, rest) = hatch_cut(&lining, side);
        lining = rest;
        door[BODY].append(cut);
        door[PAINT].append(rim_cap(&pod, (z0, z1), side, w));
        door[PAINT].append(hatch_caps(&pod, side, true, w));
        // Its handle: a bar on two stand-offs, outside towards the back.
        let (z, y) = (z1 - 0.15, rim_at(z1) - 0.12);
        let t = pod.round_to_y(z, y, side, 0.0);
        let (at, out) = (pod.point(z, t, 0.0), pod.normal(z, t));
        for dz in [-0.05f32, 0.05] {
            door[BODY].tube(at + Vec3::Z * dz - out * 0.005, at + Vec3::Z * dz + out * 0.03, (0.008, 0.008), 6, c(METAL));
        }
        door[BODY].tube(at + out * 0.035 - Vec3::Z * 0.07, at + out * 0.035 + Vec3::Z * 0.07, (0.013, 0.013), 8, c(METAL));
    }
    let (belly, top) = belly_cut(&pod, skin);
    body.append(belly.coloured(c(livery.belly)));
    paint.append(top);
    body.append(lining);
    arthropod_front(&mut m, &mut body, &pod, livery);
    arthropod_cab(&mut m, &mut body, &pod, livery);
    // The exhausts, up out of its back: each pipe a darker band near its
    // end, its mouth sooty.
    for (from, to) in PIPES {
        let way = (to - from).normalize();
        body.tube(from, to - way * 0.12, (0.06, 0.06), 10, c(livery.pipe));
        body.tube(to - way * 0.12, to - way * 0.07, (0.067, 0.067), 10, c(TRIM));
        body.tube(to - way * 0.07, to, (0.06, 0.06), 10, c(livery.pipe));
        body.tube(to - way * 0.01, to + way * 0.003, (0.045, 0.045), 10, c((20, 20, 22)));
    }
    // A stub out from its side for each leg, a collar at its end, where the
    // leg's hinged.
    for k in 0..6 {
        let (hip, ..) = leg(k);
        let out = (hip * Vec3::new(1.0, 0.0, 1.0)).normalize();
        let base = hip - out * (COXA + 0.08);
        body.tube(base, hip - out * 0.04, (0.11, 0.095), 12, c(livery.joint));
        body.tube(hip - out * 0.075, hip - out * 0.035, (0.13, 0.13), 14, c(livery.belly));
    }
    m.shell([body, paint, glass, lamps], (-0.6, 0.6));
    m.done()
}

/// The arthropod's front: its spotlights (a ring standing out from the
/// shell round a bowl sunk in it, its bulb in that, glass bulging out over
/// it), its eyes over them (lit while someone's in it), and its turrets
/// low under them, each a barrel on a ball in a socket.
pub(super) fn arthropod_front(m: &mut Model, body: &mut Shape, pod: &Pod, livery: &Livery) {
    let ahead = |p: Vec3| p * Vec3::new(1.0, 1.0, 0.0);
    for k in 0..2 {
        let at = SPOTS[k];
        let out = pod.exit_normal(ahead(at), Vec3::NEG_Z);
        let lamp = m.part(Role::Lamp(Lamp::Head(k)), at);
        let place = |shape: Shape| shape.turned(Quat::from_rotation_arc(Vec3::X, out)).moved(at);
        let mut ring = Shape::default();
        lathe(&mut ring, Vec3::ZERO, &[(-0.005, 0.135), (-0.005, 0.162), (0.054, 0.162), (0.06, 0.154), (0.06, 0.135), (-0.005, 0.135)], 24, |_| c(TRIM));
        lamp[BODY].append(place(ring));
        let mut bowl = Shape::default();
        lathe(&mut bowl, Vec3::ZERO, &[(0.048, 0.136), (0.002, 0.036), (-0.003, 0.0)], 24, |_| c((250, 246, 228)));
        bowl.ball(Vec3::X * 0.022, Vec3::splat(0.026), 1, c((255, 250, 235)));
        lamp[LAMPS].append(place(bowl));
        let mut lens = Shape::default();
        dome(&mut lens, Vec3::X * 0.06, 0.145, Vec3::X, c((210, 225, 235)));
        lamp[GLASS].append(place(lens));
        // An eye: a red lens in a dark ring.
        let eye = EYES[k];
        let out = pod.exit_normal(ahead(eye), Vec3::NEG_Z);
        body.tube(eye - out * 0.004, eye + out * 0.022, (0.085, 0.085), 14, c(DARK));
        dome(&mut m.part(Role::Lamp(Lamp::Dash), (EYES[0] + EYES[1]) * 0.5)[LAMPS], eye + out * 0.02, 0.064, out, c((255, 64, 52)));
        // A turret: in its socket, a ball with the barrel on it, a collar
        // round the barrel and a ring round its muzzle, its bore dark.
        let at = TURRETS[k];
        let out = pod.exit_normal(ahead(at), Vec3::NEG_Z);
        let skin = at - out * 0.035;
        body.tube(skin - out * 0.005, skin + out * 0.025, (0.15, 0.15), 18, c(DARK));
        let turret = &mut m.part(Role::Turret(k), at)[BODY];
        turret.ball(at, Vec3::splat(0.11), 2, c(livery.ball));
        let along = |d: f32| at + Vec3::NEG_Z * d;
        turret.tube(along(0.07), along(BARREL - 0.07), (0.045, 0.04), 12, c(livery.barrel));
        turret.tube(along(0.12), along(0.19), (0.068, 0.068), 12, c(livery.barrel));
        turret.tube(along(BARREL - 0.08), along(BARREL), (0.055, 0.055), 12, c(livery.barrel));
        turret.tube(along(BARREL - 0.02), along(BARREL + 0.003), (0.028, 0.028), 10, c((24, 22, 20)));
    }
}

/// The arthropod's cab: its floor (and under it, at either door, a panel
/// down to the sill), a footrest at its front; the seat in its middle, its
/// back standing up out of the top, rounded; a console either side, a
/// stick on each (parts of their own, leaning as they're pushed); a screen
/// across its front.
pub(super) fn arthropod_cab(m: &mut Model, body: &mut Shape, pod: &Pod, livery: &Livery) {
    let v = Vec3::new;
    let floor = ARTHROPOD.floor;
    let inset = SHELL_THICK + 0.01;
    let zs: Vec<f32> = steps(-0.8, 0.82, 24).collect();
    deck(body, &zs, |z| pod.point(z, pod.round_to_y(z, floor, 1.0, inset), inset).x, (floor - 0.03, floor), c(DARK));
    let (z0, z1, sill, _) = HATCH;
    let x = steps(z0, z1, 8).map(|z| pod.point(z, pod.round_to_y(z, sill, 1.0, inset), inset).x).fold(f32::MAX, f32::min);
    for side in [-1.0f32, 1.0] {
        slab(body, span(side * (x - 0.03), side * x), (sill - 0.01, floor - 0.03), (z0 + 0.01, z1 - 0.01), c(livery.console));
    }
    body.cuboid(v(0.0, floor + 0.065, -0.35), v(0.26, 0.015, 0.075), Quat::from_rotation_x(0.5), c(TRIM));
    slab(body, (-0.24, 0.24), (floor, floor + 0.055), (-0.4, -0.3), c(DARK));
    // The seat: its cushion on a pedestal, its back rounded off at the top.
    let seat = c(livery.seat);
    let hips = ARTHROPOD.hips.y;
    slab(body, (-0.16, 0.16), (floor, hips - 0.17), (0.18, 0.5), c(DARK));
    let cushion = hips - 0.11;
    body.append(loft(&[(0.1, cushion, 0.2, 0.05), (0.13, cushion + 0.01, 0.245, 0.065), (0.52, cushion + 0.01, 0.245, 0.065), (0.56, cushion, 0.2, 0.05)], 3.0, 16, seat));
    let back = loft(&[(0.0, 0.0, 0.23, 0.05), (0.03, 0.0, 0.245, 0.065), (0.7, 0.0, 0.245, 0.065), (0.84, 0.0, 0.22, 0.065), (0.92, 0.0, 0.16, 0.06), (0.96, 0.0, 0.06, 0.04)], 3.0, 16, seat);
    body.append(back.turned(Quat::from_rotation_x(0.2) * Quat::from_rotation_x(-PI / 2.0)).moved(v(0.0, hips - 0.07, 0.6)));
    // The consoles, and the sticks on them, each in its boot.
    for (k, &(foot, knob)) in STICKS.iter().enumerate() {
        let x = foot.x;
        slab(body, span(x - 0.09, x + 0.09), (floor, foot.y - 0.01), (-0.34, 0.1), c(livery.console));
        body.tube(foot - Vec3::Y * 0.012, foot + Vec3::Y * 0.02, (0.045, 0.032), 10, c(DARK));
        let stick = &mut m.part(Role::Stick(k), foot)[BODY];
        stick.tube(foot, knob - (knob - foot).normalize() * 0.025, (0.014, 0.012), 8, c(METAL));
        stick.ball(knob, Vec3::new(0.034, 0.042, 0.034), 1, c(DARK));
        stick.cuboid(knob + v(0.0, 0.0, -0.035), v(0.008, 0.012, 0.01), Quat::IDENTITY, c((190, 40, 36)));
    }
    // The screen, on a panel across its front.
    let tilt = Quat::from_rotation_x(-0.45);
    let panel = v(0.0, 1.2, -0.68);
    body.cuboid(panel, v(0.32, 0.09, 0.02), tilt, c(DARK));
    // (A map of what's about on it: rings round the middle, lines across.)
    let at = |x: f32, y: f32, out: f32| panel + tilt * v(x, y, out);
    let screen = &mut m.part(Role::Lamp(Lamp::Dash), panel)[LAMPS];
    screen.cuboid(at(0.0, 0.0, 0.022), v(0.2, 0.065, 0.003), tilt, c((90, 220, 196)));
    let line = c((30, 110, 100));
    for x in [-0.13f32, -0.065, 0.065, 0.13] {
        screen.cuboid(at(x, 0.0, 0.0285), v(0.0025, 0.06, 0.0005), tilt, line);
    }
    screen.cuboid(at(0.0, 0.0, 0.0325), v(0.195, 0.0025, 0.0005), tilt, line);
    for r in [0.03f32, 0.06] {
        screen.ring(at(0.0, 0.0, 0.038), tilt * Quat::from_rotation_x(PI / 2.0), (r, 0.0025), (24, 3), line);
    }
}

/// The arthropod's leg `k` (0 the left front, 1 the right front, then the
/// middle ones and the back ones): its hip, and where its foot goes
/// standing and folded (out, back).
pub(super) fn leg(k: usize) -> (Vec3, Vec2, Vec2) {
    let (hip, stand, folded) = LEGS[k / 2];
    let side = if k.is_multiple_of(2) { -1.0 } else { 1.0 };
    (hip * Vec3::new(side, 1.0, 1.0), stand * Vec2::new(side, 1.0), folded * Vec2::new(side, 1.0))
}

/// Which way the stub the arthropod's leg `k` is hinged on stands out (in
/// its frame): level, out from its middle.
pub(super) fn coxa(k: usize) -> Vec3 {
    (leg(k).0 * Vec3::new(1.0, 0.0, 1.0)).normalize()
}

/// Where the knee of a leg hinged at `hip` (on a stub standing out along
/// `out`, `up` its body's up) is with its foot at `foot`, as far as its
/// joints let it reach there: its thigh no further round from `out` than
/// [`HIP_CONE`], its knee bent no tighter, and no further round from up,
/// than [`KNEE`]; as near bent straight up as that lets it. None, if they
/// don't let it reach there.
pub(super) fn bend(hip: Vec3, foot: Vec3, out: Vec3, up: Vec3) -> Option<Vec3> {
    bent(hip, foot, out, up, HIP_CONE)
}

/// As [`bend`], its thigh no further round from `out` than `cone`.
pub(super) fn bent(hip: Vec3, foot: Vec3, out: Vec3, up: Vec3, cone: f32) -> Option<Vec3> {
    let d = foot.distance(hip);
    let closest = (THIGH * THIGH + SHIN * SHIN - 2.0 * THIGH * SHIN * KNEE.0.cos()).sqrt();
    if d > THIGH + SHIN || d < closest {
        return None;
    }
    let way = (foot - hip) / d;
    let along = (THIGH * THIGH - SHIN * SHIN + d * d) / (2.0 * d);
    let r = (THIGH * THIGH - along * along).max(0.0).sqrt();
    // (Round the line from the hip to the foot, the knee goes round a
    // circle: `e1` bent straight up (up and out over the stub, as it would
    // be with the foot straight below: with the foot anywhere up or down
    // straight out from the stub, that's just up), `e2` a quarter round.)
    let lift = up + out;
    let e1 = (lift - way * lift.dot(way)).try_normalize().unwrap_or_else(|| way.any_orthonormal_vector());
    let e2 = way.cross(e1);
    // Its thigh's in the cone where its share along `out` (as far round as
    // `a`) is enough: round from `phase`, as far as `w` either way.
    let (a1, a2) = (r * e1.dot(out), r * e2.dot(out));
    let (need, amp) = (THIGH * cone.cos() - along * way.dot(out), (a1 * a1 + a2 * a2).sqrt());
    let a = if need <= -amp {
        0.0
    } else if need > amp {
        return None;
    } else {
        let (phase, w) = (a2.atan2(a1), (need / amp).clamp(-1.0, 1.0).acos());
        if wrap(phase).abs() <= w {
            0.0
        } else {
            [wrap(phase - w), wrap(phase + w)].into_iter().filter(|a| a.abs() <= KNEE.1).min_by(|x, y| x.abs().total_cmp(&y.abs()))?
        }
    };
    Some(hip + way * along + (e1 * a.cos() + e2 * a.sin()) * r)
}

/// Where a leg hinged at `hip` (on a stub standing out along `out`, `up`
/// its body's up) with its foot at `foot` has its knee: as its joints let
/// it reach there ([`bend`]); with the foot out of their reach, reaching
/// as near it as they let it (as far towards it as it reaches, or its
/// thigh at the edge of its cone).
pub(super) fn knee(hip: Vec3, foot: Vec3, out: Vec3, up: Vec3) -> Vec3 {
    if let Some(knee) = bend(hip, foot, out, up) {
        return knee;
    }
    let closest = (THIGH * THIGH + SHIN * SHIN - 2.0 * THIGH * SHIN * KNEE.0.cos()).sqrt();
    let way = (foot - hip).normalize_or(out);
    let d = foot.distance(hip).clamp(closest + 1e-3, THIGH + SHIN - 1e-3);
    if let Some(knee) = bend(hip, hip + way * d, out, up) {
        return knee;
    }
    // (Its thigh as near pointing the way it'd bend up towards the foot as
    // its cone lets it.)
    let along = (THIGH * THIGH - SHIN * SHIN + d * d) / (2.0 * d);
    let lift = (up + out - way * (up + out).dot(way)).normalize_or(out);
    let thigh = (way * along + lift * (THIGH * THIGH - along * along).max(0.0).sqrt()).normalize_or(out);
    hip + within(thigh, out, HIP_CONE) * THIGH
}

/// `dir` (a unit), turned towards `axis` (a unit) as far as it must be to be
/// no further round from it than `most` (rad).
pub(super) fn within(dir: Vec3, axis: Vec3, most: f32) -> Vec3 {
    if dir.angle_between(axis) <= most {
        return dir;
    }
    let side = (dir - axis * dir.dot(axis)).normalize_or(axis.any_orthonormal_vector());
    axis * most.cos() + side * most.sin()
}

/// Where the arthropod's leg `k`'s thigh and shin are (each placed where
/// it's hinged and turned along it), its foot at `foot` (all in its frame):
/// as its joints let it reach there ([`knee`]); out of their reach, its
/// shin no further round from its thigh than its knee folds, short of it.
pub(super) fn leg_pose(k: usize, foot: Vec3) -> (Transform, Transform) {
    let (hip, ..) = leg(k);
    let knee = knee(hip, foot, coxa(k), Vec3::Y);
    let thigh = (knee - hip).normalize_or(coxa(k));
    let foot = knee + within((foot - knee).normalize_or(thigh), thigh, PI - KNEE.0) * SHIN;
    let (upper, lower) = limbs(hip, knee, foot);
    (Transform::from_translation(hip).with_rotation(upper), Transform::from_translation(knee).with_rotation(lower))
}

/// How a leg's thigh and shin are turned to go from `hip` through `knee`
/// to `foot` (each lying along its own z from where it's hinged, its x the
/// hinge's axis).
pub(super) fn limbs(hip: Vec3, knee: Vec3, foot: Vec3) -> (Quat, Quat) {
    let hinge = (knee - hip).cross(foot - knee).normalize_or((knee - hip).any_orthonormal_vector());
    let along = |a: Vec3, b: Vec3| {
        let z = (b - a).normalize_or(Vec3::NEG_Y);
        let x = (hinge - z * hinge.dot(z)).normalize_or(z.any_orthonormal_vector());
        Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z))
    };
    (along(hip, knee), along(knee, foot))
}

/// The arthropod's legs (in `livery`; see [`VehicleAssets::legs`]): a
/// thigh, its ball at the hip, tapering out to the ball of its knee, a
/// collar round it short of that; a shin, tapering from the knee to its
/// ankle (a collar round it there), then its foot to a point.
pub(super) fn arthropod_legs(livery: &Livery) -> [Shape; 2] {
    let along = |z: f32| Vec3::Z * z;
    let (leg, joint) = (c(livery.leg), c(livery.joint));
    let mut thigh = Shape::default();
    thigh.ball(Vec3::ZERO, Vec3::splat(0.1), 1, joint);
    thigh.tube(along(0.05), along(THIGH - 0.06), (0.085, 0.066), 10, leg);
    thigh.tube(along(THIGH - 0.24), along(THIGH - 0.19), (0.08, 0.08), 12, joint);
    thigh.ball(along(THIGH), Vec3::splat(0.092), 1, joint);
    let mut shin = Shape::default();
    let ankle = SHIN - 0.4;
    shin.tube(along(0.06), along(SHIN - 0.12), (0.066, 0.034), 10, leg);
    shin.tube(along(ankle - 0.03), along(ankle + 0.03), (0.07, 0.07), 12, joint);
    shin.tube(along(SHIN - 0.14), along(SHIN), (0.04, 0.003), 8, joint);
    [thigh, shin]
}

/// The flash at a turret's muzzle (its middle on it, out along -z).
pub(super) fn muzzle_flash() -> Shape {
    let mut s = Shape::default();
    let hot = srgb(255, 226, 150);
    for k in 0..3 {
        let turn = Quat::from_rotation_z(PI * k as f32 / 3.0);
        let (a, b) = (turn * Vec3::new(-0.07, 0.0, 0.0), turn * Vec3::new(0.07, 0.0, 0.0));
        s.quad([a, b, b + Vec3::NEG_Z * 0.04, a + Vec3::NEG_Z * 0.04], turn * Vec3::Y, hot);
        s.quad([a, b, b + Vec3::NEG_Z * 0.04, a + Vec3::NEG_Z * 0.04], turn * Vec3::NEG_Y, hot);
    }
    s.tube(Vec3::ZERO, Vec3::NEG_Z * 0.2, (0.05, 0.0), 6, hot);
    s
}
