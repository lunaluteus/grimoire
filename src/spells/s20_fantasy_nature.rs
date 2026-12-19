//! #20 (2026-12-20) — 梦想「八方鬼缚 · 梦想封印 · 梦想天生 ~ Shrine Mandala · Fantasy Seal · Fantasy Nature」
//!
//! Original Reference:
//!   Touhou 08: Imperishable Night (东方永夜抄) Stage 4A Boss & Last Word — Reimu Hakurei
//!   Divine Arts "Omnidirectional Demon-Binding Circle" (神技「八方鬼縛陣」)
//!   Spirit Sign "Fantasy Seal -Spread-" (霊符「夢想封印　散」)
//!   Last Word "Fantasy Nature" (「夢想天生」)
//!
//! Faithful IN Stage 4A & Last Word Visuals (verified from THBWiki happou.png,
//! musou_san.png & fantasy_nature.png) + LuaSTG Weekly Remix ("博丽境界共鸣 ~ Hakurei Resonance"):
//!   1. Phase 1 (HP 100% -> 66% — 神技「八方鬼縛陣」):
//!      - Concentric expanding shrine-mandala rings of crimson Ofuda (`CardRed`), golden Ofuda
//!        (`CardGold`), and crimson arrowhead scales (`ScaleRed`) with subtle opening shear
//!        (tags 220/221), framed by tight pure-white circular pearl rings (`RiceWhite`).
//!   2. Phase 2 (HP 66% -> 33% — 霊符「夢想封印　散」):
//!      - Sweeping spiral streams of luminous giant crimson orbs (`BigOrbRed`, tags 222/223,
//!        z=13.8 strictly behind foreground talismans) interwoven with cascading crimson and
//!        black-ink white Ofuda spreads (`CardRed`, `CardWhite`).
//!   3. Phase 3 (HP 33% -> 0% — 「夢想天生」):
//!      - Spawns 7 orbiting Hakurei Yin-Yang Orbs (`yinyang_orb` familiars, radius 74px) around
//!        Reimu in the iconic Last Word halo from fantasy_nature.png.
//!      - Each orb fires tightly stacked 6-bullet streaming trains of `CardViolet`, `CardWhite`,
//!        `OrbViolet`, and `OrbRed` sweeping tangentially outward in rhythmic alternating salvos.
//!      - LuaSTG Weekly Remix ("博丽境界共鸣"): Reimu periodically releases twin crimson/violet
//!        Yin-Yang pulse orbs (tag 228) that bloom safely mid-arena (y > -108, dist > 96px) into
//!        an 8-way alternating crimson/gold Ofuda compass echoing Phase 1's Eight-Way Array.

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState, DT,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

const YINYANG_COUNT: usize = 7;
const YINYANG_RADIUS: f32 = 74.0;

fn yinyang_world_pos(boss_pos: Vec2, orbit_angle: f32, idx: usize) -> Vec2 {
    let a = (idx as f32 / YINYANG_COUNT as f32) * TAU + orbit_angle;
    boss_pos + Vec2::new(a.cos(), a.sin()) * YINYANG_RADIUS
}

