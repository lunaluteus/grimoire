//! #67 (2026-12-28) —
//! 铁拳「问答无用妖怪拳 · 愤怒走云 · 天网沙袋 · 云界克拉肯连打 ~ Sky-Splitting Iron Fist」
//!
//! Original Reference:
//!   Touhou 12: Undefined Fantastic Object (东方星莲船) Stage 3 Boss
//!   Boss: Ichirin Kumoi & Unzan (云居一轮 & 云山) — The Great Wheel, Having Guarded and Been Guarded
//!   Theme: The Traditional Old Man and the Stylish Girl (時代親父とハイカラ少女)
//!   Iron Fist "An Unforgivable Penal Servant" (鉄拳「問答無用の妖怪拳」)
//!   Lightning "Electrified Cloud" (雷符「怒りの走雲」)
//!   Fist Smash "Sky-Splitting Iron Fist" (拳打「天網サンドバッグ」)
//!   Raging Waves "Storm of the Great Wheel" (連打「雲界クラーケン殴り」)
//!
//! Milestone Note:
//!   #67 completes 100% of Touhou 12: Undefined Fantastic Object (Nazrin, Kogasa, Ichirin &
//!   Unzan, Murasa, Shou, Byakuren, Nue) — bringing SIX complete mainline Touhou titles
//!   (EoSD + PCB + IN + MoF + SA + UFO) to 100% full boss completion!
//!
//! Faithful Visuals & Patterns:
//!   - Ichirin & Unzan silhouette (`boss_ichirin`: looming rose-pink cloud body of Unzan framed
//!     by twin golden Buddhist rings behind Ichirin's pale-violet headscarf, white nun sleeves,
//!     and deep cobalt-indigo robe) + 4 orbiting Rose Cloud-Fist familiars (`ichirin_cloud_orb`).
//!   - Phase 0 (HP 100% -> 75% — 鉄拳「問答無用の妖怪拳」, `Unforgivable Penal Servant`):
//!     * Heavy alternating left/right Unzan iron-fist punches (`BigOrbRed`, `OrbOrange`,
//!       `ScaleRed`, tag 250) backed by Ichirin's golden-ring spreads (`OrbYellow`, `RiceGold`).
//!   - Phase 1 (HP 75% -> 50% — 雷符「怒りの走雲」, `Electrified Cloud`):
//!     * Crackling cyan-gold thunderbolts (`StarCyan`, `RiceCyan`, `OrbYellow`, tag 251) surging
//!       from the 4 orbiting cloud familiars after a crisp charge lull.
//!   - Phase 2 (HP 50% -> 25% — 拳打「天網サンドバッグ」, `Sky-Splitting Iron Fist`):
//!     * Converging left-and-right cloud-clapping walls (`ScaleMagenta`, `OrbViolet`, `RiceWhite`,
//!       tag 252) paired with roaring crimson-gold Unzan core slams (`FireballRed`, `BigOrbRed`).
//!   - Phase 3 (HP 25% -> 0% — 連打「雲界クラーケン殴り」, `Kraken-Beating Barrage`):
//!     * Thunderous counter-rotating rose-crimson & sky-gold wheel spirals (CW tag 253 & CCW
//!       tag 254) layered with 4-cloud-fist aimed barrages (`CardRed`, `OrbViolet`, `StarGold`).

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_IRON_FIST: u8 = 250;
const TAG_THUNDER_CLOUD: u8 = 251;
const TAG_SANDBAG_CLAP: u8 = 252;
const TAG_WHEEL_CW: u8 = 253;
const TAG_WHEEL_CCW: u8 = 254;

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
                Mesh2d(assets.ichirin_cloud_orb.clone()),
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
        state.screen_shake = state.screen_shake.max(5.2);
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 308.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 50, 245.0, 28);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    for (_, tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_IRON_FIST => {
                if eb.age >= 10 && eb.age < 42 {
                    eb.vel *= 1.012;
                }
            }
            TAG_THUNDER_CLOUD => {
                if eb.age >= 12 && eb.age < 24 {
                    eb.vel *= 0.88;
                } else if eb.age == 26 {
                    let dir = eb.vel.normalize_or_zero();
                    let d = if dir.length_squared() > 0.01 { dir } else { Vec2::new(0.0, -1.0) };
                    let parity = ((tf.translation.x + tf.translation.y) as i32).abs() % 2;
                    let turn: f32 = if parity == 0 { 0.38 } else { -0.38 };
                    let (s, c) = turn.sin_cos();
                    let nd = Vec2::new(d.x * c - d.y * s, d.x * s + d.y * c);
                    eb.vel = nd * (160.0 * sp);
                }
            }
            TAG_SANDBAG_CLAP => {
                if eb.age < 48 {
                    let sign: f32 = if tf.translation.x >= boss_pos.x { -1.0 } else { 1.0 };
                    let w = sign * 0.009;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.005;
                }
            }
            TAG_WHEEL_CW => {
                if eb.age < 54 {
                    let w: f32 = -0.015;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.0055;
                }
            }
            TAG_WHEEL_CCW => {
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
        // Phase 0: 鉄拳「問答無用の妖怪拳」
        0 => {
            let t = age as f32 * 0.022;
            state.boss_target = Vec2::new(t.sin() * 94.0, 158.0 + (t * 2.0).cos() * 14.0);

            let fist_period: u32 = match state.difficulty {
                Difficulty::Normal => 26,
                Difficulty::Hard => 20,
                Difficulty::Lunatic => 15,
            };
            if age % fist_period == 0 {
                let side: f32 = if (age / fist_period) % 2 == 0 { -1.0 } else { 1.0 };
                let origin = boss_pos + Vec2::new(side * 96.0, -8.0);
                let aim = (player_pos - origin).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                let half: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                spawn_enemy_bullet(commands, assets, BulletKind::BigOrbRed, origin, aim * (134.0 * sp), TAG_IRON_FIST);
                for j in -half..=half {
                    let a = base_a + (j as f32) * 0.14;
                    let vel = Vec2::new(a.cos(), a.sin()) * (122.0 * sp);
                    let kind = if j.abs() % 2 == 0 { BulletKind::OrbOrange } else { BulletKind::ScaleRed };
                    spawn_enemy_bullet(commands, assets, kind, origin, vel, TAG_IRON_FIST);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, origin, 130.0, 10);
            }

            let ring_period: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 32,
                Difficulty::Lunatic => 24,
            };
            if age % ring_period == 14 {
                let n: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                let rot = (age as f32) * 0.036;
                for k in 0..n {
                    let a = rot + (k as f32 / n as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (126.0 * sp);
                    let kind = if k % 2 == 0 { BulletKind::OrbYellow } else { BulletKind::RiceGold };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }

        // Phase 1: 雷符「怒りの走雲」
        1 => {
            let t = age as f32 * 0.024;
            state.boss_target = Vec2::new(t.sin() * 98.0, 156.0 + (t * 2.0).sin() * 14.0);

            let bolt_period: u32 = match state.difficulty {
                Difficulty::Normal => 28,
                Difficulty::Hard => 21,
                Difficulty::Lunatic => 16,
            };
            if age % bolt_period == 0 {
                let orbit = state.frame as f32 * 0.04;
                let per_fam: usize = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 6,
                };
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 94.0;
                    let aim = (player_pos - fp).normalize_or_zero();
                    let base_a = aim.y.atan2(aim.x);
                    for j in 0..per_fam {
                        let frac = (j as f32 / (per_fam - 1) as f32) - 0.5;
                        let a = base_a + frac * 1.1;
                        let vel = Vec2::new(a.cos(), a.sin()) * (130.0 * sp);
                        let kind = match j % 3 {
                            0 => BulletKind::StarCyan,
                            1 => BulletKind::RiceCyan,
                            _ => BulletKind::OrbYellow,
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, TAG_THUNDER_CLOUD);
                    }
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 160.0, 12);
            }
        }

        // Phase 2: 拳打「天網サンドバッグ」
        2 => {
            let t = age as f32 * 0.025;
            state.boss_target = Vec2::new(t.sin() * 106.0, 158.0 + (t * 2.0).cos() * 14.0);

            let clap_period: u32 = match state.difficulty {
                Difficulty::Normal => 18,
                Difficulty::Hard => 14,
                Difficulty::Lunatic => 10,
            };
            if age % clap_period == 0 {
                let fan: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 7,
                    Difficulty::Lunatic => 9,
                };
                for &side in &[-1.0_f32, 1.0_f32] {
                    let origin = boss_pos + Vec2::new(side * 104.0, -6.0);
                    let base = -FRAC_PI_2 - side * 0.42;
                    for k in 0..fan {
                        let frac = (k as f32 / (fan - 1) as f32) - 0.5;
                        let a = base + frac * 1.25;
                        let vel = Vec2::new(a.cos(), a.sin()) * (126.0 * sp);
                        let kind = match k % 3 {
                            0 => BulletKind::ScaleMagenta,
                            1 => BulletKind::OrbViolet,
                            _ => BulletKind::RiceWhite,
                        };
                        spawn_enemy_bullet(commands, assets, kind, origin, vel, TAG_SANDBAG_CLAP);
                    }
                }
            }

            let slam_period: u32 = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 36,
                Difficulty::Lunatic => 26,
            };
            if age % slam_period == 18 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                spawn_enemy_bullet(commands, assets, BulletKind::BigOrbRed, boss_pos, aim * (134.0 * sp), 0);
                for j in [-1_i32, 1] {
                    let a = base_a + (j as f32) * 0.18;
                    let vel = Vec2::new(a.cos(), a.sin()) * (146.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::FireballRed, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 166.0, 12);
            }
        }

        // Phase 3: 連打「雲界クラーケン殴り」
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
                    let k1 = if k % 2 == 0 { BulletKind::ScaleRed } else { BulletKind::OrbOrange };
                    spawn_enemy_bullet(commands, assets, k1, boss_pos, v1, TAG_WHEEL_CW);

                    let a2 = ccw + (k as f32 / arms as f32) * TAU;
                    let v2 = Vec2::new(a2.cos(), a2.sin()) * (118.0 * sp);
                    let k2 = if k % 2 == 0 { BulletKind::OrbCyan } else { BulletKind::StarGold };
                    spawn_enemy_bullet(commands, assets, k2, boss_pos, v2, TAG_WHEEL_CCW);
                }
            }

            let fist_salvo: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 20,
            };
            if age % fist_salvo == 12 {
                let orbit = state.frame as f32 * 0.042;
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 94.0;
                    let aim = (player_pos - fp).normalize_or_zero();
                    let base_a = aim.y.atan2(aim.x);
                    for j in -1..=1_i32 {
                        let a = base_a + (j as f32) * 0.14;
                        let vel = Vec2::new(a.cos(), a.sin()) * (150.0 * sp);
                        let kind = if j == 0 {
                            BulletKind::CardRed
                        } else if k % 2 == 0 {
                            BulletKind::OrbViolet
                        } else {
                            BulletKind::StarGold
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, 0);
                    }
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 174.0, 12);
            }
        }
    }
}
