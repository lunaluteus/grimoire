//! #22 (2026-12-20) — 冻符「冰柱散落 · 完美冻结 · 钻石风暴 ~ Icicle Fall · Perfect Freeze · Diamond Blizzard」
//!
//! Original Reference:
//!   Touhou 06: Embodiment of Scarlet Devil (东方红魔乡) Stage 2 Boss — Cirno (琪露诺 · ⑨)
//!   Ice Sign "Icicle Fall" (冰符「アイシクルフォール」)
//!   Hail Sign "Hailstorm" (雹符「ヘイルストーム」)
//!   Freeze Sign "Perfect Freeze" (冻符「パーフェクトフリース」)
//!   Snow Sign "Diamond Blizzard" (雪符「ダイアモンドブリザード」)
//!
//! Faithful EoSD Stage 2 Visuals (verified from THBWiki icicle_fall.jpg, hailstorm.jpg,
//! perfect_freeze.jpg & diamond_blizzard.jpg) + LuaSTG Weekly Remix ("绝对零度六角冰晶"):
//!   1. Phase 1 (HP 100% -> 66% — 冰符「アイシクルフォール」 / 雹符「ヘイルストーム」):
//!      - Spawns 3 orbiting lavender-white diamond `ice_sigil` familiars (radius 54px) around Cirno.
//!      - Fires symmetric left & right horizontal curtains of pale-blue `RiceBlue` / `RiceCyan`
//!        icicles (tags 240/241) that smoothly curve downward into parting twin waterfalls
//!        (exact icicle_fall.jpg!), paired with aimed bright golden-yellow `OrbYellow` fans so
//!        players must weave cleanly rather than camp dead-center.
//!      - Hard/Lunatic layers diagonal cross-wind `RiceWhite` hailstorm shards from the 3 sigils
//!        (hailstorm.jpg).
//!   2. Phase 2 (HP 66% -> 33% — 冻符「パーフェクトフリース」):
//!      - Signature 3-beat freeze-and-thaw cycle (192 frames):
//!        * Frames 0..58: Rapid 7-color rainbow spray of round orbs (tag 242) in every direction.
//!        * Frame 58 (PERFECT FREEZE!): Glacial ice-blue screen flash + shockwave + `SFX_TIME_STOP`.
//!          Every tag-242 orb instantly stops (`vel = 0`), switches mesh to frosted white-with-indigo-rim
//!          `OrbFrost` (tag 243), and hangs suspended in midair (exact perfect_freeze.jpg!).
//!        * Frames 66..130: While the frost field is frozen solid, Cirno fires 3–5 crisp aimed streams
//!          of glowing electric-blue `OrbBlue` (tag 244) directly toward the player.
//!        * Frame 138 (THAW & SHATTER!): `SFX_TIME_RESUME` + frost particles; every frozen white orb
//!          thaws and drifts outward in freshly randomized directions (with safe player clearance).
//!   3. Phase 3 (HP 33% -> 0% — 雪符「ダイアモンドブリザード」 + Remix「绝对零度六角冰晶」):
//!      - Cirno glides swiftly across 5 upper-arena frost perches, unleashing radiant violet-white
//!        blizzard bloom shockwaves that erupt dense swirling gusts of `RiceBlue`, `RiceCyan`, and
//!        `RiceWhite` ice-shards across the arena (exact diamond_blizzard.jpg!).
//!      - LuaSTG Weekly Remix ("绝对零度六角冰晶"): Between gusts, twin slow `OrbFrost` crystal cores
//!        (tag 246) pause and bloom mid-arena (safely `y > -96`, `dist > 92px`) into 6-fold hexagonal
//!        snowflakes mirroring Cirno's 6 ice wings!

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME, SFX_TIME_STOP};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState, DT,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

const SIGIL_COUNT: usize = 3;
const SIGIL_RADIUS: f32 = 54.0;

const RAINBOW_ORBS: [BulletKind; 7] = [
    BulletKind::OrbRed,
    BulletKind::OrbOrange,
    BulletKind::OrbYellow,
    BulletKind::OrbGreen,
    BulletKind::OrbCyan,
    BulletKind::OrbBlue,
    BulletKind::OrbViolet,
];

