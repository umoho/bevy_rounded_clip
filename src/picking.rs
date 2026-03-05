use bevy::picking::{hover::HoverMap, PickingSystems};
use bevy::prelude::*;
use bevy::ui::{ComputedNode, OverrideClip, UiGlobalTransform};

use crate::{
    sdf::{resolved_radius_to_vec4, sd_rounded_rect, sd_rounded_rect_uniform},
    RoundedClip,
};

/// 同步 UI picking 与 `RoundedClip` 祖先裁剪规则.
///
/// 该插件会过滤掉落在矩形包围盒内, 但位于圆角透明角区域的命中结果.
#[derive(Default)]
pub struct RoundedClipPickingPlugin;

impl Plugin for RoundedClipPickingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PreUpdate,
            filter_hover_map_for_rounded_clips
                .in_set(PickingSystems::Hover)
                .after(bevy::picking::hover::generate_hovermap)
                .before(bevy::picking::hover::update_interactions),
        );
    }
}

fn filter_hover_map_for_rounded_clips(
    mut hover_map: ResMut<HoverMap>,
    node_query: Query<(&ComputedNode, &UiGlobalTransform)>,
    rounded_clip_query: Query<&RoundedClip>,
    child_of_query: Query<&ChildOf>,
    override_clip_query: Query<(), With<OverrideClip>>,
) {
    for hits in hover_map.values_mut() {
        hits.retain(|entity, hit| {
            let Ok((node, transform)) = node_query.get(*entity) else {
                return true;
            };

            let Some(position) = hit.position else {
                return true;
            };

            // UI backend 把归一化的节点局部坐标写入 HitData::position.
            // 这里先还原到视口空间, 便于沿祖先链使用同一个 point 做判定.
            let local = position.truncate() * node.size();
            let point = transform.transform_point2(local);

            point_inside_rounded_clip_ancestors(
                point,
                *entity,
                &node_query,
                &rounded_clip_query,
                &child_of_query,
                &override_clip_query,
            )
        });
    }
}

fn point_inside_rounded_clip_ancestors(
    point: Vec2,
    mut entity: Entity,
    node_query: &Query<(&ComputedNode, &UiGlobalTransform)>,
    rounded_clip_query: &Query<&RoundedClip>,
    child_of_query: &Query<&ChildOf>,
    override_clip_query: &Query<(), With<OverrideClip>>,
) -> bool {
    loop {
        if override_clip_query.get(entity).is_ok() {
            return true;
        }

        if let Ok(rounded_clip) = rounded_clip_query.get(entity) {
            if let Ok((computed, transform)) = node_query.get(entity) {
                if !contains_point_for_rounded_clip(point, rounded_clip, computed, transform) {
                    return false;
                }
            }
        }

        let Ok(child_of) = child_of_query.get(entity) else {
            break;
        };

        entity = child_of.parent();
    }

    true
}

fn contains_point_for_rounded_clip(
    world_point: Vec2,
    rounded_clip: &RoundedClip,
    computed_node: &ComputedNode,
    transform: &UiGlobalTransform,
) -> bool {
    let Some(local_point) = transform
        .try_inverse()
        .map(|inverse| inverse.transform_point2(world_point))
    else {
        return false;
    };

    if let Some(radius) = rounded_clip.radius_override_px {
        return sd_rounded_rect_uniform(local_point, computed_node.size(), radius) < 0.0;
    }

    let distance = sd_rounded_rect(
        local_point,
        computed_node.size(),
        resolved_radius_to_vec4(computed_node.border_radius()),
    );
    distance < 0.0
}
