//! #24 (2026-12-20) — 幻神「四面楚歌 · 至高佛徒 · 狐狗狸契约 · 饭纲权现降临 ~ Descent of Izuna Gongen」
//!
//! Original Reference:
//!   Touhou 07: Perfect Cherry Blossom (东方妖妖梦) Extra Stage Boss — Ran Yakumo (八云蓝)
//!   Shikigami's Radiance "Charming Siege from All Sides" (式辉「四面楚歌チャーミング」)
//!   Shikigami's Shot "Ultimate Buddhist" (式弹「アルティメットブディスト」)
//!   "Kokkuri-san's Contract" (「狐狗狸さんの契約」)
//!   Illusion God "Descent of Izuna Gongen" (幻神「飯綱権現降臨」)
//!
//! Faithful PCB Extra Visuals (verified from THBWiki PCB Extra screenshots):
//!   - Spawns 4 orbiting square crimson-white shikigami seals (`shikigami_seal`) around Ran.
//!   - Phase 1 (HP 100% -> 75% — 式辉「四面楚歌チャーミング」):
//!     * Giant white-rimmed crimson bubble rings (`BigOrbRed`) radiating from Ran as she glides,
//!       interlaced with dense, counter-curving cyan-white rice streams (`RiceCyan`) that spiral
//!       outward like sweeping fox-tail fans.
//!   - Phase 2 (HP 75% -> 50% — 式弹「アルティメットブディスト」):
//!     * Iconic rotating 4-armed blue-white Buddhist manji laser mandala (`spawn_laser`, `is_cyan = true`):
//!       4 radial inner beams from Ran + 4 perpendicular outer bent arms turning 90° clockwise,
//!       revolving steadily while dense showers of cobalt-rimmed white orbs (`OrbBlue`) spiral out.
//!   - Phase 3 (HP 50% -> 25% — 「狐狗狸さんの契約」):
//!     * Periodic 6-pointed crimson-gold hexagram laser seal (`spawn_laser`, `is_cyan = false`)
//!       centered around the player with a clean safe hexagonal sanctuary pocket (radius 56 px)
//!       while geometric lattices of blue-rimmed white orbs (`OrbBlue`) drift across the arena.
//!   - Phase 4 (HP 25% -> 0% — 幻神「飯綱権現降臨」):
//!     * The legendary 5-family PCB Extra climax: giant `BigOrbRed` crimson bubbles, sweeping left
//!       golden-yellow `OrbYellow` waves, sweeping right cyan `OrbCyan` waves, cascading indigo
//!       `ScaleBlue` + `RiceBlue` kunai curtains, and pulsing lavender `OrbViolet` rings!

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState, DT, HALF_H, HALF_W,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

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
    // Frame 1: spawn 4 orbiting crimson-white shikigami talisman seals
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 158.0);
        for k in 0..4 {
            let ang = (k as f32 / 4.0) * TAU + std::f32::consts::FRAC_PI_4;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 68.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 68.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.shikigami_seal.clone()),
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
    //   0 (100%->75%): Charming Siege from All Sides (四面楚歌チャーミング)
    //   1 (75%->50%):  Ultimate Buddhist (アルティメットブディスト)
    //   2 (50%->25%):  Kokkuri-san's Contract (狐狗狸さんの契約)
    //   3 (25%->0%):   Descent of Izuna Gongen (飯綱権現降臨)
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
            1 => Color::srgba(0.24, 0.42, 0.95, 0.24),
            2 => Color::srgba(0.88, 0.28, 0.34, 0.24),
            _ => Color::srgba(0.95, 0.65, 0.18, 0.26),
        };
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 320.0, 28);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 28, 210.0, 28);
        for (ent, _, _, _) in e_bullets.iter() {
            commands.entity(ent).despawn();
        }
    }

    // Rotate orbiting shikigami seals
    state.clock_angle_min += 0.024;
    let pf = state.spell_phase_age;

    match phase {
        // =====================================================================
        // PHASE 1: 式辉「四面楚歌チャーミング」 (Charming Siege from All Sides)
        // =====================================================================
        0 => {
            // Smooth figure-8 glide across upper arena
            let t = pf as f32 * 0.015;
            state.boss_target = Vec2::new(t.sin() * 96.0, 162.0 + (t * 2.0).cos() * 24.0);

            // 1. Periodic giant crimson-white bubble orb rings (BigOrbRed)
            let bubble_period: u32 = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 38,
                Difficulty::Lunatic => 32,
            };
            if pf % bubble_period == 10 {
                let n_orbs: u32 = match state.difficulty {
                    Difficulty::Normal => 10,
                    Difficulty::Hard => 13,
                    Difficulty::Lunatic => 16,
                };
                let base_ang = (pf as f32) * 0.041;
                for i in 0..n_orbs {
                    let a = base_ang + (i as f32 / n_orbs as f32) * TAU;
                    let spd = 88.0 * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::BigOrbRed,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 14.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        240,
                    );
                }
            }

            // 2. Sweeping counter-curving cyan rice streams (RiceCyan)
            let rice_period: u32 = match state.difficulty {
                Difficulty::Normal => 9,
                Difficulty::Hard => 7,
                Difficulty::Lunatic => 6,
            };
            if pf % rice_period == 0 {
                let arms: u32 = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 7,
                };
                let spin_dir: f32 = if (pf / 180) % 2 == 0 { 1.0 } else { -1.0 };
                let base = (pf as f32) * 0.095 * spin_dir;
                let tag: u8 = if spin_dir > 0.0 { 241 } else { 242 };
                for k in 0..arms {
                    let a = base + (k as f32 / arms as f32) * TAU;
                    let spd = 128.0 * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::RiceCyan,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 18.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        tag,
                    );
                }
            }

            // Gentle curvature on cyan rice streams for that signature swirling fan look
            for (_, _, mut eb, _) in e_bullets.iter_mut() {
                if eb.tag == 241 || eb.tag == 242 {
                    let turn = if eb.tag == 241 { 0.42 } else { -0.42 } * DT;
                    let (c, s) = (turn.cos(), turn.sin());
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
        }

        // =====================================================================
        // PHASE 2: 式弹「アルティメットブディスト」 (Ultimate Buddhist)
        // =====================================================================
        1 => {
            // Ran anchors near center-upper arena for the iconic spinning Buddhist mandala
            state.boss_target = Vec2::new(0.0, 96.0);

            let cf = pf % 220;
            let spin_sign: f32 = if (pf / 220) % 2 == 0 { 1.0 } else { -1.0 };

            // Every 220 frames: deploy the 4-armed spinning cyan-white manji laser wheel!
            if cf == 16 {
                let base_ang = (pf as f32) * 0.017;
                let sweep_vel = 0.34 * spin_sign;
                let arm_len = 128.0;
                let tip_len = 136.0;
                let tele: u32 = 36;
                let active: u32 = 132;
                let fade: u32 = 22;

                // 4 radial inner arms sweeping from Ran
                for k in 0..4 {
                    let a = base_ang + (k as f32) * FRAC_PI_2;
                    spawn_laser(
                        commands,
                        assets,
                        boss_pos,
                        a,
                        sweep_vel,
                        active,
                        arm_len,
                        7.5,
                        tele,
                        active,
                        fade,
                        true,
                    );
                    // 4 bent outer tips at radius 122 turning 90° clockwise (manji hooks)
                    let elbow = boss_pos + Vec2::new(a.cos(), a.sin()) * 122.0;
                    let bent_ang = a - FRAC_PI_2 * spin_sign;
                    spawn_laser(
                        commands,
                        assets,
                        elbow,
                        bent_ang,
                        sweep_vel * 0.85,
                        active,
                        tip_len,
                        6.5,
                        tele,
                        active,
                        fade,
                        true,
                    );
                }
                spawn_shockwave(commands, assets, boss_pos, 240.0, 22);
            }

            // Continuous cobalt-rimmed white orb showers (OrbBlue)
            let orb_period: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 9,
            };
            if pf % orb_period == 0 {
                let n_spokes: u32 = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let ang0 = (pf as f32) * 0.072 * (-spin_sign);
                for k in 0..n_spokes {
                    let a = ang0 + (k as f32 / n_spokes as f32) * TAU;
                    let spd = (92.0 + ((pf / orb_period + k) % 3) as f32 * 26.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbBlue,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 16.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        243,
                    );
                }
            }

            // Secondary golden shikigami talisman bursts on each half-cycle
            if cf == 110 {
                let to_p = (player_pos - boss_pos).normalize_or_zero();
                let aim = to_p.y.atan2(to_p.x);
                for i in -3..=3 {
                    let a = aim + (i as f32) * 0.14;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::CardGold,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * (148.0 * sp),
                        244,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 3: 「狐狗狸さんの契約」 (Kokkuri-san's Contract)
        // =====================================================================
        2 => {
            // Ran glides softly across the top while casting Kokkuri-san hexagram seals
            let t = pf as f32 * 0.012;
            state.boss_target = Vec2::new(t.sin() * 82.0, 178.0);

            let cf = pf % 170;
            // Every 170 frames: 6 fiery crimson-gold lasers radiating outward from a 58px
            // safe hexagonal ring around the player!
            if cf == 14 {
                let center = Vec2::new(
                    player_pos.x.clamp(-HALF_W + 64.0, HALF_W - 64.0),
                    player_pos.y.clamp(-HALF_H + 64.0, HALF_H - 90.0),
                );
                let rot = (pf as f32) * 0.013;
                let safe_r = match state.difficulty {
                    Difficulty::Normal => 62.0,
                    Difficulty::Hard => 56.0,
                    Difficulty::Lunatic => 50.0,
                };
                for k in 0..6 {
                    let a = rot + (k as f32 / 6.0) * TAU;
                    let origin = center + Vec2::new(a.cos(), a.sin()) * safe_r;
                    spawn_laser(
                        commands,
                        assets,
                        origin,
                        a,
                        0.08 * if (pf / 170) % 2 == 0 { 1.0 } else { -1.0 },
                        95,
                        360.0,
                        7.0,
                        42,
                        88,
                        20,
                        false, // crimson-magenta Kokkuri beam
                    );
                }
                spawn_shockwave(commands, assets, center, 130.0, 22);
            }

            // Dense geometric rings of blue-rimmed white orbs (OrbBlue) floating across the screen
            let ring_period: u32 = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 17,
                Difficulty::Lunatic => 14,
            };
            if pf % ring_period == 0 {
                let count: u32 = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 22,
                };
                let shift = (pf as f32) * 0.037;
                for i in 0..count {
                    let a = shift + (i as f32 / count as f32) * TAU;
                    let spd = (76.0 + (i % 2) as f32 * 22.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbBlue,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 16.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        245,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 4: 幻神「飯綱権現降臨」 (Descent of Izuna Gongen — Climax!)
        // =====================================================================
        _ => {
            // Sweeping figure-8 arc high over the arena
            let t = pf as f32 * 0.018;
            state.boss_target = Vec2::new(t.sin() * 112.0, 174.0 + (t * 2.0).sin() * 18.0);

            // 1. Giant crimson-white bubble orbs (BigOrbRed)
            let big_period: u32 = match state.difficulty {
                Difficulty::Normal => 58,
                Difficulty::Hard => 46,
                Difficulty::Lunatic => 38,
            };
            if pf % big_period == 8 {
                let n_big: u32 = match state.difficulty {
                    Difficulty::Normal => 7,
                    Difficulty::Hard => 9,
                    Difficulty::Lunatic => 11,
                };
                let base = (pf as f32) * 0.053;
                for i in 0..n_big {
                    let a = base + (i as f32 / n_big as f32) * TAU;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::BigOrbRed,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * (82.0 * sp),
                        246,
                    );
                }
            }

            // 2. Bilateral sweeping Yellow (left) & Cyan (right) medium orb wings!
            let wing_period: u32 = match state.difficulty {
                Difficulty::Normal => 13,
                Difficulty::Hard => 10,
                Difficulty::Lunatic => 8,
            };
            if pf % wing_period == 0 {
                let sweep = ((pf as f32) * 0.065).sin() * 0.52;
                let left_ang = -FRAC_PI_2 - 0.58 + sweep;
                let right_ang = -FRAC_PI_2 + 0.58 - sweep;
                for layer in 0..2 {
                    let spd = (108.0 + layer as f32 * 28.0) * sp;
                    let la = left_ang + (layer as f32 - 0.5) * 0.16;
                    let ra = right_ang - (layer as f32 - 0.5) * 0.16;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbYellow,
                        boss_pos + Vec2::new(-18.0, 0.0),
                        Vec2::new(la.cos(), la.sin()) * spd,
                        247,
                    );
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbCyan,
                        boss_pos + Vec2::new(18.0, 0.0),
                        Vec2::new(ra.cos(), ra.sin()) * spd,
                        247,
                    );
                }
            }

            // 3. Cascading indigo kunai-arrowhead / rice curtain (ScaleBlue + RiceBlue)
            let kunai_period: u32 = match state.difficulty {
                Difficulty::Normal => 16,
                Difficulty::Hard => 12,
                Difficulty::Lunatic => 10,
            };
            if pf % kunai_period == 4 {
                let to_p = (player_pos - boss_pos).normalize_or_zero();
                let aim = to_p.y.atan2(to_p.x);
                let fan: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                for k in -fan..=fan {
                    let a = aim + (k as f32) * 0.13 + ((pf as f32) * 0.09).sin() * 0.06;
                    let kind = if (k + (pf as i32)) % 2 == 0 {
                        BulletKind::ScaleBlue
                    } else {
                        BulletKind::RiceBlue
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * (152.0 * sp),
                        248,
                    );
                }
            }

            // 4. Pulsing lavender-violet aura rings (OrbViolet)
            let vio_period: u32 = match state.difficulty {
                Difficulty::Normal => 44,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 28,
            };
            if pf % vio_period == 22 {
                let cnt: u32 = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 15,
                    Difficulty::Lunatic => 18,
                };
                let rot = (pf as f32) * 0.08 + PI / cnt as f32;
                for i in 0..cnt {
                    let a = rot + (i as f32 / cnt as f32) * TAU;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbViolet,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * (96.0 * sp),
                        249,
                    );
                }
            }
        }
    }
}
