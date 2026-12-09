use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::render::camera::ScalingMode;
use bevy::render::render_asset::RenderAssetUsages;
use lantern_core::{BattleAction, BattleOutcome, BattleState, KindredInstance, NPCS};

use crate::shaders::{LanternUniforms, LanternWorldMaterial};

const TILE_SIZE: f32 = 64.0;
const MAP_COLS: usize = 18;
const MAP_ROWS: usize = 10;
const WORLD_W: f32 = MAP_COLS as f32 * TILE_SIZE; // 1152.0
const WORLD_H: f32 = MAP_ROWS as f32 * TILE_SIZE; // 640.0
const HALF_W: f32 = WORLD_W * 0.5; // 576.0
const HALF_H: f32 = WORLD_H * 0.5; // 320.0
const BEACON_POS: Vec2 = Vec2::new(0.0, 24.0);
const PLAYER_SPAWN: Vec2 = Vec2::new(-8.0, -56.0);

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameScreen {
    #[default]
    Title,
    Overworld,
    Battle,
}

#[derive(Clone, Copy, Debug)]
pub struct Aabb2 {
    pub min_x: f32,
    pub max_x: f32,
    pub min_y: f32,
    pub max_y: f32,
}

impl Aabb2 {
    pub const fn from_center(cx: f32, cy: f32, half_w: f32, half_h: f32) -> Self {
        Self {
            min_x: cx - half_w,
            max_x: cx + half_w,
            min_y: cy - half_h,
            max_y: cy + half_h,
        }
    }

    pub fn contains_circle(&self, p: Vec2, r: f32) -> bool {
        p.x + r > self.min_x
            && p.x - r < self.max_x
            && p.y + r > self.min_y
            && p.y - r < self.max_y
    }
}

#[derive(Resource, Default)]
pub struct WorldColliders {
    pub solids: Vec<Aabb2>,
    pub wild_zones: Vec<Aabb2>,
}

#[derive(Resource)]
pub struct StudioAssets {
    pub flat_normal: Handle<Image>,
    pub black_emissive: Handle<Image>,
    // Modular seamless ground tiles
    pub tile_grass: Handle<Image>,
    pub tile_cobble: Handle<Image>,
    pub tile_dirt: Handle<Image>,
    pub tile_water: Handle<Image>,
    // Separate modular environment props
    pub prop_cottage: Handle<Image>,
    pub prop_cottage_emissive: Handle<Image>,
    pub prop_oak_tree: Handle<Image>,
    pub prop_pine_tree: Handle<Image>,
    pub prop_bridge: Handle<Image>,
    pub prop_bench: Handle<Image>,
    pub prop_boulder: Handle<Image>,
    pub prop_fence: Handle<Image>,
    pub shadow_oval: Handle<Image>,
    // Multi-frame animated sprite sheets
    pub anim_brazier: Handle<Image>,
    pub anim_brazier_emissive: Handle<Image>,
    pub anim_reeds: Handle<Image>,
    pub anim_lamppost: Handle<Image>,
    pub anim_lamppost_emissive: Handle<Image>,
    pub anim_wisp: Handle<Image>,
    pub anim_rowan: Handle<Image>,
    pub anim_rowan_emissive: Handle<Image>,
    // Characters, Kindreds & Battle Arena
    pub arena_albedo: Handle<Image>,
    pub arena_normal: Handle<Image>,
    pub arena_emissive: Handle<Image>,
    pub chars_albedo: Handle<Image>,
    pub chars_normal: Handle<Image>,
    pub chars_emissive: Handle<Image>,
    pub kindreds_albedo: Handle<Image>,
    pub kindreds_normal: Handle<Image>,
    pub kindreds_emissive: Handle<Image>,
    pub portraits: [Handle<Image>; 6],
    // Retro stone-and-brass controller icons
    pub btn_up: Handle<Image>,
    pub btn_down: Handle<Image>,
    pub btn_left: Handle<Image>,
    pub btn_right: Handle<Image>,
    pub btn_lantern: Handle<Image>,
    pub btn_action: Handle<Image>,
}

#[derive(Clone, Copy)]
pub struct WorldNpcDef {
    pub id: usize, // 1=Tamsin, 2=Maren, 3=Bram
    pub core_npc_idx: usize,
    pub pos: Vec2,
    pub flip_x: bool,
}

const WORLD_NPCS: [WorldNpcDef; 3] = [
    WorldNpcDef {
        id: 1,
        core_npc_idx: 0, // Master Tamsin outside Lanternwright Cottage
        pos: Vec2::new(-188.0, 26.0),
        flip_x: false,
    },
    WorldNpcDef {
        id: 2,
        core_npc_idx: 1, // Rival Maren on the eastern cobblestone approach
        pos: Vec2::new(112.0, 48.0),
        flip_x: true,
    },
    WorldNpcDef {
        id: 3,
        core_npc_idx: 2, // Keeper Bram near the southern road & bridge
        pos: Vec2::new(-64.0, -160.0),
        flip_x: false,
    },
];

#[derive(Resource)]
pub struct GameData {
    pub party: Vec<KindredInstance>,
    pub lead_idx: usize,
    pub wicks: u8,
    pub player_pos: Vec2,
    pub facing_left: bool,
    pub is_moving: bool,
    pub walk_cycle: f32,
    pub lantern_pulse: f32,
    pub step_dist: f32,
    pub rng_counter: u32,
    pub active_dialogue: Option<(String, String, bool)>,
    pub battle: Option<BattleState>,
    pub enemy_flash: f32,
    pub player_flash: f32,
    pub bind_swirl: f32,
}

impl Default for GameData {
    fn default() -> Self {
        Self {
            party: vec![KindredInstance::new(0, 5)],
            lead_idx: 0,
            wicks: 6,
            player_pos: PLAYER_SPAWN,
            facing_left: false,
            is_moving: false,
            walk_cycle: 0.0,
            lantern_pulse: 0.0,
            step_dist: 0.0,
            rng_counter: 1337,
            active_dialogue: None,
            battle: None,
            enemy_flash: 0.0,
            player_flash: 0.0,
            bind_swirl: 0.0,
        }
    }
}

impl GameData {
    pub fn lead(&self) -> &KindredInstance {
        &self.party[self.lead_idx.min(self.party.len().saturating_sub(1))]
    }
}

#[derive(Resource, Default)]
pub struct TouchInputState {
    pub move_vec: Vec2,
    pub interact_pressed: bool,
    pub lantern_pressed: bool,
}

#[derive(Component)]
pub struct OverworldRoot;

#[derive(Component)]
pub struct PlayerSprite;

#[derive(Component)]
pub struct PlayerShadow;

#[derive(Component)]
pub struct AnimatedStrip {
    pub frames: usize,
    pub fps: f32,
    pub phase: f32,
}

#[derive(Component)]
pub struct NpcIdleAnim {
    pub base_y: f32,
    pub phase: f32,
}

#[derive(Component)]
pub struct WispParticle {
    pub base: Vec2,
    pub phase: f32,
    pub speed: f32,
}

#[derive(Component)]
pub struct TitleUiRoot;

#[derive(Component)]
pub struct StarterButton(pub usize);

#[derive(Component)]
pub struct OverworldUiRoot;

#[derive(Component)]
pub struct HudPortraitImg;

#[derive(Component)]
pub struct HudNameText;

#[derive(Component)]
pub struct HudHpFill;

#[derive(Component)]
pub struct HudWickFill;

#[derive(Component)]
pub struct HudWicksBadgeText;

#[derive(Component)]
pub struct DialogueBoxRoot;

#[derive(Component)]
pub struct DialogueSpeakerText;

#[derive(Component)]
pub struct DialogueBodyText;

#[derive(Component, Clone, Copy)]
pub enum VirtualPadButton {
    Up,
    Down,
    Left,
    Right,
    ActionA,
    LanternL,
}

#[derive(Component)]
pub struct BattleRoot;

#[derive(Component)]
pub struct BattlePlayerSprite;

#[derive(Component)]
pub struct BattleEnemySprite;

#[derive(Component)]
pub struct BattleEnemyHudText;

#[derive(Component)]
pub struct BattlePlayerHudText;

#[derive(Component)]
pub struct BattleLogText;

#[derive(Component, Clone, Copy)]
pub enum BattleButtonKind {
    Signature,
    Basic,
    Bind,
    FocusOrExit,
}

#[derive(Component)]
pub struct BattleButtonLabel(pub BattleButtonKind);

fn load_embedded_png(images: &mut Assets<Image>, bytes: &[u8]) -> Handle<Image> {
    let img = Image::from_buffer(
        bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::nearest(),
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    )
    .expect("embedded studio PNG must decode");
    images.add(img)
}

