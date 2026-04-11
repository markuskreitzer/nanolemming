use crate::color;
use crate::font;
use crate::game::{GamePhase, GameState};
use crate::lemming::{Dir, State as LState};
use crate::sprites;
use crate::ui;

/// Stack-allocated string buffer to avoid heap allocations in the render loop.
struct StackBuf {
    buf: [u8; 32],
    len: usize,
}

impl StackBuf {
    fn new() -> Self { Self { buf: [0; 32], len: 0 } }
    fn clear(&mut self) { self.len = 0; }
    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}

impl core::fmt::Write for StackBuf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let bytes = s.as_bytes();
        let space = self.buf.len() - self.len;
        let n = bytes.len().min(space);
        self.buf[self.len..self.len + n].copy_from_slice(&bytes[..n]);
        self.len += n;
        Ok(())
    }
}

pub const SCREEN_W: usize = 320;
pub const SCREEN_H: usize = 200;
pub const PLAY_H: usize = 160;
pub const HUD_Y: usize = 160;
pub const HUD_H: usize = 40;

pub fn render(buf: &mut [u32], game: &GameState) {
    match game.phase {
        GamePhase::Title => render_title(buf, game),
        GamePhase::Help => render_help(buf, game),
        GamePhase::LevelSelect => render_level_select(buf, game),
        GamePhase::Playing => render_playing(buf, game),
        GamePhase::Paused => render_playing_with_overlay(buf, game),
        GamePhase::LevelComplete => render_level_result(buf, game, true),
        GamePhase::LevelFailed => render_level_result(buf, game, false),
        GamePhase::GameWon => render_game_won(buf, game),
        GamePhase::Quit => {}
    }

    // Cheat message overlay
    if game.cheat_msg_timer > 0 {
        let msg = game.cheat_msg;
        let tx = (SCREEN_W - msg.len() * 5) / 2;
        draw_rect(buf, tx.saturating_sub(4), 90, msg.len() * 5 + 8, 14, 0x004400);
        font::draw_text(buf, SCREEN_W, msg, tx, 93, 0x44FF44);
    }

    // Screen shake (shifts rows horizontally)
    if game.screen_shake > 0 {
        let intensity = game.screen_shake as i32;
        for y in 0..SCREEN_H {
            let offset = ((y as i32 + game.tick_counter as i32) * 7 % (intensity * 2 + 1)) - intensity;
            if offset != 0 {
                let row_start = y * SCREEN_W;
                if offset > 0 {
                    let off = offset as usize;
                    buf.copy_within(row_start..row_start + SCREEN_W - off, row_start + off);
                    for x in 0..off { buf[row_start + x] = 0; }
                } else {
                    let off = (-offset) as usize;
                    buf.copy_within(row_start + off..row_start + SCREEN_W, row_start);
                    for x in SCREEN_W - off..SCREEN_W { buf[row_start + x] = 0; }
                }
            }
        }
    }

    // Subtle vignette (darken edges of play area for atmosphere)
    if matches!(game.phase, GamePhase::Playing | GamePhase::Paused) {
        // Only apply to outer edges using a simpler approach — top/bottom/left/right strips
        let v_strength = 15u32;
        for y in 0..PLAY_H {
            let vy = if y < 20 { (20 - y) as u32 } else if y > PLAY_H - 20 { (y - (PLAY_H - 20)) as u32 } else { 0 };
            for x in 0..SCREEN_W {
                let vx = if x < 30 { (30 - x) as u32 } else if x > SCREEN_W - 30 { (x - (SCREEN_W - 30)) as u32 } else { 0 };
                let amt = ((vx + vy) * v_strength / 30).min(25);
                if amt > 1 {
                    let idx = y * SCREEN_W + x;
                    let c = buf[idx];
                    let r = ((c >> 16) & 0xFF).saturating_sub(amt);
                    let g = ((c >> 8) & 0xFF).saturating_sub(amt);
                    let b = (c & 0xFF).saturating_sub(amt);
                    buf[idx] = (r << 16) | (g << 8) | b;
                }
            }
        }
    }

    // Fade-in overlay (darkens screen, diminishes over time)
    if game.fade > 0 {
        let darkness = game.fade as u32;
        for pixel in buf.iter_mut() {
            let r = ((*pixel >> 16) & 0xFF).saturating_sub(darkness * 13);
            let g = ((*pixel >> 8) & 0xFF).saturating_sub(darkness * 13);
            let b = (*pixel & 0xFF).saturating_sub(darkness * 13);
            *pixel = (r << 16) | (g << 8) | b;
        }
    }
}

fn clear(buf: &mut [u32], color: u32) {
    for p in buf.iter_mut() {
        *p = color;
    }
}

fn draw_pixel(buf: &mut [u32], x: i16, y: i16, c: u32) {
    if x >= 0 && y >= 0 && (x as usize) < SCREEN_W && (y as usize) < SCREEN_H {
        buf[y as usize * SCREEN_W + x as usize] = c;
    }
}

fn draw_rect(buf: &mut [u32], x: usize, y: usize, w: usize, h: usize, c: u32) {
    for dy in 0..h {
        for dx in 0..w {
            let px = x + dx;
            let py = y + dy;
            if px < SCREEN_W && py < SCREEN_H {
                buf[py * SCREEN_W + px] = c;
            }
        }
    }
}

fn draw_rect_outline(buf: &mut [u32], x: usize, y: usize, w: usize, h: usize, c: u32) {
    for dx in 0..w {
        if x + dx < SCREEN_W {
            if y < SCREEN_H { buf[y * SCREEN_W + x + dx] = c; }
            if y + h - 1 < SCREEN_H { buf[(y + h - 1) * SCREEN_W + x + dx] = c; }
        }
    }
    for dy in 0..h {
        if y + dy < SCREEN_H {
            if x < SCREEN_W { buf[(y + dy) * SCREEN_W + x] = c; }
            if x + w - 1 < SCREEN_W { buf[(y + dy) * SCREEN_W + x + w - 1] = c; }
        }
    }
}

