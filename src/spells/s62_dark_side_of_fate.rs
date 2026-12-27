//! #62 (2026-12-28) —
//! 厄符「厄运降临 · 破损的护身符 · 厄运之轮 · 大钟婆之火 ~ Dark Side of Fate」
//!
//! Original Reference:
//!   Touhou 10: Mountain of Faith (东方风神录) Stage 2 Boss
//!   Boss: Hina Kagiyama (键山雏) — Goddess of Misfortune (Nagashi-bina)
//!   Theme: Dark Side of Fate (運命のダークサイド)
//!   Misfortune Sign "Bad Fortune" (厄符「バッドフォーチュン」)
//!   Wound Sign "Broken Amulet" (疵痕「壊されたお守り」)
//!   Evil Spirit "Misfortune's Wheel" (悪霊「ミスフォーチュンズホイール」)
//!   Sadness Sign "Oogane-baba's Fire" (悲運「大鐘婆の火」)
//!
//! Milestone Note:
//!   #62 truly completes 100% of Touhou 10: Mountain of Faith (Shizuha & Minoriko Aki,
//!   Hina Kagiyama, Nitori Kawashiro, Aya Shameimaru, Sanae Kochiya, Kanako Yasaka,
//!   and Suwako Moriya)!
//!
//! Faithful Visuals & Patterns:
//!   - Hina Kagiyama silhouette (`boss_hina`: crimson-violet misfortune halo, flowing emerald-jade
//!     wavy hair crowned with a wide scarlet ribbon bow, frilled teal-jade gothic dress with
//!     scarlet laced bodice & pleated crimson hem) + 4 orbiting Spinning Misfortune-Wheel
//!     familiars (`hina_misfortune_orb`).
//!   - Phase 0 (HP 100% -> 75% — 厄符「バッドフォーチュン」, `Bad Fortune`):
//!     * Spinning vortex of curving crimson-violet scales & orbs (`ScaleMagenta`, `OrbViolet`,
//!       `OrbRed`, tag 235) swirling outward as Hina twirls, interleaved with aimed crimson-jade
//!       rice bursts (`RiceRed`, `RiceGreen`).
//!   - Phase 1 (HP 75% -> 50% — 疵痕「壊されたお守り」, `Broken Amulet`):
//!     * Concentric crimson-white omamori charm rings (`CardRed`, `CardWhite`, `OrbBlue`, tag 236)
//!       that pause mid-flight and fracture into alternating CW/CCW paths, paired with violet star
//!       salvos from the 4 orbiting familiars (`StarViolet`, `OrbRed`).
//!   - Phase 2 (HP 50% -> 25% — 悪霊「ミスフォーチュンズホイール」, `Misfortune's Wheel`):
//!     * Iconic counter-rotating twin misfortune wheels (CW tag 237 & CCW tag 238) weaving
//!       crimson, jade, cyan, and violet diamond lattices, punctuated by emerald & violet big orbs
//!       (`BigOrbViolet`, `BigOrbEmerald`).
//!   - Phase 3 (HP 25% -> 0% — 悲運「大鐘婆の火」, `Oogane-baba's Fire`):
//!     * Ghostly crimson-and-jade will-o'-the-wisp fireballs (`FireballRed`, `OrbGreen`,
//!       `OrbViolet`, tag 239) spiraling from the 4 orbiting misfortune wheels alongside Hina's
//!       rapid crimson-jade amulet rings (`CardRed`, `ScaleGreen`, `StarViolet`).

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_BAD_FORTUNE: u8 = 235;
const TAG_BROKEN_AMULET: u8 = 236;
const TAG_WHEEL_CW: u8 = 237;
const TAG_WHEEL_CCW: u8 = 238;
const TAG_OOGANE_FIRE: u8 = 239;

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
    // Frame 1: deploy 4 orbiting Spinning Misfortune-Wheel familiars (`hina_misfortune_orb`)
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
                Mesh2d(assets.hina_misfortune_orb.clone()),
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
        spawn_shockwave(commands, assets, boss_pos, 302.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 48, 240.0, 28);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame bullet kinematics (tags 235..=239)
    for (_, tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_BAD_FORTUNE => {
                // Smooth clockwise spinning misfortune vortex
                if eb.age >= 6 && eb.age < 58 {
                    let w: f32 = -0.0155;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.004;
                }
            }
            TAG_BROKEN_AMULET => {
                // Brief omamori fracture lull, then crisp alternating CW/CCW deflection
                if eb.age >= 15 && eb.age < 30 {
                    eb.vel *= 0.89;
                } else if eb.age == 32 {
                    let dir = eb.vel.normalize_or_zero();
                    let d = if dir.length_squared() > 0.01 {
                        dir
                    } else {
                        Vec2::new(0.0, -1.0)
                    };
                    let parity = ((tf.translation.x - tf.translation.y) as i32).abs() % 2;
                    let turn: f32 = if parity == 0 { 0.44 } else { -0.44 };
                    let (s, c) = turn.sin_cos();
                    let nd = Vec2::new(d.x * c - d.y * s, d.x * s + d.y * c);
                    eb.vel = nd * (146.0 * sp);
                } else if eb.age > 32 && eb.age < 64 {
                    eb.vel *= 1.005;
                }
            }
            TAG_WHEEL_CW => {
                if eb.age < 56 {
                    let w: f32 = -0.0165;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.0045;
                }
            }
            TAG_WHEEL_CCW => {
                if eb.age < 56 {
                    let w: f32 = 0.0165;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.0045;
                }
            }
            TAG_OOGANE_FIRE => {
                // Will-o'-the-wisp fireballs weaving gently while accelerating outward
                if eb.age >= 10 && eb.age < 96 {
                    let w = ((eb.age as f32) * 0.14).sin() * 0.022;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.0045;
                }
            }
            _ => {}
        }
    }

    match phase {
        // =====================================================================
        // Phase 0: 厄符「バッドフォーチュン」 (Misfortune Sign "Bad Fortune")
        // =====================================================================
        0 => {
            let t = age as f32 * 0.024;
            state.boss_target = Vec2::new(t.sin() * 96.0, 158.0 + (t * 2.0).cos() * 14.0);

            // Twirling crimson-violet misfortune spirals
            let vortex_period: u32 = match state.difficulty {
                Difficulty::Normal => 12,
                Difficulty::Hard => 9,
                Difficulty::Lunatic => 7,
            };
            if age % vortex_period == 0 {
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let spin = (age as f32) * 0.068;
                for k in 0..arms {
                    let a = spin + (k as f32 / arms as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (120.0 * sp);
                    let kind = match k % 3 {
                        0 => BulletKind::ScaleMagenta,
                        1 => BulletKind::OrbViolet,
                        _ => BulletKind::OrbRed,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_BAD_FORTUNE);
                }
            }

            // Aimed crimson & jade rice needles cutting across the vortex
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
                    let vel = Vec2::new(a.cos(), a.sin()) * (150.0 * sp);
                    let kind = if j == 0 {
                        BulletKind::RiceRed
                    } else {
                        BulletKind::RiceGreen
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }

        // =====================================================================
        // Phase 1: 疵痕「壊されたお守り」 (Wound Sign "Broken Amulet")
        // =====================================================================
        1 => {
            let t = age as f32 * 0.022;
            state.boss_target = Vec2::new(t.sin() * 88.0, 156.0 + (t * 2.0).sin() * 14.0);

            // Fracturing crimson-white amulet rings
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
                let rot = (age as f32) * 0.041;
                for k in 0..n {
                    let a = rot + (k as f32 / n as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (136.0 * sp);
                    let kind = match k % 3 {
                        0 => BulletKind::CardRed,
                        1 => BulletKind::CardWhite,
                        _ => BulletKind::OrbBlue,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_BROKEN_AMULET);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 155.0, 12);
            }

            // Orbiting misfortune-wheel familiar star bursts
            let fam_period: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 32,
                Difficulty::Lunatic => 24,
            };
            if age % fam_period == 16 {
                let orbit = state.frame as f32 * 0.042;
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 92.0;
                    let aim = (player_pos - fp).normalize_or_zero();
                    let base_a = aim.y.atan2(aim.x);
                    for j in [-1_i32, 0, 1] {
                        let a = base_a + (j as f32) * 0.16;
                        let vel = Vec2::new(a.cos(), a.sin()) * (142.0 * sp);
                        let kind = if j == 0 {
                            BulletKind::OrbRed
                        } else {
                            BulletKind::StarViolet
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, 0);
                    }
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }

        // =====================================================================
        // Phase 2: 悪霊「ミスフォーチュンズホイール」 (Misfortune's Wheel)
        // =====================================================================
        2 => {
            let t = age as f32 * 0.028;
            state.boss_target = Vec2::new(t.sin() * 116.0, 154.0 + (t * 2.0).cos() * 16.0);

            // Counter-rotating twin misfortune wheels
            let wheel_period: u32 = match state.difficulty {
                Difficulty::Normal => 13,
                Difficulty::Hard => 10,
                Difficulty::Lunatic => 8,
            };
            if age % wheel_period == 0 {
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 7,
                    Difficulty::Lunatic => 9,
                };
                let cw = -(age as f32) * 0.056;
                let ccw = (age as f32) * 0.056 + 0.25;
                for k in 0..arms {
                    let a1 = cw + (k as f32 / arms as f32) * TAU;
                    let v1 = Vec2::new(a1.cos(), a1.sin()) * (122.0 * sp);
                    let k1 = if k % 2 == 0 {
                        BulletKind::OrbViolet
                    } else {
                        BulletKind::OrbCyan
                    };
                    spawn_enemy_bullet(commands, assets, k1, boss_pos, v1, TAG_WHEEL_CW);

                    let a2 = ccw + (k as f32 / arms as f32) * TAU;
                    let v2 = Vec2::new(a2.cos(), a2.sin()) * (118.0 * sp);
                    let k2 = if k % 2 == 0 {
                        BulletKind::ScaleRed
                    } else {
                        BulletKind::ScaleGreen
                    };
                    spawn_enemy_bullet(commands, assets, k2, boss_pos, v2, TAG_WHEEL_CCW);
                }
            }

            // Periodic misfortune core big orbs aimed down the wheel lanes
            let core_period: u32 = match state.difficulty {
                Difficulty::Normal => 48,
                Difficulty::Hard => 38,
                Difficulty::Lunatic => 28,
            };
            if age % core_period == 20 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                for j in [-1_i32, 0, 1] {
                    let a = base_a + (j as f32) * 0.24;
                    let vel = Vec2::new(a.cos(), a.sin()) * (132.0 * sp);
                    let kind = if j == 0 {
                        BulletKind::BigOrbViolet
                    } else {
                        BulletKind::BigOrbEmerald
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 165.0, 12);
            }
        }

        // =====================================================================
        // Phase 3: 悲運「大鐘婆の火」 (Sadness Sign "Oogane-baba's Fire")
        // =====================================================================
        _ => {
            let t = age as f32 * 0.026;
            state.boss_target = Vec2::new(t.sin() * 94.0, 154.0 + (t * 2.0).sin() * 16.0);

            // Four orbiting misfortune wheels shedding weaving crimson-jade ghostly fireballs
            let fire_period: u32 = match state.difficulty {
                Difficulty::Normal => 18,
                Difficulty::Hard => 14,
                Difficulty::Lunatic => 10,
            };
            if age % fire_period == 0 {
                let orbit = state.frame as f32 * 0.048;
                let per_fam: usize = match state.difficulty {
                    Difficulty::Normal => 3,
                    Difficulty::Hard => 4,
                    Difficulty::Lunatic => 5,
                };
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 92.0;
                    let spin = (age as f32) * 0.07 + (k as f32) * 0.78;
                    for m in 0..per_fam {
                        let a = spin + (m as f32 / per_fam as f32) * TAU;
                        let vel = Vec2::new(a.cos(), a.sin()) * (112.0 * sp);
                        let kind = match (k + m) % 3 {
                            0 => BulletKind::FireballRed,
                            1 => BulletKind::OrbGreen,
                            _ => BulletKind::OrbViolet,
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, TAG_OOGANE_FIRE);
                    }
                }
            }

            // Hina's rhythmic crimson-jade misfortune seal rings
            let seal_period: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 22,
            };
            if age % seal_period == 12 {
                let n: usize = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 24,
                };
                let rot = -(age as f32) * 0.045;
                for k in 0..n {
                    let a = rot + (k as f32 / n as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (134.0 * sp);
                    let kind = match k % 3 {
                        0 => BulletKind::CardRed,
                        1 => BulletKind::ScaleGreen,
                        _ => BulletKind::StarViolet,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 172.0, 12);
            }
        }
    }
}
