//! #21 (2026-12-20) — 魔炮「银河 · 极限火花 · 最终极限火花 ~ Milky Way · Master Spark · Final Master Spark」
//!
//! Original Reference:
//!   Touhou 08: Imperishable Night (东方永夜抄) Stage 4B Boss & Last Spell — Marisa Kirisame
//!   Magic Sign "Milky Way" (魔符「ミルキーウェイ」)
//!   Love Sign "Master Spark" (恋符「マスタースパーク」) / Love Storm "Double Spark" (恋心「ダブルスパーク」)
//!   Magicannon "Final Master Spark" (魔炮「ファイナルマスタースパーク」)
//!
//! Faithful IN Stage 4B Visuals (verified from THBWiki milky_way_in.png,
//! master_spark_in.png, double_spark_in.png & final_master_spark_in.png) +
//! LuaSTG Weekly Remix ("八卦炉星屑共鸣 ~ Hakkero Starburst"):
//!   1. Phase 1 (HP 100% -> 66% — 魔符「ミルキーウェイ」):
//!      - Spawns 5 orbiting golden Mini-Hakkero magic rings (`hakkero_ring`, radius 66px)
//!        in a spinning pentagon around Marisa.
//!      - Marisa fires intertwined CW/CCW spiral arms of rotating Crimson (`StarRed`) and
//!        Cobalt-Blue (`StarBlue`) 5-pointed stars with subtle opening swirl (tags 230/231),
//!        while the 5 golden rings emit crosswise Golden (`StarGold`) and Emerald (`StarGreen`)
//!        star-sand streams (exact milky_way_in.png!).
//!   2. Phase 2 (HP 66% -> 33% — 恋符「マスタースパーク」 / 恋心「ダブルスパーク」):
//!      - 3-point glide (`-74 / 0 / +74`) locking aim onto the player with crisp telegraph lines
//!        before erupting blinding white-core prismatic `Master Spark` (Normal) or twin flanking
//!        `Double Spark` cannons (Hard / Lunatic) with screen shake!
//!      - Dense 6-color rainbow star fans (`StarRed`, `StarGold`, `StarGreen`, `StarCyan`,
//!        `StarBlue`, `StarViolet`) pour directly over the white cannon core (z=15.0 above beam
//!        z=13.0, matching master_spark_in.png & double_spark_in.png!).
//!   3. Phase 3 (HP 33% -> 0% — 魔炮「ファイナルマスタースパーク」):
//!      - Alternates top-right / top-left firing perches (`+78, 168` <-> `-78, 168`) to fire a
//!        colossal sweeping `Final Master Spark` (`half_width = 58.0`, telegraph -> smooth sweep)
//!        across the arena!
//!      - Simultaneously erupts tightly aligned concentric rings and radial twin streams of
//!        alternating Crimson (`StarRed`) and Cobalt-Blue (`StarBlue`) stars across the blinding
//!        white beam (exact final_master_spark_in.png!).
//!      - LuaSTG Weekly Remix ("八卦炉星屑共鸣"): Between sweeps, twin amethyst comet orbs
//!        (tag 238) decelerate and safely burst mid-arena (y > -108, dist > 96px) into a 6-color
//!        rainbow star rosette.

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, spawn_spark_laser,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState, DT,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

const HAKKERO_COUNT: usize = 5;
const HAKKERO_RADIUS: f32 = 66.0;

const RAINBOW_STARS: [BulletKind; 6] = [
    BulletKind::StarRed,
    BulletKind::StarGold,
    BulletKind::StarGreen,
    BulletKind::StarCyan,
    BulletKind::StarBlue,
    BulletKind::StarViolet,
];

fn hakkero_world_pos(boss_pos: Vec2, orbit_angle: f32, idx: usize) -> Vec2 {
    let a = (idx as f32 / HAKKERO_COUNT as f32) * TAU + orbit_angle;
    boss_pos + Vec2::new(a.cos(), a.sin()) * HAKKERO_RADIUS
}

