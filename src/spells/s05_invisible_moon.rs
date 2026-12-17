//! #05 (2026-12-17) — 散符「月蚀双瞳 ~ Eclipse of the Invisible Moon」
//!
//! Original Reference:
//!   Touhou 8: Imperishable Night (东方永夜抄) Stage 5 — Reisen Udongein Inaba
//!   Spread Sign "Moon of Truth (Invisible Full Moon)" (散符「真実の月(インビジブルフルムーン)」)
//!
//! Faithful IN Sequential-Frame Mechanics (01.jpg -> 05.jpg) + LuaSTG Weekly Remix ("月蚀双瞳"):
//!   1. Dense Concentric Bullet-Pill Walls (赤・赤・青・青):
//!      Opens with a dense crimson wall followed by paired Red-Red and Blue-Blue pill rings.
//!   2. Lunatic Red Eyes Illusion (Intangible Invisible Phase-Through):
//!      On even cycles, Reisen's crimson eyes blaze across the full moon: all Red & Blue walls
//!      vanish completely and become 100% intangible so you literally walk straight through the
//!      impassable rings, followed by a 0.27s shimmering telegraph before they snap back solid!
//!   3. 16-Familiar Awakening Orb Web:
//!      Radiating familiars lay a spiral web of stationary dark-violet orbs that stay visible
//!      and solid throughout the illusion, then awaken into moving royal-blue orbs on the next pulse!
//!   4. Creative Twist ("双色相位虚实" on Odd Cycles):
//!      Chromatic polarity flip! First the crimson eye phases out ONLY Red rings (Blue stays solid),
//!      then flips polarity so Red solidifies while Blue vanishes — a crisp phase-stepping puzzle!

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave,
    spawn_staged_bullet, BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Player, PlayerBullet,
    PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

const CYCLE_LEN: u32 = 240; // 4.00s hypnotic lunar cycle
const ANCHORS_X: [f32; 6] = [0.0, 56.0, -56.0, 38.0, -38.0, 0.0];

