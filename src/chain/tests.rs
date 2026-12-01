use super::*;
use bevy::ecs::system::RunSystemOnce;
use crate::player::{MoveInput, step};

const DT: f32 = 1.0 / 60.0;

/// A floor 200 m across at y = 0 (with a wall 6 m high across x = 60,
/// facing back), for the player and the simulation both.
fn floor() -> Vec<[Vec3; 3]> {
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let (a, b, c, d) = (at(-100.0, 0.0, -100.0), at(100.0, 0.0, -100.0), at(100.0, 0.0, 100.0), at(-100.0, 0.0, 100.0));
    let (e, f, g, h) = (at(60.0, 0.0, -100.0), at(60.0, 0.0, 100.0), at(60.0, 6.0, 100.0), at(60.0, 6.0, -100.0));
    vec![[a, c, b], [a, d, c], [e, g, f], [e, h, g]]
}

/// A world with what [`wield`] and the simulation need, the game
/// running, the cannon in hand, the player standing at the origin
/// looking along +x.
fn yard(settings: PlayerSettings) -> World {
    yard_of(settings, floor())
}

/// [`yard`], its ground made of `tris`.
fn yard_of(settings: PlayerSettings, tris: Vec<[Vec3; 3]>) -> World {
    let mut w = World::new();
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_secs_f32(DT));
    w.insert_resource(time);
    w.insert_resource(ButtonInput::<MouseButton>::default());
    w.insert_resource(GameState { menu_open: false, ..default() });
    w.insert_resource(PlayerSettings { weapon: Weapon::Chain, ..settings });
    w.insert_resource(Possession::default());
    let mut combat = Combat::default();
    combat.armed = true;
    w.insert_resource(combat);
    w.insert_resource(Arsenal::default());
    w.insert_resource(Chain::default());
    let mut player = Player::default();
    player.place(Vec3::new(0.0, HALF + RADIUS + crate::player::EYE, 0.0), Vec3::X);
    w.insert_resource(player);
    w.insert_resource(CollisionWorld::new(tris.clone(), 4.0));
    let mut props = Props::default();
    props.physics.set_world(&tris);
    w.insert_resource(props);
    w.insert_resource(PropAssets::blank());
    w.insert_resource(Assets::<Mesh>::default());
    w.insert_resource(Sfx::default());
    w.insert_resource(crate::effects::Effects::default());
    w.insert_resource(crate::gravity::Grip::default());
    w.insert_resource(physics::PhysicsSettings::default());
    w.insert_resource(crate::props::PhysicsReadout::default());
    w
}

/// `frames` of the game, as it goes: the player's step (walking as
/// `input` says), the simulation's, then the cannon.
fn play(w: &mut World, frames: usize, input: MoveInput) {
    for _ in 0..frames {
        w.resource_scope(|w, mut world: Mut<CollisionWorld>| {
            let settings = w.resource::<PlayerSettings>().clone();
            let mut player = w.resource_mut::<Player>();
            step(&mut player, &mut world, &settings, input, DT);
        });
        w.run_system_once(crate::props::simulate).unwrap();
        w.run_system_once(wield).unwrap();
    }
}

fn click(w: &mut World, button: MouseButton, down: bool) {
    let mut mouse = w.resource_mut::<ButtonInput<MouseButton>>();
    if down {
        mouse.press(button);
    } else {
        mouse.release(button);
    }
}

/// Fired with a click, looking `pitch` up: the ball, made.
fn fire(w: &mut World, pitch: f32) -> Entity {
    w.resource_mut::<Player>().pitch = pitch;
    click(w, MouseButton::Left, true);
    play(w, 1, MoveInput::default());
    click(w, MouseButton::Left, false);
    w.resource::<Chain>().ball.expect("fired")
}

fn ball_at(w: &World) -> Vec3 {
    w.resource::<Chain>().at
}

#[test]
fn the_ball_flies_out_until_the_chain_brings_it_up_short() {
    // Fired a little upwards on a chain of 8 m: it goes out, and
    // never gets much further than the chain from the player (it
    // pulls the player along after it, as heavy as it is); a heavier
    // ball pulls the player further.
    let mut pulled = Vec::new();
    for across in [0.16, 0.4] {
        let mut w = yard(PlayerSettings { chain_length: 8.0, chain_ball: across, ..default() });
        fire(&mut w, 0.2);
        let mut furthest: f32 = 0.0;
        for _ in 0..120 {
            play(&mut w, 1, MoveInput::default());
            let p = w.resource::<Player>().pos;
            furthest = furthest.max(p.distance(ball_at(&w)));
        }
        let (chain, p) = (w.resource::<Chain>(), w.resource::<Player>());
        assert!(chain.out() && furthest > 7.0 && furthest < 9.0, "{across} m across: as far as {furthest} m off");
        assert!((chain.out - 8.0).abs() < 1e-3, "{across} m across: {} m out", chain.out);
        assert!(chain.at.x > 5.0, "{across} m across: the ball's at {}", chain.at);
        pulled.push(p.pos.x);
    }
    assert!(pulled[0] > 0.3 && pulled[1] > pulled[0] + 1.0, "pulled along to {pulled:?}");
}

/// Fired and left to come to rest; then wound in with right click
/// held, for so long: where the ball was before winding, where it is
/// after, where the player is, and whether it's back in the cannon.
fn wound(settings: PlayerSettings, seconds: f32) -> (Vec3, Vec3, Vec3, bool) {
    let (before, after, (_, at), caught) = wound_from(settings, seconds);
    (before, after, at, caught)
}

/// [`wound`], with where the player was before winding as well.
fn wound_from(settings: PlayerSettings, seconds: f32) -> (Vec3, Vec3, (Vec3, Vec3), bool) {
    let mut w = yard(PlayerSettings { chain_length: 12.0, ..settings });
    fire(&mut w, 0.15);
    play(&mut w, 240, MoveInput::default());
    let (before, was) = (ball_at(&w), w.resource::<Player>().pos);
    click(&mut w, MouseButton::Right, true);
    play(&mut w, (seconds * 60.0) as usize, MoveInput::default());
    (before, ball_at(&w), (was, w.resource::<Player>().pos), !w.resource::<Chain>().out())
}

#[test]
fn winding_in_one_way_draws_the_player_to_the_ball() {
    // The ball lies some way off; wound in, the player comes to it, and
    // it's caught back into the cannon, not having moved.
    let (before, after, at, caught) = wound(PlayerSettings::default(), 3.0);
    assert!(before.x > 6.0, "the ball's only at {before}");
    assert!(caught, "not caught: the player's at {at}, the ball at {after}");
    assert!(after.distance(before) < 0.3, "the ball moved from {before} to {after}");
    assert!(at.x > before.x - 2.0, "the player's only at {at}");
}