impl FromWorld for StudioAssets {
    fn from_world(world: &mut World) -> Self {
        let mut images = world.resource_mut::<Assets<Image>>();
        Self {
            flat_normal: load_embedded_png(&mut images, include_bytes!("../../../assets/flat_normal.png")),
            black_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/black_emissive.png")),
            tile_grass: load_embedded_png(&mut images, include_bytes!("../../../assets/tile_grass.png")),
            tile_cobble: load_embedded_png(&mut images, include_bytes!("../../../assets/tile_cobble.png")),
            tile_dirt: load_embedded_png(&mut images, include_bytes!("../../../assets/tile_dirt.png")),
            tile_water: load_embedded_png(&mut images, include_bytes!("../../../assets/tile_water.png")),
            prop_cottage: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_cottage.png")),
            prop_cottage_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_cottage_emissive.png")),
            prop_oak_tree: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_oak_tree.png")),
            prop_pine_tree: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_pine_tree.png")),
            prop_bridge: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_bridge.png")),
            prop_bench: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_bench.png")),
            prop_boulder: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_boulder.png")),
            prop_fence: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_fence.png")),
            shadow_oval: load_embedded_png(&mut images, include_bytes!("../../../assets/shadow_oval.png")),
            anim_brazier: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_brazier.png")),
            anim_brazier_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_brazier_emissive.png")),
            anim_reeds: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_reeds.png")),
            anim_lamppost: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_lamppost.png")),
            anim_lamppost_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_lamppost_emissive.png")),
            anim_wisp: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_wisp.png")),
            anim_rowan: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_rowan.png")),
            anim_rowan_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_rowan_emissive.png")),
            arena_albedo: load_embedded_png(&mut images, include_bytes!("../../../assets/battle_arena.png")),
            arena_normal: load_embedded_png(&mut images, include_bytes!("../../../assets/battle_arena_normal.png")),
            arena_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/battle_arena_emissive.png")),
            chars_albedo: load_embedded_png(&mut images, include_bytes!("../../../assets/characters_sheet.png")),
            chars_normal: load_embedded_png(&mut images, include_bytes!("../../../assets/characters_sheet_normal.png")),
            chars_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/characters_sheet_emissive.png")),
            kindreds_albedo: load_embedded_png(&mut images, include_bytes!("../../../assets/kindreds_sheet.png")),
            kindreds_normal: load_embedded_png(&mut images, include_bytes!("../../../assets/kindreds_sheet_normal.png")),
            kindreds_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/kindreds_sheet_emissive.png")),
            portraits: [
                load_embedded_png(&mut images, include_bytes!("../../../assets/portrait_0.png")),
                load_embedded_png(&mut images, include_bytes!("../../../assets/portrait_1.png")),
                load_embedded_png(&mut images, include_bytes!("../../../assets/portrait_2.png")),
                load_embedded_png(&mut images, include_bytes!("../../../assets/portrait_3.png")),
                load_embedded_png(&mut images, include_bytes!("../../../assets/portrait_4.png")),
                load_embedded_png(&mut images, include_bytes!("../../../assets/portrait_5.png")),
            ],
            btn_up: load_embedded_png(&mut images, include_bytes!("../../../assets/btn_up.png")),
            btn_down: load_embedded_png(&mut images, include_bytes!("../../../assets/btn_down.png")),
            btn_left: load_embedded_png(&mut images, include_bytes!("../../../assets/btn_left.png")),
            btn_right: load_embedded_png(&mut images, include_bytes!("../../../assets/btn_right.png")),
            btn_lantern: load_embedded_png(&mut images, include_bytes!("../../../assets/btn_lantern.png")),
            btn_action: load_embedded_png(&mut images, include_bytes!("../../../assets/btn_action.png")),
        }
    }
}

fn char_uv_rect(char_id: usize) -> Vec4 {
    Vec4::new((char_id % 4) as f32 / 4.0, 0.0, 0.25, 1.0)
}

fn strip_uv_rect(frame: usize, total_frames: usize) -> Vec4 {
    let w = 1.0 / (total_frames.max(1) as f32);
    Vec4::new((frame % total_frames.max(1)) as f32 * w, 0.0, w, 1.0)
}

fn kindred_uv_rect(species_id: usize) -> Vec4 {
    let col = (species_id % 3) as f32;
    let row = ((species_id / 3) % 2) as f32;
    Vec4::new(col / 3.0, row / 2.0, 1.0 / 3.0, 0.5)
}

fn y_sort_z(foot_y: f32) -> f32 {
    10.0 + (HALF_H - foot_y) * 0.01
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TileKind {
    Grass,
    Cobble,
    Dirt,
    Water,
}

fn tile_kind_at(col: usize, row: usize) -> TileKind {
    // Moonlit Fen Pond in lower-right (cols 11..=15, rows 1..=3 -> x: 128..448, y: -256..-64)
    if (11..=15).contains(&col) && (1..=3).contains(&row) {
        return TileKind::Water;
    }
    // Central Cobblestone Square around Oakhaven Beacon
    if (7..=10).contains(&col) && (4..=6).contains(&row) {
        return TileKind::Cobble;
    }
    // West Cobblestone Lane to Master Tamsin's Cottage
    if (4..=6).contains(&col) && row == 5 {
        return TileKind::Cobble;
    }
    // North Trail
    if (8..=9).contains(&col) && row >= 7 {
        return TileKind::Cobble;
    }
    // South Road past Keeper Bram & east approach to the Wooden Footbridge
    if (7..=8).contains(&col) && (1..=3).contains(&row) {
        return TileKind::Cobble;
    }
    if (9..=10).contains(&col) && row == 2 {
        return TileKind::Cobble;
    }
    // Cozy dirt approaches & eastern shore clearing beyond the bridge
    if col == 16 && (2..=6).contains(&row) {
        return TileKind::Dirt;
    }
    if (3..=6).contains(&col) && row == 4 {
        return TileKind::Dirt;
    }
    TileKind::Grass
}

fn build_world_colliders() -> WorldColliders {
    let mut c = WorldColliders::default();

    // 1. Lanternwright Cottage (foot at (-270, 82), size 196x196) — tight base foundation collider
    // Rowan can walk cleanly behind the thatched roof (y > 142) and cannot clip walls!
    c.solids.push(Aabb2::from_center(-270.0, 112.0, 74.0, 34.0));

    // 2. Central Oakhaven Beacon Brazier (foot at (0, 24), size 78x78) — tight stone pedestal collider
    c.solids.push(Aabb2::from_center(BEACON_POS.x, BEACON_POS.y + 8.0, 22.0, 16.0));

    // 3. Ancient Oak Trees — tight trunk-root colliders (walkable behind leafy canopies!)
    for &(tx, ty) in OAK_TREES {
        c.solids.push(Aabb2::from_center(tx, ty + 8.0, 22.0, 13.0));
    }

    // 4. Twilight Pine Trees — tight trunk colliders
    for &(tx, ty) in PINE_TREES {
        c.solids.push(Aabb2::from_center(tx, ty + 8.0, 15.0, 11.0));
    }

    // 5. Animated Lampposts — tight post base colliders
    for &(lx, ly) in LAMPPOSTS {
        c.solids.push(Aabb2::from_center(lx, ly + 4.0, 8.0, 8.0));
    }

    // 6. Benches, Boulders & Fences — tight base colliders
    for &(bx, by) in BENCHES {
        c.solids.push(Aabb2::from_center(bx, by + 6.0, 24.0, 10.0));
    }
    for &(rx, ry) in BOULDERS {
        c.solids.push(Aabb2::from_center(rx, ry + 6.0, 18.0, 12.0));
    }
    for &(fx, fy) in FENCES {
        c.solids.push(Aabb2::from_center(fx, fy + 6.0, 34.0, 9.0));
    }

    // 7. NPCs — soft body colliders so Rowan stands beside them cleanly instead of overlapping
    for npc in WORLD_NPCS.iter() {
        c.solids.push(Aabb2::from_center(npc.pos.x, npc.pos.y, 14.0, 10.0));
    }

    // 8. Wild Spirit Reed Marsh encounter zones (NE fen & SW marsh)
    c.wild_zones.push(Aabb2::from_center(310.0, 135.0, 130.0, 75.0));
    c.wild_zones.push(Aabb2::from_center(-315.0, -140.0, 125.0, 75.0));

    c
}

const OAK_TREES: &[(f32, f32)] = &[
    (-460.0, 175.0),
    (-110.0, 215.0),
    (150.0, 215.0),
    (430.0, 195.0),
    (-475.0, -25.0),
    (-455.0, -225.0),
    (475.0, 30.0),
    (480.0, -210.0),
    (-175.0, -245.0),
    (45.0, -250.0),
];

const PINE_TREES: &[(f32, f32)] = &[
    (-370.0, 225.0),
    (-220.0, 235.0),
    (285.0, 225.0),
    (495.0, 120.0),
    (-500.0, 80.0),
    (-495.0, -135.0),
    (-310.0, -250.0),
    (495.0, -85.0),
];

const LAMPPOSTS: &[(f32, f32)] = &[
    (-125.0, 92.0),
    (96.0, 112.0),
    (-118.0, -118.0),
    (92.0, -122.0),
    (458.0, -122.0),
];

const BENCHES: &[(f32, f32)] = &[
    (-385.0, 24.0),
    (138.0, -18.0),
    (-185.0, -185.0),
];

const BOULDERS: &[(f32, f32)] = &[
    (-160.0, 155.0),
    (210.0, 185.0),
    (-385.0, -85.0),
    (102.0, -225.0),
];

const FENCES: &[(f32, f32)] = &[
    (-395.0, 108.0),
    (-160.0, 118.0),
];

const REED_CLUMPS: &[(f32, f32)] = &[
    // Northeastern wild marsh
    (225.0, 145.0),
    (285.0, 165.0),
    (345.0, 150.0),
    (395.0, 125.0),
    (255.0, 95.0),
    (320.0, 95.0),
    (380.0, 75.0),
    // Southwestern wild marsh
    (-245.0, -110.0),
    (-310.0, -125.0),
    (-375.0, -145.0),
    (-270.0, -175.0),
    (-340.0, -185.0),
    (-405.0, -195.0),
];

// Wooden footbridge spanning the Moonlit Pond horizontally (y ~ -160, x: 120..456 via twin span)
const BRIDGE_CENTER_A: Vec2 = Vec2::new(210.0, -160.0);
const BRIDGE_CENTER_B: Vec2 = Vec2::new(366.0, -160.0);

fn is_on_bridge(p: Vec2) -> bool {
    p.x >= 116.0 && p.x <= 462.0 && p.y >= -184.0 && p.y <= -136.0
}

fn is_in_pond_water(p: Vec2) -> bool {
    // Matches TileKind::Water: cols 11..=15 -> x: [128, 448], rows 1..=3 -> y: [-256, -64]
    let r = 10.0;
    p.x + r > 128.0 && p.x - r < 448.0 && p.y + r > -256.0 && p.y - r < -64.0
}

fn is_blocked_world_pos(p: Vec2, colliders: &WorldColliders) -> bool {
    // Outer clearing perimeter
    if p.x < -520.0 || p.x > 520.0 || p.y < -275.0 || p.y > 265.0 {
        return true;
    }
    // Pond water blocks walking EXCEPT across the wooden footbridge deck
    if is_in_pond_water(p) && !is_on_bridge(p) {
        return true;
    }
    // Exact per-prop colliders
    let foot_r = 11.0;
    for box2 in &colliders.solids {
        if box2.contains_circle(p, foot_r) {
            return true;
        }
    }
    false
}

fn is_wild_marsh_zone(p: Vec2, colliders: &WorldColliders) -> bool {
    colliders.wild_zones.iter().any(|z| z.contains_circle(p, 4.0))
}

pub struct LanternGamePlugin;

impl Plugin for LanternGamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameScreen>()
            .init_resource::<StudioAssets>()
            .init_resource::<GameData>()
            .init_resource::<TouchInputState>()
            .insert_resource(build_world_colliders())
            .add_systems(Startup, setup_world_and_assets)
            .add_systems(OnEnter(GameScreen::Title), spawn_title_ui)
            .add_systems(OnExit(GameScreen::Title), despawn_entities::<TitleUiRoot>)
            .add_systems(Update, handle_title_buttons.run_if(in_state(GameScreen::Title)))
            .add_systems(OnEnter(GameScreen::Overworld), spawn_overworld_ui)
            .add_systems(
                OnExit(GameScreen::Overworld),
                despawn_entities::<OverworldUiRoot>,
            )
            .add_systems(
                Update,
                (
                    read_virtual_and_keyboard_input,
                    update_overworld_movement_and_events,
                    update_overworld_hud,
                )
                    .chain()
                    .run_if(in_state(GameScreen::Overworld)),
            )
            .add_systems(OnEnter(GameScreen::Battle), spawn_battle_scene)
            .add_systems(OnExit(GameScreen::Battle), despawn_entities::<BattleRoot>)
            .add_systems(
                Update,
                (handle_battle_buttons, animate_battle_sprites)
                    .run_if(in_state(GameScreen::Battle)),
            )
            .add_systems(
                Update,
                (
                    update_world_shaders_and_animations,
                    animate_sprite_strips,
                    animate_npcs_and_wisps,
                ),
            );
    }
}

