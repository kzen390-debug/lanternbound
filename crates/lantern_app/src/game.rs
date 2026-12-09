use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::render::camera::ScalingMode;
use bevy::render::render_asset::RenderAssetUsages;
use lantern_core::{
    is_encounter_tile, is_tile_solid, oakhaven_tile, BattleAction, BattleOutcome, BattleState,
    KindredInstance, MAP_H, MAP_W, NPCS,
};

use crate::shaders::{LanternUniforms, LanternWorldMaterial};

const TILE_SIZE: f32 = 16.0;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameScreen {
    #[default]
    Title,
    Overworld,
    Battle,
}

#[derive(Resource)]
pub struct EmbeddedAssets {
    pub tiles_albedo: Handle<Image>,
    pub tiles_normal: Handle<Image>,
    pub tiles_emissive: Handle<Image>,
    pub rowan_albedo: Handle<Image>,
    pub rowan_normal: Handle<Image>,
    pub rowan_emissive: Handle<Image>,
    pub npcs_albedo: Handle<Image>,
    pub npcs_normal: Handle<Image>,
    pub npcs_emissive: Handle<Image>,
    pub kindreds_albedo: Handle<Image>,
    pub kindreds_normal: Handle<Image>,
    pub kindreds_emissive: Handle<Image>,
}

#[derive(Resource)]
pub struct GameData {
    pub party: Vec<KindredInstance>,
    pub lead_idx: usize,
    pub wicks: u8,
    pub player_pos: Vec2,
    pub player_dir: usize,
    pub anim_timer: f32,
    pub walk_frame: usize,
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
            player_pos: Vec2::new(14.0 * TILE_SIZE, 10.0 * TILE_SIZE),
            player_dir: 0,
            anim_timer: 0.0,
            walk_frame: 0,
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
pub struct PlayerSprite;

#[derive(Component)]
pub struct FireflyParticle {
    pub base: Vec2,
    pub phase: f32,
    pub speed: f32,
}

#[derive(Component)]
pub struct AnimatedWaterTile {
    pub phase_offset: usize,
}

#[derive(Component)]
pub struct AnimatedReedTile;

#[derive(Component)]
pub struct TitleUiRoot;

#[derive(Component)]
pub struct StarterButton(pub usize);

#[derive(Component)]
pub struct OverworldUiRoot;

#[derive(Component)]
pub struct HudTopText;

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
    .expect("embedded pixel art PNG must decode");
    images.add(img)
}

fn tile_uv_rect(tile_id: u8) -> Vec4 {
    let col = (tile_id % 8) as f32;
    let row = (tile_id / 8) as f32;
    Vec4::new(col / 8.0, row / 6.0, 1.0 / 8.0, 1.0 / 6.0)
}

fn rowan_uv_rect(frame: usize, dir: usize) -> Vec4 {
    Vec4::new((frame % 4) as f32 / 4.0, (dir % 4) as f32 / 4.0, 0.25, 0.25)
}

fn npc_uv_rect(id: usize) -> Vec4 {
    Vec4::new((id % 4) as f32 / 4.0, 0.0, 0.25, 1.0)
}

fn kindred_uv_rect(species_id: usize, frame: usize) -> Vec4 {
    Vec4::new(
        (species_id % 6) as f32 / 6.0,
        (frame % 2) as f32 / 2.0,
        1.0 / 6.0,
        0.5,
    )
}

pub struct LanternGamePlugin;

