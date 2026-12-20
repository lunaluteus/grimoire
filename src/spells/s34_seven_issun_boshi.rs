//! #34 (2026-12-21) — 辉针「小人的荆棘路 · 妖剑辉针剑 · 进击的小人 · 七个一寸法师 ~ Little Princess」
//!
//! Original Reference:
//!   Touhou 14: Double Dealing Character (东方辉针城) Stage 6 Final Boss
//!   Boss: Shinmyoumaru Sukuna (少名针妙丸)
//!   Small Bullet "Inchling's Path" (小弾「小人の道」) & "Inchling's Thorny Path" (小弾「小人の茨道」)
//!   Youkai Sword "Shining Needle Sword" (妖剣「輝針剣」)
//!   "Attack on Dwarf" (「進撃の小人」)
//!   "Seven Issun-Boshi" (「七人の一寸法師」)
//!
//! Faithful Visuals (verified from 6 THBWiki DDC official portrait & gameplay screenshots):
//!   - Shinmyoumaru Sukuna sprite (`boss_shinmyoumaru`: crimson-violet miracle aura, salmon-vermilion
//!     autumn-leaf kimono with black/gold criss-cross obi, gleaming silver Sewing Needle in right hand,
//!     golden-green pine-motif Miracle Mallet with lime tassel cords in left hand, short periwinkle-indigo
//!     hair, and upside-down black lacquer soup bowl hat with vermilion interior & golden crescent moon)
//!     + 4 orbiting `mallet_orb` Miracle Mallet reversing sigils.
//!   - Phase 1 (HP 100% -> 75% — 小弾「小人の道」 & 小弾「小人の茨道」):
//!     * Dense concentric ivory-white pearl rings (`OrbFrost`, `TAG_INCHLING_RING`) expanding outward
//!       with a crisp safe-lane corridor aimed toward the player, threaded down the middle by emerald
//!       thorn orbs (`OrbGreen`, `TAG_INCHLING_THORN`)!
//!   - Phase 2 (HP 75% -> 50% — 妖剣「輝針剣」):
//!     * Shimmering cobalt-blue glowing sword/needle blades (`KnifeBlue`, `TAG_SHINING_NEEDLE`) fanning
//!       out in twin crescent halos around Shinmyoumaru, pausing briefly to charge before surging outward
//!       alongside twin converged aimed needle spears!
//!   - Phase 3 (HP 50% -> 25% — 「進撃の小人」):
//!     * Expanding 4-quadrant segmented scarlet-red rice-petal arcs (`RiceRed`, `TAG_ATTACK_ARC`)
//!       punctuated by 4 massive radiant violet/crimson miracle spheres (`BigOrbViolet`, `BigOrbRed`)!
//!   - Phase 4 (HP 25% -> 0% — 「七人の一寸法師」):
//!     * Iconic TH14 Final Spell Card: 7-segment RAINBOW expanding rings of scales/arrowheads
//!       (`ScaleBlue`, `ScaleGreen`, `ScaleGold`, `ScaleOrange`, `ScaleRed`, `ScaleMagenta`, `OrbCyan`,
//!       `TAG_SEVEN_RAINBOW`) separated at all 7 rainbow junctions by massive glowing emerald-haloed
//!       miracle orbs (`BigOrbEmerald`) alternating CW/CCW rotations!

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_4, TAU};

const TAG_INCHLING_RING: u8 = 214;
const TAG_SHINING_NEEDLE: u8 = 215;
const TAG_ATTACK_ARC: u8 = 216;
const TAG_SEVEN_RAINBOW: u8 = 217;

