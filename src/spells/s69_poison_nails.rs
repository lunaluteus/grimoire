//! #69 (2026-12-28) —
//! 毒爪「剧毒抹消 · 欲望治愈 · 欲灵吞噬 · 不死杀人鬼 ~ Poison Raze」
//!
//! Original Reference:
//!   Touhou 13: Ten Desires (东方神灵庙) Stage 3 Boss
//!   Boss: Yoshika Miyako (宫古芳香) — Loyal Undead (Jiangshi)
//!   Theme: Rigid Paradise (リジッドパラダイス)
//!   Recovery "Heal by Desire" (回复「ヒールバイデザイア」)
//!   Poison Nail "Poison Raze" / "Poison Murder" (毒爪「ポイズンレイズ」 / 「ポイズンマーダー」)
//!   Desire Sign "Call Up Earn-Money Desire Spirit" / "Score Desire Eater" (欲符「稼欲霊招来」 / 欲霊「スコアデザイアイーター」)
//!   Poison Nail "Undying Murderer" (毒爪「死なない殺人鬼」 — Overdrive)
//!
//! Faithful Visuals & Patterns:
//!   - Yoshika Miyako silhouette (`boss_yoshika`: dark teal-indigo Qing mandarin cap with red
//!     tassel button & iconic hanging yellow Taoist paper talisman over pale-lavender bangs,
//!     stiff outstretched jiangshi arms in cerulean-indigo mandarin robe with pale-cyan cuffs,
//!     and crimson-gold pleated skirt framed by a violet-cyan graveyard soul aura) + 4 orbiting
//!     Jiangshi Talisman-Seal familiars (`yoshika_talisman_orb`).
//!   - Phase 0 (HP 100% -> 75% — 回复「ヒールバイデザイア」, `Heal by Desire`):
//!     * Spectral cyan-violet desire spirits (`OrbCyan`, `StarBlue`, tag 220) drift inward from
//!       an outer ring toward Yoshika; upon convergence they bloom into slow lavender-cyan soul
//!       sparks (tag 221) while Yoshika fires rhythmic violet talisman spreads (`CardViolet`).
//!   - Phase 1 (HP 75% -> 50% — 毒爪「ポイズンマーダー」, `Poison Murder`):
//!     * Crisscrossing venomous crimson-violet claw slashes (`KnifeRed`, `OrbViolet`,
//!       `ScaleMagenta`, tag 222) raking across the screen from alternating flanks, leaving slow
//!       drifting toxic-emerald spores (`OrbGreen`, `PelletRed`).
//!   - Phase 2 (HP 50% -> 25% — 欲霊「スコアデザイアイーター」, `Score Desire Eater`):
//!     * The 4 talisman familiars summon swirling indigo-emerald desire streams (`RiceBlue`,
//!       `OrbGreen`, `StarViolet`, tag 223) that curl inward before whipping outward, paired with
//!       heavy violet core orbs (`BigOrbViolet`, `OrbRed`).
//!   - Phase 3 (HP 25% -> 0% — 毒爪「死なない殺人鬼」, `Undying Murderer`):
//!     * Relentless counter-rotating venom-emerald & blood-violet jiangshi spirals (CW tag 224 &
//!       CCW tag 225) layered with 4-talisman crimson-cyan claw salvos.

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_DESIRE_SPIRIT: u8 = 220;
const TAG_DESIRE_BURST: u8 = 221;
const TAG_POISON_CLAW: u8 = 222;
const TAG_EATER_SWIRL: u8 = 223;
const TAG_UNDEAD_CW: u8 = 224;
const TAG_UNDEAD_CCW: u8 = 225;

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
                Mesh2d(assets.yoshika_talisman_orb.clone()),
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
        state.screen_shake = state.screen_shake.max(5.0);
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 304.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 48, 240.0, 28);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    for (_, tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_DESIRE_SPIRIT => {
                let to_boss = boss_pos - tf.translation.truncate();
                let dist = to_boss.length();
                if dist < 34.0 || eb.age >= 68 {
                    let out = (player_pos - tf.translation.truncate()).normalize_or_zero();
                    let d = if out.length_squared() > 0.01 { out } else { Vec2::new(0.0, -1.0) };
                    let twist: f32 = if ((tf.translation.x as i32).abs() % 2) == 0 { 0.26 } else { -0.26 };
                    let (s, c) = twist.sin_cos();
                    let nd = Vec2::new(d.x * c - d.y * s, d.x * s + d.y * c);
                    eb.vel = nd * (112.0 * sp);
                    eb.tag = TAG_DESIRE_BURST;
                } else {
                    let pull = to_boss / dist;
                    let tang = Vec2::new(-pull.y, pull.x);
                    eb.vel = (pull * 0.84 + tang * 0.54).normalize() * (104.0 * sp);
                }
            }
            TAG_POISON_CLAW => {
                if eb.age >= 10 && eb.age < 38 {
                    eb.vel *= 1.013;
                }
            }
            TAG_EATER_SWIRL => {
                if eb.age < 32 {
                    let w: f32 = 0.024;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 0.992;
                } else if eb.age == 34 {
                    let dir = eb.vel.normalize_or_zero();
                    let d = if dir.length_squared() > 0.01 { dir } else { Vec2::new(0.0, -1.0) };
                    eb.vel = d * (150.0 * sp);
                }
            }
            TAG_UNDEAD_CW => {
                if eb.age < 54 {
                    let w: f32 = -0.015;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.0055;
                }
            }
            TAG_UNDEAD_CCW => {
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
        // Phase 0: 回复「ヒールバイデザイア」
        0 => {
            let t = age as f32 * 0.020;
            state.boss_target = Vec2::new(t.sin() * 84.0, 158.0 + (t * 2.0).cos() * 12.0);

            let spirit_period: u32 = match state.difficulty {
                Difficulty::Normal => 44,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 26,
            };
            if age % spirit_period == 0 {
                let n: usize = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 13,
                };
                let rot = (age as f32) * 0.05;
                for k in 0..n {
                    let a = rot + (k as f32 / n as f32) * TAU;
                    let origin = boss_pos + Vec2::new(a.cos(), a.sin()) * 145.0;
                    let vel = (boss_pos - origin).normalize_or_zero() * (98.0 * sp);
                    let kind = if k % 2 == 0 { BulletKind::OrbCyan } else { BulletKind::StarBlue };
                    spawn_enemy_bullet(commands, assets, kind, origin, vel, TAG_DESIRE_SPIRIT);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            let talisman_period: u32 = match state.difficulty {
                Difficulty::Normal => 30,
                Difficulty::Hard => 22,
                Difficulty::Lunatic => 17,
            };
            if age % talisman_period == 12 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                let half: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                for j in -half..=half {
                    let a = base_a + (j as f32) * 0.16;
                    let vel = Vec2::new(a.cos(), a.sin()) * (138.0 * sp);
                    let kind = if j.abs() % 2 == 0 { BulletKind::CardViolet } else { BulletKind::RiceCyan };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 142.0, 10);
            }
        }

        // Phase 1: 毒爪「ポイズンマーダー」
        1 => {
            let t = age as f32 * 0.024;
            state.boss_target = Vec2::new(t.sin() * 102.0, 156.0 + (t * 2.0).sin() * 14.0);

            let claw_period: u32 = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 17,
                Difficulty::Lunatic => 13,
            };
            if age % claw_period == 0 {
                let side: f32 = if (age / claw_period) % 2 == 0 { -1.0 } else { 1.0 };
                let origin = boss_pos + Vec2::new(side * 86.0, -6.0);
                let aim = (player_pos - origin).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                let half: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                for j in -half..=half {
                    let a = base_a + (j as f32) * 0.13;
                    let spd = (126.0 + (j.abs() as f32) * 9.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = match j.abs() % 3 {
                        0 => BulletKind::KnifeRed,
                        1 => BulletKind::ScaleMagenta,
                        _ => BulletKind::OrbViolet,
                    };
                    spawn_enemy_bullet(commands, assets, kind, origin, vel, TAG_POISON_CLAW);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, origin, 126.0, 10);
            }

            let spore_period: u32 = match state.difficulty {
                Difficulty::Normal => 40,
                Difficulty::Hard => 30,
                Difficulty::Lunatic => 22,
            };
            if age % spore_period == 14 {
                let n: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                let rot = (age as f32) * 0.036;
                for k in 0..n {
                    let a = rot + (k as f32 / n as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (104.0 * sp);
                    let kind = if k % 2 == 0 { BulletKind::OrbGreen } else { BulletKind::PelletRed };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
            }
        }

        // Phase 2: 欲霊「スコアデザイアイーター」
        2 => {
            let t = age as f32 * 0.025;
            state.boss_target = Vec2::new(t.sin() * 100.0, 158.0 + (t * 2.0).cos() * 14.0);

            let swirl_period: u32 = match state.difficulty {
                Difficulty::Normal => 26,
                Difficulty::Hard => 20,
                Difficulty::Lunatic => 15,
            };
            if age % swirl_period == 0 {
                let orbit = state.frame as f32 * 0.04;
                let per_fam: usize = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 6,
                };
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 92.0;
                    for j in 0..per_fam {
                        let a = ang + (j as f32 / per_fam as f32) * TAU;
                        let vel = Vec2::new(a.cos(), a.sin()) * (126.0 * sp);
                        let kind = match j % 3 {
                            0 => BulletKind::RiceBlue,
                            1 => BulletKind::OrbGreen,
                            _ => BulletKind::StarViolet,
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, TAG_EATER_SWIRL);
                    }
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            let orb_period: u32 = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 36,
                Difficulty::Lunatic => 26,
            };
            if age % orb_period == 18 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::BigOrbViolet,
                    boss_pos,
                    aim * (128.0 * sp),
                    0,
                );
                for j in [-1_i32, 1] {
                    let a = base_a + (j as f32) * 0.20;
                    let vel = Vec2::new(a.cos(), a.sin()) * (142.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::OrbRed, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 162.0, 12);
            }
        }

        // Phase 3: 毒爪「死なない殺人鬼」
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
                    let k1 = if k % 2 == 0 { BulletKind::ScaleMagenta } else { BulletKind::KnifeRed };
                    spawn_enemy_bullet(commands, assets, k1, boss_pos, v1, TAG_UNDEAD_CW);

                    let a2 = ccw + (k as f32 / arms as f32) * TAU;
                    let v2 = Vec2::new(a2.cos(), a2.sin()) * (118.0 * sp);
                    let k2 = if k % 2 == 0 { BulletKind::OrbGreen } else { BulletKind::CardViolet };
                    spawn_enemy_bullet(commands, assets, k2, boss_pos, v2, TAG_UNDEAD_CCW);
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
                        let vel = Vec2::new(a.cos(), a.sin()) * (150.0 * sp);
                        let kind = if j == 0 {
                            BulletKind::KnifeRed
                        } else if k % 2 == 0 {
                            BulletKind::OrbCyan
                        } else {
                            BulletKind::StarViolet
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
