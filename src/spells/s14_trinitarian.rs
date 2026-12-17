//! #14 (2026-12-17) — 「三位一体狂想曲 · 三界交响 ~ Trinitarian Rhapsody · Tri-World Symphony」
//!
//! Original Reference:
//!   Touhou 15: Legacy of Lunatic Kingdom (东方绀珠传) Stage Extra Final — Hecatia Lapislazuli
//!   "Trinitarian Rhapsody" (「トリニタリアンラプソディ」)
//!
//! Faithful LoLK Extra Final 3-Movement Architecture (tri_1..3.png) + LuaSTG Weekly Remix:
//!   Three sequential color movements mirroring Hecatia's Blue / Emerald / Crimson trinity:
//!     1. Movement I — Blue / Earth (100% -> 67% HP, tri_1.png):
//!        Giant tightly-packed circular portals of StarBlue bloom symmetrically from quadrant
//!        anchors, overlapping into cosmic blue-star rings with crisp open circular chambers
//!        and drifting starlight dust.
//!     2. Movement II — Emerald / Life (67% -> 33% HP, tri_2.png):
//!        Twin orbiting emerald vortex emitters sweep roaring multi-arm curved StarGreen
//!        galaxy spirals across the playfield with periodic OrbGreen pulse rings.
//!     3. Movement III — Crimson / Otherworld (33% -> 0% HP, tri_3.png):
//!        Violent crimson planetary bursts (BigOrbRed core + 3-tier staggered OrbRed radial
//!        clusters) erupt around the arena flanks, sculpting shifting high-tension lanes.
//!   LuaSTG Weekly Remix ("三界交响 ~ Tri-World Symphony"):
//!     - Below 15% HP (or final 12s), Hecatia invokes full Trinity Resonance: every 3rd
//!       crimson detonation is answered by a compact Blue Star-Ring echo from the opposite
//!       flank and a sweeping Emerald Star ribbon from Hecatia, uniting all three worlds.

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

fn safe_anchor(anchor: Vec2, player_pos: Vec2, min_dist: f32) -> Vec2 {
    if anchor.distance_squared(player_pos) < min_dist * min_dist {
        Vec2::new(anchor.x, (anchor.y + 150.0).min(210.0))
    } else {
        anchor
    }
}

/// Spawns one giant tightly-packed circular StarBlue portal ring (tri_1.png).
fn spawn_blue_star_ring(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    origin: Vec2,
    count: usize,
    phase: f32,
    expand_spd: f32,
    drift: Vec2,
) {
    let r0 = 14.0_f32;
    for k in 0..count {
        let a = phase + (k as f32 / count as f32) * TAU;
        let dir = Vec2::new(a.cos(), a.sin());
        spawn_enemy_bullet(
            commands,
            assets,
            BulletKind::StarBlue,
            origin + dir * r0,
            dir * expand_spd + drift,
            160,
        );
    }
}

/// Spawns one violent crimson planetary cluster detonation (tri_3.png).
fn spawn_crimson_cluster(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    rng: &mut crate::engine::Rng64,
    origin: Vec2,
    ring_count: usize,
    base_spd: f32,
    phase: f32,
) {
    // 3 staggered speed tiers create the organic, boiling crimson planetary burst in tri_3.png
    let tiers: [(f32, f32); 3] = [(1.26, 0.0), (0.96, 0.34), (0.72, 0.68)];
    for &(mul, p_off) in &tiers {
        for k in 0..ring_count {
            let jitter = rng.range(-0.045, 0.045);
            let a = phase + p_off + (k as f32 / ring_count as f32) * TAU + jitter;
            let spd = base_spd * mul * rng.range(0.94, 1.06);
            let dir = Vec2::new(a.cos(), a.sin());
            spawn_enemy_bullet(
                commands,
                assets,
                BulletKind::OrbRed,
                origin + dir * 10.0,
                dir * spd,
                0,
            );
        }
    }
    // Single iconic crimson planetary core orb drifting gently toward center
    let to_center = (Vec2::new(0.0, -40.0) - origin).normalize_or_zero();
    spawn_enemy_bullet(
        commands,
        assets,
        BulletKind::BigOrbRed,
        origin,
        to_center * (base_spd * 0.56),
        0,
    );
}

