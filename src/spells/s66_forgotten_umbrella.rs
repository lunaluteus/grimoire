//! #66 (2026-12-28) —
//! 伞符「惊吓唐伞 · 阳伞星辰交响 · 雨夜怪谈 · 遗忘之伞的夜行列车 ~ Forgotten Umbrella」
//!
//! Original Reference:
//!   Touhou 12: Undefined Fantastic Object (东方星莲船) Stage 2 Boss
//!   Boss: Kogasa Tatara (多多良小伞) — The Cheerful Forgotten Umbrella (Karakasa)
//!   Theme: Beware the Umbrella Left There Forever (万年置き傘にご注意を)
//!   Large Ring "Hello, Forgotten World" (大輪「からかさ驚きフラッシュ」)
//!   Umbrella Sign "Parasol Star Symphony" (傘符「パラソルスターシンフォニー」)
//!   Rain Sign "A Rainy Night's Ghost Story" (雨符「雨夜の怪談」)
//!   Monster "A Forgotten Umbrella's Night Train" (化け傘「忘れ傘の夜行列車」)
//!
//! Faithful Visuals & Patterns:
//!   - Kogasa Tatara silhouette (`boss_kogasa`: giant arched violet-crimson karakasa umbrella
//!     canopy with glowing amber cyclops eye, turquoise wavy hair, ruby/sapphire heterochromia
//!     eyes, periwinkle-violet dress with crimson-white trim) + 4 orbiting Mini-Umbrella
//!     familiars (`kogasa_umbrella_orb`).
//!   - Phase 0 (HP 100% -> 75% — 大輪「からかさ驚きフラッシュ」, `Karakasa Surprising Flash`):
//!     * Expanding cyan-violet raindrop rings (`OrbCyan`, `OrbViolet`, `ScaleBlue`, tag 250)
//!       that pause mid-air in a sudden jump-scare flash before accelerating outward.
//!   - Phase 1 (HP 75% -> 50% — 傘符「パラソルスターシンフォニー」, `Parasol Star Symphony`):
//!     * Twirling multi-colored star cascades (`StarCyan`, `StarViolet`, `StarGold`, tag 251)
//!       spiraling gracefully from Kogasa and her 4 orbiting mini-umbrellas.
//!   - Phase 2 (HP 50% -> 25% — 雨符「雨夜の怪談」, `Rainy Night's Ghost Story`):
//!     * Slanted diagonal monsoon rain curtains (`RiceCyan`, `RiceBlue`, `PelletCyan`, tag 252)
//!       sweeping across the stage while eerie ghost orbs (`BigOrbViolet`, `OrbRed`) drift down.
//!   - Phase 3 (HP 25% -> 0% — 化け傘「忘れ傘の夜行列車」, `Forgotten Umbrella's Night Train`):
//!     * Counter-rotating indigo-violet & magenta-cyan phantom spirals (CW tag 253 & CCW tag 254)
//!       paired with 4-umbrella raindrop-and-star salvos (`CardWhite`, `OrbCyan`, `StarViolet`).

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_SURPRISE_FLASH: u8 = 250;
const TAG_STAR_SYMPHONY: u8 = 251;
const TAG_RAINY_GHOST: u8 = 252;
const TAG_NIGHT_TRAIN_CW: u8 = 253;
const TAG_NIGHT_TRAIN_CCW: u8 = 254;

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
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 156.0);
        for k in 0..4_usize {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 92.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 92.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.kogasa_umbrella_orb.clone()),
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

    if phase != state.cycle_idx {
        state.cycle_idx = phase;
        state.spell_phase_age = 0;
        state.screen_shake = state.screen_shake.max(4.8);
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 300.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 48, 240.0, 28);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    for (_, tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_SURPRISE_FLASH => {
                if eb.age >= 14 && eb.age < 28 {
                    eb.vel *= 0.87;
                } else if eb.age >= 30 && eb.age < 64 {
                    eb.vel *= 1.015;
                }
            }
            TAG_STAR_SYMPHONY => {
                if eb.age < 58 {
                    let sign: f32 = if ((tf.translation.x + tf.translation.y) as i32).abs() % 2 == 0 {
                        1.0
                    } else {
                        -1.0
                    };
                    let w = sign * 0.013;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.004;
                }
            }
            TAG_RAINY_GHOST => {
                if eb.age >= 8 && eb.age < 90 {
                    eb.vel.y = (eb.vel.y - 1.1 * sp).max(-210.0 * sp);
                }
            }
            TAG_NIGHT_TRAIN_CW => {
                if eb.age < 54 {
                    let w: f32 = -0.015;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.0055;
                }
            }
            TAG_NIGHT_TRAIN_CCW => {
                if eb.age < 54 {
                    let w: f32 = 0.015;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.0055;
                }
            }
            _ => {}
        }
    }

    match phase {
        // Phase 0: 大輪「からかさ驚きフラッシュ」
        0 => {
            let t = age as f32 * 0.024;
            state.boss_target = Vec2::new(t.sin() * 98.0, 158.0 + (t * 2.0).sin() * 14.0);

            let ring_period: u32 = match state.difficulty {
                Difficulty::Normal => 30,
                Difficulty::Hard => 22,
                Difficulty::Lunatic => 16,
            };
            if age % ring_period == 0 {
                let n: usize = match state.difficulty {
                    Difficulty::Normal => 18,
                    Difficulty::Hard => 24,
                    Difficulty::Lunatic => 30,
                };
                let rot = (age as f32) * 0.039;
                for k in 0..n {
                    let a = rot + (k as f32 / n as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (134.0 * sp);
                    let kind = match k % 3 {
                        0 => BulletKind::OrbCyan,
                        1 => BulletKind::OrbViolet,
                        _ => BulletKind::ScaleBlue,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_SURPRISE_FLASH);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 165.0, 12);
            }
        }

        // Phase 1: 傘符「パラソルスターシンフォニー」
        1 => {
            let t = age as f32 * 0.025;
            state.boss_target = Vec2::new(t.sin() * 102.0, 156.0 + (t * 2.0).cos() * 14.0);

            let star_period: u32 = match state.difficulty {
                Difficulty::Normal => 16,
                Difficulty::Hard => 12,
                Difficulty::Lunatic => 9,
            };
            if age % star_period == 0 {
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let spin = (age as f32) * 0.062;
                for k in 0..arms {
                    let a = spin + (k as f32 / arms as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (118.0 * sp);
                    let kind = match k % 3 {
                        0 => BulletKind::StarCyan,
                        1 => BulletKind::StarViolet,
                        _ => BulletKind::StarGold,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_STAR_SYMPHONY);
                }
            }

            let fam_period: u32 = match state.difficulty {
                Difficulty::Normal => 44,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 24,
            };
            if age % fam_period == 14 {
                let orbit = state.frame as f32 * 0.04;
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 92.0;
                    let aim = (player_pos - fp).normalize_or_zero();
                    spawn_enemy_bullet(commands, assets, BulletKind::StarCyan, fp, aim * (146.0 * sp), 0);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }

        // Phase 2: 雨符「雨夜の怪談」
        2 => {
            let t = age as f32 * 0.023;
            state.boss_target = Vec2::new(t.sin() * 108.0, 160.0 + (t * 2.0).sin() * 12.0);

            let rain_period: u32 = match state.difficulty {
                Difficulty::Normal => 18,
                Difficulty::Hard => 13,
                Difficulty::Lunatic => 10,
            };
            if age % rain_period == 0 {
                let drops: usize = match state.difficulty {
                    Difficulty::Normal => 10,
                    Difficulty::Hard => 14,
                    Difficulty::Lunatic => 18,
                };
                let slant = ((age as f32) * 0.035).sin() * 0.32;
                for k in 0..drops {
                    let frac = (k as f32 / (drops - 1) as f32) - 0.5;
                    let a = -FRAC_PI_2 + slant + frac * 1.85;
                    let vel = Vec2::new(a.cos(), a.sin()) * (104.0 * sp);
                    let kind = match k % 3 {
                        0 => BulletKind::RiceCyan,
                        1 => BulletKind::RiceBlue,
                        _ => BulletKind::PelletCyan,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_RAINY_GHOST);
                }
            }

            let ghost_period: u32 = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 36,
                Difficulty::Lunatic => 26,
            };
            if age % ghost_period == 18 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                spawn_enemy_bullet(commands, assets, BulletKind::BigOrbViolet, boss_pos, aim * (130.0 * sp), 0);
                for j in [-1_i32, 1] {
                    let a = base_a + (j as f32) * 0.18;
                    let vel = Vec2::new(a.cos(), a.sin()) * (142.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::OrbRed, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 160.0, 12);
            }
        }

        // Phase 3: 化け傘「忘れ傘の夜行列車」
        _ => {
            let t = age as f32 * 0.026;
            state.boss_target = Vec2::new(t.sin() * 94.0, 154.0 + (t * 2.0).cos() * 16.0);

            let spiral_period: u32 = match state.difficulty {
                Difficulty::Normal => 12,
                Difficulty::Hard => 9,
                Difficulty::Lunatic => 7,
            };
            if age % spiral_period == 0 {
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 8,
                };
                let cw = -(age as f32) * 0.052;
                let ccw = (age as f32) * 0.052 + 0.28;
                for k in 0..arms {
                    let a1 = cw + (k as f32 / arms as f32) * TAU;
                    let v1 = Vec2::new(a1.cos(), a1.sin()) * (120.0 * sp);
                    let k1 = if k % 2 == 0 { BulletKind::ScaleBlue } else { BulletKind::OrbViolet };
                    spawn_enemy_bullet(commands, assets, k1, boss_pos, v1, TAG_NIGHT_TRAIN_CW);

                    let a2 = ccw + (k as f32 / arms as f32) * TAU;
                    let v2 = Vec2::new(a2.cos(), a2.sin()) * (116.0 * sp);
                    let k2 = if k % 2 == 0 { BulletKind::ScaleMagenta } else { BulletKind::StarCyan };
                    spawn_enemy_bullet(commands, assets, k2, boss_pos, v2, TAG_NIGHT_TRAIN_CCW);
                }
            }

            let salvo_period: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 20,
            };
            if age % salvo_period == 12 {
                let orbit = state.frame as f32 * 0.042;
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 92.0;
                    let aim = (player_pos - fp).normalize_or_zero();
                    let base_a = aim.y.atan2(aim.x);
                    for j in -1..=1_i32 {
                        let a = base_a + (j as f32) * 0.14;
                        let vel = Vec2::new(a.cos(), a.sin()) * (148.0 * sp);
                        let kind = if j == 0 {
                            BulletKind::CardWhite
                        } else if k % 2 == 0 {
                            BulletKind::OrbCyan
                        } else {
                            BulletKind::StarViolet
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, 0);
                    }
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 170.0, 12);
            }
        }
    }
}
