# 渲染侧施工计划 (Bevy 0.18)

结论: 当前 crate 已解决圆角祖先的 picking 一致性. 渲染侧已有遮罩实现, 但它是补色方案, 在复杂背景下会穿帮. 现进入 RTT 真裁剪路线.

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

进行中:
1. RTT 版 `RoundedClip` 单层稳定性收尾与回归补齐.

未开始:
1. nested clip 的 RTT 扩展策略.
2. RTT 资源回收与尺寸抖动优化.

## 已验证事实

1. `bevy_ui::update::update_clipping` 里, 祖先裁剪通过轴对齐 `Rect` 传播.
2. `ComputedNode::contains_point` 本身支持圆角判定, 但祖先裁剪检查走 `resolve_clip_rect(...).contains(...)`, 仍是矩形逻辑.
3. `bevy_ui_render::prepare_uinodes` 会按 `Rect` 对四边形顶点做裁剪, 所以子树渲染裁剪仍表现为矩形.

## 推荐施工顺序(RTT 路线)

1. 单层 RTT MVP
- 给 `RoundedClip` 节点自动分配离屏纹理与目标相机.
- 子树内容迁移到离屏 `source_root` 渲染, 主 UI 节点只显示圆角合成结果.
- 先保证单层面板正确, 不做多层栈.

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
2. RTT 会引入额外纹理与相机, 需要控制纹理重建频率.
3. 示例继续保留双通道对照.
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

2. 已确认的实现约束:
- `UiTargetCamera` 传播语义要求离屏内容具备独立 UI 根节点.
- 当前通过迁移 owner 子节点到 `source_root` 解决主树重复渲染问题.
- nested `RoundedClip` 仍需后续设计稳定策略.
