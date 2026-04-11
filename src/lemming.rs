use crate::level::Terrain;
use crate::physics;

pub const MAX_FALL_SAFE: u8 = 40;
pub const BUILDER_STEPS: u8 = 12;
pub const EXPLODE_TICKS: u16 = 100; // 5 seconds at 20 game ticks/sec
pub const EXPLODE_RADIUS: u16 = 14;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Walking,
    Falling,
    Climbing,
    Floating,
    Building,
    Bashing,
    Mining,
    Digging,
    Blocking,
    Dying,
    Exiting,
    Dead,
}

impl State {
    pub fn sprite_index(self) -> usize {
        match self {
            State::Walking => 0,
            State::Falling => 1,
            State::Climbing => 2,
            State::Floating => 3,
            State::Building => 4,
            State::Bashing => 5,
            State::Mining => 6,
            State::Digging => 7,
            State::Blocking => 8,
            State::Dying => 10,
            State::Exiting => 11,
            State::Dead => 0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dir {
    Left,
    Right,
}

impl Dir {
    pub fn dx(self) -> i16 {
        match self {
            Dir::Left => -1,
            Dir::Right => 1,
        }
    }

    pub fn flip(self) -> Dir {
        match self {
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

pub const PERM_CLIMBER: u8 = 0x01;
pub const PERM_FLOATER: u8 = 0x02;

pub struct Lemming {
    pub x: i16,
    pub y: i16,  // y is the bottom of the lemming (feet position)
    pub state: State,
    pub dir: Dir,
    pub permanent_skills: u8,
    pub fall_distance: u8,
    pub anim_frame: u8,
    pub anim_timer: u8,
    pub action_counter: u8,
    pub explode_timer: u16,
    pub alive: bool,
    pub saved: bool,
}

impl Lemming {
    pub fn new(x: i16, y: i16) -> Self {
        Self {
            x,
            y,
            state: State::Falling,
            dir: Dir::Right,
            permanent_skills: 0,
            fall_distance: 0,
            anim_frame: 0,
            anim_timer: 0,
            action_counter: 0,
            explode_timer: 0,
            alive: true,
            saved: false,
        }
    }

    pub fn is_climber(&self) -> bool {
        self.permanent_skills & PERM_CLIMBER != 0
    }

    pub fn is_floater(&self) -> bool {
        self.permanent_skills & PERM_FLOATER != 0
    }

    pub fn is_targetable(&self) -> bool {
        self.alive && self.state != State::Dead && self.state != State::Dying && self.state != State::Exiting
    }

    pub fn assign_skill(&mut self, skill: usize) -> bool {
        match skill {
            0 => { // Climber (permanent, stackable)
                if self.permanent_skills & PERM_CLIMBER != 0 { return false; }
                self.permanent_skills |= PERM_CLIMBER;
                true
            }
            1 => { // Floater (permanent, stackable)
                if self.permanent_skills & PERM_FLOATER != 0 { return false; }
                self.permanent_skills |= PERM_FLOATER;
                true
            }
            2 => { // Exploder (starts countdown)
                if self.explode_timer > 0 { return false; }
                self.explode_timer = EXPLODE_TICKS;
                true
            }
            3 => self.activate_action(State::Blocking),
            4 => self.activate_action(State::Building),
            5 => self.activate_action(State::Bashing),
            6 => self.activate_action(State::Mining),
            7 => self.activate_action(State::Digging),
            _ => false,
        }
    }

    /// Transition to an action state. Only works if currently walking
    /// and not already in the target state.
    fn activate_action(&mut self, target: State) -> bool {
        if self.state == target || self.state != State::Walking {
            return false;
        }
        self.state = target;
        self.action_counter = 0;
        self.anim_frame = 0;
        self.anim_timer = 0;
        true
    }

    pub fn update(&mut self, terrain: &mut Terrain) {
        if !self.alive || self.state == State::Dead {
            return;
        }

        // Handle exploder countdown
        if self.explode_timer > 0 {
            self.explode_timer -= 1;
            if self.explode_timer == 0 {
                // Explode!
                terrain.remove_circle(self.x, self.y - 5, EXPLODE_RADIUS);
                self.state = State::Dying;
                self.anim_frame = 0;
                self.anim_timer = 0;
                return;
            }
        }

        // Advance animation (every 4 game ticks = 5 frames/sec at 20 ticks/sec)
        self.anim_timer += 1;
        if self.anim_timer >= 4 {
            self.anim_timer = 0;
            self.anim_frame += 1;
        }

        match self.state {
            State::Walking => self.update_walking(terrain),
            State::Falling => self.update_falling(terrain),
            State::Climbing => self.update_climbing(terrain),
            State::Floating => self.update_floating(terrain),
            State::Building => self.update_building(terrain),
            State::Bashing => self.update_bashing(terrain),
            State::Mining => self.update_mining(terrain),
            State::Digging => self.update_digging(terrain),
            State::Blocking => self.update_blocking(),
            State::Dying => self.update_dying(),
            State::Exiting => self.update_exiting(),
            State::Dead => {}
        }

        // Out of bounds check
        if self.y > terrain.height as i16 + 20 || self.x < -20 || self.x > terrain.width as i16 + 20 {
            self.alive = false;
            self.state = State::Dead;
        }
    }

    fn update_walking(&mut self, terrain: &Terrain) {
        let dx = self.dir.dx();

        // Check for ground
        if !physics::has_ground(terrain, self.x, self.y) {
            self.state = State::Falling;
            self.fall_distance = 0;
            return;
        }

        // Try to move forward
        let next_x = self.x + dx;

        // Check for wall ahead
        if physics::wall_ahead(terrain, self.x, self.y, dx) {
            // If climber, start climbing
            if self.is_climber() {
                self.state = State::Climbing;
                self.anim_frame = 0;
                self.anim_timer = 0;
                return;
            }
            // Otherwise turn around
            self.dir = self.dir.flip();
            return;
        }

        // Check for step up
        let step = physics::step_height(terrain, self.x, self.y, dx);
        if step > 0 {
            self.y -= step;
        }

        // Move forward
        self.x = next_x;

        // Snap to ground (walk down slopes)
        if !physics::has_ground(terrain, self.x, self.y)
            && physics::has_ground(terrain, self.x, self.y + 1)
        {
            self.y += 1;
        } else if !physics::has_ground(terrain, self.x, self.y)
            && physics::has_ground(terrain, self.x, self.y + 2)
        {
            self.y += 2;
        }
    }

    fn update_falling(&mut self, terrain: &Terrain) {
        // Fall speed: 2 pixels per tick
        for _ in 0..2 {
            if physics::has_ground(terrain, self.x, self.y) {
                // Landed
                if self.fall_distance > MAX_FALL_SAFE && !self.is_floater() {
                    self.state = State::Dying;
                    self.anim_frame = 0;
                    self.anim_timer = 0;
                } else {
                    self.state = State::Walking;
                    self.fall_distance = 0;
                    self.anim_frame = 0;
                }
                return;
            }
            self.y += 1;
            self.fall_distance = self.fall_distance.saturating_add(1);

            // Check if floater should deploy
            if self.is_floater() && self.fall_distance > 16 {
                self.state = State::Floating;
                self.anim_frame = 0;
                self.anim_timer = 0;
                return;
            }
        }
    }

    fn update_climbing(&mut self, terrain: &Terrain) {
        let dx = self.dir.dx();

        // Move up 1 pixel per tick
        self.y -= 1;

        // Check if we've reached the top: no wall ahead at head height
        // Need clear space at y-1 through y-4 ahead to step over
        let ahead = self.x + dx * 2;
        let clear_ahead = !terrain.is_solid(ahead, self.y - 1)
            && !terrain.is_solid(ahead, self.y - 2)
            && !terrain.is_solid(ahead, self.y - 3);

        if clear_ahead {
            // Step onto the top — move forward and find ground
            self.x += dx * 2;
            // Snap to ground surface on top of the wall
            for _ in 0..4 {
                if physics::has_ground(terrain, self.x, self.y) { break; }
                self.y += 1;
            }
            self.state = State::Walking;
            self.anim_frame = 0;
            return;
        }

        // Check for ceiling (can't climb further)
        if terrain.is_solid(self.x, self.y - 10) || terrain.is_solid(self.x - 1, self.y - 10) {
            self.dir = self.dir.flip();
            self.state = State::Falling;
            self.fall_distance = 0;
            self.anim_frame = 0;
        }
    }

    fn update_floating(&mut self, terrain: &Terrain) {
        // Float down slowly: 1 pixel every 2 ticks
        if self.anim_timer % 2 == 0 {
            if physics::has_ground(terrain, self.x, self.y) {
                self.state = State::Walking;
                self.fall_distance = 0;
                self.anim_frame = 0;
                return;
            }
            self.y += 1;
        }
    }

    fn update_building(&mut self, terrain: &mut Terrain) {
        // Every 8 ticks, place a brick and step forward+up
        if self.anim_timer == 0 && self.anim_frame % 2 == 0 {
            let dx = self.dir.dx();
            let brick_y = self.y - 1;

            // Place a 6-pixel-wide brick ahead
            // Last 3 bricks use brighter material as "running out" warning
            let remaining = BUILDER_STEPS - self.action_counter;
            let brick_mat = if remaining <= 3 { 5 } else { 6 };
            for i in 0..6 {
                let bx = self.x + dx * i;
                if !terrain.is_solid(bx, brick_y) {
                    terrain.set(bx, brick_y, brick_mat);
                }
            }

            // Step forward and up
            self.x += dx * 2;
            self.y -= 1;
            self.action_counter += 1;

            // Check for ceiling
            if physics::ceiling_above(terrain, self.x, self.y) {
                self.state = State::Walking;
                self.anim_frame = 0;
                return;
            }

            // Check if done
            if self.action_counter >= BUILDER_STEPS {
                self.state = State::Walking;
                self.anim_frame = 0;
            }
        }
    }

    fn update_bashing(&mut self, terrain: &mut Terrain) {
        // Every 4 ticks, remove terrain ahead and advance
        if self.anim_timer == 0 {
            let dx = self.dir.dx();

            // Check if there's terrain to bash
            if !physics::terrain_ahead_column(terrain, self.x, self.y, dx, 8) {
                self.state = State::Walking;
                self.anim_frame = 0;
                return;
            }

            // Check for steel
            let check_x = self.x + dx * 2;
            if physics::steel_in_region(terrain, check_x, self.y - 8, 2, 8) {
                self.dir = self.dir.flip();
                self.state = State::Walking;
                self.anim_frame = 0;
                return;
            }

            // Remove terrain in a column ahead (body height, preserve ground)
            for dy in 1..10 {
                for d in 1..=3 {
                    terrain.remove(self.x + dx * d, self.y - dy);
                }
            }

            // Move forward
            self.x += dx;

            // Check for ground
            if !physics::has_ground(terrain, self.x, self.y) {
                self.state = State::Falling;
                self.fall_distance = 0;
                self.anim_frame = 0;
            }
        }
    }

    fn update_mining(&mut self, terrain: &mut Terrain) {
        // Every 4 ticks, remove terrain diagonally and advance
        if self.anim_timer == 0 && self.anim_frame % 2 == 0 {
            let dx = self.dir.dx();

            // Check for steel below and ahead
            if physics::steel_in_region(terrain, self.x + dx, self.y, 2, 2) {
                self.state = State::Walking;
                self.anim_frame = 0;
                return;
            }

            // Remove terrain in a diagonal pattern
            for dy in 0..3 {
                for d in 0..3 {
                    terrain.remove(self.x + dx * d, self.y + dy);
                    terrain.remove(self.x + dx * d - 1, self.y + dy);
                }
            }

            // Move forward and down
            self.x += dx;
            self.y += 2;

            // Check if we've broken through
            if !physics::has_ground(terrain, self.x, self.y) {
                self.state = State::Falling;
                self.fall_distance = 0;
                self.anim_frame = 0;
            }
        }
    }

    fn update_digging(&mut self, terrain: &mut Terrain) {
        // Every 4 ticks, remove terrain below and move down
        if self.anim_timer == 0 && self.anim_frame % 2 == 0 {
            // Check for steel directly below
            if terrain.is_steel(self.x - 2, self.y) || terrain.is_steel(self.x + 2, self.y) {
                self.state = State::Walking;
                self.anim_frame = 0;
                return;
            }

            // Remove a row of terrain below the lemming
            for dx in -4..=4 {
                terrain.remove(self.x + dx, self.y);
            }

            // Move down
            self.y += 1;

            // Check if we've broken through (no ground on sides either)
            if !physics::has_ground(terrain, self.x, self.y)
                && !terrain.is_solid(self.x - 2, self.y)
                && !terrain.is_solid(self.x + 2, self.y)
            {
                self.state = State::Falling;
                self.fall_distance = 0;
                self.anim_frame = 0;
            }
        }
    }

    fn update_blocking(&mut self) {
        // Blocker just stands there. Other lemmings interact with it in the game update.
    }

    fn update_dying(&mut self) {
        // Play death animation, then die
        if self.anim_frame >= 8 {
            self.alive = false;
            self.state = State::Dead;
        }
    }

    fn update_exiting(&mut self) {
        // Play exit animation, then remove
        if self.anim_frame >= 8 {
            self.alive = false;
            self.saved = true;
            self.state = State::Dead;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Terrain;

    fn setup_walking(ground_y: i16) -> (Terrain, Lemming) {
        let mut t = Terrain::new(200, 80);
        t.fill_rect(0, ground_y, 200, 20, 1);
        let mut lem = Lemming::new(50, ground_y);
        lem.state = State::Walking;
        lem.dir = Dir::Right;
        (t, lem)
    }

    #[test]
    fn walking_moves_forward() {
        let (mut t, mut lem) = setup_walking(60);
        let start_x = lem.x;
        lem.update(&mut t);
        assert_eq!(lem.state, State::Walking);
        assert!(lem.x > start_x);
    }

    #[test]
    fn walking_turns_at_wall() {
        let (mut t, mut lem) = setup_walking(60);
        t.fill_rect(55, 40, 5, 20, 2); // wall at x=55..59
        lem.x = 54; // one pixel from wall
        // Walk into the wall — may take a tick or two
        for _ in 0..5 {
            lem.update(&mut t);
        }
        assert_eq!(lem.dir, Dir::Left);
    }

    #[test]
    fn safe_fall_survives() {
        let mut t = Terrain::new(100, 80);
        t.fill_rect(0, 70, 100, 10, 1);
        let mut lem = Lemming::new(50, 30);
        lem.state = State::Falling;

        for _ in 0..100 {
            lem.update(&mut t);
            if lem.state != State::Falling { break; }
        }
        assert_eq!(lem.state, State::Walking);
        assert!(lem.alive);
    }

    #[test]
    fn lethal_fall_kills() {
        let mut t = Terrain::new(100, 100);
        t.fill_rect(0, 90, 100, 10, 1);
        let mut lem = Lemming::new(50, 10);
        lem.state = State::Falling;

        for _ in 0..200 {
            lem.update(&mut t);
            if lem.state == State::Dying || !lem.alive { break; }
        }
        assert_eq!(lem.state, State::Dying);
    }

    #[test]
    fn floater_survives_lethal_fall() {
        let mut t = Terrain::new(100, 100);
        t.fill_rect(0, 90, 100, 10, 1);
        let mut lem = Lemming::new(50, 10);
        lem.state = State::Falling;
        lem.permanent_skills = PERM_FLOATER;

        for _ in 0..400 {
            lem.update(&mut t);
            if lem.state == State::Walking { break; }
        }
        assert_eq!(lem.state, State::Walking);
        assert!(lem.alive);
    }

    #[test]
    fn digger_removes_terrain() {
        let (mut t, mut lem) = setup_walking(60);
        assert!(lem.assign_skill(7));
        assert_eq!(lem.state, State::Digging);

        for _ in 0..50 {
            lem.update(&mut t);
        }
        assert!(!t.is_solid(50, 60));
    }

    #[test]
    fn climber_is_permanent() {
        let (_, mut lem) = setup_walking(60);
        assert!(lem.assign_skill(0));
        assert!(lem.is_climber());
        assert_eq!(lem.state, State::Walking);
        assert!(!lem.assign_skill(0)); // can't assign twice
    }

    #[test]
    fn cant_assign_action_while_falling() {
        let (_, mut lem) = setup_walking(60);
        lem.state = State::Falling;
        assert!(!lem.assign_skill(7)); // can't dig while falling
    }

    #[test]
    fn exiting_marks_saved() {
        let (mut t, mut lem) = setup_walking(60);
        lem.state = State::Exiting;
        lem.anim_frame = 0;

        for _ in 0..100 {
            lem.update(&mut t);
            if !lem.alive { break; }
        }
        assert!(!lem.alive);
        assert!(lem.saved);
    }

    #[test]
    fn walks_down_slope() {
        let mut t = Terrain::new(200, 80);
        // Create a 1-pixel step down at x=60
        t.fill_rect(0, 60, 60, 20, 1);  // left ground at y=60
        t.fill_rect(60, 61, 140, 19, 1); // right ground at y=61 (1px lower)
        let mut lem = Lemming::new(58, 60);
        lem.state = State::Walking;
        lem.dir = Dir::Right;

        for _ in 0..10 {
            lem.update(&mut t);
        }
        // Should have snapped down to the lower ground
        assert_eq!(lem.y, 61, "lemming should snap to 1px lower ground");
        assert_eq!(lem.state, State::Walking);
    }

    #[test]
    fn builder_places_bricks() {
        let (mut t, mut lem) = setup_walking(60);
        assert!(lem.assign_skill(4)); // builder
        assert_eq!(lem.state, State::Building);

        let start_x = lem.x;
        for _ in 0..100 {
            lem.update(&mut t);
            if lem.state == State::Walking { break; }
        }
        // Builder should have placed terrain and moved forward
        assert_eq!(lem.state, State::Walking, "builder should finish and walk");
        assert!(lem.x > start_x, "builder should have moved forward");
        // Check that some terrain was placed
        assert!(t.is_solid(start_x + 2, 59), "builder should place terrain");
    }

    #[test]
    fn blocker_stays_put() {
        let (mut t, mut lem) = setup_walking(60);
        let start_x = lem.x;
        assert!(lem.assign_skill(3)); // blocker
        assert_eq!(lem.state, State::Blocking);

        for _ in 0..20 {
            lem.update(&mut t);
        }
        assert_eq!(lem.x, start_x, "blocker should not move");
        assert_eq!(lem.state, State::Blocking);
    }
}
