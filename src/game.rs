use std::path::PathBuf;
use crate::lemming::{Dir, Lemming, State as LState};
use crate::level::Terrain;
use crate::levels::LEVELS;
use crate::render::SCREEN_W;
use crate::ui;

// Game logic runs every TICK_RATE display frames (60fps / 3 = 20 game ticks/sec)
const TICK_RATE: u32 = 3;

/// Input data consumed by game logic — decoupled from the windowing framework.
pub struct GameInput {
    pub mouse_x: i16,
    pub mouse_y: i16,
    pub mouse_clicked: bool,
    pub right_clicked: bool,
    pub scroll_left: bool,
    pub scroll_right: bool,
    pub nav_left: bool,
    pub nav_right: bool,
    pub nav_up: bool,
    pub nav_down: bool,
    pub pause: bool,
    pub nuke: bool,
    pub skill_keys: [bool; 8],
    pub rate_up: bool,
    pub rate_down: bool,
    pub escape: bool,
    pub enter: bool,
    pub speed_up: bool,
    pub typed_letter: Option<u8>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum GamePhase {
    Title,
    Help,
    LevelSelect,
    Playing,
    Paused,
    LevelComplete,
    LevelFailed,
    GameWon,
    Quit,
}

pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: u8,
    pub color: u32,
}

pub struct GameState {
    pub phase: GamePhase,
    pub fade: u8, // 0=no fade, 1-20=fading in (higher=more visible)
    pub current_level: usize,
    pub levels_unlocked: usize,
    pub levels_completed: u32, // bitfield: bit N = level N completed
    pub selected_level: usize,

    // Playing state
    pub terrain: Terrain,
    pub lemmings: Vec<Lemming>,
    pub particles: Vec<Particle>,
    pub scroll_x: i16,
    pub selected_skill: usize,
    pub skill_counts: [u8; 8],
    pub release_rate: u8,
    pub release_timer: u16,
    pub time_remaining: u16,
    pub tick_counter: u32,
    pub lemmings_out: u8,
    pub lemmings_saved: u8,
    pub lemmings_dead: u8,
    pub total_lemmings: u8,
    pub lemmings_released: u8,
    pub save_requirement: u8,
    pub nuking: bool,
    pub nuke_index: usize,
    pub level_name: &'static str,
    pub style: u8,

    pub entry_x: i16,
    pub entry_y: i16,
    pub exit_x: i16,
    pub exit_y: i16,

    pub cursor_x: i16,
    pub cursor_y: i16,
    pub highlight_lemming: Option<usize>,
    pub cheat_buf: Vec<u8>,
    pub cheat_msg: &'static str,
    pub cheat_msg_timer: u16,
    pub level_thumbnails: Vec<[u32; 48 * 24]>,
    pub events: Vec<GameEvent>,
    pub countdown: u16,
    pub flash_msg: &'static str,
    pub flash_timer: u8,
    pub screen_shake: u8,
    pub save_popup_timer: u8, // "+1" popup near exit when lemming saved
}

#[derive(Clone, Copy)]
pub enum GameEvent {
    SkillAssigned,
    LemmingSaved,
    LemmingSplatted,
    LemmingExploded,
    LevelWon,
}

impl GameState {
    pub fn new() -> Self {
        let (levels_unlocked, levels_completed) = Self::load_progress();
        Self {
            phase: GamePhase::Title,
            fade: 0,
            current_level: 0,
            levels_unlocked,
            levels_completed,
            selected_level: 0,
            terrain: Terrain::new(320, 160),
            lemmings: Vec::new(),
            particles: Vec::new(),
            scroll_x: 0,
            selected_skill: 0,
            skill_counts: [0; 8],
            release_rate: 50,
            release_timer: 0,
            time_remaining: 0,
            tick_counter: 0,
            lemmings_out: 0,
            lemmings_saved: 0,
            lemmings_dead: 0,
            total_lemmings: 0,
            lemmings_released: 0,
            save_requirement: 0,
            nuking: false,
            nuke_index: 0,
            level_name: "",
            style: 0,
            entry_x: 0,
            entry_y: 0,
            exit_x: 0,
            exit_y: 0,
            cursor_x: 0,
            cursor_y: 0,
            highlight_lemming: None,
            cheat_buf: Vec::new(),
            cheat_msg: "",
            cheat_msg_timer: 0,
            level_thumbnails: Vec::new(),
            events: Vec::new(),
            countdown: 0,
            flash_msg: "",
            flash_timer: 0,
            screen_shake: 0,
            save_popup_timer: 0,
        }
    }

