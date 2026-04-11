pub const STEEL: u8 = 7;

pub struct Terrain {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>, // 0=air, 1-6=terrain material, 7=steel
}

impl Terrain {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0u8; width * height],
        }
    }

    pub fn get(&self, x: i16, y: i16) -> u8 {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return 0;
        }
        self.pixels[y as usize * self.width + x as usize]
    }

    pub fn set(&mut self, x: i16, y: i16, val: u8) {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            self.pixels[y as usize * self.width + x as usize] = val;
        }
    }

    pub fn is_solid(&self, x: i16, y: i16) -> bool {
        self.get(x, y) != 0
    }

    pub fn is_steel(&self, x: i16, y: i16) -> bool {
        self.get(x, y) == STEEL
    }

    /// Remove terrain at (x,y) if it's not steel. Returns true if removed.
    pub fn remove(&mut self, x: i16, y: i16) -> bool {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            let idx = y as usize * self.width + x as usize;
            if self.pixels[idx] != 0 && self.pixels[idx] != STEEL {
                self.pixels[idx] = 0;
                return true;
            }
        }
        false
    }

    // Terrain building primitives

    pub fn fill_rect(&mut self, x: i16, y: i16, w: u16, h: u16, material: u8) {
        for dy in 0..h as i16 {
            for dx in 0..w as i16 {
                self.set(x + dx, y + dy, material);
            }
        }
    }

    pub fn fill_circle(&mut self, cx: i16, cy: i16, r: u16, material: u8) {
        let r = r as i16;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r {
                    self.set(cx + dx, cy + dy, material);
                }
            }
        }
    }

    /// Fill the bottom half of a circle (dome/hill shape).
    pub fn fill_hill(&mut self, cx: i16, ground_y: i16, r: u16, material: u8) {
        let r = r as i16;
        for dy in -r..=0 {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r {
                    self.set(cx + dx, ground_y + dy, material);
                }
            }
        }
    }

    /// Fill a column/pillar with optional top cap.
    pub fn fill_pillar(&mut self, x: i16, y: i16, w: u16, h: u16, material: u8) {
        self.fill_rect(x, y, w, h, material);
        // Add a small cap on top
        let cap_w = w + 4;
        self.fill_rect(x - 2, y - 2, cap_w, 3, material);
    }

    /// Fill a stalactite (inverted triangle hanging from ceiling).
    pub fn fill_stalactite(&mut self, cx: i16, top_y: i16, length: u16, material: u8) {
        for dy in 0..length as i16 {
            let half_w = ((length as i16 - dy) * 3) / (length as i16).max(1);
            for dx in -half_w..=half_w {
                self.set(cx + dx, top_y + dy, material);
            }
        }
    }

    /// Fill a stalagmite (triangle rising from ground).
    pub fn fill_stalagmite(&mut self, cx: i16, base_y: i16, height: u16, material: u8) {
        for dy in 0..height as i16 {
            let half_w = ((height as i16 - dy) * 3) / (height as i16).max(1);
            for dx in -half_w..=half_w {
                self.set(cx + dx, base_y - dy, material);
            }
        }
    }

    pub fn remove_circle(&mut self, cx: i16, cy: i16, r: u16) {
        let r = r as i16;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r {
                    self.remove(cx + dx, cy + dy);
                }
            }
        }
    }

    pub fn fill_slope(&mut self, x: i16, y: i16, w: u16, rise: i16, thickness: u16, material: u8) {
        let w = w as i16;
        for dx in 0..w {
            let slope_y = y + (rise * dx) / w;
            for t in 0..thickness as i16 {
                self.set(x + dx, slope_y + t, material);
            }
        }
    }

    pub fn fill_arch(&mut self, cx: i16, cy: i16, outer_r: u16, inner_r: u16, material: u8) {
        let or2 = (outer_r as i32) * (outer_r as i32);
        let ir2 = (inner_r as i32) * (inner_r as i32);
        let r = outer_r as i16;
        for dy in -r..=0 {
            for dx in -r..=r {
                let d2 = (dx as i32) * (dx as i32) + (dy as i32) * (dy as i32);
                if d2 <= or2 && d2 >= ir2 {
                    self.set(cx + dx, cy + dy, material);
                }
            }
        }
        // Pillars
        for dy in 0..inner_r as i16 {
            for t in 0..(outer_r - inner_r) as i16 {
                self.set(cx - r + t, cy + dy, material);
                self.set(cx + (inner_r as i16) + t, cy + dy, material);
            }
        }
    }
}

pub struct LevelDef {
    pub name: &'static str,
    pub num_lemmings: u8,
    pub save_requirement: u8,
    pub release_rate: u8,
    pub time_limit_secs: u16,
    pub skill_counts: [u8; 8], // CLM, FLT, EXP, BLK, BLD, BSH, MIN, DIG
    pub entry_x: i16,
    pub entry_y: i16,
    pub exit_x: i16,
    pub exit_y: i16,
    pub terrain_width: u16,
    pub terrain_height: u16,
    pub style: u8,
    pub build_fn: fn(&mut Terrain),
}
