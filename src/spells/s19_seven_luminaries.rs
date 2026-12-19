//! #19 (2026-12-20) — 七曜「静谧月神 · 皇家圣焰 · 贤者之石 ~ Seven Luminaries: Selene · Royal Flare · Philosopher's Stone」
//!
//! Original Reference:
//!   Touhou 06: Embodiment of Scarlet Devil (东方红魔乡) Extra Midboss — Patchouli Knowledge
//!   Moon Sign "Silent Selene" (月符「サイレントセレナ」)
//!   Sun Sign "Royal Flare" (日符「ロイヤルフレア」)
//!   Fire Water Wood Metal Earth Sign "Philosopher's Stone" (火水木金土符「賢者の石」)
//!
//! Faithful EoSD Extra Visuals & Architecture (verified from THBWiki silent_selene.jpg,
//! royal_flare.jpg & stone.jpg) + LuaSTG Weekly Remix ("七曜共鸣 ~ Seven-Luminary Resonance"):
//!   1. Phase 1 (HP 100% -> 66% — 月符「Silent Selene」):
//!      - Segmented radial cyan-aqua rice spokes (`RiceCyan`) bursting in crisp 4-bead lunar
//!        chrysanthemum volleys around Patchouli, rotating smoothly between pulses.
//!      - Translucent violet-rimmed moon bubbles (`BigOrbViolet`, z=13.8 strictly behind
//!        foreground rice spokes) drifting outward in serene concentric rings.
//!      - Crisp indigo-blue & silver-white lunar droplets (`RiceBlue`, `RiceWhite`) weaving
//!        downward through the radial lanes.
//!   2. Phase 2 (HP 66% -> 33% — 日符「Royal Flare」):
//!      - Iconic sweeping curved crimson-rimmed solar-prominence chains (`OrbRed`, tags 212/213)
//!        bending in counter-rotating CW/CCW arcs to form interlocking flaring curtains.
//!      - Massive glowing crimson-white giant solar orbs (`BigOrbRed`, tags 214/215) cutting
//!        bold curved arcs across the arena, punctuated by warm golden flare sparks (`OrbYellow`).
//!   3. Phase 3 (HP 33% -> 0% — 火水木金土符「Philosopher's Stone」):
//!      - Spawns 5 authentic dark-emerald square grimoire talismans (`patchouli_stone` familiars
//!        with crimson hexagrams & rotating white magic circles) in the exact W-arc from stone.jpg.
//!      - All five elemental stones fire simultaneously in staggered musical cadence:
//!        Water (`RiceBlue` aimed semicircular crescent fan), Earth (`RiceGold` diamond rings),
//!        Fire (`RiceRed` dual-tier flame spread), Wood (`RiceGreen` gently curving wind-leaf
//!        sprays, tags 216/217), and Metal (`RiceWhite` crisp angular needle volleys).
//!      - LuaSTG Weekly Remix ("七曜共鸣 ~ Seven-Luminary Resonance"): Patchouli periodically
//!        releases twin lunar/solar harmonic orbs (`BigOrbViolet` / `BigOrbRed`, tag 218) that
//!        bloom safely mid-arena (y > -110, dist > 96px from player) into a 5-elemental star ring!

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState, DT,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Polar layout (radius, base_angle) for the 5 Philosopher's Stone familiars in W-formation
/// matching EoSD stone.jpg: Water (far-left), Earth (inner-left), Fire (center-bottom),
/// Wood (inner-right), Metal (far-right).
const STONE_LAYOUT: [(f32, f32); 5] = [
    (148.0, -3.035),      // 0: Water (far-left, ~(-147, -16))
    (76.0, 3.088),        // 1: Earth (inner-left, ~(-76, +4))
    (58.0, -FRAC_PI_2),   // 2: Fire  (center-bottom, (0, -58))
    (76.0, 0.053),        // 3: Wood  (inner-right, ~(+76, +4))
    (148.0, -0.107),      // 4: Metal (far-right, ~(+147, -16))
];

const FIVE_ELEMENTS: [BulletKind; 5] = [
    BulletKind::RiceRed,
    BulletKind::RiceBlue,
    BulletKind::RiceGreen,
    BulletKind::RiceWhite,
    BulletKind::RiceGold,
];

fn stone_world_pos(boss_pos: Vec2, sway: f32, idx: usize) -> Vec2 {
    let (r, base_ang) = STONE_LAYOUT[idx];
    let a = base_ang + sway;
    boss_pos + Vec2::new(a.cos(), a.sin()) * r
}

