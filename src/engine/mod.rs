pub mod shapes;

use crate::bridge::{
    self, HudSnapshot, UiCommand, SFX_BOMB, SFX_CAPTURE, SFX_GRAZE, SFX_HIT, SFX_MISS, SFX_SHOT,
    SFX_SPELL_START,
};
use crate::engine::shapes::DanmakuAssets;
use crate::spells;
use bevy::prelude::*;
use std::f32::consts::TAU;

pub const HALF_W: f32 = 240.0;
pub const HALF_H: f32 = 320.0;
pub const DT: f32 = 1.0 / 60.0;
const DEATHBOMB_FRAMES: u32 = 13; // ~0.21s grace window

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    Normal = 0,
    Hard = 1,
    Lunatic = 2,
}

impl Difficulty {
    pub fn from_u32(v: u32) -> Self {
        match v {
            0 => Self::Normal,
            1 => Self::Hard,
            _ => Self::Lunatic,
        }
    }

    pub fn bullet_speed(self) -> f32 {
        match self {
            Self::Normal => 0.96,
            Self::Hard => 1.24,
            Self::Lunatic => 1.48,
        }
    }

    pub fn density(self) -> f32 {
        match self {
            Self::Normal => 0.82,
            Self::Hard => 1.08,
            Self::Lunatic => 1.42,
        }
    }

    pub fn hp_scale(self) -> f32 {
        match self {
            Self::Normal => 0.88,
            Self::Hard => 1.0,
            Self::Lunatic => 1.15,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunStatus {
    Playing = 0,
    Captured = 1,
    Failed = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BulletKind {
    KnifeBlue,
    KnifeGreen,
    KnifeRed,
    FireballRed,
    OrbBlue,
    OrbRed,
    OrbOrange,
    OrbYellow,
    OrbGreen,
    OrbViolet,
    OrbCyan,
    OrbFrost,
    StarGold,
    StarBlue,
    StarGreen,
    StarRed,
    StarCyan,
    StarViolet,
    ButterflyBlue,
    ButterflyPurple,
    ButterflyRed,
    BigOrbRed,
    BigOrbViolet,
    BigOrbEmerald,
    RiceBlue,
    RiceWhite,
    RiceRed,
    RiceCyan,
    RiceGreen,
    RiceGold,
    BeanRed,
    PhoenixCore,
    PelletRed,
    PelletCyan,
    PillRed,
    PillBlue,
    ScaleBlue,
    ScaleGreen,
    ScaleGold,
    ScaleOrange,
    ScaleMagenta,
    ScaleRed,
    CardRed,
    CardGold,
    CardWhite,
    CardViolet,
    RoseBlue,
    RoseRed,
    WhiteCapsule,
}

impl BulletKind {
    pub fn mesh(self, assets: &DanmakuAssets) -> Handle<Mesh> {
        match self {
            Self::KnifeBlue => assets.knife_blue.clone(),
            Self::KnifeGreen => assets.knife_green.clone(),
            Self::KnifeRed => assets.knife_red.clone(),
            Self::FireballRed => assets.fireball_red.clone(),
            Self::OrbBlue => assets.orb_blue.clone(),
            Self::OrbRed => assets.orb_red.clone(),
            Self::OrbOrange => assets.orb_orange.clone(),
            Self::OrbYellow => assets.orb_yellow.clone(),
            Self::OrbGreen => assets.orb_green.clone(),
            Self::OrbViolet => assets.orb_violet.clone(),
            Self::OrbCyan => assets.orb_cyan.clone(),
            Self::OrbFrost => assets.orb_frost.clone(),
            Self::StarGold => assets.star_gold.clone(),
            Self::StarBlue => assets.star_blue.clone(),
            Self::StarGreen => assets.star_green.clone(),
            Self::StarRed => assets.star_red.clone(),
            Self::StarCyan => assets.star_cyan.clone(),
            Self::StarViolet => assets.star_violet.clone(),
            Self::ButterflyBlue => assets.butterfly_blue.clone(),
            Self::ButterflyPurple => assets.butterfly_purple.clone(),
            Self::ButterflyRed => assets.butterfly_red.clone(),
            Self::BigOrbRed => assets.big_orb_red.clone(),
            Self::BigOrbViolet => assets.big_orb_violet.clone(),
            Self::BigOrbEmerald => assets.big_orb_emerald.clone(),
            Self::RiceBlue => assets.rice_blue.clone(),
            Self::RiceWhite => assets.rice_white.clone(),
            Self::RiceRed => assets.rice_red.clone(),
            Self::RiceCyan => assets.rice_cyan.clone(),
            Self::RiceGreen => assets.rice_green.clone(),
            Self::RiceGold => assets.rice_gold.clone(),
            Self::BeanRed => assets.bean_red.clone(),
            Self::PhoenixCore => assets.phoenix_core.clone(),
            Self::PelletRed => assets.pellet_red.clone(),
            Self::PelletCyan => assets.pellet_cyan.clone(),
            Self::PillRed => assets.pill_red.clone(),
            Self::PillBlue => assets.pill_blue.clone(),
            Self::ScaleBlue => assets.scale_blue.clone(),
            Self::ScaleGreen => assets.scale_green.clone(),
            Self::ScaleGold => assets.scale_gold.clone(),
            Self::ScaleOrange => assets.scale_orange.clone(),
            Self::ScaleMagenta => assets.scale_magenta.clone(),
            Self::ScaleRed => assets.scale_red.clone(),
            Self::CardRed => assets.card_red.clone(),
            Self::CardGold => assets.card_gold.clone(),
            Self::CardWhite => assets.card_white.clone(),
            Self::CardViolet => assets.card_violet.clone(),
            Self::RoseBlue => assets.rose_blue.clone(),
            Self::RoseRed => assets.rose_red.clone(),
            Self::WhiteCapsule => assets.white_capsule.clone(),
        }
    }

    pub fn directional(self) -> bool {
        matches!(
            self,
            Self::KnifeBlue
                | Self::KnifeGreen
                | Self::KnifeRed
                | Self::ButterflyBlue
                | Self::ButterflyPurple
                | Self::ButterflyRed
                | Self::RiceBlue
                | Self::RiceWhite
                | Self::RiceRed
                | Self::RiceCyan
                | Self::RiceGreen
                | Self::RiceGold
                | Self::BeanRed
                | Self::PillRed
                | Self::PillBlue
                | Self::ScaleBlue
                | Self::ScaleGreen
                | Self::ScaleGold
                | Self::ScaleOrange
                | Self::ScaleMagenta
                | Self::ScaleRed
                | Self::CardRed
                | Self::CardGold
                | Self::CardWhite
                | Self::CardViolet
        )
    }

    pub fn hitbox_radius(self) -> f32 {
        match self {
            Self::KnifeBlue | Self::KnifeGreen | Self::KnifeRed => 3.1,
            Self::FireballRed => 4.2,
            Self::OrbBlue
            | Self::OrbRed
            | Self::OrbOrange
            | Self::OrbYellow
            | Self::OrbGreen
            | Self::OrbViolet
            | Self::OrbFrost => 3.3,
            Self::OrbCyan => 3.8,
            Self::StarGold
            | Self::StarBlue
            | Self::StarGreen
            | Self::StarRed
            | Self::StarCyan
            | Self::StarViolet => 3.4,
            Self::ButterflyBlue | Self::ButterflyPurple | Self::ButterflyRed => 3.3,
            Self::BigOrbRed | Self::BigOrbViolet | Self::BigOrbEmerald => 10.5,
            Self::RoseBlue | Self::RoseRed => 11.5,
            Self::WhiteCapsule => 19.0,
            Self::PhoenixCore => 5.4,
            Self::BeanRed => 3.4,
            Self::RiceBlue
            | Self::RiceWhite
            | Self::RiceRed
            | Self::RiceCyan
            | Self::RiceGreen
            | Self::RiceGold
            | Self::PelletRed
            | Self::PelletCyan => 2.8,
            Self::PillRed
            | Self::PillBlue
            | Self::ScaleBlue
            | Self::ScaleGreen
            | Self::ScaleGold
            | Self::ScaleOrange
            | Self::ScaleMagenta
            | Self::ScaleRed
            | Self::CardRed
            | Self::CardGold
            | Self::CardWhite
            | Self::CardViolet => 3.0,
        }
    }
}

/// Deterministic xorshift64* PRNG for consistent replays and fair bullet spreads.
#[derive(Clone, Copy, Debug)]
pub struct Rng64(pub u64);

impl Rng64 {
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u32 << 24) as f32)
    }

    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next_f32()
    }
}

