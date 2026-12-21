//! #53 (2026-12-21) —
//! 蛊毒「洞窟虫群 · 天空蜈蚣 · 噬蛇者 · 噬龙者 ~ Dragon Eater」
//!
//! Original Reference:
//!   Touhou 18: Unconnected Marketeers (东方虹龙洞) Extra Stage Boss
//!   Boss: Momoyo Himemushi (姬虫百百世) — Princess Who Slays Dragon Kings
//!   (Completes the Unconnected Marketeers Final & Extra lineup alongside #35 Chimata Tenkyuu!)
//!   Kodoku "Cave Swarmer" (蠱毒「ケイブスウォーマー」)
//!   Kodoku "Sky Pendra" (蠱毒「スカイペンドラ」)
//!   Giant Centipede "Snake Eater" (大蜈蚣「スネークイーター」)
//!   Giant Centipede "Dragon Eater" (大蜈蚣「ドラゴンイーター」)
//!
//! Faithful Visuals (verified from THBWiki TH18 official portrait `07_姬虫百百世（虹龙洞立绘）.png` &
//! 4 gameplay screenshots: `Cave Swarmer`, `Sky Pendra`, `Snake Eater`, `Dragon Eater`):
//!   - Momoyo Himemushi sprite (`boss_momoyo`: steel-blue spiky hair with curled top ahoge & flowing
//!     ponytail, charcoal-black miner top & flared skirt patterned with lemon-yellow centipede-hook
//!     sigils, bright emerald linked chain rings at collar/sleeves/waist/hem, tangerine-orange back bow
//!     & forearm/bare-leg laced ribbons, raised silver-handled golden-chartreuse shovel & sweeping
//!     golden-chartreuse pickaxe) + 4 orbiting emerald-gold centipede-swarm familiars
//!     (`momoyo_centipede_orb`)!
//!   - Phase 0 (HP 100% -> 75% — 蠱毒「ケイブスウォーマー」, `Cave Swarmer`):
//!     * Orbiting green & golden centipede-swarm anchors burst cascading clouds of mint-green
//!       (`RiceGreen`) and lemon-gold (`RiceGold`) rice-swarm bullets (tag 135) raining down the cavern!
//!   - Phase 1 (HP 75% -> 50% — 蠱毒「スカイペンドラ」, `Sky Pendra`):
//!     * Momoyo hammers down 3-wide columns of radiant golden-yellow (`RiceGold`/`OrbYellow`) oval
//!       barrage aimed at the player while sweeping curved cyan-white (`RiceCyan`) centipede-scythe
//!       ribbons (tag 136) slice across the entire cavern!
//!   - Phase 2 (HP 50% -> 25% — 大蜈蚣「スネークイーター」, `Snake Eater`):
//!     * Three massive undulating serpentine neon laser-ribbons — vivid magenta (`OrbViolet`/`ScaleMagenta`),
//!       lemon-yellow (`OrbYellow`), and electric lime-green (`OrbGreen`) — slither down the arena
//!       in phase-shifted sine waves (tag 137) flanked by scattered bright golden rice droplets!
//!   - Phase 3 (HP 25% -> 0% — 大蜈蚣「ドラゴンイーター」, `Dragon Eater`):
//!     * Five radiating crimson-and-white segmented centipede chains (`ScaleRed` + `RiceWhite`) whip
//!       outward from Momoyo toward the upper cavern walls, triggering a volcanic upward-and-outward
//!       avalanche fountain of vivid violet-magenta flame-scales (`ScaleMagenta` / `ButterflyPurple`,
//!       tag 138) flooding the lower arena!

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_CAVE_SWARM: u8 = 135;
const TAG_SKY_SCYTHE: u8 = 136;
const TAG_SNAKE_RIBBON: u8 = 137;
const TAG_DRAGON_ERUPT: u8 = 138;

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
    // Frame 1: deploy 4 orbiting emerald-gold centipede-swarm familiars (`momoyo_centipede_orb`)
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 152.0);
        for k in 0..4_usize {
            let ang: f32 = (k as f32 / 4.0) * TAU + FRAC_PI_2 * 0.5;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 94.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 94.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.momoyo_centipede_orb.clone()),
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
        state.screen_shake = state.screen_shake.max(5.5);
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 300.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 46, 250.0, 30);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Per-frame bullet kinematics (tags 135..=138)
    for (_, mut tf, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_CAVE_SWARM => {
                // Swirling cave insect grains that curve gently downward under cavern gravity
                if eb.age >= 12 && eb.age < 78 {
                    eb.vel.y -= 2.35 * sp;
                    let w: f32 = if eb.age % 2 == 0 { 0.008 } else { -0.004 };
                    let c = w.cos();
                    let s = w.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                }
            }
            TAG_SKY_SCYTHE => {
                // Curved cyan scythe arcs sweeping across the arena (`Sky Pendra`!)
                if eb.age >= 4 && eb.age < 84 {
                    let turn: f32 = 0.0145 * (if eb.vel.x >= 0.0 { -1.0 } else { 1.0 });
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                    eb.vel *= 1.006;
                }
            }
            TAG_SNAKE_RIBBON => {
                // Undulating neon serpentine ribbon wave (`Snake Eater`!)
                let phase_t: f32 = (eb.age as f32) * 0.115;
                eb.vel.x += phase_t.cos() * 4.4 * sp;
                eb.vel.x = eb.vel.x.clamp(-145.0 * sp, 145.0 * sp);
            }
            TAG_DRAGON_ERUPT => {
                // Volcanic violet-magenta Dragon Eater fountain rising from cavern floor then arcing out
                if eb.age >= 6 && eb.age < 72 {
                    eb.vel.y -= 1.35 * sp;
                    let drift_x: f32 = if tf.translation.x >= 0.0 { 1.15 } else { -1.15 };
                    eb.vel.x += drift_x * sp;
                }
            }
            _ => {}
        }
        // Subtle scale pulse on Dragon Eater avalanche gems
        if eb.tag == TAG_DRAGON_ERUPT && eb.age < 18 {
            let s = 0.72 + (eb.age as f32 / 18.0) * 0.42;
            tf.scale = Vec3::new(s, s, 1.0);
        }
    }

    match phase {
        // =====================================================================
        // Phase 0: 蠱毒「ケイブスウォーマー」 (Cave Swarmer)
        // =====================================================================
        0 => {
            let t = age as f32 * 0.021;
            state.boss_target = Vec2::new(t.sin() * 82.0, 152.0 + (t * 1.4).cos() * 18.0);

            // 6 drifting emerald/gold centipede-swarm nodes releasing dense mint & gold rice clouds
            let swarm_period: u32 = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 17,
                Difficulty::Lunatic => 13,
            };
            if age % swarm_period == 0 {
                let wave = (age / swarm_period) as f32;
                let anchor_n: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 7,
                };
                for k in 0..anchor_n {
                    let frac = k as f32 / anchor_n as f32;
                    let ang = frac * TAU + wave * 0.43;
                    let rad = 115.0 + ((wave * 0.7 + k as f32).sin()) * 42.0;
                    let origin = Vec2::new(
                        (boss_pos.x + ang.cos() * rad).clamp(-185.0, 185.0),
                        (boss_pos.y + ang.sin() * (rad * 0.72)).clamp(-20.0, 235.0),
                    );
                    let is_gold = (k + (age / swarm_period) as usize) % 2 == 0;
                    let kind = if is_gold {
                        BulletKind::RiceGold
                    } else {
                        BulletKind::RiceGreen
                    };
                    let petals: usize = match state.difficulty {
                        Difficulty::Normal => 6,
                        Difficulty::Hard => 8,
                        Difficulty::Lunatic => 10,
                    };
                    for j in 0..petals {
                        let a = ang + (j as f32 / petals as f32) * TAU + state.rng.range(-0.12, 0.12);
                        let spd = (76.0 + (j % 3) as f32 * 24.0) * sp;
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            origin,
                            Vec2::new(a.cos(), a.sin()) * spd,
                            kind,
                            TAG_CAVE_SWARM,
                        );
                    }
                    // Center swarm-core orb
                    let core_ang = (player_pos - origin).to_angle();
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        origin,
                        Vec2::new(core_ang.cos(), core_ang.sin()) * (112.0 * sp),
                        if is_gold {
                            BulletKind::OrbYellow
                        } else {
                            BulletKind::OrbGreen
                        },
                        0,
                    );
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }

        // =====================================================================
        // Phase 1: 蠱毒「スカイペンドラ」 (Sky Pendra)
        // =====================================================================
        1 => {
            let t = age as f32 * 0.025;
            state.boss_target = Vec2::new(t.sin() * 96.0, 158.0 + (t * 2.0).sin() * 14.0);

            // Signature 3-wide aimed golden oval/rice columns plunging straight toward the player!
            let col_period: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 9,
            };
            if age % col_period == 0 {
                let aim = (player_pos - boss_pos).to_angle();
                let dir = Vec2::new(aim.cos(), aim.sin());
                let perp = Vec2::new(-dir.y, dir.x);
                for lane in -1_i32..=1_i32 {
                    let pos = boss_pos + perp * (lane as f32 * 16.0);
                    let spd = (178.0 + (lane.abs() as f32) * 8.0) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        pos,
                        dir * spd,
                        if lane == 0 {
                            BulletKind::OrbYellow
                        } else {
                            BulletKind::RiceGold
                        },
                        0,
                    );
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            // Sweeping curved cyan-white centipede-scythe arcs slicing across the cavern!
            let scythe_period: u32 = match state.difficulty {
                Difficulty::Normal => 26,
                Difficulty::Hard => 20,
                Difficulty::Lunatic => 15,
            };
            if age % scythe_period == 0 {
                let n_blades: usize = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let sweep = (age as f32) * 0.037;
                for k in 0..n_blades {
                    let frac = (k as f32 + 0.5) / n_blades as f32;
                    let sx = -195.0 + frac * 390.0 + (sweep + k as f32).sin() * 18.0;
                    let sy = 258.0 - (k % 2) as f32 * 24.0;
                    let base_vx = if k % 2 == 0 { 48.0 } else { -48.0 };
                    // 4-bead tight cyan scythe tail per blade!
                    for seg in 0..4_usize {
                        let spd_scale = (1.0 + seg as f32 * 0.09) * sp;
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            Vec2::new(sx, sy - seg as f32 * 9.0),
                            Vec2::new(base_vx * spd_scale, -142.0 * spd_scale),
                            if seg == 0 {
                                BulletKind::RiceWhite
                            } else {
                                BulletKind::RiceCyan
                            },
                            TAG_SKY_SCYTHE,
                        );
                    }
                }
                state.sfx_mask |= SFX_TIME_STOP;
            }
        }

        // =====================================================================
        // Phase 2: 大蜈蚣「スネークイーター」 (Snake Eater)
        // =====================================================================
        2 => {
            let t = age as f32 * 0.023;
            state.boss_target = Vec2::new(t.sin() * 105.0, 148.0 + (t * 1.5).cos() * 16.0);

            // Three massive undulating neon serpentine ribbons: magenta, yellow, lime-green!
            let rib_step: u32 = match state.difficulty {
                Difficulty::Normal => 5,
                Difficulty::Hard => 4,
                Difficulty::Lunatic => 3,
            };
            if age % rib_step == 0 {
                let phase_base = age as f32 * 0.055;
                let snakes: [(f32, f32, BulletKind, BulletKind); 3] = [
                    (-105.0, 0.0, BulletKind::OrbViolet, BulletKind::ScaleMagenta),
                    (0.0, 2.094, BulletKind::OrbYellow, BulletKind::RiceGold),
                    (105.0, 4.188, BulletKind::OrbGreen, BulletKind::ScaleGreen),
                ];
                for &(cx, ph, core_kind, edge_kind) in snakes.iter() {
                    let x = cx + (phase_base + ph).sin() * 68.0;
                    let vx = (phase_base + ph).cos() * 62.0 * sp;
                    let vy = -152.0 * sp;
                    // Thick glowing neon snake spine (center orb + twin flanking scales)
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        Vec2::new(x, 266.0),
                        Vec2::new(vx, vy),
                        core_kind,
                        TAG_SNAKE_RIBBON,
                    );
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        Vec2::new(x - 10.0, 268.0),
                        Vec2::new(vx, vy),
                        edge_kind,
                        TAG_SNAKE_RIBBON,
                    );
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        Vec2::new(x + 10.0, 268.0),
                        Vec2::new(vx, vy),
                        edge_kind,
                        TAG_SNAKE_RIBBON,
                    );
                }
            }

            // Scattered golden-white rice droplets drifting from Momoyo (`Snake Eater`!)
            let drop_period: u32 = match state.difficulty {
                Difficulty::Normal => 26,
                Difficulty::Hard => 20,
                Difficulty::Lunatic => 15,
            };
            if age % drop_period == 0 {
                let ring_n: usize = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                let rot = (age as f32) * 0.031;
                for k in 0..ring_n {
                    let a = rot + (k as f32 / ring_n as f32) * TAU;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * (124.0 * sp),
                        if k % 2 == 0 {
                            BulletKind::RiceGold
                        } else {
                            BulletKind::RiceWhite
                        },
                        0,
                    );
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }

        // =====================================================================
        // Phase 3: 大蜈蚣「ドラゴンイーター」 (Dragon Eater — Final Apex!)
        // =====================================================================
        _ => {
            let t = age as f32 * 0.020;
            state.boss_target = Vec2::new(t.sin() * 58.0, 152.0 + (t * 1.6).cos() * 14.0);

            // 5 radiating scarlet-and-white segmented centipede chains whipping outward from Momoyo!
            let whip_step: u32 = match state.difficulty {
                Difficulty::Normal => 6,
                Difficulty::Hard => 5,
                Difficulty::Lunatic => 4,
            };
            if age % whip_step == 0 {
                let sweep = (age as f32 * 0.028).sin() * 0.42;
                let base_angles: [f32; 5] = [
                    1.08 + sweep,
                    1.55 + sweep * 0.8,
                    2.06 + sweep * 0.6,
                    2.58 + sweep * 0.5,
                    3.05 + sweep * 0.4,
                ];
                for (i, &ang) in base_angles.iter().enumerate() {
                    let wiggle = (age as f32 * 0.22 + i as f32 * 1.3).sin() * 0.14;
                    let a = ang + wiggle;
                    let dir = Vec2::new(a.cos(), a.sin());
                    let perp = Vec2::new(-dir.y, dir.x);
                    let spd = 205.0 * sp;
                    // Alternating crimson-red scale shell & bright white inner chevron segment!
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        boss_pos + perp * 6.0,
                        dir * spd,
                        BulletKind::ScaleRed,
                        0,
                    );
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        boss_pos - perp * 6.0,
                        dir * spd,
                        BulletKind::ScaleRed,
                        0,
                    );
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        boss_pos,
                        dir * (spd * 0.96),
                        BulletKind::RiceWhite,
                        0,
                    );
                }
            }

            // Volcanic fountain of vivid violet-magenta flame/arrowhead scales surging across the lower cavern!
            let erupt_period: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 8,
            };
            if age % erupt_period == 0 {
                let vent_x = ((age as f32) * 0.041).sin() * 118.0;
                let vent = Vec2::new(vent_x, -264.0);
                let fan_n: usize = match state.difficulty {
                    Difficulty::Normal => 7,
                    Difficulty::Hard => 9,
                    Difficulty::Lunatic => 11,
                };
                for k in 0..fan_n {
                    let frac = (k as f32 / (fan_n - 1).max(1) as f32) - 0.5;
                    let a = FRAC_PI_2 + frac * 1.12 + state.rng.range(-0.07, 0.07);
                    let spd = (155.0 + state.rng.range(0.0, 95.0)) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        vent,
                        Vec2::new(a.cos(), a.sin()) * spd,
                        if k % 3 == 0 {
                            BulletKind::ButterflyPurple
                        } else {
                            BulletKind::ScaleMagenta
                        },
                        TAG_DRAGON_ERUPT,
                    );
                }
                if age % (erupt_period * 3) == 0 {
                    state.screen_shake = state.screen_shake.max(2.6);
                    state.sfx_mask |= SFX_TIME_STOP;
                }
            }

            // Aimed ruby-violet dragon-gem pulse from Momoyo so top-dodging is never safe
            let aim_period: u32 = match state.difficulty {
                Difficulty::Normal => 44,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 26,
            };
            if age % aim_period == 0 {
                let aim = (player_pos - boss_pos).to_angle();
                for j in -2_i32..=2_i32 {
                    let a = aim + (j as f32) * 0.16;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * (148.0 * sp),
                        if j == 0 {
                            BulletKind::BigOrbViolet
                        } else {
                            BulletKind::OrbRed
                        },
                        0,
                    );
                }
                state.sfx_mask |= SFX_TIME_RESUME;
            }
        }
    }
}
