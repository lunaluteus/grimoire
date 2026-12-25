//! #55 (2026-12-25) —
//! 仙符「凤凰卵 · 凤凰展翅 · 韦驮天 · 青鬼赤鬼 ~ Phoenix Spread Wings」
//!
//! Original Reference:
//!   Touhou 7: Perfect Cherry Blossom (东方妖妖梦) Stage 2 Boss & Extra Midboss
//!   Boss: Chen (橙) — Black Cat of Bad Omens / Shikigami of the Gap Youkai
//!   Theme: Diao Ye Zong (withered leaf) (ティアオイエツォン)
//!   Hermit Sign "Phoenix Egg" (仙符「フェニックスの卵」)
//!   Hermit Sign "Phoenix Spread Wings" (仙符「鳳凰展翅」)
//!   Shikigami "Flight of Idaten" (式神「韋駄天」)
//!   Oni Sign "Blue Oni, Red Oni" (鬼符「青鬼赤鬼」)
//!
//! Faithful Visuals & Patterns:
//!   - Chen sprite (`boss_chen`: short chestnut bob hair with perky triangular nekomata ears,
//!     tiny golden bell earring, crisp white mob-cap with crimson ribbon, white puffed blouse,
//!     crimson sleeveless sundress with golden trim, and twin curling black-tipped cat tails)
//!     + 4 orbiting dual-tone crimson-and-azure Oni spirit-bell familiars (`chen_oni_orb`).
//!   - Phase 0 (HP 100% -> 75% — 仙符「フェニックスの卵」, `Phoenix Egg`):
//!     * Expanding oval vermilion-and-gold egg shells (`OrbOrange`, `OrbYellow`, `ScaleGold`,
//!       tag 200) that pause briefly in midair with a golden pulse before hatching outward into
//!       feathered phoenix bursts, paired with aimed crimson talisman fans (`CardRed`, `CardGold`).
//!   - Phase 1 (HP 75% -> 50% — 仙符「鳳凰展翅」, `Phoenix Spread Wings`):
//!     * Symmetrical sweeping crimson-and-flame-gold twin phoenix wings (`ScaleRed`, `ScaleOrange`,
//!       `ScaleGold`, `KnifeRed`, tag 201) unfurling wide across both flanks, accompanied by
//!       counter-rotating star plumes (`StarGold`, `StarRed`, `RiceGold`) from her familiars.
//!   - Phase 2 (HP 50% -> 25% — 式神「韋駄天」, `Flight of Idaten`):
//!     * High-speed pentagram zig-zag cat dashes across the arena with crisp corner shockwaves,
//!       trailing hovering scarlet-and-gold motion streaks (`RiceRed`, `RiceGold`, `RiceWhite`,
//!       tag 202) that snap briskly downward after a brief hang-time.
//!   - Phase 3 (HP 25% -> 0% — 鬼符「青鬼赤鬼」, `Blue Oni, Red Oni`):
//!     * Alternating twin Crimson Oni (`OrbRed`, `ScaleRed`, `KnifeRed`, tag 203, CW swirl) and
//!       Azure Oni (`OrbBlue`, `ScaleBlue`, `KnifeBlue`, tag 204, CCW swirl) criss-crossing
//!       dual-helix rings, punctuated by alternating red/blue aimed star-bell volleys.

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_PHOENIX_EGG: u8 = 200;
const TAG_PHOENIX_WING: u8 = 201;
const TAG_IDATEN_STREAK: u8 = 202;
const TAG_ONI_RED: u8 = 203;
const TAG_ONI_BLUE: u8 = 204;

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
    // Frame 1: deploy 4 orbiting Oni spirit-bell familiars (`chen_oni_orb`)
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 154.0);
        for k in 0..4_usize {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 86.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 86.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.chen_oni_orb.clone()),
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
        spawn_shockwave(commands, assets, boss_pos, 295.0, 24);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 44, 240.0, 28);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame bullet kinematics (tags 200..=204)
    for (_, mut tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_PHOENIX_EGG => {
                // Expand into an oval egg, pause with a warm golden pulse, then hatch briskly outward
                if eb.age >= 10 && eb.age < 26 {
                    eb.vel *= 0.91;
                } else if eb.age == 28 {
                    let dir = eb.vel.normalize_or_zero();
                    let twist: f32 = if tf.translation.x >= boss_pos.x { 0.14 } else { -0.14 };
                    let (s, c) = twist.sin_cos();
                    let d = Vec2::new(dir.x * c - dir.y * s, dir.x * s + dir.y * c);
                    eb.vel = d * (158.0 * sp);
                } else if eb.age > 28 && eb.age < 64 {
                    eb.vel *= 1.007;
                }
                if eb.age >= 24 && eb.age <= 32 {
                    let pulse = 1.0 + (0.26 - (eb.age as f32 - 28.0).abs() * 0.065).max(0.0);
                    tf.scale = Vec3::new(pulse, pulse, 1.0);
                }
            }
            TAG_PHOENIX_WING => {
                // Twin phoenix wing feathers arc gracefully outward & downward like unfurling pinions
                if eb.age >= 6 && eb.age < 72 {
                    let side: f32 = if eb.vel.x >= 0.0 { -1.0 } else { 1.0 };
                    let w: f32 = 0.0125 * side;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.004;
                }
            }
            TAG_IDATEN_STREAK => {
                // Trail briefly in Chen's dash wake, then snap down in crisp cat-claw arcs
                if eb.age < 22 {
                    eb.vel *= 0.935;
                } else if eb.age == 22 {
                    let to_p = (player_pos - tf.translation.truncate()).normalize_or_zero();
                    let cur = eb.vel.normalize_or_zero();
                    let blended = (cur * 0.45 + to_p * 0.55).normalize_or_zero();
                    eb.vel = blended * (162.0 * sp);
                } else if eb.age < 60 {
                    eb.vel *= 1.006;
                }
            }
            TAG_ONI_RED => {
                // Crimson Oni: spirals clockwise then sweeps briskly outward
                if eb.age < 46 {
                    let w: f32 = -0.0155;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.006;
                }
            }
            TAG_ONI_BLUE => {
                // Azure Oni: spirals counter-clockwise to interweave with Crimson Oni
                if eb.age < 46 {
                    let w: f32 = 0.0155;
                    let (s, c) = w.sin_cos();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) * 1.006;
                }
            }
            _ => {}
        }
    }

    match phase {
        // =====================================================================
        // Phase 0: 仙符「フェニックスの卵」 (Hermit Sign "Phoenix Egg")
        // =====================================================================
        0 => {
            let t = age as f32 * 0.024;
            state.boss_target = Vec2::new(t.sin() * 102.0, 156.0 + (t * 2.0).sin() * 20.0);

            let egg_period: u32 = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 36,
                Difficulty::Lunatic => 28,
            };
            if age % egg_period == 10 {
                let n_shell: usize = match state.difficulty {
                    Difficulty::Normal => 18,
                    Difficulty::Hard => 24,
                    Difficulty::Lunatic => 30,
                };
                let tilt = (age as f32 * 0.017).sin() * 0.25;
                let (ts, tc) = tilt.sin_cos();
                for k in 0..n_shell {
                    let a = (k as f32 / n_shell as f32) * TAU;
                    // Oval phoenix-egg velocity profile (taller vertically than wide)
                    let ex = a.cos() * 128.0;
                    let ey = a.sin() * 168.0;
                    let vel = Vec2::new(ex * tc - ey * ts, ex * ts + ey * tc) * sp;
                    let kind = match k % 3 {
                        0 => BulletKind::OrbOrange,
                        1 => BulletKind::OrbYellow,
                        _ => BulletKind::ScaleGold,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_PHOENIX_EGG);
                }
                state.sfx_mask |= SFX_TIME_STOP;
                spawn_shockwave(commands, assets, boss_pos, 150.0, 14);
            }

            // Aimed crimson & gold hermit talisman spreads
            let card_period: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 22,
            };
            if age % card_period == 20 {
                let aim = (player_pos - boss_pos).normalize_or_zero();
                let base_ang = aim.y.atan2(aim.x);
                let half: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                for j in -half..=half {
                    let a = base_ang + (j as f32) * 0.14;
                    let spd = (158.0 + ((half - j.abs()) as f32) * 14.0) * sp;
                    let kind = if j % 2 == 0 {
                        BulletKind::CardRed
                    } else {
                        BulletKind::CardGold
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        0,
                    );
                }
            }
        }

        // =====================================================================
        // Phase 1: 仙符「鳳凰展翅」 (Hermit Sign "Phoenix Spread Wings")
        // =====================================================================
        1 => {
            let t = age as f32 * 0.019;
            state.boss_target = Vec2::new(t.sin() * 76.0, 168.0 + (t * 2.0).cos() * 16.0);

            // Sweeping layered twin phoenix wings unfurling symmetrically left & right
            let wing_period: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 10,
                Difficulty::Lunatic => 8,
            };
            if age % wing_period == 0 {
                let step = (age / wing_period) % 8;
                let sweep = (step as f32 / 7.0) * 1.12;
                let layers: usize = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                for side in [-1.0_f32, 1.0_f32] {
                    for l in 0..layers {
                        // Fan from horizontal shoulders sweeping down-and-outward like crimson wings
                        let ang = if side > 0.0 {
                            0.18 - sweep + (l as f32) * 0.11
                        } else {
                            std::f32::consts::PI - 0.18 + sweep - (l as f32) * 0.11
                        };
                        let spd = (146.0 + (l as f32) * 26.0 + (step as f32) * 7.0) * sp;
                        let kind = match l % 4 {
                            0 => BulletKind::ScaleRed,
                            1 => BulletKind::ScaleOrange,
                            2 => BulletKind::ScaleGold,
                            _ => BulletKind::KnifeRed,
                        };
                        let origin = boss_pos + Vec2::new(side * 22.0, 4.0);
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            origin,
                            Vec2::new(ang.cos(), ang.sin()) * spd,
                            TAG_PHOENIX_WING,
                        );
                    }
                }
            }

            // Counter-rotating golden-vermilion star plumes from twin flanking shikigami points
            let plume_period: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 32,
                Difficulty::Lunatic => 24,
            };
            if age % plume_period == 14 {
                let n_plume: usize = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 12,
                };
                let spin = age as f32 * 0.045;
                for side in [-1.0_f32, 1.0_f32] {
                    let fpos = boss_pos + Vec2::new(side * 96.0, -18.0);
                    for k in 0..n_plume {
                        let a = side * spin + (k as f32 / n_plume as f32) * TAU;
                        let kind = if k % 2 == 0 {
                            BulletKind::StarGold
                        } else {
                            BulletKind::StarRed
                        };
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            fpos,
                            Vec2::new(a.cos(), a.sin()) * (126.0 * sp),
                            0,
                        );
                    }
                }
            }
        }

        // =====================================================================
        // Phase 2: 式神「韋駄天」 (Shikigami "Flight of Idaten")
        // =====================================================================
        2 => {
            // High-speed 5-waypoint bounding nekomata dash cycle!
            let dash_cycle: u32 = match state.difficulty {
                Difficulty::Normal => 64,
                Difficulty::Hard => 54,
                Difficulty::Lunatic => 46,
            };
            let waypoints: [Vec2; 5] = [
                Vec2::new(-148.0, 178.0),
                Vec2::new(148.0, 122.0),
                Vec2::new(-132.0, 96.0),
                Vec2::new(136.0, 186.0),
                Vec2::new(0.0, 148.0),
            ];
            let wp_idx = ((age / dash_cycle) as usize) % waypoints.len();
            state.boss_target = waypoints[wp_idx];

            // On each new dash corner, burst a crimson-gold cat-bell star ring + shockwave
            if age % dash_cycle == 1 {
                let n_ring: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                let offset = (age as f32) * 0.07;
                for k in 0..n_ring {
                    let a = offset + (k as f32 / n_ring as f32) * TAU;
                    let kind = if k % 2 == 0 {
                        BulletKind::OrbRed
                    } else {
                        BulletKind::StarGold
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * (142.0 * sp),
                        0,
                    );
                }
                state.sfx_mask |= SFX_TIME_RESUME;
                spawn_shockwave(commands, assets, boss_pos, 165.0, 14);
                spawn_particles(commands, assets, &mut state.rng, boss_pos, 18, 190.0, 18);
            }

            // Continuous wake streaks shed perpendicular to Chen's rapid movement
            let streak_period: u32 = match state.difficulty {
                Difficulty::Normal => 7,
                Difficulty::Hard => 5,
                Difficulty::Lunatic => 4,
            };
            if age % streak_period == 0 {
                let move_dir = (state.boss_target - boss_pos).normalize_or_zero();
                let perp = Vec2::new(-move_dir.y, move_dir.x);
                let base_vel = if move_dir.length_squared() > 0.01 {
                    perp * 92.0
                } else {
                    Vec2::new(0.0, -92.0)
                };
                for side in [-1.0_f32, 1.0_f32] {
                    let jitter = state.rng.range(-18.0, 18.0);
                    let v = (base_vel * side + Vec2::new(jitter, -42.0)) * sp;
                    let kind = match ((age / streak_period) as usize + if side > 0.0 { 1 } else { 0 }) % 3 {
                        0 => BulletKind::RiceRed,
                        1 => BulletKind::RiceGold,
                        _ => BulletKind::RiceWhite,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, v, TAG_IDATEN_STREAK);
                }
            }
        }

        // =====================================================================
        // Phase 3: 鬼符「青鬼赤鬼」 (Oni Sign "Blue Oni, Red Oni")
        // =====================================================================
        _ => {
            let t = age as f32 * 0.020;
            state.boss_target = Vec2::new(t.sin() * 88.0, 152.0 + (t * 1.5).cos() * 18.0);

            // Alternating Crimson Oni (CW) & Azure Oni (CCW) criss-crossing double-helix barrages
            let oni_period: u32 = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 16,
                Difficulty::Lunatic => 13,
            };
            if age % oni_period == 0 {
                let tick = age / oni_period;
                let is_red = tick % 2 == 0;
                let n_arms: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                let spin = (tick as f32) * (if is_red { 0.21 } else { -0.21 });
                let tag = if is_red { TAG_ONI_RED } else { TAG_ONI_BLUE };
                for k in 0..n_arms {
                    let a = spin + (k as f32 / n_arms as f32) * TAU;
                    let spd = (128.0 + ((k % 2) as f32) * 26.0) * sp;
                    let kind = if is_red {
                        match k % 3 {
                            0 => BulletKind::OrbRed,
                            1 => BulletKind::ScaleRed,
                            _ => BulletKind::KnifeRed,
                        }
                    } else {
                        match k % 3 {
                            0 => BulletKind::OrbBlue,
                            1 => BulletKind::ScaleBlue,
                            _ => BulletKind::KnifeBlue,
                        }
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        tag,
                    );
                }
                if tick % 4 == 0 {
                    state.sfx_mask |= SFX_TIME_STOP;
                    spawn_shockwave(commands, assets, boss_pos, 180.0, 16);
                }
            }

            // Synchronized alternating red/blue aimed Oni star-bell volleys from flanking orbs
            let aimed_period: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 22,
            };
            if age % aimed_period == 12 {
                let tick = age / aimed_period;
                let is_red = tick % 2 == 0;
                let side: f32 = if is_red { -1.0 } else { 1.0 };
                let src = boss_pos + Vec2::new(side * 86.0, -14.0);
                let aim = (player_pos - src).normalize_or_zero();
                let base_ang = aim.y.atan2(aim.x);
                let half: i32 = match state.difficulty {
                    Difficulty::Normal => 2,
                    Difficulty::Hard => 3,
                    Difficulty::Lunatic => 4,
                };
                for j in -half..=half {
                    let a = base_ang + (j as f32) * 0.13;
                    let spd = (162.0 + ((half - j.abs()) as f32) * 12.0) * sp;
                    let kind = if is_red {
                        if j % 2 == 0 {
                            BulletKind::StarRed
                        } else {
                            BulletKind::PelletRed
                        }
                    } else if j % 2 == 0 {
                        BulletKind::StarBlue
                    } else {
                        BulletKind::PelletCyan
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        src,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        0,
                    );
                }
            }
        }
    }
}
