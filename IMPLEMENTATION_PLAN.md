# 渲染侧施工计划 (Bevy 0.18)

结论: 当前 crate 已进入 RTT 主线实现. 圆角祖先 picking 一致性已稳定, RTT 渲染与 RTT 交互链路已打通.

## 当前阶段状态

已完成:
1. `RoundedClip` 组件 API.
2. picking 同步插件.
3. 过滤策略切换为 `HoverMap` 后处理:
- 调度位置在 `generate_hovermap` 之后, `update_interactions` 之前.
- 不再改写 `PointerHits` 消息流, 避免状态锁死问题.
4. 示例验证基线:
- `examples/picking_corner_check.rs` 同时展示几何判定与 picking 判定.
5. 遮罩渲染版已接入:
- 可提供视觉圆角遮挡.
- 已确认存在“外角颜色依赖背景”的先天缺陷.
6. RTT 原型样例:
- `examples/rtt_panel_prototype.rs` 验证 UI 渲纹理路径可用.
7. RTT 交互模块拆分:
- 新增 `src/picking_rtt.rs`, 从 `render_rtt.rs` 拆分指针路由逻辑.
- RTT 指针路由调度到 `First + PickingSystems::PostInput`.
8. RTT 交互稳定性修复:
- 失去命中时同时发送 `Cancel` 并清理 display pointer `PointerLocation`.
- 解决“右/下移出 hover 卡住”与边界抖动问题.
9. 圆角边界一致性修复:
- 渲染半径与 picking 半径改为同源解析(`resolve_effective_radius`).
- 解决圆角处命中区域凹陷问题.
10. RTT 交互回归示例:
- `examples/rtt_interaction_check.rs` 已可稳定验证 inside/outside hover 与 click.

进行中:
1. nested clip 的 RTT 扩展策略.

未开始:
1. Dropdown/弹出层与 panel 圆角裁切约束策略.
2. RTT 资源回收与尺寸抖动优化.

## 已验证事实

1. `bevy_ui::update::update_clipping` 里, 祖先裁剪通过轴对齐 `Rect` 传播.
2. `ComputedNode::contains_point` 本身支持圆角判定, 但祖先裁剪检查走 `resolve_clip_rect(...).contains(...)`, 仍是矩形逻辑.
3. `bevy_ui_render::prepare_uinodes` 会按 `Rect` 对四边形顶点做裁剪, 所以子树渲染裁剪仍表现为矩形.

## 推荐施工顺序(RTT 路线)

1. 单层 RTT 稳定版
- 给 `RoundedClip` 节点自动分配离屏纹理与目标相机.
- 子树内容迁移到离屏 `source_root` 渲染, 主 UI 节点只显示圆角合成结果.
- RTT pointer 路由与 display pointer 状态同步.

2. picking 一致性复用
- 继续沿用现有 `HoverMap` 后处理过滤逻辑.
- 几何与命中保持同源判定.

3. nested 扩展
- 引入父链 clip 约束, 先做 CPU 侧快速判定.
- 必要时再引入多层遮罩或 shader 栈.

4. 验证与回归
- 场景用例: viewport 填充, hierarchy 行底部裁切, panel->scroll->inner panel 嵌套.
- 更换 `ClearColor` 或父背景后, 圆角外不再漏色.
- `panel hovered` 与几何判定在圆角边界保持一致.

## 实施注意

1. picking 过滤层保持在 `HoverMap` 后处理.
- 这是当前已验证稳定的路径, 不建议回退到 `PointerHits` 改写方案.
2. RTT 交互转发应对齐 `viewport_picking` 思路.
- 用 `PointerInput` 消息流做映射转发, 避免手工维护额外按键状态机.
- 参考官方示例: https://bevy.org/examples/ui-user-interface/viewport-node/
3. RTT 会引入额外纹理与相机, 需要控制纹理重建频率.
4. 示例继续保留双通道对照.
- `cursor in panel rounded shape` 与 `panel hovered` 作为回归指标.

## 风险与规避

- RTT 显存开销: 限制最大纹理尺寸, 小尺寸按需放大.
- RTT 重建抖动: 节点尺寸变化加入阈值或节流.
- 多层嵌套成本: 先限制层深, 逐层压测.

## 最新进展补充

1. 已完成单层 `render-rtt` 自动化链路:
- 业务侧仅挂 `RoundedClip`.
- 插件自动创建 RTT 相机, RTT 纹理, 离屏源根节点与主 UI 合成显示层.
- 合成 shader 使用 rounded-rect SDF 做外角裁切(`discard`).
2. 已完成 RTT 交互路由模块化:
- 交互逻辑独立到 `src/picking_rtt.rs`.
- 失焦时清理 `PointerLocation`, 保证 hover 状态及时回落.
3. 已完成圆角渲染/命中半径同源化:
- 统一通过 `resolve_effective_radius` 解析实际生效圆角.
- 修复圆角视觉边界与 hover 边界不重合.

4. 已确认的实现约束:
- `UiTargetCamera` 传播语义要求离屏内容具备独立 UI 根节点.
- 当前通过迁移 owner 子节点到 `source_root` 解决主树重复渲染问题.
- nested `RoundedClip` 仍需后续设计稳定策略.

## 示例入口

- [examples/picking_corner_check.rs](examples/picking_corner_check.rs)
- [examples/rtt_panel_prototype.rs](examples/rtt_panel_prototype.rs)
- [examples/rtt_interaction_check.rs](examples/rtt_interaction_check.rs)
