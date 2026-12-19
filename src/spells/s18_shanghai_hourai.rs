//! #18 (2026-12-20) — 咒诅「魔彩光的上海人偶 · 蓬莱丝偶戏 ~ Artful Shanghai · Hourai Marionette」
//!
//! Original Reference:
//!   Touhou 07: Perfect Cherry Blossom (东方妖妖梦) Stage 3 Final — Alice Margatroid
//!   Curse "Eerily Luminous Shanghai Dolls" (咒詛「魔彩光の上海人形」)
//!   & Lunatic Curse "Hanged Hourai Dolls" (咒詛「首吊り蓬莱人形」)
//!
//! Faithful PCB Stage 3 Visuals & Architecture (THBWiki shanghai.jpg & hourai.jpg)
//! + LuaSTG Weekly Remix ("蓬莱丝偶戏 ~ Marionette Thread Resonance"):
//!   1. Five Orbiting Shanghai/Hourai Dolls (Familiar ring, radius 76px):
//!      Five miniature dolls framed by rotating white-violet diamond magic sigils orbit Alice
//!      continuously via `state.clock_angle_min`, emitting radial crimson/gold scale patterns
//!      and cursed violet marionette lanterns directly from their live world coordinates.
//!   2. Iconic PCB Color Triad + Giant Violet Lantern Orbs:
//!      - 5-arm sweeping golden arrowhead ribbons (`ScaleGold`, tags 200/201) curving gently
//!        over their first 34 frames before settling into crisp straight silk lanes.
//!      - Layered cobalt-blue circular scale coronas (`ScaleBlue`, tags 202/203) including the
//!        signature tight double-ring cobalt halo from Lunatic `首吊り蓬莱人形` (hourai.jpg).
//!      - Interleaved crimson-orange arrowhead bursts (`ScaleRed`) from Alice's 5 orbiting dolls.
//!      - Stately rings of giant HDR white-rimmed indigo-violet bubble orbs (`BigOrbViolet`,
//!        z=13.8 strictly behind foreground scale bullets for crystal readability).
//!   3. Three-Phase HP Progression (100% -> 65% -> 32% -> 0%):
//!      - Phase 1 (「魔彩光の上海人形 · Artful Shanghai」): Serene central sway; alternating CW/CCW
//!        5-arm golden scale ribbons, stately `BigOrbViolet` lantern rings, cobalt coronas, and
//!        synchronized 5-doll crimson scale blooms.
//!      - Phase 2 (「首吊り蓬莱人形 · Hanged Hourai」): 3-point stage glide (-74 / 0 / +74) with
//!        orbit reversals; iconic tight double-ring cobalt-blue halo around Alice, tangential
//!        golden scale whips from the 5 dolls, descending `BigOrbViolet` cascades, and aimed
//!        crimson Hourai rain fans.
//!      - Phase 3 (LuaSTG Weekly Remix — 「蓬莱丝偶戏 · Marionette Thread Resonance」):
//!        All 5 dolls launch decelerating Cursed Marionette Violet Lanterns (`BigOrbViolet`,
//!        tag 205) that snap their invisible puppet strings mid-arena (strictly guarded by
//!        player safety distance > 92px and y > -116) into luminous 6-way/8-way tri-color
//!        (`ScaleBlue` / `ScaleRed` / `ScaleGold`) dual-tier Doll Stars!

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState, DT,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

const DOLL_COUNT: usize = 5;
const DOLL_RADIUS: f32 = 76.0;

const TRI_SCALES: [BulletKind; 3] = [
    BulletKind::ScaleBlue,
    BulletKind::ScaleRed,
    BulletKind::ScaleGold,
];

fn doll_world_pos(boss_pos: Vec2, orbit_angle: f32, idx: usize) -> Vec2 {
    let a = (idx as f32 / DOLL_COUNT as f32) * TAU + orbit_angle;
    boss_pos + Vec2::new(a.cos(), a.sin()) * DOLL_RADIUS
}

