//! #47 (2026-12-21) — 玉符「乌合之咒 · 乌合逆咒 · 众神光辉弹冠 · 片翼的白鹭 ~ Wheel of Fortune」
//!
//! Original Reference:
//!   Touhou 15: Legacy of Lunatic Kingdom (东方绀珠传) Stage 4 Boss
//!   Boss: Sagume Kishin (稀神探女) — completes the LoLK Stage 3–Extra lineup!
//!   Orb Sign "Disorderly Flock's Curse" (玉符「烏合の呪」)
//!   Orb Sign "Disorderly Flock's Reverse Curse" (玉符「烏合の逆呪」)
//!   Orb Sign "Impure Body Detection Mines" & "Radiant Bullet Crown of the Gods" (玉符「神々の光り輝く弾冠」)
//!   "One-Winged White Heron" (「片翼の白鷺」)
//!
//! Faithful Visuals (verified from THBWiki LoLK official portrait `sagume_6.png` & gameplay
//! screenshots `sagume_1.png`, `sagume_3.png`, `sagume_4.png`, `sagume_0.png`):
//!   - Sagume Kishin sprite (`boss_sagume`: single feathered silver-white angel wing extending from
//!     her right shoulder, short silver-white bob hair & crimson eyes, cream-beige tailored open
//!     blazer with black shoulder/lapel swirl motifs, deep plum-magenta dress with jagged black
//!     flame-scalloped hem & scarlet bow tie with gold-rimmed dark clasp) + 6 orbiting crimson-haloed
//!     Yin-Yang Orbs (`sagume_orb`, exact `sagume_1.png` hexagram!).
//!   - Phase 0 (HP 100% -> 75% — 玉符「烏合の呪」 Disorderly Flock's Curse, `sagume_1.png`):
//!     * Dense diagonal cascades of violet-white talisman cards (`CardViolet`) sweeping across the
//!       arena alongside diagonal marching lines of cobalt-white Yin-Yang Orbs (`OrbBlue`, `OrbFrost`)!
//!   - Phase 1 (HP 75% -> 50% — 玉符「烏合の逆呪」 Disorderly Flock's Reverse Curse, `sagume_3.png`):
//!     * Reversing dual-arm violet & crimson talisman rivers (`CardViolet`, `CardRed`, tags 250/251)
//!       that curve mid-flight as fate flips, flanked by cobalt orb formations!
//!   - Phase 2 (HP 50% -> 25% — 玉符「神々の光り輝く弾冠」 Radiant Bullet Crown of the Gods, `sagume_4.png`):
//!     * Blazing golden-amber & scarlet Yin-Yang bullet crowns (`OrbRed`, `OrbOrange`, `OrbYellow`,
//!       `BigOrbRed`, tag 252) expanding outward in rotating rings while golden talisman cards
//!       (`CardGold`) flutter down!
//!   - Phase 3 (HP 25% -> 0% — 「片翼の白鷺」 One-Winged White Heron, `sagume_0.png`):
//!     * Dramatic asymmetric single-wing bursts of incandescent golden-white feather beams
//!       (`RiceGold`, `RiceWhite`, `StarGold`, tag 253) plus sweeping heron-wing `spawn_spark_laser`
//!       rays as Sagume glides between perches!

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, spawn_spark_laser,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_CURSE_CW: u8 = 250;
const TAG_CURSE_CCW: u8 = 251;
const TAG_CROWN_EXP: u8 = 252;
const TAG_HERON_WING: u8 = 253;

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
    // Frame 1: deploy 6 orbiting crimson-haloed Yin-Yang Orbs (`sagume_orb`, exact `sagume_1.png`!)
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 152.0);
        for k in 0..6 {
            let ang: f32 = (k as f32 / 6.0) * TAU + FRAC_PI_2;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 84.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 84.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.sagume_orb.clone()),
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

    // 4 phases by HP ratio:
    //   0 (100%->75%): 玉符「烏合の呪」 (Violet Card River + Cobalt Yin-Yang Columns)
    //   1 (75%->50%):  玉符「烏合の逆呪」 (Reversing Fate Card Spirals)
    //   2 (50%->25%):  玉符「神々の光り輝く弾冠」 (Golden-Crimson Bullet Crown)
    //   3 (25%->0%):   「片翼の白鷺」 (One-Winged White Heron Feather-Laser Fan)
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
        spawn_shockwave(commands, assets, boss_pos, 275.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 38, 220.0, 30);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame bullet kinematics (tags 250..=253)
    for (_, _, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_CURSE_CW | TAG_CURSE_CCW => {
                // Reverse-curse fate inflection: gentle curve reversal mid-flight
                if eb.age >= 18 && eb.age < 74 {
                    let sign: f32 = if eb.tag == TAG_CURSE_CW { 1.0 } else { -1.0 };
                    let phase_w = ((eb.age - 18) as f32 * 0.085).sin();
                    let turn = sign * 0.016 * phase_w;
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            TAG_CROWN_EXP => {
                // Radiant bullet crown gentle outward acceleration
                if eb.age >= 10 && eb.age < 68 {
                    eb.vel *= 1.007;
                }
            }
            TAG_HERON_WING => {
                // One-winged feather rays accelerating crisply along their swept angle
                if eb.age >= 6 && eb.age < 54 {
                    eb.vel *= 1.011;
                }
            }
            _ => {}
        }
    }

    // Poised Lunarian choreography
    state.boss_target = match phase {
        0 => Vec2::new(
            (state.frame as f32 * 0.014).sin() * 76.0,
            154.0 + (state.frame as f32 * 0.022).cos() * 14.0,
        ),
        1 => Vec2::new(
            (state.frame as f32 * 0.016).sin() * 84.0,
            150.0 + (state.frame as f32 * 0.024).sin() * 16.0,
        ),
        2 => Vec2::new(
            (state.frame as f32 * 0.012).sin() * 56.0,
            144.0 + (state.frame as f32 * 0.018).cos() * 14.0,
        ),
        _ => {
            let cyc = (age / 160) % 2;
            Vec2::new(if cyc == 0 { -66.0 } else { 66.0 }, 158.0)
        }
    };

    match phase {
        // =========================================================================
        // PHASE 0: 玉符「烏合の呪」 (Disorderly Flock's Curse — sagume_1.png)
        // Diagonal cascading violet talisman card streams + marching cobalt Yin-Yang orbs!
        // =========================================================================
        0 => {
            state.overlay_tint = Color::srgba(0.18, 0.06, 0.24, 0.16);
            let card_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 12,
                Difficulty::Hard => 10,
                Difficulty::Lunatic => 8,
            };

            if age % card_cadence == 0 {
                let step_i = age / card_cadence;
                let sweep = ((step_i as f32) * 0.18).sin() * 0.65;
                let base_a = -FRAC_PI_2 + sweep;
                let streams: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 3,
                };
                for j in -streams..=streams {
                    let a = base_a + (j as f32) * 0.22;
                    let spd = (146.0 - (j.abs() as f32) * 10.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::CardViolet,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 16.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        0,
                    );
                }
            }

            // Diagonal cobalt-white Yin-Yang orb marches across opposite flank!
            let orb_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 52,
                Difficulty::Hard => 42,
                Difficulty::Lunatic => 34,
            };
            if age % orb_cadence == 20 {
                let wave = age / orb_cadence;
                let side: f32 = if wave % 2 == 0 { -1.0 } else { 1.0 };
                let count: usize = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                for k in 0..count {
                    let ox = side * (195.0 - (k as f32) * 24.0);
                    let oy = 185.0 - (k as f32) * 18.0;
                    let d_p = (player_pos - Vec2::new(ox, oy)).normalize_or_zero();
                    let kind = if k % 2 == 0 {
                        BulletKind::OrbBlue
                    } else {
                        BulletKind::OrbFrost
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        Vec2::new(ox, oy),
                        d_p * (118.0 * sp),
                        0,
                    );
                }
            }
        }

        // =========================================================================
        // PHASE 1: 玉符「烏合の逆呪」 (Disorderly Flock's Reverse Curse — sagume_3.png)
        // Twin counter-curving violet & crimson talisman rivers that invert mid-flight!
        // =========================================================================
        1 => {
            state.overlay_tint = Color::srgba(0.22, 0.05, 0.22, 0.18);
            let rev_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 9,
            };

            if age % rev_cadence == 0 {
                let step_i = age / rev_cadence;
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 7,
                };
                let ang_cw = (step_i as f32) * 0.23;
                let ang_ccw = -(step_i as f32) * 0.21 + 0.4;
                for k in 0..arms {
                    let a1 = ang_cw + (k as f32 / arms as f32) * TAU;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::CardViolet,
                        boss_pos + Vec2::new(a1.cos(), a1.sin()) * 18.0,
                        Vec2::new(a1.cos(), a1.sin()) * (128.0 * sp),
                        TAG_CURSE_CW,
                    );
                    if step_i % 2 == 0 {
                        let a2 = ang_ccw + (k as f32 / arms as f32) * TAU;
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            BulletKind::CardRed,
                            boss_pos + Vec2::new(a2.cos(), a2.sin()) * 18.0,
                            Vec2::new(a2.cos(), a2.sin()) * (114.0 * sp),
                            TAG_CURSE_CCW,
                        );
                    }
                }
            }
        }

        // =========================================================================
        // PHASE 2: 玉符「神々の光り輝く弾冠」 (Radiant Bullet Crown — sagume_4.png)
        // Concentric blazing golden-crimson Yin-Yang orb crowns + golden talisman rain!
        // =========================================================================
        2 => {
            state.overlay_tint = Color::srgba(0.26, 0.14, 0.04, 0.20);
            let crown_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 30,
                Difficulty::Lunatic => 24,
            };

            if age % crown_cadence == 8 {
                let wave = age / crown_cadence;
                let ways: usize = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 22,
                };
                let base_a = (wave as f32) * 0.29;
                for k in 0..ways {
                    let a = base_a + (k as f32 / ways as f32) * TAU;
                    let kind = match k % 3 {
                        0 => BulletKind::OrbRed,
                        1 => BulletKind::OrbOrange,
                        _ => BulletKind::OrbYellow,
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 20.0,
                        Vec2::new(a.cos(), a.sin()) * (102.0 * sp),
                        TAG_CROWN_EXP,
                    );
                }

                // Golden talisman cards fluttering downward from the radiant crown (`sagume_4.png`!)
                let cards: usize = match state.difficulty {
                    Difficulty::Normal => 7,
                    Difficulty::Hard => 9,
                    Difficulty::Lunatic => 11,
                };
                for c in 0..cards {
                    let a = -FRAC_PI_2 - 1.05 + (c as f32 / (cards as f32 - 1.0)) * 2.10;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::CardGold,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 24.0,
                        Vec2::new(a.cos(), a.sin()) * (132.0 * sp),
                        0,
                    );
                }
            }

            if age % 78 == 32 {
                for k in 0..6 {
                    let a = (k as f32 / 6.0) * TAU + (age as f32) * 0.03;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::BigOrbRed,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 22.0,
                        Vec2::new(a.cos(), a.sin()) * (86.0 * sp),
                        0,
                    );
                }
            }
        }

        // =========================================================================
        // PHASE 3: 「片翼の白鷺」 (One-Winged White Heron — sagume_0.png)
        // Dramatic asymmetric single-wing fan of incandescent golden-white feather
        // beams + sweeping heron-wing `spawn_spark_laser` rays!
        // =========================================================================
        _ => {
            state.overlay_tint = Color::srgba(0.24, 0.22, 0.14, 0.22);
            let local = age % 160;
            let cyc = age / 160;
            let wing_dir: f32 = if cyc % 2 == 0 { 1.0 } else { -1.0 };

            // Telegraph & unleash asymmetric heron-wing white-gold laser fan!
            if local == 18 {
                let d_p = player_pos - boss_pos;
                state.spark_aim = d_p.y.atan2(d_p.x);
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 220.0, 24);
            }

            if local == 24 {
                let aim = state.spark_aim;
                // Two sweeping white-gold heron-wing beams fanning outward asymmetrically!
                for &(d_ang, sweep) in &[(-0.30_f32 * wing_dir, 0.0024 * wing_dir), (0.14_f32 * wing_dir, 0.0018 * wing_dir)] {
                    spawn_spark_laser(
                        commands,
                        assets,
                        boss_pos,
                        aim + d_ang,
                        sweep * sp,
                        62,
                        720.0,
                        18.0,
                        30,
                        62,
                        16,
                    );
                }
            }

            if local == 54 {
                state.screen_shake = state.screen_shake.max(7.2);
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            // Continuous dense radiant golden-white feather rays fanning across the arena (`sagume_0.png`!)
            let ray_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 12,
                Difficulty::Hard => 10,
                Difficulty::Lunatic => 8,
            };
            if age % ray_cadence == 0 {
                let step_i = age / ray_cadence;
                let rays: usize = match state.difficulty {
                    Difficulty::Normal => 9,
                    Difficulty::Hard => 11,
                    Difficulty::Lunatic => 13,
                };
                let fan_center = -FRAC_PI_2 + wing_dir * 0.28 + ((step_i as f32) * 0.21).sin() * 0.36;
                for k in 0..rays {
                    let frac = (k as f32) / (rays as f32 - 1.0) - 0.5;
                    let a = fan_center + frac * 1.95;
                    let kind = match (k + step_i as usize) % 3 {
                        0 => BulletKind::RiceGold,
                        1 => BulletKind::RiceWhite,
                        _ => BulletKind::StarGold,
                    };
                    let spd = (118.0 + ((k % 3) as f32) * 20.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 16.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        TAG_HERON_WING,
                    );
                }
            }
        }
    }
}
