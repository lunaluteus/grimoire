//! #10 (2026-12-17) — 「地底蔷薇 · 无意识绽放 ~ Subterranean Rose · Unconscious Bloom」
//!
//! Original Reference:
//!   Touhou 11: Subterranean Animism (东方地灵殿) Stage Extra Final — Koishi Komeiji
//!   "Subterranean Rose" (「サブタレイニアンローズ」)
//!
//! Faithful SA Extra 4-Stage Architecture (rose_1..4.jpg) + LuaSTG Weekly Remix:
//!   Koishi expands alternating concentric rings around herself:
//!     - Blue rings (OrbBlue + contiguous RoseBlue arc) rotating Clockwise (CW)
//!     - Red rings (OrbRed + contiguous RoseRed arc) rotating Counter-Clockwise (CCW)
//!   Four authentic HP-quartile stages:
//!     1. Stage 0 (100% -> 75% HP): 8 contiguous giant roses per ring, steady radial flow.
//!     2. Stage 1 (75% -> 50% HP): 6 giant roses per ring, faster expansion & rotation.
//!     3. Stage 2 (50% -> 25% HP): Half-circle (180°) solid rose wall, slower radial pace.
//!     4. Stage 3 (25% -> 0% HP): Rapid-fire dense alternating rings with 4 giant roses each.
//!   LuaSTG Weekly Remix ("Unconscious Bloom"):
//!     - Boundary roses framing each rose-to-orb edge in Stages 1–3 shed a crisp tangent
//!       petal spark (PelletCyan / PelletRed) as the ring crosses mid-screen (r = 225px).
//!     - In Stage 3, concentric rings breathe with a smooth radius-coupled angular sway
//!       so every ring stays perfectly rigid while gently reversing sweep across lower playfield.

