//! #57 (2026-12-25) —
//! 暗符「月光 · 夜雀 · 境界线 · 宵暗之宴 ~ Moonlight Demarcation」
//!
//! Original Reference:
//!   Touhou 6: Embodiment of Scarlet Devil (东方红魔乡) Stage 1 Boss
//!   Boss: Rumia (露米娅) — Youkai of the Dusk
//!   Theme: Apparitions Stalk the Night (妖魔夜行)
//!   Moon Sign "Moonlight Ray" (月符「ムーンライトレイ」)
//!   Night Sign "Night Bird" (夜符「ナイトバード」)
//!   Darkness Sign "Demarcation" (暗符「ディマーケイション」)
//!
//! Faithful Visuals & Patterns:
//!   - Rumia silhouette (`boss_rumia`: iconic outstretched dusk-crucifix posture, sunny blond bob
//!     with crimson ofuda ribbon on the left, crisp white blouse with red ribbon tie, black
//!     waistcoat and pleated skirt, framed by a deep nocturnal eclipse aura) + 4 orbiting darkness
//!     eclipse familiars (`rumia_dusk_orb`).
//!   - Phase 0 (HP 100% -> 75% — 月符「ムーンライトレイ」, `Moonlight Ray`):
//!     * Twin converging pale-silver & cyan moonlight beams (`RiceWhite`, `RiceCyan`, `KnifeBlue`,
//!       tag 210) sweeping inward from both flanks while aimed sapphire moon orbs (`OrbBlue`,
//!       `StarCyan`) descend through the narrowed corridor.
//!   - Phase 1 (HP 75% -> 50% — 夜符「ナイトバード」, `Night Bird`):
//!     * Alternating left/right crimson-and-indigo nocturnal wing fans (`ScaleRed`, `ScaleBlue`,
//!       `RiceRed`, tag 211) curving gently like soaring night-bird pinions, paired with aimed
//!       violet star-plume bursts (`StarViolet`).
//!   - Phase 2 (HP 50% -> 25% — 暗符「ディマーケイション」, `Demarcation`):
//!     * Concentric violet-and-crimson twilight rings (`OrbViolet`, `OrbRed`, `ScaleMagenta`,
//!       tag 212) that expand cleanly, pause at mid-radius with an eclipse chime, then veer sharply
//!       into alternating clockwise/counter-clockwise demarcation walls.
//!   - Phase 3 (HP 25% -> 0% — 宵暗「暗夜妖怪的盛宴 ~ Dusk Eclipse」):
//!     * Interweaving eclipse spirals (CW violet-indigo tag 213 & CCW crimson-gold tag 214) paired
//!       with alternating moonlight crescent bursts (`StarGold`, `StarCyan`, `KnifeRed`) from the
//!       4 orbiting darkness spheres.

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_MOONLIGHT_RAY: u8 = 210;
const TAG_NIGHT_BIRD: u8 = 211;
const TAG_DEMARCATION: u8 = 212;
const TAG_ECLIPSE_CW: u8 = 213;
const TAG_ECLIPSE_CCW: u8 = 214;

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
    // Frame 1: deploy 4 orbiting Darkness Eclipse spheres (`rumia_dusk_orb`)
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 156.0);
        for k in 0..4_usize {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 88.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 88.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.rumia_dusk_orb.clone()),
                MeshMaterial2d(assets.mat_white.clone()),
                Transform::from_xyz(p.x, p.y, 7.6),
            ));
        }
    }

    let sp: f32 = match state.difficulty {
        Difficulty::Normal => 0.90,
        Difficulty::Hard => 1.06,
        Difficulty::Lunatic => 1.22,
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
        state.screen_shake = state.screen_shake.max(4.8);
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 290.0, 24);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 42, 230.0, 26);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame bullet kinematics (tags 210..=214)
    for (_, tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_MOONLIGHT_RAY => {
                // Crisp beam acceleration after initial moonlight shimmer
                if eb.age >= 8 && eb.age < 44 {
                    eb.vel *= 1.012;
                }
            }
            TAG_NIGHT_BIRD => {
                // Parabolic night-bird wing sweep curving subtly inward
                if eb.age < 52 {
                    let sign: f32 = if tf.translation.x >= boss_pos.x { -1.0 } else { 1.0 };
                    let w: f32 = sign * 0.0085;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.004;
                }
            }
            TAG_DEMARCATION => {
                // Signature Demarcation pause & twin-angle boundary split!
                if eb.age >= 12 && eb.age < 30 {
                    eb.vel *= 0.90;
                } else if eb.age == 32 {
                    let dir = eb.vel.normalize_or_zero();
                    let d = if dir.length_squared() > 0.01 {
                        dir
                    } else {
                        Vec2::new(0.0, -1.0)
                    };
                    let parity = ((tf.translation.x + tf.translation.y) as i32).abs() % 2;
                    let turn: f32 = if parity == 0 { 0.50 } else { -0.50 };
                    let (s, c) = turn.sin_cos();
                    let nd = Vec2::new(d.x * c - d.y * s, d.x * s + d.y * c);
                    eb.vel = nd * (152.0 * sp);
                } else if eb.age > 32 && eb.age < 64 {
                    eb.vel *= 1.006;
                }
            }
            TAG_ECLIPSE_CW => {
                if eb.age < 48 {
                    let w: f32 = -0.0145;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.005;
                }
            }
            TAG_ECLIPSE_CCW => {
                if eb.age < 48 {
                    let w: f32 = 0.0145;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.005;
                }
            }
            _ => {}
        }
    }

    match phase {
        // =====================================================================
        // Phase 0: 月符「ムーンライトレイ」 (Moon Sign "Moonlight Ray")
        // =====================================================================
        0 => {
            let t = age as f32 * 0.022;
            state.boss_target = Vec2::new(t.sin() * 94.0, 158.0 + (t * 2.0).sin() * 14.0);

            // Twin converging silver-cyan moonlight beams from Rumia's outstretched flanks
            let ray_period: u32 = match state.difficulty {
                Difficulty::Normal => 10,
                Difficulty::Hard => 8,
                Difficulty::Lunatic => 6,
            };
            if age % ray_period == 0 {
                let sweep = 0.34 + 0.24 * (age as f32 * 0.045).sin();
                for side in [-1.0_f32, 1.0_f32] {
                    let origin = boss_pos + Vec2::new(side * 36.0, -4.0);
                    let base_ang = -FRAC_PI_2 - side * sweep;
                    for layer in 0..3 {
                        let a = base_ang + (layer as f32 - 1.0) * 0.045;
                        let spd = (128.0 + layer as f32 * 22.0) * sp;
                        let vel = Vec2::new(a.cos(), a.sin()) * spd;
                        let kind = match layer {
                            0 => BulletKind::RiceCyan,
                            1 => BulletKind::RiceWhite,
                            _ => BulletKind::KnifeBlue,
                        };
                        spawn_enemy_bullet(commands, assets, kind, origin, vel, TAG_MOONLIGHT_RAY);
                    }
                }
            }

            // Aimed sapphire & cyan moonlight orbs down the center lane
            let orb_period: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 32,
                Difficulty::Lunatic => 24,
            };
            if age % orb_period == 16 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_ang = aim.y.atan2(aim.x);
                let half: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                for i in -half..=half {
                    let a = base_ang + (i as f32) * 0.14;
                    let vel = Vec2::new(a.cos(), a.sin()) * (142.0 * sp);
                    let kind = if i.abs() % 2 == 0 {
                        BulletKind::OrbBlue
                    } else {
                        BulletKind::StarCyan
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 140.0, 12);
            }
        }

        // =====================================================================
        // Phase 1: 夜符「ナイトバード」 (Night Sign "Night Bird")
        // =====================================================================
        1 => {
            let t = age as f32 * 0.026;
            state.boss_target = Vec2::new(t.sin() * 116.0, 152.0 + (t * 1.5).cos() * 20.0);

            // Alternating left/right sweeping crimson & indigo night-bird wings
            let wing_period: u32 = match state.difficulty {
                Difficulty::Normal => 18,
                Difficulty::Hard => 14,
                Difficulty::Lunatic => 10,
            };
            if age % wing_period == 0 {
                let side: f32 = if (age / wing_period) % 2 == 0 { -1.0 } else { 1.0 };
                let n_feathers: usize = match state.difficulty {
                    Difficulty::Normal => 7,
                    Difficulty::Hard => 9,
                    Difficulty::Lunatic => 12,
                };
                let spread = 1.25;
                for k in 0..n_feathers {
                    let frac = k as f32 / (n_feathers - 1) as f32;
                    let ang = -FRAC_PI_2 + side * (0.12 + frac * spread) - side * 0.48;
                    let spd = (108.0 + frac * 68.0) * sp;
                    let vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                    let kind = if side < 0.0 {
                        if k % 2 == 0 { BulletKind::ScaleBlue } else { BulletKind::RiceWhite }
                    } else {
                        if k % 2 == 0 { BulletKind::ScaleRed } else { BulletKind::RiceRed }
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_NIGHT_BIRD);
                }
            }

            // Violet star-plume rings on the nocturnal beat
            let star_period: u32 = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 36,
                Difficulty::Lunatic => 28,
            };
            if age % star_period == 22 {
                let n_star: usize = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 24,
                };
                let offset = age as f32 * 0.025;
                for k in 0..n_star {
                    let a = offset + (k as f32 / n_star as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (134.0 * sp);
                    let kind = if k % 2 == 0 {
                        BulletKind::StarViolet
                    } else {
                        BulletKind::OrbViolet
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
                spawn_shockwave(commands, assets, boss_pos, 165.0, 14);
            }
        }

        // =====================================================================
        // Phase 2: 暗符「ディマーケイション」 (Darkness Sign "Demarcation")
        // =====================================================================
        2 => {
            let t = age as f32 * 0.020;
            state.boss_target = Vec2::new(t.sin() * 98.0, 156.0 + (t * 2.0).sin() * 18.0);

            // Signature Demarcation splitting rings (TAG_DEMARCATION)
            let ring_period: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 32,
                Difficulty::Lunatic => 24,
            };
            if age % ring_period == 10 {
                let n_ring: usize = match state.difficulty {
                    Difficulty::Normal => 18,
                    Difficulty::Hard => 24,
                    Difficulty::Lunatic => 30,
                };
                let rot = age as f32 * 0.032;
                for k in 0..n_ring {
                    let a = rot + (k as f32 / n_ring as f32) * TAU;
                    let spd = (146.0 + (k % 2) as f32 * 20.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = match k % 3 {
                        0 => BulletKind::OrbViolet,
                        1 => BulletKind::OrbRed,
                        _ => BulletKind::ScaleMagenta,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_DEMARCATION);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 185.0, 16);
            }

            // Crisp dusk-amber boundary knives aimed at the player
            let knife_period: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 22,
            };
            if age % knife_period == 24 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_ang = aim.y.atan2(aim.x);
                let half: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                for i in -half..=half {
                    let a = base_ang + (i as f32) * 0.135;
                    let vel = Vec2::new(a.cos(), a.sin()) * (152.0 * sp);
                    let kind = if i == 0 { BulletKind::KnifeRed } else { BulletKind::RiceGold };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
            }
        }

        // =====================================================================
        // Phase 3: 宵暗「暗夜妖怪的盛宴 ~ Dusk Eclipse」
        // =====================================================================
        _ => {
            let t = age as f32 * 0.022;
            state.boss_target = Vec2::new(t.sin() * 88.0, 150.0 + (t * 2.0).sin() * 18.0);

            // Counter-rotating eclipse darkness helices (CW indigo-violet vs CCW crimson-gold)
            let helix_period: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 8,
            };
            if age % helix_period == 0 {
                let is_cw = (age / helix_period) % 2 == 0;
                let n_arms: usize = match state.difficulty {
                    Difficulty::Normal => 7,
                    Difficulty::Hard => 9,
                    Difficulty::Lunatic => 12,
                };
                let spin = age as f32 * 0.050 * if is_cw { 1.0 } else { -1.0 };
                let tag = if is_cw { TAG_ECLIPSE_CW } else { TAG_ECLIPSE_CCW };
                for k in 0..n_arms {
                    let a = spin + (k as f32 / n_arms as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (134.0 * sp);
                    let kind = if is_cw {
                        if k % 2 == 0 { BulletKind::OrbViolet } else { BulletKind::ScaleBlue }
                    } else {
                        if k % 2 == 0 { BulletKind::OrbRed } else { BulletKind::ScaleGold }
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, tag);
                }
            }

            // Orbiting dusk-sphere moonlight bursts
            let fam_period: u32 = match state.difficulty {
                Difficulty::Normal => 52,
                Difficulty::Hard => 40,
                Difficulty::Lunatic => 30,
            };
            if age % fam_period == 24 {
                let orbit = age as f32 * 0.024;
                for f in 0..4_usize {
                    let ang = orbit + (f as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 88.0;
                    let aim = (player_pos - fp).normalize_or_zero();
                    let ba = aim.y.atan2(aim.x);
                    for i in -1..=1 {
                        let a = ba + (i as f32) * 0.16;
                        let vel = Vec2::new(a.cos(), a.sin()) * (146.0 * sp);
                        let kind = match (f + (i + 1) as usize) % 3 {
                            0 => BulletKind::StarGold,
                            1 => BulletKind::StarCyan,
                            _ => BulletKind::KnifeRed,
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, 0);
                    }
                }
                state.sfx_mask |= SFX_REWIND;
                spawn_shockwave(commands, assets, boss_pos, 210.0, 16);
            }
        }
    }
}
