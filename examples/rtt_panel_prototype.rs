use bevy::asset::RenderAssetUsages;
use bevy::camera::RenderTarget;
use bevy::image::ImageSampler;
use bevy::picking::hover::HoverMap;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy_rounded_clip::{RoundedClip, RoundedClipPickingPlugin};

/// 面板根节点标记.
#[derive(Component)]
struct DemoPanel;

/// 面板命中状态文本标记.
#[derive(Component)]
struct PanelHoverText;

/// 几何判定文本标记.
#[derive(Component)]
struct GeometryText;

/// 顶层命中目标文本标记.
#[derive(Component)]
struct TopTargetText;

/// 命中区域分类文本标记.
#[derive(Component)]
struct RegionText;

/// 鼠标坐标文本标记.
#[derive(Component)]
struct CursorText;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(RoundedClipPickingPlugin)
        .add_systems(Startup, setup)
        .add_systems(Update, refresh_hover_debug)
        .run();
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.insert_resource(ClearColor(Color::srgb(0.06, 0.18, 0.45)));
    commands.spawn(Camera2d);

    let panel_size = Vec2::new(420.0, 280.0);
    let supersample = 2.0;
    let offscreen_size = panel_size * supersample;
    let texture_size = Extent3d {
        width: offscreen_size.x as u32,
        height: offscreen_size.y as u32,
        depth_or_array_layers: 1,
    };

    let mut image = Image::new_fill(
        texture_size,
        TextureDimension::D2,
        &[0, 0, 0, 0],
        TextureFormat::Bgra8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    image.sampler = ImageSampler::linear();
    let image_handle = images.add(image);

    let ui_texture_camera = commands
        .spawn((
            Camera2d,
            Camera {
                order: -1,
                clear_color: ClearColorConfig::Custom(Color::NONE),
                ..default()
            },
            RenderTarget::Image(image_handle.clone().into()),
        ))
        .id();

    // 离屏 UI: 故意让文字越界, 便于观察圆角和边缘裁切.
    commands
        .spawn((
            Node {
                width: px(offscreen_size.x),
                height: px(offscreen_size.y),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.9, 0.15, 0.15)),
            UiTargetCamera(ui_texture_camera),
        ))
        .with_children(|source_root| {
            source_root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(-92),
                    top: px(-36),
                    ..default()
                },
                Text::new("TOP-LEFT OVERFLOW"),
                TextFont {
                    font_size: 108.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            source_root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    right: px(-176),
                    bottom: px(-44),
                    ..default()
                },
                Text::new("BOTTOM-RIGHT OVERFLOW"),
                TextFont {
                    font_size: 104.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        }); // 结束 source_root 子节点

    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: percent(100),
                    height: px(92),
                    padding: UiRect::axes(px(12), px(8)),
                    row_gap: px(2),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.05, 0.06, 0.08)),
            ))
            .with_children(|stats| {
                stats.spawn((
                    PanelHoverText,
                    Text::new("panel hovered: false"),
                    TextFont {
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.7, 1.0, 0.7)),
                ));
                stats.spawn((
                    GeometryText,
                    Text::new("cursor in panel rounded shape: false"),
                    TextFont {
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.6, 0.95, 1.0)),
                ));
                stats.spawn((
                    RegionText,
                    Text::new("region: outside panel subtree"),
                    TextFont {
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.9, 0.85, 0.6)),
                ));
                stats.spawn((
                    TopTargetText,
                    Text::new("top target: none"),
                    TextFont {
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.9, 0.9, 0.9)),
                ));
                stats.spawn((
                    CursorText,
                    Text::new("cursor: none"),
                    TextFont {
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.7, 0.8, 1.0)),
                ));
            }); // 结束 stats 子节点

            root.spawn((
                Node {
                    width: percent(100),
                    flex_grow: 1.0,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ))
            .with_children(|center| {
                center.spawn((
                    DemoPanel,
                    Name::new("rtt_demo_panel"),
                    Node {
                        width: px(panel_size.x),
                        height: px(panel_size.y),
                        border_radius: BorderRadius::all(px(26)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.14, 0.16, 0.2)),
                    RoundedClip::default(),
                    ImageNode::new(image_handle),
                ));
            }); // 结束 center 子节点
        }); // 结束 root 子节点
}

fn refresh_hover_debug(
    hover_map: Res<HoverMap>,
    panel_query: Query<(Entity, &ComputedNode, &UiGlobalTransform), With<DemoPanel>>,
    child_of_query: Query<&ChildOf>,
    names: Query<&Name>,
    windows: Query<&Window>,
    mut texts: ParamSet<(
        Query<&mut Text, With<PanelHoverText>>,
        Query<&mut Text, With<GeometryText>>,
        Query<&mut Text, With<RegionText>>,
        Query<&mut Text, With<TopTargetText>>,
        Query<&mut Text, With<CursorText>>,
    )>,
) {
    let Ok((panel_entity, panel_node, panel_transform)) = panel_query.single() else {
        return;
    };

    let panel_hovered = hover_map.values().any(|hits| {
        hits.keys()
            .copied()
            .any(|entity| is_in_subtree(entity, panel_entity, &child_of_query))
    });

    let top_target_entity = hover_map
        .values()
        .flat_map(|hits| hits.iter())
        .min_by(|a, b| a.1.depth.total_cmp(&b.1.depth))
        .map(|(entity, _)| *entity);

    let top_target_text = if let Some(entity) = top_target_entity {
        if let Ok(name) = names.get(entity) {
            format!("top target: {} ({:?})", name, entity)
        } else {
            format!("top target: {:?}", entity)
        }
    } else {
        "top target: none".to_string()
    };

    let region_text = if panel_hovered {
        "region: inside panel subtree"
    } else {
        "region: outside panel subtree"
    };

    let cursor_physical = if let Ok(window) = windows.single() {
        window
            .cursor_position()
            .map(|cursor| cursor * window.scale_factor() as f32)
    } else {
        None
    };

    let cursor_text = if let Some(cursor) = cursor_physical {
        format!("cursor: {:.1}, {:.1}", cursor.x, cursor.y)
    } else {
        "cursor: none".to_string()
    };

    let cursor_in_panel_geometry = cursor_physical
        .map(|cursor| panel_node.contains_point(*panel_transform, cursor))
        .unwrap_or(false);

    if let Ok(mut text) = texts.p0().single_mut() {
        text.0 = format!("panel hovered: {}", panel_hovered);
    }
    if let Ok(mut text) = texts.p1().single_mut() {
        text.0 = format!(
            "cursor in panel rounded shape: {}",
            cursor_in_panel_geometry
        );
    }
    if let Ok(mut text) = texts.p2().single_mut() {
        text.0 = region_text.to_string();
    }
    if let Ok(mut text) = texts.p3().single_mut() {
        text.0 = top_target_text;
    }
    if let Ok(mut text) = texts.p4().single_mut() {
        text.0 = cursor_text;
    }
}

fn is_in_subtree(entity: Entity, root: Entity, child_of_query: &Query<&ChildOf>) -> bool {
    if entity == root {
        return true;
    }

    let mut current = entity;
    loop {
        let Ok(child_of) = child_of_query.get(current) else {
            return false;
        };

        let parent = child_of.parent();
        if parent == root {
            return true;
        }
        current = parent;
    }
}
