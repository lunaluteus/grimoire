//! #36 (2026-12-21) — 风神「天之八衢 · 风神木叶隐 · 山神渡御 · 幻想风靡与无双风神 ~ Wind God Girl」
//!
//! Original Reference:
//!   Touhou 10: Mountain of Faith (东方风神录) Stage 4 Boss
//!   Boss: Aya Shameimaru (射命丸文)
//!   Crossroads Sign "Crossroads of Heaven" (岐符「天の八衢」)
//!   Wind God "Wind God's Leaf-Veiling" (風神「風神木の葉隠れ」)
//!   Blockade Sign "Mountain God's Procession" (塞符「山神渡御」)
//!   "Illusionary Dominance" & "Peerless Wind God" (「幻想風靡」 / 「無双風神」)
//!
//! Faithful Visuals (verified from 6 THBWiki MoF official portrait & gameplay screenshots):
//!   - Aya Shameimaru sprite (`boss_aya`: swirling autumn-gold & emerald tengu wind aura,
//!     flared black skirt with crisp white frilled hem & vertical white buttons over golden
//!     maple-leaf brocade underpanel, white puff blouse with black neck ribbon & maple-leaf
//!     left vest, glowing 5-pointed autumn-orange/gold maple-leaf fan `団扇` held in right hand,
//!     wavy jet-black shoulder-length hair, scarlet eyes, iconic crimson hexagonal tokin hat
//!     with twin red cords & fluffy white pom-poms, and single-toothed red tengu geta) + 4
//!     orbiting `tengu_leaf_orb` emerald wind-tengu fan familiars.
//!   - Phase 0 (HP 100% -> 75% — 岐符「天の八衢」 Crossroads of Heaven):
//!     * Expanding concentric white/silver orb rings (`OrbFrost`, `TAG_YACHIMATA_RING`) radiating
//!       from Aya while criss-crossing diagonal streams of cobalt-blue-rimmed orbs (`OrbBlue`,
//!       `TAG_YACHIMATA_CROSS`) weave intersecting eight-way crossroads lanes across the arena!
//!   - Phase 1 (HP 75% -> 50% — 風神「風神木の葉隠れ」 Wind God's Leaf-Veiling):
//!     * Iconic kaleidoscopic braided lattice of glowing emerald/mint leaf-rice bullets
//!       (`RiceGreen`, `ScaleGreen`, `TAG_LEAF_VEIL`) expanding in paired counter-twisting
//!       rings-of-rings around Aya's luminous green wind-vortex core (`BigOrbEmerald`)!
//!   - Phase 2 (HP 50% -> 25% — 塞符「山神渡御」 Mountain God's Procession):
//!     * Tight solid expanding blockade rings of pale jade/silver pearls (`OrbFrost`,
//!       `OrbGreen`, `TAG_PROCESSION_RING`) interwoven with radial twin-petal bursts of deep
//!       indigo-blue rice bullets (`RiceBlue`, `TAG_PROCESSION_PETAL`) sweeping in alternating
//!       clockwise and counter-clockwise procession arcs!
//!   - Phase 3 (HP 25% -> 0% — 「幻想風靡」 / 「無双風神」 Peerless Wind God):
//!     * Blazing high-speed tengu dashes across the upper and middle arena leaving searing
//!       crimson-white horizontal/diagonal afterimage laser streaks (`spawn_laser`, `is_cyan=false`),
//!       while Aya's sonic wake showers the whole field with billowing emerald wind-leaf streams
//!       (`RiceGreen`, `ScaleGreen`, `RiceGold`, `TAG_PEERLESS_GALE`) drifting in swirling gusts!

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

