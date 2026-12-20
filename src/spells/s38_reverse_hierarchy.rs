//! #38 (2026-12-21) — 逆转「逆针击 · 镜之国的弹幕 · 镜中邪恶 · 逆转层次 ~ Reverse Ideology」
//!
//! Original Reference:
//!   Touhou 14: Double Dealing Character (东方辉针城) Stage 5 Boss
//!   Boss: Seija Kijin (鬼人正邪)
//!   Deceit Sign "Reverse Needle Attack" (欺符「逆針撃」)
//!   Reverse Sign "Danmaku Through the Looking-Glass" (逆符「鏡の国の弾幕」)
//!   Reverse Sign "Evil in the Mirror" (逆符「イビルインザミラー」)
//!   Reverse "Change Air Brave" & Reverse "Reverse Hierarchy" (逆転「チェンジエアブレイブ」 / 逆転「リバースヒエラルキー」)
//!
//! Faithful Visuals (verified from 6 THBWiki DDC official portrait & gameplay screenshots):
//!   - Seija Kijin sprite (`boss_seija`: magenta-violet rebellious aura flame, tilted rebellious pose
//!     with raised right arm & orange cuff, jet-black messy hair with crimson-red top streak, pure-white
//!     side streak & twin pale-blue amanojaku horns, ruby-crimson eyes, crimson collar scarf with jagged
//!     black-white arrow edge, ice-white short-sleeved tunic, royal-blue waist bow, iconic layered
//!     charcoal/crimson/jet-black arrow-chevron skirt with white stitch accents, purple-strapped sandals)
//!     + 4 orbiting twin-arrow Amanojaku Mirror Crests (`amanojaku_arrow_orb`).
//!   - Phase 0 (HP 100% -> 75% — 欺符「逆針撃」 Reverse Needle Attack):
//!     * Crisp crimson-white pill/rice needle V-curtains and radial rings (`PillRed`, `RiceRed`,
//!       `TAG_REVERSE_NEEDLE`) that pause mid-flight and deceptively flip/reverse trajectory toward the
//!       opposite heading, paired with rapid red rice rain!
//!   - Phase 1 (HP 75% -> 50% — 逆符「鏡の国の弾幕」 Danmaku Through the Looking-Glass):
//!     * Dense glowing magenta-violet white-core orb waves (`OrbViolet`, `BigOrbViolet`,
//!       `TAG_MIRROR_ORBS`) emitted in counter-rotating streams whose horizontal velocity cleanly mirrors
//!       (`vel.x = -vel.x`) mid-flight across the looking-glass axis!
//!   - Phase 2 (HP 50% -> 25% — 逆符「イビルインザミラー」 Evil in the Mirror):
//!     * Twin symmetric looking-glass vortex bursts (`OrbViolet`, `BigOrbViolet`, `ScaleMagenta`,
//!       `TAG_EVIL_MIRROR`) fired simultaneously from Seija AND her horizontally mirrored reflection
//!       `(-boss_pos.x, boss_pos.y)`, accompanied by crisp vertical/diagonal mirror-plane lasers!
//!   - Phase 3 (HP 25% -> 0% — 逆転「チェンジエアブレイブ」 / 逆転「リバースヒエラルキー」):
//!     * Signature 14-arm curved pinwheel of densely packed candy-stripe crimson-white whips (`ScaleRed`,
//!       `RiceRed`, `TAG_REVERSE_WHIP`) that sharply kink/snap into reversed angles mid-flight like
//!       articulated tails, interwoven with heavy luminous ice-blue orbs (`OrbFrost`, `OrbBlue`)!

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const TAG_REVERSE_NEEDLE: u8 = 231;
const TAG_MIRROR_ORBS: u8 = 232;
const TAG_EVIL_MIRROR: u8 = 233;
const TAG_REVERSE_WHIP: u8 = 234;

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
    // Frame 1: deploy 4 orbiting Amanojaku Mirror Arrow Crests around Seija
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 148.0);
        for k in 0..4 {
            let ang: f32 = (k as f32 / 4.0) * TAU + PI * 0.25;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 86.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 86.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.amanojaku_arrow_orb.clone()),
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
    //   0 (100%->75%): 欺符「逆針撃」 (Reverse Needle Attack)
    //   1 (75%->50%):  逆符「鏡の国の弾幕」 (Danmaku Through the Looking-Glass)
    //   2 (50%->25%):  逆符「イビルインザミラー」 (Evil in the Mirror)
    //   3 (25%->0%):   逆転「チェンジエアブレイブ」 / 逆転「リバースヒエラルキー」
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
            1 => Color::srgba(0.62, 0.14, 0.92, 0.24),
            2 => Color::srgba(0.84, 0.12, 0.72, 0.24),
            _ => Color::srgba(0.95, 0.16, 0.26, 0.24),
        };
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 265.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 42, 235.0, 34);
    }

    let pf = state.spell_phase_age;
    let tf = state.frame as f32;

    // -------------------------------------------------------------------------
    // Dynamic projectile inversion / mirror-flip behaviors
    // -------------------------------------------------------------------------
    for (_, _, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_REVERSE_NEEDLE => {
                // Deceptive Reverse Needle: decelerate briefly, then invert horizontal/aim heading!
                if eb.age >= 18 && eb.age < 26 {
                    eb.vel *= 0.88;
                } else if eb.age == 26 {
                    // Flip direction across vertical axis + accelerate sharply downward!
                    let speed = (148.0 * sp).max(eb.stored_vel.length() * 1.12);
                    let ang = (-eb.stored_vel.x).atan2(eb.stored_vel.y.min(-25.0) * 1.15);
                    eb.vel = Vec2::new(ang.cos(), ang.sin()) * speed;
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            TAG_MIRROR_ORBS => {
                // Looking-Glass Mirror Flip: clean horizontal reflection mid-flight!
                if eb.age == 34 {
                    eb.vel.x = -eb.vel.x;
                    eb.vel *= 1.08;
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            TAG_EVIL_MIRROR => {
                // Evil in the Mirror: double-step sway + sharp 180-degree horizontal mirror snap
                if eb.age == 28 {
                    eb.vel.x = -eb.vel.x * 1.15;
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                } else if eb.age == 58 {
                    let s = eb.vel.length().max(90.0);
                    let a = eb.vel.y.atan2(eb.vel.x) + if eb.stored_vel.x >= 0.0 { 0.42 } else { -0.42 };
                    eb.vel = Vec2::new(a.cos(), a.sin()) * s;
                    eb.angle = a - FRAC_PI_2;
                }
            }
            TAG_REVERSE_WHIP => {
                // Reverse Hierarchy / Change Air Brave articulated candy-stripe whip kink!
                // Smooth gentle curve outward for 36 frames, then sharp reverse-hierarchy snap!
                if eb.age < 36 {
                    let turn: f32 = if eb.stored_vel.x >= 0.0 { 0.011 } else { -0.011 };
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                } else if eb.age == 36 {
                    // Dramatic articulated scorpion-tail kink!
                    let kink: f32 = if eb.stored_vel.x >= 0.0 { -1.12 } else { 1.12 };
                    let c = kink.cos();
                    let s = kink.sin();
                    let v = eb.vel * 1.10;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            _ => {}
        }
    }

    // -------------------------------------------------------------------------
    // Phase-specific choreography & authentic TH14 DDC patterns
    // -------------------------------------------------------------------------
    match phase {
        // =====================================================================
        // PHASE 0: 欺符「逆針撃」 (Deceit Sign "Reverse Needle Attack")
        // =====================================================================
        0 => {
            // Rebellious brisk darting across upper arena
            if pf % 105 == 20 {
                let side = if (pf / 105) % 2 == 0 { 1.0 } else { -1.0 };
                state.boss_target = Vec2::new(side * 86.0, 150.0 + (tf * 0.04).sin() * 24.0);
            }

            // Signature sweeping twin crimson-white needle V-curtains that reverse mid-flight
            let curtain_period = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 22,
            };
            if pf % curtain_period == 0 {
                let n_needles = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 22,
                };
                let sweep = (pf as f32 * 0.032).sin() * 0.45;
                let base_aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                for i in 0..n_needles {
                    let frac = (i as f32 / (n_needles - 1) as f32) - 0.5;
                    let ang = base_aim + sweep + frac * 2.15;
                    let spd = (128.0 + (i % 3) as f32 * 22.0) * sp;
                    let vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                    let kind = if i % 2 == 0 {
                        BulletKind::PillRed
                    } else {
                        BulletKind::RiceRed
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_REVERSE_NEEDLE);
                }
            }

            // Diagonal reverse-needle chains slicing from upper-left & upper-right walls
            let chain_period = match state.difficulty {
                Difficulty::Normal => 10,
                Difficulty::Hard => 8,
                Difficulty::Lunatic => 6,
            };
            if pf % chain_period == 0 && (pf % 60) < 36 {
                let t = ((pf % 60) as f32) / 36.0;
                for &side in &[-1.0_f32, 1.0_f32] {
                    let origin = Vec2::new(side * (165.0 - t * 65.0), 210.0 - t * 50.0);
                    let ang = if side < 0.0 {
                        -0.68 - t * 0.25
                    } else {
                        -PI + 0.68 + t * 0.25
                    };
                    let vel = Vec2::new(ang.cos(), ang.sin()) * (165.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::PillRed, origin, vel, 0);
                }
            }
        }

        // =====================================================================
        // PHASE 1: 逆符「鏡の国の弾幕」 (Reverse Sign "Danmaku Through the Looking-Glass")
        // =====================================================================
        1 => {
            // Smooth figure-eight sweep across the looking-glass midline
            state.boss_target = Vec2::new((tf * 0.018).sin() * 92.0, 146.0 + (tf * 0.036).sin() * 20.0);

            // Radiant magenta-violet white-core orb spirals that flip horizontally mid-flight!
            let orb_period = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 8,
            };
            if pf % orb_period == 0 {
                let arms = match state.difficulty {
                    Difficulty::Normal => 8,
                    Difficulty::Hard => 10,
                    Difficulty::Lunatic => 12,
                };
                let spin = pf as f32 * 0.055;
                for k in 0..arms {
                    let a = spin + (k as f32 / arms as f32) * TAU;
                    let spd = (118.0 + (k % 2) as f32 * 26.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = if k % 4 == 0 {
                        BulletKind::BigOrbViolet
                    } else {
                        BulletKind::OrbViolet
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, TAG_MIRROR_ORBS);
                }
            }

            // Periodic vertical looking-glass flash ring around Seija
            if pf % 72 == 36 {
                let n = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                for k in 0..n {
                    let a = (k as f32 / n as f32) * TAU + pf as f32 * 0.02;
                    let vel = Vec2::new(a.cos(), a.sin()) * (142.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::OrbViolet, boss_pos, vel, 0);
                }
                spawn_shockwave(commands, assets, boss_pos, 145.0, 20);
            }
        }

        // =====================================================================
        // PHASE 2: 逆符「イビルインザミラー」 (Reverse Sign "Evil in the Mirror")
        // =====================================================================
        2 => {
            // Bold asymmetric sweep so Seija and her mirror twin (-x, y) carve twin vortices
            state.boss_target = Vec2::new((tf * 0.022).sin() * 112.0, 152.0 + (tf * 0.030).cos() * 22.0);
            let mirror_pos = Vec2::new(-boss_pos.x, boss_pos.y);

            // Twin counter-rotating violet fireball cascades from Seija AND her mirror twin
            let burst_period = match state.difficulty {
                Difficulty::Normal => 12,
                Difficulty::Hard => 9,
                Difficulty::Lunatic => 7,
            };
            if pf % burst_period == 0 {
                let arms = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let spin = pf as f32 * 0.068;
                for k in 0..arms {
                    let a1 = spin + (k as f32 / arms as f32) * TAU;
                    let spd = (126.0 + (k % 3) as f32 * 18.0) * sp;
                    let v1 = Vec2::new(a1.cos(), a1.sin()) * spd;
                    let kind = if k % 3 == 0 {
                        BulletKind::BigOrbViolet
                    } else {
                        BulletKind::OrbViolet
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, v1, TAG_EVIL_MIRROR);

                    // Exact horizontal mirror twin emission
                    let v2 = Vec2::new(-v1.x, v1.y);
                    spawn_enemy_bullet(commands, assets, BulletKind::OrbViolet, mirror_pos, v2, TAG_EVIL_MIRROR);
                }
            }

            // Crisp looking-glass mirror plane lasers every 96 frames
            if pf % 96 == 42 {
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                let mirror_aim = PI - aim;
                spawn_laser(commands, assets, boss_pos, aim, 0.004, 48, 560.0, 6.5, 36, 46, 16, false);
                spawn_laser(commands, assets, mirror_pos, mirror_aim, -0.004, 48, 560.0, 6.5, 36, 46, 16, true);
                spawn_shockwave(commands, assets, mirror_pos, 120.0, 18);
            }
        }

        // =====================================================================
        // PHASE 3: 逆転「チェンジエアブレイブ」 / 逆転「リバースヒエラルキー」
        // =====================================================================
        _ => {
            // Centered sovereign inverted-hierarchy stance with slight triumphant sway
            state.boss_target = Vec2::new((tf * 0.015).sin() * 44.0, 138.0 + (tf * 0.025).cos() * 14.0);

            // ICONIC 14-ARM CANDY-STRIPE CRIMSON-WHITE ARTICULATED WHIPS!
            // Rapid tightly spaced bursts (every 3 frames for 24 frames, 20-frame breathing gap)
            // form continuous rope-like candy-stripe crimson whips that sharply kink at age 36!
            let cycle = pf % 56;
            let whip_step = match state.difficulty {
                Difficulty::Normal => 4,
                Difficulty::Hard => 3,
                Difficulty::Lunatic => 3,
            };
            if cycle < 30 && cycle % whip_step == 0 {
                let arms = match state.difficulty {
                    Difficulty::Normal => 10,
                    Difficulty::Hard => 12,
                    Difficulty::Lunatic => 14,
                };
                let dir_sign = if (pf / 56) % 2 == 0 { 1.0_f32 } else { -1.0_f32 };
                let base_rot = (pf / 56) as f32 * 0.31 + (cycle as f32) * 0.018 * dir_sign;
                let spd = (138.0 + (cycle as f32) * 1.45) * sp;
                for k in 0..arms {
                    let ang = base_rot + (k as f32 / arms as f32) * TAU;
                    let origin = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 32.0;
                    // Encode kink parity in stored_vel.x sign via subtle radial emission
                    let vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                    let kind = if (cycle / whip_step) % 2 == 0 {
                        BulletKind::ScaleRed
                    } else {
                        BulletKind::RiceRed
                    };
                    spawn_enemy_bullet(commands, assets, kind, origin, vel, TAG_REVERSE_WHIP);
                }
                if cycle == 0 {
                    spawn_shockwave(commands, assets, boss_pos, 175.0, 22);
                }
            }

            // Heavy luminous ice-blue white-core orbs (iconic in Change Air Brave & Reverse Hierarchy!)
            let blue_period = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 26,
            };
            if pf % blue_period == 14 {
                let count = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                for k in 0..count {
                    let a = aim + (k as f32 / count as f32) * TAU;
                    let spd = (94.0 + (k % 2) as f32 * 24.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = if k % 2 == 0 {
                        BulletKind::OrbFrost
                    } else {
                        BulletKind::OrbBlue
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
            }
        }
    }
}
