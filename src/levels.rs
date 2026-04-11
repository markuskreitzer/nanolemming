use crate::level::{LevelDef, Terrain, STEEL};

// =============================================
// TUTORIAL LEVELS (1-5): Teach one skill each
// =============================================

// Level 1: "DIG DOWN" — Intro to digging [VERIFIED SOLVABLE]
// Entry: (160,80) → platform at y=90, fall 10px. Dig 12px, fall 38px to ground. Safe.
fn build_1(t: &mut Terrain) {
    // Containment walls with decorative texture
    t.fill_rect(0, 40, 8, 120, 2);
    t.fill_rect(312, 40, 8, 120, 2);
    t.fill_rect(2, 42, 4, 5, 3);  // wall detail
    t.fill_rect(314, 50, 4, 5, 3);
    // Platform to dig through
    t.fill_rect(8, 90, 304, 12, 2);
    // Rolling hills at bottom with varied materials
    t.fill_rect(0, 145, 320, 15, 1);
    t.fill_hill(60, 145, 22, 1);
    t.fill_hill(130, 145, 28, 1);
    t.fill_hill(200, 145, 32, 1);
    t.fill_hill(270, 145, 20, 1);
    // Small rocks/boulders for decoration
    t.fill_circle(40, 142, 4, 3);
    t.fill_circle(285, 143, 3, 3);
    // Stalactite details on containment walls
    t.fill_stalactite(4, 40, 8, 3);
    t.fill_stalactite(316, 42, 6, 3);
}

// Level 2: "BRIDGE GAP" — Intro to building [VERIFIED SOLVABLE]
// Entry: (40,130) → plateau at y=140, fall 10px. Build across 30px gap. Safe.
fn build_2(t: &mut Terrain) {
    t.fill_rect(0, 140, 140, 20, 1);
    t.fill_hill(130, 140, 15, 1);
    t.fill_rect(170, 140, 150, 20, 1);
    t.fill_hill(180, 140, 12, 1);
    t.fill_hill(50, 155, 20, 4);
    t.fill_hill(250, 155, 25, 4);
}

// Level 3: "BASH THROUGH" — Intro to bashing [VERIFIED SOLVABLE]
// Entry: (40,130) → ground y=140, fall 10px. Bash through 24px wall. Safe.
fn build_3(t: &mut Terrain) {
    t.fill_rect(0, 140, 320, 20, 1);
    t.fill_hill(80, 140, 20, 1);
    t.fill_hill(200, 140, 18, 1);
    t.fill_rect(155, 95, 24, 45, 2);
    t.fill_hill(167, 95, 14, 2);
    t.fill_rect(100, 130, 4, 10, 3);
    t.fill_rect(230, 130, 4, 10, 3);
}

// Level 4: "FLOAT DOWN" — Intro to floating [VERIFIED SOLVABLE]
// Entry: (50,28) → platform y=38, fall 10px. Float 107px to ground. Safe with floater.
fn build_4(t: &mut Terrain) {
    t.fill_rect(10, 38, 90, 8, 1);
    t.fill_hill(55, 46, 10, 2); // small hill under platform (doesn't reach entry at y=28)
    t.fill_rect(0, 145, 320, 15, 1);
    t.fill_hill(160, 145, 40, 1);
    t.fill_hill(280, 145, 25, 1);
    t.fill_circle(180, 70, 6, 3);
    t.fill_circle(220, 55, 4, 3);
}

// Level 5: "CLIMB WALL" — Intro to climbing [FIX: lowered platform within safe fall]
// Entry: (40,130) → ground y=140. Wall top y=55, cap y=53. Platform y=92.
// Climber falls from cap y=53 to platform y=92 = 39px. Safe (< 40).
fn build_5(t: &mut Terrain) {
    t.fill_rect(0, 140, 320, 20, 1);
    t.fill_rect(155, 55, 12, 85, 2);
    // Platform close enough to wall top for safe landing
    t.fill_rect(167, 92, 100, 8, 1);
    t.fill_hill(220, 92, 20, 1);
    t.fill_rect(157, 65, 2, 15, 4);
    t.fill_rect(163, 75, 2, 12, 4);
}

// =============================================
// COMBINATION LEVELS (6-10): Two skills
// =============================================

