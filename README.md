# Nanolemming

> A complete Lemmings clone in Rust. **384KB binary** — fits on a quarter of a floppy disk.

Built for the [Vibe Check Challenge](https://vibecheckchallenge.com/): AI-generated code, all assets embedded, under 1.44MB.

![Nanolemming Title Screen](screenshots/title_anim.gif)

## Gameplay

Guide your lemmings from the entry trapdoor to the exit by assigning them skills. Each level gives you a limited set of abilities and a target number of lemmings to save.

![Dig Down — Level 1](screenshots/gameplay.png)
*Level 1: "Dig Down" — rolling hills, grass tufts, starfield sky, and a platform to dig through*

![Terrain Detail](screenshots/terrain.png)
*Sky gradients, twinkling stars, parallax mountains, edge-highlighted terrain with grass*

## Features

**Gameplay**
- 24 hand-designed levels across 5 terrain styles (earth, crystal, fire, stone, snow)
- All 8 classic skills: Climber, Floater, Exploder, Blocker, Builder, Basher, Miner, Digger
- Pause the game and assign skills at your leisure — no frantic clicking
- Instant restart with `R`, fast-forward with `Space`
- "Can't win" detection suggests retry when the level becomes unwinnable
- Progress saved between sessions with per-level completion tracking

**Audio**
- 4-channel chiptune synthesis engine (square, triangle, noise, pulse waveforms)
- 3 original songs: upbeat title march, energetic gameplay tune, ethereal dreamscape melody
- Sound effects: skill assignment blips, save arpeggios, splat bursts, explosion booms, win fanfare

**Visual Polish**
- Sky gradients with drifting clouds and twinkling stars
- Parallax scrolling distant mountains (1/4 speed)
- Terrain edge highlighting with grass tufts
- Particle effects for explosions, splats, and exit sparkles
- Screen shake on explosions, pulsing exit glow, vignette
- 8-frame walk cycle with arm swings
- Animated trapdoor, countdown overlay, fade transitions

**UI**
- Skill buttons show animated lemming sprites performing each action
- Pulsing highlight on selected skill, dimmed empty skills
- Builder "running out" warning (last 3 bricks change color)
- Level select with terrain preview thumbnails and difficulty indicators
- Remaining lemmings counter above trapdoor, floating "+1" save popups
- Help screen (`H`) with animated guide to all 8 skills

## Controls

| Key | Action |
|-----|--------|
| `1`-`8` | Select skill (Climber, Floater, Exploder, Blocker, Builder, Basher, Miner, Digger) |
| `Left Click` | Assign skill to nearest lemming |
| `Right Click` | Cycle through nearby lemmings |
| `P` | Pause (skills can be assigned while paused) |
| `R` | Restart current level |
| `Space` | Fast-forward (3x speed) |
| `+` / `-` | Adjust lemming release rate |
| `M` | Toggle music |
| `H` | Skills guide (title screen) |
| `Arrow Keys` | Scroll viewport |
| `Esc` | Back / Exit |

## Building

```bash
cargo build --release
# Binary: target/release/nanolemming (~384KB)
```

Requires Rust toolchain. Only dependencies: `minifb` (windowing) and `tinyaudio` (audio output).

### macOS Build Note

If `coreaudio-sys` fails to build, the project includes a `.cargo/config.toml` with the fix. If building on a different machine, ensure this is set:

```toml
[env]
BINDGEN_EXTRA_CLANG_ARGS = "--target=arm64-apple-darwin -isysroot /Library/Developer/CommandLineTools/SDKs/MacOSX.sdk"
```

### Running Tests

```bash
cargo test
# 18 tests: physics, lemming behavior, and level validation
```

## Architecture

```
nanolemming (384KB, 5,200 lines)
├── game.rs      — Game state machine, phase management, event system
├── render.rs    — Software renderer: terrain, sprites, HUD, effects
├── lemming.rs   — Lemming entity with 8-ability state machine
├── levels.rs    — 24 level definitions with automated validation tests
├── sprites.rs   — 8x10 pixel art sprite data (8-frame walk cycle)
├── audio.rs     — Chiptune synthesis engine with SFX
├── music.rs     — Song data (3 tracks: title, gameplay, dreamscape)
├── level.rs     — Terrain data structure and building primitives
├── physics.rs   — Collision detection (pure functions, no side effects)
├── font.rs      — 4x6 bitmap font (ASCII 32-95)
├── color.rs     — 5 terrain palettes, sky gradients, UI colors
├── input.rs     — Framework-specific input polling
├── ui.rs        — UI layout constants and hit testing
└── main.rs      — Window setup, game loop, input/audio integration
```

**Key design decisions:**
- **Software-rendered** at 320x200, scaled 4x (resizable with aspect ratio)
- **All assets in code** — sprites, music, font, levels are const arrays. No external files.
- **Zero-allocation render loop** — stack-buffered text formatting, no per-frame heap allocations
- **Game logic decoupled from framework** — `GameInput` abstraction means game code never touches `minifb`
- **Pure physics functions** — `has_ground()`, `wall_ahead()`, `step_height()` are stateless and fully testable

## Level Themes

| # | Name | Style | Skills |
|---|------|-------|--------|
| 1 | Dig Down | Earth | Digger |
| 2 | Bridge Gap | Earth | Builder |
| 3 | Bash Through | Earth | Basher |
| 4 | Float Down | Crystal | Floater |
| 5 | Climb Wall | Earth | Climber |
| 6 | Crystal Cavern | Crystal | Basher + Digger |
| 7 | Block N Save | Earth | Blocker |
| 8 | Mine Away | Fire | Miner |
| 9 | Multi Skill | Stone | Builder + Basher |
| 10 | Steel Trap | Stone | Basher + Climber |
| 11 | Floating Isles | Crystal | Floater + Builder |
| 12 | Ancient Ruins | Stone | Climber + Builder + Basher |
| 13 | Volcano | Fire | Mixed |
| 14 | Mushroom Grove | Earth | Floater + Builder |
| 15 | Frozen Peak | Snow | Climber + Floater + Builder |
| 16 | Stairway | Stone | Builder + Floater |
| 17 | Underground | Crystal | Basher + Digger + Floater |
| 18 | Dual Paths | Earth | Climber + Builder |
| 19 | All Skills | Crystal | All 8 skills |
| 20 | Tower Babel | Stone | Floater + Basher + Digger |
| 21 | Moonlit Bridge | Stone | Climber + Floater + Builder |
| 22 | Enchanted | Earth | Climber + Floater + Builder + Basher |
| 23 | Skyline | Stone | All skills (wide scrolling city) |
| 24 | Grand Finale | Earth | All skills |
