//! #42 (2026-12-21) — 虹符「芳华绚烂 · 彩虹之风铃 · 华想梦葛 · 极彩台风 ~ Rainbow Wind Chime」
//!
//! Original Reference:
//!   Touhou 6: Embodiment of Scarlet Devil (东方红魔乡) Stage 3 Boss
//!   Boss: Hong Meiling (紅美鈴 / 红美铃)
//!   Flower Sign "Gorgeous Sweet Flower" (華符「芳華絢爛」)
//!   Rainbow Sign "Colorful Rainbow Wind Chime" (虹符「彩虹の風鈴」)
//!   Illusion Sign "Imaginary Flower Yumekazura" (幻符「華想夢葛」)
//!   Colorful Sign "Colorful Light Chaotic Dance" / "Extreme Color Typhoon" (彩符「彩光乱舞」 / 彩符「極彩颱風」)
//!
//! Faithful Visuals (verified from 6 THBWiki EoSD Stage 3 official portrait & gameplay screenshots):
//!   - Hong Meiling sprite (`boss_meiling`: olive-gold beret cap with five-pointed pearl-pink
//!     star emblem `龍`, long vibrant crimson-coral hair with twin front braids & black bows,
//!     deep ocean-blue eyes, white collared blouse with black ribbon under olive-emerald Chinese
//!     qipao vest & skirt with pale-mint frog clasps & side sash) + 5 orbiting Five-Pointed
//!     Rainbow Dragon-Star Emblems (`dragon_star_orb`).
//!   - Phase 0 (HP 100% -> 75% — 華符「芳華絢爛」 Gorgeous Sweet Flower):
//!     * Blossoming golden-yellow petal streams (`RiceGold`) spiraling around a pulsing rosy-crimson
//!       petal corona (`RiceRed`, `TAG_FLOWER_PETAL`)!
//!   - Phase 1 (HP 75% -> 50% — 虹符「彩虹の風鈴」 Colorful Rainbow Wind Chime):
//!     * Iconic EoSD full-spectrum counter-rotating rainbow spirals (`RiceRed`, `RiceGold`,
//!       `RiceGreen`, `RiceCyan`, `RiceBlue`, `ScaleMagenta`, `RiceWhite`, `TAG_WIND_CHIME`)!
//!   - Phase 2 (HP 50% -> 25% — 幻符「華想夢葛」 Imaginary Flower Yumekazura):
//!     * Dreamy 5-petal cloud wreaths of glowing cobalt-blue & frost-white pearls (`OrbBlue`,
//!       `OrbFrost`, `TAG_YUMEKAZURA`) expanding and drifting gently in curving spirals!
//!   - Phase 3 (HP 25% -> 0% — 彩符「彩光乱舞」 / 彩符「極彩颱風」 Extreme Color Typhoon):
//!     * Sweeping rainbow whip arcs & swirling polychrome typhoon vortex (`RiceRed`, `RiceGold`,
//!       `RiceGreen`, `RiceCyan`, `RiceBlue`, `TAG_COLOR_TYPHOON`)!

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_FLOWER_PETAL: u8 = 247;
const TAG_WIND_CHIME: u8 = 248;
const TAG_YUMEKAZURA: u8 = 249;
const TAG_COLOR_TYPHOON: u8 = 250;

