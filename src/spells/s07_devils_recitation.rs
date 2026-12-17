//! #07 (2026-12-17) — 大魔法「魔神复诵·圣堂回响 ~ Cathedral Recitation」
//!
//! Original Reference:
//!   Touhou 12: Undefined Fantastic Object (东方星莲船) Stage 6 — Byakuren Hijiri
//!   Great Magic "Devil's Recitation" (大魔法「魔神復誦」)
//!
//! Faithful UFO Sequential-Frame Mechanics (recit_1..3.jpg) + LuaSTG Weekly Remix ("圣堂回响"):
//!   1. 4-Familiar Cathedral Arch:
//!      Two upper familiars (+/-84, +58) and two lower familiars (+/-142, -64) frame Byakuren,
//!      weaving symmetric hanging parabolic catenary curtains of blue lotus-scales (ScaleBlue)
//!      paired with drifting luminous orbs (recit_3.jpg).
//!   2. Stage 2 (HP <= 66%): Giant Crimson Bubble Fan (recit_1.jpg):
//!      3/5/7-way fans of giant BigOrbRed plunge down the cathedral nave through the blue arches.
//!   3. Stage 3 (HP <= 33%): Vertical Crimson Cathedral Lasers + Red Orb Halo (recit_2.jpg):
//!      The 4 familiars drop blazing vertical crimson laser pillars carving 3 sanctuary aisles,
//!      backed by crisp red-rimmed orb rings expanding around Byakuren.
//!   4. Creative Twist ("圣堂回响 / Cathedral Antiphony"):
//!      Antiphonal alternating sway between the upper and lower familiar pairs + alternating
//!      inner/outer cathedral laser rhythms on Normal/Hard (full 4-pillar sanctuary lock on Lunatic).

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState, DT,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const FAM_OFFSETS: [(f32, f32); 4] = [
    (-84.0, 58.0),
    (84.0, 58.0),
    (-142.0, -64.0),
    (142.0, -64.0),
];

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
    state.boss_target = Vec2::new(0.0, 175.0);
    state.clock_angle_min = 0.0; // Anchor the 4 cathedral familiars rigidly in arch formation!

    if state.spell_phase_age == 1 {
        for (idx, &(ox, oy)) in FAM_OFFSETS.iter().enumerate() {
            let ang = oy.atan2(ox);
            let rad = (ox * ox + oy * oy).sqrt();
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: rad,
                    is_cyan: idx < 2,
                },
                Mesh2d(assets.familiar_orb.clone()),
                MeshMaterial2d(assets.mat_white.clone()),
                Transform::from_xyz(boss_pos.x + ox, boss_pos.y + oy, 8.0),
            ));
        }
    }

    if state.spell_phase_age < 24 {
        return;
    }

    let t = state.spell_phase_age - 24;
    let sp = state.difficulty.bullet_speed();
    let hp_ratio = (state.boss_hp / state.boss_max_hp.max(1.0)).clamp(0.0, 1.0);

    let hp_stage: u32 = if hp_ratio <= 0.33 || state.timer <= 15.0 {
        2
    } else if hp_ratio <= 0.66 || state.timer <= 34.0 {
        1
    } else {
        0
    };
    let stage = hp_stage.max(state.cycle_idx);

    if stage > state.cycle_idx {
        state.cycle_idx = stage;
        state.sfx_mask |= SFX_TIME_STOP;
        state.screen_shake = 7.5;
        state.overlay_tint = Color::srgba(1.15, 0.25, 0.55, 0.34);
        spawn_shockwave(commands, assets, boss_pos, 310.0, 30);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 26, 200.0, 26);
    }

    // =========================================================================
    // 1. Parabolic Catenary Blue Lotus-Scale Curtains (tag = 90) from 4 Familiars
    //    Antiphonal wave sway gives the cathedral arch a breathing choral cadence!
    // =========================================================================
    let scale_cd: u32 = match state.difficulty {
        Difficulty::Normal => 12,
        Difficulty::Hard => 10,
        Difficulty::Lunatic => 8,
    };
    if t % scale_cd == 0 {
        let sway = ((t as f32) * 0.028).sin() * 26.0;
        let antiphony = if stage >= 1 && (t / 120) % 2 == 1 { -1.0 } else { 1.0 };

        for (idx, &(ox, oy)) in FAM_OFFSETS.iter().enumerate() {
            let fpos = boss_pos + Vec2::new(ox, oy);
            let side = if ox < 0.0 { -1.0 } else { 1.0 };
            let is_upper = idx < 2;
            let pair_sway = sway * (if is_upper { 1.0 } else { antiphony });

            // Twin draped curtains from each familiar (inward nave drape + outward side drape)
            for &(vx_base, vy_base) in &[
                (-side * (48.0 + pair_sway * 0.6), 28.0),
                (side * (96.0 - pair_sway * 0.5), 42.0),
            ] {
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::ScaleBlue,
                    fpos,
                    Vec2::new(vx_base * sp, vy_base * sp),
                    90, // curved downward by cathedral gravity below
                );
            }
        }
    }

    // Drifting luminous spirit orbs (recit_3.jpg white-violet glow accents)
    let orb_cd: u32 = match state.difficulty {
        Difficulty::Normal => 46,
        Difficulty::Hard => 36,
        Difficulty::Lunatic => 28,
    };
    if t % orb_cd == 0 {
        let orb_ways: u32 = match state.difficulty {
            Difficulty::Normal => 8,
            Difficulty::Hard => 11,
            Difficulty::Lunatic => 14,
        };
        let base_a = (t as f32) * 0.037;
        let orb_spd = (112.0 + (stage as f32) * 14.0) * sp;
        for k in 0..orb_ways {
            let a = base_a + (k as f32 / orb_ways as f32) * TAU;
            let dir = Vec2::new(a.cos(), a.sin());
            let kind = if k % 2 == 0 {
                BulletKind::OrbViolet
            } else {
                BulletKind::OrbCyan
            };
            spawn_enemy_bullet(commands, assets, kind, boss_pos + dir * 24.0, dir * orb_spd, 0);
        }
    }

    // =========================================================================
    // 2. Stage 1+ Giant Crimson Bubble Fan (BigOrbRed, recit_1.jpg)
    // =========================================================================
    if stage >= 1 && t % 112 == 18 {
        state.sfx_mask |= SFX_TIME_RESUME;
        let fan_n: i32 = match state.difficulty {
            Difficulty::Normal => 3,
            Difficulty::Hard => 5,
            Difficulty::Lunatic => 7,
        };
        let half = fan_n / 2;
        let spread = 0.27_f32;
        let spd = (146.0 + (stage as f32) * 14.0) * sp;
        for k in -half..=half {
            let a = -FRAC_PI_2 + (k as f32) * spread;
            let dir = Vec2::new(a.cos(), a.sin());
            spawn_enemy_bullet(
                commands,
                assets,
                BulletKind::BigOrbRed,
                boss_pos + dir * 22.0,
                dir * spd,
                0,
            );
        }
    }

    // =========================================================================
    // 3. Stage 2 Vertical Crimson Cathedral Lasers + Red Orb Ring (recit_2.jpg)
    // =========================================================================
    if stage >= 2 {
        let pillar_period: u32 = 176;
        let pf = t % pillar_period;
        if pf == 0 {
            state.rewind_active = true;
            state.sfx_mask |= SFX_REWIND;
            state.overlay_tint = Color::srgba(1.18, 0.18, 0.34, 0.24);
            let laser_cycle = t / pillar_period;

            for (idx, &(ox, oy)) in FAM_OFFSETS.iter().enumerate() {
                // Lunatic locks all 4 pillars; Normal/Hard alternates inner/outer pairs or fires all on even beats
                let fire_this = match state.difficulty {
                    Difficulty::Lunatic => true,
                    Difficulty::Hard => laser_cycle % 2 == 0 || (idx < 2) == (laser_cycle % 4 == 1),
                    Difficulty::Normal => (idx < 2) == (laser_cycle % 2 == 0),
                };
                if fire_this {
                    let origin = boss_pos + Vec2::new(ox, oy);
                    spawn_laser(
                        commands,
                        assets,
                        origin,
                        -FRAC_PI_2, // Straight vertical cathedral pillar!
                        0.0,
                        0,
                        680.0,
                        7.2,
                        46, // crisp telegraph warning line
                        86, // active blazing pillar
                        14, // smooth fade
                        false,
                    );
                }
            }

            // Crisp red-rimmed orb halo around Byakuren (recit_2.jpg center rosary ring!)
            let ring_n: u32 = match state.difficulty {
                Difficulty::Normal => 16,
                Difficulty::Hard => 22,
                Difficulty::Lunatic => 28,
            };
            let r_spd = 142.0 * sp;
            for k in 0..ring_n {
                let a = (laser_cycle as f32) * 0.23 + (k as f32 / ring_n as f32) * TAU;
                let dir = Vec2::new(a.cos(), a.sin());
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::OrbRed,
                    boss_pos + dir * 32.0,
                    dir * r_spd,
                    0,
                );
            }
        }
        if pf == 30 {
            state.rewind_active = false;
        }
    }

    // =========================================================================
    // 4. Smooth Cathedral Gravity on Blue Lotus-Scales (tag == 90)
    // =========================================================================
    let max_fall = -240.0 * sp;
    for (_ent, _tf, mut eb, _) in e_bullets.iter_mut() {
        if eb.tag == 90 && eb.vel.y > max_fall {
            eb.vel.y = (eb.vel.y - 135.0 * sp * DT).max(max_fall);
        }
    }
}