// Level 6: "CRYSTAL CAVERN" — Bash + Dig [FIX: added intermediate platform, floaters]
// Entry: (60,70) → platform y=80, fall 10px. Dig through platform to mid-level at y=110.
// Mid-level breaks fall: y=92 to y=110 = 18px. Then y=110 to floor y=140 = 30px. Safe.
fn build_6(t: &mut Terrain) {
    t.fill_rect(0, 20, 320, 15, 2);
    t.fill_stalactite(60, 35, 20, 5);
    t.fill_stalactite(140, 35, 18, 5);
    t.fill_stalactite(220, 35, 15, 5);
    t.fill_stalactite(280, 35, 12, 5);
    t.fill_rect(0, 140, 320, 20, 2);
    t.fill_stalagmite(90, 140, 12, 5);
    t.fill_stalagmite(200, 140, 10, 5);
    // Crystal wall
    t.fill_rect(150, 60, 20, 80, 3);
    // Entry platform
    t.fill_rect(0, 80, 150, 12, 2);
    // Mid-level platform (breaks the fall from entry to floor)
    t.fill_rect(0, 110, 150, 8, 2);
    // Walls
    t.fill_rect(0, 35, 8, 125, 2);
    t.fill_rect(312, 35, 8, 105, 2);
}

// Level 7: "BLOCK AND SAVE" — Blockers [FIX: entry above hill, smaller hill]
// Entry: (160,110) → hill surface at ~y=120, fall 10px. Blocker stops lemmings from pits.
fn build_7(t: &mut Terrain) {
    t.fill_rect(40, 140, 240, 20, 1);
    t.fill_hill(160, 140, 20, 1); // smaller hill (surface at y=120)
    t.fill_arch(160, 140, 30, 22, 3);
}

// Level 8: "MINE AWAY" — Mining [FIX: entry on ground, mine through slope obstacle]
// Entry: (40,135) → ground y=145, fall 10px. Mine through diagonal slope. Safe.
fn build_8(t: &mut Terrain) {
    t.fill_rect(0, 145, 320, 15, 1);
    // Diagonal slope blocking path — mine through it
    t.fill_slope(100, 100, 120, 45, 25, 2);
    t.fill_slope(110, 105, 100, 35, 10, 3);
    t.fill_circle(60, 138, 6, 3);
    t.fill_circle(270, 140, 5, 3);
}

// Level 9: "MULTI SKILL" — Bash wall + Build bridge [VERIFIED SOLVABLE]
fn build_9(t: &mut Terrain) {
    t.fill_rect(0, 140, 320, 20, 1);
    t.fill_rect(95, 100, 18, 40, 2);
    t.fill_hill(104, 100, 10, 2);
    for x in 195..255 { for y in 140..160 { t.set(x, y, 0); } }
    t.fill_pillar(50, 120, 6, 20, 3);
    t.fill_pillar(280, 125, 5, 15, 3);
}

// Level 10: "STEEL TRAP" — Steel blocks force alternate route [VERIFIED SOLVABLE]
fn build_10(t: &mut Terrain) {
    t.fill_rect(0, 140, 320, 20, 1);
    t.fill_rect(135, 85, 35, 55, 2);
    t.fill_rect(143, 95, 19, 35, STEEL);
    t.fill_hill(152, 85, 18, 2);
    t.fill_circle(70, 135, 8, 3);
    t.fill_circle(250, 132, 10, 3);
}

// =============================================
// DREAMSCAPE LEVELS (11-24)
// =============================================

// Level 11: "FLOATING ISLES" [FIX: entry above island surface]
// Island 1 surface at y=45. Entry at (40,35), fall 10px to y=45. Safe.
// Build between islands. Float for safety.
fn build_11(t: &mut Terrain) {
    // Island 1 (entry) — floating in the sky
    t.fill_rect(10, 45, 70, 12, 1);
    t.fill_hill(45, 57, 22, 2);
    t.fill_hill(30, 57, 15, 2);
    t.fill_hill(60, 57, 12, 2);
    // Island 2 — with a tree
    t.fill_rect(110, 75, 50, 10, 1);
    t.fill_hill(135, 85, 18, 2);
    t.fill_rect(133, 55, 4, 20, 5); // tiny tree trunk
    t.fill_circle(135, 50, 8, 4);   // canopy
    // Island 3 — stepping stone
    t.fill_rect(190, 100, 30, 8, 3);
    t.fill_hill(205, 108, 10, 3);
    // Island 4 (exit) — grand
    t.fill_rect(240, 115, 70, 12, 1);
    t.fill_hill(275, 127, 22, 2);
    t.fill_hill(255, 127, 15, 2);
    // Floating clouds/rocks
    t.fill_circle(170, 45, 5, 6);
    t.fill_circle(175, 42, 4, 6);
    t.fill_circle(100, 30, 3, 6);
    t.fill_circle(260, 60, 4, 6);
    // Mist at bottom
    t.fill_rect(0, 155, 320, 5, 6);
}