fn rainbow_rice(idx: usize) -> BulletKind {
    match idx % 7 {
        0 => BulletKind::RiceRed,
        1 => BulletKind::RiceGold,
        2 => BulletKind::RiceGreen,
        3 => BulletKind::RiceCyan,
        4 => BulletKind::RiceBlue,
        5 => BulletKind::ScaleMagenta,
        _ => BulletKind::RiceWhite,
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
    // Frame 1: deploy 5 orbiting Five-Pointed Rainbow Dragon-Star Emblems (`dragon_star_orb`)!
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 148.0);
        for k in 0..5 {
            let ang: f32 = (k as f32 / 5.0) * TAU + FRAC_PI_2;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 88.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 88.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.dragon_star_orb.clone()),
                MeshMaterial2d(assets.mat_white.clone()),
                Transform::from_xyz(p.x, p.y, 7.6),
            ));
        }
    }

    let sp: f32 = match state.difficulty {
        Difficulty::Normal => 0.90,
        Difficulty::Hard => 1.06,
        Difficulty::Lunatic => 1.22,
    };

    // 4 phases by HP ratio:
    //   0 (100%->75%): 華符「芳華絢爛」 (Gorgeous Sweet Flower)
    //   1 (75%->50%):  虹符「彩虹の風鈴」 (Colorful Rainbow Wind Chime)
    //   2 (50%->25%):  幻符「華想夢葛」 (Imaginary Flower Yumekazura)
    //   3 (25%->0%):   彩符「彩光乱舞」 / 彩符「極彩颱風」 (Extreme Color Typhoon)
    let hp_ratio = (state.boss_hp / state.boss_max_hp.max(1.0)).clamp(0.0, 1.0);
    let phase: u32 = if hp_ratio > 0.75 {
        0
    } else if hp_ratio > 0.50 {
        1
    } else if hp_ratio > 0.25 {
        2
    } else {
        3
    };

    if state.cycle_idx != phase {
        state.cycle_idx = phase;
        state.spell_phase_age = 0;
        state.time_frozen = false;
        state.overlay_tint = match phase {
            1 => Color::srgba(0.16, 0.88, 0.78, 0.22),
            2 => Color::srgba(0.20, 0.36, 0.98, 0.26),
            _ => Color::srgba(0.95, 0.38, 0.58, 0.24),
        };
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 280.0, 28);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 46, 235.0, 34);
    }

    let pf = state.spell_phase_age;
    let tf = state.frame as f32;

    // -------------------------------------------------------------------------
    // Dynamic rainbow & flower projectile curves
    // -------------------------------------------------------------------------
    for (_, _, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_FLOWER_PETAL => {
                // Graceful blossoming flower swirl
                if eb.age >= 8 && eb.age < 58 {
                    let turn: f32 = if eb.stored_vel.x >= 0.0 { 0.011 } else { -0.011 };
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            TAG_WIND_CHIME => {
                // Gentle wind-chime breeze arc
                if eb.age >= 10 && eb.age < 66 {
                    let turn: f32 = if eb.stored_vel.y >= 0.0 { 0.009 } else { -0.009 };
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            TAG_YUMEKAZURA => {
                // Dreamy Yumekazura pearl deceleration then blooming curve
                if eb.age >= 12 && eb.age < 32 {
                    eb.vel *= 0.972;
                } else if eb.age >= 32 && eb.age < 84 {
                    let turn: f32 = 0.013;
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            TAG_COLOR_TYPHOON => {
                // Swirling polychrome typhoon spin!
                if eb.age >= 6 && eb.age < 74 {
                    let turn: f32 = -0.015;
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            _ => {}
        }
    }

    // -------------------------------------------------------------------------
    // Phase-specific choreography & authentic EoSD Stage 3 patterns
    // -------------------------------------------------------------------------
    match phase {
        // =====================================================================
        // PHASE 0: 華符「芳華絢爛」 (Flower Sign "Gorgeous Sweet Flower")
        // =====================================================================
        0 => {
            state.boss_target = Vec2::new((tf * 0.014).sin() * 48.0, 152.0 + (tf * 0.028).cos() * 10.0);

            // Radiant golden-yellow spiraling flower petals!
            let gold_period = match state.difficulty {
                Difficulty::Normal => 12,
                Difficulty::Hard => 9,
                Difficulty::Lunatic => 7,
            };
            if pf % gold_period == 0 {
                let arms = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let spin: f32 = (pf as f32) * 0.052;
                for k in 0..arms {
                    let a = spin + (k as f32 / arms as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (124.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::RiceGold, boss_pos, vel, TAG_FLOWER_PETAL);
                }
            }

            // Tight rosy-crimson blossom corona ring every 48 frames (matching screenshot 2!)
            if pf % 48 == 24 {
                let n = match state.difficulty {
                    Difficulty::Normal => 22,
                    Difficulty::Hard => 28,
                    Difficulty::Lunatic => 34,
                };
                let offset: f32 = (pf as f32) * 0.02;
                for i in 0..n {
                    let a = offset + (i as f32 / n as f32) * TAU;
                    let origin = boss_pos + Vec2::new(a.cos(), a.sin()) * 24.0;
                    let vel = Vec2::new(a.cos(), a.sin()) * (108.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::RiceRed, origin, vel, 0);
                }
                spawn_shockwave(commands, assets, boss_pos, 150.0, 18);
            }
        }

        // =====================================================================
        // PHASE 1: 虹符「彩虹の風鈴」 (Rainbow Sign "Colorful Rainbow Wind Chime")
        // =====================================================================
        1 => {
            state.boss_target = Vec2::new((tf * 0.012).sin() * 32.0, 150.0 + (tf * 0.024).cos() * 10.0);

            // Iconic full-spectrum counter-rotating 7-color rainbow rice-petal chimes!
            let chime_period = match state.difficulty {
                Difficulty::Normal => 11,
                Difficulty::Hard => 8,
                Difficulty::Lunatic => 6,
            };
            if pf % chime_period == 0 {
                let spokes = match state.difficulty {
                    Difficulty::Normal => 7,
                    Difficulty::Hard => 9,
                    Difficulty::Lunatic => 11,
                };
                let step_idx = (pf / chime_period) as usize;
                let dir: f32 = if (pf / 96) % 2 == 0 { 1.0 } else { -1.0 };
                let rot: f32 = (pf as f32) * 0.062 * dir;
                for k in 0..spokes {
                    let a = rot + (k as f32 / spokes as f32) * TAU;
                    let spd = (118.0 + ((step_idx + k) % 3) as f32 * 18.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = rainbow_rice(step_idx + k);
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_WIND_CHIME);
                }
            }
        }

        // =====================================================================
        // PHASE 2: 幻符「華想夢葛」 (Illusion Sign "Imaginary Flower Yumekazura")
        // =====================================================================
        2 => {
            state.boss_target = Vec2::new((tf * 0.015).sin() * 58.0, 146.0 + (tf * 0.030).cos() * 14.0);

            // Blooming 5-petal cloud clusters of luminous cobalt-blue & frosty-white pearls!
            let bloom_period = match state.difficulty {
                Difficulty::Normal => 30,
                Difficulty::Hard => 23,
                Difficulty::Lunatic => 17,
            };
            if pf % bloom_period == 0 {
                let petals = 5;
                let base_rot: f32 = (pf as f32) * 0.042;
                let per_petal = match state.difficulty {
                    Difficulty::Normal => 3,
                    Difficulty::Hard => 4,
                    Difficulty::Lunatic => 5,
                };
                for p in 0..petals {
                    let pa = base_rot + (p as f32 / petals as f32) * TAU;
                    let center = boss_pos + Vec2::new(pa.cos(), pa.sin()) * 42.0;
                    for j in 0..per_petal {
                        let a = pa + (j as f32 / per_petal as f32) * TAU;
                        let spd = (102.0 + (j % 2) as f32 * 22.0) * sp;
                        let vel = Vec2::new(a.cos(), a.sin()) * spd;
                        let kind = if j % 2 == 0 { BulletKind::OrbBlue } else { BulletKind::OrbFrost };
                        spawn_enemy_bullet(commands, assets, kind, center, vel, TAG_YUMEKAZURA);
                    }
                }
            }
        }

        // =====================================================================
        // PHASE 3: 彩符「彩光乱舞」 & 彩符「極彩颱風」 (Extreme Color Typhoon)
        // =====================================================================
        _ => {
            // Sweeping agile martial-arts glide across the upper stage!
            state.boss_target = Vec2::new((tf * 0.022).sin() * 98.0, 148.0 + (tf * 0.044).cos() * 16.0);

            // Sweeping polychrome whip arcs (`彩光乱舞`) + swirling typhoon (`極彩颱風`)!
            let typh_period = match state.difficulty {
                Difficulty::Normal => 10,
                Difficulty::Hard => 7,
                Difficulty::Lunatic => 5,
            };
            if pf % typh_period == 0 {
                let arms = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let step_idx = (pf / typh_period) as usize;
                let rot: f32 = (pf as f32) * 0.075;
                for k in 0..arms {
                    let a = rot + (k as f32 / arms as f32) * TAU;
                    let spd = (128.0 + ((k + step_idx) % 2) as f32 * 24.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = rainbow_rice(step_idx + k);
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_COLOR_TYPHOON);
                }
            }

            // Aimed martial-arts rainbow chi fan every 52 frames
            if pf % 52 == 26 {
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                for j in -3..=3 {
                    let a = aim + (j as f32) * 0.14;
                    let vel = Vec2::new(a.cos(), a.sin()) * (152.0 * sp);
                    let kind = rainbow_rice((j + 3) as usize);
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                spawn_shockwave(commands, assets, boss_pos, 165.0, 18);
            }
        }
    }
}
