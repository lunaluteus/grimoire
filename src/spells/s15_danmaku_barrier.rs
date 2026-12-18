//! #15 (2026-12-18) — 紫奥义「弹幕结界 · 境界万华镜 ~ Danmaku Barrier · Boundary Kaleidoscope」
//!
//! Original Reference:
//!   Touhou 07: Perfect Cherry Blossom (东方妖妖梦) Phantasm Final — Yukari Yakumo
//!   Yukari's Arcanum "Danmaku Barrier" (紫奥義「弾幕結界」)
//!   & Touhou 08: Imperishable Night Last Word — "Profound Danmaku Barrier -Phantasm, Foam and Shadow-"
//!
//! Faithful PCB Phantasm 60s Survival Architecture (pcb.jpg & in_lw.jpg) + LuaSTG Weekly Remix:
//!   Yukari Yakumo floats inside a luminous purple-white magic circle at arena center (0, 28)
//!   while concentric curved arcs of tightly packed sapphire (ScaleBlue) and vivid magenta
//!   (ScaleMagenta) arrowhead scale bullets materialize in symmetric petals and glide along
//!   exact radius-preserving spirals across all 360 degrees:
//!     1. Wave 1 (60s -> 48s): 4-fold alternating CW Sapphire & CCW Magenta contracting iris arcs.
//!     2. Wave 2 (48s -> 36s): 5-fold Twin-Counter Nested Barrier (simultaneous outer CW sapphire
//!        and mid-radius CCW magenta half-phase rings forming rotating iris chambers).
//!     3. Wave 3 (36s -> 24s): 3-fold Kaleidoscope Counter-Flow (outer contracting sapphire arcs
//!        intersecting inner expanding magenta petals blooming from Yukari's magic circle).
//!     4. Wave 4 (24s -> 12s, LuaSTG Weekly Remix — 境界折返 / Boundary Fold):
//!        4-fold dual-flow barrier where Yukari periodically triggers a Boundary Flip: a brief
//!        26-frame shimmer freeze pivots every live arrowhead in unison and inverts inside/outside
//!        and CW/CCW chirality, marked by a golden boundary horizon ring (ScaleGold).
//!     5. Wave 5 (12s -> 0s, 深弹幕结界 -梦幻泡影- Finale):
//!        5-fold breathing sapphire + magenta kaleidoscope arcs tipped with gleaming gold boundary
//!        scales pulsing rhythmically inward and outward to timeout capture.

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_particles, spawn_shockwave, BombOrb, Boss, BulletKind, Difficulty,
    EnemyBullet, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

const CENTER: Vec2 = Vec2::new(0.0, 28.0);
const HOVER: u32 = 22;
const FLIP_PERIOD: u32 = 160;
const FLIP_FREEZE: u32 = 26;

/// Exact radius-preserving spiral velocity: since radial speed and tangential speed depend
/// strictly on `r`, every bullet spawned on the same circular arc preserves exact circularity
/// and uniform angular spacing throughout its entire flight.
fn compute_spiral_vel(pos: Vec2, v_r_mag: f32, omega_mag: f32, tag: u8, frame: u32) -> Vec2 {
    let rel = pos - CENTER;
    let r = rel.length().max(1.0);
    let rad = rel / r;
    let tan = Vec2::new(-rad.y, rad.x); // CCW unit tangent

    let (inward, cw, breathing) = match tag {
        170 => (true, true, false),
        171 => (true, false, false),
        172 => (false, true, false),
        173 => (false, false, false),
        174 => (true, true, true),
        175 => (true, false, true),
        176 => (false, true, true),
        _ => (false, false, true),
    };

    let breath = if breathing {
        1.0 + 0.24 * (frame as f32 * 0.055).sin()
    } else {
        1.0
    };
    let vr = (if inward { -v_r_mag } else { v_r_mag }) * breath;
    let eff_r = r.min(265.0) * 0.72 + 48.0;
    let vtan = (if cw { -omega_mag } else { omega_mag }) * eff_r;
    rad * vr + tan * vtan
}

