use bevy::asset::embedded_asset;
use bevy::asset::uuid::Uuid;
use bevy::asset::Asset;
use bevy::asset::RenderAssetUsages;
use bevy::camera::{NormalizedRenderTarget, RenderTarget};
use bevy::image::ImageSampler;
use bevy::picking::pointer::Location;
use bevy::picking::pointer::PointerId;
use bevy::picking::Pickable;
use bevy::picking::PickingSystems;
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::render_resource::AsBindGroup;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::shader::ShaderRef;
use bevy::ui::Val;

use crate::picking_rtt::forward_pointer_input_to_rtt;
use crate::RoundedClip;

/// RTT 路线渲染插件.
///
/// 该插件会在 `RoundedClip` 节点上自动创建 RTT 资源:
/// - 离屏纹理.
/// - 离屏 UI 相机.
/// - 离屏源根节点(`source_root`, 带 `UiTargetCamera`).
/// - 主 UI 显示层(`MaterialNode`).
///
/// 当前阶段是单层 MVP, 目标是让业务侧只挂 `RoundedClip` 组件即可看到 RTT 裁剪效果.
#[derive(Default)]
pub struct RoundedClipRenderPlugin;

impl Plugin for RoundedClipRenderPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "rounded_clip_composite.wgsl");

        app.add_plugins(UiMaterialPlugin::<RoundedClipCompositeMaterial>::default())
            .add_systems(
                First,
                forward_pointer_input_to_rtt.in_set(PickingSystems::PostInput),
            )
            .add_systems(
                Update,
                (
                    ensure_rtt_runtime,
                    move_owner_children_to_source_root,
                    refresh_text_target_camera_chain,
                    sync_rtt_runtime,
                    cleanup_rtt_runtime,
                )
                    .chain(),
            );
    }
}

/// RTT 合成材质.
///
/// 使用圆角 SDF 在 fragment 阶段裁掉外角, 仅保留面板内的离屏纹理内容.
#[derive(AsBindGroup, Asset, TypePath, Debug, Clone)]
pub(crate) struct RoundedClipCompositeMaterial {
    /// 离屏内容纹理.
    #[texture(0)]
    #[sampler(1)]
    content_texture: Handle<Image>,
    /// SDF 软边参数, 仅使用 `x`.
    #[uniform(2)]
    feather_px: Vec4,
    /// 圆角半径, 顺序为 top_left, top_right, bottom_right, bottom_left.
    #[uniform(3)]
    radius_px: Vec4,
    /// 面板尺寸, 仅使用 `x/y`.
    #[uniform(4)]
    panel_size_px: Vec4,
}

impl UiMaterial for RoundedClipCompositeMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://bevy_rounded_clip/rounded_clip_composite.wgsl".into()
    }
}

impl RoundedClipCompositeMaterial {
    fn new(content_texture: Handle<Image>) -> Self {
        Self {
            content_texture,
            feather_px: Vec4::new(1.0, 0.0, 0.0, 0.0),
            radius_px: Vec4::ZERO,
            panel_size_px: Vec4::new(1.0, 1.0, 0.0, 0.0),
        }
    }
}

/// RTT 运行时状态.
#[derive(Component)]
pub(crate) struct RoundedClipRttRuntime {
    /// 离屏纹理句柄.
    pub(crate) image: Handle<Image>,
    /// 离屏相机实体.
    pub(crate) camera: Entity,
    /// 离屏源根节点.
    pub(crate) source_root: Entity,
    /// 主 UI 显示子节点.
    pub(crate) display: Entity,
    /// 合成材质句柄.
    pub(crate) material: Handle<RoundedClipCompositeMaterial>,
    /// 最近一次使用的面板物理尺寸.
    pub(crate) panel_size_px: UVec2,
}

/// 标记 RTT 主 UI 显示子节点.
#[derive(Component)]
pub(crate) struct RoundedClipRttDisplay;

/// 标记 RTT 离屏源根节点.
#[derive(Component)]
pub(crate) struct RoundedClipRttSourceRoot {
    /// 离屏源根归属的 `RoundedClip` 节点.
    owner: Entity,
}

