//! #35 (2026-12-21 — 35-Boss Milestone!) — 虹市「无主供物 · 虹人环 · 弹幕领土 · 弹幕的庇护所 ~ Where Is That Bustling Marketplace Now」
//!
//! Original Reference:
//!   Touhou 18: Unconnected Marketeers (东方虹龙洞) Stage 6 Final Boss
//!   Boss: Chimata Tenkyuu (天弓千亦)
//!   "An Offering to the Ownerless" (「無主への供物」)
//!   "Rainbow Ring of People" (「虹人環」)
//!   "Bullet Dominion" (「バレットドミニオン」)
//!   "Asylum of Danmaku" (「弾幕のアジール」)
//!
//! Faithful Visuals (verified from 6 THBWiki UM official portrait & gameplay screenshots):
//!   - Chimata Tenkyuu sprite (`boss_chimata`: billowing cerulean sky-cloud cape with crisp white hem,
//!     swirling golden silk ribbon, patchwork rainbow dress with red cuffs, orange/yellow sleeves,
//!     emerald/yellow bodice, sky-cyan apron, violet/magenta skirt & golden drawstring money pouch,
//!     white shoulder capelet with crimson buttons, royal cobalt-indigo bob hair & 7-color rainbow
//!     headband) + 4 orbiting `market_card_orb` Rainbow Ability Card familiars.
//!   - Phase 0 (HP 100% -> 75% — 「無主への供物」 An Offering to the Ownerless):
//!     * Concentric cobalt/white Ability Card horseshoe crescents (`CardWhite`, `ScaleBlue`,
//!       `TAG_OFFERING_CARD`) framing a crisp safe upper wedge aimed toward the player, flanked by
//!       twin sweeping curved streams of violet-magenta Market Cards (`CardViolet`, `CardRed`)!
//!   - Phase 1 (HP 75% -> 50% — 「虹人環」 Rainbow Ring of People):
//!     * Iconic 7-arm counter-rotating RAINBOW pinwheel spirals of crisp glowing diamond scales
//!       (`ScaleRed`, `ScaleOrange`, `ScaleGold`, `ScaleGreen`, `ScaleBlue`, `ScaleMagenta`,
//!       `RiceCyan`, `TAG_RAINBOW_PINWHEEL`) unwinding outward in opposite logarithmic-spiral sweeps!
//!   - Phase 2 (HP 50% -> 25% — 「バレットドミニオン」 Bullet Dominion):
//!     * Iconic 7-lobed rainbow rice-petal rosette clusters (`RiceRed`, `RiceGold`, `RiceGreen`,
//!       `RiceCyan`, `RiceBlue`, `RiceWhite`, `TAG_DOMINION_PETAL`) blooming directly around Chimata,
//!       interwoven with wide concentric rainbow curtain waves!
//!   - Phase 3 (HP 25% -> 0% — 「弾幕のアジール」 Asylum of Danmaku — TH18 Final Spell Card!):
//!     * 5 concentric shimmering RAINBOW orb rings (`OrbRed`, `OrbYellow`, `OrbGreen`, `OrbBlue`,
//!       `OrbViolet`, `TAG_ASYLUM_RING`) expanding outward around Chimata with a player-facing
//!       sanctuary refraction zone, interwoven with multicolored aimed market knives (`KnifeRed`,
//!       `KnifeGreen`, `KnifeBlue`, `RiceGold`) launched from the 4 orbiting Rainbow Ability Cards!

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

const TAG_OFFERING_CARD: u8 = 218;
const TAG_RAINBOW_PINWHEEL: u8 = 219;
const TAG_DOMINION_PETAL: u8 = 220;
const TAG_ASYLUM_RING: u8 = 221;

