//! Scripted screenshots for checking the renderer and controller.
//!
//! Only active when `MAZE_SCREENSHOT=<file.png>` is set: the app skips the
//! menu, applies `MAZE_PRESET`, saves a screenshot after a moment and exits
//! once every picture's saved. Time advances a fixed 1/60 s per frame, so
//! runs are deterministic.
//!
//! No window opens: the main view (the HUD and menus on it) is drawn into a
//! 1920×1080 image, frames 1/60 s apart, and the pictures are saved from
//! that. `window=1` shows a window that size instead, not taking focus as it
//! opens where the desktop allows (Wayland doesn't). Either way nothing from
//! the desk gets in: the real keyboard, mouse, buttons and wheel are dropped
//! before anything reads them (only `hold`, `press`, `turn`, `wheel`, `face`
//! and `track` move things), the cursor is never taken, and the run is
//! silent unless `sound=1`.
//!
//! `MAZE_PRESET` is a space-separated list of `key=value`, e.g.
//! `dim=3 shape=3 size=4x3x4 orient=2 view=outside mode=fly walk=1.5 yaw=90`.
//!
//! Where a point is asked for (`eye`, `look`, `face`, `track`, `cam.`), it's
//! `x,y,z` or a name: `player`, `start`, `goal`, `vehicle` (the one being
//! driven), `a1`, `a2`... (what `ahead` put down, by its place in the list)
//! or a name given it there with the extra `as=NAME`, `nearest:KIND` (the
//! nearest living creature of that kind to the player), `corpse` (the
//! ragdoll laid last), `held` (what the gravity gun or the hands hold); or
//! `THING+dx,dy,dz` (a thing's place moved along the world's axes) or
//! `THING^right,up,back` (moved in the thing's own frame). A name that finds
//! nothing is said so in the log once, and what used it stays as it was.
//!
//! * maze: dim (2|3), shape (index into the shape list), size (WxD or
//!   WxLxD), seed, orient, alg, braid, wall, cell, ceiling (0|1)
//! * combat: walkers, flies, centipedes, ghosts, brutes, bombers, spitters,
//!   hoppers, statues, stalkers, turtles, sheep, pigeons (how many; creatures=0: none
//!   of any; any of these turns enemies on), enemies / neutrals (0|1: a new
//!   world has the fighting kinds, the wildlife; enemies are off by
//!   default), drive (0|1: walkers get into vehicles and drive them; on by
//!   default; the census marks one in a vehicle `@` (riding along `&`), one
//!   that's hurt with the share of its health left, one on its way to one
//!   `>`; one seeing what it's after through a warp `%`, one whose way goes
//!   through one `=`), creaturefall (0|1: hard landings hurt creatures as
//!   they do the player; off by default), friendlyfire (0|1: shots, blasts and blades
//!   hurt their own side too; off by default), oob (warp|kill|nothing: what
//!   falling off the bottom of the world does; warp by default), fell
//!   (R@FRAME: a blast R m wide where the player is that only the trees
//!   feel, felling those it reaches), blasts (R@FRAME+FRAME...: a blast R m
//!   wide where the crosshair points, on each of those frames, that breaks
//!   the world and does nothing else), destruction (0|1: whether blasts
//!   break the world at all; on by default), breakground, breakbuilt,
//!   collapse (0|1), crater (times as big a hole as they come), hole
//!   (ball|block|round: what the Cut tool cuts, opening=WxHxD big,
//!   through=0|1 right through), grow (FRAME: the trees felled grow
//!   again then), game
//!   (goal|skirmish|flags, or ctf: what the world's played as, see
//!   `modes`; or a minigame, chopsticks|golf|crates|marbles|demolition, see
//!   `minigames`:
//!   boxwidth, boxheight (m), throwers (how many walkers), distance (m),
//!   platform (m), cratesize (m), density (crates a second over 10 x 10 m),
//!   limit (s; 0: none, survival), intro (0: rocket golf without its
//!   opening), fragments (1: the crates break as crates do), survival
//!   (standard|hard|grudge|impossible: Chopsticks set up as that one);
//!   marbles: arena (m, the hall each way), hall (m, how high), ramp (m,
//!   the slope along the walls' feet), tubes (along each wall), ballwidth
//!   (m), ballspeed (m/s), ballrate (a second), aimed (0 to 1: the share
//!   shot at the player), vanish (0: the balls stay), persist (s),
//!   mostballs (at once), slope (0: no slope), bounce (0 to 1), alley (1:
//!   the alley, arena its length; sided=0 for none along its sides),
//!   turrets (how many; 0: none), turretsize (m), turretspeed (m/s),
//!   turretrate (a second); demolition: design (tower|chimney|carpark|keep:
//!   what's to be brought down);
//!   between two teams: units (how many each has, or B,R for blue
//!   and red), initial (the share there from the start), over (s: the rest
//!   arrive over so long), mix (kind:weight,... what they are, e.g.
//!   walker:3,brute:1; the rest none), unitsarmed (their share with
//!   weapons), unitweapons (those they may carry: a list, or none), points
//!   (flags captured that win), hold (s holding the hill that win), reverse
//!   (0|1: the bases swapped), respawn (0|1: units killed come back) and
//!   respawnafter (s)), vehiclesafter (s: a base's wrecked vehicle parked
//!   again so long after; 0 never), alert (m: how near those of its side
//!   are told of someone noticed; 0, no one), toughness
//!   (how many times as much they take), health (the player's full health),
//!   armed (their share with weapons), weapon (empty|gun|javelin|energy|shotgun|mg|rail|
//!   rockets|grenades|gravity|charges: the start of a name, carried from then on;
//!   gun=0|1 also works), weapons (all, or a list: the ones carried, in
//!   that order, as if picked up so),
//!   gravity (unlimited, or REACH,STRENGTH, either maybe inf), steer
//!   (camera: vehicles steer where it looks), grip and fade (vehicles'
//!   handling), time (of day, hours), day (minutes a day takes: the time
//!   goes round), ammo
//!   (0: unlimited; N: that many of everything), pickups (how many boxes lie
//!   about), gears (manual: Z and X change gear), indicators (1: they
//!   flash by themselves while turning slowly; off by default), viewsway
//!   (1: in first person the view sways with the head in a seat; off by
//!   default), holdlook (1: flying where down turns, the view keeps
//!   looking the same way, only rolling; 2: on foot too; off by
//!   default), turnease (s: where down turns, the view eases round after
//!   it in about that long; 0.05 by default), warpease (s: out of a warp
//!   turned, the view eases upright in about that long; 0: at a steady
//!   rate), stepheight (m: a cylinder steps up onto this), maxslope
//!   (degrees: the steepest slope walked up), shoulder (behind|right|left:
//!   where the third-person camera's kept; aiming is hold=Middle@FROM-TO),
//!   the ball and chain
//!   cannon (weapon=chain): ballsize (m across), chainlength (m), retract
//!   (m/s: how fast right click winds it in), retractway (one: only the
//!   player's drawn in, to the ball; ball: only the ball, to the player;
//!   both: the two together), seats
//!   (nearest: E gets into the nearest free seat; aimed, the default: the
//!   driver's, or the one the crosshair's on), ahead
//!   (kind:metres[@right][:extra...],... spawned in front of the player, and
//!   that far to the right (left if negative), walking ones on the ground
//!   there as it'd be walked to from the player's feet (up rises, down
//!   drops, under a roof on the floor, not the roof; with none found, at
//!   the feet, a creature at the eye), e.g. walker:5,fly:3,cube:4,
//!   centipede:6:12:ally,walker:9@-2:gun,ghost:10,sedan:7:as=car,
//!   ball:4@2:wood; any creature by the start of its name, any of the spawn
//!   menu's shapes (box, ball, capsule, cylinder, cone, ramp, plank, wheel,
//!   as big as psize, radius and long say, standing on the floor, made of
//!   the stuff an extra names, else stuff's; with the extra `fixed`, a
//!   shape or a cube's fixed where it's put, as the gravity gun freezes
//!   one, so it can't be knocked over: pale blue, as frozen ones are, e.g.
//!   box:9:stone:fixed:as=wall); any piece of the world (block, wall, floor,
//!   slope, stairs, pillar, arch, fence, as big as span, thick and lift
//!   say, of what an extra names, else mat's; across the view, or along it
//!   with the extra `side`, e.g. wall:9@-4:brick:side); any blueprint
//!   (hut, bunker, watchtower, stair_tower, footbridge, gatehouse, fort, its
//!   front this way, of what an extra names, e.g. fort:30:stone); and anything built
//!   of props (tower, brick_wall, pyramid, dominoes..., as swide, shigh,
//!   sblock and smany have it; its name is its first piece's); extras:
//!   as=NAME (a name for it),
//!   ally, none, in=NAME or in=NAME/SEAT (a creature sat from the start in
//!   the vehicle named so earlier in the list, in that seat if it's free,
//!   0 the driver's, else the first free: one riding along gets out again
//!   unless someone's driving, e.g.
//!   ahead=sedan:2.4:left:as=car,walker:4:mg:ally:in=car/1 press=E@60),
//!   arachnid, halfway and legs=N (a stalker built as a spider, or halfway to one, its legs N times
//!   as long; body=arachnid and legspan=N set the spawn menu's and the
//!   world's stalkers so),
//!   a weapon (by the start of its name), or a centipede's length (in a
//!   world of planetoids, creatures and vehicles go so far on over the
//!   ground as it curves, upright there; the rest are put as on level
//!   ground: use `drop=`); vehicles
//!   (motorcycle, sedan, jeep, helicopter, arthropod, skateboard, tank, by
//!   any start of the name) stand
//!   side on facing right (the side away from the driver's seat towards the
//!   player), facing left with the extra `left` (the driver's door towards
//!   them) or away with `ahead` (they're got into by their sides only: E
//!   behind one does nothing), worn down to a share of
//!   their health with a number, as by shots all over them
//!   (sedan:7:ahead:0.3), blown up going straight to pieces with the extra
//!   `apart` or leaving a wreck with `wreck` (else whichever chance has
//!   it), the arthropod as it was first drawn with the
//!   extra `drawn` (else as it usually is), upside down (dropped from a
//!   little way up) with `over`; cubes at the same
//!   distance stack), cube (their size), guide (0|1: the javelin's aim
//!   guide), ride (the ride acceleration); spawn (any spawn menu item's name:
//!   what right click spawns: a weapon by its short name, box:NAME for
//!   ammunition or health), pick (NAME@FRAME,...: what it spawns from that
//!   frame on, named as for spawn, e.g. pick=tower@100,jeep@130 with
//!   face=... and press=Right@102,Right@132 to put each somewhere else; K
//!   pressed first freezes the world, to see where and which way up each
//!   was put), side (enemy|ally|none), carry (a weapon),
//!   segments and many (how many at a time), for the spawn menu; the
//!   physics tools: stuff (crate|wood|stone|steel|rubber|ice|foam), psize
//!   (x,y,z of a box or ramp), radius and long (m), page (physics: that page
//!   of the spawn menu); the structures (spawn=tower, plank_tower,
//!   brick_tower, brick_wall, pyramid, triangle, dominoes, heap, pendulums,
//!   plank_bridge: a name's spaces as underscores, or left out): swide and
//!   shigh (blocks or bricks across and up), sblock (m, how big each is),
//!   smany (dominoes, a heap's crates), deck (m, a bridge's width); the
//!   pieces of the world (spawn=block, wall, door_wall, window_wall,
//!   battlement, floor, roof, slope, stairs, pillar,
//!   arch, fence; erase takes one down, move, paint and mend do that to one,
//!   hut, fort... put up a blueprint; weapon=spawn shows it before it's
//!   put up): magnet (0|1: drawn to those that are up, as it is unless it's
//!   turned off), turned (degrees round from square to the view), mat (stone|brick|concrete|planks|
//!   plaster|tiles|parquet|glass), span (x,y,z: across, up, away), thick
//!   and lift (m), snap (0|1: on the grid; the room tools' too), drag
//!   (0|1: dragged to size, as it is unless it's turned off: a piece or
//!   a room goes from where Right goes down to where on the ground it's
//!   let go, a doorway or a window to where on its wall, e.g.
//!   hold=Right@100-130 face=X,Y,Z@115; press=Right@N is a click, as the
//!   sliders have it); the terrain tools (spawn=raise, lower,
//!   flatten, smooth with hold=Right@FROM-TO; cut with press=Right@N):
//!   brush (m, its reach) and strength (m/s); the room tools (spawn=room,
//!   room_wall, room_stairs, doorway, window, knock_out with press=Right@N, aimed by
//!   eye and look: a new room's as big as span says, a room on open
//!   ground of mat's walls); turn (FRAME:YAW:PITCH,... turns the view by so many
//!   degrees at that frame, to aim the joint tool at one thing then another); press and hold also take Fire and Right
//!   (the left and right mouse buttons; Middle is the middle one), wheel
//!   (STEPS@FRAME,... scrolls the mouse wheel, down for positive), mouse
//!   (DX,DY@FROM-TO;...: the mouse moved so many pixels each frame over
//!   those frames, as a real one would move it: the view turned, or what
//!   the gravity gun holds with hold=T@FROM-TO)
//! * physics: rapier (NAME:VALUE,... the Physics page's settings by their
//!   names in [`PhysicsSettings`]: sleep, sleep_speed, sleep_time,
//!   iterations, passes, settle, coulomb, stiffness, world_stiffness,
//!   damping, push_out, reach, reuse, swept, ccd_steps, linear_damping,
//!   angular_damping, gravity, readout; 1 or 0 for those on or off, e.g.
//!   rapier=sleep:0,iterations:8); drop (KIND*N@X,Y,Z~R;...: N props let
//!   go of at the second frame, scattered within R m of the point, each
//!   upright as the world's down is there; KIND a spawn menu shape, as big
//!   and of what the menu says, or cube, a crate as big as cube says; N
//!   and R may be left out, for one at the point, e.g.
//!   drop=cube*300@0,40,0~10;ball@12,0,0; the first eight named d1, d2...)
//! * warps: warp (END>END;END>END...: pairs of warps' ends put up at the
//!   second frame, when `ahead`'s things are; the first END of each is its
//!   first end, the way in of a one-way pair. An END is SPOT, the end's
//!   middle (any point, as above), or SPOT/FACING, FACING which way its
//!   front faces: north, south, east, west, up or down (-z, +z, +x, -x, +y,
//!   -y), YAW,PITCH in degrees as the view turns (0,0 faces north, 90,0
//!   west, 0,90 up), or a SPOT it faces; with none, it stands upright facing
//!   the start. Its length is along the way up there, or north if it faces
//!   up or down. They're named w1a, w1b, w2a... (the first pair's first
//!   end, its second, the next pair's first...), and `w1a^r,u,b` is in an
//!   end's own axes: right across it, up along it, back out of its front;
//!   e.g. warp=0,1.1,-5/south>6,1.1,-9/west;0,0.01,-3/up>a1+-0.5,1.2,0/east
//!   cam.side=w1a^0,0.5,5>w1a), navcut (FRAME: at that frame, the nav's
//!   edges what's solid stands across then are taken as too narrow for
//!   anyone, so a wall `ahead` put up is gone round by the creatures'
//!   routes, or through a warp's ends; nav=1 draws the ways through warps
//!   yellow), warpsize (W,L: how wide and long, m;
//!   1.4,2.2 by default), warpway (one|two), warpframe (0|1: framed),
//!   warpfalls (0|1: framed ones fall), warpstill (N,...: those pairs, by
//!   their numbers, stay put all the same), warpground (1: each end stood
//!   on the ground straight under its middle as the warp tool stands one,
//!   its foot just over the ground there, or if it faces up or down laid on
//!   the ground, turned to its slope); those four are the spawn menu's
//!   warp tool's options too (spawn=warp, press=Right@N for each end,
//!   turn= between; a click on a warp picks its pair), with warpflat (0|1:
//!   an end aimed at a floor or a ceiling laid flat on it, not stood on it);
//!   the pictures on them (see `crate::warp_view`): warpviews (how many live
//!   pictures there may be at once, however deep, those that come to the
//!   most of the screen first; 6 by default, 0: none, each end its flat
//!   look), warpdetail (0.25 to 1: how big
//!   each picture is for the main view's size; 0.5 by default), warpdepth
//!   (how many warps deep a picture goes: 1, the ends seen in a picture show
//!   their flat look; 2 by default, 8 at most), warpendless (0|1: where
//!   the live pictures run out, too many or too deep, ends show pictures
//!   kept from the frame before rather than their flat look; on by
//!   default); warpboth
//!   (0|1: things part-way through an end drawn at both ends, cut at their
//!   planes, see `crate::warp_copies`; on by default, 0: whole where their
//!   middles are, as before). The
//!   onlookers (`cam.`) see the ends flat, not the main camera's pictures
//! * controls: touch (1: the touchscreen's buttons up), fingers
//!   (`X,Y>X2,Y2@FIRST-LAST/...`: fingers on the screen, each down at its
//!   first place at its first frame, going steadily to its second, lifted
//!   at its last; px of the 1920×1080 picture), device (pad|touch: what
//!   the help takes to be in hand), rebind (an action, as it's saved: the
//!   Controls page waiting for what's to go on it), search (typed in the
//!   page's search box, `_` for a space), only (changed|clashing), bind
//!   (`ACTION:WHAT,...` as they're saved: bindings to begin with), stick
//!   (`LX,LY,RX,RY@FIRST-LAST/...`: a controller's sticks pushed that far,
//!   -1 to 1, over those frames), padhold (`BUTTON@FIRST-LAST/...`: its
//!   buttons held, by Bevy's names: South, East, Start, DPadUp...)
//! * looks: models (0 = sprites instead of 3D models), spawnmenu (1 = open,
//!   aside = open beside the world, as after a click on it: the mouse aims),
//!   tab (a page of the menu by the start of its name: world, player,
//!   mobility, weapons, creatures, vehicles, physics, camera, sky, effects,
//!   controls, destruction; settings is player; all: a page every 20 frames from frame
//!   80, in that order), page (a page of the spawn menu by the start of its
//!   name: creatures, wildlife, vehicles, weapons, supplies, props (or
//!   physics), joints, tools; all: one every 20 frames from frame 80;
//!   otherwise that of what spawn= picked), filter (typed in the spawn
//!   menu's filter box), picker (wheel|list|grid: how the spawn tool's menu
//!   looks; with weapon=spawn, spawnmenu=1 shows it, in the middle of the
//!   screen, and press=Right@N opens it as right click does), pointer
//!   (`X,Y>X2,Y2@FIRST-LAST/...`: egui's pointer moved over the screen, in
//!   its points, over those frames), click (`X,Y@FRAME/...`: its button
//!   down there on that frame and up on the next)
//! * procedural: world (islands|descent|terrain|city|megastructure|course|
//!   surf|skate|staircase|columns|mountain|waves|canyon|caves|castle|planetoids|flat|towers|proving, or preset:valley|preset:city|preset:tutorial for the hand-made ones; panes of
//!   glass to break: world=preset:city eye=548,3.5,236 look=548,5,224 is
//!   the spire's glass front); islands: count,
//!   shapes, paths (indices into their lists), gap, rise, width, height
//!   (descent); terrain: style, biome (temperate|desert|tundra|savanna|ashland),
//!   extent, height, water, trees; city: layout (0 grid|1 organic), extent,
//!   block, over, under, tall; megastructure: floors, across, deep, parkour;
//!   towers: towers (how many), towerheight (m), brick (m), material
//!   (crate|wood|stone|steel|rubber|ice|foam|mix), walls (0|1: walls and
//!   pyramids too); proving ground: heap (crates), drop (m), rows (of the
//!   pyramid), dominoes; staircase (or stairs): pattern (corner|pyramid|
//!   bowl|spiral|stairwell|zigzag|random terraces, by the start of the
//!   name), blocks (square|staggered|hexagon|round), blockwidth (m), step
//!   (m), across (blocks along x; as many along z too, unless long says),
//!   long (blocks along z), high (steps), reverse (0|1);
//!   columns: pillars (how many), narrowest / widest (m), gap (m, the
//!   least between them off the way across), vary (m, the tops), depth
//!   (m, how far down they go), blocks (their shape), ground (m below the
//!   lowest top); mountain: height (m), steepness (up for each across),
//!   friendly (the path, 0 to 1), trees; waves: amplitude (m), wavelength
//!   (m), wavespeed (m/s), trains, extent (m), gridcell (m), dynamic (0|1);
//!   canyon: extent (m), depth (m), floor (m, how wide), winding (0 to 1),
//!   branches (side canyons), bridges, stream (0|1), trees; caves:
//!   chambers (how many), chamber (m across), tunnels (m wide), descent
//!   (m), loops (0 to 1), flood (m of water at the bottom), formations
//!   and crystals (0 to 1); castle: extent (m across the ward), sides,
//!   ramparts (m, how high the walls), round (0|1: its towers), keep
//!   (storeys), moat (0|1), ward (0 to 1: how much stands in it), trees;
//!   skate (the skate park): extent (m long), ramps (m high), bowls,
//!   obstacles and rails (0 to 1), posts (0|1: its lamps); planetoids:
//!   planetoids (how many), planetsize (m), variety and geometric (0 to
//!   1: how much they differ in size, how many are shapes), gap (m),
//!   bridges (0|1: beams between them), bumps and trees (0 to 1), shell
//!   (none|sphere|bowl|cylinder|capped|half), shellradius / shelllength
//!   (m), shelldepth (a bowl's, of its radius), shellbumps (0 to 1);
//!   flat: across / along (m), surface (chequered|grass|sand|asphalt|
//!   concrete|cobbles|brick|planks|parquet|tiles|carpet, by the start of
//!   the name), walled / roofed (0|1), headroom (m, how high both are),
//!   ceilinglamps (0|1), lampsapart (m);
//!   vehicles (0|1: parked near the start)
//! * player: mode (walk|fly|noclip), third (1 = third person), board (1 =
//!   surfboard on, so Ctrl rides it), glider (1 = hang glider on, so G
//!   opens it), shadows / lampshadows (0|1), lights (the lamps in
//!   buildings: 1 as they're made, 0 off), dark (1: pitch dark where
//!   there's no sun, in mazes with ceilings and caves), fog (START,END in
//!   metres from the eye: the fog as set, not as the map has it), sky (one
//!   made up ready, by the start of its name: asusual|fair|overcast|
//!   tropics|redplanet|airless|alien) and, after it, clouds (0 to 1), wind
//!   (m/s), cloudheight (m), skydepth (0 to 1: deeper overhead), noon (the
//!   sun's height then, degrees), sunrise (degrees round from the east),
//!   sunlight / moonlight / skylight (times as bright), sunsize / moonsize
//!   (times as big), stars (how many), starshape (round|square|diamond|
//!   four|five), starsize (times as big), cloudcolor (R,G,B, each 0 to 1),
//!   near (m: how near the main
//!   view a building's drawn in full; 0, every one as from afar), dash
//!   (off, or on going
//!   lookkeys|facing|look|keys), ragdolls (0|1: creatures and the player
//!   knocked hard go limp), hitboxes / nav (0|1: drawn over the world, see
//!   `crate::overlay`), view
//!   (inside|outside|top|goal), eye /
//!   look (points: noclip camera position and target), stand (a point: on
//!   foot with the eye there, upright for the way up there, so in a world of
//!   planetoids it comes down onto whatever's below it from there, e.g.
//!   `stand=18,0,0` on the side of a ball 16 m round the middle; facing as
//!   it faced, `look` and `yaw` turning it from there), yaw / pitch (degrees,
//!   added to the view, in the body's own frame), face (TARGET@FRAME,...: the view turned to a point
//!   at that frame, e.g. face=a1@100,0,2,40@160), track (TARGET@FROM-TO,...:
//!   kept turned to it over those frames), walk (seconds of holding W), press (KEY@FRAME,...
//!   taps N/F/V/H/B/R/Q/M/E/P/C/T/G/X/Z/K/L/I/J/O/Y/U/Space/Esc/F5, 0-9, -, =
//!   Backspace, Backslash, BracketRight and BracketLeft; R reloads, F5 makes a new world), hold (KEY@FROM-TO,... holds
//!   W/A/S/D/Shift/Ctrl/Space and the rest over a span of frames), path
//!   (0|1)
//! * capture: wait (frames before the screenshot, default 90), at (exact
//!   screenshot frame, or frames a,b,c: one picture each, named file_N.png),
//!   log (frames to log a line at, `frame N:`, with no picture: each N,
//!   FROM-TO or FROM-TO/EVERY, comma-separated, e.g. log=230-700/10; with
//!   it, pictures are taken only where at or wait asks), fields (what the
//!   log lines say, by these keys, comma-separated, e.g. fields=pos,speed:
//!   fps pos vel grounded hover dash mode heading frame (which way up is for
//!   the body) eye (where the eye really is and which way it looks,
//!   `through` if that's through a warp its middle isn't; the third-person
//!   camera's pivot, `through` likewise; `righting` while the frame comes
//!   round after a warp turned it; `warped` in the step it went through
//!   one) turn boom aim (how far into aiming, `!` while middle click
//!   aims; how far the third-person camera's to the side; the zoom just
//!   now) cells tris gen
//!   stuck health kills deaths weapon ammo clip reloading holding grip (the
//!   gravity gun's: what it holds, `through` if that's seen through a warp;
//!   what it's on, a warp's end `by` its Frame, Rim or Middle, `via a warp`
//!   if seen through one; and where a warp's end held would be put down,
//!   flat on what it's held against) ride
//!   reload coast balls out creatures ways (where each creature is, `%` if
//!   it sees what it's after through a warp, `=` if its way goes through
//!   one) ground (how the creatures stand: the
//!   most any is off the ground under it, how many on foot are well off
//!   it, how far any on it is turned from the way up there) spawned
//!   driving seat sway speed gear
//!   revs up near wear burning lamps lid props joins edits note error frozen
//!   match (how a game between two teams stands: in a skirmish each team's
//!   alive+to come, in capture the flag its points; who won; the flags, and
//!   the last news)
//!   mini (how a minigame stands: the time left or gone, how it ended, the
//!   crates in the air, the rockets fired, how much has been brought down)
//!   lesson (the tutorial's: which room the player's got to, the shots
//!   that have hit the target, and what the room has switched on)
//!   free glider rope chain (the ball and chain cannon's: in, or how much
//!   chain's out, taut or winding, the ball's place and how far it is)
//!   charges (demolition charges: how many are out, and thrown so far)
//!   menus physics slowest warps (each warp's end, by entity: its middle,
//!   which way its front faces, open or closed, its body fixed or free,
//!   how fast it's going; and how many ends the collision world has)
//!   bodies (each thing with a name that's simulated, a prop, a vehicle or
//!   a warp's end, by name: its middle, how fast it's going and turning,
//!   `warped` in the frame it went through a warp) views (how many live
//!   pictures on warps there are at each depth, as last drawn: those on
//!   the ends in sight, those seen in them...; then how many kept from the
//!   frame before, at each depth) both (things standing
//!   across warps' ends, how many of their parts are drawn at both ends,
//!   how many of those parts are hidden for their copies, and how long
//!   working that out took the last frame) things (where each thing
//!   put down with a name, `as=NAME`, or dropped, `d1`..., is) wall (real
//!   seconds since
//!   the first line: what the frames between two lines took, the frame
//!   times being fixed; and the processor time the game's taken, all its
//!   threads, where the system says: Linux); a picture's files always; else
//!   all; edits is what's been changed of the world: pieces up, squares of
//!   it drawn on their own, plots of the simulation's world waiting to be
//!   made again, strokes kept to take back; and how many plots that world
//!   is in),
//!   novsync (1 = frames as fast as they come; offscreen, what's drawn may
//!   not be ready in time), menu (1 = keep the menu open), window (1 = a
//!   window, see above), sound (1 = heard); cam.NAME=FROM>TARGET (up to
//!   four: a camera at the point FROM, riding with a thing if it's one,
//!   looking at the point TARGET; at each picture's frame it saves its own,
//!   file_NAME_N.png, or file_NAME.png with one frame; it sees what a
//!   bystander would: the player's body even in first person, not the
//!   weapon in front of the eye, nor the HUD; the body's shadow is as with
//!   no cameras, so in first person there's none). The log line
//!   `screenshot N:` at a picture ends with the files written. (Of a
//!   vehicle driven it has `lamps`, a letter for each that's on: L its
//!   lights, B braking, R reversing, < or > an indicator lit just now, D
//!   its dashboard, H the handbrake's light, W the engine's warning, C the
//!   light in its roof, A the helicopter's beacons, flashing; `sway`, how
//!   far the player's thrown over in their seat, forward (below 0) or back
//!   and to the left (above 0) or right; and near one, `lid`: the bonnet or
//!   boot E would open, and whether it's open.)