const RTT_SUPERSAMPLE: f32 = 1.0;
pub(crate) const MIN_RTT_SIZE_PX: u32 = 2;
const RTT_PICK_EDGE_EPSILON_PX: f32 = 1.0;

fn ensure_rtt_runtime(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<RoundedClipCompositeMaterial>>,
    children_query: Query<&Children>,
    targets: Query<(Entity, &ComputedNode), (With<RoundedClip>, Without<RoundedClipRttRuntime>)>,
) {
    for (owner, computed_node) in &targets {
        let panel_size_px = panel_size_to_uvec2(computed_node.size());
        if panel_size_px.x < MIN_RTT_SIZE_PX || panel_size_px.y < MIN_RTT_SIZE_PX {
            continue;
        }

        let image_size_px = panel_size_px.as_vec2() * RTT_SUPERSAMPLE;
        let image_size_px = UVec2::new(image_size_px.x as u32, image_size_px.y as u32);
        let image_handle = images.add(create_rtt_image(image_size_px));

        let camera = commands
            .spawn((
                Name::new("rounded_clip_rtt_camera"),
                Camera2d,
                Camera {
                    order: -1,
                    clear_color: ClearColorConfig::Custom(Color::NONE),
                    ..default()
                },
                RenderTarget::Image(image_handle.clone().into()),
            ))
            .id();

        let source_root = commands
            .spawn((
                Name::new("rounded_clip_rtt_source_root"),
                RoundedClipRttSourceRoot { owner },
                Node {
                    position_type: PositionType::Absolute,
                    top: px(0),
                    right: px(0),
                    bottom: px(0),
                    left: px(0),
                    width: px(panel_size_px.x as f32),
                    height: px(panel_size_px.y as f32),
                    overflow: Overflow::clip(),
                    ..default()
                },
                UiTargetCamera(camera),
                BackgroundColor(Color::NONE),
                Pickable::IGNORE,
            ))
            .id();

        let material_handle =
            materials.add(RoundedClipCompositeMaterial::new(image_handle.clone()));

        let display_entity = commands
            .spawn((
                Name::new("rounded_clip_rtt_display"),
                RoundedClipRttDisplay,
                PointerId::Custom(Uuid::new_v4()),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(0),
                    right: px(0),
                    bottom: px(0),
                    left: px(0),
                    ..default()
                },
                ZIndex(1000),
                MaterialNode(material_handle.clone()),
                Pickable::IGNORE,
            ))
            .id();

        // 首次创建 RTT 运行时时, 立即迁移现有子节点到离屏根节点.
        // 这样可减少首帧“先主树显示, 后 RTT 接管”的跳变.
        if let Ok(children) = children_query.get(owner) {
            for child in children.iter() {
                commands.entity(source_root).add_child(child);
            }
        }

        commands.entity(owner).add_child(display_entity);
        commands.entity(owner).insert(RoundedClipRttRuntime {
            image: image_handle,
            camera,
            source_root,
            display: display_entity,
            material: material_handle,
            panel_size_px,
        });
    }
}

fn move_owner_children_to_source_root(
    mut commands: Commands,
    owners: Query<
        (Entity, &RoundedClipRttRuntime, &Children),
        (With<RoundedClip>, Changed<Children>),
    >,
    source_root_query: Query<&RoundedClipRttSourceRoot>,
) {
    for (_owner, runtime, children) in &owners {
        for child in children.iter() {
            if child == runtime.display {
                continue;
            }
            if source_root_query.get(child).is_ok() {
                continue;
            }

            // 仅在 owner children 发生变化时迁移, 避免每帧重挂导致时序抖动.
            commands.entity(runtime.source_root).add_child(child);
        }
    }
}