impl Plugin for LanternGamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameScreen>()
            .init_resource::<GameData>()
            .init_resource::<TouchInputState>()
            .add_systems(Startup, setup_world_and_assets)
            .add_systems(OnEnter(GameScreen::Title), spawn_title_ui)
            .add_systems(OnExit(GameScreen::Title), despawn_entities::<TitleUiRoot>)
            .add_systems(Update, handle_title_buttons.run_if(in_state(GameScreen::Title)))
            .add_systems(OnEnter(GameScreen::Overworld), spawn_overworld_ui)
            .add_systems(OnExit(GameScreen::Overworld), despawn_entities::<OverworldUiRoot>)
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
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<LanternWorldMaterial>>,
) {
    let assets = EmbeddedAssets {
        tiles_albedo: load_embedded_png(&mut images, include_bytes!("../../../assets/oakhaven_tiles.png")),
        tiles_normal: load_embedded_png(&mut images, include_bytes!("../../../assets/oakhaven_tiles_normal.png")),
        tiles_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/oakhaven_tiles_emissive.png")),
        rowan_albedo: load_embedded_png(&mut images, include_bytes!("../../../assets/rowan_sheet.png")),
        rowan_normal: load_embedded_png(&mut images, include_bytes!("../../../assets/rowan_sheet_normal.png")),
        rowan_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/rowan_sheet_emissive.png")),
        npcs_albedo: load_embedded_png(&mut images, include_bytes!("../../../assets/npcs_sheet.png")),
        npcs_normal: load_embedded_png(&mut images, include_bytes!("../../../assets/npcs_sheet_normal.png")),
        npcs_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/npcs_sheet_emissive.png")),
        kindreds_albedo: load_embedded_png(&mut images, include_bytes!("../../../assets/kindreds_sheet.png")),
        kindreds_normal: load_embedded_png(&mut images, include_bytes!("../../../assets/kindreds_sheet_normal.png")),
        kindreds_emissive: load_embedded_png(&mut images, include_bytes!("../../../assets/kindreds_sheet_emissive.png")),
    };

    let mut proj = OrthographicProjection::default_2d();
    proj.scaling_mode = ScalingMode::FixedVertical { viewport_height: 216.0 };
    commands.spawn((
        Camera2d,
        proj,
        Transform::from_xyz(14.0 * TILE_SIZE, 10.0 * TILE_SIZE, 100.0),
    ));

    let tile_mesh = meshes.add(Rectangle::new(TILE_SIZE, TILE_SIZE));
    let char_mesh = meshes.add(Rectangle::new(16.0, 24.0));

    for ty in 0..MAP_H {
        for tx in 0..MAP_W {
            let tid = oakhaven_tile(tx, ty);
            let is_water = tid == 8;
            let is_reed = tid == 12;

            let mat = materials.add(LanternWorldMaterial {
                params: LanternUniforms {
                    lantern_pos_radius: Vec4::new(14.0 * TILE_SIZE, 10.0 * TILE_SIZE, 130.0, 0.0),
                    lantern_color_ambient: Vec4::new(1.0, 0.68, 0.28, 0.72),
                    beacon_pos_time: Vec4::new(14.0 * TILE_SIZE, 5.0 * TILE_SIZE, 0.0, 0.0),
                    uv_rect: tile_uv_rect(tid),
                    flags_fx: Vec4::new(if is_water { 1.0 } else { 0.0 }, if is_reed { 1.0 } else { 0.0 }, 0.0, 0.0),
                },
                albedo: assets.tiles_albedo.clone(),
                normal: assets.tiles_normal.clone(),
                emissive: assets.tiles_emissive.clone(),
            });

            let mut ec = commands.spawn((
                Mesh2d(tile_mesh.clone()),
                MeshMaterial2d(mat),
                Transform::from_xyz(tx as f32 * TILE_SIZE, ty as f32 * TILE_SIZE, 0.0),
            ));
            if is_water {
                ec.insert(AnimatedWaterTile { phase_offset: (tx + ty) % 4 });
            }
            if is_reed {
                ec.insert(AnimatedReedTile);
            }
        }
    }

    for npc in NPCS.iter() {
        let mat = materials.add(LanternWorldMaterial {
            params: LanternUniforms {
                lantern_pos_radius: Vec4::new(14.0 * TILE_SIZE, 10.0 * TILE_SIZE, 130.0, 0.0),
                lantern_color_ambient: Vec4::new(1.0, 0.68, 0.28, 0.72),
                beacon_pos_time: Vec4::new(14.0 * TILE_SIZE, 5.0 * TILE_SIZE, 0.0, 0.0),
                uv_rect: npc_uv_rect(npc.id),
                flags_fx: Vec4::ZERO,
            },
            albedo: assets.npcs_albedo.clone(),
            normal: assets.npcs_normal.clone(),
            emissive: assets.npcs_emissive.clone(),
        });
        commands.spawn((
            Mesh2d(char_mesh.clone()),
            MeshMaterial2d(mat),
            Transform::from_xyz(
                npc.tx as f32 * TILE_SIZE,
                npc.ty as f32 * TILE_SIZE + 4.0,
                5.0 + (MAP_H as f32 - npc.ty as f32) * 0.05,
            ),
        ));
    }

    let rowan_mat = materials.add(LanternWorldMaterial {
        params: LanternUniforms {
            lantern_pos_radius: Vec4::new(14.0 * TILE_SIZE, 10.0 * TILE_SIZE, 130.0, 0.0),
            lantern_color_ambient: Vec4::new(1.0, 0.68, 0.28, 0.72),
            beacon_pos_time: Vec4::new(14.0 * TILE_SIZE, 5.0 * TILE_SIZE, 0.0, 0.0),
            uv_rect: rowan_uv_rect(0, 0),
            flags_fx: Vec4::ZERO,
        },
        albedo: assets.rowan_albedo.clone(),
        normal: assets.rowan_normal.clone(),
        emissive: assets.rowan_emissive.clone(),
    });
    commands.spawn((
        PlayerSprite,
        Mesh2d(char_mesh),
        MeshMaterial2d(rowan_mat),
        Transform::from_xyz(14.0 * TILE_SIZE, 10.0 * TILE_SIZE + 4.0, 6.0),
    ));

    for i in 0..18 {
        let fx = (4.0 + ((i * 7) % 20) as f32) * TILE_SIZE;
        let fy = (3.0 + ((i * 5) % 14) as f32) * TILE_SIZE;
        commands.spawn((
            FireflyParticle {
                base: Vec2::new(fx, fy),
                phase: i as f32 * 0.9,
                speed: 0.8 + (i % 4) as f32 * 0.25,
            },
            Sprite {
                color: Color::srgba(1.0, 0.90, 0.45, 0.85),
                custom_size: Some(Vec2::splat(2.5)),
                ..default()
            },
            Transform::from_xyz(fx, fy, 15.0),
        ));
    }

    commands.insert_resource(assets);
}

