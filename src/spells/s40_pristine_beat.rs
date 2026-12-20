//! #40 (2026-12-21 — 40-Boss Milestone!) — 雷鼓「暴乱宫太鼓 · 雷神之怒 · 蓝衣女郎秀 · 始原之拍 ~ Pristine Beat」
//!
//! Original Reference:
//!   Touhou 14: Double Dealing Character (东方辉针城) Extra Stage Boss
//!   Boss: Raiko Horikawa (堀川雷鼓)
//!   First Drum "Raging Temple Taiko" (一鼓「暴れ宮太鼓」)
//!   Fifth Drum "Den-Den Daiko" & Eighth Drum "Thunder God's Anger" (五鼓「デンデン太鼓」 / 八鼓「雷神の怒り」)
//!   "Blue Lady Show" (「ブルーレディショー」)
//!   "Pristine Beat" (「プリスティンビート」)
//!
//! Faithful Visuals (verified from 6 THBWiki DDC Extra official portrait & gameplay screenshots):
//!   - Raiko Horikawa sprite (`boss_raiko`: perched atop her giant dusty-rose floral bass drum with
//!     dark mahogany rim & 8 golden brass lugs, crimson-red wavy bob hair & ruby eyes, crisp white coat
//!     & skirt over black-and-red plaid shirt and bright magenta necktie, wooden drumsticks raised in
//!     left hand, dark-indigo boots with red laces & bass-drum pedal beaters on heels, and crimson
//!     elliptical ring behind her carrying floating hexagonal lacquer taiko drums!) + 6 orbiting
//!     hexagonal crimson-lacquer golden-studded Taiko Drum Pads (`taiko_drum_orb`).
//!   - Phase 0 (HP 100% -> 75% — 一鼓「暴れ宮太鼓」 Raging Temple Taiko):
//!     * Blazing crimson-rimmed ivory plume bursts (`RiceWhite`, `ScaleRed`, `CardWhite`,
//!       `TAG_MIYA_DAIKO`) detonating rhythmically across a sweeping horizontal row of phantom taiko
//!       strikes with booming shockwave rings!
//!   - Phase 1 (HP 75% -> 50% — 五鼓「デンデン太鼓」 / 八鼓「雷神の怒り」 Thunder God's Anger):
//!     * Iconic concentric rings of glowing golden-yellow thunder orbs (`OrbYellow`, `StarGold`,
//!       `TAG_RAIJIN_ORB`) radiating around Raiko, pierced by radial electric cyan-white thunderbolt
//!       lasers (`spawn_laser`, `is_cyan = true`) and jagged cyan-white lightning arcs!
//!   - Phase 2 (HP 50% -> 25% — 「ブルーレディショー」 Blue Lady Show):
//!     * Playful syncopated jazz shower of tri-color musical-note bullets (`StarGreen`, `StarBlue`,
//!       `StarRed`, `OrbYellow`, `TAG_BLUE_LADY`) that pause rhythmically on the off-beat before
//!       cascading in swung chordal waves!
//!   - Phase 3 (HP 25% -> 0% — 「プリスティンビート」 Pristine Beat — 40-Boss Milestone Finale!):
//!     * Signature rhythmic golden-yellow zigzag lightning halos (`StarGold`, `RiceGold`,
//!       `TAG_PRISTINE_RING`) pulsing out of Raiko's crimson magic circle on every primal beat,
//!       interlocked with crisp paired cobalt-blue & white beat-pulse rays (`RiceBlue`, `RiceWhite`)!

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const TAG_MIYA_DAIKO: u8 = 239;
const TAG_RAIJIN_ORB: u8 = 240;
const TAG_BLUE_LADY: u8 = 241;
const TAG_PRISTINE_RING: u8 = 242;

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
    // Frame 1: deploy 6 orbiting hexagonal crimson-lacquer Taiko Drum Pads around Raiko!
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 146.0);
        for k in 0..6 {
            let ang: f32 = (k as f32 / 6.0) * TAU + PI / 6.0;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 94.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 94.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.taiko_drum_orb.clone()),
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
    //   0 (100%->75%): 一鼓「暴れ宮太鼓」 (Raging Temple Taiko)
    //   1 (75%->50%):  五鼓「デンデン太鼓」 / 八鼓「雷神の怒り」 (Thunder God's Anger)
    //   2 (50%->25%):  「ブルーレディショー」 (Blue Lady Show)
    //   3 (25%->0%):   「プリスティンビート」 (Pristine Beat)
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
            1 => Color::srgba(0.98, 0.82, 0.14, 0.24),
            2 => Color::srgba(0.14, 0.44, 0.98, 0.26),
            _ => Color::srgba(0.96, 0.20, 0.32, 0.24),
        };
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 290.0, 28);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 46, 240.0, 36);
    }

    let pf = state.spell_phase_age;
    let tf = state.frame as f32;

    // -------------------------------------------------------------------------
    // Dynamic percussive / syncopated / lightning projectile behaviors
    // -------------------------------------------------------------------------
    for (_, _, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_MIYA_DAIKO => {
                // Sharp percussive drum-hit acceleration burst
                if eb.age >= 6 && eb.age < 24 {
                    eb.vel *= 1.022;
                }
            }
            TAG_RAIJIN_ORB => {
                // Crackling gentle swirl on Raijin golden thunder orbs
                if eb.age >= 10 && eb.age < 64 {
                    let turn: f32 = if eb.stored_vel.x >= 0.0 { 0.0085 } else { -0.0085 };
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            TAG_BLUE_LADY => {
                // Syncopated jazz swing: brief off-beat suspension then smooth rhythmic drop!
                if eb.age >= 18 && eb.age < 28 {
                    eb.vel *= 0.90;
                } else if eb.age == 28 {
                    let spd = (128.0 * sp).max(eb.stored_vel.length() * 1.05);
                    let ang = eb.stored_vel.y.atan2(eb.stored_vel.x) + if eb.stored_vel.x >= 0.0 { -0.18 } else { 0.18 };
                    eb.vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                    eb.angle = ang - FRAC_PI_2;
                }
            }
            TAG_PRISTINE_RING => {
                // Pristine Beat zigzag lightning halo: alternating subtle CW/CCW zigzag jitter!
                if eb.age < 84 && eb.age % 12 == 0 {
                    let zig: f32 = if (eb.age / 12) % 2 == 0 { 0.24 } else { -0.24 };
                    let c = zig.cos();
                    let s = zig.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            _ => {}
        }
    }

    // -------------------------------------------------------------------------
    // Phase-specific choreography & authentic TH14 Extra patterns
    // -------------------------------------------------------------------------
    match phase {
        // =====================================================================
        // PHASE 0: 一鼓「暴れ宮太鼓」 (First Drum "Raging Temple Taiko")
        // =====================================================================
        0 => {
            // Confident rhythmic sway atop her giant bass drum
            state.boss_target = Vec2::new((tf * 0.017).sin() * 76.0, 152.0 + (tf * 0.034).cos() * 14.0);

            // Sweeping row of phantom temple-drum plume explosions!
            let drum_period = match state.difficulty {
                Difficulty::Normal => 34,
                Difficulty::Hard => 26,
                Difficulty::Lunatic => 20,
            };
            if pf % drum_period == 0 {
                let beat_idx = (pf / drum_period) % 7;
                let dx = -150.0 + (beat_idx as f32) * 50.0;
                let drum_origin = Vec2::new(dx, 92.0 - (beat_idx as f32 - 3.0).abs() * 14.0);
                spawn_shockwave(commands, assets, drum_origin, 118.0, 18);

                let spokes = match state.difficulty {
                    Difficulty::Normal => 7,
                    Difficulty::Hard => 9,
                    Difficulty::Lunatic => 11,
                };
                let base_ang = (player_pos - drum_origin).y.atan2((player_pos - drum_origin).x);
                for k in 0..spokes {
                    let a = base_ang + (k as f32 / spokes as f32) * TAU;
                    // Layered white-crimson feather plume (3 speeds per spoke!)
                    for layer in 0..3 {
                        let spd = (92.0 + (layer as f32) * 24.0) * sp;
                        let vel = Vec2::new(a.cos(), a.sin()) * spd;
                        let kind = if layer == 1 {
                            BulletKind::ScaleRed
                        } else {
                            BulletKind::RiceWhite
                        };
                        spawn_enemy_bullet(commands, assets, kind, drum_origin, vel, TAG_MIYA_DAIKO);
                    }
                }
            }

            // Central Raiko bass-drum ring pulse every 64 frames
            if pf % 64 == 32 {
                let n = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 22,
                };
                for i in 0..n {
                    let a = (i as f32 / n as f32) * TAU + (pf as f32) * 0.02;
                    let vel = Vec2::new(a.cos(), a.sin()) * (126.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::CardWhite, boss_pos, vel, 0);
                }
            }
        }

        // =====================================================================
        // PHASE 1: 五鼓「デンデン太鼓」 / 八鼓「雷神の怒り」 (Thunder God's Anger)
        // =====================================================================
        1 => {
            state.boss_target = Vec2::new((tf * 0.015).sin() * 54.0, 146.0 + (tf * 0.025).cos() * 12.0);

            // Radiant golden-yellow thunder-orb rings exploding around Raiko!
            let orb_period = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 17,
                Difficulty::Lunatic => 13,
            };
            if pf % orb_period == 0 {
                let count = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                let rot: f32 = (pf as f32) * 0.044;
                for i in 0..count {
                    let a = rot + (i as f32 / count as f32) * TAU;
                    let spd = (104.0 + (i % 2) as f32 * 28.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = if i % 2 == 0 {
                        BulletKind::OrbYellow
                    } else {
                        BulletKind::StarGold
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_RAIJIN_ORB);
                }
            }

            // Iconic radial electric cyan-white thunderbolt lasers (`spawn_laser`, `is_cyan=true`)!
            let bolt_period = match state.difficulty {
                Difficulty::Normal => 78,
                Difficulty::Hard => 64,
                Difficulty::Lunatic => 52,
            };
            if pf % bolt_period == 24 {
                let bolts = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                let sweep: f32 = if (pf / bolt_period) % 2 == 0 { 0.0045 } else { -0.0045 };
                for k in 0..bolts {
                    let a = aim + (k as f32 / bolts as f32) * TAU + 0.16;
                    spawn_laser(commands, assets, boss_pos, a, sweep, 42, 540.0, 6.0, 34, 42, 16, true);
                }
                spawn_shockwave(commands, assets, boss_pos, 185.0, 22);
            }
        }

        // =====================================================================
        // PHASE 2: 「ブルーレディショー」 (Blue Lady Show)
        // =====================================================================
        2 => {
            // Breezy rhythmic gliding across the top stage
            state.boss_target = Vec2::new((tf * 0.020).sin() * 96.0, 152.0 + (tf * 0.040).sin() * 18.0);

            // Tri-color syncopated musical-note jazz cascades (lime-yellow, cobalt-blue, ruby-red)!
            let note_period = match state.difficulty {
                Difficulty::Normal => 18,
                Difficulty::Hard => 14,
                Difficulty::Lunatic => 11,
            };
            if pf % note_period == 0 {
                let n_notes = match state.difficulty {
                    Difficulty::Normal => 10,
                    Difficulty::Hard => 14,
                    Difficulty::Lunatic => 18,
                };
                let wave = (pf / note_period) % 3;
                let kind = match wave {
                    0 => BulletKind::StarGreen,
                    1 => BulletKind::StarBlue,
                    _ => BulletKind::StarRed,
                };
                let swing: f32 = (pf as f32 * 0.052).sin() * 0.55;
                for k in 0..n_notes {
                    let frac = (k as f32 / (n_notes - 1) as f32) - 0.5;
                    let a = -FRAC_PI_2 + swing + frac * 2.35;
                    let spd = (116.0 + (k % 3) as f32 * 22.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_BLUE_LADY);
                }
            }

            // Downbeat cymbal accents from upper-left & upper-right walls
            if pf % 56 == 28 {
                for &side in &[-1.0_f32, 1.0_f32] {
                    let origin = Vec2::new(side * 158.0, 185.0);
                    let aim = (player_pos - origin).y.atan2((player_pos - origin).x);
                    for j in -2..=2 {
                        let a = aim + (j as f32) * 0.22;
                        let vel = Vec2::new(a.cos(), a.sin()) * (134.0 * sp);
                        let kind = if j % 2 == 0 { BulletKind::OrbYellow } else { BulletKind::OrbBlue };
                        spawn_enemy_bullet(commands, assets, kind, origin, vel, 0);
                    }
                }
            }
        }

        // =====================================================================
        // PHASE 3: 「プリスティンビート」 (Pristine Beat — 40-Boss Milestone Finale!)
        // =====================================================================
        _ => {
            // Centered regal percussionist posture pulsing with every Primal Beat!
            state.boss_target = Vec2::new((tf * 0.014).sin() * 38.0, 140.0 + (tf * 0.028).cos() * 12.0);

            // ICONIC EXPANDING GOLDEN-YELLOW ZIGZAG LIGHTNING RING ON EVERY PRISTINE BEAT!
            let beat_period = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 26,
            };
            if pf % beat_period == 0 {
                let ring_n = match state.difficulty {
                    Difficulty::Normal => 26,
                    Difficulty::Hard => 34,
                    Difficulty::Lunatic => 42,
                };
                let rot: f32 = (pf / beat_period) as f32 * 0.19;
                for i in 0..ring_n {
                    let a = rot + (i as f32 / ring_n as f32) * TAU;
                    let origin = boss_pos + Vec2::new(a.cos(), a.sin()) * 36.0;
                    let vel = Vec2::new(a.cos(), a.sin()) * (138.0 * sp);
                    let kind = if i % 2 == 0 {
                        BulletKind::StarGold
                    } else {
                        BulletKind::RiceGold
                    };
                    spawn_enemy_bullet(commands, assets, kind, origin, vel, TAG_PRISTINE_RING);
                }
                spawn_shockwave(commands, assets, boss_pos, 225.0, 22);
            }

            // Paired cobalt-blue & pure-white beat-pulse twin-petal rays (`RiceBlue`, `RiceWhite`)!
            let pulse_period = match state.difficulty {
                Difficulty::Normal => 21,
                Difficulty::Hard => 17,
                Difficulty::Lunatic => 13,
            };
            if pf % pulse_period == 7 {
                let rays = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                let spin: f32 = (pf as f32) * 0.036 * if (pf / 120) % 2 == 0 { 1.0 } else { -1.0 };
                for k in 0..rays {
                    let a = spin + (k as f32 / rays as f32) * TAU;
                    // Twin side-by-side paired blue/white beat-petals just like screenshot 5!
                    for &d_ang in &[-0.026_f32, 0.026_f32] {
                        let aa = a + d_ang;
                        let vel = Vec2::new(aa.cos(), aa.sin()) * (152.0 * sp);
                        let kind = if d_ang < 0.0 {
                            BulletKind::RiceBlue
                        } else {
                            BulletKind::RiceWhite
                        };
                        spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                    }
                }
            }
        }
    }
}
