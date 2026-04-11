use minifb::{Key, MouseButton, MouseMode, Window};

pub struct Input {
    pub mouse_x: i16,
    pub mouse_y: i16,
    pub mouse_down: bool,
    pub mouse_clicked: bool,
    pub scroll_left: bool,
    pub scroll_right: bool,
    pub nav_left: bool,
    pub nav_right: bool,
    pub nav_up: bool,
    pub nav_down: bool,
    pub pause: bool,
    pub nuke: bool,
    pub speed_up: bool,
    pub skill_keys: [bool; 8],
    pub rate_up: bool,
    pub rate_down: bool,
    pub escape: bool,
    pub enter: bool,
    pub right_clicked: bool,
    prev_mouse_down: bool,
    prev_right_down: bool,
}

impl Input {
    pub fn new() -> Self {
        Self {
            mouse_x: 0,
            mouse_y: 0,
            mouse_down: false,
            mouse_clicked: false,
            scroll_left: false,
            scroll_right: false,
            nav_left: false,
            nav_right: false,
            nav_up: false,
            nav_down: false,
            pause: false,
            nuke: false,
            speed_up: false,
            skill_keys: [false; 8],
            rate_up: false,
            rate_down: false,
            escape: false,
            enter: false,
            right_clicked: false,
            prev_mouse_down: false,
            prev_right_down: false,
        }
    }

    pub fn update(&mut self, window: &Window) {
        if let Some((mx, my)) = window.get_mouse_pos(MouseMode::Clamp) {
            self.mouse_x = mx as i16;
            self.mouse_y = my as i16;
        }

        let mouse_now = window.get_mouse_down(MouseButton::Left);
        self.mouse_clicked = mouse_now && !self.prev_mouse_down;
        self.mouse_down = mouse_now;
        self.prev_mouse_down = mouse_now;

        let right_now = window.get_mouse_down(MouseButton::Right);
        self.right_clicked = right_now && !self.prev_right_down;
        self.prev_right_down = right_now;

        // Held keys for scrolling
        self.scroll_left = window.is_key_down(Key::Left);
        self.scroll_right = window.is_key_down(Key::Right);

        // Edge-triggered keys for menu navigation
        self.nav_left = window.is_key_pressed(Key::Left, minifb::KeyRepeat::Yes);
        self.nav_right = window.is_key_pressed(Key::Right, minifb::KeyRepeat::Yes);
        self.nav_up = window.is_key_pressed(Key::Up, minifb::KeyRepeat::Yes);
        self.nav_down = window.is_key_pressed(Key::Down, minifb::KeyRepeat::Yes);

        self.pause = window.is_key_pressed(Key::P, minifb::KeyRepeat::No);
        self.nuke = window.is_key_pressed(Key::F12, minifb::KeyRepeat::No);
        self.speed_up = window.is_key_down(Key::Space);

        self.skill_keys = [
            window.is_key_pressed(Key::Key1, minifb::KeyRepeat::No),
            window.is_key_pressed(Key::Key2, minifb::KeyRepeat::No),
            window.is_key_pressed(Key::Key3, minifb::KeyRepeat::No),
            window.is_key_pressed(Key::Key4, minifb::KeyRepeat::No),
            window.is_key_pressed(Key::Key5, minifb::KeyRepeat::No),
            window.is_key_pressed(Key::Key6, minifb::KeyRepeat::No),
            window.is_key_pressed(Key::Key7, minifb::KeyRepeat::No),
            window.is_key_pressed(Key::Key8, minifb::KeyRepeat::No),
        ];

        self.rate_up = window.is_key_pressed(Key::Equal, minifb::KeyRepeat::Yes)
            || window.is_key_pressed(Key::NumPadPlus, minifb::KeyRepeat::Yes);
        self.rate_down = window.is_key_pressed(Key::Minus, minifb::KeyRepeat::Yes)
            || window.is_key_pressed(Key::NumPadMinus, minifb::KeyRepeat::Yes);

        self.escape = window.is_key_pressed(Key::Escape, minifb::KeyRepeat::No);
        self.enter = window.is_key_pressed(Key::Enter, minifb::KeyRepeat::No);
    }

    /// Returns a letter key that was just pressed (A-Z), or None.
    pub fn pressed_letter(&self, window: &Window) -> Option<u8> {
        let keys = [
            (Key::A, b'A'), (Key::B, b'B'), (Key::C, b'C'), (Key::D, b'D'),
            (Key::E, b'E'), (Key::F, b'F'), (Key::G, b'G'), (Key::H, b'H'),
            (Key::I, b'I'), (Key::J, b'J'), (Key::K, b'K'), (Key::L, b'L'),
            (Key::M, b'M'), (Key::N, b'N'), (Key::O, b'O'), (Key::P, b'P'),
            (Key::Q, b'Q'), (Key::R, b'R'), (Key::S, b'S'), (Key::T, b'T'),
            (Key::U, b'U'), (Key::V, b'V'), (Key::W, b'W'), (Key::X, b'X'),
            (Key::Y, b'Y'), (Key::Z, b'Z'),
        ];
        for &(key, ch) in &keys {
            if window.is_key_pressed(key, minifb::KeyRepeat::No) {
                return Some(ch);
            }
        }
        None
    }
}
