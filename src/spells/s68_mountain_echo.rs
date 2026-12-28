//! #68 (2026-12-28) —
//! 响符「山谷回音 · 强力共振 · 扩大回音 · 激动呀呼 ~ Mountain Echo」
//!
//! Original Reference:
//!   Touhou 13: Ten Desires (东方神灵庙) Stage 2 Boss
//!   Boss: Kyouko Kasodani (幽谷响子) — Sutra-Chanting Yamabiko
//!   Theme: Youkai Girl at the Gate (門前の妖怪小娘)
//!   Echo Sign "Mountain Echo" / "Mountain Echo Scramble" (響符「マウンテンエコー」 / 「マウンテンエコースクランブル」)
//!   Echo Sign "Power Resonance" (響符「パワーレゾナンス」)
//!   Mountain Echo "Long-Range Echo" / "Amplify Echo" (山彦「ロングレンジエコー」 / 「アンプリファイエコー」)
//!   Great Voice "Charged Yahoo" (大声「チャージドヤッホー」)
//!
//! Faithful Visuals & Patterns:
//!   - Kyouko Kasodani silhouette (`boss_kyouko`: fuzzy white-lined yamabiko dog ears,
//!     mint-green bob hair, coral-orange & emerald-green temple dress with white trim, and
//!     diagonal wooden bamboo broom framed by concentric jade-cyan soundwave rings) + 4 orbiting
//!     Mountain Echo Acoustic-Wave familiars (`kyouko_echo_orb`).
//!   - Phase 0 (HP 100% -> 75% — 響符「マウンテンエコースクランブル」, `Mountain Echo Scramble`):
//!     * Real wall-bouncing sonic rings (`OrbGreen`, `RiceCyan`, `ScaleGreen`, tag 210) that
//!       reflect specularly once off the left, right, or top walls (flipping to tag 211) with
//!       a crisp acoustic speed boost, backed by golden aimed temple chimes (`OrbYellow`).
//!   - Phase 1 (HP 75% -> 50% — 響符「パワーレゾナンス」, `Power Resonance`):
//!     * Expanding harmonic rings (`OrbYellow`, `ScaleGreen`, `StarCyan`, tag 212) emitted from
//!       Kyouko and her 4 echo familiars that briefly stall in resonance before amplifying outward.
//!   - Phase 2 (HP 50% -> 25% — 山彦「アンプリファイエコー」, `Amplify Echo`):
//!     * Twin sweeping sonic curtains (`RiceGreen`, `OrbCyan`, `ScaleGold`, tag 213) that bounce
//!       off the side walls and split an extra emerald echo needle back across the valley.
//!   - Phase 3 (HP 25% -> 0% — 大声「チャージドヤッホー」, `Charged Yahoo`):
//!     * Counter-rotating emerald & rose-gold megaphone spirals (CW tag 214 & CCW tag 215) layered
//!       with 4-familiar sonic shockwave salvos (`CardRed`, `StarGold`, `RiceCyan`).

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState, HALF_H,
    HALF_W,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_ECHO_BOUNCE: u8 = 210;