fn despawn_entities<T: Component>(mut commands: Commands, q: Query<Entity, With<T>>) {
    for e in &q {
        commands.entity(e).despawn_recursive();
    }
}

fn make_world_mat(
    materials: &mut Assets<LanternWorldMaterial>,
    albedo: Handle<Image>,
    normal: Handle<Image>,
    emissive: Handle<Image>,
    uv_rect: Vec4,
    flags_fx: Vec4,
) -> Handle<LanternWorldMaterial> {
    materials.add(LanternWorldMaterial {
        params: LanternUniforms {
            lantern_pos_radius: Vec4::new(PLAYER_SPAWN.x, PLAYER_SPAWN.y, 220.0, 0.0),
            lantern_color_ambient: Vec4::new(1.0, 0.76, 0.38, 1.15),
            beacon_pos_time: Vec4::new(BEACON_POS.x, BEACON_POS.y, 0.0, 0.0),
            uv_rect,
            flags_fx,
        },
        albedo,
        normal,
        emissive,
    })
}

fn setup_world_and_assets(
    mut commands: Commands,
    assets: Res<StudioAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<LanternWorldMaterial>>,
) {
    // Crisp 16:9 / 20:9 virtual viewport
    let mut proj = OrthographicProjection::default_2d();
    proj.scaling_mode = ScalingMode::FixedVertical {
        viewport_height: 360.0,
    };
    commands.spawn((
        Camera2d,
        proj,
        Transform::from_xyz(PLAYER_SPAWN.x, PLAYER_SPAWN.y, 100.0),
    ));

    // ── 1. MODULAR SEAMLESS GROUND TILE LAYER (18x10 = 1152x640) ─────────────
    let tile_mesh = meshes.add(Rectangle::new(TILE_SIZE + 0.5, TILE_SIZE + 0.5));
    let grass_mat = make_world_mat(
        &mut materials,
        assets.tile_grass.clone(),
        assets.flat_normal.clone(),
        assets.black_emissive.clone(),
        Vec4::new(0.0, 0.0, 1.0, 1.0),
        Vec4::ZERO,
    );
    let cobble_mat = make_world_mat(
        &mut materials,
        assets.tile_cobble.clone(),
        assets.flat_normal.clone(),
        assets.black_emissive.clone(),
        Vec4::new(0.0, 0.0, 1.0, 1.0),
        Vec4::ZERO,
    );
    let dirt_mat = make_world_mat(
        &mut materials,
        assets.tile_dirt.clone(),
        assets.flat_normal.clone(),
        assets.black_emissive.clone(),
        Vec4::new(0.0, 0.0, 1.0, 1.0),
        Vec4::ZERO,
    );
    let water_mat = make_world_mat(
        &mut materials,
        assets.tile_water.clone(),
        assets.flat_normal.clone(),
        assets.black_emissive.clone(),
        Vec4::new(0.0, 0.0, 1.0, 1.0),
        Vec4::new(1.0, 0.0, 0.0, 0.0), // WGSL animated water ripples & shimmer!
    );

    for row in 0..MAP_ROWS {
        for col in 0..MAP_COLS {
            let cx = -HALF_W + (col as f32 + 0.5) * TILE_SIZE;
            let cy = -HALF_H + (row as f32 + 0.5) * TILE_SIZE;
            let mat = match tile_kind_at(col, row) {
                TileKind::Grass => grass_mat.clone(),
                TileKind::Cobble => cobble_mat.clone(),
                TileKind::Dirt => dirt_mat.clone(),
                TileKind::Water => water_mat.clone(),
            };
            commands.spawn((
                OverworldRoot,
                Mesh2d(tile_mesh.clone()),
                MeshMaterial2d(mat),
                Transform::from_xyz(cx, cy, 0.0),
            ));
        }
    }

    // ── 2. WOODEN FOOTBRIDGE SPANNING THE MOONLIT POND (Walkable Deck) ───────
    let bridge_mesh = meshes.add(Rectangle::new(172.0, 96.0));
    let bridge_mat = make_world_mat(
        &mut materials,
        assets.prop_bridge.clone(),
        assets.flat_normal.clone(),
        assets.black_emissive.clone(),
        Vec4::new(0.0, 0.0, 1.0, 1.0),
        Vec4::ZERO,
    );
    for bpos in [BRIDGE_CENTER_A, BRIDGE_CENTER_B] {
        commands.spawn((
            OverworldRoot,
            Mesh2d(bridge_mesh.clone()),
            MeshMaterial2d(bridge_mat.clone()),
            Transform::from_xyz(bpos.x, bpos.y, 1.5),
        ));
    }

    // ── 3. SEPARATE MODULAR Y-SORTED PROPS (EXACT COLLIDERS) ─────────────────
    // Lanternwright Cottage (foot at y=82, height 196 -> center y = 82 + 98 = 180)
    let cottage_mesh = meshes.add(Rectangle::new(196.0, 196.0));
    let cottage_mat = make_world_mat(
        &mut materials,
        assets.prop_cottage.clone(),
        assets.flat_normal.clone(),
        assets.prop_cottage_emissive.clone(),
        Vec4::new(0.0, 0.0, 1.0, 1.0),
        Vec4::ZERO,
    );
    commands.spawn((
        OverworldRoot,
        Mesh2d(cottage_mesh),
        MeshMaterial2d(cottage_mat),
        Transform::from_xyz(-270.0, 178.0, y_sort_z(82.0)),
    ));

    // Central Stone Beacon Brazier (4-frame animated flame + glowing emissive!)
    let brazier_mesh = meshes.add(Rectangle::new(78.0, 78.0));
    let brazier_mat = make_world_mat(
        &mut materials,
        assets.anim_brazier.clone(),
        assets.flat_normal.clone(),
        assets.anim_brazier_emissive.clone(),
        strip_uv_rect(0, 4),
        Vec4::ZERO,
    );
    commands.spawn((
        OverworldRoot,
        AnimatedStrip {
            frames: 4,
            fps: 7.5,
            phase: 0.0,
        },
        Mesh2d(brazier_mesh),
        MeshMaterial2d(brazier_mat),
        Transform::from_xyz(BEACON_POS.x, BEACON_POS.y + 34.0, y_sort_z(BEACON_POS.y)),
    ));

    // Ancient Oak Trees (separate entities with WGSL canopy wind sway!)
    let oak_mesh = meshes.add(Rectangle::new(152.0, 152.0));
    let oak_mat = make_world_mat(
        &mut materials,
        assets.prop_oak_tree.clone(),
        assets.flat_normal.clone(),
        assets.black_emissive.clone(),
        Vec4::new(0.0, 0.0, 1.0, 1.0),
        Vec4::new(0.0, 1.0, 0.0, 0.0), // wind sway enabled
    );
    for &(tx, ty) in OAK_TREES {
        commands.spawn((
            OverworldRoot,
            Mesh2d(oak_mesh.clone()),
            MeshMaterial2d(oak_mat.clone()),
            Transform::from_xyz(tx, ty + 70.0, y_sort_z(ty)),
        ));
    }

    // Twilight Pine Trees (separate entities with WGSL canopy wind sway!)
    let pine_mesh = meshes.add(Rectangle::new(110.0, 152.0));
    let pine_mat = make_world_mat(
        &mut materials,
        assets.prop_pine_tree.clone(),
        assets.flat_normal.clone(),
        assets.black_emissive.clone(),
        Vec4::new(0.0, 0.0, 1.0, 1.0),
        Vec4::new(0.0, 1.0, 0.0, 0.0),
    );
    for &(tx, ty) in PINE_TREES {
        commands.spawn((
            OverworldRoot,
            Mesh2d(pine_mesh.clone()),
            MeshMaterial2d(pine_mat.clone()),
            Transform::from_xyz(tx, ty + 70.0, y_sort_z(ty)),
        ));
    }

    // Animated Iron & Brass Lampposts (2-frame warm lantern flicker)
    let lamp_mesh = meshes.add(Rectangle::new(66.0, 82.0));
    for (idx, &(lx, ly)) in LAMPPOSTS.iter().enumerate() {
        let lamp_mat = make_world_mat(
            &mut materials,
            assets.anim_lamppost.clone(),
            assets.flat_normal.clone(),
            assets.anim_lamppost_emissive.clone(),
            strip_uv_rect(0, 2),
            Vec4::ZERO,
        );
        commands.spawn((
            OverworldRoot,
            AnimatedStrip {
                frames: 2,
                fps: 2.6,
                phase: idx as f32 * 0.6,
            },
            Mesh2d(lamp_mesh.clone()),
            MeshMaterial2d(lamp_mat),
            Transform::from_xyz(lx, ly + 38.0, y_sort_z(ly)),
        ));
    }

    // Benches, Boulders & Fences
    let bench_mesh = meshes.add(Rectangle::new(64.0, 44.0));
    let bench_mat = make_world_mat(
        &mut materials,
        assets.prop_bench.clone(),
        assets.flat_normal.clone(),
        assets.black_emissive.clone(),
        Vec4::new(0.0, 0.0, 1.0, 1.0),
        Vec4::ZERO,
    );
    for &(bx, by) in BENCHES {
        commands.spawn((
            OverworldRoot,
            Mesh2d(bench_mesh.clone()),
            MeshMaterial2d(bench_mat.clone()),
            Transform::from_xyz(bx, by + 18.0, y_sort_z(by)),
        ));
    }

    let boulder_mesh = meshes.add(Rectangle::new(50.0, 42.0));
    let boulder_mat = make_world_mat(
        &mut materials,
        assets.prop_boulder.clone(),
        assets.flat_normal.clone(),
        assets.black_emissive.clone(),
        Vec4::new(0.0, 0.0, 1.0, 1.0),
        Vec4::ZERO,
    );
    for &(rx, ry) in BOULDERS {
        commands.spawn((
            OverworldRoot,
            Mesh2d(boulder_mesh.clone()),
            MeshMaterial2d(boulder_mat.clone()),
            Transform::from_xyz(rx, ry + 16.0, y_sort_z(ry)),
        ));
    }

    let fence_mesh = meshes.add(Rectangle::new(82.0, 42.0));
    let fence_mat = make_world_mat(
        &mut materials,
        assets.prop_fence.clone(),
        assets.flat_normal.clone(),
        assets.black_emissive.clone(),
        Vec4::new(0.0, 0.0, 1.0, 1.0),
        Vec4::ZERO,
    );
    for &(fx, fy) in FENCES {
        commands.spawn((
            OverworldRoot,
            Mesh2d(fence_mesh.clone()),
            MeshMaterial2d(fence_mat.clone()),
            Transform::from_xyz(fx, fy + 16.0, y_sort_z(fy)),
        ));
    }

    // Animated Swaying Marsh Cattail Reeds (4-frame wind wave, walkable wild encounter zones!)
    let reed_mesh = meshes.add(Rectangle::new(66.0, 66.0));
    for (idx, &(rx, ry)) in REED_CLUMPS.iter().enumerate() {
        let reed_mat = make_world_mat(
            &mut materials,
            assets.anim_reeds.clone(),
            assets.flat_normal.clone(),
            assets.black_emissive.clone(),
            strip_uv_rect(idx % 4, 4),
            Vec4::ZERO,
        );
        commands.spawn((
            OverworldRoot,
            AnimatedStrip {
                frames: 4,
                fps: 3.4,
                phase: idx as f32 * 0.45,
            },
            Mesh2d(reed_mesh.clone()),
            MeshMaterial2d(reed_mat),
            Transform::from_xyz(rx, ry + 26.0, y_sort_z(ry)),
        ));
    }

    // ── 4. NPCS WITH SOFT OVAL SHADOWS & IDLE BREATHING ANIMATION ────────────
    let char_mesh = meshes.add(Rectangle::new(54.0, 68.0));
    for (idx, npc) in WORLD_NPCS.iter().enumerate() {
        let mat = make_world_mat(
            &mut materials,
            assets.chars_albedo.clone(),
            assets.chars_normal.clone(),
            assets.chars_emissive.clone(),
            char_uv_rect(npc.id),
            Vec4::ZERO,
        );
        commands.spawn((
            OverworldRoot,
            Sprite {
                image: assets.shadow_oval.clone(),
                custom_size: Some(Vec2::new(34.0, 14.0)),
                ..default()
            },
            Transform::from_xyz(npc.pos.x, npc.pos.y - 2.0, 2.0),
        ));
        commands.spawn((
            OverworldRoot,
            NpcIdleAnim {
                base_y: npc.pos.y + 28.0,
                phase: idx as f32 * 1.4,
            },
            Mesh2d(char_mesh.clone()),
            MeshMaterial2d(mat),
            Transform::from_xyz(npc.pos.x, npc.pos.y + 28.0, y_sort_z(npc.pos.y))
                .with_scale(Vec3::new(if npc.flip_x { -1.0 } else { 1.0 }, 1.0, 1.0)),
        ));
    }

    // ── 5. ROWAN (PROTAGONIST) WITH 4-FRAME WALK CYCLE & SOFT OVAL SHADOW ────
    commands.spawn((
        OverworldRoot,
        PlayerShadow,
        Sprite {
            image: assets.shadow_oval.clone(),
            custom_size: Some(Vec2::new(36.0, 15.0)),
            ..default()
        },
        Transform::from_xyz(PLAYER_SPAWN.x, PLAYER_SPAWN.y - 2.0, 2.0),
    ));

    let rowan_mesh = meshes.add(Rectangle::new(62.0, 62.0));
    let rowan_mat = make_world_mat(
        &mut materials,
        assets.anim_rowan.clone(),
        assets.flat_normal.clone(),
        assets.anim_rowan_emissive.clone(),
        strip_uv_rect(0, 4),
        Vec4::ZERO,
    );
    commands.spawn((
        OverworldRoot,
        PlayerSprite,
        Mesh2d(rowan_mesh),
        MeshMaterial2d(rowan_mat),
        Transform::from_xyz(PLAYER_SPAWN.x, PLAYER_SPAWN.y + 26.0, y_sort_z(PLAYER_SPAWN.y)),
    ));

    // ── 6. ANIMATED GOLDEN FAIRY-WISP SPRITES (ZERO SQUARE PLACEHOLDERS!) ────
    let wisp_mesh = meshes.add(Rectangle::new(18.0, 18.0));
    for i in 0..14 {
        let fx = -440.0 + ((i * 97) % 880) as f32;
        let fy = -220.0 + ((i * 67) % 440) as f32;
        let wisp_mat = make_world_mat(
            &mut materials,
            assets.anim_wisp.clone(),
            assets.flat_normal.clone(),
            assets.anim_wisp.clone(),
            strip_uv_rect(i % 2, 2),
            Vec4::ZERO,
        );
        commands.spawn((
            OverworldRoot,
            WispParticle {
                base: Vec2::new(fx, fy),
                phase: i as f32 * 0.85,
                speed: 0.65 + (i % 4) as f32 * 0.18,
            },
            AnimatedStrip {
                frames: 2,
                fps: 6.0,
                phase: i as f32 * 0.3,
            },
            Mesh2d(wisp_mesh.clone()),
            MeshMaterial2d(wisp_mat),
            Transform::from_xyz(fx, fy, 22.0),
        ));
    }
}

