//! #06 (2026-12-17) — 核热「地底潮汐太阳 ~ Tidal Subterranean Sun」
//!
//! Original Reference:
//!   Touhou 11: Subterranean Animism (东方地灵殿) Stage 6 Final — Utsuho Reiuji
//!   "Subterranean Sun" (「サブタレイニアンサン」 / 「地獄の人工太陽」)
//!
//! Faithful SA Mechanics (THBWiki + sun_1/2/3.jpg) + LuaSTG Weekly Remix ("潮汐核聚变"):
//!   1. 4-Stage Expanding Central Sun (100% -> 75% -> 50% -> 25% HP):
//!      Blazing HDR fusion core centered at (0, 44) over a rotating radiation trefoil (☢),
//!      growing across 4 stages (core radius 40 -> 56 -> 72 -> 88 px) with escalating gravity.
//!   2. True Radial Gravity Equilibrium:
//!      Concentric rings of crimson-rimmed white orbs (OrbRed) implode inward toward the sun
//!      at the EXACT same radial speed as the sun's gravity pull on the player — releasing
//!      directional keys leaves you at rest relative to the red orb lattice!
//!   3. Stage 2+ Dual Orbiting White-Hot Rice Ribbons (sun_1.jpg):
//!      Two luminous curved white-gold rice bands peel tangentially off the blazing corona
//!      and spiral outward across the imploding red orb rings.
//!   4. Creative Twist ("潮汐核聚变" in Stages 3 & 4):
//!      Every 4.0s the core flashes golden, flips the rice spirals' chirality (CW <-> CCW),
//!      and erupts a coronal flare ring of golden stars outward against the gravity inflow.

