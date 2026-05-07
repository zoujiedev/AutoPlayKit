# AutoPlayKit 阶段范围

## 目的
明确当前阶段、第一阶段和远期能力边界，避免设计阶段失焦或第一版过度膨胀。

## 背景
AutoPlayKit 的长期目标较大，包括场景导航、任务执行、恢复、Trace、Replay、配置化、工具链和多平台扩展。需要明确哪些现在只做设计，哪些第一阶段实现，哪些后置。

## Phase 0 范围
Phase 0 是设计阶段。

交付：
- 产品愿景。
- 需求澄清。
- 设计原则。
- 阶段计划。
- 核心术语。
- 参考项目分析。
- 开放问题和 ADR。

不做：
- 不写 SDK 实现代码。
- 不做真实游戏自动化。
- 不做 GUI 工具。

## Phase 1 范围
Phase 1 是最小可运行 SDK。

目标：
- 验证“场景识别 + 场景图导航 + 任务接管 + Trace”可行。

应做：
- Windows 基础窗口截图。
- 基础键鼠 ActionExecutor。
- 基础 Detector 接口。
- 至少两类基础识别：颜色、模板、OCR 中选择两类。
- SceneGraph 和 BFS 导航。
- `navigator.goTo(scene_id)`。
- TaskHandler 接管。
- Trace 日志。
- 一个塔防入口或准备界面 Adapter 原型。

不做：
- 普通用户 GUI。
- 完整自动打一局。
- 复杂 3D 导航。
- 多平台。
- AI 自动决策。
- 配置 DSL。
- 绕过反作弊或侵入式能力。

## Phase 2 范围
目标：
- 增强任务执行、Overlay、Interruption 和 Recovery。

应做：
- Task 状态机。
- Loading 和 SimpleOverlay。
- Action/Transition/Task 级别重试。
- 任务 precondition、success condition、timeout、fallback。
- Detector Replay 初版。

## Phase 3 范围
目标：
- 支持领域数据和更复杂塔防策略。

应做：
- Adapter 加载 domain data。
- 地图/策略 JSON schema 初版。
- 完整坐标系统和布局校准。
- 塔防波次/阶段/策略执行原型。

## Phase 4 范围
目标：
- 工具链和配置化。

应做：
- 截图标注工具。
- OCR/模板测试工具。
- SceneGraph 配置导出。
- 从稳定代码 API 反推 TOML/YAML/JSON DSL。

## Phase 5 范围
目标：
- 扩展生态。

应做：
- 多 Adapter 管理。
- 多输入输出后端。
- ADB/模拟器。
- 高级 Planner。
- 可视化 Trace。
- 更多游戏验证。

## 当前阶段
Phase 0。

## 待确认问题
- Phase 1 是否要求支持 OCR，还是先用颜色和模板。
- Phase 1 是否要求真实游戏窗口，还是可先用 demo 窗口/静态截图。

## 关联文档
- [阶段计划](../06_project_plan/phase_plan.md)
- [开放问题](../06_project_plan/open_questions.md)
