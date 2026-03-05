# bevy_rounded_clip

Bevy 0.18 UI 场景的圆角子树裁剪能力.

## 目标

给面板实体加一个组件, 同时获得以下行为:
- 子树内容按圆角边界裁剪
- picking 与圆角可见区域一致

## 当前进度

已完成:
- `RoundedClip` 组件
- `RoundedClipPlugin`
- `RoundedClipPickingPlugin`, 会在 `generate_hovermap` 之后过滤 `HoverMap`
- 过滤规则支持沿祖先链检查 `RoundedClip`, 并兼容 `OverrideClip`
- 示例 `examples/picking_corner_check.rs`, 可实时对照几何判定与 picking 判定
- 渲染遮罩版 `RoundedClipRenderPlugin`, 可做视觉圆角遮挡(存在背景匹配缺陷)
- RTT 路线原型示例 `examples/rtt_panel_prototype.rs`
- RTT 交互路由模块 `src/picking_rtt.rs` 已拆分落地
- RTT 交互链路已修复:
- 面板内按钮 hover/press/click 可稳定触发
- 圆角边界命中与渲染弧线对齐, 不再出现右/下移出 hover 卡住

待完成:
- nested clip 的稳定支持
- Dropdown/弹出层与 panel 圆角裁切关系定义
- 性能压测与资源策略文档化

## 使用方式

```rust
use bevy::prelude::*;
use bevy_rounded_clip::{RoundedClip, RoundedClipPlugin};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(RoundedClipPlugin)
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Node {
            width: Val::Px(320.0),
            height: Val::Px(220.0),
            border_radius: BorderRadius::all(Val::Px(8.0)),
            overflow: Overflow::clip(),
            ..default()
        },
        RoundedClip::default(),
    ));
}
```

## 参数说明

- `RoundedClip { radius_override_px: None }`: 使用节点解析后的 `border_radius` 做 picking 判定
- `RoundedClip { radius_override_px: Some(r) }`: 使用统一圆角半径 `r` 做 picking 判定

## Feature Gate

- `picking`: 开启圆角命中过滤逻辑.
- `render-mask`: 开启遮罩补色渲染路径.
- `render-rtt`: 开启 RTT 渲染路径(单层 MVP 已可用).
- 默认特性: `["picking", "render-rtt"]`.

注意:
- `render-mask` 与 `render-rtt` 互斥, 不能同时开启.

示例:

```bash
# 默认: picking + render-rtt
cargo check

# 切换到 mask 路径
cargo check --no-default-features --features "picking,render-mask"
```

## 验证示例

示例索引:
- [examples/picking_corner_check.rs](examples/picking_corner_check.rs)
- [examples/rtt_panel_prototype.rs](examples/rtt_panel_prototype.rs)
- [examples/rtt_interaction_check.rs](examples/rtt_interaction_check.rs)

运行:

```bash
cargo run --example picking_corner_check
```

示例会同时显示:
- `cursor in panel rounded shape`: 几何判定结果
- `panel hovered`: picking 命中结果

预期是两者随鼠标一起变化, 尤其在圆角透明角区域应同时为 `false`.

RTT 原型验证:

```bash
cargo run --no-default-features --features "picking,render-rtt" --example rtt_panel_prototype
```

该示例用于验证“业务层只挂 `RoundedClip`, 由插件自动接管 RTT 渲染”这条技术路径.

RTT 交互验证:

```bash
cargo run --example rtt_interaction_check
```

该示例用于对比面板外与面板内按钮交互行为, 观察 RTT 后交互链路是否符合预期.

RTT 交互路由参考:
- Bevy 官方示例 `viewport-node`: https://bevy.org/examples/ui-user-interface/viewport-node/
- 当前实现在 `src/picking_rtt.rs` 对齐该示例的输入重映射思路.

当前 RTT 路径说明:
- 已支持: 单层面板的自动 RTT 裁剪显示.
- 已支持: 面板尺寸变化时自动重建 RTT 纹理.
- 已支持: 与 `RoundedClipPickingPlugin` 联动验证命中一致性.
- 已支持: RTT 指针转发与 `PointerLocation` 同步清理, hover/press 状态稳定.
- 已支持: 圆角渲染半径与 picking 判定半径同源解析.
- 暂未完整支持: nested `RoundedClip` 多层链路.
