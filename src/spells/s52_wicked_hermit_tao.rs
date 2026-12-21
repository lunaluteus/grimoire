//! #52 (2026-12-21) —
//! 邪符「养小鬼 · 走火入魔 · 通灵芳香 · 道胎动 ～道～ ~ Old Yuanxian」
//!
//! Original Reference:
//!   Touhou 13: Ten Desires (东方神灵庙) Stage 4 Boss
//!   Boss: Seiga Kaku (霍青娥) — The Wicked Hermit (completes TD Stage 4–Extra lineup!)
//!   Evil Sign "Yang Xiaogui" (邪符「ヤンシャオグイ」)
//!   Demonify "Zouhuo Rumo" (入魔「ゾウフォルゥモォ」)
//!   Spirit Link "Tongling Yoshika" (通霊「トンリン芳香」)
//!   Path Sign "Tao Fetal Movement ~Tao~" (道符「タオ胎動」 / 道符「TAO胎動 ～道～」)
//!
//! Faithful Visuals (verified from THBWiki TD official portrait `portrait.png` & gameplay
//! screenshots `yangxiaogui.png`, `zouhuorumo.png`, `tongling.png`, `taofetal.png`, `taofetal_ex.png`):
//!   - Seiga Kaku sprite (`boss_seiga`: deep cerulean wavy bob & twin top hair-loops pierced
//!     diagonally by her antique bronze-gold wall-piercing hairpin with golden tassel, sheer pale
//!     floating hagoromo scarf, mint-turquoise floral ruffled dress, cream-ivory open vest with
//!     dark-indigo embroidered border, emerald waist bow with red-white camellia clasp, and red-white
//!     ankle talisman) + 4 orbiting obsidian-crimson white-core Taoist Spirit Orbs (`seiga_tao_orb`)!
//!   - Phase 0 (HP 100% -> 75% — 邪符「ヤンシャオグイ」, `yangxiaogui.png`):
//!     * Full 360-degree sunburst of bright electric-cyan spoke beams (`spawn_spark_laser` +
//!       `RiceCyan` spoke trains, tag 166) paired with flanking void-spirit orb volleys!
//!   - Phase 1 (HP 75% -> 50% — 入魔「ゾウフォルゥモォ」, `zouhuorumo.png`):
//!     * Dual-origin rings from Seiga & Yoshika's anchor below her: large luminous emerald-white
//!       `BigOrbEmerald` rings intertwined with dense golden `ScaleGold` / `CardGold` bell-rings (tag 167)!
//!   - Phase 2 (HP 50% -> 25% — 通霊「トンリン芳香」, `tongling.png`):
//!     * Wide ring of spirit anchors firing sweeping curved electric-cyan `RiceCyan` crescent streams
//!       (tag 168) paired with aimed indigo-violet `KnifeBlue` spiritual dagger barrages!
//!   - Phase 3 (HP 25% -> 0% — 道符「TAO胎動 ～道～」, `taofetal.png` & `taofetal_ex.png`):
//!     * Iconic expanding pinwheel of 8–10 obsidian-crimson spirit-void orbs (`BigOrbViolet` / `OrbFrost`)
//!       each weaving curving tangential `RiceCyan` & `OrbCyan` comet-ribbons (tag 169) around Seiga!

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, spawn_spark_laser,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_YANG_SPOKE: u8 = 166;
const TAG_ZOUHUO_GOLD: u8 = 167;
const TAG_TONGLING_ARC: u8 = 168;
const TAG_TAO_FETAL_CURVE: u8 = 169;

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
    // Frame 1: deploy 4 orbiting obsidian-crimson white-core Taoist Spirit Orbs (`seiga_tao_orb`)
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 148.0);
        for k in 0..4_usize {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 92.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 92.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.seiga_tao_orb.clone()),
                MeshMaterial2d(assets.mat_white.clone()),
                Transform::from_xyz(p.x, p.y, 7.6),
            ));
        }
    }

    let sp: f32 = match state.difficulty {
        Difficulty::Normal => 0.92,
        Difficulty::Hard => 1.08,
        Difficulty::Lunatic => 1.24,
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
        state.screen_shake = state.screen_shake.max(5.2);
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 290.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 44, 240.0, 30);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame bullet kinematics (tags 166..=169)
    for (_, _, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_YANG_SPOKE => {
                // Crisp accelerating cyan beam-train spokes (`yangxiaogui.png`!)
                if eb.age >= 10 && eb.age < 34 {
                    eb.vel *= 1.022;
                }
            }
            TAG_ZOUHUO_GOLD => {
                // Gentle swirling golden bell spiral from Seiga & Yoshika (`zouhuorumo.png`!)
                if eb.age >= 8 && eb.age < 58 {
                    let turn: f32 = 0.011;
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            TAG_TONGLING_ARC => {
                // Sweeping curved cyan crescent scythes (`tongling.png`!)
                if eb.age >= 6 && eb.age < 64 {
                    let turn: f32 = -0.022;
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.008;
                }
            }
            TAG_TAO_FETAL_CURVE => {
                // Iconic Tao Fetal Movement curving tangential comet-tails (`taofetal_ex.png`!)
                if eb.age >= 8 && eb.age < 70 {
                    let turn: f32 = 0.024;
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.007;
                }
            }
            _ => {}
        }
    }

    let t = age as f32;

    match phase {
        // =====================================================================
        // PHASE 0 — 邪符「ヤンシャオグイ」 (`yangxiaogui.png`)
        // =====================================================================
        0 => {
            state.boss_target = Vec2::new((t * 0.014).sin() * 84.0, 150.0 + (t * 0.020).cos() * 18.0);

            // Radial 360-degree electric-cyan sunburst beams (`yangxiaogui.png`!)
            let beam_cycle: u32 = 104;
            let local = age % beam_cycle;
            let step_c = age / beam_cycle;
            if local == 12 {
                let n_beams: usize = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 12,
                };
                let off = (step_c as f32) * 0.27;
                let dir: f32 = if step_c % 2 == 0 { 1.0 } else { -1.0 };
                for k in 0..n_beams {
                    let a = off + (k as f32 / n_beams as f32) * TAU;
                    spawn_spark_laser(
                        commands,
                        assets,
                        boss_pos,
                        a,
                        0.0014 * dir * sp,
                        0, // cyan laser
                        700.0,
                        12.0,
                        24,
                        46,
                        14,
                    );
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 260.0, 22);
            }
            if local == 36 {
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            // Dense cyan spoke trains + flanking dark-halo white-core spirit orbs (`yangxiaogui.png`!)
            let spoke_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 17,
                Difficulty::Lunatic => 13,
            };
            if age % spoke_cadence == 0 {
                let n_s: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                let base_a = t * 0.036;
                for k in 0..n_s {
                    let a = base_a + (k as f32 / n_s as f32) * TAU;
                    let kind = if k % 2 == 0 {
                        BulletKind::RiceCyan
                    } else {
                        BulletKind::OrbCyan
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 20.0,
                        Vec2::new(a.cos(), a.sin()) * (104.0 * sp),
                        TAG_YANG_SPOKE,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 1 — 入魔「ゾウフォルゥモォ」 (`zouhuorumo.png`)
        // =====================================================================
        1 => {
            state.boss_target = Vec2::new((t * 0.016).sin() * 76.0, 156.0 + (t * 0.024).cos() * 18.0);
            // Companion Yoshika anchor hovering directly below Seiga (`zouhuorumo.png`!)
            let yoshika_pos = Vec2::new(boss_pos.x * 0.55, boss_pos.y - 135.0);

            // Large emerald-mint white-core `BigOrbEmerald` rings from Seiga
            let orb_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 58,
                Difficulty::Hard => 46,
                Difficulty::Lunatic => 36,
            };
            if age % orb_cadence == 10 {
                let n_e: usize = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 12,
                };
                let off = t * 0.04;
                for k in 0..n_e {
                    let a = off + (k as f32 / n_e as f32) * TAU;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::BigOrbEmerald,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 26.0,
                        Vec2::new(a.cos(), a.sin()) * (92.0 * sp),
                        0,
                    );
                }
                spawn_shockwave(commands, assets, boss_pos, 210.0, 20);
            }

            // Dense golden bell/scale rings (`ScaleGold` & `CardGold`) from BOTH Seiga & Yoshika!
            let gold_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 26,
                Difficulty::Hard => 20,
                Difficulty::Lunatic => 16,
            };
            if age % gold_cadence == 0 {
                let n_g: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                let origin = if (age / gold_cadence) % 2 == 0 {
                    yoshika_pos
                } else {
                    boss_pos
                };
                let off = t * 0.055;
                for k in 0..n_g {
                    let a = off + (k as f32 / n_g as f32) * TAU;
                    let kind = if k % 3 == 0 {
                        BulletKind::CardGold
                    } else {
                        BulletKind::ScaleGold
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        origin + Vec2::new(a.cos(), a.sin()) * 16.0,
                        Vec2::new(a.cos(), a.sin()) * (112.0 * sp),
                        TAG_ZOUHUO_GOLD,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 2 — 通霊「トンリン芳香」 (`tongling.png`)
        // =====================================================================
        2 => {
            state.boss_target = Vec2::new((t * 0.018).sin() * 96.0, 148.0 + (t * 0.022).cos() * 20.0);
            let center = Vec2::new(0.0, 96.0);

            // 6 orbiting spirit anchors firing sweeping curved cyan scythe-ribbons (`tongling.png`!)
            let arc_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 8,
            };
            if age % arc_cadence == 0 {
                let nodes: usize = 6;
                let ring_r: f32 = 122.0;
                let spin = t * 0.026;
                for k in 0..nodes {
                    let a = spin + (k as f32 / nodes as f32) * TAU;
                    let anchor = center + Vec2::new(a.cos(), a.sin()) * ring_r;
                    let dir = a + 2.35; // tangential inward-sweeping scythe angle!
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::RiceCyan,
                        anchor,
                        Vec2::new(dir.cos(), dir.sin()) * (118.0 * sp),
                        TAG_TONGLING_ARC,
                    );
                }
            }

            // Aimed indigo-violet spiritual daggers (`KnifeBlue`) raining from Seiga (`tongling.png`!)
            let knife_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 26,
            };
            if age % knife_cadence == 18 {
                let to_p = (player_pos - boss_pos).normalize_or_zero();
                let aim = to_p.y.atan2(to_p.x);
                let half_n: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                for j in -half_n..=half_n {
                    let a = aim + (j as f32) * 0.14;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::KnifeBlue,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * (152.0 * sp),
                        0,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 3 — 道符「TAO胎動 ～道～」 (`taofetal.png` & `taofetal_ex.png`)
        // =====================================================================
        _ => {
            state.boss_target = Vec2::new((t * 0.013).sin() * 54.0, 124.0 + (t * 0.019).cos() * 20.0);

            // Expanding obsidian-crimson Taiji spirit-orb rings (`BigOrbViolet` + `OrbFrost`)!
            let ring_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 76,
                Difficulty::Hard => 62,
                Difficulty::Lunatic => 50,
            };
            if age % ring_cadence == 12 {
                let n_orbs: usize = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 12,
                };
                let off = t * 0.042;
                for k in 0..n_orbs {
                    let a = off + (k as f32 / n_orbs as f32) * TAU;
                    let kind = if k % 2 == 0 {
                        BulletKind::BigOrbViolet
                    } else {
                        BulletKind::OrbFrost
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 28.0,
                        Vec2::new(a.cos(), a.sin()) * (86.0 * sp),
                        0,
                    );
                }
                state.screen_shake = state.screen_shake.max(4.8);
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 310.0, 26);
            }

            // Iconic curving electric-cyan Tao Fetal Movement comet-ribbons (`taofetal_ex.png`!)
            let tao_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 11,
                Difficulty::Hard => 8,
                Difficulty::Lunatic => 6,
            };
            if age % tao_cadence == 0 {
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 12,
                };
                let spin = -t * 0.048;
                for k in 0..arms {
                    let a = spin + (k as f32 / arms as f32) * TAU;
                    let spd = (102.0 + ((k % 2) as f32) * 26.0) * sp;
                    let kind = match k % 3 {
                        0 => BulletKind::RiceCyan,
                        1 => BulletKind::OrbCyan,
                        _ => BulletKind::ScaleBlue,
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 32.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        TAG_TAO_FETAL_CURVE,
                    );
                }
            }
        }
    }
}