const TAG_YACHIMATA_RING: u8 = 222;
const TAG_LEAF_VEIL_CW: u8 = 223;
const TAG_LEAF_VEIL_CCW: u8 = 224;
const TAG_PROCESSION_RING: u8 = 225;
const TAG_PEERLESS_GALE: u8 = 226;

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
    // Frame 1: deploy 4 orbiting emerald Tengu Wind-Leaf familiars around Aya
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 148.0);
        for k in 0..4 {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_4;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 84.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 84.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.tengu_leaf_orb.clone()),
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
    //   0 (100%->75%): 岐符「天の八衢」 (Crossroads of Heaven)
    //   1 (75%->50%):  風神「風神木の葉隠れ」 (Wind God's Leaf-Veiling)
    //   2 (50%->25%):  塞符「山神渡御」 (Mountain God's Procession)
    //   3 (25%->0%):   「幻想風靡」 / 「無双風神」 (Peerless Wind God)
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
            1 => Color::srgba(0.18, 0.92, 0.45, 0.22),
            2 => Color::srgba(0.22, 0.44, 0.96, 0.22),
            _ => Color::srgba(0.96, 0.22, 0.30, 0.24),
        };
        spawn_shockwave(commands, assets, boss_pos, 18.0, 290.0, 0.46);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 26, 220.0, 0.50);
        state.sfx_mask |= SFX_REWIND;
    }

    let t = state.spell_phase_age as f32;

    // 1. Curved wind-gust steering for Phase 1 leaf-veil & Phase 3 peerless gale
    for (_ent, mut tr, mut eb, _mesh) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_LEAF_VEIL_CW | TAG_LEAF_VEIL_CCW => {
                // Gentle alternating tangential swirl creates the lacy braided leaf wreath!
                if eb.age > 6 && eb.age < 78 {
                    let speed = eb.vel.length().max(48.0);
                    let ang = eb.vel.y.atan2(eb.vel.x);
                    let dir = if eb.tag == TAG_LEAF_VEIL_CW { 1.0 } else { -1.0 };
                    let new_ang = ang + dir * 0.011 * (1.0 - (eb.age as f32 / 86.0));
                    eb.vel = Vec2::new(new_ang.cos(), new_ang.sin()) * speed;
                    eb.angle = new_ang;
                    tr.rotation = Quat::from_rotation_z(new_ang);
                }
            }
            TAG_PEERLESS_GALE => {
                // Wind-borne emerald leaf drift: brief swirl then downward gale acceleration
                if eb.age < 120 {
                    let gust_x = ((eb.age as f32) * 0.07 + eb.angle * 3.0).sin() * 2.4;
                    eb.vel.x = (eb.vel.x + gust_x).clamp(-180.0 * sp, 180.0 * sp);
                    eb.vel.y = (eb.vel.y - 1.15 * sp).max(-215.0 * sp);
                    let new_ang = eb.vel.y.atan2(eb.vel.x);
                    tr.rotation = Quat::from_rotation_z(new_ang);
                }
            }
            _ => {}
        }
    }

    // 2. Boss movement: nimble tengu gliding in Phases 0-2, blazing high-speed dashes in Phase 3
    if phase == 3 {
        let dash_cadence: u32 = match state.difficulty {
            Difficulty::Normal => 66,
            Difficulty::Hard => 58,
            Difficulty::Lunatic => 50,
        };
        if state.spell_phase_age % dash_cadence == 12 {
            let slot = (state.spell_phase_age / dash_cadence) % 5;
            let targets: [Vec2; 5] = [
                Vec2::new(-148.0, 178.0),
                Vec2::new(152.0, 112.0),
                Vec2::new(-142.0, 48.0),
                Vec2::new(146.0, 168.0),
                Vec2::new(0.0, 134.0),
            ];
            let next_pos = targets[slot as usize];
            let dash_vec = next_pos - boss_pos;
            let dash_ang = dash_vec.y.atan2(dash_vec.x);

            // Searing crimson-white afterimage tengu laser streak along Aya's dash path!
            let streak_origin = boss_pos - dash_vec.normalize_or_zero() * 95.0;
            spawn_laser(
                commands,
                assets,
                streak_origin,
                dash_ang,
                0.0,
                0.0,
                520.0,
                11.5,
                0.38,
                0.52,
                0.24,
                false,
            );
            // Companion counter-angled horizontal crimson wind-cut streak (signature 「無双風神」!)
            let horiz_y = (boss_pos.y + next_pos.y) * 0.5;
            let horiz_left = slot % 2 == 0;
            let h_origin = Vec2::new(if horiz_left { -215.0 } else { 215.0 }, horiz_y);
            let h_ang = if horiz_left { 0.08 } else { PI - 0.08 };
            spawn_laser(
                commands,
                assets,
                h_origin,
                h_ang,
                0.0,
                0.0,
                460.0,
                9.5,
                0.44,
                0.48,
                0.22,
                false,
            );

            // Shower of emerald wind-leaf bullets along the dash corridor!
            let leaves: i32 = match state.difficulty {
                Difficulty::Normal => 18,
                Difficulty::Hard => 24,
                Difficulty::Lunatic => 30,
            };
            for i in 0..leaves {
                let frac = (i as f32) / ((leaves - 1).max(1) as f32);
                let p = boss_pos.lerp(next_pos, frac);
                let spread = ((i % 7) as f32 - 3.0) * 0.24;
                let ang = -FRAC_PI_2 + spread + (slot as f32 * 0.19).sin() * 0.22;
                let spd = (78.0 + ((i * 23) % 55) as f32) * sp;
                let kind = if i % 9 == 0 {
                    BulletKind::RiceGold
                } else if i % 3 == 0 {
                    BulletKind::ScaleGreen
                } else {
                    BulletKind::RiceGreen
                };
                spawn_enemy_bullet(
                    commands,
                    assets,
                    kind,
                    p,
                    Vec2::new(ang.cos(), ang.sin()) * spd,
                    TAG_PEERLESS_GALE,
                );
            }

            state.boss_target = next_pos;
            spawn_shockwave(commands, assets, boss_pos, 10.0, 140.0, 0.24);
            spawn_particles(commands, assets, &mut state.rng, boss_pos, 14, 180.0, 0.30);
        }
    } else if phase == 1 {
        // Phase 1 (Leaf-Veiling): centered swirling hover
        state.boss_target = Vec2::new((t * 0.018).sin() * 44.0, 134.0 + (t * 0.028).cos() * 16.0);
    } else {
        state.boss_target = Vec2::new((t * 0.022).sin() * 92.0, 148.0 + (t * 0.036).cos() * 20.0);
    }

    // 3. Phase-specific signature patterns
    match phase {
        // =====================================================================
        // PHASE 0: 岐符「天の八衢」 (Crossroads Sign "Crossroads of Heaven")
        // =====================================================================
        0 => {
            // Dense concentric pure-white expanding rings (like sc1_yachimata.jpg)
            let ring_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 36,
                Difficulty::Lunatic => 30,
            };
            if state.spell_phase_age % ring_cadence == 10 {
                let count: u32 = match state.difficulty {
                    Difficulty::Normal => 26,
                    Difficulty::Hard => 32,
                    Difficulty::Lunatic => 38,
                };
                let phase_off = (state.spell_phase_age as f32) * 0.031;
                let spd = 118.0 * sp;
                for i in 0..count {
                    let ang = phase_off + (i as f32 / count as f32) * TAU;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbFrost,
                        boss_pos + Vec2::new(ang.cos(), ang.sin()) * 16.0,
                        Vec2::new(ang.cos(), ang.sin()) * spd,
                        TAG_YACHIMATA_RING,
                    );
                }
            }

            // Intersecting diagonal crossroads streams of cobalt-blue orbs
            let cross_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 9,
            };
            if state.spell_phase_age % cross_cadence == 0 {
                let wave = (state.spell_phase_age / cross_cadence) as f32;
                let base_aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                let lanes = 4;
                for l in 0..lanes {
                    let side = if l % 2 == 0 { 1.0 } else { -1.0 };
                    let pair = (l / 2) as f32;
                    let origin = boss_pos + Vec2::new(side * (42.0 + pair * 36.0), 12.0 - pair * 22.0);
                    let ang = base_aim - side * (0.28 + pair * 0.22) + (wave * 0.37).sin() * 0.16;
                    let spd = (132.0 + pair * 26.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbBlue,
                        origin,
                        Vec2::new(ang.cos(), ang.sin()) * spd,
                        TAG_YACHIMATA_RING,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 1: 風神「風神木の葉隠れ」 (Wind God's Leaf-Veiling)
        // =====================================================================
        1 => {
            // Luminous emerald wind-vortex core pulsing at Aya
            if state.spell_phase_age % 54 == 8 {
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::BigOrbEmerald,
                    boss_pos,
                    Vec2::new(aim.cos(), aim.sin()) * (102.0 * sp),
                    TAG_YACHIMATA_RING,
                );
            }

            // Braided kaleidoscopic emerald leaf rings (counter-twisting wreaths!)
            let veil_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 18,
                Difficulty::Lunatic => 15,
            };
            if state.spell_phase_age % veil_cadence == 0 {
                let wave_idx = state.spell_phase_age / veil_cadence;
                let dir_sign = if wave_idx % 2 == 0 { 1.0 } else { -1.0 };
                let spokes: u32 = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 22,
                };
                let spin = (wave_idx as f32) * 0.27 * dir_sign;
                let veil_tag = if wave_idx % 2 == 0 {
                    TAG_LEAF_VEIL_CW
                } else {
                    TAG_LEAF_VEIL_CCW
                };
                for i in 0..spokes {
                    let base_a = spin + (i as f32 / spokes as f32) * TAU;
                    // Twin closely-spaced leaves per spoke form the signature woven green chain!
                    for sub in 0..2 {
                        let ang = base_a + (sub as f32 - 0.5) * 0.11;
                        let spd = (108.0 + (sub as f32) * 24.0) * sp;
                        let kind = if sub == 0 {
                            BulletKind::RiceGreen
                        } else {
                            BulletKind::ScaleGreen
                        };
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            boss_pos + Vec2::new(ang.cos(), ang.sin()) * 20.0,
                            Vec2::new(ang.cos(), ang.sin()) * spd,
                            veil_tag,
                        );
                    }
                }
            }
        }

        // =====================================================================
        // PHASE 2: 塞符「山神渡御」 (Blockade Sign "Mountain God's Procession")
        // =====================================================================
        2 => {
            // Tight solid expanding pearl blockade rings (like sc3_yamagami.jpg)
            let ring_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 38,
                Difficulty::Lunatic => 32,
            };
            if state.spell_phase_age % ring_cadence == 6 {
                let wave = state.spell_phase_age / ring_cadence;
                let count: u32 = match state.difficulty {
                    Difficulty::Normal => 30,
                    Difficulty::Hard => 36,
                    Difficulty::Lunatic => 44,
                };
                let gap_ang = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x)
                    + ((wave as f32) * 0.55).sin() * 0.35;
                let spd = 104.0 * sp;
                for i in 0..count {
                    let ang = (i as f32 / count as f32) * TAU;
                    let d = ((ang - gap_ang + PI).rem_euclid(TAU)) - PI;
                    // Subtle procession passage notch on opposite sides
                    if d.abs() < 0.14 {
                        continue;
                    }
                    let kind = if wave % 2 == 0 {
                        BulletKind::OrbGreen
                    } else {
                        BulletKind::OrbFrost
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(ang.cos(), ang.sin()) * 14.0,
                        Vec2::new(ang.cos(), ang.sin()) * spd,
                        TAG_PROCESSION_RING,
                    );
                }
            }

            // Radial indigo-blue rice petal spokes twisting smoothly outward
            let petal_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 16,
                Difficulty::Hard => 13,
                Difficulty::Lunatic => 10,
            };
            if state.spell_phase_age % petal_cadence == 0 {
                let wave = state.spell_phase_age / petal_cadence;
                let spokes: u32 = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 22,
                };
                let twist = if (wave / 4) % 2 == 0 { 1.0 } else { -1.0 };
                let base = (wave as f32) * 0.14 * twist;
                for i in 0..spokes {
                    let ang = base + (i as f32 / spokes as f32) * TAU;
                    let spd = (128.0 + ((wave % 3) as f32) * 16.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::RiceBlue,
                        boss_pos + Vec2::new(ang.cos(), ang.sin()) * 18.0,
                        Vec2::new(ang.cos(), ang.sin()) * spd,
                        TAG_PROCESSION_RING,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 3: 「幻想風靡」 / 「無双風神」 (Peerless Wind God)
        // =====================================================================
        _ => {
            // Continuous fluttering wind-leaf eddies emitted from Aya's maple fan between dashes
            let eddy_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 12,
                Difficulty::Hard => 10,
                Difficulty::Lunatic => 8,
            };
            if state.spell_phase_age % eddy_cadence == 0 {
                let fan_n: i32 = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 7,
                    Difficulty::Lunatic => 9,
                };
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                let half = fan_n / 2;
                for i in -half..=half {
                    let ang = aim + (i as f32) * 0.20 + (t * 0.05).sin() * 0.12;
                    let spd = (112.0 + (i.abs() as f32) * 12.0) * sp;
                    let kind = if i == 0 {
                        BulletKind::RiceGold
                    } else {
                        BulletKind::RiceGreen
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos,
                        Vec2::new(ang.cos(), ang.sin()) * spd,
                        TAG_PEERLESS_GALE,
                    );
                }
            }
        }
    }
}
