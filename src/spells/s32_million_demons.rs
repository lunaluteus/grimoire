//! #32 (2026-12-21) — 鬼王「蒙蒙迷雾 · 炼狱吐息 · 户隐山投掷与鬼群 · 百万鬼夜行 ~ Night Parade of a Million Demons」
//!
//! Original Reference:
//!   Touhou 7.5: Immaterial and Missing Power (东方萃梦想) Final Boss / StB EX-7 & EX-8 / DS / ISC
//!   Boss: Suika Ibuki (伊吹萃香)
//!   Oni Aura "Dense Fog" (鬼気「蒙々迷霧」 — StB EX-7)
//!   Hell "Purgatory Breath" (地獄「煉獄吐息」 — DS)
//!   Gathering Sign "Throwing Mt. Togakushi" (萃符「戸隠山投げ」) & Oni Crowd "Imp Swarm" (鬼群「インプスウォーム」 — ISC)
//!   "Night Parade of a Million Demons" (「百万鬼夜行」 — StB EX-8)
//!
//! Faithful Visuals (verified from 6 THBWiki official portraits & gameplay screenshots):
//!   - Suika Ibuki sprite (`boss_suika`: violet-crimson Oni mist halo, flowing golden-apricot hair,
//!     huge crimson bow behind left horn & purple bow on right horn, twin massive sinuous tan Oni horns
//!     with coiled white ribbons, sleeveless white blouse with crimson tie, plum studded belt, deep
//!     royal-violet flared skirt, Ibuki Gourd, and three geometric Oni shackle charms ○ △ □ on chains)
//!     + 3 orbiting `oni_chain_orb` familiars.
//!   - Phase 1 (HP 100% -> 75% — 鬼気「蒙々迷霧」):
//!     * Exact StB EX-7 visual: swirling clouds of dense cobalt-rimmed white petals (`RiceBlue`,
//!       `ScaleBlue`, `RiceWhite`, tag 250) drifting outward from Suika's glowing mist vortex in
//!       sinusoidal fog eddies!
//!   - Phase 2 (HP 75% -> 50% — 地獄「煉獄吐息」):
//!     * Exact DS visual: Suika exhales expanding rings of tight 4-orb electric cobalt-blue diamond
//!       clusters (`OrbBlue`, `OrbCyan`, `OrbFrost`, tag 251) that briefly inhale/compress then surge
//!       outward in blazing purgatory breath waves!
//!   - Phase 3 (HP 50% -> 25% — 萃符「戸隠山投げ」 & 鬼群「インプスウォーム」):
//!     * Sweeping cyan-and-scarlet Mt. Togakushi impact shockwave lasers (`spawn_laser`) paired with
//!       cascading orange-gold mountain shards (`ScaleOrange`, `CardGold`, `BigOrbRed`, tag 252) AND
//!       paired cobalt-white twin needles (`PillBlue`, `RiceBlue`) fired from all 3 orbiting Imp Swarm familiars!
//!   - Phase 4 (HP 25% -> 0% — 「百万鬼夜行」):
//!     * Exact StB EX-8 masterpiece: alternating concentric crimson-rimmed (`RiceRed`) and cobalt-rimmed
//!       (`RiceBlue`) white rice-petal spirals (tag 253) bursting around Suika's scarlet core, interleaved
//!       with giant billowing white-violet & crimson Oni mist spheres (`BigOrbViolet`, `BigOrbRed`, `OrbFrost`)!

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState, HALF_H, HALF_W,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_DENSE_FOG: u8 = 250;
const TAG_PURGATORY_BREATH: u8 = 251;
const TAG_TOGAKUSHI_SHARD: u8 = 252;
const TAG_MILLION_SPIRAL: u8 = 253;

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
    // Frame 1: deploy 3 orbiting Oni Chain / Imp Swarm familiars (○, △, □) around Suika
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 142.0);
        for k in 0..3 {
            let ang: f32 = (k as f32 / 3.0) * TAU;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 84.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 84.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.oni_chain_orb.clone()),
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
    //   0 (100%->75%): 鬼気「蒙々迷霧」 (Oni Aura "Dense Fog" — StB EX-7)
    //   1 (75%->50%):  地獄「煉獄吐息」 (Hell "Purgatory Breath" — DS)
    //   2 (50%->25%):  萃符「戸隠山投げ」 & 鬼群「インプスウォーム」 (SWR / ISC)
    //   3 (25%->0%):   「百万鬼夜行」   (Night Parade of a Million Demons — StB EX-8)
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
            1 => Color::srgba(0.18, 0.72, 0.98, 0.22),
            2 => Color::srgba(0.95, 0.45, 0.18, 0.22),
            _ => Color::srgba(0.76, 0.22, 0.96, 0.24),
        };
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 340.0, 28);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 36, 230.0, 28);
        for (ent, _, _, _) in e_bullets.iter() {
            commands.entity(ent).despawn();
        }
    }

    state.clock_angle_min += 0.022;
    let pf = state.spell_phase_age;

    match phase {
        // =====================================================================
        // PHASE 1: 鬼気「蒙々迷霧」 (Oni Aura "Dense Fog" — StB EX-7)
        // =====================================================================
        0 => {
            let sway_x: f32 = (pf as f32 * 0.015).sin() * 62.0;
            let sway_y: f32 = 136.0 + (pf as f32 * 0.021).cos() * 24.0;
            state.boss_target = Vec2::new(sway_x, sway_y);

            // Swirling billowing clouds of cobalt-rimmed white petals (`sc1_dense_fog.jpg`!)
            let fog_period: u32 = match state.difficulty {
                Difficulty::Normal => 12,
                Difficulty::Hard => 9,
                Difficulty::Lunatic => 7,
            };
            if pf >= 10 && pf % fog_period == 0 {
                let n_puff: usize = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 11,
                    Difficulty::Lunatic => 14,
                };
                for k in 0..n_puff {
                    let jitter = state.rng.range(-0.18, 0.18);
                    let a = (k as f32 / n_puff as f32) * TAU + (pf as f32) * 0.042 + jitter;
                    let spd = state.rng.range(72.0, 128.0) * sp;
                    let kind = match k % 3 {
                        0 => BulletKind::RiceBlue,
                        1 => BulletKind::ScaleBlue,
                        _ => BulletKind::RiceWhite,
                    };
                    let offset = Vec2::new(a.cos(), a.sin()) * 22.0;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + offset,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        TAG_DENSE_FOG,
                    );
                }
            }

            // Periodic Violet Mist Core rings pulsing outward
            if pf >= 40 && pf % 72 == 40 {
                let n_orb: usize = match state.difficulty {
                    Difficulty::Normal => 10,
                    Difficulty::Hard => 14,
                    Difficulty::Lunatic => 18,
                };
                let rot = (pf as f32) * 0.03;
                for k in 0..n_orb {
                    let a = (k as f32 / n_orb as f32) * TAU + rot;
                    let vel = Vec2::new(a.cos(), a.sin()) * (104.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::OrbViolet, boss_pos, vel, 0);
                }
                spawn_shockwave(commands, assets, boss_pos, 220.0, 20);
            }
        }

        // =====================================================================
        // PHASE 2: 地獄「煉獄吐息」 (Hell "Purgatory Breath" — DS)
        // =====================================================================
        1 => {
            let sway_x: f32 = (pf as f32 * 0.013).sin() * 44.0;
            state.boss_target = Vec2::new(sway_x, 144.0);

            // Exact DS sc4_purgatory.jpg: expanding rings of 4-orb electric blue diamond clusters!
            let breath_period: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 28,
            };
            if pf >= 14 && pf % breath_period == 14 {
                let wave = (pf / breath_period) as usize;
                let n_clusters: usize = match state.difficulty {
                    Difficulty::Normal => 10,
                    Difficulty::Hard => 12,
                    Difficulty::Lunatic => 15,
                };
                let rot = (wave as f32) * 0.24;
                for k in 0..n_clusters {
                    let a = (k as f32 / n_clusters as f32) * TAU + rot;
                    let dir = Vec2::new(a.cos(), a.sin());
                    let perp = Vec2::new(-dir.y, dir.x);
                    let base_spd = (116.0 + (wave % 2) as f32 * 18.0) * sp;
                    // 4-orb diamond cluster (forward, backward, left, right)
                    let offsets: [(f32, f32, BulletKind); 4] = [
                        (7.5, 0.0, BulletKind::OrbCyan),
                        (-7.5, 0.0, BulletKind::OrbBlue),
                        (0.0, 7.0, BulletKind::OrbBlue),
                        (0.0, -7.0, BulletKind::OrbFrost),
                    ];
                    for &(fwd, lat, kind) in &offsets {
                        let p = boss_pos + dir * (20.0 + fwd) + perp * lat;
                        spawn_enemy_bullet(commands, assets, kind, p, dir * base_spd, TAG_PURGATORY_BREATH);
                    }
                }
                spawn_shockwave(commands, assets, boss_pos, 260.0, 22);
            }
        }

        // =====================================================================
        // PHASE 3: 萃符「戸隠山投げ」 & 鬼群「インプスウォーム」 (SWR / ISC)
        // =====================================================================
        2 => {
            let sway_x: f32 = (pf as f32 * 0.016).sin() * 68.0;
            state.boss_target = Vec2::new(sway_x, 154.0);

            // 1. Throwing Mt. Togakushi: heavy shockwave boulder beams + shattered granite bursts (sc3_togakushi.jpg!)
            let throw_period: u32 = match state.difficulty {
                Difficulty::Normal => 88,
                Difficulty::Hard => 74,
                Difficulty::Lunatic => 62,
            };
            if pf >= 22 && pf % throw_period == 22 {
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                spawn_laser(commands, assets, boss_pos, aim, 0.0, 0, 620.0, 6.2, 40, 32, 16, true);
                spawn_laser(commands, assets, boss_pos, aim - 0.34, 0.0025, 34, 600.0, 3.6, 38, 28, 14, false);
                spawn_laser(commands, assets, boss_pos, aim + 0.34, -0.0025, 34, 600.0, 3.6, 38, 28, 14, false);

                let n_shards: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                for k in 0..n_shards {
                    let frac = (k as f32 / n_shards as f32) - 0.5;
                    let a = aim + frac * 1.65;
                    let kind = match k % 4 {
                        0 => BulletKind::BigOrbRed,
                        1 => BulletKind::ScaleOrange,
                        2 => BulletKind::CardGold,
                        _ => BulletKind::OrbYellow,
                    };
                    let spd = (96.0 + (k % 3) as f32 * 24.0) * sp;
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, Vec2::new(a.cos(), a.sin()) * spd, TAG_TOGAKUSHI_SHARD);
                }
                spawn_shockwave(commands, assets, boss_pos, 250.0, 22);
                state.screen_shake = 6.0;
            }

            // 2. Imp Swarm: 3 orbiting mini-Suika familiars fire crisp paired blue-white needles (sc2_imp_swarm.jpg!)
            let imp_period: u32 = match state.difficulty {
                Difficulty::Normal => 32,
                Difficulty::Hard => 26,
                Difficulty::Lunatic => 20,
            };
            if pf >= 12 && pf % imp_period == 0 {
                for f_idx in 0..3 {
                    let fam_ang = (f_idx as f32 / 3.0) * TAU + state.clock_angle_min;
                    let f_pos = boss_pos + Vec2::new(fam_ang.cos(), fam_ang.sin()) * 84.0;
                    let aim = (player_pos - f_pos).y.atan2((player_pos - f_pos).x);
                    let perp = Vec2::new(-aim.sin(), aim.cos());
                    let vel = Vec2::new(aim.cos(), aim.sin()) * (132.0 * sp);
                    // Signature twin parallel blue-white needles
                    spawn_enemy_bullet(commands, assets, BulletKind::PillBlue, f_pos + perp * 6.0, vel, 0);
                    spawn_enemy_bullet(commands, assets, BulletKind::RiceBlue, f_pos - perp * 6.0, vel, 0);
                }
            }
        }

        // =====================================================================
        // PHASE 4: 「百万鬼夜行」 (Night Parade of a Million Demons — StB EX-8)
        // =====================================================================
        _ => {
            let sway_x: f32 = (pf as f32 * 0.012).sin() * 36.0;
            state.boss_target = Vec2::new(sway_x, 146.0);

            // 1. Concentric alternating crimson & cobalt white-core rice spirals (exact sc5_million_demons.jpg!)
            let spiral_period: u32 = match state.difficulty {
                Difficulty::Normal => 16,
                Difficulty::Hard => 13,
                Difficulty::Lunatic => 10,
            };
            if pf >= 10 && pf % spiral_period == 0 {
                let step_i = (pf / spiral_period) as usize;
                let is_red = step_i % 2 == 0;
                let n_petals: usize = match state.difficulty {
                    Difficulty::Normal => 18,
                    Difficulty::Hard => 22,
                    Difficulty::Lunatic => 26,
                };
                let spin = if is_red { 1.0_f32 } else { -1.0_f32 };
                let rot = (step_i as f32) * 0.14 * spin;
                let kind = if is_red { BulletKind::RiceRed } else { BulletKind::RiceBlue };
                for k in 0..n_petals {
                    let a = (k as f32 / n_petals as f32) * TAU + rot;
                    let spd = (if is_red { 114.0 } else { 102.0 }) * sp;
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, Vec2::new(a.cos(), a.sin()) * spd, TAG_MILLION_SPIRAL);
                }
            }

            // 2. Giant billowing white-violet & crimson Oni mist spheres (`BigOrbViolet`, `BigOrbRed`, `OrbFrost`)!
            let mist_period: u32 = match state.difficulty {
                Difficulty::Normal => 48,
                Difficulty::Hard => 38,
                Difficulty::Lunatic => 30,
            };
            if pf >= 24 && pf % mist_period == 24 {
                let wave = (pf / mist_period) as usize;
                let n_big: usize = match state.difficulty {
                    Difficulty::Normal => 10,
                    Difficulty::Hard => 14,
                    Difficulty::Lunatic => 16,
                };
                let rot = (wave as f32) * 0.27;
                for k in 0..n_big {
                    let a = (k as f32 / n_big as f32) * TAU + rot;
                    let kind = match k % 3 {
                        0 => BulletKind::BigOrbViolet,
                        1 => BulletKind::BigOrbRed,
                        _ => BulletKind::OrbFrost,
                    };
                    let vel = Vec2::new(a.cos(), a.sin()) * (86.0 * sp);
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                // Flanking vertical Oni Night Parade boundary rays
                let bx = (128.0 - ((wave % 3) as f32) * 26.0).clamp(48.0, HALF_W - 24.0);
                for &side in &[-1.0_f32, 1.0_f32] {
                    let orig = Vec2::new(side * bx, HALF_H + 6.0);
                    spawn_laser(commands, assets, orig, -FRAC_PI_2, 0.0, 0, 660.0, 3.6, 44, 30, 14, wave % 2 == 0);
                }
                spawn_shockwave(commands, assets, boss_pos, 260.0, 24);
            }
        }
    }

    // Per-frame bullet kinematics for Suika's tagged patterns (tags 250..=253)
    for (_, _, mut eb, _) in e_bullets.iter_mut() {
        if eb.frozen {
            continue;
        }
        match eb.tag {
            // Phase 1 Dense Fog gently swirls in sinusoidal mist eddies
            TAG_DENSE_FOG => {
                if eb.age <= 72 {
                    let swirl = 0.011_f32 * ((pf as f32) * 0.03 + (eb.age as f32) * 0.05).sin();
                    let (s, c) = swirl.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            // Phase 2 Purgatory Breath briefly inhales/decelerates then surges outward!
            TAG_PURGATORY_BREATH => {
                if eb.age >= 10 && eb.age <= 24 {
                    eb.vel *= 0.968;
                } else if eb.age >= 30 && eb.age <= 48 {
                    eb.vel *= 1.032;
                }
            }
            // Phase 3 Mt. Togakushi granite shards arc subtly under gravity
            TAG_TOGAKUSHI_SHARD => {
                if eb.age <= 85 {
                    eb.vel.y -= 1.65;
                }
            }
            // Phase 4 Million Demons spirals curve gracefully outward
            TAG_MILLION_SPIRAL => {
                if eb.age <= 36 {
                    let turn = 0.0085_f32;
                    let (s, c) = turn.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            _ => {}
        }
    }
}
