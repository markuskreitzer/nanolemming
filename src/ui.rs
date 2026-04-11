use crate::render::HUD_Y;

pub const SKILL_NAMES: [&str; 8] = ["CLM", "FLT", "EXP", "BLK", "BLD", "BSH", "MIN", "DIG"];

// Level select grid layout (shared between rendering and click detection)
pub const LS_COLS: usize = 5;
pub const LS_CELL_W: usize = 60;
pub const LS_CELL_H: usize = 32;
pub const LS_START_X: usize = 10;
pub const LS_START_Y: usize = 30;

pub const BTN_W: usize = 34;
pub const BTN_H: usize = 18;
pub const BTN_Y: usize = HUD_Y + 1;
pub const BTN_GAP: usize = 2;
pub const BTN_START_X: usize = 3;

// Maps skill index (0-7) to sprite animation index for the icon
pub const SKILL_SPRITE_MAP: [usize; 8] = [
    2, // CLM → CLIMB sprites
    3, // FLT → FLOAT sprites
    9, // EXP → EXPLODE sprites
    8, // BLK → BLOCK sprites
    4, // BLD → BUILD sprites
    5, // BSH → BASH sprites
    6, // MIN → MINE sprites
    7, // DIG → DIG sprites
];

/// Returns which skill button (0-7) was clicked, or None.
pub fn skill_button_at(mouse_x: i16, mouse_y: i16) -> Option<usize> {
    let mx = mouse_x as usize;
    let my = mouse_y as usize;

    if my < BTN_Y || my >= BTN_Y + BTN_H {
        return None;
    }

    for i in 0..8 {
        let bx = BTN_START_X + i * (BTN_W + BTN_GAP);
        if mx >= bx && mx < bx + BTN_W {
            return Some(i);
        }
    }
    None
}

/// Check if a point is in the play area (not the HUD).
pub fn is_in_play_area(mouse_y: i16) -> bool {
    (mouse_y as usize) < HUD_Y
}

/// Returns the world x coordinate from a screen x and scroll offset.
pub fn screen_to_world_x(screen_x: i16, scroll_x: i16) -> i16 {
    screen_x + scroll_x
}