fn draw_sprite(buf: &mut [u32], sprite: &[u8], sx: i16, sy: i16, flip_h: bool) {
    for row in 0..sprites::SPRITE_H {
        for col in 0..sprites::SPRITE_W {
            let src_col = if flip_h { sprites::SPRITE_W - 1 - col } else { col };
            let pixel = sprite[row * sprites::SPRITE_W + src_col];
            if pixel > 0 {
                let c = color::SPRITE_PALETTE[pixel as usize];
                draw_pixel(buf, sx + col as i16, sy + row as i16, c);
            }
        }
    }
}

fn render_terrain(buf: &mut [u32], game: &GameState) {
    let terrain = &game.terrain;
    let style = game.style as usize;
    let palette = &color::TERRAIN_PALETTES[style.min(color::TERRAIN_PALETTES.len() - 1)];
    let scroll = game.scroll_x as usize;

    for y in 0..PLAY_H.min(terrain.height) {
        for x in 0..SCREEN_W {
            let tx = scroll + x;
            if tx < terrain.width {
                let mat = terrain.pixels[y * terrain.width + tx];
                if mat > 0 {
                    let base = if mat == crate::level::STEEL {
                        color::STEEL_COLOR
                    } else {
                        palette[(mat as usize).min(palette.len() - 1)]
                    };

                    // Edge highlighting
                    let above = if y > 0 { terrain.pixels[(y - 1) * terrain.width + tx] } else { 0 };
                    let is_top_edge = above == 0;
                    let c = if is_top_edge {
                        brighten(base, 40)
                    } else if y + 1 < terrain.height && terrain.pixels[(y + 1) * terrain.width + tx] == 0 {
                        darken(base, 20)
                    } else {
                        if (tx + y) % 4 == 0 { darken(base, 8) } else { base }
                    };
                    buf[y * SCREEN_W + x] = c;

                    // Grass tuft on top edges (style 0=dirt, 3=pillar have grass)
                    if is_top_edge && (style == 0 || style == 3) && mat != crate::level::STEEL {
                        // Draw small grass blades above the terrain
                        let hash = (tx * 7 + 3) % 5;
                        if hash < 3 && y > 0 {
                            let grass_colors = [0x3DA832, 0x4CC43A, 0x2D8A22];
                            let gc = grass_colors[hash % grass_colors.len()];
                            draw_pixel(buf, x as i16, (y - 1) as i16, gc);
                            if hash == 0 && y > 1 {
                                draw_pixel(buf, x as i16, (y - 2) as i16, gc);
                            }
                        }
                    }
                }
            }
        }
    }
}

fn brighten(c: u32, amt: u32) -> u32 {
    let r = (((c >> 16) & 0xFF) + amt).min(255);
    let g = (((c >> 8) & 0xFF) + amt).min(255);
    let b = ((c & 0xFF) + amt).min(255);
    (r << 16) | (g << 8) | b
}

fn darken(c: u32, amt: u32) -> u32 {
    let r = ((c >> 16) & 0xFF).saturating_sub(amt);
    let g = ((c >> 8) & 0xFF).saturating_sub(amt);
    let b = (c & 0xFF).saturating_sub(amt);
    (r << 16) | (g << 8) | b
}

fn render_entry_exit(buf: &mut [u32], game: &GameState) {
    let scroll = game.scroll_x;

    // Draw entry (trapdoor) with open/close animation
    let ex = game.entry_x - scroll - 7;
    let ey = game.entry_y - 14;
    let releasing = game.lemmings_released < game.total_lemmings;
    let door_open = releasing && (game.tick_counter / 8) % 4 < 3;

    // Frame
    draw_rect(buf, ex.max(0) as usize, ey.max(0) as usize, 14, 4, color::ENTRY_COLOR);
    draw_rect(buf, ex.max(0) as usize, (ey + 4).max(0) as usize, 4, 8, color::ENTRY_COLOR);
    draw_rect(buf, (ex + 10).max(0) as usize, (ey + 4).max(0) as usize, 4, 8, color::ENTRY_COLOR);

    if door_open {
        // Door open — dark opening
        draw_rect(buf, (ex + 4).max(0) as usize, (ey + 4).max(0) as usize, 6, 6, 0x221100);
        // Flashing release indicator
        let indicator = if game.tick_counter % 10 < 5 { 0xFFFF44 } else { 0xBBAA22 };
        draw_pixel(buf, ex + 7, ey + 10, indicator);
    } else {
        // Door closed
        draw_rect(buf, (ex + 4).max(0) as usize, (ey + 4).max(0) as usize, 6, 2, darken(color::ENTRY_COLOR, 30));
        draw_rect(buf, (ex + 4).max(0) as usize, (ey + 6).max(0) as usize, 6, 4, darken(color::ENTRY_COLOR, 15));
    }
    // Arrow
    draw_pixel(buf, ex + 6, ey + 1, 0xFFFF88);
    draw_pixel(buf, ex + 7, ey + 1, 0xFFFF88);
    draw_pixel(buf, ex + 8, ey + 1, 0xFFFF88);
    draw_pixel(buf, ex + 7, ey + 2, 0xFFFF88);

    // Remaining lemmings count above trapdoor
    if game.lemmings_released < game.total_lemmings {
        use core::fmt::Write;
        let mut nbuf = StackBuf::new();
        let remaining = game.total_lemmings - game.lemmings_released;
        let _ = write!(nbuf, "{}", remaining);
        font::draw_text(buf, SCREEN_W, nbuf.as_str(),
            (ex + 4).max(0) as usize, (ey - 7).max(0) as usize, 0xCCCC88);
    }

    // Draw exit - archway with pulsing glow
    let xx = game.exit_x - scroll - 7;
    let xy = game.exit_y - 16;

    // Pulsing glow around exit
    let pulse = ((game.tick_counter as f32 / 15.0).sin() * 0.5 + 0.5) as u32;
    let glow_g = 0x22 + pulse * 0x22;
    let glow_color = (glow_g << 8) | 0x002200;

    // Glow aura (larger rect behind the exit)
    draw_rect(buf, (xx - 2).max(0) as usize, (xy - 2).max(0) as usize, 18, 20, glow_color);

    // Pillars
    draw_rect(buf, xx.max(0) as usize, (xy + 4).max(0) as usize, 3, 12, color::EXIT_COLOR);
    draw_rect(buf, (xx + 11).max(0) as usize, (xy + 4).max(0) as usize, 3, 12, color::EXIT_COLOR);
    // Arch top
    draw_rect(buf, xx.max(0) as usize, xy.max(0) as usize, 14, 4, color::EXIT_COLOR);
    // Inner dark opening
    draw_rect(buf, (xx + 3).max(0) as usize, (xy + 4).max(0) as usize, 8, 12, 0x113311);
    // "EXIT" text
    let text_bright = 0xCC + (pulse * 0x33) as u32;
    let text_color = (text_bright << 8) | (text_bright << 16) | 0x44;
    font::draw_text(buf, SCREEN_W, "EXIT", (xx + 1).max(0) as usize, (xy + 1).max(0) as usize, text_color);
}

