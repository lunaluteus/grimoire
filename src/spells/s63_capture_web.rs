//! #63 (2026-12-28) —
//! 罠符「捕缚之网 · 石窟蛛网 · 充满瘴气 · 原因不明的热病 ~ Sealed Youkai」
//!
//! Original Reference:
//!   Touhou 11: Subterranean Animism (东方地灵殿) Stage 1 Boss
//!   Boss: Yamame Kurodani (黑谷山女) — Bright Net in the Dark Cave (Tsuchigumo)
//!   Theme: The Sealed-Away Youkai ~ Lost Place (封じられた妖怪　～ Lost Place)
//!   Trap Sign "Capture Web" (罠符「キャプチャーウェブ」)
//!   Spider "Cave Spider's Nest" (蜘蛛「石窟の蜘蛛の巣」)
//!   Miasma Sign "Filled Miasma" (瘴符「フィルドミアズマ」)
//!   Miasma "Unexplained Fever" (瘴気「原因不明の熱病」)
//!
//! Faithful Visuals & Patterns:
//!   - Yamame Kurodani silhouette (`boss_yamame`: warm amber-ochre cave halo, honey-blonde hair
//!     with crimson-gold ribbon bow, black-and-ochre striped spider-silk dress with puff sleeves
//!     and amber web trim) + 4 orbiting Golden Spider-Web familiars (`yamame_web_orb`).
//!   - Phase 0 (HP 100% -> 75% — 罠符「キャプチャーウェブ」, `Capture Web`):
//!     * Expanding octagonal spider-web rings (`RiceWhite`, `ScaleGold`, `OrbYellow`, tag 240)
//!       that tighten briefly mid-air before snapping outward, paired with aimed amber rice bursts
//!       (`RiceGold`, `OrbOrange`).
//!   - Phase 1 (HP 75% -> 50% — 蜘蛛「石窟の蜘蛛の巣」, `Cave Spider's Nest`):
//!     * Intersecting diagonal silk-net corridors (`RiceWhite`, `ScaleOrange`, `PelletRed`,
//!       tag 241) woven between Yamame and her 4 orbiting web familiars.
//!   - Phase 2 (HP 50% -> 25% — 瘴符「フィルドミアズマ」, `Filled Miasma`):
//!     * Swirling subterranean violet-and-crimson miasma rings (`OrbViolet`, `ScaleMagenta`,
//!       `OrbRed`, tag 242) curving softly like cave mist, paired with toxic cores (`BigOrbViolet`,
//!       `OrbGreen`).
//!   - Phase 3 (HP 25% -> 0% — 瘴気「原因不明の熱病」, `Unexplained Fever`):
//!     * Feverish counter-rotating scarlet-amber and violet-gold spirals (CW tag 243 & CCW
//!       tag 244) punctuated by 4-familiar silk-web salvos (`RiceWhite`, `CardRed`, `OrbYellow`).

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_CAPTURE_WEB: u8 = 240;
const TAG_SPIDER_NEST: u8 = 241;
const TAG_FILLED_MIASMA: u8 = 242;
const TAG_FEVER_CW: u8 = 243;
const TAG_FEVER_CCW: u8 = 244;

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
    // Frame 1: deploy 4 orbiting Golden Spider-Web familiars (`yamame_web_orb`)
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 156.0);
        for k in 0..4_usize {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 90.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 90.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.yamame_web_orb.clone()),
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
        state.screen_shake = state.screen_shake.max(4.8);
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 300.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 46, 235.0, 28);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame bullet kinematics (tags 240..=244)
    for (_, tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_CAPTURE_WEB => {
                // Spider-web ring tautens briefly, then snaps crisply outward
                if eb.age >= 12 && eb.age < 24 {
                    eb.vel *= 0.92;
                } else if eb.age >= 26 && eb.age < 58 {
                    eb.vel *= 1.012;
                }
            }
            TAG_SPIDER_NEST => {
                // Steady silk threads with gentle cave-draft acceleration
                if eb.age >= 10 && eb.age < 44 {
                    eb.vel *= 1.0055;
                }
            }
            TAG_FILLED_MIASMA => {
                // Drifting miasma clouds swirling alternating CW/CCW
                if eb.age >= 8 && eb.age < 70 {
                    let sign: f32 = if ((tf.translation.x + tf.translation.y) as i32).abs() % 2 == 0 {
                        1.0
                    } else {
                        -1.0
                    };
                    let w = sign * 0.012;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.003;
                }
            }
            TAG_FEVER_CW => {
                if eb.age < 54 {
                    let w: f32 = -0.0145;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.0055;
                }
            }
            TAG_FEVER_CCW => {
                if eb.age < 54 {
                    let w: f32 = 0.0145;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.0055;
                }
            }
            _ => {}
        }
    }

    match phase {
        // =====================================================================
        // Phase 0: 罠符「キャプチャーウェブ」 (Trap Sign "Capture Web")
        // =====================================================================
        0 => {
            let t = age as f32 * 0.022;
            state.boss_target = Vec2::new(t.sin() * 98.0, 158.0 + (t * 2.0).sin() * 14.0);

            // Octagonal spider-web polygon rings expanding outward
            let web_period: u32 = match state.difficulty {
                Difficulty::Normal => 30,
                Difficulty::Hard => 22,
                Difficulty::Lunatic => 16,
            };
            if age % web_period == 0 {
                let sides: usize = 8;
                let per_side: usize = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                let rot = (age as f32) * 0.024;
                let r = 128.0 * sp;
                for s in 0..sides {
                    let a0 = rot + (s as f32 / sides as f32) * TAU;
                    let a1 = rot + ((s + 1) as f32 / sides as f32) * TAU;
                    let v0 = Vec2::new(a0.cos(), a0.sin()) * r;
                    let v1 = Vec2::new(a1.cos(), a1.sin()) * r;
                    for j in 0..per_side {
                        let u = j as f32 / per_side as f32;
                        let vel = v0.lerp(v1, u);
                        let kind = if j == 0 {
                            BulletKind::OrbYellow
                        } else if s % 2 == 0 {
                            BulletKind::RiceWhite
                        } else {
                            BulletKind::ScaleGold
                        };
                        spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_CAPTURE_WEB);
                    }
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 155.0, 12);
            }

            // Aimed amber spider-fang rice fans
            let aim_period: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 32,
                Difficulty::Lunatic => 24,
            };
            if age % aim_period == 14 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                for j in -1..=1_i32 {
                    let a = base_a + (j as f32) * 0.14;
                    let vel = Vec2::new(a.cos(), a.sin()) * (152.0 * sp);
                    let kind = if j == 0 {
                        BulletKind::OrbOrange
                    } else {
                        BulletKind::RiceGold
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }

        // =====================================================================
        // Phase 1: 蜘蛛「石窟の蜘蛛の巣」 (Spider "Cave Spider's Nest")
        // =====================================================================
        1 => {
            let t = age as f32 * 0.025;
            state.boss_target = Vec2::new(t.sin() * 110.0, 156.0 + (t * 2.0).cos() * 14.0);

            // Crossing silk-net fans woven from 4 orbiting web familiars
            let nest_period: u32 = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 16,
                Difficulty::Lunatic => 12,
            };
            if age % nest_period == 0 {
                let orbit = state.frame as f32 * 0.036;
                let rays: usize = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 6,
                };
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 90.0;
                    let base = -FRAC_PI_2 + if k % 2 == 0 { -0.32 } else { 0.32 };
                    for j in 0..rays {
                        let frac = (j as f32 / (rays - 1) as f32) - 0.5;
                        let a = base + frac * 1.45;
                        let vel = Vec2::new(a.cos(), a.sin()) * (126.0 * sp);
                        let kind = match (k + j) % 3 {
                            0 => BulletKind::RiceWhite,
                            1 => BulletKind::ScaleOrange,
                            _ => BulletKind::PelletRed,
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, TAG_SPIDER_NEST);
                    }
                }
                state.sfx_mask |= SFX_TIME_STOP;
            }
        }

        // =====================================================================
        // Phase 2: 瘴符「フィルドミアズマ」 (Miasma Sign "Filled Miasma")
        // =====================================================================
        2 => {
            let t = age as f32 * 0.023;
            state.boss_target = Vec2::new(t.sin() * 94.0, 158.0 + (t * 2.0).sin() * 14.0);

            // Expanding violet-crimson cave miasma rings
            let miasma_period: u32 = match state.difficulty {
                Difficulty::Normal => 26,
                Difficulty::Hard => 20,
                Difficulty::Lunatic => 15,
            };
            if age % miasma_period == 0 {
                let n: usize = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 20,
                    Difficulty::Lunatic => 26,
                };
                let rot = (age as f32) * 0.044;
                for k in 0..n {
                    let a = rot + (k as f32 / n as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (122.0 * sp);
                    let kind = match k % 3 {
                        0 => BulletKind::OrbViolet,
                        1 => BulletKind::ScaleMagenta,
                        _ => BulletKind::OrbRed,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_FILLED_MIASMA);
                }
            }

            // Aimed toxic violet & emerald miasma cores
            let core_period: u32 = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 36,
                Difficulty::Lunatic => 26,
            };
            if age % core_period == 18 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::BigOrbViolet,
                    boss_pos,
                    aim * (130.0 * sp),
                    0,
                );
                for j in [-1_i32, 1] {
                    let a = base_a + (j as f32) * 0.18;
                    let vel = Vec2::new(a.cos(), a.sin()) * (142.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::OrbGreen, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 160.0, 12);
            }
        }

        // =====================================================================
        // Phase 3: 瘴気「原因不明の熱病」 (Miasma "Unexplained Fever")
        // =====================================================================
        _ => {
            let t = age as f32 * 0.026;
            state.boss_target = Vec2::new(t.sin() * 92.0, 154.0 + (t * 2.0).cos() * 16.0);

            // Counter-rotating feverish scarlet-amber & violet-gold spirals
            let spiral_period: u32 = match state.difficulty {
                Difficulty::Normal => 12,
                Difficulty::Hard => 9,
                Difficulty::Lunatic => 7,
            };
            if age % spiral_period == 0 {
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 8,
                };
                let cw = -(age as f32) * 0.050;
                let ccw = (age as f32) * 0.050 + 0.30;
                for k in 0..arms {
                    let a1 = cw + (k as f32 / arms as f32) * TAU;
                    let v1 = Vec2::new(a1.cos(), a1.sin()) * (118.0 * sp);
                    let k1 = if k % 2 == 0 {
                        BulletKind::FireballRed
                    } else {
                        BulletKind::OrbOrange
                    };
                    spawn_enemy_bullet(commands, assets, k1, boss_pos, v1, TAG_FEVER_CW);

                    let a2 = ccw + (k as f32 / arms as f32) * TAU;
                    let v2 = Vec2::new(a2.cos(), a2.sin()) * (116.0 * sp);
                    let k2 = if k % 2 == 0 {
                        BulletKind::OrbViolet
                    } else {
                        BulletKind::StarGold
                    };
                    spawn_enemy_bullet(commands, assets, k2, boss_pos, v2, TAG_FEVER_CCW);
                }
            }

            // Four orbiting web familiars launching silk-and-fever aimed bursts
            let salvo_period: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 20,
            };
            if age % salvo_period == 12 {
                let orbit = state.frame as f32 * 0.04;
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 90.0;
                    let aim = (player_pos - fp).normalize_or_zero();
                    let base_a = aim.y.atan2(aim.x);
                    for j in -1..=1_i32 {
                        let a = base_a + (j as f32) * 0.14;
                        let vel = Vec2::new(a.cos(), a.sin()) * (148.0 * sp);
                        let kind = if j == 0 {
                            BulletKind::CardRed
                        } else if k % 2 == 0 {
                            BulletKind::RiceWhite
                        } else {
                            BulletKind::OrbYellow
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, 0);
                    }
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 168.0, 12);
            }
        }
    }
}
