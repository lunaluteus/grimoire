//! #16 (2026-12-18) — 「红色幻想乡 · 绯红夜想 ~ Scarlet Gensokyo · Crimson Nocturne」
//!
//! Original Reference:
//!   Touhou 06: Embodiment of Scarlet Devil (东方红魔乡) Stage 6 Final — Remilia Scarlet
//!   "Scarlet Gensokyo" (「紅色の幻想郷」) & Red Sign "Scarlet Meister" (紅符「スカーレットマイスタ」)
//!
//! Faithful EoSD Stage 6 Final Visuals & Architecture (scarlet_gensokyo.jpg & scarlet_meister.jpg)
//! + LuaSTG Weekly Remix ("绯红夜想 ~ Crimson Nocturne"):
//!   1. Alternating Giant Scarlet & Amethyst Bubble Rings (赤大弾 & 紫紅大弾):
//!      Remilia unleashes slow, stately rings of giant HDR white-shelled crimson (BigOrbRed)
//!      and crimson-violet (BigOrbViolet) bubbles that drift gracefully across the arena
//!      at z=13.8 behind crisp foreground bullets, reproducing scarlet_gensokyo.jpg verbatim.
//!   2. Dense Alternating Crimson Rosette Spirals (赤小玉旋花):
//!      Multi-arm rosettes of crisp crimson-rimmed white small orbs (OrbRed) unwind from
//!      Remilia's heart, gently curving during their first 50 frames before settling into
//!      pure straight-line flights through the giant bubble corridors.
//!   3. Three-Phase HP Progression (100% -> 65% -> 32% -> 0%):
//!      - Phase 1: Royal figure-8 hover, alternating single BigOrbRed / BigOrbViolet rings +
//!        alternating CW / CCW crimson orb rosettes.
//!      - Phase 2: Lateral glide anchors (-92 / 0 / +92) with twin-speed staggered bubble rings,
//!        interleaved opposing rosettes, and Scarlet Meister aimed crimson FireballRed fans.
//!      - Phase 3 (LuaSTG Weekly Remix — 「红雾终焉 · Crimson Mist Bloom」):
//!        Outermost BigOrbViolet bubbles (tag 182) bloom gracefully mid-arena (strictly guarded
//!        by player safety distance > 84px and y > -115) into delicate 5-petal slow OrbRed
//!        crimson mist constellations, backed by flanking FireballRed crescents for a dramatic
//!        EoSD Stage 6 Final climax.

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Player, PlayerBullet, PracticeState, DT,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

fn spawn_bubble_ring(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    origin: Vec2,
    kind: BulletKind,
    count: usize,
    phase: f32,
    speed: f32,
    tag: u8,
) {
    for k in 0..count {
        let a = phase + (k as f32 / count as f32) * TAU;
        let dir = Vec2::new(a.cos(), a.sin());
        spawn_enemy_bullet(commands, assets, kind, origin + dir * 24.0, dir * speed, tag);
    }
}

fn spawn_rosette_arms(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    origin: Vec2,
    arms: usize,
    phase: f32,
    speed: f32,
    tag: u8,
) {
    for k in 0..arms {
        let a = phase + (k as f32 / arms as f32) * TAU;
        let dir = Vec2::new(a.cos(), a.sin());
        spawn_enemy_bullet(
            commands,
            assets,
            BulletKind::OrbRed,
            origin + dir * 16.0,
            dir * speed,
            tag,
        );
    }
}

fn spawn_meister_fan(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    origin: Vec2,
    aim: f32,
    ways: usize,
    spread: f32,
    speed_lo: f32,
    speed_hi: f32,
) {
    let half = (ways.saturating_sub(1)) as f32 * 0.5;
    for k in 0..ways {
        let off = (k as f32 - half) * spread;
        let a = aim + off;
        let dir = Vec2::new(a.cos(), a.sin());
        let frac = if half > 0.0 {
            1.0 - ((k as f32 - half).abs() / half)
        } else {
            1.0
        };
        let spd = speed_lo + (speed_hi - speed_lo) * frac;
        spawn_enemy_bullet(
            commands,
            assets,
            BulletKind::FireballRed,
            origin + dir * 20.0,
            dir * spd,
            0,
        );
    }
}

