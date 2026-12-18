//! #17 (2026-12-18) — 神宝「蓬莱玉枝 · 梦色七彩乡 ~ Jeweled Branch · Seven-Colored Paradise」
//!
//! Original Reference:
//!   Touhou 08: Imperishable Night (东方永夜抄) Stage 6B Final — Kaguya Houraisan
//!   Divine Treasure "Jeweled Branch of Hourai -Dreamlike Paradise-"
//!   (神宝「蓬莱の玉の枝 -夢色の郷-」 / 難題「蓬莱の弾の枝 -虹色の弾幕-」)
//!
//! Faithful IN Stage 6B Visuals & Architecture (PAsU8iZZuX4_hqdefault.jpg & 3AebujCWJTc_hqdefault.jpg)
//! + LuaSTG Weekly Remix ("梦色七彩乡 ~ Prismatic Branch Bifurcation"):
//!   1. Seven-Colored Concentric Jewel Spokes (七色玉环辐射, tags 190/191):
//!      Kaguya emits 7 sequential concentric rings spaced 5 frames apart in full rainbow order
//!      (Red -> Orange -> Yellow -> Green -> Cyan -> Blue -> Violet), aligned along radial spokes
//!      with gentle early curvature (0..36f) that settles into pure straight radial lanes.
//!      Alternating cycles invert spoke chirality (CW <-> CCW) and offset half a spoke pitch.
//!   2. Sweeping Hourai Branch Ribbons (蓬莱玉枝斜流, tags 192/193):
//!      From flanking lunar-branch anchors left & right of Kaguya, tapered multi-bead rainbow
//!      scale/rice ribbons sweep diagonally downward with a smooth fast-to-slow speed gradient,
//!      reproducing the luminous braided diagonal arcs weaving across the lower playfield.
//!   3. Three-Phase HP Progression (100% -> 65% -> 32% -> 0%):
//!      - Phase 1 (「虹色玉环 · Rainbow Corolla」): Serene sway under the lunar-jade full moon;
//!        7-color concentric rainbow spoke blooms + alternating left/right sweeping branch ribbons.
//!      - Phase 2 (「梦色之乡 · Dreamlike Paradise」): Imperial 3-point glide (-76 / 0 / +76),
//!        interleaved pearl-gold counter-rotating inner rings + paired simultaneous dual-flank
//!        crossing Hourai branch ribbons.
//!      - Phase 3 (LuaSTG Weekly Remix — 「玉枝分蘖 · Prismatic Branch Bifurcation」):
//!        Each 7-color mandala releases 5 radiant StarGold/StarBlue/StarGreen Hourai branch seed
//!        nodes (tag 194) that cleanly bifurcate mid-arena (strictly guarded by player distance
//!        > 88px and y > -120) into symmetric V-forks of delicate 3-bead rainbow scale twigs!

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Player, PlayerBullet, PracticeState, DT,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

const RAINBOW_ORBS: [BulletKind; 7] = [
    BulletKind::OrbRed,
    BulletKind::OrbOrange,
    BulletKind::OrbYellow,
    BulletKind::OrbGreen,
    BulletKind::OrbCyan,
    BulletKind::OrbBlue,
    BulletKind::OrbViolet,
];

const BRANCH_SCALES: [BulletKind; 6] = [
    BulletKind::ScaleGold,
    BulletKind::ScaleMagenta,
    BulletKind::ScaleGreen,
    BulletKind::ScaleBlue,
    BulletKind::RiceRed,
    BulletKind::RiceWhite,
];

const SEED_STARS: [BulletKind; 3] = [
    BulletKind::StarGold,
    BulletKind::StarBlue,
    BulletKind::StarGreen,
];

fn spawn_rainbow_ring(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    origin: Vec2,
    color_idx: usize,
    spokes: usize,
    phase: f32,
    speed: f32,
    tag: u8,
) {
    let kind = RAINBOW_ORBS[color_idx % RAINBOW_ORBS.len()];
    for k in 0..spokes {
        let a = phase + (k as f32 / spokes as f32) * TAU;
        let dir = Vec2::new(a.cos(), a.sin());
        spawn_enemy_bullet(commands, assets, kind, origin + dir * 16.0, dir * speed, tag);
    }
}