fn refresh_text_target_camera_chain(
    mut commands: Commands,
    source_roots: Query<Entity, With<RoundedClipRttSourceRoot>>,
    parents: Query<&ChildOf>,
    texts: Query<(Entity, &ChildOf, Option<&ComputedUiTargetCamera>), With<Text>>,
) {
    for (entity, parent, target_camera) in &texts {
        if target_camera
            .and_then(ComputedUiTargetCamera::get)
            .is_some()
        {
            continue;
        }

        let mut current = Some(parent.parent());
        let mut in_rtt_subtree = false;
        while let Some(node) = current {
            if source_roots.get(node).is_ok() {
                in_rtt_subtree = true;
                break;
            }
            current = parents.get(node).ok().map(|p| p.parent());
        }

        if !in_rtt_subtree {
            continue;
        }

        // 自愈: 当 RTT 子树里的文本 target_camera 丢失时, 刷新一次父子关系.
        commands.entity(parent.parent()).add_child(entity);
    }
}

fn sync_rtt_runtime(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<RoundedClipCompositeMaterial>>,
    mut owners: Query<
        (
            Entity,
            &RoundedClip,
            &Node,
            &ComputedNode,
            &mut RoundedClipRttRuntime,
        ),
        (With<RoundedClip>, Without<RoundedClipRttDisplay>),
    >,
    mut display_nodes: Query<&mut Node, (With<RoundedClipRttDisplay>, Without<RoundedClip>)>,
    display_materials: Query<
        &MaterialNode<RoundedClipCompositeMaterial>,
        (With<RoundedClipRttDisplay>, Without<RoundedClip>),
    >,
    display_parents: Query<&ChildOf, (With<RoundedClipRttDisplay>, Without<RoundedClip>)>,
    mut camera_targets: Query<&mut RenderTarget>,
) {
    for (owner, rounded_clip, owner_node, computed_node, mut runtime) in &mut owners {
        let panel_size = panel_size_to_uvec2(computed_node.size());
        if panel_size.x < MIN_RTT_SIZE_PX || panel_size.y < MIN_RTT_SIZE_PX {
            continue;
        }

        if panel_size != runtime.panel_size_px {
            let image_size_px = panel_size.as_vec2() * RTT_SUPERSAMPLE;
            let image_size_px = UVec2::new(image_size_px.x as u32, image_size_px.y as u32);
            let image_handle = images.add(create_rtt_image(image_size_px));

            runtime.image = image_handle.clone();
            runtime.panel_size_px = panel_size;

            if let Ok(display_material) = display_materials.get(runtime.display) {
                if let Some(material) = materials.get_mut(&display_material.0) {
                    material.content_texture = image_handle.clone();
                }
            }

            if let Ok(mut target) = camera_targets.get_mut(runtime.camera) {
                *target = RenderTarget::Image(image_handle.into());
            }
        }

        if let Some(material) = materials.get_mut(&runtime.material) {
            material.feather_px.x = 1.0;
            let resolved_radius = resolve_effective_radius(rounded_clip, owner_node, computed_node);
            material.radius_px = Vec4::new(
                resolved_radius.top_left,
                resolved_radius.top_right,
                resolved_radius.bottom_right,
                resolved_radius.bottom_left,
            );
            material.panel_size_px = Vec4::new(panel_size.x as f32, panel_size.y as f32, 0.0, 0.0);
        }

        if let Ok(mut display_node) = display_nodes.get_mut(runtime.display) {
            display_node.border = owner_node.border;
            let resolved_radius = if let Some(radius) = rounded_clip.radius_override_px {
                BorderRadius::all(px(radius))
            } else {
                let r = computed_node.border_radius();
                BorderRadius {
                    top_left: px(r.top_left),
                    top_right: px(r.top_right),
                    bottom_right: px(r.bottom_right),
                    bottom_left: px(r.bottom_left),
                }
            };
            display_node.border_radius = resolved_radius;
            display_node.overflow = owner_node.overflow;
        }

        commands.entity(runtime.source_root).insert(Node {
            position_type: PositionType::Absolute,
            top: px(0),
            right: px(0),
            bottom: px(0),
            left: px(0),
            width: px(panel_size.x as f32),
            height: px(panel_size.y as f32),
            overflow: Overflow::clip(),
            ..default()
        });

        // 避免每帧重复 add_child 改写层级.
        // 仅当 display 的父级异常时, 再做一次自愈重挂.
        let display_parent_owner = display_parents
            .get(runtime.display)
            .ok()
            .map(|parent| parent.parent())
            == Some(owner);
        if !display_parent_owner {
            commands.entity(owner).add_child(runtime.display);
        }
    }
}