    pub fn load_level(&mut self, level_idx: usize) {
        let def = &LEVELS[level_idx];
        self.current_level = level_idx;
        self.level_name = def.name;
        self.style = def.style;
        self.total_lemmings = def.num_lemmings;
        self.save_requirement = def.save_requirement;
        self.release_rate = def.release_rate;
        self.time_remaining = def.time_limit_secs;
        self.skill_counts = def.skill_counts;
        self.entry_x = def.entry_x;
        self.entry_y = def.entry_y;
        self.exit_x = def.exit_x;
        self.exit_y = def.exit_y;

        self.terrain = Terrain::new(def.terrain_width as usize, def.terrain_height as usize);
        (def.build_fn)(&mut self.terrain);

        self.lemmings.clear();
        self.particles.clear();
        self.scroll_x = 0;
        self.selected_skill = 0;
        self.release_timer = 0;
        self.lemmings_out = 0;
        self.lemmings_saved = 0;
        self.lemmings_dead = 0;
        self.lemmings_released = 0;
        self.nuking = false;
        self.nuke_index = 0;
        self.tick_counter = 0;

        // Center scroll on entry point
        self.scroll_x = (self.entry_x - SCREEN_W as i16 / 2).max(0);

        self.phase = GamePhase::Playing;
        self.fade = 20;
        self.countdown = 40; // 2 seconds at 20 game ticks/sec
    }

    pub fn update(&mut self, input: &GameInput) {
        self.events.clear();
        self.tick_counter = self.tick_counter.wrapping_add(1);
        if self.fade > 0 { self.fade -= 1; }
        if self.flash_timer > 0 { self.flash_timer -= 1; }
        if self.screen_shake > 0 { self.screen_shake -= 1; }
        if self.save_popup_timer > 0 { self.save_popup_timer -= 1; }
        self.cursor_x = input.mouse_x;
        self.cursor_y = input.mouse_y;

        // Cheat message timer
        if self.cheat_msg_timer > 0 {
            self.cheat_msg_timer -= 1;
            if self.cheat_msg_timer == 0 {
                self.cheat_msg = "";
            }
        }

        // Track typed letters for cheat codes
        if let Some(ch) = input.typed_letter {
            self.cheat_buf.push(ch);
            if self.cheat_buf.len() > 10 {
                self.cheat_buf.remove(0);
            }
            self.check_cheats();
        }

        match self.phase {
            GamePhase::Title => self.update_title(input),
            GamePhase::Help => {
                if input.escape || input.enter {
                    self.phase = GamePhase::Title;
                }
            }
            GamePhase::LevelSelect => self.update_level_select(input),
            GamePhase::Playing => self.update_playing(input),
            GamePhase::Paused => self.update_paused(input),
            GamePhase::LevelComplete => self.update_level_result(input, true),
            GamePhase::LevelFailed => self.update_level_result(input, false),
            GamePhase::GameWon => {
                if input.escape {
                    self.phase = GamePhase::Quit;
                }
            }
            GamePhase::Quit => {}
        }
    }

    pub fn should_quit(&self) -> bool {
        self.phase == GamePhase::Quit
    }

    fn update_title(&mut self, input: &GameInput) {
        if input.enter {
            self.phase = GamePhase::LevelSelect;
            self.generate_thumbnails();
        }
        if input.escape {
            self.phase = GamePhase::Quit;
        }
        if input.typed_letter == Some(b'H') {
            self.phase = GamePhase::Help;
        }
    }

    fn save_progress(&self) {
        if let Some(dir) = dirs_path() {
            let _ = std::fs::create_dir_all(&dir);
            let mut data = [0u8; 5];
            data[0] = self.levels_unlocked as u8;
            data[1..5].copy_from_slice(&self.levels_completed.to_le_bytes());
            let _ = std::fs::write(dir.join("save.dat"), data);
        }
    }

    fn load_progress() -> (usize, u32) {
        if let Some(dir) = dirs_path() {
            if let Ok(data) = std::fs::read(dir.join("save.dat")) {
                let unlocked = data.first().copied().unwrap_or(0) as usize;
                let completed = if data.len() >= 5 {
                    u32::from_le_bytes([data[1], data[2], data[3], data[4]])
                } else {
                    0
                };
                return (unlocked.min(LEVELS.len() - 1), completed);
            }
        }
        (0, 0)
    }

