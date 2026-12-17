//! #09 (2026-12-17) — 禁弹「碎裂星虹 ~ Starbow Break · Prism Rupture」
//!
//! Original Reference:
//!   Touhou 06: Embodiment of Scarlet Devil (东方红魔乡) Stage Extra — Flandre Scarlet
//!   Taboo "Starbow Break" (禁弾「スターボウブレイク」)
//!
//! Faithful EoSD Extra 3-Beat Choreography (th06028/01..03.jpg) + LuaSTG Weekly Remix:
//!   1. Beat 1 (Center, 01.jpg): Twin symmetric 6-color arching rainbow wings erupt upward
//!      and outward from Flandre — Yellow/Orange/Red on the left, Green/Cyan/Violet on the
//!      right — decelerating to a luminous apogee before breaking into rainbow starfall.
//!   2. Beat 2 (Upper-Right, 02.jpg): Flandre glides upper-right as a sweeping 7-color
//!      diagonal rainbow ribbon (R-O-Y-G-C-B-V) rises from left-mid to upper-right and
//!      cascades down.
//!   3. Beat 3 (Upper-Left, 03.jpg): Mirrored 7-color diagonal rainbow ribbon sweeps from
//!      right-mid to upper-left before shattering into shimmering starfall.
//!   4. LuaSTG Weekly Remix ("Prism Rupture / Relativistic Doppler"):
//!      - Wavelength-dependent Doppler horizontal drift fans each breaking rainbow apart
//!        (flipping chirality every cycle) — eliminating EoSD's static safespot while keeping
//!        pure, readable micro-dodging.
//!      - On return to center, Flandre squeezes the scarlet "eye" to unleash a speed-layered
//!        7-color aimed Starbow Cross-Ray and a golden starlight shatter halo.

use crate::bridge::{SFX_REWIND, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Player, PlayerBullet, PracticeState, DT,
};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

