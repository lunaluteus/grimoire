//! #49 (2026-12-21) — 天符「天之磐舟 · 物部氏八十平瓮 · 樱井寺炎上 · 大物忌正餐 ~ Omiwa Legend」
//!
//! Original Reference:
//!   Touhou 13: Ten Desires (东方神灵庙) Stage 5 Boss
//!   Boss: Mononobe no Futo (物部布都) — completes the Ten Desires Stage 5–Extra lineup!
//!   Heaven Sign "Heavenly Rock Boat, Ascend to the Heavens" (天符「天の磐舟よ天へ昇れ」)
//!   Throwing Dishes "Mononobe's Eighty Sake Cups" (投皿「物部の八十平瓮」)
//!   Blaze Sign "Sakuraiji in Flames / Iconoclastic Flame Wind" (炎符「桜井寺炎上」 / 炎符「廃仏の炎風」)
//!   Saint Girl "Oomonoimi's Dinner" (聖童女「大物忌正餐」)
//!
//! Faithful Visuals (verified from THBWiki TD official portrait `portrait.png` & gameplay
//! screenshots `spell_2.png`, `spell_5.png`, `sakuraiji.png`, `flame_wind.png`, `spell_0.png`):
//!   - Mononobe no Futo sprite (`boss_futo`: tall tilted navy-indigo `eboshi` court cap wrapped
//!     with crisp white cords & twin trailing white ribbons, silver-gray wavy ponytail hair,
//!     pure white Taoist `suikan` tunic with twin dark-burgundy chest pom-poms, wide sleeves
//!     lined in saffron-amber & sea-teal with trailing emerald-green right cord and crimson-red
//!     left cord, deep royal indigo skirt over white petticoat, and navy boots with golden cords)
//!     + 4 orbiting luminous ceramic Feng Shui Sake Plates (`futo_plate_orb`)!
//!   - Phase 0 (HP 100% -> 75% — 天符「天の磐舟よ天へ昇れ」, `spell_2.png`):
//!     * Futo surfs diagonally across the sky atop her Heavenly Rock Boat, trailing a dense wake
//!       of aqua-cyan & snow-white spray (`RiceCyan`, `RiceWhite`, tag 250) plus golden downward
//!       celestial arrows (`RiceGold`, `StarGold`)!
//!   - Phase 1 (HP 75% -> 50% — 投皿「物部の八十平瓮」, `spell_5.png`):
//!     * Sweeping curved arcs of luminous cobalt-white ceramic plate orbs (`OrbBlue`, `OrbFrost`,
//!       tag 251) whipping outward while dense showers of cobalt rice shards (`RiceBlue`) rain down!
//!   - Phase 2 (HP 50% -> 25% — 炎符「桜井寺炎上 / 廃仏の炎風」, `sakuraiji.png`, `flame_wind.png`):
//!     * Blazing temple-burning whirlwind of `FireballRed`, `OrbOrange`, and `OrbYellow` (tag 252)
//!       gusting in alternating flame-wind gales across the arena!
//!   - Phase 3 (HP 25% -> 0% — 聖童女「大物忌正餐」, `spell_0.png`):
//!     * Three interlocking radiant golden-orange flame rings (`OrbOrange`, `OrbYellow`, `OrbRed`,
//!       tag 253) blooming in sacred trefoil geometry around the arena while indigo-white Taoist
//!       talismans (`CardViolet`, `CardWhite`) drift diagonally and golden ritual beams sweep!

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, spawn_spark_laser,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_BOAT_WAKE: u8 = 250;
const TAG_PLATE_ARC: u8 = 251;
const TAG_FLAME_WIND: u8 = 252;
const TAG_TREFOIL_RING: u8 = 253;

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
    // Frame 1: deploy 4 orbiting Feng Shui ceramic plates (`futo_plate_orb`)
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 152.0);
        for k in 0..4 {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 84.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 84.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.futo_plate_orb.clone()),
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
        spawn_shockwave(commands, assets, boss_pos, 275.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 40, 225.0, 30);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame bullet kinematics (tags 250..=253)
    for (_, _, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_BOAT_WAKE => {
                // Heavenly Rock Boat sky-wake billows outward then gently falls like rain
                if eb.age >= 18 && eb.age < 90 {
                    eb.vel.y -= 1.05 * sp;
                }
            }
            TAG_PLATE_ARC => {
                // Spinning thrown ceramic plates curve sharply along a Taoist feng-shui arc
                if eb.age >= 10 && eb.age < 84 {
                    let turn = 0.0145 * sp;
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            TAG_FLAME_WIND => {
                // Iconoclastic flame wind gusts sideways in sweeping fire waves
                if eb.age >= 12 && eb.age < 96 {
                    let gust = ((eb.age as f32) * 0.06).sin() * 1.45 * sp;
                    eb.vel.x += gust;
                }
            }
            TAG_TREFOIL_RING => {
                // Trefoil golden flame rings maintain crisp circular expansion with gentle swirl
                if eb.age >= 14 && eb.age < 68 {
                    let turn = 0.0085 * sp;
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
        // PHASE 0 — 天符「天の磐舟よ天へ昇れ」 Heavenly Rock Boat (`spell_2.png`)
        // =====================================================================
        0 => {
            // Sweeping diagonal boat dashes back and forth across the upper sky
            let sweep_x = (t * 0.032).sin() * 145.0;
            let sweep_y = 148.0 + (t * 0.064).cos() * 44.0;
            state.boss_target = Vec2::new(sweep_x, sweep_y);

            let wake_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 5,
                Difficulty::Hard => 4,
                Difficulty::Lunatic => 3,
            };
            if age % wake_cadence == 0 {
                let k = (age / wake_cadence) as f32;
                let dir_x = -(t * 0.032).cos().signum();
                let base_ang = if dir_x >= 0.0 { -0.45_f32 } else { std::f32::consts::PI + 0.45 };
                for i in 0..3 {
                    let spread = ((i as f32) - 1.0) * 0.34 + (k * 0.37).sin() * 0.22;
                    let a = base_ang + spread;
                    let spd = (96.0 + (i as f32) * 26.0) * sp;
                    let kind = if i == 1 { BulletKind::RiceWhite } else { BulletKind::RiceCyan };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 14.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        TAG_BOAT_WAKE,
                    );
                }
            }

            // Golden celestial arrows raining straight down (`spell_2.png`!)
            let arrow_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 26,
                Difficulty::Hard => 20,
                Difficulty::Lunatic => 16,
            };
            if age % arrow_cadence == 0 {
                let n_arr: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 7,
                    Difficulty::Lunatic => 9,
                };
                for j in 0..n_arr {
                    let frac = (j as f32 / (n_arr as f32 - 1.0)) - 0.5;
                    let a = -FRAC_PI_2 + frac * 1.15;
                    let kind = if j % 2 == 0 { BulletKind::RiceGold } else { BulletKind::StarGold };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * (148.0 * sp),
                        0,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 1 — 投皿「物部の八十平瓮」 Mononobe's Eighty Sake Cups (`spell_5.png`)
        // =====================================================================
        1 => {
            state.boss_target = Vec2::new((t * 0.021).sin() * 108.0, 142.0 + (t * 0.037).cos() * 24.0);

            // Sweeping curving arcs of luminous cobalt-white ceramic plate orbs!
            let plate_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 7,
                Difficulty::Hard => 6,
                Difficulty::Lunatic => 5,
            };
            if age % plate_cadence == 0 {
                let step_i = (age / plate_cadence) as f32;
                let a = step_i * 0.27 - FRAC_PI_2;
                for side in [0.0_f32, std::f32::consts::PI] {
                    let ang = a + side;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbFrost,
                        boss_pos + Vec2::new(ang.cos(), ang.sin()) * 16.0,
                        Vec2::new(ang.cos(), ang.sin()) * (124.0 * sp),
                        TAG_PLATE_ARC,
                    );
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbBlue,
                        boss_pos + Vec2::new(ang.cos(), ang.sin()) * 16.0,
                        Vec2::new(ang.cos(), ang.sin()) * (94.0 * sp),
                        TAG_PLATE_ARC,
                    );
                }
            }

            // Dense cobalt-blue ceramic shard showers (`RiceBlue`, `spell_5.png`!)
            let shard_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 17,
                Difficulty::Lunatic => 13,
            };
            if age % shard_cadence == 0 {
                let count: usize = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 11,
                    Difficulty::Lunatic => 14,
                };
                let to_p = (player_pos - boss_pos).normalize_or_zero();
                let aim = to_p.y.atan2(to_p.x);
                for k in 0..count {
                    let frac = (k as f32 / (count as f32 - 1.0)) - 0.5;
                    let a = aim + frac * 1.65;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::RiceBlue,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * ((112.0 + ((k % 3) as f32) * 20.0) * sp),
                        0,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 2 — 炎符「桜井寺炎上 / 廃仏の炎風」 (`sakuraiji.png`, `flame_wind.png`)
        // =====================================================================
        2 => {
            state.boss_target = Vec2::new((t * 0.025).cos() * 96.0, 128.0 + (t * 0.041).sin() * 28.0);

            let fire_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 8,
                Difficulty::Hard => 6,
                Difficulty::Lunatic => 5,
            };
            if age % fire_cadence == 0 {
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 7,
                    Difficulty::Hard => 9,
                    Difficulty::Lunatic => 11,
                };
                let spin = t * 0.068;
                for k in 0..arms {
                    let a = spin + (k as f32 / arms as f32) * TAU;
                    let kind = match k % 3 {
                        0 => BulletKind::FireballRed,
                        1 => BulletKind::OrbOrange,
                        _ => BulletKind::OrbYellow,
                    };
                    let spd = (106.0 + ((k % 3) as f32) * 22.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 16.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        TAG_FLAME_WIND,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 3 — 聖童女「大物忌正餐」 Saint Girl "Oomonoimi's Dinner" (`spell_0.png`)
        // =====================================================================
        _ => {
            let cycle = 120_u32;
            let local = age % cycle;
            let step_c = age / cycle;
            state.boss_target = Vec2::new((t * 0.017).sin() * 88.0, 148.0 + (t * 0.023).cos() * 20.0);

            // Three interlocking radiant golden-orange flame rings in sacred trefoil formation (`spell_0.png`!)
            if local == 16 || local == 48 || local == 80 {
                let lobe = match local {
                    16 => 0_u32,
                    48 => 1_u32,
                    _ => 2_u32,
                };
                let ang_lobe = (lobe as f32 / 3.0) * TAU + (step_c as f32) * 0.35 - FRAC_PI_2;
                let center = (Vec2::new(0.0, 12.0) + Vec2::new(ang_lobe.cos(), ang_lobe.sin()) * 78.0)
                    .clamp(Vec2::new(-145.0, -90.0), Vec2::new(145.0, 165.0));
                let ring_n: usize = match state.difficulty {
                    Difficulty::Normal => 22,
                    Difficulty::Hard => 28,
                    Difficulty::Lunatic => 34,
                };
                for i in 0..ring_n {
                    let a = (i as f32 / ring_n as f32) * TAU;
                    let kind = match i % 3 {
                        0 => BulletKind::OrbOrange,
                        1 => BulletKind::OrbYellow,
                        _ => BulletKind::OrbRed,
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        center + Vec2::new(a.cos(), a.sin()) * 10.0,
                        Vec2::new(a.cos(), a.sin()) * (104.0 * sp),
                        TAG_TREFOIL_RING,
                    );
                }
                spawn_shockwave(commands, assets, center, 170.0, 20);
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            // Ceremonial golden flame-pillar laser sweep once per cycle
            if local == 6 {
                let to_p = (player_pos - boss_pos).normalize_or_zero();
                state.spark_aim = to_p.y.atan2(to_p.x);
                state.sfx_mask |= SFX_TIME_STOP;
            }
            if local == 24 {
                let aim = state.spark_aim;
                let sway = if step_c % 2 == 0 { 1.0_f32 } else { -1.0_f32 };
                spawn_spark_laser(
                    commands,
                    assets,
                    boss_pos,
                    aim - 0.24 * sway,
                    0.0022 * sway * sp,
                    58,
                    720.0,
                    16.0,
                    26,
                    54,
                    16,
                );
            }

            // Indigo-white Taoist talismans (`CardViolet`, `CardWhite`) drifting across the trefoil (`spell_0.png`!)
            let card_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 16,
                Difficulty::Hard => 13,
                Difficulty::Lunatic => 10,
            };
            if age % card_cadence == 0 {
                let n_cards: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 7,
                    Difficulty::Lunatic => 9,
                };
                let spin = t * 0.044;
                for k in 0..n_cards {
                    let a = spin + (k as f32 / n_cards as f32) * TAU;
                    let kind = if k % 2 == 0 { BulletKind::CardViolet } else { BulletKind::CardWhite };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 18.0,
                        Vec2::new(a.cos(), a.sin()) * (114.0 * sp),
                        0,
                    );
                }
            }
        }
    }
}
