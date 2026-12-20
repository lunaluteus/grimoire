//! #44 (2026-12-21) — 宝塔「正义威光 · 光芒万丈 · 至宝独钴杵 · 净化之魔 ~ Tiger-Patterned Bishamonten」
//!
//! Original Reference:
//!   Touhou 12: Undefined Fantastic Object (东方星莲船) Stage 5 Boss
//!   Boss: Shou Toramaru (寅丸星)
//!   Light Sign "Absolute Justice" / "Awe-Inspiring Light of Justice" (光符「アブソリュートジャスティス」 / 光符「正義の威光」)
//!   Treasure Tower "Radiant Treasure Gun" (宝塔「グレイテストトレジャー」 / 宝塔「光芒万丈の宝塔」 — iconic UFO curving lasers)
//!   Buddhist Art "Most Valuable Vajra" & "Flawless Dharma Vajra" (法力「至宝の独鈷杵」 / 法灯「隙間無い法の独鈷杵」)
//!   Light Sign "Demon of Purification" (光符「浄化の魔」)
//!
//! Faithful Visuals (verified from 6 THBWiki UFO Stage 5 official portrait & gameplay screenshots):
//!   - Shou Toramaru sprite (`boss_shou`: spiky golden hair with black tiger stripes, orange-crimson
//!     lotus hair ornament, overarching white celestial hagoromo scarf halo, crimson vest with black
//!     ribbon bow & gold clasp, yellow tiger-striped waist apron with black stripes, crimson-to-orange
//!     lotus-scalloped skirt, glowing Jeweled Pagoda of Bishamonten with cobalt-core orb in her right
//!     hand, tall black-shafted silver spear in her left hand) + 4 orbiting Jeweled Pagoda Orbs
//!     (`pagoda_orb`).
//!   - Phase 0 (HP 100% -> 75% — 光符「正義の威光」 / 「アブソリュートジャスティス」):
//!     * Vertical cobalt-blue pillar laser columns (`KnifeBlue`, `RiceBlue`) raining from the top
//!       border, interleaved with bright golden-yellow pagoda scale arcs (`ScaleGold`) and luminous
//!       golden-white orbs (`OrbYellow`, `OrbFrost`)!
//!   - Phase 1 (HP 75% -> 50% — 宝塔「光芒万丈の宝塔」 Radiant Treasure Gun):
//!     * Iconic UFO curving golden-cyan pagoda laser ribbons (`RiceGold`, `RiceCyan`, tags 250..=251)
//!       spiraling outward in sweeping S-curves, paired with shimmering ruby & emerald jewel shards
//!       (`ScaleRed`, `ScaleGreen`)!
//!   - Phase 2 (HP 50% -> 25% — 法力「至宝の独鈷杵」 & 法灯「隙間無い法の独鈷杵」 Most Valuable Vajra):
//!     * Blazing emerald-green crossing vajra laser chords (`KnifeGreen`, `RiceGreen`) slashing across
//!       the arena in intersecting X-beams, paired with expanding crimson-white flame rings (`RiceRed`,
//!       `PillRed`, tag 252)!
//!   - Phase 3 (HP 25% -> 0% — 光符「浄化の魔」 Demon of Purification):
//!     * Sweeping horizontal golden-yellow purification laser bands (`RiceGold`, `CardGold`, `OrbYellow`)
//!       marching across the screen from alternating flanks, interlaced with spiraling crimson-white
//!       purification orbs (`OrbRed`, `BigOrbRed`, tag 253)!

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_CURVE_CW: u8 = 250;
const TAG_CURVE_CCW: u8 = 251;
const TAG_VAJRA_RING: u8 = 252;
const TAG_PURIFY_SPIRAL: u8 = 253;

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
    // Frame 1: deploy 4 orbiting Jeweled Pagoda Orbs (`pagoda_orb`)!
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 150.0);
        for k in 0..4 {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_2;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 88.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 88.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.pagoda_orb.clone()),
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
    //   0 (100%->75%): 光符「正義の威光」 / 「アブソリュートジャスティス」
    //   1 (75%->50%):  宝塔「光芒万丈の宝塔」 (UFO Curving Lasers)
    //   2 (50%->25%):  法力「至宝の独鈷杵」 (Emerald Vajra Cross-Beams)
    //   3 (25%->0%):   光符「浄化の魔」 (Horizontal Golden Purification Beams)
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
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 36, 215.0, 30);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame bullet kinematics for Shou's pagoda lasers & dharma rings (tags 250..=253)
    for (_, _, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_CURVE_CW | TAG_CURVE_CCW => {
                // Iconic UFO S-curving pagoda laser ribbons!
                if eb.age >= 10 && eb.age < 120 {
                    let sign: f32 = if eb.tag == TAG_CURVE_CW { 1.0 } else { -1.0 };
                    let phase_s = ((eb.age - 10) as f32 * 0.068).sin();
                    let turn = sign * 0.021 * phase_s;
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            TAG_VAJRA_RING => {
                if eb.age >= 12 && eb.age < 64 {
                    eb.vel *= 1.008;
                }
            }
            TAG_PURIFY_SPIRAL => {
                if eb.age >= 12 && eb.age < 90 {
                    let turn: f32 = if eb.stored_vel.x >= 0.0 { 0.008 } else { -0.008 };
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            _ => {}
        }
    }

    // Regal floating boss choreography
    state.boss_target = match phase {
        0 => Vec2::new(
            (state.frame as f32 * 0.015).sin() * 88.0,
            154.0 + (state.frame as f32 * 0.024).cos() * 14.0,
        ),
        1 => Vec2::new(
            (state.frame as f32 * 0.018).sin() * 76.0,
            148.0 + (state.frame as f32 * 0.027).sin() * 16.0,
        ),
        2 => Vec2::new(
            (state.frame as f32 * 0.014).sin() * 68.0,
            140.0 + (state.frame as f32 * 0.022).cos() * 18.0,
        ),
        _ => Vec2::new(
            (state.frame as f32 * 0.012).sin() * 54.0,
            144.0 + (state.frame as f32 * 0.020).cos() * 14.0,
        ),
    };

    match phase {
        // =========================================================================
        // PHASE 0: 光符「正義の威光」 / 光符「アブソリュートジャスティス」
        // Vertical cobalt-blue pillar laser columns raining down, paired with
        // cascading golden-yellow pagoda scale arcs & luminous white-gold orbs!
        // =========================================================================
        0 => {
            state.overlay_tint = Color::srgba(0.06, 0.12, 0.28, 0.16);
            let col_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 44,
                Difficulty::Hard => 36,
                Difficulty::Lunatic => 28,
            };

            // Vertical cobalt-blue laser pillars from the top edge
            if age % col_cadence == 10 {
                let wave = age / col_cadence;
                let cols: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 7,
                };
                let shift = if wave % 2 == 0 { 0.0_f32 } else { 32.0_f32 };
                for c in 0..cols {
                    let frac = (c as f32 + 0.5) / (cols as f32);
                    let x = (-215.0 + frac * 430.0 + shift).clamp(-218.0, 218.0);
                    for s in 0..4 {
                        let kind = if s == 0 {
                            BulletKind::KnifeBlue
                        } else {
                            BulletKind::RiceBlue
                        };
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            Vec2::new(x, 300.0 - (s as f32) * 14.0),
                            Vec2::new(0.0, -(198.0 + (s as f32) * 8.0) * sp),
                            0,
                        );
                    }
                }
            }

            // Golden-yellow pagoda scale crescents + luminous orbs from Shou
            if age % 34 == 18 {
                let d_p = player_pos - boss_pos;
                let aim = d_p.y.atan2(d_p.x);
                let fan: i32 = match state.difficulty {
                    Difficulty::Normal => 3,
                    Difficulty::Hard => 4,
                    Difficulty::Lunatic => 5,
                };
                for j in -fan..=fan {
                    let a = aim + (j as f32) * 0.15;
                    let spd = (132.0 - (j.abs() as f32) * 6.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::ScaleGold,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 16.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        0,
                    );
                }
                if age % 68 == 18 {
                    for j in -2..=2 {
                        let a = -FRAC_PI_2 + (j as f32) * 0.34;
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            BulletKind::OrbYellow,
                            boss_pos,
                            Vec2::new(a.cos(), a.sin()) * (108.0 * sp),
                            0,
                        );
                    }
                }
            }
        }

        // =========================================================================
        // PHASE 1: 宝塔「光芒万丈の宝塔」 (Radiant Treasure Gun — UFO Curving Lasers)
        // Iconic S-curving golden & cyan pagoda laser ribbons interleaved with
        // ruby & emerald gem shard bursts!
        // =========================================================================
        1 => {
            state.overlay_tint = Color::srgba(0.20, 0.14, 0.04, 0.16);
            let laser_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 8,
                Difficulty::Hard => 6,
                Difficulty::Lunatic => 5,
            };

            if age % laser_cadence == 0 {
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 8,
                };
                let t = age as f32;
                let rot_cw = t * 0.062;
                let rot_ccw = -t * 0.054 + 0.31;
                for k in 0..arms {
                    let a1 = rot_cw + (k as f32 / arms as f32) * TAU;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::RiceGold,
                        boss_pos + Vec2::new(a1.cos(), a1.sin()) * 20.0,
                        Vec2::new(a1.cos(), a1.sin()) * (148.0 * sp),
                        TAG_CURVE_CW,
                    );
                    let a2 = rot_ccw + (k as f32 / arms as f32) * TAU;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::RiceCyan,
                        boss_pos + Vec2::new(a2.cos(), a2.sin()) * 20.0,
                        Vec2::new(a2.cos(), a2.sin()) * (134.0 * sp),
                        TAG_CURVE_CCW,
                    );
                }
            }

            // Shimmering ruby & emerald jewel burst rings
            if age % 58 == 24 {
                let n = 16usize;
                let spin = (age as f32) * 0.04;
                for i in 0..n {
                    let a = spin + (i as f32 / n as f32) * TAU;
                    let kind = if i % 2 == 0 {
                        BulletKind::ScaleRed
                    } else {
                        BulletKind::ScaleGreen
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * (112.0 * sp),
                        0,
                    );
                }
            }
        }

        // =========================================================================
        // PHASE 2: 法力「至宝の独鈷杵」 & 法灯「隙間無い法の独鈷杵」 (Vajra Cross-Beams)
        // Blazing emerald-green crossing vajra laser chords slashing across the
        // arena + expanding rings of glowing crimson-white flame pills!
        // =========================================================================
        2 => {
            state.overlay_tint = Color::srgba(0.04, 0.22, 0.10, 0.18);
            let vajra_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 26,
            };

            if age % vajra_cadence == 10 {
                let wave = age / vajra_cadence;
                let base_ang = (wave as f32) * 0.58 + 0.42;
                let rays: usize = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 6,
                };
                // Intersecting blazing emerald-green vajra laser beams!
                for k in 0..rays {
                    let a = base_ang + (k as f32 / rays as f32) * TAU;
                    let origin = boss_pos + Vec2::new((a + 1.1).cos(), (a + 1.1).sin()) * 92.0;
                    let dir = Vec2::new(a.cos(), a.sin());
                    for s in 0..5 {
                        let spd = (178.0 + (s as f32) * 22.0) * sp;
                        let kind = if s % 2 == 0 {
                            BulletKind::KnifeGreen
                        } else {
                            BulletKind::RiceGreen
                        };
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            origin + dir * (s as f32 * 5.0),
                            dir * spd,
                            0,
                        );
                    }
                }
            }

            // Crimson-white mandala flame rings expanding from Shou
            if age % 30 == 15 {
                let n: usize = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 22,
                };
                let spin = (age as f32) * 0.035;
                for i in 0..n {
                    let a = spin + (i as f32 / n as f32) * TAU;
                    let kind = if i % 2 == 0 {
                        BulletKind::PillRed
                    } else {
                        BulletKind::RiceRed
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 22.0,
                        Vec2::new(a.cos(), a.sin()) * (108.0 * sp),
                        TAG_VAJRA_RING,
                    );
                }
            }
        }

        // =========================================================================
        // PHASE 3: 光符「浄化の魔」 (Light Sign "Demon of Purification")
        // Sweeping horizontal golden-yellow purification laser bands marching from
        // alternating edges + spiraling crimson-white purification orbs!
        // =========================================================================
        _ => {
            state.overlay_tint = Color::srgba(0.24, 0.16, 0.03, 0.20);
            let band_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 38,
                Difficulty::Lunatic => 30,
            };

            // Sweeping horizontal golden purification laser bands!
            if age % band_cadence == 12 {
                let wave = age / band_cadence;
                let from_right = wave % 2 == 0;
                let start_x = if from_right { 236.0_f32 } else { -236.0_f32 };
                let dir_x = if from_right { -1.0_f32 } else { 1.0_f32 };
                let rows: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 7,
                };
                let y_shift = if from_right { 0.0_f32 } else { 36.0_f32 };
                for r in 0..rows {
                    let y = -230.0 + (r as f32) * (480.0 / rows as f32) + y_shift;
                    if y > 280.0 {
                        continue;
                    }
                    for s in 0..4 {
                        let kind = if s == 0 {
                            BulletKind::CardGold
                        } else {
                            BulletKind::RiceGold
                        };
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            Vec2::new(start_x - dir_x * (s as f32) * 14.0, y),
                            Vec2::new(dir_x * (186.0 + (s as f32) * 10.0) * sp, 0.0),
                            0,
                        );
                    }
                }
            }

            // Spiraling crimson-white purification orbs from Shou
            if age % 11 == 0 {
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 6,
                };
                let spin = (age as f32) * 0.072;
                for k in 0..arms {
                    let a = spin + (k as f32 / arms as f32) * TAU;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbRed,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 18.0,
                        Vec2::new(a.cos(), a.sin()) * (120.0 * sp),
                        TAG_PURIFY_SPIRAL,
                    );
                }
            }

            // Periodic giant crimson purification pulse
            if age % 96 == 48 {
                let d_p = player_pos - boss_pos;
                let aim = d_p.y.atan2(d_p.x);
                for j in -1..=1 {
                    let a = aim + (j as f32) * 0.34;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::BigOrbRed,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * (96.0 * sp),
                        0,
                    );
                }
            }
        }
    }
}
