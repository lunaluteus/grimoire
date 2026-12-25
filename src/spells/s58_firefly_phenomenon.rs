//! #58 (2026-12-25) —
//! 萤符「地上的流星 · 萤光现象 · 蠢蠢秋月 · 夜虫之岚 ~ Firefly Phenomenon」
//!
//! Original Reference:
//!   Touhou 8: Imperishable Night (东方永夜抄) Stage 1 Boss
//!   Boss: Wriggle Nightbug (莉格露·奈特巴格) — A Bug of Light Wriggling in the Dark
//!   Theme: Stirring an Autumn Moon ~ Mooned Insect (蠢々秋月 ～ Mooned Insect)
//!   Firefly Sign "Meteor on Earth" (萤符「地上の流星」)
//!   Lamp Sign "Firefly Phenomenon" (灯符「ファイヤフライフェノメノン」)
//!   Wriggle Sign "Little Bug Storm" (蠢符「リトルバグストーム」)
//!   Hidden Bug "Endless Night Seclusion" (隐虫「永夜蛰居」)
//!
//! Faithful Visuals & Patterns:
//!   - Wriggle Nightbug silhouette (`boss_wriggle`: short emerald-jade hair with twin curved
//!     antennae, bright white blouse under a nocturnal indigo-black cape lined with bioluminescent
//!     emerald, translucent fluttering firefly wings, and warm lantern aura) + 4 orbiting
//!     bioluminescent firefly-lantern familiars (`wriggle_firefly_orb`).
//!   - Phase 0 (HP 100% -> 75% — 萤符「地上の流星」, `Meteor on Earth`):
//!     * Wriggle sweeps across the autumn sky releasing cascading golden-emerald meteor streams
//!       (`RiceGold`, `RiceGreen`, `StarGold`, tag 215) that bend downward like shooting stars,
//!       paired with aimed firefly-orb fans (`OrbYellow`, `OrbGreen`).
//!   - Phase 1 (HP 75% -> 50% — 灯符「ファイヤフライフェノメノン」, `Firefly Phenomenon`):
//!     * Bioluminescent firefly rings (`OrbYellow`, `OrbGreen`, `ScaleGreen`, tag 216) expand
//!       gently, hover & shimmer in mid-air like synchronized autumn fireflies, then dart outward
//!       along alternating curved trajectories while golden rice clusters weave through the gaps.
//!   - Phase 2 (HP 50% -> 25% — 蠢符「リトルバグストーム」, `Little Bug Storm`):
//!     * Dual counter-rotating emerald & amber insect-vortex spirals (CW tag 217 & CCW tag 218)
//!       radiating from Wriggle and her 4 firefly lanterns, punctuated by aimed `BigOrbEmerald`
//!       lantern nuclei flanked by shimmering firefly escorts.
//!   - Phase 3 (HP 25% -> 0% — 隐虫「永夜蛰居 ~ Endless Night Seclusion」):
//!     * Swirling nocturnal cocoon rings (`StarGold`, `StarGreen`, `ScaleOrange`, tag 219) that
//!       spiral outward around the harvest moon while all 4 orbiting firefly lanterns fire crisp
//!       alternating emerald-gold lances (`KnifeGreen`, `RiceGold`).

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_METEOR_FALL: u8 = 215;
const TAG_FIREFLY_PULSE: u8 = 216;
const TAG_BUG_VORTEX_CW: u8 = 217;
const TAG_BUG_VORTEX_CCW: u8 = 218;
const TAG_ENDLESS_NIGHT: u8 = 219;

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
    // Frame 1: deploy 4 orbiting bioluminescent firefly-lantern familiars (`wriggle_firefly_orb`)
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 158.0);
        for k in 0..4_usize {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 90.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 90.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.wriggle_firefly_orb.clone()),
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
        spawn_shockwave(commands, assets, boss_pos, 295.0, 24);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 44, 235.0, 26);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame bullet kinematics (tags 215..=219)
    for (_, tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_METEOR_FALL => {
                // Shooting-star gravity arc curving smoothly earthward
                if eb.age < 70 {
                    eb.vel.y -= 2.35 * sp;
                    eb.vel.x *= 0.996;
                }
            }
            TAG_FIREFLY_PULSE => {
                // Signature Firefly Phenomenon: drift out, hover & shimmer, then dart along curved path!
                if eb.age >= 14 && eb.age < 32 {
                    eb.vel *= 0.88;
                } else if eb.age == 34 {
                    let dir = eb.vel.normalize_or_zero();
                    let d = if dir.length_squared() > 0.01 {
                        dir
                    } else {
                        Vec2::new(0.0, -1.0)
                    };
                    let parity = ((tf.translation.x * 0.5 + tf.translation.y * 0.5) as i32).abs() % 2;
                    let turn: f32 = if parity == 0 { 0.42 } else { -0.42 };
                    let (s, c) = turn.sin_cos();
                    let nd = Vec2::new(d.x * c - d.y * s, d.x * s + d.y * c);
                    eb.vel = nd * (138.0 * sp);
                } else if eb.age > 34 && eb.age < 78 {
                    let w: f32 = if tf.translation.x >= 0.0 { -0.0065 } else { 0.0065 };
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.005;
                }
            }
            TAG_BUG_VORTEX_CW => {
                if eb.age < 52 {
                    let w: f32 = -0.0155;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.005;
                }
            }
            TAG_BUG_VORTEX_CCW => {
                if eb.age < 52 {
                    let w: f32 = 0.0155;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.005;
                }
            }
            TAG_ENDLESS_NIGHT => {
                // Swirling nocturnal cocoon bloom curving subtly around the autumn moon
                if eb.age >= 10 && eb.age < 68 {
                    let sign: f32 = if ((tf.translation.y as i32) & 1) == 0 { 1.0 } else { -1.0 };
                    let w: f32 = sign * 0.0115;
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
        // Phase 0: 萤符「地上の流星」 (Firefly Sign "Meteor on Earth")
        // =====================================================================
        0 => {
            let t = age as f32 * 0.025;
            state.boss_target = Vec2::new(t.sin() * 124.0, 162.0 + (t * 2.0).sin() * 16.0);

            // Cascading emerald & gold meteor rain streams from Wriggle's gliding path
            let meteor_period: u32 = match state.difficulty {
                Difficulty::Normal => 11,
                Difficulty::Hard => 8,
                Difficulty::Lunatic => 6,
            };
            if age % meteor_period == 0 {
                let n_sparks: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 7,
                    Difficulty::Lunatic => 9,
                };
                let sway = (age as f32 * 0.055).sin() * 0.45;
                for k in 0..n_sparks {
                    let frac = (k as f32 / (n_sparks - 1) as f32) - 0.5;
                    let ang = FRAC_PI_2 * 0.45 + frac * 2.15 + sway;
                    let spd = (76.0 + (k % 3) as f32 * 22.0) * sp;
                    let vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                    let kind = match k % 3 {
                        0 => BulletKind::RiceGold,
                        1 => BulletKind::RiceGreen,
                        _ => BulletKind::StarGold,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_METEOR_FALL);
                }
            }

            // Aimed bioluminescent firefly-orb spreads
            let orb_period: u32 = match state.difficulty {
                Difficulty::Normal => 44,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 26,
            };
            if age % orb_period == 18 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_ang = aim.y.atan2(aim.x);
                let half: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                for i in -half..=half {
                    let a = base_ang + (i as f32) * 0.145;
                    let vel = Vec2::new(a.cos(), a.sin()) * (146.0 * sp);
                    let kind = if i.abs() % 2 == 0 {
                        BulletKind::OrbYellow
                    } else {
                        BulletKind::OrbGreen
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 145.0, 12);
            }
        }

        // =====================================================================
        // Phase 1: 灯符「ファイヤフライフェノメノン」 (Lamp Sign "Firefly Phenomenon")
        // =====================================================================
        1 => {
            let t = age as f32 * 0.022;
            state.boss_target = Vec2::new(t.sin() * 102.0, 150.0 + (t * 1.5).cos() * 20.0);

            // Synchronized hovering firefly rings that pause, glow, then dart along curved arcs
            let pulse_period: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 22,
            };
            if age % pulse_period == 0 {
                let n: usize = match state.difficulty {
                    Difficulty::Normal => 16,
                    Difficulty::Hard => 22,
                    Difficulty::Lunatic => 28,
                };
                let offset = (age as f32) * 0.032;
                for k in 0..n {
                    let a = offset + (k as f32 / n as f32) * TAU;
                    let spd = (178.0 + (k % 2) as f32 * 26.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = match k % 3 {
                        0 => BulletKind::OrbYellow,
                        1 => BulletKind::OrbGreen,
                        _ => BulletKind::ScaleGreen,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_FIREFLY_PULSE);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
                spawn_shockwave(commands, assets, boss_pos, 170.0, 14);
            }

            // Weaving golden-emerald rice fan from the two lateral firefly lanterns
            let weave_period: u32 = match state.difficulty {
                Difficulty::Normal => 26,
                Difficulty::Hard => 20,
                Difficulty::Lunatic => 15,
            };
            if age % weave_period == 12 {
                let orbit = state.frame as f32 * 0.035;
                for k in 0..2_usize {
                    let ang = orbit + (k as f32) * std::f32::consts::PI;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 90.0;
                    let aim = (player_pos - fp).normalize_or_zero();
                    let base_a = aim.y.atan2(aim.x);
                    for j in -1..=1_i32 {
                        let a = base_a + (j as f32) * 0.16;
                        let vel = Vec2::new(a.cos(), a.sin()) * (134.0 * sp);
                        let kind = if j == 0 { BulletKind::RiceGold } else { BulletKind::RiceGreen };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, 0);
                    }
                }
            }
        }

        // =====================================================================
        // Phase 2: 蠢符「リトルバグストーム」 (Wriggle Sign "Little Bug Storm")
        // =====================================================================
        2 => {
            let t = age as f32 * 0.024;
            state.boss_target = Vec2::new(t.sin() * 88.0, 148.0 + (t * 2.0).sin() * 14.0);

            // Counter-rotating emerald & golden nocturnal insect vortex spirals
            let vortex_period: u32 = match state.difficulty {
                Difficulty::Normal => 12,
                Difficulty::Hard => 9,
                Difficulty::Lunatic => 7,
            };
            if age % vortex_period == 0 {
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 8,
                };
                let spin_cw = -(age as f32) * 0.052;
                let spin_ccw = (age as f32) * 0.052 + 0.31;
                for k in 0..arms {
                    let a1 = spin_cw + (k as f32 / arms as f32) * TAU;
                    let v1 = Vec2::new(a1.cos(), a1.sin()) * (116.0 * sp);
                    let k1 = if k % 2 == 0 { BulletKind::ScaleGreen } else { BulletKind::RiceWhite };
                    spawn_enemy_bullet(commands, assets, k1, boss_pos, v1, TAG_BUG_VORTEX_CW);

                    let a2 = spin_ccw + (k as f32 / arms as f32) * TAU;
                    let v2 = Vec2::new(a2.cos(), a2.sin()) * (112.0 * sp);
                    let k2 = if k % 2 == 0 { BulletKind::ScaleGold } else { BulletKind::RiceGold };
                    spawn_enemy_bullet(commands, assets, k2, boss_pos, v2, TAG_BUG_VORTEX_CCW);
                }
            }

            // Aimed emerald lantern nucleus flanked by golden firefly escorts
            let big_period: u32 = match state.difficulty {
                Difficulty::Normal => 54,
                Difficulty::Hard => 42,
                Difficulty::Lunatic => 32,
            };
            if age % big_period == 20 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::BigOrbEmerald,
                    boss_pos,
                    aim * (128.0 * sp),
                    0,
                );
                for j in [-2_i32, -1, 1, 2] {
                    let a = base_a + (j as f32) * 0.12;
                    let vel = Vec2::new(a.cos(), a.sin()) * ((148.0 - j.abs() as f32 * 8.0) * sp);
                    let kind = if j.abs() == 1 {
                        BulletKind::StarGold
                    } else {
                        BulletKind::StarGreen
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 155.0, 12);
            }
        }

        // =====================================================================
        // Phase 3: 隐虫「永夜蛰居」 (Hidden Bug "Endless Night Seclusion")
        // =====================================================================
        _ => {
            let t = age as f32 * 0.028;
            state.boss_target = Vec2::new(t.sin() * 92.0, 152.0 + (t * 2.0).cos() * 16.0);

            // Swirling harvest-moon firefly cocoon rings curving in alternating layers
            let ring_period: u32 = match state.difficulty {
                Difficulty::Normal => 26,
                Difficulty::Hard => 20,
                Difficulty::Lunatic => 15,
            };
            if age % ring_period == 0 {
                let n: usize = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 24,
                };
                let rot = (age as f32) * 0.044;
                for k in 0..n {
                    let a = rot + (k as f32 / n as f32) * TAU;
                    let spd = (108.0 + (k % 3) as f32 * 18.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = match k % 3 {
                        0 => BulletKind::StarGold,
                        1 => BulletKind::StarGreen,
                        _ => BulletKind::ScaleOrange,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_ENDLESS_NIGHT);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            // Four orbiting bioluminescent firefly lanterns firing alternating emerald-gold lances
            let lance_period: u32 = match state.difficulty {
                Difficulty::Normal => 34,
                Difficulty::Hard => 26,
                Difficulty::Lunatic => 20,
            };
            if age % lance_period == 10 {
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
                            BulletKind::KnifeGreen
                        } else if k % 2 == 0 {
                            BulletKind::RiceGold
                        } else {
                            BulletKind::OrbYellow
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, 0);
                    }
                }
                spawn_shockwave(commands, assets, boss_pos, 165.0, 12);
            }
        }
    }
}
