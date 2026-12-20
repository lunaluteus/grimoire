//! #37 (2026-12-21) — 狱符「地狱之蚀 · 闪光与条纹 · 擦弹狱炎 · 阿波罗捏造说 ~ Pierrot of the Star-Spangled Banner」
//!
//! Original Reference:
//!   Touhou 15: Legacy of Lunatic Kingdom (东方绀珠传) Stage 5 Boss
//!   Boss: Clownpiece (克劳恩皮丝)
//!   Hell Sign "Hell Eclipse" (獄符「ヘルエクリプス」)
//!   Hell Sign "Flash and Stripe" (獄符「フラッシュアンドストライプ」)
//!   Inferno "Graze Inferno" & Hell "Striped Abyss" (獄炎「グレイズインフェルノ」 / 地獄「ストライプドアビス」)
//!   "Apollo Hoax Theory" (「アポロ捏造説」)
//!
//! Faithful Visuals (verified from 6 THBWiki LoLK official portrait & gameplay screenshots):
//!   - Clownpiece sprite (`boss_clownpiece`: swirling lavender-violet madness aura ribbon, raised
//!     wooden torch with blazing crimson-pink lunatic flame, golden-yellow flowing long hair,
//!     magenta polka-dot 3-pronged jester cap with chartreuse pom-poms, crisp white ruffled collar,
//!     asymmetric red/white-striped & blue/white-starred jester tunic, mismatched star-blue &
//!     red-striped tights) + 3 orbiting crimson-rimmed cratered `hell_moon_orb` Hell Moon familiars.
//!   - Phase 0 (HP 100% -> 75% — 獄符「ヘルエクリプス」 Hell Eclipse):
//!     * Orbiting Hell Moon fires blazing 6-spoke crimson pearl-beam bursts (`OrbRed`, `FireballRed`,
//!       `TAG_ECLIPSE_SPOKE`) while Clownpiece scatters billowing clouds of glowing violet & blue
//!       stars (`StarViolet`, `StarBlue`) across the lunar battlefield!
//!   - Phase 1 (HP 75% -> 50% — 獄符「フラッシュアンドストライプ」 Flash and Stripe):
//!     * Signature alternating horizontal crimson-white laser stripes (`spawn_laser`, `is_cyan=false`)
//!       sweeping across from left & right walls with crisp telegraph, interwoven with Clownpiece's
//!       iconic U-shaped crescent waves of gleaming cobalt-blue & cyan stars (`StarBlue`, `StarCyan`,
//!       `TAG_STRIPE_STAR`)!
//!   - Phase 2 (HP 50% -> 25% — 獄炎「グレイズインフェルノ」 / 地獄「ストライプドアビス」):
//!     * Blazing expanding fire-pearl rings (`OrbRed`, `FireballRed`, `BigOrbRed`, `TAG_INFERNO_RING`)
//!       radiating around Clownpiece, interleaved with staggered rhythmic horizontal abyss laser bars!
//!   - Phase 3 (HP 25% -> 0% — 「アポロ捏造説」 Apollo Hoax Theory):
//!     * Three orbiting Hell Moons (`hell_moon_orb`) sweeping grand planetary orbits around the arena,
//!       continuously shedding dense interlocking rings & spirals of luminous violet-white lunatic orbs
//!       (`OrbViolet`, `BigOrbViolet`, `TAG_APOLLO_ORB`) paired with Clownpiece's star-spangled bursts!

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_laser, spawn_particles, spawn_shockwave,
    BombOrb, Boss, BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet,
    PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const TAG_ECLIPSE_SPOKE: u8 = 227;
