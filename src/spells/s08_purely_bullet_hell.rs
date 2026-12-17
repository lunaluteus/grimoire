//! #08 (2026-12-17) — 纯符「纯粹弹幕地狱·棱镜 ~ Purely Bullet Hell · Prism」
//!
//! Original Reference:
//!   Touhou 15: Legacy of Lunatic Kingdom (东方绀珠传) Stage 6 Final — Junko
//!   Pure Sign "Purely Bullet Hell" (純符「ピュアリーバレットヘル」)
//!
//! Faithful LoLK 4-Phase Pure Stacking (pbh_1..4.png) + LuaSTG Weekly Remix ("纯色棱镜"):
//!   1. Stage 0 (100% -> 75% HP, pbh_4.png): Pure Red Rings (OrbRed)
//!      Razor-clean concentric red-rimmed white orbs expanding in half-step dual-speed rhythm.
//!   2. Stage 1 (75% -> 50% HP, pbh_1.png): + Orbiting Off-Center Violet Rings (OrbViolet)
//!      A revolving emitter orbiting Junko unleashes rolling asymmetric violet circles.
//!   3. Stage 2 (50% -> 25% HP, pbh_2.png): + Twin Left/Right Blue Portal Rings (OrbBlue)
//!      Two glowing blue portal rings materialize symmetrically at (-196, 48) and (+196, 48),
//!      pouring diagonal blue orb waves across the red/violet lattice.
//!   4. Stage 3 (25% -> 0% HP, pbh_3.png): + Blazing Radial Lavender-White Glow Spears
//!      Full 4-layer pure bullet hell! Sweeping radial bursts of RiceWhite/RiceBlue spears
//!      radiate from Junko's inner halo while our "Prism Resonance" twist modulates layer
//!      cadence in a clean 3.5s harmonic breath (100% pure straight-line reading!).