    fn generate_thumbnails(&mut self) {
        if !self.level_thumbnails.is_empty() { return; }
        use crate::color;

        const TW: usize = 48;
        const TH: usize = 24;

        for def in LEVELS.iter() {
            let mut terrain = Terrain::new(def.terrain_width as usize, def.terrain_height as usize);
            (def.build_fn)(&mut terrain);

            let style = (def.style as usize).min(color::TERRAIN_PALETTES.len() - 1);
            let palette = &color::TERRAIN_PALETTES[style];
            let (sky_top, sky_bot) = color::SKY_GRADIENTS[style];

            let mut thumb = [0u32; TW * TH];
            for ty in 0..TH {
                // Sky gradient for this row
                let frac = ty as u32;
                let inv = TH as u32 - frac;
                let sr = (((sky_top >> 16) & 0xFF) * inv + ((sky_bot >> 16) & 0xFF) * frac) / TH as u32;
                let sg = (((sky_top >> 8) & 0xFF) * inv + ((sky_bot >> 8) & 0xFF) * frac) / TH as u32;
                let sb = ((sky_top & 0xFF) * inv + (sky_bot & 0xFF) * frac) / TH as u32;
                let sky_c = (sr << 16) | (sg << 8) | sb;

                for tx in 0..TW {
                    let src_x = tx * terrain.width / TW;
                    let src_y = ty * terrain.height / TH;
                    let mat = terrain.pixels[src_y * terrain.width + src_x];
                    thumb[ty * TW + tx] = if mat == 0 {
                        sky_c
                    } else if mat == crate::level::STEEL {
                        color::STEEL_COLOR
                    } else {
                        palette[(mat as usize).min(palette.len() - 1)]
                    };
                }
            }
            self.level_thumbnails.push(thumb);
        }
    }

    fn update_level_select(&mut self, input: &GameInput) {
        if input.escape {
            self.phase = GamePhase::Title;
            return;
        }

        // Navigate with arrow keys (constrain to unlocked levels)
        let max_sel = self.levels_unlocked.min(LEVELS.len() - 1);
        if input.nav_right && self.selected_level < max_sel {
            self.selected_level += 1;
        }
        if input.nav_left && self.selected_level > 0 {
            self.selected_level -= 1;
        }
        if input.nav_down {
            let next = self.selected_level + ui::LS_COLS;
            if next <= max_sel {
                self.selected_level = next;
            }
        }
        if input.nav_up && self.selected_level >= ui::LS_COLS {
            self.selected_level -= ui::LS_COLS;
        }

        // Click on a level
        if input.mouse_clicked {
            let mx = input.mouse_x as usize;
            let my = input.mouse_y as usize;

            for i in 0..LEVELS.len() {
                let col = i % ui::LS_COLS;
                let row = i / ui::LS_COLS;
                let x = ui::LS_START_X + col * ui::LS_CELL_W;
                let y = ui::LS_START_Y + row * ui::LS_CELL_H;

                if mx >= x && mx < x + ui::LS_CELL_W - 4 && my >= y && my < y + ui::LS_CELL_H - 4 {
                    if i <= self.levels_unlocked {
                        self.selected_level = i;
                        self.load_level(i);
                        return;
                    }
                }
            }
        }

        if input.enter && self.selected_level <= self.levels_unlocked {
            self.load_level(self.selected_level);
        }
    }

