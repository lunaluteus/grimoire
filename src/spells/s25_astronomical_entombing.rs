//! #25 (2026-12-20) — 秘术「天人之系谱 · 阿波罗13 · 天文密葬法 · 蓬莱之药 ~ Astronomical Entombing」
//!
//! Quarter-Century Milestone (#25) — Original Reference:
//!   Touhou 08: Imperishable Night (东方永夜抄) Stage 6A Final Boss — Eirin Yagokoro (八意永琳)
//!   Divine Sign "Genealogy of the Celestials" (神符「天人の系譜」)
//!   Heaven's Curse "Apollo 13" (天呪「アポロ１３」)
//!   Esoterica "Astronomical Entombing" (秘術「天文密葬法」)
//!   Forbidden Elixir "Hourai Elixir" (禁薬「蓬莱の薬」)
//!
//! Faithful IN Stage 6A Visuals (verified from THBWiki Stage 6A official screenshots):
//!   - Full Moon backdrop (`lunatic_moon`) behind Eirin + 4 orbiting crimson-cobalt astronomical
//!     astrolabe seals (`lunar_seal`) + Eirin's silver braid, crimson-cross apothecary cap,
//!     checkered crimson/midnight-navy tunic & skirt, giant celestial bow, and silver-tipped arrow.
//!   - Phase 1 (HP 100% -> 75% — 神符「天人の系譜」):
//!     * Expanding 3-tier triangular constellation web of glowing crimson vertex nodes (`OrbRed`)
//!       linked by crimson-white laser filaments (`spawn_laser`, `is_cyan = false`), paired with
//!       layered concentric semicircular cascades of cobalt-white rice bullets (`RiceBlue`).
//!   - Phase 2 (HP 75% -> 50% — 天呪「アポロ１３」):
//!     * Colossal hollow lunar-orbit rings of dense cobalt `RiceBlue` petals forming around the
//!       eclipsed Moon (`(0, 62)`), counter-phased with outer crimson `RiceRed` wave rings and
//!       aimed arrow bursts as Eirin orbits the lunar perimeter.
//!   - Phase 3 (HP 50% -> 25% — 秘術「天文密葬法」):
//!     * Rotating spiral constellations of luminous emerald-white celestial planet spheres
//!       (`BigOrbEmerald`, ringed in rose-magenta halos) curving across the lunar sky, interlaced
//!       with sapphire & rose-magenta starlight rain (`PillBlue`/`RiceBlue`/`PillRed`/`OrbViolet`)
//!       and symmetrical flanking Omoikane cyan beams (`is_cyan = true`).
//!   - Phase 4 (HP 25% -> 0% — 禁薬「蓬莱の薬」):
//!     * Pulsing crimson alchemical elixir rings (`RiceRed` + `OrbRed`), 5-fold spiraling cobalt
//!       arrowhead streams (`ScaleBlue`), symmetrical cobalt-white flank lasers lancing inward from
//!       the left & right lunar borders, and mid-arena emerald catalyst blooms (`BigOrbEmerald`).

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState, DT, HALF_H, HALF_W,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const TAG_CONSTELLATION_NODE: u8 = 250;
const TAG_APOLLO_BLUE: u8 = 251;
const TAG_APOLLO_RED: u8 = 252;
const TAG_PLANET_ORB: u8 = 253;
const TAG_HOURAI_SCALE: u8 = 254;
const TAG_ELIXIR_BLOOM: u8 = 255;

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
    // Frame 1: deploy 4 orbiting astronomical astrolabe seals around Eirin
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 162.0);
        for k in 0..4 {
            let ang = (k as f32 / 4.0) * TAU + std::f32::consts::FRAC_PI_4;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 66.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 66.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.lunar_seal.clone()),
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
    //   0 (100%->75%): 神符「天人の系譜」 (Genealogy of the Celestials)
    //   1 (75%->50%):  天呪「アポロ１３」 (Apollo 13)
    //   2 (50%->25%):  秘術「天文密葬法」 (Astronomical Entombing)
    //   3 (25%->0%):   禁薬「蓬莱の薬」 (Hourai Elixir)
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
            1 => Color::srgba(0.22, 0.36, 0.96, 0.24),
            2 => Color::srgba(0.28, 0.85, 0.58, 0.24),
            _ => Color::srgba(0.92, 0.20, 0.42, 0.26),
        };
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 330.0, 30);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 30, 220.0, 30);
        for (ent, _, _, _) in e_bullets.iter() {
            commands.entity(ent).despawn();
        }
    }

    // Orbit astronomical astrolabe familiars steadily
    state.clock_angle_min += 0.020;
    let pf = state.spell_phase_age;

    match phase {
        // =====================================================================
        // PHASE 1: 神符「天人の系譜」 (Genealogy of the Celestials)
        // =====================================================================
        0 => {
            let t = pf as f32 * 0.014;
            state.boss_target = Vec2::new(t.sin() * 88.0, 164.0 + (t * 2.0).cos() * 18.0);

            // 1. Triangular constellation laser lattice + crimson star-nodes (01_genealogy.jpg)
            let web_period: u32 = match state.difficulty {
                Difficulty::Normal => 112,
                Difficulty::Hard => 98,
                Difficulty::Lunatic => 86,
            };
            if pf >= 24 && pf % web_period == 24 {
                let wave = (pf / web_period) as f32;
                let cx = (boss_pos.x * 0.45).clamp(-56.0, 56.0);
                let apex = Vec2::new(cx, 148.0);
                let dx = 62.0;
                let dy = 86.0;
                // 3-tier equilateral genealogy tree: 1 -> 2 -> 3 vertices
                let pts = [
                    apex,                                             // 0: apex
                    Vec2::new(cx - dx, apex.y - dy),                  // 1: mid-left
                    Vec2::new(cx + dx, apex.y - dy),                  // 2: mid-right
                    Vec2::new(cx - dx * 2.0, apex.y - dy * 2.0),      // 3: low-left
                    Vec2::new(cx, apex.y - dy * 2.0),                 // 4: low-center
                    Vec2::new(cx + dx * 2.0, apex.y - dy * 2.0),      // 5: low-right
                ];
                // Spawn glowing crimson genealogy nodes that drift downward slowly
                for &p in &pts {
                    if p.x.abs() < HALF_W - 14.0
                        && p.y.abs() < HALF_H - 14.0
                        && p.distance(player_pos) > 74.0
                    {
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            BulletKind::OrbRed,
                            p,
                            Vec2::new(0.0, -46.0 * sp),
                            TAG_CONSTELLATION_NODE,
                        );
                        // Delicate starlight sparks radiating from each vertex
                        let k_sparks: usize = match state.difficulty {
                            Difficulty::Normal => 4,
                            Difficulty::Hard => 5,
                            Difficulty::Lunatic => 6,
                        };
                        for k in 0..k_sparks {
                            let a = (k as f32 / k_sparks as f32) * TAU + wave * 0.35;
                            let v = Vec2::new(a.cos(), a.sin()) * (82.0 * sp);
                            spawn_enemy_bullet(commands, assets, BulletKind::RiceWhite, p, v, 0);
                        }
                    }
                }
                // Connect parent-child edges with crimson-white constellation laser filaments
                let edges: [(usize, usize); 7] = [
                    (0, 1),
                    (0, 2),
                    (1, 2),
                    (1, 3),
                    (1, 4),
                    (2, 4),
                    (2, 5),
                ];
                let sweep = if (pf / web_period) % 2 == 0 { 0.0014 } else { -0.0014 };
                for &(u, v) in &edges {
                    let a = pts[u];
                    let b = pts[v];
                    let mid = (a + b) * 0.5;
                    if mid.distance(player_pos) < 58.0 {
                        continue;
                    }
                    let d = b - a;
                    let ang = d.y.atan2(d.x);
                    let len = d.length();
                    spawn_laser(
                        commands,
                        assets,
                        a,
                        ang,
                        sweep,
                        48,
                        len,
                        2.6,
                        44,
                        50,
                        18,
                        false,
                    );
                }
                spawn_shockwave(commands, assets, apex, 130.0, 20);
            }

            // 2. Layered concentric semicircular cobalt rice cascades (01_genealogy.jpg centerpiece!)
            let fan_period: u32 = match state.difficulty {
                Difficulty::Normal => 34,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 24,
            };
            if pf >= 14 && pf % fan_period == 14 {
                let n_arc: usize = match state.difficulty {
                    Difficulty::Normal => 11,
                    Difficulty::Hard => 14,
                    Difficulty::Lunatic => 17,
                };
                let spread = 1.24;
                let base_aim = -FRAC_PI_2 + ((pf as f32 * 0.03).sin() * 0.14);
                for tier in 0..2 {
                    let spd = (108.0 + tier as f32 * 38.0) * sp;
                    for i in 0..n_arc {
                        let frac = if n_arc > 1 {
                            (i as f32) / ((n_arc - 1) as f32) - 0.5
                        } else {
                            0.0
                        };
                        let ang = base_aim + frac * spread * 2.0;
                        let vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                        spawn_enemy_bullet(commands, assets, BulletKind::RiceBlue, boss_pos, vel, 0);
                    }
                }
            }

            // 3. Periodic crimson bubble accents from flanking astrolabe positions
            if pf >= 50 && pf % 78 == 50 {
                let to_p = (player_pos - boss_pos).normalize_or_zero();
                let aim = to_p.y.atan2(to_p.x);
                for s in [-1.0_f32, 1.0_f32] {
                    let origin = boss_pos + Vec2::new(s * 54.0, -8.0);
                    for j in -1..=1 {
                        let a = aim + j as f32 * 0.22;
                        let vel = Vec2::new(a.cos(), a.sin()) * (126.0 * sp);
                        spawn_enemy_bullet(commands, assets, BulletKind::OrbRed, origin, vel, 0);
                    }
                }
            }
        }

        // =====================================================================
        // PHASE 2: 天呪「アポロ１３」 (Heaven's Curse "Apollo 13")
        // =====================================================================
        1 => {
            // Eirin glides around the dark eclipsed Full Moon center (0, 62)
            let moon_c = Vec2::new(0.0, 62.0);
            let orb_ang = pf as f32 * 0.017 + 0.5;
            state.boss_target = moon_c + Vec2::new(orb_ang.cos() * 76.0, orb_ang.sin() * 64.0 + 36.0);

            let apollo_period: u32 = match state.difficulty {
                Difficulty::Normal => 78,
                Difficulty::Hard => 68,
                Difficulty::Lunatic => 58,
            };

            // 1. Hollow cobalt lunar-orbit ring forming around the eclipsed Moon (02_apollo13.jpg!)
            if pf >= 18 && pf % apollo_period == 18 {
                let wave = (pf / apollo_period) as f32;
                let n_blue: usize = match state.difficulty {
                    Difficulty::Normal => 26,
                    Difficulty::Hard => 32,
                    Difficulty::Lunatic => 38,
                };
                let ring_r = 90.0;
                for i in 0..n_blue {
                    let a = (i as f32 / n_blue as f32) * TAU + wave * 0.19;
                    let pos = moon_c + Vec2::new(a.cos(), a.sin()) * ring_r;
                    if pos.distance(player_pos) < 76.0 {
                        continue;
                    }
                    // Initial slow orbital drift; accelerates into curved lunar arcs at age 24
                    let tang = a + 0.62;
                    let vel = Vec2::new(tang.cos(), tang.sin()) * (38.0 * sp);
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::RiceBlue,
                        pos,
                        vel,
                        TAG_APOLLO_BLUE,
                    );
                }
                spawn_shockwave(commands, assets, moon_c, 195.0, 24);
            }

            // 2. Counter-phase outer crimson lunar seal wave (02_apollo13.jpg lower crimson ring!)
            let half_p = apollo_period / 2;
            if pf >= 18 + half_p && pf % apollo_period == (18 + half_p) % apollo_period {
                let wave = (pf / apollo_period) as f32;
                let n_red: usize = match state.difficulty {
                    Difficulty::Normal => 22,
                    Difficulty::Hard => 28,
                    Difficulty::Lunatic => 34,
                };
                let ring_r = 136.0;
                for i in 0..n_red {
                    let a = (i as f32 / n_red as f32) * TAU - wave * 0.23;
                    let pos = moon_c + Vec2::new(a.cos(), a.sin()) * ring_r;
                    if pos.x.abs() > HALF_W - 10.0
                        || pos.y.abs() > HALF_H - 10.0
                        || pos.distance(player_pos) < 82.0
                    {
                        continue;
                    }
                    let dir = a - 0.55;
                    let vel = Vec2::new(dir.cos(), dir.sin()) * (44.0 * sp);
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::RiceRed,
                        pos,
                        vel,
                        TAG_APOLLO_RED,
                    );
                }
            }

            // 3. Aimed celestial bow arrow volleys from Eirin's orbital position
            let bow_period: u32 = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 38,
                Difficulty::Lunatic => 32,
            };
            if pf >= 30 && pf % bow_period == 30 {
                let aim = (player_pos - boss_pos).y.atan2(player_pos.x - boss_pos.x);
                let half_fan: i32 = match state.difficulty {
                    Difficulty::Normal => 1,
                    Difficulty::Hard => 2,
                    Difficulty::Lunatic => 3,
                };
                for j in -half_fan..=half_fan {
                    let a = aim + j as f32 * 0.14;
                    let kind = if j == 0 {
                        BulletKind::RiceWhite
                    } else {
                        BulletKind::ScaleBlue
                    };
                    let spd = (158.0 - (j.abs() as f32) * 10.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
            }
        }

        // =====================================================================
        // PHASE 3: 秘術「天文密葬法」 (Esoterica "Astronomical Entombing")
        // =====================================================================
        2 => {
            let t = pf as f32 * 0.012;
            state.boss_target = Vec2::new(t.sin() * 44.0, 168.0 + (t * 2.0).cos() * 10.0);

            // 1. Rotating emerald-white celestial planet constellations (03_astronomical.jpg!)
            let planet_period: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 35,
                Difficulty::Lunatic => 29,
            };
            if pf >= 16 && pf % planet_period == 16 {
                let wave = (pf / planet_period) as f32;
                let n_planets: usize = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let rot = wave * 0.41;
                for i in 0..n_planets {
                    let a = (i as f32 / n_planets as f32) * TAU + rot;
                    let vel = Vec2::new(a.cos(), a.sin()) * (78.0 * sp);
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::BigOrbEmerald,
                        boss_pos,
                        vel,
                        TAG_PLANET_ORB,
                    );
                }
            }

            // 2. Sapphire & rose-magenta starlight rain sweeping across the celestial sphere
            let rain_period: u32 = match state.difficulty {
                Difficulty::Normal => 17,
                Difficulty::Hard => 14,
                Difficulty::Lunatic => 11,
            };
            if pf >= 20 && pf % rain_period == 0 {
                let tick = (pf / rain_period) as f32;
                let count: usize = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 6,
                };
                for k in 0..count {
                    let frac = (k as f32 + 0.5) / (count as f32);
                    let jitter = ((tick * 1.618 + k as f32 * 2.39).sin()) * 24.0;
                    let sx = -HALF_W + 26.0 + frac * (HALF_W * 2.0 - 52.0) + jitter;
                    let sy = HALF_H - 18.0;
                    let pos = Vec2::new(sx.clamp(-HALF_W + 14.0, HALF_W - 14.0), sy);
                    let is_rose = (pf / rain_period + k as u32) % 3 == 0;
                    let slant = if is_rose { -0.18 } else { 0.22 } + (tick * 0.13).sin() * 0.10;
                    let ang = -FRAC_PI_2 + slant;
                    let spd = (if is_rose { 116.0 } else { 134.0 }) * sp;
                    let kind = if is_rose {
                        BulletKind::PillRed
                    } else {
                        BulletKind::PillBlue
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        pos,
                        Vec2::new(ang.cos(), ang.sin()) * spd,
                        0,
                    );
                }
            }

            // 3. Symmetrical flanking Omoikane cyan lasers framing the central sanctuary (05_omoikane.jpg)
            let beam_period: u32 = match state.difficulty {
                Difficulty::Normal => 120,
                Difficulty::Hard => 104,
                Difficulty::Lunatic => 90,
            };
            if pf >= 48 && pf % beam_period == 48 {
                let aim = (player_pos - boss_pos).y.atan2(player_pos.x - boss_pos.x);
                for &s in &[-1.0_f32, 1.0_f32] {
                    let origin = boss_pos + Vec2::new(s * 62.0, -14.0);
                    let ang = aim + s * 0.24;
                    spawn_laser(
                        commands,
                        assets,
                        origin,
                        ang,
                        -s * 0.0028,
                        42,
                        600.0,
                        3.2,
                        48,
                        44,
                        18,
                        true,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 4: 禁薬「蓬莱の薬」 (Forbidden Elixir "Hourai Elixir")
        // =====================================================================
        _ => {
            let t = pf as f32 * 0.015;
            state.boss_target = Vec2::new(t.sin() * 28.0, 118.0 + (t * 2.0).cos() * 14.0);

            // 1. Tight pulsing crimson alchemical elixir rings (04_hourai_elixir.jpg center!)
            let ring_period: u32 = match state.difficulty {
                Difficulty::Normal => 30,
                Difficulty::Hard => 25,
                Difficulty::Lunatic => 21,
            };
            if pf >= 14 && pf % ring_period == 14 {
                let wave = (pf / ring_period) as f32;
                let n_ring: usize = match state.difficulty {
                    Difficulty::Normal => 16,
                    Difficulty::Hard => 20,
                    Difficulty::Lunatic => 24,
                };
                let spd = (if (pf / ring_period) % 2 == 0 {
                    112.0
                } else {
                    138.0
                }) * sp;
                for i in 0..n_ring {
                    let a = (i as f32 / n_ring as f32) * TAU + wave * 0.17;
                    let kind = if (pf / ring_period) % 2 == 0 {
                        BulletKind::RiceRed
                    } else {
                        BulletKind::OrbRed
                    };
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
            }

            // 2. 5-fold spiraling cobalt arrowhead streams (04_hourai_elixir.jpg blue spiral arms!)
            let arm_period: u32 = match state.difficulty {
                Difficulty::Normal => 11,
                Difficulty::Hard => 9,
                Difficulty::Lunatic => 8,
            };
            if pf >= 12 && pf % arm_period == 0 {
                let tick = (pf / arm_period) as f32;
                let base_rot = tick * 0.19;
                for arm in 0..5 {
                    let a = (arm as f32 / 5.0) * TAU + base_rot;
                    let vel = Vec2::new(a.cos(), a.sin()) * (128.0 * sp);
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::ScaleBlue,
                        boss_pos,
                        vel,
                        TAG_HOURAI_SCALE,
                    );
                }
            }

            // 3. Symmetrical cobalt-white flank lasers lancing inward from left & right borders (04_hourai_elixir.jpg!)
            let flank_period: u32 = match state.difficulty {
                Difficulty::Normal => 104,
                Difficulty::Hard => 90,
                Difficulty::Lunatic => 78,
            };
            if pf >= 42 && pf % flank_period == 42 {
                let alt = ((pf / flank_period) % 2) as f32;
                let y_off = 44.0 - alt * 56.0;
                for &side in &[-1.0_f32, 1.0_f32] {
                    let origin = Vec2::new(side * (HALF_W - 8.0), y_off);
                    // Pair of crisp inward diagonal cobalt rays from each lunar border
                    let base_a = if side < 0.0 { 0.0 } else { PI };
                    for &d_ang in &[-0.36_f32, 0.36_f32] {
                        spawn_laser(
                            commands,
                            assets,
                            origin,
                            base_a + d_ang,
                            0.0,
                            0,
                            235.0,
                            3.3,
                            46,
                            42,
                            16,
                            true,
                        );
                    }
                    spawn_shockwave(commands, assets, origin, 56.0, 16);
                }
            }

            // 4. Hourai Elixir Catalyst Orbs: descend into mid-arena and bloom cleanly at safe distance
            let cat_period: u32 = match state.difficulty {
                Difficulty::Normal => 116,
                Difficulty::Hard => 100,
                Difficulty::Lunatic => 86,
            };
            if pf >= 58 && pf % cat_period == 58 {
                let n_cat: usize = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                let aim = (player_pos - boss_pos).y.atan2(player_pos.x - boss_pos.x);
                for k in 0..n_cat {
                    let offset = (k as f32 - (n_cat as f32 - 1.0) * 0.5) * 0.55;
                    let a = aim + offset;
                    let vel = Vec2::new(a.cos(), a.sin()) * (104.0 * sp);
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::BigOrbEmerald,
                        boss_pos,
                        vel,
                        TAG_ELIXIR_BLOOM,
                    );
                }
            }
        }
    }

    // =========================================================================
    // Per-frame bullet kinematics for Eirin's tagged patterns (tags 250..=255)
    // =========================================================================
    let mut blooms: Vec<(Vec2, f32)> = Vec::new();
    for (ent, tf, mut eb, _) in e_bullets.iter_mut() {
        if eb.frozen {
            continue;
        }
        match eb.tag {
            TAG_CONSTELLATION_NODE => {
                // Gentle vertical deceleration so genealogy nodes hang like stars
                eb.vel *= 0.992;
                if eb.age > 180 {
                    commands.entity(ent).despawn();
                }
            }
            TAG_APOLLO_BLUE => {
                // Phase 2 hollow lunar ring: brief orbital swell, then sweeping curved launch!
                if eb.age < 24 {
                    let rot: f32 = 0.022;
                    let (c, s) = (rot.cos(), rot.sin());
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                } else if eb.age == 24 {
                    let pos = tf.translation.truncate();
                    let radial = (pos - Vec2::new(0.0, 62.0)).normalize_or_zero();
                    let tang = Vec2::new(-radial.y, radial.x);
                    eb.vel = (radial * 0.86 + tang * 0.51).normalize_or_zero() * (126.0 * sp);
                } else if eb.age < 72 {
                    let rot: f32 = -0.011;
                    let (c, s) = (rot.cos(), rot.sin());
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            TAG_APOLLO_RED => {
                // Counter-curving outer crimson Apollo wave
                if eb.age == 20 {
                    let pos = tf.translation.truncate();
                    let inward = (Vec2::new(0.0, -40.0) - pos).normalize_or_zero();
                    let tang = Vec2::new(inward.y, -inward.x);
                    eb.vel = (inward * 0.82 + tang * 0.57).normalize_or_zero() * (134.0 * sp);
                } else if eb.age > 20 && eb.age < 78 {
                    let rot: f32 = 0.009;
                    let (c, s) = (rot.cos(), rot.sin());
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            TAG_PLANET_ORB => {
                // Astronomical Entombing emerald planet orbs curve majestically like planetary orbits!
                if eb.age < 96 {
                    let rot = 0.0115 * (1.0 - eb.age as f32 / 110.0);
                    let (c, s) = (rot.cos(), rot.sin());
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.003;
                }
            }
            TAG_HOURAI_SCALE => {
                // 5-fold cobalt arrowhead streams curve gently on launch, then straighten into crisp lanes
                if eb.age < 42 {
                    let rot = 0.018 * (1.0 - eb.age as f32 / 46.0);
                    let (c, s) = (rot.cos(), rot.sin());
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            TAG_ELIXIR_BLOOM => {
                eb.vel *= 0.986;
                if eb.age == 68 {
                    let pos = tf.translation.truncate();
                    if pos.distance(player_pos) > 84.0 {
                        blooms.push((pos, eb.angle));
                    }
                    commands.entity(ent).despawn();
                }
            }
            _ => {}
        }
    }

    // Spawn safe Hourai Elixir catalyst blossoms
    for (pos, base_a) in blooms {
        spawn_shockwave(commands, assets, pos, 54.0, 14);
        let petals: usize = match state.difficulty {
            Difficulty::Normal => 6,
            Difficulty::Hard => 8,
            Difficulty::Lunatic => 10,
        };
        for k in 0..petals {
            let a = base_a + (k as f32 / petals as f32) * TAU;
            let kind = if k % 2 == 0 {
                BulletKind::RiceWhite
            } else {
                BulletKind::OrbRed
            };
            let vel = Vec2::new(a.cos(), a.sin()) * (114.0 * sp);
            spawn_enemy_bullet(commands, assets, kind, pos, vel, 0);
        }
    }

    // Silence unused DT import warning cleanly while keeping engine constants consistent
    let _ = DT;
}
