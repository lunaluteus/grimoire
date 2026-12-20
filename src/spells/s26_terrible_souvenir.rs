//! #26 (2026-12-20) — 想起「恐怖回忆 · 波与粒之界线 · 二重黑死蝶 · 水银之毒 ~ Terrible Souvenir」
//!
//! Original Reference:
//!   Touhou 11: Subterranean Animism (东方地灵殿) Stage 4 Boss — Satori Komeiji (古明地觉)
//!   Recollection "Terrible Souvenir" / "Terrifying Hypnotism" (想起「テリブルスーヴニール」 / 「恐怖催眠術」)
//!   Recollection "Boundary of Wave and Particle" (想起「波と粒の境界」)
//!   Recollection "Double Black Death Butterfly" (想起「二重黒死蝶」)
//!   Recollection "Mercury Poison" (想起「マーキュリーポイズン」)
//!
//! Faithful SA Stage 4 Visuals (verified from THBWiki Stage 4 official screenshots):
//!   - Satori Komeiji sprite (`boss_satori`: wavy lavender bob, golden heart clip, pale blue
//!     blouse, rose skirt, crimson Third Eye & looping optic cords) + 4 orbiting `third_eye_orb`
//!     familiars.
//!   - Phase 1 (HP 100% -> 75% — 想起「テリブルスーヴニール」 / 「恐怖催眠術」):
//!     * Radiating crimson hypnosis laser spokes (`spawn_laser`, `is_cyan = false`) paired with
//!       spoke-aligned streams of golden-yellow orbs (`OrbYellow`) and sweeping crescent arcs of
//!       giant white-rimmed violet-magenta memory bubbles (`BigOrbViolet`, tag 250).
//!   - Phase 2 (HP 75% -> 50% — 想起「波と粒の境界」):
//!     * Iconic wave-particle moiré interference: symmetric streams of rose-white rice petals
//!       (`RiceRed` + `RiceWhite`) emitted with smoothly accelerating angular velocity
//!       `θ(t)` creating simultaneous radial particle spokes and counter-curving spiral waves.
//!   - Phase 3 (HP 50% -> 25% — 想起「二重黒死蝶」):
//!     * Counter-rotating twin butterfly spirals: cobalt `ButterflyBlue` curving clockwise (tag 251)
//!       interlaced with crimson `ButterflyRed` curving counter-clockwise (tag 252) plus violet
//!       `ButterflyPurple` accent coronas.
//!   - Phase 4 (HP 25% -> 0% — 想起「マーキュリーポイズン」):
//!     * Concentric golden-yellow (`OrbYellow`, tag 253) and electric-cyan (`OrbCyan`, tag 254)
//!       mercury rings twisting in opposite chiralities, framed by crimson Third-Eye laser crosses
//!       and mid-arena `BigOrbViolet` recollection blossoms (tag 255).

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState, HALF_H, HALF_W,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

