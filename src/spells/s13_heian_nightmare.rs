//! #13 (2026-12-17) — 「平安京的恶梦 · 碁盘幻境 ~ Nightmare of Heiankyou · Grid Phantasm」
//!
//! Original Reference:
//!   Touhou 12: Undefined Fantastic Object (东方星莲船) Stage Extra Survival — Nue Houjuu
//!   "Nightmare of Heiankyou" (「平安京の悪夢」)
//!
//! Faithful UFO Extra 3-Phase Survival Architecture (heian_1..6.jpg) + LuaSTG Weekly Remix:
//!   60-second pure survival card (is_survival = true), three 20s phases faithfully reproducing
//!   all six sequential THBWiki frames:
//!     1. Phase 1 (60s -> 40s, heian_1..2.jpg):
//!        6 vertical crimson lasers lock the arena into corridors while giant blinding-white
//!        UFO capsules glide straight down aimed corridors; as lasers extinguish, every bar
//!        shatters into staggered vertical twin-orb columns drifting Left & Right!
//!     2. Phase 2 (40s -> 20s, heian_3..4.jpg):
//!        6 horizontal crimson lasers band the screen while twin horizontal blinding-white
//!        capsules glide across bands; every bar shatters into staggered horizontal twin-orb
//!        rows drifting Up & Down!
//!     3. Phase 3 (20s -> 0s, heian_5..6.jpg):
//!        The full Heiankyou 5x6 crimson chessboard grid (碁盤の目) flashes across the arena
//!        and shatters simultaneously into 4-way intersecting crimson twin-orb lattices!
//!   LuaSTG Weekly Remix ("碁盘幻境 ~ Grid Phantasm"):
//!     - Undefined Shift (正体不明の位移): Grid bars alternate half-cell offset every cycle so
//!       static camping is impossible and every hairline telegraph demands crisp repositioning.
//!     - Chimera Mirage (final 10s climax): Occasional diagonal cyan-violet flank lasers slash
//!       across outer chessboard corners to heighten the finale without trapping center lanes.

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Player, PlayerBullet, PracticeState,
    HALF_H, HALF_W,
};
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

/// Spawns a seamless blinding-white UFO capsule pillar made of 5 overlapping WhiteCapsule discs
/// moving rigidly along `vel`, giving both the exact heian_1..4.jpg silhouette and an exact
/// stadium-capsule hitbox.
fn spawn_white_capsule_pillar(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    head_pos: Vec2,
    vel: Vec2,
) {
    let dir = vel.normalize_or_zero();
    for i in 0..5 {
        let pos = head_pos - dir * (i as f32 * 24.0);
        spawn_enemy_bullet(commands, assets, BulletKind::WhiteCapsule, pos, vel, 150);
    }
}

/// Computes the 6 vertical laser X coordinates for Phase 1 (`shifted` offsets by half a corridor).
fn phase1_xs(shifted: bool) -> [f32; 6] {
    let base = if shifted { -198.0_f32 } else { -220.0_f32 };
    let step = 88.0_f32;
    [
        base,
        base + step,
        base + step * 2.0,
        base + step * 3.0,
        base + step * 4.0,
        base + step * 5.0,
    ]
}

/// Computes the 6 horizontal laser Y coordinates for Phase 2 (`shifted` offsets by half a band).
fn phase2_ys(shifted: bool) -> [f32; 6] {
    let base = if shifted { -225.0_f32 } else { -265.0_f32 };
    let step = 98.0_f32;
    [
        base,
        base + step,
        base + step * 2.0,
        base + step * 3.0,
        base + step * 4.0,
        base + step * 5.0,
    ]
}

/// Computes the 5 vertical & 6 horizontal chessboard coordinates for Phase 3 (heian_5..6.jpg).
fn phase3_grid(shifted: bool) -> ([f32; 5], [f32; 6]) {
    let vx0 = if shifted { -168.0_f32 } else { -192.0_f32 };
    let vstep = 96.0_f32;
    let xs = [
        vx0,
        vx0 + vstep,
        vx0 + vstep * 2.0,
        vx0 + vstep * 3.0,
        vx0 + vstep * 4.0,
    ];
    let hy0 = if shifted { -225.0_f32 } else { -265.0_f32 };
    let hstep = 100.0_f32;
    let ys = [
        hy0,
        hy0 + hstep,
        hy0 + hstep * 2.0,
        hy0 + hstep * 3.0,
        hy0 + hstep * 4.0,
        hy0 + hstep * 5.0,
    ];
    (xs, ys)
}