    /// Shared controls that work in both Playing and Paused states:
    /// skill selection, scrolling, cursor tracking, skill assignment.
    fn update_controls(&mut self, input: &GameInput) {
        // Skill selection (keyboard)
        for i in 0..8 {
            if input.skill_keys[i] {
                self.selected_skill = i;
            }
        }

        // Skill selection (mouse click on HUD)
        if input.mouse_clicked {
            if let Some(skill) = ui::skill_button_at(input.mouse_x, input.mouse_y) {
                self.selected_skill = skill;
            }
        }

        // Release rate adjustment
        if input.rate_up {
            self.release_rate = (self.release_rate + 1).min(99);
        }
        if input.rate_down {
            self.release_rate = self.release_rate.saturating_sub(1).max(1);
        }

        // Scrolling
        if input.scroll_left {
            self.scroll_x = (self.scroll_x - 2).max(0);
        }
        if input.scroll_right {
            let max_scroll = (self.terrain.width as i16 - SCREEN_W as i16).max(0);
            self.scroll_x = (self.scroll_x + 2).min(max_scroll);
        }

        // Mouse at screen edges for scrolling
        if input.mouse_x < 4 && input.mouse_y < 160 {
            self.scroll_x = (self.scroll_x - 2).max(0);
        }
        if input.mouse_x > SCREEN_W as i16 - 5 && input.mouse_y < 160 {
            let max_scroll = (self.terrain.width as i16 - SCREEN_W as i16).max(0);
            self.scroll_x = (self.scroll_x + 2).min(max_scroll);
        }

        // Nuke
        if input.nuke {
            self.nuking = true;
            self.nuke_index = 0;
        }

        // Click to assign skill to a lemming
        if input.mouse_clicked && ui::is_in_play_area(input.mouse_y) {
            let world_x = ui::screen_to_world_x(input.mouse_x, self.scroll_x);
            let world_y = input.mouse_y;
            self.try_assign_skill(world_x, world_y);
        }

        // Right-click to cycle through nearby lemmings
        if input.right_clicked && ui::is_in_play_area(input.mouse_y) {
            self.cycle_highlight();
        }

        // Update particles
        self.particles.retain_mut(|p| {
            p.x += p.vx;
            p.y += p.vy;
            p.vy += 0.1;
            p.life = p.life.saturating_sub(1);
            p.life > 0
        });

        // Cursor highlight: find nearest lemming to mouse
        self.update_highlight();
    }

    fn update_playing(&mut self, input: &GameInput) {
        if input.pause {
            self.phase = GamePhase::Paused;
            return;
        }
        if input.escape {
            self.phase = GamePhase::LevelSelect;
            return;
        }
        // R to restart current level
        if input.typed_letter == Some(b'R') {
            self.load_level(self.current_level);
            return;
        }

        self.update_controls(input);

        // Game logic only runs every TICK_RATE frames (or every frame when fast-forwarding)
        if self.tick_counter % TICK_RATE != 0 && !input.speed_up {
            return;
        }

        // Fast-forward: run multiple game ticks when Space is held
        let ticks_this_frame = if input.speed_up { 3 } else { 1 };

        for _ in 0..ticks_this_frame {
            self.release_lemmings();
            self.handle_nuking();
            self.update_lemmings();
            self.update_status();
            self.check_win_condition();

            if self.phase != GamePhase::Playing {
                break;
            }
        }

        // Timer countdown — once per display frame, not per game tick
        // (fast-forward speeds up lemmings but not the clock)
        if self.tick_counter % 60 == 0 && self.time_remaining > 0 {
            self.time_remaining -= 1;
        }
    }

    fn release_lemmings(&mut self) {
        if self.countdown > 0 {
            self.countdown -= 1;
            return;
        }
        self.release_timer += 1;
        // Higher release_rate = shorter interval between lemmings
        let release_interval = 100u16.saturating_sub(self.release_rate as u16).max(5);
        if self.release_timer >= release_interval && self.lemmings_released < self.total_lemmings {
            self.release_timer = 0;
            let mut lem = Lemming::new(self.entry_x, self.entry_y);
            lem.state = LState::Falling;
            self.lemmings.push(lem);
            self.lemmings_released += 1;
            self.lemmings_out += 1;
        }
    }

    fn handle_nuking(&mut self) {
        if !self.nuking { return; }
        if self.tick_counter % 2 == 0 && self.nuke_index < self.lemmings.len() {
            let lem = &mut self.lemmings[self.nuke_index];
            if lem.alive && lem.state != LState::Dead && lem.explode_timer == 0 {
                lem.explode_timer = crate::lemming::EXPLODE_TICKS;
            }
            self.nuke_index += 1;
        }
    }

    fn update_lemmings(&mut self) {
        let blockers: Vec<(i16, i16)> = self.lemmings.iter()
            .filter(|l| l.alive && l.state == LState::Blocking)
            .map(|l| (l.x, l.y))
            .collect();

        let exit_x = self.exit_x;
        let exit_y = self.exit_y;
        let mut splats: Vec<(i16, i16)> = Vec::new();
        let mut exits: Vec<(i16, i16)> = Vec::new();

        for lem in &mut self.lemmings {
            if !lem.alive || lem.state == LState::Dead { continue; }

            let prev_state = lem.state;
            lem.update(&mut self.terrain);

            if lem.state == LState::Dying && prev_state == LState::Falling {
                splats.push((lem.x, lem.y));
            }

            if lem.alive && lem.state == LState::Walking {
                // Check for exit
                if (lem.x - exit_x).abs() < 10 && (lem.y - exit_y).abs() < 10 {
                    lem.state = LState::Exiting;
                    lem.anim_frame = 0;
                    lem.anim_timer = 0;
                    exits.push((exit_x, exit_y));
                }
                // Blocker interaction
                for &(bx, by) in &blockers {
                    if (lem.x - bx).abs() < 6 && (lem.y - by).abs() < 8
                        && !(bx == lem.x && by == lem.y)
                    {
                        lem.dir = if lem.x < bx { Dir::Left } else { Dir::Right };
                    }
                }
            }
        }

        for (sx, sy) in &splats {
            self.spawn_splat(*sx, *sy);
        }
        if !splats.is_empty() {
            self.events.push(GameEvent::LemmingSplatted);
        }
        for (ex, ey) in &exits {
            self.spawn_sparkles(*ex, *ey);
        }
    }