const TAG_SOUVENIR_BUBBLE: u8 = 250;
const TAG_BUTTERFLY_CW: u8 = 251;
const TAG_BUTTERFLY_CCW: u8 = 252;
const TAG_MERCURY_GOLD: u8 = 253;
const TAG_MERCURY_CYAN: u8 = 254;
const TAG_MEMORY_BLOOM: u8 = 255;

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
    // Frame 1: deploy 4 orbiting crimson Third Eye familiars around Satori
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 128.0);
        for k in 0..4 {
            let ang: f32 = (k as f32 / 4.0) * TAU + std::f32::consts::FRAC_PI_4;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 62.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 62.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.third_eye_orb.clone()),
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
    //   0 (100%->75%): 想起「テリブルスーヴニール」 (Terrible Souvenir / Terrifying Hypnotism)
    //   1 (75%->50%):  想起「波と粒の境界」 (Boundary of Wave and Particle)
    //   2 (50%->25%):  想起「二重黒死蝶」 (Double Black Death Butterfly)
    //   3 (25%->0%):   想起「マーキュリーポイズン」 (Mercury Poison)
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
            1 => Color::srgba(0.88, 0.24, 0.68, 0.24),
            2 => Color::srgba(0.28, 0.42, 0.96, 0.24),
            _ => Color::srgba(0.22, 0.82, 0.92, 0.24),
        };
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 320.0, 28);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 28, 210.0, 28);
        for (ent, _, _, _) in e_bullets.iter() {
            commands.entity(ent).despawn();
        }
    }

    state.clock_angle_min += 0.022;
    let pf = state.spell_phase_age;

    match phase {
        // =====================================================================
        // PHASE 1: 想起「テリブルスーヴニール」 / 「恐怖催眠術」
        // =====================================================================
        0 => {
            let t: f32 = pf as f32 * 0.012;
            state.boss_target = Vec2::new(t.sin() * 42.0, 128.0 + (t * 2.0).cos() * 14.0);

            // 1. Radiating hypnosis spokes of golden-yellow orbs (01_terrible_souvenir.jpg!)
            let spoke_period: u32 = match state.difficulty {
                Difficulty::Normal => 20,
                Difficulty::Hard => 16,
                Difficulty::Lunatic => 13,
            };
            if pf >= 14 && pf % spoke_period == 0 {
                let tick: f32 = (pf / spoke_period) as f32;
                let n_spokes: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 15,
                    Difficulty::Lunatic => 18,
                };
                let rot: f32 = tick * 0.095 + (tick * 0.24).sin() * 0.16;
                for k in 0..n_spokes {
                    let a: f32 = (k as f32 / n_spokes as f32) * TAU + rot;
                    let vel = Vec2::new(a.cos(), a.sin()) * (114.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::OrbYellow, boss_pos, vel, 0);
                }
            }

            // 2. Periodic thin crimson hypnosis laser rays radiating around Satori
            let laser_period: u32 = match state.difficulty {
                Difficulty::Normal => 118,
                Difficulty::Hard => 100,
                Difficulty::Lunatic => 86,
            };
            if pf >= 42 && pf % laser_period == 42 {
                let wave: f32 = (pf / laser_period) as f32;
                let n_rays: usize = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let base_a: f32 = wave * 0.43;
                let sweep: f32 = if (pf / laser_period) % 2 == 0 { 0.0022 } else { -0.0022 };
                for k in 0..n_rays {
                    let a: f32 = (k as f32 / n_rays as f32) * TAU + base_a;
                    spawn_laser(
                        commands,
                        assets,
                        boss_pos,
                        a,
                        sweep,
                        46,
                        560.0,
                        2.3,
                        50,
                        42,
                        18,
                        false,
                    );
                }
                spawn_shockwave(commands, assets, boss_pos, 180.0, 22);
            }

            // 3. Sweeping crescent arc of giant white-rimmed violet-magenta bubbles (01_terrible_souvenir.jpg!)
            let arc_period: u32 = match state.difficulty {
                Difficulty::Normal => 88,
                Difficulty::Hard => 74,
                Difficulty::Lunatic => 62,
            };
            let phase_in_arc = pf % arc_period;
            if pf >= 24 && phase_in_arc < 36 && phase_in_arc % 6 == 0 {
                let idx: f32 = (phase_in_arc / 6) as f32;
                let dir_sign: f32 = if (pf / arc_period) % 2 == 0 { 1.0 } else { -1.0 };
                let aim: f32 = (player_pos - boss_pos).y.atan2(player_pos.x - boss_pos.x);
                let a: f32 = aim + dir_sign * (-0.95 + idx * 0.34);
                let origin = boss_pos + Vec2::new(a.cos(), a.sin()) * 34.0;
                if origin.distance(player_pos) > 74.0 {
                    let vel = Vec2::new(a.cos(), a.sin()) * ((88.0 + idx * 6.0) * sp);
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::BigOrbViolet,
                        origin,
                        vel,
                        TAG_SOUVENIR_BUBBLE,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 2: 想起「波と粒の境界」 (Boundary of Wave and Particle)
        // =====================================================================
        1 => {
            state.boss_target = Vec2::new(0.0, 114.0);

            // Iconic hypnotic wave-particle moiré! (03_wave_particle.jpg)
            let wp_period: u32 = match state.difficulty {
                Difficulty::Normal => 7,
                Difficulty::Hard => 6,
                Difficulty::Lunatic => 5,
            };
            if pf >= 12 && pf % wp_period == 0 {
                let tf: f32 = pf as f32;
                let n_arms: usize = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 12,
                };
                // Smoothly accelerating-then-reversing angular phase (classic ZUN formula!)
                let spin: f32 = 0.00135 * tf * tf + 2.4 * (tf * 0.014).sin();
                let spd: f32 = 124.0 * sp;
                for k in 0..n_arms {
                    let a: f32 = (k as f32 / n_arms as f32) * TAU + spin;
                    let kind = if (pf / wp_period) % 2 == 0 {
                        BulletKind::RiceRed
                    } else {
                        BulletKind::RiceWhite
                    };
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
            }

            // Delicate amethyst-violet pulse ring every 84 frames to punctuate the wave crests
            if pf >= 44 && pf % 84 == 44 {
                let n_orb: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                let rot: f32 = pf as f32 * 0.03;
                for k in 0..n_orb {
                    let a: f32 = (k as f32 / n_orb as f32) * TAU + rot;
                    let vel = Vec2::new(a.cos(), a.sin()) * (96.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::OrbViolet, boss_pos, vel, 0);
                }
            }
        }

        // =====================================================================
        // PHASE 3: 想起「二重黒死蝶」 (Double Black Death Butterfly)
        // =====================================================================
        2 => {
            let t: f32 = pf as f32 * 0.015;
            state.boss_target = Vec2::new(t.sin() * 68.0, 134.0 + (t * 2.0).cos() * 18.0);

            // 1. Interlocking counter-rotating blue & crimson butterfly spirals (04_double_butterfly.jpg!)
            let bf_period: u32 = match state.difficulty {
                Difficulty::Normal => 13,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 9,
            };
            if pf >= 14 && pf % bf_period == 0 {
                let tick: f32 = (pf / bf_period) as f32;
                let n_arms: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 7,
                };
                let rot_cw: f32 = tick * 0.24;
                let rot_ccw: f32 = -tick * 0.21 + 0.35;
                for k in 0..n_arms {
                    let a1: f32 = (k as f32 / n_arms as f32) * TAU + rot_cw;
                    let v1 = Vec2::new(a1.cos(), a1.sin()) * (108.0 * sp);
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::ButterflyBlue,
                        boss_pos,
                        v1,
                        TAG_BUTTERFLY_CW,
                    );

                    if (pf / bf_period) % 2 == 0 {
                        let a2: f32 = (k as f32 / n_arms as f32) * TAU + rot_ccw;
                        let v2 = Vec2::new(a2.cos(), a2.sin()) * (120.0 * sp);
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            BulletKind::ButterflyRed,
                            boss_pos,
                            v2,
                            TAG_BUTTERFLY_CCW,
                        );
                    }
                }
            }

            // 2. Periodic purple butterfly coronas expanding from Satori
            let cor_period: u32 = match state.difficulty {
                Difficulty::Normal => 76,
                Difficulty::Hard => 64,
                Difficulty::Lunatic => 54,
            };
            if pf >= 36 && pf % cor_period == 36 {
                let n_p: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                let aim: f32 = (player_pos - boss_pos).y.atan2(player_pos.x - boss_pos.x);
                for k in 0..n_p {
                    let a: f32 = aim + (k as f32 / n_p as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (132.0 * sp);
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::ButterflyPurple,
                        boss_pos,
                        vel,
                        0,
                    );
                }
                spawn_shockwave(commands, assets, boss_pos, 150.0, 20);
            }
        }

        // =====================================================================
        // PHASE 4: 想起「マーキュリーポイズン」 (Mercury Poison)
        // =====================================================================
        _ => {
            let t: f32 = pf as f32 * 0.013;
            state.boss_target = Vec2::new(t.sin() * 34.0, 124.0 + (t * 2.0).cos() * 14.0);

            // 1. Alternating concentric golden-yellow & electric-cyan mercury rings (05_mercury_poison.jpg!)
            let merc_period: u32 = match state.difficulty {
                Difficulty::Normal => 24,
                Difficulty::Hard => 20,
                Difficulty::Lunatic => 16,
            };
            if pf >= 14 && pf % merc_period == 0 {
                let tick = pf / merc_period;
                let is_gold = tick % 2 == 0;
                let n_ring: usize = match state.difficulty {
                    Difficulty::Normal => 18,
                    Difficulty::Hard => 22,
                    Difficulty::Lunatic => 26,
                };
                let rot: f32 = (tick as f32) * 0.17;
                let kind = if is_gold {
                    BulletKind::OrbYellow
                } else {
                    BulletKind::OrbCyan
                };
                let tag = if is_gold {
                    TAG_MERCURY_GOLD
                } else {
                    TAG_MERCURY_CYAN
                };
                let spd: f32 = (if is_gold { 114.0 } else { 126.0 }) * sp;
                for k in 0..n_ring {
                    let a: f32 = (k as f32 / n_ring as f32) * TAU + rot;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, tag);
                }
            }

            // 2. Hypnotic crimson Third-Eye laser crosses framing the mercury vortex
            let cross_period: u32 = match state.difficulty {
                Difficulty::Normal => 108,
                Difficulty::Hard => 92,
                Difficulty::Lunatic => 78,
            };
            if pf >= 46 && pf % cross_period == 46 {
                let aim: f32 = (player_pos - boss_pos).y.atan2(player_pos.x - boss_pos.x);
                let sweep: f32 = if (pf / cross_period) % 2 == 0 { 0.0026 } else { -0.0026 };
                for k in 0..4 {
                    let a: f32 = aim + 0.39 + (k as f32 / 4.0) * TAU;
                    spawn_laser(
                        commands,
                        assets,
                        boss_pos,
                        a,
                        sweep,
                        44,
                        560.0,
                        2.8,
                        48,
                        42,
                        16,
                        false,
                    );
                }
            }

            // 3. Recollection Catalyst Bubbles: descend and bloom at safe distance into violet petals
            let bloom_period: u32 = match state.difficulty {
                Difficulty::Normal => 112,
                Difficulty::Hard => 96,
                Difficulty::Lunatic => 82,
            };
            if pf >= 56 && pf % bloom_period == 56 {
                let n_b: usize = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                let aim: f32 = (player_pos - boss_pos).y.atan2(player_pos.x - boss_pos.x);
                for k in 0..n_b {
                    let off: f32 = (k as f32 - (n_b as f32 - 1.0) * 0.5) * 0.56;
                    let a: f32 = aim + off;
                    let vel = Vec2::new(a.cos(), a.sin()) * (102.0 * sp);
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::BigOrbViolet,
                        boss_pos,
                        vel,
                        TAG_MEMORY_BLOOM,
                    );
                }
            }
        }
    }

    // =========================================================================
    // Per-frame bullet kinematics for Satori's tagged patterns (tags 250..=255)
    // =========================================================================
    let mut blooms: Vec<(Vec2, f32)> = Vec::new();
    for (ent, tf, mut eb, _) in e_bullets.iter_mut() {
        if eb.frozen {
            continue;
        }
        match eb.tag {
            TAG_SOUVENIR_BUBBLE => {
                // Terrible Souvenir giant violet bubbles curve gracefully into a sweeping crescent
                if eb.age < 56 {
                    let rot: f32 = 0.011 * (1.0 - eb.age as f32 / 64.0);
                    let (c, s) = (rot.cos(), rot.sin());
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.004;
                }
            }
            TAG_BUTTERFLY_CW => {
                if eb.age < 74 {
                    let rot: f32 = -0.014 * (1.0 - eb.age as f32 / 84.0);
                    let (c, s) = (rot.cos(), rot.sin());
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.003;
                }
            }
            TAG_BUTTERFLY_CCW => {
                if eb.age < 74 {
                    let rot: f32 = 0.014 * (1.0 - eb.age as f32 / 84.0);
                    let (c, s) = (rot.cos(), rot.sin());
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.003;
                }
            }
            TAG_MERCURY_GOLD => {
                // Mercury Poison: gold rings curve clockwise
                if eb.age < 64 {
                    let rot: f32 = -0.0125 * (1.0 - eb.age as f32 / 72.0);
                    let (c, s) = (rot.cos(), rot.sin());
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            TAG_MERCURY_CYAN => {
                // Mercury Poison: cyan rings curve counter-clockwise!
                if eb.age < 64 {
                    let rot: f32 = 0.0125 * (1.0 - eb.age as f32 / 72.0);
                    let (c, s) = (rot.cos(), rot.sin());
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            TAG_MEMORY_BLOOM => {
                eb.vel *= 0.986;
                if eb.age == 66 {
                    let pos = tf.translation.truncate();
                    if pos.x.abs() < HALF_W - 18.0
                        && pos.y.abs() < HALF_H - 18.0
                        && pos.distance(player_pos) > 84.0
                    {
                        blooms.push((pos, eb.angle));
                    }
                    commands.entity(ent).despawn();
                }
            }
            _ => {}
        }
    }

    for (pos, base_a) in blooms {
        spawn_shockwave(commands, assets, pos, 56.0, 14);
        let petals: usize = match state.difficulty {
            Difficulty::Normal => 6,
            Difficulty::Hard => 8,
            Difficulty::Lunatic => 10,
        };
        for k in 0..petals {
            let a: f32 = base_a + (k as f32 / petals as f32) * TAU;
            let kind = if k % 2 == 0 {
                BulletKind::OrbViolet
            } else {
                BulletKind::RiceWhite
            };
            let vel = Vec2::new(a.cos(), a.sin()) * (112.0 * sp);
            spawn_enemy_bullet(commands, assets, kind, pos, vel, 0);
        }
    }
}