// ── TITLE & STARTER SELECTION UI ─────────────────────────────────────────────
fn spawn_title_ui(mut commands: Commands, assets: Res<StudioAssets>) {
    commands
        .spawn((
            TitleUiRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(12.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.06, 0.11, 0.76)),
        ))
        .with_children(|root| {
            root.spawn((
                Text::new("LANTERNBOUND"),
                TextFont {
                    font_size: 46.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.85, 0.44)),
            ));
            root.spawn((
                Text::new("Oaths of Kestrel Reach  |  Bind your first Lantern Spirit"),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(0.84, 0.90, 0.96)),
            ));

            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(16.0),
                margin: UiRect::top(Val::Px(10.0)),
                ..default()
            })
            .with_children(|row| {
                let starters = [
                    (0, "Cinderkit", "Ember Flame", Color::srgba(0.28, 0.12, 0.08, 0.92), Color::srgb(1.0, 0.62, 0.28)),
                    (1, "Dewnewt", "Tide Mist", Color::srgba(0.08, 0.20, 0.28, 0.92), Color::srgb(0.35, 0.88, 0.98)),
                    (2, "Mossling", "Bloom Root", Color::srgba(0.10, 0.24, 0.14, 0.92), Color::srgb(0.45, 0.92, 0.50)),
                ];
                for (id, name, sub, bg, border) in starters {
                    row.spawn((
                        StarterButton(id),
                        Button,
                        Node {
                            width: Val::Px(150.0),
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(12.0)),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(6.0),
                            border: UiRect::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(bg),
                        BorderColor(border),
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            ImageNode::new(assets.portraits[id].clone()),
                            Node {
                                width: Val::Px(74.0),
                                height: Val::Px(74.0),
                                ..default()
                            },
                        ));
                        btn.spawn((
                            Text::new(name),
                            TextFont {
                                font_size: 19.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                        btn.spawn((
                            Text::new(sub),
                            TextFont {
                                font_size: 13.0,
                                ..default()
                            },
                            TextColor(border),
                        ));
                    });
                }
            });
        });
}

