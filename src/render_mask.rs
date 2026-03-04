use bevy::asset::{embedded_asset, Asset};
use bevy::color::LinearRgba;
use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

use crate::RoundedClip;

/// 渲染侧圆角遮罩插件.
///
/// 该插件会为 `RoundedClip` 节点自动生成一个最上层遮罩子节点,
/// 通过 `UiMaterial` 仅绘制圆角外区域, 实现子树视觉裁剪效果.
#[derive(Default)]
pub struct RoundedClipRenderPlugin;

impl Plugin for RoundedClipRenderPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "rounded_clip_mask.wgsl");

        app.add_plugins(UiMaterialPlugin::<RoundedClipMaskMaterial>::default())
            .add_systems(
                Update,
                (
                    spawn_rounded_clip_masks,
                    sync_rounded_clip_masks,
                    cleanup_rounded_clip_masks,
                ),
            );
    }
}

/// 标记圆角遮罩子节点, 用于同步与清理.
#[derive(Component)]
struct RoundedClipMaskChild {
    /// 遮罩归属的 `RoundedClip` 父节点.
    owner: Entity,
}

/// 圆角外侧遮罩材质.
#[derive(AsBindGroup, Asset, TypePath, Debug, Clone)]
struct RoundedClipMaskMaterial {
    /// 遮罩颜色, 通常取父节点背景色.
    #[uniform(0)]
    color: Vec4,
}

impl UiMaterial for RoundedClipMaskMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://bevy_rounded_clip/rounded_clip_mask.wgsl".into()
    }
}

fn spawn_rounded_clip_masks(
    mut commands: Commands,
    mut materials: ResMut<Assets<RoundedClipMaskMaterial>>,
    targets: Query<Entity, (With<RoundedClip>, Without<Children>)>,
    with_children_targets: Query<(Entity, &Children), With<RoundedClip>>,
    child_of_query: Query<&ChildOf>,
    background_query: Query<&BackgroundColor>,
    mask_children: Query<&RoundedClipMaskChild>,
) {
    // 处理没有 Children 的节点.
    for entity in &targets {
        let mask_material = materials.add(RoundedClipMaskMaterial {
            color: mask_color_for_owner(entity, &child_of_query, &background_query),
        });

        commands.entity(entity).with_children(|parent| {
            parent.spawn(mask_bundle(entity, mask_material));
        });
    }

    // 处理已有 Children 但还没挂遮罩的节点.
    for (entity, children) in &with_children_targets {
        let has_mask = children
            .iter()
            .any(|child| mask_children.get(child).is_ok());
        if has_mask {
            continue;
        }

        let mask_material = materials.add(RoundedClipMaskMaterial {
            color: mask_color_for_owner(entity, &child_of_query, &background_query),
        });

        commands.entity(entity).with_children(|parent| {
            parent.spawn(mask_bundle(entity, mask_material));
        });
    }
}

fn sync_rounded_clip_masks(
    mut materials: ResMut<Assets<RoundedClipMaskMaterial>>,
    owners: Query<
        (&RoundedClip, &Node, Option<&Children>),
        (With<RoundedClip>, Without<RoundedClipMaskChild>),
    >,
    child_of_query: Query<&ChildOf>,
    background_query: Query<&BackgroundColor>,
    mut masks: Query<
        (
            &RoundedClipMaskChild,
            &mut Node,
            &MaterialNode<RoundedClipMaskMaterial>,
        ),
        With<RoundedClipMaskChild>,
    >,
) {
    for (mask_child, mut mask_node, mask_material_handle) in &mut masks {
        let Ok((rounded_clip, owner_node, _)) = owners.get(mask_child.owner) else {
            continue;
        };

        if let Some(mask_material) = materials.get_mut(&mask_material_handle.0) {
            mask_material.color =
                mask_color_for_owner(mask_child.owner, &child_of_query, &background_query);
        }

        mask_node.border = owner_node.border;
        mask_node.border_radius = if let Some(radius) = rounded_clip.radius_override_px {
            BorderRadius::all(px(radius))
        } else {
            owner_node.border_radius
        };
    }
}

fn cleanup_rounded_clip_masks(
    mut commands: Commands,
    mut removed: RemovedComponents<RoundedClip>,
    masks: Query<(Entity, &RoundedClipMaskChild)>,
) {
    for removed_owner in removed.read() {
        for (mask_entity, mask_child) in &masks {
            if mask_child.owner == removed_owner {
                commands.entity(mask_entity).despawn();
            }
        }
    }
}

fn mask_bundle(owner: Entity, material: Handle<RoundedClipMaskMaterial>) -> impl Bundle {
    (
        RoundedClipMaskChild { owner },
        Node {
            position_type: PositionType::Absolute,
            top: px(0),
            right: px(0),
            bottom: px(0),
            left: px(0),
            border_radius: BorderRadius::all(px(0)),
            ..default()
        },
        ZIndex(10),
        Pickable::IGNORE,
        MaterialNode(material),
    )
}

fn background_to_linear_vec4(maybe_bg: Option<&BackgroundColor>) -> Vec4 {
    maybe_bg
        .map(|bg| {
            let linear: LinearRgba = bg.0.to_linear();
            linear.to_f32_array().into()
        })
        .unwrap_or(LinearRgba::NONE.to_f32_array().into())
}

fn mask_color_for_owner(
    owner: Entity,
    child_of_query: &Query<&ChildOf>,
    background_query: &Query<&BackgroundColor>,
) -> Vec4 {
    // 遮罩优先使用 owner 自身背景色, 保证圆角外区域稳定遮住子内容.
    // 若 owner 没有背景色, 再回退到父节点背景色.
    let owner_bg = background_query.get(owner).ok();
    if owner_bg.is_some() {
        return background_to_linear_vec4(owner_bg);
    }

    let parent_bg = child_of_query
        .get(owner)
        .ok()
        .and_then(|child_of| background_query.get(child_of.parent()).ok());
    background_to_linear_vec4(parent_bg)
}
