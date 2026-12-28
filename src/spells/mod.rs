pub mod s01_dual_world;
pub mod s02_eternal_meek;
pub mod s03_hangonchou;
pub mod s04_pentagram;
pub mod s05_invisible_moon;
pub mod s06_subterranean_sun;
pub mod s07_devils_recitation;
pub mod s08_purely_bullet_hell;
pub mod s09_starbow_break;
pub mod s10_subterranean_rose;
pub mod s11_fire_bird;
pub mod s12_mishaguji;
pub mod s13_heian_nightmare;
pub mod s14_trinitarian;
pub mod s15_danmaku_barrier;
pub mod s16_scarlet_gensokyo;
pub mod s17_hourai_branch;
pub mod s18_shanghai_hourai;
pub mod s19_seven_luminaries;
pub mod s20_fantasy_nature;
pub mod s21_master_spark;
pub mod s22_perfect_freeze;
pub mod s23_six_realms_slash;
pub mod s24_izuna_gongen;
pub mod s25_astronomical_entombing;
pub mod s26_terrible_souvenir;
pub mod s27_mountain_of_faith;
pub mod s28_divine_spirit_mausoleum;
pub mod s29_hidden_four_seasons;
pub mod s30_scarlet_weather_rhapsody;
pub mod s31_last_judgement;
pub mod s32_million_demons;
pub mod s33_idola_diabolus;
pub mod s34_seven_issun_boshi;
pub mod s35_asylum_of_danmaku;
pub mod s36_peerless_wind_god;
pub mod s37_apollo_hoax;
pub mod s38_reverse_hierarchy;
pub mod s39_needle_mountain;
pub mod s40_pristine_beat;
pub mod s41_ten_transformations;
pub mod s42_rainbow_wind_chime;
pub mod s43_eternal_spring_dream;
pub mod s44_tiger_bishamonten;
pub mod s45_flower_land;
pub mod s46_candid_friend;
pub mod s47_wheel_of_fortune;
pub mod s48_captain_murasa;
pub mod s49_omiwa_legend;
pub mod s50_shoutoku_pegasus;
pub mod s51_three_steps_ooe;
pub mod s52_wicked_hermit_tao;
pub mod s53_dragon_eater;
pub mod s54_crystallized_silver;
pub mod s55_phoenix_spread_wings;
pub mod s56_phantom_ensemble;
pub mod s57_moonlight_demarcation;
pub mod s58_firefly_phenomenon;
pub mod s59_night_sparrow_chorus;
pub mod s60_plain_asia;
pub mod s61_autumn_harvest;
pub mod s62_dark_side_of_fate;
pub mod s63_capture_web;
pub mod s64_green_eyed_jealousy;
pub mod s65_little_dowser;
pub mod s66_forgotten_umbrella;
pub mod s67_sky_splitting_fist;
pub mod s68_mountain_echo;
pub mod s69_poison_nails;
pub mod s70_gagoji_cyclone;

use crate::engine::{shapes::DanmakuAssets, BombOrb, Boss, EnemyBullet, Player, PlayerBullet, PracticeState};
use bevy::prelude::*;

#[derive(Clone, Copy)]
pub struct SpellMeta {
    pub base_hp: f32,
    pub time_limit: f32,
    pub base_bonus: u64,
    pub is_survival: bool,
}

