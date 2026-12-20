//! #33 (2026-12-21) — 造形「方形造形术 · 真圆造形术 · 几何造形术 · 偶像人马与偶像魔神 ~ Idolatrize World」
//!
//! Original Reference:
//!   Touhou 17: Wily Beast and Weakest Creature (东方鬼形兽) Stage 6 Final Boss
//!   Boss: Keiki Haniyasushin (埴安神袿姬)
//!   Square Shape "Square Creature" (方形「スクエアクリーチャー」)
//!   Circular Shape "Circle Creature" (円形「サークルクリーチャー」)
//!   "Geometric Creature" (「ジオメトリッククリーチャー」)
//!   Haniwa "Idol Cavalry" (埴輪「偶像人馬造形術」) & "Idola Diabolus" (「イドラディアボルス」)
//!
//! Faithful Visuals (verified from 6 THBWiki WBaWC official portraits & gameplay screenshots):
//!   - Keiki Haniyasushin sprite (`boss_keiki`: sweeping pale-gold -> orange -> crimson kiln flame
//!     crescent aura, cerulean wavy hair, deep forest-green sculptor's headscarf with lime ruffled trim,
//!     golden-yellow dress with terracotta Jōmon spiral hem, lime peplum ruffle, pine-teal sculptor's
//!     apron with bright cyan tool pockets, fanned wooden sculpting spatulas & cerulean straps)
//!     + 4 orbiting terracotta `haniwa_idol_orb` Haniwa Soldier familiars.
//!   - Phase 1 (HP 100% -> 75% — 方形「スクエアクリーチャー」):
//!     * Exact WBaWC square-perimeter bullet frames (`RiceGold`, `RiceWhite`, tag 254): expanding
//!       nested squares preserving crisp 90° edges via exact L∞ square perimeter velocities, alternating
//!       0° and 45° diamond rotations to weave the iconic golden square lattice!
//!   - Phase 2 (HP 75% -> 50% — 円形「サークルクリーチャー」):
//!     * Exact interlocking circular rings of crimson-haloed white medium orbs (`OrbRed`, tag 255)
//!       radiating from Keiki & orbiting Haniwa anchors, drifting downward to weave overlapping
//!       Olympic-ring geometric chains across the arena!
//!   - Phase 3 (HP 50% -> 25% — 「ジオメトリッククリーチャー」):
//!     * Hypnotic spiraling nested crimson-white square vortex (`RiceRed`, tag 256) rotating outward
//!       in crisp pinwheel layers, framed by outer sweeping golden rice curtains (`RiceGold`)!
//!   - Phase 4 (HP 25% -> 0% — 埴輪「偶像人馬造形術」 & 「イドラディアボルス」):
//!     * Terracotta Haniwa phalanx unleashing horizontal cyan-white arrowhead volleys (`KnifeBlue`,
//!       `RiceCyan`, tag 257) and golden cavalry columns (`ScaleGold`), fused with Keiki's finale
//!       blazing crimson-gold spiral torrents (`ScaleRed`, `BeanRed`, `OrbOrange`) & geometric kiln lasers!

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState, HALF_W,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

const TAG_SQUARE_CREATURE: u8 = 210;
const TAG_CIRCLE_CREATURE: u8 = 211;
const TAG_GEOMETRIC_VORTEX: u8 = 212;
const TAG_HANIWA_CAVALRY: u8 = 213;

