//! #23 (2026-12-20) — 剑符「二百由旬之一闪 · 现世妄执 · 悟入幻想 · 天人之五衰 ~ Six Realms Slash」
//!
//! Original Reference:
//!   Touhou 07: Perfect Cherry Blossom (东方妖妖梦) Stage 5 Boss — Youmu Konpaku (魂魄妖梦)
//!   Hell Realm Sword "200 Yojana in 1 Slash" (狱界剑「二百由旬の一閃」)
//!   Asura Sword "Obsession with the Present World" (修罗剑「現世妄執」)
//!   Human Realm Sword "Fantasizing of Enlightenment" (人界剑「悟入幻想」)
//!   Heavenly Sword "Five Signs of the Dying Deva" (天上剑「天人の五衰」)
//!
//! Faithful PCB Stage 5 Visuals (verified from THBWiki yojana_slash.jpg, asura_obsession.jpg,
//! enlightenment.jpg & deva_five_signs.jpg):
//!   - Spawns Youmu's floating ghostly half Myon (`myon_phantom`) plus 2 diamond phantom talismans.
//!   - Phase 1 (HP 100% -> 66% — 狱界剑「二百由旬之一闪」 & 修罗剑「现世妄执」):
//!     * Even cycles: Time-dilation slash dash across the upper arena leaving luminous white-rimmed
//!       violet-magenta trail orbs (`BigOrbViolet`) while suspending crimson `OrbRed` fans at slow
//!       speed, then snapping time back (`SFX_TIME_RESUME`) so the blade curtain surges forward.
//!     * Odd cycles: Vertical silver-cyan katana cut (`LaserCyan`) straight down the arena center,
//!       erupting bilateral symmetric waves of cobalt `OrbBlue` (left) and crimson `OrbRed` (right).
//!   - Phase 2 (HP 66% -> 33% — 人界剑「悟入幻想」):
//!     * Deep cyan-indigo slow-time pulses releasing curving multi-arm sweeps of crisp `OrbRed`
//!       interlaced with vertical falling sapphire `RiceBlue` diamond needles.
//!   - Phase 3 (HP 33% -> 0% — 天上剑「天人の五衰」):
//!     * The iconic 5-color Deva ribbons (`ScaleGold`, `ScaleOrange`, `ScaleRed`, `ScaleMagenta`,
//!       `ScaleBlue`) undulating downward from Youmu, punctuated by rhythmic Six-Realms katana
//!       time-dilation flashes!

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState, DT,
};
use bevy::prelude::*;
use std::f32::consts::PI;

const DEVA_SCALES: [BulletKind; 5] = [
    BulletKind::ScaleGold,
    BulletKind::ScaleOrange,
    BulletKind::ScaleRed,
    BulletKind::ScaleMagenta,
    BulletKind::ScaleBlue,
];

