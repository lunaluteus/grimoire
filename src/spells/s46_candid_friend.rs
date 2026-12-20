//! #46 (2026-12-21) — 水符「光学迷彩 · 河童波罗洛卡 · 旋转河童皿 · 河童的幻想大瀑布 ~ Candid Friend」
//!
//! Original Reference:
//!   Touhou 10: Mountain of Faith (东方风神录) Stage 3 Boss
//!   Boss: Nitori Kawashiro (河城荷取) — completes the MoF Stage 3–Extra lineup!
//!   Optics "Optical Camouflage" (光学「オプティカルカモフラージュ」)
//!   Water Sign "Kappa's Pororoca" (水符「河童のポロロッカ」)
//!   Kappa "Spin the Cephalic Plate" (河童「スピン・ザ・セファリックプレート」)
//!   Water Sign "Kappa's Great Illusory Waterfall" (水符「河童の幻想大瀑布」)
//!
//! Faithful Visuals (verified from THBWiki MoF official portrait `mof_0.png` & gameplay
//! screenshots `st3_1.jpg`, `st3_4.jpg`, `st3_5.png`, `st3_3.png`):
//!   - Nitori Kawashiro sprite (`boss_nitori`: vibrant emerald-green peaked cap with white wavy
//!     emblem, sky-blue wavy twintails with red ties & azure eyes, frilly white collar over sky-blue
//!     work dress with criss-crossed black backpack harness straps & gleaming golden chest key,
//!     flared pocket-ringed skirt, giant dark forest-green backpack, tall brown cattail reed in her
//!     left hand & emerald water-grass in her right hand) + 4 orbiting Hydro-Gear Orbs
//!     (`kappa_water_orb`).
//!   - Phase 0 (HP 100% -> 75% — 光学「オプティカルカモフラージュ」 Optical Camouflage, `st3_1.jpg`):
//!     * Twin sweeping cobalt-blue crossing rice/needle laser curtains (`RiceBlue`, `KnifeBlue`)
//!       interlacing in crisp X-beams across the lower screen, paired with rotating crimson-white
//!       cloaking rings (`ScaleRed`, `CardRed`) unfurling around Nitori!
//!   - Phase 1 (HP 75% -> 50% — 水符「河童のポロロッカ」 Kappa's Pororoca, `st3_4.jpg`):
//!     * Surging river tidal-bore waves of glowing azure-white bubbles (`OrbBlue`, `OrbFrost`,
//!       `OrbCyan`, tag 250) rolling downward with buoyant lateral tide sway!
//!   - Phase 2 (HP 50% -> 25% — 河童「スピン・ザ・セファリックプレート」 Spin the Cephalic Plate, `st3_5.png`):
//!     * Iconic huge expanding off-center concentric emerald spinning kappa-plate rings (`RiceGreen`,
//!       `ScaleGreen`, tag 251) paired with a focused cascading stream of cyan water pellets
//!       (`OrbCyan`, `PelletCyan`) aimed down the center lane!
//!   - Phase 3 (HP 25% -> 0% — 水符「河童の幻想大瀑布」 Kappa's Great Illusory Waterfall, `st3_3.png`):
//!     * A dazzling horizontal white-cyan foaming waterfall crest erupting across Nitori's elevation
//!       (`OrbFrost`, `OrbCyan`, `OrbBlue`, tag 252) that accelerates downward under gravity into a
//!       thundering full-screen illusory waterfall!

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_TIDE_SWAY: u8 = 250;
const TAG_PLATE_RING: u8 = 251;
const TAG_WATERFALL: u8 = 252;
const TAG_CLOAK_ARC: u8 = 253;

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
    // Frame 1: deploy 4 orbiting Kappa Hydro-Gear Water Orbs (`kappa_water_orb`)!
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 150.0);
        for k in 0..4 {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_2;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 86.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 86.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.kappa_water_orb.clone()),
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
    //   0 (100%->75%): 光学「オプティカルカモフラージュ」 (Optical Camouflage)
    //   1 (75%->50%):  水符「河童のポロロッカ」 (Kappa's Pororoca)
    //   2 (50%->25%):  河童「スピン・ザ・セファリックプレート」 (Spin the Cephalic Plate)
    //   3 (25%->0%):   水符「河童の幻想大瀑布」 (Kappa's Great Illusory Waterfall)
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
        state.screen_shake = state.screen_shake.max(4.6);
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 270.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 36, 215.0, 30);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame hydro-kinematics (tags 250..=253)
    for (_, _, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_TIDE_SWAY => {
                // River Pororoca buoyant wave sway + gentle downward surge
                if eb.age >= 6 && eb.age < 150 {
                    let sway = ((eb.age as f32) * 0.065).cos() * 1.45;
                    eb.vel.x += sway;
                    eb.vel.y -= 1.35 * sp;
                }
            }
            TAG_PLATE_RING => {
                // Expanding spinning emerald cephalic-plate swirl
                if eb.age >= 10 && eb.age < 90 {
                    let turn = 0.0085_f32;
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.004;
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            TAG_WATERFALL => {
                // Great Illusory Waterfall crest: brief foam hang-time, then roaring gravity cascade!
                if eb.age >= 14 && eb.age < 130 {
                    eb.vel.x *= 0.985;
                    eb.vel.y = (eb.vel.y - 3.6 * sp).max(-255.0 * sp);
                }
            }
            TAG_CLOAK_ARC => {
                if eb.age >= 8 && eb.age < 52 {
                    let sign: f32 = if eb.stored_vel.x >= 0.0 { 1.0 } else { -1.0 };
                    let turn = sign * 0.014;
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

    // Playful agile kappa river-sprint choreography
    state.boss_target = match phase {
        0 => Vec2::new(
            (state.frame as f32 * 0.020).sin() * 94.0,
            156.0 + (state.frame as f32 * 0.030).cos() * 16.0,
        ),
        1 => Vec2::new(
            (state.frame as f32 * 0.016).sin() * 82.0,
            152.0 + (state.frame as f32 * 0.024).sin() * 14.0,
        ),
        2 => Vec2::new(
            (state.frame as f32 * 0.013).sin() * 64.0,
            158.0 + (state.frame as f32 * 0.020).cos() * 12.0,
        ),
        _ => Vec2::new(
            (state.frame as f32 * 0.015).sin() * 72.0,
            154.0 + (state.frame as f32 * 0.022).cos() * 10.0,
        ),
    };

    match phase {
        // =========================================================================
        // PHASE 0: 光学「オプティカルカモフラージュ」 (Optical Camouflage — st3_1.jpg)
        // Crossing diagonal cobalt-blue rice-bullet laser streams + crimson-white
        // rotating cloaking shell rings around Nitori!
        // =========================================================================
        0 => {
            state.overlay_tint = Color::srgba(0.05, 0.16, 0.28, 0.16);
            let laser_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 38,
                Difficulty::Lunatic => 30,
            };

            // Crossing cobalt-blue rice-stream ribbons across the lower arena (exact st3_1.jpg!)
            if age % laser_cadence == 10 {
                let wave = age / laser_cadence;
                let cols: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 7,
                };
                for c in 0..cols {
                    let frac = (c as f32 + 0.5) / (cols as f32);
                    let x = -205.0 + frac * 410.0;
                    let tilt = if (c + wave as usize) % 2 == 0 { 0.24_f32 } else { -0.24_f32 };
                    let a = -FRAC_PI_2 + tilt;
                    let dir = Vec2::new(a.cos(), a.sin());
                    for s in 0..5 {
                        let kind = if s == 0 {
                            BulletKind::KnifeBlue
                        } else {
                            BulletKind::RiceBlue
                        };
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            Vec2::new(x, 225.0) - dir * ((s as f32) * 14.0),
                            dir * (186.0 * sp),
                            0,
                        );
                    }
                }
            }

            // Crimson & cobalt cloaking petals arcing around Nitori
            let ring_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 30,
                Difficulty::Lunatic => 24,
            };
            if age % ring_cadence == 18 {
                let wave = age / ring_cadence;
                let ways: usize = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 22,
                };
                for k in 0..ways {
                    let a = (k as f32 / ways as f32) * TAU + (wave as f32) * 0.25;
                    let kind = if k % 2 == 0 {
                        BulletKind::ScaleRed
                    } else {
                        BulletKind::RiceBlue
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 16.0,
                        Vec2::new(a.cos(), a.sin()) * (114.0 * sp),
                        TAG_CLOAK_ARC,
                    );
                }
            }
        }

        // =========================================================================
        // PHASE 1: 水符「河童のポロロッカ」 (Kappa's Pororoca — st3_4.jpg)
        // Surging river tidal-bore cascades of glowing azure & frost water orbs!
        // =========================================================================
        1 => {
            state.overlay_tint = Color::srgba(0.04, 0.18, 0.32, 0.18);
            let surge_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 16,
                Difficulty::Hard => 13,
                Difficulty::Lunatic => 10,
            };

            if age % surge_cadence == 0 {
                let step_i = age / surge_cadence;
                let ways: usize = match state.difficulty {
                    Difficulty::Normal => 9,
                    Difficulty::Hard => 11,
                    Difficulty::Lunatic => 14,
                };
                for k in 0..ways {
                    let spread = -1.35 + (k as f32 / (ways as f32 - 1.0)) * 2.70;
                    let a = -FRAC_PI_2 + spread + ((step_i as f32) * 0.37).sin() * 0.16;
                    let kind = match (k + step_i as usize) % 3 {
                        0 => BulletKind::OrbBlue,
                        1 => BulletKind::OrbFrost,
                        _ => BulletKind::OrbCyan,
                    };
                    let spd = (92.0 + ((k % 3) as f32) * 24.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 18.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        TAG_TIDE_SWAY,
                    );
                }
            }

            // Secondary high-crest azure splash from side riverbanks
            if age % 64 == 24 {
                let side = if (age / 64) % 2 == 0 { -1.0_f32 } else { 1.0_f32 };
                let bank = Vec2::new(side * 165.0, 210.0);
                let n_orb: usize = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 12,
                };
                for k in 0..n_orb {
                    let a = (k as f32 / n_orb as f32) * TAU;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbBlue,
                        bank,
                        Vec2::new(a.cos(), a.sin()) * (102.0 * sp),
                        TAG_TIDE_SWAY,
                    );
                }
            }
        }

        // =========================================================================
        // PHASE 2: 河童「スピン・ザ・セファリックプレート」 (Spin the Cephalic Plate — st3_5.png)
        // Huge expanding concentric emerald kappa-plate rings + focused cyan bubble stream!
        // =========================================================================
        2 => {
            state.overlay_tint = Color::srgba(0.04, 0.24, 0.18, 0.18);

            // Iconic expanding concentric emerald-green kappa-plate rings!
            let plate_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 28,
            };
            if age % plate_cadence == 6 {
                let wave = age / plate_cadence;
                let ways: usize = match state.difficulty {
                    Difficulty::Normal => 26,
                    Difficulty::Hard => 32,
                    Difficulty::Lunatic => 38,
                };
                let off_ang = (wave as f32) * 1.15;
                let center = boss_pos + Vec2::new(off_ang.cos() * 26.0, off_ang.sin() * 14.0);
                for k in 0..ways {
                    let a = (k as f32 / ways as f32) * TAU + (wave as f32) * 0.13;
                    let kind = if k % 2 == 0 {
                        BulletKind::RiceGreen
                    } else {
                        BulletKind::ScaleGreen
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        center + Vec2::new(a.cos(), a.sin()) * 14.0,
                        Vec2::new(a.cos(), a.sin()) * (112.0 * sp),
                        TAG_PLATE_RING,
                    );
                }
            }

            // Focused shimmering cyan water-bubble stream aimed toward the player (exact st3_5.png!)
            let stream_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 9,
                Difficulty::Hard => 7,
                Difficulty::Lunatic => 6,
            };
            if age % stream_cadence == 0 {
                let d_p = player_pos - boss_pos;
                let aim = d_p.y.atan2(d_p.x);
                let jitter = ((age as f32) * 0.31).sin() * 0.11;
                let a = aim + jitter;
                let kind = if (age / stream_cadence) % 2 == 0 {
                    BulletKind::OrbCyan
                } else {
                    BulletKind::PelletCyan
                };
                spawn_enemy_bullet(
                    commands,
                    assets,
                    kind,
                    boss_pos + Vec2::new(a.cos(), a.sin()) * 14.0,
                    Vec2::new(a.cos(), a.sin()) * (162.0 * sp),
                    0,
                );
            }
        }

        // =========================================================================
        // PHASE 3: 水符「河童の幻想大瀑布」 (Kappa's Great Illusory Waterfall — st3_3.png)
        // Blinding horizontal foaming waterfall crest bursting across the upper arena
        // and accelerating downward into a full-screen shimmering waterfall!
        // =========================================================================
        _ => {
            state.overlay_tint = Color::srgba(0.06, 0.22, 0.36, 0.22);

            // Horizontal white-cyan foaming waterfall crest line across the screen!
            let crest_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 18,
                Difficulty::Lunatic => 14,
            };
            if age % crest_cadence == 4 {
                let wave = age / crest_cadence;
                let drops: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 15,
                    Difficulty::Lunatic => 18,
                };
                let phase_shift = ((wave as f32) * 0.73).sin() * 16.0;
                for k in 0..drops {
                    let frac = (k as f32 + 0.5) / (drops as f32);
                    let x = (-218.0 + frac * 436.0 + phase_shift).clamp(-220.0, 220.0);
                    let y = boss_pos.y - 6.0 + ((k as f32) * 0.9 + (wave as f32)).sin() * 12.0;
                    let kind = match (k + wave as usize) % 3 {
                        0 => BulletKind::OrbFrost,
                        1 => BulletKind::OrbCyan,
                        _ => BulletKind::OrbBlue,
                    };
                    let vx = ((k as f32) * 1.7 + (wave as f32)).cos() * 28.0 * sp;
                    let vy = (24.0 - ((k % 3) as f32) * 16.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        Vec2::new(x, y),
                        Vec2::new(vx, vy),
                        TAG_WATERFALL,
                    );
                }
            }

            // Spraying emerald-cyan hydro mist rings from Nitori
            let mist_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 60,
                Difficulty::Hard => 48,
                Difficulty::Lunatic => 38,
            };
            if age % mist_cadence == 20 {
                let wave = age / mist_cadence;
                let ways: usize = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 22,
                };
                for k in 0..ways {
                    let a = (k as f32 / ways as f32) * TAU + (wave as f32) * 0.19;
                    let kind = if k % 2 == 0 {
                        BulletKind::RiceCyan
                    } else {
                        BulletKind::ScaleGreen
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 18.0,
                        Vec2::new(a.cos(), a.sin()) * (126.0 * sp),
                        0,
                    );
                }
            }
        }
    }
}
