# Grimoire — 符卡魔导书

> Single Spell Card Practice Archive built with **Bevy 0.20 (Rust → WASM)** and deployed automatically to **GitHub Pages**.

Play online: **https://lunaluteus.github.io/grimoire/**

## Design Principles

- **Single Spell Card Practice Only**: Focused, clean, zero-latency retry (`R`), per-difficulty capture tracking, and deterministic 60Hz ECS simulation with WebGL2 HDR Bloom.
- **LuaSTG Weekly Style Remixes**: Each entry takes a specific, named original Touhou Spell Card (from 红妖永风地星绀 — EoSD / PCB / IN / MoF / SA / UFO / LoLK), verifies its real in-game visual & mechanical DNA first, and builds a creative remix around it.
- **Chronological Archive**: Entries are ordered by release date.

## Spell Card Index

| # | Release Date | Remix Title | Original Reference |
|---|--------------|-------------|--------------------|
| `#03` | `2026-12-17` | 幽蝶「反魂蝶 -双华轮回- ~ Reflowering Cycle」 | 《东方妖妖梦》Stage 6 终符 · 西行寺幽幽子 · 「反魂蝶 -八分咲-」 |
| `#02` | `2026-12-17` | 奇术「无尽温顺的时钟眼 ~ Eternal Meek · Eye of the Storm」 | 《东方红魔乡》Stage 6 道中 · 十六夜咲夜 · 奇术「エターナルミーク」 |
| `#01` | `2026-12-17` | 时镜「双刻之界 ~ The Dual World」 | 《东方红魔乡》Stage 5 · 十六夜咲夜 · 幻世「ザ・ワールド」 |

## Controls

- `↑↓←→` / `WASD` (or pointer/touch drag): Move
- `Shift`: Focus (slow movement, hitbox & concentrated needles)
- `Z` / `J` / `Space` (`C` toggles Auto-Fire): Shoot
- `X` / `K`: Spell Bomb (`0.2s` deathbomb grace window)
- `R`: Instant Retry
- `P` / `Esc`: Pause
- `M`: Mute SFX