pub fn step(
    commands: &mut Commands,
    state: &mut PracticeState,
    assets: &DanmakuAssets,
    player_pos: Vec2,
    boss_pos: Vec2,
    e_bullets: &mut Query<
        (Entity, &mut Transform, &mut EnemyBullet, &mut Mesh2d),
        (Without<Player>, Without<Boss>, Without<PlayerBullet>, Without<BombOrb>),
    >,
) {
    state.time_frozen = false;
    state.rewind_active = false;

    let sp = match state.difficulty {
        Difficulty::Normal => 0.90_f32,
        Difficulty::Hard => 1.06_f32,
        Difficulty::Lunatic => 1.22_f32,
    };

    // ---- 1. Update curved crimson rosettes (180/181) & Phase 3 Mist-Bloom bubbles (182) ----
    for (ent, tf, mut eb, _) in e_bullets.iter_mut() {
        if eb.tag == 180 || eb.tag == 181 {
            // Smooth early curl (0..50f) forming the iconic EoSD rosette, then crisp straight flight
            if eb.age <= 50 {
                let sign = if eb.tag == 180 { -1.0_f32 } else { 1.0_f32 };
                let taper = 1.0 - (eb.age as f32 / 50.0);
                let d_ang = sign * 0.62 * taper * DT;
                let (s, c) = d_ang.sin_cos();
                let v = eb.vel;
                eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
            }
        } else if eb.tag == 182 && eb.age == 104 {
            let pos = tf.translation.truncate();
            // Fairness guard: only shatter into crimson mist well away from player & above bottom zone
            if pos.y > -115.0 && pos.distance_squared(player_pos) > 84.0 * 84.0 {
                let base_ang = (pos - boss_pos).y.atan2((pos - boss_pos).x);
                let mist_spd = 78.0 * sp;
                for k in 0..5 {
                    let a = base_ang + (k as f32 / 5.0) * TAU;
                    let dir = Vec2::new(a.cos(), a.sin());
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbRed,
                        pos + dir * 10.0,
                        dir * mist_spd,
                        0,
                    );
                }
                spawn_particles(commands, assets, &mut state.rng, pos, 5, 110.0, 16);
                commands.entity(ent).despawn();
            } else {
                // Keep drifting peacefully as a regular bubble if too close to player
                eb.tag = 0;
            }
        }
    }

    // ---- 2. Three-Phase HP Progression (100% -> 65% -> 32% -> 0%) ----
    let hp_ratio = (state.boss_hp / state.boss_max_hp.max(1.0)).clamp(0.0, 1.0);
    let phase: u32 = if hp_ratio <= 0.32 || state.timer <= 16.0 {
        2
    } else if hp_ratio <= 0.65 {
        1
    } else {
        0
    };

    if phase > state.cycle_idx {
        state.cycle_idx = phase;
        state.clock_angle_min = 0.0;
        state.clock_angle_hour = 0.0;
        state.sfx_mask |= SFX_TIME_STOP;
        state.screen_shake = 8.5;
        state.overlay_tint = match phase {
            1 => Color::srgba(1.25, 0.16, 0.38, 0.34),
            _ => Color::srgba(1.38, 0.14, 0.62, 0.42),
        };
        spawn_shockwave(commands, assets, boss_pos, 355.0, 32);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 34, 235.0, 28);
    }

    if state.spell_phase_age < 24 {
        state.boss_target = Vec2::new(0.0, 148.0);
        state.clock_angle_min = 0.0;
        state.clock_angle_hour = 0.0;
        return;
    }

    let local_t = state.clock_angle_min as u32;
    let beat = state.clock_angle_hour as u32;

    match phase {
        // =====================================================================
        // PHASE 1 (100% -> 65%): Classic Scarlet Gensokyo Bubbles + Rosettes
        // =====================================================================
        0 => {
            let sway_x = (local_t as f32 * 0.018).sin() * 26.0;
            let sway_y = 148.0 + (local_t as f32 * 0.036).sin() * 8.0;
            state.boss_target = Vec2::new(sway_x, sway_y);

            let bubble_cad: u32 = match state.difficulty {
                Difficulty::Normal => 72,
                Difficulty::Hard => 60,
                Difficulty::Lunatic => 50,
            };
            if local_t % bubble_cad == 0 {
                let is_violet = beat % 2 == 1;
                let count = match state.difficulty {
                    Difficulty::Normal => 10,
                    Difficulty::Hard => 12,
                    Difficulty::Lunatic => 14,
                };
                let phase_ang = (beat as f32) * 0.27;
                spawn_bubble_ring(
                    commands,
                    assets,
                    boss_pos,
                    if is_violet {
                        BulletKind::BigOrbViolet
                    } else {
                        BulletKind::BigOrbRed
                    },
                    count,
                    phase_ang,
                    82.0 * sp,
                    0,
                );
                state.clock_angle_hour += 1.0;
                state.sfx_mask |= SFX_REWIND;
            }

            let ros_cad: u32 = match state.difficulty {
                Difficulty::Normal => 12,
                Difficulty::Hard => 10,
                Difficulty::Lunatic => 8,
            };
            if local_t % ros_cad == 0 {
                let cw = (local_t / 96) % 2 == 0;
                let arms = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 7,
                };
                let dir_sign = if cw { -1.0_f32 } else { 1.0_f32 };
                let spin = dir_sign * (local_t as f32) * 0.052;
                let spd = (122.0 + 18.0 * ((local_t as f32) * 0.04).sin()) * sp;
                spawn_rosette_arms(
                    commands,
                    assets,
                    boss_pos,
                    arms,
                    spin,
                    spd,
                    if cw { 180 } else { 181 },
                );
            }
        }

        // =====================================================================
        // PHASE 2 (65% -> 32%): Glide Anchors + Twin-Speed Bubbles + Meister Fan
        // =====================================================================
        1 => {
            const ANCHORS: [Vec2; 3] = [
                Vec2::new(0.0, 160.0),
                Vec2::new(-90.0, 148.0),
                Vec2::new(90.0, 148.0),
            ];
            let anchor_idx = ((local_t / 170) as usize) % 3;
            state.boss_target = ANCHORS[anchor_idx];

            // Scarlet Meister aimed crimson fan right after gliding to a new anchor!
            if local_t % 170 == 34 {
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                let ways = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 7,
                    Difficulty::Lunatic => 9,
                };
                spawn_meister_fan(commands, assets, boss_pos, aim, ways, 0.145, 138.0 * sp, 192.0 * sp);
                state.sfx_mask |= SFX_TIME_RESUME;
                spawn_shockwave(commands, assets, boss_pos, 180.0, 18);
            }

            // Twin-speed staggered giant bubble rings (outer violet + inner half-phase red)
            let bubble_cad: u32 = match state.difficulty {
                Difficulty::Normal => 86,
                Difficulty::Hard => 74,
                Difficulty::Lunatic => 64,
            };
            if local_t % bubble_cad == 0 {
                let count = match state.difficulty {
                    Difficulty::Normal => 9,
                    Difficulty::Hard => 11,
                    Difficulty::Lunatic => 13,
                };
                let ph = (beat as f32) * 0.31;
                spawn_bubble_ring(commands, assets, boss_pos, BulletKind::BigOrbViolet, count, ph, 96.0 * sp, 0);
                spawn_bubble_ring(
                    commands,
                    assets,
                    boss_pos,
                    BulletKind::BigOrbRed,
                    count,
                    ph + TAU / (count as f32 * 2.0),
                    72.0 * sp,
                    0,
                );
                state.clock_angle_hour += 1.0;
                state.sfx_mask |= SFX_REWIND;
            }

            // Interleaved counter-rotating crimson orb rosettes
            let ros_cad: u32 = match state.difficulty {
                Difficulty::Normal => 12,
                Difficulty::Hard => 10,
                Difficulty::Lunatic => 8,
            };
            if local_t % ros_cad == 0 {
                let step_idx = local_t / ros_cad;
                let cw = step_idx % 2 == 0;
                let arms = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 7,
                };
                let spin = (if cw { -1.0_f32 } else { 1.0_f32 }) * (local_t as f32) * 0.048;
                spawn_rosette_arms(
                    commands,
                    assets,
                    boss_pos,
                    arms,
                    spin,
                    128.0 * sp,
                    if cw { 180 } else { 181 },
                );
            }
        }

        // =====================================================================
        // PHASE 3 (32% -> 0%): LuaSTG Remix — 红雾终焉 · Crimson Mist Bloom
        // =====================================================================
        _ => {
            let sway_x = (local_t as f32 * 0.022).sin() * 34.0;
            state.boss_target = Vec2::new(sway_x, 144.0);

            let bubble_cad: u32 = match state.difficulty {
                Difficulty::Normal => 88,
                Difficulty::Hard => 74,
                Difficulty::Lunatic => 64,
            };
            if local_t % bubble_cad == 0 {
                let count = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 12,
                };
                let ph = (beat as f32) * 0.35;
                let is_bloom_wave = beat % 2 == 0;
                if is_bloom_wave {
                    // Tag 182 BigOrbViolet blooms gracefully into 5-petal crimson mist mid-arena!
                    spawn_bubble_ring(
                        commands,
                        assets,
                        boss_pos,
                        BulletKind::BigOrbViolet,
                        count,
                        ph,
                        86.0 * sp,
                        182,
                    );
                    state.sfx_mask |= SFX_TIME_RESUME;
                } else {
                    spawn_bubble_ring(
                        commands,
                        assets,
                        boss_pos,
                        BulletKind::BigOrbRed,
                        count + 2,
                        ph + 0.16,
                        78.0 * sp,
                        0,
                    );
                    state.sfx_mask |= SFX_REWIND;
                }
                state.clock_angle_hour += 1.0;
            }

            // Flanking Scarlet Meister FireballRed crescent every 140f
            if local_t % 140 == 70 {
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                let ways = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 7,
                    Difficulty::Lunatic => 9,
                };
                spawn_meister_fan(commands, assets, boss_pos, aim, ways, 0.13, 144.0 * sp, 198.0 * sp);
                spawn_shockwave(commands, assets, boss_pos, 210.0, 20);
            }

            // Dense rapid alternating crimson rosettes
            let ros_cad: u32 = match state.difficulty {
                Difficulty::Normal => 11,
                Difficulty::Hard => 9,
                Difficulty::Lunatic => 8,
            };
            if local_t % ros_cad == 0 {
                let step_idx = local_t / ros_cad;
                let cw = step_idx % 2 == 0;
                let arms = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 7,
                };
                let spin = (if cw { -1.0_f32 } else { 1.0_f32 }) * (local_t as f32) * 0.056;
                spawn_rosette_arms(
                    commands,
                    assets,
                    boss_pos,
                    arms,
                    spin,
                    134.0 * sp,
                    if cw { 180 } else { 181 },
                );
            }
        }
    }

    state.clock_angle_min += 1.0;
}