    fn update_status(&mut self) {
        let mut saved = 0u8;
        let mut dead = 0u8;
        let mut active = 0u8;
        let mut explosions: Vec<(i16, i16)> = Vec::new();
        for lem in &self.lemmings {
            if !lem.alive {
                if lem.saved { saved += 1; } else { dead += 1; }
            } else {
                active += 1;
                if lem.state == LState::Dying && lem.anim_frame == 1 {
                    explosions.push((lem.x, lem.y - 5));
                }
            }
        }
        for (ex, ey) in &explosions {
            self.spawn_explosion(*ex, *ey);
        }
        if !explosions.is_empty() {
            self.events.push(GameEvent::LemmingExploded);
            self.screen_shake = 8;
        }
        if saved > self.lemmings_saved {
            self.events.push(GameEvent::LemmingSaved);
            self.save_popup_timer = 30;
        }
        self.lemmings_saved = saved;
        self.lemmings_dead = dead;
        self.lemmings_out = active;
    }

    fn check_win_condition(&mut self) {
        // Detect hopeless situation: max possible saves < requirement
        let max_possible = self.lemmings_saved
            + self.lemmings_out
            + (self.total_lemmings - self.lemmings_released);
        if max_possible < self.save_requirement && self.flash_timer == 0 && !self.nuking {
            self.flash_msg = "CAN'T WIN - R:RETRY F12:NUKE";
            self.flash_timer = 60;
        }

        let all_done = self.lemmings_released == self.total_lemmings && self.lemmings_out == 0;
        let time_up = self.time_remaining == 0;
        if all_done || time_up {
            if self.lemmings_saved >= self.save_requirement {
                self.phase = GamePhase::LevelComplete;
                self.events.push(GameEvent::LevelWon);
                self.levels_completed |= 1 << self.current_level;
                if self.current_level + 1 > self.levels_unlocked {
                    self.levels_unlocked = (self.current_level + 1).min(LEVELS.len() - 1);
                }
                self.save_progress();
            } else {
                self.phase = GamePhase::LevelFailed;
            }
        }
    }

    fn update_paused(&mut self, input: &GameInput) {
        if input.pause || input.enter {
            self.phase = GamePhase::Playing;
            return;
        }
        if input.escape {
            self.phase = GamePhase::LevelSelect;
            return;
        }
        // All controls work while paused — select skills, scroll, assign to lemmings
        self.update_controls(input);
    }

    fn update_level_result(&mut self, input: &GameInput, success: bool) {
        if input.enter {
            if success {
                let next = self.current_level + 1;
                if next >= LEVELS.len() {
                    self.phase = GamePhase::GameWon;
                } else {
                    self.load_level(next);
                }
            } else {
                self.load_level(self.current_level);
            }
        }
        if input.escape {
            self.phase = GamePhase::LevelSelect;
        }
    }

    /// Find the nearest targetable lemming to a world position, within max_dist.
    fn find_nearest_lemming(&self, world_x: i16, world_y: i16, max_dist: i16) -> Option<usize> {
        let mut best_idx = None;
        let mut best_dist = max_dist;
        for (i, lem) in self.lemmings.iter().enumerate() {
            if !lem.is_targetable() { continue; }
            let dist = (lem.x - world_x).abs() + (lem.y - 5 - world_y).abs();
            if dist < best_dist {
                best_dist = dist;
                best_idx = Some(i);
            }
        }
        best_idx
    }