#[test]
fn winding_in_both_ways_brings_a_small_ball_back_and_goes_to_a_big_one() {
    // Both ways: a small ball comes most of the way back to the player;
    // a big one, the player goes most of the way to it.
    for (across, ball_comes) in [(0.12, true), (0.6, false)] {
        let s = PlayerSettings { chain_ball: across, chain_retract: Retract::Both, ..default() };
        let (before, after, at, caught) = wound(s, 4.0);
        assert!(caught, "{across} m across: not caught: the player's at {at}, the ball at {after}");
        let came = before.x - after.x;
        let went = at.x;
        assert_eq!(came > went, ball_comes, "{across} m across: the ball came {came} m, the player went {went} m");
    }
}

#[test]
fn winding_the_ball_to_you_hauls_even_a_big_one_back_and_holds_you_still() {
    // The ball to you: a ball 0.6 m across (880 kg) comes all the way
    // back and is caught; the player stays where they were.
    let s = PlayerSettings { chain_ball: 0.6, chain_retract: Retract::ToYou, ..default() };
    let (before, after, (was, at), caught) = wound_from(s, 5.0);
    assert!(caught, "not caught: the ball's at {after}, from {before}; the player at {at}");
    assert!(at.distance(was) < 0.3, "the player went from {was} to {at}");
    assert!(before.distance(was) > 6.0, "the ball was only {} m off", before.distance(was));
}

#[test]
fn wound_in_to_a_ball_up_on_a_ledge_the_player_climbs_over_its_edge() {
    // Ground at y = 0 up to x = 10, and a ledge 3 m up from there on;
    // the ball lying up on it 8 m back from its edge, the player 8 m
    // short of it below. Wound in, the player's drawn to the foot of
    // it, up and over, to the ball, never going much faster than it
    // winds (nor flung on by what was wound while held back), and
    // catches it.
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let (h, edge) = (3.0, 10.0);
    let tris = vec![
        [at(-50.0, 0.0, -50.0), at(edge, 0.0, 50.0), at(edge, 0.0, -50.0)],
        [at(-50.0, 0.0, -50.0), at(-50.0, 0.0, 50.0), at(edge, 0.0, 50.0)],
        [at(edge, h, -50.0), at(50.0, h, 50.0), at(50.0, h, -50.0)],
        [at(edge, h, -50.0), at(edge, h, 50.0), at(50.0, h, 50.0)],
        [at(edge, 0.0, -50.0), at(edge, h, 50.0), at(edge, h, -50.0)],
        [at(edge, 0.0, -50.0), at(edge, 0.0, 50.0), at(edge, h, 50.0)],
    ];
    let s = PlayerSettings::default();
    let mut w = yard_of(s.clone(), tris);
    w.resource_mut::<Player>().pos.x = 2.0;
    let r = radius(&s);
    let lying = at(18.0, h + r, 0.0);
    let ball = w
        .run_system_once(move |mut commands: Commands, assets: Res<PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
            crate::props::launch(&mut commands, &assets, &mut meshes, &mut props, physics::Shape::Ball(r), Stuff::Steel, (lying, Quat::IDENTITY), Vec3::ZERO)
        })
        .unwrap();
    {
        let mut chain = w.resource_mut::<Chain>();
        (chain.ball, chain.radius, chain.out) = (Some(ball), r, 17.0);
    }
    play(&mut w, 20, MoveInput::default());
    click(&mut w, MouseButton::Right, true);
    let mut fastest: f32 = 0.0;
    for _ in 0..300 {
        play(&mut w, 1, MoveInput::default());
        fastest = fastest.max(w.resource::<Player>().vel.length());
        if !w.resource::<Chain>().out() {
            break;
        }
    }
    let p = w.resource::<Player>();
    assert!(!w.resource::<Chain>().out(), "not caught: the player's at {}", p.pos);
    assert!(p.pos.y > h + 0.5 && p.pos.x > 15.0, "the player's at {}", p.pos);
    assert!(fastest < s.chain_reel * 1.2 + 6.0, "as fast as {fastest} m/s");
}

/// The faces of a box from `lo` to `hi`, facing out.
fn block(lo: Vec3, hi: Vec3) -> Vec<[Vec3; 3]> {
    let at = |x: usize, y: usize, z: usize| Vec3::new([lo.x, hi.x][x], [lo.y, hi.y][y], [lo.z, hi.z][z]);
    let quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| [[a, b, c], [a, c, d]];
    [
        quad(at(0, 0, 0), at(0, 0, 1), at(0, 1, 1), at(0, 1, 0)),
        quad(at(1, 0, 0), at(1, 1, 0), at(1, 1, 1), at(1, 0, 1)),
        quad(at(0, 0, 0), at(1, 0, 0), at(1, 0, 1), at(0, 0, 1)),
        quad(at(0, 1, 0), at(0, 1, 1), at(1, 1, 1), at(1, 1, 0)),
        quad(at(0, 0, 0), at(0, 1, 0), at(1, 1, 0), at(1, 0, 0)),
        quad(at(0, 0, 1), at(1, 0, 1), at(1, 1, 1), at(0, 1, 1)),
    ]
    .concat()
}

#[test]
fn the_chain_wraps_round_corners_and_slips_off_them() {
    // A square pillar 2 m across at the middle; the ball's end 5 m off
    // to its left (-x). The player's end goes round from in front of
    // it (+z) to its right: the chain comes round its front left
    // corner, then its front right, just off each. Going back round,
    // it slips off each again.
    let mut world = CollisionWorld::new(block(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 10.0, 1.0)), 2.0);
    let ball = Vec3::new(-5.0, 1.0, 0.0);
    let round = |a: f32| Vec3::new(5.0 * a.cos(), 1.0, 5.0 * a.sin());
    let steps: Vec<f32> = (0..=60).map(|k| FRAC_PI_2 * (1.0 - k as f32 / 60.0)).collect();
    let mut bends = Vec::new();
    for w in steps.windows(2) {
        wrap(&mut world, &mut bends, (round(w[0]), ball), (round(w[1]), ball));
    }
    assert_eq!(bends.len(), 2, "{bends:?}");
    let near = |at: Vec3, corner: Vec3| at.distance(corner) < 0.1 && at.x.abs() > 1.0 && at.z > 1.0;
    assert!(near(bends[0], Vec3::new(1.0, 1.0, 1.0)) && near(bends[1], Vec3::new(-1.0, 1.0, 1.0)), "{bends:?}");
    for w in steps.windows(2).rev() {
        wrap(&mut world, &mut bends, (round(w[1]), ball), (round(w[0]), ball));
    }
    assert!(bends.is_empty(), "{bends:?}");
}

