pub mod s01_dual_world;

use crate::engine::{shapes::DanmakuAssets, Boss, EnemyBullet, Player, PlayerBullet, PracticeState, BombOrb};
use bevy::prelude::*;

#[derive(Clone, Copy)]
pub struct SpellMeta {
    pub id: u32,
    pub base_hp: f32,
    pub time_limit: f32,
    pub base_bonus: u64,
}

pub fn spell_meta(spell_id: u32) -> SpellMeta {
    match spell_id {
        1 | _ => SpellMeta {
            id: 1,
            base_hp: 4600.0,
            time_limit: 52.0,
            base_bonus: 1_000_000,
        },
    }
}

pub fn update_active_spell(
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
    match state.spell_id {
        1 | _ => s01_dual_world::step(commands, state, assets, player_pos, boss_pos, e_bullets),
    }
}