fn cleanup_rtt_runtime(
    mut commands: Commands,
    mut removed_rounded_clip: RemovedComponents<RoundedClip>,
    runtimes: Query<(Entity, &RoundedClipRttRuntime)>,
    source_roots: Query<(Entity, &RoundedClipRttSourceRoot, Option<&Children>)>,
) {
    for removed_owner in removed_rounded_clip.read() {
        if let Ok((owner, runtime)) = runtimes.get(removed_owner) {
            if let Ok((source_root_entity, source_root, children)) =
                source_roots.get(runtime.source_root)
            {
                if source_root.owner == removed_owner {
                    if let Some(children) = children {
                        for child in children.iter() {
                            commands.entity(owner).add_child(child);
                        }
                    }
                    commands.entity(source_root_entity).despawn();
                }
            }

            commands.entity(runtime.camera).despawn();
            commands.entity(runtime.display).despawn();
            commands
                .entity(removed_owner)
                .remove::<RoundedClipRttRuntime>();
        }
    }
}

fn panel_size_to_uvec2(panel_size: Vec2) -> UVec2 {
    UVec2::new(panel_size.x.max(0.0) as u32, panel_size.y.max(0.0) as u32)
}

fn create_rtt_image(size_px: UVec2) -> Image {
    let mut image = Image::new_fill(
        Extent3d {
            width: size_px.x.max(MIN_RTT_SIZE_PX),
            height: size_px.y.max(MIN_RTT_SIZE_PX),
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 0],
        TextureFormat::Bgra8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    image.sampler = ImageSampler::linear();
    image
}

fn resolve_radius(from_node: BorderRadius, fallback: ResolvedBorderRadius) -> ResolvedBorderRadius {
    fn one(val: Val, fallback: f32) -> f32 {
        match val {
            Val::Px(v) => v.max(0.0),
            _ => fallback,
        }
    }

    ResolvedBorderRadius {
        top_left: one(from_node.top_left, fallback.top_left),
        top_right: one(from_node.top_right, fallback.top_right),
        bottom_right: one(from_node.bottom_right, fallback.bottom_right),
        bottom_left: one(from_node.bottom_left, fallback.bottom_left),
    }
}

pub(crate) fn contains_point_in_rounded_panel(
    rounded_clip: &RoundedClip,
    node: &Node,
    computed: &ComputedNode,
    transform: &UiGlobalTransform,
    pointer_location: &Location,
) -> Option<Vec2> {
    if !matches!(pointer_location.target, NormalizedRenderTarget::Window(_)) {
        return None;
    }

    let inverse_scale = computed.inverse_scale_factor();
    if inverse_scale <= f32::EPSILON {
        return None;
    }

    let point_physical = pointer_location.position / inverse_scale;
    let local_point = transform
        .try_inverse()
        .map(|inverse| inverse.transform_point2(point_physical))?;

    let resolved_radius = resolve_effective_radius(rounded_clip, node, computed);
    let distance = crate::sdf::sd_rounded_rect(
        local_point,
        computed.size(),
        Vec4::new(
            resolved_radius.top_left,
            resolved_radius.top_right,
            resolved_radius.bottom_right,
            resolved_radius.bottom_left,
        ),
    );
    if distance <= RTT_PICK_EDGE_EPSILON_PX {
        Some(local_point)
    } else {
        None
    }
}

pub(crate) fn resolve_effective_radius(
    rounded_clip: &RoundedClip,
    node: &Node,
    computed: &ComputedNode,
) -> ResolvedBorderRadius {
    if let Some(radius) = rounded_clip.radius_override_px {
        return ResolvedBorderRadius {
            top_left: radius,
            top_right: radius,
            bottom_right: radius,
            bottom_left: radius,
        };
    }
    resolve_radius(node.border_radius, computed.border_radius())
}