const TAG_ECHO_SPENT: u8 = 211;
const TAG_RESONANCE: u8 = 212;
const TAG_AMPLIFY: u8 = 213;
const TAG_YAHOO_CW: u8 = 214;
const TAG_YAHOO_CCW: u8 = 215;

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
                Mesh2d(assets.kyouko_echo_orb.clone()),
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
        spawn_shockwave(commands, assets, boss_pos, 300.0, 24);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 46, 235.0, 26);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    let mut echo_spawns: Vec<(Vec2, Vec2)> = Vec::new();

    for (_, mut tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_ECHO_BOUNCE => {
                let p = tf.translation.truncate();
                let mut bounced = false;
                if (p.x <= -HALF_W + 6.0 && eb.vel.x < 0.0)
                    || (p.x >= HALF_W - 6.0 && eb.vel.x > 0.0)
                {
                    eb.vel.x = -eb.vel.x;
                    tf.translation.x = p.x.clamp(-HALF_W + 7.0, HALF_W - 7.0);
                    bounced = true;
                }
                if p.y >= HALF_H - 6.0 && eb.vel.y > 0.0 {
                    eb.vel.y = -eb.vel.y;
                    tf.translation.y = HALF_H - 7.0;
                    bounced = true;
                }
                if bounced {
                    eb.vel *= 1.12;
                    eb.tag = TAG_ECHO_SPENT;
                }
            }
            TAG_RESONANCE => {
                if eb.age >= 16 && eb.age < 28 {
                    eb.vel *= 0.86;
                } else if eb.age == 30 {
                    let dir = eb.vel.normalize_or_zero();
                    let d = if dir.length_squared() > 0.01 { dir } else { Vec2::new(0.0, -1.0) };
                    let sign: f32 = if tf.translation.x >= boss_pos.x { 1.0 } else { -1.0 };
                    let turn = sign * 0.24;
                    let (s, c) = turn.sin_cos();
                    let nd = Vec2::new(d.x * c - d.y * s, d.x * s + d.y * c);
                    eb.vel = nd * (152.0 * sp);
                }
            }
            TAG_AMPLIFY => {
                let p = tf.translation.truncate();
                if (p.x <= -HALF_W + 6.0 && eb.vel.x < 0.0)
                    || (p.x >= HALF_W - 6.0 && eb.vel.x > 0.0)
                {
                    eb.vel.x = -eb.vel.x;
                    tf.translation.x = p.x.clamp(-HALF_W + 7.0, HALF_W - 7.0);
                    eb.vel *= 1.06;
                    eb.tag = TAG_ECHO_SPENT;
                    if echo_spawns.len() < 12 {
                        let aim = (player_pos - tf.translation.truncate()).normalize_or_zero();
                        let d = if aim.length_squared() > 0.01 { aim } else { Vec2::new(0.0, -1.0) };
                        echo_spawns.push((tf.translation.truncate(), d * (142.0 * sp)));
                    }
                }
            }
            TAG_YAHOO_CW => {
                if eb.age < 52 {
                    let w: f32 = -0.014;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.005;
                }
            }
            TAG_YAHOO_CCW => {
                if eb.age < 52 {
                    let w: f32 = 0.014;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.005;
                }
            }
            _ => {}
        }
    }

    for (pos, vel) in echo_spawns {
        spawn_enemy_bullet(commands, assets, BulletKind::RiceGreen, pos, vel, TAG_ECHO_SPENT);
    }

    match phase {
        // Phase 0: 響符「マウンテンエコースクランブル」
        0 => {
            let t = age as f32 * 0.022;
            state.boss_target = Vec2::new(t.sin() * 96.0, 160.0 + (t * 2.0).cos() * 14.0);

            let ring_period: u32 = match state.difficulty {
                Difficulty::Normal => 32,
                Difficulty::Hard => 24,
                Difficulty::Lunatic => 18,
            };
            if age % ring_period == 0 {
                let n: usize = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 22,
                };
                let rot = (age as f32) * 0.042;
                for k in 0..n {
                    let a = rot + (k as f32 / n as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (134.0 * sp);
                    let kind = match k % 3 {
                        0 => BulletKind::OrbGreen,
                        1 => BulletKind::RiceCyan,
                        _ => BulletKind::ScaleGreen,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_ECHO_BOUNCE);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 152.0, 12);
            }

            let chime_period: u32 = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 26,
            };
            if age % chime_period == 16 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                let half: i32 = match state.difficulty {
                    Difficulty::Normal => 1,
                    Difficulty::Hard => 2,
                    Difficulty::Lunatic => 3,
                };
                for j in -half..=half {
                    let a = base_a + (j as f32) * 0.14;
                    let vel = Vec2::new(a.cos(), a.sin()) * (146.0 * sp);
                    let kind = if j == 0 { BulletKind::OrbYellow } else { BulletKind::RiceGold };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }

        // Phase 1: 響符「パワーレゾナンス」
        1 => {
            let t = age as f32 * 0.024;
            state.boss_target = Vec2::new(t.sin() * 102.0, 156.0 + (t * 2.0).sin() * 14.0);

            let res_period: u32 = match state.difficulty {
                Difficulty::Normal => 30,
                Difficulty::Hard => 22,
                Difficulty::Lunatic => 17,
            };
            if age % res_period == 0 {
                let orbit = state.frame as f32 * 0.038;
                let per_fam: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 8,
                };
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 90.0;
                    for j in 0..per_fam {
                        let a = ang + (j as f32 / per_fam as f32) * TAU;
                        let vel = Vec2::new(a.cos(), a.sin()) * (128.0 * sp);
                        let kind = match (k + j) % 3 {
                            0 => BulletKind::ScaleGreen,
                            1 => BulletKind::OrbYellow,
                            _ => BulletKind::StarCyan,
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, TAG_RESONANCE);
                    }
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 162.0, 12);
            }
        }

        // Phase 2: 山彦「アンプリファイエコー」
        2 => {
            let t = age as f32 * 0.025;
            state.boss_target = Vec2::new(t.sin() * 108.0, 158.0 + (t * 2.0).cos() * 14.0);

            let amp_period: u32 = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 17,
                Difficulty::Lunatic => 13,
            };
            if age % amp_period == 0 {
                let fan: usize = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 6,
                };
                let sweep = ((age as f32) * 0.04).sin() * 0.32;
                for &side in &[-1.0_f32, 1.0_f32] {
                    let base = -FRAC_PI_2 + side * (1.05 + sweep);
                    for k in 0..fan {
                        let frac = (k as f32 / (fan - 1) as f32) - 0.5;
                        let a = base + frac * 0.72;
                        let vel = Vec2::new(a.cos(), a.sin()) * (142.0 * sp);
                        let kind = match k % 3 {
                            0 => BulletKind::RiceGreen,
                            1 => BulletKind::OrbCyan,
                            _ => BulletKind::ScaleGold,
                        };
                        spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_AMPLIFY);
                    }
                }
            }

            let pulse_period: u32 = match state.difficulty {
                Difficulty::Normal => 44,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 26,
            };
            if age % pulse_period == 18 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::BigOrbEmerald,
                    boss_pos,
                    aim * (126.0 * sp),
                    0,
                );
                for j in [-1_i32, 1] {
                    let a = base_a + (j as f32) * 0.22;
                    let vel = Vec2::new(a.cos(), a.sin()) * (142.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::OrbOrange, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
                spawn_shockwave(commands, assets, boss_pos, 158.0, 12);
            }
        }

        // Phase 3: 大声「チャージドヤッホー」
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
                let cw = -(age as f32) * 0.050;
                let ccw = (age as f32) * 0.050 + 0.34;
                for k in 0..arms {
                    let a1 = cw + (k as f32 / arms as f32) * TAU;
                    let v1 = Vec2::new(a1.cos(), a1.sin()) * (120.0 * sp);
                    let k1 = if k % 2 == 0 { BulletKind::ScaleGreen } else { BulletKind::OrbCyan };
                    spawn_enemy_bullet(commands, assets, k1, boss_pos, v1, TAG_YAHOO_CW);

                    let a2 = ccw + (k as f32 / arms as f32) * TAU;
                    let v2 = Vec2::new(a2.cos(), a2.sin()) * (118.0 * sp);
                    let k2 = if k % 2 == 0 { BulletKind::StarGold } else { BulletKind::OrbOrange };
                    spawn_enemy_bullet(commands, assets, k2, boss_pos, v2, TAG_YAHOO_CCW);
                }
            }

            let shout_period: u32 = match state.difficulty {
                Difficulty::Normal => 38,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 20,
            };
            if age % shout_period == 14 {
                let orbit = state.frame as f32 * 0.042;
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 90.0;
                    let aim = (player_pos - fp).normalize_or_zero();
                    let base_a = aim.y.atan2(aim.x);
                    for j in -1..=1_i32 {
                        let a = base_a + (j as f32) * 0.14;
                        let vel = Vec2::new(a.cos(), a.sin()) * (148.0 * sp);
                        let kind = if j == 0 {
                            BulletKind::CardRed
                        } else if k % 2 == 0 {
                            BulletKind::StarGold
                        } else {
                            BulletKind::RiceCyan
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, 0);
                    }
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 172.0, 12);
            }
        }
    }
}
