//! #03 (2026-12-17) — 幽蝶「反魂蝶 -双华轮回- ~ Reflowering Cycle」
//!
//! Original Reference:
//!   Touhou 7: Perfect Cherry Blossom (东方妖妖梦) Stage 6 Final — Yuyuko Saigyouji
//!   Resurrection Butterfly -80% Reflowering- (「反魂蝶 -八分咲-」)
//!
//! Faithful PCB Mechanics + LuaSTG Weekly Remix ("双华轮回"):
//!   1. Rotating Lock-In Lasers: Cyan sweeps CW, Magenta sweeps CCW during telegraph,
//!      locks cleanly, then ignites (6 -> 8 -> 10 -> 12+ ways across bloom cycles).
//!   2. 6-Ring Stacked Blue (3-stack) & Purple (2-stack) Butterflies: Emerge as tight
//!      concentric rings and peel radially apart at Yuyuko's magic-circle rim.
//!   3. True PCB 4-Wave 3-Stacked Red Butterflies (赤蝶弾 3発重ね):
//!      4 rapid rings alternating CW / CCW / CW / CCW. Each node is 3 overlapped red
//!      butterflies expanding slowly to Yuyuko's magic-circle boundary (upper playfield!),
//!      then smoothly accelerating & separating into 3 speed tiers with harmonic petal
//!      shear so each wave's slow tail interlocks with the next opposing wave's fast front!
//!      Zero late bends — every butterfly flies 100% straight across the lower playfield.
//!   4. 3-Stacked Giant Red Bubble Orbs (赤大弾): From Cycle 2 onward on Hard/Lunatic
//!      (Cycle 3 on Normal), 3-deep radial crimson orb columns surge through the laser lanes.

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME};
use crate::engine::{
    shapes::DanmakuAssets, spawn_laser, spawn_particles, spawn_shockwave, spawn_split_bullet,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

const CYCLE_LEN: u32 = 320; // 5.33s full Hangonchou bloom cycle (~7 cycles across 40s)
const ANCHORS_X: [f32; 8] = [0.0, 42.0, -42.0, 34.0, -34.0, 26.0, -26.0, 0.0];

pub fn step(
    commands: &mut Commands,
    state: &mut PracticeState,
    assets: &DanmakuAssets,
    _player_pos: Vec2,
    boss_pos: Vec2,
    e_bullets: &mut Query<
        (Entity, &mut Transform, &mut EnemyBullet, &mut Mesh2d),
        (Without<Player>, Without<Boss>, Without<PlayerBullet>, Without<BombOrb>),
    >,
) {
    state.time_frozen = false;

    // Spawn orbiting sakura-spirit familiar ring on frame 1
    if state.spell_phase_age == 1 {
        state.boss_target = Vec2::new(0.0, 178.0);
        for k in 0..8 {
            let ang = (k as f32 / 8.0) * TAU;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 80.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.familiar_orb.clone()),
                MeshMaterial2d(assets.mat_white.clone()),
                Transform::from_xyz(
                    boss_pos.x + ang.cos() * 80.0,
                    boss_pos.y + ang.sin() * 80.0,
                    8.0,
                ),
            ));
        }
    }

    if state.spell_phase_age < 24 {
        return;
    }

    let t = state.spell_phase_age - 24;
    let cf = t % CYCLE_LEN;
    let cycle = t / CYCLE_LEN;
    state.cycle_idx = cycle;

    let sp = state.difficulty.bullet_speed();
    let bloom = (1.0 - state.timer / state.max_time).clamp(0.0, 1.0);

    // Smoothly glide Yuyuko to the next cycle's horizontal anchor near the end of each cycle
    let anchor_idx = if cf >= 272 {
        ((cycle + 1) as usize) % ANCHORS_X.len()
    } else {
        (cycle as usize) % ANCHORS_X.len()
    };
    state.boss_target = Vec2::new(ANCHORS_X[anchor_idx], 178.0);

    // Gentle continuous revolution of orbiting familiars
    state.clock_angle_min = (t as f32) * 0.012;

    // =========================================================================
    // 1. Rotating Lock-In Lasers (cf == 4):
    //    Cyan sweeps CW (-sweep), Magenta sweeps CCW (+sweep), locks, ignites!
    //    Starts at 6-way (3 pairs) and grows +2 ways per cycle like real PCB.
    // =========================================================================
    if cf == 4 {
        state.rewind_active = false;
        let max_pairs: u32 = match state.difficulty {
            Difficulty::Normal => 5,
            Difficulty::Hard => 6,
            Difficulty::Lunatic => 7,
        };
        let pairs = (3 + cycle).min(max_pairs);
        let total_beams = pairs * 2;
        let sweep_dur: u32 = 34;
        let sweep_ang: f32 = 0.34;
        let sweep_rate = sweep_ang / (sweep_dur as f32);
        // Cycle 0 matches PCB b01.jpg exactly (240 deg Magenta lower-left, 300 deg Cyan lower-right),
        // then shifts slightly each cycle so no single bottom spot is permanently safe.
        let base_phase = (cycle as f32) * 0.26;

        for k in 0..total_beams {
            let is_cyan = k % 2 == 1;
            let target_a = base_phase + (k as f32 / total_beams as f32) * TAU;
            // Cyan sweeps CW (negative angle delta), Magenta sweeps CCW (positive angle delta)
            let (start_a, sweep_vel) = if is_cyan {
                (target_a + sweep_ang, -sweep_rate)
            } else {
                (target_a - sweep_ang, sweep_rate)
            };
            spawn_laser(
                commands,
                assets,
                boss_pos,
                start_a,
                sweep_vel,
                sweep_dur,
                740.0,
                6.8,
                48, // 34f rotating telegraph + 14f stationary lock warning
                88, // active beam through the blue/purple curtain
                14, // smooth fade out as red ring blooms
                is_cyan,
            );
        }
    }

    // =========================================================================
    // 2. 3-Stacked Giant Red Bubble Orbs (赤大弾, cf == 10):
    //    Hard & Lunatic from Cycle 2 onward (Normal from Cycle 3 onward as 2-stack).
    // =========================================================================
    let spawn_big_orbs = match state.difficulty {
        Difficulty::Normal => cycle >= 2,
        Difficulty::Hard | Difficulty::Lunatic => cycle >= 1,
    };
    if cf == 10 && spawn_big_orbs {
        let (orb_ways, stack_n): (u32, usize) = match state.difficulty {
            Difficulty::Normal => (14 + cycle.min(3) * 2, 2),
            Difficulty::Hard => (18 + cycle.min(4) * 2, 3),
            Difficulty::Lunatic => (22 + cycle.min(4) * 2, 3),
        };
        let orb_phase = (cycle as f32) * 0.37;
        let v_init = 80.0 * sp;
        let tiers: [f32; 3] = [116.0, 154.0, 194.0];

        for k in 0..orb_ways {
            let a = orb_phase + (k as f32 / orb_ways as f32) * TAU;
            let dir_v = Vec2::new(a.cos(), a.sin());
            let spawn_pos = boss_pos + dir_v * 24.0;
            for &tier_spd in tiers.iter().take(stack_n) {
                spawn_split_bullet(
                    commands,
                    assets,
                    BulletKind::BigOrbRed,
                    spawn_pos,
                    dir_v * v_init,
                    dir_v * (tier_spd * sp),
                    32, // splits at age 24..40 right around magic circle rim
                );
            }
        }
    }

    // =========================================================================
    // 3. 6-Ring Stacked Blue (3-stack) & Purple (2-stack) Butterfly Curtain:
    //    Fires at cf = 16, 26, 36, 46, 56, 66; peels straight radially at magic circle!
    // =========================================================================
    if cf >= 16 && cf <= 66 && (cf - 16) % 10 == 0 {
        let ring_i = (cf - 16) / 10; // 0..=5
        let is_blue = ring_i % 2 == 0;
        let ways: u32 = match state.difficulty {
            Difficulty::Normal => 18 + cycle.min(5) * 2,
            Difficulty::Hard => 22 + cycle.min(5) * 2,
            Difficulty::Lunatic => 26 + cycle.min(5) * 3,
        };
        let half_step = if is_blue { 0.0 } else { 0.5 };
        let base_a = (cycle as f32) * 0.41 + (ring_i as f32) * 0.028;
        let v_init = 86.0 * sp;

        let blue_tiers: [f32; 3] = [126.0, 164.0, 206.0];
        let purple_tiers: [f32; 2] = [144.0, 188.0];
        let kind = if is_blue {
            BulletKind::ButterflyBlue
        } else {
            BulletKind::ButterflyPurple
        };

        for k in 0..ways {
            let a = base_a + ((k as f32 + half_step) / ways as f32) * TAU;
            let dir_v = Vec2::new(a.cos(), a.sin());
            let spawn_pos = boss_pos + dir_v * 20.0;

            if is_blue {
                for &spd in &blue_tiers {
                    let final_spd = (spd + bloom * 22.0) * sp;
                    spawn_split_bullet(
                        commands,
                        assets,
                        kind,
                        spawn_pos,
                        dir_v * v_init,
                        dir_v * final_spd,
                        30,
                    );
                }
            } else {
                for &spd in &purple_tiers {
                    let final_spd = (spd + bloom * 22.0) * sp;
                    spawn_split_bullet(
                        commands,
                        assets,
                        kind,
                        spawn_pos,
                        dir_v * v_init,
                        dir_v * final_spd,
                        30,
                    );
                }
            }
        }

        if cf == 16 {
            state.sfx_mask |= SFX_TIME_RESUME;
            spawn_shockwave(commands, assets, boss_pos, 230.0, 24);
        }
    }

    // =========================================================================
    // 4. True PCB 4-Wave 3-Stacked Red Butterflies (赤蝶弾 3発重ね):
    //    Fires at cf = 108 (CW), 128 (CCW), 148 (CW), 168 (CCW).
    //    Each node is 3 overlapped red butterflies expanding slowly to Yuyuko's
    //    magic-circle edge (age 24..40, upper playfield!), then smoothly peeling
    //    into 3 speed tiers with harmonic petal shear so opposing waves weave!
    // =========================================================================
    if cf == 104 {
        state.rewind_active = true;
        state.sfx_mask |= SFX_REWIND;
        state.overlay_tint = Color::srgba(1.15, 0.28, 0.52, 0.24);
        spawn_shockwave(commands, assets, boss_pos, 285.0, 28);
    }
    if cf == 184 {
        state.rewind_active = false;
    }

    if cf >= 108 && cf <= 168 && (cf - 108) % 20 == 0 {
        let wave_i = (cf - 108) / 20; // 0, 1, 2, 3
        // Odd waves (1st & 3rd -> wave_i 0, 2) twist CW (-1.0); Even waves (2nd & 4th -> 1, 3) twist CCW (+1.0)
        let twist_dir: f32 = if wave_i % 2 == 0 { -1.0 } else { 1.0 };

        // Authentic PCB progression: 1st & 2nd waves lighter, 3rd denser, 4th densest + cycle growth!
        let wave_bonus: u32 = match wave_i {
            0 | 1 => 0,
            2 => 2,
            _ => 4,
        };
        let base_ways: u32 = match state.difficulty {
            Difficulty::Normal => 22,
            Difficulty::Hard => 28,
            Difficulty::Lunatic => 34,
        };
        let ways = base_ways + wave_bonus + cycle.min(4) * 2;
        let base_a = (cycle as f32) * 0.53 + (wave_i as f32) * 0.11 * twist_dir;

        // Compact slow expansion to magic-circle rim
        let v_init = 76.0 * sp;
        // Core twist angle + subtle bloom escalation
        let base_twist = 0.37 + bloom * 0.05;

        // 3 stacked tiers: (final_speed_base, harmonic_twist_mult)
        // Creative LuaSTG weekly remix ("双华偏振"): fast lead bends slightly steeper,
        // mid holds core diagonal, slow tail bends shallower -> fanning into 3-petal ribbons!
        let red_tiers: [(f32, f32); 3] = [
            (132.0, 0.84), // slow tail
            (178.0, 1.00), // mid core
            (226.0, 1.16), // fast lead
        ];

        for k in 0..ways {
            let a = base_a + (k as f32 / ways as f32) * TAU;
            let radial = Vec2::new(a.cos(), a.sin());
            let spawn_pos = boss_pos + radial * 22.0;
            let init_vel = radial * v_init;

            for &(spd_base, twist_mul) in &red_tiers {
                let final_a = a + twist_dir * base_twist * twist_mul;
                let final_spd = (spd_base + bloom * 26.0) * sp;
                let final_vel = Vec2::new(final_a.cos() * final_spd, final_a.sin() * final_spd);
                spawn_split_bullet(
                    commands,
                    assets,
                    BulletKind::ButterflyRed,
                    spawn_pos,
                    init_vel,
                    final_vel,
                    31, // peels at age 24..40 right at Yuyuko's magic-circle boundary!
                );
            }
        }

        if wave_i == 0 {
            state.sfx_mask |= SFX_TIME_RESUME;
            spawn_particles(commands, assets, &mut state.rng, boss_pos, 22, 185.0, 24);
        }
    }

    // =========================================================================
    // 5. Smooth Magic-Circle-Rim Differential Acceleration & Peel-Off:
    //    Every stacked bullet completes its split high in the upper playfield
    //    (age <= 40), then travels 100% straight through the entire dodging zone!
    // =========================================================================
    for (_ent, _tf, mut eb, _) in e_bullets.iter_mut() {
        let (start_age, end_age) = match eb.tag {
            30 => (22_u32, 36_u32), // Blue/Purple radial separation
            31 => (24_u32, 40_u32), // Red butterfly 3-stack CW/CCW petal peel
            32 => (24_u32, 40_u32), // Giant Red Orb 3-stack radial separation
            _ => continue,
        };
        if eb.age >= start_age && eb.age <= end_age {
            let u = (eb.age - start_age) as f32 / (end_age - start_age) as f32;
            let ease = u * u * (3.0 - 2.0 * u);
            eb.vel = eb.stored_vel.lerp(eb.rewind_vel, ease);
        }
    }
}