use crate::bridge::{SFX_REWIND, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

const PORTAL_OFFSETS: [(f32, f32); 2] = [(-196.0, -110.0), (196.0, -110.0)];

pub fn step(
    commands: &mut Commands,
    state: &mut PracticeState,
    assets: &DanmakuAssets,
    _player_pos: Vec2,
    boss_pos: Vec2,
    _e_bullets: &mut Query<
        (Entity, &mut Transform, &mut EnemyBullet, &mut Mesh2d),
        (Without<Player>, Without<Boss>, Without<PlayerBullet>, Without<BombOrb>),
    >,
) {
    state.time_frozen = false;
    state.boss_target = Vec2::new(0.0, 158.0);
    state.clock_angle_min = 0.0;

    if state.spell_phase_age < 24 {
        return;
    }

    let t = state.spell_phase_age - 24;
    let sp = state.difficulty.bullet_speed();
    let hp_ratio = (state.boss_hp / state.boss_max_hp.max(1.0)).clamp(0.0, 1.0);

    // Authentic 4-phase stacking by HP quartiles (also progresses smoothly if timing out)
    let hp_stage: u32 = if hp_ratio <= 0.25 || state.timer <= 14.0 {
        3
    } else if hp_ratio <= 0.50 || state.timer <= 29.0 {
        2
    } else if hp_ratio <= 0.75 || state.timer <= 45.0 {
        1
    } else {
        0
    };
    let stage = hp_stage.max(state.cycle_idx);

    if stage > state.cycle_idx {
        let prev = state.cycle_idx;
        state.cycle_idx = stage;
        state.sfx_mask |= SFX_TIME_STOP;
        state.screen_shake = 8.0;
        state.overlay_tint = match stage {
            1 => Color::srgba(0.95, 0.25, 1.15, 0.30),
            2 => Color::srgba(0.25, 0.52, 1.20, 0.32),
            _ => Color::srgba(1.25, 0.35, 0.75, 0.38),
        };
        spawn_shockwave(commands, assets, boss_pos, 320.0, 30);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 28, 215.0, 26);

        // Spawn twin left/right blue portal familiars when entering Stage 2 (pbh_2.png!)
        if prev < 2 && stage >= 2 {
            for (idx, &(ox, oy)) in PORTAL_OFFSETS.iter().enumerate() {
                let ang = oy.atan2(ox);
                let rad = (ox * ox + oy * oy).sqrt();
                commands.spawn((
                    Familiar {
                        base_angle: ang,
                        radius: rad,
                        is_cyan: idx == 0,
                    },
                    Mesh2d(assets.familiar_orb.clone()),
                    MeshMaterial2d(assets.mat_white.clone()),
                    Transform::from_xyz(boss_pos.x + ox, boss_pos.y + oy, 8.0),
                ));
            }
        }
    }

    // Creative Twist ("纯色棱镜 / Prism Resonance"): gentle 3.5s harmonic breath in Stage 3
    let prism_mod = if stage >= 3 {
        1.0 + 0.10 * ((t as f32) * (TAU / 210.0)).sin()
    } else {
        1.0
    };

    // =========================================================================
    // Layer 1 (Stage 0+): Pure Red Rings (pbh_4.png)
    // =========================================================================
    let red_cd: u32 = match state.difficulty {
        Difficulty::Normal => 34,
        Difficulty::Hard => 28,
        Difficulty::Lunatic => 22,
    };
    if t % red_cd == 0 {
        let wave = t / red_cd;
        let ways: u32 = match state.difficulty {
            Difficulty::Normal => 18,
            Difficulty::Hard => 24,
            Difficulty::Lunatic => 32,
        };
        let half = if wave % 2 == 1 { 0.5 } else { 0.0 };
        let base_a = (wave as f32) * 0.055;
        let spd = (if wave % 2 == 0 { 134.0 } else { 158.0 }) * sp * prism_mod;

        for k in 0..ways {
            let a = base_a + ((k as f32 + half) / ways as f32) * TAU;
            let dir = Vec2::new(a.cos(), a.sin());
            spawn_enemy_bullet(
                commands,
                assets,
                BulletKind::OrbRed,
                boss_pos + dir * 24.0,
                dir * spd,
                0,
            );
        }
    }

    // =========================================================================
    // Layer 2 (Stage 1+): Orbiting Off-Center Violet Rings (pbh_1.png)
    // =========================================================================
    if stage >= 1 {
        let vio_cd: u32 = match state.difficulty {
            Difficulty::Normal => 44,
            Difficulty::Hard => 36,
            Difficulty::Lunatic => 30,
        };
        if t % vio_cd == 10 {
            let wave = t / vio_cd;
            let orbit_a = (t as f32) * 0.044;
            let emitter = boss_pos + Vec2::new(orbit_a.cos() * 58.0, orbit_a.sin() * 44.0);
            let ways: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 20,
                Difficulty::Lunatic => 26,
            };
            let base_a = -(wave as f32) * 0.13;
            let spd = 122.0 * sp * (2.0 - prism_mod);

            for k in 0..ways {
                let a = base_a + (k as f32 / ways as f32) * TAU;
                let dir = Vec2::new(a.cos(), a.sin());
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::OrbViolet,
                    emitter + dir * 12.0,
                    dir * spd,
                    0,
                );
            }
        }
    }

    // =========================================================================
    // Layer 3 (Stage 2+): Twin Left/Right Blue Portal Rings (pbh_2.png)
    // =========================================================================
    if stage >= 2 {
        let blue_cd: u32 = match state.difficulty {
            Difficulty::Normal => 52,
            Difficulty::Hard => 42,
            Difficulty::Lunatic => 34,
        };
        if t % blue_cd == 18 {
            let wave = t / blue_cd;
            let ways: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 18,
                Difficulty::Lunatic => 24,
            };
            // Alternate left & right portal on Normal/Hard; fire BOTH simultaneously on Lunatic!
            let left_on = state.difficulty == Difficulty::Lunatic || wave % 2 == 0;
            let right_on = state.difficulty == Difficulty::Lunatic || wave % 2 == 1;
            let spd = 114.0 * sp * prism_mod;

            for (idx, &(ox, oy)) in PORTAL_OFFSETS.iter().enumerate() {
                if (idx == 0 && !left_on) || (idx == 1 && !right_on) {
                    continue;
                }
                let portal = boss_pos + Vec2::new(ox, oy);
                let base_a = (wave as f32) * (if idx == 0 { 0.17 } else { -0.17 });
                for k in 0..ways {
                    let a = base_a + (k as f32 / ways as f32) * TAU;
                    let dir = Vec2::new(a.cos(), a.sin());
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbBlue,
                        portal + dir * 16.0,
                        dir * spd,
                        0,
                    );
                }
            }
        }
    }

    // =========================================================================
    // Layer 4 (Stage 3): Blazing Radial Lavender-White Glow Spears (pbh_3.png)
    // =========================================================================
    if stage >= 3 {
        let spear_cd: u32 = match state.difficulty {
            Difficulty::Normal => 42,
            Difficulty::Hard => 34,
            Difficulty::Lunatic => 26,
        };
        if t % spear_cd == 4 {
            let wave = t / spear_cd;
            let ways: u32 = match state.difficulty {
                Difficulty::Normal => 18,
                Difficulty::Hard => 24,
                Difficulty::Lunatic => 32,
            };
            let base_a = (wave as f32) * 0.11;
            let spd = 178.0 * sp * prism_mod;
            let kind = if wave % 2 == 0 {
                BulletKind::RiceWhite
            } else {
                BulletKind::RiceBlue
            };

            for k in 0..ways {
                let a = base_a + (k as f32 / ways as f32) * TAU;
                let dir = Vec2::new(a.cos(), a.sin());
                spawn_enemy_bullet(
                    commands,
                    assets,
                    kind,
                    boss_pos + dir * 44.0,
                    dir * spd,
                    0,
                );
            }
            if wave % 4 == 0 {
                state.sfx_mask |= SFX_REWIND;
            }
        }
    }
}
