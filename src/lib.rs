#![deny(missing_docs)]

//! `bevy_rounded_clip` 为 Bevy UI 提供低侵入的圆角子树裁剪能力.
//!
//! 当前状态:
//! - 已提供 `RoundedClip` 组件 API.
//! - 已实现 picking 同步插件 `RoundedClipPickingPlugin`.
//! - 渲染侧子树圆角裁剪已给出施工骨架, 仍需继续实现.

#[cfg(all(feature = "render-mask", feature = "render-rtt"))]
compile_error!("`render-mask` 与 `render-rtt` 不能同时开启, 请只保留一个渲染 feature.");

#[cfg(feature = "picking")]
mod picking;
#[cfg(feature = "render-rtt")]
mod picking_rtt;
#[cfg(feature = "render-mask")]
mod render_mask;
#[cfg(feature = "render-rtt")]
mod render_rtt;
mod sdf;

use bevy::prelude::*;

#[cfg(feature = "picking")]
pub use picking::RoundedClipPickingPlugin;
#[cfg(all(feature = "render-mask", not(feature = "render-rtt")))]
pub use render_mask::RoundedClipRenderPlugin;
#[cfg(all(feature = "render-rtt", not(feature = "render-mask")))]
pub use render_rtt::RoundedClipRenderPlugin;

/// 为应用注册圆角裁剪相关能力.
///
/// 当前阶段会启用 picking 一致性处理.
///
/// 同时会启用渲染侧圆角遮罩层, 用于视觉裁剪.
#[derive(Default)]
pub struct RoundedClipPlugin;

impl Plugin for RoundedClipPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<RoundedClip>();

        #[cfg(feature = "picking")]
        app.add_plugins(RoundedClipPickingPlugin);

        #[cfg(all(feature = "render-mask", not(feature = "render-rtt")))]
        app.add_plugins(RoundedClipRenderPlugin);

        #[cfg(all(feature = "render-rtt", not(feature = "render-mask")))]
        app.add_plugins(RoundedClipRenderPlugin);
    }
}

/// 标记一个 UI 实体为圆角裁剪边界.
///
/// 通常把它挂在面板根节点上.
///
/// 生效后, 子树节点在 UI picking 阶段会按该圆角边界做命中判定, 透明角区域不会被命中.
#[derive(Component, Reflect, Clone, Copy, Debug)]
#[reflect(Component, Debug, Clone)]
pub struct RoundedClip {
    /// 可选的圆角半径覆盖值, 单位是物理像素.
    ///
    /// - `None`: 使用节点解析后的 `border_radius`.
    /// - `Some(r)`: 强制使用统一圆角半径 `r`.
    pub radius_override_px: Option<f32>,
}

impl Default for RoundedClip {
    fn default() -> Self {
        Self {
            radius_override_px: None,
        }
    }
}
