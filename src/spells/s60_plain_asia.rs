//! #60 (2026-12-25) —
//! 产灵「第一金字塔 · 幻想乡传说 · 三种神器 · 旧史秘史 ~ Plain Asia」
//!
//! Original Reference:
//!   Touhou 8: Imperishable Night (东方永夜抄) Stage 3 Boss
//!   Boss: Keine Kamishirasawa (上白泽慧音) — Half-Beast of Knowledge and History
//!   Theme: Plain Asia (プレインエイジア)
//!   Origin Sign "First Pyramid" (产灵「ファーストピラミッド」)
//!   Origin Sign "Ephemerality 137" (始符「エフェメラリティ137」)
//!   National Structure "Three Sacred Treasures" (国体「三種の神器」)
//!   Future "Gods' Realm ~ Takamagahara" (未来「高天原」)
//!
//! Milestone Note:
//!   #60 completes 100% of Touhou 8: Imperishable Night (Wriggle, Mystia, Keine, Reimu, Marisa,
//!   Reisen, Eirin, Kaguya, Mokou) AND 100% of the entire classic Windows trilogy (EoSD + PCB + IN)!
//!
//! Faithful Visuals & Patterns:
//!   - Keine Kamishirasawa silhouette (`boss_keine`: iconic tall royal-blue temple-roof hat with
//!     crimson-gold bow, flowing silver-azure hair, crisp white blouse with scarlet bow tie, deep
//!     indigo scholar dress with white pleated hem, framed by a full-moon Hakutaku halo) + 4
//!     orbiting Sacred-History Mirror familiars (`keine_history_orb`).
//!   - Phase 0 (HP 100% -> 75% — 产灵「ファーストピラミッド」, `First Pyramid`):
//!     * Expanding equilateral pyramid rings (`ScaleBlue`, `RiceWhite`, `StarGold`, tag 225) with
//!       sharp geometric apexes drifting smoothly outward, paired with aimed sapphire orbs
//!       (`OrbBlue`, `OrbCyan`).
//!   - Phase 1 (HP 75% -> 50% — 始符「エフェメラリティ137」, `Ephemerality 137`):
//!     * Historical-annal seal rings (`OrbRed`, `OrbBlue`, `CardWhite`, tag 226) that expand,
//!       suspend briefly in timeless stasis, then bifurcate into alternating CW/CCW timelines.
//!   - Phase 2 (HP 50% -> 25% — 国体「三種の神器」, `Three Sacred Treasures`):
//!     * Tripartite sacred volley combining curving azure sword-blades (`KnifeBlue`, `RiceCyan`,
//!       tag 227), golden Yata-mirror rings (`CardGold`, `StarGold`), and emerald-crimson
//!       magatama jewel orbs (`BigOrbEmerald`, `OrbRed`) from the 4 orbiting history mirrors.
//!   - Phase 3 (HP 25% -> 0% — 未来「高天原 ~ Takamagahara」):
//!     * Full-moon Hakutaku finale: counter-rotating sapphire-gold & crimson-emerald celestial
//!       history spirals (CW tag 228 & CCW tag 229) paired with 4-mirror talisman-and-blade
//!       salvos (`CardGold`, `KnifeBlue`, `StarGold`).

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_PYRAMID_EDGE: u8 = 225;
const TAG_EPHEMERALITY: u8 = 226;
const TAG_SACRED_SWORD: u8 = 227;
const TAG_TAKAMAGAHARA_CW: u8 = 228;
const TAG_TAKAMAGAHARA_CCW: u8 = 229;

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
    // Frame 1: deploy 4 orbiting Sacred-History Mirror familiars (`keine_history_orb`)
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 156.0);
        for k in 0..4_usize {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 94.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 94.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.keine_history_orb.clone()),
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
        state.screen_shake = state.screen_shake.max(5.0);
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 305.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 48, 240.0, 28);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame bullet kinematics (tags 225..=229)
    for (_, tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_PYRAMID_EDGE => {
                // Crisp geometric acceleration preserving the equilateral triangle silhouette
                if eb.age >= 10 && eb.age < 42 {
                    eb.vel *= 1.0075;
                }
            }
            TAG_EPHEMERALITY => {
                // Timeless history freeze followed by twin-branch historical bifurcation!
                if eb.age >= 14 && eb.age < 32 {
                    eb.vel *= 0.88;
                } else if eb.age == 34 {
                    let dir = eb.vel.normalize_or_zero();
                    let d = if dir.length_squared() > 0.01 {
                        dir
                    } else {
                        Vec2::new(0.0, -1.0)
                    };
                    let parity = ((tf.translation.x + tf.translation.y) as i32).abs() % 2;
                    let turn: f32 = if parity == 0 { 0.48 } else { -0.48 };
                    let (s, c) = turn.sin_cos();
                    let nd = Vec2::new(d.x * c - d.y * s, d.x * s + d.y * c);
                    eb.vel = nd * (148.0 * sp);
                } else if eb.age > 34 && eb.age < 66 {
                    eb.vel *= 1.005;
                }
            }
            TAG_SACRED_SWORD => {
                // Graceful inward-curving Kusanagi sword sweep
                if eb.age < 54 {
                    let sign: f32 = if tf.translation.x >= boss_pos.x { -1.0 } else { 1.0 };
                    let w: f32 = sign * 0.009;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.005;
                }
            }
            TAG_TAKAMAGAHARA_CW => {
                if eb.age < 52 {
                    let w: f32 = -0.0145;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.005;
                }
            }
            TAG_TAKAMAGAHARA_CCW => {
                if eb.age < 52 {
                    let w: f32 = 0.0145;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.005;
                }
            }
            _ => {}
        }
    }

    match phase {
        // =====================================================================
        // Phase 0: 产灵「ファーストピラミッド」 (Origin Sign "First Pyramid")
        // =====================================================================
        0 => {
            let t = age as f32 * 0.022;
            state.boss_target = Vec2::new(t.sin() * 100.0, 158.0 + (t * 2.0).sin() * 14.0);

            // Expanding rotating equilateral pyramids (3-sided polygonal bullet waves!)
            let pyr_period: u32 = match state.difficulty {
                Difficulty::Normal => 30,
                Difficulty::Hard => 22,
                Difficulty::Lunatic => 16,
            };
            if age % pyr_period == 0 {
                let per_side: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 7,
                    Difficulty::Lunatic => 9,
                };
                let rot = (age as f32) * 0.025 + FRAC_PI_2;
                let base_r = 128.0 * sp;
                for side in 0..3_usize {
                    let a0 = rot + (side as f32 / 3.0) * TAU;
                    let a1 = rot + ((side + 1) as f32 / 3.0) * TAU;
                    let v0 = Vec2::new(a0.cos(), a0.sin()) * base_r;
                    let v1 = Vec2::new(a1.cos(), a1.sin()) * base_r;
                    for j in 0..per_side {
                        let frac = j as f32 / per_side as f32;
                        let vel = v0.lerp(v1, frac);
                        let kind = if j == 0 {
                            BulletKind::StarGold
                        } else if j % 2 == 0 {
                            BulletKind::ScaleBlue
                        } else {
                            BulletKind::RiceWhite
                        };
                        spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_PYRAMID_EDGE);
                    }
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            // Aimed sapphire-cyan history orbs
            let orb_period: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 32,
                Difficulty::Lunatic => 24,
            };
            if age % orb_period == 16 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                let half: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                for i in -half..=half {
                    let a = base_a + (i as f32) * 0.14;
                    let vel = Vec2::new(a.cos(), a.sin()) * (148.0 * sp);
                    let kind = if i.abs() % 2 == 0 {
                        BulletKind::OrbBlue
                    } else {
                        BulletKind::OrbCyan
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 145.0, 12);
            }
        }

        // =====================================================================
        // Phase 1: 始符「エフェメラリティ137」 (Origin Sign "Ephemerality 137")
        // =====================================================================
        1 => {
            let t = age as f32 * 0.024;
            state.boss_target = Vec2::new(t.sin() * 98.0, 152.0 + (t * 1.5).cos() * 18.0);

            // Concentric scarlet-sapphire history seals that pause and bifurcate
            let seal_period: u32 = match state.difficulty {
                Difficulty::Normal => 34,
                Difficulty::Hard => 26,
                Difficulty::Lunatic => 20,
            };
            if age % seal_period == 0 {
                let n: usize = match state.difficulty {
                    Difficulty::Normal => 16,
                    Difficulty::Hard => 22,
                    Difficulty::Lunatic => 28,
                };
                let rot = (age as f32) * 0.029;
                for k in 0..n {
                    let a = rot + (k as f32 / n as f32) * TAU;
                    let spd = (178.0 + (k % 2) as f32 * 24.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = match k % 3 {
                        0 => BulletKind::OrbRed,
                        1 => BulletKind::OrbBlue,
                        _ => BulletKind::CardWhite,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_EPHEMERALITY);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
                spawn_shockwave(commands, assets, boss_pos, 165.0, 14);
            }

            // Twin flanking golden scroll talismans from opposing history mirrors
            let scroll_period: u32 = match state.difficulty {
                Difficulty::Normal => 30,
                Difficulty::Hard => 22,
                Difficulty::Lunatic => 16,
            };
            if age % scroll_period == 14 {
                let orbit = state.frame as f32 * 0.036;
                for k in 0..2_usize {
                    let ang = orbit + (k as f32) * std::f32::consts::PI;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 94.0;
                    let aim = (player_pos - fp).normalize_or_zero();
                    let base_a = aim.y.atan2(aim.x);
                    for j in -1..=1_i32 {
                        let a = base_a + (j as f32) * 0.15;
                        let vel = Vec2::new(a.cos(), a.sin()) * (140.0 * sp);
                        let kind = if j == 0 {
                            BulletKind::CardGold
                        } else {
                            BulletKind::RiceCyan
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, 0);
                    }
                }
            }
        }

        // =====================================================================
        // Phase 2: 国体「三種の神器」 (National Structure "Three Sacred Treasures")
        // =====================================================================
        2 => {
            let t = age as f32 * 0.023;
            state.boss_target = Vec2::new(t.sin() * 108.0, 152.0 + (t * 2.0).sin() * 16.0);

            // 1) Kusanagi Sword — alternating sweeping azure blade fans
            let sword_period: u32 = match state.difficulty {
                Difficulty::Normal => 20,
                Difficulty::Hard => 15,
                Difficulty::Lunatic => 11,
            };
            if age % sword_period == 0 {
                let side: f32 = if (age / sword_period) % 2 == 0 { -1.0 } else { 1.0 };
                let n_blades: usize = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                for k in 0..n_blades {
                    let frac = k as f32 / (n_blades - 1) as f32;
                    let a = -FRAC_PI_2 + side * (0.14 + frac * 1.15) - side * 0.42;
                    let spd = (116.0 + frac * 64.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = if k % 2 == 0 {
                        BulletKind::KnifeBlue
                    } else {
                        BulletKind::RiceCyan
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_SACRED_SWORD);
                }
            }

            // 2) Yata Mirror & Yasakani Jewel — golden mirror ring + emerald-crimson magatama
            let mirror_period: u32 = match state.difficulty {
                Difficulty::Normal => 48,
                Difficulty::Hard => 36,
                Difficulty::Lunatic => 28,
            };
            if age % mirror_period == 18 {
                let n_ring: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                let rot = (age as f32) * 0.04;
                for k in 0..n_ring {
                    let a = rot + (k as f32 / n_ring as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (126.0 * sp);
                    let kind = if k % 2 == 0 {
                        BulletKind::CardGold
                    } else {
                        BulletKind::StarGold
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::BigOrbEmerald,
                    boss_pos,
                    aim * (132.0 * sp),
                    0,
                );
                for j in [-1_i32, 1] {
                    let a = base_a + (j as f32) * 0.16;
                    let vel = Vec2::new(a.cos(), a.sin()) * (146.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::OrbRed, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 160.0, 12);
            }
        }

        // =====================================================================
        // Phase 3: 未来「高天原」 (Future "Gods' Realm ~ Takamagahara")
        // =====================================================================
        _ => {
            let t = age as f32 * 0.026;
            state.boss_target = Vec2::new(t.sin() * 94.0, 154.0 + (t * 2.0).cos() * 16.0);

            // Counter-rotating Hakutaku celestial history spirals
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
                let spin_cw = -(age as f32) * 0.050;
                let spin_ccw = (age as f32) * 0.050 + 0.32;
                for k in 0..arms {
                    let a1 = spin_cw + (k as f32 / arms as f32) * TAU;
                    let v1 = Vec2::new(a1.cos(), a1.sin()) * (120.0 * sp);
                    let k1 = if k % 2 == 0 {
                        BulletKind::ScaleBlue
                    } else {
                        BulletKind::StarGold
                    };
                    spawn_enemy_bullet(commands, assets, k1, boss_pos, v1, TAG_TAKAMAGAHARA_CW);

                    let a2 = spin_ccw + (k as f32 / arms as f32) * TAU;
                    let v2 = Vec2::new(a2.cos(), a2.sin()) * (116.0 * sp);
                    let k2 = if k % 2 == 0 {
                        BulletKind::CardRed
                    } else {
                        BulletKind::StarGreen
                    };
                    spawn_enemy_bullet(commands, assets, k2, boss_pos, v2, TAG_TAKAMAGAHARA_CCW);
                }
            }

            // Four orbiting Sacred-History Mirrors firing golden talisman & azure blade salvos
            let mirror_salvo: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 20,
            };
            if age % mirror_salvo == 12 {
                let orbit = state.frame as f32 * 0.04;
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 94.0;
                    let aim = (player_pos - fp).normalize_or_zero();
                    let base_a = aim.y.atan2(aim.x);
                    for j in -1..=1_i32 {
                        let a = base_a + (j as f32) * 0.14;
                        let vel = Vec2::new(a.cos(), a.sin()) * (150.0 * sp);
                        let kind = if j == 0 {
                            BulletKind::KnifeBlue
                        } else if k % 2 == 0 {
                            BulletKind::CardGold
                        } else {
                            BulletKind::StarGold
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, 0);
                    }
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 170.0, 12);
            }
        }
    }
}