fn spawn_scale_ring(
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

fn spawn_violet_lantern_ring(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    origin: Vec2,
    count: usize,
    phase: f32,
    speed: f32,
    tag: u8,
) {
    for k in 0..count {
        let a = phase + (k as f32 / count as f32) * TAU;
        let dir = Vec2::new(a.cos(), a.sin());
        spawn_enemy_bullet(
            commands,
            assets,
            BulletKind::BigOrbViolet,
            origin + dir * 24.0,
            dir * speed,
            tag,
        );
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

    // Spawn 5 orbiting Shanghai/Hourai Dolls on frame 1 (auto-updated by update_lasers_and_familiars)
    if state.spell_phase_age == 1 {
        state.boss_target = Vec2::new(0.0, 152.0);
        state.clock_angle_min = -std::f32::consts::FRAC_PI_2;
        state.clock_angle_hour = 0.0;
        for k in 0..DOLL_COUNT {
            let ang = (k as f32 / DOLL_COUNT as f32) * TAU;
            let a = ang + state.clock_angle_min;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: DOLL_RADIUS,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.alice_doll.clone()),
                MeshMaterial2d(assets.mat_white.clone()),
                Transform::from_xyz(
                    boss_pos.x + a.cos() * DOLL_RADIUS,
                    boss_pos.y + a.sin() * DOLL_RADIUS,
                    8.0,
                ),
            ));
        }
    }

    let sp = match state.difficulty {
        Difficulty::Normal => 0.90_f32,
        Difficulty::Hard => 1.06_f32,
        Difficulty::Lunatic => 1.22_f32,
    };

    // ---- 1. Update curving golden ribbons (200/201), layered scale coronas (202/203),
    //         and Phase 3 Cursed Marionette Violet Lanterns (205) ----
    let star_ways: usize = match state.difficulty {
        Difficulty::Normal => 6,
        Difficulty::Hard => 6,
        Difficulty::Lunatic => 8,
    };
    for (ent, tf, mut eb, _) in e_bullets.iter_mut() {
        if eb.tag == 200 || eb.tag == 201 {
            // 5-arm golden silk ribbon curvature during first 34 frames, then straight flight
            if eb.age <= 34 {
                let sign = if eb.tag == 200 { -1.0_f32 } else { 1.0_f32 };
                let taper = 1.0 - (eb.age as f32 / 34.0);
                let d_ang = sign * 0.54 * taper * DT;
                let (s, c) = d_ang.sin_cos();
                let v = eb.vel;
                eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
            }
        } else if eb.tag == 202 || eb.tag == 203 {
            // Subtle opening shear on layered cobalt/crimson scale halos (0..24f), then straight
            if eb.age <= 24 {
                let sign = if eb.tag == 202 { 1.0_f32 } else { -1.0_f32 };
                let taper = 1.0 - (eb.age as f32 / 24.0);
                let d_ang = sign * 0.22 * taper * DT;
                let (s, c) = d_ang.sin_cos();
                let v = eb.vel;
                eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
            }
        } else if eb.tag == 205 {
            // Phase 3 Cursed Marionette Violet Lantern: glides out, softly decelerates, then snaps
            // taut along invisible puppet threads into a luminous Tri-Color Doll Star!
            if (12..40).contains(&eb.age) {
                eb.vel *= 0.978;
            } else if eb.age == 40 {
                let pos = tf.translation.truncate();
                if pos.y > -116.0 && pos.distance_squared(player_pos) > 92.0 * 92.0 {
                    let base_ang = (player_pos - pos).y.atan2((player_pos - pos).x) + 0.16;
                    for k in 0..star_ways {
                        let a = base_ang + (k as f32 / star_ways as f32) * TAU;
                        let dir = Vec2::new(a.cos(), a.sin());
                        let kind = TRI_SCALES[k % TRI_SCALES.len()];
                        for tier in 0..2 {
                            let spd = (94.0 + (tier as f32) * 26.0) * sp;
                            spawn_enemy_bullet(
                                commands,
                                assets,
                                kind,
                                pos + dir * (10.0 + (tier as f32) * 5.0),
                                dir * spd,
                                206,
                            );
                        }
                    }
                    spawn_particles(commands, assets, &mut state.rng, pos, 9, 140.0, 18);
                    commands.entity(ent).despawn();
                } else {
                    eb.tag = 206;
                }
            }
        }
    }

    // ---- 2. Three-Phase HP Progression (100% -> 65% -> 32% -> 0%) ----
    let hp_ratio = (state.boss_hp / state.boss_max_hp.max(1.0)).clamp(0.0, 1.0);
    let phase: u32 = if hp_ratio <= 0.32 || state.timer <= 16.0 {
        2
    } else if hp_ratio <= 0.65 {
        1
    } else {
        0
    };

    if phase > state.cycle_idx {
        state.cycle_idx = phase;
        state.clock_angle_hour = 0.0;
        state.sfx_mask |= SFX_TIME_STOP;
        state.screen_shake = 8.5;
        state.overlay_tint = match phase {
            1 => Color::srgba(0.32, 0.45, 1.25, 0.32),
            _ => Color::srgba(1.12, 0.32, 1.18, 0.36),
        };
        spawn_shockwave(commands, assets, boss_pos, 360.0, 32);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 36, 240.0, 28);
    }

    if state.spell_phase_age < 24 {
        state.boss_target = Vec2::new(0.0, 152.0);
        state.clock_angle_min += 0.012;
        state.clock_angle_hour = 0.0;
        return;
    }

    let local_t = state.clock_angle_hour as u32;

    let blue_ways: usize = match state.difficulty {
        Difficulty::Normal => 20,
        Difficulty::Hard => 26,
        Difficulty::Lunatic => 32,
    };
    let violet_count: usize = match state.difficulty {
        Difficulty::Normal => 6,
        Difficulty::Hard => 8,
        Difficulty::Lunatic => 10,
    };
    let doll_ways: usize = match state.difficulty {
        Difficulty::Normal => 5,
        Difficulty::Hard => 6,
        Difficulty::Lunatic => 7,
    };

    match phase {
        // =====================================================================
        // PHASE 1 (100% -> 65%): 魔彩光の上海人形 · Artful Shanghai
        // =====================================================================
        0 => {
            let sway_x = (local_t as f32 * 0.016).sin() * 34.0;
            let sway_y = 152.0 + (local_t as f32 * 0.032).sin() * 7.0;
            state.boss_target = Vec2::new(sway_x, sway_y);
            state.clock_angle_min += 0.013;

            let cycle_len: u32 = match state.difficulty {
                Difficulty::Normal => 112,
                Difficulty::Hard => 98,
                Difficulty::Lunatic => 86,
            };
            let t_in_cycle = local_t % cycle_len;
            let cyc_idx = local_t / cycle_len;
            let cw = cyc_idx % 2 == 0;

            // 1. Iconic 5-arm golden scale ribbon spirals radiating from Alice (shanghai.jpg!)
            let ribbon_beads: u32 = match state.difficulty {
                Difficulty::Normal => 6,
                Difficulty::Hard => 7,
                Difficulty::Lunatic => 8,
            };
            if t_in_cycle < ribbon_beads * 4 && t_in_cycle % 4 == 0 {
                let bead = t_in_cycle / 4;
                let spin_dir = if cw { 1.0_f32 } else { -1.0_f32 };
                let phase_ang = state.clock_angle_min + spin_dir * (bead as f32) * 0.085;
                let spd = (150.0 - (bead as f32) * 6.5) * sp;
                spawn_scale_ring(
                    commands,
                    assets,
                    boss_pos,
                    BulletKind::ScaleGold,
                    DOLL_COUNT,
                    phase_ang,
                    spd,
                    18.0,
                    if cw { 200 } else { 201 },
                );
                if bead == 0 {
                    spawn_shockwave(commands, assets, boss_pos, 220.0, 22);
                    state.sfx_mask |= SFX_REWIND;
                }
            }

            // 2. Stately ring of giant white-rimmed deep-violet bubble orbs (z=13.8)
            if t_in_cycle == 20 {
                let v_phase = state.clock_angle_min + (cyc_idx as f32) * 0.21;
                spawn_violet_lantern_ring(
                    commands,
                    assets,
                    boss_pos,
                    violet_count,
                    v_phase,
                    82.0 * sp,
                    204,
                );
            }

            // 3. Dense cobalt-blue circular scale corona from Alice
            if t_in_cycle == 40 {
                let b_phase = state.clock_angle_min + if cw { 0.0 } else { TAU / (blue_ways as f32 * 2.0) };
                spawn_scale_ring(
                    commands,
                    assets,
                    boss_pos,
                    BulletKind::ScaleBlue,
                    blue_ways,
                    b_phase,
                    118.0 * sp,
                    22.0,
                    if cw { 202 } else { 203 },
                );
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            // 4. Synchronized 5-doll crimson-orange scale bursts from live doll positions
            if t_in_cycle == 58 {
                for d in 0..DOLL_COUNT {
                    let dp = doll_world_pos(boss_pos, state.clock_angle_min, d);
                    let outward = (dp - boss_pos).y.atan2((dp - boss_pos).x);
                    spawn_scale_ring(
                        commands,
                        assets,
                        dp,
                        BulletKind::ScaleRed,
                        doll_ways,
                        outward + (cyc_idx as f32) * 0.17,
                        104.0 * sp,
                        10.0,
                        if d % 2 == 0 { 202 } else { 203 },
                    );
                    spawn_particles(commands, assets, &mut state.rng, dp, 4, 95.0, 14);
                }
            }
        }

        // =====================================================================
        // PHASE 2 (65% -> 32%): 首吊り蓬莱人形 · Hanged Hourai
        // =====================================================================
        1 => {
            let anchors = [
                Vec2::new(0.0, 150.0),
                Vec2::new(-74.0, 142.0),
                Vec2::new(74.0, 142.0),
            ];
            let anchor_step = (local_t / 168) as usize;
            state.boss_target = anchors[anchor_step % anchors.len()];
            let orbit_dir = if anchor_step % 2 == 0 { 1.0_f32 } else { -1.0_f32 };
            state.clock_angle_min += orbit_dir * 0.017;

            let cycle_len: u32 = match state.difficulty {
                Difficulty::Normal => 102,
                Difficulty::Hard => 90,
                Difficulty::Lunatic => 78,
            };
            let t_in_cycle = local_t % cycle_len;
            let cyc_idx = local_t / cycle_len;
            let cw = cyc_idx % 2 == 0;

            // 1. Iconic tight double-ring Cobalt-Blue Scale Halo straight out of hourai.jpg!
            if t_in_cycle == 0 || t_in_cycle == 6 {
                let outer_ring = t_in_cycle == 0;
                let half_pitch = if outer_ring {
                    0.0
                } else {
                    TAU / (blue_ways as f32 * 2.0)
                };
                let spd = if outer_ring { 128.0 * sp } else { 108.0 * sp };
                spawn_scale_ring(
                    commands,
                    assets,
                    boss_pos,
                    BulletKind::ScaleBlue,
                    blue_ways,
                    state.clock_angle_min + half_pitch,
                    spd,
                    20.0,
                    if outer_ring { 202 } else { 203 },
                );
                if outer_ring {
                    spawn_shockwave(commands, assets, boss_pos, 240.0, 22);
                    state.sfx_mask |= SFX_REWIND;
                }
            }

            // 2. Five-doll tangential golden ribbon whips curving gracefully outward
            if (16..40).contains(&t_in_cycle) && (t_in_cycle - 16) % 4 == 0 {
                let bead = (t_in_cycle - 16) / 4;
                let spd = (146.0 - (bead as f32) * 7.0) * sp;
                let tangent_off = if cw { 0.58_f32 } else { -0.58_f32 };
                for d in 0..DOLL_COUNT {
                    let dp = doll_world_pos(boss_pos, state.clock_angle_min, d);
                    let outward = (dp - boss_pos).y.atan2((dp - boss_pos).x);
                    let a = outward + tangent_off;
                    let dir = Vec2::new(a.cos(), a.sin());
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::ScaleGold,
                        dp + dir * 10.0,
                        dir * spd,
                        if cw { 200 } else { 201 },
                    );
                }
            }

            // 3. Cascading giant white-rimmed deep-violet orbs (hourai.jpg!)
            if t_in_cycle == 34 {
                let v_phase = state.clock_angle_min + (cyc_idx as f32) * 0.27;
                spawn_violet_lantern_ring(
                    commands,
                    assets,
                    boss_pos,
                    violet_count,
                    v_phase,
                    88.0 * sp,
                    204,
                );
            }

            // 4. Crimson-orange Hourai rain fans from all 5 orbiting dolls toward the lower stage
            if t_in_cycle == 56 {
                let fan_ways: usize = match state.difficulty {
                    Difficulty::Normal => 3,
                    Difficulty::Hard => 4,
                    Difficulty::Lunatic => 5,
                };
                let half = (fan_ways.saturating_sub(1)) as f32 * 0.5;
                let spread = 0.26_f32;
                for d in 0..DOLL_COUNT {
                    let dp = doll_world_pos(boss_pos, state.clock_angle_min, d);
                    let aim = (player_pos - dp).y.atan2((player_pos - dp).x);
                    for k in 0..fan_ways {
                        let a = aim + ((k as f32) - half) * spread;
                        let dir = Vec2::new(a.cos(), a.sin());
                        let spd = (118.0 + ((k % 2) as f32) * 16.0) * sp;
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            BulletKind::ScaleRed,
                            dp + dir * 10.0,
                            dir * spd,
                            206,
                        );
                    }
                    spawn_particles(commands, assets, &mut state.rng, dp, 4, 95.0, 14);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }

        // =====================================================================
        // PHASE 3 (32% -> 0%): LuaSTG Remix — 蓬莱丝偶戏 · Marionette Thread Resonance
        // =====================================================================
        _ => {
            let sway_x = (local_t as f32 * 0.022).sin() * 44.0;
            let sway_y = 148.0 + (local_t as f32 * 0.044).sin() * 8.0;
            state.boss_target = Vec2::new(sway_x, sway_y);

            let cycle_len: u32 = match state.difficulty {
                Difficulty::Normal => 96,
                Difficulty::Hard => 84,
                Difficulty::Lunatic => 74,
            };
            let t_in_cycle = local_t % cycle_len;
            let cyc_idx = local_t / cycle_len;
            let cw = cyc_idx % 2 == 0;
            state.clock_angle_min += if cw { 0.022 } else { -0.022 };

            // 1. Brisk 5-arm golden puppet-silk ribbons unwinding from Alice
            if t_in_cycle < 24 && t_in_cycle % 4 == 0 {
                let bead = t_in_cycle / 4;
                let spin_dir = if cw { 1.0_f32 } else { -1.0_f32 };
                let phase_ang = state.clock_angle_min + spin_dir * (bead as f32) * 0.095;
                let spd = (156.0 - (bead as f32) * 7.5) * sp;
                spawn_scale_ring(
                    commands,
                    assets,
                    boss_pos,
                    BulletKind::ScaleGold,
                    DOLL_COUNT,
                    phase_ang,
                    spd,
                    18.0,
                    if cw { 200 } else { 201 },
                );
                if bead == 0 {
                    spawn_shockwave(commands, assets, boss_pos, 260.0, 24);
                    state.sfx_mask |= SFX_REWIND;
                }
            }

            // 2. Interleaved Cobalt-Blue outer corona + Crimson-Orange half-phase inner corona
            if t_in_cycle == 16 {
                let half_pitch = TAU / (blue_ways as f32 * 2.0);
                spawn_scale_ring(
                    commands,
                    assets,
                    boss_pos,
                    BulletKind::ScaleBlue,
                    blue_ways,
                    state.clock_angle_min,
                    126.0 * sp,
                    20.0,
                    202,
                );
                spawn_scale_ring(
                    commands,
                    assets,
                    boss_pos,
                    BulletKind::ScaleRed,
                    blue_ways / 2,
                    state.clock_angle_min + half_pitch,
                    102.0 * sp,
                    16.0,
                    203,
                );
            }

            // 3. LuaSTG Weekly Climax: Marionette Thread Resonance!
            //    All 5 orbiting dolls launch Cursed Violet Lanterns (tag 205) in a grand theater
            //    arc; 40 frames later, each lantern in the safe upper/mid arena pulls its puppet
            //    strings taut into a glowing Tri-Color Doll Star!
            if t_in_cycle == 34 {
                let aim_down = -std::f32::consts::FRAC_PI_2;
                let jitter = if cw { 0.09_f32 } else { -0.09_f32 };
                for d in 0..DOLL_COUNT {
                    let dp = doll_world_pos(boss_pos, state.clock_angle_min, d);
                    let arc_a = aim_down + ((d as f32) - 2.0) * 0.40 + jitter;
                    let dir = Vec2::new(arc_a.cos(), arc_a.sin());
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::BigOrbViolet,
                        dp + dir * 12.0,
                        dir * (142.0 * sp),
                        205,
                    );
                    spawn_particles(commands, assets, &mut state.rng, dp, 6, 120.0, 16);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            // 4. Answering gentle crimson doll-petal shimmer closing the phrase
            if t_in_cycle == 60 {
                let shimmer_ways = match state.difficulty {
                    Difficulty::Normal => 3,
                    Difficulty::Hard => 4,
                    Difficulty::Lunatic => 5,
                };
                for d in 0..DOLL_COUNT {
                    let dp = doll_world_pos(boss_pos, state.clock_angle_min, d);
                    let outward = (dp - boss_pos).y.atan2((dp - boss_pos).x);
                    spawn_scale_ring(
                        commands,
                        assets,
                        dp,
                        BulletKind::ScaleRed,
                        shimmer_ways,
                        outward + 0.31,
                        108.0 * sp,
                        10.0,
                        206,
                    );
                }
            }
        }
    }

    state.clock_angle_hour += 1.0;
}