fn flip_barrier_tag(tag: u8) -> u8 {
    match tag {
        170 => 173, // inward CW  -> outward CCW
        173 => 170, // outward CCW -> inward CW
        171 => 172, // inward CCW -> outward CW
        172 => 171, // outward CW -> inward CCW
        _ => tag,
    }
}

fn is_inward_tag(tag: u8) -> bool {
    matches!(tag, 170 | 171 | 174 | 175)
}

/// Spawns `folds` symmetric circular arcs of tightly packed scale bullets around `CENTER`.
/// Each bullet starts frozen & intangible for `HOVER` frames while scaling in and sweeping its
/// arrowhead smoothly onto the spiral tangent; bullets too close to `player_pos` are skipped.
#[allow(clippy::too_many_arguments)]
fn spawn_barrier_arcs(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    player_pos: Vec2,
    radius: f32,
    folds: usize,
    bullets_per_arc: usize,
    fill_ratio: f32,
    phase: f32,
    v_r_mag: f32,
    omega_mag: f32,
    kind: BulletKind,
    gold_tips: bool,
    tag: u8,
    frame: u32,
) {
    let sector = TAU / (folds as f32);
    let arc_span = sector * fill_ratio;
    let denom = (bullets_per_arc.saturating_sub(1)).max(1) as f32;
    let cw_sign = if matches!(tag, 170 | 172 | 174 | 176) {
        -1.0_f32
    } else {
        1.0_f32
    };

    for f in 0..folds {
        let arc_start = phase + (f as f32) * sector;
        for i in 0..bullets_per_arc {
            let frac = i as f32 / denom;
            let theta = arc_start + frac * arc_span;
            let pos = CENTER + Vec2::new(theta.cos() * radius, theta.sin() * radius);

            // Fairness guard: never materialize directly on top of the player
            if pos.distance_squared(player_pos) < 38.0 * 38.0 {
                continue;
            }

            let launch_vel = compute_spiral_vel(pos, v_r_mag, omega_mag, tag, frame);
            let target_angle = launch_vel.y.atan2(launch_vel.x);
            let init_angle = target_angle - cw_sign * 0.62;
            let b_kind = if gold_tips && (i == 0 || i + 1 == bullets_per_arc) {
                BulletKind::ScaleGold
            } else {
                kind
            };

            commands.spawn((
                EnemyBullet {
                    kind: b_kind,
                    vel: Vec2::ZERO,
                    stored_vel: Vec2::new(v_r_mag, omega_mag),
                    angle: init_angle,
                    target_angle,
                    hitbox_r: b_kind.hitbox_radius(),
                    grazed: false,
                    age: 0,
                    tag,
                    frozen: true,
                    intangible: true,
                    rewound: false,
                    rewind_vel: Vec2::ZERO,
                },
                Mesh2d(b_kind.mesh(assets)),
                MeshMaterial2d(assets.mat_white.clone()),
                Transform::from_xyz(pos.x, pos.y, 15.0)
                    .with_rotation(Quat::from_rotation_z(init_angle))
                    .with_scale(Vec3::splat(0.18)),
            ));
        }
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
    state.boss_target = CENTER;

    // Gentle speed scaling so Lunatic feels dense and dramatic while keeping PCB's regal cadence
    let sp = match state.difficulty {
        Difficulty::Normal => 0.88_f32,
        Difficulty::Hard => 1.04_f32,
        Difficulty::Lunatic => 1.20_f32,
    };

    // 5 authentic 12-second survival waves (60s -> 48s -> 36s -> 24s -> 12s -> 0s)
    let phase: u32 = if state.timer <= 12.0 {
        4
    } else if state.timer <= 24.0 {
        3
    } else if state.timer <= 36.0 {
        2
    } else if state.timer <= 48.0 {
        1
    } else {
        0
    };

    let mut wave_changed = false;
    if phase > state.cycle_idx {
        state.cycle_idx = phase;
        state.clock_angle_min = 0.0;
        state.clock_angle_hour = 0.0;
        state.rewind_active = false;
        wave_changed = true;
        state.sfx_mask |= SFX_TIME_STOP;
        state.screen_shake = 7.5;
        state.overlay_tint = match phase {
            1 => Color::srgba(0.68, 0.24, 1.35, 0.30),
            2 => Color::srgba(1.18, 0.20, 1.15, 0.34),
            3 => Color::srgba(1.30, 0.26, 0.92, 0.38),
            _ => Color::srgba(1.25, 0.35, 1.45, 0.42),
        };
        spawn_shockwave(commands, assets, boss_pos, 350.0, 32);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 32, 225.0, 28);
    }

    let local_t = state.clock_angle_min as u32;
    let beat = state.clock_angle_hour as u32;

    // Wave 4 (Boundary Fold) freeze window state
    let (flip_trigger, in_flip_freeze, flip_resume, flip_u) = if phase == 3 && local_t >= 96 {
        let fp = (local_t - 96) % FLIP_PERIOD;
        (
            fp == 0,
            fp < FLIP_FREEZE,
            fp == FLIP_FREEZE,
            (fp as f32 / FLIP_FREEZE as f32).clamp(0.0, 1.0),
        )
    } else {
        (false, false, false, 0.0)
    };

    if flip_trigger {
        state.rewind_active = true;
        state.sfx_mask |= SFX_TIME_STOP;
        state.screen_shake = 6.5;
        state.overlay_tint = Color::srgba(1.28, 0.22, 1.32, 0.36);
        spawn_shockwave(commands, assets, CENTER, 320.0, 26);
        spawn_particles(commands, assets, &mut state.rng, CENTER, 26, 210.0, 24);
        // Spawn sparse gleaming golden boundary-horizon ring marking the fold radius
        let gold_n = match state.difficulty {
            Difficulty::Normal => 12,
            Difficulty::Hard => 14,
            Difficulty::Lunatic => 16,
        };
        let gold_tag = if (local_t / FLIP_PERIOD) % 2 == 0 {
            173
        } else {
            172
        };
        spawn_barrier_arcs(
            commands,
            assets,
            player_pos,
            168.0,
            gold_n,
            1,
            0.0,
            (state.frame as f32) * 0.03,
            46.0 * sp,
            0.34 * sp,
            BulletKind::ScaleGold,
            false,
            gold_tag,
            state.frame,
        );
    } else if flip_resume {
        state.rewind_active = false;
        state.sfx_mask |= SFX_TIME_RESUME;
        state.screen_shake = 4.0;
        spawn_shockwave(commands, assets, CENTER, 260.0, 22);
    } else if !in_flip_freeze {
        state.rewind_active = false;
    }

    // ---- 1. Update all live Danmaku Barrier scale bullets (tags 170..=177) ----
    for (ent, mut tf, mut eb, _) in e_bullets.iter_mut() {
        if !(170..=177).contains(&eb.tag) {
            continue;
        }
        let pos = tf.translation.truncate();
        let r = (pos - CENTER).length();

        // Clean center sink for contracting rings & outer bound for expanding rings
        if is_inward_tag(eb.tag) && r < 22.0 && eb.age > HOVER + 8 {
            commands.entity(ent).despawn();
            continue;
        }
        if !is_inward_tag(eb.tag) && r > 395.0 && eb.age > HOVER + 8 {
            commands.entity(ent).despawn();
            continue;
        }

        // Handle Wave 4 Boundary Flip tag inversion on mature bullets
        if flip_trigger && eb.age >= HOVER && (170..=173).contains(&eb.tag) {
            eb.tag = flip_barrier_tag(eb.tag);
            eb.frozen = true;
            eb.vel = Vec2::ZERO;
            let next_v = compute_spiral_vel(pos, eb.stored_vel.x, eb.stored_vel.y, eb.tag, state.frame);
            eb.target_angle = next_v.y.atan2(next_v.x);
            continue;
        }

        // Materialize hover telegraph (0..HOVER): smooth scale-in + tangential arrowhead alignment
        if eb.age < HOVER {
            let t = (eb.age as f32 / HOVER as f32).clamp(0.0, 1.0);
            let s = 0.18 + 0.82 * (1.0 - (1.0 - t).powi(2));
            tf.scale = Vec3::splat(s);
            eb.frozen = true;
            eb.intangible = true;
            eb.vel = Vec2::ZERO;
            let launch_v = compute_spiral_vel(pos, eb.stored_vel.x, eb.stored_vel.y, eb.tag, state.frame);
            eb.target_angle = launch_v.y.atan2(launch_v.x);
            continue;
        }

        // Release from materialize hover
        if eb.intangible {
            eb.intangible = false;
            tf.scale = Vec3::ONE;
        }

        // During Wave 4 Boundary Flip freeze, hold mature bullets in place while arrowheads pivot
        if in_flip_freeze && !wave_changed {
            eb.frozen = true;
            eb.vel = Vec2::ZERO;
            let next_v = compute_spiral_vel(pos, eb.stored_vel.x, eb.stored_vel.y, eb.tag, state.frame);
            eb.target_angle = next_v.y.atan2(next_v.x);
            let pulse = 1.0 + 0.16 * (flip_u * std::f32::consts::PI).sin();
            tf.scale = Vec3::splat(pulse);
            continue;
        }

        // Active smooth spiral flight
        eb.frozen = false;
        tf.scale = Vec3::ONE;
        eb.vel = compute_spiral_vel(pos, eb.stored_vel.x, eb.stored_vel.y, eb.tag, state.frame);
    }

    // Brief 24-frame opening breath before Wave 1 materializes
    if state.spell_phase_age < 24 {
        state.clock_angle_min = 0.0;
        state.clock_angle_hour = 0.0;
        return;
    }

    // ---- 2. Wave-specific concentric Danmaku Barrier spawning ----
    match phase {
        // =====================================================================
        // WAVE 1 (60s -> 48s): 4-Fold Alternating Sapphire & Magenta Iris Arcs
        // =====================================================================
        0 => {
            let cadence: u32 = match state.difficulty {
                Difficulty::Normal => 68,
                Difficulty::Hard => 58,
                Difficulty::Lunatic => 50,
            };
            if local_t % cadence == 0 {
                let is_blue = beat % 2 == 0;
                let per_arc = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 11,
                };
                let fill = match state.difficulty {
                    Difficulty::Normal => 0.56,
                    Difficulty::Hard => 0.60,
                    Difficulty::Lunatic => 0.63,
                };
                let phase_ang = (beat as f32) * 0.41 + if is_blue { 0.0 } else { 0.39 };
                spawn_barrier_arcs(
                    commands,
                    assets,
                    player_pos,
                    286.0,
                    4,
                    per_arc,
                    fill,
                    phase_ang,
                    58.0 * sp,
                    0.42 * sp,
                    if is_blue {
                        BulletKind::ScaleBlue
                    } else {
                        BulletKind::ScaleMagenta
                    },
                    false,
                    if is_blue { 170 } else { 171 },
                    state.frame,
                );
                state.clock_angle_hour += 1.0;
                state.sfx_mask |= SFX_REWIND;
            }
        }

        // =====================================================================
        // WAVE 2 (48s -> 36s): 5-Fold Twin-Counter Nested Iris Chambers
        // =====================================================================
        1 => {
            let cadence: u32 = match state.difficulty {
                Difficulty::Normal => 98,
                Difficulty::Hard => 84,
                Difficulty::Lunatic => 74,
            };
            if local_t % cadence == 0 {
                let per_arc = match state.difficulty {
                    Difficulty::Normal => 7,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 9,
                };
                let fill = match state.difficulty {
                    Difficulty::Normal => 0.52,
                    Difficulty::Hard => 0.56,
                    Difficulty::Lunatic => 0.59,
                };
                let base_ang = (beat as f32) * 0.34;
                let swap = beat % 2 == 1;
                // Outer contracting ring
                spawn_barrier_arcs(
                    commands,
                    assets,
                    player_pos,
                    292.0,
                    5,
                    per_arc,
                    fill,
                    base_ang,
                    60.0 * sp,
                    0.46 * sp,
                    if swap {
                        BulletKind::ScaleMagenta
                    } else {
                        BulletKind::ScaleBlue
                    },
                    false,
                    if swap { 171 } else { 170 },
                    state.frame,
                );
                // Nested mid-radius counter-rotating ring offset by half a petal (pi / 5)
                spawn_barrier_arcs(
                    commands,
                    assets,
                    player_pos,
                    214.0,
                    5,
                    per_arc.saturating_sub(1).max(5),
                    fill * 0.92,
                    base_ang + TAU / 10.0,
                    52.0 * sp,
                    0.48 * sp,
                    if swap {
                        BulletKind::ScaleBlue
                    } else {
                        BulletKind::ScaleMagenta
                    },
                    false,
                    if swap { 170 } else { 171 },
                    state.frame,
                );
                state.clock_angle_hour += 1.0;
                state.sfx_mask |= SFX_REWIND;
            }
        }

        // =====================================================================
        // WAVE 3 (36s -> 24s): 3-Fold Kaleidoscope Counter-Flow (Inward + Outward)
        // =====================================================================
        2 => {
            let cadence: u32 = match state.difficulty {
                Difficulty::Normal => 86,
                Difficulty::Hard => 74,
                Difficulty::Lunatic => 64,
            };
            if local_t % cadence == 0 {
                let outer_n = match state.difficulty {
                    Difficulty::Normal => 10,
                    Difficulty::Hard => 12,
                    Difficulty::Lunatic => 14,
                };
                let inner_n = match state.difficulty {
                    Difficulty::Normal => 7,
                    Difficulty::Hard => 9,
                    Difficulty::Lunatic => 10,
                };
                let fill = match state.difficulty {
                    Difficulty::Normal => 0.56,
                    Difficulty::Hard => 0.60,
                    Difficulty::Lunatic => 0.63,
                };
                let base_ang = (beat as f32) * 0.47;
                let swap = beat % 2 == 1;
                // Outer 3-fold contracting sapphire/magenta sweep
                spawn_barrier_arcs(
                    commands,
                    assets,
                    player_pos,
                    294.0,
                    3,
                    outer_n,
                    fill,
                    base_ang,
                    62.0 * sp,
                    0.46 * sp,
                    if swap {
                        BulletKind::ScaleMagenta
                    } else {
                        BulletKind::ScaleBlue
                    },
                    false,
                    if swap { 171 } else { 170 },
                    state.frame,
                );
                // Inner 3-fold expanding counter-spiral blooming from Yukari's magic circle
                spawn_barrier_arcs(
                    commands,
                    assets,
                    player_pos,
                    50.0,
                    3,
                    inner_n,
                    fill * 0.90,
                    base_ang + TAU / 6.0,
                    56.0 * sp,
                    0.48 * sp,
                    if swap {
                        BulletKind::ScaleBlue
                    } else {
                        BulletKind::ScaleMagenta
                    },
                    false,
                    if swap { 172 } else { 173 },
                    state.frame,
                );
                state.clock_angle_hour += 1.0;
                state.sfx_mask |= SFX_REWIND;
            }
        }

        // =====================================================================
        // WAVE 4 (24s -> 12s): LuaSTG Remix — 4-Fold Boundary Fold (境界折返)
        // =====================================================================
        3 => {
            let cadence: u32 = match state.difficulty {
                Difficulty::Normal => 92,
                Difficulty::Hard => 80,
                Difficulty::Lunatic => 70,
            };
            if !in_flip_freeze && local_t % cadence == 0 {
                let outer_n = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 9,
                    Difficulty::Lunatic => 11,
                };
                let inner_n = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 7,
                    Difficulty::Lunatic => 8,
                };
                let fill = match state.difficulty {
                    Difficulty::Normal => 0.53,
                    Difficulty::Hard => 0.57,
                    Difficulty::Lunatic => 0.60,
                };
                let base_ang = (beat as f32) * 0.39;
                // Outer 4-fold CW sapphire arcs contracting inward
                spawn_barrier_arcs(
                    commands,
                    assets,
                    player_pos,
                    292.0,
                    4,
                    outer_n,
                    fill,
                    base_ang,
                    58.0 * sp,
                    0.46 * sp,
                    BulletKind::ScaleBlue,
                    true,
                    170,
                    state.frame,
                );
                // Inner 4-fold CCW magenta arcs expanding outward
                spawn_barrier_arcs(
                    commands,
                    assets,
                    player_pos,
                    52.0,
                    4,
                    inner_n,
                    fill * 0.88,
                    base_ang + TAU / 8.0,
                    54.0 * sp,
                    0.48 * sp,
                    BulletKind::ScaleMagenta,
                    false,
                    173,
                    state.frame,
                );
                state.clock_angle_hour += 1.0;
                state.sfx_mask |= SFX_REWIND;
            }
        }

        // =====================================================================
        // WAVE 5 (12s -> 0s): Deep Danmaku Barrier — 5-Fold Breathing Kaleidoscope
        // =====================================================================
        _ => {
            let cadence: u32 = match state.difficulty {
                Difficulty::Normal => 82,
                Difficulty::Hard => 70,
                Difficulty::Lunatic => 60,
            };
            if local_t % cadence == 0 {
                let outer_n = match state.difficulty {
                    Difficulty::Normal => 7,
                    Difficulty::Hard => 9,
                    Difficulty::Lunatic => 10,
                };
                let inner_n = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 7,
                    Difficulty::Lunatic => 8,
                };
                let fill = match state.difficulty {
                    Difficulty::Normal => 0.52,
                    Difficulty::Hard => 0.56,
                    Difficulty::Lunatic => 0.59,
                };
                let base_ang = (beat as f32) * 0.37;
                let swap = beat % 2 == 1;
                // Outer 5-fold breathing sapphire/magenta arcs with gleaming golden tips
                spawn_barrier_arcs(
                    commands,
                    assets,
                    player_pos,
                    298.0,
                    5,
                    outer_n,
                    fill,
                    base_ang,
                    62.0 * sp,
                    0.50 * sp,
                    if swap {
                        BulletKind::ScaleMagenta
                    } else {
                        BulletKind::ScaleBlue
                    },
                    true,
                    if swap { 175 } else { 174 },
                    state.frame,
                );
                // Inner 5-fold counter-rotating breathing petals
                spawn_barrier_arcs(
                    commands,
                    assets,
                    player_pos,
                    48.0,
                    5,
                    inner_n,
                    fill * 0.88,
                    base_ang + TAU / 10.0,
                    56.0 * sp,
                    0.52 * sp,
                    if swap {
                        BulletKind::ScaleBlue
                    } else {
                        BulletKind::ScaleMagenta
                    },
                    true,
                    if swap { 176 } else { 177 },
                    state.frame,
                );
                state.clock_angle_hour += 1.0;
                state.sfx_mask |= SFX_REWIND;
            }
        }
    }

    state.clock_angle_min += 1.0;
}