fn spawn_title_ui(mut commands: Commands) {
    commands
        .spawn((
            TitleUiRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(14.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.07, 0.12, 0.72)),
        ))
        .with_children(|root| {
            root.spawn((
                Text::new("LANTERNBOUND"),
                TextFont { font_size: 42.0, ..default() },
                TextColor(Color::srgb(1.0, 0.84, 0.42)),
            ));
            root.spawn((
                Text::new("Oaths of Kestrel Reach  •  Rust + WGSL 2D Shader Preview"),
                TextFont { font_size: 16.0, ..default() },
                TextColor(Color::srgb(0.82, 0.88, 0.94)),
            ));
            root.spawn((
                Text::new("Choose your first Kindred to ignite Rowan's Soul-Lantern:"),
                TextFont { font_size: 18.0, ..default() },
                TextColor(Color::WHITE),
            ));

            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(14.0),
                margin: UiRect::top(Val::Px(8.0)),
                ..default()
            })
            .with_children(|row| {
                let starters = [
                    (0, "Cinderkit", "Ember • Gold Light", Color::srgb(0.75, 0.28, 0.16)),
                    (1, "Dewnewt", "Tide • Cyan Light", Color::srgb(0.14, 0.48, 0.62)),
                    (2, "Mossling", "Bloom • Emerald Light", Color::srgb(0.20, 0.52, 0.28)),
                ];
                for (id, name, sub, bg) in starters {
                    row.spawn((
                        StarterButton(id),
                        Button,
                        Node {
                            padding: UiRect::axes(Val::Px(18.0), Val::Px(14.0)),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(4.0),
                            border: UiRect::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(bg),
                        BorderColor(Color::srgb(1.0, 0.90, 0.62)),
                    ))
                    .with_children(|btn| {
                        btn.spawn((Text::new(name), TextFont { font_size: 20.0, ..default() }, TextColor(Color::WHITE)));
                        btn.spawn((Text::new(sub), TextFont { font_size: 13.0, ..default() }, TextColor(Color::srgb(0.95, 0.95, 0.90))));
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

fn spawn_overworld_ui(mut commands: Commands) {
    commands
        .spawn((
            OverworldUiRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(12.0)),
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    align_self: AlignSelf::FlexStart,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.08, 0.10, 0.16, 0.82)),
                BorderColor(Color::srgb(0.86, 0.72, 0.40)),
            ))
            .with_children(|bar| {
                bar.spawn((
                    HudTopText,
                    Text::new("Oakhaven Fen"),
                    TextFont { font_size: 16.0, ..default() },
                    TextColor(Color::srgb(0.96, 0.94, 0.88)),
                ));
            });

            root.spawn((
                DialogueBoxRoot,
                Visibility::Hidden,
                Node {
                    width: Val::Percent(74.0),
                    align_self: AlignSelf::Center,
                    padding: UiRect::all(Val::Px(12.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.07, 0.08, 0.14, 0.92)),
                BorderColor(Color::srgb(0.98, 0.82, 0.44)),
            ))
            .with_children(|dlg| {
                dlg.spawn((DialogueSpeakerText, Text::new(""), TextFont { font_size: 16.0, ..default() }, TextColor(Color::srgb(1.0, 0.82, 0.38))));
                dlg.spawn((DialogueBodyText, Text::new(""), TextFont { font_size: 14.0, ..default() }, TextColor(Color::WHITE)));
            });

            root.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexEnd,
                ..default()
            })
            .with_children(|bottom| {
                bottom
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|dpad| {
                        spawn_pad_btn(dpad, "▲", VirtualPadButton::Up, 56.0, 52.0, Color::srgba(0.14, 0.18, 0.26, 0.72));
                        dpad.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(42.0), ..default() })
                            .with_children(|mid| {
                                spawn_pad_btn(mid, "◀", VirtualPadButton::Left, 56.0, 52.0, Color::srgba(0.14, 0.18, 0.26, 0.72));
                                spawn_pad_btn(mid, "▶", VirtualPadButton::Right, 56.0, 52.0, Color::srgba(0.14, 0.18, 0.26, 0.72));
                            });
                        spawn_pad_btn(dpad, "▼", VirtualPadButton::Down, 56.0, 52.0, Color::srgba(0.14, 0.18, 0.26, 0.72));
                    });

                bottom
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(14.0),
                        align_items: AlignItems::FlexEnd,
                        ..default()
                    })
                    .with_children(|acts| {
                        spawn_pad_btn(acts, "L\nLANTERN", VirtualPadButton::LanternL, 74.0, 64.0, Color::srgba(0.76, 0.54, 0.16, 0.82));
                        spawn_pad_btn(acts, "A\nTALK", VirtualPadButton::ActionA, 74.0, 74.0, Color::srgba(0.20, 0.56, 0.44, 0.85));
                    });
            });
        });
}

