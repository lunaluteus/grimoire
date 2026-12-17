//! #03 (2026-12-17) — 幽蝶「反魂蝶 -双华轮回- ~ Reflowering Cycle」
//!
//! Original Reference:
//!   Touhou 7: Perfect Cherry Blossom (东方妖妖梦) Stage 6 Final — Yuyuko Saigyouji
//!   Resurrection Butterfly -80% Reflowering- (「反魂蝶 -八分咲-」)
//!   Visual DNA verified directly from THBWiki PCB screenshots:
//!     - Yuyuko's ethereal dark silhouette + glowing cherry-blossom halo in upper center
//!     - Ring of glowing spirit familiars around Yuyuko firing alternating Magenta & Cyan
//!       straight lasers (preceded by crisp razor-thin telegraph lines!)
//!     - Alternating Blue/Purple radial butterfly ribbons & dazzling Crimson curved butterfly grids
//!     - Timeout Survival Spell Card (survive the reflowering cycles to capture!)
//!
//! Creative Remix (LuaSTG Weekly Style — "Wither & Reflower / 枯荣双息"):
//!   1. Familiar ring smoothly revolves 30° between bloom waves, sweeping thin telegraph beams
//!      into a fresh angular lattice before igniting thick HDR Magenta/Cyan lasers.
//!   2. When the Crimson butterfly burst blooms, remaining Blue/Purple butterflies briefly
//!      "wither" (decelerate & curl gently like falling cherry petals) as the sharp red
//!      counter-rotating diagonal butterfly grid slices across the field.
//!   3. Each successive cycle deepens the bloom (一分咲 → 三分咲 → 五分咲 → 八分咲 → 满开),
//!      gently ramping ring density and rotation tempo through the 36-second survival!

use crate::bridge::{SFX_REWIND, SFX_TIME_RESUME};
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

