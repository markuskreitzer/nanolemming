# Nanolemming

A complete Lemmings clone in Rust. Built for the [Vibe Check Challenge](https://vibecheckchallenge.com/).

**384KB binary** — fits on a floppy disk with room to spare.

## Features

- **24 hand-designed levels** across 5 terrain styles (earth, crystal, fire, stone, snow)
- **All 8 classic skills**: Climber, Floater, Exploder, Blocker, Builder, Basher, Miner, Digger
- **Chiptune music engine** with 4-channel synthesis and 3 original songs
- **Sound effects** for skill assignment, saves, splats, explosions, level complete
- **Pause-and-assign** — assign skills while the game is paused
- **Level progression** saved between sessions with completion tracking
- **Visual effects**: sky gradients, drifting clouds, twinkling stars, parallax mountains, terrain edge highlighting, grass tufts, vignette, screen shake, particle effects, fade transitions
- **Animated HUD**: skill icons show lemmings performing actions, pulsing selection, builder "running out" warning
- **Quality of life**: R to restart, Space to fast-forward, right-click to cycle targets, difficulty indicators, "can't win" detection, floating "+1" save popups

## Controls

| Key | Action |
|-----|--------|
| `1-8` | Select skill |
| `Left Click` | Assign selected skill to nearest lemming |
| `Right Click` | Cycle target through nearby lemmings |
| `P` | Pause (can still assign skills while paused) |
| `R` | Restart current level |
| `Space` | Fast-forward (3x speed) |
| `+/-` | Adjust release rate |
| `M` | Toggle music |
| `H` | Skills guide (from title screen) |
| `Arrow Keys` | Scroll viewport |
| `Esc` | Back / Exit |

## Building

```bash
cargo build --release
```

### macOS Note

If you get a `coreaudio-sys` build error, add to `.cargo/config.toml`:

```toml
[env]
BINDGEN_EXTRA_CLANG_ARGS = "--target=arm64-apple-darwin -isysroot /Library/Developer/CommandLineTools/SDKs/MacOSX.sdk"
```

## Architecture

| Module | Lines | Purpose |
|--------|-------|---------|
| `game.rs` | 812 | Game state machine, phase management, event system |
| `render.rs` | 893 | Software renderer with visual effects |
| `levels.rs` | 654 | 24 level definitions with automated validation tests |
| `sprites.rs` | 610 | 8x10 pixel art sprite data (8-frame walk cycle) |
| `lemming.rs` | 480 | Lemming entity with 8-ability state machine |
| `audio.rs` | 337 | Chiptune synthesis engine with SFX |
| `music.rs` | 264 | Song data (3 tracks: title, gameplay, dreamscape) |
| `font.rs` | 184 | 4x6 bitmap font |
| `level.rs` | 170 | Terrain data structure and building primitives |
| `main.rs` | 127 | Window setup, game loop, input/audio integration |
| `input.rs` | 121 | Framework-specific input polling |
| `color.rs` | 95 | Terrain palettes and color constants |
| `physics.rs` | 77 | Collision detection (pure functions) |
| `ui.rs` | 59 | UI layout constants and hit testing |

## Tech Stack

- **Rust** with `minifb` (windowing) and `tinyaudio` (audio output)
- Software-rendered at 320x200, scaled 4x (resizable with aspect ratio)
- All assets procedurally generated — no external files
- Zero-allocation render loop (stack-buffered text formatting)
- Game logic decoupled from framework via `GameInput` abstraction
- Automated level validation tests (`cargo test`)
