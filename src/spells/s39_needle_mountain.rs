//! #39 (2026-12-21) — 猫符「猫乱步 · 食脾恨灵 · 旧地狱的针山 · 死灰复燃 ~ Corpse Voyage」
//!
//! Original Reference:
//!   Touhou 11: Subterranean Animism (东方地灵殿) Stage 5 Boss
//!   Boss: Rin Kaenbyou / Orin (火焰猫燐)
//!   Cat Sign "Cat's Walk" (猫符「キャッツウォーク」)
//!   Vengeful Spirit "Spleen Eater" (恨霊「スプリーンイーター」)
//!   Atonement "Needle Mountain of a Former Hell" (贖罪「旧地獄の針山」)
//!   "Rekindle of Dead Ashes" & Curse "Zombie Fairy" (「死灰復燃」 / 呪精「ゾンビフェアリー」)
//!
//! Faithful Visuals (verified from 6 THBWiki SA official portrait & gameplay screenshots):
//!   - Orin sprite (`boss_orin`: crimson-ember hellfire aura, pointed black cat ears with crimson inner
//!     ears, fiery red bangs & twin long crimson braids tied with black bows, ruby-crimson eyes, ruffled
//!     forest-green collar with red choker, deep emerald-teal dress with ruffled forest-green skirt hem,
//!     left hand cradling a blazing electric-blue hitodama soul orb, right hand pushing her iconic
//!     shroud-draped wooden corpse wheelbarrow with spoked wheel, black ribbon garter & Mary-Jane shoes)
//!     + 4 orbiting electric-blue ghost-skull Hitodama Vengeful Spirits (`vengeful_spirit_orb`).
//!   - Phase 0 (HP 100% -> 75% — 猫符「キャッツウォーク」 Cat's Walk):
//!     * Orin prowls swiftly from side to side releasing dense interlocking concentric bursts of gleaming
//!       ivory-white & cobalt-blue rice bullets (`RiceWhite`, `RiceBlue`, `TAG_CATS_WALK`) that bloom
//!       into sweeping cat-paw radial fans across the arena!
//!   - Phase 1 (HP 75% -> 50% — 恨霊「スプリーンイーター」 Spleen Eater):
//!     * Iconic twin grand curving ribbons of densely packed glowing sapphire-blue & ivory-white rice
//!       chains (`RiceBlue`, `RiceWhite`, `TAG_SPLEEN_CHAIN`) arcing gracefully around the arena to
//!       encircle the player, paired with glowing emerald/cyan spirit trails from Orin's familiars!
//!   - Phase 2 (HP 50% -> 25% — 贖罪「旧地獄の針山」 Needle Mountain of a Former Hell):
//!     * Blazing dense overlapping concentric rings of luminous lavender-magenta & rose rice needles
//!       (`ScaleMagenta`, `RiceWhite`, `PillRed`, `TAG_NEEDLE_MTN`) erupting from Orin's crimson magic
//!       ring, interwoven with slow drifting pale frost-blue vengeful spirit orbs (`OrbFrost`, `OrbBlue`)!
//!   - Phase 3 (HP 25% -> 0% — 「死灰復燃」 Rekindle of Dead Ashes):
//!     * Massive roaring arcs of blazing crimson-white hellfire wheel orbs (`BigOrbRed`, `FireballRed`,
//!       `TAG_REKINDLE_FIRE`) sweeping diagonally across the former hell, accompanied by dense swarming
//!       streams of cobalt-blue & white-core zombie-fairy spirit orbs (`OrbBlue`, `OrbFrost`, `OrbCyan`)!

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const TAG_CATS_WALK: u8 = 235;
const TAG_SPLEEN_CHAIN: u8 = 236;
const TAG_NEEDLE_MTN: u8 = 237;
const TAG_REKINDLE_FIRE: u8 = 238;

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
    // Frame 1: deploy 4 orbiting electric-blue Hitodama Vengeful Spirits around Orin
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 148.0);
        for k in 0..4 {
            let ang: f32 = (k as f32 / 4.0) * TAU + PI * 0.25;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 90.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 90.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.vengeful_spirit_orb.clone()),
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
    //   0 (100%->75%): 猫符「キャッツウォーク」 (Cat's Walk)
    //   1 (75%->50%):  恨霊「スプリーンイーター」 (Spleen Eater)
    //   2 (50%->25%):  贖罪「旧地獄の針山」 (Needle Mountain of a Former Hell)
    //   3 (25%->0%):   「死灰復燃」 (Rekindle of Dead Ashes)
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
            1 => Color::srgba(0.18, 0.42, 0.98, 0.24),
            2 => Color::srgba(0.86, 0.28, 0.88, 0.24),
            _ => Color::srgba(0.98, 0.22, 0.14, 0.26),
        };
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 275.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 42, 235.0, 34);
    }

    let pf = state.spell_phase_age;
    let tf = state.frame as f32;

    // -------------------------------------------------------------------------
    // Dynamic spectral curvature for Orin's signature patterns
    // -------------------------------------------------------------------------
    for (_, _, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_CATS_WALK => {
                // Gentle cat-paw bloom: smooth slight deceleration then crisp forward glide
                if eb.age >= 10 && eb.age < 24 {
                    eb.vel *= 0.975;
                } else if eb.age == 24 {
                    eb.vel *= 1.18;
                }
            }
            TAG_SPLEEN_CHAIN => {
                // Spleen Eater grand encircling spectral blue ribbons!
                if eb.age >= 4 && eb.age < 96 {
                    let turn: f32 = if eb.stored_vel.x >= 0.0 { -0.022 } else { 0.022 };
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            TAG_NEEDLE_MTN => {
                // Needle Mountain subtle swirl on outer violet needle rings
                if eb.age >= 6 && eb.age < 50 {
                    let turn: f32 = 0.0065;
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            TAG_REKINDLE_FIRE => {
                // Rekindle blazing fire-wheel orbs accelerate smoothly in sweeping arcs
                if eb.age >= 8 && eb.age < 46 {
                    let turn: f32 = if eb.stored_vel.x >= 0.0 { -0.010 } else { 0.010 };
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel * 1.008;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            _ => {}
        }
    }

    // -------------------------------------------------------------------------
    // Phase-specific choreography & authentic TH11 SA patterns
    // -------------------------------------------------------------------------
    match phase {
        // =====================================================================
        // PHASE 0: 猫符「キャッツウォーク」 (Cat's Walk)
        // =====================================================================
        0 => {
            // Nimble prowling jumps left-center-right across upper/mid arena
            let step_idx = (pf / 85) % 4;
            let tx: f32 = match step_idx {
                0 => -115.0,
                1 => 20.0,
                2 => 115.0,
                _ => -20.0,
            };
            let ty: f32 = 138.0 + (tf * 0.045).sin() * 26.0;
            state.boss_target = Vec2::new(tx, ty);

            // Signature dense concentric ivory-white & cobalt-blue rice bursts!
            let burst_period = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 17,
                Difficulty::Lunatic => 13,
            };
            if pf % burst_period == 0 {
                let n_petals = match state.difficulty {
                    Difficulty::Normal => 18,
                    Difficulty::Hard => 24,
                    Difficulty::Lunatic => 30,
                };
                let spin: f32 = (pf as f32) * 0.042;
                let is_blue = (pf / burst_period) % 2 == 1;
                let kind = if is_blue {
                    BulletKind::RiceBlue
                } else {
                    BulletKind::RiceWhite
                };
                let spd = (if is_blue { 132.0 } else { 154.0 }) * sp;
                for i in 0..n_petals {
                    let ang = spin + (i as f32 / n_petals as f32) * TAU;
                    let vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_CATS_WALK);
                }
            }

            // Secondary aimed cobalt-blue spirit dart stream on each pounce
            if pf % 85 == 12 {
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                for k in -2..=2 {
                    let a = aim + (k as f32) * 0.14;
                    let vel = Vec2::new(a.cos(), a.sin()) * (168.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::OrbBlue, boss_pos, vel, 0);
                }
                spawn_shockwave(commands, assets, boss_pos, 130.0, 18);
            }
        }

        // =====================================================================
        // PHASE 1: 恨霊「スプリーンイーター」 (Spleen Eater)
        // =====================================================================
        1 => {
            // Poised swaying hover while twin giant blue rice ribbons encircle the arena
            state.boss_target = Vec2::new((tf * 0.016).sin() * 64.0, 152.0 + (tf * 0.028).cos() * 14.0);

            // ICONIC TWIN CURVING SAPPHIRE-BLUE RICE RIBBON CAGES!
            let cycle = pf % 68;
            let chain_step = match state.difficulty {
                Difficulty::Normal => 4,
                Difficulty::Hard => 3,
                Difficulty::Lunatic => 2,
            };
            if cycle < 44 && cycle % chain_step == 0 {
                let frac = (cycle as f32) / 44.0;
                // Left-curving & right-curving symmetrical arcs launched from Orin's sides
                for &side in &[-1.0_f32, 1.0_f32] {
                    let ang: f32 = if side > 0.0 {
                        0.32 - frac * 0.22
                    } else {
                        PI - 0.32 + frac * 0.22
                    };
                    let origin = boss_pos + Vec2::new(side * 46.0, 10.0);
                    let spd = (158.0 + frac * 34.0) * sp;
                    let vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                    let kind = if (cycle / chain_step) % 2 == 0 {
                        BulletKind::RiceBlue
                    } else {
                        BulletKind::RiceWhite
                    };
                    spawn_enemy_bullet(commands, assets, kind, origin, vel, TAG_SPLEEN_CHAIN);
                }
            }

            // Bottom-rising counter-spirals of blue/cyan vengeful spirit rice
            let spr_period = match state.difficulty {
                Difficulty::Normal => 48,
                Difficulty::Hard => 38,
                Difficulty::Lunatic => 28,
            };
            if pf % spr_period == 20 {
                let arms = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 12,
                };
                let rot: f32 = (pf as f32) * 0.05;
                for k in 0..arms {
                    let a = rot + (k as f32 / arms as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (112.0 * sp);
                    let kind = if k % 2 == 0 {
                        BulletKind::OrbCyan
                    } else {
                        BulletKind::OrbBlue
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
            }
        }

        // =====================================================================
        // PHASE 2: 贖罪「旧地獄の針山」 (Needle Mountain of a Former Hell)
        // =====================================================================
        2 => {
            // Centered glowing red magic ring radiating dense overlapping magenta-white needle rings
            state.boss_target = Vec2::new((tf * 0.014).sin() * 52.0, 148.0 + (tf * 0.022).cos() * 14.0);

            let ring_period = match state.difficulty {
                Difficulty::Normal => 18,
                Difficulty::Hard => 14,
                Difficulty::Lunatic => 11,
            };
            if pf % ring_period == 0 {
                let count = match state.difficulty {
                    Difficulty::Normal => 22,
                    Difficulty::Hard => 28,
                    Difficulty::Lunatic => 34,
                };
                let phase_shift: f32 = (pf as f32) * 0.035;
                let wave = (pf / ring_period) % 3;
                let kind = match wave {
                    0 => BulletKind::ScaleMagenta,
                    1 => BulletKind::RiceWhite,
                    _ => BulletKind::PillRed,
                };
                let spd = (128.0 + (wave as f32) * 20.0) * sp;
                for i in 0..count {
                    let a = phase_shift + (i as f32 / count as f32) * TAU;
                    let origin = boss_pos + Vec2::new(a.cos(), a.sin()) * 24.0;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    spawn_enemy_bullet(commands, assets, kind, origin, vel, TAG_NEEDLE_MTN);
                }
            }

            // Drifting pale frost-blue vengeful spirit orbs weaving across the lower battlefield
            let orb_period = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 22,
            };
            if pf % orb_period == 10 {
                let n_orbs = match state.difficulty {
                    Difficulty::Normal => 7,
                    Difficulty::Hard => 9,
                    Difficulty::Lunatic => 11,
                };
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                for k in 0..n_orbs {
                    let frac = (k as f32 / (n_orbs - 1) as f32) - 0.5;
                    let a = aim + frac * 1.95;
                    let vel = Vec2::new(a.cos(), a.sin()) * (96.0 * sp);
                    let kind = if k % 2 == 0 {
                        BulletKind::OrbFrost
                    } else {
                        BulletKind::OrbBlue
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
            }
        }

        // =====================================================================
        // PHASE 3: 「死灰復燃」 (Rekindle of Dead Ashes / Zombie Fairy)
        // =====================================================================
        _ => {
            // Sweeping fiery figure-eight across the inferno floor
            state.boss_target = Vec2::new((tf * 0.019).sin() * 88.0, 142.0 + (tf * 0.038).sin() * 20.0);

            // ICONIC BLAZING CRIMSON-WHITE HELLFIRE WHEEL ARCS (BigOrbRed + FireballRed)!
            let fire_period = match state.difficulty {
                Difficulty::Normal => 20,
                Difficulty::Hard => 15,
                Difficulty::Lunatic => 12,
            };
            if pf % fire_period == 0 {
                let arms = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let rot: f32 = (pf as f32) * 0.048;
                for k in 0..arms {
                    let a = rot + (k as f32 / arms as f32) * TAU;
                    let spd = (106.0 + (k % 2) as f32 * 26.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = if k % 2 == 0 {
                        BulletKind::BigOrbRed
                    } else {
                        BulletKind::FireballRed
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_REKINDLE_FIRE);
                }
                if (pf / fire_period) % 3 == 0 {
                    spawn_shockwave(commands, assets, boss_pos, 165.0, 20);
                }
            }

            // Swarming cobalt-blue & white-core zombie-fairy spirit volleys from side spirits!
            let spirit_period = match state.difficulty {
                Difficulty::Normal => 32,
                Difficulty::Hard => 24,
                Difficulty::Lunatic => 18,
            };
            if pf % spirit_period == 8 {
                for &side in &[-1.0_f32, 1.0_f32] {
                    let ghost_origin = Vec2::new(side * 124.0, 118.0 + (tf * 0.05).sin() * 42.0);
                    let aim = (player_pos - ghost_origin).y.atan2((player_pos - ghost_origin).x);
                    for j in -1..=1 {
                        let a = aim + (j as f32) * 0.24;
                        let vel = Vec2::new(a.cos(), a.sin()) * (132.0 * sp);
                        let kind = if j == 0 {
                            BulletKind::OrbFrost
                        } else {
                            BulletKind::OrbBlue
                        };
                        spawn_enemy_bullet(commands, assets, kind, ghost_origin, vel, 0);
                    }
                }
            }
        }
    }
}
