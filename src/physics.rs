use crate::level::Terrain;

/// Check if there's solid ground at the lemming's feet position.
/// The lemming's y coordinate IS on the solid ground pixel.
pub fn has_ground(terrain: &Terrain, x: i16, y: i16) -> bool {
    terrain.is_solid(x - 1, y) || terrain.is_solid(x, y)
}

/// Check if the terrain ahead is a wall (too high to step over).
/// A wall is 3+ solid pixels above the lemming's ground level.
pub fn wall_ahead(terrain: &Terrain, x: i16, y: i16, dir: i16) -> bool {
    let ahead = x + dir;
    // Wall if solid at y-1, y-2, AND y-3 (can't step over 3+ pixel obstacle)
    terrain.is_solid(ahead, y)
        && terrain.is_solid(ahead, y - 1)
        && terrain.is_solid(ahead, y - 2)
        && terrain.is_solid(ahead, y - 3)
}

/// Check if there's a step ahead that the lemming can walk up (1-2 pixels).
/// Returns the step height to climb, or 0 if flat/no step.
pub fn step_height(terrain: &Terrain, x: i16, y: i16, dir: i16) -> i16 {
    let ahead = x + dir;

    // If the next column is air at feet level, no step
    if !terrain.is_solid(ahead, y) {
        return 0;
    }

    // Ground ahead is at least at feet level. Check if it's higher.
    if !terrain.is_solid(ahead, y - 1) {
        // y is solid but y-1 is air: same ground level, flat terrain
        return 0;
    }

    // y and y-1 are solid ahead. Is it a 1-pixel step?
    if !terrain.is_solid(ahead, y - 2) {
        return 1;
    }

    // y, y-1, y-2 are solid. Is it a 2-pixel step?
    if !terrain.is_solid(ahead, y - 3) {
        return 2;
    }

    // 3+ solid pixels = wall, handled by wall_ahead
    0
}

/// Check if there's a ceiling above the lemming (10 pixels up).
pub fn ceiling_above(terrain: &Terrain, x: i16, y: i16) -> bool {
    terrain.is_solid(x - 1, y - 10) || terrain.is_solid(x, y - 10)
}

/// Check if terrain ahead has any solid pixels in a column at body height (for basher).
/// Skips ground level (dy=0) so the basher stops when the wall is gone.
pub fn terrain_ahead_column(terrain: &Terrain, x: i16, y: i16, dir: i16, height: i16) -> bool {
    let check_x = x + dir * 3;
    for dy in 1..=height {
        if terrain.is_solid(check_x, y - dy) {
            return true;
        }
    }
    false
}

/// Check if there's any steel in a region.
pub fn steel_in_region(terrain: &Terrain, x: i16, y: i16, w: i16, h: i16) -> bool {
    for dy in 0..h {
        for dx in 0..w {
            if terrain.is_steel(x + dx, y + dy) {
                return true;
            }
        }
    }
    false
}