fn handle_title_buttons(
    mut interaction_q: Query<(&Interaction, &StarterButton), Changed<Interaction>>,
    mut game: ResMut<GameData>,
    mut next_state: ResMut<NextState<GameScreen>>,
) {
    for (interaction, starter) in &mut interaction_q {
        if *interaction == Interaction::Pressed {
            game.party = vec![KindredInstance::new(starter.0, 5)];
            game.lead_idx = 0;
            game.wicks = 6;
            game.lantern_pulse = 1.0;
            next_state.set(GameScreen::Overworld);
        }
    }
}

// ── ORIGINAL FANTASY HUD & RETRO PIXELATED CONTROLLER ────────────────────────
fn spawn_overworld_ui(mut commands: Commands, assets: Res<StudioAssets>, game: Res<GameData>) {
    let lead_id = game.lead().species_id.min(5);
    commands
        .spawn((
            OverworldUiRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(14.0)),
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexStart,
                ..default()
            })
            .with_children(|top| {
                // Left: Corner-anchored Soul-Lantern Spirit Crest
                top.spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(10.0),
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.07, 0.08, 0.14, 0.82)),
                    BorderColor(Color::srgb(0.84, 0.68, 0.36)),
                ))
                .with_children(|crest| {
                    crest.spawn((
                        HudPortraitImg,
                        ImageNode::new(assets.portraits[lead_id].clone()),
                        Node {
                            width: Val::Px(42.0),
                            height: Val::Px(42.0),
                            ..default()
                        },
                    ));
                    crest
                        .spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(4.0),
                            ..default()
                        })
                        .with_children(|info| {
                            info.spawn((
                                HudNameText,
                                Text::new("Cinderkit  Lv.5  |  Ember"),
                                TextFont {
                                    font_size: 14.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(1.0, 0.92, 0.72)),
                            ));
                            info.spawn((
                                Node {
                                    width: Val::Px(118.0),
                                    height: Val::Px(7.0),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.18, 0.20, 0.28, 0.95)),
                            ))
                            .with_children(|track| {
                                track.spawn((
                                    HudHpFill,
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Percent(100.0),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.28, 0.84, 0.52)),
                                ));
                            });
                            info.spawn((
                                Node {
                                    width: Val::Px(118.0),
                                    height: Val::Px(5.0),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.18, 0.20, 0.28, 0.95)),
                            ))
                            .with_children(|track| {
                                track.spawn((
                                    HudWickFill,
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Percent(100.0),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(1.0, 0.74, 0.26)),
                                ));
                            });
                        });
                });

                // Right: Compact Location & Soul-Wick Ribbon (Pure ASCII — zero tofu boxes!)
                top.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::FlexEnd,
                        row_gap: Val::Px(2.0),
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.07, 0.08, 0.14, 0.80)),
                    BorderColor(Color::srgb(0.84, 0.68, 0.36)),
                ))
                .with_children(|rib| {
                    rib.spawn((
                        Text::new("Oakhaven Fen"),
                        TextFont {
                            font_size: 14.0,
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.88, 0.56)),
                    ));
                    rib.spawn((
                        HudWicksBadgeText,
                        Text::new("Soul Wicks: 6  |  Spirits: 1"),
                        TextFont {
                            font_size: 12.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.76, 0.86, 0.94)),
                    ));
                });
            });

            // CENTER-BOTTOM DIALOGUE SCROLL
            root.spawn((
                DialogueBoxRoot,
                Visibility::Hidden,
                Node {
                    width: Val::Percent(64.0),
                    align_self: AlignSelf::Center,
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(11.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.06, 0.07, 0.13, 0.92)),
                BorderColor(Color::srgb(0.95, 0.78, 0.40)),
            ))
            .with_children(|dlg| {
                dlg.spawn((
                    DialogueSpeakerText,
                    Text::new(""),
                    TextFont {
                        font_size: 15.0,
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.82, 0.40)),
                ));
                dlg.spawn((
                    DialogueBodyText,
                    Text::new(""),
                    TextFont {
                        font_size: 13.5,
                        ..default()
                    },
                    TextColor(Color::srgb(0.94, 0.95, 0.98)),
                ));
            });

            // BOTTOM CONTROLS: Retro Stone-and-Brass D-Pad + Brass Medallions
            root.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexEnd,
                padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
                ..default()
            })
            .with_children(|bottom| {
                bottom
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(2.0),
                        ..default()
                    })
                    .with_children(|dpad| {
                        spawn_retro_icon_btn(dpad, assets.btn_up.clone(), VirtualPadButton::Up, 56.0);
                        dpad.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(48.0),
                            ..default()
                        })
                        .with_children(|mid| {
                            spawn_retro_icon_btn(mid, assets.btn_left.clone(), VirtualPadButton::Left, 56.0);
                            spawn_retro_icon_btn(mid, assets.btn_right.clone(), VirtualPadButton::Right, 56.0);
                        });
                        spawn_retro_icon_btn(dpad, assets.btn_down.clone(), VirtualPadButton::Down, 56.0);
                    });

                bottom
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::FlexEnd,
                        column_gap: Val::Px(14.0),
                        ..default()
                    })
                    .with_children(|acts| {
                        spawn_retro_icon_btn(acts, assets.btn_lantern.clone(), VirtualPadButton::LanternL, 70.0);
                        spawn_retro_icon_btn(acts, assets.btn_action.clone(), VirtualPadButton::ActionA, 78.0);
                    });
            });
        });
}

fn spawn_retro_icon_btn(
    parent: &mut ChildBuilder,
    icon: Handle<Image>,
    kind: VirtualPadButton,
    size: f32,
) {
    parent.spawn((
        kind,
        Button,
        ImageNode::new(icon).with_color(Color::srgba(1.0, 1.0, 1.0, 0.90)),
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            ..default()
        },
        BackgroundColor(Color::NONE),
    ));
}

fn read_virtual_and_keyboard_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut pad_q: Query<(&Interaction, &VirtualPadButton, &mut ImageNode)>,
    mut input: ResMut<TouchInputState>,
    mut prev_a: Local<bool>,
    mut prev_l: Local<bool>,
) {
    let mut mv = Vec2::ZERO;
    let mut a_down =
        keys.pressed(KeyCode::KeyZ) || keys.pressed(KeyCode::Space) || keys.pressed(KeyCode::Enter);
    let mut l_down = keys.pressed(KeyCode::KeyL) || keys.pressed(KeyCode::KeyX);

    if keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::KeyW) {
        mv.y += 1.0;
    }
    if keys.pressed(KeyCode::ArrowDown) || keys.pressed(KeyCode::KeyS) {
        mv.y -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        mv.x -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        mv.x += 1.0;
    }

    for (interaction, btn, mut img) in &mut pad_q {
        let pressed = *interaction == Interaction::Pressed;
        img.color = if pressed {
            Color::srgba(1.0, 0.92, 0.72, 1.0)
        } else {
            Color::srgba(1.0, 1.0, 1.0, 0.88)
        };
        if pressed {
            match btn {
                VirtualPadButton::Up => mv.y += 1.0,
                VirtualPadButton::Down => mv.y -= 1.0,
                VirtualPadButton::Left => mv.x -= 1.0,
                VirtualPadButton::Right => mv.x += 1.0,
                VirtualPadButton::ActionA => a_down = true,
                VirtualPadButton::LanternL => l_down = true,
            }
        }
    }

    input.move_vec = if mv.length_squared() > 0.01 {
        mv.normalize()
    } else {
        Vec2::ZERO
    };
    input.interact_pressed = a_down && !*prev_a;
    input.lantern_pressed = l_down && !*prev_l;
    *prev_a = a_down;
    *prev_l = l_down;
}

