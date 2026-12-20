//! #29 (2026-12-20) — 秘神「绝对秘神之后光 · 四季里之春与夏 · 疯狂秋风 · 极寒之冬 ~ Hidden Star in Four Seasons」
//!
//! Original Reference:
//!   Touhou 16: Hidden Star in Four Seasons (东方天空璋) Stage 6 Final Boss — Okina Matara (摩多罗隐岐奈)
//!   Back Sign "Halo of the Absolute Secret God" (後符「絶対秘神の後光」)
//!   Hidden Spring "April Wizard" (裏春「エイプリルウィザード」) & "Hidden Perfect Summer Ice" (「裏・パーフェクトサマーアイス」)
//!   "Hidden Crazy Fall Wind" (「裏・クレイジーフォールウィンド」)
//!   "Hidden Extreme Winter" (「裏・エクストリームウィンター」)
//!
//! Faithful TH16 Stage 6 Visuals (verified from THBWiki HSiFS official art & gameplay screenshots):
//!   - Okina Matara sprite (`boss_okina`: four vibrant seasonal flames behind her open hinged Backdoor
//!     — pink spring, emerald summer, ice-cyan winter, orange autumn — dark purple Backdoor & throne,
//!     emerald skirt, saffron-gold Big Dipper tabard, blonde wavy hair, dark indigo pointed court cap,
//!     and crimson-rimmed hand drum) + twin flanking `backdoor_orb` portals.
//!   - Phase 1 (HP 100% -> 75% — 後符「絶対秘神の後光」):
//!     * Iconic perimeter blue-white boundary lasers (`spawn_laser`, `is_cyan = true`) sweeping inward
//!       from the right & bottom edges of the Backdoor realm, interleaved with curling crimson-white
//!       orb ribbons (`OrbRed`, `BigOrbRed`, tag 234) arcing around Okina!
//!   - Phase 2 (HP 75% -> 50% — 裏春「エイプリルウィザード」 & 「裏・パーフェクトサマーアイス」):
//!     * Alternating Hidden Spring pink-white blossom starbursts (`RiceRed`, `ScaleMagenta`, `OrbViolet`,
//!       tag 235) and Hidden Perfect Summer Ice radial cobalt-blue crystal pinwheels (`PillBlue`,
//!       `RiceBlue`, `OrbBlue`, tag 236)!
//!   - Phase 3 (HP 50% -> 25% — 「裏・クレイジーフォールウィンド」):
//!     * Cascading sheets of crimson-white autumn maple arrowheads (`ScaleRed`, `ScaleOrange`, `CardRed`,
//!       tag 237) swept side-to-side by howling sinusoidal autumn wind gusts!
//!   - Phase 4 (HP 25% -> 0% — 「裏・エクストリームウィンター」):
//!     * Twin winter Backdoor portals flanking Okina fire sweeping vertical blue-violet frost lasers
//!       (`spawn_laser`, `is_cyan = true`) straight down across the arena while huge concentric rings
//!       of icy cyan-white snowflakes (`CardWhite`, `RiceCyan`, `OrbFrost`, `StarCyan`, tags 238/239)
//!       expand from Okina's throne!

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState, HALF_H, HALF_W,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const TAG_HALO_ORB: u8 = 234;
const TAG_SPRING_PETAL: u8 = 235;
const TAG_SUMMER_ICE: u8 = 236;
const TAG_FALL_WIND: u8 = 237;
const TAG_WINTER_RING: u8 = 238;
const TAG_WINTER_SNOW: u8 = 239;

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
    // Frame 1: deploy twin flanking Backdoor Portal familiars around Okina's throne
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 148.0);
        for k in 0..2 {
            let ang: f32 = (k as f32) * PI;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 82.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 82.0,
                    is_cyan: k == 0,
                },
                Mesh2d(assets.backdoor_orb.clone()),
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
    //   0 (100%->75%): 後符「絶対秘神の後光」 (Halo of the Absolute Secret God)
    //   1 (75%->50%):  裏春「エイプリルウィザード」 & 「裏・パーフェクトサマーアイス」
    //   2 (50%->25%):  「裏・クレイジーフォールウィンド」 (Hidden Crazy Fall Wind)
    //   3 (25%->0%):   「裏・エクストリームウィンター」 (Hidden Extreme Winter)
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

    if state.cycle_idx != phase {
        state.cycle_idx = phase;
        state.spell_phase_age = 0;
        state.time_frozen = false;
        state.overlay_tint = match phase {
            1 => Color::srgba(0.95, 0.42, 0.78, 0.22),
            2 => Color::srgba(0.94, 0.34, 0.14, 0.24),
            _ => Color::srgba(0.28, 0.72, 0.98, 0.24),
        };
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 330.0, 28);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 32, 220.0, 28);
        for (ent, _, _, _) in e_bullets.iter() {
            commands.entity(ent).despawn();
        }
    }

    state.clock_angle_min += 0.020;
    let pf = state.spell_phase_age;

    match phase {
        // =====================================================================
        // PHASE 1: 後符「絶対秘神の後光」 (Halo of the Absolute Secret God)
        // =====================================================================
        0 => {
            let sway_x: f32 = (pf as f32 * 0.013).sin() * 48.0;
            state.boss_target = Vec2::new(sway_x, 146.0);

            // 1. Iconic perimeter blue-white boundary lasers sweeping inward (matching sc1_halo.jpg!)
            let laser_period: u32 = match state.difficulty {
                Difficulty::Normal => 104,
                Difficulty::Hard => 88,
                Difficulty::Lunatic => 74,
            };
            if pf >= 28 && pf % laser_period == 28 {
                let wave = pf / laser_period;
                let n_lasers: usize = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 6,
                };
                if wave % 2 == 0 {
                    // Right edge firing inward-left
                    for k in 0..n_lasers {
                        let frac: f32 = (k as f32 + 0.5) / n_lasers as f32;
                        let ly: f32 = -HALF_H + 64.0 + frac * (2.0 * HALF_H - 128.0);
                        let origin = Vec2::new(HALF_W + 6.0, ly);
                        let ang: f32 = PI + (frac - 0.5) * 0.28;
                        spawn_laser(commands, assets, origin, ang, 0.0022, 40, 560.0, 3.6, 46, 38, 16, true);
                    }
                } else {
                    // Left edge firing inward-right
                    for k in 0..n_lasers {
                        let frac: f32 = (k as f32 + 0.5) / n_lasers as f32;
                        let ly: f32 = -HALF_H + 64.0 + frac * (2.0 * HALF_H - 128.0);
                        let origin = Vec2::new(-HALF_W - 6.0, ly);
                        let ang: f32 = -(frac - 0.5) * 0.28;
                        spawn_laser(commands, assets, origin, ang, -0.0022, 40, 560.0, 3.6, 46, 38, 16, true);
                    }
                }
                spawn_shockwave(commands, assets, boss_pos, 210.0, 22);
            }

            // 2. Curling crimson-white glowing orb arcs looping from Okina's throne
            let orb_period: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 9,
            };
            if pf >= 10 && pf % orb_period == 0 {
                let step_i = (pf / orb_period) as f32;
                let n_arms: usize = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 6,
                };
                let rot: f32 = step_i * 0.29;
                for k in 0..n_arms {
                    let a: f32 = (k as f32 / n_arms as f32) * TAU + rot;
                    let kind = if k % 3 == 0 { BulletKind::BigOrbRed } else { BulletKind::OrbRed };
                    let vel = Vec2::new(a.cos(), a.sin()) * (112.0 * sp);
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_HALO_ORB);
                }
            }
        }

        // =====================================================================
        // PHASE 2: 裏春「エイプリルウィザード」 & 「裏・パーフェクトサマーアイス」
        // =====================================================================
        1 => {
            let sway_x: f32 = (pf as f32 * 0.015).sin() * 54.0;
            state.boss_target = Vec2::new(sway_x, 142.0);

            // Alternate every 180 frames (~3s) between Hidden Spring Cherry Blossoms & Summer Ice Pinwheels!
            let summer_mode = (pf / 180) % 2 == 1;
            if !summer_mode {
                // Hidden Spring: pink-white cherry petals + violet orbs blossoming outward (sc2_spring.jpg!)
                let sp_period: u32 = match state.difficulty {
                    Difficulty::Normal => 22,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 15,
                };
                if pf % sp_period == 8 {
                    let wave = (pf / sp_period) as usize;
                    let n_petals: usize = match state.difficulty {
                        Difficulty::Normal => 14,
                        Difficulty::Hard => 18,
                        Difficulty::Lunatic => 22,
                    };
                    let rot: f32 = (wave as f32) * 0.21;
                    for k in 0..n_petals {
                        let a: f32 = (k as f32 / n_petals as f32) * TAU + rot;
                        let kind = if k % 3 == 0 {
                            BulletKind::OrbViolet
                        } else if k % 2 == 0 {
                            BulletKind::ScaleMagenta
                        } else {
                            BulletKind::RiceRed
                        };
                        let vel = Vec2::new(a.cos(), a.sin()) * ((98.0 + (k % 2) as f32 * 22.0) * sp);
                        spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_SPRING_PETAL);
                    }
                }
            } else {
                // Hidden Perfect Summer Ice: blazing rotating cobalt-blue ice crystal rays (sc3_summer.jpg!)
                let ice_period: u32 = match state.difficulty {
                    Difficulty::Normal => 16,
                    Difficulty::Hard => 13,
                    Difficulty::Lunatic => 10,
                };
                if pf % ice_period == 4 {
                    let step_i = (pf / ice_period) as f32;
                    let n_spokes: usize = match state.difficulty {
                        Difficulty::Normal => 12,
                        Difficulty::Hard => 16,
                        Difficulty::Lunatic => 20,
                    };
                    let rot: f32 = step_i * 0.14;
                    for k in 0..n_spokes {
                        let a: f32 = (k as f32 / n_spokes as f32) * TAU + rot;
                        let kind = if k % 2 == 0 { BulletKind::PillBlue } else { BulletKind::RiceBlue };
                        let vel = Vec2::new(a.cos(), a.sin()) * (134.0 * sp);
                        spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_SUMMER_ICE);
                    }
                }
            }
        }

        // =====================================================================
        // PHASE 3: 「裏・クレイジーフォールウィンド」 (Hidden Crazy Fall Wind)
        // =====================================================================
        2 => {
            let sway_x: f32 = (pf as f32 * 0.018).sin() * 64.0;
            state.boss_target = Vec2::new(sway_x, 158.0);

            // 1. Cascading crimson-white autumn maple arrowhead sheets (matching sc4_autumn.jpg!)
            let leaf_period: u32 = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 18,
                Difficulty::Lunatic => 14,
            };
            if pf >= 10 && pf % leaf_period == 0 {
                let wave = (pf / leaf_period) as usize;
                let n_leaves: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                let rot: f32 = (wave as f32) * 0.25;
                for k in 0..n_leaves {
                    let a: f32 = (k as f32 / n_leaves as f32) * TAU + rot;
                    let kind = if k % 3 == 0 {
                        BulletKind::ScaleOrange
                    } else if k % 2 == 0 {
                        BulletKind::ScaleRed
                    } else {
                        BulletKind::CardRed
                    };
                    let vel = Vec2::new(a.cos(), a.sin()) * (108.0 * sp);
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_FALL_WIND);
                }
            }

            // 2. Autumn squall aimed burst from high canopy
            let gust_period: u32 = match state.difficulty {
                Difficulty::Normal => 58,
                Difficulty::Hard => 48,
                Difficulty::Lunatic => 38,
            };
            if pf >= 34 && pf % gust_period == 34 {
                let aim: f32 = (player_pos - boss_pos).y.atan2(player_pos.x - boss_pos.x);
                let fan: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                for j in -fan..=fan {
                    let a: f32 = aim + (j as f32) * 0.14;
                    let vel = Vec2::new(a.cos(), a.sin()) * ((144.0 - (j.abs() as f32) * 8.0) * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::RiceGold, boss_pos, vel, 0);
                }
            }
        }

        // =====================================================================
        // PHASE 4: 「裏・エクストリームウィンター」 (Hidden Extreme Winter)
        // =====================================================================
        _ => {
            let sway_x: f32 = (pf as f32 * 0.014).sin() * 68.0;
            state.boss_target = Vec2::new(sway_x, 154.0);

            // 1. Twin winter Backdoor portals flanking Okina fire sweeping vertical blue-violet frost lasers (sc5_winter.jpg!)
            let wlaser_period: u32 = match state.difficulty {
                Difficulty::Normal => 112,
                Difficulty::Hard => 94,
                Difficulty::Lunatic => 80,
            };
            if pf >= 30 && pf % wlaser_period == 30 {
                let wave = pf / wlaser_period;
                let sweep: f32 = if wave % 2 == 0 { 0.0028 } else { -0.0028 };
                for &side in &[-82.0_f32, 82.0_f32] {
                    let portal = Vec2::new((boss_pos.x + side).clamp(-HALF_W + 26.0, HALF_W - 26.0), boss_pos.y - 6.0);
                    spawn_laser(commands, assets, portal, -FRAC_PI_2 - 0.12, sweep, 48, 620.0, 4.0, 46, 44, 18, true);
                    spawn_laser(commands, assets, portal, -FRAC_PI_2 + 0.12, -sweep, 48, 620.0, 4.0, 46, 44, 18, true);
                    spawn_particles(commands, assets, &mut state.rng, portal, 10, 110.0, 16);
                }
                spawn_shockwave(commands, assets, boss_pos, 260.0, 24);
            }

            // 2. Dense diamond snowflake rings expanding from Okina's throne (CardWhite + RiceCyan + OrbFrost)
            let ring_period: u32 = match state.difficulty {
                Difficulty::Normal => 28,
                Difficulty::Hard => 22,
                Difficulty::Lunatic => 18,
            };
            if pf >= 12 && pf % ring_period == 12 {
                let wave = (pf / ring_period) as usize;
                let n_flakes: usize = match state.difficulty {
                    Difficulty::Normal => 16,
                    Difficulty::Hard => 20,
                    Difficulty::Lunatic => 26,
                };
                let rot: f32 = (wave as f32) * 0.17;
                for k in 0..n_flakes {
                    let a: f32 = (k as f32 / n_flakes as f32) * TAU + rot;
                    let kind = if k % 4 == 0 {
                        BulletKind::OrbFrost
                    } else if k % 2 == 0 {
                        BulletKind::CardWhite
                    } else {
                        BulletKind::RiceCyan
                    };
                    let vel = Vec2::new(a.cos(), a.sin()) * (106.0 * sp);
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_WINTER_RING);
                }
            }

            // 3. Drifting winter starlight crystals from ceiling
            let snow_period: u32 = match state.difficulty {
                Difficulty::Normal => 20,
                Difficulty::Hard => 15,
                Difficulty::Lunatic => 12,
            };
            if pf >= 16 && pf % snow_period == 16 {
                let rx: f32 = (state.rng.next_f32() * 2.0 - 1.0) * (HALF_W - 20.0);
                let origin = Vec2::new(rx, HALF_H + 8.0);
                let kind = if (pf / snow_period) % 2 == 0 { BulletKind::StarCyan } else { BulletKind::StarBlue };
                let vel = Vec2::new((state.rng.next_f32() * 2.0 - 1.0) * 28.0, -102.0 * sp);
                spawn_enemy_bullet(commands, assets, kind, origin, vel, TAG_WINTER_SNOW);
            }
        }
    }

    // Per-frame bullet kinematics for Okina's tagged patterns (tags 234..=239)
    for (_, mut tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_HALO_ORB => {
                // Curling halo arc around Okina's throne
                if eb.age <= 75 {
                    let spd = (eb.vel.length() * 1.003).min(168.0 * sp);
                    let ang = eb.vel.y.atan2(eb.vel.x) + 0.0105;
                    eb.vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                }
            }
            TAG_SPRING_PETAL => {
                // Gentle swirling spring blossom drift
                if eb.age <= 90 {
                    let spd = (eb.vel.length() * 1.0025).min(156.0 * sp);
                    let ang = eb.vel.y.atan2(eb.vel.x) - 0.0052;
                    eb.vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                    tf.rotation = Quat::from_rotation_z(ang);
                }
            }
            TAG_SUMMER_ICE => {
                // Crisp accelerating summer ice spears
                let spd = (eb.vel.length() * 1.005).min(205.0 * sp);
                let ang = eb.vel.y.atan2(eb.vel.x);
                eb.vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                tf.rotation = Quat::from_rotation_z(ang);
            }
            TAG_FALL_WIND => {
                // Howling sinusoidal horizontal autumn wind shear + downward gravity!
                let wind: f32 = ((pf as f32) * 0.042).sin() * 2.15 * sp;
                eb.vel.x = (eb.vel.x + wind).clamp(-175.0 * sp, 175.0 * sp);
                eb.vel.y = (eb.vel.y - 1.45 * sp).max(-195.0 * sp);
                let ang = eb.vel.y.atan2(eb.vel.x);
                tf.rotation = Quat::from_rotation_z(ang);
            }
            TAG_WINTER_RING => {
                // Slow glacial expansion with subtle crystalline rotation
                if eb.age <= 85 {
                    let spd = (eb.vel.length() * 1.002).min(148.0 * sp);
                    let ang = eb.vel.y.atan2(eb.vel.x) + 0.0032;
                    eb.vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                    tf.rotation = Quat::from_rotation_z(ang);
                }
            }
            TAG_WINTER_SNOW => {
                // Gentle fluttering winter snow descent
                eb.vel.x += ((eb.age as f32) * 0.09).cos() * 0.85;
            }
            _ => {}
        }
    }
}
