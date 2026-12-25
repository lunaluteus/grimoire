//! #56 (2026-12-25) —
//! 騒符「瓜内利 · 日野幻想 · 法吉奥里 · 冥界合奏曲 ~ Phantom Ensemble」
//!
//! Original Reference:
//!   Touhou 7: Perfect Cherry Blossom (东方妖妖梦) Stage 4 Boss
//!   Boss: The Prismriver Sisters (普莉兹姆利巴三姐妹) — Lunasa, Merlin, and Lyrica Prismriver
//!   Theme: Phantom Ensemble (幽霊楽団　～ Phantom Ensemble)
//!   String Performance "Guarneri del Gesù" (弦奏「グァルネリ・デル・ジェス」)
//!   Trumpet Spirit "Hino Phantasm" (管霊「ヒノファンタズム」)
//!   Nether Keys "Fazioli Dark Performance" (冥鍵「ファツィオーリ冥奏」)
//!   Funeral Concert "Stygian Riverside / Prism Concerto" (騒葬「スティジャンリバーサイド」)
//!
//! Faithful Visuals & Patterns:
//!   - Lead boss sprite (`boss_prismriver`: Lunasa Prismriver — chestnut-blond bob, dark charcoal
//!     poltergeist conductor cap with silver crescent emblem, ivory blouse under tailored black
//!     waistcoat, pleated charcoal skirt, gleaming mahogany-and-gold violin with drawn silver bow,
//!     and tri-tone indigo/gold/crimson prism halo) + 3 orbiting musical-prism familiars
//!     (`prismriver_ensemble_orb`) representing Lunasa (indigo), Merlin (gold/rose), and Lyrica (crimson).
//!   - Phase 0 (HP 100% -> 75% — 弦奏「グァルネリ・デル・ジェス」, `Guarneri del Gesù` — Lunasa Solo):
//!     * Melancholic bowed twilight-indigo & white string ribbons (`ScaleBlue`, `RiceBlue`, `RiceWhite`,
//!       `KnifeBlue`, tag 205) that glide smoothly with gentle vibrato-arc curvature, punctuated by
//!       3-note violet pizzicato chords (`OrbViolet`, `StarViolet`) aimed at the player.
//!   - Phase 1 (HP 75% -> 50% — 管霊「ヒノファンタズム」, `Hino Phantasm` — Merlin Solo):
//!     * Exuberant manic wavy brass ripples (`ScaleGold`, `ScaleMagenta`, `OrbOrange`, `StarGold`,
//!       tag 206) that oscillate transversely like brass vibrato waves as they fan outward, accompanied
//!       by radiant golden trumpet bell bursts (`OrbYellow`, `RiceGold`).
//!   - Phase 2 (HP 50% -> 25% — 冥鍵「ファツィオーリ冥奏」, `Fazioli Dark Performance` — Lyrica Solo):
//!     * Crisp percussive chromatic piano-key ladders (`CardWhite`, `CardRed`, `CardGold`, `RiceRed`,
//!       tag 207) arranged in alternating white-key / sharp-key chord bars that pause cleanly on the
//!       musical beat before snapping diagonally across the arena, paired with crimson arpeggio rings.
//!   - Phase 3 (HP 25% -> 0% — 騒葬「冥界合奏曲 ~ Prism Concerto」 — Grand Trio Finale):
//!     * All three sisters perform 3-voice polyphonic counterpoint from the 3 rotating ensemble
//!       vertices: Lunasa's CW indigo strings (tag 208), Merlin's wavy gold/magenta brass (tag 206),
//!       and Lyrica's CCW crimson/ivory staccato keys (tag 209), crowned every 4 beats by a Grand
//!       Tutti Prism Chord (`StarViolet`, `StarGold`, `StarRed`, `StarCyan`).

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_LUNASA_BOW: u8 = 205;
const TAG_MERLIN_WAVE: u8 = 206;
const TAG_LYRICA_KEY: u8 = 207;
const TAG_TRIO_LUNASA: u8 = 208;
const TAG_TRIO_LYRICA: u8 = 209;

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
    // Frame 1: deploy the 3 orbiting Prismriver Ensemble musical-prism familiars (120 deg apart)
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 152.0);
        for k in 0..3_usize {
            let ang: f32 = (k as f32 / 3.0) * TAU + FRAC_PI_2;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 92.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 92.0,
                    is_cyan: k == 0,
                },
                Mesh2d(assets.prismriver_ensemble_orb.clone()),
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
        state.screen_shake = state.screen_shake.max(5.0);
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 305.0, 24);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 46, 245.0, 28);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame polyphonic bullet kinematics (tags 205..=209)
    for (_, tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_LUNASA_BOW => {
                // Smooth bowed-string vibrato curve: slight swell then gentle expressive arc
                if eb.age < 54 {
                    let sign: f32 = if tf.translation.x >= boss_pos.x { -1.0 } else { 1.0 };
                    let w: f32 = sign * 0.0085 * (eb.age as f32 * 0.08).cos();
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.004;
                }
            }
            TAG_MERLIN_WAVE => {
                // Merlin's signature manic transverse-wavy brass oscillation!
                if eb.age >= 6 && eb.age < 130 {
                    let w: f32 = 0.042 * (eb.age as f32 * 0.22).cos();
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            TAG_LYRICA_KEY => {
                // Rhythmic piano-key staccato: hover cleanly on the beat, then snap briskly
                if eb.age >= 12 && eb.age < 28 {
                    eb.vel *= 0.89;
                } else if eb.age == 30 {
                    let to_p = (player_pos - tf.translation.truncate()).normalize_or_zero();
                    let base = if to_p.length_squared() > 0.01 {
                        to_p
                    } else {
                        Vec2::new(0.0, -1.0)
                    };
                    let offset: f32 = if (tf.translation.x as i32).abs() % 2 == 0 { 0.14 } else { -0.14 };
                    let (s, c) = offset.sin_cos();
                    let dir = Vec2::new(base.x * c - base.y * s, base.x * s + base.y * c);
                    eb.vel = dir * (162.0 * sp);
                } else if eb.age > 30 && eb.age < 60 {
                    eb.vel *= 1.007;
                }
            }
            TAG_TRIO_LUNASA => {
                // Clockwise indigo-violet violin counterpoint
                if eb.age < 48 {
                    let w: f32 = -0.014;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.005;
                }
            }
            TAG_TRIO_LYRICA => {
                // Counter-clockwise crimson-ivory keyboard counterpoint
                if eb.age < 48 {
                    let w: f32 = 0.014;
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
        // Phase 0: 弦奏「グァルネリ・デル・ジェス」 (Lunasa Solo — Violin)
        // =====================================================================
        0 => {
            let t = age as f32 * 0.022;
            state.boss_target = Vec2::new(t.sin() * 96.0, 156.0 + (t * 2.0).sin() * 18.0);

            // Bowed indigo-and-ivory string ribbons sweeping symmetrically
            let bow_period: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 8,
            };
            if age % bow_period == 0 {
                let sweep = (age as f32 * 0.045).sin() * 0.72;
                let n_str: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 7,
                    Difficulty::Lunatic => 9,
                };
                for k in 0..n_str {
                    let frac = (k as f32 / (n_str - 1) as f32) - 0.5;
                    let ang = -FRAC_PI_2 + sweep + frac * 1.35;
                    let spd = (118.0 + (k as f32 * 11.0)) * sp;
                    let vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                    let kind = match k % 3 {
                        0 => BulletKind::ScaleBlue,
                        1 => BulletKind::RiceWhite,
                        _ => BulletKind::RiceBlue,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_LUNASA_BOW);
                }
            }

            // Pizzicato 3-note violet/indigo chords aimed at the player
            let pizz_period: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 32,
                Difficulty::Lunatic => 24,
            };
            if age % pizz_period == 18 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_ang = aim.y.atan2(aim.x);
                let half: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                for layer in 0..2 {
                    let spd = (140.0 + layer as f32 * 34.0) * sp;
                    let kind = if layer == 0 {
                        BulletKind::OrbViolet
                    } else {
                        BulletKind::StarViolet
                    };
                    for i in -half..=half {
                        let a = base_ang + (i as f32) * 0.145;
                        let vel = Vec2::new(a.cos(), a.sin()) * spd;
                        spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                    }
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 138.0, 12);
            }
        }

        // =====================================================================
        // Phase 1: 管霊「ヒノファンタズム」 (Merlin Solo — Trumpet)
        // =====================================================================
        1 => {
            let t = age as f32 * 0.030;
            state.boss_target = Vec2::new(t.sin() * 118.0, 148.0 + (t * 1.5).cos() * 24.0);

            // Exuberant wavy brass fanfare streams (TAG_MERLIN_WAVE)
            let wave_period: u32 = match state.difficulty {
                Difficulty::Normal => 12,
                Difficulty::Hard => 9,
                Difficulty::Lunatic => 7,
            };
            if age % wave_period == 0 {
                let n_arms: usize = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 13,
                };
                let spin = age as f32 * 0.052;
                for k in 0..n_arms {
                    let ang = spin + (k as f32 / n_arms as f32) * TAU;
                    let spd = (132.0 + ((k % 2) as f32) * 24.0) * sp;
                    let vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                    let kind = match k % 3 {
                        0 => BulletKind::ScaleGold,
                        1 => BulletKind::ScaleMagenta,
                        _ => BulletKind::OrbOrange,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_MERLIN_WAVE);
                }
            }

            // Radiant golden trumpet-bell chord blooms
            let bell_period: u32 = match state.difficulty {
                Difficulty::Normal => 48,
                Difficulty::Hard => 38,
                Difficulty::Lunatic => 30,
            };
            if age % bell_period == 20 {
                let n_ring: usize = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 24,
                };
                let offset = age as f32 * 0.03;
                for k in 0..n_ring {
                    let a = offset + (k as f32 / n_ring as f32) * TAU;
                    let spd = (146.0 + (k % 2) as f32 * 22.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = if k % 2 == 0 {
                        BulletKind::StarGold
                    } else {
                        BulletKind::OrbYellow
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_TIME_RESUME;
                spawn_shockwave(commands, assets, boss_pos, 165.0, 14);
            }
        }

        // =====================================================================
        // Phase 2: 冥鍵「ファツィオーリ冥奏」 (Lyrica Solo — Keyboard)
        // =====================================================================
        2 => {
            // Crisp rhythmic hops between 3 grand-piano register positions
            let bar = (age / 64) % 4;
            state.boss_target = match bar {
                0 => Vec2::new(-110.0, 162.0),
                1 => Vec2::new(0.0, 174.0),
                2 => Vec2::new(110.0, 162.0),
                _ => Vec2::new(0.0, 146.0),
            };

            // Chromatic piano-key chord bars (alternating white keys & sharp crimson/gold keys)
            let key_period: u32 = match state.difficulty {
                Difficulty::Normal => 34,
                Difficulty::Hard => 26,
                Difficulty::Lunatic => 20,
            };
            if age % key_period == 8 {
                let n_keys: usize = match state.difficulty {
                    Difficulty::Normal => 10,
                    Difficulty::Hard => 13,
                    Difficulty::Lunatic => 16,
                };
                for k in 0..n_keys {
                    let frac = (k as f32 / (n_keys - 1) as f32) - 0.5;
                    let origin = boss_pos + Vec2::new(frac * 210.0, if k % 2 == 0 { 0.0 } else { 18.0 });
                    let vel = Vec2::new(frac * 38.0, -118.0) * sp;
                    let kind = match k % 4 {
                        0 | 2 => BulletKind::CardWhite,
                        1 => BulletKind::CardRed,
                        _ => BulletKind::CardGold,
                    };
                    spawn_enemy_bullet(commands, assets, kind, origin, vel, TAG_LYRICA_KEY);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 145.0, 13);
            }

            // Scarlet keyboard arpeggio rings
            let arp_period: u32 = match state.difficulty {
                Difficulty::Normal => 44,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 26,
            };
            if age % arp_period == 22 {
                let n_arp: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_ang = aim.y.atan2(aim.x);
                for k in 0..n_arp {
                    let a = base_ang + (k as f32 / n_arp as f32) * TAU;
                    let spd = (134.0 + (k % 3) as f32 * 18.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = match k % 3 {
                        0 => BulletKind::OrbRed,
                        1 => BulletKind::StarRed,
                        _ => BulletKind::RiceRed,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
            }
        }

        // =====================================================================
        // Phase 3: 騒葬「冥界合奏曲 ~ Prism Concerto」 (Grand Trio Finale)
        // =====================================================================
        _ => {
            let t = age as f32 * 0.020;
            state.boss_target = Vec2::new(t.sin() * 88.0, 152.0 + (t * 2.0).sin() * 18.0);

            // Compute the 3 rotating equilateral ensemble voice origins around boss_pos
            let orbit = age as f32 * 0.024;
            let voice_pos = |idx: usize| -> Vec2 {
                let a = orbit + (idx as f32 / 3.0) * TAU + FRAC_PI_2;
                boss_pos + Vec2::new(a.cos(), a.sin()) * 92.0
            };

            let voice_period: u32 = match state.difficulty {
                Difficulty::Normal => 16,
                Difficulty::Hard => 12,
                Difficulty::Lunatic => 9,
            };
            if age % voice_period == 0 {
                let beat = (age / voice_period) % 3;
                let n_stream: usize = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let spin = age as f32 * 0.048;
                match beat {
                    // Voice 0: Lunasa — indigo-violet CW violin spiral
                    0 => {
                        let o = voice_pos(0);
                        for k in 0..n_stream {
                            let a = spin + (k as f32 / n_stream as f32) * TAU;
                            let vel = Vec2::new(a.cos(), a.sin()) * (132.0 * sp);
                            let kind = if k % 2 == 0 {
                                BulletKind::ScaleBlue
                            } else {
                                BulletKind::OrbViolet
                            };
                            spawn_enemy_bullet(commands, assets, kind, o, vel, TAG_TRIO_LUNASA);
                        }
                    }
                    // Voice 1: Merlin — golden-magenta wavy brass fanfare
                    1 => {
                        let o = voice_pos(1);
                        for k in 0..n_stream {
                            let a = -spin + (k as f32 / n_stream as f32) * TAU;
                            let vel = Vec2::new(a.cos(), a.sin()) * (136.0 * sp);
                            let kind = if k % 2 == 0 {
                                BulletKind::ScaleGold
                            } else {
                                BulletKind::ScaleMagenta
                            };
                            spawn_enemy_bullet(commands, assets, kind, o, vel, TAG_MERLIN_WAVE);
                        }
                    }
                    // Voice 2: Lyrica — crimson-ivory CCW keyboard arpeggio
                    _ => {
                        let o = voice_pos(2);
                        for k in 0..n_stream {
                            let a = spin * 1.15 + (k as f32 / n_stream as f32) * TAU;
                            let vel = Vec2::new(a.cos(), a.sin()) * (132.0 * sp);
                            let kind = if k % 2 == 0 {
                                BulletKind::CardRed
                            } else {
                                BulletKind::CardWhite
                            };
                            spawn_enemy_bullet(commands, assets, kind, o, vel, TAG_TRIO_LYRICA);
                        }
                    }
                }
            }

            // Every 4-beat bar: Grand Tutti Prism Chord bloom from boss center
            let tutti_period: u32 = match state.difficulty {
                Difficulty::Normal => 96,
                Difficulty::Hard => 78,
                Difficulty::Lunatic => 62,
            };
            if age % tutti_period == 36 {
                let n_chord: usize = match state.difficulty {
                    Difficulty::Normal => 18,
                    Difficulty::Hard => 24,
                    Difficulty::Lunatic => 30,
                };
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_ang = aim.y.atan2(aim.x);
                for k in 0..n_chord {
                    let a = base_ang + (k as f32 / n_chord as f32) * TAU;
                    let spd = (128.0 + (k % 3) as f32 * 24.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = match k % 4 {
                        0 => BulletKind::StarViolet,
                        1 => BulletKind::StarGold,
                        2 => BulletKind::StarRed,
                        _ => BulletKind::StarCyan,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                state.sfx_mask |= SFX_REWIND;
                spawn_shockwave(commands, assets, boss_pos, 235.0, 18);
            }
        }
    }
}