fn sigil_world_pos(boss_pos: Vec2, orbit_angle: f32, idx: usize) -> Vec2 {
    let a = (idx as f32 / SIGIL_COUNT as f32) * TAU + orbit_angle;
    boss_pos + Vec2::new(a.cos(), a.sin()) * SIGIL_RADIUS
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
    // Spawn 3 orbiting violet-white diamond frost sigils on frame 1 (icicle_fall.jpg / hailstorm.jpg)
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 174.0);
        for k in 0..SIGIL_COUNT {
            let ang = (k as f32 / SIGIL_COUNT as f32) * TAU;
            let p = sigil_world_pos(boss_pos, 0.0, k);
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: SIGIL_RADIUS,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.ice_sigil.clone()),
                MeshMaterial2d(assets.mat_white.clone()),
                Transform::from_xyz(p.x, p.y, 8.0),
            ));
        }
    }

    let sp = match state.difficulty {
        Difficulty::Normal => 0.90_f32,
        Difficulty::Hard => 1.06_f32,
        Difficulty::Lunatic => 1.22_f32,
    };

    // 3 phases keyed to HP ratio: 100->66% Icicle Fall, 66->33% Perfect Freeze, 33->0% Diamond Blizzard
    let hp_ratio = (state.boss_hp / state.boss_max_hp.max(1.0)).clamp(0.0, 1.0);
    let phase: u32 = if hp_ratio > 0.66 {
        0
    } else if hp_ratio > 0.33 {
        1
    } else {
        2
    };

    if state.cycle_idx != phase {
        state.cycle_idx = phase;
        state.spell_phase_age = 0;
        state.time_frozen = false;
        state.overlay_tint = Color::srgba(0.32, 0.68, 1.0, 0.24);
        state.screen_shake = 6.5;
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 265.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 28, 170.0, 28);
        // Cleanly clear leftover frozen/curving projectiles on phase shift
        for (ent, tf, _, _) in e_bullets.iter() {
            let p = tf.translation.truncate();
            spawn_particles(commands, assets, &mut state.rng, p, 1, 55.0, 14);
            commands.entity(ent).despawn();
        }
    }

    let page = state.spell_phase_age;
    state.clock_angle_min += if phase == 1 && state.time_frozen { 0.004 } else { 0.026 };
    let orbit = state.clock_angle_min;

    // =========================================================================
    // PHASE 1 (HP 100% -> 66%): 冰符「Icicle Fall」 + 雹符「Hailstorm」
    // =========================================================================
    if phase == 0 {
        state.time_frozen = false;
        // Cirno hovers gently near top center, rocking left/right
        let hover_x = (page as f32 * 0.014).sin() * 44.0;
        let hover_y = 176.0 + (page as f32 * 0.022).cos() * 10.0;
        state.boss_target = Vec2::new(hover_x, hover_y);

        let wave_period: u32 = match state.difficulty {
            Difficulty::Normal => 68,
            Difficulty::Hard => 56,
            Difficulty::Lunatic => 46,
        };
        let phase_in_wave = page % wave_period;

        // 4 rapid bursts per wave creating curved left & right parting icicle wings!
        if phase_in_wave < 28 && phase_in_wave % 7 == 0 {
            let burst_idx = (phase_in_wave / 7) as f32;
            let wing_count: usize = match state.difficulty {
                Difficulty::Normal => 4,
                Difficulty::Hard => 5,
                Difficulty::Lunatic => 6,
            };
            for k in 0..wing_count {
                let frac = k as f32 / (wing_count.max(1) as f32);
                let speed = (108.0 + frac * 112.0 + burst_idx * 8.0) * sp;
                let spread = (frac - 0.35) * 0.24;
                let kind = if k % 2 == 0 {
                    BulletKind::RiceBlue
                } else {
                    BulletKind::RiceCyan
                };
                // Right-sweeping wing (tag 240 -> curves clockwise downward)
                let a_r = 0.08 - spread;
                let dir_r = Vec2::new(a_r.cos(), a_r.sin());
                spawn_enemy_bullet(
                    commands,
                    assets,
                    kind,
                    boss_pos + Vec2::new(16.0, 2.0),
                    dir_r * speed,
                    240,
                );
                // Left-sweeping wing (tag 241 -> curves counter-clockwise downward)
                let a_l = std::f32::consts::PI - 0.08 + spread;
                let dir_l = Vec2::new(a_l.cos(), a_l.sin());
                spawn_enemy_bullet(
                    commands,
                    assets,
                    kind,
                    boss_pos + Vec2::new(-16.0, 2.0),
                    dir_l * speed,
                    241,
                );
            }
        }

        // Signature golden-yellow round orbs fanning downward from Cirno (exact icicle_fall.jpg!)
        if phase_in_wave == 34 {
            let aim = (player_pos - boss_pos).to_angle();
            let orb_ways: i32 = match state.difficulty {
                Difficulty::Normal => 3,
                Difficulty::Hard => 5,
                Difficulty::Lunatic => 7,
            };
            let half = orb_ways / 2;
            let step_ang = 0.26_f32;
            for j in -half..=half {
                let ang = aim + j as f32 * step_ang;
                let dir = Vec2::new(ang.cos(), ang.sin());
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::OrbYellow,
                    boss_pos + dir * 14.0,
                    dir * (112.0 * sp),
                    0,
                );
            }
            spawn_particles(commands, assets, &mut state.rng, boss_pos, 8, 85.0, 18);
        }

        // Hard / Lunatic: Hailstorm cross-shards from the 3 orbiting diamond sigils (hailstorm.jpg)
        let hail_every: u32 = match state.difficulty {
            Difficulty::Normal => 9999,
            Difficulty::Hard => 34,
            Difficulty::Lunatic => 24,
        };
        if page >= 20 && page % hail_every == 0 {
            let sweep = (page as f32 * 0.07).sin() * 0.42;
            for k in 0..SIGIL_COUNT {
                let spos = sigil_world_pos(boss_pos, orbit, k);
                let base_ang = -std::f32::consts::FRAC_PI_2 + sweep + (k as f32 - 1.0) * 0.28;
                for m in 0..2 {
                    let ang = base_ang + (m as f32 - 0.5) * 0.16;
                    let dir = Vec2::new(ang.cos(), ang.sin());
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::RiceWhite,
                        spos,
                        dir * (118.0 * sp),
                        0,
                    );
                }
            }
        }
    }

    // =========================================================================
    // PHASE 2 (HP 66% -> 33%): 冻符「Perfect Freeze」
    // Authentic rainbow spray -> FULL FROST FREEZE (mesh -> OrbFrost, vel = 0)
    // -> aimed electric-blue streams -> THAW & RANDOMIZED SCATTER!
    // =========================================================================
    else if phase == 1 {
        let cycle_len: u32 = match state.difficulty {
            Difficulty::Normal => 196,
            Difficulty::Hard => 180,
            Difficulty::Lunatic => 166,
        };
        let f = page % cycle_len;
        let freeze_at: u32 = 56;
        let thaw_at: u32 = match state.difficulty {
            Difficulty::Normal => 136,
            Difficulty::Hard => 126,
            Difficulty::Lunatic => 116,
        };

        // Cirno glides between left/center/right perches each freeze cycle
        let cnum = (page / cycle_len) % 3;
        let tx = match cnum {
            0 => 0.0,
            1 => -64.0,
            _ => 64.0,
        };
        state.boss_target = Vec2::new(tx, 166.0);

        // Beat 1 (f < freeze_at): Dense radial 7-color rainbow orb spray (tag 242)
        if f < freeze_at {
            state.time_frozen = false;
            let spray_every: u32 = match state.difficulty {
                Difficulty::Normal => 4,
                Difficulty::Hard => 3,
                Difficulty::Lunatic => 2,
            };
            if f % spray_every == 0 {
                let count: usize = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 6,
                };
                for _ in 0..count {
                    let ang = state.rng.range(0.0, TAU);
                    let speed = state.rng.range(92.0, 218.0) * sp;
                    let color_idx = (state.rng.next_u64() as usize) % RAINBOW_ORBS.len();
                    let dir = Vec2::new(ang.cos(), ang.sin());
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        RAINBOW_ORBS[color_idx],
                        boss_pos + dir * 10.0,
                        dir * speed,
                        242,
                    );
                }
            }
        }
        // Beat 2 (f == freeze_at): PERFECT FREEZE! Turn every tag-242 rainbow orb into frozen white OrbFrost!
        else if f == freeze_at {
            state.time_frozen = true;
            state.overlay_tint = Color::srgba(0.55, 0.85, 1.0, 0.34);
            state.screen_shake = 7.0;
            state.sfx_mask |= SFX_TIME_STOP;
            spawn_shockwave(commands, assets, boss_pos, 320.0, 24);
            spawn_particles(commands, assets, &mut state.rng, boss_pos, 30, 190.0, 28);

            for (_, _, mut b, mut mesh) in e_bullets.iter_mut() {
                if b.tag == 242 {
                    b.vel = Vec2::ZERO;
                    b.tag = 243; // frozen solid!
                    *mesh = Mesh2d(assets.orb_frost.clone());
                }
            }
        }
        // Beat 3 (freeze_at + 8 .. thaw_at - 8): Aimed electric-blue OrbBlue streams while frost hangs motionless!
        else if f >= freeze_at + 10 && f <= thaw_at - 10 {
            let stream_every: u32 = match state.difficulty {
                Difficulty::Normal => 14,
                Difficulty::Hard => 11,
                Difficulty::Lunatic => 9,
            };
            if (f - (freeze_at + 10)) % stream_every == 0 {
                let aim = (player_pos - boss_pos).to_angle();
                let ways: i32 = match state.difficulty {
                    Difficulty::Normal => 3,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 5,
                };
                let half = ways / 2;
                let spread = match state.difficulty {
                    Difficulty::Normal => 0.27_f32,
                    Difficulty::Hard => 0.22_f32,
                    Difficulty::Lunatic => 0.20_f32,
                };
                for j in -half..=half {
                    let ang = aim + j as f32 * spread;
                    let dir = Vec2::new(ang.cos(), ang.sin());
                    // Twin-tiered blue orb pairs (matches the bright cobalt streams in perfect_freeze.jpg!)
                    for tier in 0..2 {
                        let spd = (146.0 + tier as f32 * 22.0) * sp;
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            BulletKind::OrbBlue,
                            boss_pos + dir * (12.0 + tier as f32 * 6.0),
                            dir * spd,
                            244,
                        );
                    }
                }
            }
        }
        // Beat 4 (f == thaw_at): THAW & RANDOMIZED DRIFT!
        else if f == thaw_at {
            state.time_frozen = false;
            state.overlay_tint = Color::srgba(0.45, 0.72, 1.0, 0.16);
            state.sfx_mask |= SFX_TIME_RESUME;
            spawn_shockwave(commands, assets, boss_pos, 180.0, 18);

            for (_, tf, mut b, _) in e_bullets.iter_mut() {
                if b.tag == 243 {
                    let bpos = tf.translation.truncate();
                    let mut ang = state.rng.range(0.0, TAU);
                    // Fairness guard: if a frozen orb is very close to the player, deflect away
                    let to_p = player_pos - bpos;
                    if to_p.length_squared() < 46.0 * 46.0 {
                        ang = (-to_p).to_angle() + state.rng.range(-0.6, 0.6);
                    }
                    let spd = state.rng.range(54.0, 96.0) * sp;
                    b.vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                    b.tag = 0; // released!
                }
            }
        }
    }

    // =========================================================================
    // PHASE 3 (HP 33% -> 0%): 雪符「Diamond Blizzard」 + Remix「绝对零度六角冰晶」
    // =========================================================================
    else {
        state.time_frozen = false;
        let perches: [Vec2; 5] = [
            Vec2::new(0.0, 174.0),
            Vec2::new(82.0, 166.0),
            Vec2::new(-76.0, 152.0),
            Vec2::new(48.0, 182.0),
            Vec2::new(-86.0, 174.0),
        ];
        let move_period: u32 = match state.difficulty {
            Difficulty::Normal => 112,
            Difficulty::Hard => 96,
            Difficulty::Lunatic => 84,
        };
        let p_idx = ((page / move_period) as usize) % perches.len();
        state.boss_target = perches[p_idx];
        let local_f = page % move_period;

        // Radiant violet-white blizzard bloom on arrival at each perch (exact diamond_blizzard.jpg!)
        if local_f == 18 {
            spawn_shockwave(commands, assets, boss_pos, 210.0, 22);
            spawn_particles(commands, assets, &mut state.rng, boss_pos, 24, 165.0, 26);
            state.overlay_tint = Color::srgba(0.50, 0.58, 1.0, 0.16);
            state.screen_shake = 4.0;
        }

        // Dense swirling snowstorm of pale-blue/white ice-rice shards (diamond_blizzard.jpg!)
        let gust_every: u32 = match state.difficulty {
            Difficulty::Normal => 7,
            Difficulty::Hard => 5,
            Difficulty::Lunatic => 4,
        };
        if local_f >= 18 && local_f <= move_period - 16 && local_f % gust_every == 0 {
            let shards: usize = match state.difficulty {
                Difficulty::Normal => 5,
                Difficulty::Hard => 7,
                Difficulty::Lunatic => 9,
            };
            let base_rot = (page as f32) * 0.19;
            for k in 0..shards {
                let jitter = state.rng.range(-0.22, 0.22);
                let ang = base_rot + (k as f32 / shards as f32) * TAU + jitter;
                let spd = state.rng.range(92.0, 184.0) * sp;
                let dir = Vec2::new(ang.cos(), ang.sin());
                let kind = match k % 3 {
                    0 => BulletKind::RiceBlue,
                    1 => BulletKind::RiceWhite,
                    _ => BulletKind::RiceCyan,
                };
                spawn_enemy_bullet(
                    commands,
                    assets,
                    kind,
                    boss_pos + dir * 10.0,
                    dir * spd,
                    245,
                );
            }
        }

        // LuaSTG Weekly Remix ("绝对零度六角冰晶"): twin slow frost cores that bloom into 6-fold snowflakes!
        if local_f == 46 {
            for &side in &[-1.0_f32, 1.0_f32] {
                let ang = -std::f32::consts::FRAC_PI_2 + side * 0.44;
                let dir = Vec2::new(ang.cos(), ang.sin());
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::OrbFrost,
                    boss_pos + dir * 16.0,
                    dir * (96.0 * sp),
                    246,
                );
            }
        }
    }

    // =========================================================================
    // Per-frame bullet choreography (curving icicles, blizzard wind curl, hex-crystal bloom)
    // =========================================================================
    let mut hex_blooms: Vec<Vec2> = Vec::new();
    for (ent, tf, mut b, _) in e_bullets.iter_mut() {
        // Phase 1: Icicle Fall parting arcs (tags 240 / 241 curve smoothly downward!)
        if b.tag == 240 || b.tag == 241 {
            if b.age <= 54 {
                let turn: f32 = if b.tag == 240 { -0.025 } else { 0.025 };
                let (s, c) = turn.sin_cos();
                let v = b.vel;
                b.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                // Slight gravity pull downward once curved
                b.vel.y -= 18.0 * DT;
            }
        }
        // Phase 3: Diamond Blizzard gentle wind curl (tag 245)
        else if b.tag == 245 && b.age <= 42 {
            let curl: f32 = 0.0075 * ((state.frame as f32 * 0.03).sin());
            let (s, c) = curl.sin_cos();
            let v = b.vel;
            b.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
        }
        // Phase 3 Remix: Hexagonal Ice-Crystal Core blooms mid-arena (tag 246)
        else if b.tag == 246 {
            b.vel *= 0.978;
            let pos = tf.translation.truncate();
            let safe_dist = pos.distance(player_pos) > 92.0;
            if b.age >= 52 {
                if pos.y > -96.0 && safe_dist {
                    hex_blooms.push(pos);
                    commands.entity(ent).despawn();
                } else {
                    b.tag = 0;
                    let spd = 88.0 * sp;
                    let dir = if b.vel.length_squared() > 1.0 {
                        b.vel.normalize()
                    } else {
                        Vec2::NEG_Y
                    };
                    b.vel = dir * spd;
                }
            }
        }
    }

    // Spawn 6-fold hexagonal snowflakes for every blooming crystal core!
    for origin in hex_blooms {
        spawn_shockwave(commands, assets, origin, 72.0, 14);
        spawn_particles(commands, assets, &mut state.rng, origin, 14, 110.0, 20);
        let rot = (state.frame as f32) * 0.05;
        for k in 0..6 {
            let a = rot + (k as f32 / 6.0) * TAU;
            let dir = Vec2::new(a.cos(), a.sin());
            // Outer icy snowflake tips (RiceCyan)
            spawn_enemy_bullet(
                commands,
                assets,
                BulletKind::RiceCyan,
                origin + dir * 6.0,
                dir * (126.0 * sp),
                0,
            );
            // Inner blue frost vertices (OrbBlue) rotated by 30 degrees
            let a2 = a + TAU / 12.0;
            let dir2 = Vec2::new(a2.cos(), a2.sin());
            spawn_enemy_bullet(
                commands,
                assets,
                BulletKind::OrbBlue,
                origin + dir2 * 4.0,
                dir2 * (84.0 * sp),
                0,
            );
        }
    }

    state.spell_phase_age += 1;
}