/// Returns (is_intangible, visual_scale) for a phase window [start, shimmer, end).
#[inline]
fn phase_state(cf: u32, start: u32, shimmer: u32, end: u32) -> (bool, f32) {
    if cf >= start && cf < shimmer {
        (true, 0.0)
    } else if cf >= shimmer && cf < end {
        let u = (cf - shimmer) as f32 / (end - shimmer) as f32;
        (true, 0.28 + 0.58 * u)
    } else {
        (false, 1.0)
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
    if state.spell_phase_age < 22 {
        state.boss_target = Vec2::new(0.0, 168.0);
        state.time_frozen = false;
        state.rewind_active = false;
        return;
    }

    let t = state.spell_phase_age - 22;
    let cf = t % CYCLE_LEN;
    let cycle = t / CYCLE_LEN;
    state.cycle_idx = cycle;

    let sp = state.difficulty.bullet_speed();
    let is_odd = cycle % 2 == 1;

    // Gentle lunar drift near the end of each cycle
    let anchor_idx = if cf >= 204 {
        ((cycle + 1) as usize) % ANCHORS_X.len()
    } else {
        (cycle as usize) % ANCHORS_X.len()
    };
    state.boss_target = Vec2::new(ANCHORS_X[anchor_idx], 168.0);

    // =========================================================================
    // 1. Concentric Bullet-Pill Walls: Opening Red + Red-Red-Blue-Blue
    //    (cf = 4, 24, 40, 56, 72)
    // =========================================================================
    let ring_spec: Option<(BulletKind, u32, f32, u8, f32)> = match cf {
        4 => {
            let n = match state.difficulty {
                Difficulty::Normal => 52,
                Difficulty::Hard => 68,
                Difficulty::Lunatic => 88,
            };
            Some((BulletKind::PillRed, n, 140.0, 70, 0.0))
        }
        24 => {
            let n = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 60,
                Difficulty::Lunatic => 76,
            };
            Some((BulletKind::PillRed, n, 130.0, 70, 0.02))
        }
        40 => {
            let n = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 60,
                Difficulty::Lunatic => 76,
            };
            Some((BulletKind::PillRed, n, 122.0, 70, 0.04))
        }
        56 => {
            let n = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 60,
                Difficulty::Lunatic => 76,
            };
            Some((BulletKind::PillBlue, n, 114.0, 71, 0.06))
        }
        72 => {
            let n = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 60,
                Difficulty::Lunatic => 76,
            };
            Some((BulletKind::PillBlue, n, 106.0, 71, 0.08))
        }
        _ => None,
    };

    if let Some((kind, ways, spd_base, tag, offset)) = ring_spec {
        let base_a = (cycle as f32) * 0.31 + offset;
        let spd = spd_base * sp;
        for k in 0..ways {
            let a = base_a + (k as f32 / ways as f32) * TAU;
            let dir = Vec2::new(a.cos(), a.sin());
            spawn_enemy_bullet(
                commands,
                assets,
                kind,
                boss_pos + dir * 20.0,
                dir * spd,
                tag,
            );
        }
        if cf == 4 {
            spawn_particles(commands, assets, &mut state.rng, boss_pos, 16, 160.0, 18);
        }
    }

    // =========================================================================
    // 2. 16-Familiar Spiral Web of Stationary Dark-Violet Orbs (cf = 54, 72, 90, 108)
    //    Stays visible & solid during the illusion, then awakens into moving blue orbs!
    // =========================================================================
    if cf >= 54 && cf <= 108 && (cf - 54) % 18 == 0 {
        let step_i = (cf - 54) / 18; // 0..=3
        let fam_ways: u32 = match state.difficulty {
            Difficulty::Normal => 12,
            Difficulty::Hard => 16,
            Difficulty::Lunatic => 18,
        };
        let radius = 52.0 + (step_i as f32) * 50.0;
        let spin_dir = if is_odd { -1.0 } else { 1.0 };
        let base_a = (cycle as f32) * 0.43 + (step_i as f32) * 0.14 * spin_dir;
        let wake_spd = (102.0 + (step_i as f32) * 8.0) * sp;

        for k in 0..fam_ways {
            let a = base_a + (k as f32 / fam_ways as f32) * TAU;
            let dir = Vec2::new(a.cos(), a.sin());
            let pt = boss_pos + dir * radius;
            // Point-blank safety protection matching real IN (never spawns directly on player!)
            if pt.distance_squared(player_pos) < 38.0 * 38.0 {
                continue;
            }
            if pt.x.abs() > 228.0 || pt.y < -304.0 || pt.y > 304.0 {
                continue;
            }
            let wake_vel = dir * wake_spd;
            spawn_staged_bullet(
                commands,
                assets,
                BulletKind::OrbViolet,
                pt,
                wake_vel,
                wake_vel,
                72,
            );
        }
    }

    // =========================================================================
    // 3. Lunatic Red Eyes Flash Cues & Polarity Flip Events
    // =========================================================================
    if !is_odd {
        // Even Cycle: Classic Invisible Full Moon (all Red & Blue pills vanish together)
        if cf == 92 {
            state.time_frozen = true;
            state.rewind_active = false;
            state.sfx_mask |= SFX_TIME_STOP;
            state.overlay_tint = Color::srgba(0.95, 0.14, 0.28, 0.34);
            state.screen_shake = 5.5;
            spawn_shockwave(commands, assets, boss_pos, 320.0, 28);
        } else if cf == 170 {
            state.time_frozen = false;
            state.sfx_mask |= SFX_TIME_RESUME;
            state.overlay_tint = Color::srgba(0.75, 0.65, 1.0, 0.22);
            spawn_shockwave(commands, assets, boss_pos, 260.0, 22);
        }
    } else {
        // Odd Cycle: Chromatic Eclipse Twist (Red vanishes first -> flips to Blue vanishing!)
        if cf == 84 {
            state.time_frozen = true;
            state.rewind_active = false;
            state.sfx_mask |= SFX_TIME_STOP;
            state.overlay_tint = Color::srgba(1.0, 0.16, 0.30, 0.30);
            state.screen_shake = 4.5;
            spawn_shockwave(commands, assets, boss_pos, 290.0, 26);
        } else if cf == 142 {
            state.time_frozen = false;
            state.rewind_active = true;
            state.sfx_mask |= SFX_REWIND;
            state.overlay_tint = Color::srgba(0.32, 0.48, 1.15, 0.28);
            state.screen_shake = 4.0;
            spawn_shockwave(commands, assets, boss_pos, 290.0, 24);
        } else if cf == 200 {
            state.rewind_active = false;
            state.sfx_mask |= SFX_TIME_RESUME;
            spawn_shockwave(commands, assets, boss_pos, 240.0, 20);
        }
    }

    // =========================================================================
    // 4. Apply Phase Visibility / Intangibility + Awaken Familiar Orbs (cf == 176)
    // =========================================================================
    let (red_intang, red_scale) = if !is_odd {
        phase_state(cf, 92, 154, 170)
    } else {
        phase_state(cf, 84, 126, 142)
    };
    let (blue_intang, blue_scale) = if !is_odd {
        phase_state(cf, 92, 154, 170)
    } else {
        phase_state(cf, 142, 184, 200)
    };

    for (_ent, mut tf, mut eb, mut mesh) in e_bullets.iter_mut() {
        match eb.tag {
            70 => {
                eb.intangible = red_intang;
                tf.scale = Vec3::splat(red_scale);
            }
            71 => {
                eb.intangible = blue_intang;
                tf.scale = Vec3::splat(blue_scale);
            }
            72 if cf == 176 => {
                // Dark stationary orbs awaken into bright moving royal-blue orbs (IN 05.jpg!)
                eb.kind = BulletKind::OrbBlue;
                *mesh = Mesh2d(assets.orb_blue.clone());
                eb.vel = eb.stored_vel;
                eb.tag = 73;
            }
            _ => {}
        }
    }
}
