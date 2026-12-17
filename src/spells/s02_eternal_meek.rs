//! #02 (2026-12-17) — 奇术「无尽温顺的时钟眼 ~ Eternal Meek · Eye of the Storm」
//!
//! Original Reference:
//!   Touhou 6: Embodiment of Scarlet Devil (东方红魔乡) Stage 6 Midboss — Sakuya Izayoi
//!   Conjuring "Eternal Meek" (奇術「エターナルミーク」)
//!   Visual DNA verified directly from EoSD screenshot (`奇术「Eternal Meek」（红魔乡）.jpg`):
//!     - Giant blazing crimson-gold clockface background
//!     - Sakuya enveloped inside a glowing swirling violet-lavender vortex orb
//!     - Relentless omnidirectional spray of crisp royal-blue-rimmed white small orbs at varied speeds
//!     - Famous narrow inner "safespot" pocket near the emission ring
//!
//! Creative Remix (LuaSTG Weekly Style — "Shifting Eye of the Meek"):
//!   1. Preserves the signature high-intensity omnidirectional multi-speed royal-blue small orb
//!      barrage emitted from the perimeter of the violet vortex (r = 38px), giving authentic
//!      reactive reading thrill at the bottom AND a daring narrow inner eye-of-the-storm pocket!
//!   2. Twists the static safespot into a living, breathing storm eye: every 220 frames (~3.67s),
//!      the vortex pulses with a 28-frame telegraph, glides along a smooth upper arc to a new
//!      clock-face anchor, and detonates its old anchor into a crystalline slow violet ring
//!      while alternating between a brief "Meek" lull and a surging tangent cyan+blue storm!

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Player, PlayerBullet, PracticeState, HALF_W,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

