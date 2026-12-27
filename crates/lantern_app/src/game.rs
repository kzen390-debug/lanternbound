use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::render::camera::ScalingMode;
use bevy::render::render_asset::RenderAssetUsages;
use lantern_core::{BattleAction, BattleOutcome, BattleState, Element, KindredInstance, NPCS};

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
const SHRINE_POS: Vec2 = Vec2::new(488.0, 86.0);
const BOSS_ARCH_POS: Vec2 = Vec2::new(32.0, 228.0);
const CAMPFIRE_POS: Vec2 = Vec2::new(-126.0, -162.0);
const CHEST_POSITIONS: [(f32, f32); 2] = [(-356.0, -42.0), (496.0, -118.0)];

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameScreen {
    #[default]
    Title,
    Overworld,
    Battle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FacingDir {
    #[default]
    Down,
    Up,
    Left,
    Right,
}

impl FacingDir {
    pub fn row(self) -> usize {
        match self {
            FacingDir::Down => 0,
            FacingDir::Up => 1,
            FacingDir::Left => 2,
            FacingDir::Right => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeakerPortrait {
    Rowan,
    Mara,
    Kael,
    Bran,
    BossStag,
    BossDrake,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogueTrigger {
    None,
    RivalBattle,
    BossBattle(usize), // 0 = Hollow Stag, 1 = Umbral Moth, 2 = Cinder Drake
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BattleVfxKind {
    Ember,
    Tide,
    Bloom,
    LanternBind,
    Gale,
    Loam,
    Frost,
    Brass,
    Dusk,
    HealAura,
    CritHit,
    LevelUp,
}

impl BattleVfxKind {
    pub fn from_element(el: Element) -> Self {
        match el {
            Element::Ember => Self::Ember,
            Element::Tide => Self::Tide,
            Element::Bloom => Self::Bloom,
            Element::Gale => Self::Gale,
            Element::Loam => Self::Loam,
            Element::Frost => Self::Frost,
            Element::Brass => Self::Brass,
            Element::Dusk => Self::Dusk,
        }
    }

    pub fn sheet_and_row(self) -> (usize, usize) {
        match self {
            Self::Ember => (0, 0),
            Self::Tide => (0, 1),
            Self::Bloom => (0, 2),
            Self::LanternBind => (0, 3),
            Self::Gale => (1, 0),
            Self::Loam => (1, 1),
            Self::Frost => (1, 2),
            Self::Brass => (1, 3),
            Self::Dusk => (2, 0),
            Self::HealAura => (2, 1),
            Self::CritHit => (2, 2),
            Self::LevelUp => (2, 3),
        }
    }
}

fn element_badge_index(el: Element) -> usize {
    match el {
        Element::Ember => 0,
        Element::Tide => 1,
        Element::Bloom => 2,
        Element::Gale => 3,
        Element::Loam => 4,
        Element::Frost => 5,
        Element::Brass => 6,
        Element::Dusk => 7,
    }
}

fn boss_display_name(boss_id: usize) -> &'static str {
    match boss_id {
        0 => "Hollow Stag (Act I Guardian)",
        1 => "Umbral Moth (Fen Warden)",
        _ => "Cinder Drake (Ember Sovereign)",
    }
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
    pub shadow_oval: Handle<Image>,
    // Seamless ground tiles
    pub tile_grass: Handle<Image>,
    pub tile_cobble: Handle<Image>,
    pub tile_dirt: Handle<Image>,
    pub tile_water: Handle<Image>,
    // Modular world props
    pub prop_cottage: Handle<Image>,
    pub prop_cottage_emissive: Handle<Image>,
    pub prop_oak_tree: Handle<Image>,
    pub prop_pine_tree: Handle<Image>,
    pub prop_bridge: Handle<Image>,
    pub prop_bench: Handle<Image>,
    pub prop_boulder: Handle<Image>,
    pub prop_fence: Handle<Image>,
    pub prop_shrine: Handle<Image>,
    pub prop_shrine_emissive: Handle<Image>,
    pub prop_lantern_arch: Handle<Image>,
    pub prop_lantern_arch_emissive: Handle<Image>,
    pub prop_stone_steps: Handle<Image>,
    pub prop_signpost: Handle<Image>,
    pub prop_wildflowers: Handle<Image>,
    pub prop_barrels_crates: Handle<Image>,
    pub prop_glow_mushrooms: Handle<Image>,
    pub prop_glow_mushrooms_emissive: Handle<Image>,
    pub prop_crystal_cluster: Handle<Image>,
    pub prop_crystal_cluster_emissive: Handle<Image>,
    // Multi-frame animated spritesheets
    pub rowan_4dir: Handle<Image>,
    pub rowan_4dir_emissive: Handle<Image>,
    pub rowan_actions: Handle<Image>,
    pub rowan_actions_emissive: Handle<Image>,
    pub npcs_anim: Handle<Image>,
    pub npcs_anim_emissive: Handle<Image>,
    pub kindreds_anim: Handle<Image>,
    pub kindreds_anim_emissive: Handle<Image>,
    pub bosses_anim: Handle<Image>,
    pub bosses_anim_emissive: Handle<Image>,
    pub vfx_elements_a: Handle<Image>,
    pub vfx_elements_b: Handle<Image>,
    pub vfx_combat_c: Handle<Image>,
    pub anim_brazier: Handle<Image>,
    pub anim_brazier_emissive: Handle<Image>,
    pub anim_reeds: Handle<Image>,
    pub anim_lamppost: Handle<Image>,
    pub anim_lamppost_emissive: Handle<Image>,
    pub anim_wisp: Handle<Image>,
    pub anim_chimney_smoke: Handle<Image>,
    pub anim_butterfly: Handle<Image>,
    pub anim_pond_frog: Handle<Image>,
    pub anim_campfire: Handle<Image>,
    pub anim_campfire_emissive: Handle<Image>,
    pub anim_chest_open: Handle<Image>,
    pub anim_chest_open_emissive: Handle<Image>,
    // Battle Arena
    pub arena_albedo: Handle<Image>,
    pub arena_normal: Handle<Image>,
    pub arena_emissive: Handle<Image>,
    // Portraits, Emotes, Badges & UI
    pub portraits: [Handle<Image>; 6],
    pub portrait_rowan: Handle<Image>,
    pub portrait_mara: Handle<Image>,
    pub portrait_kael: Handle<Image>,
    pub portrait_bran: Handle<Image>,
    pub portrait_boss_stag: Handle<Image>,
    pub portrait_boss_drake: Handle<Image>,
    pub emote_exclaim: Handle<Image>,
    pub emote_question: Handle<Image>,
    pub emote_ellipsis: Handle<Image>,
    pub emote_heart: Handle<Image>,
    pub badges: [Handle<Image>; 8],
    pub icon_soul_wick: Handle<Image>,
    pub icon_healing_herb: Handle<Image>,
    pub ui_dialogue_box: Handle<Image>,
    pub ui_battle_menu: Handle<Image>,
    // Controls
    pub btn_up: Handle<Image>,
    pub btn_down: Handle<Image>,
    pub btn_left: Handle<Image>,
    pub btn_right: Handle<Image>,
    pub btn_lantern: Handle<Image>,
    pub btn_action: Handle<Image>,
}

impl StudioAssets {
    pub fn speaker_portrait(&self, sp: SpeakerPortrait) -> Handle<Image> {
        match sp {
            SpeakerPortrait::Rowan => self.portrait_rowan.clone(),
            SpeakerPortrait::Mara => self.portrait_mara.clone(),
            SpeakerPortrait::Kael => self.portrait_kael.clone(),
            SpeakerPortrait::Bran => self.portrait_bran.clone(),
            SpeakerPortrait::BossStag => self.portrait_boss_stag.clone(),
            SpeakerPortrait::BossDrake => self.portrait_boss_drake.clone(),
        }
    }

    pub fn vfx_sheet(&self, idx: usize) -> Handle<Image> {
        match idx {
            0 => self.vfx_elements_a.clone(),
            1 => self.vfx_elements_b.clone(),
            _ => self.vfx_combat_c.clone(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct WorldNpcDef {
    pub row_idx: usize, // 0=Elder Mara, 1=Rival Kael, 2=Shepherd Bran
    pub core_npc_idx: usize,
    pub pos: Vec2,
    pub flip_x: bool,
    pub portrait: SpeakerPortrait,
}

const WORLD_NPCS: [WorldNpcDef; 3] = [
    WorldNpcDef {
        row_idx: 0,
        core_npc_idx: 0,
        pos: Vec2::new(-188.0, 26.0),
        flip_x: false,
        portrait: SpeakerPortrait::Mara,
    },
    WorldNpcDef {
        row_idx: 1,
        core_npc_idx: 1,
        pos: Vec2::new(112.0, 48.0),
        flip_x: true,
        portrait: SpeakerPortrait::Kael,
    },
    WorldNpcDef {
        row_idx: 2,
        core_npc_idx: 2,
        pos: Vec2::new(-64.0, -160.0),
        flip_x: false,
        portrait: SpeakerPortrait::Bran,
    },
];

#[derive(Resource)]
pub struct GameData {
    pub party: Vec<KindredInstance>,
    pub lead_idx: usize,
    pub wicks: u8,
    pub herbs: u8,
    pub chests_opened: [bool; 2],
    pub bosses_defeated: u8,
    pub active_boss_id: Option<usize>,
    pub player_pos: Vec2,
    pub facing: FacingDir,
    pub is_moving: bool,
    pub walk_cycle: f32,
    pub lantern_pulse: f32,
    pub rowan_action_timer: f32,
    pub step_dist: f32,
    pub rng_counter: u32,
    pub active_dialogue: Option<(String, String, SpeakerPortrait, DialogueTrigger)>,
    pub battle: Option<BattleState>,
    pub enemy_flash: f32,
    pub player_flash: f32,
    pub bind_swirl: f32,
    pub player_attack_anim: f32,
    pub enemy_attack_anim: f32,
    pub battle_vfx: Option<(BattleVfxKind, Vec2, f32)>,
}

impl Default for GameData {
    fn default() -> Self {
        Self {
            party: vec![KindredInstance::new(0, 5)],
            lead_idx: 0,
            wicks: 6,
            herbs: 2,
            chests_opened: [false, false],
            bosses_defeated: 0,
            active_boss_id: None,
            player_pos: PLAYER_SPAWN,
            facing: FacingDir::Down,
            is_moving: false,
            walk_cycle: 0.0,
            lantern_pulse: 0.0,
            rowan_action_timer: 0.0,
            step_dist: 0.0,
            rng_counter: 1337,
            active_dialogue: None,
            battle: None,
            enemy_flash: 0.0,
            player_flash: 0.0,
            bind_swirl: 0.0,
            player_attack_anim: 0.0,
            enemy_attack_anim: 0.0,
            battle_vfx: None,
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
pub struct AnimatedGridRow {
    pub row: usize,
    pub cols: usize,
    pub rows: usize,
    pub fps: f32,
    pub phase: f32,
}

#[derive(Component)]
pub struct ChestProp {
    pub index: usize,
    pub progress: f32,
}

#[derive(Component)]
pub struct EmoteFloat {
    pub base_y: f32,
    pub phase: f32,
}

#[derive(Component)]
pub struct ButterflyParticle {
    pub base: Vec2,
    pub phase: f32,
    pub speed: f32,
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
pub struct HudElementBadgeImg;

#[derive(Component)]
pub struct HudNameText;

#[derive(Component)]
pub struct HudHpFill;

#[derive(Component)]
pub struct HudWickFill;

#[derive(Component)]
pub struct HudWicksBadgeText;

#[derive(Component)]
pub struct HudQuestText;

#[derive(Component)]
pub struct DialogueBoxRoot;

#[derive(Component)]
pub struct DialoguePortraitImg;

#[derive(Component)]
pub struct DialogueSpeakerText;

#[derive(Component)]
pub struct DialogueBodyText;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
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
pub struct BattleVfxSprite;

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
            shadow_oval: load_embedded_png(&mut images, include_bytes!("../../../assets/shadow_oval.png")),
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
            prop_shrine: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_shrine.png")),
            prop_shrine_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_shrine_emissive.png")),
            prop_lantern_arch: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_lantern_arch.png")),
            prop_lantern_arch_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_lantern_arch_emissive.png")),
            prop_stone_steps: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_stone_steps.png")),
            prop_signpost: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_signpost.png")),
            prop_wildflowers: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_wildflowers.png")),
            prop_barrels_crates: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_barrels_crates.png")),
            prop_glow_mushrooms: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_glow_mushrooms.png")),
            prop_glow_mushrooms_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_glow_mushrooms_emissive.png")),
            prop_crystal_cluster: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_crystal_cluster.png")),
            prop_crystal_cluster_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/prop_crystal_cluster_emissive.png")),
            rowan_4dir: load_embedded_png(&mut images, include_bytes!("../../../assets/rowan_4dir_sheet.png")),
            rowan_4dir_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/rowan_4dir_sheet_emissive.png")),
            rowan_actions: load_embedded_png(&mut images, include_bytes!("../../../assets/rowan_actions_sheet.png")),
            rowan_actions_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/rowan_actions_sheet_emissive.png")),
            npcs_anim: load_embedded_png(&mut images, include_bytes!("../../../assets/npcs_anim_sheet.png")),
            npcs_anim_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/npcs_anim_sheet_emissive.png")),
            kindreds_anim: load_embedded_png(&mut images, include_bytes!("../../../assets/kindreds_anim_sheet.png")),
            kindreds_anim_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/kindreds_anim_sheet_emissive.png")),
            bosses_anim: load_embedded_png(&mut images, include_bytes!("../../../assets/bosses_anim_sheet.png")),
            bosses_anim_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/bosses_anim_sheet_emissive.png")),
            vfx_elements_a: load_embedded_png(&mut images, include_bytes!("../../../assets/vfx_elements_a.png")),
            vfx_elements_b: load_embedded_png(&mut images, include_bytes!("../../../assets/vfx_elements_b.png")),
            vfx_combat_c: load_embedded_png(&mut images, include_bytes!("../../../assets/vfx_combat_c.png")),
            anim_brazier: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_brazier.png")),
            anim_brazier_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_brazier_emissive.png")),
            anim_reeds: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_reeds.png")),
            anim_lamppost: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_lamppost.png")),
            anim_lamppost_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_lamppost_emissive.png")),
            anim_wisp: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_wisp.png")),
            anim_chimney_smoke: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_chimney_smoke.png")),
            anim_butterfly: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_butterfly.png")),
            anim_pond_frog: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_pond_frog.png")),
            anim_campfire: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_campfire.png")),
            anim_campfire_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_campfire_emissive.png")),
            anim_chest_open: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_chest_open.png")),
            anim_chest_open_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/anim_chest_open_emissive.png")),
            arena_albedo: load_embedded_png(&mut images, include_bytes!("../../../assets/battle_arena.png")),
            arena_normal: load_embedded_png(&mut images, include_bytes!("../../../assets/battle_arena_normal.png")),
            arena_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/battle_arena_emissive.png")),
            portraits: [
                load_embedded_png(&mut images, include_bytes!("../../../assets/portrait_0.png")),
                load_embedded_png(&mut images, include_bytes!("../../../assets/portrait_1.png")),
                load_embedded_png(&mut images, include_bytes!("../../../assets/portrait_2.png")),
                load_embedded_png(&mut images, include_bytes!("../../../assets/portrait_3.png")),
                load_embedded_png(&mut images, include_bytes!("../../../assets/portrait_4.png")),
                load_embedded_png(&mut images, include_bytes!("../../../assets/portrait_5.png")),
            ],
            portrait_rowan: load_embedded_png(&mut images, include_bytes!("../../../assets/portrait_rowan.png")),
            portrait_mara: load_embedded_png(&mut images, include_bytes!("../../../assets/portrait_mara.png")),
            portrait_kael: load_embedded_png(&mut images, include_bytes!("../../../assets/portrait_kael.png")),
            portrait_bran: load_embedded_png(&mut images, include_bytes!("../../../assets/portrait_bran.png")),
            portrait_boss_stag: load_embedded_png(&mut images, include_bytes!("../../../assets/portrait_boss_stag.png")),
            portrait_boss_drake: load_embedded_png(&mut images, include_bytes!("../../../assets/portrait_boss_drake.png")),
            emote_exclaim: load_embedded_png(&mut images, include_bytes!("../../../assets/emote_exclaim.png")),
            emote_question: load_embedded_png(&mut images, include_bytes!("../../../assets/emote_question.png")),
            emote_ellipsis: load_embedded_png(&mut images, include_bytes!("../../../assets/emote_ellipsis.png")),
            emote_heart: load_embedded_png(&mut images, include_bytes!("../../../assets/emote_heart.png")),
            badges: [
                load_embedded_png(&mut images, include_bytes!("../../../assets/badge_ember.png")),
                load_embedded_png(&mut images, include_bytes!("../../../assets/badge_tide.png")),
                load_embedded_png(&mut images, include_bytes!("../../../assets/badge_bloom.png")),
                load_embedded_png(&mut images, include_bytes!("../../../assets/badge_gale.png")),
                load_embedded_png(&mut images, include_bytes!("../../../assets/badge_loam.png")),
                load_embedded_png(&mut images, include_bytes!("../../../assets/badge_frost.png")),
                load_embedded_png(&mut images, include_bytes!("../../../assets/badge_brass.png")),
                load_embedded_png(&mut images, include_bytes!("../../../assets/badge_dusk.png")),
            ],
            icon_soul_wick: load_embedded_png(&mut images, include_bytes!("../../../assets/icon_soul_wick.png")),
            icon_healing_herb: load_embedded_png(&mut images, include_bytes!("../../../assets/icon_healing_herb.png")),
            ui_dialogue_box: load_embedded_png(&mut images, include_bytes!("../../../assets/ui_dialogue_box.png")),
            ui_battle_menu: load_embedded_png(&mut images, include_bytes!("../../../assets/ui_battle_menu.png")),
            btn_up: load_embedded_png(&mut images, include_bytes!("../../../assets/btn_up.png")),
            btn_down: load_embedded_png(&mut images, include_bytes!("../../../assets/btn_down.png")),
            btn_left: load_embedded_png(&mut images, include_bytes!("../../../assets/btn_left.png")),
            btn_right: load_embedded_png(&mut images, include_bytes!("../../../assets/btn_right.png")),
            btn_lantern: load_embedded_png(&mut images, include_bytes!("../../../assets/btn_lantern.png")),
            btn_action: load_embedded_png(&mut images, include_bytes!("../../../assets/btn_action.png")),
        }
    }
}

fn strip_uv_rect(frame: usize, total_frames: usize) -> Vec4 {
    let w = 1.0 / (total_frames.max(1) as f32);
    Vec4::new((frame % total_frames.max(1)) as f32 * w, 0.0, w, 1.0)
}

fn grid_uv_rect(col: usize, row: usize, cols: usize, rows: usize) -> Vec4 {
    let w = 1.0 / (cols.max(1) as f32);
    let h = 1.0 / (rows.max(1) as f32);
    Vec4::new((col % cols.max(1)) as f32 * w, (row % rows.max(1)) as f32 * h, w, h)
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
    if (11..=15).contains(&col) && (1..=3).contains(&row) {
        return TileKind::Water;
    }
    if (7..=10).contains(&col) && (4..=6).contains(&row) {
        return TileKind::Cobble;
    }
    if (4..=6).contains(&col) && row == 5 {
        return TileKind::Cobble;
    }
    if (8..=9).contains(&col) && row >= 7 {
        return TileKind::Cobble;
    }
    if (7..=8).contains(&col) && (1..=3).contains(&row) {
        return TileKind::Cobble;
    }
    if (9..=10).contains(&col) && row == 2 {
        return TileKind::Cobble;
    }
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

    // New v0.4.0 interactive & modular prop footprints
    c.solids.push(Aabb2::from_center(SHRINE_POS.x, SHRINE_POS.y, 26.0, 20.0));
    c.solids.push(Aabb2::from_center(CAMPFIRE_POS.x, CAMPFIRE_POS.y, 20.0, 14.0));
    for &(cx, cy) in CHEST_POSITIONS.iter() {
        c.solids.push(Aabb2::from_center(cx, cy, 20.0, 14.0));
    }
    // Lantern Archway left & right wooden pillars (center passage walkable!)
    c.solids.push(Aabb2::from_center(BOSS_ARCH_POS.x - 42.0, BOSS_ARCH_POS.y, 14.0, 16.0));
    c.solids.push(Aabb2::from_center(BOSS_ARCH_POS.x + 42.0, BOSS_ARCH_POS.y, 14.0, 16.0));
    c.solids.push(Aabb2::from_center(-196.0, 118.0, 22.0, 16.0)); // Barrels & crates by cottage
    c.solids.push(Aabb2::from_center(468.0, -32.0, 22.0, 16.0));  // Resonant crystal cluster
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
            .add_systems(
                Update,
                handle_title_buttons.run_if(in_state(GameScreen::Title)),
            )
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
                    animate_world_wildlife_and_chests,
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
                    animate_grid_rows,
                ),
            );
    }
}

fn despawn_entities<T: Component>(mut commands: Commands, q: Query<Entity, With<T>>) {
    for entity in &q {
        commands.entity(entity).despawn_recursive();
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
            lantern_pos_radius: Vec4::new(PLAYER_SPAWN.x, PLAYER_SPAWN.y, 235.0, 0.0),
            lantern_color_ambient: Vec4::new(1.0, 0.72, 0.34, 1.18),
            beacon_pos_time: Vec4::new(BEACON_POS.x, BEACON_POS.y + 34.0, 0.0, 0.0),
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
    let mut proj = OrthographicProjection::default_2d();
    proj.scaling_mode = ScalingMode::FixedVertical {
        viewport_height: 360.0,
    };
    commands.spawn((
        Camera2d,
        proj,
        Transform::from_xyz(PLAYER_SPAWN.x, PLAYER_SPAWN.y, 100.0),
    ));

    // 1. Modular Seamless Ground Tiles (18x10 = 1152x640)
    let tile_mesh = meshes.add(Rectangle::new(TILE_SIZE + 0.5, TILE_SIZE + 0.5));
    let grass_mat = make_world_mat(&mut materials, assets.tile_grass.clone(), assets.flat_normal.clone(), assets.black_emissive.clone(), Vec4::new(0.0, 0.0, 1.0, 1.0), Vec4::ZERO);
    let cobble_mat = make_world_mat(&mut materials, assets.tile_cobble.clone(), assets.flat_normal.clone(), assets.black_emissive.clone(), Vec4::new(0.0, 0.0, 1.0, 1.0), Vec4::ZERO);
    let dirt_mat = make_world_mat(&mut materials, assets.tile_dirt.clone(), assets.flat_normal.clone(), assets.black_emissive.clone(), Vec4::new(0.0, 0.0, 1.0, 1.0), Vec4::ZERO);
    let water_mat = make_world_mat(&mut materials, assets.tile_water.clone(), assets.flat_normal.clone(), assets.black_emissive.clone(), Vec4::new(0.0, 0.0, 1.0, 1.0), Vec4::new(1.0, 0.0, 0.0, 0.0));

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
            commands.spawn((OverworldRoot, Mesh2d(tile_mesh.clone()), MeshMaterial2d(mat), Transform::from_xyz(cx, cy, 0.0)));
        }
    }

    // 2. Wooden Footbridge & Stone Steps (Walkable Ground Details)
    let bridge_mesh = meshes.add(Rectangle::new(172.0, 96.0));
    let bridge_mat = make_world_mat(&mut materials, assets.prop_bridge.clone(), assets.flat_normal.clone(), assets.black_emissive.clone(), Vec4::new(0.0, 0.0, 1.0, 1.0), Vec4::ZERO);
    for bpos in [BRIDGE_CENTER_A, BRIDGE_CENTER_B] {
        commands.spawn((OverworldRoot, Mesh2d(bridge_mesh.clone()), MeshMaterial2d(bridge_mat.clone()), Transform::from_xyz(bpos.x, bpos.y, 1.5)));
    }
    let steps_mesh = meshes.add(Rectangle::new(72.0, 52.0));
    let steps_mat = make_world_mat(&mut materials, assets.prop_stone_steps.clone(), assets.flat_normal.clone(), assets.black_emissive.clone(), Vec4::new(0.0, 0.0, 1.0, 1.0), Vec4::ZERO);
    commands.spawn((OverworldRoot, Mesh2d(steps_mesh), MeshMaterial2d(steps_mat), Transform::from_xyz(32.0, 154.0, 1.4)));

    // 3. Lanternwright Cottage + Animated Rising Chimney Smoke
    let cottage_mesh = meshes.add(Rectangle::new(196.0, 196.0));
    let cottage_mat = make_world_mat(&mut materials, assets.prop_cottage.clone(), assets.flat_normal.clone(), assets.prop_cottage_emissive.clone(), Vec4::new(0.0, 0.0, 1.0, 1.0), Vec4::ZERO);
    commands.spawn((OverworldRoot, Mesh2d(cottage_mesh), MeshMaterial2d(cottage_mat), Transform::from_xyz(-270.0, 178.0, y_sort_z(82.0))));

    let smoke_mesh = meshes.add(Rectangle::new(56.0, 56.0));
    let smoke_mat = make_world_mat(&mut materials, assets.anim_chimney_smoke.clone(), assets.flat_normal.clone(), assets.black_emissive.clone(), strip_uv_rect(0, 4), Vec4::ZERO);
    commands.spawn((
        OverworldRoot,
        AnimatedStrip { frames: 4, fps: 4.0, phase: 0.0 },
        Mesh2d(smoke_mesh),
        MeshMaterial2d(smoke_mat),
        Transform::from_xyz(-304.0, 266.0, y_sort_z(82.0) + 0.5),
    ));

    // Central Stone Beacon Brazier (4-frame animated flame)
    let brazier_mesh = meshes.add(Rectangle::new(78.0, 78.0));
    let brazier_mat = make_world_mat(&mut materials, assets.anim_brazier.clone(), assets.flat_normal.clone(), assets.anim_brazier_emissive.clone(), strip_uv_rect(0, 4), Vec4::ZERO);
    commands.spawn((
        OverworldRoot,
        AnimatedStrip { frames: 4, fps: 7.5, phase: 0.0 },
        Mesh2d(brazier_mesh),
        MeshMaterial2d(brazier_mat),
        Transform::from_xyz(BEACON_POS.x, BEACON_POS.y + 34.0, y_sort_z(BEACON_POS.y)),
    ));

    // 4. New v0.4.0 Landmarks: Mossy Healing Shrine, Boss Lantern Archway, Campfire, Barrels, Signpost, Crystals, Mushrooms & Wildflowers
    let shrine_mesh = meshes.add(Rectangle::new(78.0, 94.0));
    let shrine_mat = make_world_mat(&mut materials, assets.prop_shrine.clone(), assets.flat_normal.clone(), assets.prop_shrine_emissive.clone(), Vec4::new(0.0, 0.0, 1.0, 1.0), Vec4::ZERO);
    commands.spawn((OverworldRoot, Mesh2d(shrine_mesh), MeshMaterial2d(shrine_mat), Transform::from_xyz(SHRINE_POS.x, SHRINE_POS.y + 40.0, y_sort_z(SHRINE_POS.y))));
    commands.spawn((
        OverworldRoot,
        EmoteFloat { base_y: SHRINE_POS.y + 94.0, phase: 0.4 },
        Sprite { image: assets.emote_heart.clone(), custom_size: Some(Vec2::new(22.0, 22.0)), ..default() },
        Transform::from_xyz(SHRINE_POS.x, SHRINE_POS.y + 94.0, 23.0),
    ));

    let arch_mesh = meshes.add(Rectangle::new(118.0, 118.0));
    let arch_mat = make_world_mat(&mut materials, assets.prop_lantern_arch.clone(), assets.flat_normal.clone(), assets.prop_lantern_arch_emissive.clone(), Vec4::new(0.0, 0.0, 1.0, 1.0), Vec4::ZERO);
    commands.spawn((OverworldRoot, Mesh2d(arch_mesh), MeshMaterial2d(arch_mat), Transform::from_xyz(BOSS_ARCH_POS.x, BOSS_ARCH_POS.y + 46.0, y_sort_z(BOSS_ARCH_POS.y))));
    commands.spawn((
        OverworldRoot,
        EmoteFloat { base_y: BOSS_ARCH_POS.y + 112.0, phase: 1.1 },
        Sprite { image: assets.emote_exclaim.clone(), custom_size: Some(Vec2::new(24.0, 24.0)), ..default() },
        Transform::from_xyz(BOSS_ARCH_POS.x, BOSS_ARCH_POS.y + 112.0, 23.0),
    ));

    let camp_mesh = meshes.add(Rectangle::new(56.0, 56.0));
    let camp_mat = make_world_mat(&mut materials, assets.anim_campfire.clone(), assets.flat_normal.clone(), assets.anim_campfire_emissive.clone(), strip_uv_rect(0, 4), Vec4::ZERO);
    commands.spawn((
        OverworldRoot,
        AnimatedStrip { frames: 4, fps: 7.0, phase: 0.2 },
        Mesh2d(camp_mesh),
        MeshMaterial2d(camp_mat),
        Transform::from_xyz(CAMPFIRE_POS.x, CAMPFIRE_POS.y + 22.0, y_sort_z(CAMPFIRE_POS.y)),
    ));

    // Interactive Animated Treasure Chests (2 chests)
    let chest_mesh = meshes.add(Rectangle::new(48.0, 48.0));
    for (idx, &(cx, cy)) in CHEST_POSITIONS.iter().enumerate() {
        let chest_mat = make_world_mat(&mut materials, assets.anim_chest_open.clone(), assets.flat_normal.clone(), assets.anim_chest_open_emissive.clone(), strip_uv_rect(0, 4), Vec4::ZERO);
        commands.spawn((
            OverworldRoot,
            ChestProp { index: idx, progress: 0.0 },
            Mesh2d(chest_mesh.clone()),
            MeshMaterial2d(chest_mat),
            Transform::from_xyz(cx, cy + 18.0, y_sort_z(cy)),
        ));
    }

    // Scenic Modular Props: Barrels, Signpost, Wildflowers, Glowing Mushrooms & Violet Crystals
    let barrel_mesh = meshes.add(Rectangle::new(56.0, 50.0));
    let barrel_mat = make_world_mat(&mut materials, assets.prop_barrels_crates.clone(), assets.flat_normal.clone(), assets.black_emissive.clone(), Vec4::new(0.0, 0.0, 1.0, 1.0), Vec4::ZERO);
    commands.spawn((OverworldRoot, Mesh2d(barrel_mesh), MeshMaterial2d(barrel_mat), Transform::from_xyz(-196.0, 134.0, y_sort_z(118.0))));

    let sign_mesh = meshes.add(Rectangle::new(46.0, 56.0));
    let sign_mat = make_world_mat(&mut materials, assets.prop_signpost.clone(), assets.flat_normal.clone(), assets.black_emissive.clone(), Vec4::new(0.0, 0.0, 1.0, 1.0), Vec4::ZERO);
    commands.spawn((OverworldRoot, Mesh2d(sign_mesh), MeshMaterial2d(sign_mat), Transform::from_xyz(92.0, 148.0, y_sort_z(124.0))));

    let crystal_mesh = meshes.add(Rectangle::new(62.0, 62.0));
    let crystal_mat = make_world_mat(&mut materials, assets.prop_crystal_cluster.clone(), assets.flat_normal.clone(), assets.prop_crystal_cluster_emissive.clone(), Vec4::new(0.0, 0.0, 1.0, 1.0), Vec4::ZERO);
    commands.spawn((OverworldRoot, Mesh2d(crystal_mesh), MeshMaterial2d(crystal_mat), Transform::from_xyz(468.0, -8.0, y_sort_z(-32.0))));

    let mush_mesh = meshes.add(Rectangle::new(44.0, 38.0));
    let mush_mat = make_world_mat(&mut materials, assets.prop_glow_mushrooms.clone(), assets.flat_normal.clone(), assets.prop_glow_mushrooms_emissive.clone(), Vec4::new(0.0, 0.0, 1.0, 1.0), Vec4::ZERO);
    for &(mx, my) in &[(-380.0, 64.0), (144.0, 140.0), (438.0, 112.0)] {
        commands.spawn((OverworldRoot, Mesh2d(mush_mesh.clone()), MeshMaterial2d(mush_mat.clone()), Transform::from_xyz(mx, my + 12.0, y_sort_z(my))));
    }

    let flower_mesh = meshes.add(Rectangle::new(48.0, 42.0));
    let flower_mat = make_world_mat(&mut materials, assets.prop_wildflowers.clone(), assets.flat_normal.clone(), assets.black_emissive.clone(), Vec4::new(0.0, 0.0, 1.0, 1.0), Vec4::ZERO);
    for &(fx, fy) in &[(-240.0, -48.0), (-90.0, 118.0), (168.0, 82.0), (456.0, 24.0)] {
        commands.spawn((OverworldRoot, Mesh2d(flower_mesh.clone()), MeshMaterial2d(flower_mat.clone()), Transform::from_xyz(fx, fy + 10.0, 2.2)));
    }

    // Trees, Lampposts, Benches, Boulders, Fences & Animated Reeds
    let oak_mesh = meshes.add(Rectangle::new(152.0, 152.0));
    let oak_mat = make_world_mat(&mut materials, assets.prop_oak_tree.clone(), assets.flat_normal.clone(), assets.black_emissive.clone(), Vec4::new(0.0, 0.0, 1.0, 1.0), Vec4::new(0.0, 1.0, 0.0, 0.0));
    for &(tx, ty) in OAK_TREES {
        commands.spawn((OverworldRoot, Mesh2d(oak_mesh.clone()), MeshMaterial2d(oak_mat.clone()), Transform::from_xyz(tx, ty + 70.0, y_sort_z(ty))));
    }

    let pine_mesh = meshes.add(Rectangle::new(110.0, 152.0));
    let pine_mat = make_world_mat(&mut materials, assets.prop_pine_tree.clone(), assets.flat_normal.clone(), assets.black_emissive.clone(), Vec4::new(0.0, 0.0, 1.0, 1.0), Vec4::new(0.0, 1.0, 0.0, 0.0));
    for &(tx, ty) in PINE_TREES {
        commands.spawn((OverworldRoot, Mesh2d(pine_mesh.clone()), MeshMaterial2d(pine_mat.clone()), Transform::from_xyz(tx, ty + 70.0, y_sort_z(ty))));
    }

    let lamp_mesh = meshes.add(Rectangle::new(66.0, 82.0));
    for (idx, &(lx, ly)) in LAMPPOSTS.iter().enumerate() {
        let lamp_mat = make_world_mat(&mut materials, assets.anim_lamppost.clone(), assets.flat_normal.clone(), assets.anim_lamppost_emissive.clone(), strip_uv_rect(0, 2), Vec4::ZERO);
        commands.spawn((OverworldRoot, AnimatedStrip { frames: 2, fps: 2.6, phase: idx as f32 * 0.6 }, Mesh2d(lamp_mesh.clone()), MeshMaterial2d(lamp_mat), Transform::from_xyz(lx, ly + 38.0, y_sort_z(ly))));
    }

    let bench_mesh = meshes.add(Rectangle::new(64.0, 44.0));
    let bench_mat = make_world_mat(&mut materials, assets.prop_bench.clone(), assets.flat_normal.clone(), assets.black_emissive.clone(), Vec4::new(0.0, 0.0, 1.0, 1.0), Vec4::ZERO);
    for &(bx, by) in BENCHES {
        commands.spawn((OverworldRoot, Mesh2d(bench_mesh.clone()), MeshMaterial2d(bench_mat.clone()), Transform::from_xyz(bx, by + 18.0, y_sort_z(by))));
    }

    let boulder_mesh = meshes.add(Rectangle::new(50.0, 42.0));
    let boulder_mat = make_world_mat(&mut materials, assets.prop_boulder.clone(), assets.flat_normal.clone(), assets.black_emissive.clone(), Vec4::new(0.0, 0.0, 1.0, 1.0), Vec4::ZERO);
    for &(rx, ry) in BOULDERS {
        commands.spawn((OverworldRoot, Mesh2d(boulder_mesh.clone()), MeshMaterial2d(boulder_mat.clone()), Transform::from_xyz(rx, ry + 16.0, y_sort_z(ry))));
    }

    let fence_mesh = meshes.add(Rectangle::new(82.0, 42.0));
    let fence_mat = make_world_mat(&mut materials, assets.prop_fence.clone(), assets.flat_normal.clone(), assets.black_emissive.clone(), Vec4::new(0.0, 0.0, 1.0, 1.0), Vec4::ZERO);
    for &(fx, fy) in FENCES {
        commands.spawn((OverworldRoot, Mesh2d(fence_mesh.clone()), MeshMaterial2d(fence_mat.clone()), Transform::from_xyz(fx, fy + 16.0, y_sort_z(fy))));
    }

    let reed_mesh = meshes.add(Rectangle::new(66.0, 66.0));
    for (idx, &(rx, ry)) in REED_CLUMPS.iter().enumerate() {
        let reed_mat = make_world_mat(&mut materials, assets.anim_reeds.clone(), assets.flat_normal.clone(), assets.black_emissive.clone(), strip_uv_rect(idx % 4, 4), Vec4::ZERO);
        commands.spawn((OverworldRoot, AnimatedStrip { frames: 4, fps: 3.4, phase: idx as f32 * 0.45 }, Mesh2d(reed_mesh.clone()), MeshMaterial2d(reed_mat), Transform::from_xyz(rx, ry + 26.0, y_sort_z(ry))));
    }

    // 5. Animated NPCs (3x4 Studio Spritesheet) + Floating Emote Bubbles
    let npc_mesh = meshes.add(Rectangle::new(58.0, 58.0));
    for (idx, npc) in WORLD_NPCS.iter().enumerate() {
        let mat = make_world_mat(
            &mut materials,
            assets.npcs_anim.clone(),
            assets.flat_normal.clone(),
            assets.npcs_anim_emissive.clone(),
            grid_uv_rect(0, npc.row_idx, 4, 3),
            Vec4::ZERO,
        );
        commands.spawn((
            OverworldRoot,
            Sprite { image: assets.shadow_oval.clone(), custom_size: Some(Vec2::new(34.0, 14.0)), ..default() },
            Transform::from_xyz(npc.pos.x, npc.pos.y - 2.0, 2.0),
        ));
        commands.spawn((
            OverworldRoot,
            AnimatedGridRow { row: npc.row_idx, cols: 4, rows: 3, fps: 3.2, phase: idx as f32 * 0.7 },
            Mesh2d(npc_mesh.clone()),
            MeshMaterial2d(mat),
            Transform::from_xyz(npc.pos.x, npc.pos.y + 26.0, y_sort_z(npc.pos.y))
                .with_scale(Vec3::new(if npc.flip_x { -1.0 } else { 1.0 }, 1.0, 1.0)),
        ));
        let emote_img = match idx {
            0 => assets.emote_heart.clone(),
            1 => assets.emote_exclaim.clone(),
            _ => assets.emote_question.clone(),
        };
        commands.spawn((
            OverworldRoot,
            EmoteFloat { base_y: npc.pos.y + 62.0, phase: idx as f32 * 1.1 },
            Sprite { image: emote_img, custom_size: Some(Vec2::new(20.0, 20.0)), ..default() },
            Transform::from_xyz(npc.pos.x, npc.pos.y + 62.0, 23.0),
        ));
    }

    // 6. Rowan (4-Direction Animated Sheet + Action Pose Swap)
    commands.spawn((
        OverworldRoot,
        PlayerShadow,
        Sprite { image: assets.shadow_oval.clone(), custom_size: Some(Vec2::new(36.0, 15.0)), ..default() },
        Transform::from_xyz(PLAYER_SPAWN.x, PLAYER_SPAWN.y - 2.0, 2.0),
    ));

    let rowan_mesh = meshes.add(Rectangle::new(62.0, 62.0));
    let rowan_mat = make_world_mat(
        &mut materials,
        assets.rowan_4dir.clone(),
        assets.flat_normal.clone(),
        assets.rowan_4dir_emissive.clone(),
        grid_uv_rect(0, 0, 4, 4),
        Vec4::ZERO,
    );
    commands.spawn((
        OverworldRoot,
        PlayerSprite,
        Mesh2d(rowan_mesh),
        MeshMaterial2d(rowan_mat),
        Transform::from_xyz(PLAYER_SPAWN.x, PLAYER_SPAWN.y + 26.0, y_sort_z(PLAYER_SPAWN.y)),
    ));

    // 7. Living Ambient Wildlife: Fluttering Blue Butterflies, Hopping Pond Frogs & Golden Fairy Wisps
    let bfly_mesh = meshes.add(Rectangle::new(24.0, 24.0));
    for (i, &(bx, by)) in [(-236.0, -32.0), (-82.0, 132.0), (176.0, 96.0), (464.0, 38.0)].iter().enumerate() {
        let bmat = make_world_mat(&mut materials, assets.anim_butterfly.clone(), assets.flat_normal.clone(), assets.black_emissive.clone(), strip_uv_rect(i % 4, 4), Vec4::ZERO);
        commands.spawn((
            OverworldRoot,
            ButterflyParticle { base: Vec2::new(bx, by), phase: i as f32 * 1.3, speed: 1.15 + i as f32 * 0.15 },
            AnimatedStrip { frames: 4, fps: 9.0, phase: i as f32 * 0.5 },
            Mesh2d(bfly_mesh.clone()),
            MeshMaterial2d(bmat),
            Transform::from_xyz(bx, by, 21.5),
        ));
    }

    let frog_mesh = meshes.add(Rectangle::new(28.0, 28.0));
    for (i, &(fx, fy)) in [(152.0, -78.0), (392.0, -218.0)].iter().enumerate() {
        let fmat = make_world_mat(&mut materials, assets.anim_pond_frog.clone(), assets.flat_normal.clone(), assets.black_emissive.clone(), strip_uv_rect(0, 4), Vec4::ZERO);
        commands.spawn((
            OverworldRoot,
            AnimatedStrip { frames: 4, fps: 2.8, phase: i as f32 * 1.7 },
            Mesh2d(frog_mesh.clone()),
            MeshMaterial2d(fmat),
            Transform::from_xyz(fx, fy + 10.0, y_sort_z(fy)),
        ));
    }

    let wisp_mesh = meshes.add(Rectangle::new(18.0, 18.0));
    for i in 0..12 {
        let fx = -440.0 + ((i * 97) % 880) as f32;
        let fy = -220.0 + ((i * 67) % 440) as f32;
        let wisp_mat = make_world_mat(&mut materials, assets.anim_wisp.clone(), assets.flat_normal.clone(), assets.anim_wisp.clone(), strip_uv_rect(i % 2, 2), Vec4::ZERO);
        commands.spawn((
            OverworldRoot,
            WispParticle { base: Vec2::new(fx, fy), phase: i as f32 * 0.85, speed: 0.65 + (i % 4) as f32 * 0.18 },
            AnimatedStrip { frames: 2, fps: 6.0, phase: i as f32 * 0.3 },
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

// ── ORIGINAL FANTASY HUD, PORTRAIT DIALOGUE & RETRO PIXELATED CONTROLLER ─────
fn spawn_overworld_ui(mut commands: Commands, assets: Res<StudioAssets>, game: Res<GameData>) {
    let lead_id = game.lead().species_id.min(5);
    let badge_idx = element_badge_index(game.lead().species().element);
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
                // Left: Soul-Lantern Spirit Crest + Elemental Badge
                top.spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(8.0),
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.07, 0.08, 0.14, 0.86)),
                    BorderColor(Color::srgb(0.84, 0.68, 0.36)),
                ))
                .with_children(|crest| {
                    crest.spawn((
                        HudPortraitImg,
                        ImageNode::new(assets.portraits[lead_id].clone()),
                        Node { width: Val::Px(42.0), height: Val::Px(42.0), ..default() },
                    ));
                    crest.spawn((
                        HudElementBadgeImg,
                        ImageNode::new(assets.badges[badge_idx].clone()),
                        Node { width: Val::Px(28.0), height: Val::Px(28.0), ..default() },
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
                                TextFont { font_size: 13.5, ..default() },
                                TextColor(Color::srgb(1.0, 0.92, 0.72)),
                            ));
                            info.spawn((
                                Node { width: Val::Px(122.0), height: Val::Px(7.0), ..default() },
                                BackgroundColor(Color::srgba(0.18, 0.20, 0.28, 0.95)),
                            ))
                            .with_children(|track| {
                                track.spawn((
                                    HudHpFill,
                                    Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                                    BackgroundColor(Color::srgb(0.28, 0.84, 0.52)),
                                ));
                            });
                            info.spawn((
                                Node { width: Val::Px(122.0), height: Val::Px(5.0), ..default() },
                                BackgroundColor(Color::srgba(0.18, 0.20, 0.28, 0.95)),
                            ))
                            .with_children(|track| {
                                track.spawn((
                                    HudWickFill,
                                    Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                                    BackgroundColor(Color::srgb(1.0, 0.74, 0.26)),
                                ));
                            });
                        });
                });

                // Right: Location, Soul Wicks, Herbs & Live Quest Goal
                top.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::FlexEnd,
                        row_gap: Val::Px(2.0),
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.07, 0.08, 0.14, 0.84)),
                    BorderColor(Color::srgb(0.84, 0.68, 0.36)),
                ))
                .with_children(|rib| {
                    rib.spawn((
                        Text::new("Oakhaven Fen"),
                        TextFont { font_size: 14.0, ..default() },
                        TextColor(Color::srgb(1.0, 0.88, 0.56)),
                    ));
                    rib.spawn((
                        HudWicksBadgeText,
                        Text::new("Wicks: 6 | Herbs: 2 | Spirits: 1"),
                        TextFont { font_size: 11.5, ..default() },
                        TextColor(Color::srgb(0.76, 0.86, 0.94)),
                    ));
                    rib.spawn((
                        HudQuestText,
                        Text::new("Goal: Challenge North Arch Guardian (0/3)"),
                        TextFont { font_size: 11.0, ..default() },
                        TextColor(Color::srgb(0.68, 0.94, 0.74)),
                    ));
                });
            });

            // CENTER-BOTTOM ORNATE PORTRAIT DIALOGUE BOX
            root.spawn((
                DialogueBoxRoot,
                Visibility::Hidden,
                Node {
                    width: Val::Percent(72.0),
                    align_self: AlignSelf::Center,
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(12.0),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.06, 0.07, 0.13, 0.94)),
                BorderColor(Color::srgb(0.95, 0.78, 0.40)),
            ))
            .with_children(|dlg| {
                dlg.spawn((
                    DialoguePortraitImg,
                    ImageNode::new(assets.portrait_rowan.clone()),
                    Node { width: Val::Px(58.0), height: Val::Px(58.0), ..default() },
                ));
                dlg.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    flex_shrink: 1.0,
                    row_gap: Val::Px(3.0),
                    ..default()
                })
                .with_children(|txt_col| {
                    txt_col.spawn((
                        DialogueSpeakerText,
                        Text::new(""),
                        TextFont { font_size: 14.5, ..default() },
                        TextColor(Color::srgb(1.0, 0.82, 0.40)),
                    ));
                    txt_col.spawn((
                        DialogueBodyText,
                        Text::new(""),
                        TextFont { font_size: 13.0, ..default() },
                        TextColor(Color::srgb(0.94, 0.95, 0.98)),
                    ));
                });
            });

            // BOTTOM CONTROLS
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
    assets: Res<StudioAssets>,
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

    // Soul-Lantern Pulse + Rowan Lantern Raise Action + Spirit Cycling
    if input.lantern_pressed {
        game.lantern_pulse = 1.0;
        game.rowan_action_timer = 0.65;
        if game.party.len() > 1 {
            game.lead_idx = (game.lead_idx + 1) % game.party.len();
        }
    }
    game.lantern_pulse = (game.lantern_pulse - dt * 1.4).max(0.0);
    game.rowan_action_timer = (game.rowan_action_timer - dt).max(0.0);

    // Handle Interaction (Dialogue / Treasure Chests / Healing Shrine / North Boss Arch / Beacon / NPCs)
    if input.interact_pressed {
        if let Some((_, _, _, trigger)) = game.active_dialogue.take() {
            match trigger {
                DialogueTrigger::RivalBattle => {
                    let foe_id = match game.lead().species_id {
                        0 => 1,
                        1 => 2,
                        _ => 0,
                    };
                    let seed = game.rng_counter.wrapping_add(17);
                    game.active_boss_id = None;
                    game.battle = Some(BattleState::new(foe_id, 5, true, seed));
                    next_state.set(GameScreen::Battle);
                }
                DialogueTrigger::BossBattle(boss_id) => {
                    let (sp, lv) = match boss_id {
                        0 => (2usize, 6u8), // Hollow Stag (Bloom Guardian)
                        1 => (5usize, 7u8), // Umbral Moth (Dusk Warden)
                        _ => (0usize, 8u8), // Cinder Drake (Ember Sovereign)
                    };
                    let mut st = BattleState::new(sp, lv, true, game.rng_counter.wrapping_add(99));
                    st.enemy.max_hp = st.enemy.max_hp.saturating_add(40 + (boss_id as u16) * 20);
                    st.enemy.hp = st.enemy.max_hp;
                    st.log = format!("{} descends into the shrine! Hold your lantern steady!", boss_display_name(boss_id));
                    game.active_boss_id = Some(boss_id);
                    game.battle = Some(st);
                    next_state.set(GameScreen::Battle);
                }
                DialogueTrigger::None => {}
            }
            return;
        }

        // Check Interactive Treasure Chests
        for (idx, &(cx, cy)) in CHEST_POSITIONS.iter().enumerate() {
            if game.player_pos.distance(Vec2::new(cx, cy)) < 68.0 {
                if !game.chests_opened[idx] {
                    game.chests_opened[idx] = true;
                    game.lantern_pulse = 0.85;
                    if idx == 0 {
                        game.wicks = game.wicks.saturating_add(3);
                        game.active_dialogue = Some((
                            "Mossy Treasure Chest".to_string(),
                            "You pried open the ancient orchard chest and found +3 Golden Soul Wicks!".to_string(),
                            SpeakerPortrait::Rowan,
                            DialogueTrigger::None,
                        ));
                    } else {
                        game.herbs = game.herbs.saturating_add(2);
                        for k in &mut game.party {
                            k.heal_full();
                        }
                        game.active_dialogue = Some((
                            "Crystal Clearing Chest".to_string(),
                            "Warm lantern pollen spills out! Found +2 Fen Healing Herbs and restored your spirits.".to_string(),
                            SpeakerPortrait::Rowan,
                            DialogueTrigger::None,
                        ));
                    }
                } else {
                    game.active_dialogue = Some((
                        "Empty Chest".to_string(),
                        "Only a faint golden shimmer remains inside.".to_string(),
                        SpeakerPortrait::Rowan,
                        DialogueTrigger::None,
                    ));
                }
                return;
            }
        }

        // Check North Lantern Archway (Mythic Boss Guardian Trials)
        if game.player_pos.distance(BOSS_ARCH_POS) < 82.0 {
            let next_boss = (game.bosses_defeated as usize).min(2);
            let (portrait, intro) = match next_boss {
                0 => (
                    SpeakerPortrait::BossStag,
                    "The Lantern Archway hums! The Hollow Stag steps from the mist. Press Action to challenge the Act I Guardian!",
                ),
                1 => (
                    SpeakerPortrait::BossStag,
                    "Twilight deepens beyond the arch! The Umbral Moth spreads its rune-lit wings. Press Action to duel!",
                ),
                _ => (
                    SpeakerPortrait::BossDrake,
                    "Ancient embers roar across the stones! The Cinder Drake awaits your Soul-Lantern. Press Action to face the Sovereign!",
                ),
            };
            game.active_dialogue = Some((
                boss_display_name(next_boss).to_string(),
                intro.to_string(),
                portrait,
                DialogueTrigger::BossBattle(next_boss),
            ));
            return;
        }

        // Check Eastern Mossy Sanctuary Shrine (Full Party Heal + Herb Refill)
        if game.player_pos.distance(SHRINE_POS) < 78.0 {
            for k in &mut game.party {
                k.heal_full();
            }
            game.wicks = game.wicks.max(6);
            game.herbs = game.herbs.max(2);
            game.lantern_pulse = 1.0;
            game.rowan_action_timer = 0.65;
            game.active_dialogue = Some((
                "Sanctuary Waystone".to_string(),
                "Emerald runes glow softly. Your spirits are fully healed, and your Soul Wicks & Healing Herbs are replenished!".to_string(),
                SpeakerPortrait::Rowan,
                DialogueTrigger::None,
            ));
            return;
        }

        // Check Central Oakhaven Beacon
        if game.player_pos.distance(BEACON_POS) < 76.0 {
            for k in &mut game.party {
                k.heal_full();
            }
            game.wicks = game.wicks.max(6);
            game.lantern_pulse = 1.0;
            game.rowan_action_timer = 0.65;
            game.active_dialogue = Some((
                "Oakhaven Beacon".to_string(),
                "Warm golden hearthlight surges through your Soul-Lantern. Your spirits are fully restored!".to_string(),
                SpeakerPortrait::Rowan,
                DialogueTrigger::None,
            ));
            return;
        }

        // Check NPCs
        for wnpc in WORLD_NPCS.iter() {
            if game.player_pos.distance(wnpc.pos) < 74.0 {
                let npc = &NPCS[wnpc.core_npc_idx];
                if npc.heals {
                    for k in &mut game.party {
                        k.heal_full();
                    }
                    game.wicks = game.wicks.max(6);
                    game.lantern_pulse = 1.0;
                }
                let trig = if npc.triggers_rival_battle {
                    DialogueTrigger::RivalBattle
                } else {
                    DialogueTrigger::None
                };
                game.active_dialogue = Some((
                    npc.name.to_string(),
                    npc.dialogue.to_string(),
                    wnpc.portrait,
                    trig,
                ));
                return;
            }
        }
    }

    if game.active_dialogue.is_some() {
        game.is_moving = false;
        return;
    }

    // Smooth 4-Direction Movement with Exact Per-Prop & Water Collisions
    let speed = 124.0;
    let delta = input.move_vec * speed * dt;
    game.is_moving = delta.length_squared() > 0.001;

    if game.is_moving {
        if delta.x.abs() >= delta.y.abs() {
            game.facing = if delta.x < 0.0 { FacingDir::Left } else { FacingDir::Right };
        } else {
            game.facing = if delta.y > 0.0 { FacingDir::Up } else { FacingDir::Down };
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
                game.rng_counter = game.rng_counter.wrapping_mul(1664525).wrapping_add(1013904223);
                if (game.rng_counter % 100) < 34 {
                    let wild_pool = [3usize, 4, 5, 1, 2];
                    let sp = wild_pool[(game.rng_counter as usize / 7) % wild_pool.len()];
                    let lv = 4 + ((game.rng_counter % 3) as u8);
                    game.active_boss_id = None;
                    game.battle = Some(BattleState::new(sp, lv, false, game.rng_counter));
                    next_state.set(GameScreen::Battle);
                    return;
                }
            }
        }
    } else {
        game.walk_cycle = 0.0;
    }

    // Update Rowan's 4-Dir Walk Sheet OR Lantern-Raise Action Sheet
    let z_depth = y_sort_z(game.player_pos.y);
    let bob_y = if game.is_moving {
        (game.walk_cycle * std::f32::consts::PI).sin().abs() * 1.6
    } else {
        (time.elapsed_secs() * 2.4).sin() * 0.8
    };

    if let Ok((mut pt, mat_h)) = player_q.get_single_mut() {
        pt.translation.x = game.player_pos.x;
        pt.translation.y = game.player_pos.y + 26.0 + bob_y;
        pt.translation.z = z_depth;
        pt.scale.x = 1.0; // True 4-dir art — no horizontal flip needed!
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            if game.rowan_action_timer > 0.0 {
                let frac = 1.0 - (game.rowan_action_timer / 0.65).clamp(0.0, 1.0);
                let col = ((frac * 4.0) as usize).min(3);
                mat.albedo = assets.rowan_actions.clone();
                mat.emissive = assets.rowan_actions_emissive.clone();
                mat.params.uv_rect = grid_uv_rect(col, 0, 4, 4);
            } else {
                let col = if game.is_moving { (game.walk_cycle as usize) % 4 } else { 0 };
                mat.albedo = assets.rowan_4dir.clone();
                mat.emissive = assets.rowan_4dir_emissive.clone();
                mat.params.uv_rect = grid_uv_rect(col, game.facing.row(), 4, 4);
            }
        }
    }
    if let Ok(mut st) = shadow_q.get_single_mut() {
        st.translation.x = game.player_pos.x;
        st.translation.y = game.player_pos.y - 2.0;
        st.translation.z = 2.0;
    }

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
    mut portrait_q: Query<&mut ImageNode, (With<HudPortraitImg>, Without<HudElementBadgeImg>, Without<DialoguePortraitImg>)>,
    mut el_badge_q: Query<&mut ImageNode, (With<HudElementBadgeImg>, Without<HudPortraitImg>, Without<DialoguePortraitImg>)>,
    mut dlg_port_q: Query<&mut ImageNode, (With<DialoguePortraitImg>, Without<HudPortraitImg>, Without<HudElementBadgeImg>)>,
    mut name_q: Query<&mut Text, (With<HudNameText>, Without<HudWicksBadgeText>, Without<HudQuestText>, Without<DialogueSpeakerText>, Without<DialogueBodyText>)>,
    mut hp_q: Query<&mut Node, (With<HudHpFill>, Without<HudWickFill>)>,
    mut wick_q: Query<&mut Node, (With<HudWickFill>, Without<HudHpFill>)>,
    mut badge_q: Query<&mut Text, (With<HudWicksBadgeText>, Without<HudNameText>, Without<HudQuestText>, Without<DialogueSpeakerText>, Without<DialogueBodyText>)>,
    mut quest_q: Query<&mut Text, (With<HudQuestText>, Without<HudNameText>, Without<HudWicksBadgeText>, Without<DialogueSpeakerText>, Without<DialogueBodyText>)>,
    mut dlg_box_q: Query<&mut Visibility, With<DialogueBoxRoot>>,
    mut dlg_spk_q: Query<&mut Text, (With<DialogueSpeakerText>, Without<HudNameText>, Without<HudWicksBadgeText>, Without<HudQuestText>, Without<DialogueBodyText>)>,
    mut dlg_body_q: Query<&mut Text, (With<DialogueBodyText>, Without<HudNameText>, Without<HudWicksBadgeText>, Without<HudQuestText>, Without<DialogueSpeakerText>)>,
) {
    let lead = game.lead();
    let sp = lead.species();

    if let Ok(mut img) = portrait_q.get_single_mut() {
        img.image = assets.portraits[lead.species_id.min(5)].clone();
    }
    if let Ok(mut img) = el_badge_q.get_single_mut() {
        img.image = assets.badges[element_badge_index(sp.element)].clone();
    }
    if let Ok(mut txt) = name_q.get_single_mut() {
        **txt = format!("{}  Lv.{}  |  {}", sp.name, lead.level, sp.element.name());
    }
    if let Ok(mut hp_node) = hp_q.get_single_mut() {
        let pct = (lead.hp as f32 / lead.max_hp.max(1) as f32 * 100.0).clamp(0.0, 100.0);
        hp_node.width = Val::Percent(pct);
    }
    if let Ok(mut wick_node) = wick_q.get_single_mut() {
        let pct = (game.wicks as f32 / 9.0 * 100.0).clamp(0.0, 100.0);
        wick_node.width = Val::Percent(pct);
    }
    if let Ok(mut btxt) = badge_q.get_single_mut() {
        **btxt = format!("Wicks: {} | Herbs: {} | Spirits: {}", game.wicks, game.herbs, game.party.len());
    }
    if let Ok(mut qtxt) = quest_q.get_single_mut() {
        **qtxt = if game.bosses_defeated >= 3 {
            "Oakhaven Fen Saved! All 3 Guardians Cleared".to_string()
        } else {
            format!("Goal: North Arch Trial ({}/3 Guardians)", game.bosses_defeated)
        };
    }

    if let Ok(mut vis) = dlg_box_q.get_single_mut() {
        if let Some((speaker, body, portrait, _)) = &game.active_dialogue {
            *vis = Visibility::Visible;
            if let Ok(mut pimg) = dlg_port_q.get_single_mut() {
                pimg.image = assets.speaker_portrait(*portrait);
            }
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

fn update_world_shaders_and_animations(
    time: Res<Time>,
    state: Res<State<GameScreen>>,
    game: Res<GameData>,
    mut materials: ResMut<Assets<LanternWorldMaterial>>,
) {
    let t = time.elapsed_secs();
    let in_battle = *state.get() == GameScreen::Battle;
    let lead_color = game.lead().species().element.lantern_rgb();
    let l_rad = 225.0 + game.lantern_pulse * 110.0;

    for (_, mat) in materials.iter_mut() {
        if mat.params.beacon_pos_time.w < 0.5 && !in_battle {
            mat.params.lantern_pos_radius = Vec4::new(
                game.player_pos.x,
                game.player_pos.y + 22.0,
                l_rad,
                game.lantern_pulse,
            );
            mat.params.lantern_color_ambient = Vec4::new(lead_color[0], lead_color[1], lead_color[2], 1.18);
            mat.params.beacon_pos_time = Vec4::new(BEACON_POS.x, BEACON_POS.y + 34.0, t, 0.0);
        } else if mat.params.beacon_pos_time.w > 0.5 {
            mat.params.beacon_pos_time.z = t;
            mat.params.lantern_color_ambient = Vec4::new(lead_color[0], lead_color[1], lead_color[2], 1.0);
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

fn animate_grid_rows(
    time: Res<Time>,
    q: Query<(&AnimatedGridRow, &MeshMaterial2d<LanternWorldMaterial>)>,
    mut materials: ResMut<Assets<LanternWorldMaterial>>,
) {
    let t = time.elapsed_secs();
    for (grid, mat_h) in &q {
        let col = ((t * grid.fps + grid.phase) as usize) % grid.cols.max(1);
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            mat.params.uv_rect = grid_uv_rect(col, grid.row, grid.cols, grid.rows);
        }
    }
}

fn animate_world_wildlife_and_chests(
    time: Res<Time>,
    game: Res<GameData>,
    mut materials: ResMut<Assets<LanternWorldMaterial>>,
    mut chest_q: Query<(&mut ChestProp, &MeshMaterial2d<LanternWorldMaterial>)>,
    mut emote_q: Query<(&EmoteFloat, &mut Transform), (Without<ButterflyParticle>, Without<WispParticle>)>,
    mut bfly_q: Query<(&ButterflyParticle, &mut Transform), (Without<EmoteFloat>, Without<WispParticle>)>,
    mut wisp_q: Query<(&WispParticle, &mut Transform), (Without<EmoteFloat>, Without<ButterflyParticle>)>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();

    for (mut chest, mat_h) in &mut chest_q {
        if game.chests_opened[chest.index] {
            chest.progress = (chest.progress + dt * 5.0).min(3.0);
        }
        let frame = (chest.progress as usize).min(3);
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            mat.params.uv_rect = strip_uv_rect(frame, 4);
        }
    }

    for (em, mut tr) in &mut emote_q {
        tr.translation.y = em.base_y + (t * 3.2 + em.phase).sin() * 3.5;
    }

    for (bf, mut tr) in &mut bfly_q {
        let dx = (t * bf.speed + bf.phase).sin() * 22.0;
        let dy = (t * bf.speed * 1.6 + bf.phase).cos() * 14.0;
        tr.translation.x = bf.base.x + dx;
        tr.translation.y = bf.base.y + dy;
        tr.scale.x = if (t * bf.speed + bf.phase).cos() >= 0.0 { 1.0 } else { -1.0 };
    }

    for (wisp, mut tr) in &mut wisp_q {
        tr.translation.x = wisp.base.x + (t * wisp.speed + wisp.phase).sin() * 18.0;
        tr.translation.y = wisp.base.y + (t * wisp.speed * 1.25 + wisp.phase).cos() * 12.0;
        let pulse = 0.85 + ((t * 3.0 + wisp.phase).sin() * 0.5 + 0.5) * 0.30;
        tr.scale = Vec3::splat(pulse);
    }
}

// ── ATMOSPHERIC SHRINE BATTLE SCENE (ANIMATED KINDREDS, BOSSES & 8-ELEMENT VFX) ─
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
    commands.spawn((BattleRoot, Mesh2d(arena_mesh), MeshMaterial2d(arena_mat), Transform::from_xyz(0.0, 0.0, 35.0)));

    // Player Kindred (6x4 Animated Battle Sheet)
    let p_mesh = meshes.add(Rectangle::new(136.0, 136.0));
    let p_mat = materials.add(LanternWorldMaterial {
        params: LanternUniforms {
            lantern_pos_radius: Vec4::new(0.0, 0.0, 200.0, 0.0),
            lantern_color_ambient: Vec4::new(1.0, 0.80, 0.40, 1.0),
            beacon_pos_time: Vec4::new(0.0, 0.0, 0.0, 1.0),
            uv_rect: grid_uv_rect(0, lead.species_id.min(5), 4, 6),
            flags_fx: Vec4::ZERO,
        },
        albedo: assets.kindreds_anim.clone(),
        normal: assets.flat_normal.clone(),
        emissive: assets.kindreds_anim_emissive.clone(),
    });
    commands.spawn((BattleRoot, BattlePlayerSprite, Mesh2d(p_mesh), MeshMaterial2d(p_mat), Transform::from_xyz(-138.0, -24.0, 38.0)));

    // Enemy Kindred OR Mythic Boss (3x4 Boss Sheet!)
    let (e_size, e_albedo, e_emissive, e_uv) = if let Some(boss_id) = game.active_boss_id {
        (
            184.0,
            assets.bosses_anim.clone(),
            assets.bosses_anim_emissive.clone(),
            grid_uv_rect(0, boss_id.min(2), 4, 3),
        )
    } else {
        (
            136.0,
            assets.kindreds_anim.clone(),
            assets.kindreds_anim_emissive.clone(),
            grid_uv_rect(0, battle.enemy.species_id.min(5), 4, 6),
        )
    };
    let e_mesh = meshes.add(Rectangle::new(e_size, e_size));
    let e_mat = materials.add(LanternWorldMaterial {
        params: LanternUniforms {
            lantern_pos_radius: Vec4::new(0.0, 0.0, 200.0, 0.0),
            lantern_color_ambient: Vec4::new(0.55, 0.86, 1.0, 1.0),
            beacon_pos_time: Vec4::new(0.0, 0.0, 0.0, 1.0),
            uv_rect: e_uv,
            flags_fx: Vec4::ZERO,
        },
        albedo: e_albedo,
        normal: assets.flat_normal.clone(),
        emissive: e_emissive,
    });
    commands.spawn((
        BattleRoot,
        BattleEnemySprite,
        Mesh2d(e_mesh),
        MeshMaterial2d(e_mat),
        Transform::from_xyz(136.0, 24.0, 38.0).with_scale(Vec3::new(-1.0, 1.0, 1.0)),
    ));

    // Animated Elemental Battle VFX Overlay Sprite (hidden until spell/bind/heal triggers)
    let vfx_mesh = meshes.add(Rectangle::new(164.0, 164.0));
    let vfx_mat = materials.add(LanternWorldMaterial {
        params: LanternUniforms {
            lantern_pos_radius: Vec4::new(0.0, 0.0, 260.0, 0.0),
            lantern_color_ambient: Vec4::new(1.0, 1.0, 1.0, 1.0),
            beacon_pos_time: Vec4::new(0.0, 0.0, 0.0, 1.0),
            uv_rect: grid_uv_rect(0, 0, 4, 4),
            flags_fx: Vec4::ZERO,
        },
        albedo: assets.vfx_elements_a.clone(),
        normal: assets.flat_normal.clone(),
        emissive: assets.vfx_elements_a.clone(),
    });
    commands.spawn((
        BattleRoot,
        BattleVfxSprite,
        Visibility::Hidden,
        Mesh2d(vfx_mesh),
        MeshMaterial2d(vfx_mat),
        Transform::from_xyz(136.0, 24.0, 42.0),
    ));

    let enemy_title = if let Some(boss_id) = game.active_boss_id {
        boss_display_name(boss_id).to_string()
    } else {
        battle.enemy.species().name.to_string()
    };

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
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(8.0),
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.08, 0.14, 0.88)),
                    BorderColor(Color::srgb(0.45, 0.86, 0.62)),
                ))
                .with_children(|b| {
                    b.spawn((
                        ImageNode::new(assets.badges[element_badge_index(lead.species().element)].clone()),
                        Node { width: Val::Px(26.0), height: Val::Px(26.0), ..default() },
                    ));
                    b.spawn((
                        BattlePlayerHudText,
                        Text::new(format!(
                            "{} Lv.{}  HP {}/{}  Wick {}/5",
                            lead.species().name, lead.level, lead.hp, lead.max_hp, battle.player_wick
                        )),
                        TextFont { font_size: 13.5, ..default() },
                        TextColor(Color::WHITE),
                    ));
                });

                top.spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(8.0),
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.14, 0.07, 0.10, 0.88)),
                    BorderColor(Color::srgb(0.96, 0.56, 0.36)),
                ))
                .with_children(|b| {
                    b.spawn((
                        ImageNode::new(assets.badges[element_badge_index(battle.enemy.species().element)].clone()),
                        Node { width: Val::Px(26.0), height: Val::Px(26.0), ..default() },
                    ));
                    b.spawn((
                        BattleEnemyHudText,
                        Text::new(format!(
                            "{} Lv.{}  HP {}/{}",
                            enemy_title, battle.enemy.level, battle.enemy.hp, battle.enemy.max_hp
                        )),
                        TextFont { font_size: 13.5, ..default() },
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
                BackgroundColor(Color::srgba(0.06, 0.07, 0.13, 0.90)),
                BorderColor(Color::srgb(0.90, 0.74, 0.38)),
            ))
            .with_children(|panel| {
                panel.spawn((
                    BattleLogText,
                    Text::new(battle.log.clone()),
                    TextFont { font_size: 14.0, ..default() },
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
                        spawn_battle_btn(row, BattleButtonKind::Signature, format!("{} (2 Wick)", lead.species().signature.name), Color::srgb(0.68, 0.24, 0.16));
                        spawn_battle_btn(row, BattleButtonKind::Basic, format!("{} (0 Wick)", lead.species().basic.name), Color::srgb(0.18, 0.42, 0.56));
                        spawn_battle_btn(row, BattleButtonKind::Bind, format!("Bind Spirit ({})", game.wicks), Color::srgb(0.68, 0.50, 0.14));
                        spawn_battle_btn(row, BattleButtonKind::FocusOrExit, format!("Focus/Heal ({})", game.herbs), Color::srgb(0.22, 0.46, 0.30));
                    });
            });
        });
}

