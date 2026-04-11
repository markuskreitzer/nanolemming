mod audio;
mod color;
mod font;
mod game;
mod input;
mod lemming;
mod level;
mod levels;
mod music;
mod physics;
mod render;
mod sprites;
mod ui;

use std::sync::{Arc, Mutex};
use minifb::{Key, Scale, Window, WindowOptions};

use game::{GameInput, GameState};
use input::Input;
use render::{SCREEN_H, SCREEN_W};

fn main() {
    let mut window = Window::new(
        "Nanolemming",
        SCREEN_W,
        SCREEN_H,
        WindowOptions {
            scale: Scale::X4,
            resize: true,
            scale_mode: minifb::ScaleMode::AspectRatioStretch,
            ..WindowOptions::default()
        },
    )
    .expect("Failed to create window");

    window.set_target_fps(60);

    let mut buffer = vec![0u32; SCREEN_W * SCREEN_H];
    let mut game = GameState::new();
    let mut input = Input::new();

    // Start audio engine on background thread
    let audio_engine = audio::start();

    while window.is_open() && !game.should_quit() {
        input.update(&window);

        // Mute toggle (M key)
        let mute_pressed = window.is_key_pressed(Key::M, minifb::KeyRepeat::No);

        let game_input = GameInput {
            mouse_x: input.mouse_x,
            mouse_y: input.mouse_y,
            mouse_clicked: input.mouse_clicked,
            right_clicked: input.right_clicked,
            scroll_left: input.scroll_left,
            scroll_right: input.scroll_right,
            nav_left: input.nav_left,
            nav_right: input.nav_right,
            nav_up: input.nav_up,
            nav_down: input.nav_down,
            pause: input.pause,
            nuke: input.nuke,
            skill_keys: input.skill_keys,
            rate_up: input.rate_up,
            rate_down: input.rate_down,
            escape: input.escape,
            enter: input.enter,
            speed_up: input.speed_up,
            typed_letter: input.pressed_letter(&window),
        };

        let prev_phase = game.phase;
        game.update(&game_input);

        // Handle audio state changes
        update_audio(&audio_engine, &game, prev_phase, mute_pressed);

        render::render(&mut buffer, &game);

        window
            .update_with_buffer(&buffer, SCREEN_W, SCREEN_H)
            .expect("Failed to update buffer");
    }
}

fn update_audio(
    engine: &Arc<Mutex<audio::MusicEngine>>,
    game: &GameState,
    prev_phase: game::GamePhase,
    mute_pressed: bool,
) {
    if let Ok(mut eng) = engine.try_lock() {
        if mute_pressed {
            eng.muted = !eng.muted;
        }

        // Switch songs on phase transitions
        if game.phase != prev_phase {
            match game.phase {
                game::GamePhase::Title | game::GamePhase::Help | game::GamePhase::LevelSelect
                | game::GamePhase::LevelComplete | game::GamePhase::LevelFailed
                | game::GamePhase::GameWon => {
                    eng.set_song(&music::TITLE_SONG);
                }
                game::GamePhase::Playing | game::GamePhase::Paused => {
                    // Dreamscape levels (11+) get the ethereal song
                    if game.current_level >= 10 {
                        eng.set_song(&music::DREAM_SONG);
                    } else {
                        eng.set_song(&music::GAMEPLAY_SONG);
                    }
                }
                game::GamePhase::Quit => {}
            }
        }

        // Trigger sound effects from game events
        for event in &game.events {
            match event {
                game::GameEvent::SkillAssigned => eng.play_assign(),
                game::GameEvent::LemmingSaved => eng.play_saved(),
                game::GameEvent::LemmingSplatted => eng.play_splat(),
                game::GameEvent::LemmingExploded => eng.play_explosion(),
                game::GameEvent::LevelWon => eng.play_win(),
            }
        }
    }
}