const CYCLE_LEN: u32 = 220; // ~3.67s per storm-eye breath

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
    // Keep any leftover bullets smoothly unfrozen
    state.time_frozen = false;

    if state.spell_phase_age < 32 {
        state.clock_angle_min += 0.02;
        state.clock_angle_hour += 0.003;
        return;
    }

    let t = state.spell_phase_age - 32;
    let cf = t % CYCLE_LEN;
    let cycle = t / CYCLE_LEN;
    state.cycle_idx = cycle;

    let sp = state.difficulty.bullet_speed();
    let dens = state.difficulty.density();

    // Clock spins faster as the storm surges
    let surge = if cf < 168 {
        0.55 + 0.45 * (cf as f32 / 168.0)
    } else {
        0.35
    };
    state.clock_angle_min += 0.022 * surge;
    state.clock_angle_hour += 0.0035 * surge;

    // -------------------------------------------------------------------------
    // 1. Core Eternal Meek Barrage: frantic multi-speed royal-blue small orbs
    //    emitted from r = 38px perimeter of Sakuya's swirling violet vortex!
    // -------------------------------------------------------------------------
    let fire_iv: u32 = match state.difficulty {
        Difficulty::Normal => 4,
        Difficulty::Hard => 3,
        Difficulty::Lunatic => 2,
    };

    if cf < 178 && t % fire_iv == 0 {
        let base_burst: usize = match state.difficulty {
            Difficulty::Normal => 3,
            Difficulty::Hard => 4,
            Difficulty::Lunatic => 5,
        };
        // Gentle ramp during each cycle ("Meek" breath -> full storm)
        let burst = if cf < 26 { (base_burst - 1).max(2) } else { base_burst };
        let ring_r = 38.0;

        for _ in 0..burst {
            let ang = state.rng.range(0.0, TAU);
            // Multi-tier speed distribution (classic EoSD Eternal Meek unpredictable speed layers)
            let tier = state.rng.next_f32();
            let raw_spd = if tier < 0.30 {
                state.rng.range(92.0, 138.0)
            } else if tier < 0.78 {
                state.rng.range(148.0, 218.0)
            } else {
                state.rng.range(228.0, 276.0)
            };
            let spd = raw_spd * sp * (0.90 + 0.14 * surge);
            let spawn_pos = boss_pos + Vec2::new(ang.cos() * ring_r, ang.sin() * ring_r);
            spawn_enemy_bullet(
                commands,
                assets,
                BulletKind::OrbBlue,
                spawn_pos,
                Vec2::new(ang.cos() * spd, ang.sin() * spd),
                10,
            );
        }
    }

    // -------------------------------------------------------------------------
    // 2. Tangent vortex whips during the peak surge (cf 70..165):
    //    Rotating pairs of bright cyan orbs flung tangentially from the vortex
    // -------------------------------------------------------------------------
    let whip_iv = match state.difficulty {
        Difficulty::Normal => 14,
        Difficulty::Hard => 10,
        Difficulty::Lunatic => 8,
    };
    if (68..168).contains(&cf) && cf % whip_iv == 0 {
        let dir = if cycle % 2 == 0 { 1.0 } else { -1.0 };
        let arms = if state.difficulty == Difficulty::Lunatic { 4 } else { 3 };
        let spin = (cf as f32) * 0.095 * dir + (cycle as f32) * 1.1;
        let spd = 158.0 * sp;
        for k in 0..arms {
            let a = spin + (k as f32 / arms as f32) * TAU;
            let spawn_pos = boss_pos + Vec2::new(a.cos() * 38.0, a.sin() * 38.0);
            let tang = a + dir * 0.42;
            spawn_enemy_bullet(
                commands,
                assets,
                BulletKind::OrbCyan,
                spawn_pos,
                Vec2::new(tang.cos() * spd, tang.sin() * spd),
                11,
            );
        }
    }

    // -------------------------------------------------------------------------
    // 3. Shifting Eye of the Storm (cf 178..219):
    //    Violet vortex pulses (telegraph), releases a clean violet crystal ring
    //    at the old anchor, and glides smoothly along the upper clock arc!
    // -------------------------------------------------------------------------
    if cf == 178 {
        state.rewind_active = true; // Reuses amber/violet visual pulse state cleanly
        state.sfx_mask |= SFX_REWIND;
        state.overlay_tint = Color::srgba(0.75, 0.35, 1.15, 0.32);
        spawn_shockwave(commands, assets, boss_pos, 220.0, 26);

        // Give nearby mid-field blue orbs a slight rhythmic deceleration pulse ("Meek" breath)
        for (_ent, _tf, mut eb, _) in e_bullets.iter_mut() {
            if eb.tag == 10 && eb.age < 75 {
                eb.vel *= 0.86;
            }
        }
    } else if cf == 202 {
        state.rewind_active = false;
        state.sfx_mask |= SFX_TIME_RESUME;
        state.screen_shake = 4.5;

        // Crystalline slow violet ring marking the old eye position
        let ring_n = ((14.0 * dens).round() as u32).max(10);
        let base = (cycle as f32) * 0.35;
        let v_spd = 104.0 * sp;
        for k in 0..ring_n {
            let a = base + (k as f32 / ring_n as f32) * TAU;
            spawn_enemy_bullet(
                commands,
                assets,
                BulletKind::OrbViolet,
                boss_pos + Vec2::new(a.cos() * 24.0, a.sin() * 24.0),
                Vec2::new(a.cos() * v_spd, a.sin() * v_spd),
                12,
            );
        }
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 14, 130.0, 22);

        // Glide to next clockwork anchor (alternating left/center/right so eye shifts cleanly)
        let anchors = [
            Vec2::new(-98.0, 158.0),
            Vec2::new(98.0, 158.0),
            Vec2::new(0.0, 186.0),
            Vec2::new(-76.0, 136.0),
            Vec2::new(76.0, 136.0),
        ];
        let next = anchors[(cycle as usize) % anchors.len()];
        state.boss_target = Vec2::new(next.x.clamp(-HALF_W + 70.0, HALF_W - 70.0), next.y);
    }
}