pub fn spell_meta(spell_id: u32) -> SpellMeta {
    match spell_id {
        70 => SpellMeta {
            base_hp: 13000.0,
            time_limit: 104.0,
            base_bonus: 18_800_000,
            is_survival: false,
        },
        69 => SpellMeta {
            base_hp: 12400.0,
            time_limit: 100.0,
            base_bonus: 17_400_000,
            is_survival: false,
        },
        68 => SpellMeta {
            base_hp: 11800.0,
            time_limit: 98.0,
            base_bonus: 16_400_000,
            is_survival: false,
        },
        67 => SpellMeta {
            base_hp: 12600.0,
            time_limit: 102.0,
            base_bonus: 17_800_000,
            is_survival: false,
        },
        66 => SpellMeta {
            base_hp: 12000.0,
            time_limit: 98.0,
            base_bonus: 16_600_000,
            is_survival: false,
        },
        65 => SpellMeta {
            base_hp: 11600.0,
            time_limit: 98.0,
            base_bonus: 16_000_000,
            is_survival: false,
        },
        64 => SpellMeta {
            base_hp: 12200.0,
            time_limit: 100.0,
            base_bonus: 17_200_000,
            is_survival: false,
        },
        63 => SpellMeta {
            base_hp: 11600.0,
            time_limit: 98.0,
            base_bonus: 16_000_000,
            is_survival: false,
        },
        62 => SpellMeta {
            base_hp: 12000.0,
            time_limit: 100.0,
            base_bonus: 16_800_000,
            is_survival: false,
        },
        61 => SpellMeta {
            base_hp: 11800.0,
            time_limit: 98.0,
            base_bonus: 16_200_000,
            is_survival: false,
        },
        60 => SpellMeta {
            base_hp: 12800.0,
            time_limit: 102.0,
            base_bonus: 18_000_000,
            is_survival: false,
        },
        59 => SpellMeta {
            base_hp: 11600.0,
            time_limit: 98.0,
            base_bonus: 15_800_000,
            is_survival: false,
        },
        58 => SpellMeta {
            base_hp: 11200.0,
            time_limit: 96.0,
            base_bonus: 15_400_000,
            is_survival: false,
        },
        57 => SpellMeta {
            base_hp: 11000.0,
            time_limit: 96.0,
            base_bonus: 15_200_000,
            is_survival: false,
        },
        56 => SpellMeta {
            base_hp: 12400.0,
            time_limit: 100.0,
            base_bonus: 16_600_000,
            is_survival: false,
        },
        55 => SpellMeta {
            base_hp: 11400.0,
            time_limit: 96.0,
            base_bonus: 15_600_000,
            is_survival: false,
        },
        54 => SpellMeta {
            base_hp: 11200.0,
            time_limit: 96.0,
            base_bonus: 15_400_000,
            is_survival: false,
        },
        53 => SpellMeta {
            base_hp: 13400.0,
            time_limit: 106.0,
            base_bonus: 18_500_000,
            is_survival: false,
        },
        52 => SpellMeta {
            base_hp: 12400.0,
            time_limit: 100.0,
            base_bonus: 16_400_000,
            is_survival: false,
        },
        51 => SpellMeta {
            base_hp: 12600.0,
            time_limit: 102.0,
            base_bonus: 16_800_000,
            is_survival: false,
        },
        50 => SpellMeta {
            base_hp: 13200.0,
            time_limit: 105.0,
            base_bonus: 20_000_000,
            is_survival: false,
        },
        49 => SpellMeta {
            base_hp: 12400.0,
            time_limit: 100.0,
            base_bonus: 16_000_000,
            is_survival: false,
        },
        48 => SpellMeta {
            base_hp: 12200.0,
            time_limit: 100.0,
            base_bonus: 15_600_000,
            is_survival: false,
        },
        47 => SpellMeta {
            base_hp: 12000.0,
            time_limit: 100.0,
            base_bonus: 15_200_000,
            is_survival: false,
        },
        46 => SpellMeta {
            base_hp: 11800.0,
            time_limit: 98.0,
            base_bonus: 14_800_000,
            is_survival: false,
        },
        45 => SpellMeta {
            base_hp: 12500.0,
            time_limit: 102.0,
            base_bonus: 15_500_000,
            is_survival: false,
        },
        44 => SpellMeta {
            base_hp: 11800.0,
            time_limit: 98.0,
            base_bonus: 14_600_000,
            is_survival: false,
        },
        43 => SpellMeta {
            base_hp: 11600.0,
            time_limit: 98.0,
            base_bonus: 14_200_000,
            is_survival: false,
        },
        42 => SpellMeta {
            base_hp: 11200.0,
            time_limit: 96.0,
            base_bonus: 13_800_000,
            is_survival: false,
        },
        41 => SpellMeta {
            base_hp: 12200.0,
            time_limit: 100.0,
            base_bonus: 14_500_000,
            is_survival: false,
        },
        40 => SpellMeta {
            base_hp: 12400.0,
            time_limit: 102.0,
            base_bonus: 15_000_000,
            is_survival: false,
        },
        39 => SpellMeta {
            base_hp: 11800.0,
            time_limit: 98.0,
            base_bonus: 13_000_000,
            is_survival: false,
        },
        38 => SpellMeta {
            base_hp: 11600.0,
            time_limit: 96.0,
            base_bonus: 12_800_000,
            is_survival: false,
        },
        37 => SpellMeta {
            base_hp: 11400.0,
            time_limit: 96.0,
            base_bonus: 12_500_000,
            is_survival: false,
        },
        36 => SpellMeta {
            base_hp: 11200.0,
            time_limit: 94.0,
            base_bonus: 12_200_000,
            is_survival: false,
        },
        35 => SpellMeta {
            base_hp: 11000.0,
            time_limit: 94.0,
            base_bonus: 12_000_000,
            is_survival: false,
        },
        34 => SpellMeta {
            base_hp: 10800.0,
            time_limit: 92.0,
            base_bonus: 11_800_000,
            is_survival: false,
        },
        33 => SpellMeta {
            base_hp: 10600.0,
            time_limit: 92.0,
            base_bonus: 11_600_000,
            is_survival: false,
        },
        32 => SpellMeta {
            base_hp: 10400.0,
            time_limit: 90.0,
            base_bonus: 11_400_000,
            is_survival: false,
        },
        31 => SpellMeta {
            base_hp: 10300.0,
            time_limit: 90.0,
            base_bonus: 11_200_000,
            is_survival: false,
        },
        30 => SpellMeta {
            base_hp: 10200.0,
            time_limit: 90.0,
            base_bonus: 11_000_000,
            is_survival: false,
        },
        29 => SpellMeta {
            base_hp: 10000.0,
            time_limit: 88.0,
            base_bonus: 10_800_000,
            is_survival: false,
        },
        28 => SpellMeta {
            base_hp: 9900.0,
            time_limit: 88.0,
            base_bonus: 10_500_000,
            is_survival: false,
        },
        27 => SpellMeta {
            base_hp: 9800.0,
            time_limit: 86.0,
            base_bonus: 10_200_000,
            is_survival: false,
        },
        26 => SpellMeta {
            base_hp: 9400.0,
            time_limit: 84.0,
            base_bonus: 9_800_000,
            is_survival: false,
        },
        25 => SpellMeta {
            base_hp: 9600.0,
            time_limit: 86.0,
            base_bonus: 10_000_000,
            is_survival: false,
        },
        24 => SpellMeta {
            base_hp: 9200.0,
            time_limit: 84.0,
            base_bonus: 9_600_000,
            is_survival: false,
        },
        23 => SpellMeta {
            base_hp: 8400.0,
            time_limit: 78.0,
            base_bonus: 9_200_000,
            is_survival: false,
        },
        22 => SpellMeta {
            base_hp: 7800.0,
            time_limit: 74.0,
            base_bonus: 9_999_999,
            is_survival: false,
        },
        21 => SpellMeta {
            base_hp: 8200.0,
            time_limit: 76.0,
            base_bonus: 9_000_000,
            is_survival: false,
        },
        20 => SpellMeta {
            base_hp: 8000.0,
            time_limit: 74.0,
            base_bonus: 8_888_888,
            is_survival: false,
        },
        19 => SpellMeta {
            base_hp: 7600.0,
            time_limit: 72.0,
            base_bonus: 8_000_000,
            is_survival: false,
        },
        18 => SpellMeta {
            base_hp: 7400.0,
            time_limit: 68.0,
            base_bonus: 7_800_000,
            is_survival: false,
        },
        17 => SpellMeta {
            base_hp: 7600.0,
            time_limit: 70.0,
            base_bonus: 7_500_000,
            is_survival: false,
        },
        16 => SpellMeta {
            base_hp: 7400.0,
            time_limit: 68.0,
            base_bonus: 7_200_000,
            is_survival: false,
        },
        15 => SpellMeta {
            base_hp: 1.0, // Pure 60s Survival Spell Card (invulnerable Boss)
            time_limit: 60.0,
            base_bonus: 7_000_000,
            is_survival: true,
        },
        14 => SpellMeta {
            base_hp: 7600.0,
            time_limit: 68.0,
            base_bonus: 6_600_000,
            is_survival: false,
        },
        13 => SpellMeta {
            base_hp: 1.0, // Pure 60s Survival Spell Card (invulnerable Boss)
            time_limit: 60.0,
            base_bonus: 6_200_000,
            is_survival: true,
        },
        12 => SpellMeta {
            base_hp: 7200.0,
            time_limit: 76.0,
            base_bonus: 5_800_000,
            is_survival: false,
        },
        11 => SpellMeta {
            base_hp: 6200.0,
            time_limit: 64.0,
            base_bonus: 5_400_000,
            is_survival: false,
        },
        10 => SpellMeta {
            base_hp: 6800.0,
            time_limit: 72.0,
            base_bonus: 5_200_000,
            is_survival: false,
        },
        9 => SpellMeta {
            base_hp: 5400.0,
            time_limit: 56.0,
            base_bonus: 4_800_000,
            is_survival: false,
        },
        8 => SpellMeta {
            base_hp: 6000.0,
            time_limit: 62.0,
            base_bonus: 4_500_000,
            is_survival: false,
        },
        7 => SpellMeta {
            base_hp: 5200.0,
            time_limit: 54.0,
            base_bonus: 3_800_000,
            is_survival: false,
        },
        6 => SpellMeta {
            base_hp: 5600.0,
            time_limit: 58.0,
            base_bonus: 3_600_000,
            is_survival: false,
        },
        5 => SpellMeta {
            base_hp: 4400.0,
            time_limit: 48.0,
            base_bonus: 2_800_000,
            is_survival: false,
        },
        4 => SpellMeta {
            base_hp: 4200.0,
            time_limit: 46.0,
            base_bonus: 2_500_000,
            is_survival: false,
        },
        3 => SpellMeta {
            base_hp: 1.0, // Timeout survival card (invulnerable Boss)
            time_limit: 40.0,
            base_bonus: 3_000_000,
            is_survival: true,
        },
        2 => SpellMeta {
            base_hp: 3600.0,
            time_limit: 38.0,
            base_bonus: 1_200_000,
            is_survival: false,
        },
        _ => SpellMeta {
            base_hp: 4600.0,
            time_limit: 52.0,
            base_bonus: 1_000_000,
            is_survival: false,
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
        70 => s70_gagoji_cyclone::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        69 => s69_poison_nails::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        68 => s68_mountain_echo::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        67 => s67_sky_splitting_fist::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        66 => s66_forgotten_umbrella::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        65 => s65_little_dowser::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        64 => s64_green_eyed_jealousy::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        63 => s63_capture_web::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        62 => s62_dark_side_of_fate::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        61 => s61_autumn_harvest::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        60 => s60_plain_asia::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        59 => s59_night_sparrow_chorus::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        58 => s58_firefly_phenomenon::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        57 => s57_moonlight_demarcation::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        56 => s56_phantom_ensemble::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        55 => s55_phoenix_spread_wings::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        54 => s54_crystallized_silver::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        53 => s53_dragon_eater::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        52 => s52_wicked_hermit_tao::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        51 => s51_three_steps_ooe::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        50 => s50_shoutoku_pegasus::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        49 => s49_omiwa_legend::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        48 => s48_captain_murasa::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        47 => s47_wheel_of_fortune::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        46 => s46_candid_friend::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        45 => s45_flower_land::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        44 => s44_tiger_bishamonten::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        43 => s43_eternal_spring_dream::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        42 => s42_rainbow_wind_chime::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        41 => s41_ten_transformations::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        40 => s40_pristine_beat::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        39 => s39_needle_mountain::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        38 => s38_reverse_hierarchy::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        37 => s37_apollo_hoax::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        36 => s36_peerless_wind_god::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        35 => s35_asylum_of_danmaku::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        34 => s34_seven_issun_boshi::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        33 => s33_idola_diabolus::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        32 => s32_million_demons::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        31 => s31_last_judgement::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        30 => s30_scarlet_weather_rhapsody::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        29 => s29_hidden_four_seasons::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        28 => s28_divine_spirit_mausoleum::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        27 => s27_mountain_of_faith::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        26 => s26_terrible_souvenir::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        25 => s25_astronomical_entombing::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        24 => s24_izuna_gongen::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        23 => s23_six_realms_slash::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        22 => s22_perfect_freeze::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        21 => s21_master_spark::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        20 => s20_fantasy_nature::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        19 => s19_seven_luminaries::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        18 => s18_shanghai_hourai::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        17 => s17_hourai_branch::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        16 => s16_scarlet_gensokyo::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        15 => s15_danmaku_barrier::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        14 => s14_trinitarian::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        13 => s13_heian_nightmare::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        12 => s12_mishaguji::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        11 => s11_fire_bird::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        10 => s10_subterranean_rose::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        9 => s09_starbow_break::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        8 => s08_purely_bullet_hell::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        7 => s07_devils_recitation::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        6 => s06_subterranean_sun::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        5 => s05_invisible_moon::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        4 => s04_pentagram::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        3 => s03_hangonchou::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        2 => s02_eternal_meek::step(commands, state, assets, player_pos, boss_pos, e_bullets),
        _ => s01_dual_world::step(commands, state, assets, player_pos, boss_pos, e_bullets),
    }
}