fn render_lemmings(buf: &mut [u32], game: &GameState) {
    let scroll = game.scroll_x;

    for (i, lem) in game.lemmings.iter().enumerate() {
        if !lem.alive || lem.state == LState::Dead {
            continue;
        }

        let sx = lem.x - scroll - (sprites::SPRITE_W as i16 / 2);
        let sy = lem.y - sprites::SPRITE_H as i16;

        // Skip if off screen
        if sx < -(sprites::SPRITE_W as i16) || sx >= SCREEN_W as i16 || sy < -(sprites::SPRITE_H as i16) || sy >= PLAY_H as i16 {
            continue;
        }

        // Highlight border for targeted lemming
        if game.highlight_lemming == Some(i) {
            draw_rect_outline(
                buf,
                (sx - 1).max(0) as usize,
                (sy - 1).max(0) as usize,
                sprites::SPRITE_W + 2,
                sprites::SPRITE_H + 2,
                0xFFFFFF,
            );
        }

        let frames = sprites::get_sprite_frames(lem.state.sprite_index());
        let frame_idx = (lem.anim_frame as usize) % frames.len();
        let flip = lem.dir == Dir::Left;

        draw_sprite(buf, &frames[frame_idx], sx, sy, flip);

        // Draw exploder countdown number above head
        if lem.explode_timer > 0 {
            let secs = (lem.explode_timer / 20) + 1; // 20 game ticks per second
            let num_str = match secs {
                1 => "1",
                2 => "2",
                3 => "3",
                4 => "4",
                _ => "5",
            };
            font::draw_text(buf, SCREEN_W, num_str, (sx + 2).max(0) as usize, (sy - 7).max(0) as usize, 0xFF4444);
        }
    }
}

fn render_particles(buf: &mut [u32], game: &GameState) {
    let scroll = game.scroll_x;
    for p in &game.particles {
        let sx = p.x as i16 - scroll;
        let sy = p.y as i16;
        // Fade color based on life
        let alpha = (p.life as u32).min(20);
        let r = ((p.color >> 16) & 0xFF) * alpha / 20;
        let g = ((p.color >> 8) & 0xFF) * alpha / 20;
        let b = (p.color & 0xFF) * alpha / 20;
        let c = (r << 16) | (g << 8) | b;
        draw_pixel(buf, sx, sy, c);
        draw_pixel(buf, sx + 1, sy, c);
        draw_pixel(buf, sx, sy + 1, c);
        draw_pixel(buf, sx + 1, sy + 1, c);
    }
}

fn render_cursor(buf: &mut [u32], game: &GameState) {
    let mx = game.cursor_x;
    let my = game.cursor_y;

    if my >= PLAY_H as i16 || mx < 0 || mx >= SCREEN_W as i16 {
        return;
    }

    // Subtle crosshair - just 4 dots
    draw_pixel(buf, mx - 2, my, color::CURSOR_COLOR);
    draw_pixel(buf, mx + 2, my, color::CURSOR_COLOR);
    draw_pixel(buf, mx, my - 2, color::CURSOR_COLOR);
    draw_pixel(buf, mx, my + 2, color::CURSOR_COLOR);

    // Show targeted lemming's state name near cursor
    if let Some(name) = game.highlight_lemming_state_name() {
        let tx = (mx + 6).max(0) as usize;
        let ty = (my - 3).max(0) as usize;
        if tx + name.len() * 5 < SCREEN_W {
            font::draw_text(buf, SCREEN_W, name, tx, ty, 0xFFFF88);
        }
    }
}

