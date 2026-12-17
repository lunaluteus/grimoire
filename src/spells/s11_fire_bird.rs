//! #11 (2026-12-17) — 不死「火之鸟 -凤翼天翔·涅槃双翼- ~ Fire Bird · Phoenix Ascendant」
//!
//! Original Reference:
//!   Touhou 08: Imperishable Night (东方永夜抄) Stage Extra — Fujiwara no Mokou
//!   Immortal "Fire Bird -Flying Phoenix-" (不死「火の鳥　-鳳翼天翔-」)
//!
//! Faithful IN Extra Sequential-Frame Mechanics (th08031/01..04.jpg, b1.jpg) + LuaSTG Weekly Remix:
//!   1. Rigid Bird-Shaped Flame Formation (火の鳥弾幕):
//!      A blazing PhoenixCore chest orb leads 2 beak fireballs and twin double-row sweeping
//!      FireballRed wings gliding rigidly along the aim vector.
//!   2. Simultaneous 32-Way Crimson Oval Bean Ring (全方位32WAY赤ビーンズ弾):
//!      Every Fire Bird launch unleashes a crisp radial BeanRed ring that interleaves cleanly
//!      into spoked corridors during the 7-shot fan barrage.
//!   3. Delayed Crimson Thorn Wake (赤棘弾の軌跡):
//!      As each Fire Bird crosses the arena, its core deposits pairs of sharp RiceRed thorns
//!      aligned along its flight path. Thorns hover in the sky as glowing embers, then ignite
//!      and accelerate smoothly along their laid heading (rewards classic herding & cutbacks!).
//!   4. Iconic 3-Part Set Choreography:
//!      Single aimed Phoenix + ring -> lateral glide -> second aimed Phoenix + ring ->
//!      opposite flank -> 7-shot Phoenix + 32-way Bean fan barrage!
//!   5. LuaSTG Weekly Remix ("灰烬重生 & 涅槃双翼"):
//!      - Single dives and the culminating volley also shed delayed golden Ash Embers (StarGold)
//!        from the outer wingtips that ignite 0.40s after the crimson thorns along a feathered
//!        outward spread (±24°), sculpting a dual-phase crimson-and-gold phoenix plumage.
//!      - The 7th barrage volley splits on Hard/Lunatic into a Nirvana Twin-Phoenix flanking
//!        the player's cutback corridor with a crisp, readable central lane.

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave,
    spawn_staged_bullet, BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Player, PlayerBullet,
    PracticeState, HALF_H, HALF_W,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

const CYCLE_LEN: u32 = 420; // 7.00s crisp 3-beat Extra set

