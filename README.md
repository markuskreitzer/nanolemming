# Nanolemming

A complete Lemmings clone in Rust. Built for the [Vibe Check Challenge](https://vibecheckchallenge.com/).

## Features

- **24 hand-designed levels** across 5 terrain styles (earth, crystal, fire, stone, snow)
- **All 8 classic skills**: Climber, Floater, Exploder, Blocker, Builder, Basher, Miner, Digger
- **Chiptune music engine** with 4-channel synthesis and 3 original songs
- **Sound effects** for skill assignment, saves, splats, explosions
- **Pause-and-assign** — assign skills while the game is paused
- **Level progression** saved between sessions
- **Parallax scrolling** backgrounds with twinkling stars
- **Particle effects** for explosions and deaths

## Controls

| Key | Action |
|-----|--------|
| `1-8` | Select skill (Climber, Floater, Exploder, Blocker, Builder, Basher, Miner, Digger) |
| `Left Click` | Assign selected skill to nearest lemming |
| `Right Click` | Cycle target through nearby lemmings |
| `P` | Pause (can still assign skills while paused) |
| `Space` | Fast-forward (3x speed) |
| `+/-` | Adjust release rate |
| `M` | Toggle music |
| `Arrow Keys` | Scroll viewport |
| `Esc` | Back / Exit |

## Building

```bash
cargo build --release
```

Binary: ~381KB (well under the 1.44MB floppy limit).

### macOS Note

If you get a `coreaudio-sys` build error, add to `.cargo/config.toml`:

```toml
[env]
BINDGEN_EXTRA_CLANG_ARGS = "--target=arm64-apple-darwin -isysroot /Library/Developer/CommandLineTools/SDKs/MacOSX.sdk"
```

## Architecture

| Module | Purpose |
|--------|---------|
| `main.rs` | Window setup, game loop, input mapping |
| `game.rs` | Game state machine, phase management |
| `lemming.rs` | Lemming entity, 8-ability state machine |
| `level.rs` | Terrain data structure and primitives |
| `levels.rs` | 24 level definitions |
| `render.rs` | Software renderer (320x200 framebuffer) |
| `audio.rs` | Chiptune synthesis engine |
| `music.rs` | Song data (3 tracks) |
| `physics.rs` | Collision detection |
| `sprites.rs` | 8x10 pixel art sprite data |
| `font.rs` | 4x6 bitmap font |
| `color.rs` | Terrain palettes and color constants |

## Tech Stack

- **Rust** with `minifb` (windowing) and `tinyaudio` (audio output)
- Software-rendered at 320x200, scaled 4x
- All assets procedurally generated — no external files
- Zero-allocation render loop (stack-buffered text formatting)