fn render_hud(buf: &mut [u32], game: &GameState) {
    // Background
    draw_rect(buf, 0, HUD_Y, SCREEN_W, HUD_H, color::UI_BG);

    use core::fmt::Write;
    let mut sbuf = StackBuf::new();

    for (i, name) in crate::ui::SKILL_NAMES.iter().enumerate() {
        let btn_x = ui::BTN_START_X + i * (ui::BTN_W + ui::BTN_GAP);
        let is_selected = i == game.selected_skill;
        let has_skill = game.skill_counts[i] > 0;

        let bg = if is_selected {
            color::UI_BUTTON_HOVER
        } else if !has_skill {
            darken(color::UI_BUTTON_BG, 15)
        } else {
            color::UI_BUTTON_BG
        };
        draw_rect(buf, btn_x, ui::BTN_Y, ui::BTN_W, ui::BTN_H, bg);
        if is_selected {
            // Pulsing highlight on selected skill
            let pulse = ((game.tick_counter as f32 / 8.0).sin() * 0.5 + 0.5) as u32;
            let border = 0xAAAA00 + pulse * 0x555500;
            draw_rect_outline(buf, btn_x, ui::BTN_Y, ui::BTN_W, ui::BTN_H, border);
        }

        // Draw skill icon (lemming performing the action)
        let sprite_idx = ui::SKILL_SPRITE_MAP[i];
        let frames = sprites::get_sprite_frames(sprite_idx);
        let anim_frame = if i == game.selected_skill {
            (game.tick_counter / 10) as usize % frames.len()
        } else {
            0
        };
        draw_sprite(buf, &frames[anim_frame], (btn_x + 1) as i16, (ui::BTN_Y + 1) as i16, false);

        // Skill name (right of icon)
        font::draw_text(buf, SCREEN_W, name, btn_x + 11, ui::BTN_Y + 2, color::UI_TEXT);
        // Skill count
        sbuf.clear();
        let _ = write!(sbuf, "{}", game.skill_counts[i]);
        font::draw_text(buf, SCREEN_W, sbuf.as_str(), btn_x + 16, ui::BTN_Y + 10, color::UI_TEXT_HIGHLIGHT);
    }

    let stats_y = HUD_Y + 22;

    sbuf.clear(); let _ = write!(sbuf, "RR:{}", game.release_rate);
    font::draw_text(buf, SCREEN_W, sbuf.as_str(), 5, stats_y, color::UI_TEXT);

    sbuf.clear(); let _ = write!(sbuf, "OUT:{}", game.lemmings_out);
    font::draw_text(buf, SCREEN_W, sbuf.as_str(), 60, stats_y, color::UI_TEXT);

    sbuf.clear(); let _ = write!(sbuf, "IN:{}", game.lemmings_saved);
    font::draw_text(buf, SCREEN_W, sbuf.as_str(), 120, stats_y, color::UI_TEXT);

    let mins = game.time_remaining / 60;
    let secs = game.time_remaining % 60;
    sbuf.clear(); let _ = write!(sbuf, "{}:{:02}", mins, secs);
    font::draw_text(buf, SCREEN_W, sbuf.as_str(), 180, stats_y, color::UI_TEXT);

    // Level name
    font::draw_text(buf, SCREEN_W, game.level_name, 220, stats_y, color::UI_TEXT_HIGHLIGHT);

    // Minimap
    render_minimap(buf, game);
}

fn render_minimap(buf: &mut [u32], game: &GameState) {
    let map_x = 270;
    let map_y = HUD_Y + 3;
    let map_w = 46;
    let map_h = 14;

    draw_rect(buf, map_x, map_y, map_w, map_h, 0x0A0A18);
    draw_rect_outline(buf, map_x, map_y, map_w, map_h, 0x444466);

    let terrain = &game.terrain;
    if terrain.width == 0 || terrain.height == 0 {
        return;
    }

    let style_idx = (game.style as usize).min(color::TERRAIN_PALETTES.len() - 1);
    let palette = &color::TERRAIN_PALETTES[style_idx];
    let sx = map_w as f32 / terrain.width as f32;
    let sy = map_h as f32 / terrain.height as f32;

    for my in 0..map_h {
        for mx in 0..map_w {
            let tx = (mx as f32 / sx) as usize;
            let ty = (my as f32 / sy) as usize;
            if tx < terrain.width && ty < terrain.height {
                let mat = terrain.pixels[ty * terrain.width + tx];
                if mat > 0 {
                    let c = if mat == crate::level::STEEL {
                        color::STEEL_COLOR
                    } else {
                        darken(palette[(mat as usize).min(palette.len() - 1)], 20)
                    };
                    buf[(map_y + my) * SCREEN_W + map_x + mx] = c;
                }
            }
        }
    }

    // Draw viewport indicator
    let vx = (game.scroll_x as f32 * sx) as usize;
    let vw = (SCREEN_W as f32 * sx) as usize;
    draw_rect_outline(buf, map_x + vx, map_y, vw.min(map_w), map_h, 0xFFFFFF);

    // Entry/exit markers
    let entry_mx = map_x + (game.entry_x as f32 * sx) as usize;
    let entry_my = map_y + (game.entry_y as f32 * sy) as usize;
    if entry_mx < map_x + map_w && entry_my < map_y + map_h {
        buf[entry_my * SCREEN_W + entry_mx] = 0xFFFF44;
    }
    let exit_mx = map_x + (game.exit_x as f32 * sx) as usize;
    let exit_my = map_y + (game.exit_y as f32 * sy) as usize;
    if exit_mx < map_x + map_w && exit_my < map_y + map_h {
        buf[exit_my * SCREEN_W + exit_mx] = 0x44FF44;
    }

    // Lemming dots
    for lem in &game.lemmings {
        if lem.alive && lem.state != LState::Dead {
            let lx = map_x + (lem.x as f32 * sx) as usize;
            let ly = map_y + (lem.y as f32 * sy) as usize;
            if lx < map_x + map_w && ly < map_y + map_h {
                buf[ly * SCREEN_W + lx] = 0x00FF00;
            }
        }
    }
}