#[test]
fn links_drawn_smaller_go_nearer_together() {
    // Along a straight way 3 m long: links 0.1 m long, drawn half as
    // big over its first metre. Each as far from the next as their
    // sizes (as much of a share of it), all the way to the end.
    let points = [Vec3::ZERO, Vec3::new(0.0, 0.0, -3.0)];
    let links = links_along(&points, &[0.0, 3.0], 0.1, |at| if at.z > -1.0 { 0.5 } else { 1.0 });
    assert!(links.len() > 40 && links.len() < MOST_LINKS, "{} links", links.len());
    for w in links.windows(2) {
        let ((a, way, s), (b, _, _)) = (w[0], w[1]);
        assert!(way.distance(Vec3::NEG_Z) < 1e-5 && (a.distance(b) - s * PITCH).abs() < 1e-4, "{a} to {b}, {s} big");
    }
    let last = links[links.len() - 1];
    assert!(links[0].2 == 0.05 && last.2 == 0.1 && last.0.z < -3.0 + 0.1 * PITCH, "first {:?}, last {last:?}", links[0]);
}

#[test]
fn the_chain_stays_round_a_thin_post_it_is_swept_across() {
    // A post 0.3 m across at the middle, the ball's end 15 m beyond it
    // (+z), just off to its left: the player's end goes across in
    // front of it from left to right, the chain coming round its near
    // left corner and staying round it (the straight way past it clear
    // on its far side), through nothing all the way; and back again,
    // slipping off it.
    let mut world = CollisionWorld::new(block(Vec3::new(-0.15, 0.0, -0.15), Vec3::new(0.15, 10.0, 0.15)), 2.0);
    let ball = Vec3::new(-0.5, 1.0, 15.0);
    let across = |t: f32| Vec3::new(-0.6 + 3.6 * t, 1.0, -4.0);
    let clear = |world: &mut CollisionWorld, bends: &[Vec3], end: Vec3| {
        let way = [&[end][..], bends, &[ball]].concat();
        way.windows(2).all(|w| world.raycast_static(w[0], w[1]).is_none())
    };
    let mut bends = Vec::new();
    for k in 0..60 {
        let (from, to) = (across(k as f32 / 60.0), across((k + 1) as f32 / 60.0));
        wrap(&mut world, &mut bends, (from, ball), (to, ball));
        assert!(clear(&mut world, &bends, to), "step {k}: through the post, bent at {bends:?}");
    }
    assert_eq!(bends.len(), 1, "{bends:?}");
    assert!(bends[0].distance(Vec3::new(-0.15, 1.0, -0.15)) < 0.15 && bends[0].x < -0.15, "{bends:?}");
    for k in (0..60).rev() {
        let (from, to) = (across((k + 1) as f32 / 60.0), across(k as f32 / 60.0));
        wrap(&mut world, &mut bends, (from, ball), (to, ball));
        assert!(clear(&mut world, &bends, to), "back, step {k}: through the post, bent at {bends:?}");
    }
    assert!(bends.is_empty(), "{bends:?}");
    // Both ends going at once, from over the top of a wall 0.5 m thick
    // to down either side of it: over both its edges.
    let mut world = CollisionWorld::new(block(Vec3::new(10.0, 0.0, -5.0), Vec3::new(10.5, 3.0, 5.0)), 2.0);
    let (was, now) = ((Vec3::new(8.0, 4.0, 0.0), Vec3::new(14.0, 4.0, 0.0)), (Vec3::new(8.0, 1.0, 0.0), Vec3::new(14.0, 1.0, 0.0)));
    let mut over = Vec::new();
    wrap(&mut world, &mut over, was, now);
    let way = [&[now.0][..], &over, &[now.1]].concat();
    assert!(way.windows(2).all(|w| world.raycast_static(w[0], w[1]).is_none()), "through the wall: {over:?}");
    assert!(over.len() == 2 && over.iter().all(|b| b.y > 3.0 && b.y < 3.2), "bent at {over:?}");
    let mut world = CollisionWorld::new(block(Vec3::new(-0.15, 0.0, -0.15), Vec3::new(0.15, 10.0, 0.15)), 2.0);
    // The ball's end swung right across behind it in a moment: round it
    // all the same (round its left side, by its far corner at least).
    let (player, from, to) = (Vec3::new(0.0, 1.0, -4.0), Vec3::new(-3.0, 1.0, 6.0), Vec3::new(3.0, 1.0, 6.0));
    wrap(&mut world, &mut bends, (player, from), (player, to));
    let last = bends.last().copied().unwrap_or(player);
    assert!(bends.len() <= 2 && bends.iter().all(|b| b.x < -0.15) && last.z > 0.15, "swung past, bent at {bends:?}");
    let way = [&[player][..], &bends, &[to]].concat();
    assert!(way.windows(2).all(|w| world.raycast_static(w[0], w[1]).is_none()), "swung past, through the post: {bends:?}");
}

/// Each straight stretch of the way through `points` clear.
fn clear_through(world: &mut CollisionWorld, points: &[Vec3]) -> bool {
    points.windows(2).all(|w| world.raycast_static(w[0], w[1]).is_none())
}

/// The chain's bends (and those of them left where they were), slid
/// along for `frames` frames between `ends` with so much chain out (`out`
/// m), the way round through nothing all the while.
fn slid(
    world: &mut CollisionWorld,
    (bends, still): (&mut Vec<Vec3>, &mut Vec<Still>),
    ends: (Vec3, Vec3),
    out: f32,
    frames: usize,
) {
    for k in 0..frames {
        let way = [&[ends.0][..], bends, &[ends.1]].concat();
        slide(world, bends, ends, out - way_round(&way), DT, still);
        let way = [&[ends.0][..], bends, &[ends.1]].concat();
        assert!(clear_through(world, &way), "frame {k}: through something, bent at {bends:?}");
    }
}

