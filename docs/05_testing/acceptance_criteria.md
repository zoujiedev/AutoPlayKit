# 验收标准

## 目的
定义 Phase 0 文档验收和 Phase 1 最小 SDK 验收标准，作为是否进入下一阶段的判断依据。

## Phase 0 验收标准
- 文档结构清晰，覆盖产品、研究、架构、详细设计、API、测试、计划、ADR。
- 需求、范围、术语、非功能需求已记录。
- 长期能力和 Phase 1 能力有明确区分。
- 关键设计决策已进入 ADR。
- Phase 1 实现方案已完成。
- 需求追踪矩阵已完成。
- 开发就绪检查已完成。

当前状态：通过。

## Phase 1 功能验收
- 可以注册一个 GameAdapter。
- 可以解析目标 WindowContext。
- 可以通过 FileSnapshotProvider 加载静态截图。
- 可以使用 OcrDetector 和 OpenCvTemplateDetector 识别 Anchor。
- 可以解析当前 Scene。
- 可以根据 SceneGraph 使用 BFS 规划路径。
- 可以通过 FakeActionExecutor 跑通 Navigator.goTo。
- 可以在 handler Scene 触发 Handover。
- 可以通过 TaskRunner 执行函数式 TaskHandler。
- 可以生成 Trace 目录、metadata.json、events.jsonl。
- 失败时有结构化错误和 Trace 事件。

## Phase 1 集成验收
- 可以解析 Windows 前台窗口。
- 可以捕获 Windows 客户区截图。
- 可以在前台窗口执行基础 click/key/wait。
- 窗口失焦时拒绝执行输入。

## Phase 1 非功能验收
- 所有动作坐标必须声明 CoordinateSpace。
- 坐标转换可测试。
- Trace 默认启用。
- Adapter 校验可以发现重复 Scene、缺失 target、缺失 handler。
- 不包含配置 DSL、GUI、多平台、独占全屏、侵入式能力。

## 当前阶段
Phase 0 已完成，准备进入 Phase 1。

## 关联文档
- [阶段计划](../06_project_plan/phase_plan.md)
- [Phase 1 测试计划](phase1_test_plan.md)
- [测试策略](test_strategy.md)