const CYCLE_LEN: u32 = 390; // 6.50s 3-beat Extra symphony
const RAINBOW: [BulletKind; 7] = [
    BulletKind::OrbRed,
    BulletKind::OrbOrange,
    BulletKind::OrbYellow,
    BulletKind::OrbGreen,
    BulletKind::OrbCyan,
    BulletKind::OrbBlue,
    BulletKind::OrbViolet,
];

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
    state.clock_angle_min = 0.0;

    let sp = state.difficulty.bullet_speed();

    // ---- Physics update for all Starbow Break rainbow orbs (tag 90..=103) ----
    let drift_scale = match state.difficulty {
        Difficulty::Normal => 12.0,
        Difficulty::Hard => 16.5,
        Difficulty::Lunatic => 20.5,
    };
    let gravity = 245.0 * sp;

    for (_, _, mut eb, _) in e_bullets.iter_mut() {
        if (90..=103).contains(&eb.tag) {
            let (cidx, dsign) = if eb.tag >= 97 {
                (eb.tag - 97, -1.0_f32)
            } else {
                (eb.tag - 90, 1.0_f32)
            };
            if eb.age < 34 {
                // Upward/outward fountain bloom slowing cleanly to crisp apogee
                eb.vel *= 0.922;
            } else {
                // Break into Relativistic Doppler starfall
                let wavelength = (cidx as f32) - 3.0; // -3 (Red) .. 0 (Green) .. +3 (Violet)
                let target_vx = dsign * wavelength * drift_scale;
                let max_fall = (182.0 + ((cidx % 3) as f32) * 16.0) * sp;
                eb.vel.x += (target_vx - eb.vel.x) * 0.085;
                eb.vel.y = (eb.vel.y - gravity * DT).max(-max_fall);
            }
        }
    }

    if state.spell_phase_age < 24 {
        state.boss_target = Vec2::new(0.0, 155.0);
        return;
    }

    let t = state.spell_phase_age - 24;
    let cf = t % CYCLE_LEN;
    let cycle = t / CYCLE_LEN;
    state.cycle_idx = cycle;

    // Flip Doppler dispersion chirality on alternating cycles
    let tag_base: u8 = if cycle % 2 == 0 { 90 } else { 97 };

    // Boss choreography matching th06028/01..03.jpg: Center -> Upper-Right -> Upper-Left -> Center
    state.boss_target = if cf < 104 {
        Vec2::new(0.0, 155.0)
    } else if cf < 238 {
        Vec2::new(118.0, 178.0)
    } else if cf < 344 {
        Vec2::new(-118.0, 178.0)
    } else {
        Vec2::new(0.0, 155.0)
    };

    // =========================================================================
    // BEAT 1 (01.jpg): Center Twin Symmetric 6-Color Rainbow Wings
    //   Left wing (top->bottom): Yellow, Orange, Red
    //   Right wing (top->bottom): Green, Cyan, Violet
    // =========================================================================
    let wing_steps: u32 = match state.difficulty {
        Difficulty::Normal => 8,
        Difficulty::Hard => 10,
        Difficulty::Lunatic => 12,
    };
    if cf >= 12 && (cf - 12) % 4 == 0 {
        let s = (cf - 12) / 4;
        if s < wing_steps {
            if s == 0 {
                state.sfx_mask |= SFX_REWIND;
                spawn_shockwave(commands, assets, boss_pos, 195.0, 22);
            }
            let frac = (s as f32) / (wing_steps.saturating_sub(1).max(1) as f32);
            let launch_scale = 0.88 + 0.14 * sp;

            // Left wing: Yellow (2), Orange (1), Red (0)
            for (band_i, &cidx) in [2usize, 1, 0].iter().enumerate() {
                let ang = PI * (0.56 + 0.085 * (band_i as f32)) + frac * 0.44;
                let v0 = (145.0 + frac * 225.0 + (band_i as f32) * 22.0) * launch_scale;
                let vel = Vec2::new(ang.cos() * v0, ang.sin() * v0);
                spawn_enemy_bullet(
                    commands,
                    assets,
                    RAINBOW[cidx],
                    boss_pos + Vec2::new(-10.0, 6.0),
                    vel,
                    tag_base + cidx as u8,
                );
            }

            // Right wing: Green (3), Cyan (4), Violet (6)
            for (band_i, &cidx) in [3usize, 4, 6].iter().enumerate() {
                let ang = PI - (PI * (0.56 + 0.085 * (band_i as f32)) + frac * 0.44);
                let v0 = (145.0 + frac * 225.0 + (band_i as f32) * 22.0) * launch_scale;
                let vel = Vec2::new(ang.cos() * v0, ang.sin() * v0);
                spawn_enemy_bullet(
                    commands,
                    assets,
                    RAINBOW[cidx],
                    boss_pos + Vec2::new(10.0, 6.0),
                    vel,
                    tag_base + cidx as u8,
                );
            }
        }
    }

    // =========================================================================
    // BEAT 2 (02.jpg): Upper-Right 7-Color Diagonal Rainbow Sweep (left-mid -> upper-right)
    // =========================================================================
    let sweep_steps: u32 = match state.difficulty {
        Difficulty::Normal => 9,
        Difficulty::Hard => 12,
        Difficulty::Lunatic => 15,
    };
    if cf >= 132 && (cf - 132) % 4 == 0 {
        let s = (cf - 132) / 4;
        if s < sweep_steps {
            if s == 0 {
                state.sfx_mask |= SFX_REWIND;
                spawn_particles(commands, assets, &mut state.rng, boss_pos, 16, 175.0, 20);
            }
            let frac = (s as f32) / (sweep_steps.saturating_sub(1).max(1) as f32);
            let anchor = Vec2::new(-198.0 + 400.0 * frac, 56.0 + 168.0 * frac);
            let launch_scale = 0.85 + 0.15 * sp;

            for cidx in 0..7usize {
                let band_off = (cidx as f32) - 3.0;
                let pos = (anchor + Vec2::new(band_off * 6.0, -band_off * 14.0))
                    .clamp(Vec2::new(-225.0, -40.0), Vec2::new(225.0, 290.0));
                let vel = Vec2::new(
                    -28.0 + band_off * 14.0,
                    128.0 + ((6 - cidx) as f32) * 12.0,
                ) * launch_scale;
                spawn_enemy_bullet(
                    commands,
                    assets,
                    RAINBOW[cidx],
                    pos,
                    vel,
                    tag_base + cidx as u8,
                );
            }
        }
    }

    // =========================================================================
    // BEAT 3 (03.jpg): Upper-Left Mirrored 7-Color Diagonal Rainbow Sweep (right-mid -> upper-left)
    // =========================================================================
    if cf >= 264 && (cf - 264) % 4 == 0 {
        let s = (cf - 264) / 4;
        if s < sweep_steps {
            if s == 0 {
                state.sfx_mask |= SFX_REWIND;
                spawn_particles(commands, assets, &mut state.rng, boss_pos, 16, 175.0, 20);
            }
            let frac = (s as f32) / (sweep_steps.saturating_sub(1).max(1) as f32);
            let anchor = Vec2::new(198.0 - 400.0 * frac, 56.0 + 168.0 * frac);
            let launch_scale = 0.85 + 0.15 * sp;

            for cidx in 0..7usize {
                let band_off = (cidx as f32) - 3.0;
                let pos = (anchor + Vec2::new(-band_off * 6.0, -band_off * 14.0))
                    .clamp(Vec2::new(-225.0, -40.0), Vec2::new(225.0, 290.0));
                let vel = Vec2::new(
                    28.0 - band_off * 14.0,
                    128.0 + ((6 - cidx) as f32) * 12.0,
                ) * launch_scale;
                spawn_enemy_bullet(
                    commands,
                    assets,
                    RAINBOW[cidx],
                    pos,
                    vel,
                    tag_base + cidx as u8,
                );
            }
        }
    }

    // =========================================================================
    // PRISM RUPTURE PULSE: Scarlet "Eye" Shatter Cross-Ray + Golden Star Halo
    // =========================================================================
    if cf == 364 {
        state.sfx_mask |= SFX_TIME_STOP;
        state.screen_shake = 6.5;
        state.overlay_tint = Color::srgba(1.15, 0.18, 0.30, 0.28);
        spawn_shockwave(commands, assets, boss_pos, 260.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 24, 210.0, 24);

        let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
        let ray_offsets: &[f32] = match state.difficulty {
            Difficulty::Normal => &[0.0],
            Difficulty::Hard => &[-0.25, 0.0, 0.25],
            Difficulty::Lunatic => &[-0.40, -0.20, 0.0, 0.20, 0.40],
        };
        for &off in ray_offsets {
            let a = aim + off;
            let dir = Vec2::new(a.cos(), a.sin());
            for cidx in 0..7usize {
                let spd = (145.0 + (cidx as f32) * 18.0) * sp;
                spawn_enemy_bullet(commands, assets, RAINBOW[cidx], boss_pos, dir * spd, 0);
            }
        }

        let star_ways: usize = match state.difficulty {
            Difficulty::Normal => 12,
            Difficulty::Hard => 16,
            Difficulty::Lunatic => 20,
        };
        let spin = (cycle as f32) * 0.27;
        for k in 0..star_ways {
            let a = spin + (k as f32 / star_ways as f32) * TAU;
            let vel = Vec2::new(a.cos(), a.sin()) * (118.0 * sp);
            spawn_enemy_bullet(commands, assets, BulletKind::StarGold, boss_pos, vel, 0);
        }
    }
}