fn spawn_ring(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    origin: Vec2,
    kind: BulletKind,
    ways: usize,
    phase: f32,
    speed: f32,
    offset_r: f32,
    tag: u8,
) {
    for k in 0..ways {
        let a = phase + (k as f32 / ways as f32) * TAU;
        let dir = Vec2::new(a.cos(), a.sin());
        spawn_enemy_bullet(commands, assets, kind, origin + dir * offset_r, dir * speed, tag);
    }
}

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
    state.time_frozen = false;
    state.rewind_active = false;

    if state.spell_phase_age == 1 {
        state.boss_target = Vec2::new(0.0, 148.0);
        state.clock_angle_min = -std::f32::consts::FRAC_PI_2;
        state.clock_angle_hour = 0.0;
    }

    let sp = match state.difficulty {
        Difficulty::Normal => 0.90_f32,
        Difficulty::Hard => 1.06_f32,
        Difficulty::Lunatic => 1.22_f32,
    };

    // ---- 1. Update curved mandala talismans (220/221), Fantasy Seal spirals (222/223),
    //         and Phase 3 Hakurei Resonance pulse orbs (228) ----
    let compass_ways: usize = match state.difficulty {
        Difficulty::Normal => 8,
        Difficulty::Hard => 8,
        Difficulty::Lunatic => 12,
    };

    for (ent, tf, mut eb, _) in e_bullets.iter_mut() {
        if eb.tag == 220 || eb.tag == 221 {
            // Phase 1 Eight-Way Array: gentle opening rotation over 0..22f, then straight flight
            if eb.age <= 22 {
                let sign = if eb.tag == 220 { 1.0_f32 } else { -1.0_f32 };
                let taper = 1.0 - (eb.age as f32 / 22.0);
                let d_ang = sign * 0.34 * taper * DT;
                let (s, c) = d_ang.sin_cos();
                let v = eb.vel;
                eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
            }
        } else if eb.tag == 222 || eb.tag == 223 {
            // Phase 2 Fantasy Seal -Spread-: sweeping spiral curvature over 0..52f
            if eb.age <= 52 {
                let sign = if eb.tag == 222 { 1.0_f32 } else { -1.0_f32 };
                let taper = 1.0 - (eb.age as f32 / 52.0) * 0.60;
                let d_ang = sign * 0.48 * taper * DT;
                let (s, c) = d_ang.sin_cos();
                let v = eb.vel;
                eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
            }
        } else if eb.tag == 228 {
            // Phase 3 Remix: Yin-Yang harmonic pulse decelerates, then blooms safely into an
            // 8-way alternating crimson/gold shrine talisman compass!
            if (14..42).contains(&eb.age) {
                eb.vel *= 0.974;
            } else if eb.age == 42 {
                let pos = tf.translation.truncate();
                if pos.y > -108.0 && pos.distance_squared(player_pos) > 96.0 * 96.0 {
                    let base = (player_pos - pos).y.atan2((player_pos - pos).x) + 0.22;
                    for k in 0..compass_ways {
                        let a = base + (k as f32 / compass_ways as f32) * TAU;
                        let dir = Vec2::new(a.cos(), a.sin());
                        let kind = if k % 2 == 0 {
                            BulletKind::CardRed
                        } else {
                            BulletKind::CardGold
                        };
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            pos + dir * 10.0,
                            dir * (102.0 * sp),
                            229,
                        );
                    }
                    spawn_particles(commands, assets, &mut state.rng, pos, 10, 150.0, 20);
                    state.sfx_mask |= SFX_REWIND;
                    commands.entity(ent).despawn();
                } else {
                    eb.tag = 229;
                }
            }
        }
    }

    // ---- 2. Three-Phase IN Progression (Eight-Way Array -> Fantasy Seal -> Fantasy Nature) ----
    let hp_ratio = (state.boss_hp / state.boss_max_hp.max(1.0)).clamp(0.0, 1.0);
    let phase: u32 = if hp_ratio <= 0.33 || state.timer <= 24.0 {
        2
    } else if hp_ratio <= 0.66 || state.timer <= 48.0 {
        1
    } else {
        0
    };

    if phase > state.cycle_idx {
        let prev = state.cycle_idx;
        state.cycle_idx = phase;
        state.clock_angle_hour = 0.0;
        state.sfx_mask |= SFX_TIME_STOP;
        state.screen_shake = 9.5;
        state.overlay_tint = match phase {
            1 => Color::srgba(1.45, 0.28, 0.34, 0.36), // Crimson Fantasy Seal flash
            _ => Color::srgba(1.18, 0.32, 1.38, 0.40), // Radiant violet-crimson Last Word flash
        };
        spawn_shockwave(commands, assets, boss_pos, 380.0, 34);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 42, 260.0, 30);

        // Spawn 7 orbiting Hakurei Yin-Yang Orbs once on entering Phase 3 (Fantasy Nature)!
        if prev < 2 && phase == 2 {
            state.clock_angle_min = -std::f32::consts::FRAC_PI_2;
            for k in 0..YINYANG_COUNT {
                let ang = (k as f32 / YINYANG_COUNT as f32) * TAU;
                let a = ang + state.clock_angle_min;
                let p = boss_pos + Vec2::new(a.cos(), a.sin()) * YINYANG_RADIUS;
                commands.spawn((
                    Familiar {
                        base_angle: ang,
                        radius: YINYANG_RADIUS,
                        is_cyan: k % 2 == 0,
                    },
                    Mesh2d(assets.yinyang_orb.clone()),
                    MeshMaterial2d(assets.mat_white.clone()),
                    Transform::from_xyz(p.x, p.y, 8.0),
                ));
                spawn_particles(commands, assets, &mut state.rng, p, 10, 130.0, 22);
            }
        }
    }

    if state.spell_phase_age < 24 {
        state.boss_target = Vec2::new(0.0, 148.0);
        state.clock_angle_hour = 0.0;
        return;
    }

    let local_t = state.clock_angle_hour as u32;

    match phase {
        // =========================================================================
        // PHASE 1 — 神技「八方鬼縛陣」 (happou.png)
        // Concentric pulsing rings of crimson/gold Ofuda, crimson scales & white pearl rings
        // =========================================================================
        0 => {
            // Centered sacred stance with serene micro-drift
            let bx = (local_t as f32 * 0.015).sin() * 24.0;
            let by = 148.0 + (local_t as f32 * 0.022).cos() * 10.0;
            state.boss_target = Vec2::new(bx, by);

            let card_ways: usize = match state.difficulty {
                Difficulty::Normal => 16,
                Difficulty::Hard => 20,
                Difficulty::Lunatic => 24,
            };
            let pearl_ways: usize = match state.difficulty {
                Difficulty::Normal => 28,
                Difficulty::Hard => 36,
                Difficulty::Lunatic => 44,
            };

            // Layer 1: Expanding Crimson Ofuda ring every 34 frames (alternating CW/CCW shear)
            if local_t % 34 == 0 {
                let idx = local_t / 34;
                let tag = if idx % 2 == 0 { 220 } else { 221 };
                let phase_ang = (idx as f32) * 0.24;
                spawn_ring(
                    commands,
                    assets,
                    boss_pos,
                    BulletKind::CardRed,
                    card_ways,
                    phase_ang,
                    108.0 * sp,
                    18.0,
                    tag,
                );
                state.sfx_mask |= SFX_TIME_RESUME;
            }

            // Layer 2: Golden Ofuda & Crimson Arrowhead Scale mandala rings staggered at +17 frames
            if local_t % 34 == 17 {
                let idx = local_t / 34;
                let phase_ang = (idx as f32) * 0.24 + std::f32::consts::PI / card_ways as f32;
                spawn_ring(
                    commands,
                    assets,
                    boss_pos,
                    BulletKind::CardGold,
                    card_ways / 2 + 4,
                    phase_ang,
                    92.0 * sp,
                    16.0,
                    221,
                );
                spawn_ring(
                    commands,
                    assets,
                    boss_pos,
                    BulletKind::ScaleRed,
                    card_ways,
                    phase_ang + 0.08,
                    124.0 * sp,
                    20.0,
                    220,
                );
            }

            // Layer 3: Crisp circular pure-white pearl ring every 52 frames (exact happou.png!)
            if local_t % 52 == 26 {
                let phase_ang = (local_t as f32) * 0.011;
                spawn_ring(
                    commands,
                    assets,
                    boss_pos,
                    BulletKind::RiceWhite,
                    pearl_ways,
                    phase_ang,
                    82.0 * sp,
                    16.0,
                    229,
                );
                spawn_particles(commands, assets, &mut state.rng, boss_pos, 10, 145.0, 16);
            }
        }

        // =========================================================================
        // PHASE 2 — 霊符「夢想封印　散」 (musou_san.png)
        // Spiral streams of glowing giant crimson BigOrbRed interwoven with
        // cascading crimson & black-ink white Ofuda talisman spreads
        // =========================================================================
        1 => {
            // 3-point shrine glide (-66 / 0 / +66)
            let slot = (local_t / 145) % 4;
            let tx = match slot {
                1 => -66.0,
                3 => 66.0,
                _ => 0.0,
            };
            state.boss_target = Vec2::new(tx, 154.0 + (local_t as f32 * 0.025).sin() * 10.0);

            let orb_arms: usize = match state.difficulty {
                Difficulty::Normal => 4,
                Difficulty::Hard => 5,
                Difficulty::Lunatic => 6,
            };
            let card_arms: usize = match state.difficulty {
                Difficulty::Normal => 12,
                Difficulty::Hard => 16,
                Difficulty::Lunatic => 20,
            };

            // Spiraling giant glowing crimson orbs (BigOrbRed behind foreground cards!)
            let orb_cyc = local_t % 84;
            if orb_cyc < 66 && orb_cyc % 11 == 0 {
                let wave = local_t / 84;
                let tag = if wave % 2 == 0 { 222 } else { 223 };
                let spin = (local_t as f32) * (if wave % 2 == 0 { 0.052 } else { -0.052 });
                spawn_ring(
                    commands,
                    assets,
                    boss_pos,
                    BulletKind::BigOrbRed,
                    orb_arms,
                    spin,
                    102.0 * sp,
                    22.0,
                    tag,
                );
                if orb_cyc == 0 {
                    state.sfx_mask |= SFX_TIME_RESUME;
                    spawn_particles(commands, assets, &mut state.rng, boss_pos, 12, 160.0, 18);
                }
            }

            // Interwoven crimson & black-ink white Ofuda cascades every 24 frames (musou_san.png!)
            if local_t % 24 == 6 {
                let idx = local_t / 24;
                let kind = if idx % 2 == 0 {
                    BulletKind::CardRed
                } else {
                    BulletKind::CardWhite
                };
                let tag = if idx % 2 == 0 { 220 } else { 221 };
                let phase_ang = (idx as f32) * 0.37;
                spawn_ring(
                    commands,
                    assets,
                    boss_pos,
                    kind,
                    card_arms,
                    phase_ang,
                    118.0 * sp,
                    18.0,
                    tag,
                );
            }
        }

        // =========================================================================
        // PHASE 3 — Last Word 「夢想天生」 (fantasy_nature.png)
        // 7 orbiting Yin-Yang Orbs firing tightly stacked violet/white Ofuda &
        // crimson/violet orb trains + Hakurei Barrier Resonance compass blooms!
        // =========================================================================
        _ => {
            // Serene central levitation so the 7 Yin-Yang Orbs ring the upper-center arena
            let bx = (local_t as f32 * 0.012).sin() * 22.0;
            let by = 132.0 + (local_t as f32 * 0.020).cos() * 10.0;
            state.boss_target = Vec2::new(bx, by);
            state.clock_angle_min += 0.015;

            let train_period: u32 = match state.difficulty {
                Difficulty::Normal => 52,
                Difficulty::Hard => 46,
                Difficulty::Lunatic => 40,
            };
            let train_len: u32 = match state.difficulty {
                Difficulty::Normal => 5,
                Difficulty::Hard => 6,
                Difficulty::Lunatic => 7,
            };

            // Stacked streaming trains emitted from all 7 orbiting Yin-Yang Orbs!
            // Locked launch direction per cycle so each orb's 5..7 bullets stack into the
            // unmistakable ruler-crisp ribbon streams of fantasy_nature.png!
            let cyc = local_t % train_period;
            let train_idx = local_t / train_period;
            if cyc < train_len * 2 && cyc % 2 == 0 {
                let step_k = (cyc / 2) as f32;
                let tangent_bias = if train_idx % 2 == 0 { 0.72_f32 } else { -0.72_f32 };
                // Base orbit angle frozen at cyc == 0 of this train so bullets align cleanly
                let locked_orbit = state.clock_angle_min - (cyc as f32) * 0.015;
                for orb_i in 0..YINYANG_COUNT {
                    let orb_pos = yinyang_world_pos(boss_pos, state.clock_angle_min, orb_i);
                    let launch_ang = (orb_i as f32 / YINYANG_COUNT as f32) * TAU
                        + locked_orbit
                        + tangent_bias;
                    let dir = Vec2::new(launch_ang.cos(), launch_ang.sin());

                    let kind = match (orb_i % 2, train_idx % 2) {
                        (0, 0) => BulletKind::CardViolet,
                        (0, _) => BulletKind::OrbViolet,
                        (_, 0) => BulletKind::CardWhite,
                        _ => BulletKind::OrbRed,
                    };
                    let spd = (128.0 + step_k * 2.5) * sp;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        orb_pos + dir * 10.0,
                        dir * spd,
                        229,
                    );
                }
                if cyc == 0 {
                    state.sfx_mask |= SFX_TIME_RESUME;
                }
            }

            // LuaSTG Weekly Remix — Hakurei Barrier Resonance: twin Yin-Yang harmonic pulses
            // blooming safely mid-field into 8-way crimson/gold shrine compasses!
            if local_t > 36 && local_t % 144 == 64 {
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                let ldir = Vec2::new((aim - 0.40).cos(), (aim - 0.40).sin());
                let rdir = Vec2::new((aim + 0.40).cos(), (aim + 0.40).sin());
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::BigOrbRed,
                    boss_pos + ldir * 26.0,
                    ldir * (130.0 * sp),
                    228,
                );
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::BigOrbViolet,
                    boss_pos + rdir * 26.0,
                    rdir * (130.0 * sp),
                    228,
                );
                spawn_particles(commands, assets, &mut state.rng, boss_pos, 16, 185.0, 22);
            }
        }
    }

    state.clock_angle_hour += 1.0;
}