/// Shortest signed angular distance in `[-PI, PI]`.
fn angle_diff(a: f32, b: f32) -> f32 {
    let mut d = (a - b) % TAU;
    if d > std::f32::consts::PI {
        d -= TAU;
    } else if d < -std::f32::consts::PI {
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
    // Frame 1: deploy 4 orbiting Miracle Mallet reversing sigils around Shinmyoumaru
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 142.0);
        for k in 0..4 {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_4;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 86.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 86.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.mallet_orb.clone()),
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
    //   0 (100%->75%): 小弾「小人の道」 & 小弾「小人の茨道」 (Inchling's Thorny Path)
    //   1 (75%->50%):  妖剣「輝針剣」 (Shining Needle Sword)
    //   2 (50%->25%):  「進撃の小人」 (Attack on Dwarf)
    //   3 (25%->0%):   「七人の一寸法師」 (Seven Issun-Boshi)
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
            1 => Color::srgba(0.28, 0.45, 1.0, 0.24),
            2 => Color::srgba(1.0, 0.22, 0.36, 0.24),
            _ => Color::srgba(0.24, 0.96, 0.52, 0.24),
        };
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 345.0, 28);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 38, 235.0, 28);
        for (ent, _, _, _) in e_bullets.iter() {
            commands.entity(ent).despawn();
        }
    }

    state.clock_angle_min += 0.022;
    let pf = state.spell_phase_age;

    match phase {
        // =====================================================================
        // PHASE 0 (100% -> 75%): 小弾「小人の道」 & 小弾「小人の茨道」
        // Dense white pearl rings with a narrow player-aimed corridor + emerald thorns!
        // =====================================================================
        0 => {
            let drift_x: f32 = ((pf as f32) * 0.012).sin() * 44.0;
            state.boss_target = Vec2::new(drift_x, 148.0);

            let ring_period: u32 = match state.difficulty {
                Difficulty::Normal => 30,
                Difficulty::Hard => 24,
                Difficulty::Lunatic => 19,
            };
            if pf >= 14 && pf % ring_period == 0 {
                let wave = pf / ring_period;
                let n_ring: u32 = match state.difficulty {
                    Difficulty::Normal => 36,
                    Difficulty::Hard => 44,
                    Difficulty::Lunatic => 52,
                };
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                let gap_half: f32 = match state.difficulty {
                    Difficulty::Normal => 0.145,
                    Difficulty::Hard => 0.125,
                    Difficulty::Lunatic => 0.108,
                };
                let speed = 132.0 * sp;
                for i in 0..n_ring {
                    let a = (i as f32 / n_ring as f32) * TAU + (wave as f32) * 0.04;
                    if angle_diff(a, aim).abs() < gap_half {
                        continue;
                    }
                    let pos = boss_pos + Vec2::new(a.cos(), a.sin()) * 20.0;
                    let vel = Vec2::new(a.cos(), a.sin()) * speed;
                    spawn_enemy_bullet(commands, assets, BulletKind::OrbFrost, pos, vel, TAG_INCHLING_RING);
                }
                // Emerald thorns (`OrbGreen`) threading straight down the inchling's narrow path!
                let thorn_count: i32 = match state.difficulty {
                    Difficulty::Normal => 1,
                    Difficulty::Hard => 2,
                    Difficulty::Lunatic => 3,
                };
                for k in 0..thorn_count {
                    let off = ((k as f32) - ((thorn_count - 1) as f32) * 0.5) * 0.042;
                    let a = aim + off;
                    let v = (146.0 + (k as f32) * 14.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbGreen,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 16.0,
                        Vec2::new(a.cos(), a.sin()) * v,
                        0,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 1 (75% -> 50%): 妖剣「輝針剣」 (Shining Needle Sword)
        // Cobalt-blue sword halos pausing briefly to charge + twin aimed needle spears!
        // =====================================================================
        1 => {
            let drift_x: f32 = ((pf as f32) * 0.016).sin() * 68.0;
            state.boss_target = Vec2::new(drift_x, 146.0);

            let halo_period: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 27,
            };
            if pf >= 14 && pf % halo_period == 0 {
                let wave = pf / halo_period;
                let n_swords: u32 = match state.difficulty {
                    Difficulty::Normal => 22,
                    Difficulty::Hard => 28,
                    Difficulty::Lunatic => 34,
                };
                let spin = (wave as f32) * 0.27;
                for i in 0..n_swords {
                    let a = spin + (i as f32 / n_swords as f32) * TAU;
                    let pos = boss_pos + Vec2::new(a.cos(), a.sin()) * 32.0;
                    // Launch slow then accelerate sharply (`TAG_SHINING_NEEDLE`)!
                    let vel = Vec2::new(a.cos(), a.sin()) * (72.0 * sp);
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::KnifeBlue,
                        pos,
                        vel,
                        TAG_SHINING_NEEDLE,
                    );
                }
                // Twin converged gleaming blue-white needle spear stream straight toward player
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                for &side in &[-1.0_f32, 1.0] {
                    let perp = Vec2::new(-aim.sin(), aim.cos()) * (side * 16.0);
                    for layer in 0..3 {
                        let v = (158.0 + (layer as f32) * 26.0) * sp;
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            BulletKind::KnifeBlue,
                            boss_pos + perp,
                            Vec2::new(aim.cos(), aim.sin()) * v,
                            0,
                        );
                    }
                }
                spawn_shockwave(commands, assets, boss_pos, 195.0, 18);
            }
        }

        // =====================================================================
        // PHASE 2 (50% -> 25%): 「進撃の小人」 (Attack on Dwarf)
        // 4-quadrant scarlet rice arcs punctuated by 4 giant violet/crimson miracle orbs!
        // =====================================================================
        2 => {
            let drift_x: f32 = ((pf as f32) * 0.015).sin() * 58.0;
            state.boss_target = Vec2::new(drift_x, 144.0);

            let arc_period: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 29,
                Difficulty::Lunatic => 23,
            };
            if pf >= 14 && pf % arc_period == 0 {
                let wave = pf / arc_period;
                let base_rot = (wave as f32) * 0.34 * if wave % 2 == 0 { 1.0 } else { -1.0 };
                let per_arc: u32 = match state.difficulty {
                    Difficulty::Normal => 9,
                    Difficulty::Hard => 11,
                    Difficulty::Lunatic => 13,
                };
                // 4 cardinal giant miracle orbs + 4 dense scarlet rice arcs spanning between them!
                for q in 0..4 {
                    let q_ang = base_rot + (q as f32 / 4.0) * TAU;
                    let orb_kind = if (wave + q) % 2 == 0 {
                        BulletKind::BigOrbViolet
                    } else {
                        BulletKind::BigOrbRed
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        orb_kind,
                        boss_pos + Vec2::new(q_ang.cos(), q_ang.sin()) * 28.0,
                        Vec2::new(q_ang.cos(), q_ang.sin()) * (118.0 * sp),
                        0,
                    );
                    // Dense scarlet arc between q_ang + 0.16 and q_ang + PI/2 - 0.16
                    let arc_start = q_ang + 0.16;
                    let arc_span = (TAU / 4.0) - 0.32;
                    for j in 0..per_arc {
                        let frac = j as f32 / (per_arc - 1).max(1) as f32;
                        let a = arc_start + frac * arc_span;
                        let pos = boss_pos + Vec2::new(a.cos(), a.sin()) * 26.0;
                        let vel = Vec2::new(a.cos(), a.sin()) * (134.0 * sp);
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            BulletKind::RiceRed,
                            pos,
                            vel,
                            TAG_ATTACK_ARC,
                        );
                    }
                }
            }

            // Reversing miracle-mallet cyan/magenta lasers every 84 frames
            if pf >= 42 && pf % 84 == 0 {
                let wave = pf / 84;
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                for &off in &[-0.38_f32, 0.38] {
                    spawn_laser(
                        commands,
                        assets,
                        boss_pos,
                        aim + off,
                        0.0,
                        0,
                        620.0,
                        5.6,
                        38,
                        28,
                        14,
                        wave % 2 == 0,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 3 (25% -> 0%): 「七人の一寸法師」 (Seven Issun-Boshi — TH14 Finale!)
        // 7-segment RAINBOW expanding scale rings + 7 giant glowing emerald miracle orbs!
        // =====================================================================
        _ => {
            let drift_x: f32 = ((pf as f32) * 0.014).sin() * 52.0;
            state.boss_target = Vec2::new(drift_x, 146.0);

            let seven_period: u32 = match state.difficulty {
                Difficulty::Normal => 40,
                Difficulty::Hard => 32,
                Difficulty::Lunatic => 26,
            };
            if pf >= 14 && pf % seven_period == 0 {
                let wave = pf / seven_period;
                let rainbow: [BulletKind; 7] = [
                    BulletKind::ScaleBlue,
                    BulletKind::ScaleGreen,
                    BulletKind::ScaleGold,
                    BulletKind::ScaleOrange,
                    BulletKind::ScaleRed,
                    BulletKind::ScaleMagenta,
                    BulletKind::RiceCyan,
                ];
                let per_seg: u32 = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 7,
                    Difficulty::Lunatic => 9,
                };
                let base_rot = (wave as f32) * 0.29 * if wave % 2 == 0 { 1.0 } else { -1.0 };
                let seg_angle = TAU / 7.0;
                for s in 0..7 {
                    let j_ang = base_rot + (s as f32) * seg_angle;
                    // 7 Giant glowing emerald-haloed miracle orbs at the 7 rainbow junctions!
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::BigOrbEmerald,
                        boss_pos + Vec2::new(j_ang.cos(), j_ang.sin()) * 30.0,
                        Vec2::new(j_ang.cos(), j_ang.sin()) * (112.0 * sp),
                        0,
                    );
                    // Vivid rainbow scale arc spanning each of the 7 Issun-Boshi sectors
                    let kind = rainbow[s];
                    let arc_start = j_ang + 0.13;
                    let arc_span = seg_angle - 0.26;
                    for j in 0..per_seg {
                        let frac = j as f32 / (per_seg - 1).max(1) as f32;
                        let a = arc_start + frac * arc_span;
                        let pos = boss_pos + Vec2::new(a.cos(), a.sin()) * 26.0;
                        let vel = Vec2::new(a.cos(), a.sin()) * (138.0 * sp);
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            pos,
                            vel,
                            TAG_SEVEN_RAINBOW,
                        );
                    }
                }
                spawn_shockwave(commands, assets, boss_pos, 240.0, 20);
            }

            // Aimed silver sewing-needle bursts from orbiting Miracle Mallet familiars
            if pf >= 34 && pf % 52 == 0 {
                let wave = pf / 52;
                let k = (wave % 4) as usize;
                let fang = (k as f32 / 4.0) * TAU + FRAC_PI_4 + state.clock_angle_min;
                let fpos = boss_pos + Vec2::new(fang.cos(), fang.sin()) * 86.0;
                let aim = (player_pos - fpos).y.atan2((player_pos - fpos).x);
                for j in -1_i32..=1 {
                    let a = aim + (j as f32) * 0.15;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::KnifeBlue,
                        fpos,
                        Vec2::new(a.cos(), a.sin()) * (154.0 * sp),
                        0,
                    );
                }
            }
        }
    }

    // ---- Custom per-frame Miracle Mallet motion for tagged bullets ----
    for (_, _, mut b, _) in e_bullets.iter_mut() {
        match b.tag {
            TAG_INCHLING_RING => {
                // Smooth rhythmic breathing expansion of the pearl rings
                if b.age > 8 && b.age < 42 {
                    b.vel *= 1.003;
                }
            }
            TAG_SHINING_NEEDLE => {
                // Brief charge pause (`age 12..24`), then crisp gleaming surge (`age 26..48`)!
                if b.age >= 12 && b.age <= 24 {
                    b.vel *= 0.945;
                } else if b.age >= 26 && b.age <= 50 {
                    b.vel *= 1.055;
                }
            }
            TAG_ATTACK_ARC => {
                // Subtle spiral curl on the 4-quadrant scarlet arcs
                if b.age <= 48 {
                    let curl: f32 = 0.0055_f32;
                    let (s, c) = curl.sin_cos();
                    let v = b.vel;
                    b.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            TAG_SEVEN_RAINBOW => {
                // Alternating gentle spiral swirl for the 7-color rainbow Issun-Boshi rings
                if b.age <= 54 {
                    let curl: f32 = 0.0062_f32 * if (pf / 80) % 2 == 0 { 1.0 } else { -1.0 };
                    let (s, c) = curl.sin_cos();
                    let v = b.vel;
                    b.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            _ => {}
        }
    }
}
