use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::render::camera::ScalingMode;
use bevy::render::render_asset::RenderAssetUsages;
use lantern_core::{
    BattleAction, BattleOutcome, BattleState, KindredInstance, NPCS,
};

use crate::shaders::{LanternUniforms, LanternWorldMaterial};

const WORLD_W: f32 = 960.0;
const WORLD_H: f32 = 540.0;
const HALF_W: f32 = WORLD_W * 0.5;
const HALF_H: f32 = WORLD_H * 0.5;
const BEACON_POS: Vec2 = Vec2::new(56.0, 42.0);

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameScreen {
    #[default]
    Title,
    Overworld,
    Battle,
}

#[derive(Resource)]
pub struct StudioAssets {
    pub map_albedo: Handle<Image>,
    pub map_normal: Handle<Image>,
    pub map_emissive: Handle<Image>,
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
        core_npc_idx: 0, // Master Tamsin by the Lanternwright Cottage
        pos: Vec2::new(-148.0, 32.0),
        flip_x: false,
    },
    WorldNpcDef {
        id: 2,
        core_npc_idx: 1, // Rival Maren on the eastern cobble road
        pos: Vec2::new(155.0, -4.0),
        flip_x: true,
    },
    WorldNpcDef {
        id: 3,
        core_npc_idx: 2, // Keeper Bram near the southern wooden bridge
        pos: Vec2::new(-48.0, -112.0),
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
            player_pos: Vec2::new(-18.0, -16.0),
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

    pub fn lead_mut(&mut self) -> &mut KindredInstance {
        let idx = self.lead_idx.min(self.party.len().saturating_sub(1));
        &mut self.party[idx]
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
pub struct FireflyParticle {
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
            map_albedo: load_embedded_png(&mut images, include_bytes!("../../../assets/oakhaven_map.png")),
            map_normal: load_embedded_png(&mut images, include_bytes!("../../../assets/oakhaven_map_normal.png")),
            map_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/oakhaven_map_emissive.png")),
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

fn kindred_uv_rect(species_id: usize) -> Vec4 {
    let col = (species_id % 3) as f32;
    let row = ((species_id / 3) % 2) as f32;
    Vec4::new(col / 3.0, row / 2.0, 1.0 / 3.0, 0.5)
}

fn is_blocked_world_pos(p: Vec2) -> bool {
    if p.x < -385.0 || p.x > 385.0 || p.y < -205.0 || p.y > 205.0 {
        return true;
    }
    if p.x > -340.0 && p.x < -125.0 && p.y > 42.0 && p.y < 200.0 {
        return true;
    }
    if p.distance(BEACON_POS) < 38.0 {
        return true;
    }
    let on_bridge = p.x > 125.0 && p.x < 310.0 && p.y > -165.0 && p.y < -95.0;
    let in_lower_pond = p.x > 65.0 && p.x < 365.0 && p.y > -215.0 && p.y < -35.0;
    if in_lower_pond && !on_bridge {
        return true;
    }
    false
}

fn is_wild_marsh_zone(p: Vec2) -> bool {
    let upper_fen = p.x > 135.0 && p.x < 370.0 && p.y > 40.0 && p.y < 185.0;
    let lower_marsh = p.x > -365.0 && p.x < -125.0 && p.y > -195.0 && p.y < -48.0;
    upper_fen || lower_marsh
}

pub struct LanternGamePlugin;

impl Plugin for LanternGamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameScreen>()
            .init_resource::<StudioAssets>()
            .init_resource::<GameData>()
            .init_resource::<TouchInputState>()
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
            .add_systems(Update, (update_world_shaders_and_animations, animate_fireflies));
    }
}

fn despawn_entities<T: Component>(mut commands: Commands, q: Query<Entity, With<T>>) {
    for e in &q {
        commands.entity(e).despawn_recursive();
    }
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
        Transform::from_xyz(0.0, 0.0, 100.0),
    ));

    let map_mesh = meshes.add(Rectangle::new(WORLD_W, WORLD_H));
    let map_mat = materials.add(LanternWorldMaterial {
        params: LanternUniforms {
            lantern_pos_radius: Vec4::new(-18.0, -16.0, 210.0, 0.0),
            lantern_color_ambient: Vec4::new(1.0, 0.72, 0.34, 1.35),
            beacon_pos_time: Vec4::new(BEACON_POS.x, BEACON_POS.y, 0.0, 0.0),
            uv_rect: Vec4::new(0.0, 0.0, 1.0, 1.0),
            flags_fx: Vec4::ZERO,
        },
        albedo: assets.map_albedo.clone(),
        normal: assets.map_normal.clone(),
        emissive: assets.map_emissive.clone(),
    });
    commands.spawn((
        OverworldRoot,
        Mesh2d(map_mesh),
        MeshMaterial2d(map_mat),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    let char_mesh = meshes.add(Rectangle::new(54.0, 68.0));

    for npc in WORLD_NPCS.iter() {
        let mat = materials.add(LanternWorldMaterial {
            params: LanternUniforms {
                lantern_pos_radius: Vec4::new(-18.0, -16.0, 210.0, 0.0),
                lantern_color_ambient: Vec4::new(1.0, 0.72, 0.34, 1.35),
                beacon_pos_time: Vec4::new(BEACON_POS.x, BEACON_POS.y, 0.0, 0.0),
                uv_rect: char_uv_rect(npc.id),
                flags_fx: Vec4::ZERO,
            },
            albedo: assets.chars_albedo.clone(),
            normal: assets.chars_normal.clone(),
            emissive: assets.chars_emissive.clone(),
        });
        let z_depth = 5.0 + (HALF_H - npc.pos.y) * 0.01;
        commands.spawn((
            OverworldRoot,
            Sprite {
                color: Color::srgba(0.03, 0.04, 0.08, 0.45),
                custom_size: Some(Vec2::new(30.0, 10.0)),
                ..default()
            },
            Transform::from_xyz(npc.pos.x, npc.pos.y - 26.0, z_depth - 0.05),
        ));
        commands.spawn((
            OverworldRoot,
            Mesh2d(char_mesh.clone()),
            MeshMaterial2d(mat),
            Transform::from_xyz(npc.pos.x, npc.pos.y + 4.0, z_depth)
                .with_scale(Vec3::new(if npc.flip_x { -1.0 } else { 1.0 }, 1.0, 1.0)),
        ));
    }

    commands.spawn((
        OverworldRoot,
        PlayerShadow,
        Sprite {
            color: Color::srgba(0.03, 0.04, 0.08, 0.50),
            custom_size: Some(Vec2::new(32.0, 11.0)),
            ..default()
        },
        Transform::from_xyz(-18.0, -42.0, 5.5),
    ));

    let rowan_mat = materials.add(LanternWorldMaterial {
        params: LanternUniforms {
            lantern_pos_radius: Vec4::new(-18.0, -16.0, 210.0, 0.0),
            lantern_color_ambient: Vec4::new(1.0, 0.72, 0.34, 1.35),
            beacon_pos_time: Vec4::new(BEACON_POS.x, BEACON_POS.y, 0.0, 0.0),
            uv_rect: char_uv_rect(0),
            flags_fx: Vec4::ZERO,
        },
        albedo: assets.chars_albedo.clone(),
        normal: assets.chars_normal.clone(),
        emissive: assets.chars_emissive.clone(),
    });
    commands.spawn((
        OverworldRoot,
        PlayerSprite,
        Mesh2d(char_mesh),
        MeshMaterial2d(rowan_mat),
        Transform::from_xyz(-18.0, -12.0, 6.0),
    ));

    for i in 0..24 {
        let fx = -380.0 + ((i * 73) % 760) as f32;
        let fy = -190.0 + ((i * 59) % 380) as f32;
        commands.spawn((
            FireflyParticle {
                base: Vec2::new(fx, fy),
                phase: i as f32 * 0.75,
                speed: 0.7 + (i % 5) as f32 * 0.22,
            },
            Sprite {
                color: Color::srgba(1.0, 0.90, 0.45, 0.82),
                custom_size: Some(Vec2::splat(3.5)),
                ..default()
            },
            Transform::from_xyz(fx, fy, 15.0),
        ));
    }

}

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
            BackgroundColor(Color::srgba(0.05, 0.06, 0.11, 0.72)),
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
                Text::new("Oaths of Kestrel Reach  •  Bind your first Lantern Spirit"),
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
                top.spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(10.0),
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.07, 0.08, 0.14, 0.80)),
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
                                Text::new("Cinderkit  Lv.5"),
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

                top.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::FlexEnd,
                        row_gap: Val::Px(2.0),
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.07, 0.08, 0.14, 0.78)),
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
                        Text::new("Soul Wicks: 6  •  Spirits: 1"),
                        TextFont {
                            font_size: 12.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.76, 0.86, 0.94)),
                    ));
                });
            });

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
    let mut a_down = keys.pressed(KeyCode::KeyZ) || keys.pressed(KeyCode::Space) || keys.pressed(KeyCode::Enter);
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
    mut game: ResMut<GameData>,
    mut next_state: ResMut<NextState<GameScreen>>,
    mut player_q: Query<&mut Transform, (With<PlayerSprite>, Without<Camera2d>, Without<PlayerShadow>)>,
    mut shadow_q: Query<&mut Transform, (With<PlayerShadow>, Without<Camera2d>, Without<PlayerSprite>)>,
    mut cam_q: Query<&mut Transform, (With<Camera2d>, Without<PlayerSprite>, Without<PlayerShadow>)>,
) {
    let dt = time.delta_secs();

    if input.lantern_pressed {
        game.lantern_pulse = 1.0;
        if game.party.len() > 1 {
            game.lead_idx = (game.lead_idx + 1) % game.party.len();
        }
    }
    game.lantern_pulse = (game.lantern_pulse - dt * 1.4).max(0.0);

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
            if game.player_pos.distance(wnpc.pos) < 70.0 {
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

    let speed = 118.0;
    let delta = input.move_vec * speed * dt;
    game.is_moving = delta.length_squared() > 0.001;

    if game.is_moving {
        if delta.x < -0.05 {
            game.facing_left = true;
        } else if delta.x > 0.05 {
            game.facing_left = false;
        }

        let try_x = Vec2::new(game.player_pos.x + delta.x, game.player_pos.y);
        if !is_blocked_world_pos(try_x) {
            game.player_pos.x = try_x.x;
        }
        let try_y = Vec2::new(game.player_pos.x, game.player_pos.y + delta.y);
        if !is_blocked_world_pos(try_y) {
            game.player_pos.y = try_y.y;
        }

        game.walk_cycle += dt * 11.0;
        game.step_dist += delta.length();

        if game.step_dist >= 68.0 {
            game.step_dist = 0.0;
            if is_wild_marsh_zone(game.player_pos) {
                game.rng_counter = game.rng_counter.wrapping_mul(1664525).wrapping_add(1013904223);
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

    let bob_y = if game.is_moving {
        game.walk_cycle.sin().abs() * 3.8
    } else {
        (time.elapsed_secs() * 2.4).sin() * 1.0
    };
    let z_depth = 5.0 + (HALF_H - game.player_pos.y) * 0.01;

    if let Ok(mut pt) = player_q.get_single_mut() {
        pt.translation.x = game.player_pos.x;
        pt.translation.y = game.player_pos.y + 4.0 + bob_y;
        pt.translation.z = z_depth;
        pt.scale.x = if game.facing_left { -1.0 } else { 1.0 };
    }
    if let Ok(mut st) = shadow_q.get_single_mut() {
        st.translation.x = game.player_pos.x;
        st.translation.y = game.player_pos.y - 26.0;
        st.translation.z = z_depth - 0.05;
    }

    if let Ok(mut cam_t) = cam_q.get_single_mut() {
        let target_x = game.player_pos.x.clamp(-140.0, 140.0);
        let target_y = game.player_pos.y.clamp(-88.0, 88.0);
        cam_t.translation.x = cam_t.translation.x.lerp(target_x, (dt * 7.5).min(1.0));
        cam_t.translation.y = cam_t.translation.y.lerp(target_y, (dt * 7.5).min(1.0));
    }
}

fn update_overworld_hud(
    game: Res<GameData>,
    assets: Res<StudioAssets>,
    mut portrait_q: Query<&mut ImageNode, With<HudPortraitImg>>,
    mut name_q: Query<&mut Text, (With<HudNameText>, Without<HudWicksBadgeText>, Without<DialogueSpeakerText>, Without<DialogueBodyText>)>,
    mut hp_q: Query<&mut Node, (With<HudHpFill>, Without<HudWickFill>)>,
    mut wick_q: Query<&mut Node, (With<HudWickFill>, Without<HudHpFill>)>,
    mut badge_q: Query<&mut Text, (With<HudWicksBadgeText>, Without<HudNameText>, Without<DialogueSpeakerText>, Without<DialogueBodyText>)>,
    mut dlg_box_q: Query<&mut Visibility, With<DialogueBoxRoot>>,
    mut dlg_spk_q: Query<&mut Text, (With<DialogueSpeakerText>, Without<HudNameText>, Without<HudWicksBadgeText>, Without<DialogueBodyText>)>,
    mut dlg_body_q: Query<&mut Text, (With<DialogueBodyText>, Without<HudNameText>, Without<HudWicksBadgeText>, Without<DialogueSpeakerText>)>,
) {
    let lead = game.lead();
    let sp = lead.species();

    if let Ok(mut img) = portrait_q.get_single_mut() {
        img.image = assets.portraits[lead.species_id.min(5)].clone();
    }
    if let Ok(mut txt) = name_q.get_single_mut() {
        **txt = format!("{}  Lv.{}  •  {}", sp.name, lead.level, sp.element.name());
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
        **btxt = format!("Soul Wicks: {}  •  Spirits: {}", game.wicks, game.party.len());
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

fn update_world_shaders_and_animations(
    time: Res<Time>,
    state: Res<State<GameScreen>>,
    game: Res<GameData>,
    mut materials: ResMut<Assets<LanternWorldMaterial>>,
) {
    let t = time.elapsed_secs();
    let in_battle = *state.get() == GameScreen::Battle;
    let lead_color = game.lead().species().element.lantern_rgb();
    let l_rad = 215.0 + game.lantern_pulse * 95.0;

    for (_, mat) in materials.iter_mut() {
        if mat.params.beacon_pos_time.w < 0.5 && !in_battle {
            mat.params.lantern_pos_radius = Vec4::new(
                game.player_pos.x,
                game.player_pos.y + 8.0,
                l_rad,
                game.lantern_pulse,
            );
            mat.params.lantern_color_ambient =
                Vec4::new(lead_color[0], lead_color[1], lead_color[2], 1.38);
            mat.params.beacon_pos_time = Vec4::new(BEACON_POS.x, BEACON_POS.y, t, 0.0);
        } else if mat.params.beacon_pos_time.w > 0.5 {
            mat.params.beacon_pos_time.z = t;
            mat.params.lantern_color_ambient =
                Vec4::new(lead_color[0], lead_color[1], lead_color[2], 1.0);
        }
    }
}

fn animate_fireflies(time: Res<Time>, mut q: Query<(&FireflyParticle, &mut Transform, &mut Sprite)>) {
    let t = time.elapsed_secs();
    for (ff, mut tr, mut sp) in &mut q {
        tr.translation.x = ff.base.x + (t * ff.speed + ff.phase).sin() * 14.0;
        tr.translation.y = ff.base.y + (t * ff.speed * 1.3 + ff.phase).cos() * 10.0;
        let alpha = 0.30 + ((t * 2.4 + ff.phase).sin() * 0.5 + 0.5) * 0.65;
        sp.color = Color::srgba(1.0, 0.92, 0.48, alpha);
    }
}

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

    let arena_mesh = meshes.add(Rectangle::new(WORLD_W, WORLD_H));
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
        Transform::from_xyz(0.0, 0.0, 28.0),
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
        Transform::from_xyz(-135.0, -24.0, 32.0),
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
        Transform::from_xyz(135.0, 22.0, 32.0).with_scale(Vec3::new(-1.0, 1.0, 1.0)),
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
                game.player_pos = Vec2::new(-18.0, -16.0);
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
    mut p_q: Query<(&MeshMaterial2d<LanternWorldMaterial>, &mut Transform), (With<BattlePlayerSprite>, Without<BattleEnemySprite>)>,
    mut e_q: Query<(&MeshMaterial2d<LanternWorldMaterial>, &mut Transform), (With<BattleEnemySprite>, Without<BattlePlayerSprite>)>,
    mut materials: ResMut<Assets<LanternWorldMaterial>>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();

    game.enemy_flash = (game.enemy_flash - dt * 3.2).max(0.0);
    game.player_flash = (game.player_flash - dt * 3.2).max(0.0);
    game.bind_swirl = (game.bind_swirl - dt * 1.4).max(0.0);

    if let Ok((mat_h, mut tr)) = p_q.get_single_mut() {
        tr.translation.y = -24.0 + (t * 2.8).sin() * 5.0;
        tr.translation.x = -135.0 + game.enemy_flash * 16.0;
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            mat.params.flags_fx.z = game.player_flash;
        }
    }

    if let Ok((mat_h, mut tr)) = e_q.get_single_mut() {
        tr.translation.y = 22.0 + (t * 3.1 + 1.2).sin() * 6.0;
        tr.translation.x = 135.0 - game.player_flash * 16.0;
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
            &studio.map_albedo,
            &studio.map_normal,
            &studio.map_emissive,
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
}