fn spawn_star_ring(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    origin: Vec2,
    kind: BulletKind,
    ways: usize,
    phase: f32,
    speed: f32,
    offset_r: f32,
    tag: u8,
) {
    for k in 0..ways {
        let a = phase + (k as f32 / ways as f32) * TAU;
        let dir = Vec2::new(a.cos(), a.sin());
        spawn_enemy_bullet(commands, assets, kind, origin + dir * offset_r, dir * speed, tag);
    }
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
    state.time_frozen = false;
    state.rewind_active = false;

    if state.spell_phase_age == 1 {
        state.boss_target = Vec2::new(0.0, 152.0);
        state.clock_angle_min = -std::f32::consts::FRAC_PI_2;
        state.clock_angle_hour = 0.0;
        state.spark_aim = -std::f32::consts::FRAC_PI_2;

        // Spawn 5 orbiting golden Mini-Hakkero magic rings right away for Milky Way (milky_way_in.png)
        for k in 0..HAKKERO_COUNT {
            let ang = (k as f32 / HAKKERO_COUNT as f32) * TAU;
            let a = ang + state.clock_angle_min;
            let p = boss_pos + Vec2::new(a.cos(), a.sin()) * HAKKERO_RADIUS;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: HAKKERO_RADIUS,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.hakkero_ring.clone()),
                MeshMaterial2d(assets.mat_white.clone()),
                Transform::from_xyz(p.x, p.y, 8.0),
            ));
        }
    }

    let sp = match state.difficulty {
        Difficulty::Normal => 0.90_f32,
        Difficulty::Hard => 1.06_f32,
        Difficulty::Lunatic => 1.22_f32,
    };

    // ---- 1. Update curved Milky Way galaxy stars (230/231) and Phase 3 Hakkero Starburst orbs (238) ----
    let rosette_ways: usize = match state.difficulty {
        Difficulty::Normal => 6,
        Difficulty::Hard => 12,
        Difficulty::Lunatic => 12,
    };

    for (ent, tf, mut eb, _) in e_bullets.iter_mut() {
        if eb.tag == 230 || eb.tag == 231 {
            // Milky Way gentle galactic swirl over first 34 frames, then clean straight flight
            if eb.age <= 34 {
                let sign = if eb.tag == 230 { 1.0_f32 } else { -1.0_f32 };
                let taper = 1.0 - (eb.age as f32 / 34.0) * 0.72;
                let d_ang = sign * 0.42 * taper * DT;
                let (s, c) = d_ang.sin_cos();
                let v = eb.vel;
                eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
            }
        } else if eb.tag == 238 {
            // Phase 3 Remix: amethyst comet decelerates, then safely blooms into 6-color rainbow star rosette
            if (14..44).contains(&eb.age) {
                eb.vel *= 0.972;
            } else if eb.age == 44 {
                let pos = tf.translation.truncate();
                if pos.y > -108.0 && pos.distance_squared(player_pos) > 96.0 * 96.0 {
                    let base = (player_pos - pos).y.atan2((player_pos - pos).x) + 0.18;
                    for k in 0..rosette_ways {
                        let a = base + (k as f32 / rosette_ways as f32) * TAU;
                        let dir = Vec2::new(a.cos(), a.sin());
                        let kind = RAINBOW_STARS[k % RAINBOW_STARS.len()];
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            pos + dir * 10.0,
                            dir * (104.0 * sp),
                            239,
                        );
                    }
                    spawn_particles(commands, assets, &mut state.rng, pos, 12, 165.0, 20);
                    state.sfx_mask |= SFX_REWIND;
                    commands.entity(ent).despawn();
                } else {
                    eb.tag = 239;
                }
            }
        }
    }

    // ---- 2. Three-Phase IN Stage 4B Progression (Milky Way -> Master/Double Spark -> Final Master Spark) ----
    let hp_ratio = (state.boss_hp / state.boss_max_hp.max(1.0)).clamp(0.0, 1.0);
    let phase: u32 = if hp_ratio <= 0.33 || state.timer <= 25.0 {
        2
    } else if hp_ratio <= 0.66 || state.timer <= 50.0 {
        1
    } else {
        0
    };

    if phase > state.cycle_idx {
        state.cycle_idx = phase;
        state.clock_angle_hour = 0.0;
        state.sfx_mask |= SFX_TIME_STOP;
        state.screen_shake = 10.0;
        state.overlay_tint = match phase {
            1 => Color::srgba(1.55, 1.32, 0.28, 0.36), // Blazing golden Master Spark charge flash
            _ => Color::srgba(1.58, 0.32, 0.56, 0.42), // Crimson-rose Final Master Spark flash
        };
        spawn_shockwave(commands, assets, boss_pos, 400.0, 34);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 44, 280.0, 30);
    }

    if state.spell_phase_age < 24 {
        state.boss_target = Vec2::new(0.0, 152.0);
        state.clock_angle_hour = 0.0;
        return;
    }

    let local_t = state.clock_angle_hour as u32;

    match phase {
        // =========================================================================
        // PHASE 1 — 魔符「ミルキーウェイ / Milky Way」 (milky_way_in.png)
        // Intertwined crimson & cobalt-blue rotating star spirals from Marisa +
        // golden & emerald star-sand cross-streams from 5 orbiting golden rings
        // =========================================================================
        0 => {
            let bx = (local_t as f32 * 0.016).sin() * 32.0;
            let by = 152.0 + (local_t as f32 * 0.024).cos() * 10.0;
            state.boss_target = Vec2::new(bx, by);
            state.clock_angle_min += 0.016;

            let spiral_arms: usize = match state.difficulty {
                Difficulty::Normal => 6,
                Difficulty::Hard => 8,
                Difficulty::Lunatic => 10,
            };

            // Layer 1: Intertwined Crimson & Cobalt-Blue star galaxy rings every 18 frames
            if local_t % 18 == 0 {
                let idx = local_t / 18;
                let is_blue = idx % 2 == 0;
                let kind = if is_blue {
                    BulletKind::StarBlue
                } else {
                    BulletKind::StarRed
                };
                let tag = if is_blue { 230 } else { 231 };
                let spin = (idx as f32) * (if is_blue { 0.23 } else { -0.23 });
                spawn_star_ring(
                    commands,
                    assets,
                    boss_pos,
                    kind,
                    spiral_arms,
                    spin,
                    110.0 * sp,
                    18.0,
                    tag,
                );
                if idx % 2 == 0 {
                    state.sfx_mask |= SFX_TIME_RESUME;
                }
            }

            // Layer 2: 5 orbiting golden Hakkero rings emit crosswise Golden & Emerald star-sand!
            let sand_period: u32 = match state.difficulty {
                Difficulty::Normal => 32,
                Difficulty::Hard => 26,
                Difficulty::Lunatic => 20,
            };
            if local_t % sand_period == 10 {
                let wave = local_t / sand_period;
                let cross_bias = if wave % 2 == 0 { 1.18_f32 } else { -1.18_f32 };
                let kind = if wave % 2 == 0 {
                    BulletKind::StarGold
                } else {
                    BulletKind::StarGreen
                };
                for k in 0..HAKKERO_COUNT {
                    let ring_pos = hakkero_world_pos(boss_pos, state.clock_angle_min, k);
                    let ang = (k as f32 / HAKKERO_COUNT as f32) * TAU
                        + state.clock_angle_min
                        + cross_bias;
                    let dir = Vec2::new(ang.cos(), ang.sin());
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        ring_pos + dir * 10.0,
                        dir * (96.0 * sp),
                        239,
                    );
                }
            }
        }

        // =========================================================================
        // PHASE 2 — 恋符「マスタースパーク」 / 恋心「ダブルスパーク」
        // (master_spark_in.png & double_spark_in.png)
        // Telegraph -> blinding Master Spark (Normal) or twin Double Spark (Hard/Lunatic)
        // bathed in pouring 6-color rainbow 5-pointed star fans!
        // =========================================================================
        1 => {
            state.clock_angle_min += 0.028;

            let cycle_len: u32 = 176;
            let cyc = local_t % cycle_len;
            let shot_idx = local_t / cycle_len;
            let perch_x = match shot_idx % 3 {
                0 => 0.0,
                1 => -72.0,
                _ => 72.0,
            };
            state.boss_target = Vec2::new(perch_x, 162.0);

            // Frame 18: Lock aim on player & emit crisp telegraph warning beam(s)!
            if cyc == 18 {
                let raw_aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                // Keep beam pointed cleanly into the lower playfield
                let aim = raw_aim.clamp(-2.38, -0.76);
                state.spark_aim = aim;

                let is_double = !matches!(state.difficulty, Difficulty::Normal);
                if is_double {
                    let spread = match state.difficulty {
                        Difficulty::Hard => 0.27_f32,
                        _ => 0.24_f32,
                    };
                    for s in [-1.0_f32, 1.0_f32] {
                        spawn_spark_laser(
                            commands,
                            assets,
                            boss_pos,
                            aim + s * spread,
                            0.0,
                            0,
                            720.0,
                            35.0,
                            46,
                            76,
                            22,
                        );
                    }
                } else {
                    spawn_spark_laser(
                        commands,
                        assets,
                        boss_pos,
                        aim,
                        0.0,
                        0,
                        720.0,
                        44.0,
                        44,
                        76,
                        22,
                    );
                }
                spawn_shockwave(commands, assets, boss_pos, 180.0, 22);
                spawn_particles(commands, assets, &mut state.rng, boss_pos, 20, 200.0, 22);
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            // Frame 62..140: Master Spark active! Erupt dense 6-color rainbow stars over & around beam!
            if cyc == 62 {
                state.screen_shake = 8.5;
                state.overlay_tint = Color::srgba(1.45, 1.38, 0.95, 0.24);
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 320.0, 26);
            }

            let star_step: u32 = match state.difficulty {
                Difficulty::Normal => 8,
                Difficulty::Hard => 6,
                Difficulty::Lunatic => 5,
            };
            if (62..138).contains(&cyc) {
                if cyc % 12 == 0 {
                    state.screen_shake = state.screen_shake.max(3.4);
                }
                if (cyc - 62) % star_step == 0 {
                    let burst = ((cyc - 62) / star_step) as usize;
                    let fan_count: usize = match state.difficulty {
                        Difficulty::Normal => 7,
                        Difficulty::Hard => 9,
                        Difficulty::Lunatic => 11,
                    };
                    let half_arc = 1.02_f32;
                    for k in 0..fan_count {
                        let frac = if fan_count > 1 {
                            (k as f32 / (fan_count - 1) as f32) * 2.0 - 1.0
                        } else {
                            0.0
                        };
                        let jitter = state.rng.range(-0.07, 0.07);
                        let a = state.spark_aim + frac * half_arc + jitter;
                        let dir = Vec2::new(a.cos(), a.sin());
                        let kind = RAINBOW_STARS[(k + burst) % RAINBOW_STARS.len()];
                        let spd = (108.0 + ((k * 37 + burst * 19) % 5) as f32 * 18.0) * sp;
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            boss_pos + dir * 20.0,
                            dir * spd,
                            239,
                        );
                    }
                    // Flanking halo ring of rainbow stars around Marisa (exact master_spark_in.png!)
                    if burst % 3 == 0 {
                        let halo_ways = if matches!(state.difficulty, Difficulty::Normal) {
                            12
                        } else {
                            16
                        };
                        let phase_a = (burst as f32) * 0.29;
                        for k in 0..halo_ways {
                            let a = phase_a + (k as f32 / halo_ways as f32) * TAU;
                            let dir = Vec2::new(a.cos(), a.sin());
                            let kind = RAINBOW_STARS[(k + burst) % RAINBOW_STARS.len()];
                            spawn_enemy_bullet(
                                commands,
                                assets,
                                kind,
                                boss_pos + dir * 16.0,
                                dir * (86.0 * sp),
                                239,
                            );
                        }
                    }
                }
            }
        }

        // =========================================================================
        // PHASE 3 — 魔炮「ファイナルマスタースパーク / Final Master Spark」
        // (final_master_spark_in.png)
        // Alternating upper-right / upper-left colossal sweeping Final Master Spark
        // + razor-sharp alternating Crimson & Cobalt-Blue star columns & rings
        // + LuaSTG Weekly Remix "Hakkero Starburst" rainbow comet rosettes!
        // =========================================================================
        _ => {
            state.clock_angle_min -= 0.036;

            let cycle_len: u32 = 204;
            let cyc = local_t % cycle_len;
            let shot_idx = local_t / cycle_len;
            let from_right = shot_idx % 2 == 0;
            let perch_x = if from_right { 78.0 } else { -78.0 };
            state.boss_target = Vec2::new(perch_x, 168.0);

            // Frame 22: Launch colossal sweeping Final Master Spark!
            // From right perch (+78, 168): aims down-left (-2.26 rad) and sweeps gently CCW (+0.0040 rad/f)
            // From left perch (-78, 168): aims down-right (-0.88 rad) and sweeps gently CW (-0.0040 rad/f)
            let sweep_vel = match state.difficulty {
                Difficulty::Normal => 0.0036_f32,
                Difficulty::Hard => 0.0041_f32,
                Difficulty::Lunatic => 0.0046_f32,
            } * if from_right { 1.0 } else { -1.0 };

            if cyc == 22 {
                let start_ang = if from_right { -2.26_f32 } else { -0.88_f32 };
                state.spark_aim = start_ang;
                let bw = match state.difficulty {
                    Difficulty::Normal => 52.0,
                    Difficulty::Hard => 58.0,
                    Difficulty::Lunatic => 62.0,
                };
                spawn_spark_laser(
                    commands,
                    assets,
                    boss_pos,
                    start_ang,
                    sweep_vel,
                    50 + 98,
                    780.0,
                    bw,
                    50,
                    98,
                    24,
                );
                spawn_shockwave(commands, assets, boss_pos, 210.0, 26);
                spawn_particles(commands, assets, &mut state.rng, boss_pos, 26, 220.0, 24);
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            // Track live beam angle for synchronized star columns
            if (22..170).contains(&cyc) {
                state.spark_aim += sweep_vel;
            }

            if cyc == 72 {
                state.screen_shake = 10.5;
                state.overlay_tint = Color::srgba(1.55, 0.42, 0.65, 0.28);
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 360.0, 30);
            }

            // Alternating Crimson & Cobalt-Blue concentric star rings & radial beams across the cannon!
            // (exact signature of final_master_spark_in.png!)
            let ring_step: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 9,
            };
            if (72..170).contains(&cyc) {
                if cyc % 10 == 0 {
                    state.screen_shake = state.screen_shake.max(4.2);
                }
                if (cyc - 72) % ring_step == 0 {
                    let burst = ((cyc - 72) / ring_step) as usize;
                    let ring_ways: usize = match state.difficulty {
                        Difficulty::Normal => 16,
                        Difficulty::Hard => 20,
                        Difficulty::Lunatic => 24,
                    };
                    let phase_a = state.spark_aim + (burst as f32) * 0.08;
                    for k in 0..ring_ways {
                        let a = phase_a + (k as f32 / ring_ways as f32) * TAU;
                        let dir = Vec2::new(a.cos(), a.sin());
                        let kind = if (k + burst) % 2 == 0 {
                            BulletKind::StarRed
                        } else {
                            BulletKind::StarBlue
                        };
                        let spd = (if k % 2 == 0 { 126.0 } else { 104.0 }) * sp;
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            boss_pos + dir * 20.0,
                            dir * spd,
                            239,
                        );
                    }
                }
            }

            // LuaSTG Weekly Remix — Hakkero Starburst: between sweeps (cyc == 180), release twin
            // amethyst comet orbs that safely bloom mid-arena into 6-color rainbow star rosettes!
            if cyc == 180 {
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                for off in [-0.38_f32, 0.38_f32] {
                    let dir = Vec2::new((aim + off).cos(), (aim + off).sin());
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::BigOrbViolet,
                        boss_pos + dir * 24.0,
                        dir * (134.0 * sp),
                        238,
                    );
                }
                spawn_particles(commands, assets, &mut state.rng, boss_pos, 16, 190.0, 20);
            }
        }
    }

    state.clock_angle_hour += 1.0;
}
