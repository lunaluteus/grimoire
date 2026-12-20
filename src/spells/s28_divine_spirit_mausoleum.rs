//! #28 (2026-12-20) — 圣德「十二阶之色彩 · 日出之处的道士 · 豪族乱舞 · 星辰降落的神灵庙 ~ Divine Spirit Mausoleum」
//!
//! Original Reference:
//!   Touhou 13: Ten Desires (东方神灵庙) Stage 6 Final Boss — Toyosatomimi no Miko (丰聪耳神子)
//!   Honor "Colors of Twelve Levels" (名誉「十二階の色彩」)
//!   Hermit Sign "Taoist of the Land of the Rising Sun" (仙符「日出ずる処の道士」)
//!   Summon "Royal Clan's Chaotic Dance" (召喚「豪族乱舞」)
//!   "Falling Stars on Divine Spirit Mausoleum" (「星降る神霊廟」) + Armillary Sphere accent (秘宝「斑鳩寺の天球儀」)
//!
//! Faithful TH13 Stage 6 Visuals (verified from THBWiki Ten Desires official art & gameplay screenshots):
//!   - Toyosatomimi no Miko sprite (`boss_miko`: blazing golden-orange fiery aura, ash-blonde wavy hair
//!     with twin owl-ear tufts, deep purple earmuff headphones with golden `和` highlight, cream-to-salmon
//!     tunic with pink-indigo seal-script sash, royal purple pleated skirt, upright golden Shaku &
//!     diagonal black Seven-Star Sword with radiant sun-ray hilt) + twin orbiting `taoist_wheel_orb`
//!     familiars (Futo & Tojiko clan spirits).
//!   - Phase 1 (HP 100% -> 75% — 名誉「十二階の色彩」):
//!     * Double-layered swirling vortex curtains of scale & rice petals in the canonical 12-rank colors
//!       (`ScaleMagenta`, `ScaleBlue`, `ScaleRed`, `ScaleGold`, `ScaleOrange`, `ScaleGreen`, `RiceWhite`)
//!       interleaving clockwise and counterclockwise around Miko's fiery aura (tags 240/241).
//!   - Phase 2 (HP 75% -> 50% — 仙符「日出ずる処の道士」):
//!     * Giant blazing concentric golden solar corona rings (`OrbYellow`, `OrbOrange`, `StarGold`, tag 242)
//!       pulsing outward from Miko like the rising sun filling the horizon, framed by sweeping crimson-gold
//!       imperial sunbeam lasers (`spawn_laser`, `is_cyan = false`).
//!   - Phase 3 (HP 50% -> 25% — 召喚「豪族乱舞」):
//!     * Twin summoned royal-clan spirits (Futo & Tojiko) dancing across the lower-mid arena, firing
//!       signature curved fans of icy cyan-white arrows (`RiceCyan`, `KnifeBlue`, `RiceWhite`, tag 243)
//!       while Miko rains royal crimson-gold talismans (`CardGold`, `CardRed`) from above!
//!   - Phase 4 (HP 25% -> 0% — 「星降る神霊廟」 & 「斑鳩寺の天球儀」):
//!     * Iconic Stage 6 finale: luminous multi-colored divine spirit orbs (`BigOrbViolet`, `BigOrbEmerald`,
//!       `BigOrbRed`, `OrbCyan`, `OrbYellow`, `OrbViolet`, `OrbGreen`, tag 244) spiraling in radiant
//!       constellations across the mausoleum, interleaved with rotating blue-violet Armillary Sphere rings
//!       (`BigOrbViolet` + `OrbBlue`, tag 245) and shimmering falling starlight (`StarGold`, `StarCyan`).

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState, HALF_H, HALF_W,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const TAG_TWELVE_CW: u8 = 240;
const TAG_TWELVE_CCW: u8 = 241;
const TAG_RISING_SUN: u8 = 242;
const TAG_CLAN_ARROW: u8 = 243;
const TAG_DIVINE_SPIRIT: u8 = 244;
const TAG_ARMILLARY_ORB: u8 = 245;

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
    // Frame 1: deploy twin orbiting teal-cyan Taoist wheel familiars (Futo & Tojiko) around Miko
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 148.0);
        for k in 0..2 {
            let ang: f32 = (k as f32) * PI;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 76.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 76.0,
                    is_cyan: k == 0,
                },
                Mesh2d(assets.taoist_wheel_orb.clone()),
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
    //   0 (100%->75%): 名誉「十二階の色彩」 (Colors of Twelve Levels)
    //   1 (75%->50%):  仙符「日出ずる処の道士」 (Taoist of the Land of the Rising Sun)
    //   2 (50%->25%):  召喚「豪族乱舞」 (Royal Clan's Chaotic Dance)
    //   3 (25%->0%):   「星降る神霊廟」 (Falling Stars on Divine Spirit Mausoleum)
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
            1 => Color::srgba(0.98, 0.76, 0.16, 0.24),
            2 => Color::srgba(0.20, 0.82, 0.90, 0.22),
            _ => Color::srgba(0.76, 0.28, 0.96, 0.24),
        };
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 330.0, 28);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 32, 220.0, 28);
        for (ent, _, _, _) in e_bullets.iter() {
            commands.entity(ent).despawn();
        }
    }

    state.clock_angle_min += 0.022;
    let pf = state.spell_phase_age;

    match phase {
        // =====================================================================
        // PHASE 1: 名誉「十二階の色彩」 (Honor "Colors of Twelve Levels")
        // =====================================================================
        0 => {
            let sway_x: f32 = (pf as f32 * 0.014).sin() * 52.0;
            state.boss_target = Vec2::new(sway_x, 150.0);

            // Twelve-rank palette cycling through purple, cobalt, crimson, gold, white
            const RANKS: [BulletKind; 6] = [
                BulletKind::ScaleMagenta,
                BulletKind::ScaleBlue,
                BulletKind::ScaleRed,
                BulletKind::ScaleGold,
                BulletKind::RiceWhite,
                BulletKind::ScaleOrange,
            ];

            // 1. Interweaving 12-rank chromatic double-vortex scale rings
            let ring_period: u32 = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 18,
                Difficulty::Lunatic => 15,
            };
            if pf >= 12 && pf % ring_period == 0 {
                let wave = (pf / ring_period) as usize;
                let n_petals: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                let cw = wave % 2 == 0;
                let tag = if cw { TAG_TWELVE_CW } else { TAG_TWELVE_CCW };
                let rot: f32 = (wave as f32) * if cw { 0.23 } else { -0.23 };
                let kind_a = RANKS[wave % RANKS.len()];
                let kind_b = RANKS[(wave + 2) % RANKS.len()];
                for k in 0..n_petals {
                    let a: f32 = (k as f32 / n_petals as f32) * TAU + rot;
                    let kind = if k % 2 == 0 { kind_a } else { kind_b };
                    let spd_base: f32 = if k % 2 == 0 { 112.0 } else { 94.0 };
                    let vel = Vec2::new(a.cos(), a.sin()) * (spd_base * sp);
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, tag);
                }
            }

            // 2. Crisp white-and-gold ceremonial chevron cadence aimed at the player
            let aim_period: u32 = match state.difficulty {
                Difficulty::Normal => 68,
                Difficulty::Hard => 56,
                Difficulty::Lunatic => 46,
            };
            if pf >= 40 && pf % aim_period == 40 {
                let aim: f32 = (player_pos - boss_pos).y.atan2(player_pos.x - boss_pos.x);
                let fan: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                for j in -fan..=fan {
                    let a: f32 = aim + (j as f32) * 0.13;
                    let kind = if j.abs() % 2 == 0 {
                        BulletKind::RiceWhite
                    } else {
                        BulletKind::ScaleGold
                    };
                    let vel = Vec2::new(a.cos(), a.sin()) * ((146.0 - (j.abs() as f32) * 9.0) * sp);
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
            }
        }

        // =====================================================================
        // PHASE 2: 仙符「日出ずる処の道士」 (Taoist of the Land of the Rising Sun)
        // =====================================================================
        1 => {
            let sway_x: f32 = (pf as f32 * 0.012).sin() * 44.0;
            let sway_y: f32 = 140.0 + (pf as f32 * 0.020).cos() * 14.0;
            state.boss_target = Vec2::new(sway_x, sway_y);

            // 1. Massive radiant concentric golden sun-orb rings (matching sc2.png!)
            let sun_period: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 30,
                Difficulty::Lunatic => 24,
            };
            if pf >= 14 && pf % sun_period == 14 {
                let wave = (pf / sun_period) as usize;
                let n_orbs: usize = match state.difficulty {
                    Difficulty::Normal => 16,
                    Difficulty::Hard => 20,
                    Difficulty::Lunatic => 24,
                };
                let rot: f32 = (wave as f32) * 0.19;
                let is_outer = wave % 2 == 0;
                for k in 0..n_orbs {
                    let a: f32 = (k as f32 / n_orbs as f32) * TAU + rot;
                    let kind = if is_outer {
                        BulletKind::OrbYellow
                    } else if k % 2 == 0 {
                        BulletKind::OrbOrange
                    } else {
                        BulletKind::StarGold
                    };
                    let vel = Vec2::new(a.cos(), a.sin()) * ((102.0 + if is_outer { 22.0 } else { 0.0 }) * sp);
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_RISING_SUN);
                }
                if wave % 2 == 0 {
                    spawn_shockwave(commands, assets, boss_pos, 220.0, 22);
                }
            }

            // 2. Sweeping imperial crimson-gold solar ray lasers radiating from Miko
            let ray_period: u32 = match state.difficulty {
                Difficulty::Normal => 116,
                Difficulty::Hard => 98,
                Difficulty::Lunatic => 84,
            };
            if pf >= 42 && pf % ray_period == 42 {
                let wave = pf / ray_period;
                let n_rays: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 8,
                };
                let base_ang: f32 = -FRAC_PI_2 + if wave % 2 == 0 { 0.14 } else { -0.14 };
                let spin: f32 = if wave % 2 == 0 { 0.0042 } else { -0.0042 };
                for k in 0..n_rays {
                    let a: f32 = base_ang + (k as f32 / n_rays as f32) * TAU;
                    spawn_laser(
                        commands,
                        assets,
                        boss_pos,
                        a,
                        spin,
                        46,
                        560.0,
                        3.8,
                        46,
                        42,
                        18,
                        false,
                    );
                }
            }

            // 3. Delicate crimson-gold inner corona petals weaving between solar waves
            if pf >= 26 && pf % 28 == 26 {
                let aim: f32 = (player_pos - boss_pos).y.atan2(player_pos.x - boss_pos.x);
                for j in -2..=2 {
                    let a: f32 = aim + (j as f32) * 0.24;
                    let vel = Vec2::new(a.cos(), a.sin()) * (126.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::RiceGold, boss_pos, vel, 0);
                }
            }
        }

        // =====================================================================
        // PHASE 3: 召喚「豪族乱舞」 (Summon "Royal Clan's Chaotic Dance")
        // =====================================================================
        2 => {
            let sway_x: f32 = (pf as f32 * 0.017).sin() * 68.0;
            state.boss_target = Vec2::new(sway_x, 168.0);

            // Twin summoned clan spirit anchors (Futo & Tojiko) sweeping the mid-arena
            let t: f32 = pf as f32 * 0.026;
            let futo_pos = Vec2::new(
                (-78.0 + t.sin() * 72.0).clamp(-HALF_W + 40.0, HALF_W - 40.0),
                24.0 + (t * 1.4).cos() * 44.0,
            );
            let tojiko_pos = Vec2::new(
                (78.0 - (t + 1.1).sin() * 72.0).clamp(-HALF_W + 40.0, HALF_W - 40.0),
                -22.0 + ((t + 1.1) * 1.4).sin() * 42.0,
            );

            // 1. Signature tight curved arcs of icy cyan-white arrows from Futo & Tojiko (matching sc3.png!)
            let arrow_period: u32 = match state.difficulty {
                Difficulty::Normal => 26,
                Difficulty::Hard => 21,
                Difficulty::Lunatic => 17,
            };
            if pf >= 14 && pf % arrow_period == 0 {
                let wave = (pf / arrow_period) as usize;
                let n_arrows: usize = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 12,
                };
                let sources = [futo_pos, tojiko_pos];
                let src = sources[wave % 2];
                // Keep safe clearance around player before firing clan burst
                if (src - player_pos).length() > 78.0 {
                    let aim: f32 = (player_pos - src).y.atan2(player_pos.x - src.x);
                    let arc_span: f32 = 1.45;
                    for k in 0..n_arrows {
                        let frac: f32 = (k as f32 / (n_arrows - 1) as f32) - 0.5;
                        let a: f32 = aim + frac * arc_span;
                        let kind = if k % 3 == 0 {
                            BulletKind::KnifeBlue
                        } else if k % 2 == 0 {
                            BulletKind::RiceCyan
                        } else {
                            BulletKind::RiceWhite
                        };
                        let vel = Vec2::new(a.cos(), a.sin()) * (128.0 * sp);
                        spawn_enemy_bullet(commands, assets, kind, src, vel, TAG_CLAN_ARROW);
                    }
                    spawn_particles(commands, assets, &mut state.rng, src, 8, 95.0, 14);
                }
            }

            // 2. Miko's imperial court talisman curtains descending from zenith
            let card_period: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 30,
                Difficulty::Lunatic => 24,
            };
            if pf >= 22 && pf % card_period == 22 {
                let wave = (pf / card_period) as f32;
                let n_cards: usize = match state.difficulty {
                    Difficulty::Normal => 10,
                    Difficulty::Hard => 12,
                    Difficulty::Lunatic => 16,
                };
                for k in 0..n_cards {
                    let a: f32 = (k as f32 / n_cards as f32) * TAU + wave * 0.27;
                    let kind = if k % 2 == 0 {
                        BulletKind::CardGold
                    } else {
                        BulletKind::CardRed
                    };
                    let vel = Vec2::new(a.cos(), a.sin()) * (110.0 * sp);
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
            }
        }

        // =====================================================================
        // PHASE 4: 「星降る神霊廟」 (Falling Stars on Divine Spirit Mausoleum)
        //          + Armillary Sphere of Ikaruga-dera (斑鳩寺の天球儀) accents
        // =====================================================================
        _ => {
            let sway_x: f32 = (pf as f32 * 0.013).sin() * 38.0;
            state.boss_target = Vec2::new(sway_x, 142.0);

            const SPIRITS: [BulletKind; 7] = [
                BulletKind::BigOrbViolet,
                BulletKind::OrbCyan,
                BulletKind::BigOrbEmerald,
                BulletKind::OrbYellow,
                BulletKind::BigOrbRed,
                BulletKind::OrbViolet,
                BulletKind::OrbGreen,
            ];

            // 1. Radiant spiraling multi-colored Divine Spirit Orbs (matching sc5.png!)
            let spirit_period: u32 = match state.difficulty {
                Difficulty::Normal => 18,
                Difficulty::Hard => 15,
                Difficulty::Lunatic => 12,
            };
            if pf >= 10 && pf % spirit_period == 0 {
                let step_i = (pf / spirit_period) as usize;
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 7,
                };
                let rot: f32 = (step_i as f32) * 0.31 + (pf as f32 * 0.012).sin() * 0.45;
                for k in 0..arms {
                    let a: f32 = (k as f32 / arms as f32) * TAU + rot;
                    let kind = SPIRITS[(step_i + k) % SPIRITS.len()];
                    let spd: f32 = (86.0 + ((step_i + k) % 3) as f32 * 14.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_DIVINE_SPIRIT);
                }
            }

            // 2. Rotating Armillary Sphere of Ikaruga-dera blue-violet rings (honoring sc4.png!)
            let arm_period: u32 = match state.difficulty {
                Difficulty::Normal => 94,
                Difficulty::Hard => 78,
                Difficulty::Lunatic => 66,
            };
            if pf >= 38 && pf % arm_period == 38 {
                let n_ring: usize = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 22,
                };
                let tilt: f32 = (pf as f32) * 0.017;
                for k in 0..n_ring {
                    let theta: f32 = (k as f32 / n_ring as f32) * TAU;
                    // Elliptical 3D-projected armillary ring velocity
                    let vx_loc = theta.cos() * 116.0;
                    let vy_loc = theta.sin() * 68.0;
                    let vel = Vec2::new(
                        vx_loc * tilt.cos() - vy_loc * tilt.sin(),
                        vx_loc * tilt.sin() + vy_loc * tilt.cos(),
                    ) * sp;
                    let kind = if k % 2 == 0 {
                        BulletKind::BigOrbViolet
                    } else {
                        BulletKind::OrbBlue
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_ARMILLARY_ORB);
                }
                spawn_shockwave(commands, assets, boss_pos, 260.0, 24);
            }

            // 3. Shimmering falling stars raining across the mausoleum zenith
            let star_period: u32 = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 17,
                Difficulty::Lunatic => 13,
            };
            if pf >= 18 && pf % star_period == 18 {
                let rx: f32 = (state.rng.next_f32() * 2.0 - 1.0) * (HALF_W - 24.0);
                let origin = Vec2::new(rx, HALF_H + 8.0);
                let drift: f32 = (state.rng.next_f32() * 2.0 - 1.0) * 32.0;
                let kind = match (pf / star_period) % 3 {
                    0 => BulletKind::StarGold,
                    1 => BulletKind::StarCyan,
                    _ => BulletKind::StarViolet,
                };
                let vel = Vec2::new(drift, -118.0 * sp);
                spawn_enemy_bullet(commands, assets, kind, origin, vel, 0);
            }
        }
    }

    // Per-frame bullet kinematics for Miko's tagged patterns (tags 240..=245)
    for (_, mut tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_TWELVE_CW | TAG_TWELVE_CCW => {
                // Smooth 12-rank harmonic swirl opening outward
                if eb.age <= 88 {
                    let turn: f32 = if eb.tag == TAG_TWELVE_CW { 0.0082 } else { -0.0082 };
                    let spd = (eb.vel.length() * 1.003).min(168.0 * sp);
                    let ang = eb.vel.y.atan2(eb.vel.x) + turn;
                    eb.vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                    tf.rotation = Quat::from_rotation_z(ang);
                }
            }
            TAG_RISING_SUN => {
                // Rising sun corona gently accelerates as it expands
                let spd = (eb.vel.length() * 1.004).min(176.0 * sp);
                let ang = eb.vel.y.atan2(eb.vel.x);
                eb.vel = Vec2::new(ang.cos(), ang.sin()) * spd;
            }
            TAG_CLAN_ARROW => {
                // Crisp royal-clan arrow surge after short release beat
                if eb.age <= 56 {
                    let spd = (eb.vel.length() * 1.005).min(188.0 * sp);
                    let ang = eb.vel.y.atan2(eb.vel.x);
                    eb.vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                    tf.rotation = Quat::from_rotation_z(ang);
                }
            }
            TAG_DIVINE_SPIRIT => {
                // Divine spirits trace graceful curved starlight arcs
                if eb.age <= 105 {
                    let spd = (eb.vel.length() * 1.003).min(156.0 * sp);
                    let ang = eb.vel.y.atan2(eb.vel.x) + 0.0046;
                    eb.vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                }
            }
            TAG_ARMILLARY_ORB => {
                // Armillary sphere ring slowly precesses as it opens
                if eb.age <= 95 {
                    let spd = (eb.vel.length() * 1.0025).min(152.0 * sp);
                    let ang = eb.vel.y.atan2(eb.vel.x) - 0.0055;
                    eb.vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                }
            }
            _ => {}
        }
    }
}