pub fn step(
    commands: &mut Commands,
    state: &mut PracticeState,
    assets: &DanmakuAssets,
    player_pos: Vec2,
    boss_pos: Vec2,
    _e_bullets: &mut Query<
        (Entity, &mut Transform, &mut EnemyBullet, &mut Mesh2d),
        (Without<Player>, Without<Boss>, Without<PlayerBullet>, Without<BombOrb>),
    >,
) {
    state.time_frozen = false;
    state.rewind_active = false;

    let sp = state.difficulty.bullet_speed();

    if state.spell_phase_age < 24 {
        state.boss_target = Vec2::new(0.0, 174.0);
        state.clock_angle_min = 0.0;
        state.clock_angle_hour = 0.0;
        return;
    }

    let hp_ratio = (state.boss_hp / state.boss_max_hp.max(1.0)).clamp(0.0, 1.0);

    // 3 Movements mirroring Hecatia's Blue / Emerald / Crimson Trinity (tri_1..3.png)
    let movement: u32 = if hp_ratio <= 0.34 || state.timer <= 22.0 {
        2
    } else if hp_ratio <= 0.67 || state.timer <= 44.0 {
        1
    } else {
        0
    };
    let stage = movement.max(state.cycle_idx);

    if stage > state.cycle_idx {
        state.cycle_idx = stage;
        state.clock_angle_min = 0.0;
        state.clock_angle_hour = 0.0;
        state.sfx_mask |= SFX_TIME_STOP;
        state.screen_shake = 8.5;
        state.overlay_tint = match stage {
            1 => Color::srgba(0.18, 1.25, 0.52, 0.34),
            _ => Color::srgba(1.30, 0.18, 0.24, 0.38),
        };
        spawn_shockwave(commands, assets, boss_pos, 350.0, 32);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 30, 230.0, 26);
    }

    let mt = state.clock_angle_min as u32;
    state.clock_angle_min += 1.0;

    // Gentle floating goddess motion
    let sway_x = (mt as f32 * 0.016).sin() * 54.0;
    state.boss_target = Vec2::new(sway_x, 174.0 + (mt as f32 * 0.025).cos() * 14.0);

    match stage {
        // =====================================================================
        // MOVEMENT I — Blue / Earth: Giant Interlocking StarBlue Portals (tri_1.png)
        // =====================================================================
        0 => {
            let cadence: u32 = match state.difficulty {
                Difficulty::Normal => 74,
                Difficulty::Hard => 60,
                Difficulty::Lunatic => 50,
            };
            let star_count: usize = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 44,
                Difficulty::Lunatic => 52,
            };

            if mt % cadence == 0 {
                let beat = mt / cadence;
                let phase = (beat as f32) * 0.23;
                let expand_spd = 96.0 * sp;
                let drift = Vec2::new(0.0, -24.0 * sp);

                // Alternate upper pair and mid-lower flanking pair to weave tri_1.png interlocking rings!
                let anchors: [Vec2; 2] = if beat % 2 == 0 {
                    [Vec2::new(-148.0, 175.0), Vec2::new(148.0, 175.0)]
                } else {
                    [Vec2::new(-152.0, -45.0), Vec2::new(152.0, -45.0)]
                };

                for &raw_a in &anchors {
                    let a = safe_anchor(raw_a, player_pos, 84.0);
                    spawn_blue_star_ring(commands, assets, a, star_count, phase, expand_spd, drift);
                    spawn_shockwave(commands, assets, a, 165.0, 18);
                }

                // Subtle aimed blue starlight sparkles drifting through open chambers
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                for k in -2..=2 {
                    let ang = aim + (k as f32) * 0.28;
                    let dir = Vec2::new(ang.cos(), ang.sin());
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::StarBlue,
                        boss_pos + dir * 12.0,
                        dir * (108.0 * sp),
                        0,
                    );
                }

                state.sfx_mask |= SFX_REWIND;
                spawn_particles(commands, assets, &mut state.rng, boss_pos, 10, 155.0, 16);
            }
        }

        // =====================================================================
        // MOVEMENT II — Emerald / Life: Roaring StarGreen Galaxy Vortex (tri_2.png)
        // =====================================================================
        1 => {
            let fire_int: u32 = match state.difficulty {
                Difficulty::Normal => 11,
                Difficulty::Hard => 9,
                Difficulty::Lunatic => 7,
            };
            let arms: usize = match state.difficulty {
                Difficulty::Normal => 5,
                Difficulty::Hard => 6,
                Difficulty::Lunatic => 7,
            };

            if mt % fire_int == 0 {
                let ft = mt as f32;
                // Orbiting emerald vortex emitter sweeping upper-mid arena (safely above y = 25)
                let vx = (ft * 0.022).sin() * 145.0;
                let vy = 105.0 + (ft * 0.044).cos() * 72.0;
                let vortex = safe_anchor(Vec2::new(vx, vy), player_pos, 85.0);

                // Sweeping curved angular whip produces tri_2.png roaring green star ribbons!
                let spin = state.clock_angle_hour;
                let whip = 0.24 + 0.16 * (ft * 0.038).sin();
                state.clock_angle_hour += whip;

                let spd = (128.0 + 26.0 * (ft * 0.05).cos()) * sp;
                for k in 0..arms {
                    let a = spin + (k as f32 / arms as f32) * TAU;
                    let dir = Vec2::new(a.cos(), a.sin());
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::StarGreen,
                        vortex + dir * 10.0,
                        dir * spd,
                        0,
                    );
                }

                // Counter-rotating secondary emerald shimmer from Hecatia every 3rd beat
                if (mt / fire_int) % 3 == 0 {
                    let c_arms = arms.saturating_sub(1).max(4);
                    for k in 0..c_arms {
                        let a = -spin * 0.85 + (k as f32 / c_arms as f32) * TAU;
                        let dir = Vec2::new(a.cos(), a.sin());
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            BulletKind::OrbGreen,
                            boss_pos + dir * 12.0,
                            dir * (102.0 * sp),
                            0,
                        );
                    }
                    state.sfx_mask |= SFX_REWIND;
                }
            }

            if mt % 64 == 0 {
                let vx = (mt as f32 * 0.022).sin() * 145.0;
                let vy = 105.0 + (mt as f32 * 0.044).cos() * 72.0;
                spawn_shockwave(commands, assets, Vec2::new(vx, vy), 185.0, 20);
            }
        }

        // =====================================================================
        // MOVEMENT III — Crimson / Otherworld + Tri-World Symphony Climax (tri_3.png)
        // =====================================================================
        _ => {
            let is_symphony = hp_ratio <= 0.15 || state.timer <= 12.0;
            let cadence: u32 = match state.difficulty {
                Difficulty::Normal => {
                    if is_symphony { 46 } else { 54 }
                }
                Difficulty::Hard => {
                    if is_symphony { 38 } else { 44 }
                }
                Difficulty::Lunatic => {
                    if is_symphony { 32 } else { 38 }
                }
            };
            let cluster_n: usize = match state.difficulty {
                Difficulty::Normal => 12,
                Difficulty::Hard => 15,
                Difficulty::Lunatic => 18,
            };

            if mt % cadence == 0 {
                let beat = mt / cadence;
                let flank_anchors: [Vec2; 5] = [
                    Vec2::new(-168.0, 180.0),
                    Vec2::new(168.0, 180.0),
                    Vec2::new(-178.0, -15.0),
                    Vec2::new(178.0, -15.0),
                    Vec2::new(0.0, 192.0),
                ];
                let raw_a = flank_anchors[(beat as usize) % flank_anchors.len()];
                let a = safe_anchor(raw_a, player_pos, 92.0);
                let phase = (beat as f32) * 0.41;

                spawn_crimson_cluster(
                    commands,
                    assets,
                    &mut state.rng,
                    a,
                    cluster_n,
                    122.0 * sp,
                    phase,
                );
                spawn_shockwave(commands, assets, a, 210.0, 22);
                spawn_particles(commands, assets, &mut state.rng, a, 16, 185.0, 18);
                state.sfx_mask |= SFX_TIME_RESUME;
                state.screen_shake = 4.2;

                // LuaSTG Weekly Finale Twist — Tri-World Symphony (Blue + Emerald + Crimson!)
                if is_symphony && beat % 3 == 2 {
                    // Blue Star-Ring echo from opposite flank
                    let blue_pos = safe_anchor(Vec2::new(-raw_a.x * 0.85, 165.0), player_pos, 86.0);
                    spawn_blue_star_ring(
                        commands,
                        assets,
                        blue_pos,
                        28,
                        phase + 0.2,
                        102.0 * sp,
                        Vec2::new(0.0, -20.0 * sp),
                    );
                    // Sweeping Emerald Star ribbon from Hecatia
                    let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                    for k in -3..=3 {
                        let ang = aim + (k as f32) * 0.22;
                        let dir = Vec2::new(ang.cos(), ang.sin());
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            BulletKind::StarGreen,
                            boss_pos + dir * 14.0,
                            dir * (132.0 * sp),
                            0,
                        );
                    }
                    spawn_shockwave(commands, assets, boss_pos, 260.0, 24);
                }
            }
        }
    }
}
