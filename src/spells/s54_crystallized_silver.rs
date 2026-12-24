//! #54 (2026-12-25) —
//! 寒符「残冬之寒 · 凋零冬花 · 波动白光 · 乾坤逆转 ~ Crystallized Silver」
//!
//! Original Reference:
//!   Touhou 7: Perfect Cherry Blossom (东方妖妖梦) Stage 1 Boss
//!   Boss: Letty Whiterock (蕾蒂·霍瓦特洛克) — What Winter Left Behind
//!   Theme: Crystallized Silver (クリスタライズシルバー)
//!   Cold Sign "Lingering Cold" (寒符「リンガリングコールド」)
//!   Winter Sign "Flower Wither Away" (冬符「フラワーウィザラウェイ」)
//!   White Sign "Undulation Ray" (白符「アンデュレイションレイ」)
//!   Mystic Sign "Table-Turning" (怪符「テーブルターニング」)
//!
//! Faithful Visuals & Patterns:
//!   - Letty Whiterock sprite (`boss_letty`: short wavy lavender hair & lavender eyes, crisp white
//!     mob-cap with icy sky-blue ribbon, translucent frost-white cape, white puffy sleeves, deep
//!     winter-cobalt dress with white front tabard/apron & golden alchemical silver crescent brooch)
//!     + 4 orbiting six-pointed silver-cyan crystal snowflake familiars (`letty_crystal_orb`).
//!   - Phase 0 (HP 100% -> 75% — 寒符「リンガリングコールド」, `Lingering Cold`):
//!     * Slow drifting snow-curtains (`RiceWhite`, `OrbFrost`, `RiceCyan`, tag 196) blowing gently
//!       across the winter sky with subtle lateral wind sway, paired with crisp aimed blue-white
//!       icicle spreads (`KnifeBlue`, `OrbBlue`) from Letty.
//!   - Phase 1 (HP 75% -> 50% — 冬符「フラワーウィザラウェイ」, `Flower Wither Away`):
//!     * Six-petaled frost-flower blossoms (`OrbFrost`, `OrbCyan`, `OrbBlue`, `StarCyan`, tag 197)
//!       bloom from Letty and her orbiting silver-crystal familiars, decelerating into gently
//!       curving withering snow-spirals.
//!   - Phase 2 (HP 50% -> 25% — 白符「アンデュレイションレイ」, `Undulation Ray`):
//!     * Shimmering sinusoidal snow-aurora beams (`RiceWhite`, `OrbFrost`, `PelletCyan`, tag 198)
//!       undulating cleanly down the arena, interwoven with crisp cyan-blue frost-star fans.
//!   - Phase 3 (HP 25% -> 0% — 怪符「テーブルターニング」, `Table-Turning`):
//!     * Letty's signature Lunatic finale: sweeping blizzard spiral arms (`OrbFrost`, `OrbBlue`,
//!       `OrbViolet`, `KnifeBlue`, tag 199) that spiral outward, pause briefly at the crystal chime,
//!       and invert their swirl direction ("table-turning" polarity reversal!) alongside shimmering
//!       alchemical silver-gold star rings (`StarGold`, `RiceWhite`).

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_LINGERING_SNOW: u8 = 196;
const TAG_WITHER_PETAL: u8 = 197;
const TAG_UNDULATION_RAY: u8 = 198;
const TAG_TABLE_TURN: u8 = 199;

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
    // Frame 1: deploy 4 orbiting silver-crystal snowflake familiars (`letty_crystal_orb`)
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 158.0);
        for k in 0..4_usize {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 92.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 92.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.letty_crystal_orb.clone()),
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
        spawn_shockwave(commands, assets, boss_pos, 290.0, 24);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 42, 230.0, 28);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame bullet kinematics (tags 196..=199)
    for (_, mut tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_LINGERING_SNOW => {
                // Soft winter breeze swaying snow crystals gently as they settle downward
                let sway: f32 = ((eb.age as f32) * 0.055 + tf.translation.y * 0.015).sin();
                eb.vel.x += sway * 0.65 * sp;
                eb.vel.x = eb.vel.x.clamp(-62.0 * sp, 62.0 * sp);
                if eb.age >= 18 && eb.vel.y > -128.0 * sp {
                    eb.vel.y -= 0.55 * sp;
                }
            }
            TAG_WITHER_PETAL => {
                // Six-petaled frost flowers bloom briskly, slow down, then curl outward as they wither
                if eb.age >= 8 && eb.age < 34 {
                    eb.vel *= 0.968;
                } else if eb.age >= 34 && eb.age < 104 {
                    let sign: f32 = if tf.translation.x >= boss_pos.x { 1.0 } else { -1.0 };
                    let w: f32 = 0.0115 * sign;
                    let c = w.cos();
                    let s = w.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.007;
                }
            }
            TAG_UNDULATION_RAY => {
                // Smooth undulating white aurora wave beams sweeping cleanly down the screen
                let wave_t: f32 = (eb.age as f32) * 0.105;
                eb.vel.x += wave_t.cos() * 3.8 * sp;
                eb.vel.x = eb.vel.x.clamp(-132.0 * sp, 132.0 * sp);
            }
            TAG_TABLE_TURN => {
                // Signature "Table-Turning" blizzard reversal: curve CW -> brief crystal hover -> reverse CCW!
                if eb.age < 30 {
                    let w: f32 = 0.016;
                    let c = w.cos();
                    let s = w.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 0.986;
                } else if eb.age == 30 {
                    // Polarity flip: invert lateral twist and kick softly outward
                    eb.vel = Vec2::new(-eb.vel.x * 1.12, eb.vel.y * 0.94 - 18.0 * sp);
                } else if eb.age < 96 {
                    let w: f32 = -0.0135;
                    let c = w.cos();
                    let s = w.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.009;
                }
                if eb.age >= 28 && eb.age <= 36 {
                    let pulse = 1.0 + ((eb.age as f32 - 32.0).abs() * -0.06 + 0.24).max(0.0);
                    tf.scale = Vec3::new(pulse, pulse, 1.0);
                }
            }
            _ => {}
        }
    }

    match phase {
        // =====================================================================
        // Phase 0: 寒符「リンガリングコールド」 (Cold Sign "Lingering Cold")
        // =====================================================================
        0 => {
            let t = age as f32 * 0.018;
            state.boss_target = Vec2::new(t.sin() * 88.0, 158.0 + (t * 1.5).cos() * 14.0);

            // Drifting frost-white & pale-cyan snow curtains settling from the winter sky
            let snow_period: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 10,
                Difficulty::Lunatic => 8,
            };
            if age % snow_period == 0 {
                let n_flakes: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 7,
                    Difficulty::Lunatic => 9,
                };
                let shift = (age as f32 * 0.031).sin() * 24.0;
                for k in 0..n_flakes {
                    let frac = (k as f32 + 0.5) / n_flakes as f32;
                    let sx = (-215.0 + frac * 430.0 + shift + state.rng.range(-12.0, 12.0))
                        .clamp(-224.0, 224.0);
                    let sy = 278.0 + state.rng.range(-10.0, 18.0);
                    let kind = match (k + (age / snow_period) as usize) % 3 {
                        0 => BulletKind::OrbFrost,
                        1 => BulletKind::RiceWhite,
                        _ => BulletKind::RiceCyan,
                    };
                    let vx = state.rng.range(-26.0, 26.0) * sp;
                    let vy = -(78.0 + state.rng.range(0.0, 42.0)) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        Vec2::new(sx, sy),
                        Vec2::new(vx, vy),
                        TAG_LINGERING_SNOW,
                    );
                }
            }

            // Aimed winter icicle fan from Letty (`KnifeBlue` + `OrbBlue`)
            let fan_period: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 32,
                Difficulty::Lunatic => 24,
            };
            if age % fan_period == 0 {
                let aim = (player_pos - boss_pos).to_angle();
                let half: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                for j in -half..=half {
                    let a = aim + (j as f32) * 0.14;
                    let spd = (146.0 - (j.abs() as f32) * 7.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        if j % 2 == 0 {
                            BulletKind::KnifeBlue
                        } else {
                            BulletKind::OrbBlue
                        },
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        0,
                    );
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }

        // =====================================================================
        // Phase 1: 冬符「フラワーウィザラウェイ」 (Winter Sign "Flower Wither Away")
        // =====================================================================
        1 => {
            let t = age as f32 * 0.020;
            state.boss_target = Vec2::new(t.sin() * 76.0, 148.0 + (t * 2.0).cos() * 16.0);

            // Six-petaled frost-flower blossoms from Letty and alternating crystal-orb anchors
            let bloom_period: u32 = match state.difficulty {
                Difficulty::Normal => 28,
                Difficulty::Hard => 21,
                Difficulty::Lunatic => 16,
            };
            if age % bloom_period == 0 {
                let wave = age / bloom_period;
                let petals: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 24,
                };
                let rot = (wave as f32) * 0.27;
                // Center 6-lobed frost blossom from Letty
                for k in 0..petals {
                    let theta = rot + (k as f32 / petals as f32) * TAU;
                    let lobe = 1.0 + 0.32 * (6.0 * (theta - rot)).cos();
                    let spd = (118.0 * lobe) * sp;
                    let kind = match k % 3 {
                        0 => BulletKind::OrbFrost,
                        1 => BulletKind::OrbCyan,
                        _ => BulletKind::StarCyan,
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos,
                        Vec2::new(theta.cos(), theta.sin()) * spd,
                        TAG_WITHER_PETAL,
                    );
                }

                // Flanking silver-crystal familiar blossoms
                let side_ang = rot * 1.4;
                let side_n: usize = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                for s_idx in 0..2_usize {
                    let sign = if s_idx == 0 { -1.0 } else { 1.0 };
                    let origin = boss_pos + Vec2::new(sign * 94.0, (side_ang + s_idx as f32).sin() * 28.0);
                    for k in 0..side_n {
                        let a = side_ang + (k as f32 / side_n as f32) * TAU;
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            if (k + s_idx) % 2 == 0 {
                                BulletKind::RiceWhite
                            } else {
                                BulletKind::OrbBlue
                            },
                            origin,
                            Vec2::new(a.cos(), a.sin()) * (96.0 * sp),
                            TAG_WITHER_PETAL,
                        );
                    }
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }

        // =====================================================================
        // Phase 2: 白符「アンデュレイションレイ」 (White Sign "Undulation Ray")
        // =====================================================================
        2 => {
            let t = age as f32 * 0.022;
            state.boss_target = Vec2::new(t.sin() * 98.0, 162.0 + (t * 1.7).sin() * 12.0);

            // Sweeping undulating snow-aurora beams across the arena
            let ray_period: u32 = match state.difficulty {
                Difficulty::Normal => 12,
                Difficulty::Hard => 9,
                Difficulty::Lunatic => 7,
            };
            if age % ray_period == 0 {
                let streams: usize = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 6,
                };
                let phase_shift = (age as f32) * 0.045;
                for k in 0..streams {
                    let frac = (k as f32 + 0.5) / streams as f32;
                    let sx = -190.0 + frac * 380.0;
                    let base_vx = (phase_shift + k as f32 * 1.05).sin() * 48.0 * sp;
                    let base_vy = -(132.0 + (k % 2) as f32 * 18.0) * sp;
                    let kind = match k % 3 {
                        0 => BulletKind::RiceWhite,
                        1 => BulletKind::OrbFrost,
                        _ => BulletKind::PelletCyan,
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        Vec2::new(sx, 266.0),
                        Vec2::new(base_vx, base_vy),
                        TAG_UNDULATION_RAY,
                    );
                }
            }

            // Crisp cyan-blue frost-star fans aimed toward the player
            let star_period: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 22,
            };
            if age % star_period == 0 {
                let aim = (player_pos - boss_pos).to_angle();
                let half: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                for j in -half..=half {
                    let a = aim + (j as f32) * 0.17;
                    let spd = (154.0 + (j.abs() as f32) * 9.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        if j == 0 {
                            BulletKind::StarCyan
                        } else {
                            BulletKind::StarBlue
                        },
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        0,
                    );
                }
                state.sfx_mask |= SFX_TIME_STOP;
            }
        }

        // =====================================================================
        // Phase 3: 怪符「テーブルターニング」 (Mystic Sign "Table-Turning")
        // =====================================================================
        _ => {
            let t = age as f32 * 0.024;
            state.boss_target = Vec2::new(t.sin() * 68.0, 146.0 + (t * 2.0).cos() * 14.0);

            // Sweeping blizzard spiral arms that invert swirl direction mid-flight!
            let spiral_period: u32 = match state.difficulty {
                Difficulty::Normal => 11,
                Difficulty::Hard => 8,
                Difficulty::Lunatic => 6,
            };
            if age % spiral_period == 0 {
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 8,
                };
                let spin = (age as f32) * 0.068;
                for k in 0..arms {
                    let a = spin + (k as f32 / arms as f32) * TAU;
                    let kind = match k % 4 {
                        0 => BulletKind::OrbFrost,
                        1 => BulletKind::OrbBlue,
                        2 => BulletKind::KnifeBlue,
                        _ => BulletKind::OrbViolet,
                    };
                    let spd = (138.0 + (k % 2) as f32 * 22.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        TAG_TABLE_TURN,
                    );
                }
                if age % (spiral_period * 4) == 0 {
                    state.sfx_mask |= SFX_TIME_STOP;
                }
            }

            // Shimmering alchemical silver-gold crescent star ring (homage to Letty's brooch!)
            let ring_period: u32 = match state.difficulty {
                Difficulty::Normal => 52,
                Difficulty::Hard => 40,
                Difficulty::Lunatic => 30,
            };
            if age % ring_period == 0 {
                let n_stars: usize = match state.difficulty {
                    Difficulty::Normal => 10,
                    Difficulty::Hard => 14,
                    Difficulty::Lunatic => 18,
                };
                let aim = (player_pos - boss_pos).to_angle();
                for k in 0..n_stars {
                    let a = aim + (k as f32 / n_stars as f32) * TAU;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        if k % 2 == 0 {
                            BulletKind::StarGold
                        } else {
                            BulletKind::RiceWhite
                        },
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * (128.0 * sp),
                        0,
                    );
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }
    }
}
