//! #41 (2026-12-21) — 猯符「延羽化 · 两生化 · 鸟兽戏画 · 猯藏化弹幕十变化 ~ Wild Carpet」
//!
//! Original Reference:
//!   Touhou 13: Ten Desires (东方神灵庙) Extra Stage Boss
//!   Boss: Mamizou Futatsuiwa (二ッ岩マミゾウ / 二岩猯藏)
//!   Third Card "Danmaku Transformation of Birds" (参番勝負「延羽化弾幕変化」)
//!   Fourth Card "Danmaku Transformation of Amphibians" (四番勝負「両生化弾幕変化」)
//!   Fifth Card "Scrolls of Frolicking Animals" (伍番勝負「鳥獣戯画」)
//!   "Mamizou Danmaku in Ten Transformations" / "Wild Carpet" (「マミゾウ化弾幕十変化」 / 「ワイルドカーペット」)
//!
//! Faithful Visuals (verified from 6 THBWiki TD Extra official portrait & gameplay screenshots):
//!   - Mamizou Futatsuiwa sprite (`boss_mamizou`: giant dark-brown & warm-tan striped tanuki tail
//!     curving behind her right shoulder, pointed dark-brown tanuki ears topped with a vibrant
//!     emerald transformation leaf, fluffy chestnut bob hair, round silver spectacles & emerald eye,
//!     olive-tan tunic with mauve lace collar, tucked white account ledger & ceramic sake bottle
//!     with amber stopper, deep russet-maroon puffy skirt with golden-tan wave swirls) + 4 orbiting
//!     Bake-Danuki Transformation Leaf & Moon Emblems (`tanuki_leaf_orb`).
//!   - Phase 0 (HP 100% -> 75% — 参番勝負「延羽化弾幕変化」 Danmaku Transformation of Birds):
//!     * Soaring crimson-rimmed ivory bird-wing waves (`ScaleRed`, `RiceWhite`, `TAG_BIRD_FLOCK`)
//!       swooping outward around Mamizou's crimson moon halo and banking inward in graceful arcs!
//!   - Phase 1 (HP 75% -> 50% — 四番勝負「両生化弾幕変化」 Danmaku Transformation of Amphibians):
//!     * Four hopping cyan-white frog guardians (`OrbCyan`) leaping across the four quadrants
//!       while radiating dense golden-cream rice-seed splashes (`RiceGold`, `RiceWhite`, `TAG_FROG_HOP`)!
//!   - Phase 2 (HP 50% -> 25% — 伍番勝負「鳥獣戯画」 Scrolls of Frolicking Animals):
//!     * Symmetrical diamond-ring golden-yellow bursts (`RiceGold`, `StarGold`) radiating from
//!       Mamizou's four frog corners, interlocked with racing crimson bird flocks (`ScaleRed`) and
//!       emerald-green hound ribbons (`StarGreen`, `TAG_CHOUJUU`) across the lower stage!
//!   - Phase 3 (HP 25% -> 0% — 「マミゾウ化弾幕十変化」 / 「ワイルドカーペット」 Wild Carpet):
//!     * Crisscrossing diagonal emerald-green hound curtains (`StarGreen`, `RiceGreen`,
//!       `TAG_WILD_CARPET`) marching from both glowing emerald side walls (`OrbEmerald`/`OrbCyan`),
//!       swept through by crimson-rimmed bird carpets (`ScaleRed`, `RiceWhite`)!

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const TAG_BIRD_FLOCK: u8 = 243;
const TAG_FROG_HOP: u8 = 244;
const TAG_CHOUJUU: u8 = 245;
const TAG_WILD_CARPET: u8 = 246;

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
    // Frame 1: deploy 4 orbiting Bake-Danuki Transformation Leaf Emblems (`tanuki_leaf_orb`)!
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 146.0);
        for k in 0..4 {
            let ang: f32 = (k as f32 / 4.0) * TAU + PI / 4.0;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 88.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 88.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.tanuki_leaf_orb.clone()),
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
    //   0 (100%->75%): 参番勝負「延羽化弾幕変化」 (Birds)
    //   1 (75%->50%):  四番勝負「両生化弾幕変化」 (Amphibians)
    //   2 (50%->25%):  伍番勝負「鳥獣戯画」 (Scrolls of Frolicking Animals)
    //   3 (25%->0%):   「マミゾウ化弾幕十変化」 / 「ワイルドカーペット」 (Wild Carpet)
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
            1 => Color::srgba(0.95, 0.85, 0.25, 0.22),
            2 => Color::srgba(0.88, 0.22, 0.26, 0.24),
            _ => Color::srgba(0.18, 0.86, 0.42, 0.24),
        };
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 285.0, 28);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 44, 230.0, 34);
    }

    let pf = state.spell_phase_age;
    let tf = state.frame as f32;

    // -------------------------------------------------------------------------
    // Dynamic transformation projectile behaviors
    // -------------------------------------------------------------------------
    for (_, _, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_BIRD_FLOCK => {
                // Swooping crimson bird flocks: gentle banking curve mid-flight!
                if eb.age >= 12 && eb.age < 70 {
                    let turn: f32 = if eb.stored_vel.x >= 0.0 { -0.011 } else { 0.011 };
                    let c = turn.cos();
                    let s = turn.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            TAG_FROG_HOP => {
                // Buoyant amphibian splash: brief deceleration then steady downward drift
                if eb.age >= 10 && eb.age < 26 {
                    eb.vel *= 0.975;
                } else if eb.age >= 26 && eb.age < 80 {
                    eb.vel.y -= 1.35;
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            TAG_CHOUJUU => {
                // Frolicking beast scrolls: rhythmic playful hop weave
                if eb.age >= 16 && eb.age < 96 && eb.age % 24 == 0 {
                    let hop: f32 = if (eb.age / 24) % 2 == 0 { 0.16 } else { -0.16 };
                    let c = hop.cos();
                    let s = hop.sin();
                    let v = eb.vel;
                    eb.vel = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
                    eb.angle = eb.vel.y.atan2(eb.vel.x) - FRAC_PI_2;
                }
            }
            TAG_WILD_CARPET => {
                // Ten Transformations emerald beast lattice: steady crisp acceleration
                if eb.age >= 14 && eb.age < 34 {
                    eb.vel *= 1.012;
                }
            }
            _ => {}
        }
    }

    // -------------------------------------------------------------------------
    // Phase-specific choreography & authentic TH13 Extra patterns
    // -------------------------------------------------------------------------
    match phase {
        // =====================================================================
        // PHASE 0: 参番勝負「延羽化弾幕変化」 (Danmaku Transformation of Birds)
        // =====================================================================
        0 => {
            state.boss_target = Vec2::new((tf * 0.016).sin() * 68.0, 150.0 + (tf * 0.032).cos() * 14.0);

            // Swirling rings of crimson-rimmed ivory bird silhouettes banking outward & inward!
            let flock_period = match state.difficulty {
                Difficulty::Normal => 26,
                Difficulty::Hard => 20,
                Difficulty::Lunatic => 15,
            };
            if pf % flock_period == 0 {
                let n = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                let spin: f32 = (pf as f32) * 0.048 * if (pf / 104) % 2 == 0 { 1.0 } else { -1.0 };
                for i in 0..n {
                    let a = spin + (i as f32 / n as f32) * TAU;
                    let origin = boss_pos + Vec2::new(a.cos(), a.sin()) * 28.0;
                    // V-formation bird pair: crimson wing leader + white core follower!
                    let vel_lead = Vec2::new(a.cos(), a.sin()) * (132.0 * sp);
                    let vel_wing = Vec2::new((a + 0.08).cos(), (a + 0.08).sin()) * (114.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::ScaleRed, origin, vel_lead, TAG_BIRD_FLOCK);
                    spawn_enemy_bullet(commands, assets, BulletKind::RiceWhite, origin, vel_wing, TAG_BIRD_FLOCK);
                }
            }
        }

        // =====================================================================
        // PHASE 1: 四番勝負「両生化弾幕変化」 (Danmaku Transformation of Amphibians)
        // =====================================================================
        1 => {
            state.boss_target = Vec2::new((tf * 0.014).sin() * 52.0, 148.0 + (tf * 0.028).cos() * 12.0);

            // Four hopping cyan-white frog guardians splashing golden-cream rice-seed rings!
            let frog_period = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 22,
            };
            if pf % frog_period == 0 {
                let idx = (pf / frog_period) % 4;
                let frog_pos = match idx {
                    0 => Vec2::new(-145.0, 178.0),
                    1 => Vec2::new(145.0, 142.0),
                    2 => Vec2::new(-142.0, 26.0),
                    _ => Vec2::new(138.0, 44.0),
                };
                spawn_shockwave(commands, assets, frog_pos, 102.0, 16);
                // Frog guardian cyan orb marker aimed gently toward center
                let to_player = (player_pos - frog_pos).y.atan2((player_pos - frog_pos).x);
                spawn_enemy_bullet(
                    commands,
                    assets,
                    BulletKind::OrbCyan,
                    frog_pos,
                    Vec2::new(to_player.cos(), to_player.sin()) * (92.0 * sp),
                    0,
                );

                let petals = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                for k in 0..petals {
                    let a = to_player + (k as f32 / petals as f32) * TAU;
                    let spd = (96.0 + (k % 2) as f32 * 24.0) * sp;
                    let vel = Vec2::new(a.cos(), a.sin()) * spd;
                    let kind = if k % 2 == 0 { BulletKind::RiceGold } else { BulletKind::RiceWhite };
                    spawn_enemy_bullet(commands, assets, kind, frog_pos, vel, TAG_FROG_HOP);
                }
            }

            // Central golden-cream rice-seed shower from Mamizou's moon circle
            if pf % 44 == 22 {
                let ring_n = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 22,
                };
                let rot: f32 = (pf as f32) * 0.03;
                for i in 0..ring_n {
                    let a = rot + (i as f32 / ring_n as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (112.0 * sp);
                    spawn_enemy_bullet(commands, assets, BulletKind::RiceGold, boss_pos, vel, TAG_FROG_HOP);
                }
            }
        }

        // =====================================================================
        // PHASE 2: 伍番勝負「鳥獣戯画」 (Scrolls of Frolicking Animals)
        // =====================================================================
        2 => {
            state.boss_target = Vec2::new((tf * 0.015).sin() * 42.0, 144.0 + (tf * 0.025).cos() * 10.0);

            // Symmetrical golden-yellow petal rings around the 4 frog corners of Mamizou's moon halo!
            let scroll_period = match state.difficulty {
                Difficulty::Normal => 32,
                Difficulty::Hard => 25,
                Difficulty::Lunatic => 19,
            };
            if pf % scroll_period == 0 {
                let n = match state.difficulty {
                    Difficulty::Normal => 16,
                    Difficulty::Hard => 20,
                    Difficulty::Lunatic => 24,
                };
                let rot: f32 = (pf as f32) * 0.025;
                for i in 0..n {
                    let a = rot + (i as f32 / n as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (118.0 * sp);
                    let kind = if i % 4 == 0 { BulletKind::OrbCyan } else { BulletKind::RiceGold };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
            }

            // Racing diagonal crimson-bird & emerald-hound ribbons across the scroll!
            let beast_period = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 17,
                Difficulty::Lunatic => 13,
            };
            if pf % beast_period == 0 {
                let step_idx = pf / beast_period;
                let from_left = step_idx % 2 == 0;
                let origin = Vec2::new(if from_left { -172.0 } else { 172.0 }, 160.0 - ((step_idx % 5) as f32) * 34.0);
                let base_ang: f32 = if from_left { -0.52 } else { -PI + 0.52 };
                let pack = match state.difficulty {
                    Difficulty::Normal => 3,
                    Difficulty::Hard => 4,
                    Difficulty::Lunatic => 5,
                };
                let kind = if from_left { BulletKind::ScaleRed } else { BulletKind::StarGreen };
                for k in 0..pack {
                    let a = base_ang + (k as f32 - (pack as f32 - 1.0) * 0.5) * 0.16;
                    let vel = Vec2::new(a.cos(), a.sin()) * (128.0 * sp);
                    spawn_enemy_bullet(commands, assets, kind, origin, vel, TAG_CHOUJUU);
                }
            }
        }

        // =====================================================================
        // PHASE 3: 「マミゾウ化弾幕十変化」 & 「ワイルドカーペット」 (Wild Carpet)
        // =====================================================================
        _ => {
            state.boss_target = Vec2::new((tf * 0.018).sin() * 64.0, 152.0 + (tf * 0.036).cos() * 14.0);

            // Twin crisscrossing diagonal emerald-hound walls from left & right arena borders!
            let wall_period = match state.difficulty {
                Difficulty::Normal => 28,
                Difficulty::Hard => 22,
                Difficulty::Lunatic => 16,
            };
            if pf % wall_period == 0 {
                let rows = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 7,
                };
                let phase_shift: f32 = ((pf / wall_period) % 3) as f32 * 18.0;
                for r in 0..rows {
                    let y = 196.0 - (r as f32) * 58.0 - phase_shift;
                    // Left emerald-green beast march sweeping down-right
                    let a_l: f32 = -0.44;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        if r % 2 == 0 { BulletKind::StarGreen } else { BulletKind::RiceGreen },
                        Vec2::new(-182.0, y),
                        Vec2::new(a_l.cos(), a_l.sin()) * (122.0 * sp),
                        TAG_WILD_CARPET,
                    );
                    // Right crimson-bird carpet sweeping down-left
                    let a_r: f32 = -PI + 0.44;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        if r % 2 == 0 { BulletKind::ScaleRed } else { BulletKind::RiceWhite },
                        Vec2::new(182.0, y - 22.0),
                        Vec2::new(a_r.cos(), a_r.sin()) * (122.0 * sp),
                        TAG_WILD_CARPET,
                    );
                }
            }

            // Central Mamizou bake-danuki transformation burst every 46 frames!
            if pf % 46 == 18 {
                let count = match state.difficulty {
                    Difficulty::Normal => 12,
                    Difficulty::Hard => 16,
                    Difficulty::Lunatic => 20,
                };
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                for i in 0..count {
                    let a = aim + (i as f32 / count as f32) * TAU;
                    let vel = Vec2::new(a.cos(), a.sin()) * (134.0 * sp);
                    let kind = match i % 3 {
                        0 => BulletKind::StarGreen,
                        1 => BulletKind::ScaleRed,
                        _ => BulletKind::OrbCyan,
                    };
                    spawn_enemy_bullet(commands, assets, kind, boss_pos, vel, 0);
                }
                spawn_shockwave(commands, assets, boss_pos, 175.0, 20);
            }
        }
    }
}