#[derive(Resource)]
pub struct PracticeState {
    pub spell_id: u32,
    pub difficulty: Difficulty,
    pub status: RunStatus,
    pub paused: bool,
    pub autofire: bool,
    pub frame: u32,
    pub timer: f32,
    pub max_time: f32,
    pub boss_hp: f32,
    pub boss_max_hp: f32,
    pub is_survival: bool,
    pub graze: u32,
    pub score: u64,
    pub bonus: u64,
    pub bonus_failed: bool,
    pub lives: i32,
    pub bombs: i32,
    pub invuln: u32,
    pub deathbomb_timer: u32,
    pub shot_cd: u32,
    pub focus: bool,
    pub pointer_active: bool,
    pub pointer_pos: Vec2,
    pub time_frozen: bool,
    pub rewind_active: bool,
    pub clock_angle_min: f32,
    pub clock_angle_hour: f32,
    pub overlay_tint: Color,
    pub screen_shake: f32,
    pub sfx_mask: u32,
    pub bomb_queued: bool,
    pub rng: Rng64,
    pub spell_phase_age: u32,
    pub cycle_idx: u32,
    pub boss_target: Vec2,
    pub gravity_pull: f32,
    pub core_hazard_r: f32,
    pub spark_aim: f32,
    pub needs_reset: bool,
}

impl Default for PracticeState {
    fn default() -> Self {
        Self {
            spell_id: 16,
            difficulty: Difficulty::Hard,
            status: RunStatus::Playing,
            paused: false,
            autofire: true,
            frame: 0,
            timer: 62.0,
            max_time: 62.0,
            boss_hp: 6000.0,
            boss_max_hp: 6000.0,
            is_survival: false,
            graze: 0,
            score: 0,
            bonus: 1_000_000,
            bonus_failed: false,
            lives: 0, // Pure single spell card practice (1 life, 1 bomb for practice recovery, no-miss no-bomb = CAPTURE!)
            bombs: 1,
            invuln: 45,
            deathbomb_timer: 0,
            shot_cd: 0,
            focus: false,
            pointer_active: false,
            pointer_pos: Vec2::new(0.0, -220.0),
            time_frozen: false,
            rewind_active: false,
            clock_angle_min: 0.0,
            clock_angle_hour: 0.4,
            overlay_tint: Color::srgba(0.0, 0.0, 0.0, 0.0),
            screen_shake: 0.0,
            sfx_mask: 0,
            bomb_queued: false,
            rng: Rng64(0x2026_1217_CAFE_BABE),
            spell_phase_age: 0,
            cycle_idx: 0,
            boss_target: Vec2::new(0.0, 165.0),
            gravity_pull: 0.0,
            core_hazard_r: 0.0,
            spark_aim: -std::f32::consts::FRAC_PI_2,
            needs_reset: true,
        }
    }
}

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct PlayerHitbox;

#[derive(Component)]
pub struct FocusRing;

#[derive(Component)]
pub struct Boss;

#[derive(Component)]
pub struct BossHexagram;

#[derive(Component)]
pub struct BossVortex;

#[derive(Component)]
pub struct ClockDial;

#[derive(Component)]
pub struct ClockHandHour;

#[derive(Component)]
pub struct ClockHandMin;

#[derive(Component)]
pub struct ScreenOverlay;

#[derive(Component)]
pub struct PlayerBullet {
    pub vel: Vec2,
    pub dmg: f32,
    pub homing: bool,
}

#[derive(Component)]
pub struct EnemyBullet {
    pub kind: BulletKind,
    pub vel: Vec2,
    pub stored_vel: Vec2,
    pub angle: f32,
    pub target_angle: f32,
    pub hitbox_r: f32,
    pub grazed: bool,
    pub age: u32,
    pub tag: u8, // Spell-specific behavior tag (e.g., 1 = fireball -> green knife, 2 = blue stream, 3 = red aimed)
    pub frozen: bool,
    pub intangible: bool,
    pub rewound: bool,
    pub rewind_vel: Vec2,
}

#[derive(Component)]
pub struct BombOrb {
    pub angle: f32,
    pub dist: f32,
    pub age: u32,
    pub max_age: u32,
}

#[derive(Component)]
pub struct Shockwave {
    pub age: u32,
    pub dur: u32,
    pub max_r: f32,
}

#[derive(Component)]
pub struct Particle {
    pub vel: Vec2,
    pub age: u32,
    pub dur: u32,
}

#[derive(Component)]
pub struct Familiar {
    pub base_angle: f32,
    pub radius: f32,
    #[allow(dead_code)]
    pub is_cyan: bool,
}

#[derive(Component)]
pub struct LaserBeam {
    pub origin: Vec2,
    pub angle: f32,
    pub sweep_vel: f32,
    pub sweep_dur: u32,
    pub length: f32,
    pub half_width: f32,
    pub age: u32,
    pub telegraph_dur: u32,
    pub active_dur: u32,
    pub fade_dur: u32,
    pub graze_cd: u32,
}

#[derive(Component)]
pub struct MainCamera;

pub fn spawn_scene_entities(mut commands: Commands, assets: Res<DanmakuAssets>) {
    // Background clockface & sweeping hands (EoSD Stage 5 homage)
    commands.spawn((
        ClockDial,
        Mesh2d(assets.clockface.clone()),
        MeshMaterial2d(assets.mat_tint_clock.clone()),
        Transform::from_xyz(0.0, 40.0, -20.0),
    ));
    commands.spawn((
        ClockHandHour,
        Mesh2d(assets.clock_hand_hour.clone()),
        MeshMaterial2d(assets.mat_white.clone()),
        Transform::from_xyz(0.0, 40.0, -18.0),
    ));
    commands.spawn((
        ClockHandMin,
        Mesh2d(assets.clock_hand_min.clone()),
        MeshMaterial2d(assets.mat_white.clone()),
        Transform::from_xyz(0.0, 40.0, -17.0),
    ));

    // Fullscreen time-stop / flash tint overlay
    commands.spawn((
        ScreenOverlay,
        Mesh2d(assets.fullscreen_quad.clone()),
        MeshMaterial2d(assets.mat_tint_freeze.clone()),
        Transform::from_xyz(0.0, 0.0, 35.0),
    ));

    // Boss, Hexagram magic circle, and Eternal Meek violet vortex
    commands.spawn((
        Boss,
        Mesh2d(assets.boss_sakuya.clone()),
        MeshMaterial2d(assets.mat_white.clone()),
        Transform::from_xyz(0.0, 165.0, 6.0),
    ));
    commands.spawn((
        BossHexagram,
        Mesh2d(assets.boss_hexagram.clone()),
        MeshMaterial2d(assets.mat_white.clone()),
        Transform::from_xyz(0.0, 165.0, 4.0),
    ));
    commands.spawn((
        BossVortex,
        Mesh2d(assets.boss_vortex_violet.clone()),
        MeshMaterial2d(assets.mat_white.clone()),
        Transform::from_xyz(0.0, 165.0, 7.0).with_scale(Vec3::ZERO),
    ));

    // Player, Focus ring, and glowing true hitbox
    commands.spawn((
        Player,
        Mesh2d(assets.player_body.clone()),
        MeshMaterial2d(assets.mat_white.clone()),
        Transform::from_xyz(0.0, -220.0, 10.0),
    ));
    commands.spawn((
        FocusRing,
        Mesh2d(assets.player_focus_ring.clone()),
        MeshMaterial2d(assets.mat_white.clone()),
        Transform::from_xyz(0.0, -220.0, 9.0).with_scale(Vec3::ZERO),
    ));
    commands.spawn((
        PlayerHitbox,
        Mesh2d(assets.player_hitbox.clone()),
        MeshMaterial2d(assets.mat_white.clone()),
        Transform::from_xyz(0.0, -220.0, 22.0),
    ));
}

