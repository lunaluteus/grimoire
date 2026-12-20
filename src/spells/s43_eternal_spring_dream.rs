//! #43 (2026-12-21) — 梦符「绯红恶梦 · 蔚蓝刈安迷梦 · 捕梦网 · 绀色狂梦 ~ Eternal Spring Dream」
//!
//! Original Reference:
//!   Touhou 15: Legacy of Lunatic Kingdom (东方绀珠传) Stage 3 Boss
//!   Boss: Doremy Sweet (ドレミー・スイート / 哆来咪·苏伊特)
//!   Dream Sign "Scarlet Oppressive Nightmare" (夢符「緋色の圧迫悪夢」)
//!   Dream Sign "Indigo Three-Layered Dream of Anxiety" & "Ochre Confusion"
//!     (夢符「藍色の愁三重夢」 / 夢符「刈安色の迷夢」)
//!   Dream Sign "Dream Catcher" (夢符「ドリームキャッチャー」)
//!   Moon Sign "Ultramarine Lunatic Dream" (月符「紺色の狂夢」)
//!
//! Faithful Visuals (verified from 6 THBWiki LoLK official portrait & gameplay screenshots):
//!   - Doremy Sweet sprite (`boss_doremy`: oversized crimson-magenta Santa/nightcap with pale-pink
//!     lace brim & trailing tail ending in a white pom-pom, short deep-cobalt hair & cobalt eyes,
//!     deep plum-black dress with pale-pink front apron studded with alternating white & dark-plum
//!     pom-pom spheres, curling pale-lavender baku tail with dark tuft, glowing fuzzy pink dream
//!     soul held in her right hand, dark-cobalt dream book cradled in her left arm) + 5 orbiting
//!     luminous Dream-Soul Spheres (`dream_soul_orb`).
//!   - Phase 0 (HP 100% -> 75% — 夢符「緋色の圧迫悪夢」 Scarlet Oppressive Nightmare):
//!     * Dense scarlet-crimson white-cored petal rings (`ScaleRed`, `RiceRed`, `TAG_SCARLET_DREAM`)
//!       blooming from Doremy & twin dream-ring anchors, decelerating then drifting downward in
//!       oppressive curving scarlet clouds!
//!   - Phase 1 (HP 75% -> 50% — 夢符「藍色の愁三重夢」 & 夢符「刈安色の迷夢」 Indigo & Ochre Dreams):
//!     * Alternates glowing indigo-violet star-ring constellations (`StarViolet`, `ScaleBlue`,
//!       `TAG_INDIGO_RING`) that expand into triple circular dream wreaths with golden-ochre
//!       sweeping petal spirals (`ScaleGold`, `RiceGold`, `TAG_OCHRE_WAVE`)!
//!   - Phase 2 (HP 50% -> 25% — 夢符「ドリームキャッチャー」 Dream Catcher):
//!     * Luminous cobalt-violet orb nodes (`OrbBlue`) materialize around the arena and stitch
//!       criss-crossing straight white-violet laser-needle chords (`KnifeBlue`, `RiceWhite`,
//!       `TAG_DREAM_CATCHER`) forming an unmistakable geometric dreamcatcher web!
//!   - Phase 3 (HP 25% -> 0% — 月符「紺色の狂夢」 Ultramarine Lunatic Dream):
//!     * Hypnotic cycloidal looping ribbons of pink-magenta (`PillRed`, `ScaleMagenta`) and
//!       deep-ultramarine (`PillBlue`, `ScaleBlue`) dream capsules (`TAG_LUNATIC_DREAM`) curling
//!       around Doremy in grand spiral dream-vortexes!

