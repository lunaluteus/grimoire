//! #45 (2026-12-21) — 花符「幻想乡的开花 · 花鸟风月 · 双重魔炮 · 四季鲜花之主 ~ Flower Land」
//!
//! Original Reference:
//!   Touhou 09: Phantasmagoria of Flower View (东方花映冢) & Touhou 04: Lotus Land Story (东方幻想乡)
//!   Boss: Yuuka Kazami (风见幽香) — 45-Boss Milestone!
//!   Flower Sign "Reflowering of Gensokyo" (花符「幻想郷の開花」)
//!   Fantasy "The Beauty of Nature" (幻想「花鳥風月、嘯風弄月」)
//!   Original PC-98 Magicannon "Double Spark" (魔砲「ダブルスパーク」 — TH4 LLS Stage 6!)
//!   Flower Sign "Master of Four-Season Blossoms" (花符「四季鮮花之主」)
//!
//! Faithful Visuals (verified from THBWiki PoFV official portrait `yuuka_5.png`, PMiSS `yuuka_4.jpg`,
//! and gameplay screenshots `yuuka_2.png` & `yuuka_0.png`):
//!   - Yuuka Kazami sprite (`boss_yuuka`: wavy short emerald-green hair with pale-mint highlights,
//!     crimson-red eyes, crisp white collared blouse with sunny-yellow ruffled cravat, bright
//!     crimson-and-rose tartan plaid sleeveless vest & flared skirt with 4 golden-green buttons and
//!     a white daisy hem emblem, and her iconic large pale-mint/pearl-white translucent parasol
//!     behind her shoulder) + 4 orbiting blooming sunflower familiars (`sunflower_orb`).
//!   - Phase 0 (HP 100% -> 75% — 花符「幻想郷の開花」 Reflowering of Gensokyo, `yuuka_2.png`):
//!     * Dense concentric blooming rings of golden-yellow petal bullets (`ScaleGold`, `RiceGold`,
//!       tag 250) opening like giant glowing sunflower corollas across the arena, interwoven with
//!       emerald foliage rings (`ScaleGreen`) and warm sunlit orbs (`OrbYellow`).
//!   - Phase 1 (HP 75% -> 50% — 幻想「花鳥風月、嘯風弄月」 The Beauty of Nature, `yuuka_0.png`):
//!     * Radiant 6-ray golden-yellow star-blossom bursts (`StarGold`, `OrbYellow`) expanding into
//!       bold counter-rotating spiral chains of luminous orbs (`OrbFrost`, `BigOrbRed`, tags 251/252),
//!       punctuated by blooming crimson-gold rose blossoms (`RoseRed`)!
//!   - Phase 2 (HP 50% -> 25% — 魔砲「ダブルスパーク」 Original PC-98 Double Spark, TH4 LLS):
//!     * Yuuka glides across three upper garden perches (`-68 / 0 / +68`) and unleashes her
//!       original PC-98 twin flanking Double Master Spark cannons (`spawn_spark_laser`) from paired
//!       sunflower mirrors, pouring golden, emerald & scarlet flower stars (`StarGold`, `StarGreen`,
//!       `StarRed`, `ScaleGold`) across the twin blinding beams!
//!   - Phase 3 (HP 25% -> 0% — 花符「四季鮮花之主」 Master of Four-Season Blossoms):
//!     * Grand 45-Boss Milestone finale: lush dual-spiral sunflower petal vortex (`ScaleGold`,
//!       `RiceGold`, tag 253) layered with blooming crimson & sapphire blossoms (`RoseRed`,
//!       `RoseBlue`) and sunlit emerald leaf cascades from the 4 orbiting sunflowers!

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, spawn_spark_laser,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_PETAL_BLOOM: u8 = 250;
const TAG_SPIRAL_CW: u8 = 251;
const TAG_SPIRAL_CCW: u8 = 252;
const TAG_VORTEX_BLOOM: u8 = 253;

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
    // Frame 1: deploy 4 orbiting blooming sunflower familiars (`sunflower_orb`)!
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 148.0);
        for k in 0..4 {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_2;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 90.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 90.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.sunflower_orb.clone()),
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
    //   0 (100%->75%): 花符「幻想郷の開花」 (Blooming Sunflower Corollas)
    //   1 (75%->50%):  幻想「花鳥風月、嘯風弄月」 (6-Ray Star-Blossom + Spiral Orbs & Roses)
    //   2 (50%->25%):  魔砲「ダブルスパーク」 (Original PC-98 Twin Double Master Spark)
    //   3 (25%->0%):   花符「四季鮮花之主」 (45-Boss Milestone Four-Season Blossom Vortex)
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
        state.screen_shake = state.screen_shake.max(5.2);
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 285.0, 28);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 40, 225.0, 32);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame bullet kinematics for Yuuka's blooming petals & flower spirals (tags 250..=253)
    for (_, _, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_PETAL_BLOOM => {
                // Smooth sunflower-corolla opening: slight swirl while unfurling, then steady bloom
                if eb.age >= 8 && eb.age < 52 {
                    let turn: f32 = if eb.stored_vel.x >= 0.0 { 0.009 } else { -0.009 };
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.005;
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            TAG_SPIRAL_CW | TAG_SPIRAL_CCW => {
                // Iconic Beauty of Nature spiral orb chains curving outward cleanly
                if eb.age >= 6 && eb.age < 78 {
                    let sign: f32 = if eb.tag == TAG_SPIRAL_CW { 1.0 } else { -1.0 };
                    let taper = 1.0 - (eb.age as f32 / 90.0);
                    let turn = sign * 0.015 * taper;
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            TAG_VORTEX_BLOOM => {
                // Lush four-season floral vortex petals opening into wide sweeping arcs
                if eb.age >= 10 && eb.age < 86 {
                    let wave = ((eb.age - 10) as f32 * 0.075).sin();
                    let turn = 0.014 * wave;
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.003;
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            _ => {}
        }
    }

    // Serene yet commanding garden choreography
    state.boss_target = match phase {
        0 => Vec2::new(
            (state.frame as f32 * 0.014).sin() * 82.0,
            152.0 + (state.frame as f32 * 0.022).cos() * 14.0,
        ),
        1 => Vec2::new(
            (state.frame as f32 * 0.016).sin() * 68.0,
            146.0 + (state.frame as f32 * 0.024).sin() * 16.0,
        ),
        2 => {
            let cyc = (age / 190) % 3;
            let tx = match cyc {
                0 => 0.0,
                1 => -68.0,
                _ => 68.0,
            };
            Vec2::new(tx, 162.0)
        }
        _ => Vec2::new(
            (state.frame as f32 * 0.012).sin() * 54.0,
            144.0 + (state.frame as f32 * 0.019).cos() * 14.0,
        ),
    };

    match phase {
        // =========================================================================
        // PHASE 0: 花符「幻想郷の開花」 (Reflowering of Gensokyo — yuuka_2.png)
        // Dense concentric blooming rings of golden-yellow sunflower petals opening
        // across the meadow, paired with emerald leaves & sunlit pollen orbs!
        // =========================================================================
        0 => {
            state.overlay_tint = Color::srgba(0.14, 0.24, 0.06, 0.16);
            let ring_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 30,
                Difficulty::Lunatic => 24,
            };

            if age % ring_cadence == 8 {
                let wave = age / ring_cadence;
                let ways: usize = match state.difficulty {
                    Difficulty::Normal => 22,
                    Difficulty::Hard => 28,
                    Difficulty::Lunatic => 34,
                };
                let base_ang = (wave as f32) * 0.23;
                for k in 0..ways {
                    let a = base_ang + (k as f32 / ways as f32) * TAU;
                    let petal_mod = 1.0 + 0.16 * ((k as f32) * 6.0 * TAU / (ways as f32)).sin();
                    let kind = if k % 2 == 0 {
                        BulletKind::ScaleGold
                    } else {
                        BulletKind::RiceGold
                    };
                    let spd = (108.0 * petal_mod) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 16.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        TAG_PETAL_BLOOM,
                    );
                }

                // Secondary emerald sepal corolla + golden pollen ring from side bloom points
                if wave % 2 == 0 {
                    let side = if (wave / 2) % 2 == 0 { -1.0_f32 } else { 1.0_f32 };
                    let bloom_pos = Vec2::new(
                        (boss_pos.x + side * 86.0).clamp(-186.0, 186.0),
                        (boss_pos.y - 26.0).clamp(60.0, 220.0),
                    );
                    let leaf_ways: usize = match state.difficulty {
                        Difficulty::Normal => 12,
                        Difficulty::Hard => 16,
                        Difficulty::Lunatic => 20,
                    };
                    for k in 0..leaf_ways {
                        let a = (k as f32 / leaf_ways as f32) * TAU + (wave as f32) * 0.17;
                        let kind = if k % 3 == 0 {
                            BulletKind::OrbYellow
                        } else {
                            BulletKind::ScaleGreen
                        };
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            bloom_pos + Vec2::new(a.cos(), a.sin()) * 10.0,
                            Vec2::new(a.cos(), a.sin()) * (118.0 * sp),
                            0,
                        );
                    }
                }
            }

            // Aimed sunlit golden-petal fan
            if age % 54 == 26 {
                let d_p = player_pos - boss_pos;
                let aim = d_p.y.atan2(d_p.x);
                let fan: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                for j in -fan..=fan {
                    let a = aim + (j as f32) * 0.14;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbYellow,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * (142.0 * sp),
                        0,
                    );
                }
            }
        }

        // =========================================================================
        // PHASE 1: 幻想「花鳥風月、嘯風弄月」 (The Beauty of Nature — yuuka_0.png)
        // Radiant 6-ray golden star-blossom bursts expanding into bold spiral chains
        // of luminous golden-white orbs + blooming crimson rose blossoms!
        // =========================================================================
        1 => {
            state.overlay_tint = Color::srgba(0.24, 0.16, 0.05, 0.18);

            // Continuous 6-ray counter-rotating golden-white spiral orb chains!
            let stream_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 10,
                Difficulty::Hard => 8,
                Difficulty::Lunatic => 7,
            };
            if age % stream_cadence == 0 {
                let step_i = age / stream_cadence;
                let arms: usize = 6;
                let base_cw = (step_i as f32) * 0.19;
                let base_ccw = -(step_i as f32) * 0.17 + 0.52;
                for k in 0..arms {
                    let a1 = base_cw + (k as f32 / arms as f32) * TAU;
                    let kind1 = if step_i % 3 == 0 {
                        BulletKind::StarGold
                    } else {
                        BulletKind::OrbYellow
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind1,
                        boss_pos + Vec2::new(a1.cos(), a1.sin()) * 18.0,
                        Vec2::new(a1.cos(), a1.sin()) * (126.0 * sp),
                        TAG_SPIRAL_CW,
                    );

                    if step_i % 2 == 0 {
                        let a2 = base_ccw + (k as f32 / arms as f32) * TAU;
                        let kind2 = if k % 2 == 0 {
                            BulletKind::OrbFrost
                        } else {
                            BulletKind::ScaleGold
                        };
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind2,
                            boss_pos + Vec2::new(a2.cos(), a2.sin()) * 18.0,
                            Vec2::new(a2.cos(), a2.sin()) * (112.0 * sp),
                            TAG_SPIRAL_CCW,
                        );
                    }
                }
            }

            // Periodic blooming crimson-gold RoseRed + BigOrbRed star-blossom ring!
            let rose_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 78,
                Difficulty::Hard => 64,
                Difficulty::Lunatic => 52,
            };
            if age % rose_cadence == 22 {
                let wave = age / rose_cadence;
                let n_roses: usize = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                for k in 0..n_roses {
                    let a = (k as f32 / n_roses as f32) * TAU + (wave as f32) * 0.31;
                    let kind = if k % 2 == 0 {
                        BulletKind::RoseRed
                    } else {
                        BulletKind::BigOrbRed
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 24.0,
                        Vec2::new(a.cos(), a.sin()) * (86.0 * sp),
                        0,
                    );
                }
            }
        }

        // =========================================================================
        // PHASE 2: 魔砲「ダブルスパーク」 (Original PC-98 Double Spark — TH4 LLS!)
        // Twin flanking sweeping Master Spark cannons from paired sunflower mirrors
        // + dense golden, emerald & scarlet flower-star fans!
        // =========================================================================
        2 => {
            state.overlay_tint = Color::srgba(0.28, 0.20, 0.06, 0.20);
            let local = age % 190;

            // Lock aim on frame 24, fire twin flanking Double Sparks on frame 28!
            if local == 24 {
                let d_p = player_pos - boss_pos;
                state.spark_aim = d_p.y.atan2(d_p.x);
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 190.0, 22);
            }

            if local == 28 {
                let aim = state.spark_aim;
                let cyc = age / 190;
                let sweep_sign: f32 = if cyc % 2 == 0 { 1.0 } else { -1.0 };
                let half_w: f32 = match state.difficulty {
                    Difficulty::Normal => 20.0,
                    Difficulty::Hard => 24.0,
                    Difficulty::Lunatic => 28.0,
                };
                // Twin flanking Double Spark origins (left & right of Yuuka!)
                for &(ox, d_ang) in &[(-46.0_f32, -0.17_f32), (46.0_f32, 0.17_f32)] {
                    let orig = Vec2::new((boss_pos.x + ox).clamp(-195.0, 195.0), boss_pos.y - 4.0);
                    spawn_spark_laser(
                        commands,
                        assets,
                        orig,
                        aim + d_ang,
                        sweep_sign * 0.0022 * sp,
                        68,
                        720.0,
                        half_w,
                        34, // crisp telegraph
                        68, // blinding twin spark duration
                        18, // smooth fade
                    );
                }
            }

            // Screen shake & sound when twin Double Sparks ignite (frame 62)
            if local == 62 {
                state.screen_shake = state.screen_shake.max(8.5);
                state.sfx_mask |= SFX_TIME_RESUME;
                spawn_particles(commands, assets, &mut state.rng, boss_pos, 32, 230.0, 26);
            }

            // Pour golden, emerald & crimson flower stars during the active Double Spark!
            if local >= 62 && local <= 128 && local % 10 == 2 {
                let step_k = (local - 62) / 10;
                let aim = state.spark_aim;
                let stars = [
                    BulletKind::StarGold,
                    BulletKind::StarGreen,
                    BulletKind::StarRed,
                    BulletKind::ScaleGold,
                ];
                let kind = stars[(step_k as usize) % stars.len()];
                let fan: i32 = match state.difficulty {
                    Difficulty::Normal => 3,
                    Difficulty::Hard => 4,
                    Difficulty::Lunatic => 5,
                };
                for j in -fan..=fan {
                    let a = aim + (j as f32) * 0.19 + ((step_k as f32) * 0.04).sin() * 0.08;
                    let spd = (138.0 + ((j.abs() % 2) as f32) * 24.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 20.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        0,
                    );
                }
            }

            // Between Double Sparks: gentle sunflower ring from Yuuka
            if local == 156 {
                let ways: usize = match state.difficulty {
                    Difficulty::Normal => 16,
                    Difficulty::Hard => 22,
                    Difficulty::Lunatic => 28,
                };
                for k in 0..ways {
                    let a = (k as f32 / ways as f32) * TAU + (age as f32) * 0.03;
                    let kind = if k % 2 == 0 {
                        BulletKind::ScaleGold
                    } else {
                        BulletKind::ScaleGreen
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 16.0,
                        Vec2::new(a.cos(), a.sin()) * (116.0 * sp),
                        TAG_PETAL_BLOOM,
                    );
                }
            }
        }

        // =========================================================================
        // PHASE 3: 花符「四季鮮花之主」 (Master of Four-Season Blossoms — Finale!)
        // Grand 45-Boss Milestone finale: dual-spiral golden sunflower vortex +
        // alternating crimson & sapphire rose blossoms + emerald foliage fans!
        // =========================================================================
        _ => {
            state.overlay_tint = Color::srgba(0.22, 0.14, 0.08, 0.22);

            // Lush dual-spiral sunflower petal vortex
            let vortex_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 10,
                Difficulty::Hard => 8,
                Difficulty::Lunatic => 6,
            };
            if age % vortex_cadence == 0 {
                let step_i = age / vortex_cadence;
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 7,
                };
                let base_a = (step_i as f32) * 0.24;
                for k in 0..arms {
                    let a = base_a + (k as f32 / arms as f32) * TAU;
                    let kind = match (k + step_i as usize) % 3 {
                        0 => BulletKind::ScaleGold,
                        1 => BulletKind::RiceGold,
                        _ => BulletKind::ScaleGreen,
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 16.0,
                        Vec2::new(a.cos(), a.sin()) * (124.0 * sp),
                        TAG_VORTEX_BLOOM,
                    );
                }
            }

            // Four-season blooming rose & star rings from orbiting sunflower perches!
            let season_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 66,
                Difficulty::Hard => 54,
                Difficulty::Lunatic => 44,
            };
            if age % season_cadence == 18 {
                let wave = age / season_cadence;
                let n_orb: usize = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 12,
                };
                for k in 0..n_orb {
                    let a = (k as f32 / n_orb as f32) * TAU + (wave as f32) * 0.27;
                    let kind = match (wave as usize + k) % 4 {
                        0 => BulletKind::RoseRed,
                        1 => BulletKind::StarGold,
                        2 => BulletKind::RoseBlue,
                        _ => BulletKind::OrbYellow,
                    };
                    let spd = if matches!(kind, BulletKind::RoseRed | BulletKind::RoseBlue) {
                        82.0 * sp
                    } else {
                        136.0 * sp
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 20.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        0,
                    );
                }
            }
        }
    }
}
