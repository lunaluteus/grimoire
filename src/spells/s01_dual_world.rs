//! #01 (2026-12-17) — 时镜「双刻之界 ~ The Dual World」
//!
//! Original Reference:
//!   Touhou 6: Embodiment of Scarlet Devil (东方红魔乡) Stage 5 Boss — Sakuya Izayoi
//!   Illusion World "The World" (幻世「ザ・ワールド」)
//!   Visual DNA verified directly from EoSD screenshots:
//!     - Giant crimson-copper Roman clockface with dark sweeping hands
//!     - Pink-white hexagram magic circle behind Sakuya
//!     - Glowing red fireballs (炎弹) + silver-bladed throwing knives with Blue / Green / Red hilts
//!
//! Creative Remix (LuaSTG Weekly Style — "Chrono-Shear / 双刻交错"):
//!   1. Opening Burst (0..95f): Sakuya sweeps concentric crimson fireball rings (tag=1)
//!      interlaced with crisp Blue-hilted knife fans (tag=2).
//!   2. Clockface Freeze (95..148f): TIME STOPS! Screen shifts cool silver-violet.
//!      - All crimson fireballs transmute into Green-hilted knives and visibly rotate
//!        along the background clock hand's tangent vector (clockwork gear lanes!).
//!      - Sakuya teleports to a mirrored position and stamps an aimed crescent of
//!        Red-hilted knives around (never closer than 82px to) the player.
//!   3. Time Resumes (148..255f): Screen flashes warm amber-crimson as all knives release!
//!      - On every even cycle (cycle % 2 == 1), at f=192..214, a brief Micro-Rewind Pulse
//!        snaps Green-hilted knives slightly back along clock spokes to carve clean,
//!        readable 12-hour corridors while Blue knives keep streaming forward!

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, EnemyBullet, Player, PlayerBullet, PracticeState, HALF_W,
};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

