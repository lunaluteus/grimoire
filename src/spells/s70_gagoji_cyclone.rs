//! #70 (2026-12-28) —
//! 雷矢「元兴寺旋风 · 元兴寺龙卷 · 雷云骤雨 · 怨灵入鹿之雷 ~ Gagouji Cyclone」
//!
//! Original Reference:
//!   Touhou 13: Ten Desires (东方神灵庙) Stage 5 Midboss
//!   Boss: Soga no Tojiko (苏我屠自古) — Ghost of the Soga Clan
//!   Theme: Legend of the Great Gods (大神神話伝)
//!   Thunder Arrow "Gagouji's Cyclone" (雷矢「ガゴウジサイクロン」)
//!   Thunder Arrow "Gagouji's Tornado" (雷矢「ガゴウジトルネード」)
//!   Vengeful Spirit "Iruka's Thunder" (怨霊「入鹿の雷」 — Overdrive)
//!
//! Milestone Note:
//!   #70 completes 100% of Touhou 13: Ten Desires (Yuyuko, Kyouko, Yoshika, Seiga, Tojiko,
//!   Futo, Miko, Mamizou) — bringing SEVEN consecutive mainline Touhou titles
//!   (TH06 EoSD + TH07 PCB + TH08 IN + TH10 MoF + TH11 SA + TH12 UFO + TH13 TD) to 100%
//!   full boss completion!
//!
//! Faithful Visuals & Patterns:
//!   - Soga no Tojiko silhouette (`boss_tojiko`: legless pale-mint phantom ghost tail below
//!     emerald-teal & white Asuka court robe with gold obi sash, curly mint-green bob hair,
//!     white-and-sky-blue court eboshi cap, and crackling jade-gold lightning arcs) + 4 orbiting
//!     Vengeful Thunder-Arrow familiars (`tojiko_thunder_orb`).
//!   - Phase 0 (HP 100% -> 75% — 雷矢「ガゴウジサイクロン」, `Gagouji's Cyclone`):
//!     * Swirling emerald & golden thunder-arrow cyclones (`RiceGreen`, `RiceGold`, `StarCyan`,
//!       CW tag 230 & CCW tag 231) spun outward from Tojiko and her 4 thunder familiars.
//!   - Phase 1 (HP 75% -> 50% — 雷矢「ガゴウジトルネード」, `Gagouji's Tornado`):
//!     * Tighter emerald & cyan tornado funnels (`KnifeGreen`, `RiceCyan`, `OrbYellow`, tag 232)
//!       with crisp zig-zag lightning kinks at age 20 and age 38, backed by golden storm rings.
//!   - Phase 2 (HP 50% -> 25% — 雷雲「驟雨の雷矢」, `Thundercloud Arrow Shower`):
//!     * Descending jade-gold lightning cascades (`KnifeGreen`, `StarGold`, `RiceWhite`, tag 233)
//!       raining from the 4 orbiting familiars paired with aimed emerald thunder cores (`BigOrbEmerald`).
//!   - Phase 3 (HP 25% -> 0% — 怨霊「入鹿の雷」, `Iruka's Thunder` — Overdrive Finale):
//!     * Blazing counter-rotating imperial jade & storm-gold lightning helices (CW tag 234 & CCW
//!       tag 235) that fork crisply mid-flight, layered with 4-familiar vengeful crimson-gold
//!       lightning barrages (`CardGold`, `KnifeRed`, `StarCyan`).

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_CYCLONE_CW: u8 = 230;
const TAG_CYCLONE_CCW: u8 = 231;
const TAG_TORNADO: u8 = 232;
const TAG_CLOUD_BOLT: u8 = 233;
const TAG_IRUKA_CW: u8 = 234;
const TAG_IRUKA_CCW: u8 = 235;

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
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 94.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 94.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.tojiko_thunder_orb.clone()),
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
        state.screen_shake = state.screen_shake.max(5.4);
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 314.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 52, 250.0, 28);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    for (_, tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_CYCLONE_CW => {
                if eb.age < 46 {
                    let w: f32 = -0.017;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.004;
                }
            }
            TAG_CYCLONE_CCW => {
                if eb.age < 46 {
                    let w: f32 = 0.017;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.004;
                }
            }
            TAG_TORNADO => {
                if eb.age == 20 || eb.age == 38 {
                    let dir = eb.vel.normalize_or_zero();
                    let d = if dir.length_squared() > 0.01 { dir } else { Vec2::new(0.0, -1.0) };
                    let sign: f32 = if eb.age == 20 { 1.0 } else { -1.0 };
                    let parity: f32 = if tf.translation.x >= boss_pos.x { 1.0 } else { -1.0 };
                    let turn = sign * parity * 0.42;
                    let (s, c) = turn.sin_cos();
                    let nd = Vec2::new(d.x * c - d.y * s, d.x * s + d.y * c);
                    eb.vel = nd * (156.0 * sp);
                }
            }
            TAG_CLOUD_BOLT => {
                if eb.age >= 10 && eb.age < 36 {
                    eb.vel *= 1.012;
                }
            }
            TAG_IRUKA_CW => {
                if eb.age == 24 {
                    let v = eb.vel;
                    let (s, c) = (-0.34_f32).sin_cos();
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.12;
                } else if eb.age < 54 {
                    let (s, c) = (-0.013_f32).sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.004;
                }
            }
            TAG_IRUKA_CCW => {
                if eb.age == 24 {
                    let v = eb.vel;
                    let (s, c) = (0.34_f32).sin_cos();
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.12;
                } else if eb.age < 54 {
                    let (s, c) = (0.013_f32).sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.004;
                }
            }
            _ => {}
        }
    }

    match phase {
        // Phase 0: 雷矢「ガゴウジサイクロン」
        0 => {
            let t = age as f32 * 0.022;
            state.boss_target = Vec2::new(t.sin() * 94.0, 158.0 + (t * 2.0).cos() * 14.0);

            let cyc_period: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 8,
            };
            if age % cyc_period == 0 {
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 8,
                };
                let cw = -(age as f32) * 0.048;
                let ccw = (age as f32) * 0.048 + 0.32;
                for k in 0..arms {
                    let a1 = cw + (k as f32 / arms as f32) * TAU;
                    let v1 = Vec2::new(a1.cos(), a1.sin()) * (122.0 * sp);
                    let k1 = if k % 2 == 0 { BulletKind::RiceGreen } else { BulletKind::StarCyan };
                    spawn_enemy_bullet(commands, assets, k1, boss_pos, v1, TAG_CYCLONE_CW);

                    let a2 = ccw + (k as f32 / arms as f32) * TAU;
                    let v2 = Vec2::new(a2.cos(), a2.sin()) * (120.0 * sp);
                    let k2 = if k % 2 == 0 { BulletKind::RiceGold } else { BulletKind::OrbYellow };
                    spawn_enemy_bullet(commands, assets, k2, boss_pos, v2, TAG_CYCLONE_CCW);
                }
            }

            let arrow_period: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 32,
                Difficulty::Lunatic => 24,
            };
            if age % arrow_period == 16 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                let half: i32 = match state.difficulty {
                    Difficulty::Normal => 1,
                    Difficulty::Hard => 2,
                    Difficulty::Lunatic => 3,
                };
                for j in -half..=half {
                    let a = base_a + (j as f32) * 0.14;
                    let vel = Vec2::new(a.cos(), a.sin()) * (150.0 * sp);
                    let kind = if j == 0 { BulletKind::KnifeGreen } else { BulletKind::RiceGold };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 148.0, 10);
            }
        }

        // Phase 1: 雷矢「ガゴウジトルネード」
        1 => {
            let t = age as f32 * 0.025;
            state.boss_target = Vec2::new(t.sin() * 106.0, 156.0 + (t * 2.0).sin() * 14.0);

            let torn_period: u32 = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 17,
                Difficulty::Lunatic => 13,
            };
            if age % torn_period == 0 {
                let fan: usize = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 7,
                };
                for &side in &[-1.0_f32, 1.0_f32] {
                    let origin = boss_pos + Vec2::new(side * 90.0, -4.0);
                    let base = -FRAC_PI_2 - side * 0.34;
                    for k in 0..fan {
                        let frac = (k as f32 / (fan - 1) as f32) - 0.5;
                        let a = base + frac * 1.15;
                        let vel = Vec2::new(a.cos(), a.sin()) * (136.0 * sp);
                        let kind = match k % 3 {
                            0 => BulletKind::KnifeGreen,
                            1 => BulletKind::RiceCyan,
                            _ => BulletKind::OrbYellow,
                        };
                        spawn_enemy_bullet(commands, assets, kind, origin, vel, TAG_TORNADO);
                    }
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 156.0, 12);
            }
        }

        // Phase 2: 雷雲「驟雨の雷矢」
        2 => {
            let t = age as f32 * 0.025;
            state.boss_target = Vec2::new(t.sin() * 102.0, 158.0 + (t * 2.0).cos() * 14.0);

            let rain_period: u32 = match state.difficulty {
                Difficulty::Normal => 26,
                Difficulty::Hard => 20,
                Difficulty::Lunatic => 15,
            };
            if age % rain_period == 0 {
                let orbit = state.frame as f32 * 0.04;
                let per_fam: usize = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 6,
                };
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 94.0;
                    for j in 0..per_fam {
                        let frac = (j as f32 / (per_fam - 1) as f32) - 0.5;
                        let a = -FRAC_PI_2 + frac * 1.15;
                        let vel = Vec2::new(a.cos(), a.sin()) * (124.0 * sp);
                        let kind = match j % 3 {
                            0 => BulletKind::KnifeGreen,
                            1 => BulletKind::StarGold,
                            _ => BulletKind::RiceWhite,
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, TAG_CLOUD_BOLT);
                    }
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            let core_period: u32 = match state.difficulty {
                Difficulty::Normal => 44,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 26,
            };
            if age % core_period == 18 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::BigOrbEmerald,
                    boss_pos,
                    aim * (132.0 * sp),
                    0,
                );
                for j in [-1_i32, 1] {
                    let a = base_a + (j as f32) * 0.18;
                    let vel = Vec2::new(a.cos(), a.sin()) * (148.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::StarCyan, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 166.0, 12);
            }
        }

        // Phase 3: 怨霊「入鹿の雷」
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
                let ccw = (age as f32) * 0.052 + 0.30;
                for k in 0..arms {
                    let a1 = cw + (k as f32 / arms as f32) * TAU;
                    let v1 = Vec2::new(a1.cos(), a1.sin()) * (120.0 * sp);
                    let k1 = if k % 2 == 0 { BulletKind::KnifeGreen } else { BulletKind::ScaleGreen };
                    spawn_enemy_bullet(commands, assets, k1, boss_pos, v1, TAG_IRUKA_CW);

                    let a2 = ccw + (k as f32 / arms as f32) * TAU;
                    let v2 = Vec2::new(a2.cos(), a2.sin()) * (118.0 * sp);
                    let k2 = if k % 2 == 0 { BulletKind::StarGold } else { BulletKind::OrbCyan };
                    spawn_enemy_bullet(commands, assets, k2, boss_pos, v2, TAG_IRUKA_CCW);
                }
            }

            let bolt_salvo: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 20,
            };
            if age % bolt_salvo == 12 {
                let orbit = state.frame as f32 * 0.042;
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 94.0;
                    let aim = (player_pos - fp).normalize_or_zero();
                    let base_a = aim.y.atan2(aim.x);
                    for j in -1..=1_i32 {
                        let a = base_a + (j as f32) * 0.14;
                        let vel = Vec2::new(a.cos(), a.sin()) * (152.0 * sp);
                        let kind = if j == 0 {
                            BulletKind::CardGold
                        } else if k % 2 == 0 {
                            BulletKind::KnifeRed
                        } else {
                            BulletKind::StarCyan
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, 0);
                    }
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 178.0, 12);
            }
        }
    }
}