use std::collections::{HashMap, HashSet};

use bevy::app::PluginGroupBuilder;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::RenderTarget;
use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::ecs::message::Messages;
use bevy::ecs::system::SystemParam;
use bevy::input::InputSystems;
use bevy::input::gestures::{DoubleTapGesture, PanGesture, PinchGesture, RotationGesture};
use bevy::input::keyboard::{KeyboardFocusLost, KeyboardInput};
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseButtonInput, MouseMotion, MouseScrollUnit, MouseWheel};
use bevy::input::touch::TouchInput;
use bevy::light::ShadowFilteringMethod;
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::transform::TransformSystems;
use bevy::window::{CursorMoved, ExitCondition, Ime, WindowEvent, WindowFocused, WindowResolution};

use crate::collision::CollisionWorld;
use crate::combat::{Ammo, Arsenal, Combat, Weapon};
use crate::props::{self, PhysicsReadout, PropAssets, Props};
use crate::enemies::{self, Brain, Creature, CreatureAssets, CreatureRng, EnemySettings, Side, Species};
use crate::geometry::{Dim, Honeycomb, Orientation, Tiling};
use crate::energy::PlayerEnergy;
use crate::gravity::Grip;
use crate::javelin::Quiver;
use crate::maze::Algorithm;
use crate::player::{DashMode, HALF, MoveMode, Player, PlayerSet, RADIUS};
use crate::procedural::{BlockShape, CityLayout, IslandLayout, IslandShape, Kind, PathStyle, StairPattern, TerrainStyle};
use crate::physics::{PhysicsSettings, Stuff};
use crate::pickups::Loot;
use crate::spawn::{SpawnPage, SpawnSettings, Spawnable};
use crate::vehicles::{self, Driving, Vehicle, VehicleAssets};
use crate::models::{BODY_LAYER, FIRST_LAYER, Onlookers};
use crate::{Category, CurrentWorld, GameState, MainCamera, MazeSettings, MenuTab, PlayerSettings};

pub struct DebugPlugin;

/// How big the main view's pictures are (px), and the onlooking cameras'.
const VIEW: (u32, u32) = (1920, 1080);
const ONLOOKER: (u32, u32) = (1280, 720);
/// How many onlooking cameras there may be.
const CAMERAS: usize = 4;

/// A scripted run, as the environment asks for one (`MAZE_SCREENSHOT`, and
/// `MAZE_PRESET`'s keys).
#[derive(Clone)]
pub struct Run {
    path: String,
    preset: Vec<(String, String)>,
}

impl Run {
    pub fn from_env() -> Option<Run> {
        let path = std::env::var("MAZE_SCREENSHOT").ok()?;
        let preset = std::env::var("MAZE_PRESET").unwrap_or_default();
        Some(Run { path, preset: parse_preset(&preset) })
    }

    fn get(&self, key: &str) -> Option<&str> {
        self.preset.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    /// Shown in a window (`window=1`), not drawn offscreen.
    pub fn windowed(&self) -> bool {
        self.get("window") == Some("1")
    }

    /// Heard (`sound=1`); else silent.
    pub fn sound(&self) -> bool {
        self.get("sound") == Some("1")
    }

    /// The default plugins as the run needs them: no window at all (nothing
    /// to show it in, nothing coming from the desk), or with `window=1` one
    /// the size of the pictures, not taking focus as it opens (where the
    /// desktop lets it: Wayland doesn't).
    pub fn plugins(&self, plugins: PluginGroupBuilder) -> PluginGroupBuilder {
        // (What draws each kind of thing made ready the frame it's first
        // asked for, not behind the scenes over the next second: else the
        // first pictures are of the sky alone.)
        let plugins = plugins.set(bevy::render::RenderPlugin { synchronous_pipeline_compilation: true, ..default() });
        if self.windowed() {
            let resolution = WindowResolution::new(VIEW.0, VIEW.1).with_scale_factor_override(1.0);
            let window = Window { title: "Polyhedral maze (scripted)".into(), resolution, focused: false, ..default() };
            plugins.set(WindowPlugin { primary_window: Some(window), ..default() })
        } else {
            // (Frames 1/60 s apart, as a window's are; with `novsync=1`, as
            // fast as they come. The simulation's time goes by 1/60 s a
            // frame either way, but loading and readying what's drawn takes
            // the time it takes.)
            let windowless = WindowPlugin { primary_window: None, exit_condition: ExitCondition::DontExit, close_when_requested: false, ..default() };
            let wait = if self.get("novsync") == Some("1") { 0.0 } else { 1.0 / 60.0 };
            let run = bevy::app::ScheduleRunnerPlugin::run_loop(std::time::Duration::from_secs_f64(wait));
            plugins.disable::<bevy::winit::WinitPlugin>().set(windowless).add(run)
        }
    }
}

/// `MAZE_PRESET`'s keys and values (space-separated `key=value`s).
fn parse_preset(preset: &str) -> Vec<(String, String)> {
    preset.split_whitespace().filter_map(|kv| kv.split_once('=').map(|(k, v)| (k.to_string(), v.to_string()))).collect()
}

/// The menu's been shut by a click or a tap off it ([`crate::click_off`]):
/// a scripted run, which otherwise keeps the menu as its preset and its
/// keys have it, takes note.
pub static MENU_SHUT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// There's a scripted run going (see [`crate::sync_cursor`]).
#[derive(Resource)]
pub struct Scripted;

#[derive(Resource)]
struct Shot {
    path: String,
    preset: Vec<(String, String)>,
    frame: u32,
    walk_frames: u32,
    /// Whether the menu is open: as the preset says, then as Esc presses
    /// toggle it (losing focus doesn't).
    menu: bool,
    /// What the main view's drawn into, with no window.
    view: Option<Handle<Image>>,
    /// Names for things (see [`Spot`]): those put in front by `ahead`, by
    /// place (a1, a2...) and by name (as=NAME).
    named: HashMap<String, Entity>,
    /// Names that found nothing when last looked for (so it's said once).
    lost: HashSet<String>,
    /// Where `face` and `track` turn the view, and when.
    face: Vec<(Spot, u32)>,
    track: Vec<(Spot, u32, u32)>,
    /// `eye` and `look` still to be put to the view (they may name what
    /// `ahead` puts down, which is there a frame later).
    placing: bool,
    /// Pictures asked for and saved so far (the run ends once they're all
    /// saved: frames can come faster than they're read back).
    asked: usize,
    saved: usize,
    /// The frames `log` asks for a line at, in order.
    logs: Vec<u32>,
}

impl Shot {
    fn new(run: Run) -> Shot {
        let (face, track) = (faces(run.get("face").unwrap_or("")), tracks(run.get("track").unwrap_or("")));
        let (named, lost, logs) = (HashMap::new(), HashSet::new(), logged(run.get("log").unwrap_or("")));
        Shot { path: run.path, preset: run.preset, frame: 0, walk_frames: 0, menu: false, view: None, named, lost, face, track, placing: false, asked: 0, saved: 0, logs }
    }

    fn get(&self, key: &str) -> Option<&str> {
        self.preset.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    fn num(&self, key: &str) -> Option<f32> {
        self.get(key).and_then(|v| v.parse().ok())
    }

    /// The frames pictures are taken at (logging, only those `at` or `wait`
    /// asks for).
    fn frames(&self) -> Vec<u32> {
        match (self.get("at"), self.get("wait"), self.get("log")) {
            (Some(at), ..) => at.split(',').filter_map(|f| f.parse().ok()).collect(),
            (None, None, Some(_)) => Vec::new(),
            _ => vec![self.num("wait").unwrap_or(90.0) as u32 + (self.num("walk").unwrap_or(0.0) * 60.0) as u32],
        }
    }

    /// Where something's found (see [`Things::find`]), said once if it
    /// isn't (until it's found again).
    fn find(&mut self, things: &Things, player: &Player, spot: &Spot) -> Option<(Vec3, Quat)> {
        let found = things.place(player, &self.named, spot);
        let name = spot.name().unwrap_or_default().to_string();
        match found {
            Some(_) => {
                self.lost.remove(&name);
            }
            // (What `ahead` puts down is there from the second frame.)
            None if self.frame < 2 => {}
            None => {
                if self.lost.insert(name.clone()) {
                    info!("harness: nothing called `{name}` at frame {}; what looks for it stays as it was", self.frame);
                }
            }
        }
        found
    }
}

/// A point given in the preset: `x,y,z`; a thing by name (see
/// [`Things::find`]); or a thing's place moved by `THING+dx,dy,dz` (along
/// the world's axes) or `THING^right,up,back` (in the thing's own frame).
#[derive(Clone, Debug, PartialEq)]
enum Spot {
    At(Vec3),
    Thing(String),
    Near(String, Vec3),
    Riding(String, Vec3),
}

impl Spot {
    fn parse(text: &str) -> Option<Spot> {
        if let Some((name, off)) = text.split_once('+') {
            return Some(Spot::Near(name.to_string(), vec3(off)?));
        }
        if let Some((name, off)) = text.split_once('^') {
            return Some(Spot::Riding(name.to_string(), vec3(off)?));
        }
        match vec3(text) {
            Some(p) => Some(Spot::At(p)),
            None if !text.is_empty() && !text.contains(',') => Some(Spot::Thing(text.to_string())),
            None => None,
        }
    }

