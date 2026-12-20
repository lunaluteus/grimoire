//! #27 (2026-12-20) — 神德「扩张御柱 · 神之粥 · 御射山御狩神事 · 信仰之山 ~ Mountain of Faith」
//!
//! Original Reference:
//!   Touhou 10: Mountain of Faith (东方风神录) Stage 6 Final Boss — Kanako Yasaka (八坂神奈子)
//!   Divine Festival "Expanded Onbashira" (神祭「エクスパンデッド・オンバシラ」)
//!   Rice Porridge in Tube "God's Rice Porridge" (筒粥「神の粥」)
//!   Sacrifice Sign "Misayama Hunting Shrine Ritual" (贄符「御射山御狩神事」)
//!   "Mountain of Faith" (「マウンテン・オブ・フェイス」)
//!
//! Faithful MoF Stage 6 Visuals (verified from THBWiki Stage 6 official screenshots):
//!   - Full moon backdrop over Moriya Shrine + Kanako Yasaka sprite (`boss_kanako`: twisted straw
//!     Shimenawa halo & 4 white Shide talismans, 4 radiating wooden Onbashira pillars, indigo bob
//!     with autumn maple leaf, crimson deity tunic & Yata-no-Kagami mirror) + 4 orbiting
//!     `onbashira_orb` familiars.
//!   - Phase 1 (HP 100% -> 75% — 神祭「エクスパンデッド・オンバシラ」):
//!     * Vertical paired crimson Onbashira pillar laser columns (`spawn_laser`, `is_cyan = false`)
//!       plunging straight down from the shrine zenith, interleaved with sweeping cobalt-and-white
//!       sacred talisman rings (`CardWhite`, `RiceBlue`, `CardViolet`, tag 250).
//!   - Phase 2 (HP 75% -> 50% — 筒粥「神の粥」):
//!     * Concentric expanding rings of glowing crimson (`PillRed`, tag 251) and vibrant magenta
//!       (`ScaleMagenta`, tag 252) oval divination beads layered over drifting showers of
//!       white-core rose rice petals (`RiceWhite` + `RiceRed`).
//!   - Phase 3 (HP 50% -> 25% — 贄符「御射山御狩神事」):
//!     * Interweaving vortex curtains of crimson sacrificial knives (`KnifeRed`, tag 253) plunging
//!       in graceful swooping arcs, framed by drifting giant white-core cobalt orbs (`BigOrbViolet`
//!       & `OrbBlue`, tag 254).
//!   - Phase 4 (HP 25% -> 0% — 「マウンテン・オブ・フェイス」):
//!     * Iconic interlocking 5-petal giant sacred flower rings woven from crimson (`CardRed`),
//!       magenta-violet (`CardViolet`), and sky-cyan (`RiceCyan`) ribbons expanding around Kanako
//!       (tag 255), paired with diagonal cascading emerald (`ScaleGreen`) & cobalt (`CardWhite`)
//!       sacred talisman bars across the lower arena!

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState, HALF_H, HALF_W,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_ONBASHIRA_CARD: u8 = 250;
const TAG_PORRIDGE_CW: u8 = 251;
const TAG_PORRIDGE_CCW: u8 = 252;
const TAG_MISAYAMA_KNIFE: u8 = 253;
const TAG_MISAYAMA_ORB: u8 = 254;
const TAG_MOF_PETAL: u8 = 255;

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
    // Frame 1: deploy 4 orbiting Onbashira / Moriya Shrine mirror familiars around Kanako
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 146.0);
        for k in 0..4 {
            let ang: f32 = (k as f32 / 4.0) * TAU + std::f32::consts::FRAC_PI_4;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 68.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 68.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.onbashira_orb.clone()),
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

    // 4 phases by HP ratio:
    //   0 (100%->75%): 神祭「エクスパンデッド・オンバシラ」 (Expanded Onbashira)
    //   1 (75%->50%):  筒粥「神の粥」 (God's Rice Porridge)
    //   2 (50%->25%):  贄符「御射山御狩神事」 (Misayama Hunting Shrine Ritual)
    //   3 (25%->0%):   「マウンテン・オブ・フェイス」 (Mountain of Faith)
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

    if state.cycle_idx != phase {
        state.cycle_idx = phase;
        state.spell_phase_age = 0;
        state.time_frozen = false;
        state.overlay_tint = match phase {
            1 => Color::srgba(0.92, 0.22, 0.58, 0.24),
            2 => Color::srgba(0.78, 0.16, 0.26, 0.24),
            _ => Color::srgba(0.24, 0.78, 0.42, 0.24),
        };
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 320.0, 28);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 30, 215.0, 28);
        for (ent, _, _, _) in e_bullets.iter() {
            commands.entity(ent).despawn();
        }
    }

    state.clock_angle_min += 0.020;
    let pf = state.spell_phase_age;

    match phase {
        // =====================================================================
        // PHASE 1: 神祭「エクスパンデッド・オンバシラ」 (Expanded Onbashira)
        // =====================================================================
        0 => {
            let sway_x: f32 = (pf as f32 * 0.015).sin() * 58.0;
            state.boss_target = Vec2::new(sway_x, 152.0);

            // 1. Towering vertical crimson Onbashira laser pillars plunging from zenith!
            let pillar_period: u32 = match state.difficulty {
                Difficulty::Normal => 112,
                Difficulty::Hard => 96,
                Difficulty::Lunatic => 82,
            };
            if pf >= 34 && pf % pillar_period == 34 {
                let wave = pf / pillar_period;
                let shift: f32 = if wave % 2 == 0 { 0.0 } else { 42.0 };
                let xs: [f32; 4] = [-142.0 + shift, -48.0 + shift, 48.0 - shift, 142.0 - shift];
                for &lx in &xs {
                    // Keep a fair lane clear if directly over the player
                    let x_clamped = if (lx - player_pos.x).abs() < 26.0 {
                        lx + if lx >= 0.0 { 32.0 } else { -32.0 }
                    } else {
                        lx
                    };
                    let origin = Vec2::new(x_clamped.clamp(-HALF_W + 24.0, HALF_W - 24.0), HALF_H + 18.0);
                    spawn_laser(
                        commands,
                        assets,
                        origin,
                        -FRAC_PI_2,
                        0.0,
                        48,
                        680.0,
                        4.2,
                        48,
                        44,
                        18,
                        false,
                    );
                }
                spawn_shockwave(commands, assets, boss_pos, 195.0, 22);
            }

            // 2. Concentric rings of cobalt-white sacred talisman cards (`CardWhite` + `RiceBlue`)
            let card_period: u32 = match state.difficulty {
                Difficulty::Normal => 26,
                Difficulty::Hard => 22,
                Difficulty::Lunatic => 18,
            };
            if pf >= 14 && pf % card_period == 0 {
                let tick: f32 = (pf / card_period) as f32;
                let n_cards: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 14,
                    Difficulty::Lunatic => 18,
                };
                let rot: f32 = tick * 0.21;
                for k in 0..n_cards {
                    let a: f32 = (k as f32 / n_cards as f32) * TAU + rot;
                    let kind = if k % 3 == 0 {
                        BulletKind::CardViolet
                    } else {
                        BulletKind::CardWhite
                    };
                    let vel = Vec2::new(a.cos(), a.sin()) * ((104.0 + (k % 2) as f32 * 18.0) * sp);
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_ONBASHIRA_CARD);
                }
            }

            // 3. Aimed sacred blue rice fan between Onbashira drops
            if pf >= 48 && pf % 64 == 48 {
                let aim: f32 = (player_pos - boss_pos).y.atan2(player_pos.x - boss_pos.x);
                let spread_n: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                for j in -spread_n..=spread_n {
                    let a: f32 = aim + (j as f32) * 0.14;
                    let vel = Vec2::new(a.cos(), a.sin()) * (142.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::RiceBlue, boss_pos, vel, 0);
                }
            }
        }

        // =====================================================================
        // PHASE 2: 筒粥「神の粥」 (God's Rice Porridge)
        // =====================================================================
        1 => {
            state.boss_target = Vec2::new(0.0, 126.0);

            // 1. Iconic twin concentric expanding rings of crimson (`PillRed`) & magenta (`ScaleMagenta`)!
            let ring_period: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 30,
                Difficulty::Lunatic => 24,
            };
            if pf >= 14 && pf % ring_period == 0 {
                let wave = pf / ring_period;
                let n_beads: usize = match state.difficulty {
                    Difficulty::Normal => 22,
                    Difficulty::Hard => 26,
                    Difficulty::Lunatic => 32,
                };
                let base: f32 = (wave as f32) * 0.17;
                let is_outer = wave % 2 == 0;
                let (kind, tag, spd_base) = if is_outer {
                    (BulletKind::ScaleMagenta, TAG_PORRIDGE_CW, 118.0_f32)
                } else {
                    (BulletKind::PillRed, TAG_PORRIDGE_CCW, 96.0_f32)
                };
                for k in 0..n_beads {
                    let a: f32 = (k as f32 / n_beads as f32) * TAU + base;
                    let origin = boss_pos + Vec2::new(a.cos(), a.sin()) * 24.0;
                    let vel = Vec2::new(a.cos(), a.sin()) * (spd_base * sp);
                    spawn_enemy_bullet(commands, assets, kind, origin, vel, tag);
                }
            }

            // 2. Drifting divination shower of glowing white-and-rose rice petals (`RiceWhite` + `RiceRed`)
            let rain_period: u32 = match state.difficulty {
                Difficulty::Normal => 12,
                Difficulty::Hard => 10,
                Difficulty::Lunatic => 8,
            };
            if pf >= 20 && pf % rain_period == 0 {
                let tick: f32 = (pf / rain_period) as f32;
                let n_petals: usize = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let rot: f32 = tick * 0.37;
                for k in 0..n_petals {
                    let a: f32 = (k as f32 / n_petals as f32) * TAU + rot;
                    let kind = if k % 2 == 0 {
                        BulletKind::RiceWhite
                    } else {
                        BulletKind::RiceRed
                    };
                    let vel = Vec2::new(a.cos(), a.sin()) * (132.0 * sp);
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
            }
        }

        // =====================================================================
        // PHASE 3: 贄符「御射山御狩神事」 (Misayama Hunting Shrine Ritual)
        // =====================================================================
        2 => {
            let sway_x: f32 = (pf as f32 * 0.017).sin() * 64.0;
            state.boss_target = Vec2::new(sway_x, 140.0);

            // 1. Interweaving sweeping curtains of crimson sacrificial knives (`KnifeRed`)!
            let knife_period: u32 = match state.difficulty {
                Difficulty::Normal => 11,
                Difficulty::Hard => 9,
                Difficulty::Lunatic => 7,
            };
            if pf >= 14 && pf % knife_period == 0 {
                let tf: f32 = (pf / knife_period) as f32;
                let n_arms: usize = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 6,
                };
                let sweep: f32 = (tf * 0.14).sin() * 0.95;
                for k in 0..n_arms {
                    let a: f32 = -FRAC_PI_2 + sweep + ((k as f32) - (n_arms as f32 - 1.0) * 0.5) * 0.36;
                    let origin = boss_pos + Vec2::new(a.cos(), a.sin()) * 22.0;
                    let vel = Vec2::new(a.cos(), a.sin()) * (128.0 * sp);
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::KnifeRed,
                        origin,
                        vel,
                        TAG_MISAYAMA_KNIFE,
                    );
                }
            }

            // 2. Floating giant white-core cobalt/violet orbs drifting in sacred arcs (`sc3_misayama.jpg`!)
            let orb_period: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 28,
            };
            if pf >= 24 && pf % orb_period == 24 {
                let wave: f32 = (pf / orb_period) as f32;
                let n_orbs: usize = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 12,
                };
                let base: f32 = wave * 0.39;
                for k in 0..n_orbs {
                    let a: f32 = (k as f32 / n_orbs as f32) * TAU + base;
                    let origin = boss_pos + Vec2::new(a.cos(), a.sin()) * 32.0;
                    if origin.distance(player_pos) > 74.0 {
                        let kind = if k % 3 == 0 {
                            BulletKind::BigOrbViolet
                        } else {
                            BulletKind::OrbBlue
                        };
                        let vel = Vec2::new(a.cos(), a.sin()) * (84.0 * sp);
                        spawn_enemy_bullet(commands, assets, kind, origin, vel, TAG_MISAYAMA_ORB);
                    }
                }
            }
        }

        // =====================================================================
        // PHASE 4: 「マウンテン・オブ・フェイス」 (Mountain of Faith)
        // =====================================================================
        _ => {
            state.boss_target = Vec2::new(0.0, 128.0);

            // 1. Iconic 5-petal interlocking sacred flower rings of Crimson, Violet & Cyan talismans!
            //    (`sc4_mof.jpg`: 5 overlapping circular petals centered around Kanako!)
            let petal_period: u32 = match state.difficulty {
                Difficulty::Normal => 54,
                Difficulty::Hard => 46,
                Difficulty::Lunatic => 38,
            };
            if pf >= 16 && pf % petal_period == 16 {
                let wave = pf / petal_period;
                let n_petals: usize = 5;
                let pts_per_petal: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 15,
                    Difficulty::Lunatic => 18,
                };
                let rot: f32 = (wave as f32) * 0.25;
                let ring_kind = match wave % 3 {
                    0 => BulletKind::CardRed,
                    1 => BulletKind::CardViolet,
                    _ => BulletKind::RiceCyan,
                };
                let petal_r: f32 = match wave % 3 {
                    0 => 46.0,
                    1 => 68.0,
                    _ => 90.0,
                };
                let base_spd: f32 = match wave % 3 {
                    0 => 84.0,
                    1 => 96.0,
                    _ => 108.0,
                };
                for p in 0..n_petals {
                    let pang: f32 = (p as f32 / n_petals as f32) * TAU + rot;
                    let center = boss_pos + Vec2::new(pang.cos(), pang.sin()) * petal_r;
                    for k in 0..pts_per_petal {
                        let ka: f32 = (k as f32 / pts_per_petal as f32) * TAU + pang;
                        let pos = center + Vec2::new(ka.cos(), ka.sin()) * (petal_r * 0.72);
                        if pos.distance(player_pos) > 78.0 {
                            let out = (pos - boss_pos).normalize_or_zero();
                            let vel = out * (base_spd * sp);
                            spawn_enemy_bullet(commands, assets, ring_kind, pos, vel, TAG_MOF_PETAL);
                        }
                    }
                }
                spawn_shockwave(commands, assets, boss_pos, 220.0, 22);
            }

            // 2. Diagonal cascading emerald (`ScaleGreen`) & cobalt (`CardWhite`) sacred talisman bars!
            let wall_period: u32 = match state.difficulty {
                Difficulty::Normal => 30,
                Difficulty::Hard => 24,
                Difficulty::Lunatic => 19,
            };
            if pf >= 28 && pf % wall_period == 0 {
                let wave = pf / wall_period;
                let dir_sign: f32 = if wave % 2 == 0 { 1.0 } else { -1.0 };
                let bar_len: usize = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 6,
                };
                let base_ang: f32 = -FRAC_PI_2 + dir_sign * 0.48;
                let kind = if wave % 2 == 0 {
                    BulletKind::ScaleGreen
                } else {
                    BulletKind::CardWhite
                };
                for side in [-1.0_f32, 1.0_f32] {
                    let anchor = boss_pos + Vec2::new(side * 96.0, 20.0);
                    let perp = Vec2::new(-base_ang.sin(), base_ang.cos());
                    for j in 0..bar_len {
                        let offset = ((j as f32) - (bar_len as f32 - 1.0) * 0.5) * 14.0;
                        let pos = anchor + perp * offset;
                        if pos.distance(player_pos) > 72.0 {
                            let vel = Vec2::new(base_ang.cos(), base_ang.sin()) * (124.0 * sp);
                            spawn_enemy_bullet(commands, assets, kind, pos, vel, 0);
                        }
                    }
                }
            }
        }
    }

    // Per-frame bullet kinematics for Kanako's tagged patterns (tags 250..=255)
    for (_, mut tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_ONBASHIRA_CARD => {
                // Gentle wind drift from Moriya mountain gusts
                if eb.age <= 70 {
                    let spd = eb.vel.length();
                    let ang = eb.vel.y.atan2(eb.vel.x) + 0.0045;
                    eb.vel = Vec2::new(ang.cos(), ang.sin()) * (spd * 1.002).min(170.0 * sp);
                    tf.rotation = Quat::from_rotation_z(ang);
                }
            }
            TAG_PORRIDGE_CW | TAG_PORRIDGE_CCW => {
                // Opposite gentle spiral twist for twin concentric porridge rings
                if eb.age <= 85 {
                    let turn: f32 = if eb.tag == TAG_PORRIDGE_CW { 0.0065 } else { -0.0065 };
                    let spd = eb.vel.length();
                    let ang = eb.vel.y.atan2(eb.vel.x) + turn;
                    eb.vel = Vec2::new(ang.cos(), ang.sin()) * (spd * 1.003).min(168.0 * sp);
                    tf.rotation = Quat::from_rotation_z(ang);
                }
            }
            TAG_MISAYAMA_KNIFE => {
                // Swooping hunting-knife arc that pulls smoothly downward
                eb.vel.y -= 1.35 * sp;
                let spd = eb.vel.length().min(205.0 * sp);
                let ang = eb.vel.y.atan2(eb.vel.x);
                eb.vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                tf.rotation = Quat::from_rotation_z(ang);
            }
            TAG_MISAYAMA_ORB => {
                // Slow ceremonial drift with gentle breathing speed
                let spd = (eb.vel.length() * 1.002).min(125.0 * sp);
                let ang = eb.vel.y.atan2(eb.vel.x);
                eb.vel = Vec2::new(ang.cos(), ang.sin()) * spd;
            }
            TAG_MOF_PETAL => {
                // Sacred 5-petal blossom slowly opens and swirls outward like Mountain of Faith!
                if eb.age <= 110 {
                    let spd = (eb.vel.length() * 1.0035).min(148.0 * sp);
                    let ang = eb.vel.y.atan2(eb.vel.x) + 0.0042;
                    eb.vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                    tf.rotation = Quat::from_rotation_z(ang);
                }
            }
            _ => {}
        }
    }
}
