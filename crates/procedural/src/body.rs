//! The bodies the worlds are made for: how big the player is and how hard
//! it falls, which say what's walked, climbed and jumped; and how far a
//! creature will drop. (The game's `player` and `enemies` have these from
//! here.)

/// Collision radius of the player (capsule when walking, sphere otherwise).
pub const RADIUS: f32 = 0.35;
/// Half the length of the walking capsule's core segment (total height 1.7 m).
pub const HALF: f32 = 0.5;
pub const GRAVITY: f32 = 22.0;
/// Those that walk won't step off an edge with more than this below (m).
pub const SAFE_DROP: f32 = 3.0;
