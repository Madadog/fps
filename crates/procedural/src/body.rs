//! The bodies the worlds are made for: how big the player is and how hard
//! it falls, which say what's walked, climbed and jumped; and how far a
//! creature will drop. (The game's `player` and `enemies` have these from
//! here.)

/// Collision radius of the player (capsule when walking, sphere otherwise).
pub const RADIUS: f32 = 0.35;
/// Half the length of the walking capsule's core segment (total height 1.7 m).
pub const HALF: f32 = 0.5;
/// How hard everything falls as it comes (m/s²): what the worlds are made
/// for, whatever [`gee`] says now.
pub const GRAVITY: f32 = 22.0;

static GEE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(GRAVITY.to_bits());

/// How hard everything falls just now (m/s²): [`GRAVITY`], unless the
/// game's settings say otherwise ([`set_gee`]). The one for the whole
/// program: the player, the creatures, the vehicles, the props, whatever's
/// thrown.
pub fn gee() -> f32 {
    f32::from_bits(GEE.load(std::sync::atomic::Ordering::Relaxed))
}

/// Everything falls this hard from now on (m/s²; never upwards).
pub fn set_gee(g: f32) {
    GEE.store(if g.is_finite() { g.max(0.0) } else { GRAVITY }.to_bits(), std::sync::atomic::Ordering::Relaxed);
}
/// Those that walk won't step off an edge with more than this below (m).
pub const SAFE_DROP: f32 = 3.0;