#[test]
fn slack_round_a_post_the_chain_slides_down_it_to_the_ground() {
    // A square pillar 2 m across on the floor; the chain round its front
    // right corner (+x, +z) 2 m up, its ends 2 m up either side of it.
    // Taut, the bend's held where it is; a little slack, it slides some
    // way down the corner, the chain no longer than there is of it; a
    // lot, down to the floor. Just off the corner all the way down.
    let mut tris = floor();
    tris.truncate(2);
    tris.extend(block(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 6.0, 1.0)));
    let mut world = CollisionWorld::new(tris, 2.0);
    let (player, ball) = (Vec3::new(2.0, 2.0, -0.5), Vec3::new(-0.5, 2.0, 2.0));
    let mut bent = Vec::new();
    wrap(&mut world, &mut bent, (Vec3::new(2.0, 2.0, 2.0), ball), (player, ball));
    assert!(bent.len() == 1 && bent[0].distance(Vec3::new(1.0, 2.0, 1.0)) < 0.1, "{bent:?}");
    let reach = way_round(&[player, bent[0], ball]);
    let on_corner = |b: Vec3| (b.x > 1.0 || b.z > 1.0) && Vec2::new(b.x - 1.0, b.z - 1.0).length() < 0.1;
    // (Taut, from lower down on the one side: not slid down to where
    // the way round's shortest.)
    let low = player - Vec3::Y * 1.5;
    let mut taut = bent.clone();
    slid(&mut world, (&mut taut, &mut Vec::new()), (low, ball), way_round(&[low, bent[0], ball]), 60);
    assert!(taut.len() == 1 && taut[0].distance(bent[0]) < 1e-4, "taut, slid to {taut:?}");
    let mut slack = bent.clone();
    slid(&mut world, (&mut slack, &mut Vec::new()), (player, ball), reach + 0.6, 120);
    let way = way_round(&[player, slack[0], ball]);
    assert!(slack.len() == 1 && on_corner(slack[0]), "a little slack, slid to {slack:?}");
    assert!(slack[0].y < 1.6 && slack[0].y > 0.9 && way < reach + 0.5, "a little slack, slid to {slack:?}, {way} m round");
    let mut lots = bent.clone();
    slid(&mut world, (&mut lots, &mut Vec::new()), (player, ball), reach + 8.0, 120);
    assert!(lots.len() == 1 && on_corner(lots[0]) && lots[0].y > 0.0 && lots[0].y < 0.15, "a lot of slack, slid to {lots:?}");
}

#[test]
fn slack_over_a_wall_the_chain_slides_along_its_top_and_round_its_end() {
    // A wall 3 m high, half a metre thick and 4 m long on the floor; the
    // ball's end lying 2.5 m behind it, the chain over its top from the
    // player's end 3 m in front, plenty of it slack. The player's end
    // goes along the wall and on past its end: the chain slides along
    // its top after it (as far as is shortest), then round the corner
    // at the end of it and down the end of the wall to the floor,
    // through nothing all the way; and off it once the way's clear.
    let mut tris = floor();
    tris.truncate(2);
    tris.extend(block(Vec3::new(6.0, 0.0, -2.0), Vec3::new(6.5, 3.0, 2.0)));
    let mut world = CollisionWorld::new(tris, 2.0);
    let ball = Vec3::new(9.0, 0.2, 0.0);
    let mut bends = Vec::new();
    let mut player = Vec3::new(3.0, 1.0, 0.0);
    for k in 0..20 {
        let (from, to) = (Vec3::new(9.0, 6.0 - 0.29 * k as f32, 0.0), Vec3::new(9.0, 6.0 - 0.29 * (k + 1) as f32, 0.0));
        wrap(&mut world, &mut bends, (player, from), (player, to));
    }
    assert!(bends.len() == 2 && bends.iter().all(|b| b.y > 3.0 && b.y < 3.1), "{bends:?}");
    let (mut along, mut down, mut still) = (false, false, Vec::new());
    for k in 0..150 {
        let now = Vec3::new(3.0, 1.0, -7.0 * (k + 1) as f32 / 150.0);
        wrap(&mut world, &mut bends, (player, ball), (now, ball));
        player = now;
        slid(&mut world, (&mut bends, &mut still), (player, ball), 16.0, 1);
        if k == 30 {
            let on_top = |b: &Vec3| b.y > 3.0 && b.y < 3.1 && b.z < -0.5 && b.z > player.z;
            along = bends.len() == 2 && bends.iter().all(on_top);
            assert!(along, "the player at {player}: bent at {bends:?}");
        }
        // (Down it just off its edge, as far off all the way down.)
        let off = |b: &Vec3| Vec2::new(b.x - 6.5, b.z + 2.0).length();
        if let [b] = bends[..]
            && b.y < 2.9
        {
            assert!(off(&b) > GAP * 0.6 && off(&b) < GAP * 1.5, "the player at {player}: bent at {b}, {} m off the edge", off(&b));
            down |= b.y < 1.0;
        }
    }
    assert!(along && down && bends.is_empty(), "never down the end of the wall, or still bent at {bends:?}");
}

/// The faces of an upright prism on `foot` (anticlockwise seen from
/// above) from `y0` to `y1`, facing out.
fn prism(foot: &[Vec2], y0: f32, y1: f32) -> Vec<[Vec3; 3]> {
    let at = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
    let mut tris = Vec::new();
    for k in 0..foot.len() {
        let (a, b) = (foot[k], foot[(k + 1) % foot.len()]);
        tris.push([at(a, y0), at(a, y1), at(b, y1)]);
        tris.push([at(a, y0), at(b, y1), at(b, y0)]);
    }
    for k in 1..foot.len() - 1 {
        tris.push([at(foot[0], y1), at(foot[k + 1], y1), at(foot[k], y1)]);
        tris.push([at(foot[0], y0), at(foot[k], y0), at(foot[k + 1], y0)]);
    }
    tris
}

/// How far round the post at the middle (rad) the way through `points`
/// goes, seen from above.
fn winding(points: &[Vec3]) -> f32 {
    points.windows(2).map(|w| {
        let (a, b) = (w[0].xz(), w[1].xz());
        a.perp_dot(b).atan2(a.dot(b))
    }).sum()
}

#[test]
fn round_and_round_a_post_the_chain_goes_round_it_never_through() {
    // Posts of three and four sides, a flagpole 0.24 m across among
    // them, 16 m high on the floor; the ball lying off to one side, the
    // player's end going round and round the post (from where the way to
    // the ball's clear), at different speeds and so far off, the chain
    // taut or with so much slack (as much more of it out all the while).
    // Round it, wound on round it, slid down it: never through it (the
    // way's clear, and how far round it it's wound never jumps, as it
    // would going through it however clear the way was after).
    let square = |h: f32| vec![Vec2::new(-h, -h), Vec2::new(-h, h), Vec2::new(h, h), Vec2::new(h, -h)];
    let third = std::f32::consts::TAU / 3.0;
    let triangle = |r: f32| (0..3).map(|k| Vec2::from_angle(k as f32 * -third) * r).collect::<Vec<_>>();
    let mut through = Vec::new();
    for (post, foot) in [("flagpole", square(0.12)), ("square", square(0.4)), ("triangle", triangle(0.45))] {
        let mut tris = floor();
        tris.truncate(2);
        tris.extend(prism(&foot, 0.0, 16.0));
        let mut world = CollisionWorld::new(tris, 2.0);
        for (off, speed, slack, ball) in [
            (1.5, 2.0, 0.0, Vec3::new(0.0, 0.2, 6.0)),
            (1.5, 2.0, 2.0, Vec3::new(0.0, 0.2, 6.0)),
            (3.0, 4.0, 2.0, Vec3::new(0.0, 0.2, 6.0)),
            (0.8, 3.0, 2.0, Vec3::new(0.0, 0.2, 6.0)),
            (1.0, 6.0, 1.0, Vec3::new(1.0, 0.2, 3.0)),
            (2.0, 1.0, 5.0, Vec3::new(-0.5, 0.2, 2.0)),
        ] {
            let (mut bends, mut still) = (Vec::new(), Vec::new());
            let round = |a: f32| Vec3::new(off * a.cos(), 1.0, off * a.sin());
            let mut was = round(0.0);
            let mut wound = winding(&[was, ball]);
            for k in 1..400 {
                let now = round(-speed * k as f32 * DT);
                wrap(&mut world, &mut bends, (was, ball), (now, ball));
                slide(&mut world, &mut bends, (now, ball), slack, DT, &mut still);
                let way = [&[now][..], &bends, &[ball]].concat();
                let w = winding(&way);
                if !clear_through(&mut world, &way) || (w - wound).abs() > 1.0 {
                    let how = format!("{post}, {off} m off at {speed} rad/s, {slack} m slack");
                    through.push(format!("{how}: frame {k}, wound {wound} to {w}, {way:?}"));
                    break;
                }
                (was, wound) = (now, w);
            }
        }
    }
    assert!(through.is_empty(), "{through:#?}");
}