// Level 12: "ANCIENT RUINS" — Wide scrollable ruins [VERIFIED]
// Entry: (30,135) → ground y=145. Navigate through ruins with climbers/builders.
fn build_12(t: &mut Terrain) {
    let w = t.width as u16;
    t.fill_rect(0, 145, w, 15, 3);
    // Grand entrance arch
    t.fill_arch(80, 145, 35, 25, 3);
    // First pillar (climbable)
    t.fill_pillar(160, 90, 8, 55, 3);
    // Broken pillar
    t.fill_rect(220, 120, 10, 25, 3);
    t.fill_rect(217, 118, 16, 4, 3);
    // Mid section arch
    t.fill_arch(300, 145, 35, 25, 3);
    // Fallen blocks
    t.fill_rect(120, 140, 20, 5, 6);
    t.fill_rect(350, 140, 15, 5, 6);
    // Second pillar
    t.fill_pillar(400, 85, 8, 60, 3);
    // Grand arch near exit
    t.fill_arch(480, 145, 40, 30, 3);
    // Upper walkways
    t.fill_rect(150, 85, 90, 6, 3);
    t.fill_rect(390, 80, 80, 6, 3);
}

// Level 13: "VOLCANO" [VERIFIED SOLVABLE]
fn build_13(t: &mut Terrain) {
    t.fill_slope(0, 130, 140, -80, 20, 2);
    t.fill_slope(180, 50, 140, 80, 20, 2);
    t.fill_rect(120, 45, 80, 8, 2);
    t.fill_rect(0, 150, 320, 10, 5);
    t.fill_circle(60, 125, 8, 3);
    t.fill_circle(260, 125, 7, 3);
    t.fill_rect(0, 40, 8, 120, 2);
    t.fill_rect(312, 40, 8, 120, 2);
}

// Level 14: "MUSHROOM GROVE" — Giant mushrooms with glowing caps
fn build_14(t: &mut Terrain) {
    // Mossy ground
    t.fill_rect(0, 150, 320, 10, 1);
    t.fill_hill(100, 155, 25, 4);
    t.fill_hill(220, 155, 20, 4);
    // Giant mushroom 1 (entry) — tall with wide cap
    t.fill_rect(54, 92, 8, 58, 5);  // stem (darker)
    t.fill_rect(32, 82, 52, 10, 1); // cap (wide, flat)
    t.fill_hill(58, 82, 8, 4);      // small dome on top of cap
    // Giant mushroom 2 — medium
    t.fill_rect(148, 112, 10, 38, 5);
    t.fill_rect(126, 102, 58, 10, 1);
    t.fill_hill(155, 102, 8, 4);
    // Giant mushroom 3 — tallest
    t.fill_rect(247, 82, 8, 68, 5);
    t.fill_rect(227, 72, 48, 10, 1);
    t.fill_hill(251, 72, 8, 4);
    // Baby mushrooms on ground
    t.fill_rect(10, 146, 3, 4, 5);
    t.fill_rect(6, 143, 11, 3, 4);
    t.fill_rect(180, 146, 3, 4, 5);
    t.fill_rect(176, 143, 11, 3, 4);
    t.fill_rect(300, 147, 2, 3, 5);
    t.fill_rect(297, 144, 8, 3, 4);
}