pub fn spawn_shockwave(commands: &mut Commands, assets: &DanmakuAssets, pos: Vec2, max_r: f32, dur: u32) {
    commands.spawn((
        Shockwave { age: 0, dur, max_r },
        Mesh2d(assets.shockwave_ring.clone()),
        MeshMaterial2d(assets.mat_white.clone()),
        Transform::from_xyz(pos.x, pos.y, 18.0).with_scale(Vec3::splat(2.0)),
    ));
}

pub fn spawn_particles(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    rng: &mut Rng64,
    pos: Vec2,
    count: usize,
    speed: f32,
    dur: u32,
) {
    for _ in 0..count {
        let a = rng.range(0.0, TAU);
        let spd = rng.range(speed * 0.3, speed);
        commands.spawn((
            Particle {
                vel: Vec2::new(a.cos() * spd, a.sin() * spd),
                age: 0,
                dur,
            },
            Mesh2d(assets.particle_dot.clone()),
            MeshMaterial2d(assets.mat_white.clone()),
            Transform::from_xyz(pos.x, pos.y, 19.0),
        ));
    }
}

pub fn spawn_laser(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    origin: Vec2,
    angle: f32,
    sweep_vel: f32,
    sweep_dur: u32,
    length: f32,
    half_width: f32,
    telegraph_dur: u32,
    active_dur: u32,
    fade_dur: u32,
    is_cyan: bool,
) {
    let mesh = if is_cyan {
        assets.laser_cyan.clone()
    } else {
        assets.laser_magenta.clone()
    };
    commands.spawn((
        LaserBeam {
            origin,
            angle,
            sweep_vel,
            sweep_dur,
            length,
            half_width,
            age: 0,
            telegraph_dur,
            active_dur,
            fade_dur,
            graze_cd: 0,
        },
        Mesh2d(mesh),
        MeshMaterial2d(assets.mat_white.clone()),
        Transform::from_xyz(origin.x, origin.y, 13.0)
            .with_rotation(Quat::from_rotation_z(angle))
            .with_scale(Vec3::new(length, 1.8, 1.0)),
    ));
}

pub fn spawn_spark_laser(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    origin: Vec2,
    angle: f32,
    sweep_vel: f32,
    sweep_dur: u32,
    length: f32,
    half_width: f32,
    telegraph_dur: u32,
    active_dur: u32,
    fade_dur: u32,
) {
    commands.spawn((
        LaserBeam {
            origin,
            angle,
            sweep_vel,
            sweep_dur,
            length,
            half_width,
            age: 0,
            telegraph_dur,
            active_dur,
            fade_dur,
            graze_cd: 0,
        },
        Mesh2d(assets.laser_spark.clone()),
        MeshMaterial2d(assets.mat_white.clone()),
        Transform::from_xyz(origin.x, origin.y, 13.0)
            .with_rotation(Quat::from_rotation_z(angle))
            .with_scale(Vec3::new(length, 2.2, 1.0)),
    ));
}

pub fn spawn_split_bullet(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    kind: BulletKind,
    pos: Vec2,
    init_vel: Vec2,
    final_vel: Vec2,
    tag: u8,
) {
    let angle = init_vel.y.atan2(init_vel.x);
    let rot = if kind.directional() {
        Quat::from_rotation_z(angle)
    } else {
        Quat::IDENTITY
    };
    let z = if kind == BulletKind::BigOrbRed { 14.0 } else { 15.0 };
    commands.spawn((
        EnemyBullet {
            kind,
            vel: init_vel,
            stored_vel: init_vel,
            angle,
            target_angle: final_vel.y.atan2(final_vel.x),
            hitbox_r: kind.hitbox_radius(),
            grazed: false,
            age: 0,
            tag,
            frozen: false,
            intangible: false,
            rewound: false,
            rewind_vel: final_vel,
        },
        Mesh2d(kind.mesh(assets)),
        MeshMaterial2d(assets.mat_white.clone()),
        Transform::from_xyz(pos.x, pos.y, z).with_rotation(rot),
    ));
}

pub fn spawn_staged_bullet(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    kind: BulletKind,
    pos: Vec2,
    slide_vel: Vec2,
    final_vel: Vec2,
    tag: u8,
) {
    let angle = slide_vel.y.atan2(slide_vel.x);
    let rot = if kind.directional() {
        Quat::from_rotation_z(angle)
    } else {
        Quat::IDENTITY
    };
    commands.spawn((
        EnemyBullet {
            kind,
            vel: Vec2::ZERO,
            stored_vel: slide_vel,
            angle,
            target_angle: final_vel.y.atan2(final_vel.x),
            hitbox_r: kind.hitbox_radius(),
            grazed: false,
            age: 0,
            tag,
            frozen: false,
            intangible: false,
            rewound: false,
            rewind_vel: final_vel,
        },
        Mesh2d(kind.mesh(assets)),
        MeshMaterial2d(assets.mat_white.clone()),
        Transform::from_xyz(pos.x, pos.y, 15.0).with_rotation(rot),
    ));
}

pub fn spawn_enemy_bullet(
    commands: &mut Commands,
    assets: &DanmakuAssets,
    kind: BulletKind,
    pos: Vec2,
    vel: Vec2,
    tag: u8,
) {
    let angle = vel.y.atan2(vel.x);
    let rot = if kind.directional() {
        Quat::from_rotation_z(angle)
    } else {
        Quat::IDENTITY
    };
    let z = if matches!(
        kind,
        BulletKind::BigOrbRed | BulletKind::BigOrbViolet | BulletKind::BigOrbEmerald
    ) {
        13.8
    } else {
        15.0
    };
    commands.spawn((
        EnemyBullet {
            kind,
            vel,
            stored_vel: vel,
            angle,
            target_angle: angle,
            hitbox_r: kind.hitbox_radius(),
            grazed: false,
            age: 0,
            tag,
            frozen: false,
            intangible: false,
            rewound: false,
            rewind_vel: Vec2::ZERO,
        },
        Mesh2d(kind.mesh(assets)),
        MeshMaterial2d(assets.mat_white.clone()),
        Transform::from_xyz(pos.x, pos.y, z).with_rotation(rot),
    ));
}

pub fn handle_commands_and_hotkeys(
    mut state: ResMut<PracticeState>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    for cmd in bridge::drain_cmds() {
        match cmd {
            UiCommand::SelectSpell {
                spell_id,
                difficulty,
            } => {
                state.spell_id = spell_id;
                state.difficulty = Difficulty::from_u32(difficulty);
                state.needs_reset = true;
            }
            UiCommand::Restart => {
                state.needs_reset = true;
            }
            UiCommand::SetAutoFire(on) => {
                state.autofire = on;
            }
            UiCommand::TogglePause => {
                if state.status == RunStatus::Playing {
                    state.paused = !state.paused;
                }
            }
            UiCommand::TriggerBomb => {
                state.bomb_queued = true;
            }
            UiCommand::SetPointer { active, x, y } => {
                state.pointer_active = active;
                state.pointer_pos = Vec2::new(x, y);
            }
        }
    }

    if keys.just_pressed(KeyCode::KeyR) {
        state.needs_reset = true;
    }
    if keys.just_pressed(KeyCode::KeyP) || keys.just_pressed(KeyCode::Escape) {
        if state.status == RunStatus::Playing {
            state.paused = !state.paused;
        }
    }
    if keys.just_pressed(KeyCode::KeyC) {
        state.autofire = !state.autofire;
    }
    if keys.just_pressed(KeyCode::KeyX) || keys.just_pressed(KeyCode::KeyK) {
        state.bomb_queued = true;
    }
}