fn update_overworld_movement_and_events(
    time: Res<Time>,
    input: Res<TouchInputState>,
    colliders: Res<WorldColliders>,
    mut game: ResMut<GameData>,
    mut next_state: ResMut<NextState<GameScreen>>,
    mut materials: ResMut<Assets<LanternWorldMaterial>>,
    mut player_q: Query<
        (&mut Transform, &MeshMaterial2d<LanternWorldMaterial>),
        (With<PlayerSprite>, Without<Camera2d>, Without<PlayerShadow>),
    >,
    mut shadow_q: Query<&mut Transform, (With<PlayerShadow>, Without<Camera2d>, Without<PlayerSprite>)>,
    mut cam_q: Query<&mut Transform, (With<Camera2d>, Without<PlayerSprite>, Without<PlayerShadow>)>,
) {
    let dt = time.delta_secs();

    // Soul-Lantern Pulse & Spirit Cycling
    if input.lantern_pressed {
        game.lantern_pulse = 1.0;
        if game.party.len() > 1 {
            game.lead_idx = (game.lead_idx + 1) % game.party.len();
        }
    }
    game.lantern_pulse = (game.lantern_pulse - dt * 1.4).max(0.0);

    // Handle Interaction (Talk / Beacon Shrine Heal / Rival Spirit Duel)
    if input.interact_pressed {
        if let Some((_, _, triggers_rival)) = game.active_dialogue.take() {
            if triggers_rival {
                let foe_id = match game.lead().species_id {
                    0 => 1,
                    1 => 2,
                    _ => 0,
                };
                let seed = game.rng_counter.wrapping_add(17);
                game.battle = Some(BattleState::new(foe_id, 5, true, seed));
                next_state.set(GameScreen::Battle);
            }
            return;
        }

        if game.player_pos.distance(BEACON_POS) < 76.0 {
            for k in &mut game.party {
                k.heal_full();
            }
            game.wicks = game.wicks.max(6);
            game.lantern_pulse = 1.0;
            game.active_dialogue = Some((
                "Oakhaven Beacon".to_string(),
                "Warm golden hearthlight surges through your Soul-Lantern. Your spirits are fully restored and Soul Wicks replenished!".to_string(),
                false,
            ));
            return;
        }

        for wnpc in WORLD_NPCS.iter() {
            if game.player_pos.distance(wnpc.pos) < 72.0 {
                let npc = &NPCS[wnpc.core_npc_idx];
                if npc.heals {
                    for k in &mut game.party {
                        k.heal_full();
                    }
                    game.wicks = game.wicks.max(6);
                    game.lantern_pulse = 1.0;
                }
                game.active_dialogue = Some((
                    npc.name.to_string(),
                    npc.dialogue.to_string(),
                    npc.triggers_rival_battle,
                ));
                return;
            }
        }
    }

    if game.active_dialogue.is_some() {
        game.is_moving = false;
        return;
    }

    // Smooth movement with exact per-prop & water collision
    let speed = 122.0;
    let delta = input.move_vec * speed * dt;
    game.is_moving = delta.length_squared() > 0.001;

    if game.is_moving {
        if delta.x < -0.05 {
            game.facing_left = true;
        } else if delta.x > 0.05 {
            game.facing_left = false;
        }

        let try_x = Vec2::new(game.player_pos.x + delta.x, game.player_pos.y);
        if !is_blocked_world_pos(try_x, &colliders) {
            game.player_pos.x = try_x.x;
        }
        let try_y = Vec2::new(game.player_pos.x, game.player_pos.y + delta.y);
        if !is_blocked_world_pos(try_y, &colliders) {
            game.player_pos.y = try_y.y;
        }

        game.walk_cycle += dt * 8.5;
        game.step_dist += delta.length();

        if game.step_dist >= 72.0 {
            game.step_dist = 0.0;
            if is_wild_marsh_zone(game.player_pos, &colliders) {
                game.rng_counter = game
                    .rng_counter
                    .wrapping_mul(1664525)
                    .wrapping_add(1013904223);
                if (game.rng_counter % 100) < 34 {
                    let wild_pool = [3usize, 4, 5, 1, 2];
                    let sp = wild_pool[(game.rng_counter as usize / 7) % wild_pool.len()];
                    let lv = 4 + ((game.rng_counter % 3) as u8);
                    game.battle = Some(BattleState::new(sp, lv, false, game.rng_counter));
                    next_state.set(GameScreen::Battle);
                    return;
                }
            }
        }
    } else {
        game.walk_cycle = 0.0;
    }

    // 4-frame Rowan walk-cycle animation + subtle breathing
    let frame_idx = if game.is_moving {
        (game.walk_cycle as usize) % 4
    } else {
        0
    };
    let bob_y = if game.is_moving {
        (game.walk_cycle * std::f32::consts::PI).sin().abs() * 1.8
    } else {
        (time.elapsed_secs() * 2.4).sin() * 0.9
    };
    let z_depth = y_sort_z(game.player_pos.y);

    if let Ok((mut pt, mat_h)) = player_q.get_single_mut() {
        pt.translation.x = game.player_pos.x;
        pt.translation.y = game.player_pos.y + 26.0 + bob_y;
        pt.translation.z = z_depth;
        pt.scale.x = if game.facing_left { -1.0 } else { 1.0 };
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            mat.params.uv_rect = strip_uv_rect(frame_idx, 4);
        }
    }
    if let Ok(mut st) = shadow_q.get_single_mut() {
        st.translation.x = game.player_pos.x;
        st.translation.y = game.player_pos.y - 2.0;
        st.translation.z = 2.0;
    }

    // Smooth camera follow clamped tightly inside 1152x640 world so ZERO dark borders show on 20:9 phones
    if let Ok(mut cam_t) = cam_q.get_single_mut() {
        let target_x = game.player_pos.x.clamp(-175.0, 175.0);
        let target_y = game.player_pos.y.clamp(-135.0, 135.0);
        cam_t.translation.x = cam_t.translation.x.lerp(target_x, (dt * 7.5).min(1.0));
        cam_t.translation.y = cam_t.translation.y.lerp(target_y, (dt * 7.5).min(1.0));
    }
}