fn myon_world_pos(boss_pos: Vec2, orbit_angle: f32) -> Vec2 {
    let a: f32 = orbit_angle + 0.55_f32;
    boss_pos + Vec2::new(a.cos() * 46.0, a.sin() * 28.0 + 10.0)
}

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
    // Frame 1: spawn Myon (half-phantom) + 2 orbiting phantom diamond talisman seals
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 176.0);
        let mp = myon_world_pos(boss_pos, 0.0);
        commands.spawn((
            Familiar {
                base_angle: 0.55_f32,
                radius: 46.0,
                is_cyan: true,
            },
            Mesh2d(assets.myon_phantom.clone()),
            MeshMaterial2d(assets.mat_white.clone()),
            Transform::from_xyz(mp.x, mp.y, 8.2),
        ));
        for k in 0..2 {
            let ang: f32 = if k == 0 { PI * 0.78 } else { -PI * 0.22 };
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 64.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 64.0,
                    is_cyan: k == 0,
                },
                Mesh2d(assets.ice_sigil.clone()),
                MeshMaterial2d(assets.mat_white.clone()),
                Transform::from_xyz(p.x, p.y, 7.6),
            ));
        }
    }

    let sp: f32 = match state.difficulty {
        Difficulty::Normal => 0.90_f32,
        Difficulty::Hard => 1.06_f32,
        Difficulty::Lunatic => 1.22_f32,
    };

    // 3 phases by HP ratio:
    //   0 (100%->66%): 200 Yojana in 1 Slash + Asura's Obsession
    //   1 (66%->33%):  Fantasizing of Enlightenment
    //   2 (33%->0%):   Five Signs of the Dying Deva
    let hp_ratio = (state.boss_hp / state.boss_max_hp.max(1.0)).clamp(0.0, 1.0);
    let phase: u32 = if hp_ratio > 0.66 {
        0
    } else if hp_ratio > 0.33 {
        1
    } else {
        2
    };

    if state.cycle_idx != phase {
        state.cycle_idx = phase;
        state.spell_phase_age = 0;
        state.time_frozen = false;
        state.overlay_tint = match phase {
            1 => Color::srgba(0.16, 0.58, 0.85, 0.28),
            _ => Color::srgba(0.75, 0.28, 0.85, 0.30),
        };
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 300.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 26, 195.0, 26);
        for (ent, _, _, _) in e_bullets.iter() {
            commands.entity(ent).despawn();
        }
    }

    // Orbit Myon & phantom talismans smoothly (slowed during time-dilation slashes!)
    state.clock_angle_min += if state.time_frozen { 0.005 } else { 0.026 };
    let pf = state.spell_phase_age;

    match phase {
        // =====================================================================
        // PHASE 1: 狱界剑「二百由旬之一闪」 & 修罗剑「现世妄执」
        // =====================================================================
        0 => {
            let sub_cycle = (pf / 200) % 2;
            let cf = pf % 200;

            if sub_cycle == 0 {
                // --- 狱界剑「二百由旬之一闪」 (yojana_slash.jpg) ---
                let dir_sign: f32 = if (pf / 400) % 2 == 0 { 1.0 } else { -1.0 };

                if cf == 6 {
                    state.time_frozen = true;
                    state.overlay_tint = Color::srgba(0.46, 0.14, 0.68, 0.26);
                    state.sfx_mask |= SFX_TIME_STOP;
                    spawn_shockwave(commands, assets, boss_pos, 235.0, 22);
                    state.boss_target = Vec2::new(-128.0 * dir_sign, 198.0);
                    for (_, _, mut b, _) in e_bullets.iter_mut() {
                        if b.tag == 230 || b.tag == 231 {
                            b.vel *= 0.18;
                        }
                    }
                } else if cf == 34 {
                    state.boss_target = Vec2::new(128.0 * dir_sign, 126.0);
                    spawn_shockwave(commands, assets, boss_pos, 180.0, 18);
                }

                // Luminous white-rimmed violet slash rings + suspended crimson fans during dash
                if (34..=66).contains(&cf) && cf % 4 == 2 {
                    let frac: f32 = (cf - 34) as f32 / 32.0;
                    let trail_vel = Vec2::new(-dir_sign * 16.0, -14.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::BigOrbViolet,
                        boss_pos,
                        trail_vel,
                        232,
                    );
                    let arms: usize = match state.difficulty {
                        Difficulty::Normal => 4,
                        Difficulty::Hard => 5,
                        Difficulty::Lunatic => 6,
                    };
                    let base_ang: f32 = -PI * 0.5 + dir_sign * (0.38 - 0.76 * frac);
                    for a_idx in 0..arms {
                        let spread: f32 = (a_idx as f32 - (arms as f32 - 1.0) * 0.5) * 0.24;
                        let ang: f32 = base_ang + spread;
                        let spd: f32 = (26.0 + 5.0 * (a_idx as f32)) * sp;
                        let v = Vec2::new(ang.cos(), ang.sin()) * spd;
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            BulletKind::OrbRed,
                            boss_pos + Vec2::new(ang.cos(), ang.sin()) * 10.0,
                            v,
                            230,
                        );
                    }
                }

                // Frame 76: TIME SNAP! Suspended crimson orbs surge at full katana velocity!
                if cf == 76 {
                    state.time_frozen = false;
                    state.overlay_tint = Color::srgba(0.78, 0.62, 0.96, 0.24);
                    state.sfx_mask |= SFX_TIME_RESUME;
                    spawn_shockwave(commands, assets, boss_pos, 290.0, 24);
                    spawn_particles(commands, assets, &mut state.rng, boss_pos, 22, 185.0, 24);
                    for (_, _, mut b, _) in e_bullets.iter_mut() {
                        if b.tag == 230 {
                            let len = b.vel.length();
                            let dir = if len > 0.1 {
                                b.vel / len
                            } else {
                                Vec2::new(0.0, -1.0)
                            };
                            let boost: f32 = (165.0 + state.rng.range(-12.0, 32.0)) * sp;
                            b.vel = dir * boost;
                            b.tag = 231;
                        } else if b.tag == 232 {
                            b.vel = b.vel.normalize_or_zero() * (145.0 * sp);
                            b.tag = 239;
                        }
                    }
                }

                // Follow-up Myon aimed crimson fans after the time snap
                if (96..=178).contains(&cf) && cf % 26 == 0 {
                    let mp = myon_world_pos(boss_pos, state.clock_angle_min);
                    let aim_vec = player_pos - mp;
                    let aim: f32 = aim_vec.y.atan2(aim_vec.x);
                    let cnt: i32 = match state.difficulty {
                        Difficulty::Normal => 3,
                        Difficulty::Hard => 5,
                        Difficulty::Lunatic => 5,
                    };
                    let half = cnt / 2;
                    for k in -half..=half {
                        let ang: f32 = aim + k as f32 * 0.15;
                        let spd: f32 = (168.0 - (k.abs() as f32) * 10.0) * sp;
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            BulletKind::OrbRed,
                            mp,
                            Vec2::new(ang.cos(), ang.sin()) * spd,
                            231,
                        );
                    }
                }
            } else {
                // --- 修罗剑「现世妄执」 (asura_obsession.jpg) ---
                // Center vertical silver-cyan katana cut splitting arena into Blue (left) & Red (right)!
                if cf == 0 {
                    state.time_frozen = false;
                    state.boss_target = Vec2::new(0.0, 186.0);
                }
                if cf == 18 {
                    state.overlay_tint = Color::srgba(0.22, 0.62, 0.95, 0.22);
                    state.sfx_mask |= SFX_TIME_STOP;
                    spawn_shockwave(commands, assets, boss_pos, 230.0, 22);
                    // Glowing vertical silver-cyan katana cut down the center (asura_obsession.jpg)
                    spawn_laser(
                        commands,
                        assets,
                        boss_pos + Vec2::new(0.0, -8.0),
                        -PI * 0.5,
                        0.0,
                        0,
                        560.0,
                        9.5,
                        16,
                        136,
                        18,
                        true,
                    );
                }

                let cadence: u32 = match state.difficulty {
                    Difficulty::Normal => 11,
                    Difficulty::Hard => 9,
                    Difficulty::Lunatic => 7,
                };
                if (24..=166).contains(&cf) && cf % cadence == 0 {
                    let wave: f32 = (cf as f32) * 0.11;
                    let nodes: usize = match state.difficulty {
                        Difficulty::Normal => 3,
                        Difficulty::Hard => 4,
                        Difficulty::Lunatic => 4,
                    };
                    for idx in 0..nodes {
                        let y_off: f32 = -22.0 - (idx as f32) * 86.0;
                        let origin = Vec2::new(boss_pos.x, boss_pos.y + y_off);
                        if origin.y < -230.0 {
                            continue;
                        }
                        // Leftward cobalt-blue orb wave (asura_obsession.jpg left half)
                        let ang_l: f32 = PI + 0.18 + 0.42 * (wave + idx as f32 * 0.9).sin().abs();
                        let spd_l: f32 = (112.0 + 34.0 * ((idx % 2) as f32)) * sp;
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            BulletKind::OrbBlue,
                            origin + Vec2::new(-8.0, 0.0),
                            Vec2::new(ang_l.cos(), ang_l.sin()) * spd_l,
                            234,
                        );
                        // Rightward crimson-red orb wave (asura_obsession.jpg right half)
                        let ang_r: f32 = -0.18 - 0.42 * (wave + idx as f32 * 0.9).cos().abs();
                        let spd_r: f32 = (112.0 + 34.0 * (((idx + 1) % 2) as f32)) * sp;
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            BulletKind::OrbRed,
                            origin + Vec2::new(8.0, 0.0),
                            Vec2::new(ang_r.cos(), ang_r.sin()) * spd_r,
                            234,
                        );
                    }
                }

                // Gentle outward-downward drift on bilateral Asura orbs (tag 234)
                for (_, _, mut b, _) in e_bullets.iter_mut() {
                    if b.tag == 234 {
                        let dx: f32 = if b.kind == BulletKind::OrbBlue { -18.0 } else { 18.0 };
                        b.vel.x += dx * sp * DT;
                        b.vel.y -= 20.0 * sp * DT;
                    }
                }
            }
        }

        // =====================================================================
        // PHASE 2: 人界剑「悟入幻想」 (enlightenment.jpg)
        // =====================================================================
        1 => {
            let cf = pf % 160;
            let side: f32 = if (pf / 160) % 2 == 0 { 1.0 } else { -1.0 };

            if cf == 0 {
                state.boss_target = Vec2::new(92.0 * side, 174.0);
            }

            if cf == 12 {
                state.time_frozen = true;
                state.overlay_tint = Color::srgba(0.10, 0.40, 0.56, 0.24);
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 230.0, 22);
                for (_, _, mut b, _) in e_bullets.iter_mut() {
                    if b.tag == 235 {
                        b.vel *= 0.24;
                    }
                }
            }

            // Crisp vertical falling sapphire diamond/rice needles across arena (enlightenment.jpg)
            if (14..=148).contains(&cf) && cf % 14 == 0 {
                let cols: usize = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 9,
                };
                let shift: f32 = ((cf / 14) as f32 * 37.0) % 64.0 - 32.0;
                for c in 0..cols {
                    let frac: f32 = (c as f32 + 0.5) / cols as f32;
                    let x: f32 = -205.0 + frac * 410.0 + shift * 0.45;
                    let y: f32 = 278.0 - ((c % 2) as f32) * 18.0;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::RiceBlue,
                        Vec2::new(x.clamp(-210.0, 210.0), y),
                        Vec2::new(0.0, -(104.0 + (c % 3) as f32 * 14.0) * sp),
                        236,
                    );
                }
            }

            // Sweeping multi-arm curving ribbons of crisp red-rimmed white orbs (enlightenment.jpg)
            if (22..=66).contains(&cf) && cf % 5 == 2 {
                let step_t: f32 = (cf - 22) as f32 / 44.0;
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 7,
                };
                let sweep: f32 = side * (step_t * 1.15 - 0.55);
                for k in 0..arms {
                    let ang: f32 = -PI * 0.5 + ((k as f32) - (arms as f32 - 1.0) * 0.5) * 0.42 + sweep;
                    let spd: f32 = (44.0 + step_t * 28.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbRed,
                        boss_pos + Vec2::new(ang.cos(), ang.sin()) * 14.0,
                        Vec2::new(ang.cos(), ang.sin()) * spd,
                        235,
                    );
                }
            }

            // Frame 74: Time resumes — curved crimson orb ribbons surge smoothly across the blue rain!
            if cf == 74 {
                state.time_frozen = false;
                state.overlay_tint = Color::srgba(0.65, 0.85, 1.0, 0.20);
                state.sfx_mask |= SFX_TIME_RESUME;
                spawn_shockwave(commands, assets, boss_pos, 260.0, 22);
                state.boss_target = Vec2::new(-86.0 * side, 162.0);
                for (_, _, mut b, _) in e_bullets.iter_mut() {
                    if b.tag == 235 {
                        let dir = b.vel.normalize_or_zero();
                        let len = b.vel.length();
                        let new_spd: f32 = (len * 2.65).clamp(118.0 * sp, 210.0 * sp);
                        b.vel = dir * new_spd;
                    }
                }
            }

            // Graceful curve on active crimson ribbons (enlightenment.jpg)
            let curl: f32 = side * 0.24_f32 * DT;
            let (s_c, c_c) = curl.sin_cos();
            for (_, _, mut b, _) in e_bullets.iter_mut() {
                if b.tag == 235 && !state.time_frozen && b.age < 108 {
                    let v = b.vel;
                    b.vel = Vec2::new(v.x * c_c - v.y * s_c, v.x * s_c + v.y * c_c);
                }
            }
        }

        // =====================================================================
        // PHASE 3: 天上剑「天人の五衰」 (deva_five_signs.jpg)
        // =====================================================================
        _ => {
            let cf = pf % 156;
            let perch_idx = ((pf / 156) % 3) as usize;
            let perches = [
                Vec2::new(0.0, 182.0),
                Vec2::new(-88.0, 168.0),
                Vec2::new(88.0, 168.0),
            ];
            if cf == 0 {
                state.boss_target = perches[perch_idx];
            }

            // Brief Six-Realms slow-time flash every 156 frames for dramatic katana punctuation
            if cf == 110 {
                state.time_frozen = true;
                state.overlay_tint = Color::srgba(0.32, 0.16, 0.56, 0.24);
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 230.0, 22);
                for (_, _, mut b, _) in e_bullets.iter_mut() {
                    if b.tag == 237 {
                        b.vel *= 0.28;
                    }
                }
            } else if cf == 142 {
                state.time_frozen = false;
                state.overlay_tint = Color::srgba(0.85, 0.78, 1.0, 0.22);
                state.sfx_mask |= SFX_TIME_RESUME;
                spawn_shockwave(commands, assets, boss_pos, 280.0, 24);
                spawn_particles(commands, assets, &mut state.rng, boss_pos, 20, 175.0, 24);
                for (_, _, mut b, _) in e_bullets.iter_mut() {
                    if b.tag == 237 {
                        let dir = b.vel.normalize_or_zero();
                        let new_spd: f32 = (b.vel.length() * 3.3).clamp(132.0 * sp, 225.0 * sp);
                        b.vel = dir * new_spd;
                    }
                }
            }

            // The iconic 5-color Deva scale ribbons (Yellow, Orange, Red, Magenta, Blue)!
            let cadence: u32 = match state.difficulty {
                Difficulty::Normal => 9,
                Difficulty::Hard => 7,
                Difficulty::Lunatic => 6,
            };
            if pf % cadence == 0 && !(114..=138).contains(&cf) {
                let t: f32 = pf as f32 * 0.055;
                let sway: f32 = 0.22 * t.sin();
                let ribbon_angles: [f32; 5] = [
                    -PI * 0.84, // Gold (far left)
                    -PI * 0.67, // Orange (mid-left)
                    -PI * 0.50, // Red (center)
                    -PI * 0.33, // Magenta (mid-right)
                    -PI * 0.16, // Blue (far right)
                ];
                let layers: usize = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 2,
                    Difficulty::Lunatic => 3,
                };
                for (r_idx, &base_a) in ribbon_angles.iter().enumerate() {
                    let kind = DEVA_SCALES[r_idx];
                    let flutter: f32 = 0.08 * (t * 1.7 + r_idx as f32 * 1.15).cos();
                    for l in 0..layers {
                        let offset_a: f32 = (l as f32 - (layers as f32 - 1.0) * 0.5) * 0.065;
                        let ang: f32 = base_a + sway + flutter + offset_a;
                        let spd: f32 = (128.0 + (l as f32) * 20.0 + ((r_idx % 2) as f32) * 10.0) * sp;
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            boss_pos + Vec2::new(ang.cos(), ang.sin()) * 16.0,
                            Vec2::new(ang.cos(), ang.sin()) * spd,
                            237,
                        );
                    }
                }
            }

            // Twin katana flash needles during the brief slow-time window
            if (116..=134).contains(&cf) && cf % 6 == 2 {
                let aim_vec = player_pos - boss_pos;
                let aim: f32 = aim_vec.y.atan2(aim_vec.x);
                for s in [-1.0_f32, 1.0_f32] {
                    let ang: f32 = aim + s * 0.18;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::RiceCyan,
                        boss_pos + Vec2::new(ang.cos(), ang.sin()) * 14.0,
                        Vec2::new(ang.cos(), ang.sin()) * (162.0 * sp),
                        238,
                    );
                }
            }

            // Gentle undulating wave curvature on the 5 Deva ribbons (exact deva_five_signs.jpg!)
            for (_, _, mut b, _) in e_bullets.iter_mut() {
                if b.tag == 237 && !state.time_frozen {
                    let age_s: f32 = (b.age as f32) * DT;
                    let turn: f32 = (0.42 * (age_s * 3.2).sin()) * DT;
                    let (st, ct) = turn.sin_cos();
                    let v = b.vel;
                    b.vel = Vec2::new(v.x * ct - v.y * st, v.x * st + v.y * ct);
                }
            }
        }
    }
}
