//! #04 (2026-12-17) — 秘术「一子相传之星仪 ~ Pentagram Transit」
//!
//! Original Reference:
//!   Touhou 10: Mountain of Faith (东方风神录) Stage 5 — Sanae Kochiya
//!   Esoterica "Gray Thaumaturgy" / "Forgotten Ritual" / "Secretly Inherited Art of Danmaku"
//!   (秘術「グレイソーマタージ」 / 秘術「忘却の祭儀」 / 秘術「一子相伝の弾幕」)
//!
//! Faithful MoF Sequential-Frame Mechanics + LuaSTG Weekly Remix ("双星仪"):
//!   1. Player-Anchored Nested Pentagram Tracing:
//!      At the start of each cycle, Sanae locks the star axis toward the player and draws
//!      2 (Normal) or 3 (Hard/Lunatic) concentric glowing pentagrams stroke-by-stroke
//!      (inner pink-red pellets, middle inverted royal-blue rice, outer cyan-white pellets).
//!   2. 5-Copy Rigid Pentagram Split (5重五芒星分裂):
//!      Each drawn pentagram is actually 5 overlapped copies that translate rigidly outward
//!      along the 5 vertices of a pentagon, separating into 5 crisp intact mini-pentagrams!
//!   3. Pinwheel Arm Unwind -> Constellation Stream:
//!      After clearing Sanae's ritual circle, all 5 mini-pentagrams smoothly curl their tips
//!      into glowing pinwheels and unwind cleanly into straight, readable star-constellation
//!      lanes across the lower playfield (zero sudden snaps near the player!).
//!   4. Creative Twist ("双星仪"):
//!      Alternating CW/CCW star chirality per cycle + Golden Miracle Star-Vertex accents
//!      as Sanae shifts horizontally between ritual casts.

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave,
    spawn_staged_bullet, BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Player, PlayerBullet,
    PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

const CYCLE_LEN: u32 = 210; // 3.50s crisp zero-dead-air ritual cycle
const ANCHORS_X: [f32; 6] = [0.0, 62.0, -62.0, 44.0, -44.0, 0.0];