fn update_overworld_hud(
    game: Res<GameData>,
    assets: Res<StudioAssets>,
    mut portrait_q: Query<&mut ImageNode, With<HudPortraitImg>>,
    mut name_q: Query<
        &mut Text,
        (
            With<HudNameText>,
            Without<HudWicksBadgeText>,
            Without<DialogueSpeakerText>,
            Without<DialogueBodyText>,
        ),
    >,
    mut hp_q: Query<&mut Node, (With<HudHpFill>, Without<HudWickFill>)>,
    mut wick_q: Query<&mut Node, (With<HudWickFill>, Without<HudHpFill>)>,
    mut badge_q: Query<
        &mut Text,
        (
            With<HudWicksBadgeText>,
            Without<HudNameText>,
            Without<DialogueSpeakerText>,
            Without<DialogueBodyText>,
        ),
    >,
    mut dlg_box_q: Query<&mut Visibility, With<DialogueBoxRoot>>,
    mut dlg_spk_q: Query<
        &mut Text,
        (
            With<DialogueSpeakerText>,
            Without<HudNameText>,
            Without<HudWicksBadgeText>,
            Without<DialogueBodyText>,
        ),
    >,
    mut dlg_body_q: Query<
        &mut Text,
        (
            With<DialogueBodyText>,
            Without<HudNameText>,
            Without<HudWicksBadgeText>,
            Without<DialogueSpeakerText>,
        ),
    >,
) {
    let lead = game.lead();
    let sp = lead.species();

    if let Ok(mut img) = portrait_q.get_single_mut() {
        img.image = assets.portraits[lead.species_id.min(5)].clone();
    }
    if let Ok(mut txt) = name_q.get_single_mut() {
        **txt = format!("{}  Lv.{}  |  {}", sp.name, lead.level, sp.element.name());
    }
    if let Ok(mut hp_node) = hp_q.get_single_mut() {
        let pct = (lead.hp as f32 / lead.max_hp.max(1) as f32 * 100.0).clamp(0.0, 100.0);
        hp_node.width = Val::Percent(pct);
    }
    if let Ok(mut wick_node) = wick_q.get_single_mut() {
        let pct = (game.wicks as f32 / 6.0 * 100.0).clamp(0.0, 100.0);
        wick_node.width = Val::Percent(pct);
    }
    if let Ok(mut btxt) = badge_q.get_single_mut() {
        **btxt = format!("Soul Wicks: {}  |  Spirits: {}", game.wicks, game.party.len());
    }

    if let Ok(mut vis) = dlg_box_q.get_single_mut() {
        if let Some((speaker, body, _)) = &game.active_dialogue {
            *vis = Visibility::Visible;
            if let Ok(mut st) = dlg_spk_q.get_single_mut() {
                **st = speaker.clone();
            }
            if let Ok(mut bt) = dlg_body_q.get_single_mut() {
                **bt = body.clone();
            }
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

// ── WORLD SHADERS & MULTI-FRAME SPRITE ANIMATIONS ────────────────────────────
fn update_world_shaders_and_animations(
    time: Res<Time>,
    state: Res<State<GameScreen>>,
    game: Res<GameData>,
    mut materials: ResMut<Assets<LanternWorldMaterial>>,
) {
    let t = time.elapsed_secs();
    let in_battle = *state.get() == GameScreen::Battle;
    let lead_color = game.lead().species().element.lantern_rgb();
    let l_rad = 225.0 + game.lantern_pulse * 95.0;

    for (_, mat) in materials.iter_mut() {
        if mat.params.beacon_pos_time.w < 0.5 && !in_battle {
            mat.params.lantern_pos_radius = Vec4::new(
                game.player_pos.x,
                game.player_pos.y + 22.0,
                l_rad,
                game.lantern_pulse,
            );
            mat.params.lantern_color_ambient =
                Vec4::new(lead_color[0], lead_color[1], lead_color[2], 1.18);
            mat.params.beacon_pos_time = Vec4::new(BEACON_POS.x, BEACON_POS.y + 34.0, t, 0.0);
        } else if mat.params.beacon_pos_time.w > 0.5 {
            mat.params.beacon_pos_time.z = t;
            mat.params.lantern_color_ambient =
                Vec4::new(lead_color[0], lead_color[1], lead_color[2], 1.0);
        }
    }
}

fn animate_sprite_strips(
    time: Res<Time>,
    q: Query<(&AnimatedStrip, &MeshMaterial2d<LanternWorldMaterial>)>,
    mut materials: ResMut<Assets<LanternWorldMaterial>>,
) {
    let t = time.elapsed_secs();
    for (strip, mat_h) in &q {
        let frame = ((t * strip.fps + strip.phase) as usize) % strip.frames.max(1);
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            mat.params.uv_rect = strip_uv_rect(frame, strip.frames);
        }
    }
}

fn animate_npcs_and_wisps(
    time: Res<Time>,
    mut npc_q: Query<(&NpcIdleAnim, &mut Transform), Without<WispParticle>>,
    mut wisp_q: Query<(&WispParticle, &mut Transform), Without<NpcIdleAnim>>,
) {
    let t = time.elapsed_secs();
    for (npc, mut tr) in &mut npc_q {
        let breath = (t * 2.1 + npc.phase).sin();
        tr.translation.y = npc.base_y + breath * 1.1;
        tr.scale.y = 1.0 + breath * 0.018;
    }
    for (wisp, mut tr) in &mut wisp_q {
        tr.translation.x = wisp.base.x + (t * wisp.speed + wisp.phase).sin() * 18.0;
        tr.translation.y = wisp.base.y + (t * wisp.speed * 1.25 + wisp.phase).cos() * 12.0;
        let pulse = 0.85 + ((t * 3.0 + wisp.phase).sin() * 0.5 + 0.5) * 0.30;
        tr.scale = Vec3::splat(pulse);
    }
}

// ── ATMOSPHERIC SHRINE BATTLE SCENE ──────────────────────────────────────────
fn spawn_battle_scene(
    mut commands: Commands,
    assets: Res<StudioAssets>,
    game: Res<GameData>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<LanternWorldMaterial>>,
    mut cam_q: Query<&mut Transform, With<Camera2d>>,
) {
    let Some(battle) = &game.battle else {
        return;
    };
    let lead = game.lead();

    if let Ok(mut cam_t) = cam_q.get_single_mut() {
        cam_t.translation.x = 0.0;
        cam_t.translation.y = 0.0;
    }

    let arena_mesh = meshes.add(Rectangle::new(960.0, 540.0));
    let arena_mat = materials.add(LanternWorldMaterial {
        params: LanternUniforms {
            lantern_pos_radius: Vec4::new(0.0, 0.0, 260.0, 0.35),
            lantern_color_ambient: Vec4::new(1.0, 0.78, 0.42, 1.0),
            beacon_pos_time: Vec4::new(0.0, 0.0, 0.0, 1.0),
            uv_rect: Vec4::new(0.0, 0.0, 1.0, 1.0),
            flags_fx: Vec4::ZERO,
        },
        albedo: assets.arena_albedo.clone(),
        normal: assets.arena_normal.clone(),
        emissive: assets.arena_emissive.clone(),
    });
    commands.spawn((
        BattleRoot,
        Mesh2d(arena_mesh),
        MeshMaterial2d(arena_mat),
        Transform::from_xyz(0.0, 0.0, 35.0),
    ));

    let sprite_mesh = meshes.add(Rectangle::new(124.0, 124.0));

    let p_mat = materials.add(LanternWorldMaterial {
        params: LanternUniforms {
            lantern_pos_radius: Vec4::new(0.0, 0.0, 200.0, 0.0),
            lantern_color_ambient: Vec4::new(1.0, 0.80, 0.40, 1.0),
            beacon_pos_time: Vec4::new(0.0, 0.0, 0.0, 1.0),
            uv_rect: kindred_uv_rect(lead.species_id),
            flags_fx: Vec4::ZERO,
        },
        albedo: assets.kindreds_albedo.clone(),
        normal: assets.kindreds_normal.clone(),
        emissive: assets.kindreds_emissive.clone(),
    });
    commands.spawn((
        BattleRoot,
        BattlePlayerSprite,
        Mesh2d(sprite_mesh.clone()),
        MeshMaterial2d(p_mat),
        Transform::from_xyz(-135.0, -24.0, 38.0),
    ));

    let e_mat = materials.add(LanternWorldMaterial {
        params: LanternUniforms {
            lantern_pos_radius: Vec4::new(0.0, 0.0, 200.0, 0.0),
            lantern_color_ambient: Vec4::new(0.50, 0.85, 1.0, 1.0),
            beacon_pos_time: Vec4::new(0.0, 0.0, 0.0, 1.0),
            uv_rect: kindred_uv_rect(battle.enemy.species_id),
            flags_fx: Vec4::ZERO,
        },
        albedo: assets.kindreds_albedo.clone(),
        normal: assets.kindreds_normal.clone(),
        emissive: assets.kindreds_emissive.clone(),
    });
    commands.spawn((
        BattleRoot,
        BattleEnemySprite,
        Mesh2d(sprite_mesh),
        MeshMaterial2d(e_mat),
        Transform::from_xyz(135.0, 22.0, 38.0).with_scale(Vec3::new(-1.0, 1.0, 1.0)),
    ));

    commands
        .spawn((
            BattleRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::all(Val::Px(14.0)),
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            })
            .with_children(|top| {
                top.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.08, 0.14, 0.84)),
                    BorderColor(Color::srgb(0.45, 0.86, 0.62)),
                ))
                .with_children(|b| {
                    b.spawn((
                        BattlePlayerHudText,
                        Text::new(format!(
                            "{} Lv.{}  HP {}/{}  Wick {}/5",
                            lead.species().name,
                            lead.level,
                            lead.hp,
                            lead.max_hp,
                            battle.player_wick
                        )),
                        TextFont {
                            font_size: 14.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

                top.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.14, 0.07, 0.10, 0.84)),
                    BorderColor(Color::srgb(0.96, 0.56, 0.36)),
                ))
                .with_children(|b| {
                    b.spawn((
                        BattleEnemyHudText,
                        Text::new(format!(
                            "{} Lv.{} ({})  HP {}/{}",
                            battle.enemy.species().name,
                            battle.enemy.level,
                            battle.enemy.species().element.name(),
                            battle.enemy.hp,
                            battle.enemy.max_hp
                        )),
                        TextFont {
                            font_size: 14.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
            });

            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.06, 0.07, 0.13, 0.88)),
                BorderColor(Color::srgb(0.90, 0.74, 0.38)),
            ))
            .with_children(|panel| {
                panel.spawn((
                    BattleLogText,
                    Text::new(battle.log.clone()),
                    TextFont {
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.98, 0.94, 0.84)),
                ));

                panel
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|row| {
                        spawn_battle_btn(
                            row,
                            BattleButtonKind::Signature,
                            format!("{} (2 Wick)", lead.species().signature.name),
                            Color::srgb(0.68, 0.24, 0.16),
                        );
                        spawn_battle_btn(
                            row,
                            BattleButtonKind::Basic,
                            format!("{} (0 Wick)", lead.species().basic.name),
                            Color::srgb(0.18, 0.42, 0.56),
                        );
                        spawn_battle_btn(
                            row,
                            BattleButtonKind::Bind,
                            format!("Bind Spirit ({})", game.wicks),
                            Color::srgb(0.68, 0.50, 0.14),
                        );
                        spawn_battle_btn(
                            row,
                            BattleButtonKind::FocusOrExit,
                            "Focus (+2 Wick)".to_string(),
                            Color::srgb(0.22, 0.46, 0.30),
                        );
                    });
            });
        });
}