use crate::bridge::SFX_REWIND;
use crate::engine::{
    shapes::DanmakuAssets, spawn_enemy_bullet, spawn_particles, spawn_shockwave, BombOrb, Boss,
    BulletKind, Difficulty, EnemyBullet, Familiar, Player, PlayerBullet, PracticeState,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const TAG_SCARLET_DREAM: u8 = 250;
const TAG_INDIGO_RING: u8 = 251;
const TAG_OCHRE_WAVE: u8 = 252;
const TAG_DREAM_CATCHER: u8 = 253;
const TAG_LUNATIC_DREAM: u8 = 254;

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
    // Frame 1: deploy 5 orbiting glowing Dream-Soul Spheres (`dream_soul_orb`)!
    if state.frame == 1 {
        state.boss_target = Vec2::new(0.0, 148.0);
        for k in 0..5 {
            let ang: f32 = (k as f32 / 5.0) * TAU + FRAC_PI_2;
            let p = boss_pos + Vec2::new(ang.cos(), ang.sin()) * 86.0;
            commands.spawn((
                Familiar {
                    base_angle: ang,
                    radius: 86.0,
                    is_cyan: k % 2 == 0,
                },
                Mesh2d(assets.dream_soul_orb.clone()),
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
    //   0 (100%->75%): 夢符「緋色の圧迫悪夢」 (Scarlet Oppressive Nightmare)
    //   1 (75%->50%):  夢符「藍色の愁三重夢」 & 夢符「刈安色の迷夢」 (Indigo & Ochre Dreams)
    //   2 (50%->25%):  夢符「ドリームキャッチャー」 (Dream Catcher)
    //   3 (25%->0%):   月符「紺色の狂夢」 (Ultramarine Lunatic Dream)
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

    // Phase transition shockwave + soft dream chime flash
    if phase != state.cycle_idx {
        state.cycle_idx = phase;
        state.spell_phase_age = 0;
        state.screen_shake = state.screen_shake.max(4.6);
        state.sfx_mask |= SFX_REWIND;
        spawn_shockwave(commands, assets, boss_pos, 260.0, 26);
        spawn_particles(commands, assets, &mut state.rng, boss_pos, 32, 200.0, 28);
    }
    state.spell_phase_age = state.spell_phase_age.wrapping_add(1);
    let age = state.spell_phase_age;

    // Gentle, dreamy floating boss motion tailored to each phase
    state.boss_target = match phase {
        0 => Vec2::new(
            (state.frame as f32 * 0.017).sin() * 78.0,
            152.0 + (state.frame as f32 * 0.025).cos() * 16.0,
        ),
        1 => Vec2::new(
            (state.frame as f32 * 0.014).sin() * 96.0,
            148.0 + (state.frame as f32 * 0.022).sin() * 18.0,
        ),
        2 => Vec2::new(
            (state.frame as f32 * 0.011).sin() * 58.0,
            156.0 + (state.frame as f32 * 0.019).cos() * 14.0,
        ),
        _ => Vec2::new(
            (state.frame as f32 * 0.013).sin() * 68.0,
            140.0 + (state.frame as f32 * 0.024).cos() * 18.0,
        ),
    };

    match phase {
        // =========================================================================
        // PHASE 0: 夢符「緋色の圧迫悪夢」 (Scarlet Oppressive Nightmare)
        // Dense blooming scarlet-red petal rings (`ScaleRed`, `RiceRed`) radiating
        // from Doremy & twin shifting dream-ring anchors that gently decelerate
        // and drift downward like oppressive crimson dream clouds!
        // =========================================================================
        0 => {
            state.overlay_tint = Color::srgba(0.24, 0.04, 0.14, 0.16);
            let ring_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 42,
                Difficulty::Hard => 34,
                Difficulty::Lunatic => 28,
            };
            let petals: usize = match state.difficulty {
                Difficulty::Normal => 22,
                Difficulty::Hard => 28,
                Difficulty::Lunatic => 34,
            };

            if age % ring_cadence == 12 {
                let wave = age / ring_cadence;
                let spin = (wave as f32) * 0.37;
                let dir_sign = if wave % 2 == 0 { 1.0_f32 } else { -1.0_f32 };
                // Central crimson oppressive ring
                for i in 0..petals {
                    let ang = spin + (i as f32 / petals as f32) * TAU;
                    let kind = if i % 2 == 0 {
                        BulletKind::ScaleRed
                    } else {
                        BulletKind::RiceRed
                    };
                    let spd = (118.0 + (i % 3) as f32 * 14.0) * sp;
                    let v = Vec2::new(ang.cos(), ang.sin()) * spd;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(ang.cos(), ang.sin()) * 16.0,
                        v,
                        TAG_SCARLET_DREAM,
                        dir_sign * 0.012,
                        1.0,
                    );
                }
            }

            // Twin flanking scarlet dream-cloud wreaths (oppressive curtain)
            if age % (ring_cadence * 2) == 30 {
                let side = if (age / (ring_cadence * 2)) % 2 == 0 {
                    1.0_f32
                } else {
                    -1.0_f32
                };
                let anchor = boss_pos + Vec2::new(side * 92.0, -24.0);
                let sub_n: usize = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 22,
                };
                for i in 0..sub_n {
                    let ang = (i as f32 / sub_n as f32) * TAU + (age as f32) * 0.03;
                    let v = Vec2::new(ang.cos(), ang.sin()) * (102.0 * sp);
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::ScaleRed,
                        anchor,
                        v,
                        TAG_SCARLET_DREAM,
                        -side * 0.015,
                        1.0,
                    );
                }
            }
        }

        // =========================================================================
        // PHASE 1: 夢符「藍色の愁三重夢」 & 夢符「刈安色の迷夢」
        // Alternates Indigo triple circular star-wreaths (`StarViolet`, `ScaleBlue`)
        // with sweeping Golden-Ochre lemon-yellow petal spirals (`ScaleGold`, `RiceGold`)!
        // =========================================================================
        1 => {
            state.overlay_tint = Color::srgba(0.08, 0.12, 0.28, 0.18);
            let cycle = age % 180;

            // First half (0..90): Indigo Three-Layered Dream (star circles + blue petals)
            if cycle < 90 && cycle % 28 == 8 {
                let idx = cycle / 28;
                let offset_x = match idx {
                    0 => -84.0_f32,
                    1 => 84.0_f32,
                    _ => 0.0_f32,
                };
                let center = boss_pos + Vec2::new(offset_x, -20.0 - (idx as f32) * 18.0);
                let to_p = (player_pos - center).normalize_or_zero();
                let drift = to_p * (112.0 * sp);
                let star_n: usize = match state.difficulty {
                    Difficulty::Normal => 14,
                    Difficulty::Hard => 18,
                    Difficulty::Lunatic => 22,
                };
                // Circular ring of violet stars + surrounding cobalt scales moving together!
                for i in 0..star_n {
                    let a = (i as f32 / star_n as f32) * TAU;
                    let ring_pos = center + Vec2::new(a.cos(), a.sin()) * 32.0;
                    let radial = Vec2::new(a.cos(), a.sin()) * (24.0 * sp);
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::StarViolet,
                        ring_pos,
                        drift + radial,
                        TAG_INDIGO_RING,
                        0.0,
                        1.0,
                    );
                    let outer_pos = center + Vec2::new(a.cos(), a.sin()) * 50.0;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::ScaleBlue,
                        outer_pos,
                        drift + radial * 1.45,
                        TAG_INDIGO_RING,
                        if idx % 2 == 0 { 0.010 } else { -0.010 },
                        1.0,
                    );
                }
            }

            // Second half (90..180): Ochre Confusion (curving golden-yellow petal waves)
            if cycle >= 90 && cycle % 9 == 0 {
                let arms: usize = match state.difficulty {
                    Difficulty::Normal => 6,
                    Difficulty::Hard => 8,
                    Difficulty::Lunatic => 10,
                };
                let t = (cycle - 90) as f32;
                let base_ang = t * 0.095 + (age as f32 * 0.013);
                let curve = if (age / 180) % 2 == 0 { 0.019_f32 } else { -0.019_f32 };
                for k in 0..arms {
                    let ang = base_ang + (k as f32 / arms as f32) * TAU;
                    let kind = if k % 2 == 0 {
                        BulletKind::ScaleGold
                    } else {
                        BulletKind::RiceGold
                    };
                    let v = Vec2::new(ang.cos(), ang.sin()) * (132.0 * sp);
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        kind,
                        boss_pos + Vec2::new(ang.cos(), ang.sin()) * 18.0,
                        v,
                        TAG_OCHRE_WAVE,
                        curve,
                        1.0,
                    );
                }
            }
        }

        // =========================================================================
        // PHASE 2: 夢符「ドリームキャッチャー」 (Dream Sign "Dream Catcher")
        // Glowing cobalt-violet orb nodes (`OrbBlue`, `OrbViolet`) appear across
        // the upper/mid arena and fire criss-crossing straight white-blue needle
        // beams (`KnifeBlue`, `RiceWhite`) forming a radiant dreamcatcher web!
        // =========================================================================
        2 => {
            state.overlay_tint = Color::srgba(0.14, 0.08, 0.30, 0.20);
            let web_cadence: u32 = match state.difficulty {
                Difficulty::Normal => 46,
                Difficulty::Hard => 38,
                Difficulty::Lunatic => 30,
            };

            if age % web_cadence == 10 {
                let wave = age / web_cadence;
                let nodes: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 7,
                };
                let radius = 148.0_f32;
                let rot = (wave as f32) * 0.55;
                for k in 0..nodes {
                    let a = rot + (k as f32 / nodes as f32) * TAU;
                    let node_pos = Vec2::new(
                        (a.cos() * radius).clamp(-205.0, 205.0),
                        (65.0 + a.sin() * 145.0).clamp(-130.0, 255.0),
                    );
                    // Anchor dream orb drifting slowly
                    let aim_to_center = (Vec2::new(0.0, -40.0) - node_pos).normalize_or_zero();
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbBlue,
                        node_pos,
                        aim_to_center * (52.0 * sp),
                        TAG_DREAM_CATCHER,
                        0.0,
                        1.0,
                    );
                    // Criss-crossing straight dreamcatcher needle chord (4 tightly spaced bolts!)
                    let chord_ang = (player_pos - node_pos).to_angle()
                        + if k % 2 == 0 { 0.36 } else { -0.36 };
                    let dir = Vec2::new(chord_ang.cos(), chord_ang.sin());
                    for s in 0..4 {
                        let bolt_spd = (165.0 + (s as f32) * 26.0) * sp;
                        let kind = if s == 0 {
                            BulletKind::KnifeBlue
                        } else {
                            BulletKind::RiceWhite
                        };
                        spawn_enemy_bullet(
                            commands,
                            assets,
                            kind,
                            node_pos + dir * (s as f32 * 6.0),
                            dir * bolt_spd,
                            TAG_DREAM_CATCHER,
                            0.0,
                            1.0,
                        );
                    }
                }
            }

            // Periodic purple star accent ring from Doremy
            if age % 72 == 40 {
                let n = 12usize;
                let base = (player_pos - boss_pos).to_angle();
                for i in 0..n {
                    let a = base + (i as f32 / n as f32) * TAU;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::OrbViolet,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * (104.0 * sp),
                        TAG_DREAM_CATCHER,
                        0.0,
                        1.0,
                    );
                }
            }
        }

        // =========================================================================
        // PHASE 3: 月符「紺色の狂夢」 (Moon Sign "Ultramarine Lunatic Dream")
        // Looping, spiraling pink-magenta (`PillRed`, `ScaleMagenta`) and deep-
        // ultramarine (`PillBlue`, `ScaleBlue`) dream capsules curling in giant
        // cycloidal ribbons around Doremy's lunar nightmare!
        // =========================================================================
        _ => {
            state.overlay_tint = Color::srgba(0.18, 0.05, 0.28, 0.22);
            let cadence: u32 = match state.difficulty {
                Difficulty::Normal => 9,
                Difficulty::Hard => 7,
                Difficulty::Lunatic => 6,
            };

            if age % cadence == 0 {
                let streams: usize = match state.difficulty {
                    Difficulty::Normal => 5,
                    Difficulty::Hard => 6,
                    Difficulty::Lunatic => 7,
                };
                let t = age as f32;
                let base_cw = t * 0.088 + (t * 0.025).sin() * 0.65;
                let base_ccw = -t * 0.074 - (t * 0.021).cos() * 0.55;
                for k in 0..streams {
                    // Pink-magenta looping dream capsules (curving clockwise)
                    let a1 = base_cw + (k as f32 / streams as f32) * TAU;
                    let k1 = if (age / cadence) % 2 == 0 {
                        BulletKind::PillRed
                    } else {
                        BulletKind::ScaleMagenta
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        k1,
                        boss_pos + Vec2::new(a1.cos(), a1.sin()) * 20.0,
                        Vec2::new(a1.cos(), a1.sin()) * (126.0 * sp),
                        TAG_LUNATIC_DREAM,
                        0.021,
                        1.0,
                    );

                    // Deep-ultramarine looping dream capsules (curving counter-clockwise)
                    let a2 = base_ccw + (k as f32 / streams as f32) * TAU;
                    let k2 = if (age / cadence) % 2 == 0 {
                        BulletKind::PillBlue
                    } else {
                        BulletKind::ScaleBlue
                    };
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        k2,
                        boss_pos + Vec2::new(a2.cos(), a2.sin()) * 20.0,
                        Vec2::new(a2.cos(), a2.sin()) * (114.0 * sp),
                        TAG_LUNATIC_DREAM,
                        -0.019,
                        1.0,
                    );
                }
            }

            // Periodic giant violet lunar dream orb pulse
            if age % 110 == 55 {
                let aim = (player_pos - boss_pos).to_angle();
                for j in -2..=2 {
                    let a = aim + (j as f32) * 0.28;
                    spawn_enemy_bullet(
                        commands,
                        assets,
                        BulletKind::BigOrbViolet,
                        boss_pos,
                        Vec2::new(a.cos(), a.sin()) * (92.0 * sp),
                        TAG_LUNATIC_DREAM,
                        0.0,
                        1.0,
                    );
                }
            }
        }
    }

    // Per-frame bullet kinematics for Doremy's dream patterns (tags 250..=254)
    for (_, _, mut eb, _) in e_bullets.iter_mut() {
        match eb.tag {
            TAG_SCARLET_DREAM => {
                // Gentle deceleration + dreamy downward scarlet drift
                if eb.age < 42 {
                    eb.vel *= 0.992;
                }
                if eb.age >= 24 && eb.age < 130 && eb.spin != 0.0 {
                    let c = eb.spin.cos();
                    let s = eb.spin.sin();
                    eb.vel = Vec2::new(eb.vel.x * c - eb.vel.y * s, eb.vel.x * s + eb.vel.y * c);
                    eb.vel.y -= 0.72;
                }
            }
            TAG_INDIGO_RING => {
                if eb.age >= 20 && eb.age < 110 && eb.spin != 0.0 {
                    let c = eb.spin.cos();
                    let s = eb.spin.sin();
                    eb.vel = Vec2::new(eb.vel.x * c - eb.vel.y * s, eb.vel.x * s + eb.vel.y * c);
                }
            }
            TAG_OCHRE_WAVE => {
                // Sinusoidal ochre-yellow dream ribbon sway
                if eb.age >= 10 && eb.age < 150 {
                    let sway = eb.spin * ((eb.age as f32 * 0.075).cos());
                    let c = sway.cos();
                    let s = sway.sin();
                    eb.vel = Vec2::new(eb.vel.x * c - eb.vel.y * s, eb.vel.x * s + eb.vel.y * c);
                }
            }
            TAG_DREAM_CATCHER => {
                // Crisp straight geometric web beams (constant velocity)
            }
            TAG_LUNATIC_DREAM => {
                // Cycloidal curving dream ribbons that uncurl smoothly after 72 frames!
                if eb.age >= 8 && eb.age < 78 && eb.spin != 0.0 {
                    let turn = eb.spin * (1.0 - (eb.age as f32 / 95.0));
                    let c = turn.cos();
                    let s = turn.sin();
                    eb.vel = Vec2::new(eb.vel.x * c - eb.vel.y * s, eb.vel.x * s + eb.vel.y * c);
                }
            }
            _ => {}
        }
    }
}