fn render_playing(buf: &mut [u32], game: &GameState) {
    let style_idx = (game.style as usize).min(color::SKY_GRADIENTS.len() - 1);
    let (top, bot) = color::SKY_GRADIENTS[style_idx];

    // Sky gradient
    for y in 0..PLAY_H {
        let t = y as u32;
        let inv = (PLAY_H as u32) - t;
        let r = (((top >> 16) & 0xFF) * inv + ((bot >> 16) & 0xFF) * t) / PLAY_H as u32;
        let g = (((top >> 8) & 0xFF) * inv + ((bot >> 8) & 0xFF) * t) / PLAY_H as u32;
        let b = ((top & 0xFF) * inv + (bot & 0xFF) * t) / PLAY_H as u32;
        let sky_color = (r << 16) | (g << 8) | b;
        for x in 0..SCREEN_W {
            buf[y * SCREEN_W + x] = sky_color;
        }
    }

    // Drifting clouds (subtle, very slow movement)
    let cloud_color = brighten(bot, 8);
    let cloud_offset = (game.tick_counter as f32 * 0.05) % (SCREEN_W as f32 * 2.0);
    for ci in 0..4u32 {
        let cx = ((ci as f32 * 89.0 + cloud_offset) % (SCREEN_W as f32 + 60.0)) - 30.0;
        let cy = 20.0 + ci as f32 * 22.0;
        let cw = 20 + (ci * 7 % 15) as i16;
        for dy in 0..4i16 {
            let row_w = cw - dy.abs() * 3;
            for dx in -row_w..=row_w {
                let px = cx as i16 + dx;
                let py = cy as i16 + dy;
                if px >= 0 && px < SCREEN_W as i16 && py >= 0 && py < PLAY_H as i16 {
                    buf[py as usize * SCREEN_W + px as usize] = cloud_color;
                }
            }
        }
    }

    // Stars (deterministic, twinkling)
    for i in 0..50u32 {
        let sx = ((i * 97 + 13) % SCREEN_W as u32) as i16;
        let sy = ((i * 53 + 7) % (PLAY_H as u32 - 20)) as i16;
        let brightness = 0x555555 + ((i * 31 % 3) * 0x303030) as u32;
        if (game.tick_counter / 15 + i) % 7 != 0 {
            draw_pixel(buf, sx, sy, brightness);
        }
    }

    // Distant background silhouette — smooth rolling hills with parallax
    let bg_color = darken(brighten(color::SKY_GRADIENTS[style_idx].1, 12), 3);
    let bg_scroll = game.scroll_x as f32 * 0.25;
    for x in 0..SCREEN_W {
        let wx = x as f32 + bg_scroll;
        // Sum of sine waves at different frequencies for natural terrain profile
        let h = (wx * 0.015).sin() * 15.0
              + (wx * 0.037).sin() * 8.0
              + (wx * 0.08).sin() * 4.0;
        let height = (125.0 - h) as usize;
        for y in height..PLAY_H.min(148) {
            if !game.terrain.is_solid(x as i16 + game.scroll_x, y as i16) {
                buf[y * SCREEN_W + x] = bg_color;
            }
        }
    }

    render_terrain(buf, game);
    render_entry_exit(buf, game);
    render_lemmings(buf, game);
    render_particles(buf, game);
    render_cursor(buf, game);
    render_hud(buf, game);

    // Level intro / countdown overlay
    if game.countdown > 0 {
        // Semi-transparent info panel
        draw_rect(buf, 40, 30, 240, 100, 0x000020);
        draw_rect_outline(buf, 40, 30, 240, 100, 0x445588);

        // Level name (large)
        let name = game.level_name;
        let nx = (SCREEN_W - name.len() * 10) / 2;
        draw_big_text(buf, name, nx, 35, 0x00FF44);

        // Level number
        use core::fmt::Write;
        let mut ibuf = StackBuf::new();
        let _ = write!(ibuf, "LEVEL {}", game.current_level + 1);
        let lx = (SCREEN_W - ibuf.len * 5) / 2;
        font::draw_text(buf, SCREEN_W, ibuf.as_str(), lx, 52, 0x888888);

        // Save requirement
        ibuf.clear();
        let _ = write!(ibuf, "SAVE {} OF {} LEMMINGS", game.save_requirement, game.total_lemmings);
        let sx = (SCREEN_W - ibuf.len * 5) / 2;
        font::draw_text(buf, SCREEN_W, ibuf.as_str(), sx, 68, 0xCCCCCC);

        // Available skills summary
        ibuf.clear();
        for (j, &count) in game.skill_counts.iter().enumerate() {
            if count > 0 {
                if ibuf.len > 0 { let _ = write!(ibuf, " "); }
                let _ = write!(ibuf, "{}:{}", ui::SKILL_NAMES[j], count);
            }
        }
        if ibuf.len == 0 { let _ = write!(ibuf, "NO SKILLS"); }
        let kx = (SCREEN_W - ibuf.len * 5) / 2;
        font::draw_text(buf, SCREEN_W, ibuf.as_str(), kx, 82, 0x88AACC);

        // Countdown label
        let label = if game.countdown > 30 {
            "GET SET..."
        } else if game.countdown > 15 {
            "READY..."
        } else {
            "GO!"
        };
        let tx = (SCREEN_W - label.len() * 5) / 2;
        font::draw_text(buf, SCREEN_W, label, tx, 105, 0xFFFF44);

        // Time limit
        ibuf.clear();
        let _ = write!(ibuf, "TIME: {}:{:02}", game.time_remaining / 60, game.time_remaining % 60);
        let tmx = (SCREEN_W - ibuf.len * 5) / 2;
        font::draw_text(buf, SCREEN_W, ibuf.as_str(), tmx, 118, 0x666688);
    }

    // "+1" popup near exit when lemming saved
    if game.save_popup_timer > 0 {
        let ex = game.exit_x - game.scroll_x;
        let ey = game.exit_y - 25 - (30 - game.save_popup_timer as i16) / 3;
        if ex > 0 && ex < SCREEN_W as i16 {
            let alpha = (game.save_popup_timer as u32 * 8).min(255);
            let c = (alpha / 4) << 16 | (alpha) << 8 | (alpha / 4);
            font::draw_text(buf, SCREEN_W, "+1", ex.max(0) as usize, ey.max(0) as usize, c);
        }
    }

    // Nuke warning flash
    if game.nuking && game.tick_counter % 20 < 10 {
        font::draw_text(buf, SCREEN_W, "NUKE ACTIVE", 105, 2, 0xFF2222);
    }

    // Flash message (skill assignment feedback)
    if game.flash_timer > 0 {
        let msg = game.flash_msg;
        let tx = (SCREEN_W - msg.len() * 5) / 2;
        font::draw_text(buf, SCREEN_W, msg, tx, PLAY_H / 2 - 3, 0xFF6644);
    }
}