fn spawn_battle_btn(parent: &mut ChildBuilder, kind: BattleButtonKind, label: String, bg: Color) {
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
                TextFont { font_size: 13.0, ..default() },
                TextColor(Color::WHITE),
            ));
        });
}

fn handle_battle_buttons(
    mut interaction_q: Query<(&Interaction, &BattleButtonKind), Changed<Interaction>>,
    mut game: ResMut<GameData>,
    mut next_state: ResMut<NextState<GameScreen>>,
    mut p_hud_q: Query<&mut Text, (With<BattlePlayerHudText>, Without<BattleEnemyHudText>, Without<BattleLogText>, Without<BattleButtonLabel>)>,
    mut e_hud_q: Query<&mut Text, (With<BattleEnemyHudText>, Without<BattlePlayerHudText>, Without<BattleLogText>, Without<BattleButtonLabel>)>,
    mut log_q: Query<&mut Text, (With<BattleLogText>, Without<BattlePlayerHudText>, Without<BattleEnemyHudText>, Without<BattleButtonLabel>)>,
    mut lbl_q: Query<(&BattleButtonLabel, &mut Text), (Without<BattlePlayerHudText>, Without<BattleEnemyHudText>, Without<BattleLogText>)>,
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

    let finished = game.battle.as_ref().map(|b| b.outcome != BattleOutcome::Ongoing).unwrap_or(true);

    if finished {
        if let Some(battle) = game.battle.take() {
            if battle.outcome == BattleOutcome::Victory && game.active_boss_id.is_some() {
                game.bosses_defeated = (game.bosses_defeated + 1).min(3);
            }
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
        game.active_boss_id = None;
        game.battle_vfx = None;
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
    let mut herbs = game.herbs;
    let lead_idx = game.lead_idx.min(game.party.len().saturating_sub(1));
    let mut lead = game.party[lead_idx].clone();
    let old_level = lead.level;

    // Using Focus with a Healing Herb also restores 35% HP!
    let mut used_herb = false;
    if matches!(action, BattleAction::Focus) && herbs > 0 && lead.hp < lead.max_hp {
        herbs -= 1;
        lead.hp = (lead.hp + (lead.max_hp / 3).max(15)).min(lead.max_hp);
        used_herb = true;
    }

    let (mut hit_e, mut hit_p, mut do_swirl) = (false, false, false);
    let mut vfx_trigger: Option<(BattleVfxKind, Vec2)> = None;

    let enemy_title = game
        .active_boss_id
        .map(|id| boss_display_name(id).to_string());

    if let Some(battle) = &mut game.battle {
        let (hit_enemy, hit_player, bound_ok) = battle.execute_turn(&mut lead, &mut wicks, action);
        hit_e = hit_enemy;
        hit_p = hit_player;
        do_swirl = bound_ok || matches!(action, BattleAction::Bind);

        if lead.level > old_level {
            vfx_trigger = Some((BattleVfxKind::LevelUp, Vec2::new(-138.0, -18.0)));
        } else if do_swirl {
            vfx_trigger = Some((BattleVfxKind::LanternBind, Vec2::new(136.0, 24.0)));
        } else if used_herb || matches!(action, BattleAction::Focus) {
            vfx_trigger = Some((BattleVfxKind::HealAura, Vec2::new(-138.0, -24.0)));
        } else if hit_e {
            let vfx = if matches!(action, BattleAction::Signature) {
                BattleVfxKind::from_element(lead.species().signature.element)
            } else {
                BattleVfxKind::CritHit
            };
            vfx_trigger = Some((vfx, Vec2::new(136.0, 24.0)));
        } else if hit_p {
            vfx_trigger = Some((BattleVfxKind::from_element(battle.enemy.species().element), Vec2::new(-138.0, -24.0)));
        }

        if let Ok(mut t) = p_hud_q.get_single_mut() {
            **t = format!(
                "{} Lv.{}  HP {}/{}  Wick {}/5",
                lead.species().name, lead.level, lead.hp, lead.max_hp, battle.player_wick
            );
        }
        if let Ok(mut t) = e_hud_q.get_single_mut() {
            let etitle = enemy_title.unwrap_or_else(|| battle.enemy.species().name.to_string());
            **t = format!(
                "{} Lv.{}  HP {}/{}",
                etitle, battle.enemy.level, battle.enemy.hp, battle.enemy.max_hp
            );
        }
        if let Ok(mut t) = log_q.get_single_mut() {
            if used_herb {
                **t = format!("Used Fen Herb (+HP)! {}", battle.log);
            } else {
                **t = battle.log.clone();
            }
        }
        for (bl, mut txt) in &mut lbl_q {
            if battle.outcome != BattleOutcome::Ongoing {
                **txt = "Return to Oakhaven Fen".to_string();
            } else if matches!(bl.0, BattleButtonKind::Bind) {
                **txt = format!("Bind Spirit ({})", wicks);
            } else if matches!(bl.0, BattleButtonKind::FocusOrExit) {
                **txt = format!("Focus/Heal ({})", herbs);
            }
        }
    }

    if hit_e {
        game.enemy_flash = 1.0;
        game.player_attack_anim = 0.55;
    }
    if hit_p {
        game.player_flash = 1.0;
        game.enemy_attack_anim = 0.55;
    }
    if do_swirl {
        game.bind_swirl = 1.0;
    }
    if let Some((vk, pos)) = vfx_trigger {
        game.battle_vfx = Some((vk, pos, 0.52));
    }
    game.party[lead_idx] = lead;
    game.wicks = wicks;
    game.herbs = herbs;
}

fn animate_battle_sprites(
    time: Res<Time>,
    assets: Res<StudioAssets>,
    mut game: ResMut<GameData>,
    mut p_q: Query<(&MeshMaterial2d<LanternWorldMaterial>, &mut Transform), (With<BattlePlayerSprite>, Without<BattleEnemySprite>, Without<BattleVfxSprite>)>,
    mut e_q: Query<(&MeshMaterial2d<LanternWorldMaterial>, &mut Transform), (With<BattleEnemySprite>, Without<BattlePlayerSprite>, Without<BattleVfxSprite>)>,
    mut vfx_q: Query<(&MeshMaterial2d<LanternWorldMaterial>, &mut Transform, &mut Visibility), (With<BattleVfxSprite>, Without<BattlePlayerSprite>, Without<BattleEnemySprite>)>,
    mut materials: ResMut<Assets<LanternWorldMaterial>>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();

    game.enemy_flash = (game.enemy_flash - dt * 3.2).max(0.0);
    game.player_flash = (game.player_flash - dt * 3.2).max(0.0);
    game.bind_swirl = (game.bind_swirl - dt * 1.4).max(0.0);
    game.player_attack_anim = (game.player_attack_anim - dt).max(0.0);
    game.enemy_attack_anim = (game.enemy_attack_anim - dt).max(0.0);

    let lead_row = game.lead().species_id.min(5);
    let enemy_species_row = game.battle.as_ref().map(|b| b.enemy.species_id.min(5)).unwrap_or(0);

    if let Ok((mat_h, mut tr)) = p_q.get_single_mut() {
        let breath = (t * 2.8).sin();
        let lunge = if game.player_attack_anim > 0.0 { 26.0 * (game.player_attack_anim / 0.55) } else { 0.0 };
        tr.translation.y = -24.0 + breath * 4.5;
        tr.translation.x = -138.0 + lunge;
        let col = if game.player_attack_anim > 0.28 {
            2
        } else if game.player_attack_anim > 0.0 {
            3
        } else {
            ((t * 3.4) as usize) % 2
        };
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            mat.params.uv_rect = grid_uv_rect(col, lead_row, 4, 6);
            mat.params.flags_fx.z = game.player_flash;
        }
    }

    if let Ok((mat_h, mut tr)) = e_q.get_single_mut() {
        let breath = (t * 3.1 + 1.2).sin();
        let lunge = if game.enemy_attack_anim > 0.0 { -26.0 * (game.enemy_attack_anim / 0.55) } else { 0.0 };
        tr.translation.y = 24.0 + breath * 5.5;
        tr.translation.x = 136.0 + lunge;
        let col = if game.enemy_attack_anim > 0.28 {
            2
        } else if game.enemy_attack_anim > 0.0 {
            3
        } else {
            ((t * 3.4 + 0.5) as usize) % 2
        };
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            if let Some(boss_id) = game.active_boss_id {
                mat.params.uv_rect = grid_uv_rect(col, boss_id.min(2), 4, 3);
            } else {
                mat.params.uv_rect = grid_uv_rect(col, enemy_species_row, 4, 6);
            }
            mat.params.flags_fx.z = game.enemy_flash;
            mat.params.flags_fx.w = game.bind_swirl;
        }
    }

    // Update Active Elemental / Combat VFX Overlay
    if let Ok((mat_h, mut tr, mut vis)) = vfx_q.get_single_mut() {
        if let Some((kind, pos, rem)) = &mut game.battle_vfx {
            *rem -= dt;
            if *rem <= 0.0 {
                *vis = Visibility::Hidden;
                game.battle_vfx = None;
            } else {
                *vis = Visibility::Visible;
                tr.translation.x = pos.x;
                tr.translation.y = pos.y;
                let frac = 1.0 - (*rem / 0.52).clamp(0.0, 1.0);
                let col = ((frac * 4.0) as usize).min(3);
                let (sheet_idx, row) = kind.sheet_and_row();
                if let Some(mat) = materials.get_mut(&mat_h.0) {
                    let sh = assets.vfx_sheet(sheet_idx);
                    mat.albedo = sh.clone();
                    mat.emissive = sh;
                    mat.params.uv_rect = grid_uv_rect(col, row, 4, 4);
                }
            }
        } else {
            *vis = Visibility::Hidden;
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
            &studio.shadow_oval,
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
            &studio.prop_shrine,
            &studio.prop_shrine_emissive,
            &studio.prop_lantern_arch,
            &studio.prop_lantern_arch_emissive,
            &studio.prop_stone_steps,
            &studio.prop_signpost,
            &studio.prop_wildflowers,
            &studio.prop_barrels_crates,
            &studio.prop_glow_mushrooms,
            &studio.prop_glow_mushrooms_emissive,
            &studio.prop_crystal_cluster,
            &studio.prop_crystal_cluster_emissive,
            &studio.rowan_4dir,
            &studio.rowan_4dir_emissive,
            &studio.rowan_actions,
            &studio.rowan_actions_emissive,
            &studio.npcs_anim,
            &studio.npcs_anim_emissive,
            &studio.kindreds_anim,
            &studio.kindreds_anim_emissive,
            &studio.bosses_anim,
            &studio.bosses_anim_emissive,
            &studio.vfx_elements_a,
            &studio.vfx_elements_b,
            &studio.vfx_combat_c,
            &studio.anim_brazier,
            &studio.anim_brazier_emissive,
            &studio.anim_reeds,
            &studio.anim_lamppost,
            &studio.anim_lamppost_emissive,
            &studio.anim_wisp,
            &studio.anim_chimney_smoke,
            &studio.anim_butterfly,
            &studio.anim_pond_frog,
            &studio.anim_campfire,
            &studio.anim_campfire_emissive,
            &studio.anim_chest_open,
            &studio.anim_chest_open_emissive,
            &studio.arena_albedo,
            &studio.arena_normal,
            &studio.arena_emissive,
            &studio.portraits[0],
            &studio.portraits[1],
            &studio.portraits[2],
            &studio.portraits[3],
            &studio.portraits[4],
            &studio.portraits[5],
            &studio.portrait_rowan,
            &studio.portrait_mara,
            &studio.portrait_kael,
            &studio.portrait_bran,
            &studio.portrait_boss_stag,
            &studio.portrait_boss_drake,
            &studio.emote_exclaim,
            &studio.emote_question,
            &studio.emote_ellipsis,
            &studio.emote_heart,
            &studio.badges[0],
            &studio.badges[1],
            &studio.badges[2],
            &studio.badges[3],
            &studio.badges[4],
            &studio.badges[5],
            &studio.badges[6],
            &studio.badges[7],
            &studio.icon_soul_wick,
            &studio.icon_healing_herb,
            &studio.ui_dialogue_box,
            &studio.ui_battle_menu,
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
        assert!(!is_blocked_world_pos(PLAYER_SPAWN, &colliders));
        assert!(is_blocked_world_pos(BEACON_POS, &colliders));
        assert!(is_blocked_world_pos(Vec2::new(-270.0, 112.0), &colliders));
        assert!(!is_blocked_world_pos(Vec2::new(-270.0, 175.0), &colliders));
        assert!(is_blocked_world_pos(Vec2::new(260.0, -100.0), &colliders));
        assert!(!is_blocked_world_pos(Vec2::new(260.0, -160.0), &colliders));
        assert!(is_blocked_world_pos(SHRINE_POS, &colliders));
        assert!(is_blocked_world_pos(CAMPFIRE_POS, &colliders));
        assert!(!is_blocked_world_pos(BOSS_ARCH_POS, &colliders)); // Center archway is walkable!
    }
}