const CYCLE_LEN: u32 = 270; // 4.5s per full Blue/Purple -> Crimson bloom cycle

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
    state.boss_target = Vec2::new(0.0, 172.0);

    // Spawn orbiting familiar ring on frame 1
    if state.spell_phase_age == 1 {
        let fam_count = match state.difficulty {
            Difficulty::Normal => 6,
            Difficulty::Hard => 6,
            Difficulty::Lunatic => 8,
        };
        for k in 0..fam_count {
            let ang = (k as f32 / fam_count as f32) * TAU;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 86.0,
                    is_cyan: k % 2 == 1,
                },
                Mesh2d(assets.familiar_orb.clone()),
                MeshMaterial2d(assets.mat_white.clone()),
                Transform::from_xyz(
                    boss_pos.x + ang.cos() * 86.0,
                    boss_pos.y + ang.sin() * 86.0,
                    8.0,
                ),
            ));
        }
    }

    if state.spell_phase_age < 30 {
        return;
    }

    let t = state.spell_phase_age - 30;
    let cf = t % CYCLE_LEN;
    let cycle = t / CYCLE_LEN;
    state.cycle_idx = cycle;

    let sp = state.difficulty.bullet_speed();
    let dens = state.difficulty.density();
    // Escalate gently across bloom stages (0..1)
    let bloom_progress = (1.0 - state.timer / state.max_time).clamp(0.0, 1.0);
    let fam_count = if state.difficulty == Difficulty::Lunatic { 8 } else { 6 };

    // Smooth familiar ring angular phase (rotates 30 deg during transition cf 120..155)
    let base_rot = (cycle as f32) * (TAU / (fam_count as f32 * 2.0));
    let trans_frac = if (120..155).contains(&cf) {
        let u = (cf - 120) as f32 / 35.0;
        u * u * (3.0 - 2.0 * u)
    } else if cf >= 155 {
        1.0
    } else {
        0.0
    };
    state.clock_angle_min = base_rot + trans_frac * (TAU / (fam_count as f32 * 2.0));

    // =========================================================================
    // Phase 1 (cf 0..130): Alternating Magenta/Cyan Lasers + Blue & Purple
    // radial butterfly ribbons (classic PCB Hangonchou Wave 1!)
    // =========================================================================
    if cf == 6 {
        state.rewind_active = false;
        let angle_now = state.clock_angle_min;
        for k in 0..fam_count {
            let a = angle_now + (k as f32 / fam_count as f32) * TAU;
            let origin = boss_pos + Vec2::new(a.cos() * 86.0, a.sin() * 86.0);
            // Alternate outward radial laser beams (with 44f razor-thin telegraph!)
            spawn_laser(
                commands,
                assets,
                origin,
                a,
                680.0,
                6.5,
                44,
                74,
                16,
                k % 2 == 1,
            );
        }
    }

    // 4 layered radial ribbons of alternating Blue & Purple butterflies
    if cf == 20 || cf == 34 || cf == 48 || cf == 62 {
        let layer = (cf - 20) / 14;
        let petals = ((16.0 * dens + bloom_progress * 6.0).round() as u32).max(14);
        let spd = (118.0 + layer as f32 * 22.0 + bloom_progress * 26.0) * sp;
        let rot = state.clock_angle_min + (layer as f32) * 0.04;
        for k in 0..petals {
            let a = rot + (k as f32 / petals as f32) * TAU;
            let kind = if k % 2 == 0 {
                BulletKind::ButterflyBlue
            } else {
                BulletKind::ButterflyPurple
            };
            spawn_enemy_bullet(
                commands,
                assets,
                kind,
                boss_pos + Vec2::new(a.cos() * 24.0, a.sin() * 24.0),
                Vec2::new(a.cos() * spd, a.sin() * spd),
                20,
            );
        }
        if cf == 20 {
            state.sfx_mask |= SFX_TIME_RESUME;
            spawn_shockwave(commands, assets, boss_pos, 220.0, 26);
        }
    }

    // =========================================================================
    // Transition (cf 132): "Wither" pulse — remaining Blue/Purple butterflies
    // gently decelerate & curl like drifting petals before the Crimson Reflower!
    // =========================================================================
    if cf == 132 {
        state.rewind_active = true;
        state.sfx_mask |= SFX_REWIND;
        state.overlay_tint = Color::srgba(1.15, 0.35, 0.65, 0.32);
        spawn_shockwave(commands, assets, boss_pos, 280.0, 30);

        let curl_dir = if cycle % 2 == 0 { 0.36 } else { -0.36 };
        for (_ent, _tf, mut eb, _) in e_bullets.iter_mut() {
            if eb.tag == 20 {
                let a = eb.vel.y.atan2(eb.vel.x) + curl_dir;
                let s = (eb.vel.length() * 0.72).max(78.0);
                eb.vel = Vec2::new(a.cos() * s, a.sin() * s);
            }
        }
    }

    // =========================================================================
    // Phase 2 (cf 148..268): Dazzling White-Halo Crimson Butterfly Grids +
    // Shifted Laser Lattice (classic PCB Hangonchou Wave 2!)
    // =========================================================================
    if cf == 156 {
        state.rewind_active = false;
        let angle_now = state.clock_angle_min;
        for k in 0..fam_count {
            let a = angle_now + (k as f32 / fam_count as f32) * TAU;
            let origin = boss_pos + Vec2::new(a.cos() * 86.0, a.sin() * 86.0);
            spawn_laser(
                commands,
                assets,
                origin,
                a,
                680.0,
                6.5,
                42,
                68,
                16,
                k % 2 == 0,
            );
        }
    }

    if cf == 152 || cf == 172 || cf == 192 || cf == 212 {
        let wave_i = (cf - 152) / 20;
        let dir = if wave_i % 2 == 0 { 1.0 } else { -1.0 };
        let n = ((18.0 * dens + bloom_progress * 6.0).round() as u32).max(14);
        let spd = (132.0 + bloom_progress * 32.0) * sp;
        let base = (cycle as f32) * 0.5 + (wave_i as f32) * 0.22 * dir;

        for k in 0..n {
            let a = base + (k as f32 / n as f32) * TAU;
            let spawn_pos = boss_pos + Vec2::new(a.cos() * 44.0, a.sin() * 44.0);
            // Diagonal lattice angle creating classic criss-crossing crimson butterfly grid
            let launch_a = a + dir * 0.44;
            spawn_enemy_bullet(
                commands,
                assets,
                BulletKind::ButterflyRed,
                spawn_pos,
                Vec2::new(launch_a.cos() * spd, launch_a.sin() * spd),
                21,
            );
        }
        if cf == 152 {
            state.sfx_mask |= SFX_TIME_RESUME;
            spawn_particles(commands, assets, &mut state.rng, boss_pos, 18, 165.0, 24);
        }
    }

    // Subtle continuous curve on crimson butterflies (tag = 21) for graceful blooming arcs
    let curve_rate = if cycle % 2 == 0 { 0.0042 } else { -0.0042 };
    for (_ent, _tf, mut eb, _) in e_bullets.iter_mut() {
        if eb.tag == 21 && eb.age < 110 {
            let a = eb.vel.y.atan2(eb.vel.x) + curve_rate;
            let s = eb.vel.length();
            eb.vel = Vec2::new(a.cos() * s, a.sin() * s);
        }
    }
}