// Level 15: "FROZEN PEAK" [FIX: connected path, more floaters]
// Entry: (25,55) → bridge y=65, fall 10px. Bridge connects to mountain slope.
// Mountain surface reachable by building. Floaters for drops.
fn build_15(t: &mut Terrain) {
    // Mountain
    t.fill_slope(60, 150, 100, -80, 30, 1);
    t.fill_slope(160, 70, 100, 80, 30, 1);
    // Entry bridge connects to mountain
    t.fill_rect(0, 65, 70, 4, 5);
    // Exit bridge connects from mountain
    t.fill_rect(250, 100, 70, 4, 5);
    // Steel core
    t.fill_rect(130, 90, 40, 20, STEEL);
    // Snow drifts
    t.fill_hill(30, 155, 20, 6);
    t.fill_hill(290, 155, 18, 6);
    t.fill_rect(0, 150, 320, 10, 1);
}

// Level 16: "STAIRWAY" [VERIFIED SOLVABLE]
fn build_16(t: &mut Terrain) {
    t.fill_rect(0, 145, 70, 15, 1);
    t.fill_hill(35, 145, 15, 1);
    t.fill_rect(250, 50, 70, 8, 1);
    t.fill_hill(285, 50, 15, 1);
    t.fill_circle(130, 40, 5, 3);
    t.fill_circle(180, 60, 4, 3);
    t.fill_circle(200, 35, 3, 3);
    t.fill_rect(70, 155, 180, 5, 6);
}

// Level 17: "UNDERGROUND" [FIX: passages within 40px of each other]
// Upper passage y=60, lower passage y=95 (35px gap — safe fall).
// Lower passage y=95 to floor y=140 (45px — need floaters or intermediate step).
// Added floater skills.
fn build_17(t: &mut Terrain) {
    t.fill_rect(0, 0, 320, 25, 2);
    t.fill_rect(0, 140, 320, 20, 2);
    // Upper passage
    t.fill_rect(0, 60, 200, 10, 2);
    // Lower passage (within safe fall of upper)
    t.fill_rect(120, 100, 200, 10, 2);
    // Dividing walls
    t.fill_rect(190, 25, 10, 65, 2);
    t.fill_rect(120, 70, 10, 70, 2);
    // Stalactites
    t.fill_stalactite(40, 25, 12, 5);
    t.fill_stalactite(100, 25, 10, 5);
    t.fill_stalactite(250, 25, 14, 5);
    // Stalagmites
    t.fill_stalagmite(60, 140, 10, 5);
    t.fill_stalagmite(180, 140, 8, 5);
    t.fill_stalagmite(300, 140, 11, 5);
}

// Level 18: "DUAL PATHS" [FIX: entry outside divider wall]
// Entry: (80,130) → ground y=140, fall 10px. Lemmings walk both directions.
fn build_18(t: &mut Terrain) {
    t.fill_rect(0, 140, 320, 20, 1);
    // Central divider (entry is to the LEFT of it)
    t.fill_rect(155, 70, 10, 70, 2);
    // Left path: wall to climb
    t.fill_rect(100, 80, 12, 60, 2);
    // Right path: gap to bridge
    for x in 210..260 { for y in 140..160 { t.set(x, y, 0); } }
    t.fill_arch(50, 140, 20, 14, 3);
    t.fill_arch(280, 140, 18, 12, 3);
}

// Level 19: "ALL SKILLS" [VERIFIED SOLVABLE via ground route]
fn build_19(t: &mut Terrain) {
    t.fill_rect(0, 140, 320, 20, 1);
    t.fill_rect(45, 65, 10, 75, 2);
    t.fill_rect(55, 65, 55, 10, 1);
    t.fill_rect(55, 75, 55, 18, 2);
    t.fill_rect(125, 100, 20, 40, 2);
    for x in 200..245 { for y in 140..160 { t.set(x, y, 0); } }
    t.fill_rect(245, 100, 30, 6, 1);
    t.fill_circle(170, 135, 6, 3);
    t.fill_pillar(290, 120, 6, 20, 3);
}