pub fn reset_spell_if_needed(
    mut commands: Commands,
    mut state: ResMut<PracticeState>,
    assets: Res<DanmakuAssets>,
    mut player_q: Query<&mut Transform, (With<Player>, Without<Boss>, Without<ClockDial>, Without<ClockHandHour>, Without<ClockHandMin>, Without<BossVortex>)>,
    mut boss_q: Query<(&mut Transform, &mut Mesh2d), (With<Boss>, Without<Player>, Without<ClockDial>, Without<ClockHandHour>, Without<ClockHandMin>, Without<BossVortex>)>,
    mut dial_q: Query<(&mut Transform, &mut Mesh2d), (With<ClockDial>, Without<Player>, Without<Boss>, Without<ClockHandHour>, Without<ClockHandMin>, Without<BossVortex>)>,
    mut hand_h_q: Query<(&mut Transform, &mut Mesh2d), (With<ClockHandHour>, Without<Player>, Without<Boss>, Without<ClockDial>, Without<ClockHandMin>, Without<BossVortex>)>,
    mut hand_m_q: Query<&mut Transform, (With<ClockHandMin>, Without<Player>, Without<Boss>, Without<ClockDial>, Without<ClockHandHour>, Without<BossVortex>)>,
    mut vortex_q: Query<&mut Mesh2d, (With<BossVortex>, Without<Boss>, Without<ClockDial>, Without<ClockHandHour>)>,
    e_bullets: Query<Entity, With<EnemyBullet>>,
    p_bullets: Query<Entity, With<PlayerBullet>>,
    bombs: Query<Entity, With<BombOrb>>,
    waves: Query<Entity, With<Shockwave>>,
    parts: Query<Entity, With<Particle>>,
    lasers: Query<Entity, With<LaserBeam>>,
    familiars: Query<Entity, With<Familiar>>,
) {
    if !state.needs_reset {
        return;
    }
    state.needs_reset = false;

    for e in e_bullets.iter()
        .chain(p_bullets.iter())
        .chain(bombs.iter())
        .chain(waves.iter())
        .chain(parts.iter())
        .chain(lasers.iter())
        .chain(familiars.iter())
    {
        commands.entity(e).despawn();
    }

    let meta = spells::spell_meta(state.spell_id);
    let hp = if meta.is_survival {
        1.0
    } else {
        (meta.base_hp * state.difficulty.hp_scale()).round()
    };

    state.status = RunStatus::Playing;
    state.paused = false;
    state.frame = 0;
    state.timer = meta.time_limit;
    state.max_time = meta.time_limit;
    state.boss_hp = hp;
    state.boss_max_hp = hp;
    state.is_survival = meta.is_survival;
    state.graze = 0;
    state.score = 0;
    state.bonus = meta.base_bonus;
    state.bonus_failed = false;
    state.lives = 0;
    state.bombs = 1;
    state.invuln = 40;
    state.deathbomb_timer = 0;
    state.shot_cd = 0;
    state.time_frozen = false;
    state.rewind_active = false;
    state.clock_angle_min = 0.0;
    state.clock_angle_hour = 0.4;
    state.overlay_tint = Color::srgba(0.75, 0.25, 0.45, 0.35);
    state.screen_shake = 5.0;
    state.rng = Rng64(0x2026_1217_0000_0001 ^ ((state.spell_id as u64) << 16) ^ (state.difficulty as u64));
    state.spell_phase_age = 0;
    state.cycle_idx = 0;
    state.boss_target = if state.spell_id == 6 {
        Vec2::new(0.0, 44.0)
    } else if state.spell_id == 15 {
        Vec2::new(0.0, 28.0)
    } else {
        Vec2::new(0.0, 165.0)
    };
    state.gravity_pull = 0.0;
    state.core_hazard_r = 0.0;
    state.spark_aim = -std::f32::consts::FRAC_PI_2;
    state.sfx_mask = SFX_SPELL_START;
    state.bomb_queued = false;

    if let Ok(mut pt) = player_q.single_mut() {
        pt.translation = Vec3::new(0.0, -220.0, 10.0);
    }
    if let Ok((mut bt, mut bmesh)) = boss_q.single_mut() {
        bt.translation = Vec3::new(state.boss_target.x, state.boss_target.y, 6.0);
        *bmesh = Mesh2d(match state.spell_id {
            70 => assets.boss_tojiko.clone(),
            69 => assets.boss_yoshika.clone(),
            68 => assets.boss_kyouko.clone(),
            67 => assets.boss_ichirin.clone(),
            66 => assets.boss_kogasa.clone(),
            65 => assets.boss_nazrin.clone(),
            64 => assets.boss_parsee.clone(),
            63 => assets.boss_yamame.clone(),
            62 => assets.boss_hina.clone(),
            61 => assets.boss_aki.clone(),
            60 => assets.boss_keine.clone(),
            59 => assets.boss_mystia.clone(),
            58 => assets.boss_wriggle.clone(),
            57 => assets.boss_rumia.clone(),
            56 => assets.boss_prismriver.clone(),
            55 => assets.boss_chen.clone(),
            54 => assets.boss_letty.clone(),
            53 => assets.boss_momoyo.clone(),
            52 => assets.boss_seiga.clone(),
            51 => assets.boss_yuugi.clone(),
            50 => assets.boss_saki.clone(),
            49 => assets.boss_futo.clone(),
            48 => assets.boss_murasa.clone(),
            47 => assets.boss_sagume.clone(),
            46 => assets.boss_nitori.clone(),
            45 => assets.boss_yuuka.clone(),
            44 => assets.boss_shou.clone(),
            43 => assets.boss_doremy.clone(),
            42 => assets.boss_meiling.clone(),
            41 => assets.boss_mamizou.clone(),
            40 => assets.boss_raiko.clone(),
            39 => assets.boss_orin.clone(),
            38 => assets.boss_seija.clone(),
            37 => assets.boss_clownpiece.clone(),
            36 => assets.boss_aya.clone(),
            35 => assets.boss_chimata.clone(),
            34 => assets.boss_shinmyoumaru.clone(),
            33 => assets.boss_keiki.clone(),
            32 => assets.boss_suika.clone(),
            31 => assets.boss_eiki.clone(),
            30 => assets.boss_tenshi.clone(),
            29 => assets.boss_okina.clone(),
            28 => assets.boss_miko.clone(),
            27 => assets.boss_kanako.clone(),
            26 => assets.boss_satori.clone(),
            25 => assets.boss_eirin.clone(),
            24 => assets.boss_ran.clone(),
            23 => assets.boss_youmu.clone(),
            22 => assets.boss_cirno.clone(),
            21 => assets.boss_marisa.clone(),
            20 => assets.boss_reimu.clone(),
            19 => assets.boss_patchouli.clone(),
            18 => assets.boss_alice.clone(),
            17 => assets.boss_kaguya.clone(),
            16 => assets.boss_remilia.clone(),
            15 => assets.boss_yukari.clone(),
            14 => assets.boss_hecatia.clone(),
            13 => assets.boss_nue.clone(),
            12 => assets.boss_suwako.clone(),
            11 => assets.boss_mokou.clone(),
            10 => assets.boss_koishi.clone(),
            9 => assets.boss_flandre.clone(),
            8 => assets.boss_junko.clone(),
            7 => assets.boss_byakuren.clone(),
            6 => assets.boss_utsuho.clone(),
            5 => assets.boss_reisen.clone(),
            4 => assets.boss_sanae.clone(),
            3 => assets.boss_yuyuko.clone(),
            _ => assets.boss_sakuya.clone(),
        });
    }
    if let Ok(mut vmesh) = vortex_q.single_mut() {
        *vmesh = Mesh2d(if state.spell_id == 6 {
            assets.solar_core.clone()
        } else {
            assets.boss_vortex_violet.clone()
        });
    }
    // Backdrop swap: Sakuya (#01/#02) clockface; Reisen (#05), Kaguya (#17), Eirin (#25) & Kanako (#27) Full Moon!
    if let Ok((mut dtf, mut dmesh)) = dial_q.single_mut() {
        if state.spell_id == 5 || state.spell_id == 17 || state.spell_id == 25 || state.spell_id == 27 {
            *dmesh = Mesh2d(assets.lunatic_moon.clone());
            dtf.scale = Vec3::ONE;
        } else if state.spell_id <= 2 {
            *dmesh = Mesh2d(assets.clockface.clone());
            dtf.scale = Vec3::ONE;
        } else {
            dtf.scale = Vec3::ZERO;
        }
    }
    if let Ok((mut htf, mut hmesh)) = hand_h_q.single_mut() {
        if state.spell_id == 6 {
            *hmesh = Mesh2d(assets.radiation_trefoil.clone());
            htf.scale = Vec3::ONE;
        } else if state.spell_id <= 2 {
            *hmesh = Mesh2d(assets.clock_hand_hour.clone());
            htf.scale = Vec3::ONE;
        } else {
            htf.scale = Vec3::ZERO;
        }
    }
    if let Ok(mut mtf) = hand_m_q.single_mut() {
        mtf.scale = Vec3::splat(if state.spell_id <= 2 { 1.0 } else { 0.0 });
    }
    spawn_shockwave(&mut commands, &assets, Vec2::new(0.0, 165.0), 300.0, 32);
}