#[test]
fn fired_over_a_wall_and_walked_after_the_chain_comes_over_it_not_through() {
    // A wall 3 m high 6 m off; the ball fired high over it on a chain of
    // 20 m, the player walking up to it while the ball's still flying
    // out: bent over its top as the player comes in under it, and
    // through nothing all the way; and the player's not hauled up the
    // wall after it while it's paying out.
    let mut tris = floor();
    tris.truncate(2);
    tris.extend(block(Vec3::new(6.0, 0.0, -50.0), Vec3::new(6.5, 3.0, 50.0)));
    let mut w = yard_of(PlayerSettings { chain_length: 20.0, ..default() }, tris);
    let standing = w.resource::<Player>().pos.y;
    fire(&mut w, 0.7);
    for k in 0..150 {
        play(&mut w, 1, MoveInput { dir: Vec2::Y, ..default() });
        let (chain, p) = (w.resource::<Chain>(), w.resource::<Player>().pos);
        let way = [&[p][..], &chain.bends, &[chain.at]].concat();
        assert!(chain.out > 19.9 || p.y < standing + 0.2, "frame {k}: lifted to {p}, {:.2} m out", chain.out);
        // (Paying out, the player's held as far off as the chain will
        // go, not as far as it reaches: that, the two going apart, and a
        // hair short of the way round, would haul it after the ball.)
        if let Some(rope) = w.resource::<Player>().rope.filter(|_| chain.out < 19.0) {
            let slack = rope.length - rope.anchor.distance(p);
            assert!(slack > 20.0 - chain.out - 0.1, "frame {k}: held {slack:.2} m slack with {:.2} m out", chain.out);
        }
        let mut world = w.resource_mut::<CollisionWorld>();
        assert!(way.windows(2).all(|s| world.raycast_static(s[0], s[1]).is_none()), "frame {k}: through the wall, {way:?}");
    }
    let (ball, bends) = (ball_at(&w), &w.resource::<Chain>().bends);
    assert!(ball.x > 6.5 && !bends.is_empty(), "the ball's at {ball}, the chain bent at {bends:?}");
}

#[test]
fn fired_over_a_wall_the_chain_wraps_over_it_and_winds_the_player_over() {
    // A wall 3 m high 10 m off; the ball fired over it, on a 12 m
    // chain, comes down behind it, the chain bent over its top. Wound
    // in, the player's drawn to the wall, up it and over, and catches
    // the ball.
    let mut tris = floor();
    tris.truncate(2);
    tris.extend(block(Vec3::new(10.0, 0.0, -50.0), Vec3::new(10.5, 3.0, 50.0)));
    let mut w = yard_of(PlayerSettings { chain_length: 12.0, ..default() }, tris);
    fire(&mut w, 0.3);
    play(&mut w, 120, MoveInput::default());
    let (ball, bends) = (ball_at(&w), w.resource::<Chain>().bends.clone());
    assert!(ball.x > 10.5 && ball.y < 1.5, "the ball's at {ball}");
    // (Over each of its top edges: it's half a metre thick.)
    let over = |b: &Vec3| b.y > 3.0 && b.y < 3.15 && b.x > 9.9 && b.x < 10.6;
    assert!(!bends.is_empty() && bends.len() <= 2 && bends.iter().all(over), "bent at {bends:?}");
    click(&mut w, MouseButton::Right, true);
    for _ in 0..360 {
        play(&mut w, 1, MoveInput::default());
        if !w.resource::<Chain>().out() {
            break;
        }
    }
    let p = w.resource::<Player>().pos;
    assert!(!w.resource::<Chain>().out() && p.x > 10.5, "not caught: the player's at {p}, the ball at {}", ball_at(&w));
}

#[test]
fn fired_over_a_wall_and_walked_along_it_slack_the_chain_slides_along_its_top() {
    // A wall 3 m high 10 m off; the ball fired over it comes down behind
    // it, the chain over its top. The player steps nearer, so it's
    // slack, then goes sideways along the wall: the chain slides along
    // its top after them, through nothing.
    let mut tris = floor();
    tris.truncate(2);
    tris.extend(block(Vec3::new(10.0, 0.0, -50.0), Vec3::new(10.5, 3.0, 50.0)));
    let mut w = yard_of(PlayerSettings { chain_length: 12.0, ..default() }, tris);
    fire(&mut w, 0.3);
    play(&mut w, 120, MoveInput::default());
    play(&mut w, 30, MoveInput { dir: Vec2::Y, ..default() });
    let bends = w.resource::<Chain>().bends.clone();
    assert!(!bends.is_empty() && bends.iter().all(|b| b.z.abs() < 0.2), "bent at {bends:?}");
    for k in 0..60 {
        play(&mut w, 1, MoveInput { dir: Vec2::X, ..default() });
        let (chain, p) = (w.resource::<Chain>(), w.resource::<Player>().pos);
        let way = [&[p][..], &chain.bends, &[chain.at]].concat();
        let mut world = w.resource_mut::<CollisionWorld>();
        assert!(clear_through(&mut world, &way), "frame {k}: through the wall, {way:?}");
    }
    let (chain, p) = (w.resource::<Chain>(), w.resource::<Player>().pos);
    let over = |b: &Vec3| b.y > 3.0 && b.y < 3.15 && (b.z - p.z * 0.5).abs() < p.z.abs() * 0.3;
    assert!(p.z.abs() > 2.0 && !chain.bends.is_empty() && chain.bends.iter().all(over), "the player's at {p}, bent at {:?}", chain.bends);
}

