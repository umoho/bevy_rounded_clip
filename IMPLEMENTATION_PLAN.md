# 渲染侧施工计划 (Bevy 0.18)

结论: 当前 crate 已解决圆角祖先的 picking 一致性, 但还没有完成渲染侧子树圆角裁剪.

## 当前阶段状态

已完成:
1. `RoundedClip` 组件 API.
2. picking 同步插件.
3. 过滤策略切换为 `HoverMap` 后处理:
- 调度位置在 `generate_hovermap` 之后, `update_interactions` 之前.
- 不再改写 `PointerHits` 消息流, 避免状态锁死问题.
4. 示例验证基线:
- `examples/picking_corner_check.rs` 同时展示几何判定与 picking 判定.

进行中:
1. 渲染侧圆角子树裁剪设计固化.

未开始:
1. RenderApp 与 shader 管线接入实现.

## 已验证事实

1. `bevy_ui::update::update_clipping` 里, 祖先裁剪通过轴对齐 `Rect` 传播.
2. `ComputedNode::contains_point` 本身支持圆角判定, 但祖先裁剪检查走 `resolve_clip_rect(...).contains(...)`, 仍是矩形逻辑.
3. `bevy_ui_render::prepare_uinodes` 会按 `Rect` 对四边形顶点做裁剪, 所以子树渲染裁剪仍表现为矩形.

## 推荐施工顺序

1. 提取圆角裁剪栈元数据
- 在 Main World 中, 为每个 UI 节点收集祖先 `RoundedClip`.
- 将每层祖先转换为紧凑 payload, 至少包含 center, size, radius.

2. 接入 RenderApp 抽取
- 将每个节点的 clip stack 抽取到 Render World.
- 使用固定最大栈深, 建议先做 4 或 8.

3. 扩展渲染 pipeline
- 增加 UI pipeline 变体与 WGSL 路径.
- 在 fragment 阶段遍历 clip stack, 用 rounded-rect SDF 叠乘 alpha.
- 保持现有背景, 边框, 文本绘制行为不变.

4. 接入 queue 与 prepare
- 为 draw item 或 batch 绑定 clip stack buffer, 可用 storage 或 uniform.
- batching key 需要包含 clip stack 标识, 避免批次复用错误.

5. 验证与回归
- 场景用例: viewport 填充, hierarchy 行底部裁切, panel->scroll->inner panel 嵌套.
- 使用截图对比基线, 检查边角漏直角与锯齿抖动.

## 实施注意

1. picking 过滤层保持在 `HoverMap` 后处理.
- 这是当前已验证稳定的路径, 不建议回退到 `PointerHits` 改写方案.

2. 渲染侧上线后, 示例继续保留双通道对照.
- `cursor in panel rounded shape` 与 `panel hovered` 作为回归指标.

## 风险与规避

- 批次碎片化: 使用 stack hash 分桶, 并限制最大栈深.
- shader 成本上升: 栈深为 0 时走快速路径.
- Bevy 内部改动: 将渲染接入集中在单模块, 锁定 Bevy minor 版本.