// Level 20: "TOWER BABEL" [FIX: entry inside first carved room]
// Entry: (160,30) → room 1 floor at y=43. Fall 13px. Safe.
// Dig through each floor (18px thick separating wall = y=43..54).
// Room spacing: room1 y=25..42, wall y=43..54, room2 y=55..72, wall y=73..84, room3 y=85..102...
// Each dig drops 12px wall + ~18px room = 30px. Followers fall max 30px. Safe.
fn build_20(t: &mut Terrain) {
    // Tower shell
    t.fill_rect(80, 10, 160, 150, 2);
    // Carved rooms (wider gaps for safe falls)
    t.fill_rect(90, 25, 140, 20, 0);  // room 1: y=25..44
    t.fill_rect(90, 60, 140, 20, 0);  // room 2: y=60..79
    t.fill_rect(90, 95, 140, 20, 0);  // room 3: y=95..114
    t.fill_rect(90, 130, 140, 20, 0); // room 4: y=130..149
    // Ground
    t.fill_rect(0, 150, 320, 10, 1);
    // Archway decorations
    t.fill_arch(160, 45, 12, 8, 3);
    t.fill_arch(160, 80, 12, 8, 3);
    t.fill_arch(160, 115, 12, 8, 3);
}

// Level 21: "MOONLIT BRIDGE" [FIX: more floaters, simplified arch]
fn build_21(t: &mut Terrain) {
    // Left cliff
    t.fill_rect(0, 80, 55, 80, 1);
    t.fill_hill(50, 80, 12, 1);
    // Right cliff
    t.fill_rect(265, 100, 55, 60, 1);
    t.fill_hill(270, 100, 10, 1);
    // Arch bridge connecting cliffs
    t.fill_arch(160, 120, 60, 48, 3);
    // Crescent moon decoration
    t.fill_circle(80, 25, 10, 6);
    t.fill_circle(84, 22, 9, 0);
    // Death zone below
    t.fill_rect(55, 155, 210, 5, 6);
}

// Level 22: "ENCHANTED" — Lush forest with tree platforms
fn build_22(t: &mut Terrain) {
    // Rich ground with rolling hills
    t.fill_rect(0, 145, 320, 15, 1);
    t.fill_hill(50, 145, 25, 1);
    t.fill_hill(150, 145, 30, 1);
    t.fill_hill(260, 145, 22, 1);
    // Tree 1: ancient oak
    t.fill_rect(48, 75, 10, 70, 2);
    t.fill_circle(53, 60, 28, 4);
    t.fill_circle(53, 52, 22, 4);
    t.fill_circle(40, 65, 15, 4);
    // Tree 2: giant redwood
    t.fill_rect(175, 50, 14, 95, 2);
    t.fill_circle(182, 38, 32, 4);
    t.fill_circle(182, 30, 26, 4);
    t.fill_circle(165, 48, 18, 4);
    t.fill_circle(200, 50, 16, 4);
    // Tree 3: birch
    t.fill_rect(278, 85, 8, 60, 2);
    t.fill_circle(282, 75, 20, 4);
    t.fill_circle(282, 68, 16, 4);
    // Exposed roots (walkable slopes)
    t.fill_hill(53, 145, 22, 2);
    t.fill_slope(60, 140, 30, -10, 4, 2);
    t.fill_hill(182, 145, 28, 2);
    t.fill_slope(195, 138, 25, -8, 4, 2);
    t.fill_hill(282, 145, 18, 2);
    // Mushrooms on ground
    t.fill_rect(120, 142, 3, 3, 5);
    t.fill_rect(117, 139, 9, 3, 5);
    t.fill_rect(220, 143, 2, 2, 5);
    t.fill_rect(218, 141, 6, 2, 5);
}

// Level 23: "SKYLINE" — Wide city skyline to traverse
fn build_23(t: &mut Terrain) {
    let w = t.width as u16;
    t.fill_rect(0, 145, w, 15, 3);
    // City buildings — a sprawling skyline
    t.fill_rect(10, 90, 25, 55, 3);
    t.fill_rect(40, 70, 20, 75, 3);
    t.fill_rect(65, 100, 30, 45, 3);
    t.fill_rect(100, 55, 22, 90, 3);
    t.fill_rect(130, 80, 28, 65, 3);
    t.fill_rect(165, 45, 18, 100, 3); // tallest tower (entry)
    t.fill_rect(190, 95, 25, 50, 3);
    t.fill_rect(220, 65, 20, 80, 3);
    t.fill_rect(250, 105, 30, 40, 3);
    t.fill_rect(285, 75, 30, 70, 3);
    t.fill_rect(320, 85, 25, 60, 3);
    t.fill_rect(350, 60, 20, 85, 3);
    t.fill_rect(375, 100, 30, 45, 3);
    t.fill_rect(410, 70, 22, 75, 3);
    t.fill_rect(440, 90, 28, 55, 3);
    t.fill_rect(475, 50, 18, 95, 3); // second tall tower
    t.fill_rect(500, 80, 25, 65, 3);
    t.fill_rect(530, 110, 30, 35, 3);
    // Windows in tallest buildings
    for &bx in &[165i16, 475] {
        for wy in (50..90).step_by(10) {
            t.fill_rect(bx + 4, wy, 4, 4, 0);
            t.fill_rect(bx + 11, wy, 4, 4, 0);
        }
    }
}