#[test]
fn putting_the_cannon_away_brings_the_ball_back() {
    let mut w = yard(PlayerSettings::default());
    let ball = fire(&mut w, 0.1);
    play(&mut w, 30, MoveInput::default());
    assert!(w.get_entity(ball).is_ok() && w.resource::<Player>().rope.is_some());
    w.resource_mut::<PlayerSettings>().weapon = Weapon::Gun;
    play(&mut w, 1, MoveInput::default());
    assert!(w.get_entity(ball).is_err() && !w.resource::<Chain>().out() && w.resource::<Player>().rope.is_none());
    // Back to the cannon: it fires again.
    w.resource_mut::<PlayerSettings>().weapon = Weapon::Chain;
    play(&mut w, 30, MoveInput::default());
    let again = fire(&mut w, 0.1);
    assert_ne!(again, ball);
}

#[test]
fn walking_away_from_the_ball_drags_it_along() {
    // Fired a short way on a short chain, then walked away from: once
    // the chain's taut, the ball comes too.
    let mut w = yard(PlayerSettings { chain_length: 4.0, ..default() });
    fire(&mut w, -0.3);
    play(&mut w, 120, MoveInput::default());
    let before = ball_at(&w);
    w.resource_mut::<Player>().yaw = std::f32::consts::PI * 0.5;
    play(&mut w, 240, MoveInput { dir: Vec2::new(0.0, 1.0), ..default() });
    let (after, p) = (ball_at(&w), w.resource::<Player>().pos);
    assert!(p.x < -2.0 && after.x < before.x - 2.0, "the ball went from {before} to {after}; the player's at {p}");
    assert!(p.distance(after) < 4.0 + 0.8, "{} m apart", p.distance(after));
}

#[test]
fn the_ball_never_hurts_whoever_fired_it() {
    // A ball about to hit the player going fast: one on their own
    // chain doesn't hurt them; any other does.
    for own in [true, false] {
        let mut w = yard(PlayerSettings::default());
        let at = w.resource::<Player>().pos + Vec3::X * (RADIUS + 0.15 + 0.08);
        let ball = w
            .run_system_once(move |mut commands: Commands, assets: Res<PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
                let shape = physics::Shape::Ball(0.15);
                crate::props::launch(&mut commands, &assets, &mut meshes, &mut props, shape, Stuff::Steel, (at, Quat::IDENTITY), Vec3::NEG_X * 15.0)
            })
            .unwrap();
        if own {
            w.resource_mut::<Chain>().ball = Some(ball);
        }
        // (Where it is, as the simulation has it, without a step.)
        w.resource_mut::<GameState>().frozen = true;
        w.run_system_once(crate::props::simulate).unwrap();
        w.resource_mut::<GameState>().frozen = false;
        w.run_system_once(crate::gravity::crush).unwrap();
        let health = w.resource::<Combat>().health;
        assert_eq!(health < 100.0, !own, "own {own}: health {health}");
    }
}

#[test]
fn no_room_to_fire_against_a_wall() {
    // Right up against the wall, facing it: nothing's fired.
    let mut w = yard(PlayerSettings::default());
    w.resource_mut::<Player>().pos.x = 60.0 - RADIUS - 0.05;
    click(&mut w, MouseButton::Left, true);
    play(&mut w, 1, MoveInput::default());
    assert!(!w.resource::<Chain>().out());
    assert!(w.resource::<Arsenal>().note.is_some());
}

use crate::procedural::warp::{Warps, facing};

/// An end of a warp at `at`, its front facing `front`, `half` its size
/// each way, called `id`.
fn end(at: Vec3, front: Vec3, half: Vec2, id: u64) -> Gate {
    Gate { id, ..Gate::new(at, facing(front, Vec3::Y, Vec3::NEG_Z), half) }
}

/// A doorway 2 m wide 8 m ahead of the player, facing them (its bottom
/// a little under the floor), whose other end stands 30 m off to the
/// side facing +z: what goes in going +x comes out going +z.
fn doorway() -> Warps {
    let half = Vec2::new(1.0, 1.2);
    Warps::with_pairs(&[(end(Vec3::new(8.0, 1.0, 0.0), Vec3::NEG_X, half, 11), end(Vec3::new(-20.0, 1.0, 30.0), Vec3::Z, half, 12))])
}

/// [`yard`] with the [`doorway`], the ball small.
fn yard_with_a_doorway(settings: PlayerSettings) -> World {
    let mut w = yard(PlayerSettings { chain_ball: 0.16, ..settings });
    w.resource_mut::<CollisionWorld>().warps = doorway();
    w
}

/// The chain's bends sorted by how many warps along each is.
fn pieces_of(chain: &Chain, n: usize) -> Vec<Vec<Vec3>> {
    let mut pieces = vec![Vec::new(); n + 1];
    for (k, b) in chain.bends.iter().enumerate() {
        let s = if chain.via.is_empty() { 0 } else { chain.sheets[k] };
        pieces[s].push(*b);
    }
    pieces
}

/// How long the chain is from the player's end round its bends to the
/// ball, as the player's end sees it, through the warps it goes through.
fn way_seen(w: &World) -> f32 {
    let (chain, p, world) = (w.resource::<Chain>(), w.resource::<Player>().pos, w.resource::<CollisionWorld>());
    let Some(u) = chain.via.unfold(&world.warps) else { return f32::INFINITY };
    let pieces = pieces_of(chain, u.len());
    let x = crossings(&u, &pieces, p, chain.at);
    way_round(&[&[p][..], &seen(&u, &pieces, &x), &[u.image(u.len(), chain.at)]].concat())
}

#[test]
fn fired_through_a_warp_the_chain_goes_through_it_and_is_never_longer_than_whats_out() {
    // Fired into the doorway: through it straight away, the chain with it;
    // out of the other end, brought up short there, the way round through
    // the doorway never longer than what's out (as the chain is pulled
    // out a little, here as anywhere), never more out than its length.
    let mut w = yard_with_a_doorway(PlayerSettings { chain_length: 14.0, ..default() });
    fire(&mut w, 0.0);
    let mut threaded = None;
    for frame in 0..150 {
        play(&mut w, 1, MoveInput::default());
        let chain = w.resource::<Chain>();
        assert!(chain.out(), "frame {frame}: the ball came back");
        if !chain.via.is_empty() && threaded.is_none() {
            threaded = Some(frame);
        }
        let long = way_seen(&w);
        assert!(long < chain.out + 1.0 && chain.out <= 14.0 + 1e-3, "frame {frame}: {long} m round, {} m out", chain.out);
    }
    let chain = w.resource::<Chain>();
    assert!(threaded.is_some_and(|f| f < 20) && chain.via.ids() == [11], "through {:?} from frame {threaded:?}", chain.via);
    assert!(chain.at.z > 30.5 && (chain.at.x + 20.0).abs() < 2.0, "the ball's at {}", chain.at);
    assert!(way_seen(&w) > 12.0, "only {} m round", way_seen(&w));
}