/// Shortest signed angular distance in `[-PI, PI]`.
fn angle_diff(a: f32, b: f32) -> f32 {
    let mut d = (a - b) % TAU;
    if d > PI {
        d -= TAU;
    } else if d < -PI {
        d += TAU;
    }
    d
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
    // Frame 1: deploy 4 orbiting Rainbow Ability Card familiars around Chimata
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 140.0);
        for k in 0..4 {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_4;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 90.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 90.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.market_card_orb.clone()),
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
    //   0 (100%->75%): 「無主への供物」 (An Offering to the Ownerless)
    //   1 (75%->50%):  「虹人環」 (Rainbow Ring of People)
    //   2 (50%->25%):  「バレットドミニオン」 (Bullet Dominion)
    //   3 (25%->0%):   「弾幕のアジール」 (Asylum of Danmaku)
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
            1 => Color::srgba(0.24, 0.85, 1.0, 0.22),
            2 => Color::srgba(1.0, 0.78, 0.24, 0.22),
            _ => Color::srgba(0.86, 0.26, 1.0, 0.24),
        };
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 320.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 26, 200.0, 26);
    }

    state.spell_phase_age += 1;
    let pf = state.spell_phase_age;
    state.clock_angle_min += 0.017;
    state.clock_angle_hour -= 0.008;

    match phase {
        // =====================================================================
        // PHASE 0 (100% -> 75%): 「無主への供物」 (An Offering to the Ownerless)
        // Concentric cobalt/white Ability Card horseshoe crescents + outer violet card arcs!
        // =====================================================================
        0 => {
            let drift_x: f32 = ((pf as f32) * 0.015).sin() * 64.0;
            state.boss_target = Vec2::new(drift_x, 146.0);

            let crescent_period: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 28,
            };
            if pf >= 12 && pf % crescent_period == 0 {
                let wave = pf / crescent_period;
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                let n_cards: u32 = match state.difficulty {
                    Difficulty::Normal => 22,
                    Difficulty::Hard => 26,
                    Difficulty::Lunatic => 32,
                };
                // Dense horseshoe fan of Ability Cards with a crisp safe lane on the opposite/aimed wedge
                let gap_center = aim + ((wave as f32) * 0.37).sin() * 0.24;
                let gap_half: f32 = match state.difficulty {
                    Difficulty::Normal => 0.34,
                    Difficulty::Hard => 0.28,
                    Difficulty::Lunatic => 0.23,
                };
                for layer in 0..2 {
                    let speed = (108.0 + (layer as f32) * 26.0) * sp;
                    let kind = if layer == 0 {
                        BulletKind::CardWhite
                    } else {
                        BulletKind::ScaleBlue
                    };
                    for i in 0..n_cards {
                        let a = (i as f32 / n_cards as f32) * TAU + (layer as f32) * 0.06;
                        if angle_diff(a, gap_center).abs() < gap_half {
                            continue;
                        }
                        let pos = boss_pos + Vec2::new(a.cos(), a.sin()) * (24.0 + layer as f32 * 8.0);
                        let vel = Vec2::new(a.cos(), a.sin()) * speed;
                        spawn_enemy_bullet(commands, assets, kind, pos, vel, TAG_OFFERING_CARD);
                    }
                }
                spawn_shockwave(commands, assets, boss_pos, 170.0, 14);
            }

            // Twin outer sweeping violet-magenta Market Card streams (matching 02_offering.png)
            let stream_period: u32 = match state.difficulty {
                Difficulty::Normal => 12,
                Difficulty::Hard => 10,
                Difficulty::Lunatic => 8,
            };
            if pf >= 16 && pf % stream_period == 0 {
                let t = (pf as f32) * 0.055;
                let sweep = t.sin() * 0.85;
                for &side in &[-1.0_f32, 1.0] {
                    let a = -FRAC_PI_2 + side * (0.68 + sweep * 0.32);
                    let origin = boss_pos + Vec2::new(side * 46.0, -8.0);
                    let kind = if (pf / stream_period) % 2 == 0 {
                        BulletKind::CardViolet
                    } else {
                        BulletKind::CardRed
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        origin,
                        Vec2::new(a.cos(), a.sin()) * (146.0 * sp),
                        TAG_OFFERING_CARD,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 1 (75% -> 50%): 「虹人環」 (Rainbow Ring of People)
        // 7-arm counter-rotating RAINBOW scale pinwheel spirals!
        // =====================================================================
        1 => {
            let drift_x: f32 = ((pf as f32) * 0.013).sin() * 48.0;
            state.boss_target = Vec2::new(drift_x, 126.0);

            let pin_period: u32 = match state.difficulty {
                Difficulty::Normal => 8,
                Difficulty::Hard => 7,
                Difficulty::Lunatic => 5,
            };
            if pf >= 10 && pf % pin_period == 0 {
                let tick = pf / pin_period;
                let rainbow: [BulletKind; 7] = [
                    BulletKind::ScaleRed,
                    BulletKind::ScaleOrange,
                    BulletKind::ScaleGold,
                    BulletKind::ScaleGreen,
                    BulletKind::RiceCyan,
                    BulletKind::ScaleBlue,
                    BulletKind::ScaleMagenta,
                ];
                let spin_cw = (tick as f32) * 0.14;
                let spin_ccw = -(tick as f32) * 0.13 + 0.45;
                for arm in 0..7 {
                    let base = (arm as f32 / 7.0) * TAU;
                    // CW rainbow arm
                    let a1 = base + spin_cw;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        rainbow[arm],
                        boss_pos + Vec2::new(a1.cos(), a1.sin()) * 20.0,
                        Vec2::new(a1.cos(), a1.sin()) * (138.0 * sp),
                        TAG_RAINBOW_PINWHEEL,
                    );
                    // Alternating CCW rainbow arm (interlocking lattice)
                    if tick % 2 == 0 {
                        let a2 = base + spin_ccw;
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            rainbow[(arm + 3) % 7],
                            boss_pos + Vec2::new(a2.cos(), a2.sin()) * 20.0,
                            Vec2::new(a2.cos(), a2.sin()) * (114.0 * sp),
                            0,
                        );
                    }
                }
            }

            // Orbiting Ability Card golden aimed bursts
            if pf >= 32 && pf % 56 == 0 {
                let k = ((pf / 56) % 4) as usize;
                let fang = (k as f32 / 4.0) * TAU + FRAC_PI_4 + state.clock_angle_min;
                let fpos = boss_pos + Vec2::new(fang.cos(), fang.sin()) * 90.0;
                let aim = (player_pos - fpos).y.atan2((player_pos - fpos).x);
                for j in -1_i32..=1 {
                    let a = aim + (j as f32) * 0.18;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::CardGold,
                        fpos,
                        Vec2::new(a.cos(), a.sin()) * (152.0 * sp),
                        0,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 2 (50% -> 25%): 「バレットドミニオン」 (Bullet Dominion)
        // 7-lobed rainbow rice-petal rosette clusters blooming around Chimata!
        // =====================================================================
        2 => {
            let drift_x: f32 = ((pf as f32) * 0.016).sin() * 58.0;
            state.boss_target = Vec2::new(drift_x, 144.0);

            let rosette_period: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 22,
            };
            if pf >= 12 && pf % rosette_period == 0 {
                let wave = pf / rosette_period;
                let petals: [BulletKind; 7] = [
                    BulletKind::RiceRed,
                    BulletKind::RiceGold,
                    BulletKind::RiceGreen,
                    BulletKind::RiceCyan,
                    BulletKind::RiceBlue,
                    BulletKind::CardViolet,
                    BulletKind::RiceWhite,
                ];
                let per_lobe: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 3,
                };
                let base_rot = (wave as f32) * 0.31 * if wave % 2 == 0 { 1.0 } else { -1.0 };
                for lobe in 0..7 {
                    let center_a = base_rot + (lobe as f32 / 7.0) * TAU;
                    let kind = petals[lobe];
                    // Radial petal arc of rice bullets with speed gradient forming rounded floral lobes
                    for j in -per_lobe..=per_lobe {
                        let frac = (j as f32) / (per_lobe as f32).max(1.0);
                        let a = center_a + frac * 0.24;
                        let petal_speed = (152.0 - frac.abs() * 34.0) * sp;
                        let pos = boss_pos + Vec2::new(a.cos(), a.sin()) * 26.0;
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            pos,
                            Vec2::new(a.cos(), a.sin()) * petal_speed,
                            TAG_DOMINION_PETAL,
                        );
                    }
                }
                spawn_shockwave(commands, assets, boss_pos, 200.0, 16);
            }

            // Twin iridescent market barrier lasers sweeping inward
            if pf >= 42 && pf % 84 == 0 {
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                for &off in &[-0.38_f32, 0.38] {
                    spawn_laser(
                        commands,
                        assets,
                        boss_pos,
                        aim + off,
                        if off > 0.0 { -0.008 } else { 0.008 },
                        34,
                        560.0,
                        7.0,
                        28,
                        34,
                        14,
                        off > 0.0,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 3 (25% -> 0%): 「弾幕のアジール」 (Asylum of Danmaku — TH18 Finale!)
        // 5 concentric shimmering RAINBOW orb rings (Red->Gold->Green->Blue->Violet)
        // + player-facing multicolored refracted market knives from the 4 Ability Cards!
        // =====================================================================
        _ => {
            let drift_x: f32 = ((pf as f32) * 0.012).sin() * 44.0;
            state.boss_target = Vec2::new(drift_x, 148.0);

            let asylum_period: u32 = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 38,
                Difficulty::Lunatic => 30,
            };
            if pf >= 14 && pf % asylum_period == 0 {
                let wave = pf / asylum_period;
                let rings: [BulletKind; 5] = [
                    BulletKind::OrbRed,
                    BulletKind::OrbYellow,
                    BulletKind::OrbGreen,
                    BulletKind::OrbBlue,
                    BulletKind::OrbViolet,
                ];
                let count: u32 = match state.difficulty {
                    Difficulty::Normal => 24,
                    Difficulty::Hard => 30,
                    Difficulty::Lunatic => 36,
                };
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                let safe_half: f32 = match state.difficulty {
                    Difficulty::Normal => 0.22,
                    Difficulty::Hard => 0.18,
                    Difficulty::Lunatic => 0.15,
                };
                // Fire 3 staggered rainbow rings per volley (cycling through all 5 colors)
                for r in 0..3 {
                    let c_idx = ((wave as usize) + r) % 5;
                    let kind = rings[c_idx];
                    let speed = (96.0 + (r as f32) * 24.0) * sp;
                    let rot = (wave as f32) * 0.19 + (r as f32) * 0.09;
                    let lane_shift = ((r as f32) - 1.0) * 0.16 * if wave % 2 == 0 { 1.0 } else { -1.0 };
                    for i in 0..count {
                        let a = rot + (i as f32 / count as f32) * TAU;
                        // Open a refracted sanctuary lane near the player line
                        if angle_diff(a, aim + lane_shift).abs() < safe_half {
                            continue;
                        }
                        let pos = boss_pos + Vec2::new(a.cos(), a.sin()) * (28.0 + (r as f32) * 10.0);
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            pos,
                            Vec2::new(a.cos(), a.sin()) * speed,
                            TAG_ASYLUM_RING,
                        );
                    }
                }
                spawn_shockwave(commands, assets, boss_pos, 260.0, 22);
            }

            // Refracted multicolored market knives launched through the sanctuary cone (matching 06_asylum.png!)
            let refract_period: u32 = match state.difficulty {
                Difficulty::Normal => 30,
                Difficulty::Hard => 24,
                Difficulty::Lunatic => 18,
            };
            if pf >= 26 && pf % refract_period == 0 {
                let wave = pf / refract_period;
                let k = (wave % 4) as usize;
                let fang = (k as f32 / 4.0) * TAU + FRAC_PI_4 + state.clock_angle_min;
                let fpos = boss_pos + Vec2::new(fang.cos(), fang.sin()) * 90.0;
                let aim = (player_pos - fpos).y.atan2((player_pos - fpos).x);
                let knives: [BulletKind; 3] = [
                    BulletKind::KnifeRed,
                    BulletKind::KnifeGreen,
                    BulletKind::KnifeBlue,
                ];
                for j in -1_i32..=1 {
                    let a = aim + (j as f32) * 0.14;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        knives[(j + 1) as usize],
                        fpos,
                        Vec2::new(a.cos(), a.sin()) * (162.0 * sp),
                        0,
                    );
                }
            }
        }
    }

    // ---- Custom per-frame Rainbow Marketplace motion for tagged bullets ----
    for (_, _, mut b, _) in e_bullets.iter_mut() {
        match b.tag {
            TAG_OFFERING_CARD => {
                // Smooth curving horseshoe flow for Offering to the Ownerless
                if b.age >= 10 && b.age <= 48 {
                    b.vel *= 1.004;
                }
            }
            TAG_RAINBOW_PINWHEEL => {
                // Crisp logarithmic-spiral curl creating the iconic Rainbow Ring of People arcs
                if b.age <= 58 {
                    let curl: f32 = 0.0092_f32;
                    let (s, c) = curl.sin_cos();
                    let v = b.vel;
                    b.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            TAG_DOMINION_PETAL => {
                // Brief bloom deceleration, then graceful outward expansion
                if b.age >= 10 && b.age <= 22 {
                    b.vel *= 0.965;
                } else if b.age >= 24 && b.age <= 46 {
                    b.vel *= 1.032;
                }
            }
            TAG_ASYLUM_RING => {
                // Gentle iridescent swirl on the 5 concentric Asylum of Danmaku rings
                if b.age <= 62 {
                    let curl: f32 = 0.0045_f32 * if (pf / 90) % 2 == 0 { 1.0 } else { -1.0 };
                    let (s, c) = curl.sin_cos();
                    let v = b.vel;
                    b.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            _ => {}
        }
    }
}
