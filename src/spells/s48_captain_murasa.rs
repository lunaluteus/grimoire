//! #48 (2026-12-21) — 锚符「击沉之锚 · 深度漩涡 · 沉没幽灵 · 幽灵船永久停泊 ~ Captain Murasa」
//!
//! Original Reference:
//!   Touhou 12: Undefined Fantastic Object (东方星莲船) Stage 4 Boss
//!   Boss: Minamitsu Murasa (村纱水蜜) — completes the UFO Stage 4–Extra lineup!
//!   Capsize "Sinking Anchor" (転覆「撃沈アンカー」)
//!   Drowning Sign "Deep Vortex" (溺符「ディープヴォーテックス」)
//!   Ghost "Sinker Ghost" (幽霊「シンカーゴースト」)
//!   Harbor Sign "Phantom Ship Harbor" & "Eternal Anchorage of the Ghost Ship"
//!   (湊符「ファントムシップハーバー」 / 湊符「幽霊船永久停泊」)
//!
//! Faithful Visuals (verified from THBWiki UFO official portrait `portrait.png` & gameplay
//! screenshots `spell_0.jpg`, `deep_vortex.jpg`, `spell_3.jpg`, `spell_6.jpg`, `eternal_anchorage.jpg`):
//!   - Minamitsu Murasa sprite (`boss_murasa`: giant steel ship's anchor curving behind her back,
//!     white sailor middy uniform & shorts trimmed with deep sea-teal double white stripes, vivid
//!     crimson sailor neckerchief, short wavy black bob hair, sea-emerald eyes, tilted white sailor
//!     cap with navy anchor badge, and raised right hand gripping a wooden bailing ladle `hishaku`)
//!     + 4 orbiting glowing spectral teal-outlined blue-white Anchor Spirits (`murasa_anchor_orb`)!
//!   - Phase 0 (HP 100% -> 75% — 転覆「撃沈アンカー」 Sinking Anchor, `spell_0.jpg`):
//!     * Sweeping curved anchor-chain arcs of bright blue-rimmed white orbs (`OrbBlue`, `OrbFrost`,
//!       tag 250) arcing downward like heavy chains hurled into the deep, paired with massive
//!       emerald-cyan anchor impacts (`BigOrbEmerald` + `OrbCyan` + `RiceWhite` sea-spray bursts, tag 251)!
//!   - Phase 1 (HP 75% -> 50% — 溺符「ディープヴォーテックス」 Deep Vortex, `deep_vortex.jpg`):
//!     * Swirling abyssal blue-violet & aqua diamond-drop whirlpool (`RiceBlue`, `RiceCyan`, `OrbFrost`,
//!       tag 252) curving tangentially into a giant ocean maelstrom as Murasa prowls the vortex rim!
//!   - Phase 2 (HP 50% -> 25% — 幽霊「シンカーゴースト」 Sinker Ghost, `spell_3.jpg`):
//!     * Murasa phases between spectral anchor perches, leaving twin overlapping concentric vortex
//!       rings of tightly-packed indigo-white kunai/rice bullets (`RiceBlue`, `RiceWhite`, tag 253)
//!       blooming into ghostly wakes with scattered sea-foam sparks (`OrbCyan`)!
//!   - Phase 3 (HP 25% -> 0% — 湊符「ファントムシップハーバー / 幽霊船永久停泊」, `spell_6.jpg`, `eternal_anchorage.jpg`):
//!     * Torrential luminous blue-white sea-foam spiral cascades (`OrbBlue`, `OrbCyan`, `OrbFrost`)
//!       interleaved with giant emerald-teal Spectral Anchor drops (`BigOrbEmerald`, `StarCyan`) and
//!       sweeping abyssal ship-wake `spawn_spark_laser` rays!

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, spawn_spark_laser,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_ANCHOR_CHAIN: u8 = 250;
const TAG_ANCHOR_SPLASH: u8 = 251;
const TAG_DEEP_VORTEX: u8 = 252;
const TAG_SINKER_RING: u8 = 253;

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
    // Frame 1: deploy 4 orbiting spectral teal-outlined Anchor Spirits (`murasa_anchor_orb`!)
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 150.0);
        for k in 0..4 {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 88.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 88.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.murasa_anchor_orb.clone()),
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
    //   0 (100%->75%): 転覆「撃沈アンカー」 (Sinking Anchor Chains + Sea-Spray Splashes)
    //   1 (75%->50%):  溺符「ディープヴォーテックス」 (Deep-Sea Swirling Whirlpool)
    //   2 (50%->25%):  幽霊「シンカーゴースト」 (Twin Overlapping Concentric Sinker Ghost Rings)
    //   3 (25%->0%):   湊符「ファントムシップハーバー / 幽霊船永久停泊」 (Anchor Barrage + Foam Vortex)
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
        spawn_shockwave(commands, assets, boss_pos, 275.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 40, 225.0, 30);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame bullet kinematics (tags 250..=253)
    for (_, _, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_ANCHOR_CHAIN => {
                // Heavy iron anchor chain whips downward with gentle maritime gravity
                if eb.age < 110 {
                    eb.vel.y -= 1.35 * sp;
                }
            }
            TAG_ANCHOR_SPLASH => {
                // Upward sea-spray splash arcs over and falls back down like crashing surf
                if eb.age < 90 {
                    eb.vel.y -= 2.15 * sp;
                }
            }
            TAG_DEEP_VORTEX => {
                // Swirling abyssal maelstrom curve
                if eb.age >= 10 && eb.age < 96 {
                    let turn = 0.0155 * sp;
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            TAG_SINKER_RING => {
                // Twin concentric ghost rings expand smoothly with gentle eerie curl
                if eb.age >= 16 && eb.age < 72 {
                    let turn = -0.011 * sp;
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            _ => {}
        }
    }

    let t = age as f32;

    match phase {
        // =====================================================================
        // PHASE 0 — 転覆「撃沈アンカー」 Capsize "Sinking Anchor" (`spell_0.jpg`)
        // =====================================================================
        0 => {
            state.boss_target = Vec2::new((t * 0.019).sin() * 112.0, 152.0 + (t * 0.031).cos() * 20.0);

            // Continuous arcing blue-white anchor chain whips flung outward & curving down!
            let chain_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 6,
                Difficulty::Hard => 5,
                Difficulty::Lunatic => 4,
            };
            if age % chain_cadence == 0 {
                let k = (age / chain_cadence) as f32;
                let base_ang = (k * 0.24).sin() * 1.15 + FRAC_PI_2 * 0.45;
                for side in [-1.0_f32, 1.0_f32] {
                    let a = FRAC_PI_2 + side * (0.48 + (k * 0.17).cos() * 0.42) + base_ang * 0.12;
                    for layer in 0..2 {
                        let spd = (108.0 + (layer as f32) * 32.0) * sp;
                        let kind = if layer == 0 { BulletKind::OrbBlue } else { BulletKind::OrbFrost };
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            boss_pos + Vec2::new(a.cos(), a.sin()) * 16.0,
                            Vec2::new(a.cos(), a.sin()) * spd,
                            TAG_ANCHOR_CHAIN,
                        );
                    }
                }
            }

            // Heavy emerald-cyan Sinking Anchor drops + foaming ocean-spray rebound bursts!
            let anchor_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 78,
                Difficulty::Hard => 64,
                Difficulty::Lunatic => 52,
            };
            if age % anchor_cadence == 22 {
                let to_p = (player_pos - boss_pos).normalize_or_zero();
                let aim = to_p.y.atan2(to_p.x);
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::BigOrbEmerald,
                    boss_pos + Vec2::new(aim.cos(), aim.sin()) * 18.0,
                    Vec2::new(aim.cos(), aim.sin()) * (162.0 * sp),
                    0,
                );
                let splash_n: usize = match state.difficulty {
                    Difficulty::Normal => 10,
                    Difficulty::Hard => 14,
                    Difficulty::Lunatic => 18,
                };
                for i in 0..splash_n {
                    let frac = (i as f32 / (splash_n as f32 - 1.0)) - 0.5;
                    let sa = FRAC_PI_2 + frac * 1.45;
                    let spd = (132.0 + ((i % 3) as f32) * 26.0) * sp;
                    let kind = if i % 2 == 0 { BulletKind::OrbCyan } else { BulletKind::RiceWhite };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        Vec2::new(player_pos.x.clamp(-145.0, 145.0), -250.0),
                        Vec2::new(sa.cos(), sa.sin()) * spd,
                        TAG_ANCHOR_SPLASH,
                    );
                }
                state.screen_shake = state.screen_shake.max(3.6);
            }
        }

        // =====================================================================
        // PHASE 1 — 溺符「ディープヴォーテックス」 Deep Vortex (`deep_vortex.jpg`)
        // =====================================================================
        1 => {
            let orbit = t * 0.022;
            state.boss_target = Vec2::new(orbit.cos() * 116.0, 134.0 + (orbit * 2.0).sin() * 34.0);

            let vort_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 9,
                Difficulty::Hard => 7,
                Difficulty::Lunatic => 6,
            };
            if age % vort_cadence == 0 {
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 7,
                    Difficulty::Hard => 9,
                    Difficulty::Lunatic => 11,
                };
                let spin = t * 0.055;
                for k in 0..arms {
                    let a = spin + (k as f32 / arms as f32) * TAU;
                    let kind = match k % 3 {
                        0 => BulletKind::RiceBlue,
                        1 => BulletKind::RiceCyan,
                        _ => BulletKind::OrbFrost,
                    };
                    let spd = (104.0 + ((k % 2) as f32) * 24.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 14.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        TAG_DEEP_VORTEX,
                    );
                }
            }

            // Deep-sea rising bubble columns (`OrbCyan`, `OrbBlue`)
            if age % 34 == 0 {
                let col_n: usize = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 12,
                };
                let to_p = (player_pos - boss_pos).normalize_or_zero();
                let aim = to_p.y.atan2(to_p.x);
                for k in 0..col_n {
                    let a = aim + (k as f32 / col_n as f32) * TAU;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbBlue,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 20.0,
                        Vec2::new(a.cos(), a.sin()) * (126.0 * sp),
                        0,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 2 — 幽霊「シンカーゴースト」 Sinker Ghost (`spell_3.jpg`)
        // =====================================================================
        2 => {
            let cycle = 86_u32;
            let local = age % cycle;
            let hop = age / cycle;
            let perch_x = match hop % 4 {
                0 => -108.0,
                1 => 96.0,
                2 => -62.0,
                _ => 118.0,
            };
            let perch_y = if hop % 2 == 0 { 164.0 } else { 112.0 };
            state.boss_target = Vec2::new(perch_x, perch_y);

            // Twin overlapping concentric indigo-white Sinker Ghost kunai rings (`spell_3.jpg`!)
            if local == 18 || local == 34 {
                let ring_n: usize = match state.difficulty {
                    Difficulty::Normal => 22,
                    Difficulty::Hard => 28,
                    Difficulty::Lunatic => 34,
                };
                let offset = if local == 18 { Vec2::new(-38.0, -24.0) } else { Vec2::new(38.0, -56.0) };
                let center = (boss_pos + offset).clamp(Vec2::new(-160.0, -40.0), Vec2::new(160.0, 210.0));
                let phase_ang = (hop as f32) * 0.41 + if local == 34 { 0.17 } else { 0.0 };
                for i in 0..ring_n {
                    let a = phase_ang + (i as f32 / ring_n as f32) * TAU;
                    for (spd_m, kind) in [(88.0, BulletKind::RiceBlue), (118.0, BulletKind::RiceWhite)] {
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            center + Vec2::new(a.cos(), a.sin()) * 12.0,
                            Vec2::new(a.cos(), a.sin()) * (spd_m * sp),
                            TAG_SINKER_RING,
                        );
                    }
                }
                spawn_shockwave(commands, assets, center, 150.0, 18);
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            // Drifting eerie sea-green/cyan spirit sparks (`OrbCyan`, `OrbGreen`)
            if age % 14 == 0 {
                let a = (t * 0.13).sin() * 2.4 - FRAC_PI_2;
                let kind = if (age / 14) % 2 == 0 { BulletKind::OrbCyan } else { BulletKind::OrbGreen };
                spawn_enemy_bullet(
                    commands,
                    assets,
                    kind,
                    boss_pos,
                    Vec2::new(a.cos(), a.sin()) * (94.0 * sp),
                    0,
                );
            }
        }

        // =====================================================================
        // PHASE 3 — 湊符「ファントムシップハーバー / 幽霊船永久停泊」 (`spell_6.jpg`, `eternal_anchorage.jpg`)
        // =====================================================================
        _ => {
            let cycle = 136_u32;
            let local = age % cycle;
            let step_c = age / cycle;
            let sway = if step_c % 2 == 0 { 1.0_f32 } else { -1.0_f32 };
            state.boss_target = Vec2::new(sway * 92.0 * (t * 0.017).sin(), 144.0 + (t * 0.025).cos() * 24.0);

            // Sweeping abyssal ship-wake lasers telegraph & fire
            if local == 12 {
                let to_p = (player_pos - boss_pos).normalize_or_zero();
                state.spark_aim = to_p.y.atan2(to_p.x);
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 225.0, 24);
            }
            if local == 28 {
                let aim = state.spark_aim;
                for &(d_ang, sweep) in &[(-0.34_f32, 0.0022 * sway), (0.34_f32, -0.0022 * sway)] {
                    spawn_spark_laser(
                        commands,
                        assets,
                        boss_pos,
                        aim + d_ang,
                        sweep * sp,
                        18,
                        720.0,
                        17.0,
                        28,
                        58,
                        16,
                    );
                }
            }
            if local == 56 {
                state.screen_shake = state.screen_shake.max(6.4);
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            // Torrential blue-white ocean-foam spiral streams (`eternal_anchorage.jpg`!)
            let foam_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 8,
                Difficulty::Hard => 6,
                Difficulty::Lunatic => 5,
            };
            if age % foam_cadence == 0 {
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let spin = t * 0.072 * sway;
                for k in 0..arms {
                    let a = spin + (k as f32 / arms as f32) * TAU;
                    let kind = match k % 3 {
                        0 => BulletKind::OrbBlue,
                        1 => BulletKind::OrbCyan,
                        _ => BulletKind::OrbFrost,
                    };
                    let spd = (108.0 + ((k % 2) as f32) * 28.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 16.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        0,
                    );
                }
            }

            // Giant emerald-teal Spectral Anchor drops raining toward the harbor floor (`spell_6.jpg`!)
            let anchor_rain: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 26,
            };
            if age % anchor_rain == 0 {
                let n_anc: usize = match state.difficulty {
                    Difficulty::Normal => 3,
                    Difficulty::Hard => 4,
                    Difficulty::Lunatic => 5,
                };
                let base_a = -FRAC_PI_2 + ((age / anchor_rain) as f32 * 0.37).sin() * 0.25;
                for j in 0..n_anc {
                    let frac = (j as f32 / (n_anc as f32 - 1.0)) - 0.5;
                    let a = base_a + frac * 1.35;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::BigOrbEmerald,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 20.0,
                        Vec2::new(a.cos(), a.sin()) * (134.0 * sp),
                        TAG_ANCHOR_CHAIN,
                    );
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::StarCyan,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 20.0,
                        Vec2::new(a.cos(), a.sin()) * (168.0 * sp),
                        0,
                    );
                }
            }
        }
    }
}