/// A frame of winding in: whether the ball's still out, how many warps
/// the chain goes through, where the player and the ball are.
type Wound = (bool, usize, Vec3, Vec3);

/// Fired through the doorway and left to lie, then wound in (as the
/// settings say): each frame, whether it's still out, how many warps it
/// goes through, where the player and the ball are; and across the frame
/// the player went through a warp (if it did), its speed and the rope's
/// pull just before (turned as the warp turns them) and just after.
fn wound_through(retract: Retract) -> (Vec<Wound>, Option<[Vec3; 4]>) {
    let mut w = yard_with_a_doorway(PlayerSettings { chain_length: 14.0, chain_retract: retract, ..default() });
    fire(&mut w, 0.0);
    play(&mut w, 180, MoveInput::default());
    assert!(w.resource::<Chain>().via.len() == 1, "not through the doorway: {}", w.resource::<Chain>().shown());
    click(&mut w, MouseButton::Right, true);
    let (mut frames, mut across, mut was) = (Vec::new(), None, (Vec3::ZERO, Vec3::ZERO));
    for _ in 0..360 {
        play(&mut w, 1, MoveInput::default());
        let (chain, p) = (w.resource::<Chain>(), w.resource::<Player>());
        let pull = p.rope.map_or(Vec3::ZERO, |r| r.pull);
        if let Some(m) = p.warped {
            across = Some([m.dir(was.0), p.vel, m.dir(was.1), pull]);
        }
        was = (p.vel, pull);
        frames.push((chain.out(), chain.via.len(), p.pos, chain.at));
        if !chain.out() {
            break;
        }
    }
    (frames, across)
}

#[test]
fn wound_in_through_a_warp_the_player_is_drawn_through_to_the_ball() {
    // Wound in, you to the ball: drawn to the doorway, through it (the
    // chain no longer through it), out of the other end and on to the
    // ball, and it's caught; going as fast, and pulled as hard, either
    // side of the frame it went through.
    let (frames, across) = wound_through(Retract::ToBall);
    let last = frames.last().unwrap();
    assert!(!last.0 && last.2.z > 29.0, "not caught: the player's at {}, the ball at {}", last.2, last.3);
    let unthreaded = frames.iter().position(|f| f.1 == 0).expect("still through the doorway when caught");
    assert!(frames[unthreaded].0 && frames[..unthreaded].iter().all(|f| f.1 == 1));
    let [vel_was, vel, pull_was, pull] = across.expect("never went through");        assert!(vel.distance(vel_was) < 0.15 * vel_was.length().max(1.0) && vel_was.length() > 3.0, "going {vel_was}, then {vel}");
    assert!(pull.distance(pull_was) < 0.5 + 0.25 * pull_was.length(), "pulled {pull_was}, then {pull}");
}

#[test]
fn wound_in_through_a_warp_the_ball_is_hauled_back_through_to_the_player() {
    // Wound in, the ball to you: hauled back to the other end, through
    // it, out of the doorway (the chain no longer through it) and on to
    // the player, who stays where they are, and it's caught.
    let (frames, _) = wound_through(Retract::ToYou);
    let last = frames.last().unwrap();
    assert!(!last.0, "not caught: the player's at {}, the ball at {}", last.2, last.3);
    assert!(last.2.x.abs() < 0.5 && last.2.z.abs() < 0.5, "the player went to {}", last.2);
    let unthreaded = frames.iter().position(|f| f.1 == 0).expect("still through the doorway when caught");
    assert!(frames[unthreaded].0 && frames[unthreaded].3.x < 8.0, "the ball's at {}", frames[unthreaded].3);
}

#[test]
fn walking_through_a_warp_the_chain_doesnt_go_through_threads_it_and_back_again_unthreads_it() {
    // The ball lying a few metres off ahead; the player turns round and
    // walks through a doorway behind them: the chain goes back through
    // that, as long round as it was; walking back, plain again.
    let mut w = yard(PlayerSettings { chain_length: 10.0, chain_ball: 0.16, ..default() });
    let half = Vec2::new(1.0, 1.2);
    w.resource_mut::<CollisionWorld>().warps =
        Warps::with_pairs(&[(end(Vec3::new(-3.0, 1.0, 0.0), Vec3::X, half, 21), end(Vec3::new(0.0, 1.0, -8.0), Vec3::NEG_Z, half, 22))]);
    fire(&mut w, -0.2);
    play(&mut w, 120, MoveInput::default());
    assert!(w.resource::<Chain>().via.is_empty() && w.resource::<Chain>().at.x > 2.0);
    // (Facing -x, as yaw goes in the frame.)
    w.resource_mut::<Player>().yaw = FRAC_PI_2;
    let mut through = false;
    for _ in 0..120 {
        play(&mut w, 1, MoveInput { dir: Vec2::Y, ..default() });
        through |= w.resource::<Chain>().via.ids() == [22];
        if through {
            break;
        }
    }
    let p = w.resource::<Player>().pos;
    assert!(through && p.z < -8.0, "the player's at {p}, the chain through {:?}", w.resource::<Chain>().via);
    assert!(way_seen(&w) < w.resource::<Chain>().out + 1.0, "{} m round, {} m out", way_seen(&w), w.resource::<Chain>().out);
    // Back through it: plain again.
    {
        let mut p = w.resource_mut::<Player>();
        let (eye, rope) = (p.eye(), p.rope);
        p.place(eye, Vec3::Z);
        p.rope = rope;
    }
    for _ in 0..120 {
        play(&mut w, 1, MoveInput { dir: Vec2::Y, ..default() });
        if w.resource::<Chain>().via.is_empty() {
            break;
        }
    }
    let (chain, p) = (w.resource::<Chain>(), w.resource::<Player>().pos);
    assert!(chain.out() && chain.via.is_empty() && p.x > -3.0 && p.x < 0.0, "the player's at {p}, the chain through {:?}", chain.via);
}

#[test]
fn closing_or_taking_away_a_warp_the_chain_goes_through_brings_the_ball_back() {
    for close in [true, false] {
        let mut w = yard_with_a_doorway(PlayerSettings { chain_length: 14.0, ..default() });
        fire(&mut w, 0.0);
        play(&mut w, 60, MoveInput::default());
        assert!(w.resource::<Chain>().via.len() == 1);
        w.resource_mut::<CollisionWorld>().warps = if close {
            let g = doorway().gates().to_vec();
            Warps::with_pairs(&[(Gate { open: false, ..g[0] }, g[1])])
        } else {
            Warps::default()
        };
        play(&mut w, 1, MoveInput::default());
        assert!(!w.resource::<Chain>().out() && w.resource::<Player>().rope.is_none(), "closed {close}: still out");
    }
}