fn spawn_hourai_ribbon(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    anchor: Vec2,
    base_angle: f32,
    beads: usize,
    color_idx: usize,
    speed_lo: f32,
    speed_hi: f32,
    tag: u8,
) {
    let kind = BRANCH_SCALES[color_idx % BRANCH_SCALES.len()];
    let denom = (beads.saturating_sub(1)).max(1) as f32;
    for k in 0..beads {
        let frac = k as f32 / denom;
        let a = base_angle + (frac - 0.5) * 0.14;
        let dir = Vec2::new(a.cos(), a.sin());
        let spd = speed_lo + (speed_hi - speed_lo) * frac;
        spawn_enemy_bullet(
            commands,
            assets,
            kind,
            anchor + dir * (10.0 + frac * 14.0),
            dir * spd,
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

    let sp = match state.difficulty {
        Difficulty::Normal => 0.90_f32,
        Difficulty::Hard => 1.06_f32,
        Difficulty::Lunatic => 1.22_f32,
    };

    // ---- 1. Update curved rainbow spokes (190/191), sweeping branch ribbons (192/193),
    //         and Phase 3 Prismatic Branch Bifurcation seed nodes (194) ----
    for (ent, tf, mut eb, _) in e_bullets.iter_mut() {
        if eb.tag == 190 || eb.tag == 191 {
            // Gentle mandala spiral curve during early expansion (0..36f), then pure straight flight
            if eb.age <= 36 {
                let sign = if eb.tag == 190 { -1.0_f32 } else { 1.0_f32 };
                let taper = 1.0 - (eb.age as f32 / 36.0);
                let d_ang = sign * 0.44 * taper * DT;
                let (s, c) = d_ang.sin_cos();
                let v = eb.vel;
                eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
            }
        } else if eb.tag == 192 || eb.tag == 193 {
            // Sweeping diagonal branch curvature (0..44f), then crisp straight glide
            if eb.age <= 44 {
                let sign = if eb.tag == 192 { 1.0_f32 } else { -1.0_f32 };
                let taper = 1.0 - (eb.age as f32 / 44.0);
                let d_ang = sign * 0.30 * taper * DT;
                let (s, c) = d_ang.sin_cos();
                let v = eb.vel;
                eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
            }
        } else if eb.tag == 194 && eb.age == 34 {
            let pos = tf.translation.truncate();
            // Fairness guard: bifurcate only well above bottom dodging zone & far from player
            if pos.y > -120.0 && pos.distance_squared(player_pos) > 88.0 * 88.0 {
                let base_ang = eb.vel.y.atan2(eb.vel.x);
                let color_seed = ((pos.x.abs() as usize) + (state.frame as usize)) % 4;
                for &fork_sign in &[-1.0_f32, 1.0_f32] {
                    let kind = BRANCH_SCALES[(color_seed + if fork_sign > 0.0 { 1 } else { 0 }) % 4];
                    let fork_ang = base_ang + fork_sign * 0.46;
                    let dir = Vec2::new(fork_ang.cos(), fork_ang.sin());
                    for k in 0..3 {
                        let twig_spd = (102.0 + (k as f32) * 14.0) * sp;
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            pos + dir * (6.0 + (k as f32) * 4.0),
                            dir * twig_spd,
                            195,
                        );
                    }
                }
                spawn_particles(commands, assets, &mut state.rng, pos, 6, 125.0, 16);
                commands.entity(ent).despawn();
            } else {
                eb.tag = 195;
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
        state.clock_angle_min = 0.0;
        state.clock_angle_hour = 0.0;
        state.sfx_mask |= SFX_TIME_STOP;
        state.screen_shake = 8.5;
        state.overlay_tint = match phase {
            1 => Color::srgba(0.28, 1.08, 0.92, 0.30),
            _ => Color::srgba(1.18, 0.48, 1.28, 0.36),
        };
        spawn_shockwave(commands, assets, boss_pos, 360.0, 32);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 36, 240.0, 28);
    }

    if state.spell_phase_age < 24 {
        state.boss_target = Vec2::new(0.0, 152.0);
        state.clock_angle_min = 0.0;
        state.clock_angle_hour = 0.0;
        return;
    }

    let local_t = state.clock_angle_min as u32;
    let beat = state.clock_angle_hour as u32;

    let spokes: usize = match state.difficulty {
        Difficulty::Normal => 16,
        Difficulty::Hard => 20,
        Difficulty::Lunatic => 24,
    };
    let ribbon_beads: usize = match state.difficulty {
        Difficulty::Normal => 5,
        Difficulty::Hard => 6,
        Difficulty::Lunatic => 7,
    };

    match phase {
        // =====================================================================
        // PHASE 1 (100% -> 65%): 虹色玉环 · Rainbow Corolla
        // =====================================================================
        0 => {
            let sway_x = (local_t as f32 * 0.017).sin() * 38.0;
            let sway_y = 152.0 + (local_t as f32 * 0.034).sin() * 8.0;
            state.boss_target = Vec2::new(sway_x, sway_y);

            // 7-color concentric rainbow bloom every 108f (Normal) / 94f (Hard) / 82f (Lunatic)
            let cycle_len: u32 = match state.difficulty {
                Difficulty::Normal => 108,
                Difficulty::Hard => 94,
                Difficulty::Lunatic => 82,
            };
            let t_in_cycle = local_t % cycle_len;
            let cyc_idx = local_t / cycle_len;
            let cw = cyc_idx % 2 == 0;

            // Emit 7 concentric rings spaced 5 frames apart: Red -> Orange -> ... -> Violet!
            if t_in_cycle < 35 && t_in_cycle % 5 == 0 {
                let ring_i = (t_in_cycle / 5) as usize;
                let spoke_step = TAU / (spokes as f32);
                let base_phase = (cyc_idx as f32) * (0.5 * spoke_step + 0.13)
                    + (if cw { 1.0_f32 } else { -1.0_f32 }) * (ring_i as f32) * 0.032;
                let ring_spd = (138.0 - (ring_i as f32) * 4.5) * sp;
                spawn_rainbow_ring(
                    commands,
                    assets,
                    boss_pos,
                    ring_i,
                    spokes,
                    base_phase,
                    ring_spd,
                    if cw { 190 } else { 191 },
                );
                if ring_i == 0 {
                    spawn_shockwave(commands, assets, boss_pos, 220.0, 22);
                    state.sfx_mask |= SFX_REWIND;
                    state.clock_angle_hour += 1.0;
                }
            }

            // Alternating flanking Hourai Branch ribbons between rainbow blooms
            if t_in_cycle == 48 {
                let left_side = cyc_idx % 2 == 0;
                let anchor = boss_pos + Vec2::new(if left_side { -112.0 } else { 112.0 }, -26.0);
                let aim = (player_pos - anchor).y.atan2((player_pos - anchor).x);
                let fan_offsets = [-0.30_f32, 0.0, 0.30];
                for (j, &off) in fan_offsets.iter().enumerate() {
                    spawn_hourai_ribbon(
                        commands,
                        assets,
                        anchor,
                        aim + off,
                        ribbon_beads,
                        (beat as usize) + j,
                        132.0 * sp,
                        186.0 * sp,
                        if left_side { 192 } else { 193 },
                    );
                }
                spawn_particles(commands, assets, &mut state.rng, anchor, 10, 145.0, 18);
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }

        // =====================================================================
        // PHASE 2 (65% -> 32%): 梦色之乡 · Dreamlike Paradise
        // =====================================================================
        1 => {
            let anchors = [
                Vec2::new(0.0, 152.0),
                Vec2::new(-76.0, 142.0),
                Vec2::new(76.0, 142.0),
            ];
            let anchor_idx = ((local_t / 156) as usize) % anchors.len();
            state.boss_target = anchors[anchor_idx];

            let cycle_len: u32 = match state.difficulty {
                Difficulty::Normal => 98,
                Difficulty::Hard => 86,
                Difficulty::Lunatic => 76,
            };
            let t_in_cycle = local_t % cycle_len;
            let cyc_idx = local_t / cycle_len;
            let cw = cyc_idx % 2 == 0;

            // 7-color concentric rainbow mandala
            if t_in_cycle < 35 && t_in_cycle % 5 == 0 {
                let ring_i = (t_in_cycle / 5) as usize;
                let spoke_step = TAU / (spokes as f32);
                let base_phase = (cyc_idx as f32) * (0.5 * spoke_step + 0.19)
                    + (if cw { 1.0_f32 } else { -1.0_f32 }) * (ring_i as f32) * 0.038;
                let ring_spd = (146.0 - (ring_i as f32) * 4.8) * sp;
                spawn_rainbow_ring(
                    commands,
                    assets,
                    boss_pos,
                    ring_i,
                    spokes,
                    base_phase,
                    ring_spd,
                    if cw { 190 } else { 191 },
                );
                if ring_i == 0 {
                    spawn_shockwave(commands, assets, boss_pos, 240.0, 22);
                    state.sfx_mask |= SFX_REWIND;
                    state.clock_angle_hour += 1.0;
                }
            }

            // Counter-rotating inner pearl-gold / cyan ring mid-cycle
            if t_in_cycle == 46 {
                let inner_spokes = spokes / 2 + 2;
                let inner_color = if cyc_idx % 2 == 0 { 2 } else { 4 }; // Yellow / Cyan
                spawn_rainbow_ring(
                    commands,
                    assets,
                    boss_pos,
                    inner_color,
                    inner_spokes,
                    (cyc_idx as f32) * 0.37,
                    112.0 * sp,
                    if cw { 191 } else { 190 },
                );
            }

            // Paired simultaneous twin-flank crossing Hourai branch ribbons!
            if t_in_cycle == 56 {
                for (side_idx, &sx) in [-118.0_f32, 118.0_f32].iter().enumerate() {
                    let anchor = boss_pos + Vec2::new(sx, -24.0);
                    let aim = (player_pos - anchor).y.atan2((player_pos - anchor).x);
                    let offsets = [-0.24_f32, 0.24];
                    for (j, &off) in offsets.iter().enumerate() {
                        spawn_hourai_ribbon(
                            commands,
                            assets,
                            anchor,
                            aim + off,
                            ribbon_beads,
                            (beat as usize) + side_idx * 2 + j,
                            136.0 * sp,
                            194.0 * sp,
                            if side_idx == 0 { 192 } else { 193 },
                        );
                    }
                    spawn_particles(commands, assets, &mut state.rng, anchor, 8, 135.0, 16);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }

        // =====================================================================
        // PHASE 3 (32% -> 0%): LuaSTG Remix — 玉枝分蘖 · Prismatic Branch Bifurcation
        // =====================================================================
        _ => {
            let sway_x = (local_t as f32 * 0.024).sin() * 44.0;
            state.boss_target = Vec2::new(sway_x, 148.0);

            let cycle_len: u32 = match state.difficulty {
                Difficulty::Normal => 92,
                Difficulty::Hard => 80,
                Difficulty::Lunatic => 70,
            };
            let t_in_cycle = local_t % cycle_len;
            let cyc_idx = local_t / cycle_len;
            let cw = cyc_idx % 2 == 0;

            // Rapid 7-color rainbow jewel mandala (4f spacing!)
            if t_in_cycle < 28 && t_in_cycle % 4 == 0 {
                let ring_i = (t_in_cycle / 4) as usize;
                let spoke_step = TAU / (spokes as f32);
                let base_phase = (cyc_idx as f32) * (0.5 * spoke_step + 0.23)
                    + (if cw { 1.0_f32 } else { -1.0_f32 }) * (ring_i as f32) * 0.042;
                let ring_spd = (152.0 - (ring_i as f32) * 5.0) * sp;
                spawn_rainbow_ring(
                    commands,
                    assets,
                    boss_pos,
                    ring_i,
                    spokes,
                    base_phase,
                    ring_spd,
                    if cw { 190 } else { 191 },
                );
                if ring_i == 0 {
                    spawn_shockwave(commands, assets, boss_pos, 265.0, 24);
                    state.sfx_mask |= SFX_REWIND;
                    state.clock_angle_hour += 1.0;
                }
            }

            // LuaSTG Weekly Climax: 5 Prismatic Branch Seed Nodes (tag 194) that bifurcate
            // cleanly into glowing V-fork crystal twigs mid-arena!
            if t_in_cycle == 36 {
                let seeds: usize = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 6,
                };
                let aim_down = -std::f32::consts::FRAC_PI_2;
                let half = (seeds.saturating_sub(1)) as f32 * 0.5;
                let spread = 0.42_f32;
                let jitter = if cyc_idx % 2 == 0 { 0.08_f32 } else { -0.08_f32 };
                for k in 0..seeds {
                    let a = aim_down + ((k as f32) - half) * spread + jitter;
                    let dir = Vec2::new(a.cos(), a.sin());
                    let star_kind = SEED_STARS[(k + (cyc_idx as usize)) % SEED_STARS.len()];
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        star_kind,
                        boss_pos + dir * 22.0,
                        dir * (148.0 * sp),
                        194,
                    );
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            // Flanking Hourai Branch ribbons closing the weave
            if t_in_cycle == 54 {
                let left_side = cyc_idx % 2 == 0;
                let anchor = boss_pos + Vec2::new(if left_side { -122.0 } else { 122.0 }, -20.0);
                let aim = (player_pos - anchor).y.atan2((player_pos - anchor).x);
                for (j, &off) in [-0.26_f32, 0.0, 0.26].iter().enumerate() {
                    spawn_hourai_ribbon(
                        commands,
                        assets,
                        anchor,
                        aim + off,
                        ribbon_beads,
                        (beat as usize) + j + 1,
                        140.0 * sp,
                        198.0 * sp,
                        if left_side { 192 } else { 193 },
                    );
                }
                spawn_particles(commands, assets, &mut state.rng, anchor, 10, 145.0, 16);
            }
        }
    }

    state.clock_angle_min += 1.0;
}