    fn try_assign_skill(&mut self, world_x: i16, world_y: i16) {
        let skill = self.selected_skill;
        if self.skill_counts[skill] == 0 {
            self.flash_msg = "NO SKILLS LEFT";
            self.flash_timer = 40;
            return;
        }
        if let Some(idx) = self.find_nearest_lemming(world_x, world_y, 15) {
            if self.lemmings[idx].assign_skill(skill) {
                self.skill_counts[skill] -= 1;
                self.events.push(GameEvent::SkillAssigned);
            } else {
                self.flash_msg = "CAN'T ASSIGN";
                self.flash_timer = 30;
            }
        } else {
            self.flash_msg = "NO LEMMING HERE";
            self.flash_timer = 30;
        }
    }

    fn check_cheats(&mut self) {
        let buf = &self.cheat_buf;
        if buf.len() >= 6 && &buf[buf.len()-6..] == b"UNLOCK" {
            self.levels_unlocked = LEVELS.len() - 1;
            self.cheat_msg = "ALL LEVELS UNLOCKED!";
            self.cheat_msg_timer = 120;
            self.cheat_buf.clear();
        }
    }

    fn update_highlight(&mut self) {
        let world_x = self.cursor_x + self.scroll_x;
        let world_y = self.cursor_y;
        self.highlight_lemming = self.find_nearest_lemming(world_x, world_y, 20);
    }

    fn cycle_highlight(&mut self) {
        let world_x = self.cursor_x + self.scroll_x;
        let world_y = self.cursor_y;

        // Collect nearby lemmings
        let mut nearby: Vec<usize> = Vec::new();
        for (i, lem) in self.lemmings.iter().enumerate() {
            if !lem.is_targetable() { continue; }
            let dist = (lem.x - world_x).abs() + (lem.y - 5 - world_y).abs();
            if dist < 20 { nearby.push(i); }
        }
        if nearby.is_empty() { return; }

        let current_pos = self.highlight_lemming
            .and_then(|h| nearby.iter().position(|&n| n == h));
        self.highlight_lemming = Some(match current_pos {
            Some(pos) => nearby[(pos + 1) % nearby.len()],
            None => nearby[0],
        });
    }

    pub fn highlight_lemming_state_name(&self) -> Option<&'static str> {
        self.highlight_lemming.and_then(|i| {
            self.lemmings.get(i).map(|lem| match lem.state {
                LState::Walking => "WALKER",
                LState::Falling => "FALLER",
                LState::Climbing => "CLIMBER",
                LState::Floating => "FLOATER",
                LState::Building => "BUILDER",
                LState::Bashing => "BASHER",
                LState::Mining => "MINER",
                LState::Digging => "DIGGER",
                LState::Blocking => "BLOCKER",
                LState::Dying => "DYING",
                LState::Exiting => "EXITING",
                LState::Dead => "DEAD",
            })
        })
    }

    fn spawn_explosion(&mut self, x: i16, y: i16) {
        let colors = [0xFF4400, 0xFF8800, 0xFFCC00, 0xFF2200, 0xCC4400, 0xFFAA22];
        for i in 0..20u32 {
            // Simple deterministic spread based on index
            let angle = (i as f32) * 0.314;
            let speed = 1.5 + (i % 3) as f32 * 0.8;
            self.particles.push(Particle {
                x: x as f32,
                y: y as f32,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed - 2.0,
                life: 20 + (i % 10) as u8,
                color: colors[(i % colors.len() as u32) as usize],
            });
        }
    }

    fn spawn_sparkles(&mut self, x: i16, y: i16) {
        let colors = [0x44FF88, 0x88FFAA, 0xFFFF44, 0x88FF44, 0xAAFFCC];
        for i in 0..12u32 {
            let angle = (i as f32) * 0.524;
            let speed = 0.8 + (i % 3) as f32 * 0.4;
            self.particles.push(Particle {
                x: x as f32,
                y: (y - 8) as f32,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed - 1.5,
                life: 15 + (i % 8) as u8,
                color: colors[(i % colors.len() as u32) as usize],
            });
        }
    }

    pub fn spawn_splat(&mut self, x: i16, y: i16) {
        let colors = [0xCC3333, 0xAA2222, 0x882222];
        for i in 0..8u32 {
            let spread = ((i as f32) - 3.5) * 0.7;
            self.particles.push(Particle {
                x: x as f32,
                y: y as f32,
                vx: spread,
                vy: -1.5 - (i % 3) as f32 * 0.5,
                life: 12 + (i % 5) as u8,
                color: colors[(i % colors.len() as u32) as usize],
            });
        }
    }
}

fn dirs_path() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".nanolemming"))
}