/// A chain through the [`doorway`] in a world of `tris`, from the player
/// at `p` to the ball at `ball` (beyond the doorway's other end).
fn chain_through(tris: Vec<[Vec3; 3]>, p: Vec3, ball: Vec3) -> (CollisionWorld, Chain) {
    let mut world = CollisionWorld::new(tris, 2.0);
    world.warps = doorway();
    let mut chain = Chain { out: 40.0, ends: (p, ball), ..default() };
    chain.via.far(11, 12, true);
    let u = chain.via.unfold(&world.warps).unwrap();
    let x = crossings(&u, &[Vec::new(), Vec::new()], p, ball);
    chain.rims = vec![(x[0].0, u.map(1).point(x[0].0))];
    (world, chain)
}

/// Each piece of the chain, where it really is, clear of the world.
fn clear_pieces(world: &mut CollisionWorld, chain: &Chain) -> bool {
    let u = chain.via.unfold(&world.warps).unwrap();
    let pieces = pieces_of(chain, u.len());
    let x = crossings(&u, &pieces, chain.ends.0, chain.ends.1);
    let ends = pieces_ends(&u, &pieces, &x, chain.ends.0, chain.ends.1);
    pieces.iter().zip(ends).all(|(piece, (a, b))| clear_through(world, &[&[a][..], piece, &[b]].concat()))
}

#[test]
fn swung_round_a_post_beyond_a_warp_the_chain_wraps_it_there_and_unwraps() {
    // A post 0.4 m across 6 m out of the doorway's other end; the ball
    // beyond it, swung across behind it from one side to the other: the
    // chain comes round it there (a bend beyond the doorway), through
    // nothing all the way; swung back, off it again.
    let mut tris = floor();
    tris.truncate(2);
    tris.extend(block(Vec3::new(-20.2, 0.0, 35.8), Vec3::new(-19.8, 6.0, 36.2)));
    let p = Vec3::new(0.0, 1.0, 0.0);
    let round = |t: f32| Vec3::new(-21.5 + 3.0 * t, 1.0, 42.0);
    let (mut world, mut chain) = chain_through(tris, p, round(0.0));
    for k in 1..=60 {
        let u = chain.via.unfold(&world.warps).unwrap();
        threaded(&mut world, &mut chain, &u, p, round(k as f32 / 60.0), DT);
        assert!(clear_pieces(&mut world, &chain), "step {k}: through the post, bent at {:?}", chain.bends);
    }
    let round_it = |b: &Vec3| b.xz().distance(Vec2::new(-20.0, 36.0)) < 0.4;
    assert!(!chain.bends.is_empty() && chain.sheets.iter().all(|s| *s == 1) && chain.bends.iter().all(round_it), "bent at {:?} ({:?})", chain.bends, chain.sheets);
    for k in (0..60).rev() {
        let u = chain.via.unfold(&world.warps).unwrap();
        threaded(&mut world, &mut chain, &u, p, round(k as f32 / 60.0), DT);
        assert!(clear_pieces(&mut world, &chain), "back, step {k}: through the post, bent at {:?}", chain.bends);
    }
    assert!(chain.bends.is_empty(), "still bent at {:?}", chain.bends);
}

#[test]
fn swung_off_to_the_side_beyond_a_warp_the_chain_catches_on_its_rim() {
    // The ball well off to the side beyond the doorway's other end: the
    // straight way to it as the player sees it passes beside the doorway;
    // the chain's caught on its edge, on the way round it as it's seen.
    let p = Vec3::new(0.0, 1.0, 0.0);
    let mut tris = floor();
    tris.truncate(2);
    let (mut world, mut chain) = chain_through(tris, p, Vec3::new(-20.0, 1.0, 34.0));
    let mut way = Vec::new();
    for k in 1..=30 {
        let ball = Vec3::new(-20.0 - 8.0 * k as f32 / 30.0, 1.0, 34.0);
        let u = chain.via.unfold(&world.warps).unwrap();
        way = threaded(&mut world, &mut chain, &u, p, ball, DT);
    }
    let door = doorway().gates()[0];
    assert!(way.len() == 1 && chain.bends.is_empty(), "{way:?}");
    let l = door.local(way[0]);
    assert!(l.z.abs() < 1e-3 && ((l.x.abs() - 1.0).abs() < 1e-3 || (l.y.abs() - 1.2).abs() < 1e-3), "caught at {l} of the doorway");
}

#[test]
fn the_chain_hangs_where_its_slack_and_rests_on_the_ground() {
    let mut world = CollisionWorld::new(floor(), 4.0);
    let (from, to) = (Vec3::new(0.0, 1.5, 0.0), Vec3::new(10.0, 1.5, 0.0));
    // Taut: straight.
    let straight = hang(&mut world, from, to, 0.0, 0.02);
    assert!(straight.iter().all(|p| (p.y - 1.5).abs() < 1e-4));
    // A little slack: hanging lower in the middle, about as long.
    let slack = hang(&mut world, from, to, 0.3, 0.02);
    let long: f32 = slack.windows(2).map(|p| p[0].distance(p[1])).sum();
    assert!(slack[SAMPLES / 2].y < 1.0 && (long - 10.3).abs() < 0.1, "{} m down, {long} m long", slack[SAMPLES / 2].y);
    // A lot: down on the floor, not through it, all along.
    let lots = hang(&mut world, from, to, 8.0, 0.02);
    assert!(lots.iter().all(|p| p.y > 0.0) && lots[SAMPLES / 2].y < 0.05, "{}", lots[SAMPLES / 2]);
    // From high up to low down by the floor (as to a ball lying on it):
    // near the low end, where it's straight just over the floor, it
    // doesn't hang through it either.
    let low = hang(&mut world, Vec3::new(0.0, 3.0, 0.0), Vec3::new(10.0, 0.15, 0.0), 2.0, 0.02);
    assert!(low.iter().all(|p| p.y > 0.015), "{low:?}");
    // Over a low wall between the ends: lying on its top, down off its
    // far edge to the floor, and through nothing at any point.
    let mut tris = floor();
    tris.truncate(2);
    tris.extend(block(Vec3::new(4.75, 0.0, -50.0), Vec3::new(5.25, 1.0, 50.0)));
    let mut world = CollisionWorld::new(tris, 2.0);
    let over = hang(&mut world, from, to, 3.0, 0.02);
    let through: Vec<usize> = (1..over.len()).filter(|&k| world.raycast_static(over[k - 1], over[k]).is_some()).collect();
    assert!(through.is_empty(), "through something after points {through:?}: {over:?}");
    let on_top = over.iter().filter(|p| p.x > 4.75 && p.x < 5.25).all(|p| p.y > 1.0 && p.y < 1.1);
    assert!(on_top && over[SAMPLES / 4].y < 0.05 && over[3 * SAMPLES / 4].y < 0.05, "{over:?}");
}