pub fn fixed_simulation_step(
    mut commands: Commands,
    mut state: ResMut<PracticeState>,
    assets: Res<DanmakuAssets>,
    keys: Res<ButtonInput<KeyCode>>,
    mut player_q: Query<&mut Transform, (With<Player>, Without<Boss>, Without<EnemyBullet>, Without<PlayerBullet>, Without<BombOrb>)>,
    mut boss_q: Query<&mut Transform, (With<Boss>, Without<Player>, Without<EnemyBullet>, Without<PlayerBullet>, Without<BombOrb>)>,
    mut p_bullets: Query<(Entity, &mut Transform, &mut PlayerBullet), (Without<Player>, Without<Boss>, Without<EnemyBullet>, Without<BombOrb>)>,
    mut e_bullets: Query<(Entity, &mut Transform, &mut EnemyBullet, &mut Mesh2d), (Without<Player>, Without<Boss>, Without<PlayerBullet>, Without<BombOrb>)>,
    mut bomb_orbs: Query<(Entity, &mut Transform, &mut BombOrb), (Without<Player>, Without<Boss>, Without<PlayerBullet>, Without<EnemyBullet>)>,
) {
    let bomb_requested = state.bomb_queued;
    state.bomb_queued = false;

    if state.paused || state.status != RunStatus::Playing {
        return;
    }

    state.frame += 1;
    state.spell_phase_age += 1;
    if state.invuln > 0 {
        state.invuln -= 1;
    }
    if state.screen_shake > 0.0 {
        state.screen_shake = (state.screen_shake - 0.55).max(0.0);
    }

    // Fade fullscreen tint gently
    let srgba = state.overlay_tint.to_srgba();
    let target_a = if state.time_frozen {
        0.22
    } else if state.rewind_active {
        0.16
    } else {
        0.0
    };
    let next_a = srgba.alpha + (target_a - srgba.alpha) * 0.14;
    state.overlay_tint = Color::srgba(srgba.red, srgba.green, srgba.blue, next_a);

    let Ok(mut player_tf) = player_q.single_mut() else { return };
    let Ok(mut boss_tf) = boss_q.single_mut() else { return };

    // 1. Trigger Bomb (supports deathbomb grace!)
    if bomb_requested && state.bombs > 0 {
        let was_deathbomb = state.deathbomb_timer > 0;
        state.bombs -= 1;
        state.deathbomb_timer = 0;
        state.invuln = state.invuln.max(175);
        state.bonus_failed = true;
        state.screen_shake = 13.0;
        state.overlay_tint = if was_deathbomb {
            Color::srgba(0.45, 1.0, 0.65, 0.55)
        } else {
            Color::srgba(1.0, 0.85, 0.45, 0.55)
        };
        state.sfx_mask |= SFX_BOMB;

        let ppos = player_tf.translation.truncate();
        spawn_shockwave(&mut commands, &assets, ppos, 360.0, 36);
        for k in 0..6 {
            let ang = (k as f32 / 6.0) * TAU;
            commands.spawn((
                BombOrb {
                    angle: ang,
                    dist: 18.0,
                    age: 0,
                    max_age: 130,
                },
                Mesh2d(assets.star_gold.clone()),
                MeshMaterial2d(assets.mat_white.clone()),
                Transform::from_xyz(ppos.x, ppos.y, 17.0).with_scale(Vec3::splat(2.4)),
            ));
        }
        // Clear all enemy bullets on bomb
        for (ent, tf, _, _) in e_bullets.iter() {
            spawn_particles(&mut commands, &assets, &mut state.rng, tf.translation.truncate(), 2, 75.0, 14);
            commands.entity(ent).despawn();
        }
    }

    // 2. Deathbomb countdown
    if state.deathbomb_timer > 0 {
        state.deathbomb_timer -= 1;
        if state.deathbomb_timer == 0 {
            state.bonus_failed = true;
            let ppos = player_tf.translation.truncate();
            spawn_particles(&mut commands, &assets, &mut state.rng, ppos, 32, 210.0, 36);
            spawn_shockwave(&mut commands, &assets, ppos, 180.0, 26);
            if state.lives <= 0 {
                state.status = RunStatus::Failed;
                return;
            } else {
                state.lives -= 1;
                state.invuln = 160;
                player_tf.translation = Vec3::new(0.0, -220.0, 10.0);
            }
        }
    }

    // 3. Player Movement & Focus
    state.focus = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let mut dir = Vec2::ZERO;
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        dir.x -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        dir.x += 1.0;
    }
    if keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::KeyW) {
        dir.y += 1.0;
    }
    if keys.pressed(KeyCode::ArrowDown) || keys.pressed(KeyCode::KeyS) {
        dir.y -= 1.0;
    }

    if dir != Vec2::ZERO {
        let spd = if state.focus { 134.0 } else { 296.0 };
        let step = dir.normalize() * spd * DT;
        player_tf.translation.x += step.x;
        player_tf.translation.y += step.y;
    } else if state.pointer_active {
        let cur = player_tf.translation.truncate();
        let diff = state.pointer_pos - cur;
        let dist = diff.length();
        if dist > 1.0 {
            let max_step = (if state.focus { 185.0 } else { 420.0 }) * DT;
            let mv = diff / dist * dist.min(max_step);
            player_tf.translation.x += mv.x;
            player_tf.translation.y += mv.y;
        }
    }

    // Radial gravity pull (e.g., #06 Subterranean Sun pulling player toward the solar core!)
    if state.gravity_pull > 0.0 && state.deathbomb_timer == 0 {
        let sun_pos = boss_tf.translation.truncate();
        let cur = player_tf.translation.truncate();
        let to_sun = sun_pos - cur;
        let dist = to_sun.length();
        if dist > 4.0 {
            let pull = (to_sun / dist) * (state.gravity_pull * DT);
            player_tf.translation.x += pull.x;
            player_tf.translation.y += pull.y;
        }
    }

    player_tf.translation.x = player_tf.translation.x.clamp(-HALF_W + 14.0, HALF_W - 14.0);
    player_tf.translation.y = player_tf.translation.y.clamp(-HALF_H + 18.0, HALF_H - 22.0);
    let ppos = player_tf.translation.truncate();

    // 4. Player Shot
    if state.shot_cd > 0 {
        state.shot_cd -= 1;
    }
    let want_shoot = state.autofire
        || keys.pressed(KeyCode::KeyZ)
        || keys.pressed(KeyCode::KeyJ)
        || keys.pressed(KeyCode::Space)
        || state.pointer_active;

    if want_shoot && state.shot_cd == 0 && state.deathbomb_timer == 0 {
        state.shot_cd = 4;
        state.sfx_mask |= SFX_SHOT;
        if state.focus {
            // Focused high-DPS needles (~660 DPS -> ~2x faster spell clear)
            for (ox, oy, vx, dmg) in [
                (-8.0, 14.0, 0.0, 14.5),
                (8.0, 14.0, 0.0, 14.5),
                (-17.0, 8.0, 16.0, 7.5),
                (17.0, 8.0, -16.0, 7.5),
            ] {
                commands.spawn((
                    PlayerBullet {
                        vel: Vec2::new(vx, 900.0),
                        dmg,
                        homing: false,
                    },
                    Mesh2d(assets.player_needle.clone()),
                    MeshMaterial2d(assets.mat_white.clone()),
                    Transform::from_xyz(ppos.x + ox, ppos.y + oy, 11.0),
                ));
            }
        } else {
            // Unfocused wide + homing amulets (~540 DPS)
            for (ox, oy, vx, dmg, homing) in [
                (-9.0, 14.0, -24.0, 10.2, false),
                (9.0, 14.0, 24.0, 10.2, false),
                (-19.0, 6.0, -120.0, 7.8, true),
                (19.0, 6.0, 120.0, 7.8, true),
            ] {
                commands.spawn((
                    PlayerBullet {
                        vel: Vec2::new(vx, 760.0),
                        dmg,
                        homing,
                    },
                    Mesh2d(assets.player_amulet.clone()),
                    MeshMaterial2d(assets.mat_white.clone()),
                    Transform::from_xyz(ppos.x + ox, ppos.y + oy, 11.0),
                ));
            }
        }
    }

    // 5. Boss movement interpolation & Spell Card Timer
    let btarget = state.boss_target;
    boss_tf.translation.x += (btarget.x - boss_tf.translation.x) * 0.08;
    boss_tf.translation.y += (btarget.y - boss_tf.translation.y) * 0.08;
    let bpos = boss_tf.translation.truncate();

    if state.frame > 30 {
        state.timer -= DT;
        if !state.bonus_failed && !state.is_survival {
            let decay = (1_000_000.0 * 0.65 / state.max_time) * DT;
            state.bonus = ((state.bonus as f32) - decay).max(250_000.0) as u64;
        }
        if state.timer <= 0.0 {
            state.timer = 0.0;
            if state.is_survival {
                // Timeout survival card CAPTURED!
                if !state.bonus_failed {
                    state.score += state.bonus;
                }
                state.status = if state.bonus_failed {
                    RunStatus::Failed
                } else {
                    RunStatus::Captured
                };
                state.sfx_mask |= SFX_CAPTURE;
                state.screen_shake = 14.0;
                state.overlay_tint = Color::srgba(1.0, 0.85, 0.95, 0.65);
                spawn_shockwave(&mut commands, &assets, bpos, 380.0, 42);
                spawn_particles(&mut commands, &assets, &mut state.rng, bpos, 42, 230.0, 44);
                for (be, btf, _, _) in e_bullets.iter() {
                    spawn_particles(&mut commands, &assets, &mut state.rng, btf.translation.truncate(), 2, 95.0, 18);
                    commands.entity(be).despawn();
                }
            } else {
                state.status = RunStatus::Failed;
                state.bonus_failed = true;
            }
            return;
        }
    }

    // 6. Active Spell Card Logic (dispatched via spells registry!)
    spells::update_active_spell(
        &mut commands,
        &mut state,
        &assets,
        ppos,
        bpos,
        &mut e_bullets,
    );

    // 7. Update Bomb Orbs
    for (ent, mut tf, mut orb) in bomb_orbs.iter_mut() {
        orb.age += 1;
        orb.angle += 0.1;
        orb.dist += 3.2;
        let opos = ppos + Vec2::new(orb.angle.cos() * orb.dist, orb.angle.sin() * orb.dist);
        tf.translation.x = opos.x;
        tf.translation.y = opos.y;
        tf.rotation = Quat::from_rotation_z(orb.age as f32 * 0.2);

        if opos.distance(bpos) < 115.0 {
            if !state.is_survival {
                state.boss_hp -= 2.4;
            }
            state.score += 30;
        }
        for (be, btf, _, _) in e_bullets.iter() {
            if btf.translation.truncate().distance(opos) < 95.0 {
                commands.entity(be).despawn();
            }
        }
        if orb.age >= orb.max_age {
            commands.entity(ent).despawn();
        }
    }

    // 8. Update Player Bullets & Boss Damage
    for (ent, mut tf, mut pb) in p_bullets.iter_mut() {
        if pb.homing {
            let cur_pos = tf.translation.truncate();
            let desired = (bpos - cur_pos).normalize_or_zero();
            let spd = pb.vel.length();
            let cur_dir = pb.vel.normalize_or_zero();
            let next_dir = (cur_dir + desired * 0.14).normalize_or_zero();
            pb.vel = next_dir * spd;
        }
        tf.translation.x += pb.vel.x * DT;
        tf.translation.y += pb.vel.y * DT;

        let pos = tf.translation.truncate();
        if pos.x.abs() > HALF_W + 24.0 || pos.y.abs() > HALF_H + 24.0 {
            commands.entity(ent).despawn();
            continue;
        }
        if pos.distance(bpos) < state.core_hazard_r.max(28.0) {
            if !state.is_survival {
                state.boss_hp -= pb.dmg;
            }
            state.score += 45;
            state.sfx_mask |= SFX_HIT;
            spawn_particles(&mut commands, &assets, &mut state.rng, pos, 1, 70.0, 10);
            commands.entity(ent).despawn();
        }
    }

    // 9. Check Spell Card Capture! (non-survival cards)
    if !state.is_survival && state.boss_hp <= 0.0 {
        state.boss_hp = 0.0;
        if !state.bonus_failed {
            state.score += state.bonus;
        }
        state.status = if state.bonus_failed {
            RunStatus::Failed
        } else {
            RunStatus::Captured
        };
        state.time_frozen = false;
        state.rewind_active = false;
        state.sfx_mask |= SFX_CAPTURE;
        state.screen_shake = 14.0;
        state.overlay_tint = Color::srgba(1.0, 0.92, 0.65, 0.65);
        spawn_shockwave(&mut commands, &assets, bpos, 380.0, 42);
        spawn_particles(&mut commands, &assets, &mut state.rng, bpos, 42, 230.0, 44);
        for (be, btf, _, _) in e_bullets.iter() {
            spawn_particles(&mut commands, &assets, &mut state.rng, btf.translation.truncate(), 2, 95.0, 18);
            commands.entity(be).despawn();
        }
        return;
    }

    // 10. Update Enemy Bullets, Collision & Graze
    let player_hit_r = 2.5_f32;
    let player_graze_r = 22.0_f32;

    for (ent, mut tf, mut eb, _) in e_bullets.iter_mut() {
        eb.age += 1;
        if !eb.frozen {
            tf.translation.x += eb.vel.x * DT;
            tf.translation.y += eb.vel.y * DT;
            if eb.kind.directional() {
                if eb.vel.length_squared() > 1e-4 {
                    eb.angle = eb.vel.y.atan2(eb.vel.x);
                    tf.rotation = Quat::from_rotation_z(eb.angle);
                }
            } else {
                tf.rotation = Quat::from_rotation_z(eb.age as f32 * 0.08);
            }
        } else if eb.kind.directional() {
            // Smooth visual rotation telegraph during Time-Stop!
            let mut diff = eb.target_angle - eb.angle;
            while diff > std::f32::consts::PI {
                diff -= TAU;
            }
            while diff < -std::f32::consts::PI {
                diff += TAU;
            }
            eb.angle += diff * 0.22;
            tf.rotation = Quat::from_rotation_z(eb.angle);
        }

        let pos = tf.translation.truncate();
        let margin = if eb.tag == 80 {
            145.0
        } else if (90..=103).contains(&eb.tag) {
            72.0
        } else if (110..=127).contains(&eb.tag) {
            54.0
        } else if (130..=134).contains(&eb.tag) {
            52.0
        } else if (135..=139).contains(&eb.tag) {
            105.0
        } else if (140..=149).contains(&eb.tag) {
            56.0
        } else if eb.tag == 150 {
            165.0
        } else if eb.tag == 160 {
            68.0
        } else if (161..=170).contains(&eb.tag) {
            96.0
        } else if (170..=177).contains(&eb.tag) {
            125.0
        } else if (180..=185).contains(&eb.tag) {
            85.0
        } else if (190..=195).contains(&eb.tag) {
            90.0
        } else if (196..=199).contains(&eb.tag) {
            96.0
        } else if (200..=206).contains(&eb.tag) {
            92.0
        } else if (210..=249).contains(&eb.tag) {
            88.0
        } else if (250..=255).contains(&eb.tag) {
            88.0
        } else {
            40.0
        };
        if pos.x.abs() > HALF_W + margin || pos.y.abs() > HALF_H + margin {
            commands.entity(ent).despawn();
            continue;
        }

        if eb.intangible {
            continue;
        }

        let dist_sq = pos.distance_squared(ppos);
        let hit_r = eb.hitbox_r + player_hit_r;
        if dist_sq < hit_r * hit_r && state.invuln == 0 && state.deathbomb_timer == 0 {
            state.deathbomb_timer = DEATHBOMB_FRAMES;
            state.screen_shake = 9.0;
            state.overlay_tint = Color::srgba(1.0, 0.22, 0.35, 0.45);
            state.sfx_mask |= SFX_MISS;
            spawn_shockwave(&mut commands, &assets, ppos, 110.0, 18);
            commands.entity(ent).despawn();
            continue;
        }

        if !eb.grazed && state.deathbomb_timer == 0 {
            let gr = eb.hitbox_r + player_graze_r;
            if dist_sq < gr * gr {
                eb.grazed = true;
                state.graze += 1;
                state.score += 600;
                state.sfx_mask |= SFX_GRAZE;
                spawn_particles(&mut commands, &assets, &mut state.rng, (ppos + pos) * 0.5, 3, 115.0, 14);
            }
        }
    }

    // Central Solar Core lethal hazard collision (Subterranean Sun #06)
    if state.core_hazard_r > 0.0 && state.invuln == 0 && state.deathbomb_timer == 0 {
        let core_r = state.core_hazard_r + player_hit_r;
        if ppos.distance_squared(bpos) < core_r * core_r {
            state.deathbomb_timer = DEATHBOMB_FRAMES;
            state.screen_shake = 10.0;
            state.overlay_tint = Color::srgba(1.0, 0.32, 0.18, 0.50);
            state.sfx_mask |= SFX_MISS;
            spawn_shockwave(&mut commands, &assets, ppos, 120.0, 20);
        }
    }
}

