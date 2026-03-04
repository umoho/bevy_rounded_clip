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

待完成:
- RenderApp 侧的子树圆角渲染裁剪, 当前版本只解决了命中一致性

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

## 验证示例

运行:

```bash
cargo run --example picking_corner_check
```

示例会同时显示:
- `cursor in panel rounded shape`: 几何判定结果
- `panel hovered`: picking 命中结果

预期是两者随鼠标一起变化, 尤其在圆角透明角区域应同时为 `false`.
