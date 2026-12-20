//! #30 (2026-12-20) — 绯想「要石浮游炮 · 天地开辟之挤压 · 天启气象之剑 · 全人类之绯想天 ~ Scarlet Weather Rhapsody」
//!
//! Original Reference:
//!   Touhou 10.5: Scarlet Weather Rhapsody (东方绯想天) Final Boss — Tenshi Hinanawi (比那名居天子)
//!   Keystone "Kaname Funnel" (要石「カナメファンネル」 — DS / AoCF)
//!   Keystone "World Creation Press" (要石「天地開闢プレス」 — SWR)
//!   Aura Sign "Sword of Divine Weather" (気符「天啓気象の剣」 — SWR)
//!   "Scarlet Weather Rhapsody of All Humankind" (「全人類の緋想天」 — SWR Final Spell)
//!
//! Faithful TH10.5 / DS Visuals (verified from 7 THBWiki official portraits & spell screenshots):
//!   - Tenshi Hinanawi sprite (`boss_tenshi`: Scarlet Weather halo, flowing cerulean-cobalt wavy hair,
//!     sky-blue back waist bow, royal blue flaring skirt, crisp white apron with black wave-scroll
//!     calligraphy & pleated 7-color rainbow ribbon sash, white puff-sleeve blouse with charcoal-gold
//!     cuffs, charcoal button placket & crimson neck bow, blazing golden-scarlet Sword of Hisou
//!     with crimson tassel, and charcoal boater hat topped with twin pink-coral peaches & emerald leaves)
//!     + 4 orbiting faceted granite Keystone Funnels (`keystone_orb`).
//!   - Phase 1 (HP 100% -> 75% — 要石「カナメファンネル」):
//!     * Recreates the exact Double Spoiler screenshot: alternating radial streams of glowing crimson
//!       (`OrbRed`, `BigOrbRed`) and electric cobalt (`OrbBlue`, `OrbCyan`) orbs erupting from Tenshi's
//!       crimson aura AND from the 4 orbiting Keystone Funnels, weaving an intersecting red/blue lattice!
//!   - Phase 2 (HP 75% -> 50% — 要石「天地開闢プレス」):
//!     * Twin heavy vertical/diagonal Scarlet Weather seismic press beams (`spawn_laser`, `is_cyan = false`)
//!       slam downward from Heaven, shattering on impact into rising granite-and-gold boulder fragments
//!       (`ScaleOrange`, `CardGold`, `BigOrbRed`, `OrbYellow`, tag 241) plus horizontal fault-line rifts!
//!   - Phase 3 (HP 50% -> 25% — 気符「天啓気象の剣」):
//!     * Cycles through four distinct SWR Weather Temperaments every 150 frames (~2.5s):
//!       0) 快晴 Clear Sky (white-cyan radiant sword slash fans + cyan sunlight lasers),
//!       1) 霧雨 Tempest Drizzle (wind-curved emerald-cobalt raindrop curtains, tag 242),
//!       2) 花曇 Cloudy Blossom (magenta-violet swirling petal rosettes),
//!       3) 極光 Aurora (prismatic 6-color starlight rings from the Sword of Hisou).
//!   - Phase 4 (HP 25% -> 0% — 「全人類の緋想天」):
//!     * Monumental finale matching `spell_all_humankind.jpg`: sweeping diagonal crimson-white Scarlet
//!       Weather sky-beams (`spawn_laser`, `is_cyan = false`) lancing down from the heavens across
//!       the arena, interleaved with 7-color rainbow temperament rings (`OrbRed`..`OrbViolet`, tag 244)
//!       spiraling from Tenshi's Sword of Hisou and rising scarlet-gold cloudburst embers (tag 245)!

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState, HALF_H, HALF_W,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const TAG_FUNNEL_LATTICE: u8 = 240;
const TAG_PRESS_BOULDER: u8 = 241;
const TAG_WEATHER_RAIN: u8 = 242;
const TAG_WEATHER_SLASH: u8 = 243;
const TAG_RHAPSODY_RING: u8 = 244;
const TAG_RHAPSODY_EMBER: u8 = 245;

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
    // Frame 1: deploy 4 orbiting Celestial Keystone Funnels (`要石`) around Tenshi
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 148.0);
        for k in 0..4 {
            let ang: f32 = (k as f32) * FRAC_PI_2;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 84.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 84.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.keystone_orb.clone()),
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
    //   0 (100%->75%): 要石「カナメファンネル」 (Keystone "Kaname Funnel")
    //   1 (75%->50%):  要石「天地開闢プレス」 (Keystone "World Creation Press")
    //   2 (50%->25%):  気符「天啓気象の剣」   (Aura Sign "Sword of Divine Weather")
    //   3 (25%->0%):   「全人類の緋想天」     (Scarlet Weather Rhapsody of All Humankind)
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
            1 => Color::srgba(0.92, 0.52, 0.20, 0.22),
            2 => Color::srgba(0.32, 0.78, 0.98, 0.22),
            _ => Color::srgba(0.98, 0.22, 0.34, 0.26),
        };
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 340.0, 28);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 36, 230.0, 28);
        for (ent, _, _, _) in e_bullets.iter() {
            commands.entity(ent).despawn();
        }
    }

    state.clock_angle_min += 0.022;
    let pf = state.spell_phase_age;

    match phase {
        // =====================================================================
        // PHASE 1: 要石「カナメファンネル」 (Keystone "Kaname Funnel")
        // =====================================================================
        0 => {
            let sway_x: f32 = (pf as f32 * 0.014).sin() * 54.0;
            state.boss_target = Vec2::new(sway_x, 146.0);

            // 1. Central alternating crimson & cobalt radial spoke streams (exact DS Kaname Funnel!)
            let ray_period: u32 = match state.difficulty {
                Difficulty::Normal => 12,
                Difficulty::Hard => 10,
                Difficulty::Lunatic => 8,
            };
            if pf >= 12 && pf % ray_period == 0 {
                let step_i = (pf / ray_period) as usize;
                let n_spokes: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 14,
                    Difficulty::Lunatic => 16,
                };
                let rot: f32 = (step_i as f32) * 0.055;
                for k in 0..n_spokes {
                    let a: f32 = (k as f32 / n_spokes as f32) * TAU + rot;
                    let is_red = k % 2 == 0;
                    let kind = if is_red {
                        if step_i % 4 == 0 {
                            BulletKind::BigOrbRed
                        } else {
                            BulletKind::OrbRed
                        }
                    } else if step_i % 3 == 0 {
                        BulletKind::OrbCyan
                    } else {
                        BulletKind::OrbBlue
                    };
                    let spd = (if is_red { 126.0 } else { 114.0 }) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_FUNNEL_LATTICE);
                }
            }

            // 2. Orbiting 4 Keystone Funnels fire crisscrossing scarlet & azure volley bursts
            let funnel_period: u32 = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 38,
                Difficulty::Lunatic => 32,
            };
            if pf >= 32 && pf % funnel_period == 16 {
                let wave = (pf / funnel_period) as usize;
                let n_fan: i32 = match state.difficulty {
                    Difficulty::Normal => 3,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 5,
                };
                let half = n_fan / 2;
                for f_idx in 0..4 {
                    let fam_ang = (f_idx as f32) * FRAC_PI_2 + state.clock_angle_min;
                    let f_pos = boss_pos + Vec2::new(fam_ang.cos(), fam_ang.sin()) * 84.0;
                    let aim = (player_pos - f_pos).y.atan2((player_pos - f_pos).x);
                    let use_red = (f_idx + wave) % 2 == 0;
                    let kind = if use_red { BulletKind::OrbRed } else { BulletKind::OrbBlue };
                    for j in -half..=half {
                        let a = aim + (j as f32) * 0.24;
                        let vel = Vec2::new(a.cos(), a.sin()) * (108.0 * sp);
                        spawn_enemy_bullet(commands, assets, kind, f_pos, vel, TAG_FUNNEL_LATTICE);
                    }
                }
                spawn_shockwave(commands, assets, boss_pos, 180.0, 18);
            }
        }

        // =====================================================================
        // PHASE 2: 要石「天地開闢プレス」 (Keystone "World Creation Press")
        // =====================================================================
        1 => {
            let sway_x: f32 = (pf as f32 * 0.017).sin() * 68.0;
            state.boss_target = Vec2::new(sway_x, 162.0);

            // 1. Massive vertical/angled Keystone Press sky-pillars slamming downward
            let press_period: u32 = match state.difficulty {
                Difficulty::Normal => 96,
                Difficulty::Hard => 80,
                Difficulty::Lunatic => 66,
            };
            if pf >= 24 && pf % press_period == 24 {
                let wave = (pf / press_period) as usize;
                let focus_x = player_pos.x.clamp(-HALF_W + 76.0, HALF_W - 76.0);
                // Twin flanking giant crimson Keystone press beams framing an escapable center lane
                let lane_half: f32 = match state.difficulty {
                    Difficulty::Normal => 58.0,
                    Difficulty::Hard => 50.0,
                    Difficulty::Lunatic => 44.0,
                };
                for &side in &[-1.0_f32, 1.0_f32] {
                    let bx = (focus_x + side * lane_half).clamp(-HALF_W + 24.0, HALF_W - 24.0);
                    let origin = Vec2::new(bx, HALF_H + 8.0);
                    let tilt = -side * 0.045;
                    spawn_laser(
                        commands,
                        assets,
                        origin,
                        -FRAC_PI_2 + tilt,
                        0.0,
                        0,
                        660.0,
                        6.8,
                        42,
                        36,
                        16,
                        false,
                    );
                }

                // Shattered mountain-granite shockwave erupting from the Keystone impact zone!
                let impact_y = -HALF_H + 54.0 + ((wave % 3) as f32) * 32.0;
                let impact_pos = Vec2::new(focus_x, impact_y.min(player_pos.y - 84.0).max(-HALF_H + 28.0));
                let n_rocks: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                for k in 0..n_rocks {
                    let frac = (k as f32 + 0.5) / n_rocks as f32;
                    let a = 0.14 + frac * (PI - 0.28); // spray upward in a fountain arc
                    let kind = match k % 4 {
                        0 => BulletKind::ScaleOrange,
                        1 => BulletKind::CardGold,
                        2 => BulletKind::OrbYellow,
                        _ => BulletKind::ScaleRed,
                    };
                    let speed = (105.0 + (k % 3) as f32 * 24.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * speed;
                    spawn_enemy_bullet(commands, assets, kind, impact_pos, vel, TAG_PRESS_BOULDER);
                }
                spawn_shockwave(commands, assets, impact_pos, 240.0, 24);
                state.screen_shake = 6.5;
            }

            // 2. Seismic fault-line pressure ripples from Tenshi's Keystones
            let rift_period: u32 = match state.difficulty {
                Difficulty::Normal => 26,
                Difficulty::Hard => 21,
                Difficulty::Lunatic => 17,
            };
            if pf >= 14 && pf % rift_period == 0 {
                let wave = (pf / rift_period) as usize;
                let n_rift: usize = match state.difficulty {
                    Difficulty::Normal => 10,
                    Difficulty::Hard => 14,
                    Difficulty::Lunatic => 16,
                };
                let rot = (wave as f32) * 0.23;
                for k in 0..n_rift {
                    let a = (k as f32 / n_rift as f32) * TAU + rot;
                    let kind = if k % 3 == 0 {
                        BulletKind::BigOrbRed
                    } else if k % 2 == 0 {
                        BulletKind::PillRed
                    } else {
                        BulletKind::RiceGold
                    };
                    let vel = Vec2::new(a.cos(), a.sin()) * ((96.0 + (k % 2) as f32 * 24.0) * sp);
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
            }
        }

        // =====================================================================
        // PHASE 3: 気符「天啓気象の剣」 (Aura Sign "Sword of Divine Weather")
        // =====================================================================
        2 => {
            let sway_x: f32 = (pf as f32 * 0.018).sin() * 72.0;
            let sway_y: f32 = 148.0 + (pf as f32 * 0.025).cos() * 18.0;
            state.boss_target = Vec2::new(sway_x, sway_y);

            // Cycle 4 iconic SWR Weather Temperaments every 150 frames (~2.5s)!
            let weather = (pf / 150) % 4;
            if pf % 150 == 1 {
                state.overlay_tint = match weather {
                    0 => Color::srgba(0.35, 0.85, 1.00, 0.20), // 快晴 Clear Sky
                    1 => Color::srgba(0.18, 0.72, 0.62, 0.20), // 霧雨 Tempest Drizzle
                    2 => Color::srgba(0.95, 0.35, 0.78, 0.22), // 花曇 Cloudy Blossom
                    _ => Color::srgba(0.55, 0.40, 0.98, 0.22), // 極光 Aurora
                };
                spawn_shockwave(commands, assets, boss_pos, 220.0, 20);
            }

            match weather {
                // Weather 0 — 快晴 (Clear Sky): radiant white-cyan Hisou slashes + sunlight rays!
                0 => {
                    if pf % 48 == 16 {
                        let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                        for &off in &[-0.36_f32, 0.0, 0.36] {
                            spawn_laser(
                                commands,
                                assets,
                                boss_pos,
                                aim + off,
                                0.0018 * off.signum(),
                                36,
                                560.0,
                                3.8,
                                36,
                                30,
                                14,
                                true,
                            );
                        }
                    }
                    let slash_p: u32 = match state.difficulty {
                        Difficulty::Normal => 18,
                        Difficulty::Hard => 14,
                        Difficulty::Lunatic => 11,
                    };
                    if pf % slash_p == 6 {
                        let n_fan: usize = match state.difficulty {
                            Difficulty::Normal => 12,
                            Difficulty::Hard => 16,
                            Difficulty::Lunatic => 20,
                        };
                        let rot = (pf as f32) * 0.032;
                        for k in 0..n_fan {
                            let a = (k as f32 / n_fan as f32) * TAU + rot;
                            let kind = match k % 3 {
                                0 => BulletKind::RiceCyan,
                                1 => BulletKind::CardWhite,
                                _ => BulletKind::PillBlue,
                            };
                            let vel = Vec2::new(a.cos(), a.sin()) * (132.0 * sp);
                            spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_WEATHER_SLASH);
                        }
                    }
                }

                // Weather 1 — 霧雨 (Tempest Drizzle): curving diagonal emerald-blue storm curtain
                1 => {
                    let rain_p: u32 = match state.difficulty {
                        Difficulty::Normal => 14,
                        Difficulty::Hard => 11,
                        Difficulty::Lunatic => 9,
                    };
                    if pf % rain_p == 4 {
                        let n_drops: usize = match state.difficulty {
                            Difficulty::Normal => 7,
                            Difficulty::Hard => 9,
                            Difficulty::Lunatic => 11,
                        };
                        let step_f = (pf as f32) * 0.05;
                        for k in 0..n_drops {
                            let frac = (k as f32 + 0.5) / n_drops as f32;
                            let sx = -HALF_W + 24.0 + frac * (2.0 * HALF_W - 48.0) + (step_f + k as f32).sin() * 14.0;
                            let origin = Vec2::new(sx.clamp(-HALF_W + 14.0, HALF_W - 14.0), HALF_H - 12.0);
                            let kind = match k % 3 {
                                0 => BulletKind::ScaleBlue,
                                1 => BulletKind::ScaleGreen,
                                _ => BulletKind::RiceBlue,
                            };
                            let vel = Vec2::new(-32.0 * sp, -(122.0 + (k % 3) as f32 * 16.0) * sp);
                            spawn_enemy_bullet(commands, assets, kind, origin, vel, TAG_WEATHER_RAIN);
                        }
                    }
                }

                // Weather 2 — 花曇 (Cloudy Blossom): lush magenta-violet swirling petal rosettes
                2 => {
                    let bloom_p: u32 = match state.difficulty {
                        Difficulty::Normal => 20,
                        Difficulty::Hard => 16,
                        Difficulty::Lunatic => 13,
                    };
                    if pf % bloom_p == 5 {
                        let wave = (pf / bloom_p) as usize;
                        let n_petals: usize = match state.difficulty {
                            Difficulty::Normal => 14,
                            Difficulty::Hard => 18,
                            Difficulty::Lunatic => 22,
                        };
                        let rot = (wave as f32) * 0.27;
                        for k in 0..n_petals {
                            let a = (k as f32 / n_petals as f32) * TAU + rot;
                            let kind = match k % 3 {
                                0 => BulletKind::ButterflyPurple,
                                1 => BulletKind::ScaleMagenta,
                                _ => BulletKind::OrbViolet,
                            };
                            let spd = (94.0 + ((k * 3) % 4) as f32 * 15.0) * sp;
                            let vel = Vec2::new(a.cos(), a.sin()) * spd;
                            spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                        }
                    }
                }

                // Weather 3 — 極光 (Aurora): prismatic 6-color starlight rings from Sword of Hisou
                _ => {
                    let star_p: u32 = match state.difficulty {
                        Difficulty::Normal => 18,
                        Difficulty::Hard => 14,
                        Difficulty::Lunatic => 11,
                    };
                    if pf % star_p == 6 {
                        let wave = (pf / star_p) as usize;
                        let stars: [BulletKind; 6] = [
                            BulletKind::StarRed,
                            BulletKind::StarGold,
                            BulletKind::StarGreen,
                            BulletKind::StarCyan,
                            BulletKind::StarBlue,
                            BulletKind::StarViolet,
                        ];
                        let n_stars: usize = match state.difficulty {
                            Difficulty::Normal => 12,
                            Difficulty::Hard => 18,
                            Difficulty::Lunatic => 24,
                        };
                        let rot = (wave as f32) * 0.19 * if wave % 2 == 0 { 1.0 } else { -1.0 };
                        for k in 0..n_stars {
                            let a = (k as f32 / n_stars as f32) * TAU + rot;
                            let kind = stars[k % stars.len()];
                            let vel = Vec2::new(a.cos(), a.sin()) * (118.0 * sp);
                            spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                        }
                    }
                }
            }
        }

        // =====================================================================
        // PHASE 4: 「全人類の緋想天」 (Scarlet Weather Rhapsody of All Humankind)
        // =====================================================================
        _ => {
            let sway_x: f32 = (pf as f32 * 0.013).sin() * 44.0;
            state.boss_target = Vec2::new(sway_x, 166.0);

            // 1. Diagonal Scarlet Weather sky-beams lancing across the heavens (exact spell_all_humankind.jpg!)
            let sky_period: u32 = match state.difficulty {
                Difficulty::Normal => 94,
                Difficulty::Hard => 78,
                Difficulty::Lunatic => 64,
            };
            if pf >= 24 && pf % sky_period == 24 {
                let wave = (pf / sky_period) as usize;
                let n_beams: usize = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 6,
                };
                let slant_left = wave % 2 == 0;
                for k in 0..n_beams {
                    let frac = (k as f32 + 0.5) / n_beams as f32;
                    let sx = -HALF_W + 34.0 + frac * (2.0 * HALF_W - 68.0);
                    let origin = Vec2::new(sx, HALF_H + 8.0);
                    let ang = if slant_left { -FRAC_PI_2 - 0.34 } else { -FRAC_PI_2 + 0.34 };
                    let sweep = if slant_left { 0.0024 } else { -0.0024 };
                    spawn_laser(commands, assets, origin, ang, sweep, 38, 690.0, 4.0, 44, 34, 16, false);
                }
                spawn_shockwave(commands, assets, boss_pos, 260.0, 24);
            }

            // 2. 7-Color Rainbow Temperament Rings (`虹帯`) spiraling from Tenshi's Sword of Hisou
            let ring_period: u32 = match state.difficulty {
                Difficulty::Normal => 26,
                Difficulty::Hard => 21,
                Difficulty::Lunatic => 17,
            };
            if pf >= 10 && pf % ring_period == 0 {
                let wave = (pf / ring_period) as usize;
                let rainbow: [BulletKind; 7] = [
                    BulletKind::OrbRed,
                    BulletKind::OrbOrange,
                    BulletKind::OrbYellow,
                    BulletKind::OrbGreen,
                    BulletKind::OrbCyan,
                    BulletKind::OrbBlue,
                    BulletKind::OrbViolet,
                ];
                let n_ring: usize = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 21,
                };
                let rot = (wave as f32) * 0.17;
                for k in 0..n_ring {
                    let a = (k as f32 / n_ring as f32) * TAU + rot;
                    let kind = if k % 7 == 0 && wave % 2 == 0 {
                        BulletKind::BigOrbRed
                    } else {
                        rainbow[k % rainbow.len()]
                    };
                    let vel = Vec2::new(a.cos(), a.sin()) * (104.0 * sp);
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_RHAPSODY_RING);
                }
            }

            // 3. Scarlet Weather Ember Cloudburst: shimmering crimson-gold sparks from orbiting Keystones
            let ember_period: u32 = match state.difficulty {
                Difficulty::Normal => 34,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 22,
            };
            if pf >= 18 && pf % ember_period == 12 {
                let wave = (pf / ember_period) as usize;
                let f_idx = wave % 4;
                let fam_ang = (f_idx as f32) * FRAC_PI_2 + state.clock_angle_min;
                let f_pos = boss_pos + Vec2::new(fam_ang.cos(), fam_ang.sin()) * 84.0;
                let n_emb: usize = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                for k in 0..n_emb {
                    let a = (k as f32 / n_emb as f32) * TAU + (wave as f32) * 0.31;
                    let kind = match k % 3 {
                        0 => BulletKind::ScaleRed,
                        1 => BulletKind::StarGold,
                        _ => BulletKind::RiceRed,
                    };
                    let vel = Vec2::new(a.cos(), a.sin()) * (86.0 * sp);
                    spawn_enemy_bullet(commands, assets, kind, f_pos, vel, TAG_RHAPSODY_EMBER);
                }
            }
        }
    }

    // Per-frame bullet kinematics for Tenshi's tagged patterns (tags 240..=245)
    for (_, _, mut eb, _) in e_bullets.iter_mut() {
        if eb.frozen {
            continue;
        }
        match eb.tag {
            // Phase 2 granite boulders decelerate upward under celestial gravity and arc down
            TAG_PRESS_BOULDER => {
                if eb.age <= 95 {
                    eb.vel.y -= 4.2;
                }
            }
            // Phase 3 Tempest Drizzle gently curves sideways in swirling celestial wind
            TAG_WEATHER_RAIN => {
                let gust = ((pf as f32) * 0.045 + (eb.age as f32) * 0.06).sin() * 2.4;
                eb.vel.x = (eb.vel.x + gust).clamp(-135.0, 135.0);
            }
            // Phase 4 Rainbow Temperament Rings exhibit a graceful slow celestial curve
            TAG_RHAPSODY_RING => {
                if eb.age <= 44 {
                    let turn = 0.0085_f32;
                    let (s, c) = turn.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            // Phase 4 Scarlet Embers gently drift downward like glowing scarlet ash
            TAG_RHAPSODY_EMBER => {
                if eb.age <= 80 {
                    eb.vel.y -= 1.35;
                }
            }
            _ => {}
        }
    }
}
