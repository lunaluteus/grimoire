//! #12 (2026-12-17) — 祟符「御社宫司大人 · 蛇神双螺旋 ~ Mishaguji-sama · Serpent Helix」
//!
//! Original Reference:
//!   Touhou 10: Mountain of Faith (东方风神录) Stage Extra Final — Suwako Moriya
//!   Native God "Mishaguji-sama" (祟符「ミシャグジさま」)
//!
//! Faithful MoF Extra Final Mechanics (mishaguji.jpg) + LuaSTG Weekly Remix:
//!   1. Alternating Concentric Emerald Scale Rings (绿鳞交叉弹):
//!      Suwako stays centered at upper-mid screen and emits dense rings of bright emerald
//!      arrowhead scale bullets (ScaleGreen) alternating Clockwise (CW) and Counter-Clockwise (CCW).
//!      Near Suwako each ring blooms tightly and nearly radially; as radius expands, tapered
//!      polar-spiral rotation bends opposite rings into an interlocking ~70° emerald diamond
//!      crosshatch across the lower playfield (classic upward weaving / 主动上穿).
//!   2. Authentic 5-Stage HP Escalation + Final 15s Frenzy (狂暴):
//!      Matches MoF's exact 80% / 55% / 35% / 17% HP thresholds (and final 15s timeout frenzy),
//!      tightening ring cadence and rotational twist across all five stages.
//!   3. LuaSTG Weekly Remix ("蛇神双螺旋 ~ Serpent Helix"):
//!      - Golden Serpent Fang scales (ScaleGold) mark symmetric harmonic nodes on each emerald
//!        ring from Stage 1 onward, making lattice phase crystal-clear at a glance.
//!      - From Stage 2 onward, smooth harmonic radial modulation sculpts circular rings into
//!        4-lobed (Stages 2–3) and 5-lobed (Stage 4) coiled serpent waves.
//!      - In Stages 3–4, every 4th beat unleashes a Moriya Twin-Ring (fast emerald outer ring +
//!        half-phase golden inner ring) for an exhilarating Extra Final climax.

