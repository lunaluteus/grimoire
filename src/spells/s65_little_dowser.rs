//! #65 (2026-12-28) —
//! 棒符「忙碌之杖 · 稀有金属探测 · 娜兹玲灵摆 · 淘金热 ~ Little Dowser」
//!
//! Original Reference:
//!   Touhou 12: Undefined Fantastic Object (东方星莲船) Stage 1 Boss
//!   Boss: Nazrin (娜兹玲) — The Little Dowser General
//!   Theme: A Tiny, Tiny, Clever Commander (小さな小さな賢将)
//!   Rod Sign "Busy Rod" (棒符「ビジーロッド」)
//!   Search Sign "Rare Metal Detector" (捜符「レアメタルディテクター」)
//!   Vision Sign "Nazrin Pendulum" (視符「ナズーリンペンデュラム」)
//!   Treasure Sign "Gold Rush" (宝符「ゴールドラッシュ」)
//!
//! Faithful Visuals & Patterns:
//!   - Nazrin silhouette (`boss_nazrin`: warm treasure-gold halo, silver-grey mouse ears & bob
//!     hair, twin golden dowsing rods held at her sides, charcoal-slate vest over white blouse
//!     and navy pleated skirt) + 4 orbiting Golden Pendulum familiars (`nazrin_pendulum_orb`).
//!   - Phase 0 (HP 100% -> 75% — 棒符「ビジーロッド」, `Busy Rod`):
//!     * Crossing dowsing-rod beams of golden & cyan rice needles (`RiceGold`, `RiceCyan`,
//!       `OrbYellow`, tag 250) sweeping symmetrically like scanning metal detectors.
//!   - Phase 1 (HP 75% -> 50% — 捜符「レアメタルディテクター」, `Rare Metal Detector`):
//!     * Expanding cyan-gold sonar rings (`OrbCyan`, `OrbBlue`, `StarGold`, tag 251) that pause
//!       briefly on lock-on and curve gently toward treasure vectors, paired with 4-pendulum
//!       aimed golden spreads.
//!   - Phase 2 (HP 50% -> 25% — 視符「ナズーリンペンデュラム」, `Nazrin Pendulum`):
//!     * Swinging sinusoidal pendulum curtains (`ScaleGold`, `OrbYellow`, `RiceWhite`, tag 252)
//!       arcing smoothly across the screen alongside emerald-amber jewel orbs (`BigOrbEmerald`,
//!       `OrbOrange`).
//!   - Phase 3 (HP 25% -> 0% — 宝符「ゴールドラッシュ」, `Gold Rush`):
//!     * Treasure finale: counter-rotating gold-and-sapphire spirals (CW tag 253 & CCW tag 254)
//!       backed by 4-pendulum diamond bursts (`StarCyan`, `CardGold`, `OrbYellow`).

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_BUSY_ROD: u8 = 250;
const TAG_DETECTOR: u8 = 251;
const TAG_PENDULUM: u8 = 252;
const TAG_GOLD_CW: u8 = 253;
const TAG_GOLD_CCW: u8 = 254;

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
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 90.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 90.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.nazrin_pendulum_orb.clone()),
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
        state.screen_shake = state.screen_shake.max(4.6);
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 298.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 46, 235.0, 28);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    for (_, tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_BUSY_ROD => {
                if eb.age >= 8 && eb.age < 44 {
                    eb.vel *= 1.007;
                }
            }
            TAG_DETECTOR => {
                if eb.age >= 14 && eb.age < 28 {
                    eb.vel *= 0.89;
                } else if eb.age >= 30 && eb.age < 70 {
                    let sign: f32 = if ((tf.translation.x + tf.translation.y) as i32).abs() % 2 == 0 {
                        1.0
                    } else {
                        -1.0
                    };
                    let w = sign * 0.013;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.008;
                }
            }
            TAG_PENDULUM => {
                if eb.age >= 8 && eb.age < 120 {
                    let sway = ((eb.age as f32) * 0.12).cos() * 2.4 * sp;
                    eb.vel.x += sway;
                }
            }
            TAG_GOLD_CW => {
                if eb.age < 54 {
                    let w: f32 = -0.0145;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.0055;
                }
            }
            TAG_GOLD_CCW => {
                if eb.age < 54 {
                    let w: f32 = 0.0145;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.0055;
                }
            }
            _ => {}
        }
    }

    match phase {
        // Phase 0: 棒符「ビジーロッド」
        0 => {
            let t = age as f32 * 0.024;
            state.boss_target = Vec2::new(t.sin() * 102.0, 158.0 + (t * 2.0).cos() * 14.0);

            let rod_period: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 8,
            };
            if age % rod_period == 0 {
                let rays: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 7,
                    Difficulty::Lunatic => 9,
                };
                let sweep = (age as f32 * 0.065).sin() * 0.65;
                for &side in &[-1.0_f32, 1.0_f32] {
                    let origin = boss_pos + Vec2::new(side * 46.0, 0.0);
                    let base = -FRAC_PI_2 + side * (0.35 + sweep * 0.55);
                    for k in 0..rays {
                        let frac = (k as f32 / (rays - 1) as f32) - 0.5;
                        let a = base + frac * 1.1;
                        let vel = Vec2::new(a.cos(), a.sin()) * (126.0 * sp);
                        let kind = if side < 0.0 {
                            if k % 2 == 0 { BulletKind::RiceGold } else { BulletKind::OrbYellow }
                        } else if k % 2 == 0 {
                            BulletKind::RiceCyan
                        } else {
                            BulletKind::OrbYellow
                        };
                        spawn_enemy_bullet(commands, assets, kind, origin, vel, TAG_BUSY_ROD);
                    }
                }
            }
        }

        // Phase 1: 捜符「レアメタルディテクター」
        1 => {
            let t = age as f32 * 0.022;
            state.boss_target = Vec2::new(t.sin() * 88.0, 156.0 + (t * 2.0).sin() * 14.0);

            let ping_period: u32 = match state.difficulty {
                Difficulty::Normal => 32,
                Difficulty::Hard => 24,
                Difficulty::Lunatic => 18,
            };
            if age % ping_period == 0 {
                let n: usize = match state.difficulty {
                    Difficulty::Normal => 16,
                    Difficulty::Hard => 22,
                    Difficulty::Lunatic => 28,
                };
                let rot = (age as f32) * 0.038;
                for k in 0..n {
                    let a = rot + (k as f32 / n as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (134.0 * sp);
                    let kind = match k % 3 {
                        0 => BulletKind::OrbCyan,
                        1 => BulletKind::OrbBlue,
                        _ => BulletKind::StarGold,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_DETECTOR);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 156.0, 12);
            }

            let fam_period: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 32,
                Difficulty::Lunatic => 24,
            };
            if age % fam_period == 16 {
                let orbit = state.frame as f32 * 0.038;
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 90.0;
                    let aim = (player_pos - fp).normalize_or_zero();
                    let base_a = aim.y.atan2(aim.x);
                    for j in [-1_i32, 0, 1] {
                        let a = base_a + (j as f32) * 0.15;
                        let vel = Vec2::new(a.cos(), a.sin()) * (142.0 * sp);
                        let kind = if j == 0 { BulletKind::StarGold } else { BulletKind::RiceGold };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, 0);
                    }
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }

        // Phase 2: 視符「ナズーリンペンデュラム」
        2 => {
            let t = age as f32 * 0.025;
            state.boss_target = Vec2::new(t.sin() * 114.0, 160.0 + (t * 2.0).cos() * 12.0);

            let swing_period: u32 = match state.difficulty {
                Difficulty::Normal => 20,
                Difficulty::Hard => 15,
                Difficulty::Lunatic => 11,
            };
            if age % swing_period == 0 {
                let count: usize = match state.difficulty {
                    Difficulty::Normal => 10,
                    Difficulty::Hard => 14,
                    Difficulty::Lunatic => 18,
                };
                let sway = (age as f32 * 0.07).sin() * 0.42;
                for k in 0..count {
                    let frac = (k as f32 / (count - 1) as f32) - 0.5;
                    let a = -FRAC_PI_2 + sway + frac * 1.95;
                    let spd = (112.0 + (k % 3) as f32 * 12.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = match k % 3 {
                        0 => BulletKind::ScaleGold,
                        1 => BulletKind::OrbYellow,
                        _ => BulletKind::RiceWhite,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_PENDULUM);
                }
            }

            let gem_period: u32 = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 36,
                Difficulty::Lunatic => 26,
            };
            if age % gem_period == 18 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                spawn_enemy_bullet(commands, assets, BulletKind::BigOrbEmerald, boss_pos, aim * (132.0 * sp), 0);
                for j in [-1_i32, 1] {
                    let a = base_a + (j as f32) * 0.18;
                    let vel = Vec2::new(a.cos(), a.sin()) * (146.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::OrbOrange, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 160.0, 12);
            }
        }

        // Phase 3: 宝符「ゴールドラッシュ」
        _ => {
            let t = age as f32 * 0.026;
            state.boss_target = Vec2::new(t.sin() * 92.0, 154.0 + (t * 2.0).cos() * 16.0);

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
                let cw = -(age as f32) * 0.050;
                let ccw = (age as f32) * 0.050 + 0.30;
                for k in 0..arms {
                    let a1 = cw + (k as f32 / arms as f32) * TAU;
                    let v1 = Vec2::new(a1.cos(), a1.sin()) * (120.0 * sp);
                    let k1 = if k % 2 == 0 { BulletKind::StarGold } else { BulletKind::ScaleGold };
                    spawn_enemy_bullet(commands, assets, k1, boss_pos, v1, TAG_GOLD_CW);

                    let a2 = ccw + (k as f32 / arms as f32) * TAU;
                    let v2 = Vec2::new(a2.cos(), a2.sin()) * (116.0 * sp);
                    let k2 = if k % 2 == 0 { BulletKind::OrbCyan } else { BulletKind::CardGold };
                    spawn_enemy_bullet(commands, assets, k2, boss_pos, v2, TAG_GOLD_CCW);
                }
            }

            let salvo_period: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 20,
            };
            if age % salvo_period == 12 {
                let orbit = state.frame as f32 * 0.04;
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 90.0;
                    let aim = (player_pos - fp).normalize_or_zero();
                    let base_a = aim.y.atan2(aim.x);
                    for j in -1..=1_i32 {
                        let a = base_a + (j as f32) * 0.14;
                        let vel = Vec2::new(a.cos(), a.sin()) * (148.0 * sp);
                        let kind = if j == 0 {
                            BulletKind::CardGold
                        } else if k % 2 == 0 {
                            BulletKind::StarCyan
                        } else {
                            BulletKind::OrbYellow
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, 0);
                    }
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 168.0, 12);
            }
        }
    }
}