const TAG_STRIPE_STAR: u8 = 228;
const TAG_INFERNO_RING: u8 = 229;
const TAG_APOLLO_ORB: u8 = 230;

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
    // Frame 1: deploy 3 orbiting crimson-rimmed cratered Hell Moons around Clownpiece
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 146.0);
        for k in 0..3 {
            let ang: f32 = (k as f32 / 3.0) * TAU + FRAC_PI_2;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 102.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 102.0,
                    is_cyan: k == 0,
                },
                Mesh2d(assets.hell_moon_orb.clone()),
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
    //   0 (100%->75%): 獄符「ヘルエクリプス」 (Hell Eclipse)
    //   1 (75%->50%):  獄符「フラッシュアンドストライプ」 (Flash and Stripe)
    //   2 (50%->25%):  獄炎「グレイズインフェルノ」 / 地獄「ストライプドアビス」
    //   3 (25%->0%):   「アポロ捏造説」 (Apollo Hoax Theory)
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
            1 => Color::srgba(0.95, 0.18, 0.34, 0.24),
            2 => Color::srgba(1.0, 0.32, 0.12, 0.24),
            _ => Color::srgba(0.66, 0.20, 0.98, 0.24),
        };
        spawn_shockwave(commands, assets, boss_pos, 300.0, 28);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 26, 225.0, 30);
        state.sfx_mask |= SFX_REWIND;
    }

    let t = state.spell_phase_age as f32;

    // 1. Subtle lunatic gravity/curl on Stripe stars & Apollo violet rings
    for (_ent, _tr, mut eb, _mesh) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_STRIPE_STAR => {
                // Gentle downward fan curve like sc2_flash_stripe.png
                if eb.age > 8 && eb.age < 90 {
                    eb.vel.y = (eb.vel.y - 0.95 * sp).max(-210.0 * sp);
                }
            }
            TAG_APOLLO_ORB => {
                // Soft lunar orbital drift on violet orbs
                if eb.age > 10 && eb.age < 70 {
                    let speed = eb.vel.length().max(52.0);
                    let ang = eb.vel.y.atan2(eb.vel.x) + 0.0055;
                    eb.vel = Vec2::new(ang.cos(), ang.sin()) * speed;
                }
            }
            _ => {}
        }
    }

    // 2. Boss movement: playful lunatic hover
    state.boss_target = match phase {
        1 => Vec2::new((t * 0.015).sin() * 68.0, 152.0),
        2 => Vec2::new((t * 0.014).sin() * 48.0, 138.0 + (t * 0.022).cos() * 14.0),
        _ => Vec2::new((t * 0.020).sin() * 82.0, 146.0 + (t * 0.032).cos() * 18.0),
    };

    // 3. Phase-specific faithful LoLK patterns
    match phase {
        // =====================================================================
        // PHASE 0: 獄符「ヘルエクリプス」 (Hell Sign "Hell Eclipse")
        // =====================================================================
        0 => {
            // Orbiting crimson-eclipse focal point firing dense 6-spoke red pearl streams!
            let orbit_ang = t * 0.026;
            let moon_pos = boss_pos + Vec2::new(orbit_ang.cos(), orbit_ang.sin()) * 102.0;

            let spoke_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 11,
                Difficulty::Hard => 9,
                Difficulty::Lunatic => 7,
            };
            if state.spell_phase_age % spoke_cadence == 0 {
                let spokes = 6_u32;
                let spin = t * 0.018;
                let spd = 148.0 * sp;
                for k in 0..spokes {
                    let ang = spin + (k as f32 / spokes as f32) * TAU;
                    let kind = if (state.spell_phase_age / spoke_cadence) % 3 == 0 {
                        BulletKind::FireballRed
                    } else {
                        BulletKind::OrbRed
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        moon_pos,
                        Vec2::new(ang.cos(), ang.sin()) * spd,
                        TAG_ECLIPSE_SPOKE,
                    );
                }
            }

            // Billowing violet & blue lunar star bursts from Clownpiece (like sc1_hell_eclipse.png)
            let star_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 36,
                Difficulty::Hard => 30,
                Difficulty::Lunatic => 24,
            };
            if state.spell_phase_age % star_cadence == 8 {
                let n_stars: u32 = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 22,
                };
                let off = (state.spell_phase_age as f32) * 0.043;
                for i in 0..n_stars {
                    let ang = off + (i as f32 / n_stars as f32) * TAU;
                    let spd = (82.0 + ((i % 3) as f32) * 24.0) * sp;
                    let kind = if i % 2 == 0 {
                        BulletKind::StarViolet
                    } else {
                        BulletKind::StarBlue
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(ang.cos(), ang.sin()) * 16.0,
                        Vec2::new(ang.cos(), ang.sin()) * spd,
                        TAG_ECLIPSE_SPOKE,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 1: 獄符「フラッシュアンドストライプ」 (Flash and Stripe)
        // =====================================================================
        1 => {
            // Iconic alternating horizontal crimson-white laser stripes from left & right walls!
            let stripe_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 74,
                Difficulty::Hard => 64,
                Difficulty::Lunatic => 54,
            };
            if state.spell_phase_age % stripe_cadence == 14 {
                let wave = state.spell_phase_age / stripe_cadence;
                let from_left = wave % 2 == 0;
                let bands: i32 = match state.difficulty {
                    Difficulty::Normal => 4,
                    Difficulty::Hard => 5,
                    Difficulty::Lunatic => 6,
                };
                let x_edge = if from_left { -228.0 } else { 228.0 };
                let ang = if from_left { 0.0 } else { PI };
                let y_shift = if from_left { 0.0 } else { 44.0 };
                for b in 0..bands {
                    let y = -195.0 + y_shift + (b as f32) * (360.0 / (bands as f32));
                    spawn_laser(
                        commands,
                        assets,
                        Vec2::new(x_edge, y),
                        ang,
                        0.0,
                        0,
                        460.0,
                        10.5,
                        36,
                        34,
                        16,
                        false,
                    );
                }
            }

            // Sweeping U-shaped crescent star arcs radiating below Clownpiece (like sc2_flash_stripe.png!)
            let arc_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 26,
                Difficulty::Hard => 21,
                Difficulty::Lunatic => 17,
            };
            if state.spell_phase_age % arc_cadence == 0 {
                let wave = state.spell_phase_age / arc_cadence;
                let count: i32 = match state.difficulty {
                    Difficulty::Normal => 11,
                    Difficulty::Hard => 15,
                    Difficulty::Lunatic => 19,
                };
                let half = count / 2;
                let sway = (wave as f32 * 0.45).sin() * 0.16;
                for i in -half..=half {
                    let frac = (i as f32) / (half.max(1) as f32);
                    let ang = -FRAC_PI_2 + frac * 1.18 + sway;
                    let spd = (105.0 + (1.0 - frac.abs()) * 32.0) * sp;
                    let kind = if (i + wave as i32) % 3 == 0 {
                        BulletKind::StarCyan
                    } else {
                        BulletKind::StarBlue
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(ang.cos(), ang.sin()) * 24.0,
                        Vec2::new(ang.cos(), ang.sin()) * spd,
                        TAG_STRIPE_STAR,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 2: 獄炎「グレイズインフェルノ」 / 地獄「ストライプドアビス」
        // =====================================================================
        2 => {
            // Blazing expanding concentric crimson inferno rings (like sc3_graze_inferno.png)
            let ring_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 40,
                Difficulty::Hard => 33,
                Difficulty::Lunatic => 27,
            };
            if state.spell_phase_age % ring_cadence == 6 {
                let wave = state.spell_phase_age / ring_cadence;
                let count: u32 = match state.difficulty {
                    Difficulty::Normal => 24,
                    Difficulty::Hard => 30,
                    Difficulty::Lunatic => 36,
                };
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                let spd = (112.0 + ((wave % 2) as f32) * 18.0) * sp;
                for i in 0..count {
                    let ang = aim + (i as f32 / count as f32) * TAU;
                    let kind = if wave % 2 == 0 {
                        BulletKind::FireballRed
                    } else {
                        BulletKind::OrbRed
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(ang.cos(), ang.sin()) * 22.0,
                        Vec2::new(ang.cos(), ang.sin()) * spd,
                        TAG_INFERNO_RING,
                    );
                }
                // Central fiery big orb every other ring
                if wave % 2 == 0 {
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::BigOrbRed,
                        boss_pos,
                        Vec2::new(aim.cos(), aim.sin()) * (96.0 * sp),
                        TAG_INFERNO_RING,
                    );
                }
            }

            // Staggered horizontal abyss laser stripes framing safe graze pockets (like sc4_striped_abyss.png)
            let abyss_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 88,
                Difficulty::Hard => 76,
                Difficulty::Lunatic => 64,
            };
            if state.spell_phase_age % abyss_cadence == 22 {
                let wave = state.spell_phase_age / abyss_cadence;
                for b in 0..4 {
                    let left = (b + wave as i32) % 2 == 0;
                    let y = -165.0 + (b as f32) * 95.0 + ((wave % 2) as f32) * 28.0;
                    spawn_laser(
                        commands,
                        assets,
                        Vec2::new(if left { -228.0 } else { 228.0 }, y),
                        if left { 0.0 } else { PI },
                        0.0,
                        0,
                        360.0,
                        9.5,
                        38,
                        30,
                        16,
                        false,
                    );
                }
            }
        }

        // =====================================================================
        // PHASE 3: 「アポロ捏造説」 ("Apollo Hoax Theory")
        // =====================================================================
        _ => {
            // 3 planetary Hell Moons shedding interlocking rings of violet-white lunatic orbs!
            let moon_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 32,
                Difficulty::Hard => 26,
                Difficulty::Lunatic => 21,
            };
            if state.spell_phase_age % moon_cadence == 0 {
                let wave = state.spell_phase_age / moon_cadence;
                let active_moon = (wave % 3) as usize;
                let orb_n: u32 = match state.difficulty {
                    Difficulty::Normal => 16,
                    Difficulty::Hard => 20,
                    Difficulty::Lunatic => 24,
                };
                let moon_ang = t * 0.022 + (active_moon as f32 / 3.0) * TAU;
                let mpos = boss_pos + Vec2::new(moon_ang.cos(), moon_ang.sin()) * 114.0;
                let phase_off = (wave as f32) * 0.23;
                let spd = (96.0 + ((wave % 3) as f32) * 14.0) * sp;
                for i in 0..orb_n {
                    let ang = phase_off + (i as f32 / orb_n as f32) * TAU;
                    let kind = if i % 6 == 0 {
                        BulletKind::BigOrbViolet
                    } else {
                        BulletKind::OrbViolet
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        mpos + Vec2::new(ang.cos(), ang.sin()) * 18.0,
                        Vec2::new(ang.cos(), ang.sin()) * spd,
                        TAG_APOLLO_ORB,
                    );
                }
            }

            // Clownpiece's star-spangled aimed fan between lunar volleys
            let star_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 28,
            };
            if state.spell_phase_age % star_cadence == 14 {
                let aim = (player_pos - boss_pos).y.atan2((player_pos - boss_pos).x);
                let fan: i32 = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 7,
                    Difficulty::Lunatic => 9,
                };
                let half = fan / 2;
                for i in -half..=half {
                    let ang = aim + (i as f32) * 0.19;
                    let spd = (126.0 + (i.abs() as f32) * 10.0) * sp;
                    let kind = match i.abs() % 3 {
                        0 => BulletKind::StarRed,
                        1 => BulletKind::StarGold,
                        _ => BulletKind::StarBlue,
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos,
                        Vec2::new(ang.cos(), ang.sin()) * spd,
                        TAG_APOLLO_ORB,
                    );
                }
            }
        }
    }
}