use crate::bridge::{SFX_REWIND, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Player, PlayerBullet, PracticeState, DT,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

const CENTER: Vec2 = Vec2::new(0.0, 148.0);

fn spawn_mishaguji_ring(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    origin: Vec2,
    count: usize,
    phase: f32,
    radial_speed: f32,
    gold_stride: usize,
    all_gold: bool,
    tag: u8,
) {
    let r0 = 26.0_f32;
    for k in 0..count {
        let a = phase + (k as f32 / count as f32) * TAU;
        let dir = Vec2::new(a.cos(), a.sin());
        let kind = if all_gold || (gold_stride > 0 && k % gold_stride == 0) {
            BulletKind::ScaleGold
        } else {
            BulletKind::ScaleGreen
        };
        spawn_enemy_bullet(
            commands,
            assets,
            kind,
            origin + dir * r0,
            dir * radial_speed,
            tag,
        );
    }
}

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

    let sp = state.difficulty.bullet_speed();

    // ---- 1. Exact smooth polar-spiral update for all Mishaguji scale rings (tag 140..=149) ----
    for (_, tf, mut eb, _) in e_bullets.iter_mut() {
        if !(140..=149).contains(&eb.tag) {
            continue;
        }
        let pos = tf.translation.truncate();
        let rel = pos - CENTER;
        let r = rel.length().max(1.0);
        let theta = rel.y.atan2(rel.x);
        let base_r_spd = eb.stored_vel.length();

        let (is_cw, stage_idx) = if eb.tag <= 144 {
            (true, eb.tag - 140)
        } else {
            (false, eb.tag - 145)
        };
        let dir_sign = if is_cw { -1.0_f32 } else { 1.0_f32 };

        // Tapered angular velocity: near-radial inner ring around Suwako -> crisp ~70° diamond
        // crosshatch across the lower dodging zone (exact match to mishaguji.jpg!)
        let base_omega: f32 = match stage_idx {
            0 => 0.40,
            1 => 0.44,
            2 => 0.47,
            3 => 0.50,
            _ => 0.54,
        };
        let taper = 1.0 / (1.0 + (r / 420.0) * (r / 420.0));
        let omega = dir_sign * base_omega * taper;

        // Serpent Helix twist (Stages 2–4): gentle harmonic radial undulation into 4/5-lobed waves
        let r_mod = match stage_idx {
            2 => 1.0 + 0.11 * (4.0 * theta).sin(),
            3 => 1.0 + 0.14 * (4.0 * theta).sin(),
            4 => 1.0 + 0.16 * (5.0 * theta).sin(),
            _ => 1.0,
        };

        let next_r = r + base_r_spd * r_mod * DT;
        let next_theta = theta + omega * DT;
        let next_pos = CENTER + Vec2::new(next_theta.cos() * next_r, next_theta.sin() * next_r);
        eb.vel = (next_pos - pos) / DT;
    }

    if state.spell_phase_age < 22 {
        state.clock_angle_min = 1.0;
        state.clock_angle_hour = 0.0;
        return;
    }

    // ---- 2. Authentic 5-Stage MoF HP Escalation (80% / 55% / 35% / 17% + 15s frenzy) ----
    let hp_ratio = (state.boss_hp / state.boss_max_hp.max(1.0)).clamp(0.0, 1.0);
    let hp_stage: u32 = if hp_ratio <= 0.17 || state.timer <= 15.0 {
        4
    } else if hp_ratio <= 0.35 || state.timer <= 30.0 {
        3
    } else if hp_ratio <= 0.55 || state.timer <= 45.0 {
        2
    } else if hp_ratio <= 0.80 || state.timer <= 60.0 {
        1
    } else {
        0
    };
    let stage = hp_stage.max(state.cycle_idx);

    if stage > state.cycle_idx {
        state.cycle_idx = stage;
        state.sfx_mask |= SFX_TIME_STOP;
        state.screen_shake = 7.5;
        state.overlay_tint = match stage {
            1 => Color::srgba(0.24, 1.15, 0.52, 0.24),
            2 => Color::srgba(0.55, 0.35, 1.25, 0.28),
            3 => Color::srgba(0.22, 1.28, 0.68, 0.30),
            _ => Color::srgba(1.18, 0.78, 0.20, 0.34),
        };
        spawn_shockwave(commands, assets, boss_pos, 320.0, 28);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 26, 215.0, 24);
    }

    // Per-stage parameters tuned for crisp, readable emerald crosshatch weaving
    let (cadence, ring_count, radial_base, gold_stride): (f32, usize, f32, usize) = match stage {
        0 => (
            match state.difficulty {
                Difficulty::Normal => 50.0,
                Difficulty::Hard => 42.0,
                Difficulty::Lunatic => 36.0,
            },
            match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 44,
                Difficulty::Lunatic => 50,
            },
            118.0,
            0,
        ),
        1 => (
            match state.difficulty {
                Difficulty::Normal => 44.0,
                Difficulty::Hard => 36.0,
                Difficulty::Lunatic => 31.0,
            },
            match state.difficulty {
                Difficulty::Normal => 40,
                Difficulty::Hard => 48,
                Difficulty::Lunatic => 54,
            },
            124.0,
            12,
        ),
        2 => (
            match state.difficulty {
                Difficulty::Normal => 39.0,
                Difficulty::Hard => 32.0,
                Difficulty::Lunatic => 27.0,
            },
            match state.difficulty {
                Difficulty::Normal => 44,
                Difficulty::Hard => 50,
                Difficulty::Lunatic => 56,
            },
            128.0,
            10,
        ),
        3 => (
            match state.difficulty {
                Difficulty::Normal => 35.0,
                Difficulty::Hard => 28.0,
                Difficulty::Lunatic => 24.0,
            },
            match state.difficulty {
                Difficulty::Normal => 44,
                Difficulty::Hard => 52,
                Difficulty::Lunatic => 58,
            },
            132.0,
            8,
        ),
        _ => (
            match state.difficulty {
                Difficulty::Normal => 31.0,
                Difficulty::Hard => 25.0,
                Difficulty::Lunatic => 21.0,
            },
            match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 54,
                Difficulty::Lunatic => 60,
            },
            138.0,
            6,
        ),
    };

    // Smooth cadence countdown stored in `clock_angle_min` (zero skip across stage boundaries!)
    state.clock_angle_min -= 1.0;
    if state.clock_angle_min > 0.0 {
        return;
    }
    state.clock_angle_min = cadence;

    let ring_idx = state.clock_angle_hour as u32;
    state.clock_angle_hour += 1.0;

    let is_cw = ring_idx % 2 == 0;
    let tag: u8 = if is_cw {
        140 + (stage as u8).min(4)
    } else {
        145 + (stage as u8).min(4)
    };
    let step_a = TAU / ring_count as f32;
    let phase = (ring_idx as f32) * (step_a * 0.37) + if is_cw { 0.0 } else { step_a * 0.5 };
    let radial_spd = radial_base * sp;

    spawn_mishaguji_ring(
        commands,
        assets,
        boss_pos,
        ring_count,
        phase,
        radial_spd,
        gold_stride,
        false,
        tag,
    );

    // Stages 3–4 Moriya Twin-Ring climax: every 4th beat pairs a slower half-phase golden ring
    if stage >= 3 && ring_idx % 4 == 3 {
        let inner_count = (ring_count / 2).max(18);
        let opp_tag: u8 = if is_cw {
            145 + (stage as u8).min(4)
        } else {
            140 + (stage as u8).min(4)
        };
        spawn_mishaguji_ring(
            commands,
            assets,
            boss_pos,
            inner_count,
            phase + TAU / (inner_count as f32 * 2.0),
            radial_spd * 0.78,
            0,
            true,
            opp_tag,
        );
        spawn_shockwave(commands, assets, boss_pos, 230.0, 20);
    }

    state.sfx_mask |= SFX_REWIND;
    spawn_particles(commands, assets, &mut state.rng, boss_pos, 7, 130.0, 14);
}