/// Spawns one complete Fire Bird bullet formation (PhoenixCore + beak + twin double-row wings)
/// plus the simultaneous radial BeanRed ring.
fn launch_fire_bird(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    origin: Vec2,
    aim_angle: f32,
    bird_speed: f32,
    bean_count: usize,
    bean_speed: f32,
    bean_phase: f32,
    core_tag: u8,
) {
    let dir = Vec2::new(aim_angle.cos(), aim_angle.sin());
    let perp = Vec2::new(-aim_angle.sin(), aim_angle.cos());
    let vel = dir * bird_speed;

    // 1. Bright chest core orb (acts as the live wake-spawner via core_tag 130 or 131!)
    spawn_enemy_bullet(
        commands,
        assets,
        BulletKind::PhoenixCore,
        origin + dir * 4.0,
        vel,
        core_tag,
    );

    // 2. Blazing forward beak / head (2 flame orbs jutting ahead of chest core, b1.jpg)
    for &fwd in &[17.5_f32, 29.0_f32] {
        spawn_enemy_bullet(
            commands,
            assets,
            BulletKind::FireballRed,
            origin + dir * fwd,
            vel,
            0,
        );
    }

    // 3. Twin double-row sweeping FireballRed phoenix wings (matching b1.jpg V-wing silhouette)
    for &side in &[-1.0_f32, 1.0_f32] {
        // Leading feather row (5 orbs per wing)
        for i in 1..=5 {
            let fi = i as f32;
            let fwd = -fi * 6.4 - fi * fi * 0.55;
            let lat = side * (9.2 + fi * 9.0);
            spawn_enemy_bullet(
                commands,
                assets,
                BulletKind::FireballRed,
                origin + dir * fwd + perp * lat,
                vel,
                0,
            );
        }
        // Trailing feather row (4 orbs per wing, creating lush double-thickness phoenix wings)
        for i in 1..=4 {
            let fi = i as f32;
            let fwd = -12.5 - fi * 7.0 - fi * fi * 0.55;
            let lat = side * (7.2 + fi * 8.8);
            spawn_enemy_bullet(
                commands,
                assets,
                BulletKind::FireballRed,
                origin + dir * fwd + perp * lat,
                vel,
                0,
            );
        }
    }

    // 4. Simultaneous iconic radial Crimson Bean ring (32-way on Hard!)
    for k in 0..bean_count {
        let a = aim_angle + bean_phase + (k as f32 / bean_count as f32) * TAU;
        let bdir = Vec2::new(a.cos(), a.sin());
        spawn_enemy_bullet(
            commands,
            assets,
            BulletKind::BeanRed,
            origin + bdir * 12.0,
            bdir * bean_speed,
            0,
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

    let sp = state.difficulty.bullet_speed();
    let single_wake_int: u32 = match state.difficulty {
        Difficulty::Normal => 6,
        Difficulty::Hard => 4,
        Difficulty::Lunatic => 4,
    };
    let barrage_wake_int: u32 = match state.difficulty {
        Difficulty::Normal => 9,
        Difficulty::Hard => 7,
        Difficulty::Lunatic => 6,
    };
    let thorn_speed = match state.difficulty {
        Difficulty::Normal => 126.0 * sp,
        Difficulty::Hard => 148.0 * sp,
        Difficulty::Lunatic => 164.0 * sp,
    };

    // ---- 1. Update active PhoenixCore wake-spawners (130, 131) & delayed embers (132, 133) ----
    let mut wake_spawns: Vec<(BulletKind, Vec2, Vec2, u8)> = Vec::new();

    for (_, mut tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            130 | 131 => {
                // Live Fire Bird core: deposit delayed crimson thorns (and occasional golden ash)
                let interval = if eb.tag == 130 {
                    single_wake_int
                } else {
                    barrage_wake_int
                };
                if eb.age >= 6 && eb.age % interval == 0 {
                    let pos = tf.translation.truncate();
                    if pos.x.abs() < HALF_W - 10.0 && pos.y.abs() < HALF_H - 12.0 {
                        let speed_sq = eb.vel.length_squared();
                        if speed_sq > 1.0 {
                            let theta = eb.vel.y.atan2(eb.vel.x);
                            let dir = Vec2::new(theta.cos(), theta.sin());
                            let perp = Vec2::new(-theta.sin(), theta.cos());
                            let drop_idx = eb.age / interval;

                            // Pair of Crimson Thorns deposited along the bird's wingspan wake
                            let lateral = 13.0 + ((drop_idx % 3) as f32) * 5.5;
                            for &side in &[-1.0_f32, 1.0_f32] {
                                let spawn_pos = pos - dir * 13.0 + perp * (side * lateral);
                                // Fair safety guard: never spawn a delayed thorn directly on the player
                                if spawn_pos.distance_squared(player_pos) > 38.0 * 38.0 {
                                    let fan_off = side * (0.11 + ((drop_idx % 2) as f32) * 0.05);
                                    let t_angle = theta + fan_off;
                                    let t_vel = Vec2::new(t_angle.cos(), t_angle.sin()) * thorn_speed;
                                    wake_spawns.push((BulletKind::RiceRed, spawn_pos, t_vel, 132));
                                }
                            }

                            // LuaSTG Weekly Remix ("Ashes & Rebirth"): single dives & climax wings
                            // also drop delayed Golden Ash Embers on every 3rd beat!
                            if eb.tag == 130 && drop_idx % 3 == 0 {
                                for &side in &[-1.0_f32, 1.0_f32] {
                                    let ash_pos = pos - dir * 18.0 + perp * (side * 33.0);
                                    if ash_pos.x.abs() < HALF_W - 8.0
                                        && ash_pos.y.abs() < HALF_H - 10.0
                                        && ash_pos.distance_squared(player_pos) > 42.0 * 42.0
                                    {
                                        let ash_angle = theta + side * 0.40;
                                        let ash_vel = Vec2::new(ash_angle.cos(), ash_angle.sin())
                                            * (thorn_speed * 0.72);
                                        wake_spawns.push((
                                            BulletKind::StarGold,
                                            ash_pos,
                                            ash_vel,
                                            133,
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            132 => {
                // Delayed Crimson Thorn: hover 48 frames (0.80s), ember-pulse, then ignite smoothly
                const HOVER: u32 = 48;
                if eb.age < HOVER {
                    eb.vel = Vec2::ZERO;
                    let pulse = if eb.age >= HOVER - 12 {
                        let u = (eb.age - (HOVER - 12)) as f32 / 12.0;
                        1.0 + (u * std::f32::consts::PI).sin() * 0.22
                    } else {
                        0.92 + (eb.age as f32 * 0.12).sin() * 0.06
                    };
                    tf.scale = Vec3::splat(pulse);
                } else {
                    tf.scale = Vec3::ONE;
                    let t_acc = ((eb.age - HOVER) as f32 / 26.0).clamp(0.0, 1.0);
                    let ramp = 0.26 + 0.74 * t_acc * t_acc * (3.0 - 2.0 * t_acc);
                    eb.vel = eb.rewind_vel * ramp;
                }
            }
            133 => {
                // Delayed Golden Ash Ember: hover 72 frames (1.20s), then ignite into feathered plume
                const HOVER: u32 = 72;
                if eb.age < HOVER {
                    eb.vel = Vec2::ZERO;
                    let pulse = if eb.age >= HOVER - 14 {
                        let u = (eb.age - (HOVER - 14)) as f32 / 14.0;
                        1.0 + (u * std::f32::consts::PI).sin() * 0.28
                    } else {
                        0.86 + (eb.age as f32 * 0.14).sin() * 0.08
                    };
                    tf.scale = Vec3::splat(pulse);
                } else {
                    tf.scale = Vec3::ONE;
                    let t_acc = ((eb.age - HOVER) as f32 / 28.0).clamp(0.0, 1.0);
                    let ramp = 0.24 + 0.76 * t_acc * t_acc * (3.0 - 2.0 * t_acc);
                    eb.vel = eb.rewind_vel * ramp;
                }
            }
            _ => {}
        }
    }

    for (kind, pos, final_vel, tag) in wake_spawns {
        spawn_staged_bullet(commands, assets, kind, pos, final_vel, final_vel, tag);
    }

    // ---- 2. Main 3-Part Set Choreography (th08031 01.jpg -> 04.jpg) ----
    if state.spell_phase_age < 22 {
        state.boss_target = Vec2::new(0.0, 174.0);
        return;
    }

    let elapsed = state.spell_phase_age - 22;
    let cycle = elapsed / CYCLE_LEN;
    let t = elapsed % CYCLE_LEN;
    state.cycle_idx = cycle;

    let side = if cycle % 2 == 0 { 1.0_f32 } else { -1.0_f32 };

    let bean_count: usize = match state.difficulty {
        Difficulty::Normal => 26,
        Difficulty::Hard => 32,
        Difficulty::Lunatic => 36,
    };
    let bean_step = TAU / bean_count as f32;
    let bird_speed_single = match state.difficulty {
        Difficulty::Normal => 195.0 * sp,
        Difficulty::Hard => 222.0 * sp,
        Difficulty::Lunatic => 242.0 * sp,
    };
    let bird_speed_barrage = match state.difficulty {
        Difficulty::Normal => 210.0 * sp,
        Difficulty::Hard => 238.0 * sp,
        Difficulty::Lunatic => 258.0 * sp,
    };
    let bean_speed_single = 128.0 * sp;
    let bean_speed_barrage = 138.0 * sp;

    // Boss movement anchor choreography matching IN Extra:
    // Spot A (center-ish) -> Spot B (flank 1) -> Spot C (opposite flank for 7-shot barrage) -> return
    if t < 50 {
        let ax = if cycle == 0 { 0.0 } else { -28.0 * side };
        state.boss_target = Vec2::new(ax, 174.0);
    } else if t < 126 {
        state.boss_target = Vec2::new(-108.0 * side, 160.0);
    } else if t < 310 {
        state.boss_target = Vec2::new(104.0 * side, 176.0);
    } else {
        state.boss_target = Vec2::new(18.0 * side, 174.0);
    }

    // Beat 1 (t = 18): First aimed Fire Bird + 32-way Crimson Bean Ring
    if t == 18 {
        let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
        launch_fire_bird(
            commands,
            assets,
            boss_pos,
            aim,
            bird_speed_single,
            bean_count,
            bean_speed_single,
            0.0,
            130,
        );
        state.sfx_mask |= SFX_TIME_STOP;
        state.screen_shake = 5.5;
        state.overlay_tint = Color::srgba(1.15, 0.24, 0.14, 0.24);
        spawn_shockwave(commands, assets, boss_pos, 240.0, 22);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 20, 210.0, 22);
    }

    // Beat 2 (t = 88): Second aimed Fire Bird + 32-way Crimson Bean Ring after lateral glide
    if t == 88 {
        let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
        launch_fire_bird(
            commands,
            assets,
            boss_pos,
            aim,
            bird_speed_single * 1.04,
            bean_count,
            bean_speed_single * 1.03,
            bean_step * 0.5,
            130,
        );
        state.sfx_mask |= SFX_TIME_STOP;
        state.screen_shake = 5.5;
        state.overlay_tint = Color::srgba(1.18, 0.30, 0.14, 0.24);
        spawn_shockwave(commands, assets, boss_pos, 240.0, 22);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 20, 210.0, 22);
    }

    // Beat 3 (t = 166..=262, every 16 frames = 7 consecutive shots!):
    // Iconic 7-Shot Phoenix + 32-Way Crimson Bean Fan Barrage (th08031/04.jpg!)
    if t >= 166 && t <= 262 && (t - 166) % 16 == 0 {
        let shot_idx = (t - 166) / 16; // 0..=6
        if shot_idx == 0 {
            // Lock reference aim axis at barrage onset for clean sweep herding
            let base_aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
            state.clock_angle_min = base_aim;
        }

        let phase_off = if shot_idx % 2 == 0 { 0.0 } else { bean_step * 0.5 };

        if shot_idx < 6 {
            // Smooth 6-shot sweeping Phoenix fan across the player's herding lane
            let offsets: [f32; 6] = [-0.56, -0.37, -0.18, 0.0, 0.19, 0.38];
            let sweep_angle = state.clock_angle_min + side * offsets[shot_idx as usize];
            launch_fire_bird(
                commands,
                assets,
                boss_pos,
                sweep_angle,
                bird_speed_barrage,
                bean_count,
                bean_speed_barrage,
                phase_off,
                131,
            );
            state.sfx_mask |= SFX_REWIND;
            state.screen_shake = 3.2;
            spawn_particles(commands, assets, &mut state.rng, boss_pos, 10, 175.0, 16);
        } else {
            // 7th Culminating Volley — Nirvana Twin-Phoenix (涅槃双翼) aimed around player's cutback!
            let fresh_aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
            match state.difficulty {
                Difficulty::Normal => {
                    launch_fire_bird(
                        commands,
                        assets,
                        boss_pos,
                        fresh_aim,
                        bird_speed_barrage * 1.05,
                        bean_count,
                        bean_speed_barrage,
                        phase_off,
                        130,
                    );
                }
                Difficulty::Hard | Difficulty::Lunatic => {
                    let spread = if matches!(state.difficulty, Difficulty::Lunatic) {
                        0.23_f32
                    } else {
                        0.27_f32
                    };
                    // Left & right flanking Phoenixes frame a crisp readable central corridor
                    launch_fire_bird(
                        commands,
                        assets,
                        boss_pos,
                        fresh_aim - spread,
                        bird_speed_barrage * 1.04,
                        bean_count,
                        bean_speed_barrage,
                        phase_off,
                        130,
                    );
                    launch_fire_bird(
                        commands,
                        assets,
                        boss_pos,
                        fresh_aim + spread,
                        bird_speed_barrage * 1.04,
                        0, // Single shared 32-way bean ring from the pair so lanes stay readable!
                        bean_speed_barrage,
                        phase_off,
                        131,
                    );
                }
            }
            state.sfx_mask |= SFX_TIME_RESUME;
            state.screen_shake = 7.0;
            state.overlay_tint = Color::srgba(1.30, 0.48, 0.16, 0.30);
            spawn_shockwave(commands, assets, boss_pos, 290.0, 26);
            spawn_particles(commands, assets, &mut state.rng, boss_pos, 26, 235.0, 24);
        }
    }
}