pub fn sync_visuals_and_bridge(
    mut commands: Commands,
    mut state: ResMut<PracticeState>,
    assets: Res<DanmakuAssets>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    player_q: Query<&Transform, (With<Player>, Without<PlayerHitbox>, Without<FocusRing>, Without<Boss>, Without<BossHexagram>, Without<BossVortex>, Without<ClockHandHour>, Without<ClockHandMin>, Without<MainCamera>)>,
    mut hitbox_q: Query<&mut Transform, (With<PlayerHitbox>, Without<Player>, Without<FocusRing>, Without<Boss>, Without<BossHexagram>, Without<BossVortex>, Without<ClockHandHour>, Without<ClockHandMin>, Without<MainCamera>)>,
    mut focus_q: Query<&mut Transform, (With<FocusRing>, Without<Player>, Without<PlayerHitbox>, Without<Boss>, Without<BossHexagram>, Without<BossVortex>, Without<ClockHandHour>, Without<ClockHandMin>, Without<MainCamera>)>,
    boss_q: Query<&Transform, (With<Boss>, Without<Player>, Without<PlayerHitbox>, Without<FocusRing>, Without<BossHexagram>, Without<BossVortex>, Without<ClockHandHour>, Without<ClockHandMin>, Without<MainCamera>)>,
    mut hex_q: Query<&mut Transform, (With<BossHexagram>, Without<Player>, Without<PlayerHitbox>, Without<FocusRing>, Without<Boss>, Without<BossVortex>, Without<ClockHandHour>, Without<ClockHandMin>, Without<MainCamera>)>,
    mut vortex_q: Query<&mut Transform, (With<BossVortex>, Without<Player>, Without<PlayerHitbox>, Without<FocusRing>, Without<Boss>, Without<BossHexagram>, Without<ClockHandHour>, Without<ClockHandMin>, Without<MainCamera>)>,
    mut hand_h_q: Query<&mut Transform, (With<ClockHandHour>, Without<Player>, Without<PlayerHitbox>, Without<FocusRing>, Without<Boss>, Without<BossHexagram>, Without<BossVortex>, Without<ClockHandMin>, Without<MainCamera>)>,
    mut hand_m_q: Query<&mut Transform, (With<ClockHandMin>, Without<Player>, Without<PlayerHitbox>, Without<FocusRing>, Without<Boss>, Without<BossHexagram>, Without<BossVortex>, Without<ClockHandHour>, Without<MainCamera>)>,
    mut cam_q: Query<&mut Transform, (With<MainCamera>, Without<Player>, Without<PlayerHitbox>, Without<FocusRing>, Without<Boss>, Without<BossHexagram>, Without<BossVortex>, Without<ClockHandHour>, Without<ClockHandMin>)>,
    mut waves: Query<(Entity, &mut Transform, &mut Shockwave), (Without<MainCamera>, Without<Particle>, Without<Player>, Without<PlayerHitbox>, Without<FocusRing>, Without<Boss>, Without<BossHexagram>, Without<BossVortex>, Without<ClockHandHour>, Without<ClockHandMin>)>,
    mut parts: Query<(Entity, &mut Transform, &mut Particle), (Without<MainCamera>, Without<Shockwave>, Without<Player>, Without<PlayerHitbox>, Without<FocusRing>, Without<Boss>, Without<BossHexagram>, Without<BossVortex>, Without<ClockHandHour>, Without<ClockHandMin>)>,
    e_bullets: Query<Entity, With<EnemyBullet>>,
) {
    if let Ok(pt) = player_q.single() {
        if let Ok(mut ht) = hitbox_q.single_mut() {
            ht.translation.x = pt.translation.x;
            ht.translation.y = pt.translation.y;
            let s = if state.focus { 1.0 } else { 0.58 };
            ht.scale = Vec3::splat(s);
        }
        if let Ok(mut ft) = focus_q.single_mut() {
            ft.translation.x = pt.translation.x;
            ft.translation.y = pt.translation.y;
            let target_s = if state.focus { 1.0 } else { 0.0 };
            let cur = ft.scale.x;
            ft.scale = Vec3::splat(cur + (target_s - cur) * 0.24);
            ft.rotation = Quat::from_rotation_z(state.frame as f32 * 0.045);
        }
    }

    if let Ok(bt) = boss_q.single() {
        if let Ok(mut hxt) = hex_q.single_mut() {
            hxt.translation.x = bt.translation.x;
            hxt.translation.y = bt.translation.y;
            let spin = if state.time_frozen { 0.0 } else { state.frame as f32 * 0.02 };
            hxt.rotation = Quat::from_rotation_z(spin);
            let base = if state.spell_id == 3 || state.spell_id == 15 {
                1.48
            } else if (16..=26).contains(&state.spell_id) {
                1.36
            } else if state.spell_id == 4 {
                1.18
            } else if state.spell_id == 2 {
                0.72
            } else {
                1.0
            };
            let pulse = base + (state.frame as f32 * 0.06).sin() * 0.04;
            hxt.scale = Vec3::splat(pulse);
        }
        if let Ok(mut vt) = vortex_q.single_mut() {
            vt.translation.x = bt.translation.x;
            vt.translation.y = bt.translation.y;
            let target_s = if state.spell_id == 6 {
                let s = (state.core_hazard_r / 48.0).max(0.01);
                s * (1.0 + (state.frame as f32 * 0.16).sin() * 0.03)
            } else if state.spell_id == 2 {
                if state.rewind_active { 1.24 } else { 1.0 + (state.frame as f32 * 0.14).sin() * 0.06 }
            } else if state.spell_id == 15 {
                if state.rewind_active { 1.18 } else { 0.72 + (state.frame as f32 * 0.10).sin() * 0.06 }
            } else {
                0.0
            };
            vt.scale = Vec3::splat(vt.scale.x + (target_s - vt.scale.x) * 0.18);
            vt.rotation = Quat::from_rotation_z(-(state.frame as f32) * 0.12);
        }
    }

    if let Ok(mut hh) = hand_h_q.single_mut() {
        hh.rotation = Quat::from_rotation_z(-state.clock_angle_hour);
    }
    if let Ok(mut hm) = hand_m_q.single_mut() {
        hm.rotation = Quat::from_rotation_z(-state.clock_angle_min);
    }

    // Update overlay & clock tint materials
    if let Some(mut m) = materials.get_mut(&assets.mat_tint_freeze) {
        m.color = state.overlay_tint;
    }
    if let Some(mut m) = materials.get_mut(&assets.mat_tint_clock) {
        m.color = if state.spell_id == 5 {
            if state.time_frozen {
                Color::srgba(1.75, 0.32, 0.44, 1.0)
            } else if state.rewind_active {
                Color::srgba(1.35, 0.55, 1.48, 0.96)
            } else {
                Color::srgba(0.62, 0.44, 0.72, 0.55)
            }
        } else if state.spell_id == 17 {
            Color::srgba(0.56, 0.92, 0.86, 0.42)
        } else if state.time_frozen {
            Color::srgba(0.62, 0.72, 1.05, 1.0)
        } else if state.rewind_active {
            Color::srgba(1.45, 0.92, 0.52, 1.0)
        } else {
            Color::srgba(1.0, 0.92, 0.88, 1.0)
        };
    }

    // Camera screen shake
    if let Ok(mut ct) = cam_q.single_mut() {
        if state.screen_shake > 0.05 {
            let sx = (state.frame as f32 * 1.9).sin() * state.screen_shake;
            let sy = (state.frame as f32 * 2.7).cos() * state.screen_shake;
            ct.translation.x = sx;
            ct.translation.y = sy;
        } else {
            ct.translation.x = 0.0;
            ct.translation.y = 0.0;
        }
    }

    // Animate shockwaves & particles
    for (ent, mut tf, mut sw) in waves.iter_mut() {
        sw.age += 1;
        let t = (sw.age as f32 / sw.dur as f32).clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - t).powi(3);
        tf.scale = Vec3::splat((sw.max_r * ease).max(2.0));
        if sw.age >= sw.dur {
            commands.entity(ent).despawn();
        }
    }
    for (ent, mut tf, mut pt) in parts.iter_mut() {
        pt.age += 1;
        tf.translation.x += pt.vel.x * DT;
        tf.translation.y += pt.vel.y * DT;
        pt.vel *= 0.93;
        let s = (1.0 - pt.age as f32 / pt.dur as f32).max(0.0);
        tf.scale = Vec3::splat(s);
        if pt.age >= pt.dur {
            commands.entity(ent).despawn();
        }
    }

    // Emit HUD snapshot + one-shot SFX mask to JS shell
    let hp_ratio = if state.is_survival {
        (state.timer / state.max_time.max(1.0)).clamp(0.0, 1.0)
    } else if state.boss_max_hp > 0.0 {
        state.boss_hp / state.boss_max_hp
    } else {
        0.0
    };
    let snap = HudSnapshot {
        spell_id: state.spell_id,
        difficulty: state.difficulty as u32,
        hp_ratio,
        timer: state.timer,
        max_time: state.max_time,
        graze: state.graze,
        score: state.score,
        bonus: state.bonus,
        bonus_failed: state.bonus_failed,
        lives: state.lives,
        bombs: state.bombs,
        paused: state.paused,
        status: state.status as u32,
        autofire: state.autofire,
        time_frozen: state.time_frozen,
        rewind_active: state.rewind_active,
        bullet_count: e_bullets.iter().count() as u32,
        sfx_mask: state.sfx_mask,
    };
    bridge::emit_hud_snapshot(&snap);
    state.sfx_mask = 0;
}