fn spawn_pad_btn(parent: &mut ChildBuilder, label: &str, kind: VirtualPadButton, w: f32, h: f32, bg: Color) {
    parent
        .spawn((
            kind,
            Button,
            Node {
                width: Val::Px(w),
                height: Val::Px(h),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor(Color::srgba(0.95, 0.92, 0.82, 0.65)),
        ))
        .with_children(|b| {
            b.spawn((Text::new(label), TextFont { font_size: 14.0, ..default() }, TextColor(Color::WHITE)));
        });
}

fn read_virtual_and_keyboard_input(
    keys: Res<ButtonInput<KeyCode>>,
    btn_q: Query<(&Interaction, &VirtualPadButton)>,
    changed_btn_q: Query<(&Interaction, &VirtualPadButton), Changed<Interaction>>,
    mut input: ResMut<TouchInputState>,
) {
    let mut mv = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) { mv.y += 1.0; }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) { mv.y -= 1.0; }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) { mv.x -= 1.0; }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) { mv.x += 1.0; }

    for (inter, kind) in &btn_q {
        if *inter == Interaction::Pressed {
            match kind {
                VirtualPadButton::Up => mv.y += 1.0,
                VirtualPadButton::Down => mv.y -= 1.0,
                VirtualPadButton::Left => mv.x -= 1.0,
                VirtualPadButton::Right => mv.x += 1.0,
                _ => {}
            }
        }
    }

    input.move_vec = mv.normalize_or_zero();
    input.interact_pressed = keys.just_pressed(KeyCode::KeyZ)
        || keys.just_pressed(KeyCode::Enter)
        || keys.just_pressed(KeyCode::Space);
    input.lantern_pressed = keys.just_pressed(KeyCode::KeyL);

    for (inter, kind) in &changed_btn_q {
        if *inter == Interaction::Pressed {
            match kind {
                VirtualPadButton::ActionA => input.interact_pressed = true,
                VirtualPadButton::LanternL => input.lantern_pressed = true,
                _ => {}
            }
        }
    }
}