/// Shatters a vertical laser at `lx` into staggered vertical twin-orb pairs drifting Left & Right.
fn shatter_vertical_bar(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    lx: f32,
    spacing: f32,
    stagger: f32,
    drift_speed: f32,
    player_pos: Vec2,
) {
    let mut y = -HALF_H + 18.0 + stagger;
    while y <= HALF_H - 18.0 {
        for &dy in &[-6.2_f32, 6.2_f32] {
            let p = Vec2::new(lx, y + dy);
            if p.distance_squared(player_pos) > 28.0 * 28.0 {
                spawn_enemy_bullet(commands, assets, BulletKind::OrbRed, p, Vec2::new(-drift_speed, 0.0), 0);
                spawn_enemy_bullet(commands, assets, BulletKind::OrbRed, p, Vec2::new(drift_speed, 0.0), 0);
            }
        }
        y += spacing;
    }
}

/// Shatters a horizontal laser at `ly` into staggered horizontal twin-orb pairs drifting Up & Down.
fn shatter_horizontal_bar(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    ly: f32,
    spacing: f32,
    stagger: f32,
    drift_speed: f32,
    player_pos: Vec2,
) {
    let mut x = -HALF_W + 18.0 + stagger;
    while x <= HALF_W - 18.0 {
        for &dx in &[-6.2_f32, 6.2_f32] {
            let p = Vec2::new(x + dx, ly);
            if p.distance_squared(player_pos) > 28.0 * 28.0 {
                spawn_enemy_bullet(commands, assets, BulletKind::OrbRed, p, Vec2::new(0.0, -drift_speed), 0);
                spawn_enemy_bullet(commands, assets, BulletKind::OrbRed, p, Vec2::new(0.0, drift_speed), 0);
            }
        }
        x += spacing;
    }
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
    // Nue looms high at the very top edge as an intangible nightmare phantom
    state.boss_target = Vec2::new(0.0, 272.0);

    if state.spell_phase_age < 24 {
        state.clock_angle_min = 0.0; // phase-local frame timer
        state.clock_angle_hour = 0.0; // phase-local cycle index
        return;
    }

    let sp = state.difficulty.bullet_speed();

    // 3 authentic 20-second survival phases (60s -> 40s -> 20s -> 0s)
    let phase: u32 = if state.timer <= 20.0 {
        2
    } else if state.timer <= 40.0 {
        1
    } else {
        0
    };

    if phase > state.cycle_idx {
        state.cycle_idx = phase;
        state.clock_angle_min = 0.0;
        state.clock_angle_hour = 0.0;
        state.sfx_mask |= SFX_TIME_STOP;
        state.screen_shake = 8.5;
        state.overlay_tint = match phase {
            1 => Color::srgba(1.18, 0.16, 0.42, 0.34),
            _ => Color::srgba(0.95, 0.12, 0.65, 0.40),
        };
        spawn_shockwave(commands, assets, boss_pos, 360.0, 32);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 32, 230.0, 28);
    }

    let local_t = state.clock_angle_min as u32;
    let cyc = state.clock_angle_hour as u32;
    let shifted = cyc % 2 == 1;

    match phase {
        // =====================================================================
        // PHASE 1 (60s -> 40s): Vertical Crimson Bars + Vertical White Capsules
        // =====================================================================
        0 => {
            const CYCLE1: u32 = 152;
            const TELE1: u32 = 36;
            const ACT1: u32 = 30;
            const FADE1: u32 = 12;
            let xs = phase1_xs(shifted);

            if local_t == 0 {
                for &lx in &xs {
                    spawn_laser(
                        commands,
                        assets,
                        Vec2::new(lx, HALF_H + 8.0),
                        -FRAC_PI_2,
                        0.0,
                        0,
                        2.0 * HALF_H + 16.0,
                        7.2,
                        TELE1,
                        ACT1,
                        FADE1,
                        false,
                    );
                }
                state.sfx_mask |= SFX_REWIND;
            }

            if local_t == 12 {
                // Find corridor midpoint closest to player_pos.x for authentic aimed capsule dive!
                let mut best_cx = 0.0_f32;
                let mut best_d = f32::MAX;
                for k in 0..5 {
                    let cx = (xs[k] + xs[k + 1]) * 0.5;
                    let d = (cx - player_pos.x).abs();
                    if d < best_d {
                        best_d = d;
                        best_cx = cx;
                    }
                }
                let cap_spd = 215.0 * sp;
                spawn_white_capsule_pillar(
                    commands,
                    assets,
                    Vec2::new(best_cx, HALF_H + 36.0),
                    Vec2::new(0.0, -cap_spd),
                );
                // Hard/Lunatic: second flanking capsule 2 corridors over
                if !matches!(state.difficulty, Difficulty::Normal) {
                    let alt_cx = if best_cx >= 0.0 {
                        (best_cx - 176.0).max(-180.0)
                    } else {
                        (best_cx + 176.0).min(180.0)
                    };
                    spawn_white_capsule_pillar(
                        commands,
                        assets,
                        Vec2::new(alt_cx, HALF_H + 78.0),
                        Vec2::new(0.0, -cap_spd * 0.94),
                    );
                }
            }

            if local_t == TELE1 + ACT1 {
                let spacing = match state.difficulty {
                    Difficulty::Normal => 66.0,
                    Difficulty::Hard => 56.0,
                    Difficulty::Lunatic => 48.0,
                };
                let drift = 74.0 * sp;
                for (k, &lx) in xs.iter().enumerate() {
                    let stag = if k % 2 == 0 { 0.0 } else { spacing * 0.5 };
                    shatter_vertical_bar(commands, assets, lx, spacing, stag, drift, player_pos);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
                state.screen_shake = 4.0;
            }

            if local_t + 1 >= CYCLE1 {
                state.clock_angle_min = 0.0;
                state.clock_angle_hour += 1.0;
            } else {
                state.clock_angle_min += 1.0;
            }
        }

        // =====================================================================
        // PHASE 2 (40s -> 20s): Horizontal Crimson Bars + Horizontal Capsules
        // =====================================================================
        1 => {
            const CYCLE2: u32 = 158;
            const TELE2: u32 = 38;
            const ACT2: u32 = 30;
            const FADE2: u32 = 12;
            let ys = phase2_ys(shifted);

            if local_t == 0 {
                for &ly in &ys {
                    spawn_laser(
                        commands,
                        assets,
                        Vec2::new(-HALF_W - 8.0, ly),
                        0.0,
                        0.0,
                        0,
                        2.0 * HALF_W + 16.0,
                        7.2,
                        TELE2,
                        ACT2,
                        FADE2,
                        false,
                    );
                }
                state.sfx_mask |= SFX_REWIND;
            }

            if local_t == 12 {
                // Find horizontal band midpoint closest to player_pos.y (heian_3..4.jpg!)
                let mut best_idx = 0usize;
                let mut best_d = f32::MAX;
                for k in 0..5 {
                    let cy = (ys[k] + ys[k + 1]) * 0.5;
                    let d = (cy - player_pos.y).abs();
                    if d < best_d {
                        best_d = d;
                        best_idx = k;
                    }
                }
                let cy1 = (ys[best_idx] + ys[best_idx + 1]) * 0.5;
                let alt_idx = (best_idx + 2) % 5;
                let cy2 = (ys[alt_idx] + ys[alt_idx + 1]) * 0.5;
                let dir_sign = if cyc % 2 == 0 { 1.0_f32 } else { -1.0_f32 };
                let cap_spd = 210.0 * sp;

                spawn_white_capsule_pillar(
                    commands,
                    assets,
                    Vec2::new(-dir_sign * (HALF_W + 38.0), cy1),
                    Vec2::new(dir_sign * cap_spd, 0.0),
                );
                spawn_white_capsule_pillar(
                    commands,
                    assets,
                    Vec2::new(dir_sign * (HALF_W + 64.0), cy2),
                    Vec2::new(-dir_sign * cap_spd * 0.94, 0.0),
                );
            }

            if local_t == TELE2 + ACT2 {
                let spacing = match state.difficulty {
                    Difficulty::Normal => 66.0,
                    Difficulty::Hard => 56.0,
                    Difficulty::Lunatic => 48.0,
                };
                let drift = 74.0 * sp;
                for (k, &ly) in ys.iter().enumerate() {
                    let stag = if k % 2 == 0 { 0.0 } else { spacing * 0.5 };
                    shatter_horizontal_bar(commands, assets, ly, spacing, stag, drift, player_pos);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
                state.screen_shake = 4.0;
            }

            if local_t + 1 >= CYCLE2 {
                state.clock_angle_min = 0.0;
                state.clock_angle_hour += 1.0;
            } else {
                state.clock_angle_min += 1.0;
            }
        }

        // =====================================================================
        // PHASE 3 (20s -> 0s): Full Heiankyou 5x6 Chessboard Grid + 4-Way Shatter
        // =====================================================================
        _ => {
            const CYCLE3: u32 = 172;
            const TELE3: u32 = 44;
            const ACT3: u32 = 28;
            const FADE3: u32 = 12;
            let (xs, ys) = phase3_grid(shifted);

            if local_t == 0 {
                for &lx in &xs {
                    spawn_laser(
                        commands,
                        assets,
                        Vec2::new(lx, HALF_H + 8.0),
                        -FRAC_PI_2,
                        0.0,
                        0,
                        2.0 * HALF_H + 16.0,
                        7.0,
                        TELE3,
                        ACT3,
                        FADE3,
                        false,
                    );
                }
                for &ly in &ys {
                    spawn_laser(
                        commands,
                        assets,
                        Vec2::new(-HALF_W - 8.0, ly),
                        0.0,
                        0.0,
                        0,
                        2.0 * HALF_W + 16.0,
                        7.0,
                        TELE3,
                        ACT3,
                        FADE3,
                        false,
                    );
                }
                state.sfx_mask |= SFX_REWIND;
            }

            if local_t == TELE3 + ACT3 {
                let spacing = match state.difficulty {
                    Difficulty::Normal => 86.0,
                    Difficulty::Hard => 72.0,
                    Difficulty::Lunatic => 62.0,
                };
                let drift = 66.0 * sp;
                for (k, &lx) in xs.iter().enumerate() {
                    let stag = if k % 2 == 0 { 0.0 } else { spacing * 0.5 };
                    shatter_vertical_bar(commands, assets, lx, spacing, stag, drift, player_pos);
                }
                for (k, &ly) in ys.iter().enumerate() {
                    let stag = if k % 2 == 0 { 0.0 } else { spacing * 0.5 };
                    shatter_horizontal_bar(commands, assets, ly, spacing, stag, drift, player_pos);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
                state.screen_shake = 5.5;
            }

            // Chimera Mirage climax (final 10s): diagonal cyan flank lasers across outer corners
            if state.timer <= 10.5 && local_t == 94 {
                spawn_laser(
                    commands,
                    assets,
                    Vec2::new(-HALF_W, HALF_H - 40.0),
                    -0.62,
                    0.0,
                    0,
                    680.0,
                    6.2,
                    42,
                    22,
                    12,
                    true,
                );
                spawn_laser(
                    commands,
                    assets,
                    Vec2::new(HALF_W, HALF_H - 40.0),
                    -(std::f32::consts::PI - 0.62),
                    0.0,
                    0,
                    680.0,
                    6.2,
                    42,
                    22,
                    12,
                    true,
                );
                state.sfx_mask |= SFX_REWIND;
            }

            if local_t + 1 >= CYCLE3 {
                state.clock_angle_min = 0.0;
                state.clock_angle_hour += 1.0;
            } else {
                state.clock_angle_min += 1.0;
            }
        }
    }
}