    fn name(&self) -> Option<&str> {
        match self {
            Spot::At(_) => None,
            Spot::Thing(n) | Spot::Near(n, _) | Spot::Riding(n, _) => Some(n),
        }
    }
}

/// `x,y,z`.
fn vec3(text: &str) -> Option<Vec3> {
    let v: Vec<f32> = text.split(',').map(|x| x.trim().parse().ok()).collect::<Option<_>>()?;
    (v.len() == 3).then(|| Vec3::new(v[0], v[1], v[2]))
}

/// A comma-separated list of `WHAT@WHEN` cut into its items (a point's own
/// commas, `x,y,z@100`, kept in its item).
fn items(list: &str) -> Vec<(String, String)> {
    let (mut out, mut part) = (Vec::new(), String::new());
    for piece in list.split(',') {
        if !part.is_empty() {
            part.push(',');
        }
        part.push_str(piece);
        if let Some((what, when)) = part.rsplit_once('@') {
            out.push((what.to_string(), when.to_string()));
            part.clear();
        }
    }
    out
}

/// `log=`'s frames, in order: each `N`, `FROM-TO` (every frame of it) or
/// `FROM-TO/EVERY` (every so many from FROM), comma-separated.
fn logged(list: &str) -> Vec<u32> {
    let mut out = Vec::new();
    for item in list.split(',') {
        let (span, every) = item.split_once('/').unwrap_or((item, "1"));
        let (from, to) = span.split_once('-').unwrap_or((span, span));
        let (Ok(from), Ok(to), Ok(every)) = (from.parse::<u32>(), to.parse::<u32>(), every.parse::<usize>()) else { continue };
        out.extend((from..=to).step_by(every.max(1)));
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// What of the log line's parts (each a key and its text) `fields` asks
/// for (keys, comma-separated), in its order, a key that's none of them as
/// `KEY?`; all of them without it. (The files written, if any, always.)
fn pick(parts: &[(&str, String)], fields: Option<&str>) -> String {
    let Some(fields) = fields else { return parts.iter().map(|p| p.1.as_str()).collect::<Vec<_>>().join(" ") };
    let keys: Vec<&str> = fields.split(',').filter(|f| !f.is_empty()).collect();
    let files = parts.iter().filter(|p| p.0 == "files" && !keys.contains(&"files"));
    let asked = keys.iter().map(|k| parts.iter().find(|p| p.0 == *k).map_or(format!("{k}?"), |p| p.1.clone()));
    asked.chain(files.map(|p| p.1.clone())).collect::<Vec<_>>().join(" ")
}

/// `face=TARGET@FRAME,...`: where to turn the view, and when.
fn faces(list: &str) -> Vec<(Spot, u32)> {
    items(list).into_iter().filter_map(|(what, when)| Some((Spot::parse(&what)?, when.parse().ok()?))).collect()
}

/// `track=TARGET@FROM-TO,...`: what to keep the view turned to, and over
/// which frames.
fn tracks(list: &str) -> Vec<(Spot, u32, u32)> {
    let span = |when: &str| {
        let (from, to) = when.split_once('-')?;
        Some((from.parse().ok()?, to.parse().ok()?))
    };
    items(list).into_iter().filter_map(|(what, when)| Some((Spot::parse(&what)?, span(&when)?))).map(|(s, (a, b))| (s, a, b)).collect()
}

/// Which way a warp's end put up by `warp=` faces.
#[derive(Clone, Debug, PartialEq)]
enum Facing {
    /// Upright, towards the start.
    Start,
    /// Along this.
    Way(Vec3),
    /// Turned to this heading and tipped up so far (radians), as the view.
    Turned(f32, f32),
    /// Towards this.
    Towards(Spot),
}

impl Facing {
    /// `north` ... `down`, `YAW,PITCH` (degrees), or a point; none, upright
    /// towards the start.
    fn parse(text: Option<&str>) -> Option<Facing> {
        let Some(text) = text else { return Some(Facing::Start) };
        let way = match text {
            "north" => Vec3::NEG_Z,
            "south" => Vec3::Z,
            "east" => Vec3::X,
            "west" => Vec3::NEG_X,
            "up" => Vec3::Y,
            "down" => Vec3::NEG_Y,
            _ => {
                let n: Option<Vec<f32>> = text.split(',').map(|x| x.trim().parse().ok()).collect();
                return match n {
                    Some(n) if n.len() == 2 => Some(Facing::Turned(n[0].to_radians(), n[1].to_radians())),
                    _ => Spot::parse(text).map(Facing::Towards),
                };
            }
        };
        Some(Facing::Way(way))
    }
}

/// `warp=END>END;...`: each pair's ends, where (the middle) and which way
/// each faces (`SPOT` or `SPOT/FACING`).
fn warp_pairs(list: &str) -> Vec<[(Spot, Facing); 2]> {
    let end = |text: &str| {
        let (spot, facing) = text.split_once('/').map_or((text, None), |(s, f)| (s, Some(f)));
        Some((Spot::parse(spot)?, Facing::parse(facing)?))
    };
    list.split(';').filter_map(|pair| {
        let (a, b) = pair.split_once('>')?;
        Some([end(a)?, end(b)?])
    })
    .collect()
}

/// `cam.NAME=FROM>TARGET`s: each onlooking camera's name, where it is and
/// what it looks at.
fn cameras(preset: &[(String, String)]) -> Vec<(String, Spot, Spot)> {
    let cam = |(key, value): &(String, String)| {
        let name = key.strip_prefix("cam.")?;
        let (from, to) = value.split_once('>')?;
        Some((name.to_string(), Spot::parse(from)?, Spot::parse(to)?))
    };
    preset.iter().filter_map(cam).take(CAMERAS).collect()
}

/// What the names in a preset find (see [`Things::find`]).
#[derive(SystemParam)]
struct Things<'w, 's> {
    current: Option<Res<'w, CurrentWorld>>,
    driving: Res<'w, Driving>,
    grip: Res<'w, Grip>,
    hands: Res<'w, crate::hands::Hands>,
    ragdolls: Res<'w, crate::ragdoll::Ragdolls>,
    props: Res<'w, Props>,
    creatures: Query<'w, 's, (Entity, &'static Creature)>,
    places: Query<'w, 's, &'static Transform, Without<Camera>>,
}

impl Things<'_, '_> {
    /// Where `name` is and which way it's turned: `player`, `start`, `goal`,
    /// `vehicle` (the one driven), what `ahead` put in front (`a1`, `a2`...,
    /// or as it was named with `as=`), `nearest:KIND` (the living creature
    /// of that kind nearest the player), `corpse` (the ragdoll laid last),
    /// `held` (what the gravity gun or the hands hold).
    fn find(&self, player: &Player, named: &HashMap<String, Entity>, name: &str) -> Option<(Vec3, Quat)> {
        // (A body turned to its heading in its own frame; a place, upright
        // as it is there.)
        let entity = |e: Entity| match self.creatures.get(e) {
            Ok((_, c)) => c.brain.alive().then(|| (c.brain.body.pos, c.brain.body.frame.turned(c.brain.body.yaw))),
            Err(_) => self.places.get(e).ok().map(|t| (t.translation, t.rotation)),
        };
        let upright = |c: &CurrentWorld, at: Vec3| (at, crate::procedural::pull::Frame::upright(c.up(at)).0);
        match name {
            "player" => Some((player.pos, player.frame.turned(player.yaw))),
            "start" => self.current.as_ref().map(|c| upright(c, c.cell_eye(c.start()))),
            "goal" => self.current.as_ref().map(|c| upright(c, c.goal_position())),
            "vehicle" => self.driving.vehicle.and_then(entity),
            "corpse" => self.ragdolls.newest().and_then(|b| self.props.physics.pose(b)),
            "held" => {
                let hands = self.hands.held.map(|h| match h {
                    crate::hands::Lifted::Prop(e) | crate::hands::Lifted::Creature(e) => e,
                });
                self.grip.held().or(hands).and_then(entity)
            }
            _ => match name.strip_prefix("nearest:") {
                Some(kind) => {
                    let species = Species::named(kind)?;
                    let near = self.creatures.iter().filter(|(_, c)| c.brain.alive() && c.brain.species == species);
                    let c = near.min_by(|a, b| a.1.brain.body.pos.distance_squared(player.pos).total_cmp(&b.1.brain.body.pos.distance_squared(player.pos)))?;
                    Some((c.1.brain.body.pos, c.1.brain.body.frame.turned(c.1.brain.body.yaw)))
                }
                None => named.get(name).copied().and_then(entity),
            },
        }
    }

    /// Where `spot` is, and which way what it's on is turned.
    fn place(&self, player: &Player, named: &HashMap<String, Entity>, spot: &Spot) -> Option<(Vec3, Quat)> {
        match spot {
            Spot::At(p) => Some((*p, Quat::IDENTITY)),
            Spot::Thing(name) => self.find(player, named, name),
            Spot::Near(name, off) => self.find(player, named, name).map(|(p, q)| (p + *off, q)),
            Spot::Riding(name, off) => self.find(player, named, name).map(|(p, q)| (p + q * Vec3::new(off.x, off.y, off.z), q)),
        }
    }
}

/// An onlooking camera (`cam.NAME=FROM>TARGET`): its name, where it is and
/// what it looks at, and the picture it draws.
#[derive(Component)]
struct Onlooker {
    name: String,
    from: Spot,
    to: Spot,
    image: Handle<Image>,
}

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        let Some(run) = Run::from_env() else { return };
        let shot = Shot::new(run);
        if let Some(near) = shot.num("near") {
            app.insert_resource(crate::rooms::Near(near));
        }
        // Fixed 1/60 s steps so scripted runs behave the same at any frame rate.
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(
            1.0 / 60.0,
        )))
        .insert_resource(shot)
            .insert_resource(Scripted)
            // (The HUD on the main camera, not on whichever camera's found
            // first: see `stage`.)
            .insert_resource(bevy_egui::EguiGlobalSettings { auto_create_primary_context: false, ..default() })
            .add_systems(Startup, apply_preset)
            .add_systems(Startup, warp_views)
            .add_systems(Startup, warp_copies)
            .add_systems(PostStartup, stage)
            // Nothing from the desk gets in; the script's keys go down as
            // real ones would, before anything looks at them.
            .add_systems(Startup, controls)
            .add_systems(PreUpdate, (deaf.before(InputSystems), (fingers, pad).after(deaf).before(InputSystems), hold_keys.after(InputSystems)))
            .add_systems(PreUpdate, pointer.in_set(bevy_egui::EguiInputSet::ReadBevyMessages))
            .add_systems(Update, (face.after(crate::regenerate).before(PlayerSet), shoot.after(PlayerSet), put_warps.after(shoot), cut_nav.after(shoot), fell.after(shoot), wound.after(shoot).before(crate::destruction::work)))
            .add_systems(PostUpdate, onlook.after(crate::warp_view::layers).before(TransformSystems::Propagate));
    }
}

/// An image `size` big to draw a view into (and read back).
fn canvas(images: &mut Assets<Image>, size: (u32, u32)) -> Handle<Image> {
    let mut image = Image::new_target_texture(size.0, size.1, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    images.add(image)
}

/// With no window, the main view drawn into an image instead; the
/// onlooking cameras set up, each drawing its own.
fn stage(
    mut commands: Commands,
    mut shot: ResMut<Shot>,
    mut images: ResMut<Assets<Image>>,
    mut onlookers: ResMut<Onlookers>,
    windows: Query<(), With<Window>>,
    main: Single<(Entity, &Projection), With<MainCamera>>,
) {
    let (camera, projection) = *main;
    commands.entity(camera).insert(bevy_egui::PrimaryEguiContext);
    if windows.is_empty() {
        let view = canvas(&mut images, VIEW);
        commands.entity(camera).insert(RenderTarget::Image(view.clone().into()));
        shot.view = Some(view);
    }
    let far = match projection {
        Projection::Perspective(p) => p.far,
        _ => 6000.0,
    };
    let cams = cameras(&shot.preset);
    onlookers.any = !cams.is_empty();
    if onlookers.any {
        commands.entity(camera).insert(RenderLayers::from_layers(&[0, FIRST_LAYER, crate::warp_view::LIT_LAYER]));
    }
    for (k, (name, from, to)) in cams.into_iter().enumerate() {
        let image = canvas(&mut images, ONLOOKER);
        let projection = Projection::Perspective(PerspectiveProjection { fov: 70f32.to_radians(), near: 0.05, far, ..default() });
        commands.spawn((
            Camera3d::default(),
            Camera { order: 1 + k as isize, ..default() },
            RenderTarget::Image(image.clone().into()),
            projection,
            DistanceFog::default(),
            // (The warps' ends as flat, and the sky round the main eye.)
            RenderLayers::from_layers(&[0, BODY_LAYER, crate::warp_view::AWAY_LAYER, crate::warp_view::SKY_LAYER, crate::warp_view::FLAT_LAYER, crate::warp_view::LIT_LAYER]),
            Transform::default(),
            Onlooker { name, from, to, image },
        ));
    }
}

/// Nothing from the desk gets in: keys, the mouse (moving, its buttons and
/// wheel), touches and the window's own events are dropped before anything
/// reads them, so only the script's keys, buttons, wheel and turns count.
#[allow(clippy::type_complexity)]
fn deaf(
    (keys, focus, buttons, motion, wheel): (
        Option<ResMut<Messages<KeyboardInput>>>,
        Option<ResMut<Messages<KeyboardFocusLost>>>,
        Option<ResMut<Messages<MouseButtonInput>>>,
        Option<ResMut<Messages<MouseMotion>>>,
        Option<ResMut<Messages<MouseWheel>>>,
    ),
    (moved, window, focused, ime, touch): (
        Option<ResMut<Messages<CursorMoved>>>,
        Option<ResMut<Messages<WindowEvent>>>,
        Option<ResMut<Messages<WindowFocused>>>,
        Option<ResMut<Messages<Ime>>>,
        Option<ResMut<Messages<TouchInput>>>,
    ),
    (pinch, rotation, tap, pan, pads): (
        Option<ResMut<Messages<PinchGesture>>>,
        Option<ResMut<Messages<RotationGesture>>>,
        Option<ResMut<Messages<DoubleTapGesture>>>,
        Option<ResMut<Messages<PanGesture>>>,
        Option<ResMut<Messages<bevy::input::gamepad::RawGamepadEvent>>>,
    ),
) {
    fn clear<M: Message>(messages: Option<ResMut<Messages<M>>>) {
        if let Some(mut m) = messages.filter(|m| !m.is_empty()) {
            m.clear();
        }
    }
    clear(keys);
    clear(focus);
    clear(buttons);
    clear(motion);
    clear(wheel);
    clear(moved);
    clear(window);
    clear(focused);
    clear(ime);
    clear(touch);
    clear(pinch);
    clear(rotation);
    clear(tap);
    clear(pan);
    // (A controller on the desk is never heard of: not even that it's there.)
    clear(pads);
}

/// The view the run starts with, once the world's there (frame 2): as
/// `view` says, from `eye` looking at `look` (points, or things by name:
/// what `ahead` puts down is there from frame 3, so a name waits for it, up
/// to frame 10, then said so), turned by `yaw` and `pitch`. Then `face=` and
/// `track=`: the view turned to a thing or a point.
fn face(mut shot: ResMut<Shot>, mut player: ResMut<Player>, things: Things) {
    let frame = shot.frame + 1;
    if frame == 2
        && let Some(current) = &things.current
    {
        let (lo, hi) = current.bounds();
        let centre = (lo + hi) / 2.0;
        let extent = hi - lo;
        // (Upright for wherever the view's put: the frame's the world's own
        // in a level world, and stays so.)
        let upright = |player: &mut Player, at: Vec3| player.frame.snap(current.up(at));
        match shot.get("view") {
            Some("outside") => {
                player.set_mode(MoveMode::Noclip);
                player.pos = hi + extent * Vec3::new(0.35, 0.6, 0.35) + Vec3::splat(4.0);
                let at = player.pos;
                upright(&mut player, at);
                look_at(&mut player, centre);
            }
            Some("goal") => {
                let eye = current.cell_eye(current.goal());
                upright(&mut player, eye);
                player.place(eye, Vec3::NEG_Z);
            }
            Some("top") => {
                player.set_mode(MoveMode::Noclip);
                player.pos = centre + Vec3::Y * (extent.x.max(extent.z) * 0.75 + extent.y);
                let at = player.pos;
                upright(&mut player, at);
                player.yaw = 0.0;
                player.pitch = -1.5;
            }
            _ => {}
        }
        shot.placing = true;
    }
    if shot.placing && let Some(current) = &things.current {
        let spot = |shot: &Shot, key: &str| shot.get(key).and_then(Spot::parse);
        let (eye, look, stand) = (spot(&shot, "eye"), spot(&shot, "look"), spot(&shot, "stand"));
        let eye_at = eye.as_ref().map(|s| shot.find(&things, &player, s));
        let look_at_ = look.as_ref().map(|s| shot.find(&things, &player, s));
        let stand_at = stand.as_ref().map(|s| shot.find(&things, &player, s));
        // (All found, or as long as it's worth waiting.)
        let found = |f: &Option<Option<(Vec3, Quat)>>| f.is_none_or(|f| f.is_some());
        if found(&eye_at) && found(&look_at_) && found(&stand_at) || frame >= 10 {
            if let Some(eye) = eye_at.flatten() {
                player.set_mode(MoveMode::Noclip);
                player.pos = eye.0;
                player.frame.snap(current.up(eye.0));
            }
            // On foot with the eye there, upright for where it is (and so
            // falling onto the ground under it), facing on as it faced.
            if let Some(at) = stand_at.flatten() {
                player.set_mode(MoveMode::Walk);
                player.frame.snap(current.up(at.0));
                let facing = player.frame.facing(player.yaw);
                player.place(at.0, facing);
            }
            if let Some(target) = look_at_.flatten() {
                look_at(&mut player, target.0);
            }
            player.yaw += shot.num("yaw").unwrap_or(0.0).to_radians();
            player.pitch += shot.num("pitch").unwrap_or(0.0).to_radians();
            shot.placing = false;
        }
    }
    let wanted: Vec<Spot> = shot.face.iter().filter(|(_, f)| *f == frame).map(|(s, _)| s.clone()).chain(shot.track.iter().filter(|(_, a, b)| (*a..=*b).contains(&frame)).map(|(s, ..)| s.clone())).collect();
    for spot in wanted {
        if let Some((at, _)) = shot.find(&things, &player, &spot) {
            look_at(&mut player, at);
        }
    }
}

/// The onlooking cameras put where they're asked to be, looking at what
/// they're asked to (as they were, if a name finds nothing), seeing the
/// fog and shadows as the main view does.
#[allow(clippy::type_complexity)]
fn onlook(
    mut shot: ResMut<Shot>,
    player: Res<Player>,
    things: Things,
    main: Single<(&DistanceFog, Option<&ShadowFilteringMethod>), (With<MainCamera>, Without<Onlooker>)>,
    mut cams: Query<(Entity, &Onlooker, &mut Transform, &mut DistanceFog), (With<Camera>, Without<MainCamera>)>,
    mut commands: Commands,
) {
    let (fog, filter) = *main;
    for (e, cam, mut tf, mut own) in &mut cams {
        if let (Some((from, _)), Some((to, _))) = (shot.find(&things, &player, &cam.from), shot.find(&things, &player, &cam.to))
            && from.distance(to) > 1e-3
        {
            *tf = Transform::from_translation(from).looking_at(to, Vec3::Y);
        }
        *own = fog.clone();
        if let Some(filter) = filter {
            commands.entity(e).insert(*filter);
        }
    }
}

/// Real seconds since this was first asked (the `wall` log field).
fn wall() -> f64 {
    static START: std::sync::OnceLock<bevy::platform::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(bevy::platform::time::Instant::now).elapsed().as_secs_f64()
}

/// Processor seconds the game's taken so far, all its threads (on Linux;
/// elsewhere none).
fn cpu() -> f64 {
    let stat = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    // (After the name in brackets: the state, then on; user and system
    // time are the 12th and 13th of those, in hundredths of a second.)
    let fields: Vec<&str> = stat.rsplit_once(')').map_or("", |r| r.1).split_whitespace().collect();
    let tick = |k: usize| fields.get(k).and_then(|f| f.parse::<f64>().ok()).unwrap_or(0.0);
    (tick(11) + tick(12)) / 100.0
}

/// The controls as the preset has them: `touch` (1: the touchscreen's
/// buttons up), `device` (what the help takes to be in hand), `rebind` (the
/// Controls page waiting for what's to go on an action), `search` (typed in
/// the page's search box), `only` (changed|clashing), `bind` (bindings to
/// begin with).
fn controls(
    shot: Res<Shot>,
    mut controls: ResMut<crate::input::Controls>,
    mut devices: ResMut<crate::input::Devices>,
    mut touching: ResMut<crate::input::touch::Touching>,
) {
    use crate::input::{Action, Bind, Device, Listening};
    touching.forced = shot.get("touch") == Some("1");
    devices.last = match shot.get("device") {
        Some("pad") => Device::Pad,
        Some("touch") => Device::Touch,
        _ => Device::Keys,
    };
    if let Some(action) = shot.get("rebind").and_then(Action::named) {
        controls.listening = Some(Listening { action: Some(action), slot: Some(0), waited: 0, over: false });
    }
    if let Some(text) = shot.get("search") {
        controls.editor.search = text.replace('_', " ");
    }
    controls.editor.only_changed = shot.get("only") == Some("changed");
    controls.editor.only_clashing = shot.get("only") == Some("clashing");
    for (action, bind) in shot.get("bind").unwrap_or("").split(',').filter_map(|b| b.split_once(':')) {
        match (Action::named(action), Bind::read(bind)) {
            (Some(action), Some(bind)) => controls.binds.put(action, None, bind),
            _ => warn!("harness: no action {action} or nothing called {bind}"),
        }
    }
}

/// The preset's controller (`stick`, `padhold`): its sticks pushed and its
/// buttons held over the frames asked for, heard of as a real one's are.
fn pad(mut commands: Commands, shot: Res<Shot>, mut events: MessageWriter<bevy::input::gamepad::RawGamepadEvent>, mut pad: Local<Option<Entity>>) {
    use bevy::input::gamepad::{Gamepad, GamepadAxis, GamepadButton, RawGamepadAxisChangedEvent, RawGamepadButtonChangedEvent, RawGamepadEvent};
    let (sticks, held) = (shot.get("stick").unwrap_or(""), shot.get("padhold").unwrap_or(""));
    if sticks.is_empty() && held.is_empty() {
        return;
    }
    let Some(pad) = *pad else {
        *pad = Some(commands.spawn(Gamepad::default()).id());
        return;
    };
    let within = |frames: &str| {
        let (first, last) = frames.split_once('-').unwrap_or((frames, frames));
        first.parse::<u32>().is_ok_and(|f| shot.frame >= f) && last.parse::<u32>().is_ok_and(|l| shot.frame <= l)
    };
    let mut pushed = [0.0_f32; 4];
    for (way, _) in sticks.split('/').filter_map(|s| s.split_once('@')).filter(|(_, frames)| within(frames)) {
        for (k, v) in way.split(',').take(4).enumerate() {
            pushed[k] = v.parse().unwrap_or(0.0);
        }
    }
    for (axis, value) in [GamepadAxis::LeftStickX, GamepadAxis::LeftStickY, GamepadAxis::RightStickX, GamepadAxis::RightStickY].into_iter().zip(pushed) {
        events.write(RawGamepadEvent::Axis(RawGamepadAxisChangedEvent::new(pad, axis, value)));
    }
    for (name, frames) in held.split('/').filter_map(|s| s.split_once('@')) {
        match GamepadButton::all().into_iter().find(|b| format!("{b:?}") == name) {
            Some(button) => {
                events.write(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(pad, button, within(frames) as u8 as f32)));
            }
            None if shot.frame == 1 => warn!("harness: no controller button called {name}"),
            None => {}
        }
    }
}

/// The preset's fingers on the screen (`fingers`): each comes down at its
/// first place at its first frame, goes steadily to its second (if it has
/// one) and is lifted at its last frame.
fn fingers(shot: Res<Shot>, mut touches: MessageWriter<TouchInput>) {
    use bevy::input::touch::TouchPhase;
    let place = |text: &str| text.split_once(',').and_then(|(x, y)| Some(Vec2::new(x.parse().ok()?, y.parse().ok()?)));
    for (id, finger) in shot.get("fingers").unwrap_or("").split('/').enumerate() {
        let Some((way, frames)) = finger.split_once('@') else { continue };
        let (from, to) = way.split_once('>').unwrap_or((way, way));
        let (first, last) = frames.split_once('-').unwrap_or((frames, frames));
        let (Some(from), Some(to), Ok(first), Ok(last)) = (place(from), place(to), first.parse::<u32>(), last.parse::<u32>()) else {
            warn!("harness: no finger in {finger}");
            continue;
        };
        if shot.frame < first || shot.frame > last {
            continue;
        }
        let phase = if shot.frame == first { TouchPhase::Started } else if shot.frame == last { TouchPhase::Ended } else { TouchPhase::Moved };
        let share = if last > first { (shot.frame - first) as f32 / (last - first) as f32 } else { 0.0 };
        touches.write(TouchInput { phase, position: from.lerp(to, share), window: Entity::PLACEHOLDER, force: None, id: id as u64 });
    }
}

/// The preset's pointer over egui's windows (`pointer`: where it is over
/// which frames, moving from the one place to the other; `click`: its
/// button down at a place on a frame, up on the next).
fn pointer(shot: Res<Shot>, context: Query<Entity, With<bevy_egui::PrimaryEguiContext>>, mut events: MessageWriter<bevy_egui::input::EguiInputEvent>) {
    use bevy_egui::egui;
    let Ok(context) = context.single() else { return };
    let place = |text: &str| text.split_once(',').and_then(|(x, y)| Some(egui::pos2(x.parse().ok()?, y.parse().ok()?)));
    for path in shot.get("pointer").unwrap_or("").split('/') {
        let Some((way, frames)) = path.split_once('@') else { continue };
        let (from, to) = way.split_once('>').unwrap_or((way, way));
        let (first, last) = frames.split_once('-').unwrap_or((frames, frames));
        let (Some(from), Some(to), Ok(first), Ok(last)) = (place(from), place(to), first.parse::<u32>(), last.parse::<u32>()) else {
            warn!("harness: no pointer in {path}");
            continue;
        };
        if shot.frame >= first && shot.frame <= last {
            let share = if last > first { (shot.frame - first) as f32 / (last - first) as f32 } else { 0.0 };
            events.write(bevy_egui::input::EguiInputEvent { context, event: egui::Event::PointerMoved(from.lerp(to, share)) });
        }
    }
    for click in shot.get("click").unwrap_or("").split('/') {
        let Some((Some(pos), Ok(frame))) = click.split_once('@').map(|(at, frame)| (place(at), frame.parse::<u32>())) else { continue };
        if shot.frame == frame || shot.frame == frame + 1 {
            let (button, modifiers) = (egui::PointerButton::Primary, egui::Modifiers::NONE);
            events.write(bevy_egui::input::EguiInputEvent { context, event: egui::Event::PointerMoved(pos) });
            events.write(bevy_egui::input::EguiInputEvent { context, event: egui::Event::PointerButton { pos, button, pressed: shot.frame == frame, modifiers } });
        }
    }
}

/// The pictures on the warps as the preset has them (`warpviews`,
/// `warpdetail`, `warpdepth`, `warpendless`).
fn warp_views(shot: Res<Shot>, mut views: ResMut<crate::warp_view::ViewSettings>) {
    if let Some(n) = shot.num("warpviews") {
        views.views = n.max(0.0) as usize;
    }
    if let Some(d) = shot.num("warpdetail") {
        views.detail = d;
    }
    if let Some(n) = shot.num("warpdepth") {
        views.depth = n.max(1.0) as usize;
    }
    if let Some(n) = shot.num("warpendless") {
        views.endless = n != 0.0;
    }
}

/// Whether things part-way through warps are drawn at both ends, as the
/// preset has it (`warpboth`).
fn warp_copies(shot: Res<Shot>, mut copies: ResMut<crate::warp_copies::CopySettings>) {
    if let Some(n) = shot.num("warpboth") {
        copies.on = n != 0.0;
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_preset(
    mut shot: ResMut<Shot>,
    mut s: ResMut<MazeSettings>,
    mut game: ResMut<GameState>,
    mut player: ResMut<Player>,
    mut player_settings: ResMut<PlayerSettings>,
    mut enemy_settings: ResMut<EnemySettings>,
    mut spawn: ResMut<SpawnSettings>,
    mut windows: Query<&mut Window>,
    (mut physics, mut mode): (ResMut<PhysicsSettings>, ResMut<crate::modes::ModeSettings>),
) {
    // How it's played, and the teams.
    if let Some(v) = shot.get("game") {
        match crate::modes::Mode::named(v) {
            Some(m) => mode.mode = m,
            None => warn!("game: no game mode {v}"),
        }
    }
    if let Some(v) = shot.get("units") {
        let n: Vec<u32> = v.split(',').filter_map(|n| n.parse().ok()).collect();
        match n[..] {
            [both] => mode.units = [both; 2],
            [blue, red] => mode.units = [blue, red],
            _ => warn!("units: {v} isn't a number, or two"),
        }
    }
    if let Some(v) = shot.get("mix") {
        mode.mix = [0; Species::COUNT];
        for pair in v.split(',') {
            match pair.split_once(':').and_then(|(kind, weight)| Some((Species::named(kind)?, weight.parse().ok()?))) {
                Some((species, weight)) => mode.mix[species as usize] = weight,
                None => warn!("mix: {pair} isn't kind:weight"),
            }
        }
    }
    let m = &mut *mode;
    for (key, value) in [("initial", &mut m.initial), ("over", &mut m.over), ("unitsarmed", &mut m.armed)] {
        if let Some(n) = shot.num(key) {
            *value = n;
        }
    }
    if let Some(n) = shot.num("points") {
        mode.points = n as u32;
    }
    // The minigames' (limit=0: with no time limit).
    {
        let mini = &mut mode.mini;
        for (key, value) in [
            ("boxwidth", &mut mini.chopsticks.width),
            ("boxheight", &mut mini.chopsticks.height),
            ("distance", &mut mini.chopsticks.distance),
            ("platform", &mut mini.crates.platform),
            ("cratesize", &mut mini.crates.size),
            ("density", &mut mini.crates.density),
            ("arena", &mut mini.marbles.arena),
            ("hall", &mut mini.marbles.height),
            ("ramp", &mut mini.marbles.ramp),
            ("ballwidth", &mut mini.marbles.size),
            ("ballspeed", &mut mini.marbles.speed),
            ("ballrate", &mut mini.marbles.rate),
            ("aimed", &mut mini.marbles.aimed),
            ("persist", &mut mini.marbles.persist),
            ("bounce", &mut mini.marbles.bounce),
            ("turretrate", &mut mini.marbles.turret_rate),
            ("turretspeed", &mut mini.marbles.turret_speed),
            ("turretsize", &mut mini.marbles.turret_size),
        ] {
            if let Some(n) = shot.num(key) {
                *value = n;
            }
        }
        if let Some(n) = shot.num("throwers") {
            mini.chopsticks.walkers = n as u32;
        }
        if let Some(n) = shot.num("limit") {
            (mini.chopsticks.timed, mini.crates.timed, mini.marbles.timed) = (n > 0.0, n > 0.0, n > 0.0);
            if n > 0.0 {
                (mini.chopsticks.time, mini.crates.time, mini.marbles.time) = (n, n, n);
            }
        }
        if let Some(n) = shot.num("tubes") {
            mini.marbles.tubes = n as u32;
        }
        if let Some(n) = shot.num("mostballs") {
            mini.marbles.most = n as u32;
        }
        if let Some(n) = shot.num("vanish") {
            mini.marbles.vanish = n != 0.0;
        }
        if let Some(n) = shot.num("slope") {
            mini.marbles.ramped = n != 0.0;
        }
        if let Some(n) = shot.num("alley") {
            mini.marbles.lane = n != 0.0;
        }
        if let Some(n) = shot.num("sided") {
            mini.marbles.sided = n != 0.0;
        }
        if let Some(n) = shot.num("turrets") {
            (mini.marbles.turrets, mini.marbles.turret_count) = (n > 0.0, (n as u32).max(1));
        }
        if let Some(n) = shot.num("intro") {
            mini.intro = n != 0.0;
        }
        if let Some(n) = shot.num("fragments") {
            mini.crates.fragments = n != 0.0;
        }
        if let Some(v) = shot.get("design") {
            match crate::demolition::Design::named(v) {
                Some(d) => mini.demolition = d,
                None => warn!("design: no such building as {v}"),
            }
        }
        // (One of Chopsticks' survival games, by its name's start.)
        if let Some(v) = shot.get("survival") {
            match crate::minigames::Preset::ALL.into_iter().find(|p| p.name().to_lowercase().replace("the ", "").starts_with(&v.to_lowercase())) {
                Some(p) => mini.chopsticks = p.settings(),
                None => warn!("survival: no such game as {v}"),
            }
        }
    }
    let m = &mut *mode;
    for (key, value) in [("hold", &mut m.hold), ("respawnafter", &mut m.respawn_after), ("vehiclesafter", &mut m.vehicles_after)] {
        if let Some(n) = shot.num(key) {
            *value = n;
        }
    }
    for (key, value) in [("reverse", &mut m.reverse), ("respawn", &mut m.respawn)] {
        if let Some(n) = shot.num(key) {
            *value = n != 0.0;
        }
    }
    if let Some(v) = shot.get("unitweapons") {
        let named: Vec<Weapon> = v.split(',').filter_map(Weapon::named).collect();
        mode.weapons = crate::enemies::ARMS.map(|(weapon, _)| named.contains(&weapon));
    }
    if let Some(n) = shot.num("alert") {
        enemy_settings.alert = n;
    }
    for pair in shot.get("rapier").unwrap_or("").split(',') {
        let Some((name, value)) = pair.split_once(':') else { continue };
        if !value.parse().is_ok_and(|v| physics.set(name, v)) {
            warn!("rapier: no setting {name} to set to {value}");
        }
    }
    // (Any count given: there are enemies, as many as it says.)
    if shot.get("creatures") == Some("0") {
        enemy_settings.count = [0; Species::COUNT];
        enemy_settings.generate_enemies = true;
    }
    for species in Species::ALL {
        if let Some(n) = shot.num(&species.plural().to_lowercase()) {
            enemy_settings.count[species as usize] = n as u32;
            enemy_settings.generate_enemies = true;
        }
    }
    if let Some(v) = shot.get("enemies") {
        enemy_settings.generate_enemies = v != "0";
    }
    if let Some(v) = shot.get("neutrals") {
        enemy_settings.generate_neutrals = v != "0";
    }
    if let Some(n) = shot.num("armed") {
        enemy_settings.armed = n;
    }
    if let Some(n) = shot.num("toughness") {
        enemy_settings.toughness = n;
    }
    if let Some(n) = shot.num("drive") {
        enemy_settings.drive = n != 0.0;
    }
    if let Some(n) = shot.num("creaturefall") {
        enemy_settings.fall_damage = n != 0.0;
    }
    let breaks = &mut *player_settings;
    for (key, on) in [("destruction", &mut breaks.destruction), ("breakground", &mut breaks.break_ground), ("breakbuilt", &mut breaks.break_built), ("collapse", &mut breaks.collapse)] {
        if let Some(n) = shot.num(key) {
            *on = n != 0.0;
        }
    }
    if let Some(n) = shot.num("crater") {
        player_settings.crater = n;
    }
    if let Some(n) = shot.num("friendlyfire") {
        player_settings.friendly_fire = n != 0.0;
    }
    if let Some(v) = shot.get("oob") {
        match crate::OutOfBounds::named(v) {
            Some(oob) => player_settings.out_of_bounds = oob,
            None => warn!("oob={v}: not warp, kill or nothing"),
        }
    }
    if let Some(v) = shot.get("spawn") {
        spawn.chosen = spawnable(v);
    }
    if let Some(n) = shot.num("ammo") {
        player_settings.unlimited_ammo = n == 0.0;
    }
    if let Some(n) = shot.num("health") {
        player_settings.health = n;
    }
    if let Some(n) = shot.num("pickups") {
        player_settings.pickups = n as u32;
    }
    if shot.get("gears") == Some("manual") {
        player_settings.manual_gears = true;
    }
    if let Some(n) = shot.num("indicators") {
        player_settings.auto_indicators = n != 0.0;
    }
    if let Some(n) = shot.num("viewsway") {
        player_settings.view_sway = n != 0.0;
    }
    if let Some(n) = shot.num("holdlook") {
        (player_settings.hold_look, player_settings.hold_look_on_foot) = (n != 0.0, n >= 2.0);
    }
    if let Some(n) = shot.num("turnease") {
        player_settings.turn_ease = n.max(0.0);
    }
    if let Some(n) = shot.num("warpease") {
        player_settings.warp_ease = n.max(0.0);
    }
    if let Some(n) = shot.num("stepheight") {
        player_settings.step_height = n.max(0.0);
    }
    if let Some(n) = shot.num("maxslope") {
        player_settings.max_slope = n;
    }
    // The ball and chain cannon.
    if let Some(n) = shot.num("ballsize") {
        player_settings.chain_ball = n;
    }
    if let Some(n) = shot.num("chainlength") {
        player_settings.chain_length = n;
    }
    if let Some(n) = shot.num("retract") {
        player_settings.chain_reel = n;
    }
    match shot.get("retractway") {
        Some("one" | "toball") => player_settings.chain_retract = crate::chain::Retract::ToBall,
        Some("ball" | "toyou") => player_settings.chain_retract = crate::chain::Retract::ToYou,
        Some("both") => player_settings.chain_retract = crate::chain::Retract::Both,
        Some(v) => warn!("retractway={v}: not one, ball or both"),
        None => {}
    }
    if let Some(v) = shot.get("shoulder") {
        match crate::player::Shoulder::named(v) {
            Some(shoulder) => player_settings.shoulder = shoulder,
            None => warn!("shoulder={v}: not behind, right or left"),
        }
    }
    match shot.get("seats") {
        Some("nearest") => player_settings.seat_pick = vehicles::SeatPick::Nearest,
        Some("aimed") => player_settings.seat_pick = vehicles::SeatPick::Aimed,
        _ => {}
    }
    match shot.get("side") {
        Some("ally") => spawn.side = Side::Ally,
        Some("none") => spawn.side = Side::None,
        _ => {}
    }
    if let Some(v) = shot.get("carry") {
        spawn.weapon = Weapon::named(v).unwrap_or(Weapon::Empty);
    }
    if let Some(v) = shot.get("filter") {
        spawn.filter = v.to_string();
    }
    if let Some(n) = shot.num("segments") {
        spawn.length = n as usize;
    }
    // (Stalkers: the spawn menu's and the world's alike.)
    if let Some(plan) = shot.get("body").and_then(|v| enemies::Plan::ALL.into_iter().find(|p| p.name().to_lowercase().starts_with(&v.to_lowercase()))) {
        (spawn.body, enemy_settings.stalker_plan) = (plan, plan);
    }
    if let Some(n) = shot.num("legspan") {
        (spawn.leg_span, enemy_settings.stalker_span) = (n, n);
    }
    if let Some(n) = shot.num("many") {
        spawn.count = n as u32;
    }
    if let Some(v) = shot.get("stuff") {
        spawn.stuff = Stuff::ALL.into_iter().find(|s| s.name().eq_ignore_ascii_case(v)).unwrap_or(Stuff::Wood);
    }
    if let Some(v) = shot.get("psize") {
        let n: Vec<f32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
        if n.len() == 3 {
            spawn.size = Vec3::new(n[0], n[1], n[2]);
        }
    }
    if let Some(n) = shot.num("radius") {
        spawn.radius = n;
    }
    if let Some(n) = shot.num("long") {
        spawn.long = n;
    }
    // The structures, the pieces of the world and the terrain tools.
    let spawn = &mut *spawn;
    if let Some(hole) = shot.get("hole").and_then(|v| crate::spawn::Hole::ALL.into_iter().find(|h| h.name().to_lowercase() == v)) {
        spawn.hole = hole;
    }
    if let Some(size) = shot.get("opening") {
        let sides: Vec<f32> = size.split('x').filter_map(|v| v.parse().ok()).collect();
        match sides[..] {
            [w, h, d] => spawn.opening = Vec3::new(w, h, d),
            _ => warn!("opening={size}: not WxHxD"),
        }
    }
    if let Some(n) = shot.num("through") {
        spawn.through = n != 0.0;
    }
    for (key, value) in [("swide", &mut spawn.wide), ("shigh", &mut spawn.high), ("smany", &mut spawn.many)] {
        if let Some(n) = shot.num(key) {
            *value = n as u32;
        }
    }
    for (key, value) in [("sblock", &mut spawn.block), ("deck", &mut spawn.deck), ("thick", &mut spawn.thick), ("lift", &mut spawn.lift), ("brush", &mut spawn.brush), ("strength", &mut spawn.strength)] {
        if let Some(n) = shot.num(key) {
            *value = n;
        }
    }
    if let Some(v) = shot.get("mat") {
        use crate::procedural::additions::{MATS, mat_name};
        spawn.mat = MATS.into_iter().find(|m| mat_name(*m).eq_ignore_ascii_case(v)).unwrap_or(spawn.mat);
    }
    if let Some(v) = shot.get("span") {
        let n: Vec<f32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
        if n.len() == 3 {
            spawn.span = Vec3::new(n[0], n[1], n[2]);
        }
    }
    if let Some(n) = shot.num("snap") {
        spawn.snap = n != 0.0;
    }
    if let Some(n) = shot.num("magnet") {
        spawn.magnet = n != 0.0;
    }
    if let Some(n) = shot.num("turned") {
        spawn.turn = n.to_radians();
    }
    if let Some(n) = shot.num("drag") {
        spawn.drag = n != 0.0;
    }
    // The warp tool's options: as `warp=`'s pairs are made.
    if let Some((w, l)) = shot.get("warpsize").and_then(|s| s.split_once(','))
        && let (Ok(w), Ok(l)) = (w.parse(), l.parse())
    {
        spawn.pair.size = Vec2::new(w, l);
    }
    if let Some(v) = shot.get("warpway") {
        spawn.pair.two_way = v != "one";
    }
    for (key, value) in [("warpframe", &mut spawn.pair.frame), ("warpfalls", &mut spawn.pair.falls), ("warpflat", &mut spawn.lay_flat)] {
        if let Some(n) = shot.num(key) {
            *value = n != 0.0;
        }
    }
    if let Some(look) = shot.get("picker").and_then(crate::spawn::Look::named) {
        player_settings.spawn_look = look;
    }
    // (The page of what's picked, unless one's asked for.)
    spawn.page = shot.get("page").and_then(SpawnPage::named).unwrap_or(SpawnPage::of(spawn.chosen));
    if let Some(v) = shot.get("gun") {
        player_settings.weapon = if v == "1" { Weapon::Gun } else { Weapon::Empty };
    }
    if let Some(v) = shot.get("weapons") {
        // all, or a list: those carried (and nothing else), in that order.
        player_settings.carried = match v {
            "all" => Weapon::ALL.into_iter().skip(1).collect(),
            _ => v.split(',').filter_map(Weapon::named).filter(|w| *w != Weapon::Empty).collect(),
        };
        player_settings.carried.dedup();
    }
    if let Some(v) = shot.get("weapon") {
        let weapon = Weapon::named(v).unwrap_or(Weapon::Gun);
        player_settings.weapon = weapon;
        player_settings.give(weapon);
    }
    if let Some(v) = shot.get("gravity") {
        // unlimited, or REACH,STRENGTH (either may be "inf").
        let mut parts = v.split(',');
        let (reach, strength) = if v == "unlimited" { (Some("inf"), Some("inf")) } else { (parts.next(), parts.next()) };
        match reach {
            Some("inf") => player_settings.gravity_unlimited_reach = true,
            Some(r) => player_settings.gravity_reach = r.parse().unwrap_or(20.0),
            None => {}
        }
        match strength {
            Some("inf") => player_settings.gravity_unlimited_strength = true,
            Some(m) => player_settings.gravity_strength = m.parse().unwrap_or(150.0),
            None => {}
        }
    }
    if let Some(v) = shot.get("steer") {
        player_settings.steer_by_camera = v == "camera";
    }
    if let Some(n) = shot.num("grip") {
        player_settings.handling.grip = n;
    }
    if let Some(n) = shot.num("fade") {
        player_settings.handling.fade = n;
    }
    if let Some(n) = shot.num("time") {
        player_settings.time_of_day = n;
    }
    if let Some(n) = shot.num("day") {
        (player_settings.day_cycle, player_settings.day_length) = (true, n);
    }
    if let Some(v) = shot.get("ragdolls") {
        player_settings.ragdolls = v != "0";
    }
    if let Some(v) = shot.get("wireframe") {
        player_settings.show_wireframe = v == "1";
    }
    if let Some(v) = shot.get("hitboxes") {
        player_settings.show_hitboxes = v == "1";
    }
    if let Some(v) = shot.get("nav") {
        player_settings.show_nav = v == "1";
    }
    if let Some(v) = shot.get("dash") {
        // (A mode turns it on, going that way; off turns it off.)
        player_settings.dash = v != "off";
        player_settings.dash_mode = DashMode::named(v).unwrap_or_default();
    }
    if let Some(v) = shot.get("guide") {
        player_settings.javelin_guide = v == "1";
    }
    if let Some(v) = shot.num("ride") {
        player_settings.ride_accel = v;
    }
    if let Some(v) = shot.get("board") {
        player_settings.surfboard = v == "1";
    }
    if let Some(v) = shot.get("glider") {
        player_settings.glider = v == "1";
    }
    if let Some(v) = shot.get("shadows") {
        player_settings.shadows = v == "1";
    }
    if let Some(n) = shot.num("lights") {
        player_settings.interior_lights = n;
    }
    if let Some(v) = shot.get("lampshadows") {
        player_settings.lamp_shadows = v == "1";
    }
    if let Some(v) = shot.get("dark") {
        player_settings.pitch_dark = v == "1";
    }
    // The sky: one made up ready (by the start of its name), then
    // whatever's said of it besides.
    if let Some(preset) = shot.get("sky").and_then(|v| crate::sky::SkyPreset::ALL.into_iter().find(|p| p.name().to_lowercase().replace(' ', "").starts_with(&v.to_lowercase()))) {
        player_settings.sky = preset.settings();
    }
    let sky = &mut player_settings.sky;
    for (key, value) in [("clouds", &mut sky.clouds), ("wind", &mut sky.wind), ("cloudheight", &mut sky.cloud_height), ("skydepth", &mut sky.depth), ("noon", &mut sky.noon), ("sunrise", &mut sky.sunrise), ("sunlight", &mut sky.sunlight), ("moonlight", &mut sky.moonlight), ("skylight", &mut sky.skylight), ("sunsize", &mut sky.sun_size), ("moonsize", &mut sky.moon_size), ("starsize", &mut sky.star_size)] {
        if let Some(n) = shot.num(key) {
            *value = n;
        }
    }
    if let Some(n) = shot.num("stars") {
        sky.stars = n as u32;
    }
    if let Some(shape) = shot.get("starshape").and_then(|v| crate::sky::StarShape::ALL.into_iter().find(|s| s.name().to_lowercase().starts_with(&v.to_lowercase()))) {
        sky.star_shape = shape;
    }
    // (A colour: R,G,B, each 0 to 1.)
    if let Some(v) = shot.get("cloudcolor") {
        let parts: Vec<f32> = v.split(',').filter_map(|c| c.parse().ok()).collect();
        if let [r, g, b] = parts[..] {
            sky.cloud_color = [r, g, b];
        }
    }
    if let Some((start, end)) = shot.get("fog").and_then(|v| v.split_once(','))
        && let (Ok(start), Ok(end)) = (start.parse(), end.parse())
    {
        (player_settings.fog_override, player_settings.fog_start, player_settings.fog_end) = (true, start, end);
    }
    if shot.get("novsync") == Some("1") {
        for mut w in &mut windows {
            w.present_mode = bevy::window::PresentMode::AutoNoVsync;
        }
    }
    if let Some(v) = shot.get("dim") {
        s.dim = if v == "3" { Dim::Three } else { Dim::Two };
    }
    if let Some(i) = shot.num("shape") {
        match s.dim {
            Dim::Two => s.tiling = Tiling::ALL[i as usize % Tiling::ALL.len()],
            Dim::Three => {
                let all = Honeycomb::all();
                s.honeycomb = all[i as usize % all.len()];
            }
        }
    }
    if let Some(v) = shot.get("size") {
        let n: Vec<u32> = v.split('x').filter_map(|x| x.parse().ok()).collect();
        match n.as_slice() {
            [w, d] => s.size_2d = [*w, *d],
            [w, l, d] => s.size_3d = [*w, *l, *d],
            _ => {}
        }
    }
    if let Some(v) = shot.num("seed") {
        s.seed = v as u64;
    }
    if let Some(i) = shot.num("orient") {
        s.orientation = Orientation::ALL[i as usize % 3];
    }
    if let Some(i) = shot.num("alg") {
        s.algorithm = Algorithm::ALL[i as usize % Algorithm::ALL.len()];
    }
    if let Some(v) = shot.num("braid") {
        s.braid = v;
    }
    if let Some(v) = shot.num("wall") {
        s.wall_fraction = v;
    }
    if let Some(v) = shot.num("cell") {
        s.cell_size_2d = v;
        s.cell_size_3d = v;
    }
    if let Some(v) = shot.get("ceiling") {
        s.ceiling = v == "1";
    }
    if let Some(v) = shot.get("path") {
        game.show_path = v == "1";
    }
    if let Some(v) = shot.get("vehicles") {
        s.procedural.vehicles = v == "1";
    }
    if let Some(world) = shot.get("world") {
        s.category = Category::Procedural;
        s.procedural.kind = match world {
            "terrain" => Kind::Terrain,
            "city" => Kind::City,
            "megastructure" => Kind::Megastructure,
            "course" => Kind::Course,
            "surf" => Kind::Surf,
            "staircase" | "stairs" => Kind::Staircase,
            "columns" => Kind::Columns,
            "mountain" => Kind::Mountain,
            "waves" => Kind::Waves,
            "canyon" => Kind::Canyon,
            "caves" => Kind::Caves,
            "castle" => Kind::Castle,
            "skate" | "skatepark" => Kind::Skate,
            "planetoids" | "planets" => Kind::Planetoids,
            "flat" => Kind::Flat,
            "towers" => Kind::Towers,
            "proving" => Kind::Proving,
            _ => Kind::Islands,
        };
        if let Some(preset) = world.strip_prefix("preset:") {
            s.category = Category::Preset;
            s.preset = match preset {
                "city" => crate::procedural::Preset::City,
                "tutorial" => crate::procedural::Preset::Tutorial,
                _ => crate::procedural::Preset::Valley,
            };
        }
        if world == "descent" {
            s.procedural.islands.layout = IslandLayout::Descent;
        }
    }
    if let Some(v) = shot.get("material") {
        s.procedural.towers.stuff = Stuff::ALL.into_iter().find(|k| k.name().eq_ignore_ascii_case(v));
    }
    if let Some(v) = shot.get("walls") {
        s.procedural.towers.walls = v == "1";
    }
    if let Some(surface) = shot.get("surface").and_then(crate::procedural::Surface::named) {
        s.procedural.flat.surface = surface;
    }
    if let Some(biome) = shot.get("biome").and_then(crate::procedural::Biome::named) {
        s.procedural.terrain.biome = biome;
    }
    if let Some(shell) = shot.get("shell").and_then(crate::procedural::Shell::named) {
        s.procedural.planetoids.shell = shell;
    }
    if let Some(v) = shot.get("pattern") {
        let found = StairPattern::ALL.into_iter().find(|p| p.name().to_lowercase().split(' ').any(|w| w.starts_with(&v.to_lowercase())));
        s.procedural.stairs.pattern = found.unwrap_or_default();
    }
    if let Some(v) = shot.get("blocks") {
        // ("staggered": square ones, staggered.)
        let staggered = v.to_lowercase().starts_with("stag");
        let found = BlockShape::ALL.into_iter().find(|k| k.name().to_lowercase().starts_with(&v.to_lowercase()));
        s.procedural.stairs.shape = found.unwrap_or_default();
        s.procedural.stairs.staggered = staggered;
        s.procedural.columns.shape = found.unwrap_or_default();
    }
    let pick = |i: f32, n: usize| i as usize % n;
    let ps = &mut s.procedural;
    let (isl, ter, city, mega) = (&mut ps.islands, &mut ps.terrain, &mut ps.city, &mut ps.mega);
    let (towers, proving, stairs, columns, mountain) = (&mut ps.towers, &mut ps.proving, &mut ps.stairs, &mut ps.columns, &mut ps.mountain);
    let (waves, canyon, caves, castle, skate) = (&mut ps.waves, &mut ps.canyon, &mut ps.caves, &mut ps.castle, &mut ps.skate);
    let (planets, flat) = (&mut ps.planetoids, &mut ps.flat);
    for (key, value) in &shot.preset {
        let Ok(v) = value.parse::<f32>() else { continue };
        match key.as_str() {
            "count" => isl.count = v as u32,
            "shapes" => isl.shape = IslandShape::ALL[pick(v, IslandShape::ALL.len())],
            "paths" => isl.path = PathStyle::ALL[pick(v, PathStyle::ALL.len())],
            "gap" => {
                isl.gap = v;
                columns.gap = v;
                planets.gap = v;
            }
            "planetoids" => planets.count = v as u32,
            "planetsize" => planets.size = v,
            "variety" => planets.variety = v,
            "geometric" => planets.shapes = v,
            "bumps" => planets.bumps = v,
            "shellradius" => planets.shell_radius = v,
            "shelllength" => planets.shell_length = v,
            "shelldepth" => planets.shell_depth = v,
            "shellbumps" => planets.shell_bumps = v,
            "pillars" => columns.count = v as u32,
            "narrowest" => columns.narrowest = v,
            "widest" => columns.widest = v,
            "vary" => columns.vary = v,
            "depth" => {
                columns.depth = v;
                canyon.depth = v;
            }
            "floor" => canyon.width = v,
            "winding" => canyon.winding = v,
            "branches" => canyon.branches = v as u32,
            "bridges" => {
                canyon.bridges = v as u32;
                planets.bridges = v != 0.0;
            }
            "stream" => canyon.stream = v != 0.0,
            "chambers" => caves.chambers = v as u32,
            "chamber" => caves.size = v,
            "tunnels" => caves.tunnels = v,
            "descent" => caves.descent = v,
            "loops" => caves.loops = v,
            "flood" => caves.water = v,
            "formations" => caves.formations = v,
            "crystals" => caves.crystals = v,
            "sides" => castle.sides = v as u32,
            "ramparts" => castle.walls = v,
            "round" => castle.round = v != 0.0,
            "keep" => castle.keep = v as u32,
            "moat" => castle.moat = v != 0.0,
            "ward" => castle.ward = v,
            "along" => flat.length = v,
            "walled" => flat.walls = v != 0.0,
            "roofed" => flat.ceiling = v != 0.0,
            "headroom" => flat.height = v,
            "ceilinglamps" => flat.lamps = v != 0.0,
            "lampsapart" => flat.spacing = v,
            "ramps" => skate.height = v,
            "bowls" => skate.bowls = v as u32,
            "obstacles" => skate.obstacles = v,
            "rails" => skate.rails = v,
            "posts" => skate.lamps = v != 0.0,
            "ground" => columns.ground = v,
            "rise" => isl.rise = v,
            "width" => isl.width = v,
            "style" => ter.style = TerrainStyle::ALL[pick(v, TerrainStyle::ALL.len())],
            "height" => {
                ter.height = v;
                isl.height = v;
                mountain.height = v;
            }
            "steepness" => mountain.steepness = v,
            "friendly" => mountain.friendliness = v,
            "water" => ter.water = v,
            "trees" => {
                ter.trees = v;
                isl.trees = v;
                mountain.trees = v;
                canyon.trees = v;
                castle.trees = v;
                planets.trees = v;
            }
            "extent" => {
                ter.size = v;
                city.size = v;
                waves.extent = v;
                canyon.size = v;
                castle.size = v;
                skate.size = v;
            }
            "amplitude" => waves.amplitude = v,
            "wavelength" => waves.wavelength = v,
            "wavespeed" => waves.speed = v,
            "trains" => waves.trains = v as u32,
            "gridcell" => waves.cell = v,
            "dynamic" => waves.dynamic = v != 0.0,
            "layout" => city.layout = CityLayout::ALL[pick(v, CityLayout::ALL.len())],
            "block" => city.block = v,
            "over" => city.overpasses = v as u32,
            "under" => city.underpasses = v as u32,
            "tall" => city.height = v,
            "floors" => mega.floors = v as u32,
            "across" => {
                mega.across = v as u32;
                stairs.across = v as u32;
                flat.width = v;
                // (As long as it's wide, unless it says.)
                if shot.get("long").is_none() {
                    stairs.long = v as u32;
                }
            }
            "long" => stairs.long = v as u32,
            "blockwidth" => stairs.width = v,
            "step" => stairs.step = v,
            "high" => stairs.high = v as u32,
            "reverse" => stairs.reverse = v != 0.0,
            "deep" => mega.deep = v as u32,
            "parkour" => mega.parkour = v,
            "towers" => towers.count = v as u32,
            "towerheight" => towers.height = v,
            "brick" => towers.brick = v,
            "heap" => proving.heap = v as u32,
            "drop" => proving.drop = v,
            "rows" => proving.rows = v as u32,
            "dominoes" => proving.dominoes = v as u32,
            _ => {}
        }
    }
    game.models = shot.get("models") != Some("0");
    player.third_person = shot.get("third") == Some("1");
    game.spawn_menu = matches!(shot.get("spawnmenu"), Some("1" | "aside"));
    game.spawn_aside = shot.get("spawnmenu") == Some("aside");
    player.mode = match shot.get("mode") {
        Some("fly") => MoveMode::Fly,
        Some("noclip") => MoveMode::Noclip,
        _ => MoveMode::Walk,
    };
    game.menu_open = shot.get("menu") == Some("1");
    if let Some(tab) = shot.get("tab").and_then(MenuTab::named) {
        game.menu_tab = tab;
    }
    shot.menu = game.menu_open;
}

/// The spawn menu's item called `name` (box:NAME for ammunition or health:
/// rockets alone is the launcher; a name of several words with underscores
/// for its spaces, or run together); a cube, if nothing is.
fn spawnable(name: &str) -> Spawnable {
    let (boxed, name) = name.strip_prefix("box:").map_or((false, name), |v| (true, v));
    let plain = |name: &str| name.replace([' ', '_'], "").to_lowercase();
    let found = |k: &Spawnable| plain(k.name()) == plain(name) && (!boxed || k.loot().is_some_and(|l| !matches!(l, Loot::Weapon(_))));
    Spawnable::ALL.into_iter().find(found).unwrap_or(Spawnable::Cube)
}

fn key_code(name: &str) -> Option<KeyCode> {
    Some(match name {
        "N" => KeyCode::KeyN,
        "F" => KeyCode::KeyF,
        "H" => KeyCode::KeyH,
        "B" => KeyCode::KeyB,
        "R" => KeyCode::KeyR,
        "Q" => KeyCode::KeyQ,
        "M" => KeyCode::KeyM,
        "V" => KeyCode::KeyV,
        "W" => KeyCode::KeyW,
        "A" => KeyCode::KeyA,
        "S" => KeyCode::KeyS,
        "D" => KeyCode::KeyD,
        "Shift" => KeyCode::ShiftLeft,
        "Ctrl" => KeyCode::ControlLeft,
        "Space" => KeyCode::Space,
        "Esc" => KeyCode::Escape,
        "1" => KeyCode::Digit1,
        "2" => KeyCode::Digit2,
        "3" => KeyCode::Digit3,
        "4" => KeyCode::Digit4,
        "5" => KeyCode::Digit5,
        "6" => KeyCode::Digit6,
        "7" => KeyCode::Digit7,
        "8" => KeyCode::Digit8,
        "9" => KeyCode::Digit9,
        "E" => KeyCode::KeyE,
        "P" => KeyCode::KeyP,
        "C" => KeyCode::KeyC,
        "T" => KeyCode::KeyT,
        "G" => KeyCode::KeyG,
        "X" => KeyCode::KeyX,
        "Z" => KeyCode::KeyZ,
        "K" => KeyCode::KeyK,
        "L" => KeyCode::KeyL,
        "I" => KeyCode::KeyI,
        "J" => KeyCode::KeyJ,
        "O" => KeyCode::KeyO,
        "0" => KeyCode::Digit0,
        "-" => KeyCode::Minus,
        "=" => KeyCode::Equal,
        "Backspace" => KeyCode::Backspace,
        "Backslash" => KeyCode::Backslash,
        "BracketRight" => KeyCode::BracketRight,
        "BracketLeft" => KeyCode::BracketLeft,
        "Y" => KeyCode::KeyY,
        "U" => KeyCode::KeyU,
        "F5" => KeyCode::F5,
        _ => return None,
    })
}

/// Fire is the left mouse button, Right the right one.
fn mouse_button(name: &str) -> Option<MouseButton> {
    match name {
        "Fire" => Some(MouseButton::Left),
        "Right" => Some(MouseButton::Right),
        "Middle" => Some(MouseButton::Middle),
        _ => None,
    }
}

fn hold_keys(
    mut shot: ResMut<Shot>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    (mut scroll, mut motion): (ResMut<AccumulatedMouseScroll>, ResMut<AccumulatedMouseMotion>),
) {
    // walk=SECONDS holds W; hold=KEY@FROM-TO,... holds keys (and mouse
    // buttons) from one frame until another.
    let (mut held, mut held_buttons) = (Vec::new(), Vec::new());
    if shot.walk_frames > 0 {
        held.push(KeyCode::KeyW);
    }
    let (mut managed, mut managed_buttons) = (vec![KeyCode::KeyW], Vec::new());
    for hold in shot.get("hold").unwrap_or("").split(',') {
        let Some((key, span)) = hold.split_once('@') else { continue };
        let Some((from, to)) = span.split_once('-') else { continue };
        let (Ok(from), Ok(to)) = (from.parse::<u32>(), to.parse::<u32>()) else { continue };
        let on = (from..to).contains(&(shot.frame + 1));
        if let Some(button) = mouse_button(key) {
            managed_buttons.push(button);
            if on {
                held_buttons.push(button);
            }
        } else if let Some(code) = key_code(key) {
            managed.push(code);
            if on {
                held.push(code);
            }
        }
    }
    for code in managed {
        if held.contains(&code) {
            if !keys.pressed(code) {
                keys.press(code);
            }
        } else if keys.pressed(code) {
            keys.release(code);
        }
    }
    for button in managed_buttons {
        if held_buttons.contains(&button) {
            if !mouse.pressed(button) {
                mouse.press(button);
            }
        } else if mouse.pressed(button) {
            mouse.release(button);
        }
    }
    // wheel=STEPS@FRAME,...: scroll the wheel (down for positive).
    for turn in shot.get("wheel").unwrap_or("").split(',') {
        let Some((steps, frame)) = turn.split_once('@') else { continue };
        let (Ok(steps), Ok(frame)) = (steps.parse::<f32>(), frame.parse::<u32>()) else { continue };
        if shot.frame + 1 == frame {
            scroll.unit = MouseScrollUnit::Line;
            scroll.delta.y -= steps;
        }
    }
    // mouse=DX,DY@FROM-TO;...: the mouse moved so far each frame.
    for moved in shot.get("mouse").unwrap_or("").split(';') {
        let Some((by, span)) = moved.split_once('@') else { continue };
        let (Some((dx, dy)), Some((from, to))) = (by.split_once(','), span.split_once('-')) else { continue };
        let (Ok(dx), Ok(dy), Ok(from), Ok(to)) = (dx.parse::<f32>(), dy.parse::<f32>(), from.parse::<u32>(), to.parse::<u32>()) else { continue };
        if (from..to).contains(&(shot.frame + 1)) {
            motion.delta += Vec2::new(dx, dy);
        }
    }
    // press=KEY@FRAME,KEY@FRAME: tap keys on given frames.
    let mut toggled = false;
    for tap in shot.get("press").unwrap_or("").split(',') {
        let Some((key, frame)) = tap.split_once('@') else { continue };
        let Ok(frame) = frame.parse::<u32>() else { continue };
        let (down, up) = (shot.frame + 1 == frame, shot.frame == frame);
        if let Some(button) = mouse_button(key) {
            if down {
                mouse.press(button);
            } else if up {
                mouse.release(button);
            }
            continue;
        }
        let Some(code) = key_code(key) else { continue };
        if down {
            keys.press(code);
            toggled ^= code == KeyCode::Escape;
        } else if up {
            keys.release(code);
        }
    }
    shot.menu ^= toggled;
}

/// Where a picture's saved: the run's file, with the onlooking camera's name
/// put in if it's one of theirs, and the frame if there are several.
fn picture_path(path: &str, cam: Option<&str>, frame: Option<u32>) -> String {
    let (stem, ext) = path.rsplit_once('.').unwrap_or((path, "png"));
    let cam = cam.map_or(String::new(), |c| format!("_{c}"));
    let frame = frame.map_or(String::new(), |f| format!("_{f}"));
    format!("{stem}{cam}{frame}.{ext}")
}

/// How the living creatures on foot (not flying, lying limp, carried, nor
/// in a vehicle) stand: the most any is off the ground (its body's middle
/// over what's under it along its up, less how high it stands; a
/// centipede's head, off what it crawls on), which of them are more than
/// 2 m off it (none under it within 10 m: off it by that), and the most
/// any on the ground is turned from the way up where it is (degrees).
fn off_ground(creatures: &Query<&Creature>, world: &mut CollisionWorld) -> String {
    let (mut most, mut aloft, mut tilted) = (0.0f32, Vec::new(), 0.0f32);
    for b in creatures.iter().map(|c| &c.brain).filter(|b| b.alive() && !b.limp && b.carried.is_none() && !b.in_vehicle()) {
        if b.body.mode == MoveMode::Fly {
            continue;
        }
        let (from, up, stands) = match b.species {
            Species::Centipede => (b.segments.first().map_or(b.body.pos, |s| s.pos), b.up, enemies::SEGMENT),
            Species::Stalker => (b.body.pos, b.up, HALF + RADIUS),
            _ => (b.body.pos, b.body.up(), HALF + RADIUS),
        };
        let off = world.ray(from, from - up * 10.0).map_or(10.0, |hit| hit.t * 10.0) - stands;
        most = most.max(off);
        if off > 2.0 {
            aloft.push(format!("{:?}{}", b.species, if b.body.grounded { "" } else { " (in the air)" }));
        }
        if b.body.grounded && !b.species.crawls() {
            tilted = tilted.max(b.body.up().angle_between(world.pull.up(b.body.pos)).to_degrees());
        }
    }
    format!("{most:.2} m off at most, aloft {aloft:?}, tilted {tilted:.1}° at most")
}

/// The living creatures: side, species, segments (of a centipede), weapon
/// and ! if hunting, for each, allies first.
fn census(creatures: &Query<&Creature>) -> Vec<String> {
    let mut all: Vec<String> = creatures
        .iter()
        .filter(|c| c.brain.alive())
        .map(|c| {
            let b = &c.brain;
            let len = if b.species == Species::Centipede { format!("{}", b.segments.len()) } else { String::new() };
            let weapon = if b.armed() { format!("+{:?}", b.weapon) } else { String::new() };
            let hunting = if b.hunting() { "!" } else { "" };
            let hunting = if b.blow.is_some() { format!("{hunting}^") } else { hunting.to_string() };
            // What it's up to, if anything of its own (~Charge, ~Shell...).
            let act = match b.act {
                enemies::Act::Usual => String::new(),
                act => format!("~{}", format!("{act:?}").split('(').next().unwrap_or("")),
            };
            // In a vehicle driving it (@) or riding along (&), on its way
            // to one (>, or >& to ride along).
            let car = match (b.in_vehicle(), b.mount.is_some(), b.passenger) {
                (true, _, false) => "@",
                (true, _, true) => "&",
                (false, true, false) => ">",
                (false, true, true) => ">&",
                (false, false, _) => "",
            };
            // Through a warp: seeing what it's after (%), going (=).
            let warp = format!("{}{}", if b.sees_through_warp() { "%" } else { "" }, if b.routed_through_warp() { "=" } else { "" });
            // (Hurt: the share of its health it has left.)
            let left = b.segments.iter().map(|s| s.health).fold(b.health, f32::min) / b.full.max(1e-3);
            let hurt = if left < 0.995 { format!(" {:.0}%", left * 100.0) } else { String::new() };
            format!("{:?}{:?}{len}{weapon}{hunting}{act}{car}{warp}{hurt}", b.side, b.species)
        })
        .collect();
    all.sort();
    all
}

/// Where the living creatures are (their middles), each with % if it sees
/// what it's after through a warp and = if its way goes through one.
fn ways(creatures: &Query<&Creature>) -> String {
    let each = creatures.iter().filter(|c| c.brain.alive()).map(|c| {
        let b = &c.brain;
        let p = b.body.pos;
        format!("{:?} ({:.1}, {:.1}, {:.1}){}{}", b.species, p.x, p.y, p.z, if b.sees_through_warp() { "%" } else { "" }, if b.routed_through_warp() { "=" } else { "" })
    });
    each.collect::<Vec<_>>().join(", ")
}

/// The height of the ground at `to` (across) as it'd be walked to from
/// `from` (a point at the feet): followed along the way in steps, up rises
/// and down drops of a few metres, never up onto what's overhead (a
/// ceiling, the storey above). None: no ground anywhere on the way.
fn ground_toward(world: &mut CollisionWorld, from: Vec3, to: Vec2) -> Option<f32> {
    // (Each step looks from a metre above where the ground was to 6 m
    // below it.)
    const STEP: f32 = 0.5;
    let start = Vec2::new(from.x, from.z);
    let steps = ((to - start).length() / STEP).ceil().max(1.0) as usize;
    let (mut height, mut found) = (from.y, false);
    for k in 1..=steps {
        let q = start.lerp(to, k as f32 / steps as f32);
        let (top, bottom) = (Vec3::new(q.x, height + 1.0, q.y), Vec3::new(q.x, height - 6.0, q.y));
        if let Some((t, _)) = world.raycast_static(top, bottom) {
            height = top.y - 7.0 * t;
            found = true;
        }
    }
    found.then_some(height)
}

fn look_at(player: &mut Player, target: Vec3) {
    // (Turned and tipped in the view's own frame.)
    let d = (target - player.eye()).normalize();
    let frame = player.view_frame();
    player.yaw = crate::player::yaw_in(frame, d);
    player.pitch = if frame.level() { d.y.asin() } else { frame.rise(d).clamp(-1.0, 1.0).asin() };
}

/// Where things are (for the log's `things`).
type Places<'w, 's> = Query<'w, 's, &'static Transform, Without<Camera>>;

/// What the things `ahead` puts down are made with, once it's loaded.
/// How the world's being played.
type Games<'w> = (Res<'w, crate::modes::Match>, Res<'w, crate::minigames::Play>, Res<'w, crate::tutorial::Lessons>);
type Makings<'w> = (Option<Res<'w, PropAssets>>, Option<Res<'w, VehicleAssets>>, Option<Res<'w, crate::MazeAssets>>);

#[allow(clippy::too_many_arguments)]
fn shoot(
    mut commands: Commands,
    mut shot: ResMut<Shot>,
    mut player: ResMut<Player>,
    mut game: ResMut<GameState>,
    current: Option<Res<CurrentWorld>>,
    diagnostics: Res<DiagnosticsStore>,
    (combat, mut arsenal, grip): (Res<Combat>, ResMut<Arsenal>, Res<Grip>),
    (quiver, energy, readout, chain, charges): (Res<Quiver>, Res<PlayerEnergy>, Res<PhysicsReadout>, Res<crate::chain::Chain>, Res<crate::charges::Charges>),
    (settings, doubles): (Res<PlayerSettings>, Res<crate::warp_copies::Doubles>),
    creature_assets: Option<Res<CreatureAssets>>,
    (cube_assets, vehicle_assets, world_assets): Makings,
    (mut props, mut meshes, mut world): (ResMut<Props>, ResMut<Assets<Mesh>>, ResMut<CollisionWorld>),
    mut rng: ResMut<CreatureRng>,
    (mut spawn, driving, mut edits): (ResMut<SpawnSettings>, Res<Driving>, ResMut<crate::edit::Edits>),
    (creatures, onlookers, warp_ends): (Query<&Creature>, Query<&Onlooker>, Query<(Entity, &crate::warps::Warp)>),
    (mut exit, mut egui, pictures, places, (rules, play, lessons)): (MessageWriter<AppExit>, bevy_egui::EguiContexts, Res<crate::warp_view::Plan>, Places, Games),
) {
    // A refused "Generate" opens the menu; leave it open so it's visible.
    if MENU_SHUT.swap(false, std::sync::atomic::Ordering::Relaxed) {
        shot.menu = false;
    }
    game.menu_open = shot.menu || game.error.is_some();
    shot.frame += 1;
    // tab=all, page=all: through the pages, one every 20 frames.
    let turn = (shot.frame.saturating_sub(80) / 20) as usize;
    if shot.get("tab") == Some("all") {
        game.menu_tab = MenuTab::ALL[turn.min(MenuTab::ALL.len() - 1)];
    }
    if shot.get("page") == Some("all") {
        spawn.page = SpawnPage::ALL[turn.min(SpawnPage::ALL.len() - 1)];
    }
    if shot.frame == 2 && current.is_some() {
        if let Some(n) = shot.num("ammo").filter(|n| *n > 0.0) {
            arsenal.ammo = [n as u32; Ammo::ALL.len()];
        }
        // ahead=walker:5,fly:3,cube:4 puts things that far in front of the
        // eye (walkers, centipedes and cubes on the floor if walking).
        if let (Some(assets), Some(cube_assets)) = (&creature_assets, &cube_assets) {
            let forward = player.look_rotation() * Vec3::NEG_Z;
            let size = shot.num("cube").unwrap_or(1.0);
            let feet = player.pos.y - if player.mode == MoveMode::Walk { HALF + RADIUS } else { 0.0 };
            // (The ground where each goes, as it'd be walked to from the
            // player's feet: on terrain or waves, not at their height; under
            // a roof, the floor, not the roof.)
            let from = Vec3::new(player.pos.x, feet, player.pos.z);
            let ground = |world: &mut CollisionWorld, p: Vec3| ground_toward(world, from, Vec2::new(p.x, p.z));
            let mut stacked: Vec<f32> = Vec::new();
            let ahead: Vec<String> = shot.get("ahead").unwrap_or("").split(',').map(str::to_string).collect();
            for (k, item) in ahead.iter().enumerate() {
                // (Named by place, a1, a2..., and by `as=NAME` if given.)
                let name = |shot: &mut Shot, e: Entity| {
                    shot.named.insert(format!("a{}", k + 1), e);
                    if let Some(given) = item.split(':').find_map(|w| w.strip_prefix("as=")) {
                        shot.named.insert(given.to_string(), e);
                    }
                };
                let mut words = item.split(':').filter(|w| !w.starts_with("as="));
                let (Some(kind), Some(at)) = (words.next(), words.next()) else { continue };
                // (A prop fixed where it's put, as the gravity gun freezes one:
                // it can't be knocked over.)
                let fixed = item.split(':').any(|w| w == "fixed");
                let (metres, right) = at.split_once('@').unwrap_or((at, "0"));
                let (Ok(metres), Ok(right)) = (metres.parse::<f32>(), right.parse::<f32>()) else { continue };
                let side = Quat::from_rotation_y(player.yaw) * Vec3::X * right;
                let mut pos = player.eye() + forward * metres + side;
                if kind == "cube" {
                    let below = stacked.iter().filter(|m| **m == metres).count() as f32;
                    stacked.push(metres);
                    if player.mode == MoveMode::Walk {
                        pos.y = ground(&mut world, pos).unwrap_or(feet) + size * (0.5 + below) + 0.002 * below;
                    } else {
                        pos.y += size * below;
                    }
                    let e = props::spawn_crate(&mut commands, cube_assets, &mut meshes, &mut props, pos, Quat::from_rotation_y(player.yaw), size);
                    name(&mut shot, e);
                    if fixed {
                        props.fix(e);
                    }
                    continue;
                }
                // The spawn menu's shapes (as big as it says), standing on
                // the floor, in what an extra names (else the menu's stuff).
                if let Some(prop) = crate::spawn::PropKind::ALL.into_iter().find(|p| p.name().eq_ignore_ascii_case(kind)) {
                    let what = Spawnable::Prop(prop);
                    let (shape, rot) = (spawn.shape(what), crate::spawn::turned(what, player.yaw));
                    let stuff = words.clone().find_map(|w| Stuff::ALL.into_iter().find(|s| s.name().eq_ignore_ascii_case(w))).unwrap_or(spawn.stuff(what));
                    let (_, half) = shape.form();
                    let up = (0..8).map(|k| (rot * (Vec3::new([-1.0, 1.0][k & 1], [-1.0, 1.0][(k >> 1) & 1], [-1.0, 1.0][k >> 2]) * half)).y).fold(0.0, f32::max);
                    // (Loose, a little over the floor to drop onto it; fixed,
                    // right on it.)
                    if player.mode == MoveMode::Walk {
                        pos.y = ground(&mut world, pos).unwrap_or(feet) + up + if fixed { 0.0 } else { 0.01 };
                    }
                    let e = props::spawn(&mut commands, cube_assets, &mut meshes, &mut props, shape, stuff, pos, rot);
                    name(&mut shot, e);
                    if fixed {
                        props.fix(e);
                    }
                    continue;
                }
                // A piece of the world (as big as the spawn menu says, of
                // what an extra names, else the menu's), on the floor, across
                // the view (along it, with the extra `side`); something built
                // of props (as the menu has it), stood on the floor.
                let plain = |name: &str| name.replace([' ', '_'], "").to_lowercase();
                if let (Some(piece), Some(assets)) = (crate::procedural::additions::Addition::ALL.into_iter().find(|a| plain(a.name()) == plain(kind)), &world_assets) {
                    use crate::procedural::additions::{MATS, Plan, mat_name};
                    let rest: Vec<&str> = words.collect();
                    let mat = rest.iter().find_map(|w| MATS.into_iter().find(|m| mat_name(*m).eq_ignore_ascii_case(w))).unwrap_or(spawn.mat);
                    let yaw = player.yaw + if rest.contains(&"side") { std::f32::consts::FRAC_PI_2 } else { 0.0 };
                    pos.y = ground(&mut world, pos).unwrap_or(feet) + spawn.lift;
                    let plan = Plan { kind: piece, mat, size: spawn.span, thick: spawn.thick, base: pos, yaw, tilt: Quat::IDENTITY };
                    let e = crate::edit::put_up(&mut edits, plan, &mut world, assets, &mut commands, &mut meshes);
                    name(&mut shot, e);
                    continue;
                }
                // A blueprint, its front to the player, of the menu's stuff
                // or what an extra names.
                if let (Some(kit), Some(assets)) = (crate::procedural::kits::Kit::ALL.into_iter().find(|k| plain(k.name()) == plain(kind)), &world_assets) {
                    use crate::procedural::additions::{MATS, mat_name};
                    let mat = words.find_map(|w| MATS.into_iter().find(|m| mat_name(*m).eq_ignore_ascii_case(w))).unwrap_or(spawn.mat);
                    pos.y = ground(&mut world, pos).unwrap_or(feet) + spawn.lift;
                    for plan in crate::procedural::kits::placed(&kit.plans(mat), pos, player.yaw, Quat::IDENTITY) {
                        let e = crate::edit::put_up(&mut edits, plan, &mut world, assets, &mut commands, &mut meshes);
                        name(&mut shot, e);
                    }
                    continue;
                }
                if let Some(structure) = crate::spawn::Structure::ALL.into_iter().find(|s| plain(s.name()) == plain(kind)) {
                    pos.y = ground(&mut world, pos).unwrap_or(feet);
                    let built = structure.build(&spawn, pos, player.yaw, &mut rng.0);
                    let made = props::build(&mut commands, cube_assets, &mut meshes, &mut props, &built);
                    if let Some(first) = made.first() {
                        name(&mut shot, *first);
                    }
                    continue;
                }
                // Vehicles on the floor, side on (facing right, or left if
                // `left` follows the kind) unless `ahead` does (facing away,
                // as the view does).
                let vehicle = vehicles::Kind::ALL.into_iter().find(|k| k.name().to_lowercase().starts_with(kind));
                if let (Some(vehicle), Some(assets)) = (vehicle, &vehicle_assets) {
                    let rest: Vec<&str> = words.collect();
                    let turn = if rest.contains(&"ahead") {
                        0.0
                    } else if rest.contains(&"left") {
                        std::f32::consts::FRAC_PI_2
                    } else {
                        -std::f32::consts::FRAC_PI_2
                    };
                    let v = if world.pull.level() {
                        pos.y = ground(&mut world, pos).unwrap_or(feet);
                        Vehicle::new(vehicle, pos, Quat::from_rotation_y(player.yaw + turn))
                    } else {
                        // (Where up isn't the same everywhere: so far on over
                        // the ground from the feet as it curves, upright there.)
                        let up = player.up();
                        let by = Quat::from_rotation_y(player.yaw) * Vec3::new(right, 0.0, -metres);
                        let from = player.pos - up * (HALF + RADIUS - 1.0);
                        let Some((at, _, frame)) = crate::spawn::over_ground(&mut world, from, player.frame, by, 6.0, false) else { continue };
                        Vehicle::stood(vehicle, at + frame.up() * 0.03, frame.turned(player.yaw + turn), &world.pull)
                    };
                    // (`over`: upside down, dropped from a little way up.)
                    let mut v = v;
                    if rest.contains(&"over") {
                        (v.pos, v.rot) = (v.pos + v.up() * 0.3, v.rot * Quat::from_rotation_z(std::f32::consts::PI));
                    }
                    let drawn = rest.contains(&"drawn").then_some(true);
                    let e = vehicles::spawn_as(&mut commands, assets, v, &mut rng.0, drawn);
                    name(&mut shot, e);
                    // (A number after it: worn down to that share of its health,
                    // as by shots all over it.)
                    if let Some(health) = rest.iter().find_map(|w| w.parse::<f32>().ok()) {
                        commands.entity(e).entry::<vehicles::Ride>().and_modify(move |mut r| r.worn_to(health, e.to_bits()));
                    }
                    // (`apart` / `wreck`: blown up, it's in pieces there and
                    // then, or leaves a wreck; else that's left to chance.)
                    let apart = if rest.contains(&"apart") { Some(true) } else { rest.contains(&"wreck").then_some(false) };
                    if apart.is_some() {
                        commands.entity(e).entry::<vehicles::Ride>().and_modify(move |mut r| r.apart = apart);
                    }
                    continue;
                }
                let species = Species::named(kind).unwrap_or(Species::Walker);
                // (Those that walk standing on the ground there, if there's
                // any; else at the eye's height, to drop.)
                // (Where up isn't the same everywhere: so far on over the
                // ground from the feet as it curves, upright there, a fly as
                // high over it as the eye.)
                let stood = match world.pull.level() {
                    true => None,
                    false => {
                        let by = Quat::from_rotation_y(player.yaw) * Vec3::new(right, 0.0, -metres);
                        let from = player.pos - player.up() * (HALF + RADIUS - 1.0);
                        crate::spawn::over_ground(&mut world, from, player.frame, by, 6.0, false).map(|(at, _, frame)| (at, frame))
                    }
                };
                if let Some((at, frame)) = stood {
                    pos = at + frame.up() * if species == Species::Fly { HALF + RADIUS + crate::player::EYE } else { HALF + RADIUS + 0.02 };
                } else if species != Species::Fly {
                    pos.y = ground(&mut world, pos).map_or(player.pos.y, |g| g + HALF + RADIUS + 0.02);
                }
                let mut brain = Brain::new(species, pos, shot.num("toughness").unwrap_or(1.0), &mut rng.0);
                // (`in=NAME` or `in=NAME/SEAT`: sat in the vehicle named so
                // earlier in the list, from the start.)
                let sat = item.split(':').find_map(|w| w.strip_prefix("in=")).map(|w| w.split_once('/').unwrap_or((w, "")));
                let sat = sat.and_then(|(name, seat)| match shot.named.get(name) {
                    Some(vehicle) => Some((*vehicle, seat.parse::<usize>().ok())),
                    None => {
                        info!("harness: no vehicle named `{name}` before `{item}` to sit in");
                        None
                    }
                });
                for extra in words.filter(|w| !w.starts_with("in=")) {
                    brain = match (extra, Weapon::named(extra)) {
                        ("ally", _) => brain.with_side(Side::Ally),
                        ("none", _) => brain.with_side(Side::None),
                        ("arachnid", _) => brain.with_build(enemies::Plan::Arachnid, 1.0),
                        ("halfway", _) => brain.with_build(enemies::Plan::Halfway, 1.0),
                        (span, _) if span.starts_with("legs=") => {
                            let plan = brain.build.plan;
                            brain.with_build(plan, span[5..].parse().unwrap_or(1.0))
                        }
                        (_, Some(weapon)) => brain.with_weapon(weapon),
                        (n, None) => brain.with_length(n.parse().unwrap_or(enemies::LENGTH)),
                    };
                }
                // Facing the player.
                brain.body.yaw = player.yaw + std::f32::consts::PI;
                if let Some((_, frame)) = stood {
                    brain = crate::spawn::standing(brain, frame);
                }
                let e = enemies::spawn(&mut commands, assets, brain, &mut rng.0);
                name(&mut shot, e);
                if let Some((vehicle, seat)) = sat {
                    commands.queue(move |w: &mut World| {
                        let Some(mut c) = w.entity_mut(e).take::<Creature>() else { return };
                        let sat = w.get_mut::<vehicles::Ride>(vehicle).is_some_and(|mut ride| ride.seated(vehicle, e, &mut c.brain, seat));
                        if !sat {
                            info!("harness: no seat free for one put in a vehicle");
                        }
                        w.entity_mut(e).insert(c);
                    });
                }
            }
            // drop=cube*300@0,40,0~10;ball@12,0,0: props let go of where
            // it says, so many scattered within so far of a point, each
            // upright as the world's down has it there.
            let mut scatter = crate::maze::Rng::new(0xD20F);
            let drops = shot.get("drop").unwrap_or("").to_string();
            for item in drops.split(';').filter(|i| !i.is_empty()) {
                let Some((what, place)) = item.split_once('@') else { continue };
                let (kind, many) = what.split_once('*').unwrap_or((what, "1"));
                let (point, reach) = place.split_once('~').unwrap_or((place, "0"));
                let (Some(middle), Ok(many), Ok(reach)) = (vec3(point), many.parse::<u32>(), reach.parse::<f32>()) else { continue };
                // (A spawn menu's shape, as big and of what it says; else a
                // crate as big as cube says.)
                let (shape, stuff) = match crate::spawn::PropKind::ALL.into_iter().find(|p| p.name().eq_ignore_ascii_case(kind)) {
                    Some(prop) => (spawn.shape(Spawnable::Prop(prop)), spawn.stuff(Spawnable::Prop(prop))),
                    None => (crate::physics::Shape::Box(Vec3::splat(size)), Stuff::Crate),
                };
                for _ in 0..many {
                    let mut unit = || (scatter.next_u64() >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0;
                    let off = loop {
                        let v = Vec3::new(unit(), unit(), unit());
                        if v.length_squared() <= 1.0 {
                            break v * reach;
                        }
                    };
                    let at = middle + off;
                    let rot = Quat::from_rotation_arc(Vec3::Y, world.pull.up(at));
                    let e = props::spawn(&mut commands, cube_assets, &mut meshes, &mut props, shape, stuff, at, rot);
                    // (The first few named d1, d2..., for the log's `things`.)
                    let k = shot.named.keys().filter(|n| n.strip_prefix('d').is_some_and(|k| k.parse::<u32>().is_ok())).count();
                    if k < 8 {
                        shot.named.insert(format!("d{}", k + 1), e);
                    }
                }
            }
        }
    }
    // turn=FRAME:YAW:PITCH,...: the view turned at that frame.
    for turn in shot.get("turn").unwrap_or("").split(',') {
        let n: Vec<f32> = turn.split(':').filter_map(|x| x.parse().ok()).collect();
        if n.len() == 3 && n[0] as u32 == shot.frame {
            player.yaw += n[1].to_radians();
            player.pitch = (player.pitch + n[2].to_radians()).clamp(-1.55, 1.55);
        }
    }
    // pick=NAME@FRAME,...: what right click spawns, from that frame on.
    for pick in shot.get("pick").unwrap_or("").split(',') {
        if let Some((name, at)) = pick.rsplit_once('@')
            && at.parse() == Ok(shot.frame)
        {
            spawn.chosen = spawnable(name);
        }
    }
    if shot.frame == 2 {
        shot.walk_frames = (shot.num("walk").unwrap_or(0.0) * 60.0) as u32;
    }
    if shot.frame > 2 && shot.walk_frames > 0 {
        shot.walk_frames -= 1;
    }
    let frames = shot.frames();
    let last = frames.iter().chain(&shot.logs).copied().max().unwrap_or(90);
    // (A line in the log at each picture, and at each frame `log` asks for.)
    let pictured = frames.contains(&shot.frame);
    let frame = (frames.len() > 1).then_some(shot.frame);
    let path = picture_path(&shot.path, None, frame);
    let theirs: Vec<(String, Handle<Image>)> = onlookers.iter().filter(|_| pictured).map(|o| (picture_path(&shot.path, Some(&o.name), frame), o.image.clone())).collect();
    if pictured || shot.logs.binary_search(&shot.frame).is_ok() {
        let fps = diagnostics.get(&FrameTimeDiagnosticsPlugin::FPS).and_then(|d| d.smoothed()).unwrap_or(0.0);
        let (cells, tris, ms) = current.as_ref().map_or((0, 0, 0.0), |c| (c.cell_count(), c.triangles, c.generation_ms));
        // How wide the spawn menu and the menu are (points), as last shown.
        let mut width = |id: &str| egui.ctx_mut().ok().and_then(|ctx| ctx.memory(|m| m.area_rect(bevy_egui::egui::Id::new(id)))).map(|r| r.width());
        let menus = (width(crate::ui::SPAWN_MENU), width(crate::ui::MENU));
        let awake = props.physics.awake();
        let spawned: Vec<String> = spawn.counts.iter().zip(Spawnable::ALL).filter(|(n, _)| **n > 0).map(|(n, s)| format!("{} {n}", s.name())).collect();
        let a = &readout.average;
        // (Each by the key `fields` picks it by.)
        let mut parts = vec![
            ("fps", format!("fps {fps:.0}")),
            ("pos", format!("pos {:.2?}", player.pos)),
            ("vel", format!("vel {:.2?}", player.vel)),
            ("grounded", format!("grounded {}", player.grounded)),
            ("hover", format!("hover {:.2?}", player.hover)),
            ("dash", format!("dash {:.2}", player.dash)),
            ("mode", format!("mode {:?}", player.mode)),
            ("heading", format!("heading {:.0}°", player.heading.to_degrees())),
            ("frame", format!("up {:.3?}", player.up())),
            ("eye", eye_line(&player)),
            ("turn", format!("turn {:.1}", player.turn)),
            ("boom", format!("boom {:.2}", player.boom)),
            ("aim", format!("aim {:.2}{} side {:.2} zoom {:.2}", player.aim, if player.aiming { "!" } else { "" }, player.side, player.magnified())),
            ("cells", format!("cells {cells}")),
            ("tris", format!("tris {tris}")),
            ("gen", format!("gen {ms:.0} ms")),
            ("stuck", format!("stuck {:.1}", player.stuck_time)),
            ("health", format!("health {:.0}", combat.health)),
            ("kills", format!("kills {}", combat.kills)),
            ("deaths", format!("deaths {}", combat.deaths)),
            ("weapon", format!("weapon {:?}", settings.weapon)),
            ("ammo", format!("ammo {:?}", arsenal.ammo)),
            ("clip", format!("clip {:?}", arsenal.loaded(settings.weapon))),
            ("reloading", format!("reloading {:.2?}", arsenal.reloading)),
            ("holding", format!("holding {}", grip.holding())),
            ("grip", format!("grip {}", grip.describe())),
            ("ride", format!("ride {:?}", player.sling.as_ref().map(|s| (s.s, s.speed)))),
            ("reload", format!("reload {:.2}", quiver.reload)),
            ("coast", format!("coast {}", player.coast)),
            ("balls", format!("balls {}", energy.reserve.balls)),
            ("out", format!("out {}", energy.reserve.out)),
            ("creatures", format!("creatures {:?}", census(&creatures))),
            ("ways", format!("ways {}", ways(&creatures))),
            ("ground", format!("ground {}", off_ground(&creatures, &mut world))),
            ("spawned", format!("spawned [{}]", spawned.join(", "))),
            ("driving", format!("driving {:?}", driving.kind)),
            ("seat", format!("seat {:?}", driving.place)),
            ("sway", format!("sway {:.2?}", player.seat.map(|s| s.sway))),
            ("speed", format!("{:.1} m/s", driving.speed)),
            ("gear", format!("gear {}", driving.gear)),
            ("revs", format!("revs {:.2}", driving.rev)),
            ("up", format!("{:.1} m up", driving.height)),
            ("near", format!("near {:?}", driving.near)),
            ("wear", format!("vehicle health {:.2}", driving.health)),
            ("burning", format!("burning {}", driving.burning)),
            ("lamps", format!("lamps {:?}", driving.signals.letters())),
            ("lid", format!("lid {:?}", driving.lid)),
            ("props", format!("props {}", props.count())),
            ("joins", format!("joins {}", props.joins.len())),
            ("edits", format!("edits {:?} plots {}", edits.census(), props.physics.plots())),
            ("note", format!("note {:?}", spawn.note.as_ref().map(|n| n.0.as_str()))),
            ("error", format!("error {:?}", game.error)),
            ("frozen", format!("frozen {}", game.frozen)),
            ("match", format!("match {}", rules.standing())),
            ("mini", format!("mini {}", play.standing(game.elapsed, combat.rockets))),
            ("lesson", format!("lesson {}", lessons.standing())),
            ("free", format!("free {:.2?}", player.free.map(|f| f.pos))),
            ("glider", format!("glider {:.2?}", player.glider.map(|g| (g.airspeed, g.bank, g.attack)))),
            ("rope", format!("rope {:.2?}", player.rope.map(|r| (r.length, r.taut)))),
            ("chain", format!("chain {}", chain.shown())),
            ("charges", format!("charges {} of {}", charges.out, charges.thrown)),
            ("menus", format!("menus {menus:.1?}")),
            ("physics", format!("physics awake {} asleep {} {:.2} ms (rapier {:.2}: broad {:.2} narrow {:.2} solver {:.2} ccd {:.2} islands {:.2}; the field's pull, last frame {:.2})", awake.0, awake.1, a.total, a.rapier, a.broad, a.narrow, a.solver, a.ccd, a.islands, props.physics.pulling)),
            ("slowest", format!("slowest {:.2}", readout.slowest)),
            ("warps", warps_line(&warp_ends, &props, &world)),
            ("views", format!("views {:?} kept {:?}", pictures.depths(), pictures.kept())),
            ("both", format!("both {:?} {:.0} µs", doubles.census(), doubles.took())),
            ("things", things_line(&shot.named, &places, &creatures)),
            ("bodies", bodies_line(&shot.named, &props, &warp_ends)),
            ("wall", format!("wall {:.3} s cpu {:.2} s", wall(), cpu())),
        ];
        if pictured {
            let files: Vec<&str> = std::iter::once(path.as_str()).chain(theirs.iter().map(|t| t.0.as_str())).collect();
            parts.push(("files", format!("files {files:?}")));
        }
        info!("{} {}: {}", if pictured { "screenshot" } else { "frame" }, shot.frame, pick(&parts, shot.get("fields")));
    }
    if pictured {
        let main = match &shot.view {
            Some(view) => Screenshot::image(view.clone()),
            None => Screenshot::primary_window(),
        };
        commands.spawn(main).observe(save_to_disk(path)).observe(saved);
        for (path, image) in theirs {
            commands.spawn(Screenshot::image(image)).observe(save_to_disk(path)).observe(saved);
            shot.asked += 1;
        }
        shot.asked += 1;
    }
    // Done once every picture's saved (or, failing that, after a while).
    let done = shot.saved >= shot.asked && shot.frame >= last + 10;
    if done || shot.frame == last + 600 {
        if !done {
            warn!("harness: only {} of {} pictures saved", shot.saved, shot.asked);
        }
        exit.write(AppExit::Success);
    }
}

/// The log's `eye`: where the player's eye really is and which way it
/// looks (through a warp, `through`, if it's through one its middle isn't),
/// the third-person camera's pivot (`through` too, if a warp's between),
/// `righting` while its frame's coming round after a warp turned it, and
/// `warped` in the step it went through one.
fn eye_line(player: &Player) -> String {
    let flag = |on: bool, word: &str| if on { format!(" {word}") } else { String::new() };
    format!(
        "eye {:.2?}{} look {:.3?} pivot {:.2?}{}{}{}",
        player.eye(),
        flag(player.through.is_some(), "through"),
        player.look_rotation() * Vec3::NEG_Z,
        player.pivot,
        flag(player.pivot_through.is_some(), "through"),
        flag(player.righting, "righting"),
        flag(player.warped.is_some(), "warped"),
    )
}

/// The log's `things`: where each thing `ahead` put down that was given a
/// name (`as=NAME`), and each `drop` named, is, by name (a creature by its
/// body's middle).
fn things_line(named: &HashMap<String, Entity>, places: &Places, creatures: &Query<&Creature>) -> String {
    let mut names: Vec<&String> = named.keys().filter(|n| !(n.starts_with('a') || n.starts_with('w')) || !n[1..].starts_with(|c: char| c.is_ascii_digit())).collect();
    names.sort();
    let each: Vec<String> = names
        .iter()
        .filter_map(|n| {
            let e = named[*n];
            let at = creatures.get(e).map(|c| c.brain.body.pos).or_else(|_| places.get(e).map(|t| t.translation)).ok()?;
            Some(format!("{n} {at:.2?}"))
        })
        .collect();
    format!("things [{}]", each.join(", "))
}

/// The log's `bodies`: each thing with a name (`as=NAME`, `d1`..., `w1a`...)
/// that's in the simulation (a prop, a vehicle, a warp's end), by name:
/// where its middle is, how fast it's going and turning, and `warped` if it
/// went through a warp in this frame's steps.
fn bodies_line(named: &HashMap<String, Entity>, props: &Props, ends: &Query<(Entity, &crate::warps::Warp)>) -> String {
    let mut names: Vec<&String> = named.keys().collect();
    names.sort();
    let each: Vec<String> = names
        .iter()
        .filter_map(|n| {
            let e = named[*n];
            let h = props.body_of(e).or_else(|| ends.get(e).ok().map(|(_, w)| w.body))?;
            let b = props.physics.world.bodies.get(h)?;
            let warped = if props.physics.warped.iter().any(|(w, _)| *w == h) { " warped" } else { "" };
            Some(format!("{n} {:.2?} going {:.2?} spin {:.2}{warped}", b.center_of_mass(), b.linvel(), b.angvel().length()))
        })
        .collect();
    format!("bodies [{}]", each.join(", "))
}

/// The log's `warps`: each warp's end (by entity), its middle, which way
/// its front faces, whether it's open (as the collision world has it),
/// whether its body's fixed and how fast it's going; and how many ends the
/// collision world has.
fn warps_line(ends: &Query<(Entity, &crate::warps::Warp)>, props: &Props, world: &CollisionWorld) -> String {
    let mut all: Vec<(Entity, &crate::warps::Warp)> = ends.iter().collect();
    all.sort_by_key(|(e, _)| *e);
    let each: Vec<String> = all
        .iter()
        .map(|(e, w)| {
            let (at, rot) = props.physics.pose(w.body).unwrap_or_default();
            let open = world.warps.find(e.to_bits()).is_some_and(|i| world.warps.open(i));
            let fixed = if props.physics.frozen(w.body) { "fixed" } else { "free" };
            let going = props.physics.world.bodies.get(w.body).map_or(Vec3::ZERO, |b| b.linvel());
            format!("{at:.2?} facing {:.2?} {} {fixed} going {going:.2?}", rot * Vec3::Z, if open { "open" } else { "closed" })
        })
        .collect();
    format!("warps {} gates [{}]", world.warps.gates().len(), each.join(", "))
}

/// `warp=`'s pairs put up, once the world's there (at the second frame,
/// after `ahead`'s things, which their places may name): made as
/// `warpsize`, `warpway`, `warpframe` and `warpfalls` say, and named w1a,
/// w1b, w2a... A pair whose places name nothing there is left out, and
/// said so.
#[allow(clippy::too_many_arguments)]
/// navcut=FRAME: at that frame, the nav's edges that what's solid then
/// stands across (at the height of a body's middle) taken as too narrow for
/// anyone, so that a wall `ahead` put up is gone round by the routes (and,
/// with warps about, through them).
/// blasts=R@FRAME+FRAME...: on each of those frames, a blast R m wide where
/// the crosshair points that only breaks what the world's made of.
fn wound(shot: Res<Shot>, player: Res<Player>, mut world: ResMut<CollisionWorld>, mut wounds: ResMut<crate::destruction::Wounds>, mut effects: ResMut<crate::effects::Effects>) {
    let Some((reach, frames)) = shot.get("blasts").and_then(|v| v.split_once('@')) else { return };
    if let Ok(reach) = reach.parse::<f32>()
        && frames.split('+').any(|f| f.parse() == Ok(shot.frame))
    {
        let (eye, dir) = player.sight();
        if let Some((t, n)) = world.raycast_static(eye, eye + dir * 400.0) {
            let at = eye + dir * 400.0 * t + n * 0.05;
            wounds.blast(at, reach);
            effects.blast(at, reach, false);
        }
    }
}

/// fell=R@FRAME: a blast R m wide where the player is, on that frame, that
/// fells any tree it reaches (and nothing else: only the trees are told);
/// grow=FRAME: every tree felled grows again on that frame.
fn fell(shot: Res<Shot>, player: Res<Player>, mut props: ResMut<Props>, trees: Option<ResMut<crate::trees::Trees>>) {
    if let Some((reach, frame)) = shot.get("fell").and_then(|v| v.split_once('@'))
        && let (Ok(reach), Ok(frame)) = (reach.parse::<f32>(), frame.parse::<u32>())
        && shot.frame == frame
    {
        props.blast_world(player.pos, reach, 1e6);
    }
    if let Some(mut trees) = trees
        && shot.num("grow").is_some_and(|f| f as u32 == shot.frame)
    {
        for t in &mut trees.all {
            t.down = t.down.map(|_| 0.0);
        }
    }
}

fn cut_nav(shot: Res<Shot>, current: Option<ResMut<CurrentWorld>>, mut world: ResMut<CollisionWorld>) {
    let (Some(at), Some(mut current)) = (shot.num("navcut"), current) else { return };
    if shot.frame != at as u32 {
        return;
    }
    let crate::Level::Procedural(w) = &mut current.bypass_change_detection().level else { return };
    let nav = &mut w.nav;
    let mut cut = 0;
    for e in nav.edges.iter_mut().filter(|e| e.a != e.b) {
        let points: Vec<Vec3> = std::iter::once(nav.nodes[e.a as usize]).chain(e.via.iter().copied()).chain(std::iter::once(nav.nodes[e.b as usize])).collect();
        let lift = |world: &CollisionWorld, p: Vec3| p + world.pull.up(p) * (HALF + RADIUS);
        if points.windows(2).any(|p| {
            let (a, b) = (lift(&world, p[0]), lift(&world, p[1]));
            !world.clear(a, b)
        }) {
            e.width = 0.0;
            cut += 1;
        }
    }
    info!("navcut: {cut} edges cut");
}

/// An end put up by `warp=` with `warpground=1`, at `at` turned `rot`:
/// stood on the ground straight under (or over) its middle as the warp
/// tool stands one, its foot a little over the ground there (on a slope
/// across it, a corner in the ground); or, if it faces up or down, laid on
/// the ground as the tool lays one, turned to the slope there.
fn grounded(world: &mut CollisionWorld, at: Vec3, rot: Quat, pair: crate::warps::Pair) -> (Vec3, Quat) {
    let up = world.pull.up(at);
    let (from, to) = (at + up * 30.0, at - up * 30.0);
    let Some((t, normal)) = world.raycast_static(from, to) else { return (at, rot) };
    let point = from.lerp(to, t);
    let (half, thick) = (pair.half(), pair.bars().unwrap_or(0.0));
    let normal = if normal.dot(up) < 0.0 { -normal } else { normal };
    if (rot * Vec3::Z).dot(up).abs() > 0.7 {
        let along = rot * Vec3::Y;
        return (point + normal * (0.02 + thick * 0.5), crate::procedural::warp::facing(normal, along, along));
    }
    (point + up * (half.y + thick + 0.02), rot)
}

fn put_warps(
    mut commands: Commands,
    mut shot: ResMut<Shot>,
    player: Res<Player>,
    mut world: ResMut<CollisionWorld>,
    mut set: ParamSet<(Things, ResMut<Props>)>,
    looks: Option<Res<crate::warps::WarpLooks>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if shot.frame != 2 || set.p0().current.is_none() {
        return;
    }
    let pairs = warp_pairs(shot.get("warp").unwrap_or(""));
    let Some(looks) = looks.filter(|_| !pairs.is_empty()) else { return };
    let size = shot.get("warpsize").and_then(|s| s.split_once(',')).and_then(|(w, l)| Some(Vec2::new(w.parse().ok()?, l.parse().ok()?)));
    let pair = crate::warps::Pair {
        size: size.unwrap_or(crate::warps::Pair::default().size),
        two_way: shot.get("warpway") != Some("one"),
        frame: shot.get("warpframe") == Some("1"),
        falls: shot.get("warpfalls") == Some("1"),
    };
    let on_ground = shot.get("warpground") == Some("1");
    // Where each end goes, as the names find things now.
    let mut placed = Vec::new();
    {
        let things = set.p0();
        let start = things.find(&player, &shot.named, "start").map(|s| s.0);
        for (k, ends) in pairs.iter().enumerate() {
            let mut poses = Vec::new();
            for (spot, facing) in ends {
                let Some((at, _)) = shot.find(&things, &player, spot) else { break };
                let up = world.pull.up(at);
                let front = match facing {
                    Facing::Way(way) => Some(*way),
                    Facing::Turned(yaw, pitch) => Some(crate::procedural::pull::Frame::upright(up).look(*yaw, *pitch) * Vec3::NEG_Z),
                    Facing::Towards(to) => shot.find(&things, &player, to).map(|(to, _)| to - at),
                    Facing::Start => start.map(|s| (s - at) - up * (s - at).dot(up)),
                };
                // (Facing nowhere in particular, at the start: north.)
                let front = front.and_then(Vec3::try_normalize).unwrap_or(Vec3::NEG_Z);
                let rot = crate::procedural::warp::facing(front, up, Vec3::NEG_Z);
                poses.push(if on_ground { grounded(&mut world, at, rot, pair) } else { (at, rot) });
            }
            match poses[..] {
                [a, b] => placed.push((k, a, b)),
                _ => info!("harness: warp pair {} not put up: its places name nothing there", k + 1),
            }
        }
    }
    let mut props = set.p1();
    let still: Vec<usize> = shot.get("warpstill").unwrap_or("").split(',').filter_map(|n| n.trim().parse().ok()).collect();
    for (k, a, b) in placed {
        let pair = crate::warps::Pair { falls: pair.falls && !still.contains(&(k + 1)), ..pair };
        let [first, second] = crate::warps::spawn_pair(&mut commands, &looks, &mut meshes, &mut props, pair, a, b);
        shot.named.insert(format!("w{}a", k + 1), first);
        shot.named.insert(format!("w{}b", k + 1), second);
    }
}

/// A picture's been saved.
fn saved(_: On<bevy::render::view::screenshot::ScreenshotCaptured>, mut shot: ResMut<Shot>) {
    shot.saved += 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ahead_things_go_on_the_floor_they_would_be_walked_to() {
        // A floor at 0 under a roof at 3 m (and a storey floor at 6 m):
        // the floor, not the roof, from the floor; the storey's floor from
        // it. A slope up and one down: the ground there. Nothing: none.
        let square = |y: f32, lo: f32, hi: f32| {
            let (a, b, c, d) = (Vec3::new(lo, y, lo), Vec3::new(hi, y, lo), Vec3::new(hi, y, hi), Vec3::new(lo, y, hi));
            vec![[a, c, b], [a, d, c]]
        };
        let mut tris = square(0.0, -20.0, 20.0);
        // (The roof's underside, facing down, and its top.)
        tris.extend(square(3.0, -20.0, 20.0).into_iter().map(|[a, b, c]| [a, c, b]));
        tris.extend(square(6.0, -20.0, 20.0));
        let mut world = CollisionWorld::new(tris, 2.0);
        let on = |g: Option<f32>, y: f32| g.is_some_and(|g| (g - y).abs() < 1e-3);
        assert!(on(ground_toward(&mut world, Vec3::ZERO, Vec2::new(6.0, 3.0)), 0.0));
        assert!(on(ground_toward(&mut world, Vec3::new(0.0, 6.0, 0.0), Vec2::new(6.0, 3.0)), 6.0));
        // A slope rising 0.4 for each metre along x, from x = 2.
        let slope = |rise: f32| {
            let h = |x: f32| (x - 2.0).max(0.0) * rise;
            let mut tris = Vec::new();
            for k in 0..20 {
                let (x0, x1) = (k as f32, k as f32 + 1.0);
                let (a, b, c, d) = (Vec3::new(x0, h(x0), -5.0), Vec3::new(x1, h(x1), -5.0), Vec3::new(x1, h(x1), 5.0), Vec3::new(x0, h(x0), 5.0));
                tris.extend([[a, c, b], [a, d, c]]);
            }
            CollisionWorld::new(tris, 2.0)
        };
        let up = ground_toward(&mut slope(0.4), Vec3::ZERO, Vec2::new(12.0, 0.0)).unwrap();
        assert!((up - 4.0).abs() < 0.01, "{up}");
        let down = ground_toward(&mut slope(-0.5), Vec3::ZERO, Vec2::new(12.0, 0.0)).unwrap();
        assert!((down + 5.0).abs() < 0.01, "{down}");
        // High over it all (flying, or a camera put up there): none.
        assert_eq!(ground_toward(&mut world, Vec3::new(0.0, 40.0, 0.0), Vec2::new(6.0, 3.0)), None);
    }
    use std::f32::consts::FRAC_PI_2;

    #[test]
    fn points_and_names_are_read() {
        assert_eq!(Spot::parse("1,2.5,-3"), Some(Spot::At(Vec3::new(1.0, 2.5, -3.0))));
        assert_eq!(Spot::parse("goal"), Some(Spot::Thing("goal".into())));
        assert_eq!(Spot::parse("nearest:walker"), Some(Spot::Thing("nearest:walker".into())));
        assert_eq!(Spot::parse("a2+0,1.5,-2"), Some(Spot::Near("a2".into(), Vec3::new(0.0, 1.5, -2.0))));
        assert_eq!(Spot::parse("vehicle^1,2,6"), Some(Spot::Riding("vehicle".into(), Vec3::new(1.0, 2.0, 6.0))));
        // Not a point, nor a name.
        for bad in ["", "1,2", "1,2,x", "car+1,2"] {
            assert_eq!(Spot::parse(bad), None, "{bad}");
        }
        assert_eq!(Spot::parse("corpse").unwrap().name(), Some("corpse"));
        assert_eq!(Spot::parse("0,0,0").unwrap().name(), None);
    }

    #[test]
    fn facing_and_tracking_lists_keep_points_whole() {
        assert_eq!(faces("goal@100,4,1.5,-2@150,a1@200"), vec![
            (Spot::Thing("goal".into()), 100),
            (Spot::At(Vec3::new(4.0, 1.5, -2.0)), 150),
            (Spot::Thing("a1".into()), 200)
        ]);
        assert_eq!(tracks("nearest:sheep@90-200,0,1,0@210-220"), vec![
            (Spot::Thing("nearest:sheep".into()), 90, 200),
            (Spot::At(Vec3::Y), 210, 220)
        ]);
        // (What doesn't read is left out.)
        assert_eq!(faces("goal@x,a1@5"), vec![(Spot::Thing("a1".into()), 5)]);
        assert_eq!(tracks("goal@5"), vec![]);
    }

    #[test]
    fn cameras_are_read_from_their_keys() {
        let preset = parse_preset("world=terrain cam.side=player^3,1,0>player cam.top=0,80,0>goal cam.bad=player at=100 cam.ride=car+0,3,8>car+0,1,0");
        let cams = cameras(&preset);
        assert_eq!(cams.len(), 3);
        assert_eq!(cams[0], ("side".into(), Spot::Riding("player".into(), Vec3::new(3.0, 1.0, 0.0)), Spot::Thing("player".into())));
        assert_eq!(cams[1], ("top".into(), Spot::At(Vec3::new(0.0, 80.0, 0.0)), Spot::Thing("goal".into())));
        assert_eq!(cams[2].2, Spot::Near("car".into(), Vec3::Y));
        // No more than so many.
        let many = parse_preset(&(0..9).map(|k| format!("cam.c{k}=0,0,{k}>goal")).collect::<Vec<_>>().join(" "));
        assert_eq!(cameras(&many).len(), CAMERAS);
    }

    #[test]
    fn warp_pairs_are_read_with_which_way_each_end_faces() {
        let pairs = warp_pairs("0,1.1,-5/south>6,1.1,-9/west;a1+-0.5,1.2,0/90,10>w1a^0,0,3/player;goal>start/up");
        assert_eq!(pairs.len(), 3);
        assert_eq!(pairs[0], [(Spot::At(Vec3::new(0.0, 1.1, -5.0)), Facing::Way(Vec3::Z)), (Spot::At(Vec3::new(6.0, 1.1, -9.0)), Facing::Way(Vec3::NEG_X))]);
        assert_eq!(pairs[1][0], (Spot::Near("a1".into(), Vec3::new(-0.5, 1.2, 0.0)), Facing::Turned(90f32.to_radians(), 10f32.to_radians())));
        assert_eq!(pairs[1][1], (Spot::Riding("w1a".into(), Vec3::new(0.0, 0.0, 3.0)), Facing::Towards(Spot::Thing("player".into()))));
        assert_eq!(pairs[2], [(Spot::Thing("goal".into()), Facing::Start), (Spot::Thing("start".into()), Facing::Way(Vec3::Y))]);
        // (What doesn't read is left out.)
        assert!(warp_pairs("0,0,0>1,2;x>y/1,2,3,4;;0,0,0").is_empty());
        assert_eq!(warp_pairs("1,2,3>4,5,6/7,8,9")[0][1].1, Facing::Towards(Spot::At(Vec3::new(7.0, 8.0, 9.0))));
    }

    #[test]
    fn logged_frames_are_read() {
        assert_eq!(logged("300,100"), vec![100, 300]);
        assert_eq!(logged("10-13"), vec![10, 11, 12, 13]);
        assert_eq!(logged("230-260/10,245,240"), vec![230, 240, 245, 250, 260]);
        // (What doesn't read is left out; every 0th is every one.)
        assert_eq!(logged("x,5-a,7-8/0,"), vec![7, 8]);
        assert_eq!(logged(""), Vec::<u32>::new());
    }

    #[test]
    fn fields_pick_parts_of_the_log_line() {
        let parts = [("pos", "pos (1, 2, 3)".to_string()), ("speed", "4.0 m/s".to_string()), ("files", "files [x.png]".to_string())];
        assert_eq!(pick(&parts, None), "pos (1, 2, 3) 4.0 m/s files [x.png]");
        assert_eq!(pick(&parts, Some("speed,pos")), "4.0 m/s pos (1, 2, 3) files [x.png]");
        assert_eq!(pick(&parts, Some("speed,nope")), "4.0 m/s nope? files [x.png]");
        assert_eq!(pick(&parts, Some("files,speed")), "files [x.png] 4.0 m/s");
        assert_eq!(pick(&parts[..2], Some("pos")), "pos (1, 2, 3)");
    }

    #[test]
    fn logging_takes_pictures_only_where_asked() {
        let shot = |preset: &str| Shot::new(Run { path: "x.png".into(), preset: parse_preset(preset) });
        assert_eq!(shot("").frames(), vec![90]);
        assert_eq!(shot("log=100-120/10").frames(), Vec::<u32>::new());
        assert_eq!(shot("log=100-120/10 wait=50").frames(), vec![50]);
        assert_eq!(shot("log=100 at=60,200").frames(), vec![60, 200]);
        assert_eq!(shot("log=100-120/10").logs, vec![100, 110, 120]);
    }

    #[test]
    fn pictures_are_named_by_camera_and_frame() {
        assert_eq!(picture_path("/x/shot.png", None, None), "/x/shot.png");
        assert_eq!(picture_path("/x/shot.png", None, Some(120)), "/x/shot_120.png");
        assert_eq!(picture_path("/x/shot.png", Some("side"), None), "/x/shot_side.png");
        assert_eq!(picture_path("/x/shot.png", Some("side"), Some(120)), "/x/shot_side_120.png");
    }

    #[test]
    fn names_find_things() {
        // A sheep put down by `ahead` (named a1 and dolly), another
        // further off, a crate: found by name, place and kind; what isn't
        // there (nothing held, no corpse) found nowhere.
        use bevy::ecs::system::RunSystemOnce;
        let mut w = World::new();
        w.insert_resource(Driving::default());
        w.insert_resource(Grip::default());
        w.insert_resource(crate::hands::Hands::default());
        w.insert_resource(crate::ragdoll::Ragdolls::default());
        w.insert_resource(Props::default());
        let mut rng = crate::maze::Rng::new(1);
        let mut sheep = |x: f32| Creature::bare(Brain::new(Species::Sheep, Vec3::new(x, 1.0, 0.0), 1.0, &mut rng));
        let near = w.spawn(sheep(4.0)).id();
        w.spawn(sheep(9.0));
        let crate_ = w.spawn(Transform::from_xyz(0.0, 0.5, -3.0).with_rotation(Quat::from_rotation_y(FRAC_PI_2))).id();
        let mut shot = Shot::new(Run { path: "x.png".into(), preset: Vec::new() });
        shot.frame = 5;
        shot.named = HashMap::from([("a1".to_string(), near), ("dolly".to_string(), near), ("a2".to_string(), crate_)]);
        w.insert_resource(shot);
        let found = w
            .run_system_once(|mut shot: ResMut<Shot>, things: Things| {
                let mut player = Player::default();
                (player.pos, player.yaw) = (Vec3::new(0.0, 1.0, 0.0), FRAC_PI_2);
                let at = |shot: &mut Shot, s: &str| shot.find(&things, &player, &Spot::parse(s).unwrap()).map(|f| f.0);
                let names = ["a1", "dolly", "nearest:sheep", "player", "a2", "a2^1,0,2", "player^0,0,3", "held", "corpse", "a9", "start"];
                let found: Vec<Option<Vec3>> = names.iter().map(|n| at(&mut shot, n)).collect();
                (found, shot.lost.len())
            })
            .unwrap();
        let (found, lost) = found;
        let near = |a: Option<Vec3>, b: Vec3| a.is_some_and(|a| a.distance(b) < 1e-4);
        assert!(near(found[0], Vec3::new(4.0, 1.0, 0.0)) && found[1] == found[0] && found[2] == found[0]);
        assert!(near(found[3], Vec3::Y) && near(found[4], Vec3::new(0.0, 0.5, -3.0)));
        // (Turned a quarter left: its right is -z, its back +x.)
        assert!(near(found[5], Vec3::new(2.0, 0.5, -4.0)), "{:?}", found[5]);
        assert!(near(found[6], Vec3::new(3.0, 1.0, 0.0)), "{:?}", found[6]);
        assert!(found[7..].iter().all(Option::is_none) && lost == 4);
    }

    #[test]
    fn nothing_from_the_desk_gets_in() {
        // A key and a button from the desk, and the mouse moved: dropped
        // before they're read; the script's own go down.
        use bevy::input::ButtonState;
        use bevy::input::mouse::AccumulatedMouseMotion;
        let mut app = App::new();
        app.add_plugins(bevy::input::InputPlugin).add_systems(PreUpdate, deaf.before(InputSystems)).add_systems(
            PreUpdate,
            (|mut keys: ResMut<ButtonInput<KeyCode>>| keys.press(KeyCode::KeyE)).after(InputSystems),
        );
        let window = Entity::PLACEHOLDER;
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::KeyW,
            logical_key: bevy::input::keyboard::Key::Character("w".into()),
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window,
        });
        app.world_mut().write_message(MouseButtonInput { button: MouseButton::Left, state: ButtonState::Pressed, window });
        app.world_mut().write_message(MouseMotion { delta: Vec2::new(40.0, 5.0) });
        app.update();
        let keys = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(!keys.pressed(KeyCode::KeyW) && keys.pressed(KeyCode::KeyE));
        assert!(!app.world().resource::<ButtonInput<MouseButton>>().pressed(MouseButton::Left));
        assert_eq!(app.world().resource::<AccumulatedMouseMotion>().delta, Vec2::ZERO);
    }
}