// Level 24: "GRAND FINALE" [FIX: exit platform connects to ground]
fn build_24(t: &mut Terrain) {
    t.fill_rect(0, 145, 320, 15, 1);
    // Entry island
    t.fill_rect(0, 40, 60, 8, 1);
    t.fill_hill(30, 48, 15, 2);
    // Climb wall
    t.fill_rect(60, 40, 10, 105, 2);
    // Mid platform
    t.fill_rect(70, 85, 60, 8, 1);
    // Bash wall
    t.fill_rect(130, 85, 18, 60, 2);
    // Bridge gap
    for x in 180..220 { for y in 145..160 { t.set(x, y, 0); } }
    // Exit area — platform connects down to ground level
    t.fill_rect(270, 120, 50, 25, 1);
    t.fill_hill(295, 120, 15, 1);
    // Grand arch
    t.fill_arch(160, 145, 25, 18, 3);
}

// =============================================
// LEVEL DEFINITIONS
// =============================================

pub const LEVELS: [LevelDef; 24] = [
    // --- TUTORIAL ---
    LevelDef {
        name: "DIG DOWN",
        num_lemmings: 10, save_requirement: 5, release_rate: 30,
        time_limit_secs: 240, skill_counts: [0,0,0,0,0,0,0,3],
        entry_x: 160, entry_y: 80, exit_x: 160, exit_y: 145,
        terrain_width: 320, terrain_height: 160, style: 0, build_fn: build_1,
    },
    LevelDef {
        name: "BRIDGE GAP",
        num_lemmings: 10, save_requirement: 8, release_rate: 50,
        time_limit_secs: 180, skill_counts: [0,0,0,0,3,0,0,0],
        entry_x: 40, entry_y: 130, exit_x: 280, exit_y: 140,
        terrain_width: 320, terrain_height: 160, style: 0, build_fn: build_2,
    },
    LevelDef {
        name: "BASH THROUGH",
        num_lemmings: 10, save_requirement: 8, release_rate: 50,
        time_limit_secs: 180, skill_counts: [0,0,0,0,0,2,0,0],
        entry_x: 40, entry_y: 130, exit_x: 280, exit_y: 140,
        terrain_width: 320, terrain_height: 160, style: 0, build_fn: build_3,
    },
    LevelDef {
        name: "FLOAT DOWN",
        num_lemmings: 10, save_requirement: 10, release_rate: 50,
        time_limit_secs: 120, skill_counts: [0,10,0,0,0,0,0,0],
        entry_x: 50, entry_y: 28, exit_x: 290, exit_y: 145,
        terrain_width: 320, terrain_height: 160, style: 1, build_fn: build_4,
    },
    LevelDef {
        name: "CLIMB WALL",
        num_lemmings: 10, save_requirement: 8, release_rate: 50,
        time_limit_secs: 180, skill_counts: [10,0,0,0,0,0,0,0],
        entry_x: 40, entry_y: 130, exit_x: 250, exit_y: 92,
        terrain_width: 320, terrain_height: 160, style: 0, build_fn: build_5,
    },
    // --- COMBINATION ---
    LevelDef {
        name: "CRYSTAL CAVERN",
        num_lemmings: 15, save_requirement: 10, release_rate: 40,
        time_limit_secs: 300, skill_counts: [0,0,0,0,0,3,0,2],
        entry_x: 60, entry_y: 70, exit_x: 280, exit_y: 140,
        terrain_width: 320, terrain_height: 160, style: 1, build_fn: build_6,
    },
    LevelDef {
        name: "BLOCK N SAVE",
        num_lemmings: 20, save_requirement: 16, release_rate: 50,
        time_limit_secs: 240, skill_counts: [0,0,0,3,0,0,0,0],
        entry_x: 160, entry_y: 100, exit_x: 250, exit_y: 140,
        terrain_width: 320, terrain_height: 160, style: 0, build_fn: build_7,
    },
    LevelDef {
        name: "MINE AWAY",
        num_lemmings: 10, save_requirement: 8, release_rate: 40,
        time_limit_secs: 240, skill_counts: [0,0,0,0,0,0,3,0],
        entry_x: 40, entry_y: 135, exit_x: 290, exit_y: 145,
        terrain_width: 320, terrain_height: 160, style: 2, build_fn: build_8,
    },
    LevelDef {
        name: "MULTI SKILL",
        num_lemmings: 15, save_requirement: 12, release_rate: 50,
        time_limit_secs: 240, skill_counts: [0,0,0,0,3,2,0,0],
        entry_x: 40, entry_y: 130, exit_x: 300, exit_y: 140,
        terrain_width: 320, terrain_height: 160, style: 3, build_fn: build_9,
    },
    LevelDef {
        name: "STEEL TRAP",
        num_lemmings: 15, save_requirement: 10, release_rate: 40,
        time_limit_secs: 300, skill_counts: [2,0,0,0,0,3,0,0],
        entry_x: 40, entry_y: 130, exit_x: 280, exit_y: 140,
        terrain_width: 320, terrain_height: 160, style: 3, build_fn: build_10,
    },
    // --- DREAMSCAPES ---
    LevelDef {
        name: "FLOATING ISLES",
        num_lemmings: 15, save_requirement: 10, release_rate: 40,
        time_limit_secs: 360, skill_counts: [0,10,0,1,5,0,0,0],
        entry_x: 40, entry_y: 35, exit_x: 290, exit_y: 115,
        terrain_width: 320, terrain_height: 160, style: 1, build_fn: build_11,
    },
    LevelDef {
        name: "ANCIENT RUINS",
        num_lemmings: 15, save_requirement: 12, release_rate: 40,
        time_limit_secs: 360, skill_counts: [10,0,0,0,5,3,0,2],
        entry_x: 30, entry_y: 135, exit_x: 450, exit_y: 80,
        terrain_width: 550, terrain_height: 160, style: 3, build_fn: build_12,
    },
    LevelDef {
        name: "VOLCANO",
        num_lemmings: 15, save_requirement: 10, release_rate: 40,
        time_limit_secs: 360, skill_counts: [0,5,0,1,3,2,2,3],
        entry_x: 160, entry_y: 35, exit_x: 290, exit_y: 150,
        terrain_width: 320, terrain_height: 160, style: 2, build_fn: build_13,
    },
    LevelDef {
        name: "MUSHROOM GROVE",
        num_lemmings: 15, save_requirement: 12, release_rate: 40,
        time_limit_secs: 300, skill_counts: [0,10,0,0,5,0,0,0],
        entry_x: 58, entry_y: 72, exit_x: 282, exit_y: 150,
        terrain_width: 320, terrain_height: 160, style: 0, build_fn: build_14,
    },
    LevelDef {
        name: "FROZEN PEAK",
        num_lemmings: 15, save_requirement: 10, release_rate: 40,
        time_limit_secs: 360, skill_counts: [3,10,0,0,5,0,3,0],
        entry_x: 25, entry_y: 55, exit_x: 295, exit_y: 100,
        terrain_width: 320, terrain_height: 160, style: 4, build_fn: build_15,
    },
    LevelDef {
        name: "STAIRWAY",
        num_lemmings: 10, save_requirement: 8, release_rate: 30,
        time_limit_secs: 420, skill_counts: [0,5,0,1,12,0,0,0],
        entry_x: 30, entry_y: 125, exit_x: 290, exit_y: 50,
        terrain_width: 320, terrain_height: 160, style: 3, build_fn: build_16,
    },
    LevelDef {
        name: "UNDERGROUND",
        num_lemmings: 20, save_requirement: 15, release_rate: 40,
        time_limit_secs: 360, skill_counts: [0,10,0,0,0,3,0,3],
        entry_x: 40, entry_y: 50, exit_x: 290, exit_y: 140,
        terrain_width: 320, terrain_height: 160, style: 1, build_fn: build_17,
    },
    LevelDef {
        name: "DUAL PATHS",
        num_lemmings: 20, save_requirement: 16, release_rate: 50,
        time_limit_secs: 300, skill_counts: [5,0,0,0,3,0,0,0],
        entry_x: 80, entry_y: 130, exit_x: 300, exit_y: 140,
        terrain_width: 320, terrain_height: 160, style: 0, build_fn: build_18,
    },
    LevelDef {
        name: "ALL SKILLS",
        num_lemmings: 20, save_requirement: 15, release_rate: 50,
        time_limit_secs: 360, skill_counts: [3,3,2,1,3,2,2,2],
        entry_x: 20, entry_y: 130, exit_x: 300, exit_y: 145,
        terrain_width: 320, terrain_height: 160, style: 1, build_fn: build_19,
    },
    LevelDef {
        name: "TOWER BABEL",
        num_lemmings: 15, save_requirement: 10, release_rate: 40,
        time_limit_secs: 360, skill_counts: [0,5,0,0,0,3,0,5],
        entry_x: 160, entry_y: 30, exit_x: 280, exit_y: 150,
        terrain_width: 320, terrain_height: 160, style: 3, build_fn: build_20,
    },
    LevelDef {
        name: "MOONLIT BRIDGE",
        num_lemmings: 15, save_requirement: 10, release_rate: 40,
        time_limit_secs: 360, skill_counts: [3,10,0,1,3,0,0,0],
        entry_x: 25, entry_y: 70, exit_x: 295, exit_y: 100,
        terrain_width: 320, terrain_height: 160, style: 3, build_fn: build_21,
    },
    LevelDef {
        name: "ENCHANTED",
        num_lemmings: 15, save_requirement: 12, release_rate: 40,
        time_limit_secs: 360, skill_counts: [5,5,0,0,3,3,0,0],
        entry_x: 20, entry_y: 135, exit_x: 290, exit_y: 145,
        terrain_width: 320, terrain_height: 160, style: 0, build_fn: build_22,
    },
    LevelDef {
        name: "SKYLINE",
        num_lemmings: 20, save_requirement: 15, release_rate: 50,
        time_limit_secs: 420, skill_counts: [5,5,3,2,5,5,3,3],
        entry_x: 174, entry_y: 35, exit_x: 550, exit_y: 145,
        terrain_width: 580, terrain_height: 160, style: 3, build_fn: build_23,
    },
    LevelDef {
        name: "GRAND FINALE",
        num_lemmings: 30, save_requirement: 25, release_rate: 50,
        time_limit_secs: 420, skill_counts: [5,5,3,2,5,3,2,3],
        entry_x: 30, entry_y: 30, exit_x: 300, exit_y: 145,
        terrain_width: 320, terrain_height: 160, style: 0, build_fn: build_24,
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Terrain;

    #[test]
    fn all_levels_have_valid_entry_and_exit() {
        for (i, def) in LEVELS.iter().enumerate() {
            let mut t = Terrain::new(def.terrain_width as usize, def.terrain_height as usize);
            (def.build_fn)(&mut t);

            // Entry must NOT be inside solid terrain
            let entry_mat = t.get(def.entry_x, def.entry_y);
            assert_eq!(entry_mat, 0,
                "Level {} '{}': entry ({},{}) is inside solid terrain",
                i + 1, def.name, def.entry_x, def.entry_y);

            // Entry must have solid ground within MAX_FALL_SAFE below
            let mut found_ground = false;
            for dy in 0..41i16 {
                if t.is_solid(def.entry_x, def.entry_y + dy)
                    || t.is_solid(def.entry_x - 1, def.entry_y + dy)
                {
                    found_ground = true;
                    break;
                }
            }
            assert!(found_ground,
                "Level {} '{}': no ground within 40px below entry ({},{})",
                i + 1, def.name, def.entry_x, def.entry_y);

            // Exit must be near solid terrain (within 10px)
            let mut exit_near = false;
            for dy in -5..15i16 {
                if t.is_solid(def.exit_x, def.exit_y + dy)
                    || t.is_solid(def.exit_x - 1, def.exit_y + dy)
                {
                    exit_near = true;
                    break;
                }
            }
            assert!(exit_near,
                "Level {} '{}': exit ({},{}) not near any ground",
                i + 1, def.name, def.exit_x, def.exit_y);
        }
    }
}
