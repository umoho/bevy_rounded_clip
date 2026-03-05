//! RTT 指针路由模块.
//!
//! 设计参考 Bevy 官方 `viewport-node` 示例:
//! https://bevy.org/examples/ui-user-interface/viewport-node/

use bevy::camera::NormalizedRenderTarget;
use bevy::picking::pointer::{Location, PointerAction, PointerId, PointerInput, PointerLocation};
use bevy::prelude::*;
use std::collections::HashMap;

use crate::render_rtt::{
    contains_point_in_rounded_panel, RoundedClipRttDisplay, RoundedClipRttRuntime,
};
use crate::RoundedClip;

#[derive(Default)]
pub(crate) struct RttPointerRoutingState {
    source_to_display: HashMap<PointerId, Entity>,
}

#[derive(Clone, Copy)]
struct SelectedRttTarget {
    display: Entity,
    owner: Entity,
    stack_index: u32,
}

/// 将窗口 pointer 输入转发到 RTT display 指针.
///
/// 该实现对齐 `viewport_picking` 思路:
/// - 消费原始 `PointerInput`.
/// - 映射窗口坐标到 RTT 图像坐标.
/// - 原样转发 action 到 RTT display 的 `PointerId`.
pub(crate) fn forward_pointer_input_to_rtt(
    mut commands: Commands,
    mut pointer_inputs: MessageReader<PointerInput>,
    owners: Query<
        (
            Entity,
            &RoundedClip,
            &Node,
            &ComputedNode,
            &UiGlobalTransform,
            &RoundedClipRttRuntime,
        ),
        With<RoundedClip>,
    >,
    mut display_pointers: Query<
        (Entity, &PointerId, &mut PointerLocation),
        With<RoundedClipRttDisplay>,
    >,
    mut routing: Local<RttPointerRoutingState>,
) {
    routing
        .source_to_display
        .retain(|_, display| display_pointers.get(*display).is_ok());

    for input in pointer_inputs.read() {
        if !matches!(input.location.target, NormalizedRenderTarget::Window(_)) {
            continue;
        }

        let previous_display = routing.source_to_display.get(&input.pointer_id).copied();
        let selected = select_rtt_target(&owners, &input.location);

        let Some(selected) = selected else {
            if let Some(prev_display) = previous_display {
                send_cancel_to_display(&mut commands, &mut display_pointers, prev_display);
                routing.source_to_display.remove(&input.pointer_id);
            }
            continue;
        };

        if previous_display != Some(selected.display) {
            if let Some(prev_display) = previous_display {
                send_cancel_to_display(&mut commands, &mut display_pointers, prev_display);
            }
            routing
                .source_to_display
                .insert(input.pointer_id, selected.display);
        }

        let Ok((_display_entity, display_pointer_id, mut display_pointer_location)) =
            display_pointers.get_mut(selected.display)
        else {
            routing.source_to_display.remove(&input.pointer_id);
            continue;
        };

        let Some(mapped_location) =
            map_window_location_to_rtt(&owners, selected.owner, &input.location)
        else {
            if let Some(last) = display_pointer_location.location.take() {
                commands.write_message(PointerInput::new(
                    *display_pointer_id,
                    last,
                    PointerAction::Cancel,
                ));
            }
            routing.source_to_display.remove(&input.pointer_id);
            continue;
        };

        display_pointer_location.location = Some(mapped_location.clone());
        commands.write_message(PointerInput::new(
            *display_pointer_id,
            mapped_location,
            input.action.clone(),
        ));
    }
}

fn select_rtt_target(
    owners: &Query<
        (
            Entity,
            &RoundedClip,
            &Node,
            &ComputedNode,
            &UiGlobalTransform,
            &RoundedClipRttRuntime,
        ),
        With<RoundedClip>,
    >,
    location: &Location,
) -> Option<SelectedRttTarget> {
    let mut selected: Option<SelectedRttTarget> = None;

    for (owner, rounded_clip, node, computed, transform, runtime) in owners {
        if contains_point_in_rounded_panel(rounded_clip, node, computed, transform, location)
            .is_none()
        {
            continue;
        }

        let candidate = SelectedRttTarget {
            display: runtime.display,
            owner,
            stack_index: computed.stack_index(),
        };
        match selected {
            Some(current) if current.stack_index >= candidate.stack_index => {}
            _ => selected = Some(candidate),
        }
    }

    selected
}

fn map_window_location_to_rtt(
    owners: &Query<
        (
            Entity,
            &RoundedClip,
            &Node,
            &ComputedNode,
            &UiGlobalTransform,
            &RoundedClipRttRuntime,
        ),
        With<RoundedClip>,
    >,
    owner_entity: Entity,
    location: &Location,
) -> Option<Location> {
    let (_, rounded_clip, node, computed, transform, runtime) = owners.get(owner_entity).ok()?;
    let local_point =
        contains_point_in_rounded_panel(rounded_clip, node, computed, transform, location)?;

    let size = computed.size();
    if size.x <= f32::EPSILON || size.y <= f32::EPSILON {
        return None;
    }

    let local_01 = local_point / size + Vec2::splat(0.5);
    let rtt_position = local_01.clamp(Vec2::ZERO, Vec2::ONE) * runtime.panel_size_px.as_vec2();
    Some(Location {
        target: NormalizedRenderTarget::Image(runtime.image.clone().into()),
        position: rtt_position,
    })
}

fn send_cancel_to_display(
    commands: &mut Commands,
    display_pointers: &mut Query<
        (Entity, &PointerId, &mut PointerLocation),
        With<RoundedClipRttDisplay>,
    >,
    display: Entity,
) {
    let Ok((_entity, pointer_id, mut pointer_location)) = display_pointers.get_mut(display) else {
        return;
    };
    let Some(last_location) = pointer_location.location.take() else {
        return;
    };
    commands.write_message(PointerInput::new(
        *pointer_id,
        last_location,
        PointerAction::Cancel,
    ));
}