fn spawn_pentagram_edge(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    boss_pos: Vec2,
    player_pos: Vec2,
    kind: BulletKind,
    radius: f32,
    base_angle: f32,
    chirality: f32,
    edge_idx: u32,
    pts_per_edge: u32,
    slide_spd: f32,
    final_spd: f32,
    sp: f32,
    tag_base: u8,
) {
    let i0 = (edge_idx * 2) % 5;
    let i1 = ((edge_idx + 1) * 2) % 5;
    let a0 = base_angle + chirality * (i0 as f32) * (TAU / 5.0);
    let a1 = base_angle + chirality * (i1 as f32) * (TAU / 5.0);

    let p0 = boss_pos + Vec2::new(a0.cos() * radius, a0.sin() * radius);
    let p1 = boss_pos + Vec2::new(a1.cos() * radius, a1.sin() * radius);
    let edge_dir = (p1 - p0).normalize_or_zero();
    let tag = tag_base + (edge_idx as u8);

    // 5 overlapped copies translating rigidly along the 5 pentagon vertex directions!
    for copy_m in 0..5_u32 {
        let copy_a = base_angle + (copy_m as f32) * (TAU / 5.0);
        let copy_dir = Vec2::new(copy_a.cos(), copy_a.sin());
        let slide_vel = copy_dir * (slide_spd * sp);

        for j in 0..pts_per_edge {
            let frac = (j as f32) / (pts_per_edge as f32);
            let pt = p0.lerp(p1, frac);
            if pt.distance_squared(player_pos) < 34.0 * 34.0 {
                continue;
            }
            let rel_dir = (pt - boss_pos).normalize_or_zero();
            // Star tips (frac near 0 or 1) peel slightly faster -> signature MoF pinwheel curl!
            let tip_factor = ((frac - 0.5).abs() * 2.0).clamp(0.0, 1.0);
            let unwind_dir = (copy_dir * 0.56 + rel_dir * 0.28 + edge_dir * (0.44 * chirality))
                .normalize_or_zero();
            let final_vel = unwind_dir * ((final_spd + tip_factor * 42.0) * sp);

            spawn_staged_bullet(commands, assets, kind, pt, slide_vel, final_vel, tag);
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

    if state.spell_phase_age < 22 {
        state.boss_target = Vec2::new(0.0, 168.0);
        return;
    }

    let t = state.spell_phase_age - 22;
    let cf = t % CYCLE_LEN;
    let cycle = t / CYCLE_LEN;
    state.cycle_idx = cycle;

    let sp = state.difficulty.bullet_speed();
    let ch: f32 = if cycle % 2 == 0 { 1.0 } else { -1.0 };

    // Smoothly shift Sanae horizontally right after the 5 mini-pentagrams launch (cf >= 100)
    let anchor_idx = if cf >= 100 {
        ((cycle + 1) as usize) % ANCHORS_X.len()
    } else {
        (cycle as usize) % ANCHORS_X.len()
    };
    state.boss_target = Vec2::new(ANCHORS_X[anchor_idx], 168.0);

    // =========================================================================
    // 1. Lock Star Orientation Toward Player at cf == 0 (authentic MoF aiming!)
    //    Stored cleanly in state.clock_angle_hour (clock is hidden for #04).
    // =========================================================================
    if cf == 0 {
        let to_p = player_pos - boss_pos;
        state.clock_angle_hour = to_p.y.atan2(to_p.x);
        state.rewind_active = true;
        state.overlay_tint = Color::srgba(0.22, 0.85, 0.55, 0.18);
        state.sfx_mask |= SFX_TIME_RESUME;
        spawn_shockwave(commands, assets, boss_pos, 195.0, 22);
    }
    if cf == 34 {
        state.rewind_active = false;
    }

    let aim_a = state.clock_angle_hour;

    // =========================================================================
    // 2. Stroke-by-Stroke 5-Edge Pentagram Drawing (cf = 0, 5, 10, 15, 20):
    //    Draws 2 (Normal) or 3 (Hard/Lunatic) nested concentric 5-copy stars!
    // =========================================================================
    if cf <= 20 && cf % 5 == 0 {
        let edge_idx = cf / 5; // 0..=4
        let (pts_red, pts_blue, pts_cyan): (u32, u32, u32) = match state.difficulty {
            Difficulty::Normal => (5, 5, 0),
            Difficulty::Hard => (5, 6, 5),
            Difficulty::Lunatic => (6, 7, 6),
        };

        // Inner Pink-Red Pellet Pentagram (tag 40..44)
        spawn_pentagram_edge(
            commands,
            assets,
            boss_pos,
            player_pos,
            BulletKind::PelletRed,
            60.0,
            aim_a + PI / 5.0,
            ch,
            edge_idx,
            pts_red,
            102.0,
            148.0,
            sp,
            40,
        );

        // Middle Royal-Blue Rice Pentagram (inverted 36 deg, interlocking vertices! tag 50..54)
        spawn_pentagram_edge(
            commands,
            assets,
            boss_pos,
            player_pos,
            BulletKind::RiceBlue,
            92.0,
            aim_a,
            -ch,
            edge_idx,
            pts_blue,
            122.0,
            174.0,
            sp,
            50,
        );

        // Outer Cyan-White Star Pentagram (Hard & Lunatic, tag 60..64)
        if pts_cyan > 0 {
            spawn_pentagram_edge(
                commands,
                assets,
                boss_pos,
                player_pos,
                BulletKind::PelletCyan,
                120.0,
                aim_a + PI / 5.0,
                ch,
                edge_idx,
                pts_cyan,
                142.0,
                198.0,
                sp,
                60,
            );
        }

        if edge_idx == 4 {
            spawn_particles(commands, assets, &mut state.rng, boss_pos, 18, 175.0, 20);
        }
    }

    // =========================================================================
    // 3. Creative Twist ("双星仪"): Golden Miracle Star-Vertex Accents
    //    Fired at cf == 42 (pentagram burst!) and cf == 124 (mid-glide rhythm!)
    // =========================================================================
    if cf == 42 {
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 265.0, 26);
        let spokes: u32 = match state.difficulty {
            Difficulty::Normal => 5,
            Difficulty::Hard => 10,
            Difficulty::Lunatic => 15,
        };
        for k in 0..spokes {
            let a = aim_a + (k as f32 / spokes as f32) * TAU;
            let spd = (if k % 2 == 0 { 166.0 } else { 134.0 }) * sp;
            spawn_enemy_bullet(
                commands,
                assets,
                BulletKind::StarGold,
                boss_pos + Vec2::new(a.cos() * 24.0, a.sin() * 24.0),
                Vec2::new(a.cos() * spd, a.sin() * spd),
                0,
            );
        }
    }

    if cf == 124 {
        let spokes: u32 = match state.difficulty {
            Difficulty::Normal => 8,
            Difficulty::Hard => 12,
            Difficulty::Lunatic => 16,
        };
        let to_p = player_pos - boss_pos;
        let p_ang = to_p.y.atan2(to_p.x);
        for k in 0..spokes {
            let a = p_ang + ((k as f32 + 0.5) / spokes as f32) * TAU;
            let spd = 152.0 * sp;
            spawn_enemy_bullet(
                commands,
                assets,
                BulletKind::StarGold,
                boss_pos + Vec2::new(a.cos() * 22.0, a.sin() * 22.0),
                Vec2::new(a.cos() * spd, a.sin() * spd),
                0,
            );
        }
    }

    // =========================================================================
    // 4. Synchronized 3-Stage Pentagram Evolution:
    //    - Stage 1 (age < hold_end): Held crisp while all 5 edges finish drawing
    //    - Stage 2 (hold_end .. unwind_start): Rigid 5-copy pentagram split!
    //    - Stage 3 (unwind_start .. unwind_end): Smooth pinwheel unwind -> straight!
    // =========================================================================
    for (_ent, _tf, mut eb, _) in e_bullets.iter_mut() {
        let (base_hold, edge_idx) = if (40..=44).contains(&eb.tag) {
            (36_u32, (eb.tag - 40) as u32)
        } else if (50..=54).contains(&eb.tag) {
            (42_u32, (eb.tag - 50) as u32)
        } else if (60..=64).contains(&eb.tag) {
            (48_u32, (eb.tag - 60) as u32)
        } else {
            continue;
        };

        let hold_end = base_hold - edge_idx * 5;
        let unwind_start = hold_end + 34;
        let unwind_end = unwind_start + 26;

        if eb.age == hold_end {
            // All 5 edges launch simultaneously into 5 intact translating mini-pentagrams!
            eb.vel = eb.stored_vel;
        } else if eb.age > unwind_start && eb.age <= unwind_end {
            let u = (eb.age - unwind_start) as f32 / (unwind_end - unwind_start) as f32;
            let ease = u * u * (3.0 - 2.0 * u);
            eb.vel = eb.stored_vel.lerp(eb.rewind_vel, ease);
        }
    }
}
