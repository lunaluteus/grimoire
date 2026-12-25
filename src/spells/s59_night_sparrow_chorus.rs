//! #59 (2026-12-25) —
//! 声符「枭之夜鸣声 · 毒蛾鳞粉 · 猛禽翼刃 · 夜雀之歌 ~ Night Sparrow Chorus」
//!
//! Original Reference:
//!   Touhou 8: Imperishable Night (东方永夜抄) Stage 2 Boss
//!   Boss: Mystia Lorelei (米斯蒂娅·萝蕾拉) — Night Sparrow Apparition
//!   Theme: Deaf to All but the Song (もう歌しか聞こえない)
//!   Vocal Sign "Hooting in the Night" (声符「梟の夜鳴声」)
//!   Moth Sign "Hawk Moth's Insect Curse" (蛾符「天蛾の蠱道」)
//!   Toxin Sign "Lethal Poison of the Moth" (毒符「毒蛾の鱗粉」)
//!   Night-Sparrow "Midnight Chorus-Master" (夜雀「真夜中のコーラスマスター」)
//!
//! Faithful Visuals & Patterns:
//!   - Mystia Lorelei silhouette (`boss_mystia`: ruffled white mob-cap with pink ribbon over
//!     rose-pink hair, wide feathered nocturnal night-sparrow wings, deep plum bodice & coral-pink
//!     pleated skirt, surrounded by rose-violet sonic wave halos) + 4 orbiting nocturnal chorus
//!     familiars (`mystia_song_orb`).
//!   - Phase 0 (HP 100% -> 75% — 声符「梟の夜鳴声」, `Hooting in the Night`):
//!     * Concentric pulsing violet-and-cyan acoustic wave rings (`OrbViolet`, `OrbCyan`,
//!       `ScaleMagenta`, tag 220) echoing across the nocturnal trail, paired with aimed crimson-gold
//!       feather darts (`RiceRed`, `RiceGold`).
//!   - Phase 1 (HP 75% -> 50% — 蛾符「天蛾の蠱道」, `Hawk Moth's Insect Curse`):
//!     * Fluttering rose-magenta and golden moth-scale waves (`ScaleMagenta`, `ScaleGold`,
//!       `ButterflyPurple`, tag 221) oscillating along graceful acoustic sine curves, punctuated by
//!       aimed ruby-violet star clusters (`StarRed`, `StarViolet`).
//!   - Phase 2 (HP 50% -> 25% — 毒符「毒蛾の鱗粉」, `Lethal Poison of the Moth`):
//!     * Expanding twilight-blindness scale rings (`OrbRed`, `OrbViolet`, `RiceWhite`, tag 222)
//!       that pause in a brief nocturnal hush then sweep outward in alternating harmonic curves
//!       while the 4 chorus familiars fire converging magenta fans.
//!   - Phase 3 (HP 25% -> 0% — 夜雀「真夜中のコーラスマスター」, `Midnight Chorus-Master`):
//!     * Counter-rotating rose-pink & cyan-gold polyphonic chorus spirals (CW tag 223 & CCW
//!       tag 224) accompanied by rhythmic 4-voice familiar volleys (`StarCyan`, `StarRed`,
//!       `KnifeRed`).

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_HOOT_WAVE: u8 = 220;
const TAG_MOTH_FLUTTER: u8 = 221;
const TAG_POISON_HUSH: u8 = 222;
const TAG_CHORUS_CW: u8 = 223;
const TAG_CHORUS_CCW: u8 = 224;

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
    // Frame 1: deploy 4 orbiting Night-Sparrow Chorus familiars (`mystia_song_orb`)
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
                Mesh2d(assets.mystia_song_orb.clone()),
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
        spawn_shockwave(commands, assets, boss_pos, 295.0, 24);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 44, 235.0, 26);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame bullet kinematics (tags 220..=224)
    for (_, tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_HOOT_WAVE => {
                // Resonant acoustic surge: subtle rhythmic acceleration pulse
                if eb.age >= 10 && eb.age < 46 {
                    eb.vel *= 1.008;
                }
            }
            TAG_MOTH_FLUTTER => {
                // Sinusoidal hawk-moth wing flutter curving gently side-to-side
                if eb.age < 72 {
                    let w: f32 = ((eb.age as f32) * 0.16).sin() * 0.022;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.002;
                }
            }
            TAG_POISON_HUSH => {
                // Night-blindness hush: decelerate softly, then peel off in alternating arcs
                if eb.age >= 12 && eb.age < 28 {
                    eb.vel *= 0.89;
                } else if eb.age == 30 {
                    let dir = eb.vel.normalize_or_zero();
                    let d = if dir.length_squared() > 0.01 {
                        dir
                    } else {
                        Vec2::new(0.0, -1.0)
                    };
                    let parity = ((tf.translation.x + tf.translation.y) as i32).abs() % 2;
                    let turn: f32 = if parity == 0 { 0.46 } else { -0.46 };
                    let (s, c) = turn.sin_cos();
                    let nd = Vec2::new(d.x * c - d.y * s, d.x * s + d.y * c);
                    eb.vel = nd * (142.0 * sp);
                } else if eb.age > 30 && eb.age < 68 {
                    eb.vel *= 1.005;
                }
            }
            TAG_CHORUS_CW => {
                if eb.age < 50 {
                    let w: f32 = -0.0148;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.005;
                }
            }
            TAG_CHORUS_CCW => {
                if eb.age < 50 {
                    let w: f32 = 0.0148;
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
        // Phase 0: 声符「梟の夜鳴声」 (Vocal Sign "Hooting in the Night")
        // =====================================================================
        0 => {
            let t = age as f32 * 0.024;
            state.boss_target = Vec2::new(t.sin() * 108.0, 158.0 + (t * 2.0).sin() * 14.0);

            // Expanding twin-voice nocturnal hoot wave rings
            let wave_period: u32 = match state.difficulty {
                Difficulty::Normal => 26,
                Difficulty::Hard => 20,
                Difficulty::Lunatic => 15,
            };
            if age % wave_period == 0 {
                let n: usize = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 24,
                };
                let rot = (age as f32) * 0.036;
                for k in 0..n {
                    let a = rot + (k as f32 / n as f32) * TAU;
                    let spd = (106.0 + (k % 2) as f32 * 24.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = match k % 3 {
                        0 => BulletKind::OrbViolet,
                        1 => BulletKind::OrbCyan,
                        _ => BulletKind::ScaleMagenta,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_HOOT_WAVE);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            // Aimed crimson-gold nocturnal sparrow feather darts
            let dart_period: u32 = match state.difficulty {
                Difficulty::Normal => 40,
                Difficulty::Hard => 30,
                Difficulty::Lunatic => 22,
            };
            if age % dart_period == 14 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                let half: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                for i in -half..=half {
                    let a = base_a + (i as f32) * 0.135;
                    let vel = Vec2::new(a.cos(), a.sin()) * (152.0 * sp);
                    let kind = if i.abs() % 2 == 0 {
                        BulletKind::RiceRed
                    } else {
                        BulletKind::RiceGold
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 145.0, 12);
            }
        }

        // =====================================================================
        // Phase 1: 蛾符「天蛾の蠱道」 (Moth Sign "Hawk Moth's Insect Curse")
        // =====================================================================
        1 => {
            let t = age as f32 * 0.025;
            state.boss_target = Vec2::new(t.sin() * 114.0, 152.0 + (t * 1.5).cos() * 18.0);

            // Fluttering rose-magenta & golden hawk-moth scale fans
            let moth_period: u32 = match state.difficulty {
                Difficulty::Normal => 16,
                Difficulty::Hard => 12,
                Difficulty::Lunatic => 9,
            };
            if age % moth_period == 0 {
                let n_scales: usize = match state.difficulty {
                    Difficulty::Normal => 7,
                    Difficulty::Hard => 9,
                    Difficulty::Lunatic => 12,
                };
                let sway = (age as f32 * 0.048).sin() * 0.42;
                for k in 0..n_scales {
                    let frac = (k as f32 / (n_scales - 1) as f32) - 0.5;
                    let a = -FRAC_PI_2 + frac * 1.95 + sway;
                    let spd = (114.0 + (k % 3) as f32 * 22.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = match k % 3 {
                        0 => BulletKind::ScaleMagenta,
                        1 => BulletKind::ScaleGold,
                        _ => BulletKind::ButterflyPurple,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_MOTH_FLUTTER);
                }
            }

            // Aimed ruby-violet chord bursts
            let chord_period: u32 = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 36,
                Difficulty::Lunatic => 26,
            };
            if age % chord_period == 20 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_a = aim.y.atan2(aim.x);
                for j in -2..=2_i32 {
                    let a = base_a + (j as f32) * 0.16;
                    let vel = Vec2::new(a.cos(), a.sin()) * (144.0 * sp);
                    let kind = if j.abs() % 2 == 0 {
                        BulletKind::StarRed
                    } else {
                        BulletKind::StarViolet
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 150.0, 12);
            }
        }

        // =====================================================================
        // Phase 2: 毒符「毒蛾の鱗粉」 (Toxin Sign "Lethal Poison of the Moth")
        // =====================================================================
        2 => {
            let t = age as f32 * 0.022;
            state.boss_target = Vec2::new(t.sin() * 94.0, 150.0 + (t * 2.0).sin() * 14.0);

            // Hushing poison-scale rings that pause and peel into alternating curves
            let hush_period: u32 = match state.difficulty {
                Difficulty::Normal => 34,
                Difficulty::Hard => 26,
                Difficulty::Lunatic => 20,
            };
            if age % hush_period == 0 {
                let n: usize = match state.difficulty {
                    Difficulty::Normal => 16,
                    Difficulty::Hard => 22,
                    Difficulty::Lunatic => 28,
                };
                let rot = (age as f32) * 0.031;
                for k in 0..n {
                    let a = rot + (k as f32 / n as f32) * TAU;
                    let spd = (176.0 + (k % 2) as f32 * 24.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = match k % 3 {
                        0 => BulletKind::OrbRed,
                        1 => BulletKind::OrbViolet,
                        _ => BulletKind::RiceWhite,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_POISON_HUSH);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
                spawn_shockwave(commands, assets, boss_pos, 165.0, 14);
            }

            // Orbiting chorus familiars weaving converging magenta & gold feathers
            let fam_period: u32 = match state.difficulty {
                Difficulty::Normal => 32,
                Difficulty::Hard => 24,
                Difficulty::Lunatic => 18,
            };
            if age % fam_period == 12 {
                let orbit = state.frame as f32 * 0.036;
                for k in 0..2_usize {
                    let ang = orbit + (k as f32) * std::f32::consts::PI;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 92.0;
                    let aim = (player_pos - fp).normalize_or_zero();
                    let base_a = aim.y.atan2(aim.x);
                    for j in -1..=1_i32 {
                        let a = base_a + (j as f32) * 0.15;
                        let vel = Vec2::new(a.cos(), a.sin()) * (138.0 * sp);
                        let kind = if j == 0 {
                            BulletKind::ScaleMagenta
                        } else {
                            BulletKind::RiceGold
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, 0);
                    }
                }
            }
        }

        // =====================================================================
        // Phase 3: 夜雀「真夜中のコーラスマスター」 (Midnight Chorus-Master)
        // =====================================================================
        _ => {
            let t = age as f32 * 0.026;
            state.boss_target = Vec2::new(t.sin() * 92.0, 152.0 + (t * 2.0).cos() * 16.0);

            // Counter-rotating rose-magenta & cyan-gold polyphonic chorus spirals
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
                let spin_ccw = (age as f32) * 0.050 + 0.34;
                for k in 0..arms {
                    let a1 = spin_cw + (k as f32 / arms as f32) * TAU;
                    let v1 = Vec2::new(a1.cos(), a1.sin()) * (118.0 * sp);
                    let k1 = if k % 2 == 0 {
                        BulletKind::ScaleMagenta
                    } else {
                        BulletKind::OrbViolet
                    };
                    spawn_enemy_bullet(commands, assets, k1, boss_pos, v1, TAG_CHORUS_CW);

                    let a2 = spin_ccw + (k as f32 / arms as f32) * TAU;
                    let v2 = Vec2::new(a2.cos(), a2.sin()) * (114.0 * sp);
                    let k2 = if k % 2 == 0 {
                        BulletKind::StarCyan
                    } else {
                        BulletKind::RiceGold
                    };
                    spawn_enemy_bullet(commands, assets, k2, boss_pos, v2, TAG_CHORUS_CCW);
                }
            }

            // Four-voice familiar chorus volleys firing crimson-cyan wing-blades
            let chorus_period: u32 = match state.difficulty {
                Difficulty::Normal => 38,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 22,
            };
            if age % chorus_period == 14 {
                let orbit = state.frame as f32 * 0.04;
                for k in 0..4_usize {
                    let ang = orbit + (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
                    let fp = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 92.0;
                    let aim = (player_pos - fp).normalize_or_zero();
                    let base_a = aim.y.atan2(aim.x);
                    for j in -1..=1_i32 {
                        let a = base_a + (j as f32) * 0.14;
                        let vel = Vec2::new(a.cos(), a.sin()) * (148.0 * sp);
                        let kind = if j == 0 {
                            BulletKind::KnifeRed
                        } else if k % 2 == 0 {
                            BulletKind::StarRed
                        } else {
                            BulletKind::StarCyan
                        };
                        spawn_enemy_bullet(commands, assets, kind, fp, vel, 0);
                    }
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 165.0, 12);
            }
        }
    }
}
