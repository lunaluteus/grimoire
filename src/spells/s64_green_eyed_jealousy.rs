//! #64 (2026-12-28) —
//! 妬符「绿眼怪兽 · 花开爷爷的嫉妒 · 剪舌麻雀 · 丑时参拜 ~ Green-Eyed Jealousy」
//!
//! Original Reference:
//!   Touhou 11: Subterranean Animism (东方地灵殿) Stage 2 Boss
//!   Boss: Parsee Mizuhashi (水桥帕露西) — The Jealousy Beneath the Earth's Crust (Hashihime)
//!   Theme: Green-Eyed Jealousy (緑眼のジェラシー)
//!   Jealousy Sign "Green-Eyed Monster" (妬符「グリーンアイドモンスター」)
//!   Blossom-Bloomer "Jealousy of the Kind & Lovely" (花咲爺「華やかなる仁者への嫉妬」)
//!   Tongue-Cut Sparrow "Hate for the Humble & Rich" (舌切雀「謙虚なる富者への片恨」)
//!   Resentment Sign "Midnight Anathema Ritual" (恨符「丑の刻参り」)
//!
//! Milestone Note:
//!   #64 completes 100% of Touhou 11: Subterranean Animism (Yamame, Parsee, Yuugi, Satori, Orin,
//!   Utsuho, Koishi) — AND completes 100% of the entire classic golden quintet TH06–TH11
//!   (EoSD + PCB + IN + MoF + SA)!
//!
//! Faithful Visuals & Patterns:
//!   - Parsee Mizuhashi silhouette (`boss_parsee`: eerie emerald-green jealousy halo, pointed
//!     elf ears, golden-blonde short hair, olive-emerald & coral-crimson layered hashihime dress
//!     with white ribbons and floating crimson bridge-shawl) + 4 orbiting Green-Eyed Jealousy
//!     Flame familiars (`parsee_jealousy_orb`).
//!   - Phase 0 (HP 100% -> 75% — 妬符「グリーンアイドモンスター」, `Green-Eyed Monster`):
//!     * Sweeping emerald-jade monster fans (`ScaleGreen`, `OrbGreen`, `RiceGreen`, tag 245) that
//!       curve inward toward the center lane, interleaved with crimson jealousy spikes (`RiceRed`,
//!       `OrbRed`).
//!   - Phase 1 (HP 75% -> 50% — 花咲爺「華やかなる仁者への嫉妬」, `Jealousy of the Kind & Lovely`):
//!     * Blooming magenta-crimson & golden blossom rings (`ScaleMagenta`, `CardRed`, `StarGold`,
//!       tag 246) drifting softly like envious cherry petals before accelerating outward, paired
//!       with 4-familiar emerald-gold sprays.
//!   - Phase 2 (HP 50% -> 25% — 舌切雀「謙虚なる富者への片恨」, `Hate for the Humble & Rich`):
//!     * Dual symmetric clone-flank salvos (`KnifeGreen`, `RiceCyan`, `OrbBlue`, tag 247) crossing
//!       diagonally from left and right bridge guardians, punctuated by emerald & red cores
//!       (`BigOrbEmerald`, `OrbRed`).
//!   - Phase 3 (HP 25% -> 0% — 恨符「丑の刻参り」, `Midnight Anathema Ritual`):
//!     * Straw-doll midnight curse finale: counter-rotating crimson-and-emerald curse-nail spirals
//!       (CW tag 248 & CCW tag 249) layered with 4-familiar midnight-blue/emerald hammer-and-nail
//!       volleys (`StarCyan`, `OrbGreen`, `CardWhite`).

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_GREEN_EYED: u8 = 245;
const TAG_BLOSSOM_ENVY: u8 = 246;
const TAG_SPARROW_SPLIT: u8 = 247;
const TAG_ANATHEMA_CW: u8 = 248;
const TAG_ANATHEMA_CCW: u8 = 249;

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
    // Frame 1: deploy 4 orbiting Green-Eyed Jealousy Flame familiars (`parsee_jealousy_orb`)
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 156.0);
        for k in 0..4_usize {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 92.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 92.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.parsee_jealousy_orb.clone()),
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
        spawn_shockwave(commands, assets, boss_pos, 304.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 48, 240.0, 28);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame bullet kinematics (tags 245..=249)
    for (_, tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_GREEN_EYED => {
                // Emerald monster scales curving inward like stalking envious eyes
                if eb.age >= 8 && eb.age < 54 {
                    let sign: f32 = if tf.translation.x >= boss_pos.x { -1.0 } else { 1.0 };
                    let w = sign * 0.010;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.004;
                }
            }
            TAG_BLOSSOM_ENVY => {
                // Envious sakura petals pausing gracefully in mid-air before drifting outward
                if eb.age >= 12 && eb.age < 28 {
                    eb.vel *= 0.90;
                } else if eb.age >= 30 && eb.age < 68 {
                    let w: f32 = if ((tf.translation.x - tf.translation.y) as i32).abs() % 2 == 0 {
                        0.011
                    } else {
                        -0.011
                    };
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.009;
                }
            }
            TAG_SPARROW_SPLIT => {
                // Crisp crossing clone-flank blades accelerating across the bridge
                if eb.age >= 8 && eb.age < 46 {
                    eb.vel *= 1.007;
                }
            }
            TAG_ANATHEMA_CW => {
                if eb.age < 54 {
                    let w: f32 = -0.015;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.0055;
                }
            }
            TAG_ANATHEMA_CCW => {
                if eb.age < 54 {
                    let w: f32 = 0.015;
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
        // Phase 0: 妬符「グリーンアイドモンスター」 (Green-Eyed Monster)
        // =====================================================================
        0 => {
            let t = age as f32 * 0.024;
            state.boss_target = Vec2::new(t.sin() * 102.0, 158.0 + (t * 2.0).cos() * 14.0);

            // Sweeping emerald-green monster scale curtains
            let monster_period: u32 = match state.difficulty {
                Difficulty::Normal => 20,
                Difficulty::Hard => 15,
                Difficulty::Lunatic => 11,
            };
            if age % monster_period == 0 {
                let count: usize = match state.difficulty {
                    Difficulty::Normal => 11,
                    Difficulty::Hard => 15,
                    Difficulty::Lunatic => 19,
                };
                let sway = (age as f32 * 0.055).sin() * 0.28;
                for k in 0..count {
                    let frac = (k as f32 / (count - 1) as f32) - 0.5;
                    let a = -FRAC_PI_2 + sway + frac * 2.20;
                    let spd = (114.0 + (k % 3) as f32 * 12.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = match k % 3 {
                        0 => BulletKind::ScaleGreen,
                        1 => BulletKind::OrbGreen,
                        _ => BulletKind::RiceGreen,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_GREEN_EYED);
                }
                state.sfx_mask |= SFX_TIME_STOP;
            }

            // Aimed crimson jealousy spikes
            let spike_period: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 32,
                Difficulty::Lunatic => 24,
            };
            if age % spike_period == 14 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                for j in -1..=1_i32 {
                    let a = base_a + (j as f32) * 0.14;
                    let vel = Vec2::new(a.cos(), a.sin()) * (152.0 * sp);
                    let kind = if j == 0 {
                        BulletKind::OrbRed
                    } else {
                        BulletKind::RiceRed
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }

        // =====================================================================
        // Phase 1: 花咲爺「華やかなる仁者への嫉妬」 (Jealousy of the Kind & Lovely)
        // =====================================================================
        1 => {
            let t = age as f32 * 0.022;
            state.boss_target = Vec2::new(t.sin() * 90.0, 156.0 + (t * 2.0).sin() * 14.0);

            // Blooming envious sakura-magenta & gold rings
            let bloom_period: u32 = match state.difficulty {
                Difficulty::Normal => 32,
                Difficulty::Hard => 24,
                Difficulty::Lunatic => 18,
            };
            if age % bloom_period == 0 {
                let n: usize = match state.difficulty {
                    Difficulty::Normal => 16,
                    Difficulty::Hard => 22,
                    Difficulty::Lunatic => 28,
                };
                let rot = (age as f32) * 0.039;
                for k in 0..n {
                    let a = rot + (k as f32 / n as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (134.0 * sp);
                    let kind = match k % 3 {
                        0 => BulletKind::ScaleMagenta,
                        1 => BulletKind::CardRed,
                        _ => BulletKind::StarGold,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_BLOSSOM_ENVY);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 156.0, 12);
            }

            // Orbiting green-eyed flames spraying emerald & gold envy sparks
            let fam_period: u32 = match state.difficulty {
                Difficulty::Normal => 44,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 24,
            };
            if age % fam_period == 16 {
                let orbit = state.frame as f32 * 0.038;
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 92.0;
                    let aim = (player_pos - fp).normalize_or_zero();
                    let base_a = aim.y.atan2(aim.x);
                    for j in [-1_i32, 0, 1] {
                        let a = base_a + (j as f32) * 0.16;
                        let vel = Vec2::new(a.cos(), a.sin()) * (140.0 * sp);
                        let kind = if j == 0 {
                            BulletKind::OrbGreen
                        } else {
                            BulletKind::StarGold
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, 0);
                    }
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }

        // =====================================================================
        // Phase 2: 舌切雀「謙虚なる富者への片恨」 (Hate for the Humble & Rich)
        // =====================================================================
        2 => {
            let t = age as f32 * 0.025;
            state.boss_target = Vec2::new(t.sin() * 108.0, 158.0 + (t * 2.0).cos() * 14.0);

            // Symmetric twin-clone crossing barrages from left & right flanks
            let flank_period: u32 = match state.difficulty {
                Difficulty::Normal => 18,
                Difficulty::Hard => 14,
                Difficulty::Lunatic => 10,
            };
            if age % flank_period == 0 {
                let fan: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 7,
                    Difficulty::Lunatic => 9,
                };
                for &side in &[-1.0_f32, 1.0_f32] {
                    let origin = boss_pos + Vec2::new(side * 96.0, -10.0);
                    let aim = (player_pos - origin).normalize_or_zero();
                    let base_a = aim.y.atan2(aim.x);
                    for k in 0..fan {
                        let frac = (k as f32 / (fan - 1) as f32) - 0.5;
                        let a = base_a + frac * 1.15;
                        let vel = Vec2::new(a.cos(), a.sin()) * (126.0 * sp);
                        let kind = match k % 3 {
                            0 => BulletKind::KnifeGreen,
                            1 => BulletKind::RiceCyan,
                            _ => BulletKind::OrbBlue,
                        };
                        spawn_enemy_bullet(commands, assets, kind, origin, vel, TAG_SPARROW_SPLIT);
                    }
                }
            }

            // Center-bridge emerald & crimson envy orbs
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
                    BulletKind::BigOrbEmerald,
                    boss_pos,
                    aim * (132.0 * sp),
                    0,
                );
                for j in [-1_i32, 1] {
                    let a = base_a + (j as f32) * 0.17;
                    let vel = Vec2::new(a.cos(), a.sin()) * (146.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::OrbRed, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 162.0, 12);
            }
        }

        // =====================================================================
        // Phase 3: 恨符「丑の刻参り」 (Resentment Sign "Midnight Anathema Ritual")
        // =====================================================================
        _ => {
            let t = age as f32 * 0.026;
            state.boss_target = Vec2::new(t.sin() * 94.0, 154.0 + (t * 2.0).cos() * 16.0);

            // Counter-rotating crimson-and-emerald straw-doll curse-nail spirals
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
                let cw = -(age as f32) * 0.052;
                let ccw = (age as f32) * 0.052 + 0.28;
                for k in 0..arms {
                    let a1 = cw + (k as f32 / arms as f32) * TAU;
                    let v1 = Vec2::new(a1.cos(), a1.sin()) * (120.0 * sp);
                    let k1 = if k % 2 == 0 {
                        BulletKind::KnifeRed
                    } else {
                        BulletKind::CardRed
                    };
                    spawn_enemy_bullet(commands, assets, k1, boss_pos, v1, TAG_ANATHEMA_CW);

                    let a2 = ccw + (k as f32 / arms as f32) * TAU;
                    let v2 = Vec2::new(a2.cos(), a2.sin()) * (118.0 * sp);
                    let k2 = if k % 2 == 0 {
                        BulletKind::KnifeGreen
                    } else {
                        BulletKind::ScaleGreen
                    };
                    spawn_enemy_bullet(commands, assets, k2, boss_pos, v2, TAG_ANATHEMA_CCW);
                }
            }

            // Four orbiting midnight-ritual flames hammering aimed curse nails
            let ritual_salvo: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 20,
            };
            if age % ritual_salvo == 12 {
                let orbit = state.frame as f32 * 0.042;
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 92.0;
                    let aim = (player_pos - fp).normalize_or_zero();
                    let base_a = aim.y.atan2(aim.x);
                    for j in -1..=1_i32 {
                        let a = base_a + (j as f32) * 0.14;
                        let vel = Vec2::new(a.cos(), a.sin()) * (150.0 * sp);
                        let kind = if j == 0 {
                            BulletKind::CardWhite
                        } else if k % 2 == 0 {
                            BulletKind::StarCyan
                        } else {
                            BulletKind::OrbGreen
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