pub fn update_lasers_and_familiars(
    mut commands: Commands,
    mut state: ResMut<PracticeState>,
    assets: Res<DanmakuAssets>,
    player_q: Query<&Transform, (With<Player>, Without<Boss>, Without<LaserBeam>, Without<Familiar>)>,
    boss_q: Query<&Transform, (With<Boss>, Without<Player>, Without<LaserBeam>, Without<Familiar>)>,
    mut familiars: Query<(&mut Transform, &Familiar), (Without<Player>, Without<Boss>, Without<LaserBeam>)>,
    mut lasers: Query<(Entity, &mut Transform, &mut LaserBeam), (Without<Player>, Without<Boss>, Without<Familiar>)>,
) {
    if state.paused {
        return;
    }

    if state.status != RunStatus::Playing {
        for (ent, _, _) in lasers.iter() {
            commands.entity(ent).despawn();
        }
        return;
    }

    if let Ok(bt) = boss_q.single() {
        let bpos = bt.translation.truncate();
        for (mut ftf, fam) in familiars.iter_mut() {
            let a = fam.base_angle + state.clock_angle_min;
            ftf.translation.x = bpos.x + a.cos() * fam.radius;
            ftf.translation.y = bpos.y + a.sin() * fam.radius;
            ftf.rotation = Quat::from_rotation_z((state.frame as f32) * 0.08);
        }
    }

    let Ok(pt) = player_q.single() else { return };
    let ppos = pt.translation.truncate();

    for (ent, mut tf, mut laser) in lasers.iter_mut() {
        laser.age += 1;
        if laser.graze_cd > 0 {
            laser.graze_cd -= 1;
        }
        let total = laser.telegraph_dur + laser.active_dur + laser.fade_dur;
        if laser.age >= total {
            commands.entity(ent).despawn();
            continue;
        }

        // Smooth rotating telegraph sweep (e.g. PCB Hangonchou cyan CW / magenta CCW lock-in!)
        if laser.age <= laser.sweep_dur && laser.sweep_vel != 0.0 {
            laser.angle += laser.sweep_vel;
            tf.rotation = Quat::from_rotation_z(laser.angle);
        }

        let width_scale = if laser.age < laser.telegraph_dur {
            // Crisp thin warning line
            1.6 + 0.6 * ((laser.age as f32) * 0.35).sin()
        } else if laser.age < laser.telegraph_dur + laser.active_dur {
            // Snaps open smoothly over first 6 frames
            let open_f = ((laser.age - laser.telegraph_dur) as f32 / 6.0).min(1.0);
            (laser.half_width * 2.0) * (0.25 + 0.75 * open_f)
        } else {
            let fade_t = (laser.age - laser.telegraph_dur - laser.active_dur) as f32
                / (laser.fade_dur.max(1) as f32);
            (laser.half_width * 2.0) * (1.0 - fade_t).max(0.0)
        };
        tf.scale = Vec3::new(laser.length, width_scale.max(0.2), 1.0);

        // Collision & graze only while beam is fully active
        let is_active =
            laser.age >= laser.telegraph_dur + 4 && laser.age < laser.telegraph_dur + laser.active_dur;
        if is_active {
            let dir = Vec2::new(laser.angle.cos(), laser.angle.sin());
            let proj = (ppos - laser.origin).dot(dir).clamp(0.0, laser.length);
            let closest = laser.origin + dir * proj;
            let dist = ppos.distance(closest);

            let lethal_r = laser.half_width * 0.62 + 2.5;
            if dist < lethal_r && state.invuln == 0 && state.deathbomb_timer == 0 {
                state.deathbomb_timer = DEATHBOMB_FRAMES;
                state.screen_shake = 9.0;
                state.overlay_tint = Color::srgba(1.0, 0.22, 0.35, 0.45);
                state.sfx_mask |= SFX_MISS;
                spawn_shockwave(&mut commands, &assets, ppos, 110.0, 18);
            } else if dist < laser.half_width + 20.0 && laser.graze_cd == 0 && state.deathbomb_timer == 0 {
                laser.graze_cd = 6;
                state.graze += 1;
                state.score += 450;
                state.sfx_mask |= SFX_GRAZE;
                spawn_particles(&mut commands, &assets, &mut state.rng, closest, 2, 95.0, 12);
            }
        }
    }
}