use crate::bridge::{SFX_REWIND, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Player, PlayerBullet, PracticeState, DT,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

const CENTER: Vec2 = Vec2::new(0.0, 150.0);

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
    state.rewind_active = false;
    state.boss_target = CENTER;
    state.clock_angle_min = 0.0;

    let sp = state.difficulty.bullet_speed();

    // ---- Exact rigid polar-spiral update for all Subterranean Rose ring bullets (tag 110..=119) ----
    let mut bloom_sparks: Vec<(BulletKind, Vec2, Vec2)> = Vec::new();

    for (_, tf, mut eb, _) in e_bullets.iter_mut() {
        if !(110..=127).contains(&eb.tag) {
            continue;
        }
        let pos = tf.translation.truncate();
        let rel = pos - CENTER;
        let r = rel.length().max(1.0);
        let theta = rel.y.atan2(rel.x);
        let r_spd = eb.stored_vel.length();

        let (is_blue, stage_idx, is_edge_bloomer) = match eb.tag {
            110..=113 => (true, eb.tag - 110, false),
            114..=117 => (false, eb.tag - 114, false),
            120..=123 => (true, eb.tag - 120, true),
            124..=127 => (false, eb.tag - 124, true),
            _ => continue,
        };

        let base_omega: f32 = match stage_idx {
            0 => 0.50,
            1 => 0.62,
            2 => 0.44,
            _ => 0.58,
        };
        let dir_sign = if is_blue { -1.0_f32 } else { 1.0_f32 };
        // Stage 3: smooth radius-coupled subconscious breathing sway (ring stays 100% rigid!)
        let sway = if stage_idx == 3 {
            ((r - 170.0) * 0.0115).cos()
        } else {
            1.0
        };
        let omega = dir_sign * base_omega * sway;

        let next_r = r + r_spd * DT;
        let next_theta = theta + omega * DT;
        let next_pos = CENTER + Vec2::new(next_theta.cos() * next_r, next_theta.sin() * next_r);
        eb.vel = (next_pos - pos) / DT;

        // Unconscious Bloom twist: boundary roses shed one tangent petal spark at mid-screen
        if is_edge_bloomer && !eb.rewound && r >= 225.0 {
            eb.rewound = true;
            let tang = Vec2::new(-theta.sin(), theta.cos()) * dir_sign;
            let rad = Vec2::new(theta.cos(), theta.sin());
            let spark_vel = (tang * 0.78 + rad * 0.62).normalize() * (88.0 * sp);
            let spark_kind = if is_blue {
                BulletKind::PelletCyan
            } else {
                BulletKind::PelletRed
            };
            bloom_sparks.push((spark_kind, pos, spark_vel));
        }
    }

    for (kind, pos, vel) in bloom_sparks {
        spawn_enemy_bullet(commands, assets, kind, pos, vel, 0);
    }

    if state.spell_phase_age < 24 {
        return;
    }

    let t = state.spell_phase_age - 24;
    let hp_ratio = (state.boss_hp / state.boss_max_hp.max(1.0)).clamp(0.0, 1.0);

    // Four authentic HP-quartile stages (also advances gracefully on timeout practice)
    let hp_stage: u32 = if hp_ratio <= 0.25 || state.timer <= 16.0 {
        3
    } else if hp_ratio <= 0.50 || state.timer <= 34.0 {
        2
    } else if hp_ratio <= 0.75 || state.timer <= 52.0 {
        1
    } else {
        0
    };
    let stage = hp_stage.max(state.cycle_idx);

    if stage > state.cycle_idx {
        state.cycle_idx = stage;
        state.sfx_mask |= SFX_TIME_STOP;
        state.screen_shake = 8.0;
        state.overlay_tint = match stage {
            1 => Color::srgba(0.28, 0.58, 1.25, 0.30),
            2 => Color::srgba(1.25, 0.38, 0.18, 0.36),
            _ => Color::srgba(1.10, 0.22, 0.68, 0.38),
        };
        spawn_shockwave(commands, assets, boss_pos, 330.0, 30);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 28, 220.0, 26);
    }

    // Per-stage ring parameters faithfully matching SA Extra Subterranean Rose (rose_1..4.jpg)
    let (cadence, ring_count, rose_count, radial_base): (u32, usize, usize, f32) = match stage {
        0 => {
            let cad = match state.difficulty {
                Difficulty::Normal => 72,
                Difficulty::Hard => 62,
                Difficulty::Lunatic => 54,
            };
            let cnt = match state.difficulty {
                Difficulty::Normal => 40,
                Difficulty::Hard => 46,
                Difficulty::Lunatic => 52,
            };
            (cad, cnt, 8, 102.0)
        }
        1 => {
            let cad = match state.difficulty {
                Difficulty::Normal => 64,
                Difficulty::Hard => 54,
                Difficulty::Lunatic => 46,
            };
            let cnt = match state.difficulty {
                Difficulty::Normal => 44,
                Difficulty::Hard => 50,
                Difficulty::Lunatic => 56,
            };
            (cad, cnt, 6, 126.0)
        }
        2 => {
            let cad = match state.difficulty {
                Difficulty::Normal => 70,
                Difficulty::Hard => 60,
                Difficulty::Lunatic => 52,
            };
            let cnt = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 48,
                Difficulty::Lunatic => 54,
            };
            // Authentic Stage 3: HALF the entire ring is a solid sweeping Rose wall!
            (cad, cnt, cnt / 2, 96.0)
        }
        _ => {
            let cad = match state.difficulty {
                Difficulty::Normal => 48,
                Difficulty::Hard => 40,
                Difficulty::Lunatic => 34,
            };
            let cnt = match state.difficulty {
                Difficulty::Normal => 48,
                Difficulty::Hard => 56,
                Difficulty::Lunatic => 64,
            };
            // Authentic Stage 4: rapid-fire dense rings with 4 giant roses
            (cad, cnt, 4, 112.0)
        }
    };

    if t % cadence == 0 {
        let wave_idx = t / cadence;
        let is_blue = wave_idx % 2 == 0; // First wave Blue (CW), second Red (CCW), alternating!
        state.sfx_mask |= SFX_REWIND;

        // Golden-angle / alternating phase offset so rose arcs sweep every sector organically
        let base_ang = (wave_idx as f32) * 1.18 + (stage as f32) * 0.55;
        let r_spd = radial_base * sp;
        let spawn_r = 24.0_f32;
        let base_tag: u8 = if is_blue {
            110 + (stage as u8)
        } else {
            114 + (stage as u8)
        };
        let bloom_enabled = stage >= 1 && wave_idx % 2 == 1;

        for k in 0..ring_count {
            let a = base_ang + (k as f32 / ring_count as f32) * TAU;
            let dir = Vec2::new(a.cos(), a.sin());
            let pos = CENTER + dir * spawn_r;
            let vel = dir * r_spd;

            let is_rose = k < rose_count;
            let kind = if is_rose {
                if is_blue {
                    BulletKind::RoseBlue
                } else {
                    BulletKind::RoseRed
                }
            } else if is_blue {
                BulletKind::OrbBlue
            } else {
                BulletKind::OrbRed
            };

            let is_edge_rose = is_rose && (k == 0 || k + 1 == rose_count);
            let tag = if bloom_enabled && is_edge_rose {
                base_tag + 10
            } else {
                base_tag
            };

            spawn_enemy_bullet(commands, assets, kind, pos, vel, tag);
        }
    }
}