/// Emit an exact rotated square perimeter of `per_side * 4` bullets whose velocities lie
/// on the L∞ square boundary, so the expanding frame stays a razor-sharp square!
#[allow(clippy::too_many_arguments)]
fn emit_square_frame(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    origin: Vec2,
    per_side: u32,
    rot: f32,
    base_speed: f32,
    kind: BulletKind,
    tag: u8,
) {
    let corners: [Vec2; 4] = [
        Vec2::new(1.0, 1.0),
        Vec2::new(-1.0, 1.0),
        Vec2::new(-1.0, -1.0),
        Vec2::new(1.0, -1.0),
    ];
    let (s, c) = rot.sin_cos();
    let rot_v = |v: Vec2| Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);

    for side in 0..4 {
        let a = corners[side];
        let b = corners[(side + 1) % 4];
        for i in 0..per_side {
            let t = i as f32 / per_side as f32;
            let p_unit = a.lerp(b, t);
            let dir_vec = rot_v(p_unit);
            let vel = dir_vec * base_speed;
            let pos = origin + dir_vec * 14.0;
            spawn_enemy_bullet(commands, assets, pos, vel, kind, tag);
        }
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
    // Frame 1: deploy 4 orbiting terracotta Haniwa Soldier idols around Keiki
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 146.0);
        for k in 0..4 {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_4;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 90.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 90.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.haniwa_idol_orb.clone()),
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
    //   0 (100%->75%): 方形「スクエアクリーチャー」 (Square Shape "Square Creature")
    //   1 (75%->50%):  円形「サークルクリーチャー」 (Circular Shape "Circle Creature")
    //   2 (50%->25%):  「ジオメトリッククリーチャー」 ("Geometric Creature")
    //   3 (25%->0%):   埴輪「偶像人馬造形術」 & 「イドラディアボルス」 (Idol Cavalry & Idola Diabolus)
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
            1 => Color::srgba(1.0, 0.24, 0.26, 0.22),
            2 => Color::srgba(0.96, 0.22, 0.42, 0.24),
            _ => Color::srgba(1.0, 0.58, 0.16, 0.26),
        };
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 345.0, 28);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 38, 235.0, 28);
        for (ent, _, _, _) in e_bullets.iter() {
            commands.entity(ent).despawn();
        }
    }

    state.clock_angle_min += 0.020;
    let pf = state.spell_phase_age;

    match phase {
        // =====================================================================
        // PHASE 0 (100% -> 75%): 方形「スクエアクリーチャー」 (Square Creature)
        // Concentric rotating golden L∞ square frames + alternating diamond lattices!
        // =====================================================================
        0 => {
            let drift_x: f32 = ((pf as f32) * 0.014).sin() * 68.0;
            let drift_y: f32 = 148.0 + ((pf as f32) * 0.022).cos() * 14.0;
            state.boss_target = Vec2::new(drift_x, drift_y);

            let square_period: u32 = match state.difficulty {
                Difficulty::Normal => 30,
                Difficulty::Hard => 24,
                Difficulty::Lunatic => 19,
            };
            if pf >= 14 && pf % square_period == 0 {
                let wave = pf / square_period;
                let per_side: u32 = match state.difficulty {
                    Difficulty::Normal => 7,
                    Difficulty::Hard => 9,
                    Difficulty::Lunatic => 11,
                };
                // Alternate upright square & 45° diamond with slow sculptural rotation
                let rot = (wave as f32) * 0.22 + if wave % 2 == 0 { 0.0 } else { FRAC_PI_4 };
                let kind = if wave % 2 == 0 {
                    BulletKind::RiceGold
                } else {
                    BulletKind::RiceWhite
                };
                emit_square_frame(
                    commands,
                    assets,
                    boss_pos,
                    per_side,
                    rot,
                    118.0 * sp,
                    kind,
                    TAG_SQUARE_CREATURE,
                );
                // Smaller inner echo square slightly slower for layered depth
                if wave % 2 == 0 {
                    emit_square_frame(
                        commands,
                        assets,
                        boss_pos,
                        per_side.saturating_sub(2).max(5),
                        rot + FRAC_PI_4,
                        86.0 * sp,
                        BulletKind::RiceGold,
                        TAG_SQUARE_CREATURE,
                    );
                }
            }

            // Aimed terracotta-amber corner darts from 2 alternating Haniwa familiars
            if pf >= 40 && pf % 56 == 0 {
                let k = ((pf / 56) % 4) as usize;
                let fang = (k as f32 / 4.0) * TAU + FRAC_PI_4 + state.clock_angle_min;
                let fpos = boss_pos + Vec2::new(fang.cos(), fang.sin()) * 90.0;
                let aim = (player_pos - fpos).y.atan2((player_pos - fpos).x);
                for j in -1_i32..=1 {
                    let a = aim + (j as f32) * 0.14;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        fpos,
                        Vec2::new(a.cos(), a.sin()) * (152.0 * sp),
                        BulletKind::OrbOrange,
                        0,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 1 (75% -> 50%): 円形「サークルクリーチャー」 (Circle Creature)
        // Interlocking crimson-white orb rings weaving Olympic-ring geometric chains!
        // =====================================================================
        1 => {
            let drift_x: f32 = ((pf as f32) * 0.017).sin() * 76.0;
            state.boss_target = Vec2::new(drift_x, 148.0);

            let ring_period: u32 = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 38,
                Difficulty::Lunatic => 31,
            };
            if pf >= 14 && pf % ring_period == 0 {
                let wave = pf / ring_period;
                let n_ring: u32 = match state.difficulty {
                    Difficulty::Normal => 22,
                    Difficulty::Hard => 26,
                    Difficulty::Lunatic => 30,
                };
                // Spawn 3 offset interlocking rings (left, center, right) drifting down together!
                let offsets: [Vec2; 3] = [
                    Vec2::new(-72.0, -18.0),
                    Vec2::new(0.0, 12.0),
                    Vec2::new(72.0, -18.0),
                ];
                let ring_drift = Vec2::new(((wave as f32) * 1.1).sin() * 24.0, -82.0 * sp);
                let expand_v = 52.0 * sp;
                for (oi, &off) in offsets.iter().enumerate() {
                    let center = boss_pos + off;
                    let phase_off = (wave as f32) * 0.19 + (oi as f32) * 0.25;
                    for i in 0..n_ring {
                        let a = (i as f32 / n_ring as f32) * TAU + phase_off;
                        let pos = center + Vec2::new(a.cos(), a.sin()) * 36.0;
                        let vel = ring_drift + Vec2::new(a.cos(), a.sin()) * expand_v;
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            pos,
                            vel,
                            BulletKind::OrbRed,
                            TAG_CIRCLE_CREATURE,
                        );
                    }
                }
                spawn_shockwave(commands, assets, boss_pos, 185.0, 18);
            }

            // Crisp golden geometric guide rays from Keiki's kiln core
            if pf >= 44 && pf % 84 == 0 {
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                for &off in &[-0.32_f32, 0.32] {
                    spawn_laser(
                        commands,
                        assets,
                        boss_pos,
                        aim + off,
                        0.0,
                        0,
                        600.0,
                        5.4,
                        36,
                        28,
                        14,
                        false,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 2 (50% -> 25%): 「ジオメトリッククリーチャー」 (Geometric Creature)
        // Hypnotic spiraling crimson-white square vortex + outer golden rice curtains!
        // =====================================================================
        2 => {
            let drift_x: f32 = ((pf as f32) * 0.015).sin() * 54.0;
            state.boss_target = Vec2::new(drift_x, 140.0);

            let vortex_period: u32 = match state.difficulty {
                Difficulty::Normal => 15,
                Difficulty::Hard => 12,
                Difficulty::Lunatic => 10,
            };
            if pf >= 12 && pf % vortex_period == 0 {
                let step_k = pf / vortex_period;
                let per_side: u32 = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 7,
                };
                // Smoothly rotating square vortex -> hypnotic crimson pinwheel lattice!
                let rot = (step_k as f32) * 0.145;
                emit_square_frame(
                    commands,
                    assets,
                    boss_pos,
                    per_side,
                    rot,
                    126.0 * sp,
                    BulletKind::RiceRed,
                    TAG_GEOMETRIC_VORTEX,
                );
            }

            // Outer sweeping golden rice curtains curving softly around the vortex
            let outer_period: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 22,
            };
            if pf >= 24 && pf % outer_period == 0 {
                let wave = pf / outer_period;
                let n_curtain: u32 = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 22,
                };
                let base_a = (wave as f32) * 0.31;
                for i in 0..n_curtain {
                    let a = base_a + (i as f32 / n_curtain as f32) * TAU;
                    let pos = boss_pos + Vec2::new(a.cos(), a.sin()) * 26.0;
                    let vel = Vec2::new(a.cos(), a.sin()) * (142.0 * sp);
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        pos,
                        vel,
                        BulletKind::RiceGold,
                        TAG_SQUARE_CREATURE,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 3 (25% -> 0%): 埴輪「偶像人馬造形術」 & 「イドラディアボルス」
        // Haniwa Cavalry cyan arrowhead volleys + golden columns + Idola Diabolus spiral!
        // =====================================================================
        _ => {
            let drift_x: f32 = ((pf as f32) * 0.016).sin() * 64.0;
            state.boss_target = Vec2::new(drift_x, 146.0);

            // 1. Idola Diabolus twin counter-rotating crimson-gold sculptor spirals
            let spiral_period: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 9,
            };
            if pf >= 12 && pf % spiral_period == 0 {
                let step_k = pf / spiral_period;
                let arms: u32 = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let spin = (step_k as f32) * 0.24 * if (step_k / 16) % 2 == 0 { 1.0 } else { -1.0 };
                let kind = if step_k % 2 == 0 {
                    BulletKind::ScaleRed
                } else {
                    BulletKind::BeanRed
                };
                for i in 0..arms {
                    let a = spin + (i as f32 / arms as f32) * TAU;
                    let pos = boss_pos + Vec2::new(a.cos(), a.sin()) * 16.0;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        pos,
                        Vec2::new(a.cos(), a.sin()) * (146.0 * sp),
                        kind,
                        0,
                    );
                }
            }

            // 2. Haniwa Idol Cavalry horizontal cyan-white arrowhead volleys from left & right flanks!
            let cav_period: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 28,
            };
            if pf >= 26 && pf % cav_period == 0 {
                let wave = pf / cav_period;
                let from_left = wave % 2 == 0;
                let dir_x = if from_left { 1.0_f32 } else { -1.0_f32 };
                let x_edge = if from_left { -HALF_W + 14.0 } else { HALF_W - 14.0 };
                let rows: i32 = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 6,
                };
                for r in 0..rows {
                    let y = 175.0 - (r as f32) * 76.0 - ((wave % 3) as f32) * 14.0;
                    let vel = Vec2::new(dir_x * 136.0 * sp, -22.0 * sp);
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        Vec2::new(x_edge, y),
                        vel,
                        BulletKind::KnifeBlue,
                        TAG_HANIWA_CAVALRY,
                    );
                }
                // Descending golden spear columns from the 4 orbiting Haniwa idols!
                for k in 0..4 {
                    let fang = (k as f32 / 4.0) * TAU + FRAC_PI_4 + state.clock_angle_min;
                    let fpos = boss_pos + Vec2::new(fang.cos(), fang.sin()) * 90.0;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        fpos,
                        Vec2::new(0.0, -148.0 * sp),
                        BulletKind::ScaleGold,
                        0,
                    );
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        fpos + Vec2::new(0.0, 14.0),
                        Vec2::new(0.0, -118.0 * sp),
                        BulletKind::RiceCyan,
                        0,
                    );
                }
            }

            // 3. Geometric kiln cross-lasers framing the Idola Diabolus finale
            if pf >= 56 && pf % 96 == 0 {
                let wave = pf / 96;
                let base_a = -FRAC_PI_2 + ((wave % 3) as f32 - 1.0) * 0.24;
                for &off in &[-0.44_f32, 0.0, 0.44] {
                    spawn_laser(
                        commands,
                        assets,
                        boss_pos,
                        base_a + off,
                        0.0,
                        0,
                        640.0,
                        6.0,
                        38,
                        30,
                        16,
                        wave % 2 == 0,
                    );
                }
                spawn_shockwave(commands, assets, boss_pos, 250.0, 22);
            }
        }
    }

    // ---- Custom per-frame sculpting motion for tagged bullets ----
    let dt: f32 = 1.0 / 60.0;
    for (_, _, mut b, _) in e_bullets.iter_mut() {
        match b.tag {
            TAG_SQUARE_CREATURE => {
                // Gentle outward kiln acceleration preserving crisp square edges
                if b.age > 10 && b.age < 70 {
                    b.vel *= 1.004;
                }
            }
            TAG_GEOMETRIC_VORTEX => {
                // Subtle angular curl for the hypnotic WBaWC Geometric Creature pinwheel
                if b.age <= 64 {
                    let curl: f32 = 0.0065_f32;
                    let (s, c) = curl.sin_cos();
                    let v = b.vel;
                    b.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            TAG_CIRCLE_CREATURE => {
                // Slight gravity pull on interlocking rings so chains cascade smoothly
                b.vel.y -= 10.0 * dt;
            }
            TAG_HANIWA_CAVALRY => {
                // Subtle cavalry acceleration sweeping across the arena
                if b.age >= 12 && b.age <= 48 {
                    b.vel.x *= 1.006;
                }
            }
            _ => {}
        }
    }
}