use crate::bridge::{SFX_REWIND, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

pub fn step(
    commands: &mut Commands,
    state: &mut PracticeState,
    assets: &DanmakuAssets,
    _player_pos: Vec2,
    boss_pos: Vec2,
    e_bullets: &mut Query<
        (Entity, &mut Transform, &mut EnemyBullet, &mut Mesh2d),
        (Without<Player>, Without<Boss>, Without<PlayerBullet>, Without<BombOrb>),
    >,
) {
    state.time_frozen = false;
    state.boss_target = Vec2::new(0.0, 44.0);

    // Slowly rotate the giant radiation trefoil backdrop (☢)
    state.clock_angle_hour = (state.spell_phase_age as f32) * 0.0085;

    if state.spell_phase_age < 24 {
        state.gravity_pull = 0.0;
        state.core_hazard_r = 36.0;
        return;
    }

    let t = state.spell_phase_age - 24;
    let sp = state.difficulty.bullet_speed();
    let hp_ratio = (state.boss_hp / state.boss_max_hp.max(1.0)).clamp(0.0, 1.0);

    // Authentic 4-stage progression by HP quartiles (plus final 14s frenzy if timing out)
    let hp_stage: u32 = if hp_ratio <= 0.25 || state.timer <= 14.0 {
        3
    } else if hp_ratio <= 0.50 {
        2
    } else if hp_ratio <= 0.75 {
        1
    } else {
        0
    };
    let stage = hp_stage.max(state.cycle_idx);

    if stage > state.cycle_idx {
        state.cycle_idx = stage;
        state.sfx_mask |= SFX_TIME_STOP;
        state.screen_shake = 8.5;
        state.overlay_tint = Color::srgba(1.15, 0.45, 0.16, 0.36);
        spawn_shockwave(commands, assets, boss_pos, 320.0, 32);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 28, 210.0, 28);
    }

    // Core hazard radius & radial gravity pull grow together across the 4 stages
    let grav_scale = match state.difficulty {
        Difficulty::Normal => 0.86,
        Difficulty::Hard => 1.0,
        Difficulty::Lunatic => 1.14,
    };
    let (core_r, base_grav): (f32, f32) = match stage {
        0 => (40.0, 46.0),
        1 => (56.0, 60.0),
        2 => (72.0, 74.0),
        _ => (88.0, 88.0),
    };
    state.core_hazard_r = core_r;
    state.gravity_pull = base_grav * grav_scale;

    // =========================================================================
    // 1. Imploding Red Small Orb Rings (tag = 80):
    //    Spawn around r = 350px and implode at EXACT radial speed == gravity_pull!
    // =========================================================================
    let ring_cd: u32 = match state.difficulty {
        Difficulty::Normal => 44_u32.saturating_sub(stage * 3),
        Difficulty::Hard => 36_u32.saturating_sub(stage * 2),
        Difficulty::Lunatic => 30_u32.saturating_sub(stage * 2),
    };
    if t % ring_cd == 0 {
        let ring_idx = t / ring_cd;
        let ways: u32 = match state.difficulty {
            Difficulty::Normal => 18 + stage * 2,
            Difficulty::Hard => 22 + stage * 2,
            Difficulty::Lunatic => 26 + stage * 2,
        };
        let half_shift = if ring_idx % 2 == 1 { 0.5 } else { 0.0 };
        let twist = (ring_idx as f32) * 0.045;
        let r_spawn = 350.0_f32;
        let spd = state.gravity_pull;

        for k in 0..ways {
            let a = twist + ((k as f32 + half_shift) / ways as f32) * TAU;
            let radial = Vec2::new(a.cos(), a.sin());
            let spawn_pos = boss_pos + radial * r_spawn;
            // Point straight inward toward the sun at speed == gravity_pull
            spawn_enemy_bullet(
                commands,
                assets,
                BulletKind::OrbRed,
                spawn_pos,
                -radial * spd,
                80,
            );
        }
    }

    // =========================================================================
    // 2. Stage 2+ Dual Orbiting White-Hot Rice Ribbons (sun_1.jpg, tag = 81/82)
    //    Plus Creative Twist: Tidal Chirality Flip + Coronal Flare Ring (Stages 3-4)
    // =========================================================================
    let tide_period: u32 = 240; // 4.0s tidal pulse in Stages 2 & 3
    let tide_phase = t % tide_period;
    let chirality: f32 = if stage >= 2 && (t / tide_period) % 2 == 1 {
        -1.0
    } else {
        1.0
    };

    if stage >= 2 && tide_phase == 0 && t > 0 {
        state.rewind_active = true;
        state.sfx_mask |= SFX_REWIND;
        state.overlay_tint = Color::srgba(1.25, 0.82, 0.28, 0.28);
        spawn_shockwave(commands, assets, boss_pos, 280.0, 26);

        let flare_ways: u32 = match state.difficulty {
            Difficulty::Normal => 14,
            Difficulty::Hard => 20,
            Difficulty::Lunatic => 26,
        };
        let flare_base = (t as f32) * 0.03;
        let flare_spd = (132.0 + stage as f32 * 14.0) * sp;
        for k in 0..flare_ways {
            let a = flare_base + (k as f32 / flare_ways as f32) * TAU;
            let dir = Vec2::new(a.cos(), a.sin());
            spawn_enemy_bullet(
                commands,
                assets,
                BulletKind::StarGold,
                boss_pos + dir * (core_r + 8.0),
                dir * flare_spd,
                0,
            );
        }
    }
    if stage < 2 || tide_phase == 28 {
        state.rewind_active = false;
    }

    if stage >= 1 {
        let rice_cd: u32 = match state.difficulty {
            Difficulty::Normal => 6,
            Difficulty::Hard => 5,
            Difficulty::Lunatic => 4,
        };
        if t % rice_cd == 0 {
            let arms: u32 = if stage >= 3 { 3 } else { 2 };
            let spin_a = (t as f32) * 0.055 * chirality;
            let rice_spd = (128.0 + (stage as f32) * 14.0) * sp;
            let tag = if chirality > 0.0 { 81 } else { 82 };

            for k in 0..arms {
                let a = spin_a + (k as f32 / arms as f32) * TAU;
                let rim_pos = boss_pos + Vec2::new(a.cos(), a.sin()) * (core_r + 6.0);
                // Launch at angled tangent so the white-hot rice wraps around the sun's corona!
                let launch_a = a + chirality * 0.94;
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::RiceWhite,
                    rim_pos,
                    Vec2::new(launch_a.cos() * rice_spd, launch_a.sin() * rice_spd),
                    tag,
                );
            }
        }
    }

    // =========================================================================
    // 3. Per-Frame Physics:
    //    - tag 80 (Imploding Red Orbs): stay synced with gravity_pull & despawn inside sun
    //    - tag 81/82 (White Rice Spirals): smooth early coronal wrap (age < 52) -> straight
    // =========================================================================
    let absorb_r_sq = (core_r * 0.85) * (core_r * 0.85);
    for (ent, tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            80 => {
                let to_sun = boss_pos - tf.translation.truncate();
                if to_sun.length_squared() < absorb_r_sq {
                    eb.intangible = true;
                    commands.entity(ent).despawn();
                    continue;
                }
                eb.vel = to_sun.normalize_or_zero() * state.gravity_pull;
            }
            81 | 82 if eb.age < 52 => {
                // Smooth tapered orbital curve around the corona, straightens cleanly by age 52
                let taper = 1.0 - (eb.age as f32 / 52.0);
                let delta = (if eb.tag == 81 { 0.015 } else { -0.015 }) * taper;
                let a = eb.vel.y.atan2(eb.vel.x) + delta;
                let s = eb.vel.length();
                eb.vel = Vec2::new(a.cos() * s, a.sin() * s);
            }
            _ => {}
        }
    }
}
