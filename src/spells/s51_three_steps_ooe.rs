//! #51 (2026-12-21) —
//! 鬼符「怪力乱神 · 地狱之苦轮 · 罪人不释之枷 · 三步必杀 ~ Sake Dish on Mt. Ooe」
//!
//! Original Reference:
//!   Touhou 11: Subterranean Animism (东方地灵殿) Stage 3 Boss
//!   Boss: Yuugi Hoshiguma (星熊勇仪) — The Spoken-of Unexplainable Phenomena (One of the Four Devas!)
//!   Completes the SA Stage 3–Extra lineup (#51 Yuugi, #26 Satori, #39 Orin, #06 Okuu, #10 Koishi)!
//!   Oni Sign "Anomalies, Strength, Disorder, and Spirits" (鬼符「怪力乱神」)
//!   Mysterious Ring "Hell's Wheel of Pain" (怪輪「地獄の苦輪」)
//!   Shackle Sign "Shackles a Criminal Can't Take Off" (枷符「咎人の外さぬ枷」)
//!   Big Four Arcanum "Knock Out In Three Steps" (四天王奥義「三歩必殺」)
//!
//! Faithful Visuals (verified from THBWiki SA official portrait `portrait.png` & gameplay
//! screenshots `kairiki.jpg`, `hell_wheel.jpg`, `shackles.jpg`, `three_steps_1.jpg`, `three_steps_2.jpg`):
//!   - Yuugi Hoshiguma sprite (`boss_yuugi`: tall single scarlet forehead oni horn with bright
//!     golden 5-pointed star, flowing golden-olive wavy hair, crimson eyes & vermilion cheek
//!     blushes, white short-sleeved tunic with deep maroon trim, red lacquer Hoshiguma sake dish
//!     with golden star rim, silver iron shackles & broken chains on wrists and ankles, periwinkle
//!     floral pleated skirt with vertical burgundy stripes & coral-magenta sawtooth hem) +
//!     3 orbiting crimson-gold Hoshiguma Sake Spirit Orbs (`yuugi_sake_orb`)!
//!   - Phase 0 (HP 100% -> 75% — 鬼符「怪力乱神」, `kairiki.jpg`):
//!     * Sweeping pinwheel vortex arms of glowing crimson `ScaleRed` curving outward from Yuugi's
//!       magic circle (tag 161), punctuated by bursting `ScaleMagenta` counter-clusters!
//!   - Phase 1 (HP 75% -> 50% — 怪輪「地獄の苦輪」, `hell_wheel.jpg`):
//!     * Huge electric-cobalt flaming bullet rings ("Hell's Wheels of Pain", `OrbBlue` & `OrbCyan`,
//!       tag 162) drifting across the arena while dense pale mint `PelletCyan` & `RiceWhite` swirl down!
//!   - Phase 2 (HP 50% -> 25% — 枷符「咎人の外さぬ枷」, `shackles.jpg`):
//!     * Giant 10-orb violet-indigo `BigOrbViolet` shackle collars with central core orb (tag 163)
//!       sweeping toward the player alongside dense `PelletCyan` / `OrbFrost` clouds & cobalt rings!
//!   - Phase 3 (HP 25% -> 0% — 四天王奥義「三歩必殺」, `three_steps_1.jpg` & `three_steps_2.jpg`):
//!     * Iconic rhythmic 3-step stomping finale (`Step 1` -> `Step 2` -> `Step 3`): dense crimson-white
//!       `OrbRed` outer barrier rings + concentric sunbursts alternating between `RiceCyan`/`RiceBlue`
//!       and `ScaleMagenta`/`RiceRed` (tag 164) with tectonic screen-shake shockwaves!

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_KAIRIKI_ARM: u8 = 161;
const TAG_HELL_WHEEL: u8 = 162;
const TAG_SHACKLE_RING: u8 = 163;
const TAG_THREE_STEPS: u8 = 164;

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
    // Frame 1: deploy 3 orbiting crimson-gold Hoshiguma Sake Spirit Orbs (`yuugi_sake_orb`)
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 148.0);
        for k in 0..3_usize {
            let ang: f32 = (k as f32 / 3.0) * TAU + FRAC_PI_2;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 86.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 86.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.yuugi_sake_orb.clone()),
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
        state.screen_shake = state.screen_shake.max(5.8);
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 300.0, 28);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 48, 250.0, 32);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame bullet kinematics (tags 161..=164)
    for (_, _, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_KAIRIKI_ARM => {
                // Curved oni pinwheel vortex arms (`kairiki.jpg`!)
                if eb.age >= 6 && eb.age < 52 {
                    let turn: f32 = 0.017;
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.006;
                }
            }
            TAG_HELL_WHEEL => {
                // Gentle swirling drift on the giant cobalt Hell's Wheel rims (`hell_wheel.jpg`!)
                if eb.age >= 12 && eb.age < 100 {
                    let turn: f32 = 0.0045;
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            TAG_SHACKLE_RING => {
                // Heavy iron shackle collar accelerates smoothly after release (`shackles.jpg`!)
                if eb.age >= 18 && eb.age < 46 {
                    eb.vel *= 1.016;
                }
            }
            TAG_THREE_STEPS => {
                // Rhythmic freeze-and-burst pulse matching the 3 footsteps (`three_steps_1/2.jpg`!)
                if eb.age >= 14 && eb.age < 26 {
                    eb.vel *= 0.94;
                } else if eb.age >= 26 && eb.age < 44 {
                    eb.vel *= 1.055;
                }
            }
            _ => {}
        }
    }

    let t = age as f32;

    match phase {
        // =====================================================================
        // PHASE 0 — 鬼符「怪力乱神」 (`kairiki.jpg`)
        // =====================================================================
        0 => {
            state.boss_target = Vec2::new((t * 0.014).sin() * 88.0, 148.0 + (t * 0.021).cos() * 20.0);

            // Pinwheel vortex arms of glowing crimson `ScaleRed` (`kairiki.jpg`!)
            let arm_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 6,
                Difficulty::Hard => 5,
                Difficulty::Lunatic => 4,
            };
            if age % arm_cadence == 0 {
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 12,
                };
                let spin = t * 0.044;
                for k in 0..arms {
                    let a = spin + (k as f32 / arms as f32) * TAU;
                    let spd = (108.0 + ((age / arm_cadence) % 3) as f32 * 16.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::ScaleRed,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 16.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        TAG_KAIRIKI_ARM,
                    );
                }
            }

            // Secondary violet-magenta bursting scale clusters lower/flanking (`kairiki.jpg`!)
            let burst_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 64,
                Difficulty::Hard => 52,
                Difficulty::Lunatic => 42,
            };
            if age % burst_cadence == 22 {
                let side: f32 = if (age / burst_cadence) % 2 == 0 { 1.0 } else { -1.0 };
                let anchor = Vec2::new(side * 125.0, boss_pos.y - 78.0);
                let to_p = (player_pos - anchor).normalize_or_zero();
                let aim = to_p.y.atan2(to_p.x);
                let n_mag: i32 = match state.difficulty {
                    Difficulty::Normal => 3,
                    Difficulty::Hard => 4,
                    Difficulty::Lunatic => 5,
                };
                for j in -n_mag..=n_mag {
                    let a = aim + (j as f32) * 0.17;
                    let spd = (132.0 + (j.abs() as f32) * 10.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::ScaleMagenta,
                        anchor,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        0,
                    );
                }
                spawn_particles(commands, assets, &mut state.rng, anchor, 14, 150.0, 18);
            }
        }

        // =====================================================================
        // PHASE 1 — 怪輪「地獄の苦輪」 (`hell_wheel.jpg`)
        // =====================================================================
        1 => {
            state.boss_target = Vec2::new((t * 0.017).sin() * 112.0, 142.0 + (t * 0.025).cos() * 24.0);

            // Huge electric-blue flaming circular Hell's Wheels drifting downward (`hell_wheel.jpg`!)
            let wheel_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 88,
                Difficulty::Hard => 74,
                Difficulty::Lunatic => 60,
            };
            if age % wheel_cadence == 12 {
                let idx = age / wheel_cadence;
                let side: f32 = if idx % 2 == 0 { -1.0 } else { 1.0 };
                let center = Vec2::new(
                    (boss_pos.x * 0.55 + side * 86.0).clamp(-150.0, 150.0),
                    boss_pos.y - 26.0,
                );
                let to_p = (player_pos - center).normalize_or_zero();
                let drift = to_p * (86.0 * sp);
                let rim_n: usize = match state.difficulty {
                    Difficulty::Normal => 18,
                    Difficulty::Hard => 22,
                    Difficulty::Lunatic => 26,
                };
                let radius: f32 = 66.0;
                for k in 0..rim_n {
                    let a = (k as f32 / rim_n as f32) * TAU;
                    let pos = center + Vec2::new(a.cos(), a.sin()) * radius;
                    let kind = if k % 2 == 0 {
                        BulletKind::OrbBlue
                    } else {
                        BulletKind::OrbCyan
                    };
                    spawn_enemy_bullet(commands, assets, kind, pos, drift, TAG_HELL_WHEEL);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, center, 165.0, 20);
            }

            // Dense pale mint-white pellet rain swirling across the subterranean hall (`hell_wheel.jpg`!)
            let rain_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 11,
                Difficulty::Hard => 8,
                Difficulty::Lunatic => 6,
            };
            if age % rain_cadence == 0 {
                let count: usize = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let base_a = t * 0.068;
                for k in 0..count {
                    let a = base_a + (k as f32 / count as f32) * TAU;
                    let spd = (96.0 + ((k % 3) as f32) * 26.0) * sp;
                    let kind = if k % 2 == 0 {
                        BulletKind::PelletCyan
                    } else {
                        BulletKind::RiceWhite
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 24.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        0,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 2 — 枷符「咎人の外さぬ枷」 (`shackles.jpg`)
        // =====================================================================
        2 => {
            state.boss_target = Vec2::new((t * 0.015).sin() * 98.0, 146.0 + (t * 0.022).cos() * 20.0);

            // Iconic 10-orb giant violet-indigo shackle collar + center orb (`shackles.jpg`!)
            let shackle_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 96,
                Difficulty::Hard => 80,
                Difficulty::Lunatic => 66,
            };
            if age % shackle_cadence == 16 {
                let to_p = (player_pos - boss_pos).normalize_or_zero();
                let vel = to_p * (84.0 * sp);
                let ring_n: usize = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 12,
                };
                let ring_r: f32 = 54.0;
                // Central core giant violet orb
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::BigOrbViolet,
                    boss_pos,
                    vel,
                    TAG_SHACKLE_RING,
                );
                // Surrounding ring of giant violet shackle orbs
                for k in 0..ring_n {
                    let a = (k as f32 / ring_n as f32) * TAU + t * 0.03;
                    let p = boss_pos + Vec2::new(a.cos(), a.sin()) * ring_r;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::BigOrbViolet,
                        p,
                        vel,
                        TAG_SHACKLE_RING,
                    );
                }
                state.screen_shake = state.screen_shake.max(4.6);
                state.sfx_mask |= SFX_TIME_RESUME;
                spawn_shockwave(commands, assets, boss_pos, 220.0, 22);
            }

            // Flanking cobalt flame wheel + dense mint-white pellet mist (`shackles.jpg`!)
            let mist_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 10,
                Difficulty::Hard => 8,
                Difficulty::Lunatic => 6,
            };
            if age % mist_cadence == 0 {
                let n_m: usize = match state.difficulty {
                    Difficulty::Normal => 7,
                    Difficulty::Hard => 9,
                    Difficulty::Lunatic => 11,
                };
                let base_a = -t * 0.055;
                for k in 0..n_m {
                    let a = base_a + (k as f32 / n_m as f32) * TAU;
                    let spd = (102.0 + ((k % 3) as f32) * 24.0) * sp;
                    let kind = match k % 3 {
                        0 => BulletKind::PelletCyan,
                        1 => BulletKind::OrbFrost,
                        _ => BulletKind::ScaleBlue,
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 20.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        0,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 3 — 四天王奥義「三歩必殺」 (`three_steps_1.jpg` & `three_steps_2.jpg`)
        // =====================================================================
        _ => {
            // Iconic 3-step stomping cycle: Step 1 (frame 12), Step 2 (frame 48), Step 3 (frame 84)!
            let cycle = 132_u32;
            let local = age % cycle;
            let step_cycle = age / cycle;
            let cyan_palette = step_cycle % 2 == 0;
            let sway: f32 = if cyan_palette { 1.0 } else { -1.0 };

            // Yuugi marches three deliberate heavy steps in a triangle across the center arena!
            state.boss_target = if local < 42 {
                Vec2::new(sway * 54.0, 152.0)
            } else if local < 80 {
                Vec2::new(-sway * 44.0, 118.0)
            } else {
                Vec2::new(0.0, 86.0)
            };

            // STEP 1 (local == 12): Massive outer crimson-white `OrbRed` shockwave boundary (`three_steps_1.jpg`)
            if local == 12 {
                let n_outer: usize = match state.difficulty {
                    Difficulty::Normal => 26,
                    Difficulty::Hard => 34,
                    Difficulty::Lunatic => 42,
                };
                let off = (step_cycle as f32) * 0.23;
                for k in 0..n_outer {
                    let a = off + (k as f32 / n_outer as f32) * TAU;
                    for &spd_mul in &[1.0_f32, 1.22_f32] {
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            BulletKind::OrbRed,
                            boss_pos + Vec2::new(a.cos(), a.sin()) * 26.0,
                            Vec2::new(a.cos(), a.sin()) * (124.0 * spd_mul * sp),
                            TAG_THREE_STEPS,
                        );
                    }
                }
                state.screen_shake = state.screen_shake.max(6.2);
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 320.0, 26);
            }

            // STEP 2 (local == 48): Middle sunburst ring (`RiceCyan` on even cycles, `ScaleMagenta` on odd!)
            if local == 48 {
                let n_mid: usize = match state.difficulty {
                    Difficulty::Normal => 24,
                    Difficulty::Hard => 32,
                    Difficulty::Lunatic => 40,
                };
                let kind_mid = if cyan_palette {
                    BulletKind::RiceCyan
                } else {
                    BulletKind::ScaleMagenta
                };
                let off = (step_cycle as f32) * 0.37 + 0.11;
                for k in 0..n_mid {
                    let a = off + (k as f32 / n_mid as f32) * TAU;
                    let spd = (114.0 + ((k % 3) as f32) * 18.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind_mid,
                        boss_pos + Vec2::new(a.cos(), a.sin()) * 18.0,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        TAG_THREE_STEPS,
                    );
                }
                state.screen_shake = state.screen_shake.max(7.2);
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 290.0, 24);
            }

            // STEP 3 (local == 84): Dense inner royal-blue (`RiceBlue`) / coral-red (`RiceRed`) third-step finisher!
            if local == 84 {
                let n_in: usize = match state.difficulty {
                    Difficulty::Normal => 28,
                    Difficulty::Hard => 36,
                    Difficulty::Lunatic => 44,
                };
                let kind_in = if cyan_palette {
                    BulletKind::RiceBlue
                } else {
                    BulletKind::RiceRed
                };
                let off = (step_cycle as f32) * 0.51;
                for k in 0..n_in {
                    let a = off + (k as f32 / n_in as f32) * TAU;
                    for &spd_mul in &[0.86_f32, 1.12_f32] {
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind_in,
                            boss_pos + Vec2::new(a.cos(), a.sin()) * 12.0,
                            Vec2::new(a.cos(), a.sin()) * (128.0 * spd_mul * sp),
                            TAG_THREE_STEPS,
                        );
                    }
                }
                state.screen_shake = state.screen_shake.max(8.8);
                state.sfx_mask |= SFX_TIME_RESUME;
                spawn_shockwave(commands, assets, boss_pos, 340.0, 30);
                spawn_particles(commands, assets, &mut state.rng, boss_pos, 52, 260.0, 30);
            }
        }
    }
}