const CYCLE_LEN: u32 = 228; // ~3.80s brisk Sakuya rhythm at 60Hz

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
    if state.spell_phase_age < 36 {
        // Brief opening breath before first salvo
        state.clock_angle_min += 0.012;
        state.clock_angle_hour += 0.0015;
        return;
    }

    let t = state.spell_phase_age - 36;
    let cf = t % CYCLE_LEN;
    let cycle = t / CYCLE_LEN;
    state.cycle_idx = cycle;

    let sp = state.difficulty.bullet_speed();
    let dens = state.difficulty.density();

    // =========================================================================
    // Phase A (cf 0..95): Fireball rings + Blue knife radial fans
    // =========================================================================
    if cf < 95 {
        state.time_frozen = false;
        state.rewind_active = false;
        state.clock_angle_min += 0.016;
        state.clock_angle_hour += 0.0022;

        // 3 concentric crimson fireball rings (tag = 1, will transmute into green knives!)
        if cf == 8 || cf == 32 || cf == 56 {
            let count = ((18.0 * dens).round() as u32).max(14);
            let offset = (cycle as f32) * 0.41 + (cf as f32) * 0.03;
            let spd = (125.0 + (cf as f32) * 0.8) * sp;
            for k in 0..count {
                let ang = offset + (k as f32 / count as f32) * TAU;
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::FireballRed,
                    boss_pos,
                    Vec2::new(ang.cos() * spd, ang.sin() * spd),
                    1,
                );
            }
        }

        // Crisp Blue-hilted knife streams (tag = 2, keep heading after freeze!)
        if cf == 18 || cf == 44 || cf == 70 {
            let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
            let ways: i32 = match state.difficulty {
                crate::engine::Difficulty::Normal => 5,
                crate::engine::Difficulty::Hard => 7,
                crate::engine::Difficulty::Lunatic => 11,
            };
            let spread = 0.17;
            let spd = 195.0 * sp;
            for i in 0..ways {
                let off = (i as f32 - (ways - 1) as f32 * 0.5) * spread;
                let ang = aim + off + ((cf as f32) * 0.002).sin() * 0.06;
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::KnifeBlue,
                    boss_pos,
                    Vec2::new(ang.cos() * spd, ang.sin() * spd),
                    2,
                );
            }
        }
    }
    // =========================================================================
    // Phase B (cf 95..148): THE WORLD — TIME STOP!
    // Fireballs transmute into Green-hilted knives aligned to clock tangent;
    // Sakuya dashes and stamps an aimed Red-hilted knife crescent safely around player.
    // =========================================================================
    else if cf == 95 {
        state.time_frozen = true;
        state.rewind_active = false;
        state.sfx_mask |= SFX_TIME_STOP;
        state.screen_shake = 6.0;
        state.overlay_tint = Color::srgba(0.55, 0.68, 1.15, 0.42);
        spawn_shockwave(commands, assets, Vec2::new(0.0, 40.0), 340.0, 34);

        let clock_center = Vec2::new(0.0, 40.0);
        let dir_sign = if cycle % 2 == 0 { 1.0 } else { -1.0 };
        let green_spd = 165.0 * sp;

        // Freeze all bullets & transmute Fireballs (tag=1) -> Green Knives!
        for (_ent, tf, mut eb, mut mesh) in e_bullets.iter_mut() {
            eb.frozen = true;
            if eb.tag == 1 && eb.kind == BulletKind::FireballRed {
                eb.kind = BulletKind::KnifeGreen;
                eb.hitbox_r = BulletKind::KnifeGreen.hitbox_radius();
                *mesh = Mesh2d(assets.knife_green.clone());

                // Clockwork tangent angle relative to giant clock center + subtle outward shear
                let rel = tf.translation.truncate() - clock_center;
                let radial = rel.y.atan2(rel.x);
                let tangent = radial + dir_sign * (PI * 0.42);
                eb.target_angle = tangent;
                eb.stored_vel = Vec2::new(tangent.cos() * green_spd, tangent.sin() * green_spd);
                // Prepare rewind velocity along radial spoke for Chrono-Shear pulse!
                let spoke_idx = (radial / (TAU / 12.0)).round();
                let spoke_ang = spoke_idx * (TAU / 12.0);
                eb.rewind_vel = Vec2::new(spoke_ang.cos() * (-78.0 * sp), spoke_ang.sin() * (-78.0 * sp));
            } else {
                eb.stored_vel = eb.vel;
                eb.target_angle = eb.angle;
            }
            eb.vel = Vec2::ZERO;
        }

        // Sakuya teleports to mirrored side during time stop
        let next_x = if boss_pos.x >= 0.0 {
            -state.rng.range(65.0, 130.0)
        } else {
            state.rng.range(65.0, 130.0)
        };
        let next_y = state.rng.range(130.0, 195.0);
        state.boss_target = Vec2::new(next_x.clamp(-HALF_W + 60.0, HALF_W - 60.0), next_y);
    } else if cf == 118 {
        // Mid-freeze: Sakuya stamps a clean, fair Red-hilted knife crescent framing player
        // Guaranteed minimum clearance radius >= 92px so player is never telefragged!
        let count = match state.difficulty {
            crate::engine::Difficulty::Normal => 6,
            crate::engine::Difficulty::Hard => 9,
            crate::engine::Difficulty::Lunatic => 12,
        };
        let ring_r = 108.0;
        let base_ang = (boss_pos - player_pos).y.atan2((boss_pos - player_pos).x);
        let red_spd = 182.0 * sp;

        for k in 0..count {
            let frac = (k as f32 / (count - 1).max(1) as f32) - 0.5;
            let arc_ang = base_ang + frac * (PI * 1.15);
            let spawn_pos = player_pos + Vec2::new(arc_ang.cos() * ring_r, arc_ang.sin() * ring_r);
            if spawn_pos.x.abs() > HALF_W - 14.0 || spawn_pos.y.abs() > 305.0 {
                continue;
            }
            // Aim slightly offset from player center so micro-dodging reads cleanly
            let inward = (player_pos - spawn_pos).y.atan2((player_pos - spawn_pos).x) + frac * 0.26;
            let vel = Vec2::new(inward.cos() * red_spd, inward.sin() * red_spd);
            let rot = Quat::from_rotation_z(inward);
            commands.spawn((
                EnemyBullet {
                    kind: BulletKind::KnifeRed,
                    vel: Vec2::ZERO,
                    stored_vel: vel,
                    angle: inward - 0.6,
                    target_angle: inward,
                    hitbox_r: BulletKind::KnifeRed.hitbox_radius(),
                    grazed: false,
                    age: 0,
                    tag: 3,
                    frozen: true,
                    intangible: false,
                    rewound: false,
                    rewind_vel: Vec2::ZERO,
                },
                Mesh2d(assets.knife_red.clone()),
                MeshMaterial2d(assets.mat_white.clone()),
                Transform::from_xyz(spawn_pos.x, spawn_pos.y, 16.0).with_rotation(rot),
            ));
            spawn_particles(commands, assets, &mut state.rng, spawn_pos, 2, 55.0, 14);
        }
    }
    // =========================================================================
    // Phase C (cf 148..256): TIME RESUMES! (+ Micro-Rewind Pulse on odd cycles!)
    // =========================================================================
    else if cf == 140 {
        state.time_frozen = false;
        state.sfx_mask |= SFX_TIME_RESUME;
        state.screen_shake = 5.0;
        // Warm amber-crimson EoSD time-resume flash!
        state.overlay_tint = Color::srgba(1.3, 0.65, 0.25, 0.42);
        spawn_shockwave(commands, assets, boss_pos, 260.0, 26);

        for (_ent, _tf, mut eb, _) in e_bullets.iter_mut() {
            if eb.frozen {
                eb.frozen = false;
                eb.vel = eb.stored_vel;
            }
        }
    } else if cf > 140 {
        // Odd cycles feature the signature Chrono-Shear Micro-Rewind Pulse!
        let do_rewind = cycle % 2 == 1;
        if do_rewind && cf == 176 {
            state.rewind_active = true;
            state.sfx_mask |= SFX_REWIND;
            state.overlay_tint = Color::srgba(1.2, 0.88, 0.35, 0.34);
            spawn_shockwave(commands, assets, Vec2::new(0.0, 40.0), 290.0, 24);
            for (_ent, _tf, mut eb, _) in e_bullets.iter_mut() {
                if eb.kind == BulletKind::KnifeGreen && !eb.rewound {
                    eb.rewound = true;
                    eb.stored_vel = eb.vel;
                    eb.vel = eb.rewind_vel;
                }
            }
        } else if do_rewind && cf == 196 {
            state.rewind_active = false;
            state.sfx_mask |= SFX_TIME_RESUME;
            for (_ent, _tf, mut eb, _) in e_bullets.iter_mut() {
                if eb.kind == BulletKind::KnifeGreen && eb.rewound {
                    // Resume slightly faster along fresh clockwise-shifted lane
                    let a = eb.stored_vel.y.atan2(eb.stored_vel.x) + 0.34;
                    let spd = eb.stored_vel.length() * 1.06;
                    eb.vel = Vec2::new(a.cos() * spd, a.sin() * spd);
                }
            }
        }

        if state.rewind_active {
            state.clock_angle_min -= 0.085;
            state.clock_angle_hour -= 0.012;
        } else {
            state.clock_angle_min += 0.018;
            state.clock_angle_hour += 0.0024;
        }
    }
}