fn render_playing_with_overlay(buf: &mut [u32], game: &GameState) {
    render_playing(buf, game);
    // Dim the play area
    for y in 0..PLAY_H {
        for x in 0..SCREEN_W {
            let idx = y * SCREEN_W + x;
            let c = buf[idx];
            buf[idx] = ((c >> 1) & 0x7F7F7F) + 0x101010;
        }
    }
    // Paused info panel
    draw_rect(buf, 60, 2, 200, 24, 0x000020);
    draw_rect_outline(buf, 60, 2, 200, 24, 0x445588);
    font::draw_text(buf, SCREEN_W, "PAUSED", 130, 5, 0xFFFFFF);

    use core::fmt::Write;
    let mut sbuf = StackBuf::new();
    let _ = write!(sbuf, "SAVE {}/{} | CLICK TO ASSIGN | R:RETRY",
        game.save_requirement, game.total_lemmings);
    let tx = (SCREEN_W - sbuf.len * 5) / 2;
    font::draw_text(buf, SCREEN_W, sbuf.as_str(), tx, 16, 0x99AACC);
}

fn render_help(buf: &mut [u32], game: &GameState) {
    clear(buf, 0x000830);

    font::draw_text(buf, SCREEN_W, "SKILLS GUIDE", 100, 5, 0x00FF44);
    draw_rect(buf, 40, 17, SCREEN_W - 80, 1, 0x333366);

    let skills: [(&str, &str); 8] = [
        ("1 CLIMBER",  "WALKS UP WALLS"),
        ("2 FLOATER",  "SAFE LANDING"),
        ("3 EXPLODER", "DESTROYS TERRAIN"),
        ("4 BLOCKER",  "STOPS OTHERS"),
        ("5 BUILDER",  "BUILDS STAIRS"),
        ("6 BASHER",   "DIGS SIDEWAYS"),
        ("7 MINER",    "DIGS DIAGONAL"),
        ("8 DIGGER",   "DIGS STRAIGHT DOWN"),
    ];

    for (i, (name, desc)) in skills.iter().enumerate() {
        let y = 24 + i * 20;
        // Draw the skill sprite
        let sprite_idx = ui::SKILL_SPRITE_MAP[i];
        let frames = sprites::get_sprite_frames(sprite_idx);
        let frame = (game.tick_counter / 10) as usize % frames.len();
        draw_sprite(buf, &frames[frame], 20, y as i16, false);

        // Skill name
        font::draw_text(buf, SCREEN_W, name, 35, y as usize + 1, 0xFFFF88);
        // Description
        font::draw_text(buf, SCREEN_W, desc, 130, y as usize + 1, 0xAAAAAA);
    }

    font::draw_text(buf, SCREEN_W, "PRESS ENTER OR ESC TO GO BACK", 30, 188, 0x888888);
}

fn render_title(buf: &mut [u32], game: &GameState) {
    clear(buf, 0x000830);

    // Ground strip at bottom for walking lemmings
    draw_rect(buf, 0, 95, SCREEN_W, 4, 0x4A7A2E);
    draw_rect(buf, 0, 99, SCREEN_W, 2, 0x3D6B1E);

    // Draw a parade of walking lemmings on the ground
    let frame = (game.tick_counter / 8) as usize % sprites::WALK.len();
    let offset = (game.tick_counter / 2) as i16 % (SCREEN_W as i16 + 80);
    for i in 0..6 {
        let lx = offset - i * 18 - 40;
        if lx > -(sprites::SPRITE_W as i16) && lx < SCREEN_W as i16 {
            let f = ((frame as i16 + i as i16) as usize) % sprites::WALK.len();
            draw_sprite(buf, &sprites::WALK[f], lx, 85, false);
        }
    }

    // Title - with gentle color cycle
    let title = "NANOLEMMING";
    let tx = (SCREEN_W - title.len() * 10) / 2;
    let phase = game.tick_counter as f32 * 0.03;
    let g = (200.0 + 55.0 * phase.sin()) as u32;
    let b = (80.0 + 40.0 * (phase * 1.3).sin()) as u32;
    let title_color = (g.min(255) << 8) | b.min(255);
    draw_big_text(buf, title, tx, 25, title_color);

    // Subtitle
    let sub = "A TINY LEMMINGS GAME";
    let sx = (SCREEN_W - sub.len() * 5) / 2;
    font::draw_text(buf, SCREEN_W, sub, sx, 50, 0x6666AA);

    // Decorative line
    draw_rect(buf, 40, 62, SCREEN_W - 80, 1, 0x333366);

    // Instructions
    font::draw_text(buf, SCREEN_W, "PRESS ENTER TO START", 60, 112, 0xFFFF88);
    font::draw_text(buf, SCREEN_W, "H: SKILLS GUIDE", 82, 125, 0x6688AA);

    font::draw_text(buf, SCREEN_W, "1-8: SELECT SKILL", 75, 138, 0x888888);
    font::draw_text(buf, SCREEN_W, "CLICK: ASSIGN TO LEMMING", 48, 148, 0x888888);
    font::draw_text(buf, SCREEN_W, "P:PAUSE ESC:BACK R:RETRY", 40, 158, 0x888888);
    font::draw_text(buf, SCREEN_W, "+/-: RATE   M: MUSIC", 58, 168, 0x888888);
    font::draw_text(buf, SCREEN_W, "SPACE: FAST  RCLICK: CYCLE", 43, 178, 0x666666);
}

fn draw_big_text(buf: &mut [u32], text: &str, x: usize, y: usize, color: u32) {
    for (i, ch) in text.bytes().enumerate() {
        let upper = if ch >= b'a' && ch <= b'z' { ch - 32 } else { ch };
        draw_char_2x(buf, upper, x + i * 10, y, color);
    }
}