fn update_overworld_movement_and_events(
    time: Res<Time>,
    input: Res<TouchInputState>,
    mut game: ResMut<GameData>,
    mut player_q: Query<&mut Transform, With<PlayerSprite>>,
    mut cam_q: Query<&mut Transform, (With<Camera2d>, Without<PlayerSprite>)>,
    mut next_state: ResMut<NextState<GameScreen>>,
) {
    let dt = time.delta_secs();
    game.lantern_pulse = (game.lantern_pulse - dt * 1.4).max(0.0);

    if input.lantern_pressed {
        game.lantern_pulse = 1.0;
        if game.party.len() > 1 {
            game.lead_idx = (game.lead_idx + 1) % game.party.len();
        }
    }

    if input.interact_pressed {
        if let Some((_, _, triggers_rival)) = game.active_dialogue.take() {
            if triggers_rival {
                game.rng_counter = game.rng_counter.wrapping_add(17);
                let rival_species = (game.lead().species_id + 1) % 3;
                game.battle = Some(BattleState::new(rival_species, 6, true, game.rng_counter));
                next_state.set(GameScreen::Battle);
            }
            return;
        }
        for npc in NPCS.iter() {
            let npos = Vec2::new(npc.tx as f32 * TILE_SIZE, npc.ty as f32 * TILE_SIZE);
            if game.player_pos.distance(npos) <= 26.0 {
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
        return;
    }

    if input.move_vec.length_squared() > 0.01 {
        let speed = 62.0;
        let delta = input.move_vec * speed * dt;
        if input.move_vec.y.abs() >= input.move_vec.x.abs() {
            game.player_dir = if input.move_vec.y > 0.0 { 1 } else { 0 };
        } else {
            game.player_dir = if input.move_vec.x < 0.0 { 2 } else { 3 };
        }

        let try_x = game.player_pos + Vec2::new(delta.x, 0.0);
        if can_walk_to(try_x) {
            game.player_pos.x = try_x.x;
        }
        let try_y = game.player_pos + Vec2::new(0.0, delta.y);
        if can_walk_to(try_y) {
            game.player_pos.y = try_y.y;
        }

        game.anim_timer += dt;
        if game.anim_timer >= 0.14 {
            game.anim_timer = 0.0;
            game.walk_frame = (game.walk_frame + 1) % 4;
        }

        let tx = (game.player_pos.x / TILE_SIZE).round() as usize;
        let ty = (game.player_pos.y / TILE_SIZE).round() as usize;
        if tx < MAP_W && ty < MAP_H && is_encounter_tile(oakhaven_tile(tx, ty)) {
            game.step_dist += delta.length();
            if game.step_dist >= 44.0 {
                game.step_dist = 0.0;
                game.rng_counter = game.rng_counter.wrapping_mul(1664525).wrapping_add(1013904223);
                let wild_pool = [3usize, 4, 5, 0, 1, 2];
                let species = wild_pool[(game.rng_counter as usize) % wild_pool.len()];
                let lvl = 4 + ((game.rng_counter >> 8) % 3) as u8;
                game.battle = Some(BattleState::new(species, lvl, false, game.rng_counter));
                next_state.set(GameScreen::Battle);
            }
        }
    } else {
        game.walk_frame = 0;
    }

    if let Ok(mut pt) = player_q.get_single_mut() {
        pt.translation.x = game.player_pos.x;
        pt.translation.y = game.player_pos.y + 4.0;
        pt.translation.z = 5.0 + (MAP_H as f32 - (game.player_pos.y / TILE_SIZE)) * 0.05;
    }

    if let Ok(mut cam) = cam_q.get_single_mut() {
        let target = Vec2::new(
            game.player_pos.x.clamp(90.0, (MAP_W as f32 - 6.0) * TILE_SIZE),
            game.player_pos.y.clamp(70.0, (MAP_H as f32 - 5.0) * TILE_SIZE),
        );
        cam.translation.x = cam.translation.x.lerp(target.x, (dt * 7.0).min(1.0));
        cam.translation.y = cam.translation.y.lerp(target.y, (dt * 7.0).min(1.0));
    }
}

fn can_walk_to(pos: Vec2) -> bool {
    let offsets = [
        Vec2::new(-4.5, -4.5),
        Vec2::new(4.5, -4.5),
        Vec2::new(-4.5, 3.5),
        Vec2::new(4.5, 3.5),
    ];
    for off in offsets {
        let p = pos + off;
        let tx = (p.x / TILE_SIZE).round() as isize;
        let ty = (p.y / TILE_SIZE).round() as isize;
        if tx < 0 || ty < 0 || tx >= MAP_W as isize || ty >= MAP_H as isize {
            return false;
        }
        if is_tile_solid(oakhaven_tile(tx as usize, ty as usize)) {
            return false;
        }
    }
    true
}

fn update_overworld_hud(
    game: Res<GameData>,
    mut hud_q: Query<&mut Text, With<HudTopText>>,
    mut dlg_vis_q: Query<&mut Visibility, With<DialogueBoxRoot>>,
    mut spk_q: Query<&mut Text, (With<DialogueSpeakerText>, Without<HudTopText>, Without<DialogueBodyText>)>,
    mut body_q: Query<&mut Text, (With<DialogueBodyText>, Without<HudTopText>, Without<DialogueSpeakerText>)>,
) {
    if let Ok(mut txt) = hud_q.get_single_mut() {
        let lead = game.lead();
        txt.0 = format!(
            "Oakhaven Fen  |  Lv.{} {} ({})  HP {}/{}  |  Party {}/6  |  Wicks: {}",
            lead.level,
            lead.species().name,
            lead.species().element.name(),
            lead.hp,
            lead.max_hp,
            game.party.len(),
            game.wicks
        );
    }

    if let Ok(mut vis) = dlg_vis_q.get_single_mut() {
        if let Some((speaker, body, _)) = &game.active_dialogue {
            *vis = Visibility::Visible;
            if let Ok(mut s) = spk_q.get_single_mut() {
                s.0 = speaker.clone();
            }
            if let Ok(mut b) = body_q.get_single_mut() {
                b.0 = format!("{}  [Tap A]", body);
            }
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

fn update_world_shaders_and_animations(
    time: Res<Time>,
    game: Res<GameData>,
    mut materials: ResMut<Assets<LanternWorldMaterial>>,
    player_q: Query<&MeshMaterial2d<LanternWorldMaterial>, With<PlayerSprite>>,
    water_q: Query<(&MeshMaterial2d<LanternWorldMaterial>, &AnimatedWaterTile)>,
    reed_q: Query<&MeshMaterial2d<LanternWorldMaterial>, With<AnimatedReedTile>>,
) {
    let t = time.elapsed_secs();
    let lcol = game.lead().species().element.lantern_rgb();
    let lrad = 128.0 + game.lantern_pulse * 72.0;

    for (_, mat) in materials.iter_mut() {
        if mat.params.beacon_pos_time.w < 0.5 {
            mat.params.lantern_pos_radius =
                Vec4::new(game.player_pos.x, game.player_pos.y + 4.0, lrad, game.lantern_pulse);
            mat.params.lantern_color_ambient = Vec4::new(lcol[0], lcol[1], lcol[2], 0.74);
            mat.params.beacon_pos_time = Vec4::new(14.0 * TILE_SIZE, 5.0 * TILE_SIZE, t, 0.0);
        } else {
            mat.params.beacon_pos_time.z = t;
            mat.params.lantern_color_ambient = Vec4::new(lcol[0], lcol[1], lcol[2], 1.0);
        }
    }

    if let Ok(handle) = player_q.get_single() {
        if let Some(mat) = materials.get_mut(&handle.0) {
            mat.params.uv_rect = rowan_uv_rect(game.walk_frame, game.player_dir);
        }
    }

    let water_step = (t * 2.5) as usize;
    for (handle, wt) in &water_q {
        if let Some(mat) = materials.get_mut(&handle.0) {
            let tid = 8 + ((water_step + wt.phase_offset) % 4) as u8;
            mat.params.uv_rect = tile_uv_rect(tid);
        }
    }

    let reed_tid = 12 + ((t * 1.8) as usize % 2) as u8;
    for handle in &reed_q {
        if let Some(mat) = materials.get_mut(&handle.0) {
            mat.params.uv_rect = tile_uv_rect(reed_tid);
        }
    }
}

fn animate_fireflies(time: Res<Time>, mut q: Query<(&FireflyParticle, &mut Transform, &mut Sprite)>) {
    let t = time.elapsed_secs();
    for (fp, mut tf, mut sp) in &mut q {
        tf.translation.x = fp.base.x + (t * fp.speed + fp.phase).sin() * 14.0;
        tf.translation.y = fp.base.y + (t * fp.speed * 0.7 + fp.phase * 1.3).cos() * 10.0;
        let alpha = 0.45 + 0.45 * (t * 3.0 + fp.phase).sin().abs();
        sp.color = Color::srgba(1.0, 0.90, 0.48, alpha);
    }
}

fn spawn_battle_scene(
    mut commands: Commands,
    assets: Res<EmbeddedAssets>,
    game: Res<GameData>,
    cam_q: Query<&Transform, With<Camera2d>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<LanternWorldMaterial>>,
) {
    let cam_xy = cam_q.get_single().map(|t| t.translation.truncate()).unwrap_or(Vec2::ZERO);
    let Some(battle) = &game.battle else { return; };

    commands.spawn((
        BattleRoot,
        Sprite {
            color: Color::srgba(0.05, 0.06, 0.12, 0.94),
            custom_size: Some(Vec2::new(640.0, 360.0)),
            ..default()
        },
        Transform::from_xyz(cam_xy.x, cam_xy.y, 40.0),
    ));

    let sprite_mesh = meshes.add(Rectangle::new(72.0, 72.0));
    let p_col = game.lead().species().element.lantern_rgb();
    let e_col = battle.enemy.species().element.lantern_rgb();

    let p_mat = materials.add(LanternWorldMaterial {
        params: LanternUniforms {
            lantern_pos_radius: Vec4::ZERO,
            lantern_color_ambient: Vec4::new(p_col[0], p_col[1], p_col[2], 1.0),
            beacon_pos_time: Vec4::new(0.0, 0.0, 0.0, 1.0),
            uv_rect: kindred_uv_rect(game.lead().species_id, 0),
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
        Transform::from_xyz(cam_xy.x - 82.0, cam_xy.y - 6.0, 45.0),
    ));

    let e_mat = materials.add(LanternWorldMaterial {
        params: LanternUniforms {
            lantern_pos_radius: Vec4::ZERO,
            lantern_color_ambient: Vec4::new(e_col[0], e_col[1], e_col[2], 1.0),
            beacon_pos_time: Vec4::new(0.0, 0.0, 0.0, 1.0),
            uv_rect: kindred_uv_rect(battle.enemy.species_id, 0),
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
        Transform::from_xyz(cam_xy.x + 82.0, cam_xy.y + 18.0, 45.0),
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
            root.spawn(Node { width: Val::Percent(100.0), justify_content: JustifyContent::SpaceBetween, ..default() })
                .with_children(|top| {
                    top.spawn((
                        Node { padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)), border: UiRect::all(Val::Px(2.0)), ..default() },
                        BackgroundColor(Color::srgba(0.10, 0.14, 0.22, 0.90)),
                        BorderColor(Color::srgb(0.45, 0.88, 0.72)),
                    ))
                    .with_children(|c| {
                        c.spawn((BattlePlayerHudText, Text::new(""), TextFont { font_size: 16.0, ..default() }, TextColor(Color::WHITE)));
                    });

                    top.spawn((
                        Node { padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)), border: UiRect::all(Val::Px(2.0)), ..default() },
                        BackgroundColor(Color::srgba(0.16, 0.10, 0.18, 0.90)),
                        BorderColor(Color::srgb(0.95, 0.56, 0.40)),
                    ))
                    .with_children(|c| {
                        c.spawn((BattleEnemyHudText, Text::new(""), TextFont { font_size: 16.0, ..default() }, TextColor(Color::WHITE)));
                    });
                });

            root.spawn(Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(8.0), ..default() })
                .with_children(|bot| {
                    bot.spawn((
                        Node { width: Val::Percent(100.0), padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)), border: UiRect::all(Val::Px(2.0)), ..default() },
                        BackgroundColor(Color::srgba(0.08, 0.09, 0.15, 0.92)),
                        BorderColor(Color::srgb(0.96, 0.82, 0.44)),
                    ))
                    .with_children(|logbox| {
                        logbox.spawn((BattleLogText, Text::new(battle.log.clone()), TextFont { font_size: 15.0, ..default() }, TextColor(Color::srgb(0.98, 0.95, 0.86))));
                    });

                    bot.spawn(Node { width: Val::Percent(100.0), justify_content: JustifyContent::SpaceBetween, column_gap: Val::Px(10.0), ..default() })
                        .with_children(|row| {
                            let buttons = [
                                (BattleButtonKind::Signature, Color::srgb(0.72, 0.28, 0.18)),
                                (BattleButtonKind::Basic, Color::srgb(0.22, 0.42, 0.60)),
                                (BattleButtonKind::Bind, Color::srgb(0.72, 0.54, 0.16)),
                                (BattleButtonKind::FocusOrExit, Color::srgb(0.22, 0.52, 0.36)),
                            ];
                            for (kind, bg) in buttons {
                                row.spawn((
                                    kind,
                                    Button,
                                    Node {
                                        flex_grow: 1.0,
                                        padding: UiRect::axes(Val::Px(10.0), Val::Px(14.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(Val::Px(2.0)),
                                        ..default()
                                    },
                                    BackgroundColor(bg),
                                    BorderColor(Color::srgba(1.0, 0.96, 0.85, 0.8)),
                                ))
                                .with_children(|b| {
                                    b.spawn((BattleButtonLabel(kind), Text::new(""), TextFont { font_size: 15.0, ..default() }, TextColor(Color::WHITE)));
                                });
                            }
                        });
                });
        });
}

fn handle_battle_buttons(
    btn_q: Query<(&Interaction, &BattleButtonKind), Changed<Interaction>>,
    mut game: ResMut<GameData>,
    mut next_state: ResMut<NextState<GameScreen>>,
    mut p_hud_q: Query<&mut Text, (With<BattlePlayerHudText>, Without<BattleEnemyHudText>, Without<BattleLogText>, Without<BattleButtonLabel>)>,
    mut e_hud_q: Query<&mut Text, (With<BattleEnemyHudText>, Without<BattlePlayerHudText>, Without<BattleLogText>, Without<BattleButtonLabel>)>,
    mut log_q: Query<&mut Text, (With<BattleLogText>, Without<BattlePlayerHudText>, Without<BattleEnemyHudText>, Without<BattleButtonLabel>)>,
    mut lbl_q: Query<(&BattleButtonLabel, &mut Text), (Without<BattlePlayerHudText>, Without<BattleEnemyHudText>, Without<BattleLogText>)>,
) {
    let mut chosen: Option<BattleButtonKind> = None;
    for (inter, kind) in &btn_q {
        if *inter == Interaction::Pressed {
            chosen = Some(*kind);
        }
    }

    if let Some(kind) = chosen {
        let outcome = game.battle.as_ref().map(|b| b.outcome).unwrap_or(BattleOutcome::Ongoing);
        if outcome != BattleOutcome::Ongoing {
            if outcome == BattleOutcome::Bound {
                if let Some(b) = &game.battle {
                    if game.party.len() < 6 {
                        let mut caught = b.enemy.clone();
                        caught.heal_full();
                        game.party.push(caught);
                    }
                }
            } else if outcome == BattleOutcome::Defeat {
                for k in &mut game.party {
                    k.heal_full();
                }
                game.player_pos = Vec2::new(7.0 * TILE_SIZE, 9.0 * TILE_SIZE);
            }
            game.battle = None;
            game.bind_swirl = 0.0;
            next_state.set(GameScreen::Overworld);
            return;
        }

        let action = match kind {
            BattleButtonKind::Signature => BattleAction::Signature,
            BattleButtonKind::Basic => BattleAction::Basic,
            BattleButtonKind::Bind => BattleAction::Bind,
            BattleButtonKind::FocusOrExit => BattleAction::Focus,
        };

        let mut battle_clone = game.battle.take().unwrap();
        let mut wicks = game.wicks;
        let (hit_e, hit_p, bound_ok) = {
            let lead = game.lead_mut();
            battle_clone.execute_turn(lead, &mut wicks, action)
        };
        game.wicks = wicks;
        if hit_e { game.enemy_flash = 1.0; }
        if hit_p { game.player_flash = 1.0; }
        if bound_ok { game.bind_swirl = 1.0; }
        game.battle = Some(battle_clone);
    }

    if let Some(b) = &game.battle {
        let lead = game.lead();
        if let Ok(mut t) = p_hud_q.get_single_mut() {
            t.0 = format!(
                "Lv.{} {} ({})  HP {}/{}  |  Wick: {}/6",
                lead.level, lead.species().name, lead.species().element.name(), lead.hp, lead.max_hp, b.player_wick
            );
        }
        if let Ok(mut t) = e_hud_q.get_single_mut() {
            t.0 = format!(
                "Lv.{} {} ({})  HP {}/{}",
                b.enemy.level, b.enemy.species().name, b.enemy.species().element.name(), b.enemy.hp, b.enemy.max_hp
            );
        }
        if let Ok(mut t) = log_q.get_single_mut() {
            t.0 = b.log.clone();
        }
        let finished = b.outcome != BattleOutcome::Ongoing;
        for (lbl, mut t) in &mut lbl_q {
            t.0 = if finished {
                match lbl.0 {
                    BattleButtonKind::FocusOrExit => "Return to Fen ▶".to_string(),
                    _ => "Continue ▶".to_string(),
                }
            } else {
                match lbl.0 {
                    BattleButtonKind::Signature => format!("{} ({} Wick)", lead.species().signature.name, lead.species().signature.wick_cost),
                    BattleButtonKind::Basic => format!("{} (0 Wick)", lead.species().basic.name),
                    BattleButtonKind::Bind => format!("Bind Wick ({}) {}%", game.wicks, (b.bind_chance() * 100.0).round() as u32),
                    BattleButtonKind::FocusOrExit => "Focus (+4 Wick)".to_string(),
                }
            };
        }
    }
}

fn animate_battle_sprites(
    time: Res<Time>,
    mut game: ResMut<GameData>,
    mut materials: ResMut<Assets<LanternWorldMaterial>>,
    mut p_q: Query<(&MeshMaterial2d<LanternWorldMaterial>, &mut Transform), (With<BattlePlayerSprite>, Without<BattleEnemySprite>)>,
    mut e_q: Query<(&MeshMaterial2d<LanternWorldMaterial>, &mut Transform), (With<BattleEnemySprite>, Without<BattlePlayerSprite>)>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    let frame = (t * 2.4) as usize % 2;

    game.enemy_flash = (game.enemy_flash - dt * 3.5).max(0.0);
    game.player_flash = (game.player_flash - dt * 3.5).max(0.0);

    let Some(b) = &game.battle else { return; };

    if let Ok((mat_h, mut tf)) = p_q.get_single_mut() {
        tf.scale = Vec3::splat(1.0 + (t * 3.2).sin() * 0.03);
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            mat.params.uv_rect = kindred_uv_rect(game.lead().species_id, frame);
            mat.params.flags_fx = Vec4::new(0.0, 0.0, game.player_flash, 0.0);
        }
    }

    if let Ok((mat_h, mut tf)) = e_q.get_single_mut() {
        let shrink = (1.0 - game.bind_swirl * 0.55).max(0.25);
        tf.scale = Vec3::splat(shrink * (1.0 + (t * 3.2 + 1.5).sin() * 0.03));
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            mat.params.uv_rect = kindred_uv_rect(b.enemy.species_id, (frame + 1) % 2);
            mat.params.flags_fx = Vec4::new(0.0, 0.0, game.enemy_flash, game.bind_swirl);
        }
    }
}
