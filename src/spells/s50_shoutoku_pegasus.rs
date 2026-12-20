//! #50 (2026-12-21 · HALF-CENTURY 50-BOSS MILESTONE!) —
//! 劲疾技「黑色天马流星弹 · 三角追击 · 肌肉爆裂 · 鬼畜生之所为 ~ Prince Shoutoku's Pegasus」
//!
//! Original Reference:
//!   Touhou 17: Wily Beast and Weakest Creature (东方鬼形兽) Extra Boss
//!   Boss: Saki Kurokoma (骊驹早鬼) — Matriarch of the Keiga Family (completes WBaWC Final + Extra!)
//!   Agile Skill "Black Pegasus Meteor Shot" (勁疾技「ブラックペガサス流星弾」)
//!   Agile Skill "Triangle Chase" (勁疾技「トライアングルチェイス」)
//!   Agile Skill "Muscle Explosion" (勁疾技「マッスルエクスプロージョン」)
//!   "Deeds of the Beast Spirit" (「鬼畜生の所業」)
//!
//! Faithful Visuals (verified from THBWiki WBaWC official portrait `portrait.png` & gameplay
//! screenshots `pegasus_meteor.png`, `triangle_chase.png`, `muscle_explosion.png`, `spell_5.png`):
//!   - Saki Kurokoma sprite (`boss_saki`: sweeping glossy obsidian-black Pegasus wings & black
//!     horse-tail plumes, warm saddle-brown Western cowboy hat over black hair & crimson eyes,
//!     pale ice-mint neckerchief, periwinkle-blue plaid top with white zigzag trim, rose-pink
//!     vest with golden zigzag fringe, rust-orange plaid split skirt over golden underskirt, and
//!     mahogany cowboy boots) + 4 orbiting obsidian-violet Black Pegasus Orbs (`saki_wing_orb`)!
//!   - Phase 0 (HP 100% -> 75% — 勁疾技「ブラックペガサス流星弾」, `pegasus_meteor.png`):
//!     * Radial crimson-white Pegasus star-lasers (`spawn_spark_laser`) bursting outward alongside
//!       rotating rings of `StarGold` and cascading giant `StarRed` meteors!
//!   - Phase 1 (HP 75% -> 50% — 勁疾技「トライアングルチェイス」, `triangle_chase.png`):
//!     * Crisp cobalt-white `ScaleBlue` lasso trains (tag 250) making two razor-sharp 120-degree
//!       geometric turns mid-flight to box in the player in luminous triangles!
//!   - Phase 2 (HP 50% -> 25% — 勁疾技「マッスルエクスプロージョン」, `muscle_explosion.png`):
//!     * High-impact radial bursts of crimson-white `RiceRed` shockwaves (tag 251) surging outward
//!       alternating with dense golden-yellow `OrbYellow` & `StarGold` scatter volleys!
//!   - Phase 3 (HP 25% -> 0% — 「鬼畜生の所業」 Half-Century Grand Finale, `spell_5.png`):
//!     * Multi-layer rotating violet-magenta & snow-white `RiceWhite` / `OrbViolet` / `StarViolet`
//!       rosette mandalas (tag 252) expanding in hypnotic harmonic spirals with sweeping Pegasus lasers!

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, spawn_spark_laser,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_TRI_CHASE_CW: u8 = 250;
const TAG_TRI_CHASE_CCW: u8 = 251;
const TAG_MUSCLE_BURST: u8 = 252;
const TAG_BEAST_ROSETTE: u8 = 253;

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
    // Frame 1: deploy 4 orbiting obsidian-violet Black Pegasus Orbs (`saki_wing_orb`)
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 152.0);
        for k in 0..4 {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 90.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 90.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.saki_wing_orb.clone()),
                MeshMaterial2d(assets.mat_white.clone()),
                Transform::from_xyz(p.x, p.y, 7.6),
            ));
        }
    }

    let sp: f32 = match state.difficulty {
        Difficulty::Normal => 0.92,
        Difficulty::Hard => 1.08,
        Difficulty::Lunatic => 1.24,
    };

    let hp_ratio = (state.boss_hp / state.boss_max_hp.max(1.0)).clamp(0.0, 1.0);
    let phase: u32 = if hp_ratio > 0.75 {
        0
    } else if hp_ratio > 0.50 {
        1
    } else if hp_ratio > 0.25 {
        2
    } else {
        3
    };

    if phase != state.cycle_idx {
        state.cycle_idx = phase;
        state.spell_phase_age = 0;
        state.screen_shake = state.screen_shake.max(5.4);
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 290.0, 28);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 46, 240.0, 32);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame bullet kinematics (tags 250..=253)
    for (_, _, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_TRI_CHASE_CW | TAG_TRI_CHASE_CCW => {
                // Crisp 120-degree Triangle Chase turns at age 32 and age 68 (`triangle_chase.png`!)
                if eb.age == 32 || eb.age == 68 {
                    let sign: f32 = if eb.tag == TAG_TRI_CHASE_CW { 1.0 } else { -1.0 };
                    let turn = sign * (TAU / 3.0);
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            TAG_MUSCLE_BURST => {
                // Explosive initial punch then brisk cruise (`muscle_explosion.png`!)
                if eb.age >= 10 && eb.age < 26 {
                    eb.vel *= 1.028;
                }
            }
            TAG_BEAST_ROSETTE => {
                // Harmonic rosette spiral precession (`spell_5.png`!)
                if eb.age >= 12 && eb.age < 82 {
                    let turn = 0.0115 * sp;
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            _ => {}
        }
    }

    let t = age as f32;

    match phase {
        // =====================================================================
        // PHASE 0 — 勁疾技「ブラックペガサス流星弾」 (`pegasus_meteor.png`)
        // =====================================================================
        0 => {
            let cycle = 112_u32;
            let local = age % cycle;
            let step_c = age / cycle;
            state.boss_target = Vec2::new((t * 0.022).sin() * 98.0, 154.0 + (t * 0.031).cos() * 20.0);

            // Radial crimson-white Pegasus star-beam starburst!
            if local == 10 {
                let to_p = (player_pos - boss_pos).normalize_or_zero();
                state.spark_aim = to_p.y.atan2(to_p.x);
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 230.0, 24);
            }
            if local == 24 {
                let n_beams: usize = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let sway = if step_c % 2 == 0 { 1.0_f32 } else { -1.0_f32 };
                for k in 0..n_beams {
                    let a = state.spark_aim + (k as f32 / n_beams as f32) * TAU;
                    spawn_spark_laser(
                        commands,
                        assets,
                        boss_pos,
                        a,
                        0.0016 * sway * sp,
                        0,
                        720.0,
                        13.0,
                        24,
                        46,
                        14,
                    );
                }
            }
            if local == 48 {
                state.screen_shake = state.screen_shake.max(5.5);
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            // Rotating rings of StarGold + cascading giant StarRed meteors (`pegasus_meteor.png`!)
            let star_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 9,
            };
            if age % star_cadence == 0 {
                let n_gold: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                let spin = t * 0.048;
                for k in 0..n_gold {
                    let a = spin + (k as f32 / n_gold as f32) * TAU;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::StarGold,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 18.0,
                        Vec2::new(a.cos(), a.sin()) * (112.0 * sp),
                        0,
                    );
                }
            }
            if age % 26 == 0 {
                let to_p = (player_pos - boss_pos).normalize_or_zero();
                let aim = to_p.y.atan2(to_p.x);
                for j in -2_i32..=2_i32 {
                    let a = aim + (j as f32) * 0.28;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::StarRed,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 14.0,
                        Vec2::new(a.cos(), a.sin()) * ((144.0 + (j.abs() as f32) * 16.0) * sp),
                        0,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 1 — 勁疾技「トライアングルチェイス」 Triangle Chase (`triangle_chase.png`)
        // =====================================================================
        1 => {
            let hop = age / 72;
            let px = match hop % 4 {
                0 => -115.0,
                1 => 115.0,
                2 => -72.0,
                _ => 72.0,
            };
            state.boss_target = Vec2::new(px, 148.0 + (t * 0.03).sin() * 24.0);

            // Rapid cobalt-white ScaleBlue lasso trains turning 120° twice!
            let train_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 4,
                Difficulty::Hard => 3,
                Difficulty::Lunatic => 3,
            };
            let burst_local = age % 48;
            if burst_local < 24 && age % train_cadence == 0 {
                let to_p = (player_pos - boss_pos).normalize_or_zero();
                let aim = to_p.y.atan2(to_p.x);
                let cw = (age / 48) % 2 == 0;
                let tag = if cw { TAG_TRI_CHASE_CW } else { TAG_TRI_CHASE_CCW };
                for &off in &[-0.36_f32, 0.36_f32] {
                    let a = aim + off;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::ScaleBlue,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 16.0,
                        Vec2::new(a.cos(), a.sin()) * (162.0 * sp),
                        tag,
                    );
                }
            }
            if age % 38 == 0 {
                let n_orb: usize = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 12,
                };
                for k in 0..n_orb {
                    let a = t * 0.04 + (k as f32 / n_orb as f32) * TAU;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbFrost,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * (96.0 * sp),
                        0,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 2 — 勁疾技「マッスルエクスプロージョン」 Muscle Explosion (`muscle_explosion.png`)
        // =====================================================================
        2 => {
            state.boss_target = Vec2::new((t * 0.036).sin() * 124.0, 128.0 + (t * 0.052).cos() * 34.0);

            // Explosive radial crimson-white RiceRed bursts!
            let exp_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 18,
                Difficulty::Lunatic => 14,
            };
            if age % exp_cadence == 0 {
                let n_rays: usize = match state.difficulty {
                    Difficulty::Normal => 16,
                    Difficulty::Hard => 22,
                    Difficulty::Lunatic => 28,
                };
                let spin = t * 0.09;
                for k in 0..n_rays {
                    let a = spin + (k as f32 / n_rays as f32) * TAU;
                    let spd = (86.0 + ((k % 3) as f32) * 24.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::RiceRed,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 14.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        TAG_MUSCLE_BURST,
                    );
                }
                state.screen_shake = state.screen_shake.max(2.6);
            }

            // Golden-yellow star & orb scatter volleys (`muscle_explosion.png`!)
            if age % 28 == 14 {
                let n_y: usize = match state.difficulty {
                    Difficulty::Normal => 10,
                    Difficulty::Hard => 14,
                    Difficulty::Lunatic => 18,
                };
                for k in 0..n_y {
                    let a = -t * 0.07 + (k as f32 / n_y as f32) * TAU;
                    let kind = if k % 2 == 0 { BulletKind::OrbYellow } else { BulletKind::StarGold };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * (126.0 * sp),
                        0,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 3 — 「鬼畜生の所業」 Half-Century 50-Boss Grand Finale (`spell_5.png`)
        // =====================================================================
        _ => {
            let cycle = 128_u32;
            let local = age % cycle;
            let step_c = age / cycle;
            let sway = if step_c % 2 == 0 { 1.0_f32 } else { -1.0_f32 };
            state.boss_target = Vec2::new((t * 0.016).sin() * 72.0, 128.0 + (t * 0.024).cos() * 24.0);

            // Sweeping twin Pegasus-wing crimson-gold lasers once per cycle
            if local == 10 {
                let to_p = (player_pos - boss_pos).normalize_or_zero();
                state.spark_aim = to_p.y.atan2(to_p.x);
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 260.0, 26);
            }
            if local == 26 {
                let aim = state.spark_aim;
                for &(d_ang, sweep) in &[(-0.38_f32, 0.0024 * sway), (0.38_f32, -0.0024 * sway)] {
                    spawn_spark_laser(
                        commands,
                        assets,
                        boss_pos,
                        aim + d_ang,
                        sweep * sp,
                        2,
                        720.0,
                        18.0,
                        28,
                        56,
                        16,
                    );
                }
            }
            if local == 54 {
                state.screen_shake = state.screen_shake.max(6.8);
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            // Dense hypnotic violet-white Beast Spirit rosette mandala (`spell_5.png`!)
            let ros_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 9,
                Difficulty::Hard => 7,
                Difficulty::Lunatic => 6,
            };
            if age % ros_cadence == 0 {
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 10,
                    Difficulty::Hard => 14,
                    Difficulty::Lunatic => 18,
                };
                let spin = t * 0.052 * sway;
                for k in 0..arms {
                    let a = spin + (k as f32 / arms as f32) * TAU;
                    let kind = match k % 3 {
                        0 => BulletKind::RiceWhite,
                        1 => BulletKind::OrbViolet,
                        _ => BulletKind::StarViolet,
                    };
                    let spd = (98.0 + ((k % 2) as f32) * 28.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 16.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        TAG_BEAST_ROSETTE,
                    );
                }
            }
        }
    }
}
