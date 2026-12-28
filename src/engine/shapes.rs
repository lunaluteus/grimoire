use bevy::{
    asset::RenderAssetUsages,
    mesh::Indices,
    prelude::*,
    render::render_resource::PrimitiveTopology,
};
use std::f32::consts::TAU;

/// Shared procedural vertex-colored 2D meshes for GPU-batched HDR danmaku rendering.
/// Every bullet/effect is a single Mesh2d entity using vertex colors + white ColorMaterial,
/// so crisp white cores, glowing HDR rims, and distinct knife crossguards render in one draw call.
#[derive(Resource)]
pub struct DanmakuAssets {
    pub mat_white: Handle<ColorMaterial>,
    pub mat_tint_clock: Handle<ColorMaterial>,
    pub mat_tint_freeze: Handle<ColorMaterial>,

    // Bullet meshes (pointing along +X when directional)
    pub knife_blue: Handle<Mesh>,
    pub knife_green: Handle<Mesh>,
    pub knife_red: Handle<Mesh>,
    pub fireball_red: Handle<Mesh>,
    pub orb_blue: Handle<Mesh>,
    pub orb_red: Handle<Mesh>,
    pub orb_orange: Handle<Mesh>,
    pub orb_yellow: Handle<Mesh>,
    pub orb_green: Handle<Mesh>,
    pub orb_violet: Handle<Mesh>,
    pub orb_cyan: Handle<Mesh>,
    pub orb_frost: Handle<Mesh>,
    pub star_gold: Handle<Mesh>,
    pub star_blue: Handle<Mesh>,
    pub star_green: Handle<Mesh>,
    pub star_red: Handle<Mesh>,
    pub star_cyan: Handle<Mesh>,
    pub star_violet: Handle<Mesh>,
    pub butterfly_blue: Handle<Mesh>,
    pub butterfly_purple: Handle<Mesh>,
    pub butterfly_red: Handle<Mesh>,
    pub big_orb_red: Handle<Mesh>,
    pub big_orb_violet: Handle<Mesh>,
    pub big_orb_emerald: Handle<Mesh>,
    pub rice_blue: Handle<Mesh>,
    pub rice_white: Handle<Mesh>,
    pub rice_red: Handle<Mesh>,
    pub rice_cyan: Handle<Mesh>,
    pub rice_green: Handle<Mesh>,
    pub rice_gold: Handle<Mesh>,
    pub bean_red: Handle<Mesh>,
    pub phoenix_core: Handle<Mesh>,
    pub pellet_red: Handle<Mesh>,
    pub pellet_cyan: Handle<Mesh>,
    pub pill_red: Handle<Mesh>,
    pub pill_blue: Handle<Mesh>,
    pub scale_blue: Handle<Mesh>,
    pub scale_green: Handle<Mesh>,
    pub scale_gold: Handle<Mesh>,
    pub scale_orange: Handle<Mesh>,
    pub scale_magenta: Handle<Mesh>,
    pub scale_red: Handle<Mesh>,
    pub card_red: Handle<Mesh>,
    pub card_gold: Handle<Mesh>,
    pub card_white: Handle<Mesh>,
    pub card_violet: Handle<Mesh>,
    pub rose_blue: Handle<Mesh>,
    pub rose_red: Handle<Mesh>,
    pub white_capsule: Handle<Mesh>,
    pub laser_magenta: Handle<Mesh>,
    pub laser_cyan: Handle<Mesh>,
    pub laser_spark: Handle<Mesh>,
    pub familiar_orb: Handle<Mesh>,
    pub alice_doll: Handle<Mesh>,
    pub patchouli_stone: Handle<Mesh>,
    pub yinyang_orb: Handle<Mesh>,
    pub hakkero_ring: Handle<Mesh>,
    pub ice_sigil: Handle<Mesh>,
    pub myon_phantom: Handle<Mesh>,
    pub shikigami_seal: Handle<Mesh>,
    pub lunar_seal: Handle<Mesh>,
    pub third_eye_orb: Handle<Mesh>,
    pub onbashira_orb: Handle<Mesh>,
    pub taoist_wheel_orb: Handle<Mesh>,
    pub backdoor_orb: Handle<Mesh>,
    pub keystone_orb: Handle<Mesh>,
    pub yama_mirror_orb: Handle<Mesh>,
    pub oni_chain_orb: Handle<Mesh>,
    pub haniwa_idol_orb: Handle<Mesh>,
    pub mallet_orb: Handle<Mesh>,
    pub market_card_orb: Handle<Mesh>,
    pub tengu_leaf_orb: Handle<Mesh>,
    pub hell_moon_orb: Handle<Mesh>,
    pub amanojaku_arrow_orb: Handle<Mesh>,
    pub vengeful_spirit_orb: Handle<Mesh>,
    pub taiko_drum_orb: Handle<Mesh>,
    pub tanuki_leaf_orb: Handle<Mesh>,
    pub dragon_star_orb: Handle<Mesh>,
    pub dream_soul_orb: Handle<Mesh>,
    pub pagoda_orb: Handle<Mesh>,
    pub sunflower_orb: Handle<Mesh>,
    pub kappa_water_orb: Handle<Mesh>,
    pub sagume_orb: Handle<Mesh>,
    pub murasa_anchor_orb: Handle<Mesh>,
    pub futo_plate_orb: Handle<Mesh>,
    pub saki_wing_orb: Handle<Mesh>,
    pub yuugi_sake_orb: Handle<Mesh>,
    pub seiga_tao_orb: Handle<Mesh>,
    pub momoyo_centipede_orb: Handle<Mesh>,
    pub letty_crystal_orb: Handle<Mesh>,
    pub chen_oni_orb: Handle<Mesh>,
    pub prismriver_ensemble_orb: Handle<Mesh>,
    pub rumia_dusk_orb: Handle<Mesh>,
    pub wriggle_firefly_orb: Handle<Mesh>,
    pub mystia_song_orb: Handle<Mesh>,
    pub keine_history_orb: Handle<Mesh>,
    pub aki_maple_orb: Handle<Mesh>,
    pub hina_misfortune_orb: Handle<Mesh>,
    pub yamame_web_orb: Handle<Mesh>,
    pub parsee_jealousy_orb: Handle<Mesh>,
    pub nazrin_pendulum_orb: Handle<Mesh>,
    pub kogasa_umbrella_orb: Handle<Mesh>,
    pub ichirin_cloud_orb: Handle<Mesh>,
    pub kyouko_echo_orb: Handle<Mesh>,
    pub yoshika_talisman_orb: Handle<Mesh>,
    pub tojiko_thunder_orb: Handle<Mesh>,

    // Player & Boss visuals
    pub player_body: Handle<Mesh>,
    pub player_hitbox: Handle<Mesh>,
    pub player_focus_ring: Handle<Mesh>,
    pub player_needle: Handle<Mesh>,
    pub player_amulet: Handle<Mesh>,
    pub boss_sakuya: Handle<Mesh>,
    pub boss_yuyuko: Handle<Mesh>,
    pub boss_sanae: Handle<Mesh>,
    pub boss_reisen: Handle<Mesh>,
    pub boss_utsuho: Handle<Mesh>,
    pub boss_byakuren: Handle<Mesh>,
    pub boss_junko: Handle<Mesh>,
    pub boss_flandre: Handle<Mesh>,
    pub boss_koishi: Handle<Mesh>,
    pub boss_mokou: Handle<Mesh>,
    pub boss_suwako: Handle<Mesh>,
    pub boss_nue: Handle<Mesh>,
    pub boss_hecatia: Handle<Mesh>,
    pub boss_yukari: Handle<Mesh>,
    pub boss_remilia: Handle<Mesh>,
    pub boss_kaguya: Handle<Mesh>,
    pub boss_alice: Handle<Mesh>,
    pub boss_patchouli: Handle<Mesh>,
    pub boss_reimu: Handle<Mesh>,
    pub boss_marisa: Handle<Mesh>,
    pub boss_cirno: Handle<Mesh>,
    pub boss_youmu: Handle<Mesh>,
    pub boss_ran: Handle<Mesh>,
    pub boss_eirin: Handle<Mesh>,
    pub boss_satori: Handle<Mesh>,
    pub boss_kanako: Handle<Mesh>,
    pub boss_miko: Handle<Mesh>,
    pub boss_okina: Handle<Mesh>,
    pub boss_tenshi: Handle<Mesh>,
    pub boss_eiki: Handle<Mesh>,
    pub boss_suika: Handle<Mesh>,
    pub boss_keiki: Handle<Mesh>,
    pub boss_shinmyoumaru: Handle<Mesh>,
    pub boss_chimata: Handle<Mesh>,
    pub boss_aya: Handle<Mesh>,
    pub boss_clownpiece: Handle<Mesh>,
    pub boss_seija: Handle<Mesh>,
    pub boss_orin: Handle<Mesh>,
    pub boss_raiko: Handle<Mesh>,
    pub boss_mamizou: Handle<Mesh>,
    pub boss_meiling: Handle<Mesh>,
    pub boss_doremy: Handle<Mesh>,
    pub boss_shou: Handle<Mesh>,
    pub boss_yuuka: Handle<Mesh>,
    pub boss_nitori: Handle<Mesh>,
    pub boss_sagume: Handle<Mesh>,
    pub boss_murasa: Handle<Mesh>,
    pub boss_futo: Handle<Mesh>,
    pub boss_saki: Handle<Mesh>,
    pub boss_yuugi: Handle<Mesh>,
    pub boss_seiga: Handle<Mesh>,
    pub boss_momoyo: Handle<Mesh>,
    pub boss_letty: Handle<Mesh>,
    pub boss_chen: Handle<Mesh>,
    pub boss_prismriver: Handle<Mesh>,
    pub boss_rumia: Handle<Mesh>,
    pub boss_wriggle: Handle<Mesh>,
    pub boss_mystia: Handle<Mesh>,
    pub boss_keine: Handle<Mesh>,
    pub boss_aki: Handle<Mesh>,
    pub boss_hina: Handle<Mesh>,
    pub boss_yamame: Handle<Mesh>,
    pub boss_parsee: Handle<Mesh>,
    pub boss_nazrin: Handle<Mesh>,
    pub boss_kogasa: Handle<Mesh>,
    pub boss_ichirin: Handle<Mesh>,
    pub boss_kyouko: Handle<Mesh>,
    pub boss_yoshika: Handle<Mesh>,
    pub boss_tojiko: Handle<Mesh>,
    pub boss_hexagram: Handle<Mesh>,
    pub boss_vortex_violet: Handle<Mesh>,
    pub solar_core: Handle<Mesh>,
    #[allow(dead_code)]
    pub boss_hp_ring_unit: Handle<Mesh>,

    // Effects & Stage Backdrop
    pub clockface: Handle<Mesh>,
    pub lunatic_moon: Handle<Mesh>,
    pub radiation_trefoil: Handle<Mesh>,
    pub clock_hand_hour: Handle<Mesh>,
    pub clock_hand_min: Handle<Mesh>,
    pub shockwave_ring: Handle<Mesh>,
    pub particle_dot: Handle<Mesh>,
    pub fullscreen_quad: Handle<Mesh>,
}

struct MeshBuilder {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl MeshBuilder {
    fn new() -> Self {
        Self {
            positions: Vec::new(),
            colors: Vec::new(),
            indices: Vec::new(),
        }
    }

    fn push_tri(&mut self, a: [f32; 2], b: [f32; 2], c: [f32; 2], col: [f32; 4]) {
        let base = self.positions.len() as u32;
        self.positions.push([a[0], a[1], 0.0]);
        self.positions.push([b[0], b[1], 0.0]);
        self.positions.push([c[0], c[1], 0.0]);
        self.colors.push(col);
        self.colors.push(col);
        self.colors.push(col);
        self.indices.extend_from_slice(&[base, base + 1, base + 2]);
    }

    fn push_quad(&mut self, a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2], col: [f32; 4]) {
        self.push_tri(a, b, c, col);
        self.push_tri(a, c, d, col);
    }

    fn push_disc(&mut self, cx: f32, cy: f32, r: f32, segs: usize, center_col: [f32; 4], edge_col: [f32; 4]) {
        let center_idx = self.positions.len() as u32;
        self.positions.push([cx, cy, 0.0]);
        self.colors.push(center_col);
        for i in 0..segs {
            let a = (i as f32 / segs as f32) * TAU;
            self.positions.push([cx + a.cos() * r, cy + a.sin() * r, 0.0]);
            self.colors.push(edge_col);
        }
        for i in 0..segs {
            let next = (i + 1) % segs;
            self.indices
                .extend_from_slice(&[center_idx, center_idx + 1 + i as u32, center_idx + 1 + next as u32]);
        }
    }

    fn push_ring(&mut self, r_in: f32, r_out: f32, segs: usize, col: [f32; 4]) {
        let base = self.positions.len() as u32;
        for i in 0..segs {
            let a = (i as f32 / segs as f32) * TAU;
            let (ca, sa) = (a.cos(), a.sin());
            self.positions.push([ca * r_in, sa * r_in, 0.0]);
            self.colors.push(col);
            self.positions.push([ca * r_out, sa * r_out, 0.0]);
            self.colors.push(col);
        }
        for i in 0..segs {
            let n = (i + 1) % segs;
            let i0 = base + (i * 2) as u32;
            let i1 = i0 + 1;
            let j0 = base + (n * 2) as u32;
            let j1 = j0 + 1;
            self.indices.extend_from_slice(&[i0, i1, j1, i0, j1, j0]);
        }
    }

    fn push_line(&mut self, a: [f32; 2], b: [f32; 2], half_w: f32, col: [f32; 4]) {
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let len = (dx * dx + dy * dy).sqrt().max(1e-5);
        let nx = -dy / len * half_w;
        let ny = dx / len * half_w;
        self.push_quad(
            [a[0] - nx, a[1] - ny],
            [b[0] - nx, b[1] - ny],
            [b[0] + nx, b[1] + ny],
            [a[0] + nx, a[1] + ny],
            col,
        );
    }

    fn build(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colors);
        mesh.insert_indices(Indices::U32(self.indices));
        mesh
    }
}

/// Throwing knife pointing along +X: glowing colored hilt & crossguard + razor-bright silver-white blade.
fn make_knife_mesh(hilt_col: [f32; 4], glow_col: [f32; 4]) -> Mesh {
    let mut b = MeshBuilder::new();
    // Subtle outer glow silhouette behind blade
    b.push_quad([-10.5, 0.0], [-1.0, 5.0], [13.0, 0.0], [-1.0, -5.0], glow_col);
    // Colored pommel & grip
    b.push_quad([-11.5, -2.0], [-4.5, -2.0], [-4.5, 2.0], [-11.5, 2.0], hilt_col);
    // Colored crossguard (iconic EoSD blue/green/red knife guard!)
    b.push_quad([-5.5, -6.2], [-2.4, -6.2], [-2.4, 6.2], [-5.5, 6.2], hilt_col);
    // Gleaming HDR white-silver blade
    let blade_white = [2.2, 2.2, 2.35, 1.0];
    let blade_edge = [0.85, 0.92, 1.0, 1.0];
    b.push_tri([-2.5, 3.6], [12.5, 0.0], [-2.5, 0.0], blade_white);
    b.push_tri([-2.5, 0.0], [12.5, 0.0], [-2.5, -3.6], blade_edge);
    b.build()
}

/// EoSD-style glowing crimson fireball (炎弹): bright HDR white core + fiery orange-crimson outer aura.
fn make_fireball_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Soft outer crimson flame aura
    b.push_disc(0.0, 0.0, 12.0, 18, [2.0, 0.28, 0.22, 0.95], [1.2, 0.06, 0.08, 0.0]);
    // Mid bright scarlet body
    b.push_disc(0.0, 0.0, 7.6, 16, [2.6, 0.72, 0.45, 1.0], [1.9, 0.16, 0.16, 0.9]);
    // Blazing white core
    b.push_disc(0.0, 0.0, 4.0, 14, [3.0, 2.8, 2.5, 1.0], [2.4, 1.6, 1.2, 0.85]);
    b.build()
}

fn make_small_orb_mesh(rim: [f32; 4]) -> Mesh {
    let mut b = MeshBuilder::new();
    // Classic EoSD crisp small round orb: saturated glowing rim + bright pure white core
    b.push_disc(0.0, 0.0, 7.6, 16, rim, [rim[0] * 0.7, rim[1] * 0.7, rim[2] * 0.85, 0.12]);
    b.push_disc(0.0, 0.0, 6.2, 16, rim, rim);
    b.push_disc(0.0, 0.0, 4.1, 14, [3.1, 3.1, 3.2, 1.0], [2.4, 2.5, 2.8, 0.96]);
    b.build()
}

/// Swirling luminous violet vortex sphere around Sakuya (homage to EoSD Eternal Meek screenshot).
fn make_vortex_violet_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 44.0, 32, [1.5, 0.9, 2.5, 0.82], [0.55, 0.22, 1.45, 0.0]);
    b.push_disc(0.0, 0.0, 29.0, 28, [2.4, 2.2, 2.8, 0.92], [1.1, 0.58, 2.2, 0.52]);
    // 4 curved swirl petals
    for k in 0..4 {
        let base = (k as f32 / 4.0) * TAU;
        for step in 0..6 {
            let t0 = step as f32 / 6.0;
            let t1 = (step + 1) as f32 / 6.0;
            let a0 = base + t0 * 1.4;
            let a1 = base + t1 * 1.4;
            let r0 = 14.0 + t0 * 24.0;
            let r1 = 14.0 + t1 * 24.0;
            b.push_line(
                [a0.cos() * r0, a0.sin() * r0],
                [a1.cos() * r1, a1.sin() * r1],
                2.6 * (1.0 - t0 * 0.55),
                [1.8, 1.35, 2.7, 0.65 * (1.0 - t0 * 0.6)],
            );
        }
    }
    b.build()
}

fn make_orb_mesh(rim: [f32; 4]) -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 7.5, 16, rim, [rim[0] * 0.5, rim[1] * 0.5, rim[2] * 0.5, 0.1]);
    b.push_disc(0.0, 0.0, 4.0, 14, [2.8, 2.8, 2.8, 1.0], [2.0, 2.0, 2.0, 0.9]);
    b.build()
}

/// Frosted white ice orb with crisp dark-indigo rim (EoSD Stage 2 Perfect Freeze).
fn make_orb_frost_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Subtle glacial aura
    b.push_disc(0.0, 0.0, 8.2, 16, [0.75, 1.15, 1.85, 0.42], [0.35, 0.65, 1.25, 0.0]);
    // Crisp dark-slate/indigo outline ring (signature Perfect Freeze white orb silhouette)
    b.push_disc(0.0, 0.0, 6.4, 16, [0.22, 0.30, 0.52, 0.98], [0.22, 0.30, 0.52, 0.98]);
    // Pure frosted-white core
    b.push_disc(0.0, 0.0, 5.1, 16, [3.0, 3.05, 3.15, 1.0], [2.45, 2.65, 2.95, 0.96]);
    b.build()
}

fn make_star_mesh(rim: [f32; 4]) -> Mesh {
    let mut b = MeshBuilder::new();
    let spikes = 5;
    for (r_out, r_in, col) in [(8.5, 3.8, rim), (4.6, 2.0, [2.8, 2.8, 2.6, 1.0])] {
        for i in 0..(spikes * 2) {
            let a0 = (i as f32 / (spikes * 2) as f32) * TAU;
            let a1 = ((i + 1) as f32 / (spikes * 2) as f32) * TAU;
            let r0 = if i % 2 == 0 { r_out } else { r_in };
            let r1 = if (i + 1) % 2 == 0 { r_out } else { r_in };
            b.push_tri([0.0, 0.0], [a0.cos() * r0, a0.sin() * r0], [a1.cos() * r1, a1.sin() * r1], col);
        }
    }
    b.build()
}

/// Giant antique crimson-copper clockface inspired directly by EoSD Stage 5 background.
fn make_clockface_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let copper_outer = [0.46, 0.11, 0.09, 0.72];
    let copper_mid = [0.32, 0.07, 0.06, 0.52];
    let gold_tick = [0.78, 0.36, 0.18, 0.78];

    // Dial base discs
    b.push_disc(0.0, 0.0, 245.0, 64, [0.24, 0.05, 0.06, 0.65], [0.10, 0.02, 0.03, 0.1]);
    // Concentric engraved rings
    b.push_ring(212.0, 218.0, 64, copper_outer);
    b.push_ring(168.0, 173.0, 64, copper_outer);
    b.push_ring(112.0, 115.0, 48, copper_mid);
    b.push_ring(26.0, 31.0, 32, gold_tick);

    // 12 Roman-style hour radial ticks + 60 subtle minute ticks
    for i in 0..60 {
        let a = (i as f32 / 60.0) * TAU;
        let (ca, sa) = (a.cos(), a.sin());
        if i % 5 == 0 {
            let major = i % 15 == 0;
            let hw = if major { 3.2 } else { 1.9 };
            b.push_line([ca * 172.0, sa * 172.0], [ca * 212.0, sa * 212.0], hw, gold_tick);
            // Subtle spoke toward center
            b.push_line([ca * 32.0, sa * 32.0], [ca * 112.0, sa * 112.0], 0.9, [0.38, 0.10, 0.09, 0.32]);
        } else {
            b.push_line([ca * 198.0, sa * 198.0], [ca * 211.0, sa * 211.0], 0.85, copper_mid);
        }
    }
    b.build()
}

fn make_clock_hand(length: f32, width: f32, col: [f32; 4]) -> Mesh {
    let mut b = MeshBuilder::new();
    // Points along +Y at rotation 0
    b.push_quad([-width, -18.0], [width, -18.0], [width * 0.45, length], [-width * 0.45, length], col);
    b.push_tri([-width * 1.4, length - 12.0], [width * 1.4, length - 12.0], [0.0, length + 10.0], col);
    b.build()
}

/// Iconic glowing pink-white hexagram (Star of David) magic circle behind Sakuya.
fn make_hexagram_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let glow = [2.2, 1.35, 1.65, 0.88];
    let inner = [1.8, 0.72, 1.05, 0.72];
    b.push_ring(52.0, 56.5, 48, glow);
    b.push_ring(44.0, 46.2, 48, inner);
    for tri in 0..2 {
        let off = if tri == 0 { 0.0 } else { std::f32::consts::PI / 3.0 };
        let pts: [[f32; 2]; 3] = std::array::from_fn(|k| {
            let a = off + (k as f32 / 3.0) * TAU;
            [a.cos() * 48.0, a.sin() * 48.0]
        });
        for k in 0..3 {
            b.push_line(pts[k], pts[(k + 1) % 3], 2.0, glow);
        }
    }
    b.build()
}

/// PCB-style winged butterfly bullet pointing along +X:
/// translucent glowing wings + vivid saturated ring + blazing HDR white core.
fn make_butterfly_mesh(rim: [f32; 4], wing: [f32; 4]) -> Mesh {
    let mut b = MeshBuilder::new();
    // Upper & lower forewings + hindwings (symmetric across X axis)
    for s in [-1.0_f32, 1.0_f32] {
        // Forewing
        b.push_quad(
            [1.0, 0.0],
            [7.5, s * 8.8],
            [-1.5, s * 10.5],
            [-3.5, s * 1.5],
            wing,
        );
        // Hindwing
        b.push_tri(
            [-1.5, s * 1.2],
            [-4.0, s * 7.8],
            [-8.8, s * 3.8],
            wing,
        );
    }
    // Colored central body ring
    b.push_disc(0.0, 0.0, 6.2, 16, rim, rim);
    // Blazing HDR white core
    b.push_disc(0.0, 0.0, 3.6, 14, [3.1, 3.1, 3.2, 1.0], [2.4, 2.4, 2.7, 0.95]);
    b.build()
}

/// Classic EoSD giant crimson-violet bubble orb (紫紅大弾, Scarlet Gensokyo scarlet_gensokyo.jpg):
/// blazing HDR white outer shell + luminous amethyst-violet halo + deep plum core.
fn make_big_orb_violet_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Soft outer violet-magenta mist aura
    b.push_disc(0.0, 0.0, 23.0, 28, [1.95, 0.32, 2.35, 0.76], [1.1, 0.12, 1.55, 0.0]);
    // Iconic crisp HDR white outer bubble shell (exact match to scarlet_gensokyo.jpg!)
    b.push_disc(0.0, 0.0, 19.5, 28, [3.0, 2.85, 3.05, 0.96], [2.5, 1.85, 2.75, 0.92]);
    // Luminous amethyst-violet inner ring
    b.push_disc(0.0, 0.0, 13.8, 24, [1.75, 0.24, 2.35, 0.98], [2.45, 0.52, 2.85, 0.95]);
    // Deep velvet-indigo core eye + specular glint
    b.push_disc(0.0, 0.0, 7.2, 20, [0.42, 0.06, 0.65, 0.96], [1.35, 0.18, 1.85, 0.95]);
    b.push_disc(-4.2, 4.2, 3.2, 12, [3.0, 2.8, 3.1, 0.86], [2.1, 1.2, 2.5, 0.0]);
    b.build()
}

/// Iconic IN Stage 6A Astronomical Entombing celestial planet orb (天文密葬法 翠白惑星大玉):
/// rose-magenta lunar seal outer halo + luminous emerald-jade planet glow + blazing HDR pure-white core.
fn make_big_orb_emerald_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Soft rose-magenta outer astronomical seal aura
    b.push_disc(0.0, 0.0, 23.0, 28, [2.15, 0.36, 1.48, 0.72], [1.35, 0.14, 0.88, 0.0]);
    // Crisp rose-violet celestial ring framing the planet sphere (matches 03_astronomical.jpg!)
    b.push_ring(16.2, 19.6, 28, [2.55, 0.56, 1.82, 0.92]);
    // Luminous emerald-jade planetary atmosphere
    b.push_disc(0.0, 0.0, 15.8, 24, [0.58, 2.42, 1.28, 0.96], [0.22, 1.45, 0.68, 0.85]);
    // Blazing HDR pure-white celestial core
    b.push_disc(0.0, 0.0, 10.6, 20, [3.12, 3.18, 2.95, 1.0], [1.65, 2.75, 1.92, 0.96]);
    b.build()
}

/// Classic PCB giant crimson bubble orb (赤大弾): blazing white outer ring + rich crimson halo + ruby core.
fn make_big_orb_red_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Soft outer crimson aura
    b.push_disc(0.0, 0.0, 23.0, 28, [2.2, 0.25, 0.42, 0.75], [1.4, 0.08, 0.18, 0.0]);
    // Iconic crisp HDR white outer bubble shell (matching PCB d01.jpg!)
    b.push_disc(0.0, 0.0, 19.5, 28, [2.9, 2.7, 2.8, 0.96], [2.6, 1.9, 2.1, 0.92]);
    // Rich crimson inner body
    b.push_disc(0.0, 0.0, 13.8, 24, [2.1, 0.12, 0.22, 0.98], [2.8, 0.35, 0.48, 0.95]);
    // Deep ruby eye + bright specular highlight
    b.push_disc(0.0, 0.0, 7.2, 20, [0.45, 0.03, 0.08, 0.96], [1.65, 0.08, 0.16, 0.95]);
    b.push_disc(-4.2, 4.2, 3.2, 12, [3.0, 2.7, 2.8, 0.85], [2.4, 1.4, 1.6, 0.0]);
    b.build()
}

/// Classic Touhou elongated rice bullet pointing along +X (青米粒弾, MoF Gray Thaumaturgy).
fn make_rice_mesh(rim: [f32; 4]) -> Mesh {
    let mut b = MeshBuilder::new();
    // Outer elongated diamond-rice glow
    b.push_quad([-8.2, 0.0], [0.0, 4.4], [8.6, 0.0], [0.0, -4.4], rim);
    // Crisp blazing white inner grain
    b.push_quad([-5.6, 0.0], [0.0, 2.3], [6.2, 0.0], [0.0, -2.3], [3.1, 3.1, 3.2, 1.0]);
    b.build()
}

/// Crisp small glowing star-pellet (赤粒弾 / 白青粒弾 for Sanae's pentagram constellations).
fn make_pellet_mesh(rim: [f32; 4]) -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 6.4, 14, rim, [rim[0] * 0.65, rim[1] * 0.65, rim[2] * 0.75, 0.15]);
    b.push_disc(0.0, 0.0, 5.0, 14, rim, rim);
    b.push_disc(0.0, 0.0, 3.2, 12, [3.1, 3.1, 3.2, 1.0], [2.4, 2.5, 2.7, 0.96]);
    b.build()
}

/// Sanae Kochiya silhouette: emerald hair, white Moriya shrine vestment, royal blue skirt & wind halo.
fn make_boss_sanae_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Soft Moriya emerald-gold wind aura
    b.push_disc(0.0, 0.0, 34.0, 28, [0.55, 1.85, 1.15, 0.52], [0.22, 0.95, 0.65, 0.0]);
    // Deep blue skirt & white shrine top
    b.push_tri([0.0, 12.0], [-17.0, -19.0], [17.0, -19.0], [0.18, 0.34, 1.15, 1.0]);
    b.push_tri([0.0, 14.0], [-11.0, -4.0], [11.0, -4.0], [1.65, 1.7, 1.8, 1.0]);
    // Emerald hair & frog-ornament glint
    b.push_disc(0.0, 13.5, 8.2, 18, [0.42, 1.95, 0.92, 1.0], [0.24, 1.35, 0.62, 1.0]);
    b.push_disc(5.5, 17.0, 3.0, 10, [2.6, 2.3, 0.85, 1.0], [1.8, 1.5, 0.4, 0.7]);
    b.build()
}

/// Classic Imperishable Night elongated bullet-pill pointing along +X (赤弾丸弾 / 青弾丸弾).
fn make_pill_mesh(rim: [f32; 4]) -> Mesh {
    let mut b = MeshBuilder::new();
    // Colored outer casing + rounded nose
    b.push_quad([-7.2, -3.9], [3.5, -3.9], [3.5, 3.9], [-7.2, 3.9], rim);
    b.push_tri([3.5, -3.9], [9.4, 0.0], [3.5, 3.9], rim);
    // Blazing white bullet core
    let core = [3.1, 3.1, 3.2, 1.0];
    b.push_quad([-5.4, -2.2], [3.0, -2.2], [3.0, 2.2], [-5.4, 2.2], core);
    b.push_tri([3.0, -2.2], [7.2, 0.0], [3.0, 2.2], core);
    b.build()
}

/// Reisen Udongein Inaba silhouette: lavender-silver hair, tall rabbit ears, blazer & crimson skirt glow.
fn make_boss_reisen_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Lunar violet-crimson mist aura
    b.push_disc(0.0, 0.0, 34.0, 28, [1.55, 0.45, 1.85, 0.58], [0.85, 0.14, 0.65, 0.0]);
    // Dark blazer & crimson skirt
    b.push_tri([0.0, 10.0], [-16.0, -19.0], [16.0, -19.0], [1.25, 0.18, 0.34, 1.0]);
    b.push_tri([0.0, 14.0], [-11.0, -4.0], [11.0, -4.0], [0.16, 0.14, 0.24, 1.0]);
    // Lavender-silver hair
    b.push_disc(0.0, 13.0, 8.0, 18, [1.55, 1.35, 1.95, 1.0], [1.1, 0.85, 1.55, 1.0]);
    // Tall iconic rabbit ears!
    for s in [-1.0_f32, 1.0_f32] {
        b.push_tri([s * 2.5, 18.0], [s * 9.5, 34.0], [s * 6.5, 18.0], [2.2, 2.1, 2.3, 1.0]);
        b.push_tri([s * 3.8, 19.5], [s * 8.4, 31.0], [s * 5.8, 19.5], [2.4, 0.38, 0.55, 1.0]);
    }
    b.build()
}

/// Giant eerie Full Moon + twin blazing crimson Lunatic Red Eyes backdrop (IN Stage 5 homage).
fn make_lunatic_moon_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Outer blood-moon ring & hazy full moon disc
    b.push_disc(0.0, -24.0, 225.0, 64, [0.42, 0.16, 0.32, 0.58], [0.16, 0.04, 0.12, 0.05]);
    b.push_ring(196.0, 206.0, 64, [1.15, 0.22, 0.38, 0.55]);
    b.push_disc(0.0, -24.0, 155.0, 56, [0.58, 0.32, 0.52, 0.48], [0.35, 0.12, 0.28, 0.28]);
    // Twin blazing crimson Lunatic Red Eyes (left & right!)
    for s in [-1.0_f32, 1.0_f32] {
        let cx = s * 78.0;
        let cy = -28.0;
        // Soft red glow around each eye
        b.push_disc(cx, cy, 46.0, 28, [1.85, 0.12, 0.22, 0.65], [1.1, 0.04, 0.12, 0.0]);
        // Iconic slanted cat/rabbit-iris almond silhouette
        b.push_quad(
            [cx - 32.0, cy - 12.0],
            [cx + 32.0, cy - 12.0],
            [cx + 22.0, cy + 16.0],
            [cx - 22.0, cy + 16.0],
            [2.4, 0.16, 0.24, 0.92],
        );
        // Specular glint inside each crimson eye
        b.push_disc(cx - 8.0, cy + 6.0, 5.5, 12, [3.0, 2.6, 2.7, 0.92], [2.4, 0.8, 1.0, 0.0]);
    }
    b.build()
}

/// Utsuho Reiuji silhouette (compact dark-wing silhouette at the heart of the solar core).
fn make_boss_utsuho_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Dark raven wings silhouette + glowing crimson control-rod eye
    b.push_tri([-6.0, 4.0], [-28.0, 14.0], [-22.0, -14.0], [0.14, 0.08, 0.12, 0.85]);
    b.push_tri([6.0, 4.0], [28.0, 14.0], [22.0, -14.0], [0.14, 0.08, 0.12, 0.85]);
    b.push_disc(0.0, 0.0, 11.0, 18, [2.8, 0.35, 0.25, 0.9], [1.6, 0.12, 0.10, 0.65]);
    b.push_disc(0.0, 0.0, 4.5, 14, [3.2, 3.0, 2.8, 1.0], [2.6, 1.2, 0.6, 0.85]);
    b.build()
}

/// Blazing Subterranean Sun core (unit base hazard radius = 48.0, scaled dynamically by stage!).
fn make_solar_core_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Outer molten orange-crimson solar corona
    b.push_disc(0.0, 0.0, 68.0, 48, [2.4, 0.24, 0.14, 0.88], [1.2, 0.05, 0.04, 0.0]);
    // Mid scorching amber-scarlet plasma ring
    b.push_disc(0.0, 0.0, 54.0, 44, [2.8, 1.15, 0.45, 0.96], [2.3, 0.22, 0.16, 0.86]);
    // Incandescent HDR white fusion core (exact radius 48.0 matching core_hazard_r scale!)
    b.push_disc(0.0, 0.0, 48.0, 44, [3.2, 2.95, 2.85, 0.98], [2.9, 2.35, 2.15, 0.94]);
    b.build()
}

/// Giant rotating SA-style radiation trefoil backdrop (☢) behind the central Subterranean Sun.
fn make_radiation_trefoil_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let blade_in = [0.68, 0.18, 0.06, 0.42];
    let blade_out = [0.42, 0.28, 0.04, 0.26];
    let rim_col = [0.82, 0.52, 0.12, 0.38];
    // Outer cautionary halo ring
    b.push_ring(250.0, 260.0, 64, rim_col);
    b.push_ring(138.0, 144.0, 48, [0.85, 0.22, 0.10, 0.34]);
    // Three 60-degree trefoil sectors spaced by 120 degrees
    for k in 0..3 {
        let a_start = (k as f32) * (TAU / 3.0) + 0.15;
        let segs = 12;
        let span = TAU / 6.0;
        for s in 0..segs {
            let a0 = a_start + (s as f32 / segs as f32) * span;
            let a1 = a_start + ((s + 1) as f32 / segs as f32) * span;
            let r_in = 76.0;
            let r_out = 252.0;
            b.push_quad(
                [a0.cos() * r_in, a0.sin() * r_in],
                [a0.cos() * r_out, a0.sin() * r_out],
                [a1.cos() * r_out, a1.sin() * r_out],
                [a1.cos() * r_in, a1.sin() * r_in],
                if s % 2 == 0 { blade_in } else { blade_out },
            );
        }
    }
    b.build()
}

/// Classic Touhou arrowhead / lotus-scale bullet pointing along +X (鳞弹: blue UFO, emerald/gold MoF Mishaguji).
fn make_scale_mesh(rim: [f32; 4]) -> Mesh {
    let mut b = MeshBuilder::new();
    let core = [3.1, 3.1, 3.2, 1.0];
    // Curved lotus-petal arrowhead outer rim
    b.push_quad([-6.8, -5.2], [1.5, -5.6], [9.5, 0.0], [-4.5, 0.0], rim);
    b.push_quad([-6.8, 5.2], [1.5, 5.6], [9.5, 0.0], [-4.5, 0.0], rim);
    // Crisp blazing white inner leaf
    b.push_quad([-4.0, -3.0], [1.2, -3.2], [6.6, 0.0], [-2.8, 0.0], core);
    b.push_quad([-4.0, 3.0], [1.2, 3.2], [6.6, 0.0], [-2.8, 0.0], core);
    b.build()
}

/// Pure incandescent white rounded capsule segment (UFO Extra Heiankyou giant white pillars, heian_1..4.jpg).
fn make_white_capsule_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Subtle eerie crimson-violet outer sheen + pure blinding HDR white core (r = 25.0)
    b.push_disc(0.0, 0.0, 27.5, 28, [3.1, 2.85, 3.05, 0.72], [2.2, 0.35, 0.75, 0.0]);
    b.push_disc(0.0, 0.0, 24.5, 28, [3.3, 3.3, 3.3, 1.0], [3.1, 3.1, 3.15, 1.0]);
    b.build()
}

/// Alice Margatroid silhouette: fluffy golden-blonde bob with scarlet headband, royal-blue PCB dress,
/// white capelet & apron, crimson bow, and floating open crimson-gold Grimoire (PCB Stage 3).
fn make_boss_alice_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Deep violet-gold puppet-magic aura matching PCB shanghai.jpg / hourai.jpg
    b.push_disc(0.0, 2.0, 42.0, 36, [0.95, 0.42, 1.85, 0.46], [0.22, 0.08, 0.48, 0.0]);
    b.push_ring(28.0, 30.8, 36, [2.75, 2.25, 0.58, 0.78]);
    // Royal-blue PCB pinafore gown & crisp white apron + laced hem
    b.push_tri([0.0, 11.0], [-16.5, -20.5], [16.5, -20.5], [0.30, 0.62, 2.25, 1.0]);
    b.push_quad([-16.2, -20.5], [16.2, -20.5], [14.8, -17.2], [-14.8, -17.2], [2.55, 2.55, 2.68, 0.96]);
    b.push_tri([0.0, 7.0], [-9.2, -16.5], [9.2, -16.5], [2.45, 2.48, 2.65, 0.95]);
    // White puffed shoulder capelet & scarlet neck ribbon
    b.push_quad([-13.0, 10.5], [13.0, 10.5], [10.0, 2.5], [-10.0, 2.5], [2.55, 2.55, 2.70, 1.0]);
    b.push_quad([-5.0, 6.2], [5.0, 6.2], [4.2, 2.8], [-4.2, 2.8], [2.95, 0.22, 0.34, 1.0]);
    // Golden-blonde fluffy bob hair & iconic scarlet headband ribbon
    b.push_disc(0.0, 15.0, 8.2, 18, [2.85, 2.35, 0.65, 1.0], [2.25, 1.65, 0.32, 1.0]);
    b.push_disc(-7.2, 11.5, 3.6, 12, [2.75, 2.20, 0.52, 1.0], [2.05, 1.45, 0.28, 1.0]);
    b.push_disc(7.2, 11.5, 3.6, 12, [2.75, 2.20, 0.52, 1.0], [2.05, 1.45, 0.28, 1.0]);
    b.push_quad([-7.2, 20.4], [7.2, 20.4], [6.2, 17.8], [-6.2, 17.8], [2.95, 0.20, 0.32, 1.0]);
    // Floating open crimson-gold Grimoire (魔导书) hovering to her right!
    b.push_quad([16.5, -2.0], [26.5, 1.5], [25.5, 12.0], [16.0, 9.0], [2.35, 0.22, 0.32, 0.98]);
    b.push_quad([26.5, 1.5], [35.5, -1.5], [35.0, 9.2], [25.5, 12.0], [2.35, 0.22, 0.32, 0.98]);
    b.push_quad([18.0, 0.2], [25.8, 2.8], [25.0, 10.6], [17.4, 8.0], [2.95, 2.82, 2.45, 0.96]);
    b.push_quad([26.6, 2.8], [33.8, 0.4], [33.4, 8.2], [25.8, 10.6], [2.95, 2.82, 2.45, 0.96]);
    b.build()
}

/// Shanghai / Hourai Doll familiar inside rotating diamond magic frame (PCB Stage 3 shanghai.jpg / hourai.jpg).
fn make_alice_doll_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Soft violet-rose puppet glow
    b.push_disc(0.0, 0.0, 19.5, 20, [1.55, 0.48, 2.15, 0.62], [0.55, 0.12, 0.95, 0.0]);
    // Crisp rotating white-crimson magic square sigil framing the doll (exact match to PCB!)
    let sig = [2.85, 2.25, 2.95, 0.92];
    let r = 13.5_f32;
    b.push_line([0.0, r], [r, 0.0], 1.15, sig);
    b.push_line([r, 0.0], [0.0, -r], 1.15, sig);
    b.push_line([0.0, -r], [-r, 0.0], 1.15, sig);
    b.push_line([-r, 0.0], [0.0, r], 1.15, sig);
    // Miniature Shanghai/Hourai doll core (sky-blue dress, golden bob, scarlet ribbon)
    b.push_tri([0.0, 4.5], [-6.5, -7.8], [6.5, -7.8], [0.35, 0.78, 2.75, 1.0]);
    b.push_disc(0.0, 5.8, 4.0, 12, [3.0, 2.55, 0.65, 1.0], [2.45, 1.85, 0.35, 1.0]);
    b.push_quad([-3.6, 8.6], [3.6, 8.6], [3.0, 6.8], [-3.0, 6.8], [3.0, 0.24, 0.34, 1.0]);
    b.build()
}

/// Patchouli Knowledge silhouette: long lavender-violet hair, blush-lilac striped librarian robe,
/// white ruffled mobcap with golden crescent ribbon, and floating emerald-gold Grimoire (EoSD Extra).
fn make_boss_patchouli_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Seven-Luminary amethyst-moon aura & pale silver-violet magic ring
    b.push_disc(0.0, 2.0, 43.0, 36, [0.92, 0.45, 1.95, 0.48], [0.18, 0.08, 0.52, 0.0]);
    b.push_ring(28.5, 31.2, 36, [2.15, 1.85, 2.95, 0.80]);
    // Long flowing lavender-amethyst hair cape behind gown
    b.push_quad([-12.5, 17.5], [12.5, 17.5], [16.5, -19.5], [-16.5, -19.5], [0.85, 0.38, 1.65, 1.0]);
    b.push_quad([-9.5, 16.0], [9.5, 16.0], [12.5, -17.5], [-12.5, -17.5], [1.25, 0.68, 2.10, 0.94]);
    // Pale blush-lavender librarian gown with vertical lilac pleats & rose-pink waist bow
    b.push_tri([0.0, 10.5], [-16.5, -21.0], [16.5, -21.0], [2.25, 1.98, 2.55, 1.0]);
    b.push_quad([-8.8, 1.5], [-6.2, 1.5], [-9.4, -20.5], [-12.2, -20.5], [1.45, 0.92, 2.15, 0.90]);
    b.push_quad([6.2, 1.5], [8.8, 1.5], [12.2, -20.5], [9.4, -20.5], [1.45, 0.92, 2.15, 0.90]);
    b.push_quad([-1.4, 2.5], [1.4, 2.5], [1.8, -20.5], [-1.8, -20.5], [1.55, 1.02, 2.25, 0.92]);
    b.push_quad([-6.5, 3.8], [6.5, 3.8], [5.4, 0.4], [-5.4, 0.4], [2.75, 0.52, 1.18, 1.0]);
    // Head & white ruffled mobcap with crimson-gold crescent clasp
    b.push_disc(0.0, 14.5, 7.2, 16, [2.45, 2.18, 2.08, 1.0], [2.15, 1.88, 1.82, 1.0]);
    b.push_disc(0.0, 18.8, 9.2, 20, [2.65, 2.62, 2.82, 1.0], [2.15, 2.10, 2.48, 0.98]);
    b.push_quad([-8.2, 16.8], [8.2, 16.8], [7.2, 14.8], [-7.2, 14.8], [2.65, 0.42, 0.88, 1.0]);
    b.push_disc(0.0, 19.6, 2.8, 12, [3.0, 2.45, 0.45, 1.0], [2.55, 1.65, 0.25, 0.95]);
    // Floating open emerald-gold Grimoire (七曜魔导书) hovering to her right
    b.push_quad([16.5, -2.5], [26.2, 1.2], [25.2, 11.8], [15.8, 8.6], [0.22, 1.55, 0.78, 0.98]);
    b.push_quad([26.2, 1.2], [35.2, -1.8], [34.6, 8.8], [25.2, 11.8], [0.22, 1.55, 0.78, 0.98]);
    b.push_quad([17.8, -0.2], [25.4, 2.5], [24.6, 10.4], [17.2, 7.8], [2.95, 2.85, 2.48, 0.96]);
    b.push_quad([26.4, 2.5], [33.6, 0.1], [33.2, 7.8], [25.4, 10.4], [2.95, 2.85, 2.48, 0.96]);
    b.push_disc(25.8, 12.6, 2.8, 10, [3.0, 0.45, 0.55, 0.95], [1.2, 0.12, 0.35, 0.0]);
    b.build()
}

/// Philosopher's Stone elemental talisman familiar (exact EoSD stone.jpg match):
/// dark-emerald beveled square housing a glowing crimson hexagram inside a white rotating magic ring.
fn make_patchouli_stone_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Soft luminous emerald-white magic halo
    b.push_disc(0.0, 0.0, 22.5, 24, [0.45, 1.45, 1.12, 0.45], [0.12, 0.42, 0.32, 0.0]);
    // Crisp rotating white double magic circle (exact match to EoSD stone.jpg)
    let ring_col = [2.65, 2.75, 2.85, 0.90];
    b.push_ring(16.6, 18.2, 32, ring_col);
    b.push_ring(12.2, 13.3, 32, [2.25, 2.45, 2.55, 0.80]);
    // Inscribed pentagram/hexagram spokes between inner & outer rings
    for i in 0..6 {
        let a = (i as f32 / 6.0) * TAU;
        let a2 = ((i + 2) as f32 / 6.0) * TAU;
        b.push_line(
            [a.cos() * 16.8, a.sin() * 16.8],
            [a2.cos() * 16.8, a2.sin() * 16.8],
            0.95,
            [2.35, 2.50, 2.65, 0.72],
        );
    }
    // Dark-emerald beveled square stone frame & deep obsidian-jade core
    b.push_quad([-8.4, -8.4], [8.4, -8.4], [8.4, 8.4], [-8.4, 8.4], [0.32, 0.92, 0.58, 0.98]);
    b.push_quad([-6.4, -6.4], [6.4, -6.4], [6.4, 6.4], [-6.4, 6.4], [0.06, 0.16, 0.12, 0.98]);
    // Glowing crimson Star of David (hexagram) sealed inside the stone
    let hex_col = [3.0, 0.34, 0.22, 1.0];
    let r = 5.0_f32;
    let mut tri1 = [[0.0_f32; 2]; 3];
    let mut tri2 = [[0.0_f32; 2]; 3];
    for k in 0..3 {
        let a1 = std::f32::consts::FRAC_PI_2 + (k as f32 / 3.0) * TAU;
        let a2 = -std::f32::consts::FRAC_PI_2 + (k as f32 / 3.0) * TAU;
        tri1[k] = [a1.cos() * r, a1.sin() * r];
        tri2[k] = [a2.cos() * r, a2.sin() * r];
    }
    for k in 0..3 {
        b.push_line(tri1[k], tri1[(k + 1) % 3], 1.15, hex_col);
        b.push_line(tri2[k], tri2[(k + 1) % 3], 1.15, hex_col);
    }
    b.build()
}

/// Hakurei Ofuda talisman card bullet (pointing along +X), matching IN happou.png / musou_san.png / fantasy_nature.png:
/// colored luminous paper border, crisp white parchment body, and centered calligraphy ink glyphs.
fn make_card_mesh(border: [f32; 4], ink: [f32; 4]) -> Mesh {
    let mut b = MeshBuilder::new();
    // Outer soft HDR glow
    b.push_quad([-8.8, -6.4], [8.8, -6.4], [8.8, 6.4], [-8.8, 6.4], [border[0] * 0.45, border[1] * 0.45, border[2] * 0.45, 0.34]);
    // Crisp colored paper frame
    b.push_quad([-7.2, -5.0], [7.2, -5.0], [7.2, 5.0], [-7.2, 5.0], border);
    // Pure white inner parchment
    b.push_quad([-5.6, -3.5], [5.6, -3.5], [5.6, 3.5], [-5.6, 3.5], [2.95, 2.95, 2.98, 1.0]);
    // Stylized shrine calligraphy ink strokes along the card axis
    b.push_quad([-4.2, -0.75], [4.2, -0.75], [4.2, 0.75], [-4.2, 0.75], ink);
    b.push_quad([1.2, -2.4], [2.6, -2.4], [2.6, 2.4], [1.2, 2.4], ink);
    b.push_quad([-3.2, -2.2], [-1.8, -2.2], [-1.8, 2.2], [-3.2, 2.2], ink);
    b.build()
}

/// Reimu Hakurei silhouette: crimson-white miko hakama & detached sleeves, giant iconic scarlet bow,
/// dark bob with white hair tubes, and floating Gohei purification wand (IN Stage 4A / Last Word).
fn make_boss_reimu_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Sacred crimson-gold Hakurei aura & crisp shrine halo
    b.push_disc(0.0, 2.0, 44.0, 36, [1.85, 0.28, 0.42, 0.48], [0.45, 0.06, 0.14, 0.0]);
    b.push_ring(28.5, 31.5, 36, [3.0, 2.65, 2.55, 0.85]);
    // Giant iconic scarlet twin-wing hair ribbon behind head
    b.push_tri([-2.0, 19.5], [-19.5, 26.0], [-14.5, 13.0], [3.0, 0.18, 0.26, 1.0]);
    b.push_tri([2.0, 19.5], [19.5, 26.0], [14.5, 13.0], [3.0, 0.18, 0.26, 1.0]);
    // Dark auburn-black hair
    b.push_disc(0.0, 14.8, 8.6, 18, [0.16, 0.08, 0.10, 1.0], [0.08, 0.04, 0.06, 1.0]);
    // Crimson miko hakama skirt & white ruffled trim
    b.push_tri([0.0, 10.0], [-17.5, -21.0], [17.5, -21.0], [2.75, 0.16, 0.26, 1.0]);
    b.push_quad([-17.2, -21.0], [17.2, -21.0], [15.8, -17.8], [-15.8, -17.8], [2.85, 2.85, 2.95, 0.98]);
    // White miko vest, yellow collar tie & detached red-white flowing sleeves
    b.push_quad([-10.5, 10.0], [10.5, 10.0], [8.2, -1.5], [-8.2, -1.5], [2.85, 2.85, 2.95, 1.0]);
    b.push_quad([-17.0, 8.0], [-10.0, 9.2], [-11.5, -2.5], [-18.5, -3.5], [2.75, 0.18, 0.28, 1.0]);
    b.push_quad([10.0, 9.2], [17.0, 8.0], [18.5, -3.5], [11.5, -2.5], [2.75, 0.18, 0.28, 1.0]);
    b.push_quad([-4.5, 6.2], [4.5, 6.2], [3.8, 3.0], [-3.8, 3.0], [3.0, 2.45, 0.35, 1.0]);
    // Head & white side hair tubes
    b.push_disc(0.0, 15.2, 6.8, 16, [2.55, 2.22, 2.08, 1.0], [2.25, 1.92, 1.80, 1.0]);
    b.push_quad([-8.4, 12.0], [-6.2, 12.0], [-6.6, 5.2], [-8.8, 5.2], [2.95, 2.95, 3.0, 1.0]);
    b.push_quad([6.2, 12.0], [8.4, 12.0], [8.8, 5.2], [6.6, 5.2], [2.95, 2.95, 3.0, 1.0]);
    // Floating Gohei purification wand (御币) to her right
    b.push_line([18.0, -10.0], [26.0, 15.0], 2.0, [2.65, 1.95, 0.72, 1.0]);
    b.push_quad([22.5, 13.5], [30.5, 16.5], [28.5, 9.5], [20.5, 6.5], [3.0, 3.0, 3.0, 0.98]);
    b.push_quad([24.5, 8.2], [32.0, 11.0], [30.0, 4.0], [22.5, 1.2], [2.85, 2.85, 2.95, 0.94]);
    b.build()
}

/// Hakurei Yin-Yang Orb familiar (阴阳玉) for Reimu's 7-orb Fantasy Nature ring (fantasy_nature.png).
fn make_yinyang_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Soft violet-crimson sacred halo
    b.push_disc(0.0, 0.0, 21.0, 24, [2.10, 0.45, 1.65, 0.55], [0.45, 0.08, 0.65, 0.0]);
    // Bright white outer crystal ring
    b.push_ring(12.2, 14.2, 28, [3.0, 2.95, 3.0, 0.96]);
    // Base white pearl disc
    b.push_disc(0.0, 0.0, 12.4, 28, [2.95, 2.95, 3.0, 1.0], [2.65, 2.65, 2.85, 1.0]);
    // Crimson Yang half (right semicircle)
    let crimson = [2.75, 0.22, 0.36, 1.0];
    let white = [2.95, 2.95, 3.0, 1.0];
    let segs = 14_usize;
    for i in 0..segs {
        let a0 = -std::f32::consts::FRAC_PI_2 + (i as f32 / segs as f32) * std::f32::consts::PI;
        let a1 = -std::f32::consts::FRAC_PI_2 + ((i + 1) as f32 / segs as f32) * std::f32::consts::PI;
        b.push_tri([0.0, 0.0], [a0.cos() * 12.2, a0.sin() * 12.2], [a1.cos() * 12.2, a1.sin() * 12.2], crimson);
    }
    // Classic S-curve lobes + contrasting inner eyes
    b.push_disc(0.0, 6.1, 6.1, 18, crimson, crimson);
    b.push_disc(0.0, -6.1, 6.1, 18, white, white);
    b.push_disc(0.0, 6.1, 2.1, 12, white, white);
    b.push_disc(0.0, -6.1, 2.1, 12, crimson, crimson);
    b.build()
}

/// Marisa Kirisame silhouette: signature oversized pointed black witch hat with white ribbon bow,
/// golden blonde hair with side braid, black-and-white apron dress, and glowing octagonal Mini-Hakkero (IN Stage 4B).
fn make_boss_marisa_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Radiant golden-starlight aura & crisp starlight halo
    b.push_disc(0.0, 2.0, 44.0, 36, [2.15, 1.72, 0.35, 0.48], [0.55, 0.25, 0.85, 0.0]);
    b.push_ring(28.5, 31.5, 36, [3.0, 2.75, 1.45, 0.86]);
    // Golden blonde hair & left side braid
    let blonde = [2.95, 2.35, 0.45, 1.0];
    let blonde_dark = [2.25, 1.65, 0.22, 1.0];
    b.push_quad([-11.0, 14.5], [11.0, 14.5], [13.5, 0.5], [-13.5, 0.5], blonde_dark);
    b.push_quad([-11.5, 10.0], [-7.5, 10.0], [-9.2, -5.5], [-13.0, -5.5], blonde);
    // Black witch skirt & crisp white front apron with ruffled hem
    let noir = [0.10, 0.10, 0.15, 1.0];
    let white = [2.95, 2.95, 3.0, 1.0];
    b.push_tri([0.0, 10.0], [-18.5, -21.0], [18.5, -21.0], noir);
    b.push_tri([0.0, 7.0], [-11.5, -20.5], [11.5, -20.5], white);
    b.push_quad([-17.8, -21.0], [17.8, -21.0], [16.5, -18.2], [-16.5, -18.2], white);
    // Black waistcoat, white puffed sleeves & gold chest ribbon
    b.push_quad([-9.8, 9.5], [9.8, 9.5], [8.2, -1.0], [-8.2, -1.0], noir);
    b.push_disc(-12.2, 4.5, 5.2, 14, white, white);
    b.push_disc(12.2, 4.5, 5.2, 14, white, white);
    b.push_quad([-4.5, 5.5], [4.5, 5.5], [3.8, 2.5], [-3.8, 2.5], [3.0, 2.25, 0.28, 1.0]);
    // Head
    b.push_disc(0.0, 14.2, 6.8, 16, [2.58, 2.24, 2.08, 1.0], [2.28, 1.94, 1.80, 1.0]);
    b.push_disc(0.0, 16.5, 7.2, 16, blonde, blonde_dark);
    // Oversized pointed black witch hat: wide sweeping brim + tall crooked cone + white bow
    b.push_quad([-22.5, 19.0], [22.5, 19.0], [18.5, 15.2], [-18.5, 15.2], noir);
    b.push_tri([-11.5, 18.5], [11.5, 18.5], [3.5, 35.5], noir);
    b.push_quad([-9.5, 20.8], [9.5, 20.8], [8.6, 18.4], [-8.6, 18.4], white);
    b.push_tri([-1.5, 20.0], [-11.5, 24.5], [-10.0, 17.2], white);
    b.push_tri([1.5, 20.0], [11.5, 24.5], [10.0, 17.2], white);
    // Floating glowing octagonal Mini-Hakkero (八卦炉) to her right!
    let hx = 21.5_f32;
    let hy = 3.5_f32;
    b.push_disc(hx, hy, 12.5, 16, [3.0, 2.65, 0.72, 0.72], [2.4, 1.2, 0.2, 0.0]);
    b.push_disc(hx, hy, 7.6, 8, [3.0, 2.45, 0.45, 1.0], [2.85, 2.15, 0.35, 1.0]);
    b.push_disc(hx, hy, 5.6, 8, [0.18, 0.16, 0.24, 1.0], [0.12, 0.10, 0.18, 1.0]);
    b.push_disc(hx, hy, 3.0, 12, [3.2, 3.2, 3.0, 1.0], [3.0, 2.6, 0.8, 0.92]);
    b.build()
}

/// Golden Mini-Hakkero magic ring familiar orbiting Marisa in Milky Way (milky_way_in.png).
fn make_hakkero_ring_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let gold_hi = [3.0, 2.45, 0.55, 0.98];
    let gold_mid = [2.45, 1.55, 0.22, 0.88];
    // Warm golden aura
    b.push_disc(0.0, 0.0, 20.5, 24, [2.45, 1.65, 0.32, 0.46], [1.4, 0.65, 0.10, 0.0]);
    // Outer & inner luminous golden magic rings (exact match to milky_way_in.png!)
    b.push_ring(11.4, 13.8, 28, gold_hi);
    b.push_ring(7.6, 9.2, 24, gold_mid);
    // Octagonal Bagua rune ticks between the two rings
    for k in 0..8 {
        let a = (k as f32 / 8.0) * TAU;
        let (ca, sa) = (a.cos(), a.sin());
        b.push_line([ca * 8.2, sa * 8.2], [ca * 12.6, sa * 12.6], 1.4, gold_hi);
    }
    b.build()
}

/// Cirno silhouette: 6 crystalline translucent ice-blue wings, cobalt-blue dress with white hem
/// & pinafore, ice-blue bob hair, and oversized white/ice hair ribbon (EoSD Stage 2).
fn make_boss_cirno_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Cool glacial-cyan aura & frost halo
    b.push_disc(0.0, 2.0, 43.0, 36, [0.42, 1.65, 2.85, 0.44], [0.10, 0.45, 1.25, 0.0]);
    b.push_ring(27.5, 30.2, 36, [1.55, 2.55, 3.1, 0.78]);

    // 6 sharp crystalline ice-blue icicle wings (3 per side: upper, middle, lower)
    let wing_outer = [0.48, 1.75, 3.05, 0.88];
    let wing_core = [2.35, 2.85, 3.15, 0.96];
    let wing_angles: [(f32, f32, f32); 3] = [
        (0.42, 31.0, 5.0),   // upper wing
        (0.04, 34.0, 5.5),   // middle wing
        (-0.34, 29.0, 4.8),  // lower wing
    ];
    for &(ang, len, half_w) in &wing_angles {
        for &side in &[-1.0_f32, 1.0_f32] {
            let ax = ang.cos() * side;
            let ay = ang.sin();
            let px = -ay * side;
            let py = ax * side;
            let base = [side * 7.5, 5.0 + ay * 4.0];
            let mid = [base[0] + ax * (len * 0.42), base[1] + ay * (len * 0.42)];
            let tip = [base[0] + ax * len, base[1] + ay * len];
            let lpt = [mid[0] + px * half_w, mid[1] + py * half_w];
            let rpt = [mid[0] - px * half_w, mid[1] - py * half_w];
            b.push_tri(base, lpt, tip, wing_outer);
            b.push_tri(base, tip, rpt, wing_outer);
            // Bright icy inner facet
            let ilpt = [mid[0] + px * (half_w * 0.42), mid[1] + py * (half_w * 0.42)];
            let irpt = [mid[0] - px * (half_w * 0.42), mid[1] - py * (half_w * 0.42)];
            let itip = [base[0] + ax * (len * 0.82), base[1] + ay * (len * 0.82)];
            b.push_tri(base, ilpt, itip, wing_core);
            b.push_tri(base, itip, irpt, wing_core);
        }
    }

    // Cobalt-blue dress with crisp white skirt trim & ruffled hem
    let dress_blue = [0.18, 0.42, 2.45, 1.0];
    let dress_deep = [0.10, 0.22, 1.55, 1.0];
    let white = [2.95, 3.0, 3.1, 1.0];
    let hair = [0.82, 1.95, 3.0, 1.0];
    let hair_hi = [1.45, 2.45, 3.1, 1.0];
    let ribbon_red = [2.85, 0.30, 0.45, 1.0];

    b.push_tri([0.0, 9.5], [-17.5, -20.5], [17.5, -20.5], dress_blue);
    b.push_quad([-17.2, -20.5], [17.2, -20.5], [15.8, -17.6], [-15.8, -17.6], white);
    b.push_tri([0.0, 6.5], [-8.8, -18.5], [8.8, -18.5], dress_deep);
    // White blouse collar, puffed sleeves & crimson neck ribbon
    b.push_quad([-8.5, 9.2], [8.5, 9.2], [7.2, 1.0], [-7.2, 1.0], dress_blue);
    b.push_quad([-6.2, 9.8], [6.2, 9.8], [5.2, 6.2], [-5.2, 6.2], white);
    b.push_disc(-11.2, 5.2, 4.8, 14, white, white);
    b.push_disc(11.2, 5.2, 4.8, 14, white, white);
    b.push_quad([-3.8, 6.4], [3.8, 6.4], [3.2, 4.0], [-3.2, 4.0], ribbon_red);
    // Head & short ice-blue bob hair
    b.push_disc(0.0, 14.5, 6.5, 16, [2.58, 2.26, 2.12, 1.0], [2.28, 1.96, 1.84, 1.0]);
    b.push_disc(0.0, 17.0, 7.6, 16, hair_hi, hair);
    b.push_quad([-8.2, 17.0], [-4.8, 17.0], [-5.6, 10.2], [-9.2, 10.2], hair);
    b.push_quad([4.8, 17.0], [8.2, 17.0], [9.2, 10.2], [5.6, 10.2], hair);
    // Oversized crisp white/ice hair bow on top
    b.push_tri([-1.2, 22.8], [-11.5, 27.2], [-10.0, 19.6], white);
    b.push_tri([1.2, 22.8], [11.5, 27.2], [10.0, 19.6], white);
    b.push_disc(0.0, 22.8, 2.6, 12, [1.85, 2.65, 3.1, 1.0], white);
    b.build()
}

/// Violet-white diamond frost sigil familiar orbiting Cirno (icicle_fall.jpg / hailstorm.jpg).
fn make_ice_sigil_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let violet = [1.85, 1.55, 3.05, 0.94];
    let ice = [2.65, 2.95, 3.15, 0.98];
    b.push_disc(0.0, 0.0, 15.0, 20, [1.15, 1.35, 2.55, 0.38], [0.55, 0.75, 1.85, 0.0]);
    // Outer rotated square diamond frame
    let r = 10.2_f32;
    let pts = [[0.0, r], [r, 0.0], [0.0, -r], [-r, 0.0]];
    for k in 0..4 {
        b.push_line(pts[k], pts[(k + 1) % 4], 1.7, violet);
    }
    // Inner frost cross star
    let ir = 6.2_f32;
    b.push_line([-ir, 0.0], [ir, 0.0], 1.5, ice);
    b.push_line([0.0, -ir], [0.0, ir], 1.5, ice);
    b.push_disc(0.0, 0.0, 2.4, 12, ice, violet);
    b.build()
}

/// Youmu Konpaku silhouette (PCB Stage 5): silver-white bob hair, dark-green bow, white collared
/// blouse, forest-teal pleated skirt/vest, and gleaming long katana Roukanken angled across her side.
fn make_boss_youmu_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let teal = [0.16, 0.88, 0.72, 1.0];
    let teal_dark = [0.09, 0.48, 0.42, 1.0];
    let white = [2.45, 2.52, 2.65, 1.0];
    let silver = [2.15, 2.28, 2.45, 1.0];
    let blade = [2.75, 2.95, 3.15, 1.0];
    let gold = [2.75, 2.15, 0.45, 1.0];
    let ribbon_dark = [0.08, 0.24, 0.22, 1.0];

    // Luminous silver-jade Netherworld aura behind Youmu
    b.push_disc(0.0, 0.0, 38.0, 30, [0.42, 1.55, 1.42, 0.45], [0.14, 0.32, 0.48, 0.0]);
    b.push_ring(26.5, 28.4, 32, [1.85, 2.35, 2.65, 0.55]);

    // Iconic long katana Roukanken (楼观剑) sweeping diagonally from lower-left to upper-right
    b.push_line([-22.0, -14.0], [32.0, 16.0], 2.5, blade);
    b.push_line([-21.0, -13.5], [31.5, 15.8], 1.1, [3.2, 3.2, 3.3, 1.0]);
    // Hilt & golden tsuba guard
    b.push_line([-26.0, -16.2], [-15.5, -10.4], 3.0, ribbon_dark);
    b.push_disc(-15.5, -10.4, 2.8, 10, gold, [1.4, 0.9, 0.2, 1.0]);

    // Deep forest-teal pleated skirt with crisp white hem & tiny phantom-crest dots
    b.push_tri([0.0, 7.0], [-16.0, -19.5], [16.0, -19.5], teal_dark);
    b.push_tri([0.0, 5.5], [-13.5, -17.5], [13.5, -17.5], teal);
    b.push_quad([-15.8, -19.5], [15.8, -19.5], [14.5, -16.8], [-14.5, -16.8], white);

    // Crisp white collared blouse & forest-teal vest + black ribbon tie
    b.push_quad([-10.5, 11.5], [10.5, 11.5], [9.0, -2.5], [-9.0, -2.5], white);
    b.push_quad([-7.2, 10.2], [7.2, 10.2], [7.8, -2.5], [-7.8, -2.5], teal_dark);
    b.push_tri([0.0, 9.8], [-5.2, 4.0], [5.2, 4.0], white);
    b.push_tri([0.0, 7.6], [-2.2, 2.2], [2.2, 2.2], ribbon_dark);

    // Short silver-white bob hair & face
    b.push_disc(0.0, 15.2, 8.2, 18, silver, [1.55, 1.72, 1.92, 1.0]);
    b.push_quad([-8.4, 15.8], [-5.4, 15.8], [-6.6, 8.5], [-9.2, 9.2], silver);
    b.push_quad([5.4, 15.8], [8.4, 15.8], [9.2, 9.2], [6.6, 8.5], silver);

    // Iconic dark-green ribbon hairband & bow on top
    b.push_quad([-7.5, 20.0], [7.5, 20.0], [6.8, 22.0], [-6.8, 22.0], ribbon_dark);
    b.push_tri([-2.0, 22.2], [-10.5, 26.2], [-8.8, 19.6], teal_dark);
    b.push_tri([2.0, 22.2], [10.5, 26.2], [8.8, 19.6], teal_dark);
    b.build()
}

/// Floating ghostly half-phantom Myon (半灵) orbiting beside Youmu Konpaku.
fn make_myon_phantom_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let glow_outer = [1.05, 1.95, 2.35, 0.34];
    let glow_mid = [1.85, 2.45, 2.85, 0.72];
    let core = [3.15, 3.20, 3.30, 1.0];
    b.push_disc(0.0, 0.0, 17.5, 22, glow_outer, [0.4, 1.2, 1.8, 0.0]);
    // Soft wispy phantom tail curling gently upward-left
    b.push_tri([0.0, 7.0], [-14.0, 15.0], [-5.0, 1.0], glow_mid);
    b.push_tri([-4.0, 8.0], [-18.5, 18.5], [-10.0, 8.5], glow_outer);
    b.push_disc(0.0, 0.0, 9.5, 20, core, glow_mid);
    b.push_disc(0.8, -0.5, 5.2, 16, core, core);
    b.build()
}

/// Ran Yakumo silhouette (PCB Extra Boss): nine luminous golden fox tails fanned out behind her,
/// cobalt-blue & white shikigami tabard with red front talisman strip, golden bob hair, and her
/// iconic white mobcap with twin pointed fox ears & crimson-gold ribbons.
fn make_boss_ran_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let tail_gold = [2.65, 2.02, 0.42, 0.94];
    let tail_tip = [3.10, 2.88, 1.85, 0.96];
    let cobalt = [0.22, 0.46, 2.35, 1.0];
    let indigo = [0.14, 0.22, 1.15, 1.0];
    let white = [2.55, 2.55, 2.65, 1.0];
    let gold_hair = [2.75, 2.15, 0.58, 1.0];
    let crimson = [2.85, 0.24, 0.34, 1.0];
    let violet_trim = [1.45, 0.35, 2.25, 1.0];

    // Warm golden-amber nine-tails aura
    b.push_disc(0.0, 0.0, 42.0, 32, [2.15, 1.45, 0.35, 0.36], [1.2, 0.45, 0.12, 0.0]);

    // Nine iconic golden fox tails fanning in a grand semi-circle behind Ran
    for i in 0..9 {
        let t = (i as f32) / 8.0 - 0.5; // -0.5 .. +0.5
        let ang = std::f32::consts::FRAC_PI_2 + t * 2.45;
        let (ca, sa) = (ang.cos(), ang.sin());
        let (px, py) = (-sa, ca);
        let len = if i == 4 { 34.0 } else { 30.0 + (1.0 - t.abs() * 1.4) * 5.0 };
        let w = 4.6;
        let base = [ca * 6.0, sa * 6.0 - 4.0];
        let mid_l = [ca * (len * 0.58) + px * w, sa * (len * 0.58) + py * w - 4.0];
        let mid_r = [ca * (len * 0.58) - px * w, sa * (len * 0.58) - py * w - 4.0];
        let tip = [ca * len, sa * len - 4.0];
        b.push_tri(base, mid_l, tip, tail_gold);
        b.push_tri(base, tip, mid_r, tail_gold);
        b.push_disc(tip[0] * 0.92, tip[1] * 0.92, 2.4, 8, tail_tip, tail_gold);
    }

    // Cobalt-blue & white shikigami dress + flared skirt with gold border
    b.push_tri([0.0, 7.5], [-17.5, -20.0], [17.5, -20.0], indigo);
    b.push_tri([0.0, 6.0], [-14.2, -18.0], [14.2, -18.0], cobalt);
    // White front apron panel & golden-red talisman strip down the center
    b.push_quad([-6.8, 9.0], [6.8, 9.0], [8.5, -18.5], [-8.5, -18.5], white);
    b.push_quad([-2.4, 8.2], [2.4, 8.2], [2.4, -14.5], [-2.4, -14.5], crimson);
    b.push_line([0.0, 7.2], [0.0, -13.5], 0.9, gold_hair);

    // Wide white blouse sleeves
    b.push_quad([-15.5, 9.5], [-7.5, 10.5], [-8.0, 1.0], [-16.5, 2.0], white);
    b.push_quad([7.5, 10.5], [15.5, 9.5], [16.5, 2.0], [8.0, 1.0], white);

    // Golden hair & face
    b.push_disc(0.0, 14.8, 8.0, 18, gold_hair, [2.1, 1.55, 0.35, 1.0]);
    b.push_quad([-8.8, 15.2], [-5.8, 15.2], [-7.2, 7.5], [-9.6, 8.2], gold_hair);
    b.push_quad([5.8, 15.2], [8.8, 15.2], [9.6, 8.2], [7.2, 7.5], gold_hair);

    // Iconic white mobcap with violet cross-band & twin fox ears poking up!
    b.push_disc(0.0, 20.5, 9.2, 18, white, [1.85, 1.92, 2.25, 1.0]);
    b.push_quad([-9.2, 19.2], [9.2, 19.2], [8.6, 21.4], [-8.6, 21.4], violet_trim);
    // Left & right pointed fox ears inside mobcap
    b.push_tri([-9.0, 21.5], [-3.2, 22.8], [-11.5, 31.0], white);
    b.push_tri([-8.2, 22.5], [-4.5, 23.2], [-10.0, 29.0], tail_gold);
    b.push_tri([3.2, 22.8], [9.0, 21.5], [11.5, 31.0], white);
    b.push_tri([4.5, 23.2], [8.2, 22.5], [10.0, 29.0], tail_gold);
    // Crimson talisman ribbon in the center of her hat
    b.push_quad([-2.2, 22.8], [2.2, 22.8], [1.8, 17.5], [-1.8, 17.5], crimson);
    b.build()
}

/// Spinning luminous square shikigami talisman seal (式札) orbiting Ran Yakumo.
fn make_shikigami_seal_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let glow = [2.45, 0.72, 1.85, 0.48];
    let frame = [2.95, 2.45, 2.75, 0.96];
    let inner = [2.65, 0.32, 0.65, 0.92];
    b.push_disc(0.0, 0.0, 16.5, 20, glow, [1.2, 0.2, 0.9, 0.0]);
    // Outer square charm border (rotated 45 deg looks like PCB shikigami seals)
    let r = 11.5;
    b.push_line([-r, -r], [r, -r], 1.8, frame);
    b.push_line([r, -r], [r, r], 1.8, frame);
    b.push_line([r, r], [-r, r], 1.8, frame);
    b.push_line([-r, r], [-r, -r], 1.8, frame);
    // Inner crimson seal square + sacred cross
    let ri = 7.2;
    b.push_line([-ri, -ri], [ri, -ri], 1.2, inner);
    b.push_line([ri, -ri], [ri, ri], 1.2, inner);
    b.push_line([ri, ri], [-ri, ri], 1.2, inner);
    b.push_line([-ri, ri], [-ri, -ri], 1.2, inner);
    b.push_line([-4.5, 0.0], [4.5, 0.0], 1.1, frame);
    b.push_line([0.0, -4.5], [0.0, 4.5], 1.1, frame);
    b.build()
}

/// Eirin Yagokoro silhouette (IN Stage 6A Final Boss): long silver-white braid, navy apothecary nurse
/// cap with crimson cross & silver constellations, checkered crimson/midnight-navy tunic & skirt with
/// white frog-button clasps & bagua hem, giant curved celestial bow & silver-tipped arrow.
fn make_boss_eirin_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let crimson = [2.45, 0.18, 0.28, 1.0];
    let crimson_hi = [2.85, 0.36, 0.44, 1.0];
    let navy = [0.10, 0.12, 0.28, 1.0];
    let indigo_sheen = [0.22, 0.28, 0.68, 0.96];
    let silver = [2.55, 2.62, 2.82, 1.0];
    let silver_dim = [1.75, 1.88, 2.25, 0.96];
    let white = [2.90, 2.92, 3.00, 1.0];
    let ribbon_pink = [2.75, 1.45, 1.72, 0.96];
    let bow_dark = [0.35, 0.42, 0.72, 0.98];

    // Serene lunar-indigo & rose-crimson celestial aura
    b.push_disc(0.0, 2.0, 43.0, 32, [1.45, 0.42, 1.55, 0.34], [0.32, 0.16, 0.92, 0.0]);
    b.push_ring(28.5, 30.8, 36, [2.35, 0.48, 0.88, 0.62]);

    // Giant curved celestial bow sweeping from upper-left down to lower-right!
    let bow_pts: [[f32; 2]; 7] = [
        [-24.5, 25.5],
        [-27.5, 12.0],
        [-24.0, -2.5],
        [-14.5, -12.5],
        [-1.0, -16.2],
        [12.5, -16.0],
        [21.0, -14.5],
    ];
    for i in 0..(bow_pts.len() - 1) {
        b.push_line(bow_pts[i], bow_pts[i + 1], 2.2, bow_dark);
        b.push_line(bow_pts[i], bow_pts[i + 1], 0.9, silver);
    }
    // Delicate pink-white ribbon knots at both bow tips
    b.push_disc(-24.5, 25.5, 3.2, 10, white, ribbon_pink);
    b.push_disc(21.0, -14.5, 2.8, 10, white, ribbon_pink);

    // Long celestial arrow held diagonally on her right (viewer's right)
    b.push_line([10.5, -11.5], [27.5, 12.5], 1.7, silver);
    // Silver-crimson arrowhead at upper tip + fletching at lower end
    b.push_tri([27.5, 12.5], [22.8, 10.6], [25.6, 7.6], crimson_hi);
    b.push_disc(24.8, 9.2, 2.3, 8, white, ribbon_pink);
    b.push_tri([10.5, -11.5], [7.2, -9.8], [13.2, -14.0], white);

    // Long silver-white braid cascading over her right shoulder (viewer's left)
    b.push_quad([-12.5, 16.5], [-4.5, 16.5], [-9.2, 1.5], [-15.2, 3.0], silver_dim);
    b.push_disc(-11.2, 10.5, 4.6, 12, silver, silver_dim);
    b.push_disc(-12.5, 4.5, 3.8, 12, silver, silver_dim);

    // Checkered lower flared skirt: midnight-navy (viewer's left) + crimson (viewer's right)
    b.push_quad([-10.5, -2.0], [0.0, -2.0], [0.0, -21.0], [-16.2, -21.0], navy);
    b.push_quad([0.0, -2.0], [10.5, -2.0], [16.2, -21.0], [0.0, -21.0], crimson);
    // Subtle indigo constellation sheen on navy half & ruffled white bottom hem
    b.push_quad([-9.2, -4.0], [-1.0, -4.0], [-1.0, -18.5], [-13.5, -18.5], indigo_sheen);
    b.push_quad([-16.8, -21.0], [16.8, -21.0], [15.8, -18.8], [-15.8, -18.8], white);
    // Tiny bagua trigram accent lines near hem
    b.push_line([-12.0, -16.8], [-6.5, -16.8], 1.0, crimson_hi);
    b.push_line([6.5, -16.8], [12.0, -16.8], 1.0, navy);

    // Checkered upper bodice: crimson (viewer's left) + midnight-navy (viewer's right)
    b.push_quad([-12.2, 10.0], [0.0, 10.0], [0.0, -2.0], [-10.5, -2.0], crimson);
    b.push_quad([0.0, 10.0], [12.2, 10.0], [10.5, -2.0], [0.0, -2.0], navy);
    // White waist sash, Mandarin collar & central horizontal white frog-button clasps
    b.push_quad([-10.8, -0.6], [10.8, -0.6], [10.8, -2.8], [-10.8, -2.8], white);
    b.push_quad([-4.6, 11.4], [4.6, 11.4], [3.6, 8.6], [-3.6, 8.6], white);
    for row in 0..4 {
        let y = 7.4 - row as f32 * 2.2;
        b.push_line([-2.4, y], [2.4, y], 0.95, white);
    }

    // Head & silver bangs
    b.push_disc(0.0, 15.2, 7.6, 18, [2.45, 2.22, 2.12, 1.0], [2.15, 1.88, 1.80, 1.0]);
    b.push_disc(0.0, 17.4, 8.0, 18, silver, silver_dim);
    b.push_quad([-8.4, 16.8], [-5.2, 16.8], [-6.0, 9.2], [-8.8, 10.0], silver);
    b.push_quad([5.2, 16.8], [8.4, 16.8], [8.8, 10.0], [6.0, 9.2], silver);

    // Iconic navy apothecary nurse cap with bold crimson cross (+) & constellation stars
    b.push_tri([-11.0, 21.0], [11.0, 21.0], [0.0, 29.8], navy);
    b.push_quad([-9.6, 19.6], [9.6, 19.6], [11.0, 22.0], [-11.0, 22.0], navy);
    // Bold crimson medical cross in the center of the cap
    b.push_quad([-1.7, 26.8], [1.7, 26.8], [1.7, 21.2], [-1.7, 21.2], crimson_hi);
    b.push_quad([-4.4, 25.0], [4.4, 25.0], [4.4, 23.0], [-4.4, 23.0], crimson_hi);
    // Tiny silver constellation star dots flanking the cross
    b.push_disc(-6.2, 23.2, 1.0, 6, white, silver);
    b.push_disc(6.2, 23.2, 1.0, 6, white, silver);
    b.build()
}

/// Orbiting astronomical astrolabe familiar (天文密葬法 惑星星盘) surrounding Eirin Yagokoro.
fn make_lunar_seal_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let rose = [2.65, 0.42, 1.12, 0.92];
    let cobalt = [0.48, 1.15, 2.95, 0.96];
    let core = [3.05, 3.08, 3.15, 1.0];
    b.push_disc(0.0, 0.0, 15.5, 20, [1.85, 0.42, 1.35, 0.44], [0.45, 0.18, 1.25, 0.0]);
    b.push_ring(10.8, 12.6, 24, rose);
    b.push_ring(6.2, 7.6, 20, cobalt);
    b.push_disc(0.0, 0.0, 3.8, 14, core, cobalt);
    // 4 cardinal astronomical reticle ticks
    for k in 0..4 {
        let a = (k as f32 / 4.0) * TAU;
        let (ca, sa) = (a.cos(), a.sin());
        b.push_line([ca * 7.6, sa * 7.6], [ca * 13.6, sa * 13.6], 1.2, core);
    }
    b.build()
}

/// Satori Komeiji silhouette (SA Stage 4 Boss): lavender-rose wavy bob hair with black headband &
/// golden heart clip, pale sky-blue blouse with pink ruffled collar/cuffs & golden heart buttons,
/// rose-pink flared skirt, and her iconic crimson Third Eye with looping crimson & gold optic cords!
fn make_boss_satori_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let hair_lav = [2.25, 1.12, 2.25, 1.0];
    let hair_deep = [1.55, 0.58, 1.65, 1.0];
    let blouse_blue = [0.78, 1.18, 1.55, 1.0];
    let blouse_shade = [0.46, 0.72, 1.05, 1.0];
    let skirt_pink = [2.65, 1.72, 2.02, 1.0];
    let skirt_rose = [2.25, 1.18, 1.55, 0.96];
    let eye_crimson = [2.85, 0.16, 0.34, 1.0];
    let cord_red = [2.65, 0.28, 0.42, 0.96];
    let cord_gold = [2.85, 2.35, 0.45, 0.96];
    let dark = [0.10, 0.08, 0.16, 1.0];
    let white = [2.85, 2.82, 2.92, 1.0];

    // Hypnotic crimson-magenta subconscious aura
    b.push_disc(0.0, 2.0, 44.0, 32, [2.15, 0.26, 1.15, 0.38], [0.85, 0.10, 0.55, 0.0]);
    b.push_ring(28.0, 30.2, 36, [2.55, 0.38, 1.25, 0.65]);

    // Looping golden & crimson optic cords fanning behind her shoulders
    let left_loop: [[f32; 2]; 5] = [[-5.0, 4.0], [-19.0, 12.0], [-24.0, 2.0], [-17.0, -7.0], [-8.0, -2.0]];
    let right_loop: [[f32; 2]; 5] = [[5.0, 4.0], [18.0, 14.0], [25.0, 3.0], [19.0, -7.5], [9.5, -2.5]];
    for i in 0..4 {
        b.push_line(left_loop[i], left_loop[i + 1], 1.7, cord_gold);
        b.push_line(right_loop[i], right_loop[i + 1], 1.7, cord_gold);
    }
    b.push_line([-5.0, 4.5], [-15.0, 18.0], 1.5, cord_red);
    b.push_line([5.0, 4.5], [14.5, 19.0], 1.5, cord_red);
    b.push_line([14.5, 19.0], [6.0, 22.5], 1.4, cord_gold);

    // Flared rose-pink skirt with darker rose petal hem
    b.push_tri([0.0, 4.5], [-18.5, -21.0], [18.5, -21.0], skirt_pink);
    b.push_quad([-18.5, -21.0], [18.5, -21.0], [15.5, -15.5], [-15.5, -15.5], skirt_rose);

    // Pale sky-blue blouse & puffed sleeves with pink ruffled cuffs
    b.push_quad([-10.5, 10.2], [10.5, 10.2], [11.8, -4.5], [-11.8, -4.5], blouse_blue);
    b.push_quad([-16.5, 8.8], [-9.2, 9.6], [-10.0, 0.5], [-17.2, 1.5], blouse_shade);
    b.push_quad([9.2, 9.6], [16.5, 8.8], [17.2, 1.5], [10.0, 0.5], blouse_shade);
    b.push_quad([-18.0, 1.8], [-10.2, 0.8], [-10.8, -2.2], [-18.8, -1.2], skirt_pink);
    b.push_quad([10.2, 0.8], [18.0, 1.8], [18.8, -1.2], [10.8, -2.2], skirt_pink);

    // Pink ruffled collar & vertical golden heart buttons
    b.push_tri([0.0, 11.2], [-6.2, 6.2], [6.2, 6.2], skirt_pink);
    for row in 0..3 {
        b.push_disc(-1.2, -0.8 - row as f32 * 3.0, 1.4, 8, cord_gold, cord_gold);
    }

    // Iconic crimson Third Eye centerpiece right on her chest!
    b.push_disc(0.0, 4.2, 5.4, 18, eye_crimson, [1.55, 0.08, 0.22, 1.0]);
    b.push_disc(0.0, 4.2, 2.3, 12, dark, dark);
    b.push_disc(-1.2, 5.3, 1.1, 8, white, white);
    // Crimson cord loops emerging from the Third Eye
    b.push_line([0.0, -1.2], [0.0, -8.5], 1.5, cord_red);
    b.push_disc(-1.0, -9.2, 2.2, 8, cord_gold, cord_gold);
    b.push_disc(17.5, -5.2, 2.2, 8, cord_gold, cord_gold);

    // Head & wavy lavender-rose bob hair
    b.push_disc(0.0, 16.0, 7.6, 18, [2.52, 2.36, 2.38, 1.0], [2.22, 2.02, 2.10, 1.0]);
    b.push_disc(0.0, 18.8, 9.2, 18, hair_lav, hair_deep);
    b.push_disc(-8.2, 15.2, 4.4, 12, hair_lav, hair_deep);
    b.push_disc(8.2, 15.2, 4.4, 12, hair_lav, hair_deep);
    // Black headband + iconic golden heart hairclip
    b.push_line([-8.2, 22.0], [8.2, 22.0], 2.0, dark);
    b.push_disc(6.0, 22.8, 2.6, 10, cord_gold, cord_gold);
    b.build()
}

/// Orbiting crimson-magenta Third Eye familiar (第三の眼) surrounding Satori Komeiji.
fn make_third_eye_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 15.5, 22, [2.45, 0.28, 1.12, 0.50], [1.10, 0.08, 0.45, 0.0]);
    b.push_ring(9.8, 12.2, 24, [2.85, 0.36, 1.25, 0.94]);
    b.push_disc(0.0, 0.0, 8.6, 20, [2.75, 0.16, 0.36, 0.98], [1.65, 0.06, 0.22, 0.95]);
    // Almond pupil + white specular catchlight
    b.push_disc(0.0, 0.0, 3.6, 14, [0.08, 0.04, 0.12, 1.0], [0.08, 0.04, 0.12, 1.0]);
    b.push_disc(-1.8, 2.0, 1.6, 8, [3.05, 3.05, 3.15, 1.0], [2.4, 2.2, 2.6, 0.0]);
    b.build()
}

/// Kanako Yasaka silhouette (MoF Stage 6 Final Boss): giant twisted straw Shimenawa ring halo
/// with 4 white zig-zag Shide paper talismans, 4 radiating wooden Onbashira pillars behind her,
/// fluffy periwinkle-indigo bob hair with crimson autumn maple leaf, bright crimson tunic with
/// sacred Yata-no-Kagami mirror centerpiece & golden bell cord, white puffed sleeves, and deep
/// maroon-and-crimson floral long skirt!
fn make_boss_kanako_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let straw_hi = [2.15, 1.58, 0.72, 1.0];
    let straw_lo = [1.05, 0.68, 0.28, 1.0];
    let shide_white = [2.75, 2.78, 2.90, 0.96];
    let pillar_hi = [1.75, 1.68, 1.62, 0.95];
    let pillar_lo = [0.78, 0.72, 0.70, 0.95];
    let hair_hi = [1.22, 1.18, 2.85, 1.0];
    let hair_lo = [0.58, 0.48, 2.15, 1.0];
    let tunic_red = [2.65, 0.18, 0.22, 1.0];
    let skirt_dark = [0.58, 0.07, 0.12, 1.0];
    let skirt_trim = [2.45, 0.28, 0.30, 0.98];
    let gold = [2.85, 2.25, 0.55, 1.0];
    let dark = [0.12, 0.08, 0.14, 1.0];

    // Divine Moriya autumn-crimson & silver-moon aura
    b.push_disc(0.0, 4.0, 46.0, 34, [2.15, 0.42, 0.28, 0.36], [0.75, 0.14, 0.22, 0.0]);

    // 4 angled sacred Onbashira pillars fanning outward behind Kanako (2 left, 2 right)
    let pillars: [([f32; 2], [f32; 2]); 4] = [
        ([-8.0, 6.0], [-36.0, 26.0]),
        ([8.0, 6.0], [36.0, 26.0]),
        ([-10.0, -2.0], [-39.0, 12.0]),
        ([10.0, -2.0], [39.0, 12.0]),
    ];
    for (p0, p1) in pillars {
        b.push_line(p0, p1, 3.0, pillar_lo);
        b.push_line(p0, p1, 1.5, pillar_hi);
        b.push_disc(p1[0], p1[1], 3.1, 10, shide_white, pillar_hi);
    }

    // Iconic giant twisted straw Shimenawa halo arching high behind Kanako
    let segs: usize = 28;
    let cx: f32 = 0.0;
    let cy: f32 = 16.0;
    let rx: f32 = 25.0;
    let ry: f32 = 22.0;
    for i in 0..segs {
        let a0: f32 = -0.35 + (i as f32 / segs as f32) * (std::f32::consts::PI + 0.70);
        let a1: f32 = -0.35 + ((i + 1) as f32 / segs as f32) * (std::f32::consts::PI + 0.70);
        let p0 = [cx + a0.cos() * rx, cy + a0.sin() * ry];
        let p1 = [cx + a1.cos() * rx, cy + a1.sin() * ry];
        let col = if i % 2 == 0 { straw_hi } else { straw_lo };
        b.push_line(p0, p1, 4.2, col);
    }
    // 4 crisp white zig-zag Shide paper talismans dangling from the Shimenawa
    for &sx in &[-15.5_f32, -7.0, 7.0, 15.5] {
        let top_y: f32 = if sx.abs() > 10.0 { 30.0 } else { 35.5 };
        b.push_quad([sx - 1.8, top_y], [sx + 1.8, top_y], [sx + 2.4, top_y - 7.5], [sx - 1.2, top_y - 7.5], shide_white);
        b.push_quad([sx - 2.4, top_y - 7.0], [sx + 1.4, top_y - 7.0], [sx + 1.8, top_y - 14.0], [sx - 2.0, top_y - 14.0], shide_white);
    }

    // Deep maroon long skirt with crimson floral border hem
    b.push_tri([0.0, 4.5], [-20.0, -22.0], [20.0, -22.0], skirt_dark);
    b.push_quad([-20.0, -22.0], [20.0, -22.0], [17.2, -16.2], [-17.2, -16.2], skirt_trim);
    // Golden straw waist rope
    b.push_line([-11.5, -4.0], [11.5, -4.0], 1.7, straw_hi);

    // Bright crimson deity tunic & white puffed sleeves
    b.push_quad([-10.8, 10.5], [10.8, 10.5], [11.4, -4.0], [-11.4, -4.0], tunic_red);
    b.push_quad([-18.2, 6.2], [-10.2, 8.8], [-10.6, 0.2], [-18.8, -0.8], shide_white);
    b.push_quad([10.2, 8.8], [18.2, 6.2], [18.8, -0.8], [10.6, 0.2], shide_white);
    b.push_quad([-16.0, 9.2], [-9.6, 10.2], [-10.2, 4.5], [-16.6, 4.0], tunic_red);
    b.push_quad([9.6, 10.2], [16.0, 9.2], [16.6, 4.0], [10.2, 4.5], tunic_red);

    // Sacred Yata-no-Kagami mirror on chest + golden bell collar
    b.push_disc(0.0, 4.0, 5.8, 18, dark, dark);
    b.push_disc(0.0, 4.0, 4.5, 18, [3.0, 2.95, 3.1, 1.0], [2.2, 2.15, 2.45, 1.0]);
    for k in 0..5 {
        let bx: f32 = -6.0 + k as f32 * 3.0;
        b.push_disc(bx, 10.4 - (bx.abs() * 0.22), 1.6, 8, gold, straw_lo);
    }

    // Head & fluffy indigo-periwinkle wavy bob hair + autumn crimson maple leaf
    b.push_disc(0.0, 16.2, 7.4, 18, [2.52, 2.38, 2.34, 1.0], [2.20, 2.04, 2.05, 1.0]);
    b.push_disc(0.0, 19.2, 9.0, 18, hair_hi, hair_lo);
    b.push_disc(-9.8, 14.5, 5.6, 14, hair_hi, hair_lo);
    b.push_disc(9.8, 14.5, 5.6, 14, hair_hi, hair_lo);
    // Crimson maple-leaf hair ornament on upper-left
    b.push_tri([-5.5, 25.5], [-10.0, 22.0], [-4.5, 21.0], tunic_red);
    b.push_tri([-2.5, 26.2], [-6.8, 23.0], [-1.8, 22.2], skirt_trim);
    b.build()
}

/// Orbiting sacred Onbashira / Moriya Shrine mirror familiar surrounding Kanako Yasaka.
fn make_onbashira_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 15.0, 22, [2.35, 0.52, 0.28, 0.46], [1.10, 0.14, 0.10, 0.0]);
    b.push_ring(9.6, 12.2, 24, [2.45, 1.75, 0.65, 0.94]);
    // Mini vertical sacred pillar & mirror core
    b.push_quad([-2.6, -10.5], [2.6, -10.5], [2.6, 10.5], [-2.6, 10.5], [1.95, 1.85, 1.75, 0.96]);
    b.push_disc(0.0, 0.0, 5.2, 16, [3.05, 2.95, 3.15, 1.0], [2.45, 0.36, 0.42, 0.95]);
    b.build()
}

/// Toyosatomimi no Miko silhouette (TH13 Ten Desires Stage 6 Final Boss):
/// blazing golden-orange fiery aura, ash-blonde wavy hair with twin swept-up owl-ear tufts,
/// deep royal-purple earmuff headphones with golden `和` highlight, cream-to-salmon sleeveless tunic
/// with black collar, purple bow & pink-indigo seal-script central sash, deep royal-purple pleated
/// underskirt with black-and-white patterned lace hem, upright golden Shaku (笏) in right hand,
/// and diagonal black scabbard Seven-Star Sword (七星剑) with radiant sun-ray golden hilt!
fn make_boss_miko_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let flame_hi = [3.05, 2.15, 0.45, 0.68];
    let flame_lo = [2.35, 0.62, 0.10, 0.0];
    let hair_hi = [2.05, 1.88, 1.48, 1.0];
    let hair_lo = [1.28, 1.12, 0.84, 1.0];
    let purple_deep = [0.68, 0.14, 1.32, 1.0];
    let purple_hi = [1.18, 0.36, 1.95, 1.0];
    let cream = [2.52, 2.38, 2.02, 1.0];
    let salmon = [2.48, 1.32, 1.38, 1.0];
    let sash_pink = [2.35, 1.05, 1.42, 1.0];
    let indigo = [0.22, 0.18, 0.56, 1.0];
    let gold = [2.95, 2.32, 0.48, 1.0];
    let shaku_hi = [2.72, 2.35, 1.25, 1.0];
    let shaku_lo = [1.82, 1.28, 0.25, 1.0];
    let dark = [0.10, 0.08, 0.14, 1.0];
    let white = [2.78, 2.78, 2.86, 0.96];

    // Iconic blazing golden-orange Ten Desires fiery halo (`光背`) behind Miko
    b.push_disc(0.0, 5.0, 45.0, 34, flame_hi, flame_lo);
    b.push_tri([0.0, 44.0], [-14.0, 12.0], [14.0, 12.0], [2.85, 1.55, 0.22, 0.58]);
    b.push_tri([-15.0, 34.0], [-24.0, 4.0], [-4.0, 8.0], [2.65, 1.15, 0.15, 0.48]);
    b.push_tri([15.0, 34.0], [4.0, 8.0], [24.0, 4.0], [2.65, 1.15, 0.15, 0.48]);

    // Deep royal-purple pleated underskirt + black-and-white frill hem
    b.push_tri([0.0, 2.0], [-21.5, -22.5], [21.5, -22.5], dark);
    b.push_quad([-21.2, -22.5], [21.2, -22.5], [19.6, -19.2], [-19.6, -19.2], white);
    b.push_tri([0.0, 4.5], [-19.8, -19.6], [19.8, -19.6], purple_deep);

    // Cream-to-salmon flared overskirt & sleeveless tunic
    b.push_tri([0.0, 6.0], [-17.6, -14.8], [17.6, -14.8], salmon);
    b.push_tri([0.0, 8.0], [-15.8, -11.2], [15.8, -11.2], cream);
    b.push_quad([-8.8, 10.8], [8.8, 10.8], [10.0, -3.2], [-10.0, -3.2], cream);
    // Vertical pink central seal-script sash (`垂带`)
    b.push_quad([-3.4, 9.8], [3.4, 9.8], [4.2, -16.0], [-4.2, -16.0], sash_pink);
    b.push_line([0.0, 8.0], [0.0, -14.5], 1.2, indigo);
    // Black high collar, purple bow & black belt with gold flower clasps
    b.push_quad([-10.2, 11.4], [10.2, 11.4], [8.6, 8.6], [-8.6, 8.6], dark);
    b.push_tri([0.0, 9.2], [-5.2, 7.2], [-4.2, 11.2], purple_hi);
    b.push_tri([0.0, 9.2], [5.2, 7.2], [4.2, 11.2], purple_hi);
    b.push_line([-10.2, -2.5], [10.2, -2.5], 2.2, dark);
    b.push_disc(-3.6, -3.6, 2.2, 10, gold, shaku_lo);
    b.push_disc(3.6, -3.6, 2.2, 10, gold, shaku_lo);

    // Upright golden wooden Shaku (`笏`) held on her left/viewer-left side
    b.push_quad([-17.2, 15.8], [-12.6, 16.4], [-10.6, -1.8], [-14.0, -2.2], shaku_hi);
    b.push_line([-13.8, -1.8], [-12.4, 15.8], 1.4, shaku_lo);

    // Diagonal black scabbard Seven-Star Sword (`七星剑`) with radiant sun-ray golden hilt
    b.push_line([-23.0, -4.5], [24.5, -13.5], 2.5, dark);
    b.push_disc(-23.0, -4.5, 3.6, 12, gold, shaku_lo);
    for k in 0..6 {
        let a: f32 = (k as f32 / 6.0) * std::f32::consts::TAU;
        b.push_line(
            [-23.0, -4.5],
            [-23.0 + a.cos() * 6.8, -4.5 + a.sin() * 6.8],
            1.0,
            gold,
        );
    }
    b.push_disc(24.5, -13.5, 1.8, 8, gold, shaku_lo);

    // Head, ash-blonde wavy hair + iconic twin swept-up owl-ear tufts (`枭耳`)
    b.push_disc(0.0, 16.4, 7.4, 18, [2.58, 2.48, 2.34, 1.0], [2.25, 2.12, 1.98, 1.0]);
    b.push_disc(0.0, 19.2, 8.8, 18, hair_hi, hair_lo);
    b.push_tri([-2.5, 21.0], [-14.5, 32.5], [-10.8, 19.5], hair_hi);
    b.push_tri([2.5, 21.0], [14.5, 32.5], [10.8, 19.5], hair_hi);
    // Deep royal-purple earmuff headphones (`耳罩`) with golden `和` highlight
    b.push_disc(-9.6, 16.5, 4.4, 14, purple_hi, purple_deep);
    b.push_disc(9.6, 16.5, 4.4, 14, purple_hi, purple_deep);
    b.push_disc(-9.6, 16.5, 1.8, 10, gold, shaku_lo);
    b.push_disc(9.6, 16.5, 1.8, 10, gold, shaku_lo);
    b.build()
}

/// Orbiting teal-cyan Taoist octagonal bagua/wheel familiar (Futo & Tojiko clan spirits in TH13).
fn make_taoist_wheel_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let teal_glow = [0.45, 2.55, 2.65, 0.52];
    let teal_rim = [0.35, 2.45, 2.55, 0.96];
    let spoke = [2.25, 2.95, 3.05, 0.92];
    b.push_disc(0.0, 0.0, 16.5, 24, teal_glow, [0.10, 0.72, 0.88, 0.0]);
    b.push_ring(10.5, 13.4, 8, teal_rim);
    for k in 0..8 {
        let a: f32 = (k as f32 / 8.0) * std::f32::consts::TAU;
        b.push_line([0.0, 0.0], [a.cos() * 11.8, a.sin() * 11.8], 1.3, spoke);
    }
    b.push_disc(0.0, 0.0, 4.6, 14, [3.05, 2.95, 2.45, 1.0], [0.45, 2.25, 2.35, 0.95]);
    b.build()
}

/// Okina Matara silhouette (TH16 Hidden Star in Four Seasons Stage 6 Final Boss):
/// four vibrant seasonal flame wings behind her open Backdoor (`后户`: spring pink, summer emerald,
/// winter ice-cyan, autumn orange), dark purple-trimmed hinged double Backdoor panels & stone throne,
/// deep emerald-green skirt, saffron-gold central tabard embroidered with golden-green Big Dipper
/// stars, fluffy blonde wavy hair under a dark indigo pointed court cap with brown brim, and
/// crimson-rimmed hand drum (`鼓`) held aloft!
fn make_boss_okina_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let flame_pink = [2.85, 0.65, 1.95, 0.85];
    let flame_green = [0.25, 2.65, 0.45, 0.85];
    let flame_cyan = [0.35, 2.55, 3.05, 0.85];
    let flame_orange = [2.95, 1.15, 0.12, 0.85];
    let door_dark = [0.16, 0.12, 0.24, 0.98];
    let door_panel = [0.42, 0.30, 0.56, 0.96];
    let skirt_green = [0.14, 1.25, 0.48, 1.0];
    let gold_tabard = [2.45, 1.62, 0.18, 1.0];
    let star_glow = [2.75, 2.95, 0.85, 1.0];
    let hair_blonde = [2.65, 2.35, 1.38, 1.0];
    let hair_shade = [2.05, 1.72, 0.88, 1.0];
    let cap_indigo = [0.14, 0.18, 0.44, 1.0];
    let cap_brim = [1.45, 1.12, 0.76, 1.0];
    let drum_red = [2.55, 0.24, 0.28, 1.0];
    let dark = [0.08, 0.07, 0.12, 1.0];

    // Four iconic seasonal flames flaring behind Okina's Backdoor
    b.push_tri([-16.0, -6.0], [-42.0, 14.0], [-20.0, 12.0], flame_pink);
    b.push_tri([-14.0, 10.0], [-20.0, 42.0], [-5.0, 22.0], flame_green);
    b.push_tri([4.0, 14.0], [16.0, 44.0], [19.0, 16.0], flame_cyan);
    b.push_tri([16.0, -6.0], [42.0, 20.0], [22.0, 10.0], flame_orange);

    // Open hinged double Backdoor panels (`后户`) + slate throne back
    b.push_quad([-25.0, 16.0], [-14.0, 12.0], [-14.0, -18.0], [-25.0, -15.0], door_dark);
    b.push_quad([-23.5, 13.5], [-15.5, 10.5], [-15.5, -16.0], [-23.5, -13.5], door_panel);
    b.push_quad([14.0, 12.0], [25.0, 16.0], [25.0, -15.0], [14.0, -18.0], door_dark);
    b.push_quad([15.5, 10.5], [23.5, 13.5], [23.5, -13.5], [15.5, -16.0], door_panel);
    b.push_quad([-13.0, 14.0], [13.0, 14.0], [13.0, -19.0], [-13.0, -19.0], door_dark);

    // Emerald-green full skirt + dark boots
    b.push_tri([0.0, 2.0], [-20.0, -18.5], [20.0, -18.5], skirt_green);
    b.push_quad([-10.5, -18.0], [-5.5, -18.0], [-6.5, -24.5], [-11.5, -24.5], dark);
    b.push_quad([5.5, -18.0], [10.5, -18.0], [11.5, -24.5], [6.5, -24.5], dark);

    // Saffron-gold imperial tabard (`前垂`) with Big Dipper stars & black border
    b.push_quad([-13.0, 9.5], [13.0, 9.5], [12.5, -2.0], [-12.5, -2.0], gold_tabard);
    b.push_quad([-7.2, 10.5], [7.2, 10.5], [7.6, -20.5], [-7.6, -20.5], dark);
    b.push_quad([-5.8, 9.6], [5.8, 9.6], [6.2, -19.4], [-6.2, -19.4], gold_tabard);
    // Big Dipper (`北斗七星`) golden-green stars down the tabard
    for &(sx, sy) in &[(-2.2_f32, 6.2_f32), (1.8, 2.8), (-1.4, -1.2), (2.2, -5.8), (-1.8, -10.5), (1.6, -15.2)] {
        b.push_disc(sx, sy, 1.9, 10, star_glow, skirt_green);
    }

    // Crimson-rimmed hand drum (`鼓`) held aloft on her right/viewer-right side
    b.push_disc(17.2, 12.2, 7.2, 18, drum_red, dark);
    b.push_disc(17.2, 12.2, 5.6, 18, [2.45, 2.15, 2.15, 1.0], [1.95, 1.15, 1.55, 1.0]);
    b.push_line([17.2, 5.2], [15.5, -2.0], 1.4, drum_red);
    b.push_line([18.4, 5.2], [20.0, -1.5], 1.4, drum_red);

    // Head, blonde wavy shoulder hair & dark indigo pointed court cap with brown brim
    b.push_disc(0.0, 16.0, 7.4, 18, [2.58, 2.46, 2.28, 1.0], [2.25, 2.10, 1.95, 1.0]);
    b.push_disc(-9.2, 13.8, 5.2, 14, hair_blonde, hair_shade);
    b.push_disc(9.2, 13.8, 5.2, 14, hair_blonde, hair_shade);
    b.push_disc(0.0, 18.8, 8.6, 18, hair_blonde, hair_shade);
    // Court cap (angled slightly like portrait.png!)
    b.push_tri([-2.0, 31.5], [-12.5, 21.2], [9.5, 23.0], cap_indigo);
    b.push_quad([-11.5, 22.8], [9.8, 24.4], [9.0, 20.6], [-12.2, 19.0], cap_brim);
    b.build()
}

/// Orbiting Four-Seasons Backdoor Portal familiar surrounding Okina Matara.
fn make_backdoor_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 16.0, 24, [1.45, 0.62, 2.85, 0.56], [0.22, 0.14, 0.95, 0.0]);
    b.push_quad([-7.2, 9.6], [7.2, 9.6], [7.2, -9.6], [-7.2, -9.6], [0.16, 0.12, 0.30, 0.96]);
    b.push_ring(10.5, 13.0, 24, [2.75, 2.15, 0.65, 0.92]);
    // 4 seasonal sparks at cardinal points
    b.push_disc(-11.8, 0.0, 2.8, 10, [2.95, 0.72, 2.05, 1.0], [1.85, 0.22, 1.10, 0.0]);
    b.push_disc(0.0, 11.8, 2.8, 10, [0.30, 2.75, 0.55, 1.0], [0.10, 1.25, 0.25, 0.0]);
    b.push_disc(11.8, 0.0, 2.8, 10, [2.95, 1.20, 0.18, 1.0], [1.65, 0.42, 0.05, 0.0]);
    b.push_disc(0.0, -11.8, 2.8, 10, [0.42, 2.65, 3.05, 1.0], [0.15, 1.15, 1.85, 0.0]);
    b.push_disc(0.0, 0.0, 4.4, 14, [3.05, 2.95, 3.15, 1.0], [1.15, 0.52, 2.85, 0.95]);
    b.build()
}

/// Tenshi Hinanawi silhouette (TH10.5 SWR Final Boss, verified from THBWiki SWR/AoCF portraits & spell screenshots):
/// blazing Scarlet Weather crimson-gold celestial halo, flowing cerulean-cobalt wavy long hair,
/// big sky-blue waist bow, royal blue flaring skirt under a crisp white apron with black wave-scroll
/// calligraphy & floating pleated 7-color rainbow ribbon sash, white puff-sleeve blouse with charcoal-gold
/// cuffs, vertical charcoal button placket & crimson neck ribbon, Sword of Hisou (`緋想の剣`) glowing
/// golden-scarlet energy blade with crimson tassel, and charcoal boater hat topped with twin pink-coral
/// heavenly peaches & vivid emerald peach leaves!
fn make_boss_tenshi_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let hair_cobalt = [0.05, 0.48, 2.25, 1.0];
    let hair_cerulean = [0.16, 1.15, 2.75, 1.0];
    let skirt_royal = [0.12, 0.36, 2.15, 1.0];
    let bow_sky = [0.42, 1.55, 2.55, 1.0];
    let white_silk = [2.65, 2.58, 2.52, 1.0];
    let ink_dark = [0.10, 0.10, 0.16, 1.0];
    let crimson_bow = [2.75, 0.18, 0.24, 1.0];
    let hat_charcoal = [0.18, 0.16, 0.22, 1.0];
    let peach_warm = [2.95, 1.48, 1.18, 1.0];
    let peach_blush = [2.65, 0.82, 0.78, 1.0];
    let leaf_green = [0.35, 2.35, 0.45, 1.0];
    let gold_trim = [2.75, 2.15, 0.42, 1.0];

    // Radiant Scarlet Weather temperament halo behind Tenshi
    b.push_disc(0.0, 4.0, 44.0, 36, [2.75, 0.42, 0.58, 0.44], [0.45, 0.12, 0.85, 0.0]);
    b.push_ring(28.5, 31.2, 36, [0.48, 1.75, 2.95, 0.72]);

    // Flowing cerulean-cobalt long wavy hair back cape
    b.push_tri([-4.0, 16.0], [-28.0, -8.0], [-11.0, -14.0], hair_cobalt);
    b.push_tri([4.0, 16.0], [11.0, -14.0], [28.0, -8.0], hair_cobalt);
    b.push_quad([-15.0, 16.0], [15.0, 16.0], [19.5, -13.0], [-19.5, -13.0], hair_cobalt);
    b.push_quad([-11.5, 14.0], [11.5, 14.0], [14.5, -10.0], [-14.5, -10.0], hair_cerulean);

    // Big sky-blue back waist bow (`水色リボン`)
    b.push_tri([-8.0, 0.0], [-26.0, 6.5], [-22.5, -8.5], bow_sky);
    b.push_tri([8.0, 0.0], [22.5, -8.5], [26.0, 6.5], bow_sky);

    // Royal blue flaring skirt
    b.push_tri([0.0, 4.5], [-23.5, -21.0], [23.5, -21.0], skirt_royal);

    // Crisp white apron with black wave-scroll calligraphy motifs (`波紋・唐草`)
    b.push_quad([-12.0, 1.5], [12.0, 1.5], [14.8, -17.5], [-14.8, -17.5], white_silk);
    b.push_line([-11.2, -13.2], [-4.5, -15.4], 1.5, ink_dark);
    b.push_line([-4.5, -15.4], [2.5, -13.0], 1.5, ink_dark);
    b.push_line([2.5, -13.0], [10.5, -15.2], 1.5, ink_dark);
    for &(dx, dy) in &[(-7.5_f32, -11.5_f32), (0.0, -10.8), (7.5, -11.8)] {
        b.push_disc(dx, dy, 1.35, 8, ink_dark, ink_dark);
    }

    // Floating pleated 7-color rainbow ribbon sash along the apron hem!
    let rainbow: [[f32; 4]; 7] = [
        [2.85, 0.25, 0.25, 1.0], // red
        [2.95, 1.25, 0.15, 1.0], // orange
        [2.95, 2.55, 0.22, 1.0], // yellow
        [0.32, 2.45, 0.55, 1.0], // green
        [0.25, 2.35, 2.85, 1.0], // cyan
        [0.35, 0.78, 2.95, 1.0], // blue
        [2.05, 0.45, 2.85, 1.0], // violet
    ];
    for (idx, &col) in rainbow.iter().enumerate() {
        let x0: f32 = -17.5 + (idx as f32) * 5.0;
        let x1: f32 = x0 + 4.8;
        let y_mid: f32 = -15.8 - ((idx as f32 - 3.0).abs() * 0.65);
        b.push_quad([x0, y_mid + 2.4], [x1, y_mid + 2.4], [x1, y_mid - 2.4], [x0, y_mid - 2.4], col);
    }

    // White puff-sleeve blouse + charcoal-gold cuffs + vertical charcoal button placket + crimson neck bow
    b.push_quad([-10.5, 10.5], [10.5, 10.5], [9.5, 1.0], [-9.5, 1.0], white_silk);
    b.push_disc(-12.2, 7.6, 4.4, 12, white_silk, [2.25, 2.15, 2.18, 1.0]);
    b.push_disc(12.2, 7.6, 4.4, 12, white_silk, [2.25, 2.15, 2.18, 1.0]);
    b.push_line([-15.5, 4.8], [-9.5, 4.8], 2.2, ink_dark);
    b.push_line([-15.0, 5.4], [-10.0, 5.4], 0.9, gold_trim);
    b.push_line([9.5, 4.8], [15.5, 4.8], 2.2, ink_dark);
    b.push_line([10.0, 5.4], [15.0, 5.4], 0.9, gold_trim);
    b.push_quad([-2.2, 10.0], [2.2, 10.0], [2.2, 1.2], [-2.2, 1.2], ink_dark);
    for &by in &[8.0_f32, 5.6, 3.2] {
        b.push_disc(0.0, by, 0.95, 8, white_silk, white_silk);
    }
    b.push_tri([0.0, 9.6], [-5.8, 11.4], [-4.4, 6.2], crimson_bow);
    b.push_tri([0.0, 9.6], [4.4, 6.2], [5.8, 11.4], crimson_bow);

    // Sword of Hisou (`緋想の剣`): dark-bronze hilt + blazing golden-scarlet energy blade + crimson tassel
    b.push_line([15.0, 3.5], [19.5, -2.5], 2.2, [0.55, 0.36, 0.28, 1.0]);
    b.push_line([19.5, -2.5], [30.5, 24.5], 4.8, [2.95, 0.45, 0.25, 0.92]);
    b.push_line([19.8, -1.8], [30.0, 24.0], 2.5, [3.15, 2.85, 0.72, 1.0]);
    b.push_line([30.5, 24.5], [35.5, 19.0], 1.8, crimson_bow);

    // Head, cerulean bangs & charcoal boater hat topped with twin pink-coral peaches + emerald leaves
    b.push_disc(0.0, 16.5, 7.2, 18, [2.62, 2.48, 2.34, 1.0], [2.30, 2.12, 1.98, 1.0]);
    b.push_disc(-2.5, 15.8, 1.25, 8, [2.55, 0.18, 0.28, 1.0], ink_dark);
    b.push_disc(2.5, 15.8, 1.25, 8, [2.55, 0.18, 0.28, 1.0], ink_dark);
    b.push_disc(0.0, 19.6, 8.6, 18, hair_cerulean, hair_cobalt);
    b.push_quad([-8.8, 18.5], [-5.2, 18.5], [-7.2, 6.5], [-10.4, 7.5], hair_cerulean);
    b.push_quad([5.2, 18.5], [8.8, 18.5], [10.4, 7.5], [7.2, 6.5], hair_cerulean);

    // Charcoal boater hat + brim
    b.push_quad([-14.5, 23.8], [13.5, 22.0], [12.5, 19.6], [-15.2, 21.4], hat_charcoal);
    b.push_disc(-0.5, 25.0, 8.8, 18, hat_charcoal, [0.34, 0.30, 0.40, 1.0]);
    // Emerald peach leaves sprouting on both sides
    b.push_tri([-11.5, 25.5], [-19.5, 29.5], [-14.0, 23.0], leaf_green);
    b.push_tri([-9.0, 28.5], [-14.5, 35.5], [-7.5, 31.0], leaf_green);
    b.push_tri([6.5, 26.8], [15.5, 34.5], [11.5, 25.2], leaf_green);
    b.push_tri([9.5, 25.8], [17.5, 29.0], [11.8, 23.2], leaf_green);
    // Twin heavenly peaches (`天界の桃`) on left of hat
    b.push_disc(-8.2, 26.8, 4.6, 14, peach_warm, peach_blush);
    b.push_disc(-3.6, 25.2, 3.0, 12, peach_warm, peach_blush);
    b.build()
}

/// Orbiting Celestial Keystone (`要石`) familiar surrounding Tenshi Hinanawi (matching DS Kaname Funnel).
fn make_keystone_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Glowing Scarlet Weather crimson-gold aura ring around the floating stone
    b.push_disc(0.0, 0.0, 16.5, 24, [2.75, 0.38, 0.52, 0.52], [0.45, 0.14, 1.25, 0.0]);
    b.push_ring(10.8, 12.8, 24, [2.85, 1.85, 0.55, 0.85]);
    // Chiseled faceted dark-granite Keystone monolith (diamond/hexagonal boulder)
    let stone_dark = [0.22, 0.24, 0.30, 1.0];
    let stone_mid = [0.56, 0.60, 0.68, 1.0];
    let stone_lit = [1.05, 1.10, 1.22, 1.0];
    b.push_tri([0.0, 11.5], [-9.2, 1.5], [0.0, -11.5], stone_mid);
    b.push_tri([0.0, 11.5], [0.0, -11.5], [9.2, 1.5], stone_dark);
    b.push_tri([0.0, 11.5], [-6.0, 3.2], [6.0, 3.2], stone_lit);
    // Carved glowing scarlet celestial seal in center of the Keystone
    b.push_disc(0.0, 0.5, 2.8, 12, [3.05, 0.55, 0.62, 1.0], [2.45, 0.25, 0.35, 0.85]);
    b.build()
}

/// Eiki Shiki, Yamaxanadu silhouette (TH09 PoFV Final Boss, verified from THBWiki PoFV portrait & StB screenshots):
/// solemn crimson-and-white Cleansed Crystal aura halo, flowing emerald-jade short hair,
/// black pleated skirt under royal indigo-blue Yama tunic with 5 rose-pink front buttons,
/// gold-trimmed dark-navy circular shoulder pauldrons, white/red waist tabs, white puffed sleeves
/// tied with crimson (right) & white (left) ribbons, diagonal Rod of Remorse (`悔悟の棒`),
/// and iconic Yama Magistrate Hat (`閻魔帽`) with white lace brim, twin upturned black-gold horns,
/// central golden pentagonal Balance Scale crest, and trailing white & crimson ribbons!
fn make_boss_eiki_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let robe_indigo = [0.14, 0.20, 1.55, 1.0];
    let robe_dark = [0.07, 0.09, 0.38, 1.0];
    let skirt_black = [0.08, 0.08, 0.12, 1.0];
    let white_silk = [2.65, 2.60, 2.58, 1.0];
    let crimson_rib = [2.65, 0.20, 0.28, 1.0];
    let rose_btn = [2.35, 0.72, 1.05, 1.0];
    let hair_jade = [0.16, 1.85, 1.15, 1.0];
    let hair_deep = [0.08, 1.15, 0.72, 1.0];
    let gold_crest = [2.95, 2.35, 0.48, 1.0];
    let rod_ivory = [2.35, 2.25, 1.92, 1.0];
    let ink_dark = [0.10, 0.10, 0.15, 1.0];

    // Solemn Cleansed Crystal Mirror crimson-and-white judicial halo behind Eiki
    b.push_disc(0.0, 4.0, 44.0, 36, [2.65, 0.38, 0.52, 0.42], [0.22, 0.14, 0.65, 0.0]);
    b.push_ring(29.0, 31.6, 36, [2.75, 2.75, 2.85, 0.78]);

    // Trailing white & crimson ribbons streaming behind the Yama hat
    b.push_line([-11.0, 22.0], [-25.0, 6.0], 2.4, white_silk);
    b.push_line([-12.5, 20.5], [-23.0, 11.5], 2.2, crimson_rib);
    b.push_line([11.0, 22.0], [25.0, 7.0], 2.4, white_silk);
    b.push_line([12.5, 20.5], [23.0, 12.0], 2.2, crimson_rib);

    // Jet-black pleated skirt
    b.push_tri([0.0, 2.0], [-22.5, -21.5], [22.5, -21.5], skirt_black);
    b.push_line([-19.0, -18.5], [-15.5, -21.2], 1.6, crimson_rib);
    b.push_line([15.5, -21.2], [19.0, -18.5], 1.6, white_silk);

    // Royal indigo-blue Yama judicial tunic (`法衣`) + gold standing collar
    b.push_quad([-11.5, 11.5], [11.5, 11.5], [16.5, -13.5], [-16.5, -13.5], robe_indigo);
    b.push_quad([-4.0, 13.8], [4.0, 13.8], [4.2, 10.5], [-4.2, 10.5], robe_indigo);
    b.push_line([-4.0, 13.8], [4.0, 13.8], 1.2, gold_crest);

    // White puffed inner sleeves with crimson bow (viewer-left/right hand) & white bow (viewer-right)
    b.push_quad([-15.5, 8.5], [-10.0, 9.5], [-13.5, -4.5], [-19.5, -3.0], white_silk);
    b.push_quad([10.0, 9.5], [15.5, 8.5], [19.5, -3.0], [13.5, -4.5], white_silk);
    b.push_tri([-16.5, -1.5], [-23.5, 2.0], [-22.0, -6.0], crimson_rib);
    b.push_tri([16.5, -1.5], [22.0, -6.0], [23.5, 2.0], white_silk);

    // Gold-trimmed dark-navy circular shoulder pauldrons
    b.push_disc(-11.0, 9.8, 4.8, 14, gold_crest, robe_dark);
    b.push_disc(-11.0, 9.8, 3.6, 14, robe_dark, robe_indigo);
    b.push_disc(11.0, 9.8, 4.8, 14, gold_crest, robe_dark);
    b.push_disc(11.0, 9.8, 3.6, 14, robe_dark, robe_indigo);

    // 5 round rose-pink buttons down the center + white-left / crimson-right waist tabs
    for &by in &[8.5_f32, 4.6, 0.8, -3.0, -6.8] {
        b.push_disc(0.0, by, 1.55, 10, rose_btn, [1.55, 0.35, 0.58, 1.0]);
    }
    b.push_quad([-9.5, -1.8], [-5.5, -1.8], [-5.5, -3.8], [-9.5, -3.8], white_silk);
    b.push_quad([5.5, -1.8], [9.5, -1.8], [9.5, -3.8], [5.5, -3.8], crimson_rib);

    // Rod of Remorse (`悔悟の棒`) held diagonally across her right side (viewer-left)
    b.push_line([-17.5, -6.5], [-2.5, 6.2], 5.0, rod_ivory);
    b.push_line([-17.2, -6.2], [-3.0, 5.8], 1.2, ink_dark);

    // Head, emerald-jade hair, big dark-indigo eyes & Yama Magistrate Hat (`閻魔帽`)
    b.push_disc(-7.5, 13.5, 5.2, 14, hair_jade, hair_deep);
    b.push_disc(7.5, 13.5, 5.2, 14, hair_jade, hair_deep);
    b.push_disc(0.0, 17.0, 7.2, 18, [2.62, 2.50, 2.34, 1.0], [2.30, 2.15, 1.98, 1.0]);
    b.push_disc(-2.6, 16.5, 1.65, 10, [0.16, 0.22, 0.65, 1.0], ink_dark);
    b.push_disc(2.6, 16.5, 1.65, 10, [0.16, 0.22, 0.65, 1.0], ink_dark);
    b.push_disc(0.0, 20.0, 8.4, 18, hair_jade, hair_deep);

    // White ruffled lace brim + navy magistrate cap + twin upturned black-gold wing horns + gold scale crest
    b.push_quad([-13.5, 24.0], [13.5, 24.0], [12.5, 20.6], [-12.5, 20.6], white_silk);
    b.push_quad([-11.0, 29.8], [11.0, 29.8], [12.5, 23.8], [-12.5, 23.8], robe_dark);
    b.push_tri([-10.5, 24.2], [-18.5, 31.2], [-5.0, 27.5], ink_dark);
    b.push_tri([10.5, 24.2], [5.0, 27.5], [18.5, 31.2], ink_dark);
    b.push_line([-10.5, 24.5], [-17.5, 30.2], 1.3, gold_crest);
    b.push_line([10.5, 24.5], [17.5, 30.2], 1.3, gold_crest);
    // Central golden pentagonal Balance Scale (`天秤`) crest
    b.push_tri([0.0, 31.5], [-5.2, 26.8], [5.2, 26.8], gold_crest);
    b.push_quad([-4.2, 27.0], [4.2, 27.0], [3.6, 23.8], [-3.6, 23.8], gold_crest);
    b.push_line([-2.6, 26.2], [2.6, 26.2], 0.9, ink_dark);
    b.push_line([0.0, 28.5], [0.0, 24.4], 0.9, ink_dark);
    b.build()
}

/// Orbiting Cleansed Crystal Mirror (`浄頗梨の鏡`) familiar surrounding Eiki Shiki.
fn make_yama_mirror_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Translucent scarlet-and-white judicial glow
    b.push_disc(0.0, 0.0, 16.5, 24, [2.75, 0.35, 0.55, 0.48], [0.35, 0.16, 1.15, 0.0]);
    b.push_ring(10.2, 13.0, 24, [2.95, 2.35, 0.62, 0.95]);
    // Pure white-violet Cleansed Crystal Mirror face reflecting black-and-white judgement
    b.push_disc(0.0, 0.0, 9.8, 22, [2.95, 2.95, 3.15, 0.96], [1.15, 0.42, 2.25, 0.92]);
    // Crimson inner verdict core
    b.push_disc(0.0, 0.0, 4.4, 14, [3.05, 0.28, 0.38, 1.0], [2.25, 0.14, 0.26, 0.85]);
    b.build()
}

/// Suika Ibuki silhouette (TH07.5 IaMP Final Boss / StB EX-7 & EX-8, verified from 6 THBWiki images):
/// radiant violet-crimson Oni mist halo, flowing golden-apricot wavy hair tied with white ribbon,
/// huge crimson back bow behind her left horn & royal-purple bow on her right horn,
/// twin massive sinuous tan-beige Oni horns (`鬼の角`) with coiled white ribbons,
/// sleeveless white blouse with crimson collar tie, dark-plum studded waist belt, deep royal-violet
/// flared skirt with white scroll hem, and three geometric Oni shackle charms (○ △ □) on chains!
fn make_boss_suika_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let hair_amber = [2.85, 1.68, 0.58, 1.0];
    let hair_deep = [2.15, 1.02, 0.28, 1.0];
    let horn_tan = [2.28, 1.88, 1.32, 1.0];
    let horn_shade = [1.52, 1.15, 0.72, 1.0];
    let bow_crimson = [2.85, 0.18, 0.22, 1.0];
    let bow_purple = [0.68, 0.22, 2.25, 1.0];
    let skirt_violet = [0.78, 0.16, 1.85, 1.0];
    let white_silk = [2.65, 2.60, 2.58, 1.0];
    let belt_plum = [0.35, 0.12, 0.26, 1.0];
    let gourd_gold = [2.65, 1.55, 0.28, 1.0];

    // Radiant violet-crimson Oni mist halo behind Suika
    b.push_disc(0.0, 4.0, 44.0, 36, [1.85, 0.42, 2.85, 0.44], [0.22, 0.35, 1.45, 0.0]);
    b.push_ring(28.5, 31.2, 36, [2.75, 1.45, 0.45, 0.76]);

    // Flowing golden-apricot long wavy hair cape + huge crimson bow behind left horn
    b.push_tri([-2.0, 18.0], [-29.0, -8.0], [-10.0, -15.0], hair_amber);
    b.push_tri([2.0, 18.0], [10.0, -15.0], [26.0, -6.0], hair_amber);
    b.push_quad([-15.5, 16.0], [14.5, 16.0], [17.5, -13.0], [-19.5, -13.0], hair_deep);
    b.push_tri([-5.0, 21.0], [-27.0, 29.0], [-23.0, 12.0], bow_crimson);
    b.push_tri([-6.0, 20.0], [-24.0, 13.0], [-15.0, 4.0], bow_crimson);

    // Deep royal-violet flared skirt with crisp white scroll trim
    b.push_tri([0.0, 4.0], [-23.5, -21.0], [23.5, -21.0], skirt_violet);
    b.push_line([-21.5, -18.5], [21.5, -18.5], 1.6, white_silk);

    // Sleeveless white blouse + crimson neck tie + dark-plum studded belt
    b.push_quad([-10.2, 10.5], [10.2, 10.5], [9.8, 0.5], [-9.8, 0.5], white_silk);
    b.push_tri([0.0, 9.8], [-5.2, 11.2], [-3.8, 6.2], bow_crimson);
    b.push_tri([0.0, 9.8], [3.8, 6.2], [5.2, 11.2], bow_crimson);
    b.push_quad([-11.2, 1.5], [11.2, 1.5], [11.6, -1.8], [-11.6, -1.8], belt_plum);
    for &bx in &[-7.5_f32, -2.5, 2.5, 7.5] {
        b.push_disc(bx, -0.1, 1.05, 8, white_silk, belt_plum);
    }

    // Three iconic geometric Oni shackle charms (○ △ □) dangling on silver-white chains!
    b.push_line([-12.5, 2.0], [-19.0, -11.0], 1.3, white_silk);
    b.push_disc(-19.5, -13.5, 3.6, 14, [2.75, 0.32, 0.38, 1.0], white_silk); // Circle ○
    b.push_line([0.0, -1.5], [0.0, -13.5], 1.3, white_silk);
    b.push_tri([0.0, -12.0], [-4.2, -18.2], [4.2, -18.2], [0.35, 1.35, 2.95, 1.0]); // Triangle △
    b.push_line([12.5, 2.0], [18.5, -10.5], 1.3, white_silk);
    b.push_quad([15.5, -10.2], [22.2, -10.2], [22.2, -16.8], [15.5, -16.8], [2.85, 0.35, 0.35, 1.0]); // Square □

    // Ibuki Gourd (`伊吹瓢`) tucked at viewer-right waist
    b.push_disc(16.2, 3.8, 4.6, 14, gourd_gold, [1.85, 0.92, 0.16, 1.0]);
    b.push_disc(17.8, 8.2, 3.0, 12, gourd_gold, [1.85, 0.92, 0.16, 1.0]);
    b.push_line([14.2, 6.2], [20.2, 6.2], 1.4, bow_crimson);

    // Head, amber eyes, golden bangs & twin massive sinuous Oni horns (`鬼の角`)
    b.push_disc(0.0, 16.5, 7.2, 18, [2.62, 2.48, 2.34, 1.0], [2.30, 2.12, 1.98, 1.0]);
    b.push_disc(-2.5, 15.8, 1.35, 8, [2.35, 1.15, 0.18, 1.0], [0.18, 0.08, 0.06, 1.0]);
    b.push_disc(2.5, 15.8, 1.35, 8, [2.35, 1.15, 0.18, 1.0], [0.18, 0.08, 0.06, 1.0]);
    b.push_disc(0.0, 19.6, 8.6, 18, hair_amber, hair_deep);

    // Left sinuous horn (coiled with white ribbons)
    b.push_line([-5.5, 22.0], [-12.5, 29.5], 4.2, horn_tan);
    b.push_line([-12.5, 29.5], [-19.5, 36.5], 2.8, horn_shade);
    b.push_line([-7.5, 25.0], [-10.8, 27.2], 1.5, white_silk);
    b.push_line([-12.2, 29.8], [-15.2, 32.2], 1.5, white_silk);
    // Right sinuous horn (tied with royal-purple bow!)
    b.push_line([5.5, 22.0], [13.5, 28.8], 4.2, horn_tan);
    b.push_line([13.5, 28.8], [20.0, 35.8], 2.8, horn_shade);
    b.push_tri([14.0, 31.2], [8.5, 35.5], [10.5, 28.5], bow_purple);
    b.push_tri([14.8, 31.2], [20.5, 33.0], [18.5, 28.2], bow_purple);
    b.build()
}

/// Orbiting Mini-Suika Oni Chain & Mist Orb familiar (`鬼群・鎖玉`).
fn make_oni_chain_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Swirling blue-violet Oni mist aura
    b.push_disc(0.0, 0.0, 16.0, 24, [1.55, 0.52, 2.95, 0.52], [0.22, 0.45, 1.85, 0.0]);
    b.push_ring(10.2, 12.6, 24, [2.75, 1.65, 0.48, 0.90]);
    // Geometric inner triangle-in-circle charm
    b.push_tri([0.0, 9.2], [-8.0, -5.2], [8.0, -5.2], [2.85, 0.35, 0.42, 0.95]);
    b.push_disc(0.0, 0.0, 4.2, 14, [3.05, 2.95, 3.15, 1.0], [0.45, 1.45, 2.95, 0.95]);
    b.build()
}

/// Keiki Haniyasushin silhouette (WBaWC Final Boss — verified from THBWiki official portrait):
/// sweeping kiln-flame crescent aura (pale gold -> orange -> crimson), cerulean wavy hair,
/// deep forest-green sculptor's headscarf with lime ruffled trim, bright golden-yellow dress with
/// terracotta Jōmon spiral hem, lime peplum ruffle, pine-teal sculptor's apron with bright cyan
/// tool pockets, fanned sculpting spatulas in both hands & cerulean straps.
fn make_boss_keiki_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let flame_gold = [3.05, 2.65, 0.72, 0.84];
    let flame_orange = [3.0, 1.25, 0.18, 0.86];
    let flame_crimson = [2.65, 0.22, 0.12, 0.84];
    let hair_cerulean = [0.28, 1.62, 2.95, 1.0];
    let hair_deep = [0.14, 0.92, 2.35, 1.0];
    let scarf_forest = [0.10, 0.58, 0.44, 1.0];
    let trim_lime = [1.05, 2.55, 0.42, 1.0];
    let dress_yellow = [2.95, 2.45, 0.22, 1.0];
    let jomon_amber = [2.25, 1.15, 0.18, 1.0];
    let apron_teal = [0.14, 0.68, 0.62, 1.0];
    let pocket_cyan = [0.32, 2.55, 2.65, 1.0];
    let wood_tool = [1.85, 1.15, 0.48, 1.0];
    let eye_magenta = [2.75, 0.18, 0.95, 1.0];

    // Sweeping Kiln Flame Crescent Aura behind Keiki (pale gold left -> fiery orange bottom -> crimson right!)
    b.push_disc(0.0, 2.0, 44.0, 36, [2.45, 0.88, 0.22, 0.42], [1.45, 0.15, 0.10, 0.0]);
    b.push_tri([-28.0, 26.0], [-36.0, -4.0], [-14.0, -18.0], flame_gold);
    b.push_tri([-30.0, -4.0], [0.0, -28.0], [28.0, -8.0], flame_orange);
    b.push_tri([24.0, -16.0], [36.0, 12.0], [18.0, 18.0], flame_crimson);
    b.push_ring(29.0, 31.6, 36, [2.95, 1.65, 0.35, 0.72]);

    // Flowing cerulean wavy hair behind shoulders
    b.push_quad([-16.5, 18.0], [16.5, 18.0], [20.0, -2.0], [-20.0, -2.0], hair_cerulean);
    b.push_disc(-15.0, 6.0, 7.5, 14, hair_cerulean, hair_deep);
    b.push_disc(15.0, 6.0, 7.5, 14, hair_cerulean, hair_deep);

    // Golden-yellow dress skirt + terracotta Jōmon spiral hem band
    b.push_tri([0.0, 4.0], [-22.0, -22.0], [22.0, -22.0], dress_yellow);
    b.push_quad([-20.5, -17.0], [20.5, -17.0], [22.0, -22.0], [-22.0, -22.0], jomon_amber);
    for &jx in &[-14.0_f32, -7.0, 0.0, 7.0, 14.0] {
        b.push_disc(jx, -19.2, 2.1, 10, dress_yellow, jomon_amber);
    }

    // Lime-green layered peplum waist ruffle
    b.push_quad([-15.5, -3.5], [15.5, -3.5], [17.8, -9.2], [-17.8, -9.2], trim_lime);

    // Puffed golden sleeves + extended arms + fanned sculpting spatulas
    b.push_disc(-13.5, 8.2, 5.2, 12, dress_yellow, jomon_amber);
    b.push_disc(13.5, 8.2, 5.2, 12, dress_yellow, jomon_amber);
    b.push_line([-16.0, 6.5], [-25.5, 9.5], 2.8, [2.62, 2.38, 2.16, 1.0]);
    b.push_line([16.0, 6.5], [25.5, 3.0], 2.8, [2.62, 2.38, 2.16, 1.0]);
    // Cerulean straps on arms + fanned wooden spatulas
    b.push_line([-19.5, 5.5], [-22.0, 9.5], 1.3, hair_cerulean);
    b.push_line([19.5, 6.8], [22.2, 2.8], 1.3, hair_cerulean);
    for &dy in &[-5.5_f32, 0.0, 5.5] {
        b.push_line([-25.5, 9.5], [-34.5, 9.5 + dy], 1.2, wood_tool);
        b.push_line([25.5, 3.0], [34.5, 3.0 + dy], 1.2, wood_tool);
    }

    // Deep pine-teal sculptor's apron + bright cyan tool pockets
    b.push_quad([-9.6, 11.2], [9.6, 11.2], [11.4, -5.8], [-11.4, -5.8], apron_teal);
    b.push_quad([-11.5, -0.5], [-4.5, -0.5], [-5.2, -5.6], [-11.0, -5.6], pocket_cyan);
    b.push_quad([4.5, -0.5], [11.5, -0.5], [11.0, -5.6], [5.2, -5.6], pocket_cyan);
    b.push_line([-8.8, 0.0], [-9.4, 4.8], 1.3, wood_tool);
    b.push_line([7.6, 0.0], [9.2, 4.5], 1.5, [2.45, 2.48, 2.55, 1.0]); // tiny sculptor's hammer

    // Head, crimson-magenta eyes, cerulean bangs & forest-green triangular headscarf with lime trim
    b.push_disc(0.0, 16.5, 7.2, 18, [2.64, 2.44, 2.26, 1.0], [2.32, 2.08, 1.92, 1.0]);
    b.push_disc(-2.5, 15.8, 1.45, 8, eye_magenta, [0.16, 0.04, 0.12, 1.0]);
    b.push_disc(2.5, 15.8, 1.45, 8, eye_magenta, [0.16, 0.04, 0.12, 1.0]);
    b.push_disc(0.0, 19.6, 8.2, 18, hair_cerulean, hair_deep);
    // Triangular forest-green headscarf draping left & right + lime ruffled border
    b.push_tri([0.0, 29.8], [-16.8, 13.8], [16.8, 13.8], scarf_forest);
    b.push_line([-16.8, 13.8], [-7.8, 13.0], 2.2, trim_lime);
    b.push_line([7.8, 13.0], [16.8, 13.8], 2.2, trim_lime);
    b.push_line([-8.5, 21.8], [8.5, 21.8], 2.2, trim_lime);
    b.build()
}

/// Orbiting Terracotta Haniwa Soldier Idol familiar (`埴輪造形兵`).
fn make_haniwa_idol_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let clay_lit = [2.45, 1.48, 0.68, 1.0];
    let clay_dark = [1.55, 0.78, 0.28, 1.0];
    let hollow = [0.10, 0.06, 0.05, 1.0];
    // Radiant kiln-gold & geometric square halo
    b.push_disc(0.0, 0.0, 16.5, 24, [2.65, 1.45, 0.32, 0.48], [1.85, 0.35, 0.12, 0.0]);
    b.push_ring(11.0, 12.8, 4, [2.95, 2.35, 0.55, 0.88]);
    // Terracotta Haniwa body, conical helmet crest & raised clay arms
    b.push_quad([-6.5, 3.0], [6.5, 3.0], [7.5, -9.5], [-7.5, -9.5], clay_dark);
    b.push_disc(0.0, 4.2, 5.8, 14, clay_lit, clay_dark);
    b.push_tri([0.0, 12.5], [-6.2, 7.2], [6.2, 7.2], clay_lit);
    b.push_line([-6.5, 1.5], [-10.5, 5.0], 2.6, clay_lit);
    b.push_line([6.5, 1.5], [10.5, 5.0], 2.6, clay_lit);
    // Iconic hollow oval Haniwa eyes & mouth
    b.push_disc(-2.2, 4.8, 1.15, 8, hollow, hollow);
    b.push_disc(2.2, 4.8, 1.15, 8, hollow, hollow);
    b.push_disc(0.0, 1.8, 1.35, 8, hollow, hollow);
    b.build()
}

/// Shinmyoumaru Sukuna silhouette (DDC Stage 6 Final Boss — verified from THBWiki official portrait):
/// crimson-rainbow miracle aura, salmon-vermilion autumn-leaf kimono with black/gold criss-cross obi,
/// gleaming silver Sewing Needle in right hand, golden-green pine-motif Miracle Mallet with lime tassels
/// in left hand, short periwinkle-indigo hair, and upside-down black lacquer soup bowl hat (`お椀`)
/// with warm vermilion interior & golden crescent-moon maki-e trim.
fn make_boss_shinmyoumaru_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let bowl_black = [0.10, 0.10, 0.14, 1.0];
    let bowl_vermilion = [2.65, 0.68, 0.16, 1.0];
    let gold_makie = [3.0, 2.55, 0.42, 1.0];
    let hair_indigo = [0.78, 0.72, 2.35, 1.0];
    let hair_deep = [0.42, 0.36, 1.65, 1.0];
    let kimono_coral = [2.85, 0.68, 0.56, 1.0];
    let kimono_deep = [2.15, 0.24, 0.34, 1.0];
    let obi_black = [0.12, 0.10, 0.14, 1.0];
    let needle_silver = [2.45, 2.95, 3.10, 1.0];
    let mallet_gold = [2.95, 2.55, 0.26, 1.0];
    let mallet_pine = [0.22, 2.15, 0.48, 1.0];
    let mallet_red = [2.65, 0.22, 0.22, 1.0];
    let lime_cord = [1.55, 2.85, 0.35, 1.0];

    // Crimson-violet miracle aura + rainbow ring behind Shinmyoumaru
    b.push_disc(0.0, 2.0, 42.0, 36, [2.35, 0.28, 0.42, 0.44], [0.45, 0.12, 1.45, 0.0]);
    b.push_ring(28.5, 31.2, 36, [2.75, 0.45, 1.85, 0.74]);

    // Salmon-vermilion kimono skirt & flowing sleeves + black/gold obi
    b.push_tri([0.0, 8.0], [-22.0, -20.0], [22.0, -20.0], kimono_coral);
    b.push_tri([0.0, 4.0], [-14.0, -19.0], [14.0, -19.0], kimono_deep);
    // Wide flared kimono sleeves
    b.push_tri([-8.0, 10.0], [-25.0, 6.0], [-19.0, -6.0], kimono_coral);
    b.push_tri([8.0, 10.0], [24.0, 6.0], [20.0, -6.0], kimono_coral);
    // Black kimono collar + black obi with golden X-embroidery
    b.push_line([-5.0, 11.5], [0.0, 5.5], 2.2, obi_black);
    b.push_line([5.0, 11.5], [0.0, 5.5], 2.2, obi_black);
    b.push_quad([-10.5, 2.8], [10.5, 2.8], [11.2, -2.4], [-11.2, -2.4], obi_black);
    b.push_line([-8.5, 2.0], [-3.0, -1.8], 1.1, gold_makie);
    b.push_line([-3.0, 2.0], [-8.5, -1.8], 1.1, gold_makie);
    b.push_line([3.0, 2.0], [8.5, -1.8], 1.1, gold_makie);
    b.push_line([8.5, 2.0], [3.0, -1.8], 1.1, gold_makie);

    // Gleaming Silver Sewing Needle (`輝く針`) held in right hand (viewer-left)
    b.push_line([-21.0, 22.0], [-32.0, -20.0], 2.4, needle_silver);
    b.push_ring(3.2, 4.4, 14, needle_silver); // subtle hilt ring glint
    b.push_disc(-20.2, 23.0, 3.2, 12, needle_silver, [0.45, 1.85, 2.45, 0.9]);

    // Iconic Golden Miracle Mallet (`打ち出の小槌`) with pine motif & lime tassels (viewer-right)
    b.push_line([16.5, 7.5], [24.5, 15.0], 3.2, mallet_gold);
    b.push_quad([21.5, 21.5], [31.5, 15.0], [26.5, 8.2], [16.5, 14.8], mallet_gold);
    b.push_disc(24.0, 15.0, 3.0, 10, mallet_pine, mallet_gold);
    b.push_disc(29.0, 11.8, 3.2, 10, mallet_red, mallet_gold);
    b.push_line([20.0, 10.5], [28.0, -6.5], 1.3, lime_cord);
    b.push_line([20.0, 10.5], [33.0, -2.0], 1.3, lime_cord);

    // Head, indigo eyes & short periwinkle-indigo bob hair
    b.push_disc(0.0, 16.0, 7.2, 18, [2.64, 2.48, 2.34, 1.0], [2.32, 2.12, 1.98, 1.0]);
    b.push_disc(-2.5, 15.2, 1.45, 8, hair_deep, [0.12, 0.08, 0.25, 1.0]);
    b.push_disc(2.5, 15.2, 1.45, 8, hair_deep, [0.12, 0.08, 0.25, 1.0]);
    b.push_disc(0.0, 19.2, 8.4, 18, hair_indigo, hair_deep);

    // Upside-down Black Lacquer Soup Bowl Hat (`お椀`) with warm vermilion lining & gold crescent
    b.push_tri([0.0, 31.5], [-17.5, 17.5], [17.5, 17.5], bowl_black);
    b.push_quad([-17.5, 17.5], [17.5, 17.5], [15.5, 15.2], [-15.5, 15.2], bowl_vermilion);
    b.push_quad([-7.5, 31.5], [7.5, 31.5], [9.0, 29.0], [-9.0, 29.0], bowl_black); // bowl base rim
    b.push_disc(4.5, 22.8, 2.0, 10, gold_makie, bowl_black); // golden crescent moon accent
    b.push_disc(-6.5, 22.0, 1.6, 8, gold_makie, bowl_black);
    b.build()
}

/// Orbiting Miracle Mallet Reversing Sigil familiar (from TH14 Shinmyoumaru portrait:
/// crimson flame ring enclosing twin magenta nodes and blue/pink curved reversal arcs).
fn make_mallet_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 16.5, 24, [2.55, 0.24, 0.55, 0.52], [0.95, 0.08, 0.22, 0.0]);
    b.push_ring(10.5, 13.0, 24, [2.75, 0.22, 0.32, 0.92]);
    // Upper cobalt-blue & lower hot-magenta miracle arcs + twin violet nodes
    b.push_tri([0.0, 10.0], [-7.5, 4.5], [7.5, 4.5], [0.32, 0.65, 3.05, 0.96]);
    b.push_tri([0.0, -10.0], [-7.5, -4.5], [7.5, -4.5], [3.05, 0.25, 1.95, 0.96]);
    b.push_disc(-6.8, 0.0, 3.0, 12, [2.65, 0.35, 3.05, 1.0], [1.45, 0.15, 2.25, 0.9]);
    b.push_disc(6.8, 0.0, 3.0, 12, [2.65, 0.35, 3.05, 1.0], [1.45, 0.15, 2.25, 0.9]);
    b.push_disc(0.0, 0.0, 3.8, 12, [3.1, 3.1, 3.1, 1.0], [2.4, 2.6, 3.0, 0.85]);
    b.build()
}

/// Chimata Tenkyuu silhouette (TH18 UM Stage 6 Final Boss — verified from THBWiki official portrait):
/// billowing cerulean sky-cloud cape with white outer hem, swirling golden silk aura ribbon,
/// patchwork rainbow dress (red cuffs, orange/yellow sleeves, emerald/yellow bodice, sky-cyan apron,
/// royal-violet & magenta skirt, golden drawstring money pouch), crisp white shoulder capelet with
/// 6 crimson buttons, royal cobalt-indigo bob hair & glowing 7-color rainbow headband.
fn make_boss_chimata_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let sky_cloak = [0.28, 0.62, 2.85, 0.96];
    let cloak_hem = [2.65, 2.75, 3.05, 0.98];
    let gold_ribbon = [3.05, 2.75, 0.35, 0.86];
    let violet_skirt = [1.45, 0.22, 2.85, 1.0];
    let magenta_hem = [2.95, 0.25, 1.85, 1.0];
    let cyan_apron = [0.25, 1.85, 2.95, 1.0];
    let emerald_bodice = [0.22, 2.55, 0.95, 1.0];
    let yellow_bodice = [2.95, 2.75, 0.28, 1.0];
    let orange_sleeve = [2.95, 1.45, 0.18, 1.0];
    let red_cuff = [2.95, 0.24, 0.22, 1.0];
    let white_capelet = [2.75, 2.80, 2.95, 1.0];
    let pouch_gold = [2.65, 1.85, 0.22, 1.0];
    let hair_indigo = [0.32, 0.30, 2.25, 1.0];
    let hair_deep = [0.16, 0.14, 1.45, 1.0];

    // Iridescent rainbow market halo + golden silk aura ribbon on viewer-right
    b.push_disc(0.0, 2.0, 44.0, 36, [0.42, 1.35, 2.65, 0.38], [2.45, 0.28, 1.75, 0.0]);
    b.push_ring(29.0, 31.8, 36, [2.95, 2.35, 0.45, 0.72]);
    // Swirling golden silk ribbon & floating white Ability Cards on viewer-right
    b.push_quad([16.0, -24.0], [26.0, -18.0], [32.0, 6.0], [22.0, 2.0], gold_ribbon);
    b.push_quad([22.0, 2.0], [32.0, 6.0], [24.0, 28.0], [16.0, 24.0], gold_ribbon);
    b.push_quad([23.0, 12.0], [29.0, 14.0], [27.5, 6.0], [21.5, 4.0], cloak_hem);

    // Billowing cerulean sky-cloud cape behind Chimata (with crisp white outer hem on viewer-left)
    b.push_tri([-2.0, 12.0], [-34.0, -14.0], [-14.0, -20.0], cloak_hem);
    b.push_tri([0.0, 12.0], [-30.0, -12.0], [26.0, -18.0], sky_cloak);

    // Patchwork rainbow skirt (violet + magenta hem + sky-cyan apron)
    b.push_tri([0.0, 6.0], [-19.5, -21.0], [19.5, -21.0], violet_skirt);
    b.push_quad([-15.5, -16.0], [15.5, -16.0], [18.5, -22.0], [-18.5, -22.0], magenta_hem);
    b.push_tri([0.0, 4.0], [-9.5, -14.5], [10.5, -13.0], cyan_apron);

    // Emerald & yellow color-blocked bodice + orange sleeves + red cuffs + golden money pouch
    b.push_tri([-7.5, 10.0], [-7.5, 0.0], [3.0, 10.0], emerald_bodice);
    b.push_tri([7.5, 10.0], [7.5, 0.0], [-3.0, 0.0], yellow_bodice);
    b.push_line([-10.0, 10.5], [-19.5, 19.5], 4.2, orange_sleeve);
    b.push_line([-16.5, 16.5], [-20.5, 20.5], 4.4, red_cuff);
    b.push_line([10.0, 9.0], [19.0, 3.0], 4.2, orange_sleeve);
    b.push_line([15.5, 5.2], [19.5, 2.5], 4.4, red_cuff);
    b.push_disc(4.5, -2.5, 4.0, 12, pouch_gold, [1.85, 1.15, 0.12, 1.0]);

    // White shoulder capelet with crimson round buttons along the lower hem
    b.push_quad([-11.5, 12.0], [11.5, 12.0], [14.0, 5.5], [-14.0, 5.5], white_capelet);
    for &bx in &[-9.5_f32, -4.8, 0.0, 4.8, 9.5] {
        b.push_disc(bx, 7.2, 1.35, 8, red_cuff, [1.85, 0.14, 0.14, 1.0]);
    }

    // Head, cobalt eyes, royal cobalt-indigo bob hair & 7-color rainbow headband
    b.push_disc(0.0, 17.5, 7.2, 18, [2.66, 2.50, 2.36, 1.0], [2.32, 2.12, 1.98, 1.0]);
    b.push_disc(-2.5, 16.8, 1.45, 8, hair_deep, [0.10, 0.08, 0.28, 1.0]);
    b.push_disc(2.5, 16.8, 1.45, 8, hair_deep, [0.10, 0.08, 0.28, 1.0]);
    b.push_disc(0.0, 20.6, 8.6, 18, hair_indigo, hair_deep);
    // Glowing rainbow headband segments across top of head
    let hb: [[f32; 4]; 5] = [
        [3.0, 0.30, 0.25, 1.0],
        [3.0, 2.25, 0.25, 1.0],
        [0.25, 2.85, 0.95, 1.0],
        [0.25, 1.95, 3.05, 1.0],
        [2.35, 0.35, 3.05, 1.0],
    ];
    for (i, &col) in hb.iter().enumerate() {
        let x0 = -7.0 + (i as f32) * 2.8;
        b.push_line([x0, 23.8], [x0 + 2.8, 24.4], 2.2, col);
    }
    b.build()
}

/// Orbiting Rainbow Ability Card familiar (`market_card_orb`):
/// crisp white-bordered prism-rainbow Ability Card with iridescent core & golden diamond crest.
fn make_market_card_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 16.0, 24, [0.42, 1.65, 2.85, 0.44], [2.45, 0.35, 1.95, 0.0]);
    // White Ability Card outer frame
    b.push_quad([-8.8, 11.8], [8.8, 11.8], [8.8, -11.8], [-8.8, -11.8], [2.85, 2.90, 3.05, 0.98]);
    // Rainbow upper/middle/lower bands inside the card
    b.push_quad([-7.0, 9.8], [7.0, 9.8], [7.0, 3.2], [-7.0, 3.2], [2.95, 0.42, 0.55, 0.96]);
    b.push_quad([-7.0, 3.2], [7.0, 3.2], [7.0, -3.2], [-7.0, -3.2], [0.25, 2.55, 1.45, 0.96]);
    b.push_quad([-7.0, -3.2], [7.0, -3.2], [7.0, -9.8], [-7.0, -9.8], [0.45, 0.65, 3.05, 0.96]);
    // Central glowing golden diamond crest
    b.push_tri([0.0, 6.2], [-5.2, 0.0], [5.2, 0.0], [3.10, 2.75, 0.55, 1.0]);
    b.push_tri([0.0, -6.2], [-5.2, 0.0], [5.2, 0.0], [3.10, 2.75, 0.55, 1.0]);
    b.build()
}

/// Aya Shameimaru silhouette (TH10 MoF Stage 4 Boss — verified from THBWiki official portrait):
/// swirling emerald/autumn-gold tengu wind aura, flared jet-black skirt with white lace hem &
/// vertical white buttons over golden maple-leaf brocade panel, white puff blouse with black
/// ribbon tie & autumn maple vest, large glowing 5-pointed orange-gold maple-leaf fan (`団扇`)
/// in right hand, wavy jet-black hair, scarlet eyes, red hexagonal tengu tokin hat with twin
/// crimson cords & fluffy white pom-poms, and iconic crimson tengu geta.
fn make_boss_aya_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let skirt_black = [0.16, 0.16, 0.22, 1.0];
    let white = [2.80, 2.82, 2.90, 1.0];
    let brocade_gold = [2.65, 2.12, 0.72, 1.0];
    let maple_red = [2.95, 0.36, 0.18, 1.0];
    let fan_orange = [3.05, 1.45, 0.22, 1.0];
    let fan_gold = [3.15, 2.65, 0.35, 1.0];
    let crimson = [2.95, 0.18, 0.24, 1.0];
    let hair_black = [0.14, 0.14, 0.20, 1.0];
    let hair_sheen = [0.55, 0.58, 0.72, 1.0];

    // Swirling emerald-wind & autumn-gold tengu gale halo
    b.push_disc(0.0, 2.0, 44.0, 36, [0.32, 2.15, 1.15, 0.38], [2.65, 1.35, 0.22, 0.0]);
    b.push_ring(28.5, 31.2, 36, [0.55, 2.75, 1.45, 0.72]);

    // Twin trailing crimson cords with fluffy white tengu pom-poms on viewer-right
    b.push_line([9.0, 19.0], [22.0, 2.0], 1.8, crimson);
    b.push_disc(13.5, 13.5, 3.8, 12, white, [1.85, 1.80, 2.05, 1.0]);
    b.push_disc(18.0, 7.8, 4.0, 12, white, [1.85, 1.80, 2.05, 1.0]);
    b.push_disc(22.2, 1.8, 4.2, 12, white, [1.85, 1.80, 2.05, 1.0]);

    // Iconic crimson single-toothed tengu geta below skirt hem
    b.push_quad([-8.0, -22.5], [-2.5, -22.5], [-2.5, -26.5], [-8.0, -26.5], crimson);
    b.push_quad([2.5, -22.5], [8.0, -22.5], [8.0, -26.5], [2.5, -26.5], crimson);

    // Flared black skirt with crisp white frilled hem & autumn maple brocade inner panel
    b.push_tri([0.0, 5.0], [-21.0, -21.5], [21.0, -21.5], white);
    b.push_tri([0.0, 6.0], [-19.0, -19.5], [19.0, -19.5], skirt_black);
    // Golden maple-leaf brocade inner panel peeking from skirt slit
    b.push_tri([-2.0, 2.0], [-11.5, -18.5], [-1.0, -18.5], brocade_gold);
    b.push_disc(-6.5, -12.0, 2.2, 6, maple_red, fan_orange);
    // Vertical white buttons down front of black skirt
    for &by in &[-2.0_f32, -6.5, -11.0, -15.5] {
        b.push_disc(0.8, by, 1.15, 8, white, white);
    }

    // Crisp white short-sleeved puff blouse, black tie & autumn-gold left brocade vest
    b.push_quad([-10.5, 12.0], [10.5, 12.0], [9.5, 0.0], [-9.5, 0.0], white);
    b.push_quad([1.5, 12.0], [10.0, 12.0], [9.2, 0.0], [1.5, 0.0], brocade_gold);
    b.push_disc(5.8, 6.2, 2.2, 6, maple_red, fan_orange);
    // Puff sleeves
    b.push_disc(-11.5, 9.5, 4.2, 12, white, [2.15, 2.15, 2.30, 1.0]);
    b.push_disc(11.5, 9.5, 4.2, 12, white, [2.15, 2.15, 2.30, 1.0]);
    // Black neck ribbon tie
    b.push_tri([0.0, 12.0], [-3.2, 5.0], [3.2, 5.0], skirt_black);

    // Iconic glowing 5-pointed autumn maple-leaf fan (団扇) held on viewer-left!
    let fx = -19.5_f32;
    let fy = 7.5_f32;
    b.push_line([fx + 2.0, fy - 9.0], [fx + 0.5, fy - 1.0], 2.6, skirt_black);
    for k in 0..5 {
        let a = 0.25 + (k as f32) * 0.58;
        let tip = [fx + a.cos() * 13.5, fy + a.sin() * 13.5];
        let lpt = [fx + (a - 0.28).cos() * 6.5, fy + (a - 0.28).sin() * 6.5];
        let rpt = [fx + (a + 0.28).cos() * 6.5, fy + (a + 0.28).sin() * 6.5];
        b.push_tri(tip, lpt, rpt, fan_gold);
    }
    b.push_disc(fx, fy + 2.2, 6.0, 14, fan_orange, maple_red);
    b.push_disc(fx, fy + 0.5, 2.4, 8, crimson, maple_red);

    // Wavy jet-black shoulder-length hair, face & scarlet eyes
    b.push_disc(0.0, 19.2, 10.2, 18, hair_black, hair_sheen);
    b.push_disc(-8.2, 14.5, 4.4, 12, hair_black, hair_sheen);
    b.push_disc(8.2, 14.5, 4.4, 12, hair_black, hair_sheen);
    b.push_disc(0.0, 17.6, 6.8, 16, [2.68, 2.54, 2.36, 1.0], [2.32, 2.16, 1.98, 1.0]);
    b.push_disc(-2.4, 17.0, 1.5, 8, crimson, [1.45, 0.08, 0.12, 1.0]);
    b.push_disc(2.4, 17.0, 1.5, 8, crimson, [1.45, 0.08, 0.12, 1.0]);
    // Signature red hexagonal tengu tokin hat perched on top!
    b.push_quad([-5.6, 26.2], [5.6, 26.2], [7.2, 23.2], [-7.2, 23.2], crimson);
    b.push_tri([0.0, 29.0], [-5.6, 26.2], [5.6, 26.2], maple_red);
    b.build()
}

/// Orbiting Tengu Wind-Leaf familiar (`tengu_leaf_orb`):
/// luminous emerald wind vortex surrounding a crisp autumn-gold/emerald maple crest.
fn make_tengu_leaf_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 15.5, 22, [0.35, 2.65, 1.25, 0.45], [0.15, 1.45, 0.65, 0.0]);
    b.push_ring(9.5, 11.4, 24, [1.35, 3.05, 1.95, 0.88]);
    // 4-point wind-pinwheel emerald & gold blades
    for k in 0..4 {
        let a = (k as f32) * std::f32::consts::FRAC_PI_2;
        let tip = [a.cos() * 10.5, a.sin() * 10.5];
        let side = [(a + 0.52).cos() * 4.5, (a + 0.52).sin() * 4.5];
        let col = if k % 2 == 0 { [0.45, 2.95, 1.35, 0.96] } else { [3.05, 2.35, 0.42, 0.96] };
        b.push_tri([0.0, 0.0], tip, side, col);
    }
    b.push_disc(0.0, 0.0, 3.6, 12, [3.15, 3.15, 2.85, 1.0], [0.65, 2.85, 1.45, 1.0]);
    b.build()
}

/// Clownpiece silhouette (TH15 LoLK Stage 5 Boss — verified from THBWiki official portrait):
/// swirling lavender-violet madness aura ribbon, raised wooden torch with blazing crimson-violet
/// flame, long wavy golden hair, 3-pronged magenta polka-dot jester hat with chartreuse pom-poms,
/// crisp white ruffled collar, asymmetric red/white-striped & blue/white-starred jester dress,
/// and mismatched star-blue & red-striped tights.
fn make_boss_clownpiece_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let crimson = [3.05, 0.22, 0.24, 1.0];
    let white = [2.85, 2.85, 2.95, 1.0];
    let star_blue = [0.18, 0.72, 2.75, 1.0];
    let magenta = [2.75, 0.16, 1.45, 1.0];
    let pom_lime = [2.45, 2.95, 0.28, 1.0];
    let gold_hair = [3.05, 2.35, 0.26, 1.0];
    let gold_deep = [2.35, 1.55, 0.14, 1.0];
    let aura_violet = [1.85, 0.65, 3.05, 0.62];
    let torch_wood = [1.05, 0.55, 0.22, 1.0];

    // Lunatic crimson-violet halo + swirling spectral madness ribbon
    b.push_disc(0.0, 2.0, 44.0, 36, [2.35, 0.32, 1.55, 0.36], [0.95, 0.12, 1.85, 0.0]);
    b.push_line([-28.0, -6.0], [22.0, 24.0], 2.4, aura_violet);

    // Flowing wavy golden long hair cascading behind viewer-left
    b.push_tri([-2.0, 16.0], [-22.0, -14.0], [-4.0, -14.0], gold_hair);
    b.push_disc(-12.5, -6.0, 7.5, 14, gold_hair, gold_deep);

    // Mismatched tights below dress hem: viewer-left blue w/ white stars, viewer-right red/white stripes
    b.push_quad([-8.5, -15.0], [-3.0, -15.0], [-5.0, -27.0], [-10.0, -27.0], star_blue);
    b.push_disc(-6.5, -20.5, 1.4, 6, white, white);
    b.push_quad([2.5, -15.0], [8.0, -15.0], [6.5, -27.0], [1.5, -27.0], crimson);
    b.push_quad([2.2, -18.5], [7.6, -18.5], [7.2, -20.5], [1.9, -20.5], white);
    b.push_quad([1.8, -23.0], [7.0, -23.0], [6.7, -25.0], [1.6, -25.0], white);

    // Asymmetric jester dress: viewer-left red/white horizontal stripes, viewer-right blue with white stars
    b.push_tri([0.0, 10.0], [-15.5, -16.0], [0.5, -16.0], crimson);
    for &sy in &[4.5_f32, -0.5, -5.5, -10.5] {
        let w = 6.0 + (6.0 - sy) * 0.42;
        b.push_quad([-w, sy], [0.2, sy], [0.2, sy - 2.2], [-w - 0.8, sy - 2.2], white);
    }
    b.push_tri([0.0, 10.0], [0.0, -16.0], [16.5, -16.0], star_blue);
    for &(sx, sy) in &[(5.5_f32, 3.0), (9.5, -4.0), (4.8, -9.5), (12.0, -11.5)] {
        b.push_disc(sx, sy, 2.0, 5, white, [2.1, 2.3, 2.9, 1.0]);
    }

    // Crisp white ruffled jester collar
    b.push_quad([-9.5, 12.2], [9.5, 12.2], [11.5, 8.2], [-11.5, 8.2], white);

    // Raised viewer-right arm holding the blazing Torch of Madness!
    b.push_line([7.5, 10.0], [15.5, 25.5], 3.2, [2.68, 2.54, 2.38, 1.0]);
    b.push_line([15.5, 24.5], [12.5, 36.0], 2.8, torch_wood);
    b.push_disc(12.2, 38.5, 7.6, 16, [3.15, 0.65, 1.35, 0.92], [2.45, 0.18, 2.65, 0.25]);
    b.push_disc(11.8, 38.5, 4.2, 12, [3.20, 2.15, 1.85, 1.0], crimson);

    // Head, golden bangs & bright magenta eyes
    b.push_disc(0.0, 18.2, 7.2, 18, [2.72, 2.58, 2.40, 1.0], [2.36, 2.20, 2.02, 1.0]);
    b.push_disc(0.0, 20.4, 8.0, 16, gold_hair, gold_deep);
    b.push_disc(-2.4, 17.5, 1.5, 8, magenta, [1.45, 0.08, 0.55, 1.0]);
    b.push_disc(2.4, 17.5, 1.5, 8, magenta, [1.45, 0.08, 0.55, 1.0]);

    // Signature magenta polka-dot 3-pronged jester cap with chartreuse-yellow pom-poms!
    b.push_tri([-8.5, 22.0], [8.5, 22.0], [0.0, 31.5], magenta);
    b.push_tri([-5.5, 24.5], [-16.5, 19.0], [-11.5, 26.5], magenta);
    b.push_tri([4.5, 25.0], [13.5, 22.5], [8.5, 27.5], magenta);
    // White polka dots on jester hat
    for &(dx, dy) in &[(-2.5_f32, 25.5), (2.8, 25.0), (-9.5, 23.0), (0.0, 28.5), (8.2, 25.2)] {
        b.push_disc(dx, dy, 1.35, 8, white, white);
    }
    // Chartreuse-lime pom-poms at tips
    b.push_disc(-16.5, 18.8, 2.7, 10, pom_lime, [1.6, 2.1, 0.15, 1.0]);
    b.push_disc(0.0, 32.0, 2.7, 10, pom_lime, [1.6, 2.1, 0.15, 1.0]);
    b.build()
}

/// Orbiting crimson-rimmed cratered Hell Moon familiar (`hell_moon_orb`, LoLK Stage 5).
fn make_hell_moon_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Blazing crimson lunar eclipse rim
    b.push_disc(0.0, 0.0, 18.5, 28, [3.05, 0.25, 0.28, 0.62], [2.25, 0.10, 0.22, 0.0]);
    b.push_ring(13.2, 15.2, 28, [3.10, 0.35, 0.38, 0.96]);
    // Silvery-ash cratered lunar sphere
    b.push_disc(0.0, 0.0, 13.4, 24, [2.35, 2.30, 2.32, 1.0], [1.45, 1.40, 1.46, 1.0]);
    b.push_disc(-4.2, 3.8, 3.6, 12, [1.22, 1.18, 1.24, 0.9], [1.55, 1.50, 1.56, 0.7]);
    b.push_disc(4.5, -2.5, 4.2, 12, [1.18, 1.14, 1.20, 0.9], [1.50, 1.46, 1.52, 0.7]);
    b.push_disc(-1.5, -5.5, 2.5, 10, [1.25, 1.20, 1.26, 0.85], [1.55, 1.52, 1.58, 0.6]);
    b.build()
}

/// Seija Kijin silhouette (verified from THBWiki DDC official portrait):
/// magenta-violet rebellious spirit aura, raised right arm with orange wrist cuff,
/// jet-black messy hair with crimson-red top streak, pure-white side streak & twin pale-blue
/// amanojaku horns, ruby-crimson eyes, crimson jagged-arrow collar scarf, ice-white short-sleeved
/// tunic, royal-blue waist bow, and iconic layered charcoal/crimson/jet-black arrow-chevron skirt.
fn make_boss_seija_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let jet = [0.06, 0.06, 0.10, 1.0];
    let charcoal = [0.34, 0.34, 0.40, 1.0];
    let crimson = [3.05, 0.18, 0.22, 1.0];
    let white = [2.90, 2.94, 3.00, 1.0];
    let ice_white = [2.42, 2.74, 2.82, 1.0];
    let royal_blue = [0.32, 0.26, 2.85, 1.0];
    let horn_blue = [1.45, 1.95, 2.85, 1.0];
    let skin = [2.72, 2.58, 2.38, 1.0];
    let cuff_orange = [2.85, 1.48, 0.42, 1.0];
    let sandal_purple = [1.45, 0.42, 2.25, 1.0];

    // Rebellious magenta-violet amanojaku spirit aura flame behind Seija
    b.push_disc(0.0, 2.0, 44.0, 36, [2.15, 0.24, 2.65, 0.40], [1.15, 0.08, 1.85, 0.0]);
    b.push_ring(28.5, 31.0, 36, [2.95, 0.26, 0.44, 0.72]);

    // Bare legs & purple-strapped wooden wedge sandals below skirt
    b.push_quad([-6.5, -16.0], [-2.0, -16.0], [-4.5, -27.5], [-8.8, -27.5], skin);
    b.push_quad([2.0, -16.0], [6.8, -16.0], [6.0, -28.0], [1.4, -28.0], skin);
    b.push_quad([-9.2, -26.2], [-4.0, -26.2], [-4.4, -28.5], [-9.6, -28.5], sandal_purple);
    b.push_quad([1.0, -26.6], [6.4, -26.6], [6.2, -29.0], [0.8, -29.0], sandal_purple);

    // Iconic layered arrow-chevron skirt:
    // 1) Outer ice-white flared dress base
    b.push_tri([0.0, 10.5], [-16.5, -14.5], [16.5, -14.5], ice_white);
    // 2) Jagged jet-black pointed-petal hem triangles
    for i in 0..5 {
        let cx = -13.0 + (i as f32) * 6.5;
        b.push_tri([cx - 3.6, -11.5], [cx + 3.6, -11.5], [cx, -20.5], jet);
        b.push_disc(cx, -16.5, 0.85, 6, white, white);
    }
    // 3) Interlocked crimson-red upward/downward arrow chevron band
    for i in 0..4 {
        let cx = -9.8 + (i as f32) * 6.5;
        b.push_tri([cx - 3.8, -13.5], [cx + 3.8, -13.5], [cx, -7.2], crimson);
    }
    // 4) Upper charcoal downward chevron accents
    for i in 0..4 {
        let cx = -9.5 + (i as f32) * 6.3;
        b.push_tri([cx - 2.6, -5.2], [cx + 2.6, -5.2], [cx, -11.2], charcoal);
    }

    // Crisp royal-blue waist sash & signature left-hip bow
    b.push_quad([-9.2, 1.8], [9.2, 1.8], [10.0, -0.8], [-10.0, -0.8], royal_blue);
    b.push_tri([-5.0, 0.5], [-12.5, 4.2], [-12.0, -3.6], royal_blue);
    b.push_tri([-5.0, 0.5], [-1.5, 3.8], [-1.8, -3.2], royal_blue);

    // Raised viewer-right arm in rebellious gesture with orange wrist cuff!
    b.push_line([7.2, 9.8], [21.5, 22.8], 3.4, skin);
    b.push_disc(17.8, 19.4, 2.2, 8, cuff_orange, cuff_orange);

    // Crimson collar scarf with jagged black/white arrow trim
    b.push_tri([0.0, 12.8], [-9.6, 5.2], [6.8, 5.2], crimson);
    b.push_tri([-5.5, 6.5], [-1.5, 6.5], [-3.5, 2.8], jet);
    b.push_tri([-1.5, 6.5], [2.5, 6.5], [0.5, 2.8], white);

    // Messy chin-length jet-black hair behind head + iconic crimson & pure-white streaks!
    b.push_disc(-1.5, 18.8, 10.2, 20, jet, jet);
    b.push_tri([-10.5, 19.0], [-16.5, 9.5], [-6.5, 11.5], jet);
    b.push_tri([7.5, 19.0], [12.5, 10.5], [4.5, 12.0], jet);
    // Bold pure-white hair streak on side
    b.push_tri([-4.5, 22.0], [-11.0, 10.5], [-6.8, 10.8], white);
    // Bold crimson-red hair streak on crown
    b.push_tri([-6.5, 24.8], [3.0, 26.8], [-1.2, 22.2], crimson);
    // Twin tiny pale-blue amanojaku horns peeking from hair
    b.push_tri([-8.2, 21.8], [-11.5, 26.2], [-5.2, 24.2], horn_blue);
    b.push_tri([2.5, 25.8], [5.8, 30.2], [6.4, 24.4], horn_blue);

    // Face & piercing ruby-crimson eyes
    b.push_disc(0.5, 17.6, 6.8, 18, skin, [2.36, 2.20, 2.00, 1.0]);
    b.push_disc(-2.0, 17.2, 1.65, 8, crimson, [1.35, 0.05, 0.12, 1.0]);
    b.push_disc(2.8, 17.8, 1.65, 8, crimson, [1.35, 0.05, 0.12, 1.0]);
    b.build()
}

/// Orbiting Amanojaku Flip-Arrow Mirror Crest (`amanojaku_arrow_orb`, DDC Stage 5).
fn make_amanojaku_arrow_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Luminous violet-crimson looking-glass halo
    b.push_disc(0.0, 0.0, 17.5, 24, [2.45, 0.25, 2.85, 0.52], [1.55, 0.08, 1.95, 0.0]);
    b.push_ring(12.2, 14.4, 8, [3.05, 0.24, 0.34, 0.96]);
    b.push_disc(0.0, 0.0, 12.0, 8, [0.16, 0.12, 0.28, 0.94], [0.38, 0.14, 0.56, 0.94]);
    // Opposed twin flip-arrows (↑ crimson & ↓ ivory-white)
    b.push_tri([0.0, 9.5], [-5.2, 1.5], [5.2, 1.5], [3.10, 0.26, 0.32, 1.0]);
    b.push_tri([0.0, -9.5], [-5.2, -1.5], [5.2, -1.5], [2.95, 2.95, 3.05, 1.0]);
    b.push_disc(0.0, 0.0, 2.4, 10, [3.15, 3.15, 3.20, 1.0], [2.45, 0.45, 2.85, 0.8]);
    b.build()
}

/// Rin Kaenbyou / Orin silhouette (verified from THBWiki SA official portrait):
/// crimson hellfire aura, pointed black cat ears with crimson inner ears, fiery crimson-red
/// bangs & twin long crimson braids tied with black bows, ruby eyes, ruffled forest-green
/// collar with crimson choker, deep emerald-teal dress with ruffled forest-green skirt hem,
/// left hand cradling an electric-blue hitodama soul orb, and right hand pushing her iconic
/// white-shrouded wooden corpse wheelbarrow with spoked wheel.
fn make_boss_orin_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let jet = [0.06, 0.06, 0.09, 1.0];
    let crimson_hair = [3.05, 0.24, 0.20, 1.0];
    let crimson_deep = [2.15, 0.14, 0.14, 1.0];
    let forest = [0.16, 0.92, 0.36, 1.0];
    let dark_emerald = [0.08, 0.36, 0.26, 1.0];
    let spirit_blue = [0.24, 0.82, 3.15, 1.0];
    let ghost_white = [2.78, 2.84, 2.98, 1.0];
    let skin = [2.72, 2.58, 2.36, 1.0];
    let wood = [1.45, 1.15, 0.65, 1.0];

    // Former-Hell crimson-ember aura behind Orin
    b.push_disc(0.0, 2.0, 44.0, 36, [2.75, 0.26, 0.22, 0.38], [1.65, 0.08, 0.12, 0.0]);
    b.push_ring(28.5, 31.2, 36, [0.45, 1.45, 0.55, 0.72]);

    // Iconic corpse wheelbarrow on viewer-left: wooden shafts, spoked wheel & white draped shroud!
    b.push_line([-10.5, -2.0], [-23.5, -16.0], 2.0, wood);
    b.push_disc(-21.0, -21.5, 6.2, 16, wood, [0.85, 0.65, 0.32, 1.0]);
    b.push_disc(-21.0, -21.5, 3.4, 12, [0.14, 0.10, 0.12, 1.0], [0.14, 0.10, 0.12, 1.0]);
    b.push_tri([-15.5, -6.5], [-29.0, -20.0], [-14.0, -18.5], ghost_white);

    // Legs & black Mary-Jane shoes with black ribbon garter on viewer-right leg
    b.push_quad([-6.2, -16.0], [-2.0, -16.0], [-3.2, -27.0], [-7.4, -27.0], skin);
    b.push_quad([2.0, -16.0], [6.4, -16.0], [7.2, -27.5], [2.8, -27.5], skin);
    b.push_line([2.2, -19.5], [7.2, -22.5], 1.3, jet);
    b.push_line([7.0, -19.5], [2.4, -22.5], 1.3, jet);
    b.push_disc(-5.5, -27.5, 3.4, 10, jet, jet);
    b.push_disc(5.2, -28.0, 3.4, 10, jet, jet);

    // Deep forest-green ruffled lower skirt hem + dark emerald-teal floral dress body
    b.push_tri([0.0, 9.5], [-18.5, -17.0], [18.5, -17.0], forest);
    b.push_tri([0.0, 10.5], [-14.5, -12.8], [14.5, -12.8], dark_emerald);
    // Subtle cyan-teal floral highlights & white flame emblem on skirt
    b.push_disc(-4.2, -3.5, 2.2, 8, [0.18, 0.85, 0.92, 0.85], dark_emerald);
    b.push_disc(4.5, -6.8, 2.4, 8, [0.18, 0.85, 0.92, 0.85], dark_emerald);
    b.push_tri([7.5, -9.5], [11.5, -12.2], [9.5, -5.8], ghost_white);

    // Ruffled forest-green collar + thin crimson choker ribbon
    b.push_quad([-6.5, 13.0], [6.5, 13.0], [7.8, 9.6], [-7.8, 9.6], forest);
    b.push_line([-5.8, 10.2], [5.8, 10.2], 1.6, crimson_hair);

    // Raised viewer-right hand cradling a blazing electric-blue hitodama soul orb!
    b.push_line([7.0, 6.5], [15.0, 5.0], 3.0, dark_emerald);
    b.push_disc(17.5, 6.5, 6.8, 16, spirit_blue, [0.16, 0.32, 2.65, 0.15]);
    b.push_tri([14.5, 7.5], [20.5, 7.5], [22.5, 16.5], spirit_blue);
    b.push_disc(17.0, 5.8, 3.6, 12, ghost_white, spirit_blue);

    // Twin fiery crimson braids hanging left & right with black bows!
    b.push_line([-7.5, 17.5], [-12.5, 4.5], 3.8, crimson_hair);
    b.push_line([7.5, 17.5], [13.5, 5.5], 3.8, crimson_hair);
    b.push_disc(-12.2, 5.5, 3.2, 8, jet, jet);
    b.push_disc(13.2, 6.5, 3.2, 8, jet, jet);

    // Pointed black cat ears with crimson inner ears!
    b.push_tri([-8.5, 22.0], [-1.5, 24.5], [-10.5, 32.5], jet);
    b.push_tri([-7.5, 23.0], [-3.2, 24.5], [-9.2, 30.2], crimson_hair);
    b.push_tri([1.5, 24.5], [8.5, 22.0], [10.5, 32.5], jet);
    b.push_tri([3.2, 24.5], [7.5, 23.0], [9.2, 30.2], crimson_hair);

    // Head, fiery crimson bangs & ruby-crimson eyes
    b.push_disc(0.0, 17.6, 7.0, 18, skin, [2.38, 2.22, 1.98, 1.0]);
    b.push_disc(0.0, 20.6, 7.8, 16, crimson_hair, crimson_deep);
    b.push_disc(-2.4, 17.0, 1.55, 8, crimson_hair, [1.25, 0.05, 0.08, 1.0]);
    b.push_disc(2.4, 17.0, 1.55, 8, crimson_hair, [1.25, 0.05, 0.08, 1.0]);
    b.build()
}

/// Orbiting Electric-Blue Hitodama Vengeful Spirit (`vengeful_spirit_orb`, SA Stage 5).
fn make_vengeful_spirit_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Electric-blue hitodama spirit flame halo & wispy upper flame tail
    b.push_disc(0.0, 0.0, 17.5, 24, [0.22, 0.78, 3.15, 0.58], [0.10, 0.28, 2.35, 0.0]);
    b.push_tri([-8.5, 1.0], [8.5, 1.0], [2.5, 18.5], [0.24, 0.85, 3.15, 0.88]);
    b.push_disc(0.0, -0.5, 10.2, 18, [0.35, 1.15, 3.15, 0.96], [0.16, 0.45, 2.45, 0.92]);
    // Ghostly white skull-orb core with twin cobalt eye sockets
    b.push_disc(0.0, 0.0, 6.4, 16, [3.05, 3.10, 3.20, 1.0], [2.25, 2.55, 3.05, 1.0]);
    b.push_disc(-2.1, 0.8, 1.4, 8, [0.12, 0.35, 1.95, 1.0], [0.12, 0.35, 1.95, 1.0]);
    b.push_disc(2.1, 0.8, 1.4, 8, [0.12, 0.35, 1.95, 1.0], [0.12, 0.35, 1.95, 1.0]);
    b.build()
}

/// Raiko Horikawa silhouette (verified from THBWiki DDC Extra official portrait — 40-Boss Milestone!):
/// perched atop her giant dusty-rose floral bass drum with mahogany rim & 8 golden brass lugs,
/// crimson-red wavy bob hair & ruby eyes, crisp white coat & skirt over black-and-red plaid shirt
/// and bright magenta necktie, wooden drumsticks raised in left hand, dark-indigo boots with
/// bass-drum pedal beaters, and a crimson elliptical halo carrying hexagonal thunder taiko pads.
fn make_boss_raiko_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let mahogany = [1.15, 0.16, 0.14, 1.0];
    let drumhead = [2.12, 1.72, 1.78, 1.0];
    let drum_center = [2.42, 2.08, 2.14, 1.0];
    let gold_lug = [2.95, 2.62, 0.35, 1.0];
    let crimson = [2.95, 0.24, 0.28, 1.0];
    let hair_red = [2.55, 0.44, 0.44, 1.0];
    let hair_deep = [1.75, 0.22, 0.26, 1.0];
    let white_coat = [2.85, 2.88, 2.98, 1.0];
    let plaid_dark = [0.18, 0.08, 0.12, 1.0];
    let tie_magenta = [2.65, 0.42, 2.55, 1.0];
    let boot_indigo = [0.28, 0.18, 0.44, 1.0];
    let skin = [2.74, 2.58, 2.38, 1.0];
    let wood = [2.25, 1.92, 1.35, 1.0];

    // Electric thunder-gold & crimson drum halo aura behind Raiko
    b.push_disc(0.0, 0.0, 45.0, 36, [2.75, 0.48, 0.28, 0.34], [2.45, 1.85, 0.18, 0.0]);
    b.push_ring(29.0, 31.4, 36, [3.05, 0.24, 0.28, 0.78]);

    // Giant circular bass drum underneath Raiko's seat!
    b.push_disc(-2.0, -14.0, 16.8, 28, mahogany, mahogany);
    b.push_disc(-2.0, -14.0, 14.8, 28, drum_center, drumhead);
    // 8 golden brass tension lugs around bass drum rim
    for k in 0..8 {
        let ang = (k as f32 / 8.0) * std::f32::consts::TAU;
        let lx = -2.0 + ang.cos() * 15.8;
        let ly = -14.0 + ang.sin() * 15.8;
        b.push_disc(lx, ly, 2.2, 6, gold_lug, [1.95, 1.55, 0.15, 1.0]);
    }

    // Floating crimson taiko-pad halo behind shoulders (4 hexagonal dark-crimson pads with gold rims!)
    for &(px, py) in &[(-21.0_f32, 10.5), (-18.0, 22.0), (19.5, 22.5), (22.5, 11.5)] {
        b.push_disc(px, py, 5.8, 6, gold_lug, gold_lug);
        b.push_disc(px, py, 4.7, 6, crimson, [0.45, 0.05, 0.08, 1.0]);
    }

    // Legs & dark-indigo boots with red laces hanging over the right edge of the bass drum
    b.push_quad([4.0, -2.0], [9.0, -2.0], [14.5, -14.5], [10.0, -14.5], skin);
    b.push_quad([8.0, -1.0], [13.2, -1.0], [19.5, -12.5], [15.0, -12.5], skin);
    b.push_disc(13.5, -16.5, 4.2, 10, boot_indigo, boot_indigo);
    b.push_disc(19.0, -14.5, 4.2, 10, boot_indigo, boot_indigo);

    // Crisp pure-white drummer coat & skirt + black-and-red plaid shirt + bright magenta necktie!
    b.push_tri([0.0, 12.0], [-11.5, -4.5], [12.5, -4.5], white_coat);
    b.push_quad([-4.5, 12.2], [4.5, 12.2], [5.2, 1.5], [-5.2, 1.5], plaid_dark);
    b.push_line([-4.0, 8.2], [4.0, 8.2], 1.2, crimson);
    b.push_line([-4.2, 4.8], [4.2, 4.8], 1.2, crimson);
    b.push_tri([0.0, 12.0], [-2.0, 3.2], [2.0, 3.2], tie_magenta);
    b.push_quad([-6.0, 2.0], [6.0, 2.0], [6.4, 0.0], [-6.4, 0.0], [0.08, 0.08, 0.12, 1.0]);

    // Left hand raised holding twin wooden drumsticks!
    b.push_line([7.2, 8.0], [10.5, 16.5], 2.8, skin);
    b.push_line([9.5, 14.0], [6.5, 25.5], 1.6, wood);
    b.push_line([10.8, 14.0], [12.5, 25.8], 1.6, wood);

    // Head, warm crimson wavy bob hair & ruby eyes
    b.push_disc(0.0, 18.8, 7.2, 18, skin, [2.38, 2.22, 2.00, 1.0]);
    b.push_disc(0.0, 21.8, 8.4, 18, hair_red, hair_deep);
    b.push_disc(-2.5, 18.2, 1.55, 8, crimson, [1.25, 0.06, 0.12, 1.0]);
    b.push_disc(2.5, 18.2, 1.55, 8, crimson, [1.25, 0.06, 0.12, 1.0]);
    b.build()
}

/// Orbiting Hexagonal Crimson-Lacquer Thunder Taiko Drum Pad (`taiko_drum_orb`, DDC Extra).
fn make_taiko_drum_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Electric thunder-gold glow & hexagonal crimson-lacquer taiko drumhead
    b.push_disc(0.0, 0.0, 17.5, 24, [3.05, 2.35, 0.25, 0.48], [2.65, 0.35, 0.18, 0.0]);
    b.push_disc(0.0, 0.0, 12.6, 6, [0.14, 0.05, 0.07, 1.0], [0.14, 0.05, 0.07, 1.0]);
    b.push_disc(0.0, 0.0, 10.6, 6, [3.05, 0.22, 0.26, 1.0], [1.45, 0.08, 0.12, 1.0]);
    b.push_ring(10.8, 12.6, 6, [3.05, 2.65, 0.32, 0.96]);
    // Luminous primal-beat spark core
    b.push_disc(0.0, 0.0, 3.4, 10, [3.15, 3.10, 2.55, 1.0], [2.95, 2.25, 0.35, 0.8]);
    b.build()
}

/// Mamizou Futatsuiwa silhouette (verified from THBWiki TD Extra official portrait):
/// giant fluffy dark-brown & warm-tan striped tanuki tail behind right shoulder, pointed
/// dark-brown tanuki ears topped with a vibrant emerald transformation leaf, fluffy chestnut
/// bob hair, round silver spectacles & emerald eye, olive-tan sleeveless tunic with dusty-mauve
/// lace collar, tucked white account ledger & ceramic sake bottle with amber stopper, and
/// deep russet-maroon puffy skirt decorated with golden-tan wave swirls!
fn make_boss_mamizou_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let tail_dark = [0.62, 0.24, 0.16, 1.0];
    let tail_tan = [1.82, 1.48, 0.96, 1.0];
    let leaf_green = [0.55, 2.65, 0.62, 1.0];
    let leaf_dark = [0.18, 1.42, 0.28, 1.0];
    let hair_brown = [1.45, 0.68, 0.56, 1.0];
    let hair_deep = [0.78, 0.28, 0.24, 1.0];
    let tunic_olive = [1.88, 1.66, 0.98, 1.0];
    let collar_mauve = [2.05, 1.62, 1.64, 1.0];
    let skirt_russet = [1.48, 0.42, 0.36, 1.0];
    let skirt_dark = [0.78, 0.18, 0.16, 1.0];
    let skin = [2.68, 2.64, 2.34, 1.0];
    let sake_white = [2.62, 2.66, 2.74, 1.0];
    let amber = [2.85, 1.85, 0.24, 1.0];

    // Full harvest-moon crimson-amber tanuki aura behind Mamizou
    b.push_disc(0.0, 2.0, 44.0, 36, [2.65, 0.46, 0.28, 0.36], [2.45, 1.72, 0.52, 0.0]);
    b.push_ring(28.5, 31.2, 36, [2.95, 0.42, 0.32, 0.78]);

    // GIANT fluffy striped tanuki tail sweeping behind her right side!
    b.push_disc(14.5, 12.5, 15.0, 20, tail_dark, tail_dark);
    b.push_disc(15.5, 18.5, 11.8, 18, tail_tan, tail_tan);
    b.push_disc(14.0, 24.5, 9.8, 18, tail_dark, tail_dark);
    b.push_disc(12.0, 4.5, 13.5, 18, tail_tan, tail_tan);
    b.push_disc(9.5, -3.5, 11.5, 18, tail_dark, tail_dark);

    // Puffy deep russet-maroon skirt with golden-tan wave accents & lilac bloomers
    b.push_disc(-4.0, -16.5, 4.2, 10, collar_mauve, collar_mauve);
    b.push_disc(4.0, -16.5, 4.2, 10, collar_mauve, collar_mauve);
    b.push_disc(0.0, -8.5, 14.2, 22, skirt_russet, skirt_dark);
    b.push_disc(-7.5, -9.5, 4.2, 10, tail_tan, tail_tan);
    b.push_disc(7.8, -10.0, 3.8, 10, tail_tan, tail_tan);

    // Olive-tan sleeveless tunic, mauve lace shoulder collar, sake bottle & ledger at waist
    b.push_tri([0.0, 12.5], [-10.0, -3.5], [10.0, -3.5], tunic_olive);
    b.push_quad([-11.8, 10.5], [11.8, 10.5], [8.5, 6.2], [-8.5, 6.2], collar_mauve);
    // White account ledger (left waist) & ceramic sake tokkuri with amber stopper (right waist)
    b.push_quad([-7.2, 2.2], [-1.8, 2.8], [-1.2, -5.2], [-6.8, -5.8], sake_white);
    b.push_disc(5.2, -1.8, 4.4, 14, sake_white, [2.15, 2.20, 2.28, 1.0]);
    b.push_disc(3.5, 2.4, 1.8, 8, amber, amber);

    // Pointed dark-brown tanuki ears behind head
    b.push_tri([-5.5, 21.5], [-9.2, 31.2], [-1.5, 24.5], tail_dark);
    b.push_tri([5.5, 21.5], [9.2, 31.0], [1.5, 24.5], tail_dark);

    // Fluffy chestnut bob hair, face, round silver spectacles & emerald eye
    b.push_disc(0.0, 20.5, 9.8, 20, hair_brown, hair_deep);
    b.push_disc(0.0, 18.2, 7.0, 18, skin, [2.36, 2.28, 2.02, 1.0]);
    // Round silver-rimmed spectacles (centered discs!)
    b.push_disc(-2.7, 18.0, 2.4, 12, [0.35, 0.45, 0.42, 1.0], [0.35, 0.45, 0.42, 1.0]);
    b.push_disc(-2.7, 18.0, 1.8, 12, skin, skin);
    b.push_disc(2.8, 18.0, 2.4, 12, [0.35, 0.45, 0.42, 1.0], [0.35, 0.45, 0.42, 1.0]);
    b.push_disc(2.8, 18.0, 1.8, 12, leaf_green, [0.22, 0.95, 0.45, 1.0]);

    // Iconic vibrant emerald-green transformation leaf perched atop her head!
    b.push_tri([-7.8, 24.5], [4.5, 29.8], [1.2, 23.8], leaf_green);
    b.push_line([-5.5, 25.0], [5.8, 30.2], 0.85, leaf_dark);
    b.build()
}

/// Orbiting Bake-Danuki Transformation Leaf & Full-Moon Emblem (`tanuki_leaf_orb`, TD Extra).
fn make_tanuki_leaf_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Luminous emerald-gold transformation glow
    b.push_disc(0.0, 0.0, 17.5, 24, [0.55, 2.85, 0.88, 0.50], [2.65, 1.85, 0.35, 0.0]);
    b.push_ring(10.8, 12.6, 24, [2.95, 2.45, 0.68, 0.90]);
    // Stylized vivid emerald tanuki leaf silhouette inside ring
    b.push_tri([-8.5, -4.5], [8.8, 6.2], [2.2, -7.8], [0.42, 2.95, 0.65, 1.0]);
    b.push_tri([-8.5, -4.5], [8.8, 6.2], [-3.2, 7.2], [0.78, 3.10, 0.92, 1.0]);
    b.push_line([-9.5, -5.2], [9.5, 6.8], 1.1, [0.14, 1.35, 0.28, 1.0]);
    b.build()
}

/// Hong Meiling silhouette (verified from THBWiki EoSD Stage 3 official portrait):
/// olive-gold beret cap with five-pointed pearl-pink star emblem (`龍`), long vibrant
/// crimson-coral hair with twin front braids & black bows, deep ocean-blue eyes, white
/// collared blouse with black neck ribbon under olive-emerald Chinese qipao vest & skirt
/// with pale-mint frog clasps & side scroll sash!
fn make_boss_meiling_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let hair_coral = [2.95, 0.58, 0.48, 1.0];
    let hair_deep = [2.15, 0.24, 0.22, 1.0];
    let beret_olive = [1.85, 1.72, 1.08, 1.0];
    let star_pink = [2.95, 2.22, 2.08, 1.0];
    let qipao_olive = [1.38, 1.32, 0.26, 1.0];
    let qipao_dark = [0.78, 0.72, 0.14, 1.0];
    let sash_mint = [1.45, 2.55, 2.05, 1.0];
    let blouse_white = [2.78, 2.82, 2.95, 1.0];
    let ribbon_black = [0.12, 0.12, 0.16, 1.0];
    let eye_blue = [0.22, 1.05, 2.45, 1.0];
    let skin = [2.72, 2.56, 2.30, 1.0];

    // Prismatic rainbow-jade chi aura behind Meiling
    b.push_disc(0.0, 2.0, 44.0, 36, [0.45, 2.35, 1.65, 0.36], [2.75, 0.58, 0.85, 0.0]);
    b.push_ring(28.5, 31.2, 36, [2.95, 2.35, 0.48, 0.76]);

    // Long flowing vibrant crimson-coral hair behind shoulders
    b.push_quad([-15.5, 19.0], [15.5, 19.0], [18.5, -6.5], [-18.5, -6.5], hair_deep);
    b.push_disc(0.0, 20.5, 11.2, 20, hair_coral, hair_deep);

    // Olive-emerald Chinese qipao dress skirt + pale-mint side scroll sash
    b.push_tri([0.0, 4.0], [-15.5, -21.0], [15.5, -21.0], qipao_olive);
    b.push_quad([5.2, -3.5], [10.5, -3.5], [13.2, -20.5], [7.8, -20.5], sash_mint);

    // White ruffled waist trim & collared short-sleeve blouse + olive qipao vest
    b.push_quad([-9.5, -2.0], [9.5, -2.0], [10.2, -4.8], [-10.2, -4.8], blouse_white);
    b.push_quad([-8.8, 12.2], [8.8, 12.2], [9.4, -2.5], [-9.4, -2.5], qipao_olive);
    b.push_quad([-4.8, 13.0], [4.8, 13.0], [3.8, 7.8], [-3.8, 7.8], blouse_white);
    // Pale-mint Chinese frog clasps & black neck bow
    b.push_line([-3.5, 4.5], [3.5, 4.5], 1.0, sash_mint);
    b.push_line([-3.5, 1.2], [3.5, 1.2], 1.0, sash_mint);
    b.push_tri([0.0, 10.5], [-3.8, 6.2], [3.8, 6.2], ribbon_black);

    // Twin front crimson braids with black bow ties
    b.push_line([-8.2, 14.5], [-10.8, 1.0], 2.2, hair_coral);
    b.push_line([8.2, 14.5], [10.8, 1.0], 2.2, hair_coral);
    b.push_disc(-11.2, 1.0, 2.3, 8, ribbon_black, ribbon_black);
    b.push_disc(11.2, 1.0, 2.3, 8, ribbon_black, ribbon_black);

    // Face & deep ocean-blue eyes
    b.push_disc(0.0, 18.2, 7.2, 18, skin, [2.38, 2.22, 1.98, 1.0]);
    b.push_disc(-2.6, 17.8, 1.65, 10, eye_blue, [0.06, 0.25, 0.85, 1.0]);
    b.push_disc(2.6, 17.8, 1.65, 10, eye_blue, [0.06, 0.25, 0.85, 1.0]);

    // Iconic olive-gold beret cap with 5-pointed pearl-pink star emblem (`龍`)!
    b.push_disc(0.5, 25.5, 9.8, 18, beret_olive, qipao_dark);
    for k in 0..5 {
        let a = (k as f32 / 5.0) * std::f32::consts::TAU + std::f32::consts::FRAC_PI_2;
        let tip = [0.5 + a.cos() * 4.8, 25.8 + a.sin() * 4.8];
        let l = [0.5 + (a - 0.55).cos() * 2.0, 25.8 + (a - 0.55).sin() * 2.0];
        let r = [0.5 + (a + 0.55).cos() * 2.0, 25.8 + (a + 0.55).sin() * 2.0];
        b.push_tri(tip, l, r, star_pink);
    }
    b.build()
}

/// Orbiting Five-Pointed Rainbow Dragon-Star Emblem (`dragon_star_orb`, EoSD Stage 3).
fn make_dragon_star_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 17.0, 24, [0.55, 2.85, 2.35, 0.48], [2.85, 0.45, 0.72, 0.0]);
    b.push_ring(10.6, 12.4, 24, [3.05, 2.55, 0.42, 0.92]);
    for k in 0..5 {
        let a = (k as f32 / 5.0) * std::f32::consts::TAU + std::f32::consts::FRAC_PI_2;
        let tip = [a.cos() * 10.2, a.sin() * 10.2];
        let l = [(a - 0.52).cos() * 4.2, (a - 0.52).sin() * 4.2];
        let r = [(a + 0.52).cos() * 4.2, (a + 0.52).sin() * 4.2];
        b.push_tri(tip, l, r, [3.10, 2.45, 2.15, 1.0]);
    }
    b.push_disc(0.0, 0.0, 3.4, 10, [3.15, 3.10, 2.95, 1.0], [2.95, 2.15, 0.45, 0.85]);
    b.build()
}

/// Doremy Sweet silhouette (LoLK Stage 3 Boss, verified from THBWiki `doremy_1.png`):
/// oversized crimson-magenta nightcap with pale-pink lace brim & long trailing crimson tail
/// ending in a big white pom-pom, short deep-cobalt hair & cobalt eyes, deep plum-black dress
/// with pale-pink front apron studded with alternating white & dark-plum pom-poms, curling
/// pale-lavender baku tail with dark-plum tuft, glowing fuzzy magenta dream soul in her right
/// hand, and dark-cobalt dream journal in her left arm!
fn make_boss_doremy_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let cap_red = [2.95, 0.24, 0.56, 1.0];
    let cap_deep = [2.10, 0.12, 0.34, 1.0];
    let brim_pink = [2.95, 2.58, 2.75, 1.0];
    let hair_cobalt = [0.16, 0.24, 2.25, 1.0];
    let hair_deep = [0.08, 0.10, 1.35, 1.0];
    let dress_plum = [0.22, 0.04, 0.16, 1.0];
    let dress_hi = [0.46, 0.10, 0.32, 1.0];
    let apron_pink = [2.90, 2.52, 2.72, 1.0];
    let pom_white = [2.98, 2.86, 2.96, 1.0];
    let pom_dark = [0.34, 0.08, 0.22, 1.0];
    let tail_lav = [2.25, 1.65, 2.45, 1.0];
    let book_blue = [0.20, 0.28, 1.95, 1.0];
    let soul_pink = [3.10, 0.95, 2.35, 0.95];
    let skin = [2.78, 2.66, 2.52, 1.0];

    // Dreamy magenta-indigo baku aura behind Doremy
    b.push_disc(0.0, 2.0, 44.0, 36, [1.55, 0.35, 2.35, 0.34], [0.20, 0.12, 1.35, 0.0]);
    b.push_ring(28.5, 31.2, 36, [2.75, 0.82, 2.25, 0.72]);

    // Curling pale-lavender tapir/baku tail with dark-plum tuft sweeping behind lower skirt
    b.push_line([10.0, -14.0], [18.5, -20.5], 2.4, tail_lav);
    b.push_line([18.5, -20.5], [4.0, -24.5], 2.2, tail_lav);
    b.push_line([4.0, -24.5], [-13.5, -21.5], 2.0, tail_lav);
    b.push_tri([-13.5, -21.5], [-21.5, -18.5], [-19.0, -24.5], pom_dark);

    // Trailing crimson nightcap tail with big fluffy white pom-pom behind right shoulder
    b.push_tri([-5.0, 24.0], [-14.0, 14.5], [-6.0, 11.0], cap_deep);
    b.push_disc(-13.2, 11.8, 3.8, 12, pom_white, brim_pink);

    // Deep plum-black flared skirt with contrasting pale-pink front apron
    b.push_tri([0.0, 6.0], [-18.5, -20.0], [18.5, -20.0], dress_plum);
    b.push_tri([0.0, 4.0], [-10.5, -12.5], [10.5, -12.5], apron_pink);
    // Plum bodice + puff sleeves
    b.push_quad([-8.8, 12.2], [8.8, 12.2], [9.4, 2.2], [-9.4, 2.2], dress_hi);
    b.push_disc(-10.6, 8.2, 4.4, 12, dress_plum, dress_plum);
    b.push_disc(10.6, 8.2, 4.4, 12, dress_plum, dress_plum);
    b.push_quad([-4.6, 13.0], [4.6, 13.0], [3.8, 10.6], [-3.8, 10.6], brim_pink);

    // Signature contrasting pom-pom spheres: white pom-poms on dark skirt/bodice, dark on apron!
    let white_poms: [(f32, f32, f32); 7] = [
        (-13.8, -14.5, 2.9),
        (-5.8, -17.8, 2.9),
        (5.8, -17.8, 2.9),
        (13.8, -14.5, 2.9),
        (-11.4, 7.6, 2.0),
        (11.4, 7.6, 2.0),
        (0.0, 5.4, 2.1),
    ];
    for &(px, py, pr) in &white_poms {
        b.push_disc(px, py, pr, 10, pom_white, brim_pink);
    }
    let dark_poms: [(f32, f32, f32); 4] = [
        (-4.5, -4.5, 2.2),
        (4.5, -4.5, 2.2),
        (0.0, -9.2, 2.3),
        (-7.5, -9.0, 2.0),
    ];
    for &(px, py, pr) in &dark_poms {
        b.push_disc(px, py, pr, 10, pom_dark, dress_plum);
    }

    // Glowing fuzzy magenta-pink dream soul (`梦魂`) held above her right hand!
    b.push_disc(-21.5, 16.5, 9.2, 16, [3.0, 0.85, 2.35, 0.55], [2.4, 0.35, 1.85, 0.0]);
    b.push_disc(-21.5, 16.5, 5.4, 14, [3.15, 2.10, 2.85, 1.0], soul_pink);

    // Dark-cobalt dream journal/book cradled in her left arm!
    b.push_quad([7.5, 3.0], [16.5, 8.2], [18.5, 4.0], [9.5, -1.2], book_blue);
    b.push_line([16.5, 8.2], [18.5, 4.0], 1.2, pom_white);

    // Head, short deep-cobalt hair & bright cobalt-blue eyes
    b.push_disc(0.0, 18.4, 7.2, 18, skin, [2.42, 2.30, 2.16, 1.0]);
    b.push_disc(0.0, 21.0, 7.8, 16, hair_cobalt, hair_deep);
    b.push_disc(-2.5, 18.0, 1.75, 10, hair_cobalt, [0.05, 0.08, 0.65, 1.0]);
    b.push_disc(2.5, 18.0, 1.75, 10, hair_cobalt, [0.05, 0.08, 0.65, 1.0]);

    // Iconic oversized crimson-magenta Santa/nightcap with pale-pink brim!
    b.push_disc(2.2, 26.2, 9.2, 18, cap_red, cap_deep);
    b.push_quad([-8.8, 22.8], [9.2, 22.8], [8.5, 20.4], [-8.2, 20.4], brim_pink);
    b.build()
}

/// Orbiting Glowing Dream-Soul Sphere (`dream_soul_orb`, LoLK Stage 3).
fn make_dream_soul_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 17.5, 24, [2.65, 0.72, 2.35, 0.48], [0.45, 0.25, 1.95, 0.0]);
    b.push_ring(10.8, 12.6, 24, [2.95, 1.55, 2.85, 0.90]);
    b.push_ring(6.6, 7.8, 20, [1.25, 1.85, 3.10, 0.85]);
    b.push_disc(0.0, 0.0, 4.8, 14, [3.15, 2.85, 3.10, 1.0], [2.95, 0.95, 2.35, 0.92]);
    b.build()
}

/// Shou Toramaru silhouette (UFO Stage 5 Boss, verified from THBWiki `shou_2.png`):
/// spiky golden hair with black tiger stripes, orange-crimson lotus hair ornament, arching white
/// celestial hagoromo scarf halo, crimson-burgundy armored vest with black bow & gold clasp ring,
/// golden-yellow tiger-striped waist apron with black stripes & purple/white scalloped hem,
/// crimson-to-orange lotus skirt, glowing bronze-gold Jeweled Pagoda with cobalt-core orb in her
/// right hand, and tall black-shafted silver spear in her left hand!
fn make_boss_shou_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let hair_gold = [3.05, 2.55, 0.32, 1.0];
    let tiger_black = [0.10, 0.08, 0.12, 1.0];
    let lotus_orange = [2.95, 1.10, 0.18, 1.0];
    let scarf_white = [2.88, 2.90, 3.08, 0.96];
    let vest_crimson = [1.85, 0.16, 0.28, 1.0];
    let skirt_amber = [2.85, 1.25, 0.14, 1.0];
    let pagoda_bronze = [1.55, 1.05, 0.22, 1.0];
    let pagoda_gold = [3.15, 2.70, 0.55, 1.0];
    let orb_cobalt = [0.25, 0.65, 3.10, 1.0];
    let silver = [2.85, 2.95, 3.10, 1.0];
    let skin = [2.78, 2.66, 2.50, 1.0];

    // Radiant golden-sapphire Bishamonten aura behind Shou
    b.push_disc(0.0, 2.0, 45.0, 36, [2.75, 2.05, 0.45, 0.34], [0.25, 0.65, 2.45, 0.0]);
    b.push_ring(29.0, 31.8, 36, [3.05, 2.45, 0.48, 0.78]);

    // Overarching white celestial hagoromo scarf halo draping over shoulders
    b.push_ring(22.5, 26.2, 32, scarf_white);
    b.push_quad([-18.0, 11.5], [-10.0, 11.5], [-16.0, -11.0], [-23.0, -11.0], scarf_white);
    b.push_quad([10.0, 11.5], [18.0, 11.5], [23.0, -11.0], [16.0, -11.0], scarf_white);

    // Tall black-shafted silver-bladed spear gripped in her left hand!
    b.push_line([18.5, -24.0], [18.5, 29.0], 2.0, tiger_black);
    b.push_tri([18.5, 37.5], [14.5, 27.5], [22.5, 27.5], silver);

    // Crimson-to-amber-orange lotus-scalloped skirt + golden tiger-striped waist apron!
    b.push_tri([0.0, 5.0], [-18.0, -21.0], [18.0, -21.0], skirt_amber);
    b.push_tri([0.0, 5.0], [-16.0, -14.5], [16.0, -14.5], vest_crimson);
    // Yellow tiger-striped apron with black stripes
    b.push_quad([-10.5, 1.5], [10.5, 1.5], [12.5, -8.5], [-12.5, -8.5], hair_gold);
    b.push_line([-9.5, -1.0], [8.5, -0.5], 1.4, tiger_black);
    b.push_line([-10.5, -3.8], [9.5, -3.2], 1.4, tiger_black);
    b.push_line([-11.2, -6.5], [10.5, -6.2], 1.4, tiger_black);

    // Crimson armored bodice, white collar, black ribbon bow & gold clasp ring
    b.push_quad([-9.2, 13.0], [9.2, 13.0], [9.8, 1.5], [-9.8, 1.5], vest_crimson);
    b.push_quad([-6.0, 13.8], [6.0, 13.8], [5.2, 11.2], [-5.2, 11.2], scarf_white);
    b.push_tri([0.0, 11.2], [-4.5, 7.6], [4.5, 7.6], tiger_black);
    b.push_disc(0.0, 4.2, 2.2, 10, pagoda_gold, pagoda_bronze);

    // Glowing Jeweled Pagoda of Bishamonten (`宝塔`) held in her right hand!
    b.push_disc(-19.5, 12.0, 11.5, 18, [0.45, 1.25, 3.05, 0.45], [0.20, 0.55, 2.10, 0.0]);
    b.push_disc(-19.5, 11.5, 4.6, 14, [3.10, 3.05, 2.45, 1.0], [2.75, 2.65, 1.85, 1.0]);
    b.push_disc(-19.5, 11.5, 2.2, 12, orb_cobalt, [0.85, 1.65, 3.15, 1.0]);
    b.push_tri([-19.5, 22.8], [-25.5, 15.8], [-13.5, 15.8], pagoda_bronze);
    b.push_line([-19.5, 22.5], [-19.5, 27.5], 1.6, pagoda_gold);

    // Head, golden tiger-striped hair, olive-gold eyes & orange-crimson lotus ornament!
    b.push_disc(0.0, 18.6, 7.2, 18, skin, [2.42, 2.30, 2.14, 1.0]);
    b.push_disc(0.0, 21.4, 8.2, 16, hair_gold, [2.45, 1.95, 0.20, 1.0]);
    b.push_line([-5.5, 24.5], [-2.0, 20.5], 1.3, tiger_black);
    b.push_line([1.5, 25.0], [5.5, 20.8], 1.3, tiger_black);
    b.push_disc(-2.5, 18.2, 1.65, 10, [1.85, 1.65, 0.25, 1.0], tiger_black);
    b.push_disc(2.5, 18.2, 1.65, 10, [1.85, 1.65, 0.25, 1.0], tiger_black);
    // Fiery orange-crimson lotus hair ornament on top
    b.push_tri([0.0, 31.8], [-7.8, 25.6], [7.8, 25.6], lotus_orange);
    b.push_disc(0.0, 26.8, 2.6, 10, pagoda_gold, lotus_orange);
    b.build()
}

/// Orbiting Jeweled Pagoda of Bishamonten Orb (`pagoda_orb`, UFO Stage 5).
fn make_pagoda_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 17.5, 24, [2.95, 2.35, 0.55, 0.45], [0.25, 0.75, 2.65, 0.0]);
    b.push_ring(10.8, 12.6, 24, [3.10, 2.55, 0.48, 0.92]);
    b.push_disc(0.0, -2.5, 5.2, 14, [3.15, 3.05, 2.45, 1.0], [0.35, 0.85, 3.10, 0.95]);
    b.push_tri([0.0, 9.5], [-7.2, 1.5], [7.2, 1.5], [2.35, 1.75, 0.35, 1.0]);
    b.push_line([0.0, 9.0], [0.0, 13.5], 1.6, [3.15, 2.85, 0.65, 1.0]);
    b.build()
}

/// Yuuka Kazami silhouette (PoFV / LLS, verified from THBWiki `yuuka_5.png` & `yuuka_4.jpg`):
/// wavy short emerald-green hair with pale-mint highlights, crimson-red eyes, crisp white collared
/// blouse with sunny-yellow ruffled cravat, bright crimson-and-rose tartan plaid sleeveless vest
/// and flared skirt with 4 golden-green buttons and a white daisy emblem, plus her iconic large
/// pale-mint/pearl-white translucent parasol behind her shoulder!
fn make_boss_yuuka_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let hair_emerald = [0.18, 2.15, 0.62, 1.0];
    let hair_mint = [1.45, 2.85, 1.75, 1.0];
    let eye_crimson = [3.05, 0.22, 0.30, 1.0];
    let blouse_white = [2.95, 2.95, 3.05, 1.0];
    let cravat_yellow = [3.10, 2.65, 0.28, 1.0];
    let plaid_red = [2.45, 0.20, 0.32, 1.0];
    let plaid_dark = [1.15, 0.08, 0.16, 0.95];
    let plaid_rose = [2.85, 1.35, 1.55, 0.85];
    let parasol_pearl = [2.35, 2.95, 2.60, 0.88];
    let parasol_rib = [1.35, 2.35, 1.75, 0.85];
    let gold_btn = [2.85, 2.45, 0.45, 1.0];
    let skin = [2.82, 2.66, 2.52, 1.0];

    // Radiant golden-sunflower & emerald garden aura behind Yuuka
    b.push_disc(0.0, 2.0, 45.0, 36, [2.85, 2.35, 0.38, 0.34], [0.22, 1.85, 0.48, 0.0]);
    b.push_ring(29.0, 31.8, 36, [2.95, 2.45, 0.35, 0.80]);

    // Iconic large pale-mint / pearl-white translucent parasol behind her shoulder!
    b.push_line([-16.0, -20.0], [18.0, 24.0], 1.8, parasol_rib);
    b.push_disc(16.0, 22.0, 21.5, 24, [2.85, 3.08, 2.92, 0.84], parasol_pearl);
    b.push_ring(19.5, 21.8, 24, parasol_rib);
    for k in 0..6 {
        let a = (k as f32 / 6.0) * TAU + 0.25;
        b.push_line(
            [16.0, 22.0],
            [16.0 + a.cos() * 20.5, 22.0 + a.sin() * 20.5],
            0.9,
            parasol_rib,
        );
    }

    // Flared crimson tartan plaid skirt with diagonal buttons & white daisy emblem!
    b.push_tri([0.0, 5.0], [-19.0, -21.5], [19.0, -21.5], plaid_red);
    // Tartan plaid cross-stripes
    b.push_line([-11.0, -10.0], [11.0, -10.0], 1.2, plaid_dark);
    b.push_line([-15.5, -16.2], [15.5, -16.2], 1.2, plaid_dark);
    b.push_line([-6.0, -1.0], [-11.5, -21.0], 1.1, plaid_rose);
    b.push_line([6.0, -1.0], [11.5, -21.0], 1.1, plaid_rose);
    // Diagonal row of 4 golden-green buttons on skirt
    for idx in 0..4 {
        let bx = -1.5 + (idx as f32) * 2.8;
        let by = -2.5 - (idx as f32) * 3.8;
        b.push_disc(bx, by, 1.35, 8, gold_btn, hair_emerald);
    }
    // White daisy emblem near lower-left skirt hem
    b.push_disc(-9.2, -16.8, 2.9, 10, blouse_white, blouse_white);
    b.push_disc(-9.2, -16.8, 1.2, 8, cravat_yellow, gold_btn);

    // White puffed-sleeve blouse + crimson tartan sleeveless vest + sunny-yellow ruffled cravat!
    b.push_quad([-13.5, 11.8], [13.5, 11.8], [12.0, 2.0], [-12.0, 2.0], blouse_white);
    b.push_quad([-8.8, 12.2], [8.8, 12.2], [9.5, 1.2], [-9.5, 1.2], plaid_red);
    b.push_line([-8.5, 6.5], [8.5, 6.5], 1.0, plaid_dark);
    b.push_line([-4.0, 12.0], [-4.2, 1.5], 0.9, plaid_rose);
    b.push_line([4.0, 12.0], [4.2, 1.5], 0.9, plaid_rose);
    // Crisp white collar & sunny-yellow ruffled cravat/necktie (`yuuka_5.png`!)
    b.push_tri([0.0, 12.8], [-6.8, 10.0], [6.8, 10.0], blouse_white);
    b.push_tri([0.0, 11.5], [-4.2, 5.2], [4.2, 5.2], cravat_yellow);
    b.push_disc(0.0, 9.6, 2.4, 10, cravat_yellow, gold_btn);

    // Head, wavy short emerald-green hair with pale-mint sheen & crimson eyes!
    b.push_disc(0.0, 19.2, 8.8, 18, hair_emerald, [0.10, 1.45, 0.38, 1.0]);
    b.push_disc(-7.8, 15.8, 4.4, 12, hair_emerald, [0.12, 1.55, 0.42, 1.0]);
    b.push_disc(7.8, 15.8, 4.4, 12, hair_emerald, [0.12, 1.55, 0.42, 1.0]);
    b.push_disc(0.0, 18.2, 7.0, 18, skin, [2.46, 2.30, 2.16, 1.0]);
    // Emerald bangs & pale-mint crown highlight
    b.push_quad([-7.8, 24.0], [7.8, 24.0], [6.8, 20.6], [-6.8, 20.6], hair_emerald);
    b.push_line([-4.8, 23.2], [4.8, 23.2], 1.4, hair_mint);
    // Crimson-red eyes
    b.push_disc(-2.5, 17.8, 1.65, 10, eye_crimson, [1.55, 0.08, 0.14, 1.0]);
    b.push_disc(2.5, 17.8, 1.65, 10, eye_crimson, [1.55, 0.08, 0.14, 1.0]);
    b.build()
}

/// Orbiting blooming sunflower familiar (`sunflower_orb`, PoFV / LLS).
fn make_sunflower_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 18.0, 24, [2.95, 2.45, 0.35, 0.42], [0.22, 1.95, 0.48, 0.0]);
    for k in 0..10 {
        let a = (k as f32 / 10.0) * TAU;
        b.push_disc(
            a.cos() * 8.6,
            a.sin() * 8.6,
            4.2,
            10,
            [3.15, 2.75, 0.32, 1.0],
            [2.85, 1.85, 0.18, 0.96],
        );
    }
    b.push_ring(5.2, 6.4, 18, [0.22, 2.25, 0.55, 0.90]);
    b.push_disc(0.0, 0.0, 5.2, 14, [1.55, 0.78, 0.18, 1.0], [0.65, 0.28, 0.08, 1.0]);
    b.build()
}

/// Nitori Kawashiro silhouette (MoF Stage 3 Boss, verified from THBWiki `mof_0.png` & `nitori_3.png`):
/// vibrant emerald-green peaked cap with white wavy emblem, sky-blue wavy twintails with red ties &
/// azure eyes, frilly white collar over sky-blue work dress with criss-crossed black backpack harness
/// straps & gleaming golden chest key, flared pocket-ringed skirt, giant dark forest-green backpack,
/// tall brown cattail reed in her left hand & emerald water-grass in her right hand!
fn make_boss_nitori_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let cap_green = [0.22, 2.25, 0.45, 1.0];
    let pack_dark = [0.10, 0.95, 0.45, 1.0];
    let hair_sky = [0.65, 1.95, 3.05, 1.0];
    let hair_deep = [0.24, 0.95, 2.55, 1.0];
    let dress_sky = [0.85, 2.10, 2.95, 1.0];
    let pocket_sky = [0.48, 1.45, 2.35, 1.0];
    let collar_white = [2.95, 2.98, 3.10, 1.0];
    let strap_dark = [0.10, 0.12, 0.18, 1.0];
    let key_gold = [3.10, 2.55, 0.32, 1.0];
    let reed_brown = [1.45, 0.78, 0.22, 1.0];
    let tie_red = [2.95, 0.25, 0.32, 1.0];
    let skin = [2.82, 2.66, 2.50, 1.0];

    // Shimmering hydro-cyan & emerald river aura behind Nitori
    b.push_disc(0.0, 2.0, 44.0, 36, [0.35, 2.05, 3.05, 0.34], [0.12, 1.65, 1.45, 0.0]);
    b.push_ring(28.5, 31.2, 36, [0.45, 2.45, 3.10, 0.78]);

    // Giant dark forest-green kappa backpack behind her right/back!
    b.push_disc(11.5, 2.5, 14.5, 20, pack_dark, [0.06, 0.55, 0.28, 1.0]);
    b.push_disc(21.5, 0.5, 5.2, 12, cap_green, pack_dark);

    // Tall brown cattail reed held diagonally in her left hand + emerald water-grass in right!
    b.push_line([-5.0, -14.0], [18.5, 20.5], 1.5, strap_dark);
    b.push_disc(17.5, 19.5, 4.4, 12, reed_brown, [0.95, 0.45, 0.12, 1.0]);
    b.push_line([-16.5, 6.0], [-24.0, -5.0], 1.5, cap_green);
    b.push_line([-16.5, 6.0], [-26.0, 10.0], 1.4, cap_green);

    // Flared sky-blue kappa skirt with ring of puffy buttoned pockets along hem!
    b.push_tri([0.0, 5.0], [-19.5, -20.5], [19.5, -20.5], dress_sky);
    for idx in 0..4 {
        let px = -12.0 + (idx as f32) * 8.0;
        b.push_quad([px - 3.0, -13.5], [px + 3.0, -13.5], [px + 3.4, -19.2], [px - 3.4, -19.2], pocket_sky);
        b.push_disc(px, -15.2, 0.9, 6, strap_dark, strap_dark);
    }

    // Sky-blue blouse, frilly white collar, criss-crossed black harness & golden chest key!
    b.push_quad([-11.5, 11.8], [11.5, 11.8], [10.5, 1.8], [-10.5, 1.8], dress_sky);
    b.push_tri([0.0, 12.6], [-7.2, 9.2], [7.2, 9.2], collar_white);
    b.push_line([-8.2, 11.2], [8.2, 3.2], 1.3, strap_dark);
    b.push_line([8.2, 11.2], [-8.2, 3.2], 1.3, strap_dark);
    // Gleaming golden key hanging at center of chest harness (`mof_0.png`!)
    b.push_disc(0.0, 7.6, 2.2, 10, key_gold, [2.25, 1.65, 0.18, 1.0]);
    b.push_line([0.0, 6.5], [0.0, 2.2], 1.4, key_gold);

    // Sky-blue wavy twintails with red ties, face & azure eyes!
    b.push_disc(-10.5, 17.5, 5.6, 14, hair_sky, hair_deep);
    b.push_disc(10.5, 17.5, 5.6, 14, hair_sky, hair_deep);
    b.push_disc(-7.5, 20.5, 1.7, 8, tie_red, tie_red);
    b.push_disc(7.5, 20.5, 1.7, 8, tie_red, tie_red);
    b.push_disc(0.0, 18.0, 7.0, 18, skin, [2.46, 2.30, 2.16, 1.0]);
    b.push_quad([-7.4, 23.0], [7.4, 23.0], [6.6, 20.0], [-6.6, 20.0], hair_sky);
    b.push_disc(-2.5, 17.6, 1.65, 10, hair_deep, strap_dark);
    b.push_disc(2.5, 17.6, 1.65, 10, hair_deep, strap_dark);

    // Iconic bright emerald-green kappa peaked cap with white wavy water emblem!
    b.push_quad([-11.5, 22.8], [11.5, 22.8], [9.5, 25.2], [-9.5, 25.2], cap_green);
    b.push_disc(0.0, 26.8, 7.8, 18, cap_green, pack_dark);
    b.push_line([-2.8, 28.4], [2.4, 27.0], 1.5, collar_white);
    b.push_line([2.4, 27.0], [-2.2, 25.4], 1.5, collar_white);
    b.build()
}

/// Orbiting Kappa Hydro-Gear Water Orb (`kappa_water_orb`, MoF Stage 3).
fn make_kappa_water_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 17.5, 24, [0.35, 2.35, 3.10, 0.45], [0.12, 1.75, 1.35, 0.0]);
    b.push_ring(10.2, 12.2, 24, [0.25, 2.65, 0.95, 0.92]);
    for k in 0..6 {
        let a = (k as f32 / 6.0) * TAU;
        b.push_disc(a.cos() * 12.6, a.sin() * 12.6, 2.0, 8, [0.35, 2.85, 1.25, 0.95], [0.15, 1.85, 0.75, 0.90]);
    }
    b.push_disc(0.0, 0.0, 6.2, 16, [3.15, 3.20, 3.25, 1.0], [0.35, 2.25, 3.10, 0.95]);
    b.build()
}

/// Sagume Kishin silhouette (LoLK Stage 4 Boss, verified from THBWiki `sagume_6.png`):
/// single feathered silver-white angel wing extending strictly from her right shoulder, short
/// silver-white bob hair & crimson eyes, cream-beige tailored open blazer with black shoulder/lapel
/// swirl accents, deep plum-magenta dress with jagged black flame-hemmed skirt, and bright scarlet
/// bow tie with gold-rimmed dark button clasp!
fn make_boss_sagume_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let wing_silver = [2.85, 2.92, 3.05, 0.94];
    let wing_shadow = [1.85, 1.92, 2.10, 0.88];
    let hair_silver = [2.45, 2.52, 2.68, 1.0];
    let blazer_cream = [2.45, 2.38, 2.05, 1.0];
    let plum_dress = [1.55, 0.14, 0.62, 1.0];
    let hem_black = [0.10, 0.05, 0.12, 1.0];
    let bow_red = [3.05, 0.18, 0.26, 1.0];
    let gold_clasp = [2.95, 2.45, 0.35, 1.0];
    let skin = [2.82, 2.74, 2.56, 1.0];

    // Luminous crimson-silver Lunarian fate-reversal aura behind Sagume
    b.push_disc(0.0, 2.0, 44.0, 36, [2.15, 0.32, 0.95, 0.34], [0.85, 0.12, 0.45, 0.0]);
    b.push_ring(28.5, 31.2, 36, [2.95, 0.38, 0.55, 0.80]);

    // Iconic SINGLE feathered silver-white heron/angel wing on her right (viewer's left!)
    b.push_tri([-4.0, 12.0], [-44.0, 18.0], [-24.0, 4.0], wing_silver);
    b.push_tri([-5.0, 9.0], [-36.0, 6.0], [-18.0, -4.0], wing_shadow);
    b.push_tri([-4.0, 6.0], [-26.0, -3.0], [-11.0, -10.0], wing_silver);
    b.push_line([-6.0, 11.5], [-40.0, 16.5], 1.2, [3.15, 3.15, 3.20, 0.95]);

    // Deep plum-magenta dress with jagged black flame-scalloped lower hem (`sagume_6.png`!)
    b.push_tri([0.0, 6.0], [-17.5, -20.5], [17.5, -20.5], plum_dress);
    for idx in 0..4 {
        let sx = -12.0 + (idx as f32) * 8.0;
        b.push_tri([sx, -13.0], [sx - 4.2, -22.5], [sx + 4.2, -21.0], hem_black);
    }

    // Plum inner blouse + cream-beige tailored open blazer lapels with black shoulder swirls
    b.push_quad([-8.8, 12.2], [8.8, 12.2], [8.2, 1.0], [-8.2, 1.0], plum_dress);
    b.push_quad([-12.5, 11.8], [-3.2, 11.8], [-4.5, -2.5], [-10.5, -2.5], blazer_cream);
    b.push_quad([3.2, 11.8], [12.5, 11.8], [10.5, -2.5], [4.5, -2.5], blazer_cream);
    b.push_line([-11.2, 10.6], [-5.5, 9.2], 1.3, hem_black);
    b.push_line([-9.5, -1.8], [-5.2, -1.8], 1.1, hem_black);
    b.push_line([5.2, -1.8], [9.5, -1.8], 1.1, hem_black);

    // Bright scarlet bow tie + gold-rimmed dark clasp at collar (`sagume_6.png`!)
    b.push_tri([0.0, 11.0], [-5.2, 13.0], [-4.8, 9.0], bow_red);
    b.push_tri([0.0, 11.0], [5.2, 13.0], [4.8, 9.0], bow_red);
    b.push_disc(0.0, 11.0, 1.9, 10, gold_clasp, hem_black);

    // Head, short silver-white bob hair & crimson eyes!
    b.push_disc(0.0, 18.8, 8.2, 18, hair_silver, wing_shadow);
    b.push_disc(0.0, 18.0, 6.8, 18, skin, [2.46, 2.38, 2.22, 1.0]);
    b.push_quad([-7.4, 23.6], [7.4, 23.6], [6.4, 20.4], [-6.4, 20.4], hair_silver);
    b.push_disc(-2.5, 17.8, 1.65, 10, bow_red, hem_black);
    b.push_disc(2.5, 17.8, 1.65, 10, bow_red, hem_black);
    b.build()
}

/// Orbiting crimson-haloed Lunar Yin-Yang Orb (`sagume_orb`, LoLK Stage 4).
fn make_sagume_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 18.0, 24, [3.05, 0.28, 0.42, 0.55], [1.45, 0.08, 0.22, 0.0]);
    b.push_disc(0.0, 0.0, 9.4, 20, [3.15, 3.15, 3.20, 1.0], [2.75, 2.75, 2.85, 0.98]);
    b.push_disc(0.0, 4.4, 4.4, 14, [2.65, 0.16, 0.28, 1.0], [1.95, 0.08, 0.18, 1.0]);
    b.push_disc(0.0, 4.4, 1.7, 10, [3.15, 3.15, 3.20, 1.0], [2.95, 2.95, 3.05, 1.0]);
    b.push_disc(0.0, -4.4, 1.7, 10, [2.65, 0.16, 0.28, 1.0], [1.95, 0.08, 0.18, 1.0]);
    b.build()
}

/// Minamitsu Murasa silhouette (TH12 UFO Stage 4 Boss, verified from THBWiki `portrait.png`):
/// giant curved steel ship's anchor behind her back, crisp white sailor middy uniform & pleated
/// shorts trimmed with deep sea-teal double-striped bands, bright crimson sailor neckerchief,
/// raised right hand gripping a wooden bailing ladle (`hishaku`), wavy black bob hair, luminous
/// sea-emerald eyes, and jaunty tilted white sailor cap with navy anchor badge!
fn make_boss_murasa_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let anchor_steel = [1.52, 1.68, 1.85, 0.96];
    let anchor_dark = [0.75, 0.88, 1.02, 0.96];
    let uniform_white = [2.85, 2.90, 3.05, 1.0];
    let sailor_teal = [0.16, 0.72, 0.72, 1.0];
    let scarf_red = [3.10, 0.20, 0.28, 1.0];
    let hair_black = [0.09, 0.11, 0.15, 1.0];
    let eye_teal = [0.14, 1.85, 1.72, 1.0];
    let wood_ladle = [2.05, 1.78, 1.18, 1.0];
    let skin = [2.82, 2.74, 2.54, 1.0];

    // Abyssal sea-mist & phantom harbor aura behind Murasa
    b.push_disc(0.0, 2.0, 45.0, 36, [0.22, 1.38, 1.95, 0.34], [0.06, 0.35, 0.88, 0.0]);
    b.push_ring(29.0, 31.6, 36, [0.35, 2.45, 2.25, 0.78]);

    // Giant steel ship's anchor curving behind her silhouette (`portrait.png`!)
    b.push_line([-26.0, 10.0], [-20.0, -14.0], 5.2, anchor_steel);
    b.push_line([-20.0, -14.0], [22.0, -12.0], 5.6, anchor_steel);
    b.push_line([10.0, 2.0], [24.0, 18.0], 4.2, anchor_steel);
    b.push_line([11.0, 14.0], [26.0, 1.0], 3.4, anchor_dark);
    b.push_tri([-28.0, 16.0], [-33.0, 4.0], [-21.0, 8.0], anchor_dark);
    b.push_tri([27.0, -10.0], [18.0, -17.0], [20.0, -7.0], anchor_dark);
    b.push_disc(26.5, 20.5, 4.4, 14, anchor_steel, anchor_dark);

    // Raised wooden bailing ladle (`hishaku`) in her right hand (viewer's left!)
    b.push_line([-16.5, 9.0], [-25.5, 28.0], 2.2, wood_ladle);
    b.push_quad([-31.0, 34.0], [-21.0, 32.0], [-22.5, 25.5], [-30.0, 27.0], wood_ladle);

    // White pleated sailor skirt/shorts + deep sea-teal striped hem (`portrait.png`!)
    b.push_tri([0.0, 4.0], [-17.0, -19.5], [17.0, -19.5], uniform_white);
    b.push_quad([-16.8, -19.5], [16.8, -19.5], [15.4, -15.4], [-15.4, -15.4], sailor_teal);
    b.push_line([-15.8, -17.4], [15.8, -17.4], 1.0, uniform_white);

    // White sailor middy blouse + deep sea-teal sailor collar & short cuffs
    b.push_quad([-11.5, 11.8], [11.5, 11.8], [10.0, -1.5], [-10.0, -1.5], uniform_white);
    b.push_tri([0.0, 6.2], [-11.6, 12.2], [11.6, 12.2], sailor_teal);
    b.push_line([-9.5, 11.2], [9.5, 11.2], 1.0, uniform_white);
    // Vivid crimson sailor neckerchief streaming at chest
    b.push_tri([0.0, 9.5], [-4.5, 1.0], [4.5, 1.0], scarf_red);
    b.push_tri([0.0, 5.5], [-2.8, -4.5], [3.2, -3.5], scarf_red);

    // Wavy jet-black bob hair, sea-emerald eyes & tilted white sailor cap with navy anchor!
    b.push_disc(0.0, 18.6, 8.8, 18, hair_black, [0.18, 0.22, 0.28, 1.0]);
    b.push_disc(0.0, 17.8, 6.7, 18, skin, [2.46, 2.38, 2.22, 1.0]);
    b.push_quad([-7.8, 23.8], [7.8, 23.8], [6.8, 20.3], [-6.8, 20.3], hair_black);
    b.push_disc(-2.5, 17.7, 1.7, 10, eye_teal, hair_black);
    b.push_disc(2.5, 17.7, 1.7, 10, eye_teal, hair_black);
    // Jaunty tilted white sailor cap perched on upper-left head
    b.push_tri([-11.5, 22.8], [-3.2, 29.8], [-0.5, 23.5], uniform_white);
    b.push_line([-10.5, 22.8], [-1.0, 23.5], 1.8, [0.22, 0.45, 1.45, 1.0]);
    b.build()
}

/// Orbiting glowing teal-outlined blue-white Spectral Anchor (`murasa_anchor_orb`, UFO Stage 4).
fn make_murasa_anchor_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let glow_teal = [0.28, 2.95, 2.45, 0.85];
    let body_blue = [0.45, 1.45, 3.15, 1.0];
    let core_white = [3.15, 3.18, 3.25, 1.0];
    b.push_disc(0.0, 0.0, 19.5, 24, [0.25, 2.45, 2.25, 0.45], [0.10, 0.65, 1.65, 0.0]);
    // Outer teal-emerald anchor outline
    b.push_line([0.0, 11.5], [0.0, -10.5], 6.4, glow_teal);
    b.push_line([-8.2, 5.2], [8.2, 5.2], 5.6, glow_teal);
    b.push_line([-10.5, -4.5], [0.0, -11.8], 5.8, glow_teal);
    b.push_line([10.5, -4.5], [0.0, -11.8], 5.8, glow_teal);
    // Inner luminous cobalt-blue & white core anchor
    b.push_line([0.0, 10.5], [0.0, -9.5], 3.4, body_blue);
    b.push_line([-7.0, 5.2], [7.0, 5.2], 2.8, body_blue);
    b.push_line([-9.2, -4.2], [0.0, -10.2], 3.0, body_blue);
    b.push_line([9.2, -4.2], [0.0, -10.2], 3.0, body_blue);
    b.push_disc(0.0, 0.5, 4.6, 14, core_white, body_blue);
    b.build()
}

/// Mononobe no Futo silhouette (TH13 TD Stage 5 Boss, verified from THBWiki `portrait.png`):
/// tall tilted navy-indigo `eboshi` court cap wrapped in crisp white cords & trailing white ribbons,
/// silver-gray wavy ponytail hair, pure white Taoist `suikan` tunic with twin dark-burgundy pom-poms,
/// wide sleeves lined in saffron-amber & sea-teal with green right cord and crimson left cord,
/// deep royal indigo skirt over white petticoat, and navy boots with golden cords!
fn make_boss_futo_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let eboshi_navy = [0.16, 0.18, 0.56, 1.0];
    let white_robe = [2.88, 2.92, 3.04, 1.0];
    let skirt_indigo = [0.24, 0.18, 0.62, 1.0];
    let sleeve_amber = [2.85, 1.55, 0.18, 1.0];
    let sleeve_teal = [0.12, 1.25, 1.28, 1.0];
    let hair_silver = [1.85, 1.92, 1.98, 1.0];
    let cord_green = [0.28, 1.95, 0.35, 1.0];
    let cord_red = [2.95, 0.22, 0.28, 1.0];
    let pom_dark = [0.42, 0.08, 0.10, 1.0];
    let skin = [2.84, 2.74, 2.52, 1.0];

    // Fiery Taoist Feng Shui aura behind Futo
    b.push_disc(0.0, 2.0, 45.0, 36, [2.45, 1.15, 0.25, 0.34], [0.65, 0.25, 1.10, 0.0]);
    b.push_ring(29.0, 31.6, 36, [2.85, 1.65, 0.32, 0.78]);

    // Trailing green cord (right sleeve / viewer's left) & crimson cord (left sleeve / viewer's right)
    b.push_line([-17.0, 8.0], [-34.0, 12.0], 1.6, cord_green);
    b.push_line([-17.0, 6.0], [-33.0, 2.0], 1.5, cord_green);
    b.push_line([17.0, 5.0], [34.0, 9.0], 1.6, cord_red);
    b.push_line([17.0, 3.0], [32.0, -4.0], 1.5, cord_red);

    // Deep indigo skirt + white petticoat + white front tabard
    b.push_tri([0.0, 4.0], [-18.5, -18.5], [18.5, -18.5], skirt_indigo);
    b.push_quad([-15.0, -19.5], [15.0, -19.5], [13.5, -16.8], [-13.5, -16.8], white_robe);
    b.push_quad([-8.5, -1.0], [8.5, -1.0], [10.0, -14.5], [-10.0, -14.5], white_robe);

    // Wide billowing white Taoist `suikan` tunic & saffron-amber/teal lined sleeves
    b.push_quad([-19.5, 12.0], [-6.0, 12.0], [-9.0, -1.0], [-18.5, 3.0], white_robe);
    b.push_line([-19.5, 11.5], [-10.0, 12.5], 2.2, sleeve_amber);
    b.push_line([-19.0, 9.6], [-10.5, 10.6], 1.6, sleeve_teal);
    b.push_quad([6.0, 11.5], [19.5, 8.5], [17.5, -2.5], [7.5, 0.5], white_robe);
    b.push_line([8.5, 1.5], [18.0, -2.0], 2.2, sleeve_amber);
    b.push_line([9.0, 3.2], [18.5, -0.2], 1.6, sleeve_teal);
    b.push_quad([-9.5, 12.5], [9.5, 12.5], [8.8, -1.5], [-8.8, -1.5], white_robe);
    // Twin dark burgundy chest pom-pom clasps
    b.push_disc(0.0, 8.2, 2.3, 12, pom_dark, [0.15, 0.03, 0.04, 1.0]);
    b.push_disc(0.0, 3.8, 1.7, 10, pom_dark, [0.15, 0.03, 0.04, 1.0]);

    // Silver-gray hair, face & tall tilted navy `eboshi` cap with criss-cross white cords!
    b.push_disc(0.0, 18.6, 8.4, 18, hair_silver, [1.25, 1.30, 1.36, 1.0]);
    b.push_disc(0.0, 17.8, 6.5, 18, skin, [2.46, 2.38, 2.22, 1.0]);
    b.push_quad([-7.2, 23.2], [7.2, 23.2], [6.2, 20.2], [-6.2, 20.2], hair_silver);
    b.push_disc(-2.4, 17.8, 1.55, 10, [0.22, 0.24, 0.28, 1.0], [0.08, 0.08, 0.10, 1.0]);
    b.push_disc(2.4, 17.8, 1.55, 10, [0.22, 0.24, 0.28, 1.0], [0.08, 0.08, 0.10, 1.0]);
    // Tall tilted navy `eboshi` hat + criss-cross white cord + trailing white ribbons
    b.push_quad([-6.0, 22.8], [6.2, 22.8], [8.5, 36.5], [-2.5, 36.5], eboshi_navy);
    b.push_line([-5.0, 25.5], [7.2, 28.5], 1.1, white_robe);
    b.push_line([-3.8, 30.5], [7.8, 25.5], 1.1, white_robe);
    b.push_line([6.0, 24.5], [22.0, 18.0], 1.2, white_robe);
    b.build()
}

/// Orbiting luminous ceramic Feng Shui Sake Plate (`futo_plate_orb`, TD Stage 5).
fn make_futo_plate_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 18.0, 24, [0.55, 1.15, 3.05, 0.48], [0.20, 0.45, 1.65, 0.0]);
    b.push_disc(0.0, 0.0, 10.2, 22, [3.10, 3.12, 3.20, 1.0], [2.45, 2.55, 2.95, 1.0]);
    b.push_ring(7.6, 9.6, 22, [0.42, 0.72, 2.85, 0.95]);
    b.push_disc(0.0, 0.0, 4.0, 14, [2.95, 1.85, 0.35, 0.95], [2.25, 0.85, 0.18, 0.95]);
    b.build()
}

/// Saki Kurokoma silhouette (TH17 WBaWC Extra Boss · 50-Boss Half-Century Milestone!, verified from
/// THBWiki `portrait.png`): sweeping glossy obsidian-black Pegasus wings & horse-tail plumes,
/// saddle-brown Western cowboy hat, short black hair & crimson eyes, pale ice-mint neckerchief,
/// periwinkle-blue plaid puff-sleeve top, rose-pink vest with golden zigzag fringe, rust-orange
/// plaid split frontier skirt over golden underskirt, and mahogany cowboy boots!
fn make_boss_saki_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let wing_black = [0.07, 0.06, 0.10, 0.98];
    let wing_sheen = [0.42, 0.36, 0.52, 0.94];
    let hat_brown = [1.85, 0.62, 0.16, 1.0];
    let hat_shadow = [0.85, 0.26, 0.08, 1.0];
    let scarf_mint = [2.20, 2.85, 2.75, 1.0];
    let top_blue = [1.45, 1.75, 2.45, 1.0];
    let vest_rose = [2.35, 1.05, 1.32, 1.0];
    let skirt_rust = [2.05, 0.65, 0.18, 1.0];
    let skirt_gold = [2.65, 1.72, 0.30, 1.0];
    let eye_red = [3.10, 0.18, 0.28, 1.0];
    let skin = [2.82, 2.66, 2.42, 1.0];

    // Blazing crimson-violet Beast Realm Extra aura behind Saki
    b.push_disc(0.0, 2.0, 47.0, 36, [2.45, 0.25, 1.65, 0.38], [0.95, 0.10, 0.35, 0.0]);
    b.push_ring(30.0, 32.8, 36, [3.05, 1.85, 0.32, 0.85]);

    // Sweeping giant glossy obsidian-black Pegasus wings (`portrait.png`!)
    b.push_tri([-5.0, 12.0], [-46.0, 24.0], [-22.0, 2.0], wing_black);
    b.push_tri([-6.0, 8.0], [-38.0, 6.0], [-16.0, -5.0], wing_black);
    b.push_line([-8.0, 13.0], [-42.0, 22.0], 1.6, wing_sheen);
    b.push_tri([5.0, 12.0], [46.0, 24.0], [22.0, 2.0], wing_black);
    b.push_tri([6.0, 8.0], [38.0, 6.0], [16.0, -5.0], wing_black);
    b.push_line([8.0, 13.0], [42.0, 22.0], 1.6, wing_sheen);
    // Flowing black Pegasus tail plumes behind skirt
    b.push_tri([-8.0, -6.0], [-24.0, -24.0], [-12.0, -22.0], wing_black);
    b.push_tri([8.0, -6.0], [24.0, -24.0], [12.0, -22.0], wing_black);

    // Rust-orange plaid split skirt over golden underskirt (`portrait.png`!)
    b.push_tri([0.0, 2.0], [-15.5, -19.5], [15.5, -19.5], skirt_gold);
    b.push_quad([-15.0, -2.0], [-3.0, -2.0], [-7.5, -20.5], [-18.0, -18.5], skirt_rust);
    b.push_quad([3.0, -2.0], [15.0, -2.0], [18.0, -18.5], [7.5, -20.5], skirt_rust);

    // Rose-pink vest with golden zigzag trim + periwinkle-blue puff-sleeve top
    b.push_quad([-8.8, 4.5], [8.8, 4.5], [10.2, -3.0], [-10.2, -3.0], vest_rose);
    b.push_line([-9.5, -2.5], [9.5, -2.5], 1.6, skirt_gold);
    b.push_quad([-11.0, 11.8], [11.0, 11.8], [8.6, 4.2], [-8.6, 4.2], top_blue);
    // Pale ice-mint Western neckerchief at collar
    b.push_tri([0.0, 12.2], [-6.8, 12.8], [6.8, 12.8], scarf_mint);
    b.push_tri([0.0, 12.2], [-4.5, 5.8], [4.5, 5.8], scarf_mint);

    // Head, short black hair, crimson eyes & warm saddle-brown Western cowboy hat!
    b.push_disc(0.0, 18.4, 8.2, 18, wing_black, wing_sheen);
    b.push_disc(0.0, 17.6, 6.5, 18, skin, [2.46, 2.34, 2.14, 1.0]);
    b.push_disc(-2.4, 17.6, 1.65, 10, eye_red, wing_black);
    b.push_disc(2.4, 17.6, 1.65, 10, eye_red, wing_black);
    // Iconic tilted brown Western cowboy hat brim & crown
    b.push_quad([-15.5, 22.8], [14.5, 24.4], [12.5, 21.2], [-14.0, 19.8], hat_shadow);
    b.push_quad([-8.8, 22.8], [7.8, 23.8], [5.8, 32.8], [-7.2, 31.5], hat_brown);
    b.build()
}

/// Orbiting obsidian-violet Black Pegasus Spirit Orb (`saki_wing_orb`, WBaWC Extra).
fn make_saki_wing_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 19.0, 24, [2.75, 0.28, 1.95, 0.50], [0.85, 0.08, 0.45, 0.0]);
    b.push_disc(0.0, 0.0, 9.8, 20, [0.16, 0.10, 0.24, 1.0], [0.35, 0.14, 0.52, 1.0]);
    b.push_ring(7.6, 9.8, 20, [3.10, 2.25, 0.42, 0.95]);
    b.push_disc(0.0, 0.0, 4.4, 14, [3.15, 0.45, 0.52, 1.0], [2.95, 2.10, 0.35, 1.0]);
    b.build()
}

/// Yuugi Hoshiguma silhouette (TH11 Subterranean Animism Stage 3 Boss, verified from `portrait.png`):
/// single tall scarlet-vermilion forehead oni horn bearing a bright golden star, flowing wavy
/// golden-olive hair, crimson eyes & vermilion cheek blushes, white short-sleeved tunic with
/// deep maroon collar/cuffs/hem, red lacquer Hoshiguma sake dish with golden star, iron shackles
/// & broken chain links on wrists & ankles, and periwinkle floral pleated skirt with vertical
/// burgundy stripes & sawtooth coral-magenta hem!
fn make_boss_yuugi_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let hair_gold = [2.15, 1.92, 0.85, 1.0];
    let hair_shade = [1.45, 1.28, 0.45, 1.0];
    let horn_red = [3.15, 0.24, 0.18, 1.0];
    let star_gold = [3.20, 2.65, 0.30, 1.0];
    let shirt_white = [2.85, 2.82, 2.86, 1.0];
    let trim_maroon = [1.45, 0.14, 0.36, 1.0];
    let skirt_blue = [1.22, 1.38, 2.18, 1.0];
    let hem_magenta = [2.65, 0.34, 0.95, 1.0];
    let iron = [1.55, 1.62, 1.75, 1.0];
    let sake_red = [2.85, 0.22, 0.24, 1.0];
    let sake_pale = [2.95, 2.45, 2.20, 0.95];
    let skin = [2.80, 2.74, 2.46, 1.0];
    let eye_red = [3.15, 0.16, 0.22, 1.0];

    // Blazing crimson-amber Four Devas oni aura + subterranean pentagram ring
    b.push_disc(0.0, 2.0, 47.0, 36, [2.75, 0.28, 0.38, 0.42], [1.10, 0.10, 0.22, 0.0]);
    b.push_ring(30.5, 33.2, 36, [3.05, 0.45, 0.35, 0.85]);

    // Flowing golden-olive wavy hair behind back (`portrait.png`!)
    b.push_disc(-8.0, 8.0, 12.5, 20, hair_gold, hair_shade);
    b.push_tri([-2.0, 20.0], [-22.0, 1.0], [-5.0, -3.0], hair_shade);

    // Periwinkle pleated skirt with vertical burgundy stripes & coral-magenta sawtooth hem!
    b.push_quad([-10.5, -1.5], [10.5, -1.5], [19.5, -20.5], [-19.5, -20.5], skirt_blue);
    for idx in -3_i32..=3_i32 {
        let tx = (idx as f32) * 3.0;
        let bx = (idx as f32) * 5.6;
        b.push_line([tx, -1.5], [bx, -20.2], 1.5, trim_maroon);
    }
    // Sawtooth magenta-coral hem triangles along skirt bottom
    for idx in -3_i32..=3_i32 {
        let cx = (idx as f32) * 5.4;
        b.push_tri([cx - 2.6, -19.8], [cx + 2.6, -19.8], [cx, -24.2], hem_magenta);
    }
    // Silver ankle shackles + broken chains below skirt
    b.push_quad([-9.2, -23.5], [-4.8, -23.5], [-4.8, -26.5], [-9.2, -26.5], iron);
    b.push_quad([4.8, -23.5], [9.2, -23.5], [9.2, -26.5], [4.8, -26.5], iron);

    // Short-sleeved white tunic with deep maroon collar, cuffs & hem trim
    b.push_quad([-9.8, 12.0], [9.8, 12.0], [11.0, -2.0], [-11.0, -2.0], shirt_white);
    b.push_line([-10.8, -1.8], [10.8, -1.8], 2.2, trim_maroon);
    b.push_line([-5.8, 12.0], [5.8, 12.0], 2.2, trim_maroon);
    b.push_line([-2.5, 11.5], [-4.0, -1.5], 2.0, trim_maroon);

    // Raised right hand with iconic red lacquer Hoshiguma sake dish (`星熊杯`) & iron wrist chains!
    b.push_quad([10.0, 9.0], [14.0, 9.0], [14.0, 6.0], [10.0, 6.0], iron);
    b.push_line([13.2, 6.2], [15.5, -1.5], 1.7, iron);
    b.push_disc(15.2, 13.5, 8.2, 18, sake_red, [1.85, 0.12, 0.16, 1.0]);
    b.push_disc(15.2, 14.0, 5.8, 16, sake_pale, sake_red);
    b.push_disc(19.5, 15.2, 2.0, 10, star_gold, sake_red);

    // Head, golden hair bangs, crimson eyes, vermilion cheek blushes & tall single scarlet horn!
    b.push_disc(0.0, 18.4, 8.4, 18, hair_gold, hair_shade);
    b.push_disc(0.0, 17.5, 6.6, 18, skin, [2.46, 2.40, 2.16, 1.0]);
    b.push_disc(-2.5, 17.6, 1.6, 10, eye_red, [0.12, 0.04, 0.06, 1.0]);
    b.push_disc(2.5, 17.6, 1.6, 10, eye_red, [0.12, 0.04, 0.06, 1.0]);
    b.push_disc(-4.2, 15.6, 1.2, 8, horn_red, skin);
    b.push_disc(4.2, 15.6, 1.2, 8, horn_red, skin);
    // Tall single curving scarlet forehead oni horn + bright yellow star (`portrait.png`!)
    b.push_tri([-3.0, 22.8], [3.2, 22.2], [6.5, 36.8], horn_red);
    b.push_disc(2.2, 27.6, 2.4, 10, star_gold, horn_red);
    b.build()
}

/// Orbiting crimson-gold Hoshiguma Sake Dish Spirit Orb (`yuugi_sake_orb`, SA Stage 3).
fn make_yuugi_sake_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 19.0, 24, [2.85, 0.30, 0.25, 0.50], [0.95, 0.08, 0.12, 0.0]);
    b.push_disc(0.0, 0.0, 10.2, 20, [2.55, 0.18, 0.20, 1.0], [1.45, 0.08, 0.12, 1.0]);
    b.push_ring(7.8, 10.0, 20, [3.15, 2.55, 0.40, 0.96]);
    b.push_disc(0.0, 0.0, 5.2, 14, [3.05, 2.65, 2.15, 1.0], [2.85, 0.32, 0.28, 1.0]);
    b.build()
}

/// Seiga Kaku silhouette (TH13 Ten Desires Stage 4 Boss, verified from `portrait.png`):
/// deep cerulean wavy bob & twin top hair loops pierced diagonally by her bronze-gold
/// wall-piercing hairpin with golden tassel, pale floating hagoromo scarf, mint-turquoise
/// ruffled floral dress, cream-ivory open Taoist vest with dark-indigo border trim, and
/// emerald-green waist bow with a red-white camellia clasp!
fn make_boss_seiga_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let hair_blue = [0.22, 0.85, 1.75, 1.0];
    let hair_dark = [0.10, 0.42, 0.96, 1.0];
    let dress_mint = [1.55, 2.45, 2.38, 1.0];
    let dress_shade = [1.05, 1.85, 1.82, 1.0];
    let vest_cream = [2.75, 2.68, 2.42, 1.0];
    let trim_indigo = [0.24, 0.42, 1.25, 1.0];
    let scarf_pale = [2.45, 2.55, 2.68, 0.68];
    let bow_green = [0.35, 2.35, 0.95, 1.0];
    let clasp_red = [2.95, 0.28, 0.38, 1.0];
    let pin_gold = [2.85, 2.05, 0.38, 1.0];
    let skin = [2.80, 2.75, 2.45, 1.0];

    // Luminous cyan-jade & crimson Taoist spirit-mandala aura behind Seiga
    b.push_disc(0.0, 2.0, 47.0, 36, [0.32, 2.35, 2.55, 0.38], [0.85, 0.14, 0.32, 0.0]);
    b.push_ring(30.5, 33.0, 36, [0.55, 2.75, 2.95, 0.82]);

    // Floating sheer silver-white celestial hagoromo scarf drifting behind arms (`portrait.png`!)
    b.push_line([-28.0, 6.0], [-12.0, 12.0], 4.5, scarf_pale);
    b.push_line([12.0, 12.0], [28.0, 16.0], 4.5, scarf_pale);
    b.push_line([-24.0, -8.0], [-10.0, -2.0], 3.8, scarf_pale);

    // Mint-turquoise ruffled floral skirt (`portrait.png`!)
    b.push_quad([-10.0, -1.0], [10.0, -1.0], [19.5, -20.5], [-19.5, -20.5], dress_mint);
    b.push_line([-19.2, -20.0], [19.2, -20.0], 2.6, dress_shade);
    // Mint puff-sleeve dress bodice + cream-ivory open Taoist vest with dark-indigo trim!
    b.push_quad([-10.5, 11.8], [10.5, 11.8], [9.5, -1.5], [-9.5, -1.5], dress_mint);
    b.push_quad([-10.2, 11.6], [-2.5, 11.6], [-3.2, -1.2], [-11.5, -1.2], vest_cream);
    b.push_quad([2.5, 11.6], [10.2, 11.6], [11.5, -1.2], [3.2, -1.2], vest_cream);
    b.push_line([-11.2, -0.8], [-3.0, -0.8], 2.0, trim_indigo);
    b.push_line([3.0, -0.8], [11.2, -0.8], 2.0, trim_indigo);
    b.push_line([-2.8, 11.6], [-3.2, -0.8], 1.6, trim_indigo);
    b.push_line([2.8, 11.6], [3.2, -0.8], 1.6, trim_indigo);

    // Emerald waist bow + red-white camellia flower clasp at belt (`portrait.png`!)
    b.push_tri([-1.0, -1.2], [-7.0, -4.8], [-5.2, 1.2], bow_green);
    b.push_tri([1.0, -1.2], [7.0, -4.8], [5.2, 1.2], bow_green);
    b.push_disc(0.0, -1.2, 2.6, 12, [2.95, 2.95, 2.95, 1.0], clasp_red);
    b.push_disc(0.0, -1.2, 1.2, 8, clasp_red, clasp_red);

    // Head, cerulean wavy bob, twin top hair loops & diagonal wall-piercing golden hairpin!
    b.push_disc(-4.2, 27.6, 4.6, 14, hair_blue, hair_dark);
    b.push_disc(5.0, 26.2, 4.4, 14, hair_blue, hair_dark);
    b.push_line([-16.5, 28.5], [15.0, 21.5], 2.0, pin_gold);
    b.push_disc(-16.5, 28.5, 3.0, 10, pin_gold, [2.95, 2.95, 2.75, 1.0]);
    b.push_disc(0.0, 18.2, 8.8, 18, hair_blue, hair_dark);
    b.push_disc(0.0, 17.4, 6.5, 18, skin, [2.46, 2.40, 2.16, 1.0]);
    b.push_disc(-2.4, 17.5, 1.6, 10, hair_dark, [0.06, 0.12, 0.25, 1.0]);
    b.push_disc(2.4, 17.5, 1.6, 10, hair_dark, [0.06, 0.12, 0.25, 1.0]);
    b.build()
}

/// Orbiting obsidian-crimson white-core Taoist Spirit Orb (`seiga_tao_orb`, TD Stage 4).
fn make_seiga_tao_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 20.0, 24, [1.85, 0.15, 0.25, 0.45], [0.05, 0.02, 0.04, 0.0]);
    b.push_disc(0.0, 0.0, 11.5, 20, [0.04, 0.03, 0.06, 0.98], [0.18, 0.04, 0.08, 0.96]);
    b.push_ring(10.0, 11.6, 20, [0.42, 2.65, 2.95, 0.85]);
    b.push_disc(0.0, 0.0, 5.4, 16, [3.20, 3.25, 3.30, 1.0], [1.45, 2.85, 3.10, 0.95]);
    b.build()
}

/// Momoyo Himemushi silhouette (TH18 Unconnected Marketeers Extra Boss, verified from THBWiki
/// `07_姬虫百百世（虹龙洞立绘）.png`): steel-blue spiky hair with curled top ahoge & long sweeping
/// ponytail, charcoal-black short-sleeved miner top & flared skirt dotted with bright lemon-yellow
/// centipede-hook sigils, jade-emerald linked chain rings trimming collar/sleeves/waist/hem,
/// tangerine-orange back waist bow & forearm/leg laced bows, raised silver-handled golden-chartreuse
/// shovel & sweeping golden-chartreuse pickaxe!
fn make_boss_momoyo_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let hair_steel = [1.05, 1.38, 1.85, 1.0];
    let hair_dark = [0.48, 0.66, 0.96, 1.0];
    let cloth_black = [0.10, 0.10, 0.13, 1.0];
    let cloth_shade = [0.22, 0.23, 0.28, 1.0];
    let sigil_yellow = [3.10, 2.85, 0.22, 1.0];
    let ring_emerald = [0.18, 2.75, 1.48, 1.0];
    let bow_orange = [3.05, 1.28, 0.18, 1.0];
    let tool_gold = [2.45, 2.68, 0.26, 1.0];
    let shaft_silver = [2.25, 2.32, 2.45, 1.0];
    let skin = [2.82, 2.64, 2.38, 1.0];
    let eye_slate = [0.18, 0.26, 0.42, 1.0];

    // Vivid violet-magenta & emerald Rainbow Dragon Cave Extra aura
    b.push_disc(0.0, 2.0, 47.0, 36, [2.15, 0.24, 2.45, 0.40], [0.20, 1.35, 0.65, 0.0]);
    b.push_ring(30.5, 33.2, 36, [2.65, 0.38, 2.35, 0.85]);

    // Sweeping steel-blue long back hair flowing down-right (`portrait.png`!)
    b.push_tri([2.0, 21.0], [21.0, -7.0], [6.0, -5.0], hair_dark);
    b.push_tri([0.0, 19.0], [16.5, -5.0], [4.0, -3.0], hair_steel);

    // Raised right-hand silver-handled golden-chartreuse shovel (angled up-right!)
    b.push_line([-16.0, 14.0], [12.0, 44.0], 2.2, shaft_silver);
    b.push_quad([2.0, 34.0], [19.0, 42.0], [15.5, 51.0], [4.5, 47.5], tool_gold);
    // Left-hand sweeping golden-chartreuse pickaxe (angled down-left!)
    b.push_line([-25.0, -9.0], [18.0, -5.0], 2.2, shaft_silver);
    b.push_tri([-24.0, -8.5], [-10.0, 5.0], [-29.0, -24.0], tool_gold);

    // Large warm tangerine-orange waist bow behind hips
    b.push_tri([-11.0, -1.0], [-21.0, 5.0], [-18.5, -7.0], bow_orange);
    b.push_tri([11.0, -1.0], [21.0, 5.0], [18.5, -7.0], bow_orange);

    // Bare miner legs with tangerine-orange laced ribbons down lower left leg
    b.push_quad([-8.0, -15.0], [-2.5, -15.0], [-3.5, -26.5], [-9.0, -25.5], skin);
    b.push_quad([3.0, -14.5], [8.5, -15.5], [16.5, -28.0], [11.5, -29.5], skin);
    b.push_line([5.5, -18.0], [11.5, -19.5], 2.0, bow_orange);
    b.push_line([8.0, -21.5], [14.0, -23.0], 2.0, bow_orange);
    b.push_line([10.5, -25.0], [16.5, -26.5], 2.0, bow_orange);

    // Charcoal-black flared skirt with bright lemon-yellow centipede hooks & emerald hem rings!
    b.push_tri([0.0, 3.0], [-19.5, -17.5], [19.5, -17.5], cloth_black);
    b.push_tri([0.0, 1.0], [-14.0, -16.5], [14.0, -16.5], cloth_shade);
    b.push_disc(-6.5, -9.5, 2.2, 10, sigil_yellow, sigil_yellow);
    b.push_disc(5.5, -11.5, 2.2, 10, sigil_yellow, sigil_yellow);
    b.push_line([-17.5, -17.0], [17.5, -17.0], 2.6, ring_emerald);

    // Emerald waist chain belt & charcoal-black short-sleeved miner top with yellow hook sigils
    b.push_line([-10.5, -1.5], [10.5, -1.5], 2.8, ring_emerald);
    b.push_quad([-10.2, 12.2], [10.2, 12.2], [9.5, -1.2], [-9.5, -1.2], cloth_black);
    b.push_disc(-2.5, 5.5, 2.1, 10, sigil_yellow, sigil_yellow);
    b.push_disc(3.8, 7.2, 1.8, 10, sigil_yellow, sigil_yellow);
    b.push_line([-10.0, 11.8], [10.0, 11.8], 2.4, ring_emerald);

    // Head, steel-blue spiky hair + upward curled ahoge tuft + bright smile!
    b.push_tri([-2.0, 24.5], [-6.5, 34.5], [3.5, 27.0], hair_steel);
    b.push_disc(0.0, 18.6, 8.8, 18, hair_steel, hair_dark);
    b.push_disc(0.0, 17.6, 6.6, 18, skin, [2.46, 2.34, 2.14, 1.0]);
    b.push_disc(-2.4, 17.8, 1.65, 10, eye_slate, [0.05, 0.08, 0.16, 1.0]);
    b.push_disc(2.4, 17.8, 1.65, 10, eye_slate, [0.05, 0.08, 0.16, 1.0]);
    b.push_disc(0.0, 14.4, 1.3, 8, [2.85, 0.22, 0.24, 1.0], [2.45, 0.18, 0.20, 1.0]);
    b.build()
}

/// Orbiting emerald-gold & violet Centipede Swarm Familiar (`momoyo_centipede_orb`, UM Extra).
fn make_momoyo_centipede_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 19.5, 24, [0.28, 2.85, 0.72, 0.45], [2.45, 2.25, 0.20, 0.0]);
    b.push_ring(9.2, 12.2, 22, [2.95, 2.65, 0.22, 0.96]);
    b.push_ring(5.8, 8.2, 18, [0.22, 2.95, 0.78, 0.95]);
    b.push_disc(0.0, 0.0, 4.4, 14, [2.85, 0.35, 2.95, 1.0], [3.20, 3.15, 2.85, 1.0]);
    b.build()
}

/// Letty Whiterock silhouette (`boss_letty`, Touhou 7 PCB Stage 1 Boss — What Winter Left Behind):
/// short wavy lavender hair & lavender eyes, crisp white mob-cap with icy sky-blue ribbon bow,
/// translucent frost-white sheer cape, white puffy sleeves, deep winter-cobalt dress with crisp
/// white apron tabard, ruffled snow-white hem, and golden alchemical silver crescent brooch!
fn make_boss_letty_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let hair_lav = [1.82, 1.48, 2.58, 1.0];
    let hair_shade = [1.10, 0.84, 1.88, 1.0];
    let dress_cobalt = [0.24, 0.48, 1.58, 1.0];
    let dress_deep = [0.14, 0.28, 1.02, 1.0];
    let snow_white = [2.95, 3.05, 3.22, 1.0];
    let frost_sheer = [2.35, 2.68, 3.10, 0.48];
    let ribbon_ice = [0.85, 2.15, 3.05, 1.0];
    let brooch_gold = [3.12, 2.52, 0.62, 1.0];
    let skin = [2.84, 2.68, 2.48, 1.0];
    let eye_lav = [1.22, 0.76, 2.18, 1.0];

    // Cool silvery-blue winter frost halo & crystalline snow-ring aura
    b.push_disc(0.0, 2.0, 46.5, 36, [1.55, 2.25, 3.10, 0.38], [0.75, 1.45, 2.65, 0.0]);
    b.push_ring(30.0, 32.6, 36, [2.45, 2.85, 3.25, 0.82]);

    // Translucent sheer frost-white winter cape fanning gracefully behind Letty
    b.push_tri([0.0, 14.0], [-25.5, -21.0], [25.5, -21.0], frost_sheer);

    // Deep winter-cobalt full skirt with crisp white front apron tabard & snow-white ruffled hem
    b.push_tri([0.0, 4.0], [-21.0, -21.5], [21.0, -21.5], dress_deep);
    b.push_tri([0.0, 3.0], [-18.0, -20.0], [18.0, -20.0], dress_cobalt);
    b.push_quad([-7.2, 2.5], [7.2, 2.5], [10.5, -18.5], [-10.5, -18.5], snow_white);
    b.push_line([-20.0, -20.8], [20.0, -20.8], 2.8, snow_white);

    // White puffy sleeves & winter-cobalt bodice
    b.push_disc(-12.2, 8.2, 5.2, 14, snow_white, [2.30, 2.48, 2.82, 1.0]);
    b.push_disc(12.2, 8.2, 5.2, 14, snow_white, [2.30, 2.48, 2.82, 1.0]);
    b.push_quad([-9.6, 12.6], [9.6, 12.6], [8.6, 0.5], [-8.6, 0.5], dress_cobalt);
    b.push_line([-8.8, 1.0], [8.8, 1.0], 2.4, snow_white);

    // Iconic golden alchemical silver crescent brooch (`☽`) on Letty's dress front!
    b.push_disc(0.0, 5.8, 3.4, 14, brooch_gold, [2.65, 1.95, 0.35, 1.0]);
    b.push_disc(1.2, 6.2, 2.4, 12, dress_cobalt, dress_cobalt);

    // Short wavy lavender hair, crisp white mob-cap with icy sky-blue ribbon, lavender eyes
    b.push_disc(0.0, 23.8, 9.6, 18, snow_white, [2.35, 2.52, 2.88, 1.0]);
    b.push_line([-9.0, 22.0], [9.0, 22.0], 2.2, ribbon_ice);
    b.push_tri([-5.5, 22.5], [-11.5, 26.0], [-10.5, 19.5], ribbon_ice);
    b.push_disc(0.0, 18.2, 8.6, 18, hair_lav, hair_shade);
    b.push_disc(0.0, 17.3, 6.4, 18, skin, [2.52, 2.38, 2.24, 1.0]);
    b.push_disc(-2.3, 17.6, 1.6, 10, eye_lav, [0.42, 0.24, 0.92, 1.0]);
    b.push_disc(2.3, 17.6, 1.6, 10, eye_lav, [0.42, 0.24, 0.92, 1.0]);
    b.push_disc(0.0, 14.3, 1.15, 8, [2.75, 0.52, 0.62, 1.0], [2.45, 0.42, 0.52, 1.0]);
    b.build()
}

/// Orbiting six-pointed silver-cyan Crystal Snowflake Familiar (`letty_crystal_orb`, PCB Stage 1).
fn make_letty_crystal_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 19.0, 24, [1.45, 2.35, 3.20, 0.44], [0.65, 1.65, 3.00, 0.0]);
    b.push_ring(9.0, 11.4, 24, [2.75, 2.98, 3.28, 0.94]);
    let spoke_col = [2.95, 3.10, 3.30, 0.98];
    for k in 0..3_usize {
        let a = (k as f32 / 3.0) * std::f32::consts::PI;
        let dx = a.cos() * 13.5;
        let dy = a.sin() * 13.5;
        b.push_line([-dx, -dy], [dx, dy], 1.8, spoke_col);
    }
    b.push_disc(0.0, 0.0, 4.2, 14, [1.35, 2.65, 3.25, 1.0], [3.20, 3.22, 3.30, 1.0]);
    b.build()
}

/// Chen silhouette (`boss_chen`, Touhou 7 PCB Stage 2 Boss & Extra Midboss — Bakeneko of Mayohiga):
/// short chestnut-brown bob hair with perky triangular nekomata cat ears, tiny golden bell earring,
/// crisp white mob-cap with crimson ribbon bow, white puffed blouse, crimson sleeveless sundress
/// with golden trim, and twin curling black-tipped cat tails!
fn make_boss_chen_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let hair_brown = [1.32, 0.72, 0.34, 1.0];
    let hair_dark = [0.68, 0.32, 0.14, 1.0];
    let ear_pink = [2.75, 1.48, 1.56, 1.0];
    let dress_red = [2.42, 0.24, 0.24, 1.0];
    let dress_deep = [1.45, 0.12, 0.16, 1.0];
    let blouse_white = [2.95, 2.95, 3.02, 1.0];
    let bell_gold = [3.18, 2.48, 0.42, 1.0];
    let oni_blue = [0.42, 1.38, 3.05, 0.82];
    let skin = [2.88, 2.64, 2.40, 1.0];
    let eye_amber = [1.62, 0.86, 0.24, 1.0];

    // Energetic vermilion-gold shikigami aura with twin Red/Blue Oni accent ring
    b.push_disc(0.0, 2.0, 45.0, 36, [2.65, 0.78, 0.32, 0.36], [1.95, 0.28, 0.18, 0.0]);
    b.push_ring(29.0, 31.4, 36, [2.85, 1.85, 0.48, 0.78]);
    b.push_ring(33.0, 34.4, 36, oni_blue);

    // Twin curling chestnut-brown nekomata tails with dark tips behind Chen
    b.push_line([-8.0, -10.0], [-21.0, -4.0], 3.2, hair_brown);
    b.push_line([-21.0, -4.0], [-25.5, 7.5], 2.8, hair_dark);
    b.push_line([8.0, -10.0], [21.0, -4.0], 3.2, hair_brown);
    b.push_line([21.0, -4.0], [25.5, 7.5], 2.8, hair_dark);

    // Crimson sleeveless sundress skirt with golden lower trim & white petticoat hem
    b.push_tri([0.0, 5.0], [-19.5, -19.5], [19.5, -19.5], dress_deep);
    b.push_tri([0.0, 4.0], [-17.2, -18.2], [17.2, -18.2], dress_red);
    b.push_line([-17.8, -18.6], [17.8, -18.6], 2.2, blouse_white);
    b.push_line([-15.8, -15.5], [15.8, -15.5], 1.6, bell_gold);

    // Crisp white short puffed sleeves & crimson bodice with golden neck trim
    b.push_disc(-11.4, 8.6, 4.6, 14, blouse_white, [2.38, 2.38, 2.52, 1.0]);
    b.push_disc(11.4, 8.6, 4.6, 14, blouse_white, [2.38, 2.38, 2.52, 1.0]);
    b.push_quad([-8.8, 12.2], [8.8, 12.2], [7.8, 0.8], [-7.8, 0.8], dress_red);
    b.push_line([-6.8, 11.4], [6.8, 11.4], 1.8, bell_gold);
    b.push_disc(0.0, 10.6, 2.2, 10, [0.35, 1.88, 0.72, 1.0], [0.18, 1.25, 0.45, 1.0]);

    // White mob-cap with bright crimson ribbon, perky triangular cat ears, golden bell earring
    b.push_disc(0.0, 23.4, 9.0, 18, blouse_white, [2.42, 2.40, 2.52, 1.0]);
    b.push_line([-8.2, 21.6], [8.2, 21.6], 2.2, dress_red);
    b.push_tri([-5.0, 22.0], [-11.0, 25.5], [-10.0, 19.2], dress_red);

    // Perky triangular nekomata ears poking cleanly out beside the mob-cap
    b.push_tri([-10.2, 21.0], [-4.2, 23.5], [-9.2, 30.8], hair_brown);
    b.push_tri([-9.2, 22.2], [-5.8, 23.8], [-8.8, 28.4], ear_pink);
    b.push_tri([10.2, 21.0], [4.2, 23.5], [9.2, 30.8], hair_brown);
    b.push_tri([9.2, 22.2], [5.8, 23.8], [8.8, 28.4], ear_pink);

    // Tiny golden bell earring dangling from Chen's left ear
    b.push_disc(-10.2, 20.0, 1.9, 10, bell_gold, [2.45, 1.65, 0.22, 1.0]);

    // Chestnut-brown bob hair, cheerful face, warm amber-hazel eyes
    b.push_disc(0.0, 17.8, 8.2, 18, hair_brown, hair_dark);
    b.push_disc(0.0, 17.0, 6.1, 18, skin, [2.56, 2.34, 2.12, 1.0]);
    b.push_disc(-2.2, 17.3, 1.55, 10, eye_amber, [0.58, 0.24, 0.08, 1.0]);
    b.push_disc(2.2, 17.3, 1.55, 10, eye_amber, [0.58, 0.24, 0.08, 1.0]);
    b.push_disc(0.0, 14.2, 1.15, 8, [2.75, 0.48, 0.56, 1.0], [2.35, 0.36, 0.44, 1.0]);
    b.build()
}

/// Orbiting dual-tone Crimson/Azure Oni Spirit-Bell Familiar (`chen_oni_orb`, PCB Stage 2).
fn make_chen_oni_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 18.5, 24, [2.65, 0.65, 0.42, 0.42], [0.45, 1.15, 2.95, 0.0]);
    b.push_ring(8.8, 11.4, 24, [3.15, 2.45, 0.55, 0.94]);
    b.push_tri([0.0, 9.2], [-7.6, -4.6], [7.6, -4.6], [2.75, 0.32, 0.32, 0.88]);
    b.push_tri([0.0, -9.2], [-7.6, 4.6], [7.6, 4.6], [0.38, 1.32, 3.05, 0.88]);
    b.push_disc(0.0, 0.0, 3.8, 14, [3.22, 2.92, 1.65, 1.0], [2.95, 2.15, 0.42, 1.0]);
    b.build()
}

/// Prismriver Sisters lead silhouette (`boss_prismriver`, Touhou 7 PCB Stage 4 Boss — Lunasa
/// Prismriver leading the Poltergeist Ensemble): chestnut-blond bob, dark charcoal peaked
/// conductor's cap with silver crescent trim, ivory blouse beneath a black waistcoat, pleated
/// charcoal skirt, mahogany-and-gold violin with drawn silver bow, and tri-color prism aura!
fn make_boss_prismriver_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let vest_dark = [0.24, 0.24, 0.34, 1.0];
    let skirt_charcoal = [0.16, 0.16, 0.24, 1.0];
    let blouse_ivory = [2.92, 2.90, 2.96, 1.0];
    let hair_blond = [2.38, 1.88, 1.12, 1.0];
    let hair_shade = [1.56, 1.14, 0.62, 1.0];
    let skin = [2.88, 2.66, 2.48, 1.0];
    let violin_wood = [1.98, 0.82, 0.28, 1.0];
    let gold_trim = [3.10, 2.38, 0.56, 1.0];
    let lunasa_indigo = [0.78, 0.62, 2.95, 0.86];
    let lyrica_crimson = [2.85, 0.36, 0.48, 0.82];

    // Tri-voice musical prism aura (indigo Lunasa + golden Merlin + crimson Lyrica rings)
    b.push_disc(0.0, 2.0, 46.0, 36, [0.95, 0.72, 2.45, 0.36], [2.35, 0.55, 0.85, 0.0]);
    b.push_ring(28.5, 30.8, 36, lunasa_indigo);
    b.push_ring(32.5, 34.0, 36, gold_trim);
    b.push_ring(35.6, 36.8, 36, lyrica_crimson);

    // Charcoal pleated poltergeist concert skirt with silver-white hem trim
    b.push_tri([0.0, 5.5], [-19.5, -19.5], [19.5, -19.5], skirt_charcoal);
    b.push_tri([0.0, 4.5], [-16.8, -18.2], [16.8, -18.2], vest_dark);
    b.push_line([-17.6, -18.5], [17.6, -18.5], 2.0, blouse_ivory);
    b.push_line([-14.5, -14.8], [14.5, -14.8], 1.4, gold_trim);

    // Ivory blouse sleeves & tailored black waistcoat with golden buttons
    b.push_disc(-11.2, 8.8, 4.4, 14, blouse_ivory, [2.35, 2.35, 2.48, 1.0]);
    b.push_disc(11.2, 8.8, 4.4, 14, blouse_ivory, [2.35, 2.35, 2.48, 1.0]);
    b.push_quad([-8.4, 12.2], [8.4, 12.2], [7.4, 0.8], [-7.4, 0.8], vest_dark);
    b.push_tri([-3.4, 12.0], [3.4, 12.0], [0.0, 5.2], blouse_ivory);
    b.push_disc(0.0, 3.6, 1.2, 8, gold_trim, gold_trim);
    b.push_disc(0.0, 1.0, 1.2, 8, gold_trim, gold_trim);

    // Mahogany violin angled across Lunasa's left shoulder + gleaming silver bow
    b.push_disc(-13.5, 5.8, 4.4, 14, violin_wood, [1.22, 0.42, 0.14, 1.0]);
    b.push_disc(-16.2, 9.5, 3.4, 12, violin_wood, [1.22, 0.42, 0.14, 1.0]);
    b.push_line([-18.2, 12.0], [-23.2, 18.0], 1.9, [0.45, 0.22, 0.12, 1.0]);
    b.push_line([-19.5, 0.5], [16.5, 13.5], 1.35, [2.95, 2.98, 3.10, 0.96]);

    // Dark charcoal conductor's cap with silver crescent trim
    b.push_disc(0.0, 24.4, 8.8, 18, vest_dark, skirt_charcoal);
    b.push_line([-10.4, 21.8], [10.4, 21.8], 2.4, skirt_charcoal);
    b.push_disc(0.0, 24.2, 2.6, 12, [2.95, 2.95, 3.10, 1.0], [2.10, 2.15, 2.65, 1.0]);
    b.push_disc(1.1, 24.5, 2.0, 12, vest_dark, vest_dark);

    // Warm blond bob hair, composed face, calm twilight-blue eyes
    b.push_disc(0.0, 17.8, 8.2, 18, hair_blond, hair_shade);
    b.push_disc(0.0, 16.9, 6.0, 18, skin, [2.56, 2.34, 2.14, 1.0]);
    b.push_disc(-2.2, 17.2, 1.5, 10, [0.72, 1.15, 2.85, 1.0], [0.24, 0.42, 1.25, 1.0]);
    b.push_disc(2.2, 17.2, 1.5, 10, [0.72, 1.15, 2.85, 1.0], [0.24, 0.42, 1.25, 1.0]);
    b.build()
}

/// Orbiting Musical-Prism Ensemble Familiar (`prismriver_ensemble_orb`, PCB Stage 4):
/// glowing iridescent eighth-note crest ringed by the trio's indigo/gold/crimson prism halo.
fn make_prismriver_ensemble_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 19.0, 24, [1.35, 0.95, 2.85, 0.42], [2.85, 0.65, 1.15, 0.0]);
    b.push_ring(10.0, 12.2, 24, [3.10, 2.42, 0.62, 0.92]);
    // Stylized luminous eighth-note glyph inside the prism ring
    b.push_disc(-2.6, -4.4, 3.4, 14, [3.15, 3.12, 3.25, 1.0], [1.45, 1.15, 3.05, 1.0]);
    b.push_line([0.2, -4.0], [0.2, 6.8], 2.1, [3.15, 3.12, 3.25, 1.0]);
    b.push_line([0.2, 6.8], [5.8, 3.4], 2.2, [3.15, 2.48, 0.68, 1.0]);
    b.build()
}

/// Rumia silhouette (`boss_rumia`, Touhou 6 EoSD Stage 1 Boss — Youkai of the Dusk):
/// iconic outstretched dusk T-pose arms, sunny golden-blond bob hair with crimson ofuda ribbon
/// on the left, crisp white blouse with scarlet neck ribbon, pitch-black waistcoat & pleated
/// skirt, and deep nocturnal indigo-crimson eclipse halo!
fn make_boss_rumia_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let dress_black = [0.14, 0.14, 0.22, 1.0];
    let vest_dark = [0.22, 0.20, 0.30, 1.0];
    let blouse_white = [2.95, 2.95, 3.05, 1.0];
    let ribbon_red = [2.75, 0.28, 0.36, 1.0];
    let hair_blond = [2.85, 2.38, 0.88, 1.0];
    let hair_shade = [2.15, 1.62, 0.44, 1.0];
    let skin = [2.90, 2.68, 2.48, 1.0];
    let eclipse_violet = [0.82, 0.45, 2.85, 0.85];

    // Deep nocturnal dusk eclipse aura behind Rumia
    b.push_disc(0.0, 2.0, 46.0, 36, [0.42, 0.22, 1.25, 0.44], [0.10, 0.08, 0.25, 0.0]);
    b.push_ring(28.5, 31.2, 36, eclipse_violet);
    b.push_ring(33.2, 34.6, 36, [2.75, 0.32, 0.42, 0.72]);

    // Iconic outstretched dusk-pose white sleeves & hands!
    b.push_line([-25.0, 9.2], [25.0, 9.2], 5.0, blouse_white);
    b.push_disc(-25.8, 9.2, 2.8, 10, skin, [2.52, 2.32, 2.12, 1.0]);
    b.push_disc(25.8, 9.2, 2.8, 10, skin, [2.52, 2.32, 2.12, 1.0]);

    // Pitch-black pleated skirt with crisp white petticoat hem
    b.push_tri([0.0, 5.5], [-19.0, -19.5], [19.0, -19.5], dress_black);
    b.push_tri([0.0, 4.5], [-16.4, -18.2], [16.4, -18.2], vest_dark);
    b.push_line([-17.2, -18.6], [17.2, -18.6], 2.0, blouse_white);

    // Black waistcoat over crisp white blouse with scarlet neck ribbon bow
    b.push_quad([-8.2, 12.2], [8.2, 12.2], [7.2, 0.8], [-7.2, 0.8], dress_black);
    b.push_tri([-3.8, 12.2], [3.8, 12.2], [0.0, 5.2], blouse_white);
    b.push_tri([-4.5, 11.4], [0.0, 9.6], [-3.8, 7.6], ribbon_red);
    b.push_tri([4.5, 11.4], [0.0, 9.6], [3.8, 7.6], ribbon_red);
    b.push_disc(0.0, 9.6, 1.6, 8, ribbon_red, [1.85, 0.16, 0.24, 1.0]);

    // Sunny blond bob hair, bright crimson ofuda hair ribbon on the left, crimson dusk eyes
    b.push_disc(0.0, 18.2, 8.6, 18, hair_blond, hair_shade);
    b.push_tri([-6.5, 22.8], [-13.2, 26.8], [-11.4, 20.2], ribbon_red);
    b.push_tri([-6.5, 22.8], [-3.8, 27.6], [-8.8, 27.8], ribbon_red);
    b.push_disc(0.0, 17.0, 6.1, 18, skin, [2.56, 2.34, 2.12, 1.0]);
    b.push_disc(-2.2, 17.3, 1.55, 10, ribbon_red, [1.35, 0.12, 0.18, 1.0]);
    b.push_disc(2.2, 17.3, 1.55, 10, ribbon_red, [1.35, 0.12, 0.18, 1.0]);
    b.build()
}

/// Orbiting Darkness Eclipse Sphere Familiar (`rumia_dusk_orb`, EoSD Stage 1).
fn make_rumia_dusk_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 18.5, 24, [0.95, 0.42, 2.65, 0.45], [0.20, 0.10, 0.55, 0.0]);
    b.push_ring(9.2, 11.6, 24, [2.85, 0.42, 0.58, 0.90]);
    b.push_disc(0.0, 0.0, 8.2, 18, [0.08, 0.06, 0.14, 1.0], [0.28, 0.14, 0.55, 1.0]);
    b.push_disc(-2.2, 2.2, 2.2, 10, [3.10, 2.95, 2.15, 0.95], [1.85, 1.55, 2.95, 0.0]);
    b.build()
}

/// Wriggle Nightbug silhouette (`boss_wriggle`, Touhou 8 IN Stage 1 Boss — A Bug of Light Wriggling
/// in the Dark): luminous emerald-gold firefly aura, translucent insect wings, nocturnal indigo
/// cloak lined in bioluminescent emerald, crisp white blouse & dark shorts, short jade-green hair
/// with twin curved firefly antennae, and vivid emerald eyes!
fn make_boss_wriggle_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let cape_dark = [0.16, 0.22, 0.36, 1.0];
    let cape_emerald = [0.32, 1.85, 1.15, 0.95];
    let blouse_white = [2.95, 2.98, 2.90, 1.0];
    let shorts_dark = [0.14, 0.16, 0.24, 1.0];
    let hair_jade = [0.58, 2.48, 1.38, 1.0];
    let hair_shade = [0.24, 1.48, 0.76, 1.0];
    let firefly_gold = [3.05, 2.85, 0.85, 0.95];
    let wing_translucent = [1.85, 2.95, 2.05, 0.58];
    let skin = [2.90, 2.70, 2.48, 1.0];

    // Bioluminescent nocturnal firefly aura & glowing harvest ring
    b.push_disc(0.0, 2.0, 48.0, 36, [1.25, 2.55, 0.65, 0.38], [0.10, 0.35, 0.15, 0.0]);
    b.push_ring(29.0, 31.4, 36, [1.45, 2.85, 0.95, 0.82]);
    b.push_ring(33.4, 34.8, 36, [2.95, 2.75, 0.78, 0.72]);

    // Translucent fluttering firefly insect wings behind shoulders
    b.push_tri([-4.0, 8.5], [-31.0, 20.0], [-25.5, 4.0], wing_translucent);
    b.push_tri([4.0, 8.5], [31.0, 20.0], [25.5, 4.0], wing_translucent);
    b.push_tri([-3.5, 4.0], [-24.0, 2.5], [-19.0, -9.5], [1.45, 2.65, 1.65, 0.46]);
    b.push_tri([3.5, 4.0], [24.0, 2.5], [19.0, -9.5], [1.45, 2.65, 1.65, 0.46]);

    // Nocturnal indigo cape with glowing emerald inner lining
    b.push_tri([0.0, 12.0], [-20.5, -18.5], [20.5, -18.5], cape_dark);
    b.push_tri([0.0, 9.8], [-15.8, -16.8], [15.8, -16.8], cape_emerald);
    b.push_line([-19.2, -18.2], [19.2, -18.2], 1.8, firefly_gold);

    // Dark shorts & crisp white blouse with emerald ribbon collar
    b.push_quad([-8.2, 0.5], [8.2, 0.5], [9.6, -12.8], [-9.6, -12.8], shorts_dark);
    b.push_quad([-8.0, 12.2], [8.0, 12.2], [7.2, 0.2], [-7.2, 0.2], blouse_white);
    b.push_tri([-4.2, 11.8], [0.0, 8.6], [4.2, 11.8], cape_emerald);
    b.push_disc(0.0, 9.4, 1.65, 8, firefly_gold, [2.20, 1.80, 0.35, 1.0]);

    // Short emerald-jade bob hair, twin curved golden-green antennae, & bright jade eyes
    b.push_disc(0.0, 18.4, 8.8, 18, hair_jade, hair_shade);
    b.push_line([-4.0, 25.0], [-10.5, 32.5], 1.8, firefly_gold);
    b.push_line([4.0, 25.0], [10.5, 32.5], 1.8, firefly_gold);
    b.push_disc(-10.8, 32.8, 2.2, 10, firefly_gold, [1.55, 2.85, 0.65, 1.0]);
    b.push_disc(10.8, 32.8, 2.2, 10, firefly_gold, [1.55, 2.85, 0.65, 1.0]);
    b.push_disc(0.0, 17.0, 6.1, 18, skin, [2.56, 2.34, 2.12, 1.0]);
    b.push_disc(-2.2, 17.3, 1.55, 10, hair_jade, [0.18, 1.15, 0.45, 1.0]);
    b.push_disc(2.2, 17.3, 1.55, 10, hair_jade, [0.18, 1.15, 0.45, 1.0]);
    b.build()
}

/// Orbiting Bioluminescent Firefly-Lantern Familiar (`wriggle_firefly_orb`, IN Stage 1).
fn make_wriggle_firefly_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 19.0, 24, [1.65, 2.95, 0.72, 0.45], [0.15, 0.55, 0.20, 0.0]);
    // Tiny twin translucent firefly wings
    b.push_tri([-3.0, 2.5], [-14.5, 10.0], [-11.5, 0.5], [1.85, 2.95, 2.05, 0.68]);
    b.push_tri([3.0, 2.5], [14.5, 10.0], [11.5, 0.5], [1.85, 2.95, 2.05, 0.68]);
    b.push_ring(8.5, 10.6, 24, [1.35, 2.95, 0.95, 0.88]);
    b.push_disc(0.0, 0.0, 7.2, 18, [3.20, 3.05, 1.25, 1.0], [1.25, 2.55, 0.45, 1.0]);
    b.build()
}

/// Mystia Lorelei silhouette (`boss_mystia`, Touhou 8 IN Stage 2 Boss — Night Sparrow Apparition):
/// rose-violet acoustic halo, wide feathered night-sparrow wings, ruffled white mob-cap with pink
/// ribbon over rose-pink hair, plum bodice & coral-pink layered skirt, and warm rose-gold eyes!
fn make_boss_mystia_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let wing_plum = [0.68, 0.24, 0.78, 0.95];
    let wing_rose = [2.45, 0.85, 1.55, 0.86];
    let dress_plum = [0.52, 0.16, 0.46, 1.0];
    let dress_coral = [2.55, 0.78, 1.22, 1.0];
    let white_frill = [2.98, 2.92, 3.00, 1.0];
    let hair_rose = [2.85, 1.18, 1.72, 1.0];
    let hair_shade = [1.85, 0.56, 1.02, 1.0];
    let ribbon_gold = [2.95, 2.48, 0.88, 1.0];
    let skin = [2.92, 2.70, 2.50, 1.0];

    // Acoustic twilight halo behind Mystia
    b.push_disc(0.0, 2.0, 48.0, 36, [2.15, 0.68, 1.85, 0.36], [0.22, 0.08, 0.32, 0.0]);
    b.push_ring(29.0, 31.4, 36, [2.65, 0.78, 1.85, 0.84]);
    b.push_ring(33.4, 34.8, 36, [1.25, 2.65, 2.95, 0.68]);

    // Wide feathered night-sparrow wings
    b.push_tri([-5.0, 8.5], [-34.0, 21.5], [-26.5, 1.5], wing_plum);
    b.push_tri([5.0, 8.5], [34.0, 21.5], [26.5, 1.5], wing_plum);
    b.push_tri([-4.5, 6.5], [-28.5, 14.5], [-21.5, -5.0], wing_rose);
    b.push_tri([4.5, 6.5], [28.5, 14.5], [21.5, -5.0], wing_rose);

    // Layered coral-pink & plum skirt with crisp white ruffled hem
    b.push_tri([0.0, 6.5], [-20.5, -19.5], [20.5, -19.5], dress_coral);
    b.push_tri([0.0, 5.2], [-15.2, -16.8], [15.2, -16.8], dress_plum);
    b.push_line([-19.2, -18.8], [19.2, -18.8], 2.2, white_frill);

    // Plum bodice with coral sleeves & gold musical ribbon tie
    b.push_quad([-8.4, 12.2], [8.4, 12.2], [7.4, 0.6], [-7.4, 0.6], dress_plum);
    b.push_tri([-3.6, 12.0], [3.6, 12.0], [0.0, 5.5], white_frill);
    b.push_disc(0.0, 9.6, 1.8, 8, ribbon_gold, [2.15, 1.52, 0.35, 1.0]);

    // Ruffled white mob-cap bonnet, rose-pink bob hair, & bright rose-amber eyes
    b.push_disc(0.0, 23.2, 9.6, 20, white_frill, [2.35, 2.20, 2.45, 1.0]);
    b.push_line([-8.2, 21.6], [8.2, 21.6], 2.2, dress_coral);
    b.push_disc(0.0, 18.0, 8.4, 18, hair_rose, hair_shade);
    b.push_disc(0.0, 16.8, 6.1, 18, skin, [2.56, 2.34, 2.12, 1.0]);
    b.push_disc(-2.2, 17.1, 1.55, 10, [2.65, 0.65, 1.25, 1.0], [1.45, 0.25, 0.65, 1.0]);
    b.push_disc(2.2, 17.1, 1.55, 10, [2.65, 0.65, 1.25, 1.0], [1.45, 0.25, 0.65, 1.0]);
    b.build()
}

/// Orbiting Night-Sparrow Chorus Familiar (`mystia_song_orb`, IN Stage 2).
fn make_mystia_song_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 19.0, 24, [2.55, 0.72, 1.95, 0.45], [0.28, 0.10, 0.42, 0.0]);
    b.push_tri([-3.5, 2.0], [-15.0, 10.5], [-11.5, -1.5], [2.45, 0.88, 1.65, 0.75]);
    b.push_tri([3.5, 2.0], [15.0, 10.5], [11.5, -1.5], [2.45, 0.88, 1.65, 0.75]);
    b.push_ring(8.6, 10.8, 24, [1.35, 2.75, 3.05, 0.88]);
    b.push_disc(0.0, 0.0, 7.2, 18, [3.15, 2.65, 2.95, 1.0], [2.25, 0.62, 1.55, 1.0]);
    b.build()
}

/// Keine Kamishirasawa silhouette (`boss_keine`, Touhou 8 IN Stage 3 Boss — Half-Beast of Knowledge
/// and History): full-moon silver-azure & gold Hakutaku halo, iconic tall navy temple-roof hat
/// with crimson-gold bow, flowing silver-blue long hair, crisp white blouse with scarlet bow tie,
/// royal-blue scholar pinafore dress with pleated white apron hem, and ruby-amber scholar eyes!
fn make_boss_keine_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let dress_navy = [0.24, 0.38, 1.48, 1.0];
    let dress_deep = [0.14, 0.22, 0.96, 1.0];
    let blouse_white = [2.98, 2.98, 3.08, 1.0];
    let ribbon_red = [2.75, 0.32, 0.40, 1.0];
    let trim_gold = [2.98, 2.45, 0.78, 1.0];
    let hair_silver = [2.15, 2.48, 2.95, 1.0];
    let hair_shade = [1.18, 1.52, 2.15, 1.0];
    let skin = [2.92, 2.70, 2.50, 1.0];

    // Full-moon Hakutaku celestial aura & twin sacred rings
    b.push_disc(0.0, 2.0, 48.0, 36, [0.95, 1.68, 2.85, 0.36], [0.12, 0.22, 0.55, 0.0]);
    b.push_ring(29.2, 31.6, 36, [2.95, 2.42, 0.82, 0.84]);
    b.push_ring(33.6, 35.0, 36, [0.75, 2.25, 2.95, 0.74]);

    // Flowing long silver-azure hair cascade behind shoulders
    b.push_quad([-11.5, 18.0], [11.5, 18.0], [15.5, -14.0], [-15.5, -14.0], hair_shade);
    b.push_quad([-9.5, 18.5], [9.5, 18.5], [12.5, -11.0], [-12.5, -11.0], hair_silver);

    // Royal-blue scholar dress with white pleated hem and gold-red ribbon trim
    b.push_tri([0.0, 7.0], [-21.5, -19.8], [21.5, -19.8], dress_navy);
    b.push_tri([0.0, 5.2], [-15.5, -17.2], [15.5, -17.2], dress_deep);
    b.push_line([-20.2, -19.2], [20.2, -19.2], 2.4, blouse_white);
    b.push_line([-17.8, -16.6], [17.8, -16.6], 1.6, trim_gold);

    // Crisp white blouse sleeves & navy pinafore bodice with scarlet ribbon bow
    b.push_quad([-11.8, 11.2], [11.8, 11.2], [10.4, 3.6], [-10.4, 3.6], blouse_white);
    b.push_quad([-8.2, 12.2], [8.2, 12.2], [7.2, 0.6], [-7.2, 0.6], dress_navy);
    b.push_tri([-3.8, 12.2], [3.8, 12.2], [0.0, 5.4], blouse_white);
    b.push_tri([-4.5, 11.4], [0.0, 9.6], [-3.8, 7.6], ribbon_red);
    b.push_tri([4.5, 11.4], [0.0, 9.6], [3.8, 7.6], ribbon_red);
    b.push_disc(0.0, 9.6, 1.65, 8, trim_gold, [2.05, 1.48, 0.32, 1.0]);

    // Iconic tall royal-blue temple-roof hat (Eboshi) with crimson-gold ribbon & silver hair
    b.push_quad([-9.2, 22.8], [9.2, 22.8], [13.2, 31.8], [-13.2, 31.8], dress_navy);
    b.push_line([-13.5, 31.8], [13.5, 31.8], 2.2, trim_gold);
    b.push_line([-9.6, 23.0], [9.6, 23.0], 2.2, ribbon_red);
    b.push_disc(0.0, 17.8, 8.2, 18, hair_silver, hair_shade);
    b.push_disc(0.0, 16.6, 6.1, 18, skin, [2.56, 2.34, 2.12, 1.0]);
    b.push_disc(-2.2, 16.9, 1.55, 10, ribbon_red, [1.45, 0.18, 0.26, 1.0]);
    b.push_disc(2.2, 16.9, 1.55, 10, ribbon_red, [1.45, 0.18, 0.26, 1.0]);
    b.build()
}

/// Orbiting Sacred-History Mirror / Hakutaku Seal Familiar (`keine_history_orb`, IN Stage 3).
fn make_keine_history_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 19.5, 24, [0.95, 1.85, 2.95, 0.44], [0.14, 0.26, 0.65, 0.0]);
    b.push_ring(9.2, 11.8, 8, [2.98, 2.48, 0.82, 0.92]);
    b.push_disc(0.0, 0.0, 7.6, 18, [2.95, 3.05, 3.20, 1.0], [0.58, 1.55, 2.85, 1.0]);
    b.push_disc(0.0, 0.0, 3.0, 10, [0.55, 2.75, 1.65, 0.95], [0.18, 1.45, 0.72, 1.0]);
    b.build()
}

/// Minoriko Aki silhouette (`boss_aki`, Touhou 10 MoF Stage 1 Boss — Goddess of Harvest):
/// warm autumn-gold harvest halo, crimson-gold mobcap adorned with ruby grapes & autumn leaves,
/// sunny golden-blonde bob hair, burgundy-crimson dress with pleated cream harvest apron, and
/// warm amber eyes!
fn make_boss_aki_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let dress_crimson = [1.85, 0.24, 0.28, 1.0];
    let dress_deep = [1.18, 0.14, 0.20, 1.0];
    let apron_cream = [2.96, 2.84, 2.52, 1.0];
    let trim_gold = [2.98, 2.28, 0.56, 1.0];
    let leaf_orange = [2.95, 1.18, 0.22, 1.0];
    let grape_violet = [1.72, 0.36, 1.92, 1.0];
    let hair_gold = [2.96, 2.18, 0.72, 1.0];
    let hair_shade = [2.15, 1.38, 0.32, 1.0];
    let skin = [2.92, 2.70, 2.48, 1.0];

    // Warm autumn-gold harvest aura & twin maple-amber rings
    b.push_disc(0.0, 2.0, 47.0, 36, [2.85, 1.55, 0.38, 0.38], [0.85, 0.22, 0.08, 0.0]);
    b.push_ring(28.8, 31.2, 36, [2.98, 2.15, 0.48, 0.84]);
    b.push_ring(33.2, 34.6, 36, [2.85, 0.78, 0.24, 0.72]);

    // Golden-blonde bob hair behind shoulders
    b.push_disc(0.0, 15.2, 10.2, 18, hair_shade, hair_shade);
    b.push_quad([-9.8, 17.0], [9.8, 17.0], [11.6, 6.2], [-11.6, 6.2], hair_gold);

    // Burgundy-crimson harvest dress & pleated cream apron
    b.push_tri([0.0, 7.5], [-21.0, -19.5], [21.0, -19.5], dress_crimson);
    b.push_tri([0.0, 5.5], [-15.2, -17.0], [15.2, -17.0], dress_deep);
    b.push_tri([0.0, 5.2], [-11.0, -18.2], [11.0, -18.2], apron_cream);
    b.push_line([-19.8, -19.0], [19.8, -19.0], 2.2, trim_gold);
    b.push_line([-10.5, -18.0], [10.5, -18.0], 1.6, leaf_orange);

    // Cream puff sleeves, crimson bodice & autumn ribbon bow
    b.push_quad([-11.6, 11.0], [11.6, 11.0], [10.0, 3.6], [-10.0, 3.6], apron_cream);
    b.push_quad([-7.8, 11.8], [7.8, 11.8], [6.8, 0.8], [-6.8, 0.8], dress_crimson);
    b.push_tri([-4.4, 10.6], [0.0, 9.0], [-3.6, 7.2], trim_gold);
    b.push_tri([4.4, 10.6], [0.0, 9.0], [3.6, 7.2], trim_gold);
    b.push_disc(0.0, 9.0, 1.5, 8, leaf_orange, dress_crimson);

    // Iconic crimson-gold harvest mobcap with grape cluster & maple leaf accents
    b.push_disc(0.0, 22.8, 9.6, 18, dress_crimson, dress_deep);
    b.push_line([-10.2, 21.8], [10.2, 21.8], 2.2, trim_gold);
    b.push_disc(-6.2, 24.4, 2.2, 10, grape_violet, [0.92, 0.16, 1.25, 1.0]);
    b.push_disc(-4.4, 25.8, 1.9, 10, grape_violet, [0.92, 0.16, 1.25, 1.0]);
    b.push_tri([4.5, 22.4], [9.4, 26.2], [6.2, 28.4], leaf_orange);

    // Face & warm golden-amber eyes
    b.push_disc(0.0, 17.6, 7.8, 18, hair_gold, hair_shade);
    b.push_disc(0.0, 16.5, 6.0, 18, skin, [2.56, 2.34, 2.12, 1.0]);
    b.push_disc(-2.1, 16.8, 1.5, 10, leaf_orange, [1.55, 0.42, 0.12, 1.0]);
    b.push_disc(2.1, 16.8, 1.5, 10, leaf_orange, [1.55, 0.42, 0.12, 1.0]);
    b.build()
}

/// Orbiting Crimson Maple-Leaf Familiar (`aki_maple_orb`, MoF Stage 1 — Shizuha & Minoriko Aki).
fn make_aki_maple_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 19.0, 24, [2.95, 0.98, 0.24, 0.46], [0.95, 0.14, 0.06, 0.0]);
    b.push_ring(8.8, 11.4, 5, [2.98, 2.25, 0.56, 0.92]);
    // 5-pointed crimson-orange maple leaf core
    for k in 0..5_usize {
        let a = (k as f32 / 5.0) * TAU + std::f32::consts::FRAC_PI_2;
        let tip = [a.cos() * 9.2, a.sin() * 9.2];
        let l = [(a - 0.35).cos() * 3.8, (a - 0.35).sin() * 3.8];
        let r = [(a + 0.35).cos() * 3.8, (a + 0.35).sin() * 3.8];
        b.push_tri(tip, l, r, [2.92, 0.42, 0.20, 1.0]);
    }
    b.push_disc(0.0, 0.0, 3.2, 10, [3.05, 2.65, 1.25, 1.0], [2.85, 1.45, 0.28, 1.0]);
    b.build()
}

/// Hina Kagiyama silhouette (`boss_hina`, Touhou 10 MoF Stage 2 Boss — Goddess of Misfortune):
/// crimson-violet misfortune vortex aura, flowing emerald-jade wavy hair with iconic wide scarlet
/// ribbon bow, frilled teal-jade gothic dress with scarlet ribbon lacing & crimson pleated hem!
fn make_boss_hina_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let dress_teal = [0.22, 1.42, 1.28, 1.0];
    let dress_deep = [0.12, 0.88, 0.82, 1.0];
    let ribbon_red = [2.85, 0.24, 0.34, 1.0];
    let lace_white = [2.95, 2.92, 2.98, 1.0];
    let hair_jade = [0.32, 1.98, 1.52, 1.0];
    let hair_shade = [0.16, 1.18, 0.92, 1.0];
    let skin = [2.92, 2.70, 2.50, 1.0];

    // Crimson-violet misfortune absorption halo & spinning dual rings
    b.push_disc(0.0, 2.0, 48.0, 36, [1.85, 0.35, 2.35, 0.36], [0.55, 0.08, 0.45, 0.0]);
    b.push_ring(29.0, 31.4, 36, [2.85, 0.28, 0.42, 0.82]);
    b.push_ring(33.4, 34.8, 36, [0.36, 2.28, 1.82, 0.72]);

    // Flowing emerald-jade wavy hair cascade behind shoulders
    b.push_quad([-11.5, 18.0], [11.5, 18.0], [15.0, -10.5], [-15.0, -10.5], hair_shade);
    b.push_quad([-9.2, 18.2], [9.2, 18.2], [11.8, -8.0], [-11.8, -8.0], hair_jade);

    // Wide frilled teal-jade gothic skirt with crimson-white layered hem
    b.push_tri([0.0, 7.2], [-22.5, -19.8], [22.5, -19.8], dress_teal);
    b.push_tri([0.0, 5.2], [-16.2, -17.4], [16.2, -17.4], dress_deep);
    b.push_line([-21.2, -19.4], [21.2, -19.4], 2.6, ribbon_red);
    b.push_line([-18.4, -16.8], [18.4, -16.8], 1.8, lace_white);

    // Frilled sleeves, laced gothic bodice & scarlet waist ribbon
    b.push_quad([-12.2, 11.2], [12.2, 11.2], [10.6, 3.6], [-10.6, 3.6], lace_white);
    b.push_quad([-8.0, 12.0], [8.0, 12.0], [7.0, 0.8], [-7.0, 0.8], dress_teal);
    b.push_line([-4.2, 10.6], [4.2, 6.4], 1.5, ribbon_red);
    b.push_line([4.2, 10.6], [-4.2, 6.4], 1.5, ribbon_red);
    b.push_tri([-4.8, 2.6], [0.0, 1.2], [-4.0, -0.8], ribbon_red);
    b.push_tri([4.8, 2.6], [0.0, 1.2], [4.0, -0.8], ribbon_red);

    // Iconic wide scarlet ribbon headband crowning emerald-jade hair
    b.push_tri([-12.8, 24.8], [-1.5, 22.8], [-10.2, 19.6], ribbon_red);
    b.push_tri([12.8, 24.8], [1.5, 22.8], [10.2, 19.6], ribbon_red);
    b.push_disc(0.0, 22.8, 2.2, 10, ribbon_red, [1.55, 0.14, 0.22, 1.0]);

    // Face & deep ruby-crimson eyes
    b.push_disc(0.0, 17.8, 8.0, 18, hair_jade, hair_shade);
    b.push_disc(0.0, 16.6, 6.0, 18, skin, [2.56, 2.34, 2.12, 1.0]);
    b.push_disc(-2.1, 16.9, 1.5, 10, ribbon_red, [1.35, 0.14, 0.22, 1.0]);
    b.push_disc(2.1, 16.9, 1.5, 10, ribbon_red, [1.35, 0.14, 0.22, 1.0]);
    b.build()
}

/// Orbiting Spinning Misfortune-Wheel Familiar (`hina_misfortune_orb`, MoF Stage 2 — Hina Kagiyama).
fn make_hina_misfortune_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 19.5, 24, [1.95, 0.36, 2.65, 0.44], [0.55, 0.08, 0.72, 0.0]);
    b.push_ring(9.0, 11.6, 6, [2.85, 0.30, 0.44, 0.92]);
    b.push_disc(0.0, 0.0, 7.2, 18, [0.35, 2.45, 1.98, 1.0], [0.16, 1.25, 1.05, 1.0]);
    b.push_disc(0.0, 0.0, 3.0, 10, [3.05, 2.85, 3.15, 1.0], [2.25, 0.38, 2.75, 1.0]);
    b.build()
}

/// Yamame Kurodani silhouette (`boss_yamame`, Touhou 11 SA Stage 1 Boss — Tsuchigumo):
/// warm amber-ochre subterranean web halo, braided honey-blonde hair with crimson-gold bow,
/// black-and-ochre horizontal spider-silk dress with golden web trim & amber eyes!
fn make_boss_yamame_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let dress_dark = [0.16, 0.11, 0.14, 1.0];
    let stripe_ochre = [2.65, 1.68, 0.36, 1.0];
    let trim_gold = [2.98, 2.32, 0.68, 1.0];
    let ribbon_red = [2.72, 0.34, 0.28, 1.0];
    let hair_honey = [2.88, 2.08, 0.72, 1.0];
    let hair_shade = [1.95, 1.24, 0.34, 1.0];
    let skin = [2.92, 2.70, 2.48, 1.0];

    // Subterranean amber-ochre spider-web halo & octagonal web ring
    b.push_disc(0.0, 2.0, 47.0, 36, [2.55, 1.52, 0.38, 0.34], [0.65, 0.28, 0.06, 0.0]);
    b.push_ring(28.8, 31.2, 8, [2.92, 2.18, 0.56, 0.82]);
    b.push_ring(33.2, 34.4, 8, [2.65, 1.42, 0.34, 0.68]);

    // Honey-blonde hair with twin side-braids
    b.push_disc(0.0, 15.6, 10.0, 18, hair_shade, hair_shade);
    b.push_quad([-10.4, 16.5], [-6.8, 16.5], [-8.4, 2.5], [-11.8, 2.5], hair_honey);
    b.push_quad([6.8, 16.5], [10.4, 16.5], [11.8, 2.5], [8.4, 2.5], hair_honey);

    // Black-and-ochre striped spider-silk skirt
    b.push_tri([0.0, 7.2], [-21.5, -19.5], [21.5, -19.5], dress_dark);
    b.push_line([-11.5, -5.0], [11.5, -5.0], 2.4, stripe_ochre);
    b.push_line([-15.8, -11.5], [15.8, -11.5], 2.4, stripe_ochre);
    b.push_line([-20.0, -18.2], [20.0, -18.2], 2.6, trim_gold);

    // Ochre puff sleeves, dark spider-laced bodice & crimson bow
    b.push_quad([-12.0, 11.2], [12.0, 11.2], [10.2, 3.6], [-10.2, 3.6], stripe_ochre);
    b.push_quad([-7.8, 12.0], [7.8, 12.0], [6.8, 0.8], [-6.8, 0.8], dress_dark);
    b.push_tri([-4.6, 10.6], [0.0, 9.0], [-3.8, 7.2], ribbon_red);
    b.push_tri([4.6, 10.6], [0.0, 9.0], [3.8, 7.2], ribbon_red);
    b.push_disc(0.0, 9.0, 1.5, 8, trim_gold, ribbon_red);

    // Head, ribbon bow & bright amber eyes
    b.push_tri([-8.2, 24.4], [-1.2, 22.8], [-6.8, 20.0], ribbon_red);
    b.push_tri([8.2, 24.4], [1.2, 22.8], [6.8, 20.0], ribbon_red);
    b.push_disc(0.0, 17.8, 8.0, 18, hair_honey, hair_shade);
    b.push_disc(0.0, 16.6, 6.0, 18, skin, [2.56, 2.34, 2.12, 1.0]);
    b.push_disc(-2.1, 16.9, 1.5, 10, stripe_ochre, [1.45, 0.65, 0.14, 1.0]);
    b.push_disc(2.1, 16.9, 1.5, 10, stripe_ochre, [1.45, 0.65, 0.14, 1.0]);
    b.build()
}

/// Orbiting Golden Spider-Web Familiar (`yamame_web_orb`, SA Stage 1 — Yamame Kurodani).
fn make_yamame_web_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 19.0, 24, [2.85, 1.85, 0.42, 0.42], [0.75, 0.32, 0.06, 0.0]);
    b.push_ring(9.0, 11.4, 8, [2.98, 2.48, 0.85, 0.92]);
    for k in 0..4_usize {
        let a = (k as f32 / 4.0) * std::f32::consts::PI;
        b.push_line(
            [-a.cos() * 9.8, -a.sin() * 9.8],
            [a.cos() * 9.8, a.sin() * 9.8],
            1.2,
            [2.98, 2.85, 2.25, 0.88],
        );
    }
    b.push_disc(0.0, 0.0, 3.4, 10, [2.15, 0.42, 2.85, 1.0], [1.15, 0.14, 1.75, 1.0]);
    b.build()
}

/// Parsee Mizuhashi silhouette (`boss_parsee`, Touhou 11 SA Stage 2 Boss — Bridge Princess):
/// emerald-green jealousy aura, pointed elf ears, golden-blonde short hair, olive-emerald &
/// coral-crimson layered hashihime dress with white lace ribbons & floating crimson shawl!
fn make_boss_parsee_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let dress_olive = [0.34, 1.52, 0.56, 1.0];
    let dress_deep = [0.18, 0.92, 0.34, 1.0];
    let shawl_coral = [2.85, 0.46, 0.52, 1.0];
    let lace_white = [2.98, 2.98, 3.04, 1.0];
    let hair_gold = [2.98, 2.42, 0.82, 1.0];
    let hair_shade = [2.18, 1.62, 0.38, 1.0];
    let eye_emerald = [0.24, 2.95, 0.72, 1.0];
    let skin = [2.92, 2.70, 2.50, 1.0];

    // Eerie emerald-green jealousy halo & twilight bridge rings
    b.push_disc(0.0, 2.0, 48.0, 36, [0.32, 2.55, 0.85, 0.36], [0.06, 0.62, 0.24, 0.0]);
    b.push_ring(29.0, 31.4, 36, [0.34, 2.88, 0.82, 0.84]);
    b.push_ring(33.4, 34.8, 36, [2.82, 0.44, 0.54, 0.72]);

    // Floating crimson-coral bridge shawl arcing behind shoulders
    b.push_line([-25.0, 6.0], [-11.0, 11.5], 3.2, shawl_coral);
    b.push_line([25.0, 6.0], [11.0, 11.5], 3.2, shawl_coral);
    b.push_line([-25.0, 6.0], [-28.5, -8.0], 2.6, shawl_coral);
    b.push_line([25.0, 6.0], [28.5, -8.0], 2.6, shawl_coral);

    // Layered olive-emerald hashihime skirt with white lace & coral trim
    b.push_tri([0.0, 7.4], [-21.5, -19.8], [21.5, -19.8], dress_olive);
    b.push_tri([0.0, 5.2], [-15.4, -17.2], [15.4, -17.2], dress_deep);
    b.push_line([-20.2, -19.2], [20.2, -19.2], 2.4, lace_white);
    b.push_line([-17.4, -16.6], [17.4, -16.6], 1.8, shawl_coral);

    // White puff blouse, olive bodice & emerald-coral waist bow
    b.push_quad([-11.6, 11.2], [11.6, 11.2], [10.0, 3.6], [-10.0, 3.6], lace_white);
    b.push_quad([-7.8, 12.0], [7.8, 12.0], [6.8, 0.8], [-6.8, 0.8], dress_olive);
    b.push_tri([-4.5, 10.6], [0.0, 9.0], [-3.8, 7.2], shawl_coral);
    b.push_tri([4.5, 10.6], [0.0, 9.0], [3.8, 7.2], shawl_coral);

    // Pointed elf ears, golden-blonde short hair & glowing green eyes!
    b.push_tri([-6.0, 17.0], [-11.4, 18.6], [-6.2, 15.0], skin);
    b.push_tri([6.0, 17.0], [11.4, 18.6], [6.2, 15.0], skin);
    b.push_disc(0.0, 17.8, 8.0, 18, hair_gold, hair_shade);
    b.push_disc(0.0, 16.6, 6.0, 18, skin, [2.56, 2.34, 2.12, 1.0]);
    b.push_disc(-2.1, 16.9, 1.65, 10, eye_emerald, [0.12, 1.55, 0.36, 1.0]);
    b.push_disc(2.1, 16.9, 1.65, 10, eye_emerald, [0.12, 1.55, 0.36, 1.0]);
    b.build()
}

/// Orbiting Green-Eyed Jealousy Flame Familiar (`parsee_jealousy_orb`, SA Stage 2 — Parsee Mizuhashi).
fn make_parsee_jealousy_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 19.5, 24, [0.28, 2.85, 0.82, 0.48], [0.06, 0.72, 0.22, 0.0]);
    b.push_ring(9.0, 11.4, 24, [2.85, 0.44, 0.56, 0.88]);
    b.push_disc(0.0, 0.0, 7.4, 18, [0.42, 3.05, 1.05, 1.0], [0.14, 1.65, 0.42, 1.0]);
    b.push_disc(0.0, 0.0, 2.8, 10, [3.05, 3.15, 2.95, 1.0], [0.35, 2.95, 0.85, 1.0]);
    b.build()
}

/// Nazrin silhouette (`boss_nazrin`, Touhou 12 UFO Stage 1 Boss — Little Dowser General):
/// warm treasure-gold halo, silver mouse ears & bob hair, twin golden L-shaped dowsing rods,
/// charcoal-slate vest over white blouse and navy pleated skirt!
fn make_boss_nazrin_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let skirt_navy = [0.24, 0.34, 0.92, 1.0];
    let vest_slate = [0.36, 0.40, 0.52, 1.0];
    let blouse_white = [2.96, 2.96, 3.04, 1.0];
    let rod_gold = [2.98, 2.42, 0.62, 1.0];
    let hair_silver = [1.85, 1.98, 2.25, 1.0];
    let hair_shade = [1.05, 1.15, 1.42, 1.0];
    let ear_pink = [2.65, 1.45, 1.65, 1.0];
    let skin = [2.92, 2.70, 2.50, 1.0];

    b.push_disc(0.0, 2.0, 46.0, 36, [2.85, 2.15, 0.52, 0.34], [0.65, 0.42, 0.08, 0.0]);
    b.push_ring(28.6, 31.0, 36, [2.98, 2.38, 0.62, 0.82]);
    b.push_ring(33.0, 34.4, 36, [0.42, 2.35, 2.85, 0.70]);

    // Twin golden dowsing rods held left and right
    b.push_line([-12.5, 4.5], [-24.0, 4.5], 2.0, rod_gold);
    b.push_line([-24.0, 4.5], [-24.0, 16.5], 1.8, rod_gold);
    b.push_line([12.5, 4.5], [24.0, 4.5], 2.0, rod_gold);
    b.push_line([24.0, 4.5], [24.0, 16.5], 1.8, rod_gold);

    // Navy pleated skirt & charcoal dowser vest over crisp blouse
    b.push_tri([0.0, 7.2], [-20.5, -19.2], [20.5, -19.2], skirt_navy);
    b.push_line([-19.2, -18.8], [19.2, -18.8], 2.0, rod_gold);
    b.push_quad([-11.4, 11.2], [11.4, 11.2], [9.8, 3.8], [-9.8, 3.8], blouse_white);
    b.push_quad([-7.8, 12.0], [7.8, 12.0], [6.8, 0.8], [-6.8, 0.8], vest_slate);
    b.push_disc(0.0, 7.6, 1.4, 8, rod_gold, vest_slate);
    b.push_disc(0.0, 4.2, 1.4, 8, rod_gold, vest_slate);

    // Iconic round silver mouse ears, bob hair & ruby-amber eyes
    b.push_disc(-6.8, 23.6, 4.2, 14, hair_silver, hair_shade);
    b.push_disc(-6.8, 23.6, 2.2, 10, ear_pink, hair_shade);
    b.push_disc(6.8, 23.6, 4.2, 14, hair_silver, hair_shade);
    b.push_disc(6.8, 23.6, 2.2, 10, ear_pink, hair_shade);
    b.push_disc(0.0, 17.6, 7.8, 18, hair_silver, hair_shade);
    b.push_disc(0.0, 16.5, 6.0, 18, skin, [2.56, 2.34, 2.12, 1.0]);
    b.push_disc(-2.1, 16.8, 1.5, 10, [2.45, 0.42, 0.48, 1.0], [1.25, 0.16, 0.22, 1.0]);
    b.push_disc(2.1, 16.8, 1.5, 10, [2.45, 0.42, 0.48, 1.0], [1.25, 0.16, 0.22, 1.0]);
    b.build()
}

/// Orbiting Golden Pendulum Familiar (`nazrin_pendulum_orb`, UFO Stage 1 — Nazrin).
fn make_nazrin_pendulum_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 19.0, 24, [2.95, 2.35, 0.56, 0.44], [0.85, 0.52, 0.08, 0.0]);
    b.push_ring(8.8, 11.4, 4, [2.98, 2.48, 0.72, 0.92]);
    b.push_tri([0.0, 9.5], [-6.2, 0.0], [6.2, 0.0], [2.98, 2.45, 0.68, 1.0]);
    b.push_tri([0.0, -9.5], [-6.2, 0.0], [6.2, 0.0], [0.45, 2.45, 2.98, 1.0]);
    b.build()
}

/// Kogasa Tatara silhouette (`boss_kogasa`, Touhou 12 UFO Stage 2 Boss — Karakasa):
/// giant violet-crimson karakasa umbrella canopy with glowing amber eye, turquoise wavy hair,
/// ruby/sapphire heterochromia eyes, and periwinkle-violet apron dress!
fn make_boss_kogasa_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let umb_violet = [1.45, 0.36, 2.25, 1.0];
    let umb_crimson = [2.45, 0.32, 0.62, 1.0];
    let dress_peri = [0.68, 0.84, 2.25, 1.0];
    let trim_white = [2.96, 2.96, 3.06, 1.0];
    let hair_cyan = [0.36, 2.25, 2.65, 1.0];
    let hair_shade = [0.16, 1.32, 1.75, 1.0];
    let skin = [2.92, 2.70, 2.50, 1.0];

    b.push_disc(0.0, 4.0, 48.0, 36, [0.42, 1.98, 2.85, 0.34], [0.22, 0.14, 0.65, 0.0]);
    b.push_ring(29.2, 31.6, 36, [0.48, 2.45, 2.95, 0.80]);

    // Giant arched karakasa umbrella canopy with amber cyclops eye above her
    b.push_tri([0.0, 36.0], [-25.0, 22.0], [25.0, 22.0], umb_violet);
    b.push_tri([0.0, 34.0], [-14.0, 22.5], [14.0, 22.5], umb_crimson);
    b.push_line([-25.0, 22.0], [25.0, 22.0], 2.0, trim_white);
    b.push_disc(0.0, 27.6, 3.2, 14, [3.05, 2.95, 2.85, 1.0], [2.95, 1.65, 0.28, 1.0]);
    b.push_disc(0.0, 27.6, 1.4, 8, [0.18, 0.08, 0.24, 1.0], [0.18, 0.08, 0.24, 1.0]);

    // Periwinkle-violet dress with crimson-white hem & turquoise hair
    b.push_tri([0.0, 7.0], [-21.0, -19.5], [21.0, -19.5], dress_peri);
    b.push_line([-19.8, -19.0], [19.8, -19.0], 2.4, trim_white);
    b.push_line([-17.2, -16.4], [17.2, -16.4], 1.8, umb_crimson);
    b.push_quad([-11.2, 11.0], [11.2, 11.0], [9.6, 3.6], [-9.6, 3.6], trim_white);
    b.push_quad([-7.8, 11.8], [7.8, 11.8], [6.8, 0.8], [-6.8, 0.8], dress_peri);

    // Face & iconic heterochromia eyes (left ruby-red, right sapphire-blue)
    b.push_disc(0.0, 17.6, 8.0, 18, hair_cyan, hair_shade);
    b.push_disc(0.0, 16.5, 6.0, 18, skin, [2.56, 2.34, 2.12, 1.0]);
    b.push_disc(-2.1, 16.8, 1.6, 10, [2.85, 0.28, 0.38, 1.0], [1.45, 0.14, 0.20, 1.0]);
    b.push_disc(2.1, 16.8, 1.6, 10, [0.28, 1.45, 2.95, 1.0], [0.14, 0.65, 1.65, 1.0]);
    b.build()
}

/// Orbiting Mini-Umbrella Familiar (`kogasa_umbrella_orb`, UFO Stage 2 — Kogasa Tatara).
fn make_kogasa_umbrella_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 19.0, 24, [0.45, 2.15, 2.95, 0.44], [0.28, 0.14, 0.72, 0.0]);
    b.push_ring(8.8, 11.4, 24, [2.25, 0.48, 2.65, 0.90]);
    b.push_tri([0.0, 9.2], [-8.8, -1.5], [8.8, -1.5], [1.65, 0.42, 2.45, 1.0]);
    b.push_line([0.0, -1.5], [0.0, -8.5], 1.8, [2.98, 2.65, 1.45, 1.0]);
    b.build()
}

/// Ichirin Kumoi & Unzan silhouette (`boss_ichirin`, Touhou 12 UFO Stage 3 Boss):
/// towering fluffy rose-pink Unzan cloud aura with twin golden Buddhist wheel rings behind
/// Ichirin's pale-violet headscarf, white nun sleeves, and deep cobalt-indigo robe!
fn make_boss_ichirin_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let unzan_pink = [2.65, 1.18, 1.68, 0.92];
    let unzan_shade = [1.85, 0.62, 1.12, 0.85];
    let robe_cobalt = [0.26, 0.44, 1.62, 1.0];
    let robe_deep = [0.14, 0.24, 1.05, 1.0];
    let sleeve_white = [2.96, 2.96, 3.06, 1.0];
    let ring_gold = [2.98, 2.38, 0.64, 1.0];
    let hair_lilac = [1.85, 1.52, 2.65, 1.0];
    let skin = [2.92, 2.70, 2.50, 1.0];

    // Unzan's towering rose-pink cloud silhouette & golden wheel rings
    b.push_disc(0.0, 8.0, 48.0, 36, [2.75, 1.12, 1.72, 0.36], [0.85, 0.18, 0.48, 0.0]);
    b.push_disc(-16.0, 18.0, 14.0, 18, unzan_pink, unzan_shade);
    b.push_disc(16.0, 18.0, 14.0, 18, unzan_pink, unzan_shade);
    b.push_disc(0.0, 24.0, 15.0, 18, unzan_pink, unzan_shade);
    b.push_ring(29.2, 31.6, 36, ring_gold);

    // Ichirin's cobalt-indigo robe, white sleeves & golden wheel emblem
    b.push_tri([0.0, 7.2], [-21.0, -19.8], [21.0, -19.8], robe_cobalt);
    b.push_tri([0.0, 5.0], [-15.0, -17.2], [15.0, -17.2], robe_deep);
    b.push_line([-19.8, -19.2], [19.8, -19.2], 2.2, sleeve_white);
    b.push_quad([-12.0, 11.0], [12.0, 11.0], [10.4, 3.6], [-10.4, 3.6], sleeve_white);
    b.push_quad([-7.8, 11.8], [7.8, 11.8], [6.8, 0.8], [-6.8, 0.8], robe_cobalt);
    b.push_ring(2.8, 4.2, 16, ring_gold);

    // Pale-violet nun headscarf, lilac bangs & crimson-amber eyes
    b.push_disc(0.0, 18.2, 8.8, 18, sleeve_white, hair_lilac);
    b.push_disc(0.0, 16.5, 6.0, 18, skin, [2.56, 2.34, 2.12, 1.0]);
    b.push_disc(-2.1, 16.8, 1.5, 10, [2.55, 0.38, 0.45, 1.0], [1.35, 0.16, 0.22, 1.0]);
    b.push_disc(2.1, 16.8, 1.5, 10, [2.55, 0.38, 0.45, 1.0], [1.35, 0.16, 0.22, 1.0]);
    b.build()
}

/// Orbiting Rose Cloud-Fist Familiar (`ichirin_cloud_orb`, UFO Stage 3 — Ichirin & Unzan).
fn make_ichirin_cloud_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 19.5, 24, [2.85, 1.05, 1.65, 0.48], [0.95, 0.22, 0.48, 0.0]);
    b.push_ring(9.2, 11.6, 24, [2.98, 2.42, 0.68, 0.92]);
    b.push_disc(0.0, 0.0, 7.6, 18, [2.98, 1.75, 2.15, 1.0], [2.45, 0.82, 1.35, 1.0]);
    b.push_disc(0.0, 0.0, 3.0, 10, [3.10, 2.95, 2.45, 1.0], [2.95, 2.25, 0.62, 1.0]);
    b.build()
}

/// Kyouko Kasodani silhouette (`boss_kyouko`, Touhou 13 TD Stage 2 Boss):
/// fuzzy white-lined yamabiko ears above mint-green bob hair, coral-orange & emerald temple
/// dress with white trim, and iconic wooden bamboo broom framed by jade-cyan soundwave rings!
fn make_boss_kyouko_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let hair_mint = [1.18, 2.55, 1.78, 1.0];
    let hair_shade = [0.65, 1.75, 1.18, 1.0];
    let dress_green = [0.34, 1.58, 0.72, 1.0];
    let dress_coral = [2.75, 1.08, 0.58, 1.0];
    let trim_white = [2.95, 2.96, 3.04, 1.0];
    let broom_wood = [2.15, 1.55, 0.58, 1.0];
    let skin = [2.92, 2.70, 2.50, 1.0];

    // Concentric emerald-cyan soundwave aura behind Kyouko
    b.push_disc(0.0, 4.0, 44.0, 36, [0.45, 2.55, 1.65, 0.34], [0.12, 0.85, 0.65, 0.0]);
    b.push_ring(26.5, 28.6, 36, [0.85, 2.95, 2.15, 0.72]);
    b.push_ring(34.0, 35.6, 36, [2.85, 2.45, 0.75, 0.52]);

    // Iconic diagonal bamboo sweeping broom held behind/across silhouette
    b.push_line([-26.0, -18.0], [22.0, 24.0], 2.0, broom_wood);
    b.push_tri([-24.0, -16.0], [-34.0, -24.0], [-20.0, -28.0], [2.65, 2.15, 0.82, 0.96]);

    // Coral-orange & emerald temple pinafore skirt with crisp white trim
    b.push_tri([0.0, 8.0], [-19.5, -19.5], [19.5, -19.5], dress_green);
    b.push_tri([0.0, 5.5], [-13.5, -17.0], [13.5, -17.0], dress_coral);
    b.push_line([-18.5, -18.8], [18.5, -18.8], 2.2, trim_white);
    b.push_quad([-10.5, 11.2], [10.5, 11.2], [9.2, 3.2], [-9.2, 3.2], trim_white);
    b.push_quad([-6.8, 10.6], [6.8, 10.6], [6.0, 1.5], [-6.0, 1.5], dress_green);

    // Tall fuzzy yamabiko dog ears (mint outer, bright white inner)
    b.push_tri([-9.2, 20.5], [-2.5, 23.8], [-12.5, 34.5], hair_mint);
    b.push_tri([-8.2, 21.8], [-4.0, 23.6], [-10.8, 31.6], trim_white);
    b.push_tri([2.5, 23.8], [9.2, 20.5], [12.5, 34.5], hair_mint);
    b.push_tri([4.0, 23.6], [8.2, 21.8], [10.8, 31.6], trim_white);

    // Mint-green bob hair, face & warm amber-gold eyes
    b.push_disc(0.0, 18.2, 9.2, 18, hair_mint, hair_shade);
    b.push_disc(0.0, 16.5, 6.2, 18, skin, [2.56, 2.34, 2.12, 1.0]);
    b.push_disc(-2.1, 16.8, 1.5, 10, [2.65, 1.45, 0.25, 1.0], [1.45, 0.65, 0.12, 1.0]);
    b.push_disc(2.1, 16.8, 1.5, 10, [2.65, 1.45, 0.25, 1.0], [1.45, 0.65, 0.12, 1.0]);
    b.build()
}

/// Orbiting Mountain Echo Acoustic-Wave Familiar (`kyouko_echo_orb`, TD Stage 2 — Kyouko).
fn make_kyouko_echo_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 19.0, 24, [0.45, 2.85, 1.75, 0.45], [0.15, 1.15, 0.72, 0.0]);
    b.push_ring(12.2, 14.0, 24, [0.85, 3.05, 2.25, 0.88]);
    b.push_ring(7.4, 9.2, 24, [2.95, 2.45, 0.62, 0.94]);
    b.push_disc(0.0, 0.0, 4.4, 14, [3.10, 3.15, 2.95, 1.0], [0.55, 2.85, 1.65, 1.0]);
    b.build()
}

/// Yoshika Miyako silhouette (`boss_yoshika`, Touhou 13 TD Stage 3 Boss):
/// Qing mandarin cap with crimson button & hanging yellow Taoist paper talisman over lavender
/// bangs, cerulean-indigo mandarin robe with pale-cyan cuffs, crimson-gold skirt & outstretched
/// jiangshi arms framed by a violet-cyan graveyard soul aura!
fn make_boss_yoshika_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let robe_indigo = [0.24, 0.36, 1.38, 1.0];
    let robe_deep = [0.14, 0.20, 0.88, 1.0];
    let cuff_cyan = [1.45, 2.45, 2.75, 1.0];
    let skirt_crimson = [2.35, 0.28, 0.42, 1.0];
    let talisman_gold = [3.05, 2.55, 0.42, 1.0];
    let hair_lavender = [1.55, 1.48, 2.45, 1.0];
    let cap_teal = [0.16, 0.52, 0.68, 1.0];
    let skin = [2.58, 2.52, 2.66, 1.0];

    // Graveyard violet-cyan desire spirit aura
    b.push_disc(0.0, 4.0, 45.0, 36, [1.55, 0.45, 2.65, 0.36], [0.25, 0.85, 1.85, 0.0]);
    b.push_ring(28.0, 30.2, 36, [0.55, 2.35, 2.95, 0.68]);

    // Outstretched stiff jiangshi arms with pale-cyan wide cuffs
    b.push_quad([-24.0, 8.5], [-8.0, 10.5], [-8.0, 4.5], [-24.0, 2.5], robe_indigo);
    b.push_quad([8.0, 10.5], [24.0, 8.5], [24.0, 2.5], [8.0, 4.5], robe_indigo);
    b.push_quad([-26.5, 9.0], [-21.5, 8.5], [-21.5, 2.2], [-26.5, 2.5], cuff_cyan);
    b.push_quad([21.5, 8.5], [26.5, 9.0], [26.5, 2.5], [21.5, 2.2], cuff_cyan);

    // Crimson pleated skirt & cerulean-indigo Qing mandarin tunic
    b.push_tri([0.0, 6.0], [-19.5, -19.8], [19.5, -19.8], skirt_crimson);
    b.push_line([-18.8, -19.2], [18.8, -19.2], 2.0, talisman_gold);
    b.push_quad([-9.5, 11.5], [9.5, 11.5], [11.2, -5.5], [-11.2, -5.5], robe_indigo);
    b.push_quad([-6.5, 10.0], [6.5, 10.0], [7.8, -4.5], [-7.8, -4.5], robe_deep);
    // Crisp white frog-button clasps down the center
    for &by in &[6.5_f32, 2.5, -1.5] {
        b.push_line([-4.2, by], [4.2, by], 1.1, [2.85, 2.92, 3.05, 1.0]);
    }

    // Lavender bob hair, pale face & dark teal Qing mandarin cap with red top button
    b.push_disc(0.0, 17.8, 9.2, 18, hair_lavender, [0.95, 0.88, 1.75, 1.0]);
    b.push_disc(0.0, 16.2, 6.2, 18, skin, [2.15, 2.08, 2.28, 1.0]);
    b.push_disc(-2.2, 16.2, 1.4, 8, [0.42, 0.85, 2.45, 1.0], [0.18, 0.35, 1.35, 1.0]);
    b.push_disc(2.2, 16.2, 1.4, 8, [0.42, 0.85, 2.45, 1.0], [0.18, 0.35, 1.35, 1.0]);
    b.push_disc(0.0, 23.2, 8.6, 16, cap_teal, [0.08, 0.28, 0.42, 1.0]);
    b.push_disc(0.0, 29.5, 2.6, 10, [2.95, 0.24, 0.32, 1.0], [1.85, 0.12, 0.18, 1.0]);

    // Iconic hanging golden yellow Taoist paper talisman (符) over forehead!
    b.push_quad([-2.4, 24.5], [2.4, 24.5], [2.2, 14.5], [-2.2, 14.5], talisman_gold);
    b.push_line([0.0, 22.8], [0.0, 16.2], 0.9, [2.85, 0.22, 0.26, 1.0]);
    b.build()
}

/// Orbiting Jiangshi Talisman-Seal Familiar (`yoshika_talisman_orb`, TD Stage 3 — Yoshika).
fn make_yoshika_talisman_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 19.0, 24, [1.65, 0.42, 2.85, 0.48], [0.32, 0.12, 1.25, 0.0]);
    b.push_ring(11.0, 13.0, 24, [0.45, 2.45, 2.95, 0.88]);
    b.push_quad([-4.6, 8.5], [4.6, 8.5], [4.6, -8.5], [-4.6, -8.5], [3.05, 2.55, 0.42, 0.98]);
    b.push_line([0.0, 6.2], [0.0, -6.2], 1.3, [2.95, 0.22, 0.26, 1.0]);
    b.push_line([-2.6, 2.2], [2.6, 2.2], 1.0, [2.95, 0.22, 0.26, 1.0]);
    b.build()
}

/// Soga no Tojiko silhouette (`boss_tojiko`, Touhou 13 TD Stage 5 Midboss — Milestone #70):
/// legless translucent pale-mint phantom tail below emerald-teal & white Asuka court robe with
/// gold obi sash, curly mint-green hair, traditional white/pale-blue court eboshi cap, and
/// crackling jade-gold lightning arcs!
fn make_boss_tojiko_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let robe_teal = [0.24, 1.65, 1.25, 1.0];
    let robe_deep = [0.12, 0.95, 0.78, 1.0];
    let white = [2.92, 2.98, 3.06, 1.0];
    let gold = [3.05, 2.52, 0.48, 1.0];
    let hair_mint = [1.42, 2.68, 2.05, 1.0];
    let ghost_tail = [1.95, 2.95, 2.68, 0.76];
    let eboshi_blue = [1.45, 2.25, 2.95, 1.0];
    let skin = [2.90, 2.72, 2.54, 1.0];

    // Electric imperial-jade & storm-gold lightning aura
    b.push_disc(0.0, 4.0, 46.0, 36, [0.42, 2.65, 1.75, 0.36], [0.15, 0.85, 0.65, 0.0]);
    b.push_ring(28.5, 30.8, 36, gold);
    // Crackling twin lightning arcs flanking Tojiko
    b.push_line([-28.0, 22.0], [-18.0, 8.0], 1.6, gold);
    b.push_line([-18.0, 8.0], [-25.0, -6.0], 1.6, [0.55, 2.95, 2.25, 0.92]);
    b.push_line([28.0, 22.0], [18.0, 8.0], 1.6, gold);
    b.push_line([18.0, 8.0], [25.0, -6.0], 1.6, [0.55, 2.95, 2.25, 0.92]);

    // Iconic legless tapering phantom ghost tail below her robe!
    b.push_tri([-11.0, -14.0], [11.0, -14.0], [3.5, -31.5], ghost_tail);
    b.push_tri([-6.0, -15.0], [6.0, -15.0], [2.5, -28.0], white);

    // Emerald-teal & white Asuka-era court robe with crisp white wide sleeves & golden obi
    b.push_tri([0.0, 8.5], [-19.0, -16.0], [19.0, -16.0], robe_teal);
    b.push_tri([0.0, 6.0], [-13.5, -14.5], [13.5, -14.5], robe_deep);
    b.push_quad([-16.5, 10.5], [16.5, 10.5], [13.5, 1.5], [-13.5, 1.5], white);
    b.push_quad([-8.8, 11.2], [8.8, 11.2], [7.6, -1.0], [-7.6, -1.0], robe_teal);
    b.push_quad([-10.2, 0.5], [10.2, 0.5], [11.2, -3.2], [-11.2, -3.2], gold);

    // Curly pale-mint bob hair, face & emerald eyes
    b.push_disc(0.0, 18.0, 9.6, 18, hair_mint, [0.85, 1.95, 1.45, 1.0]);
    b.push_disc(0.0, 16.4, 6.0, 18, skin, [2.54, 2.34, 2.14, 1.0]);
    b.push_disc(-2.1, 16.6, 1.5, 10, [0.28, 2.45, 1.25, 1.0], [0.12, 1.25, 0.65, 1.0]);
    b.push_disc(2.1, 16.6, 1.5, 10, [0.28, 2.45, 1.25, 1.0], [0.12, 1.25, 0.65, 1.0]);

    // Traditional white & sky-blue Asuka court eboshi cap perched atop her head!
    b.push_quad([-7.2, 23.2], [7.2, 23.2], [5.4, 30.8], [-5.4, 30.8], white);
    b.push_tri([-5.4, 30.8], [5.4, 30.8], [0.0, 34.8], eboshi_blue);
    b.push_line([-7.0, 24.4], [7.0, 24.4], 1.4, gold);
    b.build()
}

/// Orbiting Vengeful Thunder-Arrow Familiar (`tojiko_thunder_orb`, TD Stage 5 — Soga no Tojiko).
fn make_tojiko_thunder_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 19.5, 24, [0.42, 2.95, 1.85, 0.48], [0.14, 1.05, 0.68, 0.0]);
    b.push_ring(10.5, 12.6, 24, [3.05, 2.55, 0.52, 0.94]);
    // Crisp forked thunderbolt arrow emblem inside the ghost ring
    b.push_tri([0.0, 9.5], [-4.8, 0.8], [4.8, 0.8], [0.55, 3.05, 2.15, 1.0]);
    b.push_tri([0.0, -9.5], [-4.8, -0.8], [4.8, -0.8], [3.05, 2.65, 0.58, 1.0]);
    b.push_disc(0.0, 0.0, 3.2, 12, [3.15, 3.15, 3.05, 1.0], [0.65, 2.95, 2.15, 1.0]);
    b.build()
}

/// Kaguya Houraisan silhouette: jet-black Hime-cut long hair, blush-pink silk blouse, crimson-burgundy kimono skirt & floating 5-colored Hourai Jeweled Branch (IN Stage 6B).
fn make_boss_kaguya_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Serene lunar-jade & pearl full-moon aura behind Kaguya
    b.push_disc(0.0, 2.0, 44.0, 36, [0.42, 1.55, 1.32, 0.48], [0.10, 0.35, 0.42, 0.0]);
    b.push_ring(29.0, 31.8, 36, [2.35, 1.95, 0.92, 0.78]);
    // Long flowing jet-black Hime-cut hair cape behind silhouette
    let hair_dark = [0.06, 0.07, 0.13, 1.0];
    let hair_sheen = [0.16, 0.20, 0.34, 0.95];
    b.push_quad([-13.0, 18.0], [13.0, 18.0], [17.5, -20.0], [-17.5, -20.0], hair_dark);
    b.push_quad([-10.5, 16.0], [10.5, 16.0], [13.5, -18.0], [-13.5, -18.0], hair_sheen);
    // Deep crimson-burgundy kimono skirt with golden blossom hem
    b.push_tri([0.0, 8.0], [-16.5, -21.0], [16.5, -21.0], [1.75, 0.16, 0.28, 1.0]);
    b.push_quad([-16.2, -21.0], [16.2, -21.0], [14.8, -17.6], [-14.8, -17.6], [2.55, 1.95, 0.45, 0.95]);
    // Pale blush-pink silk blouse with wide kimono sleeves & white collar/bow
    b.push_quad([-13.5, 9.5], [13.5, 9.5], [10.0, -3.5], [-10.0, -3.5], [2.25, 1.55, 1.78, 1.0]);
    b.push_tri([0.0, 9.5], [-6.0, 3.0], [6.0, 3.0], [2.65, 2.60, 2.70, 1.0]);
    // Head & sleek Hime-cut bangs
    b.push_disc(0.0, 15.2, 7.6, 16, [2.45, 2.15, 2.02, 1.0], [2.15, 1.82, 1.72, 1.0]);
    b.push_disc(0.0, 17.8, 7.8, 16, hair_dark, hair_dark);
    b.push_quad([-8.2, 17.0], [-5.2, 17.0], [-5.6, 6.0], [-8.8, 6.0], hair_dark);
    b.push_quad([5.2, 17.0], [8.2, 17.0], [8.8, 6.0], [5.6, 6.0], hair_dark);
    // Iconic floating 5-Colored Hourai Jeweled Branch (蓬莱の玉の枝) to her right!
    let stem = [2.45, 1.95, 0.55, 0.96];
    b.push_line([15.0, -4.0], [27.0, 14.0], 1.6, stem);
    b.push_line([20.5, 4.0], [31.0, 4.0], 1.2, stem);
    b.push_line([23.0, 8.0], [19.5, 16.5], 1.2, stem);
    let jewels: [(f32, f32, [f32; 4]); 5] = [
        (27.5, 15.0, [3.0, 0.25, 0.30, 1.0]),  // Ruby Red
        (31.8, 4.0, [2.95, 2.45, 0.25, 1.0]),  // Golden Topaz
        (19.2, 17.2, [0.28, 2.90, 0.85, 1.0]), // Hourai Emerald
        (24.5, 1.0, [0.25, 2.45, 3.0, 1.0]),   // Lunar Cyan
        (18.0, 8.8, [2.15, 0.45, 3.0, 1.0]),   // Amethyst Violet
    ];
    for &(jx, jy, jcol) in &jewels {
        b.push_disc(jx, jy, 2.6, 10, [3.0, 3.0, 3.0, 1.0], jcol);
    }
    b.build()
}

/// Remilia Scarlet silhouette: twin jagged black bat wings, pink-white vampire gown, ice-blue hair & mobcap with scarlet ribbon (EoSD Stage 6).
fn make_boss_remilia_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Crimson blood-moon vampire aura (matching scarlet_gensokyo.jpg & scarlet_meister.jpg!)
    b.push_disc(0.0, 2.0, 42.0, 36, [2.15, 0.18, 0.30, 0.56], [0.95, 0.04, 0.12, 0.0]);
    b.push_ring(28.0, 31.0, 36, [2.85, 0.24, 0.36, 0.80]);
    // Iconic twin jagged black-crimson vampire bat wings!
    let wing_dark = [0.09, 0.04, 0.08, 0.98];
    let wing_edge = [1.85, 0.14, 0.24, 0.90];
    for s in [-1.0_f32, 1.0_f32] {
        b.push_tri([s * 5.0, 8.0], [s * 44.0, 24.0], [s * 28.0, -2.0], wing_dark);
        b.push_tri([s * 6.0, 4.0], [s * 34.0, 2.0], [s * 18.0, -14.0], wing_dark);
        b.push_line([s * 5.0, 8.0], [s * 44.0, 24.0], 1.4, wing_edge);
        b.push_line([s * 44.0, 24.0], [s * 28.0, -2.0], 1.1, wing_edge);
    }
    // Frilly pale pink-white aristocratic vampire gown with scarlet ribbons
    b.push_tri([0.0, 12.5], [-17.0, -19.5], [17.0, -19.5], [2.45, 2.05, 2.25, 1.0]);
    b.push_quad([-16.5, -19.5], [16.5, -19.5], [15.0, -16.0], [-15.0, -16.0], [2.85, 0.22, 0.34, 1.0]);
    b.push_quad([-7.5, 2.0], [7.5, 2.0], [7.0, -1.5], [-7.0, -1.5], [2.85, 0.20, 0.32, 1.0]);
    // Pale icy-blue bob hair & glowing crimson vampire eyes
    b.push_disc(0.0, 14.5, 7.8, 16, [1.55, 2.15, 2.65, 1.0], [1.05, 1.65, 2.25, 1.0]);
    b.push_disc(-2.4, 14.0, 1.3, 8, [3.0, 0.18, 0.26, 1.0], [2.4, 0.10, 0.18, 0.8]);
    b.push_disc(2.4, 14.0, 1.3, 8, [3.0, 0.18, 0.26, 1.0], [2.4, 0.10, 0.18, 0.8]);
    // Frilly pink-white mobcap + scarlet ribbon bow
    b.push_disc(0.0, 21.0, 8.4, 18, [2.75, 2.35, 2.55, 1.0], [2.25, 1.75, 2.05, 1.0]);
    b.push_tri([0.0, 19.5], [-9.5, 23.0], [-7.5, 16.5], [2.95, 0.20, 0.32, 1.0]);
    b.push_tri([0.0, 19.5], [9.5, 23.0], [7.5, 16.5], [2.95, 0.20, 0.32, 1.0]);
    b.build()
}

/// Yukari Yakumo silhouette: golden hair, white mob cap with crimson ribbon, violet-white Phantasm gown & flanking Gap eyes (PCB Phantasm).
fn make_boss_yukari_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Luminous royal-violet & magenta boundary halo (matching pcb.jpg & in_lw.jpg!)
    b.push_disc(0.0, 0.0, 42.0, 36, [1.65, 0.28, 2.35, 0.56], [0.52, 0.06, 0.95, 0.0]);
    b.push_ring(28.0, 31.0, 36, [2.75, 0.32, 2.15, 0.82]);
    // Flanking Gap Rifts (隙间) left & right behind Yukari with glowing crimson eyes & red ribbons
    for s in [-1.0_f32, 1.0_f32] {
        let gx = s * 28.0;
        let gy = 4.0;
        // Dark indigo gap cleft + glowing magenta rim
        b.push_quad(
            [gx - 6.5, gy - 14.0],
            [gx + 6.5, gy - 14.0],
            [gx + 8.5, gy + 14.0],
            [gx - 8.5, gy + 14.0],
            [2.4, 0.22, 1.85, 0.85],
        );
        b.push_quad(
            [gx - 4.5, gy - 11.5],
            [gx + 4.5, gy - 11.5],
            [gx + 6.2, gy + 11.5],
            [gx - 6.2, gy + 11.5],
            [0.06, 0.02, 0.12, 0.98],
        );
        // Glowing peering Gap eye
        b.push_disc(gx, gy + 1.0, 3.2, 12, [3.0, 0.24, 0.42, 1.0], [2.2, 0.10, 0.28, 0.85]);
        b.push_disc(gx, gy + 1.0, 1.3, 8, [3.2, 2.85, 2.95, 1.0], [2.6, 0.8, 1.1, 0.9]);
        // Red ribbon bow on outer gap lip
        b.push_tri([gx + s * 6.0, gy + 10.0], [gx + s * 13.0, gy + 15.0], [gx + s * 12.0, gy + 6.0], [2.85, 0.22, 0.34, 1.0]);
    }
    // Flowing white & violet Phantasm gown + deep purple tabard with golden trim
    b.push_tri([0.0, 13.0], [-17.5, -20.0], [17.5, -20.0], [2.25, 2.15, 2.40, 1.0]);
    b.push_quad([-6.5, 9.0], [6.5, 9.0], [8.5, -18.5], [-8.5, -18.5], [1.15, 0.24, 1.85, 1.0]);
    b.push_line([-6.5, 8.5], [-8.2, -18.0], 1.1, [2.85, 2.25, 0.55, 0.95]);
    b.push_line([6.5, 8.5], [8.2, -18.0], 1.1, [2.85, 2.25, 0.55, 0.95]);
    // Crimson sash bow
    b.push_quad([-8.0, 1.5], [8.0, 1.5], [7.5, -1.8], [-7.5, -1.8], [2.75, 0.20, 0.36, 1.0]);
    // Flowing golden blonde hair & head
    b.push_quad([-10.5, 15.0], [10.5, 15.0], [12.5, -4.0], [-12.5, -4.0], [2.45, 2.05, 0.72, 0.95]);
    b.push_disc(0.0, 14.5, 7.6, 16, [2.75, 2.35, 0.95, 1.0], [2.25, 1.75, 0.52, 1.0]);
    // White lacy mob cap + crimson ribbon
    b.push_disc(0.0, 21.5, 8.2, 18, [2.85, 2.80, 2.95, 1.0], [2.25, 2.10, 2.45, 1.0]);
    b.push_tri([0.0, 19.5], [-9.5, 23.0], [-7.5, 16.5], [2.85, 0.20, 0.34, 1.0]);
    b.push_tri([0.0, 19.5], [9.5, 23.0], [7.5, 16.5], [2.85, 0.20, 0.34, 1.0]);
    b.build()
}

/// Hecatia Lapislazuli silhouette: 3 floating planets (Earth/Moon/Otherworld), tricolor Blue-Green-Red skirt & crimson aura.
fn make_boss_hecatia_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Deep crimson-gold underworld goddess halo
    b.push_disc(0.0, 2.0, 38.0, 32, [1.85, 0.24, 0.38, 0.46], [0.55, 0.06, 0.16, 0.0]);
    // Tricolor Blue-Green-Red pleated skirt (representing her 3 bodies, matching tri_1..3.png!)
    b.push_tri([-2.0, 3.0], [-17.0, -18.5], [-5.0, -18.5], [0.28, 0.62, 3.0, 1.0]);
    b.push_tri([0.0, 3.0], [-6.5, -18.5], [6.5, -18.5], [0.22, 2.85, 0.62, 1.0]);
    b.push_tri([2.0, 3.0], [5.0, -18.5], [17.0, -18.5], [3.0, 0.22, 0.28, 1.0]);
    // Dark gothic top with subtle white collar
    b.push_quad([-8.5, 11.5], [8.5, 11.5], [9.5, -2.5], [-9.5, -2.5], [0.12, 0.10, 0.18, 1.0]);
    b.push_tri([0.0, 9.0], [-5.5, 11.5], [5.5, 11.5], [2.4, 2.35, 2.45, 1.0]);
    // Crimson-rose hair & head
    b.push_disc(0.0, 14.5, 7.2, 16, [2.45, 0.32, 0.44, 1.0], [1.65, 0.16, 0.28, 1.0]);
    // Iconic 3 planetary spheres: Earth (blue, crown), Moon (gold, left), Otherworld (crimson, right)!
    b.push_disc(0.0, 27.5, 6.4, 18, [0.35, 0.95, 3.0, 1.0], [0.18, 0.35, 1.85, 0.98]);
    b.push_disc(-2.0, 29.0, 2.4, 10, [0.45, 2.4, 1.15, 0.95], [0.25, 1.6, 0.8, 0.6]);
    b.push_disc(-23.0, 6.0, 5.2, 16, [3.0, 2.55, 0.55, 1.0], [2.2, 1.45, 0.22, 0.96]);
    b.push_disc(23.0, 6.0, 5.2, 16, [3.0, 0.24, 0.28, 1.0], [1.75, 0.08, 0.14, 0.96]);
    // Golden chain arc linking her three worlds
    b.push_line([-18.5, 9.5], [-4.5, 23.5], 0.9, [2.6, 2.0, 0.55, 0.85]);
    b.push_line([18.5, 9.5], [4.5, 23.5], 0.9, [2.6, 2.0, 0.55, 0.85]);
    b.build()
}

/// Nue Houjuu silhouette: asymmetric 3 crimson-spear + 3 sapphire-clawed wings, gothic black dress & chimera aura.
fn make_boss_nue_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Mysterious crimson-violet undefined chimera aura
    b.push_disc(0.0, 0.0, 36.0, 32, [1.65, 0.18, 0.65, 0.50], [0.45, 0.04, 0.25, 0.0]);
    // Left 3 iconic crimson spear-wings
    let red_wing = [2.85, 0.18, 0.26, 0.96];
    b.push_tri([-5.0, 8.0], [-42.0, 22.0], [-30.0, 8.0], red_wing);
    b.push_tri([-6.0, 3.0], [-44.0, 4.0], [-30.0, -5.0], red_wing);
    b.push_tri([-5.0, -2.0], [-38.0, -16.0], [-24.0, -14.0], red_wing);
    // Right 3 iconic sapphire clawed wings
    let blue_wing = [0.25, 0.62, 3.0, 0.96];
    b.push_tri([5.0, 8.0], [42.0, 22.0], [30.0, 8.0], blue_wing);
    b.push_tri([6.0, 3.0], [44.0, 4.0], [30.0, -5.0], blue_wing);
    b.push_tri([5.0, -2.0], [38.0, -16.0], [24.0, -14.0], blue_wing);
    // Gothic black dress with crimson ribbon sash
    b.push_tri([0.0, 12.0], [-15.0, -19.0], [15.0, -19.0], [0.10, 0.08, 0.15, 1.0]);
    b.push_quad([-10.5, -1.0], [10.5, -1.0], [12.0, -4.5], [-12.0, -4.5], [2.4, 0.22, 0.34, 1.0]);
    // Dark bob hair & glowing scarlet eyes glint
    b.push_disc(0.0, 14.0, 7.6, 16, [0.18, 0.14, 0.24, 1.0], [0.08, 0.06, 0.12, 1.0]);
    b.push_disc(-2.6, 13.5, 1.4, 8, [3.0, 0.25, 0.32, 1.0], [2.4, 0.15, 0.22, 0.8]);
    b.push_disc(2.6, 13.5, 1.4, 8, [3.0, 0.25, 0.32, 1.0], [2.4, 0.15, 0.22, 0.8]);
    b.build()
}

/// Suwako Moriya silhouette: iconic frog-eye hat, golden curls, white blouse, crimson skirt & Moriya halo (MoF Extra).
fn make_boss_suwako_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Swirling violet-emerald Moriya curse god halo (matching mishaguji.jpg!)
    b.push_disc(0.0, 0.0, 36.0, 32, [0.95, 0.42, 2.15, 0.50], [0.18, 1.35, 0.55, 0.0]);
    b.push_ring(25.0, 27.5, 36, [0.35, 2.45, 0.78, 0.78]);
    // Iconic crimson-red pleated skirt (mishaguji.jpg!)
    b.push_tri([0.0, 3.0], [-15.5, -18.0], [15.5, -18.0], [2.25, 0.22, 0.24, 1.0]);
    // White puffy blouse & emerald waist sash
    b.push_quad([-9.0, 11.0], [9.0, 11.0], [10.0, -2.5], [-10.0, -2.5], [2.35, 2.30, 2.38, 1.0]);
    b.push_quad([-9.5, -1.0], [9.5, -1.0], [10.0, -3.5], [-10.0, -3.5], [0.35, 2.15, 0.75, 1.0]);
    // Golden blonde curls & face
    b.push_disc(0.0, 13.5, 7.2, 16, [2.65, 2.25, 0.78, 1.0], [2.15, 1.65, 0.42, 1.0]);
    // Iconic pale mint-green Pyonta frog-eye hat!
    b.push_quad([-14.0, 18.0], [14.0, 18.0], [11.5, 21.0], [-11.5, 21.0], [0.78, 2.05, 1.35, 1.0]);
    b.push_disc(0.0, 22.0, 8.8, 18, [0.85, 2.15, 1.42, 1.0], [0.55, 1.65, 1.05, 1.0]);
    // Twin protruding white frog eyes on top of hat with dark pupils
    for s in [-1.0_f32, 1.0_f32] {
        b.push_disc(s * 6.8, 27.5, 4.3, 14, [2.95, 2.95, 3.05, 1.0], [2.2, 2.35, 2.4, 1.0]);
        b.push_disc(s * 6.8, 27.5, 2.0, 10, [0.10, 0.12, 0.16, 1.0], [0.10, 0.12, 0.16, 1.0]);
    }
    b.build()
}

/// Byakuren Hijiri silhouette: violet-gold hair, dark robe with white apron, crimson cape & mandala aura.
fn make_boss_byakuren_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Radiant golden-crimson Buddhist mandala backdrop aura
    b.push_disc(0.0, 0.0, 36.0, 32, [1.85, 0.55, 0.95, 0.52], [0.95, 0.15, 0.42, 0.0]);
    b.push_ring(24.0, 26.5, 32, [2.2, 1.65, 0.45, 0.72]);
    // Crimson cape & dark habit + white apron
    b.push_tri([0.0, 10.0], [-22.0, -20.0], [22.0, -20.0], [1.15, 0.14, 0.24, 0.95]);
    b.push_tri([0.0, 14.0], [-14.0, -18.0], [14.0, -18.0], [0.14, 0.12, 0.22, 1.0]);
    b.push_tri([0.0, 6.0], [-9.0, -17.0], [9.0, -17.0], [1.8, 1.8, 1.9, 1.0]);
    // Flowing violet-to-gold hair
    b.push_disc(0.0, 13.5, 8.2, 18, [1.25, 0.55, 1.85, 1.0], [2.1, 1.55, 0.65, 1.0]);
    b.build()
}

/// Junko silhouette: golden crown, black & amber robe, blazing crimson-pink pure fox-tail flames.
fn make_boss_junko_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Pure crimson-rose spirit flame halo (matching pbh_1..4.png!)
    b.push_disc(0.0, 2.0, 38.0, 32, [2.1, 0.35, 0.85, 0.55], [1.2, 0.08, 0.35, 0.0]);
    b.push_ring(26.0, 28.5, 36, [2.8, 0.35, 0.52, 0.88]);
    // Black & molten-amber robe silhouette
    b.push_tri([0.0, 12.0], [-19.0, -21.0], [19.0, -21.0], [0.10, 0.06, 0.10, 1.0]);
    b.push_tri([0.0, 11.0], [-11.0, -12.0], [11.0, -12.0], [2.35, 1.15, 0.22, 1.0]);
    // Blonde hair & golden crown glint
    b.push_disc(0.0, 14.0, 8.0, 18, [2.7, 2.15, 0.72, 1.0], [2.2, 1.45, 0.35, 1.0]);
    b.push_tri([0.0, 25.0], [-6.5, 18.0], [6.5, 18.0], [3.0, 2.4, 0.85, 1.0]);
    b.build()
}

/// Unit-length laser mesh along +X ([0..1] in X, [-0.5..0.5] in Y).
/// Scale X = beam length, Scale Y = beam thickness (2.0 for telegraph, 16.0 for active beam).
fn make_laser_mesh(edge_col: [f32; 4]) -> Mesh {
    let mut b = MeshBuilder::new();
    let core = [3.2, 3.2, 3.2, 1.0];
    b.push_quad([0.0, -0.5], [1.0, -0.5], [1.0, 0.5], [0.0, 0.5], edge_col);
    b.push_quad([0.0, -0.22], [1.0, -0.22], [1.0, 0.22], [0.0, 0.22], core);
    b.build()
}

/// Blinding Master Spark / Final Master Spark prismatic cannon mesh along +X ([0..1] in X, [-0.5..0.5] in Y).
/// Wide pure-white HDR core with soft lavender-rose & golden-prism outer sheen (master_spark_in.png).
fn make_spark_laser_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_quad([0.0, -0.50], [1.0, -0.50], [1.0, 0.50], [0.0, 0.50], [2.35, 0.65, 2.15, 0.56]);
    b.push_quad([0.0, -0.41], [1.0, -0.41], [1.0, 0.41], [0.0, 0.41], [2.95, 2.45, 2.85, 0.84]);
    b.push_quad([0.0, -0.33], [1.0, -0.33], [1.0, 0.33], [0.0, 0.33], [3.3, 3.3, 3.3, 0.98]);
    b.build()
}

/// Glowing sakura-spirit familiar orb (PCB Hangonchou).
fn make_familiar_orb_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 18.0, 20, [2.1, 0.72, 1.45, 0.85], [1.2, 0.25, 0.85, 0.0]);
    b.push_disc(0.0, 0.0, 8.5, 16, [3.0, 2.7, 3.0, 1.0], [2.2, 1.4, 2.0, 0.85]);
    b.build()
}

/// Yuyuko silhouette suspended in pale sakura spirit glow (matching PCB Hangonchou screenshot).
fn make_boss_yuyuko_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Soft luminous ghostly backdrop aura
    b.push_disc(0.0, 0.0, 34.0, 28, [1.55, 1.25, 1.65, 0.65], [0.85, 0.22, 0.58, 0.0]);
    // Dark silhouette kimono & sleeves
    let sil = [0.12, 0.06, 0.16, 0.95];
    b.push_tri([0.0, 16.0], [-19.0, -20.0], [19.0, -20.0], sil);
    b.push_disc(0.0, 14.0, 7.5, 16, sil, sil);
    // Iconic central pale cherry-blossom core halo in front of her
    b.push_disc(0.0, 0.0, 14.0, 24, [2.6, 2.2, 2.4, 0.92], [1.9, 0.68, 0.95, 0.55]);
    b.push_ring(4.5, 7.2, 20, [2.4, 0.32, 0.45, 0.95]);
    b.build()
}

/// Multi-layered HDR blooming rose bullet matching SA Extra Subterranean Rose.
fn make_rose_mesh(outer: [f32; 4], mid: [f32; 4], core: [f32; 4]) -> Mesh {
    let mut b = MeshBuilder::new();
    // Soft outer floral glow halo
    b.push_disc(0.0, 0.0, 21.5, 20, [outer[0] * 0.75, outer[1] * 0.75, outer[2] * 0.75, 0.52], [outer[0] * 0.35, outer[1] * 0.35, outer[2] * 0.35, 0.0]);
    // Outer ring of 8 lush scalloped petals
    for k in 0..8 {
        let a = (k as f32 / 8.0) * TAU;
        b.push_disc(a.cos() * 11.2, a.sin() * 11.2, 8.8, 12, mid, outer);
    }
    // Inner ring of 6 rotated petals
    for k in 0..6 {
        let a = (k as f32 / 6.0) * TAU + 0.32;
        b.push_disc(a.cos() * 6.4, a.sin() * 6.4, 6.2, 12, core, mid);
    }
    // Luminous crystalline blossom heart
    b.push_disc(0.0, 0.0, 5.2, 14, [3.1, 3.1, 3.2, 1.0], core);
    b.build()
}

/// Classic Imperishable Night plump oval bean bullet pointing along +X (赤ビーンズ弾, Mokou 32-way ring).
fn make_bean_mesh(rim: [f32; 4]) -> Mesh {
    let mut b = MeshBuilder::new();
    let segs = 18;
    // Outer dark-crimson halo ellipse (a=10.6, b=5.4)
    let dark_rim = [rim[0] * 0.65, rim[1] * 0.4, rim[2] * 0.45, 0.96];
    let center_outer = b.positions.len() as u32;
    b.positions.push([0.0, 0.0, 0.0]);
    b.colors.push(rim);
    for i in 0..segs {
        let a = (i as f32 / segs as f32) * TAU;
        b.positions.push([a.cos() * 10.6, a.sin() * 5.4, 0.0]);
        b.colors.push(dark_rim);
    }
    for i in 0..segs {
        let next = (i + 1) % segs;
        b.indices.extend_from_slice(&[center_outer, center_outer + 1 + i as u32, center_outer + 1 + next as u32]);
    }
    // Mid bright scarlet shell (a=9.2, b=4.5)
    let center_mid = b.positions.len() as u32;
    b.positions.push([0.0, 0.0, 0.0]);
    b.colors.push(rim);
    for i in 0..segs {
        let a = (i as f32 / segs as f32) * TAU;
        b.positions.push([a.cos() * 9.2, a.sin() * 4.5, 0.0]);
        b.colors.push(rim);
    }
    for i in 0..segs {
        let next = (i + 1) % segs;
        b.indices.extend_from_slice(&[center_mid, center_mid + 1 + i as u32, center_mid + 1 + next as u32]);
    }
    // Crisp HDR white oval core (a=6.8, b=3.1)
    let center_core = b.positions.len() as u32;
    b.positions.push([0.0, 0.0, 0.0]);
    b.colors.push([3.15, 3.10, 3.15, 1.0]);
    for i in 0..segs {
        let a = (i as f32 / segs as f32) * TAU;
        b.positions.push([a.cos() * 6.8, a.sin() * 3.1, 0.0]);
        b.colors.push([2.55, 2.35, 2.45, 0.98]);
    }
    for i in 0..segs {
        let next = (i + 1) % segs;
        b.indices.extend_from_slice(&[center_core, center_core + 1 + i as u32, center_core + 1 + next as u32]);
    }
    b.build()
}

/// Blazing medium crimson-white chest orb at the heart of Mokou's Fire Bird (赤中弾, b1.jpg).
fn make_phoenix_core_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Soft outer fiery magenta-crimson flare
    b.push_disc(0.0, 0.0, 16.5, 24, [2.4, 0.24, 0.32, 0.85], [1.4, 0.06, 0.14, 0.0]);
    // Crisp bright scarlet rim
    b.push_disc(0.0, 0.0, 12.2, 22, [3.0, 0.28, 0.34, 1.0], [2.4, 0.14, 0.22, 0.96]);
    // Incandescent pure white heart
    b.push_disc(0.0, 0.0, 8.8, 20, [3.2, 3.15, 3.15, 1.0], [2.8, 2.45, 2.55, 0.98]);
    b.build()
}

/// Fujiwara no Mokou silhouette with outstretched blazing Phoenix Wings & 3 fiery tail plumes (IN Extra 01.jpg).
fn make_boss_mokou_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Warm crimson-amber fire aura behind Mokou
    b.push_disc(0.0, 2.0, 42.0, 32, [2.1, 0.28, 0.16, 0.56], [1.1, 0.06, 0.06, 0.0]);
    // Iconic outstretched Twin Phoenix Wings (left & right layered crimson-orange-gold plumage)
    for s in [-1.0_f32, 1.0_f32] {
        // Upper primary wing sweep
        b.push_tri([s * 5.0, 6.0], [s * 48.0, 28.0], [s * 34.0, 2.0], [2.45, 0.32, 0.14, 0.88]);
        b.push_tri([s * 7.0, 5.0], [s * 41.0, 22.0], [s * 28.0, 4.0], [2.95, 1.15, 0.22, 0.92]);
        // Lower secondary wing feathers
        b.push_tri([s * 6.0, 2.0], [s * 36.0, 3.0], [s * 22.0, -14.0], [2.15, 0.24, 0.16, 0.82]);
        // Bright fiery wing veins
        b.push_line([s * 8.0, 6.0], [s * 43.0, 24.0], 1.3, [3.0, 1.95, 0.55, 0.88]);
        b.push_line([s * 8.0, 3.0], [s * 32.0, 6.0], 1.1, [2.9, 1.25, 0.28, 0.82]);
    }
    // 3 blazing Phoenix tail plumes descending behind her (matching 01.jpg!)
    b.push_tri([-5.0, -12.0], [-14.0, -34.0], [-1.0, -24.0], [2.25, 0.28, 0.14, 0.85]);
    b.push_tri([0.0, -12.0], [-5.0, -36.0], [5.0, -36.0], [2.65, 0.65, 0.18, 0.90]);
    b.push_tri([5.0, -12.0], [14.0, -34.0], [1.0, -24.0], [2.25, 0.28, 0.14, 0.85]);
    // Crimson hakama pants & talisman-trimmed silhouette
    b.push_tri([0.0, 4.0], [-14.5, -18.5], [14.5, -18.5], [1.95, 0.16, 0.22, 1.0]);
    // Crisp white shirt with red suspenders
    b.push_quad([-8.5, 12.0], [8.5, 12.0], [9.5, -2.0], [-9.5, -2.0], [2.25, 2.20, 2.30, 1.0]);
    b.push_line([-4.5, 11.5], [-4.5, -2.0], 1.2, [2.2, 0.18, 0.24, 1.0]);
    b.push_line([4.5, 11.5], [4.5, -2.0], 1.2, [2.2, 0.18, 0.24, 1.0]);
    // Long flowing silver-white hair & iconic large crimson bow on top
    b.push_quad([-9.5, 15.0], [9.5, 15.0], [11.5, -5.0], [-11.5, -5.0], [1.95, 2.00, 2.15, 0.95]);
    b.push_disc(0.0, 14.5, 7.2, 16, [2.45, 2.40, 2.50, 1.0], [1.85, 1.90, 2.05, 1.0]);
    b.push_tri([0.0, 20.5], [-10.5, 25.0], [-8.5, 17.5], [2.65, 0.20, 0.26, 1.0]);
    b.push_tri([0.0, 20.5], [10.5, 25.0], [8.5, 17.5], [2.65, 0.20, 0.26, 1.0]);
    b.build()
}

/// Koishi Komeiji silhouette: bowler hat with golden ribbon, yellow blouse, emerald skirt & closed third eye cord.
fn make_boss_koishi_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Deep crimson-rose subconscious aura
    b.push_disc(0.0, 0.0, 34.0, 28, [1.65, 0.22, 0.42, 0.52], [0.55, 0.05, 0.16, 0.0]);
    // Dangling third-eye crimson cords curving outward
    let cord = [1.85, 0.22, 0.36, 0.92];
    b.push_line([0.0, 2.0], [-16.0, -8.0], 1.3, cord);
    b.push_line([0.0, 2.0], [16.0, -8.0], 1.3, cord);
    // Emerald pleated skirt
    b.push_tri([0.0, 2.0], [-15.5, -18.5], [15.5, -18.5], [0.26, 1.55, 0.58, 1.0]);
    // Warm golden-yellow blouse with green diamond buttons
    b.push_quad([-8.0, 11.0], [8.0, 11.0], [10.0, -3.0], [-10.0, -3.0], [2.25, 1.85, 0.42, 1.0]);
    // Closed sapphire-indigo Third Eye pendant on chest
    b.push_disc(0.0, 1.5, 4.6, 14, [0.35, 0.72, 2.6, 1.0], [0.12, 0.22, 0.75, 0.95]);
    b.push_line([-3.8, 1.5], [3.8, 1.5], 0.9, [0.08, 0.06, 0.12, 1.0]);
    // Pale mint-green hair & face
    b.push_disc(0.0, 14.5, 7.2, 16, [1.55, 1.95, 1.65, 1.0], [0.85, 1.25, 1.05, 1.0]);
    // Iconic dark bowler hat with bright yellow ribbon
    b.push_quad([-12.5, 19.0], [12.5, 19.0], [10.5, 21.5], [-10.5, 21.5], [0.14, 0.16, 0.22, 1.0]);
    b.push_disc(0.0, 23.0, 7.8, 16, [0.18, 0.20, 0.28, 1.0], [0.12, 0.14, 0.20, 1.0]);
    b.push_quad([-8.2, 20.6], [8.2, 20.6], [7.8, 22.8], [-7.8, 22.8], [2.6, 2.15, 0.35, 1.0]);
    b.build()
}

fn make_boss_flandre_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Deep crimson EoSD Extra aura behind Flandre
    b.push_disc(0.0, 0.0, 34.0, 28, [1.85, 0.16, 0.24, 0.55], [0.65, 0.04, 0.08, 0.0]);
    // Iconic dark iron chandelier wing rods (left & right)
    let rod = [0.16, 0.12, 0.18, 0.95];
    b.push_line([-5.0, 4.0], [-36.0, 12.0], 1.8, rod);
    b.push_line([5.0, 4.0], [36.0, 12.0], 1.8, rod);
    // 7 glowing HDR rainbow crystals hanging along her wings!
    let crystals: [(f32, f32, [f32; 4]); 7] = [
        (-34.0, 4.0, [3.0, 0.22, 0.26, 1.0]),  // Red
        (-25.0, 2.0, [3.0, 1.25, 0.18, 1.0]),  // Orange
        (-16.0, 0.0, [2.9, 2.65, 0.24, 1.0]),  // Yellow
        (16.0, 0.0, [0.28, 2.85, 0.65, 1.0]),  // Green
        (24.0, 2.0, [0.25, 2.45, 3.0, 1.0]),   // Cyan
        (31.0, 4.0, [0.35, 0.68, 3.0, 1.0]),   // Blue
        (38.0, 6.0, [2.05, 0.45, 3.0, 1.0]),   // Violet
    ];
    for &(cx, cy, col) in &crystals {
        b.push_line([cx, cy + 7.0], [cx, cy + 1.5], 0.9, rod);
        b.push_tri([cx, cy + 3.5], [cx - 3.6, cy - 3.0], [cx + 3.6, cy - 3.0], col);
        b.push_tri([cx, cy - 8.0], [cx - 3.6, cy - 3.0], [cx + 3.6, cy - 3.0], col);
    }
    // Scarlet vampire dress with crisp white collar/trim
    b.push_tri([0.0, 13.0], [-15.5, -18.0], [15.5, -18.0], [2.05, 0.18, 0.26, 1.0]);
    b.push_quad([-15.5, -18.0], [15.5, -18.0], [14.0, -14.8], [-14.0, -14.8], [2.2, 2.15, 2.25, 1.0]);
    b.push_tri([0.0, 9.0], [-6.5, 1.5], [6.5, 1.5], [2.2, 2.15, 2.25, 1.0]);
    // Golden blonde hair & mobcap
    b.push_disc(0.0, 14.0, 7.6, 16, [2.4, 2.0, 0.68, 1.0], [1.85, 1.35, 0.35, 1.0]);
    b.push_disc(-7.5, 10.5, 3.2, 10, [2.3, 1.85, 0.55, 1.0], [1.7, 1.2, 0.3, 1.0]);
    b.push_quad([-6.0, 19.5], [6.0, 19.5], [4.8, 16.5], [-4.8, 16.5], [2.4, 2.35, 2.45, 1.0]);
    b.build()
}

fn make_boss_sakuya_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Blue maid dress & white apron silhouette
    b.push_tri([0.0, 14.0], [-16.0, -18.0], [16.0, -18.0], [0.24, 0.36, 0.88, 1.0]);
    b.push_tri([0.0, 10.0], [-9.0, -15.0], [9.0, -15.0], [1.4, 1.45, 1.6, 1.0]);
    // Crimson ribbon
    b.push_quad([-5.0, 2.0], [5.0, 2.0], [5.0, -2.0], [-5.0, -2.0], [1.9, 0.25, 0.35, 1.0]);
    // Silver hair & head
    b.push_disc(0.0, 13.0, 7.2, 16, [1.5, 1.55, 1.7, 1.0], [0.9, 0.96, 1.15, 1.0]);
    b.build()
}

fn make_player_body_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    // Classic crimson-white shrine maiden / magician silhouette
    b.push_tri([0.0, 16.0], [-13.0, -12.0], [13.0, -12.0], [1.5, 0.22, 0.38, 1.0]);
    b.push_tri([0.0, 12.0], [-7.5, -7.0], [7.5, -7.0], [1.6, 1.55, 1.6, 1.0]);
    b.push_disc(0.0, 10.0, 3.8, 12, [2.2, 1.6, 0.55, 1.0], [1.8, 1.1, 0.35, 1.0]);
    b.build()
}

fn make_player_hitbox_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_disc(0.0, 0.0, 5.6, 16, [2.8, 0.25, 0.55, 1.0], [2.4, 0.15, 0.4, 0.4]);
    b.push_disc(0.0, 0.0, 2.8, 14, [3.2, 3.2, 3.2, 1.0], [2.8, 2.8, 2.8, 1.0]);
    b.build()
}

fn make_focus_ring_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let col = [1.8, 0.65, 1.0, 0.72];
    b.push_ring(22.0, 23.6, 36, col);
    for k in 0..6 {
        let a0 = (k as f32 / 6.0) * TAU;
        let a1 = ((k + 2) as f32 / 6.0) * TAU;
        b.push_line([a0.cos() * 21.0, a0.sin() * 21.0], [a1.cos() * 21.0, a1.sin() * 21.0], 0.9, col);
    }
    b.build()
}

fn make_player_shot_mesh(w: f32, h: f32, col: [f32; 4]) -> Mesh {
    let mut b = MeshBuilder::new();
    b.push_quad([-w, -h], [w, -h], [w, h], [-w, h], col);
    b.push_quad([-w * 0.45, -h * 0.8], [w * 0.45, -h * 0.8], [w * 0.45, h * 0.8], [-w * 0.45, h * 0.8], [2.5, 2.5, 2.5, 0.95]);
    b.build()
}

pub fn init_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let assets = DanmakuAssets {
        mat_white: materials.add(ColorMaterial::from_color(Color::WHITE)),
        mat_tint_clock: materials.add(ColorMaterial::from_color(Color::srgba(1.0, 0.95, 0.9, 1.0))),
        mat_tint_freeze: materials.add(ColorMaterial::from_color(Color::srgba(0.65, 0.72, 1.1, 0.0))),

        knife_blue: meshes.add(make_knife_mesh([0.45, 0.85, 3.0, 1.0], [0.22, 0.45, 1.5, 0.38])),
        knife_green: meshes.add(make_knife_mesh([0.35, 2.8, 0.75, 1.0], [0.18, 1.4, 0.4, 0.38])),
        knife_red: meshes.add(make_knife_mesh([3.0, 0.35, 0.55, 1.0], [1.6, 0.18, 0.3, 0.42])),
        fireball_red: meshes.add(make_fireball_mesh()),
        orb_blue: meshes.add(make_small_orb_mesh([0.28, 0.58, 3.0, 1.0])),
        orb_red: meshes.add(make_small_orb_mesh([3.0, 0.16, 0.20, 1.0])),
        orb_orange: meshes.add(make_small_orb_mesh([3.0, 1.18, 0.16, 1.0])),
        orb_yellow: meshes.add(make_small_orb_mesh([2.95, 2.65, 0.22, 1.0])),
        orb_green: meshes.add(make_small_orb_mesh([0.26, 2.85, 0.62, 1.0])),
        orb_violet: meshes.add(make_small_orb_mesh([1.75, 0.52, 2.9, 1.0])),
        orb_cyan: meshes.add(make_orb_mesh([0.4, 2.3, 2.9, 1.0])),
        orb_frost: meshes.add(make_orb_frost_mesh()),
        star_gold: meshes.add(make_star_mesh([2.8, 2.1, 0.5, 1.0])),
        star_blue: meshes.add(make_star_mesh([0.32, 0.62, 3.0, 1.0])),
        star_green: meshes.add(make_star_mesh([0.22, 3.0, 0.65, 1.0])),
        star_red: meshes.add(make_star_mesh([3.0, 0.24, 0.30, 1.0])),
        star_cyan: meshes.add(make_star_mesh([0.20, 2.65, 3.0, 1.0])),
        star_violet: meshes.add(make_star_mesh([2.25, 0.38, 3.0, 1.0])),
        butterfly_blue: meshes.add(make_butterfly_mesh([0.32, 0.55, 3.0, 1.0], [0.55, 0.72, 1.65, 0.46])),
        butterfly_purple: meshes.add(make_butterfly_mesh([1.85, 0.42, 2.9, 1.0], [1.15, 0.58, 1.75, 0.46])),
        butterfly_red: meshes.add(make_butterfly_mesh([3.0, 0.28, 0.42, 1.0], [1.65, 0.48, 0.65, 0.48])),
        big_orb_red: meshes.add(make_big_orb_red_mesh()),
        big_orb_violet: meshes.add(make_big_orb_violet_mesh()),
        big_orb_emerald: meshes.add(make_big_orb_emerald_mesh()),
        rice_blue: meshes.add(make_rice_mesh([0.28, 0.56, 3.0, 1.0])),
        rice_white: meshes.add(make_rice_mesh([2.8, 2.35, 1.35, 1.0])),
        rice_red: meshes.add(make_rice_mesh([3.0, 0.22, 0.28, 1.0])),
        rice_cyan: meshes.add(make_rice_mesh([0.22, 2.55, 3.0, 1.0])),
        rice_green: meshes.add(make_rice_mesh([0.32, 2.75, 0.72, 1.0])),
        rice_gold: meshes.add(make_rice_mesh([2.95, 2.45, 0.28, 1.0])),
        bean_red: meshes.add(make_bean_mesh([2.95, 0.22, 0.26, 1.0])),
        phoenix_core: meshes.add(make_phoenix_core_mesh()),
        pellet_red: meshes.add(make_pellet_mesh([2.9, 0.42, 0.62, 1.0])),
        pellet_cyan: meshes.add(make_pellet_mesh([0.55, 2.15, 3.0, 1.0])),
        pill_red: meshes.add(make_pill_mesh([3.0, 0.26, 0.38, 1.0])),
        pill_blue: meshes.add(make_pill_mesh([0.28, 0.55, 3.0, 1.0])),
        scale_blue: meshes.add(make_scale_mesh([0.24, 0.48, 3.0, 1.0])),
        scale_green: meshes.add(make_scale_mesh([0.22, 2.95, 0.58, 1.0])),
        scale_gold: meshes.add(make_scale_mesh([2.95, 2.25, 0.26, 1.0])),
        scale_orange: meshes.add(make_scale_mesh([3.0, 1.32, 0.16, 1.0])),
        scale_magenta: meshes.add(make_scale_mesh([2.95, 0.24, 2.35, 1.0])),
        scale_red: meshes.add(make_scale_mesh([3.0, 0.32, 0.14, 1.0])),
        card_red: meshes.add(make_card_mesh([3.0, 0.22, 0.28, 1.0], [1.45, 0.12, 0.18, 1.0])),
        card_gold: meshes.add(make_card_mesh([2.95, 2.35, 0.35, 1.0], [1.15, 0.72, 0.10, 1.0])),
        card_white: meshes.add(make_card_mesh([2.45, 2.50, 2.65, 1.0], [0.18, 0.18, 0.26, 1.0])),
        card_violet: meshes.add(make_card_mesh([2.35, 0.42, 3.0, 1.0], [0.85, 0.16, 1.45, 1.0])),
        rose_blue: meshes.add(make_rose_mesh(
            [0.24, 0.62, 3.0, 0.96],
            [0.42, 1.35, 3.0, 1.0],
            [1.65, 2.45, 3.1, 1.0],
        )),
        rose_red: meshes.add(make_rose_mesh(
            [3.0, 0.24, 0.12, 0.96],
            [3.0, 1.45, 0.18, 1.0],
            [3.1, 2.85, 0.85, 1.0],
        )),
        white_capsule: meshes.add(make_white_capsule_mesh()),
        laser_magenta: meshes.add(make_laser_mesh([2.8, 0.25, 1.75, 0.92])),
        laser_cyan: meshes.add(make_laser_mesh([0.22, 2.45, 3.0, 0.92])),
        laser_spark: meshes.add(make_spark_laser_mesh()),
        familiar_orb: meshes.add(make_familiar_orb_mesh()),
        alice_doll: meshes.add(make_alice_doll_mesh()),
        patchouli_stone: meshes.add(make_patchouli_stone_mesh()),
        yinyang_orb: meshes.add(make_yinyang_orb_mesh()),
        hakkero_ring: meshes.add(make_hakkero_ring_mesh()),
        ice_sigil: meshes.add(make_ice_sigil_mesh()),
        myon_phantom: meshes.add(make_myon_phantom_mesh()),
        shikigami_seal: meshes.add(make_shikigami_seal_mesh()),
        lunar_seal: meshes.add(make_lunar_seal_mesh()),
        third_eye_orb: meshes.add(make_third_eye_orb_mesh()),
        onbashira_orb: meshes.add(make_onbashira_orb_mesh()),
        taoist_wheel_orb: meshes.add(make_taoist_wheel_orb_mesh()),
        backdoor_orb: meshes.add(make_backdoor_orb_mesh()),
        keystone_orb: meshes.add(make_keystone_orb_mesh()),
        yama_mirror_orb: meshes.add(make_yama_mirror_orb_mesh()),
        oni_chain_orb: meshes.add(make_oni_chain_orb_mesh()),
        haniwa_idol_orb: meshes.add(make_haniwa_idol_orb_mesh()),
        mallet_orb: meshes.add(make_mallet_orb_mesh()),
        market_card_orb: meshes.add(make_market_card_orb_mesh()),
        tengu_leaf_orb: meshes.add(make_tengu_leaf_orb_mesh()),
        hell_moon_orb: meshes.add(make_hell_moon_orb_mesh()),
        amanojaku_arrow_orb: meshes.add(make_amanojaku_arrow_orb_mesh()),
        vengeful_spirit_orb: meshes.add(make_vengeful_spirit_orb_mesh()),
        taiko_drum_orb: meshes.add(make_taiko_drum_orb_mesh()),
        tanuki_leaf_orb: meshes.add(make_tanuki_leaf_orb_mesh()),
        dragon_star_orb: meshes.add(make_dragon_star_orb_mesh()),
        dream_soul_orb: meshes.add(make_dream_soul_orb_mesh()),
        pagoda_orb: meshes.add(make_pagoda_orb_mesh()),
        sunflower_orb: meshes.add(make_sunflower_orb_mesh()),
        kappa_water_orb: meshes.add(make_kappa_water_orb_mesh()),
        sagume_orb: meshes.add(make_sagume_orb_mesh()),
        murasa_anchor_orb: meshes.add(make_murasa_anchor_orb_mesh()),
        futo_plate_orb: meshes.add(make_futo_plate_orb_mesh()),
        saki_wing_orb: meshes.add(make_saki_wing_orb_mesh()),
        yuugi_sake_orb: meshes.add(make_yuugi_sake_orb_mesh()),
        seiga_tao_orb: meshes.add(make_seiga_tao_orb_mesh()),
        momoyo_centipede_orb: meshes.add(make_momoyo_centipede_orb_mesh()),
        letty_crystal_orb: meshes.add(make_letty_crystal_orb_mesh()),
        chen_oni_orb: meshes.add(make_chen_oni_orb_mesh()),
        prismriver_ensemble_orb: meshes.add(make_prismriver_ensemble_orb_mesh()),
        rumia_dusk_orb: meshes.add(make_rumia_dusk_orb_mesh()),
        wriggle_firefly_orb: meshes.add(make_wriggle_firefly_orb_mesh()),
        mystia_song_orb: meshes.add(make_mystia_song_orb_mesh()),
        keine_history_orb: meshes.add(make_keine_history_orb_mesh()),
        aki_maple_orb: meshes.add(make_aki_maple_orb_mesh()),
        hina_misfortune_orb: meshes.add(make_hina_misfortune_orb_mesh()),
        yamame_web_orb: meshes.add(make_yamame_web_orb_mesh()),
        parsee_jealousy_orb: meshes.add(make_parsee_jealousy_orb_mesh()),
        nazrin_pendulum_orb: meshes.add(make_nazrin_pendulum_orb_mesh()),
        kogasa_umbrella_orb: meshes.add(make_kogasa_umbrella_orb_mesh()),
        ichirin_cloud_orb: meshes.add(make_ichirin_cloud_orb_mesh()),
        kyouko_echo_orb: meshes.add(make_kyouko_echo_orb_mesh()),
        yoshika_talisman_orb: meshes.add(make_yoshika_talisman_orb_mesh()),
        tojiko_thunder_orb: meshes.add(make_tojiko_thunder_orb_mesh()),

        player_body: meshes.add(make_player_body_mesh()),
        player_hitbox: meshes.add(make_player_hitbox_mesh()),
        player_focus_ring: meshes.add(make_focus_ring_mesh()),
        player_needle: meshes.add(make_player_shot_mesh(2.6, 12.0, [2.1, 0.45, 0.72, 0.82])),
        player_amulet: meshes.add(make_player_shot_mesh(4.2, 9.0, [0.55, 1.9, 2.4, 0.76])),
        boss_sakuya: meshes.add(make_boss_sakuya_mesh()),
        boss_yuyuko: meshes.add(make_boss_yuyuko_mesh()),
        boss_sanae: meshes.add(make_boss_sanae_mesh()),
        boss_reisen: meshes.add(make_boss_reisen_mesh()),
        boss_utsuho: meshes.add(make_boss_utsuho_mesh()),
        boss_byakuren: meshes.add(make_boss_byakuren_mesh()),
        boss_junko: meshes.add(make_boss_junko_mesh()),
        boss_flandre: meshes.add(make_boss_flandre_mesh()),
        boss_koishi: meshes.add(make_boss_koishi_mesh()),
        boss_mokou: meshes.add(make_boss_mokou_mesh()),
        boss_suwako: meshes.add(make_boss_suwako_mesh()),
        boss_nue: meshes.add(make_boss_nue_mesh()),
        boss_hecatia: meshes.add(make_boss_hecatia_mesh()),
        boss_yukari: meshes.add(make_boss_yukari_mesh()),
        boss_remilia: meshes.add(make_boss_remilia_mesh()),
        boss_kaguya: meshes.add(make_boss_kaguya_mesh()),
        boss_alice: meshes.add(make_boss_alice_mesh()),
        boss_patchouli: meshes.add(make_boss_patchouli_mesh()),
        boss_reimu: meshes.add(make_boss_reimu_mesh()),
        boss_marisa: meshes.add(make_boss_marisa_mesh()),
        boss_cirno: meshes.add(make_boss_cirno_mesh()),
        boss_youmu: meshes.add(make_boss_youmu_mesh()),
        boss_ran: meshes.add(make_boss_ran_mesh()),
        boss_eirin: meshes.add(make_boss_eirin_mesh()),
        boss_satori: meshes.add(make_boss_satori_mesh()),
        boss_kanako: meshes.add(make_boss_kanako_mesh()),
        boss_miko: meshes.add(make_boss_miko_mesh()),
        boss_okina: meshes.add(make_boss_okina_mesh()),
        boss_tenshi: meshes.add(make_boss_tenshi_mesh()),
        boss_eiki: meshes.add(make_boss_eiki_mesh()),
        boss_suika: meshes.add(make_boss_suika_mesh()),
        boss_keiki: meshes.add(make_boss_keiki_mesh()),
        boss_shinmyoumaru: meshes.add(make_boss_shinmyoumaru_mesh()),
        boss_chimata: meshes.add(make_boss_chimata_mesh()),
        boss_aya: meshes.add(make_boss_aya_mesh()),
        boss_clownpiece: meshes.add(make_boss_clownpiece_mesh()),
        boss_seija: meshes.add(make_boss_seija_mesh()),
        boss_orin: meshes.add(make_boss_orin_mesh()),
        boss_raiko: meshes.add(make_boss_raiko_mesh()),
        boss_mamizou: meshes.add(make_boss_mamizou_mesh()),
        boss_meiling: meshes.add(make_boss_meiling_mesh()),
        boss_doremy: meshes.add(make_boss_doremy_mesh()),
        boss_shou: meshes.add(make_boss_shou_mesh()),
        boss_yuuka: meshes.add(make_boss_yuuka_mesh()),
        boss_nitori: meshes.add(make_boss_nitori_mesh()),
        boss_sagume: meshes.add(make_boss_sagume_mesh()),
        boss_murasa: meshes.add(make_boss_murasa_mesh()),
        boss_futo: meshes.add(make_boss_futo_mesh()),
        boss_saki: meshes.add(make_boss_saki_mesh()),
        boss_yuugi: meshes.add(make_boss_yuugi_mesh()),
        boss_seiga: meshes.add(make_boss_seiga_mesh()),
        boss_momoyo: meshes.add(make_boss_momoyo_mesh()),
        boss_letty: meshes.add(make_boss_letty_mesh()),
        boss_chen: meshes.add(make_boss_chen_mesh()),
        boss_prismriver: meshes.add(make_boss_prismriver_mesh()),
        boss_rumia: meshes.add(make_boss_rumia_mesh()),
        boss_wriggle: meshes.add(make_boss_wriggle_mesh()),
        boss_mystia: meshes.add(make_boss_mystia_mesh()),
        boss_keine: meshes.add(make_boss_keine_mesh()),
        boss_aki: meshes.add(make_boss_aki_mesh()),
        boss_hina: meshes.add(make_boss_hina_mesh()),
        boss_yamame: meshes.add(make_boss_yamame_mesh()),
        boss_parsee: meshes.add(make_boss_parsee_mesh()),
        boss_nazrin: meshes.add(make_boss_nazrin_mesh()),
        boss_kogasa: meshes.add(make_boss_kogasa_mesh()),
        boss_ichirin: meshes.add(make_boss_ichirin_mesh()),
        boss_kyouko: meshes.add(make_boss_kyouko_mesh()),
        boss_yoshika: meshes.add(make_boss_yoshika_mesh()),
        boss_tojiko: meshes.add(make_boss_tojiko_mesh()),
        boss_hexagram: meshes.add(make_hexagram_mesh()),
        boss_vortex_violet: meshes.add(make_vortex_violet_mesh()),
        solar_core: meshes.add(make_solar_core_mesh()),
        boss_hp_ring_unit: meshes.add(Annulus::new(38.0, 41.5)),

        clockface: meshes.add(make_clockface_mesh()),
        lunatic_moon: meshes.add(make_lunatic_moon_mesh()),
        radiation_trefoil: meshes.add(make_radiation_trefoil_mesh()),
        clock_hand_hour: meshes.add(make_clock_hand(122.0, 5.2, [0.06, 0.03, 0.05, 0.88])),
        clock_hand_min: meshes.add(make_clock_hand(185.0, 3.4, [0.09, 0.04, 0.06, 0.90])),
        shockwave_ring: meshes.add({
            let mut b = MeshBuilder::new();
            b.push_ring(0.92, 1.0, 48, [2.2, 1.85, 2.4, 0.85]);
            b.build()
        }),
        particle_dot: meshes.add({
            let mut b = MeshBuilder::new();
            b.push_disc(0.0, 0.0, 3.2, 10, [2.4, 2.2, 2.6, 1.0], [1.2, 0.8, 1.4, 0.0]);
            b.build()
        }),
        fullscreen_quad: meshes.add(Rectangle::new(500.0, 660.0)),
    };
    commands.insert_resource(assets);
}
