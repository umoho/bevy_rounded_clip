use bevy::prelude::*;

/// RTT 路线渲染插件.
///
/// 当前阶段先提供 feature gate 接入点, 用于与 `render-mask` 路径隔离.
/// 后续会在这里实现 `RoundedClip` 的离屏渲染与合成流程.
#[derive(Default)]
pub struct RoundedClipRenderPlugin;

impl Plugin for RoundedClipRenderPlugin {
    fn build(&self, _app: &mut App) {}
}
