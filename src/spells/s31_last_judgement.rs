//! #31 (2026-12-21) — 审判「十王裁判 · 彷徨大罪与最后审判 · 有罪或无罪 · 净颇梨审判 ~ Judgement of Sixty Years」
//!
//! Original Reference:
//!   Touhou 9: Phantasmagoria of Flower View (东方花映冢) Stage 9 Final Boss & Touhou 9.5 Shoot the Bullet (东方文花帖)
//!   Boss: Eiki Shiki, Yamaxanadu (四季映姬·亚玛萨那度)
//!   Judgement "Trial of the Ten Kings" (審判「十王裁判」 — StB 10-4)
//!   Guilt Sign "Wandering Sin" (罪符「彷徨える大罪」) & Judgement "Last Judgement" (審判「ラストジャッジメント」 — PoFV)
//!   Judgement "Guilty or Not Guilty" (審判「ギルティ・オワ・ノットギルティ」 — StB 10-6)
//!   Judgement "Cleansed Crystal Judgement" (審判「浄頗梨審判」 — StB 10-8)
//!
//! Faithful TH09 / TH09.5 Visuals (verified from 6 THBWiki official portrait & spell screenshots):
//!   - Eiki Shiki sprite (`boss_eiki`: Cleansed Crystal halo, emerald-jade hair, black pleated skirt,
//!     royal indigo-blue Yama tunic with 5 rose-pink buttons, gold-trimmed navy circular pauldrons,
//!     white/crimson waist tabs, puffed white sleeves with crimson/white ribbons, diagonal Rod of Remorse,
//!     and iconic Yama Magistrate Hat with white lace brim, twin upturned black-gold horns, golden
//!     Balance Scale pentagonal crest & trailing white/crimson ribbons) + twin flanking Cleansed Crystal
//!     Mirrors (`yama_mirror_orb`).
//!   - Phase 1 (HP 100% -> 75% — 審判「十王裁判」):
//!     * Crisp expanding concentric rings of luminous pure-white ovals (`CardWhite`, `RiceWhite`, `OrbFrost`,
//!       tag 246) paired with rapid aimed white-lance judgement volleys and crisp vertical verdict rays!
//!   - Phase 2 (HP 75% -> 50% — 罪符「彷徨える大罪」 & 審判「ラストジャッジメント」):
//!     * Radiating crimson-gold Rod-of-Remorse talisman rings (`CardRed`, `CardGold`, `PillRed`) interleaved
//!       with alternating concentric shells of crimson-white needles (`RiceRed`) and glowing judgement orbs
//!       (`OrbRed`, `OrbFrost`, tag 247)!
//!   - Phase 3 (HP 50% -> 25% — 審判「ギルティ・オワ・ノットギルティ」):
//!     * Exact StB 10-6 spectacle: twin Cleansed Crystal Mirrors rain giant opposing Verdict Bubbles —
//!       Guilty Crimson (`BigOrbRed`, `RoseRed`) vs. Not-Guilty Violet-Indigo (`BigOrbViolet`, `RoseBlue`) —
//!       while Eiki sweeps a massive crimson-magenta Judgement Beam flanked by crossing red & blue verdict lasers!
//!   - Phase 4 (HP 25% -> 0% — 審判「浄頗梨審判」):
//!     * Exact StB 10-8 mandala: silky phase-shifted concentric 28..36-spoke shells of scarlet-core white-halo
//!       orbs (`OrbRed`, `BigOrbRed`, `PelletRed`, tag 249) expanding from Eiki's Cleansed Crystal Mirror
//!       with subtle sinusoidal lotus curvature and solemn periodic mirror-axis beams!

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState, HALF_H, HALF_W,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const TAG_TEN_KINGS: u8 = 246;
const TAG_LAST_JUDGEMENT: u8 = 247;
const TAG_VERDICT_BUBBLE: u8 = 248;
const TAG_CRYSTAL_MANDALA: u8 = 249;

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
    // Frame 1: deploy twin flanking Cleansed Crystal Mirrors (`浄頗梨の鏡`)
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 146.0);
        for k in 0..2 {
            let ang: f32 = (k as f32) * PI;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 86.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 86.0,
                    is_cyan: k == 0,
                },
                Mesh2d(assets.yama_mirror_orb.clone()),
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
    //   0 (100%->75%): 審判「十王裁判」 (Trial of the Ten Kings)
    //   1 (75%->50%):  罪符「彷徨える大罪」 & 審判「ラストジャッジメント」
    //   2 (50%->25%):  審判「ギルティ・オワ・ノットギルティ」 (Guilty or Not Guilty)
    //   3 (25%->0%):   審判「浄頗梨審判」 (Cleansed Crystal Judgement)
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
            1 => Color::srgba(0.92, 0.24, 0.34, 0.22),
            2 => Color::srgba(0.68, 0.22, 0.94, 0.24),
            _ => Color::srgba(0.96, 0.26, 0.36, 0.24),
        };
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 340.0, 28);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 34, 225.0, 28);
        for (ent, _, _, _) in e_bullets.iter() {
            commands.entity(ent).despawn();
        }
    }

    state.clock_angle_min += 0.018;
    let pf = state.spell_phase_age;

    match phase {
        // =====================================================================
        // PHASE 1: 審判「十王裁判」 (Trial of the Ten Kings — StB 10-4)
        // =====================================================================
        0 => {
            let sway_x: f32 = (pf as f32 * 0.014).sin() * 52.0;
            state.boss_target = Vec2::new(sway_x, 142.0);

            // 1. Crisp concentric pure-white oval rings expanding from Eiki's halo (exact sc3_ten_kings.jpg!)
            let ring_period: u32 = match state.difficulty {
                Difficulty::Normal => 26,
                Difficulty::Hard => 21,
                Difficulty::Lunatic => 17,
            };
            if pf >= 10 && pf % ring_period == 0 {
                let wave = (pf / ring_period) as usize;
                let n_oval: usize = match state.difficulty {
                    Difficulty::Normal => 18,
                    Difficulty::Hard => 22,
                    Difficulty::Lunatic => 26,
                };
                let rot: f32 = (wave as f32) * 0.17;
                for k in 0..n_oval {
                    let a: f32 = (k as f32 / n_oval as f32) * TAU + rot;
                    let kind = if k % 3 == 0 {
                        BulletKind::CardWhite
                    } else if k % 2 == 0 {
                        BulletKind::RiceWhite
                    } else {
                        BulletKind::OrbFrost
                    };
                    let spd = (104.0 + (wave % 2) as f32 * 18.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_TEN_KINGS);
                }
            }

            // 2. Rapid aimed white judgement streaks (matching the fast white spears in sc3_ten_kings.jpg!)
            let lance_period: u32 = match state.difficulty {
                Difficulty::Normal => 68,
                Difficulty::Hard => 54,
                Difficulty::Lunatic => 44,
            };
            if pf >= 30 && pf % lance_period == 30 {
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                for &off in &[-0.22_f32, 0.0, 0.22] {
                    spawn_laser(
                        commands,
                        assets,
                        boss_pos,
                        aim + off,
                        0.0,
                        0,
                        580.0,
                        3.4,
                        38,
                        28,
                        14,
                        true,
                    );
                }
                for tier in 0..3 {
                    let spd = (146.0 + (tier as f32) * 26.0) * sp;
                    for &off in &[-0.14_f32, 0.0, 0.14] {
                        let a = aim + off;
                        let vel = Vec2::new(a.cos(), a.sin()) * spd;
                        spawn_enemy_bullet(commands, assets, BulletKind::RiceWhite, boss_pos, vel, 0);
                    }
                }
                spawn_shockwave(commands, assets, boss_pos, 180.0, 18);
            }
        }

        // =====================================================================
        // PHASE 2: 罪符「彷徨える大罪」 & 審判「ラストジャッジメント」 (PoFV)
        // =====================================================================
        1 => {
            let sway_x: f32 = (pf as f32 * 0.016).sin() * 58.0;
            state.boss_target = Vec2::new(sway_x, 148.0);

            // 1. Expanding rings of crimson-gold Rod-of-Remorse tablets (`彷徨える大罪` sc1_wandering_sin.png!)
            let rod_period: u32 = match state.difficulty {
                Difficulty::Normal => 44,
                Difficulty::Hard => 36,
                Difficulty::Lunatic => 30,
            };
            if pf >= 14 && pf % rod_period == 14 {
                let wave = (pf / rod_period) as usize;
                let n_rods: usize = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 22,
                };
                let rot: f32 = (wave as f32) * 0.23;
                for k in 0..n_rods {
                    let a: f32 = (k as f32 / n_rods as f32) * TAU + rot;
                    let kind = match k % 3 {
                        0 => BulletKind::CardRed,
                        1 => BulletKind::CardGold,
                        _ => BulletKind::PillRed,
                    };
                    let vel = Vec2::new(a.cos(), a.sin()) * (112.0 * sp);
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_LAST_JUDGEMENT);
                }
                spawn_shockwave(commands, assets, boss_pos, 200.0, 20);
            }

            // 2. Alternating concentric shells of crimson-rimmed white needles & white orbs (`ラストジャッジメント` sc2!)
            let ring_period: u32 = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 18,
                Difficulty::Lunatic => 15,
            };
            if pf >= 8 && pf % ring_period == 0 {
                let wave = (pf / ring_period) as usize;
                let is_needles = wave % 2 == 0;
                let n_bul: usize = match state.difficulty {
                    Difficulty::Normal => 20,
                    Difficulty::Hard => 24,
                    Difficulty::Lunatic => 28,
                };
                let rot: f32 = (wave as f32) * 0.13;
                for k in 0..n_bul {
                    let a: f32 = (k as f32 / n_bul as f32) * TAU + rot;
                    let kind = if is_needles {
                        BulletKind::RiceRed
                    } else if k % 2 == 0 {
                        BulletKind::OrbRed
                    } else {
                        BulletKind::OrbFrost
                    };
                    let spd = (if is_needles { 126.0 } else { 96.0 }) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
            }
        }

        // =====================================================================
        // PHASE 3: 審判「ギルティ・オワ・ノットギルティ」 (Guilty or Not Guilty — StB 10-6)
        // =====================================================================
        2 => {
            let sway_x: f32 = (pf as f32 * 0.012).sin() * 38.0;
            state.boss_target = Vec2::new(sway_x, 152.0);

            // 1. Massive sweeping crimson-magenta Judgement Beam + crossing Red/Blue verdict lasers (sc4_guilty_or_not.jpg!)
            let beam_period: u32 = match state.difficulty {
                Difficulty::Normal => 98,
                Difficulty::Hard => 82,
                Difficulty::Lunatic => 68,
            };
            if pf >= 24 && pf % beam_period == 24 {
                let wave = (pf / beam_period) as usize;
                let sweep_dir: f32 = if wave % 2 == 0 { 1.0 } else { -1.0 };
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                // Central heavy Judgement Beam sweeping across the verdict scale
                spawn_laser(
                    commands,
                    assets,
                    boss_pos,
                    aim - sweep_dir * 0.24,
                    sweep_dir * 0.0065,
                    48,
                    620.0,
                    7.2,
                    42,
                    44,
                    16,
                    false,
                );
                // Flanking crossing Guilty (crimson) & Not-Guilty (blue-cyan) verdict rays from left/right mirrors
                let left_m = Vec2::new((boss_pos.x - 86.0).clamp(-HALF_W + 24.0, HALF_W - 24.0), boss_pos.y);
                let right_m = Vec2::new((boss_pos.x + 86.0).clamp(-HALF_W + 24.0, HALF_W - 24.0), boss_pos.y);
                spawn_laser(commands, assets, left_m, -FRAC_PI_2 + 0.42, -0.003, 36, 620.0, 3.6, 38, 36, 14, false);
                spawn_laser(commands, assets, right_m, -FRAC_PI_2 - 0.42, 0.003, 36, 620.0, 3.6, 38, 36, 14, true);
                spawn_shockwave(commands, assets, boss_pos, 250.0, 24);
            }

            // 2. Twin opposing Giant Verdict Bubbles from left (Guilty Red) & right (Not-Guilty Violet-Blue) scales!
            let bubble_period: u32 = match state.difficulty {
                Difficulty::Normal => 26,
                Difficulty::Hard => 21,
                Difficulty::Lunatic => 17,
            };
            if pf >= 12 && pf % bubble_period == 0 {
                let wave = (pf / bubble_period) as usize;
                let swap = (wave / 4) % 2 == 1;
                let left_pos = Vec2::new((boss_pos.x - 74.0).clamp(-HALF_W + 24.0, HALF_W - 24.0), boss_pos.y);
                let right_pos = Vec2::new((boss_pos.x + 74.0).clamp(-HALF_W + 24.0, HALF_W - 24.0), boss_pos.y);
                let n_arc: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 3,
                };
                for j in -n_arc..=n_arc {
                    let spread = (j as f32) * 0.34 + ((wave as f32) * 0.19).sin() * 0.14;
                    let a_l = -FRAC_PI_2 - 0.18 + spread;
                    let a_r = -FRAC_PI_2 + 0.18 - spread;
                    let k_l = if !swap {
                        if j % 2 == 0 { BulletKind::BigOrbRed } else { BulletKind::RoseRed }
                    } else if j % 2 == 0 {
                        BulletKind::BigOrbViolet
                    } else {
                        BulletKind::RoseBlue
                    };
                    let k_r = if swap {
                        if j % 2 == 0 { BulletKind::BigOrbRed } else { BulletKind::RoseRed }
                    } else if j % 2 == 0 {
                        BulletKind::BigOrbViolet
                    } else {
                        BulletKind::RoseBlue
                    };
                    let spd = (96.0 + (j.abs() as f32) * 10.0) * sp;
                    spawn_enemy_bullet(commands, assets, k_l, left_pos, Vec2::new(a_l.cos(), a_l.sin()) * spd, TAG_VERDICT_BUBBLE);
                    spawn_enemy_bullet(commands, assets, k_r, right_pos, Vec2::new(a_r.cos(), a_r.sin()) * spd, TAG_VERDICT_BUBBLE);
                }
            }
        }

        // =====================================================================
        // PHASE 4: 審判「浄頗梨審判」 (Cleansed Crystal Judgement — StB 10-8)
        // =====================================================================
        _ => {
            state.boss_target = Vec2::new(0.0, 144.0);

            // 1. Iconic hypnotic Cleansed Crystal Mandala of scarlet-core white-halo orbs (exact sc5_crystal_mirror.jpg!)
            let shell_period: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 9,
            };
            if pf >= 10 && pf % shell_period == 0 {
                let step_i = (pf / shell_period) as usize;
                let n_spokes: usize = match state.difficulty {
                    Difficulty::Normal => 20,
                    Difficulty::Hard => 24,
                    Difficulty::Lunatic => 28,
                };
                // Smoothly oscillating phase weaves the exact translucent crystal lotus lattice!
                let phase_shift: f32 = ((step_i as f32) * 0.28).sin() * 0.16 + (step_i as f32) * 0.045;
                for k in 0..n_spokes {
                    let a: f32 = (k as f32 / n_spokes as f32) * TAU + phase_shift;
                    let kind = if step_i % 5 == 0 && k % 4 == 0 {
                        BulletKind::BigOrbRed
                    } else if k % 2 == 0 {
                        BulletKind::OrbRed
                    } else {
                        BulletKind::PelletRed
                    };
                    let spd = (102.0 + ((step_i % 3) as f32) * 12.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_CRYSTAL_MANDALA);
                }
            }

            // 2. Solemn mirror-reflection symmetry beams from the top border framing the crystal mandala
            let mirror_period: u32 = match state.difficulty {
                Difficulty::Normal => 106,
                Difficulty::Hard => 88,
                Difficulty::Lunatic => 74,
            };
            if pf >= 36 && pf % mirror_period == 36 {
                let wave = (pf / mirror_period) as usize;
                let offset_x = 92.0 + ((wave % 3) as f32) * 38.0;
                for &side in &[-1.0_f32, 1.0_f32] {
                    let bx = (side * offset_x).clamp(-HALF_W + 22.0, HALF_W - 22.0);
                    let origin = Vec2::new(bx, HALF_H + 6.0);
                    spawn_laser(
                        commands,
                        assets,
                        origin,
                        -FRAC_PI_2 - side * 0.12,
                        side * 0.0022,
                        40,
                        660.0,
                        3.6,
                        44,
                        34,
                        16,
                        true,
                    );
                }
                spawn_shockwave(commands, assets, boss_pos, 260.0, 24);
            }
        }
    }

    // Per-frame bullet kinematics for Eiki Shiki's tagged patterns (tags 246..=249)
    for (_, _, mut eb, _) in e_bullets.iter_mut() {
        if eb.frozen {
            continue;
        }
        match eb.tag {
            // Phase 2 Rod-of-Remorse tablets perform a solemn slight deceleration into crisp lanes
            TAG_LAST_JUDGEMENT => {
                if eb.age >= 18 && eb.age <= 36 {
                    eb.vel *= 0.992;
                }
            }
            // Phase 4 Cleansed Crystal Mandala rotates gently with alternating harmonic twist
            TAG_CRYSTAL_MANDALA => {
                if eb.age <= 48 {
                    let turn = 0.0075_f32 * ((pf as f32) * 0.025).sin();
                    let (s, c) = turn.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            _ => {}
        }
    }
}