fn draw_char_2x(buf: &mut [u32], ch: u8, x: usize, y: usize, color: u32) {
    // Render a 4x6 font character at 2x scale (8x12)
    if ch < 32 || ch > 95 { return; }
    // We need access to the raw font data. Draw via a temp tiny buffer.
    let mut tmp = [0u32; 4 * 6];
    font::draw_char(&mut tmp, 4, ch, 0, 0, color);
    for row in 0..6 {
        for col in 0..4 {
            let c = tmp[row * 4 + col];
            if c != 0 {
                let px = x + col * 2;
                let py = y + row * 2;
                draw_pixel(buf, px as i16, py as i16, c);
                draw_pixel(buf, px as i16 + 1, py as i16, c);
                draw_pixel(buf, px as i16, py as i16 + 1, c);
                draw_pixel(buf, px as i16 + 1, py as i16 + 1, c);
            }
        }
    }
}

fn render_level_select(buf: &mut [u32], game: &GameState) {
    clear(buf, 0x000830);

    font::draw_text(buf, SCREEN_W, "SELECT LEVEL", 100, 10, 0x00FF44);
    draw_rect(buf, 40, 22, SCREEN_W - 80, 1, 0x333366);

    for i in 0..crate::levels::LEVELS.len() {
        let col = i % crate::ui::LS_COLS;
        let row = i / crate::ui::LS_COLS;
        let x = crate::ui::LS_START_X + col * crate::ui::LS_CELL_W;
        let y = crate::ui::LS_START_Y + row * crate::ui::LS_CELL_H;

        let unlocked = i <= game.levels_unlocked;
        let selected = i == game.selected_level;

        let bg = if selected && unlocked {
            0x556688
        } else if unlocked {
            color::UI_BUTTON_BG
        } else {
            0x1A1A2A
        };

        let cw = crate::ui::LS_CELL_W - 4;
        let ch = crate::ui::LS_CELL_H - 4;

        // Draw level thumbnail as cell background
        const TW: usize = 48;
        const TH: usize = 24;
        if i < game.level_thumbnails.len() {
            let thumb = &game.level_thumbnails[i];
            for ty in 0..ch.min(TH) {
                for tx in 0..cw.min(TW) {
                    let px = x + tx;
                    let py = y + ty;
                    if px < SCREEN_W && py < SCREEN_H {
                        let mut c = thumb[ty * TW + tx];
                        // Darken locked levels
                        if !unlocked {
                            c = (c >> 2) & 0x3F3F3F;
                        }
                        buf[py * SCREEN_W + px] = c;
                    }
                }
            }
        } else {
            draw_rect(buf, x, y, cw, ch, bg);
        }

        if selected {
            let outline_color = if unlocked { 0xFFFF00 } else { 0x555555 };
            draw_rect_outline(buf, x, y, cw, ch, outline_color);
        }

        // Level number + name overlay
        use core::fmt::Write;
        let mut nbuf = StackBuf::new();
        let _ = write!(nbuf, "{}", i + 1);
        let text_color = if unlocked { 0xFFFFFF } else { 0x444444 };
        font::draw_text(buf, SCREEN_W, nbuf.as_str(), x + 2, y + 2, text_color);

        if unlocked {
            let name = crate::levels::LEVELS[i].name;
            let end = name.len().min(8);
            font::draw_text(buf, SCREEN_W, &name[..end], x + 2, y + ch - 7, 0xDDDDDD);
            // Completion star + difficulty dot
            if i < 32 && game.levels_completed & (1 << i) != 0 {
                font::draw_text(buf, SCREEN_W, "*", x + cw - 6, y + 2, 0xFFDD44);
            }
            // Difficulty indicator (based on save %)
            let def = &crate::levels::LEVELS[i];
            let save_pct = def.save_requirement as u32 * 100 / def.num_lemmings.max(1) as u32;
            let diff_color = if save_pct >= 80 { 0xFF4444 } // hard (red)
                else if save_pct >= 60 { 0xFFAA44 } // medium (orange)
                else { 0x44DD44 }; // easy (green)
            draw_pixel(buf, (x + cw - 3) as i16, (y + ch - 3) as i16, diff_color);
            draw_pixel(buf, (x + cw - 2) as i16, (y + ch - 3) as i16, diff_color);
            draw_pixel(buf, (x + cw - 3) as i16, (y + ch - 2) as i16, diff_color);
            draw_pixel(buf, (x + cw - 2) as i16, (y + ch - 2) as i16, diff_color);
        } else {
            font::draw_text(buf, SCREEN_W, "LOCKED", x + 2, y + ch - 7, 0x333344);
        }
    }

    // Navigation help
    draw_rect(buf, 0, 150, SCREEN_W, 1, 0x333366);
    font::draw_text(buf, SCREEN_W, "ARROWS:SELECT  ENTER:PLAY  ESC:BACK", 18, 155, 0x666688);

    if game.selected_level <= game.levels_unlocked {
        use core::fmt::Write;
        let mut sbuf = StackBuf::new();
        let def = &crate::levels::LEVELS[game.selected_level];
        let save_pct = def.save_requirement as u32 * 100 / def.num_lemmings.max(1) as u32;
        let diff_label = if save_pct >= 80 { "HARD" } else if save_pct >= 60 { "MEDIUM" } else { "EASY" };
        let diff_color = if save_pct >= 80 { 0xFF4444 } else if save_pct >= 60 { 0xFFAA44 } else { 0x44DD44 };

        let _ = write!(sbuf, "{}  SAVE:{}/{}  {}:{:02}",
            def.name, def.save_requirement, def.num_lemmings,
            def.time_limit_secs / 60, def.time_limit_secs % 60);
        font::draw_text(buf, SCREEN_W, sbuf.as_str(), 5, 165, 0xCCCCCC);
        font::draw_text(buf, SCREEN_W, diff_label, SCREEN_W - diff_label.len() * 5 - 5, 165, diff_color);

        sbuf.clear();
        for (j, &count) in def.skill_counts.iter().enumerate() {
            if count > 0 {
                if sbuf.len > 0 { let _ = write!(sbuf, " "); }
                let _ = write!(sbuf, "{}:{}", ui::SKILL_NAMES[j], count);
            }
        }
        if sbuf.len == 0 { let _ = write!(sbuf, "NONE"); }
        font::draw_text(buf, SCREEN_W, sbuf.as_str(), 5, 178, 0x88AA88);
    }

    // Overall completion progress
    let total = crate::levels::LEVELS.len() as u32;
    let completed = (0..total).filter(|&i| game.levels_completed & (1 << i) != 0).count() as u32;
    if completed > 0 {
        use core::fmt::Write;
        let mut pbuf = StackBuf::new();
        let _ = write!(pbuf, "{}/{} COMPLETE", completed, total);
        font::draw_text(buf, SCREEN_W, pbuf.as_str(), SCREEN_W - pbuf.len * 5 - 5, 192, 0x668866);
    }
}