fn spawn_battle_btn(
    parent: &mut ChildBuilder,
    kind: BattleButtonKind,
    label: String,
    bg: Color,
) {
    parent
        .spawn((
            kind,
            Button,
            Node {
                flex_grow: 1.0,
                padding: UiRect::axes(Val::Px(10.0), Val::Px(11.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor(Color::srgb(0.94, 0.82, 0.52)),
        ))
        .with_children(|btn| {
            btn.spawn((
                BattleButtonLabel(kind),
                Text::new(label),
                TextFont {
                    font_size: 13.5,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

fn handle_battle_buttons(
    mut interaction_q: Query<(&Interaction, &BattleButtonKind), Changed<Interaction>>,
    mut game: ResMut<GameData>,
    mut next_state: ResMut<NextState<GameScreen>>,
    mut p_hud_q: Query<
        &mut Text,
        (
            With<BattlePlayerHudText>,
            Without<BattleEnemyHudText>,
            Without<BattleLogText>,
            Without<BattleButtonLabel>,
        ),
    >,
    mut e_hud_q: Query<
        &mut Text,
        (
            With<BattleEnemyHudText>,
            Without<BattlePlayerHudText>,
            Without<BattleLogText>,
            Without<BattleButtonLabel>,
        ),
    >,
    mut log_q: Query<
        &mut Text,
        (
            With<BattleLogText>,
            Without<BattlePlayerHudText>,
            Without<BattleEnemyHudText>,
            Without<BattleButtonLabel>,
        ),
    >,
    mut lbl_q: Query<
        (&BattleButtonLabel, &mut Text),
        (
            Without<BattlePlayerHudText>,
            Without<BattleEnemyHudText>,
            Without<BattleLogText>,
        ),
    >,
) {
    let mut clicked = None;
    for (interaction, kind) in &mut interaction_q {
        if *interaction == Interaction::Pressed {
            clicked = Some(*kind);
        }
    }
    let Some(kind) = clicked else {
        return;
    };

    let finished = game
        .battle
        .as_ref()
        .map(|b| b.outcome != BattleOutcome::Ongoing)
        .unwrap_or(true);

    if finished {
        if let Some(battle) = game.battle.take() {
            if battle.outcome == BattleOutcome::Bound && game.party.len() < 6 {
                let mut caught = battle.enemy;
                caught.heal_full();
                game.party.push(caught);
            } else if battle.outcome == BattleOutcome::Defeat {
                for k in &mut game.party {
                    k.heal_full();
                }
                game.player_pos = PLAYER_SPAWN;
            }
        }
        next_state.set(GameScreen::Overworld);
        return;
    }

    let action = match kind {
        BattleButtonKind::Signature => BattleAction::Signature,
        BattleButtonKind::Basic => BattleAction::Basic,
        BattleButtonKind::Bind => BattleAction::Bind,
        BattleButtonKind::FocusOrExit => BattleAction::Focus,
    };

    let mut wicks = game.wicks;
    let lead_idx = game.lead_idx.min(game.party.len().saturating_sub(1));
    let mut lead = game.party[lead_idx].clone();

    let (mut hit_e, mut hit_p, mut do_swirl) = (false, false, false);
    if let Some(battle) = &mut game.battle {
        let (hit_enemy, hit_player, bound_ok) = battle.execute_turn(&mut lead, &mut wicks, action);
        hit_e = hit_enemy;
        hit_p = hit_player;
        do_swirl = bound_ok || matches!(action, BattleAction::Bind);

        if let Ok(mut t) = p_hud_q.get_single_mut() {
            **t = format!(
                "{} Lv.{}  HP {}/{}  Wick {}/5",
                lead.species().name,
                lead.level,
                lead.hp,
                lead.max_hp,
                battle.player_wick
            );
        }
        if let Ok(mut t) = e_hud_q.get_single_mut() {
            **t = format!(
                "{} Lv.{} ({})  HP {}/{}",
                battle.enemy.species().name,
                battle.enemy.level,
                battle.enemy.species().element.name(),
                battle.enemy.hp,
                battle.enemy.max_hp
            );
        }
        if let Ok(mut t) = log_q.get_single_mut() {
            **t = battle.log.clone();
        }
        for (bl, mut txt) in &mut lbl_q {
            if battle.outcome != BattleOutcome::Ongoing {
                **txt = "Return to Oakhaven Fen".to_string();
            } else if matches!(bl.0, BattleButtonKind::Bind) {
                **txt = format!("Bind Spirit ({})", wicks);
            }
        }
    }

    if hit_e {
        game.enemy_flash = 1.0;
    }
    if hit_p {
        game.player_flash = 1.0;
    }
    if do_swirl {
        game.bind_swirl = 1.0;
    }
    game.party[lead_idx] = lead;
    game.wicks = wicks;
}

fn animate_battle_sprites(
    time: Res<Time>,
    mut game: ResMut<GameData>,
    mut p_q: Query<
        (&MeshMaterial2d<LanternWorldMaterial>, &mut Transform),
        (With<BattlePlayerSprite>, Without<BattleEnemySprite>),
    >,
    mut e_q: Query<
        (&MeshMaterial2d<LanternWorldMaterial>, &mut Transform),
        (With<BattleEnemySprite>, Without<BattlePlayerSprite>),
    >,
    mut materials: ResMut<Assets<LanternWorldMaterial>>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();

    game.enemy_flash = (game.enemy_flash - dt * 3.2).max(0.0);
    game.player_flash = (game.player_flash - dt * 3.2).max(0.0);
    game.bind_swirl = (game.bind_swirl - dt * 1.4).max(0.0);

    if let Ok((mat_h, mut tr)) = p_q.get_single_mut() {
        let breath = (t * 2.8).sin();
        tr.translation.y = -24.0 + breath * 5.0;
        tr.translation.x = -135.0 + game.enemy_flash * 20.0;
        tr.scale = Vec3::new(1.0 + breath * 0.025, 1.0 - breath * 0.02, 1.0);
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            mat.params.flags_fx.z = game.player_flash;
        }
    }

    if let Ok((mat_h, mut tr)) = e_q.get_single_mut() {
        let breath = (t * 3.1 + 1.2).sin();
        tr.translation.y = 22.0 + breath * 6.0;
        tr.translation.x = 135.0 - game.player_flash * 20.0;
        tr.scale = Vec3::new(-(1.0 + breath * 0.025), 1.0 - breath * 0.02, 1.0);
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            mat.params.flags_fx.z = game.enemy_flash;
            mat.params.flags_fx.w = game.bind_swirl;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_embedded_studio_pngs_decode_cleanly() {
        let mut world = World::new();
        world.insert_resource(Assets::<Image>::default());
        let studio = StudioAssets::from_world(&mut world);
        let images = world.resource::<Assets<Image>>();
        let handles = [
            &studio.flat_normal,
            &studio.black_emissive,
            &studio.tile_grass,
            &studio.tile_cobble,
            &studio.tile_dirt,
            &studio.tile_water,
            &studio.prop_cottage,
            &studio.prop_cottage_emissive,
            &studio.prop_oak_tree,
            &studio.prop_pine_tree,
            &studio.prop_bridge,
            &studio.prop_bench,
            &studio.prop_boulder,
            &studio.prop_fence,
            &studio.shadow_oval,
            &studio.anim_brazier,
            &studio.anim_brazier_emissive,
            &studio.anim_reeds,
            &studio.anim_lamppost,
            &studio.anim_lamppost_emissive,
            &studio.anim_wisp,
            &studio.anim_rowan,
            &studio.anim_rowan_emissive,
            &studio.arena_albedo,
            &studio.arena_normal,
            &studio.arena_emissive,
            &studio.chars_albedo,
            &studio.chars_normal,
            &studio.chars_emissive,
            &studio.kindreds_albedo,
            &studio.kindreds_normal,
            &studio.kindreds_emissive,
            &studio.portraits[0],
            &studio.portraits[1],
            &studio.portraits[2],
            &studio.portraits[3],
            &studio.portraits[4],
            &studio.portraits[5],
            &studio.btn_up,
            &studio.btn_down,
            &studio.btn_left,
            &studio.btn_right,
            &studio.btn_lantern,
            &studio.btn_action,
        ];
        for (idx, h) in handles.iter().enumerate() {
            let img = images.get(*h).expect("decoded image handle must exist");
            assert!(img.width() > 0 && img.height() > 0, "image {idx} has zero dimensions");
            assert!(!img.data.is_empty(), "image {idx} has empty pixel buffer");
        }
    }

    #[test]
    fn modular_collisions_are_accurate() {
        let colliders = build_world_colliders();
        // Spawn point must be walkable
        assert!(!is_blocked_world_pos(PLAYER_SPAWN, &colliders));
        // Beacon Brazier stone pedestal must block Rowan
        assert!(is_blocked_world_pos(BEACON_POS, &colliders));
        // Cottage foundation must block Rowan
        assert!(is_blocked_world_pos(Vec2::new(-270.0, 112.0), &colliders));
        // Behind cottage roof peak must be walkable (Y-sorted behind roof!)
        assert!(!is_blocked_world_pos(Vec2::new(-270.0, 175.0), &colliders));
        // Pond water must block Rowan
        assert!(is_blocked_world_pos(Vec2::new(260.0, -100.0), &colliders));
        // Wooden footbridge deck across the pond must be walkable!
        assert!(!is_blocked_world_pos(Vec2::new(260.0, -160.0), &colliders));
    }
}