fn spawn_ring(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    origin: Vec2,
    kind: BulletKind,
    ways: usize,
    phase: f32,
    speed: f32,
    offset_r: f32,
    tag: u8,
) {
    for k in 0..ways {
        let a = phase + (k as f32 / ways as f32) * TAU;
        let dir = Vec2::new(a.cos(), a.sin());
        spawn_enemy_bullet(commands, assets, kind, origin + dir * offset_r, dir * speed, tag);
    }
}

fn spawn_fan(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    origin: Vec2,
    kind: BulletKind,
    count: usize,
    center_ang: f32,
    spread: f32,
    speed: f32,
    offset_r: f32,
    tag: u8,
) {
    let half = (count.saturating_sub(1)) as f32 * 0.5;
    for k in 0..count {
        let frac = if count <= 1 {
            0.0
        } else {
            (k as f32 - half) / half
        };
        let a = center_ang + frac * (spread * 0.5);
        let dir = Vec2::new(a.cos(), a.sin());
        spawn_enemy_bullet(commands, assets, kind, origin + dir * offset_r, dir * speed, tag);
    }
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
    state.time_frozen = false;
    state.rewind_active = false;

    if state.spell_phase_age == 1 {
        state.boss_target = Vec2::new(0.0, 154.0);
        state.clock_angle_min = 0.0;
        state.clock_angle_hour = 0.0;
    }

    let sp = match state.difficulty {
        Difficulty::Normal => 0.90_f32,
        Difficulty::Hard => 1.06_f32,
        Difficulty::Lunatic => 1.22_f32,
    };

    // ---- 1. Update curving bullets & Phase 3 Seven-Luminary Harmonic Orbs ----
    let bloom_ways: usize = match state.difficulty {
        Difficulty::Normal => 10,
        Difficulty::Hard => 10,
        Difficulty::Lunatic => 15,
    };

    for (ent, tf, mut eb, _) in e_bullets.iter_mut() {
        if eb.tag == 212 || eb.tag == 213 {
            // Phase 2 Royal Flare: counter-curving crimson solar-prominence chains (0..64f)
            if eb.age <= 64 {
                let sign = if eb.tag == 212 { 1.0_f32 } else { -1.0_f32 };
                let taper = 1.0 - (eb.age as f32 / 64.0) * 0.55;
                let d_ang = sign * 0.56 * taper * DT;
                let (s, c) = d_ang.sin_cos();
                let v = eb.vel;
                eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
            }
        } else if eb.tag == 214 || eb.tag == 215 {
            // Phase 2 Royal Flare: giant sweeping BigOrbRed solar arcs (0..78f)
            if eb.age <= 78 {
                let sign = if eb.tag == 214 { 1.0_f32 } else { -1.0_f32 };
                let taper = 1.0 - (eb.age as f32 / 78.0) * 0.45;
                let d_ang = sign * 0.36 * taper * DT;
                let (s, c) = d_ang.sin_cos();
                let v = eb.vel;
                eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
            }
        } else if eb.tag == 216 || eb.tag == 217 {
            // Phase 3 Wood stone: gentle emerald leaf-wind curvature (0..44f)
            if eb.age <= 44 {
                let sign = if eb.tag == 216 { 1.0_f32 } else { -1.0_f32 };
                let taper = 1.0 - (eb.age as f32 / 44.0);
                let d_ang = sign * 0.34 * taper * DT;
                let (s, c) = d_ang.sin_cos();
                let v = eb.vel;
                eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
            }
        } else if eb.tag == 218 {
            // Phase 3 Remix: Seven-Luminary Harmonic Orb glides gently, decelerates, then blooms
            // safely into a 5-elemental star ring (Fire/Water/Wood/Metal/Earth)!
            if (14..44).contains(&eb.age) {
                eb.vel *= 0.974;
            } else if eb.age == 44 {
                let pos = tf.translation.truncate();
                if pos.y > -110.0 && pos.distance_squared(player_pos) > 96.0 * 96.0 {
                    let base = (player_pos - pos).y.atan2((player_pos - pos).x) + 0.18;
                    for k in 0..bloom_ways {
                        let a = base + (k as f32 / bloom_ways as f32) * TAU;
                        let dir = Vec2::new(a.cos(), a.sin());
                        let kind = FIVE_ELEMENTS[k % FIVE_ELEMENTS.len()];
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            pos + dir * 10.0,
                            dir * (104.0 * sp),
                            219,
                        );
                    }
                    spawn_particles(commands, assets, &mut state.rng, pos, 10, 155.0, 20);
                    state.sfx_mask |= SFX_REWIND;
                    commands.entity(ent).despawn();
                } else {
                    eb.tag = 219;
                }
            }
        }
    }

    // ---- 2. Three-Phase EoSD Extra Progression (Silent Selene -> Royal Flare -> Philosopher's Stone) ----
    let hp_ratio = (state.boss_hp / state.boss_max_hp.max(1.0)).clamp(0.0, 1.0);
    let phase: u32 = if hp_ratio <= 0.33 || state.timer <= 22.0 {
        2
    } else if hp_ratio <= 0.66 || state.timer <= 46.0 {
        1
    } else {
        0
    };

    if phase > state.cycle_idx {
        let prev = state.cycle_idx;
        state.cycle_idx = phase;
        state.clock_angle_hour = 0.0;
        state.sfx_mask |= SFX_TIME_STOP;
        state.screen_shake = 9.0;
        state.overlay_tint = match phase {
            1 => Color::srgba(1.42, 0.32, 0.20, 0.36), // Solar Royal Flare crimson-amber flash
            _ => Color::srgba(0.32, 1.25, 0.88, 0.36), // Philosopher's Stone emerald-prismatic flash
        };
        spawn_shockwave(commands, assets, boss_pos, 370.0, 34);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 38, 250.0, 28);

        // Spawn the 5 Philosopher's Stone familiars once on entering Phase 3!
        if prev < 2 && phase == 2 {
            state.clock_angle_min = 0.0;
            for (idx, &(r, base_ang)) in STONE_LAYOUT.iter().enumerate() {
                let p = boss_pos + Vec2::new(base_ang.cos(), base_ang.sin()) * r;
                commands.spawn((
                    Familiar {
                        base_angle: base_ang,
                        radius: r,
                        is_cyan: idx % 2 == 0,
                    },
                    Mesh2d(assets.patchouli_stone.clone()),
                    MeshMaterial2d(assets.mat_white.clone()),
                    Transform::from_xyz(p.x, p.y, 8.0),
                ));
                spawn_particles(commands, assets, &mut state.rng, p, 12, 130.0, 22);
            }
        }
    }

    if state.spell_phase_age < 24 {
        state.boss_target = Vec2::new(0.0, 154.0);
        state.clock_angle_hour = 0.0;
        return;
    }

    let local_t = state.clock_angle_hour as u32;

    match phase {
        // =========================================================================
        // PHASE 1 — 月符「Silent Selene」 (silent_selene.jpg)
        // Radial aqua-cyan rice chrysanthemum spokes + drifting violet moon bubbles
        // + falling indigo/white lunar droplets
        // =========================================================================
        0 => {
            let drift_x = (local_t as f32 * 0.015).sin() * 34.0;
            let drift_y = 152.0 + (local_t as f32 * 0.023).cos() * 10.0;
            state.boss_target = Vec2::new(drift_x, drift_y);

            let spoke_ways: usize = match state.difficulty {
                Difficulty::Normal => 20,
                Difficulty::Hard => 24,
                Difficulty::Lunatic => 28,
            };
            let moon_count: usize = match state.difficulty {
                Difficulty::Normal => 6,
                Difficulty::Hard => 8,
                Difficulty::Lunatic => 10,
            };

            // Segmented 4-bead radial cyan lunar spokes every 52 frames (frames 0, 5, 10, 15 of cycle)
            let cyc = local_t % 52;
            let volley_idx = local_t / 52;
            if cyc <= 15 && cyc % 5 == 0 {
                let bead = (cyc / 5) as f32;
                let base_ang = (volley_idx as f32) * 0.215
                    + if volley_idx % 2 == 0 { 0.0 } else { std::f32::consts::PI / spoke_ways as f32 };
                let speed = (104.0 + bead * 18.0) * sp;
                spawn_ring(
                    commands,
                    assets,
                    boss_pos,
                    BulletKind::RiceCyan,
                    spoke_ways,
                    base_ang,
                    speed,
                    16.0 + bead * 3.0,
                    210,
                );
                if cyc == 0 {
                    state.sfx_mask |= SFX_TIME_RESUME;
                    spawn_particles(commands, assets, &mut state.rng, boss_pos, 10, 140.0, 16);
                }
            }

            // Translucent drifting violet moon orbs behind the cyan spokes every 60 frames
            if local_t % 60 == 24 {
                let phase_ang = (local_t as f32) * 0.017;
                spawn_ring(
                    commands,
                    assets,
                    boss_pos,
                    BulletKind::BigOrbViolet,
                    moon_count,
                    phase_ang,
                    66.0 * sp,
                    22.0,
                    211,
                );
            }

            // Indigo-blue & silver-white lunar rain weaving between cyan spokes every 38 frames
            if local_t % 38 == 18 {
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                let drop_count: usize = match state.difficulty {
                    Difficulty::Normal => 7,
                    Difficulty::Hard => 9,
                    Difficulty::Lunatic => 11,
                };
                let kind = if (local_t / 38) % 2 == 0 {
                    BulletKind::RiceBlue
                } else {
                    BulletKind::RiceWhite
                };
                spawn_fan(
                    commands,
                    assets,
                    boss_pos,
                    kind,
                    drop_count,
                    aim + 0.08 * ((local_t / 38) % 2) as f32,
                    1.65,
                    124.0 * sp,
                    18.0,
                    210,
                );
            }
        }

        // =========================================================================
        // PHASE 2 — 日符「Royal Flare」 (royal_flare.jpg)
        // Twin counter-curving crimson OrbRed solar-prominence curtains
        // + massive sweeping BigOrbRed solar flares + golden flare sparks
        // =========================================================================
        1 => {
            // Graceful 3-point solar sway (-62 / 0 / +62)
            let slot = (local_t / 150) % 4;
            let tx = match slot {
                1 => -62.0,
                3 => 62.0,
                _ => 0.0,
            };
            state.boss_target = Vec2::new(tx, 158.0 + (local_t as f32 * 0.025).sin() * 10.0);

            let chain_arms: usize = match state.difficulty {
                Difficulty::Normal => 3,
                Difficulty::Hard => 4,
                Difficulty::Lunatic => 5,
            };

            // Tightly strung counter-curving crimson OrbRed prominence ribbons (every 5 frames,
            // with brief 12-frame breathing windows every 90 frames for clean reads!)
            let flare_cyc = local_t % 90;
            if flare_cyc < 78 && flare_cyc % 5 == 0 {
                let spin = (local_t as f32) * 0.042;
                let spd = (118.0 + ((flare_cyc % 15) as f32) * 1.4) * sp;
                spawn_ring(
                    commands,
                    assets,
                    boss_pos,
                    BulletKind::OrbRed,
                    chain_arms,
                    spin,
                    spd,
                    18.0,
                    212,
                );
                spawn_ring(
                    commands,
                    assets,
                    boss_pos,
                    BulletKind::OrbRed,
                    chain_arms,
                    -spin + 0.45,
                    spd * 0.94,
                    18.0,
                    213,
                );
            }

            // Sweeping arcs of massive glowing BigOrbRed solar flares (signature royal_flare.jpg!)
            if local_t % 28 == 6 {
                let sweep_idx = local_t / 28;
                let tag = if sweep_idx % 2 == 0 { 214 } else { 215 };
                let big_ways: usize = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 6,
                };
                let base_ang = (sweep_idx as f32) * 0.58;
                for tier in 0..2 {
                    let spd = (92.0 + (tier as f32) * 28.0) * sp;
                    spawn_ring(
                        commands,
                        assets,
                        boss_pos,
                        BulletKind::BigOrbRed,
                        big_ways,
                        base_ang + (tier as f32) * 0.14,
                        spd,
                        24.0 + (tier as f32) * 8.0,
                        tag,
                    );
                }
                state.sfx_mask |= SFX_TIME_RESUME;
                spawn_particles(commands, assets, &mut state.rng, boss_pos, 12, 165.0, 18);
            }

            // Sparse warm solar-gold flare sparks punctuating the crimson curtains every 64 frames
            if local_t % 64 == 36 {
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                let spark_n: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 7,
                    Difficulty::Lunatic => 9,
                };
                spawn_fan(
                    commands,
                    assets,
                    boss_pos,
                    BulletKind::OrbYellow,
                    spark_n,
                    aim,
                    1.35,
                    136.0 * sp,
                    18.0,
                    219,
                );
            }
        }

        // =========================================================================
        // PHASE 3 — 火水木金土符「Philosopher's Stone」 (stone.jpg)
        // 5 W-arc grimoire-stone familiars channeling Water / Earth / Fire / Wood / Metal
        // + LuaSTG Weekly Remix: Seven-Luminary Harmonic Resonance blooms!
        // =========================================================================
        _ => {
            // Regal centered stance so all 5 W-arc stones frame the arena symmetrically
            let bx = (local_t as f32 * 0.014).sin() * 20.0;
            let by = 164.0 + (local_t as f32 * 0.022).cos() * 7.0;
            state.boss_target = Vec2::new(bx, by);
            state.clock_angle_min = (local_t as f32 * 0.020).sin() * 0.042;
            let sway = state.clock_angle_min;

            let fan_n: usize = match state.difficulty {
                Difficulty::Normal => 9,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 13,
            };
            let ring_n: usize = match state.difficulty {
                Difficulty::Normal => 8,
                Difficulty::Hard => 10,
                Difficulty::Lunatic => 12,
            };

            // Stone 0 — WATER (far-left): crisp cobalt-blue RiceBlue semicircular aimed crescent fan!
            if local_t % 62 == 8 {
                let p = stone_world_pos(boss_pos, sway, 0);
                let aim = (player_pos - p).y.atan2((player_pos - p).x);
                spawn_fan(
                    commands,
                    assets,
                    p,
                    BulletKind::RiceBlue,
                    fan_n,
                    aim,
                    2.15,
                    118.0 * sp,
                    14.0,
                    219,
                );
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            // Stone 1 — EARTH (inner-left): warm golden-yellow RiceGold rhythmic diamond rings!
            if local_t % 54 == 20 {
                let p = stone_world_pos(boss_pos, sway, 1);
                let ang = (local_t as f32) * 0.027;
                spawn_ring(
                    commands,
                    assets,
                    p,
                    BulletKind::RiceGold,
                    ring_n,
                    ang,
                    96.0 * sp,
                    14.0,
                    219,
                );
            }

            // Stone 2 — FIRE (center-bottom): blazing crimson RiceRed dual-tier downward flame fan!
            if local_t % 48 == 32 {
                let p = stone_world_pos(boss_pos, sway, 2);
                let base = -FRAC_PI_2 + ((local_t / 48) as f32 * 0.7).sin() * 0.24;
                for tier in 0..2 {
                    spawn_fan(
                        commands,
                        assets,
                        p,
                        BulletKind::RiceRed,
                        fan_n - 2,
                        base + (tier as f32) * 0.06,
                        1.55,
                        (102.0 + (tier as f32) * 26.0) * sp,
                        14.0,
                        219,
                    );
                }
            }

            // Stone 3 — WOOD (inner-right): lush emerald-mint RiceGreen gently curving wind sprays!
            if local_t % 52 == 42 {
                let p = stone_world_pos(boss_pos, sway, 3);
                let tag = if (local_t / 52) % 2 == 0 { 216 } else { 217 };
                let ang = (local_t as f32) * 0.031;
                spawn_ring(
                    commands,
                    assets,
                    p,
                    BulletKind::RiceGreen,
                    ring_n,
                    ang,
                    108.0 * sp,
                    14.0,
                    tag,
                );
            }

            // Stone 4 — METAL (far-right): crisp silver-white RiceWhite fast angular needle volley!
            if local_t % 58 == 50 {
                let p = stone_world_pos(boss_pos, sway, 4);
                let aim = (player_pos - p).y.atan2((player_pos - p).x);
                let metal_n = fan_n.saturating_sub(2);
                spawn_fan(
                    commands,
                    assets,
                    p,
                    BulletKind::RiceWhite,
                    metal_n,
                    aim - 0.08,
                    1.32,
                    136.0 * sp,
                    14.0,
                    219,
                );
            }

            // LuaSTG Weekly Remix — Seven-Luminary Harmonic Resonance (Moon + Sun orbs blooming
            // into 5-elemental star rings every 148 frames!)
            if local_t > 40 && local_t % 148 == 72 {
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                let left_a = aim - 0.42;
                let right_a = aim + 0.42;
                let ldir = Vec2::new(left_a.cos(), left_a.sin());
                let rdir = Vec2::new(right_a.cos(), right_a.sin());
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::BigOrbViolet,
                    boss_pos + ldir * 26.0,
                    ldir * (132.0 * sp),
                    218,
                );
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::BigOrbRed,
                    boss_pos + rdir * 26.0,
                    rdir * (132.0 * sp),
                    218,
                );
                spawn_particles(commands, assets, &mut state.rng, boss_pos, 16, 180.0, 22);
            }
        }
    }

    state.clock_angle_hour += 1.0;
}