fn render_level_result(buf: &mut [u32], game: &GameState, success: bool) {
    clear(buf, if success { 0x001808 } else { 0x180808 });

    use core::fmt::Write;
    let mut sbuf = StackBuf::new();

    if success {
        draw_big_text(buf, "COMPLETE!", 75, 20, 0x00FF44);
        // Draw celebratory lemmings
        let frame = (game.tick_counter / 8) as usize % sprites::WALK.len();
        for i in 0..5 {
            let lx = 60 + i * 40;
            draw_sprite(buf, &sprites::WALK[(frame + i as usize) % sprites::WALK.len()], lx, 48, i % 2 != 0);
        }
    } else {
        draw_big_text(buf, "FAILED", 100, 25, 0xFF4444);
    }

    font::draw_text(buf, SCREEN_W, game.level_name, (SCREEN_W - game.level_name.len() * 5) / 2, 68, 0xCCCCCC);

    // Progress bar showing saved vs required
    let bar_x = 60;
    let bar_y = 88;
    let bar_w = 200;
    let bar_h = 10;
    draw_rect(buf, bar_x, bar_y, bar_w, bar_h, 0x222244);
    // Required threshold marker
    let req_x = bar_x + (game.save_requirement as usize * bar_w / game.total_lemmings.max(1) as usize);
    draw_rect(buf, req_x, bar_y, 2, bar_h, 0xFFFF44);
    // Saved fill
    let saved_w = game.lemmings_saved as usize * bar_w / game.total_lemmings.max(1) as usize;
    let fill_color = if success { 0x00AA44 } else { 0xAA2222 };
    draw_rect(buf, bar_x, bar_y + 1, saved_w, bar_h - 2, fill_color);
    draw_rect_outline(buf, bar_x, bar_y, bar_w, bar_h, 0x666688);

    sbuf.clear(); let _ = write!(sbuf, "SAVED {} OF {} (NEED {})", game.lemmings_saved, game.total_lemmings, game.save_requirement);
    let text_x = (SCREEN_W - sbuf.len * 5) / 2;
    font::draw_text(buf, SCREEN_W, sbuf.as_str(), text_x, 103, 0xCCCCCC);

    // Percentage
    let pct = if game.total_lemmings > 0 { game.lemmings_saved as u32 * 100 / game.total_lemmings as u32 } else { 0 };
    sbuf.clear(); let _ = write!(sbuf, "{}%", pct);
    font::draw_text(buf, SCREEN_W, sbuf.as_str(), (SCREEN_W - sbuf.len * 5) / 2, 118, if success { 0x44FF88 } else { 0xFF8888 });

    draw_rect(buf, 40, 135, SCREEN_W - 80, 1, 0x333366);

    if success {
        font::draw_text(buf, SCREEN_W, "ENTER: NEXT LEVEL", 80, 145, 0xFFFF88);
    } else {
        font::draw_text(buf, SCREEN_W, "ENTER: RETRY", 100, 145, 0xFFFF88);
    }
    font::draw_text(buf, SCREEN_W, "ESC: LEVEL SELECT", 80, 160, 0x888888);
}

fn render_game_won(buf: &mut [u32], game: &GameState) {
    clear(buf, 0x001020);

    draw_big_text(buf, "YOU WIN!", 85, 20, 0x00FF44);

    font::draw_text(buf, SCREEN_W, "ALL LEMMINGS ARE SAFE!", 50, 50, 0xFFFF88);
    font::draw_text(buf, SCREEN_W, "THANKS FOR PLAYING", 65, 70, 0xCCCCCC);

    // Parade of lemmings
    let frame = (game.tick_counter / 8) as usize % sprites::WALK.len();
    let offset = (game.tick_counter / 2) as i16 % (SCREEN_W as i16 + 120);
    for i in 0..10 {
        let lx = offset - i * 14 - 20;
        if lx > -(sprites::SPRITE_W as i16) && lx < SCREEN_W as i16 {
            let f = ((frame as i16 + i as i16) as usize) % sprites::WALK.len();
            draw_sprite(buf, &sprites::WALK[f], lx, 90, false);
        }
    }

    // Ground for the parade
    draw_rect(buf, 0, 100, SCREEN_W, 3, 0x4A7A2E);
    draw_rect(buf, 0, 103, SCREEN_W, 2, 0x3D6B1E);

    draw_big_text(buf, "NANOLEMMING", 55, 120, 0x00CC44);
    font::draw_text(buf, SCREEN_W, "PRESS ESC TO EXIT", 70, 155, 0x888888);
    font::draw_text(buf, SCREEN_W, "M: TOGGLE MUSIC", 80, 170, 0x666666);
}

