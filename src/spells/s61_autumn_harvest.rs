//! #61 (2026-12-28) —
//! 秋符「狂舞落叶 · 秋空人心 · 大年收获者 · 谷物神的约定 ~ Autumn Harvest」
//!
//! Original Reference:
//!   Touhou 10: Mountain of Faith (东方风神录) Stage 1 Midboss & Boss
//!   Boss: Minoriko Aki & Shizuha Aki (秋穣子 & 秋静叶) — Goddesses of Harvest and Falling Leaves
//!   Theme: Because Princess Inada Is Scolding Me (稲田姫様に叱られるから)
//!   Leaf Sign "Falling Leaves of Madness" (葉符「狂いの落葉」 — Shizuha Aki)
//!   Autumn Sign "The Autumn Sky and a Maiden's Heart" (秋符「秋の空と乙女の心」 — Minoriko Aki)
//!   Plenty Sign "Owotoshi Harvester" (豊符「オヲトシハーベスター」 — Minoriko Aki)
//!   Bumper Crop "Promise of the Wheat God" (豊年「穀物神の約束」 — Minoriko Aki)
//!
//! Milestone Note:
//!   #61 completes 100% of Touhou 10: Mountain of Faith (Shizuha & Minoriko, Hina, Nitori, Aya,
//!   Sanae, Kanako, Suwako)!
//!
//! Faithful Visuals & Patterns:
//!   - Minoriko Aki silhouette (`boss_aki`: warm autumn-gold halo, crimson-amber mobcap adorned
//!     with ruby grapes and maple leaves, golden-blonde bob hair, burgundy-crimson harvest dress
//!     with cream pleated apron) + 4 orbiting Crimson Maple-Leaf familiars (`aki_maple_orb`,
//!     invoking elder sister Shizuha Aki).
//!   - Phase 0 (HP 100% -> 75% — 葉符「狂いの落葉」, `Falling Leaves of Madness`):
//!     * Sweeping crimson & amber maple-leaf curtains (`ScaleRed`, `ScaleOrange`, `ScaleGold`,
//!       tag 230) drifting downward with sinusoidal autumn-wind sway, paired with aimed scarlet
//!       rice needles (`RiceRed`, `RiceGold`).
//!   - Phase 1 (HP 75% -> 50% — 秋符「秋の空と乙女の心」, `Autumn Sky and a Maiden's Heart`):
//!     * Concentric dusk-amber and scarlet orb rings (`OrbOrange`, `OrbYellow`, `OrbRed`, tag 231)
//!       that pause briefly at twilight and curve CW/CCW in alternating autumn gusts, interleaved
//!       with aimed sky-cyan & gold stars (`StarGold`, `StarCyan`).
//!   - Phase 2 (HP 50% -> 25% — 豊符「オヲトシハーベスター」, `Owotoshi Harvester`):
//!     * Crossing diagonal wheat-harvest sheaves (`RiceGold`, `RiceWhite`, `ScaleGold`, tag 232)
//!       sweeping alternately from left and right out of Minoriko and her 4 orbiting maple orbs,
//!       accompanied by harvest-emerald & amber orbs (`OrbGreen`, `OrbOrange`).
//!   - Phase 3 (HP 25% -> 0% — 豊年「穀物神の約束」, `Promise of the Wheat God`):
//!     * Autumn harvest finale: counter-rotating crimson-maple and golden-wheat spirals (CW
//!       tag 233 & CCW tag 234) paired with 4-familiar maple-talisman salvos (`CardRed`,
//!       `CardGold`, `OrbOrange`).

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_FALLING_LEAF: u8 = 230;
const TAG_AUTUMN_SKY: u8 = 231;
const TAG_HARVESTER: u8 = 232;
const TAG_PROMISE_CW: u8 = 233;
const TAG_PROMISE_CCW: u8 = 234;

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
    // Frame 1: deploy 4 orbiting Crimson Maple-Leaf familiars (`aki_maple_orb`)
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
                Mesh2d(assets.aki_maple_orb.clone()),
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
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 46, 235.0, 28);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame bullet kinematics (tags 230..=234)
    for (_, tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_FALLING_LEAF => {
                // Autumn maple leaves fluttering in a sinusoidal breeze with soft gravity
                if eb.age >= 8 && eb.age < 150 {
                    let sway = ((eb.age as f32) * 0.11 + tf.translation.y * 0.025).cos() * 2.1 * sp;
                    eb.vel.x += sway;
                    eb.vel.y = (eb.vel.y - 0.85 * sp).max(-185.0 * sp);
                }
            }
            TAG_AUTUMN_SKY => {
                // Brief twilight lull followed by alternating CW/CCW curving autumn gusts
                if eb.age >= 14 && eb.age < 28 {
                    eb.vel *= 0.91;
                } else if eb.age >= 30 && eb.age < 78 {
                    let sign: f32 = if ((tf.translation.x + tf.translation.y) as i32).abs() % 2 == 0 {
                        1.0
                    } else {
                        -1.0
                    };
                    let w = sign * 0.014;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.008;
                }
            }
            TAG_HARVESTER => {
                // Crossing wheat-harvest sheaves accelerating gracefully along gentle arcs
                if eb.age >= 10 && eb.age < 52 {
                    let sign: f32 = if eb.vel.x >= 0.0 { -1.0 } else { 1.0 };
                    let w = sign * 0.0075;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.006;
                }
            }
            TAG_PROMISE_CW => {
                if eb.age < 54 {
                    let w: f32 = -0.014;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.0055;
                }
            }
            TAG_PROMISE_CCW => {
                if eb.age < 54 {
                    let w: f32 = 0.014;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.0055;
                }
            }
            _ => {}
        }
    }

    match phase {
        // =====================================================================
        // Phase 0: 葉符「狂いの落葉」 (Leaf Sign "Falling Leaves of Madness")
        // =====================================================================
        0 => {
            let t = age as f32 * 0.024;
            state.boss_target = Vec2::new(t.sin() * 108.0, 158.0 + (t * 2.0).cos() * 14.0);

            // Sweeping crimson & amber maple-leaf fans drifting down in the autumn wind
            let leaf_period: u32 = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 16,
                Difficulty::Lunatic => 12,
            };
            if age % leaf_period == 0 {
                let count: usize = match state.difficulty {
                    Difficulty::Normal => 11,
                    Difficulty::Hard => 15,
                    Difficulty::Lunatic => 19,
                };
                let sweep = (age as f32 * 0.06).sin() * 0.35;
                for k in 0..count {
                    let frac = (k as f32 / (count - 1) as f32) - 0.5;
                    let a = -FRAC_PI_2 + sweep + frac * 2.15;
                    let spd = (98.0 + (k % 3) as f32 * 14.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = match k % 3 {
                        0 => BulletKind::ScaleRed,
                        1 => BulletKind::ScaleOrange,
                        _ => BulletKind::ScaleGold,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_FALLING_LEAF);
                }
                state.sfx_mask |= SFX_TIME_STOP;
            }

            // Aimed scarlet & golden rice-needle bursts
            let aim_period: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 32,
                Difficulty::Lunatic => 24,
            };
            if age % aim_period == 14 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                let half: i32 = match state.difficulty {
                    Difficulty::Normal => 1,
                    Difficulty::Hard => 2,
                    Difficulty::Lunatic => 2,
                };
                for j in -half..=half {
                    let a = base_a + (j as f32) * 0.13;
                    let vel = Vec2::new(a.cos(), a.sin()) * (152.0 * sp);
                    let kind = if j == 0 {
                        BulletKind::RiceRed
                    } else {
                        BulletKind::RiceGold
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }

        // =====================================================================
        // Phase 1: 秋符「秋の空と乙女の心」 (Autumn Sky and a Maiden's Heart)
        // =====================================================================
        1 => {
            let t = age as f32 * 0.021;
            state.boss_target = Vec2::new(t.sin() * 88.0, 156.0 + (t * 2.0).sin() * 14.0);

            // Alternating sunset-amber & crimson orb rings that pause at twilight and curve
            let ring_period: u32 = match state.difficulty {
                Difficulty::Normal => 34,
                Difficulty::Hard => 26,
                Difficulty::Lunatic => 20,
            };
            if age % ring_period == 0 {
                let n: usize = match state.difficulty {
                    Difficulty::Normal => 16,
                    Difficulty::Hard => 22,
                    Difficulty::Lunatic => 28,
                };
                let rot = (age as f32) * 0.037;
                for k in 0..n {
                    let a = rot + (k as f32 / n as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (134.0 * sp);
                    let kind = match k % 3 {
                        0 => BulletKind::OrbOrange,
                        1 => BulletKind::OrbYellow,
                        _ => BulletKind::OrbRed,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_AUTUMN_SKY);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 155.0, 12);
            }

            // Crisp aimed autumn-sky cyan & gold star sprays from orbiting familiars
            let star_period: u32 = match state.difficulty {
                Difficulty::Normal => 44,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 26,
            };
            if age % star_period == 16 {
                let orbit = state.frame as f32 * 0.036;
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 90.0;
                    let aim = (player_pos - fp).normalize_or_zero();
                    let base_a = aim.y.atan2(aim.x);
                    for j in [-1_i32, 0, 1] {
                        let a = base_a + (j as f32) * 0.16;
                        let vel = Vec2::new(a.cos(), a.sin()) * (138.0 * sp);
                        let kind = if (k + (j.unsigned_abs() as usize)) % 2 == 0 {
                            BulletKind::StarCyan
                        } else {
                            BulletKind::StarGold
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, 0);
                    }
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }

        // =====================================================================
        // Phase 2: 豊符「オヲトシハーベスター」 (Plenty Sign "Owotoshi Harvester")
        // =====================================================================
        2 => {
            let t = age as f32 * 0.025;
            state.boss_target = Vec2::new(t.sin() * 112.0, 160.0 + (t * 2.0).cos() * 12.0);

            // Crossing diagonal wheat-harvest sheaves sweeping left and right
            let wave_period: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 8,
            };
            if age % wave_period == 0 {
                let strands: usize = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let parity = (age / wave_period) % 2;
                let base_ang = if parity == 0 { -FRAC_PI_2 - 0.55 } else { -FRAC_PI_2 + 0.55 };
                let fan_dir = if parity == 0 { 1.0_f32 } else { -1.0_f32 };
                for k in 0..strands {
                    let a = base_ang + fan_dir * (k as f32) * 0.155;
                    let spd = (116.0 + (k as f32) * 7.5) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = match k % 3 {
                        0 => BulletKind::RiceGold,
                        1 => BulletKind::ScaleGold,
                        _ => BulletKind::RiceWhite,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_HARVESTER);
                }
            }

            // Harvest emerald & amber bounty orbs from Minoriko + 4 maple familiars
            let bounty_period: u32 = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 36,
                Difficulty::Lunatic => 28,
            };
            if age % bounty_period == 18 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::BigOrbRed,
                    boss_pos,
                    aim * (128.0 * sp),
                    0,
                );
                for j in [-2_i32, -1, 1, 2] {
                    let a = base_a + (j as f32) * 0.17;
                    let vel = Vec2::new(a.cos(), a.sin()) * (142.0 * sp);
                    let kind = if j.abs() == 1 {
                        BulletKind::OrbOrange
                    } else {
                        BulletKind::OrbGreen
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 160.0, 12);
            }
        }

        // =====================================================================
        // Phase 3: 豊年「穀物神の約束」 (Bumper Crop "Promise of the Wheat God")
        // =====================================================================
        _ => {
            let t = age as f32 * 0.026;
            state.boss_target = Vec2::new(t.sin() * 92.0, 154.0 + (t * 2.0).cos() * 16.0);

            // Counter-rotating crimson-maple (Shizuha) & golden-wheat (Minoriko) harvest spirals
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
                let spin_cw = -(age as f32) * 0.048;
                let spin_ccw = (age as f32) * 0.048 + 0.30;
                for k in 0..arms {
                    let a1 = spin_cw + (k as f32 / arms as f32) * TAU;
                    let v1 = Vec2::new(a1.cos(), a1.sin()) * (118.0 * sp);
                    let k1 = if k % 2 == 0 {
                        BulletKind::ScaleRed
                    } else {
                        BulletKind::ScaleOrange
                    };
                    spawn_enemy_bullet(commands, assets, k1, boss_pos, v1, TAG_PROMISE_CW);

                    let a2 = spin_ccw + (k as f32 / arms as f32) * TAU;
                    let v2 = Vec2::new(a2.cos(), a2.sin()) * (116.0 * sp);
                    let k2 = if k % 2 == 0 {
                        BulletKind::RiceGold
                    } else {
                        BulletKind::StarGold
                    };
                    spawn_enemy_bullet(commands, assets, k2, boss_pos, v2, TAG_PROMISE_CCW);
                }
            }

            // Four orbiting Crimson Maple familiars firing autumn talisman-and-orb salvos
            let maple_salvo: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 20,
            };
            if age % maple_salvo == 12 {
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
                            BulletKind::OrbOrange
                        } else if k % 2 == 0 {
                            BulletKind::CardRed
                        } else {
                            BulletKind::CardGold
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
